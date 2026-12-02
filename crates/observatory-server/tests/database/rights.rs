//! The rights of the two roles: exactly what each migration grants, no schema change by the
//! application, nothing it must not touch, and the defaults that a later migration starts from.

use std::borrow::Cow;

use observatory_server::db::{self, DatabaseName, DbError, Login, Role};
use sqlx::{Connection, Executor, Row, query, query_scalar};

use crate::support::{NO_RIGHT, assert_no_right, fresh_role_name, objects, person_with_account, rights, with_database};

/// Every right of the application role and of every role (`PUBLIC`), and the memberships and the
/// large objects of the two roles.
///
/// This is the list that the migrations grant: `migrations/0001_install_and_claim.sql`, and
/// `migrations/0002_audit_log.sql`, which adds the three columns `acting_as`, `request_id` and
/// `way_in` of an audit event, and the right to run the function that a check of an event's
/// details calls (a check runs a function with the rights of the role that writes the row).
/// `migrations/0003_triggers_always_on.sql` grants nothing.
/// `migrations/0004_versions_for_the_server.sql` lets the application read the column `version`
/// of sqlx's record of the migrations, and nothing else of it.
/// `migrations/0005_session_use_moves_forward.sql` replaces the trigger function `session_use`,
/// which keeps its rights, and grants nothing. `migrations/0006_reset_code.sql` adds the table
/// `reset_code` of step D4: the application reads it, adds a code with its account and its hash,
/// and changes its wrong tries, its cancel reason and the mark of its use. A migration that adds a
/// table, a column grant or a right changes this list in the same change, or this test fails.
/// `PUBLIC` holds nothing: its default rights to connect, to make temporary tables, to use the
/// schema, to run new functions and to use types are taken away, here and in the databases
/// `postgres` and `template1`. So no role but the owner may use the two domains or the row type of
/// a table; no statement of the application needs that right. A later migration that makes a table
/// takes that right from its row type too, because PostgreSQL's default rights do not reach the row
/// type of a table, and this test fails until it does. Neither role holds or is held by a role, and
/// neither owns a large object. The table where sqlx keeps the record of the migrations has one
/// line, for its column `version`, which is the application's only right to it; the functions of
/// the triggers have no line, because the application has no right to them.
const RIGHTS_OF_THE_APPLICATION: [&str; 61] = [
    "observatory_app column public._sqlx_migrations.version: SELECT",
    "observatory_app column public.account.emergency: INSERT",
    "observatory_app column public.account.id: INSERT",
    "observatory_app column public.account.person_id: INSERT",
    "observatory_app column public.audit_event.acting_as: INSERT",
    "observatory_app column public.audit_event.action: INSERT",
    "observatory_app column public.audit_event.actor: INSERT",
    "observatory_app column public.audit_event.details: INSERT",
    "observatory_app column public.audit_event.flagged: INSERT",
    "observatory_app column public.audit_event.person_id: INSERT",
    "observatory_app column public.audit_event.request_id: INSERT",
    "observatory_app column public.audit_event.target_id: INSERT",
    "observatory_app column public.audit_event.target_kind: INSERT",
    "observatory_app column public.audit_event.way_in: INSERT",
    "observatory_app column public.claim_ticket.setup_code_id: INSERT",
    "observatory_app column public.claim_ticket.token_hash: INSERT",
    "observatory_app column public.organisation.name: INSERT",
    "observatory_app column public.passkey.account_id: INSERT",
    "observatory_app column public.passkey.credential: INSERT, UPDATE",
    "observatory_app column public.passkey.credential_id: INSERT",
    "observatory_app column public.person.email: INSERT",
    "observatory_app column public.person.name: INSERT",
    "observatory_app column public.person.organisation_id: INSERT",
    "observatory_app column public.recovery_code.account_id: INSERT",
    "observatory_app column public.recovery_code.code_hash: INSERT",
    "observatory_app column public.recovery_code.used_at: UPDATE",
    "observatory_app column public.reset_code.account_id: INSERT",
    "observatory_app column public.reset_code.cancelled_because: UPDATE",
    "observatory_app column public.reset_code.code_hash: INSERT",
    "observatory_app column public.reset_code.used_at: UPDATE",
    "observatory_app column public.reset_code.wrong_tries: UPDATE",
    "observatory_app column public.role_grant.granted_by: INSERT",
    "observatory_app column public.role_grant.person_id: INSERT",
    "observatory_app column public.role_grant.role: INSERT",
    "observatory_app column public.session.account_id: INSERT",
    "observatory_app column public.session.last_used_at: UPDATE",
    "observatory_app column public.session.token_hash: INSERT",
    "observatory_app column public.setting.single_sign_on_works: UPDATE",
    "observatory_app column public.setup_code.cancelled_because: UPDATE",
    "observatory_app column public.setup_code.code_hash: INSERT",
    "observatory_app column public.setup_code.used_by: UPDATE",
    "observatory_app column public.setup_code.wrong_tries: UPDATE",
    "observatory_app column public.setup_step.changed_by: INSERT",
    "observatory_app column public.setup_step.state: INSERT",
    "observatory_app column public.setup_step.step: INSERT",
    "observatory_app function public.audit_event_details_have_their_form(details jsonb): EXECUTE",
    "observatory_app schema public: USAGE",
    "observatory_app table public.account: SELECT",
    "observatory_app table public.audit_event: SELECT",
    "observatory_app table public.claim_ticket: SELECT",
    "observatory_app table public.organisation: SELECT",
    "observatory_app table public.passkey: DELETE, SELECT",
    "observatory_app table public.person: SELECT",
    "observatory_app table public.recovery_code: SELECT",
    "observatory_app table public.reset_code: SELECT",
    "observatory_app table public.role_grant: SELECT",
    "observatory_app table public.session: DELETE, SELECT",
    "observatory_app table public.setting: SELECT",
    "observatory_app table public.setup_code: SELECT",
    "observatory_app table public.setup_step: SELECT",
    "observatory_app this database: CONNECT",
];

/// The twelve tables of the first migration, and `reset_code` of the sixth.
const TABLES: [&str; 13] = [
    "account",
    "audit_event",
    "claim_ticket",
    "organisation",
    "passkey",
    "person",
    "recovery_code",
    "reset_code",
    "role_grant",
    "session",
    "setting",
    "setup_code",
    "setup_step",
];

/// The list that the migrations grant, sorted as [`rights`] sorts it.
pub(crate) fn expected() -> Vec<String> {
    let mut lines: Vec<String> = RIGHTS_OF_THE_APPLICATION.iter().map(|line| (*line).to_owned()).collect();
    lines.sort();
    lines
}

/// The lines of `after` that `before` lacks.
fn added(before: &[String], after: &[String]) -> Vec<String> {
    after.iter().filter(|line| !before.contains(line)).cloned().collect()
}

#[tokio::test]
async fn the_application_role_has_exactly_the_rights_the_list_names() {
    with_database(async |database| {
        let mut superuser = database.as_superuser().await;
        assert_eq!(rights(&mut superuser).await, expected());

        // The list above names a right on each of the thirteen tables, and no schema has another
        // table but the one where sqlx keeps the record of the migrations.
        let tables: Vec<String> = query_scalar(
            "SELECT tablename::text FROM pg_tables
             WHERE schemaname NOT IN ('pg_catalog', 'information_schema') AND tablename <> '_sqlx_migrations' ORDER BY 1",
        )
        .fetch_all(&mut superuser)
        .await
        .unwrap();
        assert_eq!(tables, TABLES);
        for table in TABLES {
            assert!(
                RIGHTS_OF_THE_APPLICATION.iter().any(|line| line.contains(&format!("table public.{table}:"))),
                "{table}"
            );
        }
    })
    .await;
}

#[tokio::test]
async fn a_right_that_may_be_granted_on_changes_the_list() {
    with_database(async |database| {
        let mut superuser = database.as_superuser().await;
        let before = rights(&mut superuser).await;
        let mut owner = database.as_owner().await;
        owner.execute("GRANT SELECT ON person TO observatory_app WITH GRANT OPTION").await.unwrap();
        let after = rights(&mut superuser).await;
        assert_eq!(added(&before, &after), ["observatory_app table public.person: SELECT with the right to grant it"]);
    })
    .await;
}

#[tokio::test]
async fn a_right_to_use_a_domain_or_the_row_type_of_a_table_changes_the_list() {
    with_database(async |database| {
        let mut superuser = database.as_superuser().await;
        let before = rights(&mut superuser).await;
        let mut owner = database.as_owner().await;
        for statement in [
            "GRANT USAGE ON DOMAIN plain_name TO PUBLIC",
            "GRANT USAGE ON DOMAIN person_role TO observatory_app",
            "GRANT USAGE ON TYPE audit_event TO PUBLIC",
            "CREATE TABLE later (x integer)",
        ] {
            owner.execute(statement).await.unwrap();
        }
        let after = rights(&mut superuser).await;
        // A table that a later migration makes gives its row type to every role, until that
        // migration takes the right away.
        assert_eq!(
            added(&before, &after),
            [
                "PUBLIC type public.audit_event: USAGE",
                "PUBLIC type public.later: USAGE",
                "PUBLIC type public.plain_name: USAGE",
                "observatory_app type public.person_role: USAGE",
            ]
        );
    })
    .await;
}

#[tokio::test]
async fn the_application_writes_and_reads_the_columns_of_the_domains_without_the_right_to_use_them() {
    with_database(async |database| {
        let app = &database.app;
        let mut superuser = database.as_superuser().await;
        for (role, domain) in [("public", "plain_name"), ("observatory_app", "plain_name"), ("observatory_app", "person_role")]
        {
            let may: bool = query_scalar("SELECT has_type_privilege($1, $2::regtype, 'USAGE')")
                .bind(role)
                .bind(domain)
                .fetch_one(&mut superuser)
                .await
                .unwrap();
            assert!(!may, "{role} {domain}");
        }
        // A name of the type `plain_name` and a role of the type `person_role`, written and read.
        let (person, _) = person_with_account(app).await;
        query("INSERT INTO role_grant (person_id, role) VALUES ($1, 'org_admin')").bind(person).execute(app).await.unwrap();
        let read: (String, String) = sqlx::query_as(
            "SELECT p.name, g.role FROM person p JOIN role_grant g ON g.person_id = p.id WHERE p.name = 'Ada Byron'::plain_name",
        )
        .fetch_one(app)
        .await
        .unwrap();
        assert_eq!(read, ("Ada Byron".to_owned(), "org_admin".to_owned()));
    })
    .await;
}

#[tokio::test]
async fn a_right_outside_the_schema_public_changes_the_list() {
    with_database(async |database| {
        let mut superuser = database.as_superuser().await;
        let before = rights(&mut superuser).await;
        let mut owner = database.as_owner().await;
        for statement in [
            "CREATE SCHEMA side",
            "GRANT USAGE ON SCHEMA side TO observatory_app",
            "CREATE TABLE side.anything (x integer)",
            "GRANT SELECT ON side.anything TO observatory_app",
            "ALTER DEFAULT PRIVILEGES IN SCHEMA side GRANT SELECT ON TABLES TO PUBLIC",
        ] {
            owner.execute(statement).await.unwrap();
        }
        let after = rights(&mut superuser).await;
        assert_eq!(
            added(&before, &after),
            [
                "PUBLIC default for new objects of kind r that observatory_owner makes in schema side: SELECT",
                "PUBLIC type side.anything: USAGE",
                "observatory_app schema side: USAGE",
                "observatory_app table side.anything: SELECT",
            ]
        );
    })
    .await;
}

#[tokio::test]
async fn a_membership_of_a_role_or_a_grant_of_a_setting_changes_the_list() {
    with_database(async |database| {
        // Roles and the grants of settings belong to the whole server, so the change is made in a
        // transaction that is never saved: no other test sees it.
        let mut superuser = database.as_superuser().await;
        let before = rights(&mut superuser).await;
        let other = fresh_role_name();
        let mut transaction = superuser.begin().await.unwrap();
        for statement in [
            format!("CREATE ROLE {} NOLOGIN", other.as_str()),
            format!("GRANT {} TO observatory_app", other.as_str()),
            "GRANT SET ON PARAMETER work_mem TO observatory_app".to_owned(),
        ] {
            transaction.execute(sqlx::AssertSqlSafe(statement)).await.unwrap();
        }
        let after = rights(&mut transaction).await;
        transaction.rollback().await.unwrap();
        assert_eq!(
            added(&before, &after),
            [
                format!("membership: observatory_app holds {}", other.as_str()),
                "observatory_app setting work_mem: SET".to_owned()
            ]
        );
    })
    .await;
}

#[tokio::test]
async fn a_large_object_of_the_application_changes_the_list() {
    with_database(async |database| {
        let mut superuser = database.as_superuser().await;
        let before = rights(&mut superuser).await;
        let made: i64 =
            query_scalar("SELECT lo_from_bytea(0, 'kept')::bigint").fetch_one(&mut superuser).await.unwrap();
        for statement in [
            format!("ALTER LARGE OBJECT {made} OWNER TO observatory_app"),
            format!("GRANT SELECT ON LARGE OBJECT {made} TO PUBLIC"),
        ] {
            superuser.execute(sqlx::AssertSqlSafe(statement)).await.unwrap();
        }
        let after = rights(&mut superuser).await;
        assert_eq!(
            added(&before, &after),
            [
                "PUBLIC large object: SELECT",
                "large objects that observatory_app owns: 1",
                "observatory_app large object: SELECT, UPDATE",
            ]
        );
    })
    .await;
}

#[tokio::test]
async fn every_object_belongs_to_the_owner() {
    with_database(async |database| {
        let mut superuser = database.as_superuser().await;
        let all = objects(&mut superuser).await;
        // The tables, their indexes and row types, the domains and the trigger functions: the list
        // is not empty.
        assert!(all.len() > 24, "{all:#?}");
        for function in [
            "setup_code_change",
            "session_use",
            "recovery_code_use",
            "reset_code_change",
            "audit_event_refuse_change",
            "audit_event_details_have_their_form",
        ] {
            assert!(all.contains(&format!("function public.{function}: observatory_owner")), "{all:#?}");
        }
        for domain in ["plain_name", "person_role"] {
            assert!(all.contains(&format!("type public.{domain}: observatory_owner")), "{all:#?}");
        }
        assert!(all.contains(&"relation public.audit_event_action_at (i): observatory_owner".to_owned()), "{all:#?}");
        let foreign: Vec<&String> = all.iter().filter(|line| !line.ends_with(": observatory_owner")).collect();
        assert!(foreign.is_empty(), "{foreign:#?}");

        let row = query(
            "SELECT pg_get_userbyid(d.datdba)::text AS database, pg_get_userbyid(n.nspowner)::text AS schema
             FROM pg_database d, pg_namespace n WHERE d.datname = current_database() AND n.nspname = 'public'",
        )
        .fetch_one(&mut superuser)
        .await
        .unwrap();
        assert_eq!(row.get::<String, _>("database"), "observatory_owner");
        // The owner of the database is the one member of `pg_database_owner`.
        assert_eq!(row.get::<String, _>("schema"), "pg_database_owner");
    })
    .await;
}

#[tokio::test]
async fn both_roles_are_plain_and_hold_no_other_role() {
    with_database(async |database| {
        let mut superuser = database.as_superuser().await;
        let rows = query(
            "SELECT rolname::text AS name, rolsuper, rolcreaterole, rolcreatedb, rolreplication, rolbypassrls, rolcanlogin,
                    (SELECT count(*) FROM pg_auth_members m WHERE m.member = r.oid OR m.roleid = r.oid) AS memberships,
                    (SELECT count(*) FROM pg_db_role_setting s WHERE s.setrole = r.oid) AS settings
             FROM pg_roles r WHERE rolname IN ('observatory_owner', 'observatory_app') ORDER BY rolname",
        )
        .fetch_all(&mut superuser)
        .await
        .unwrap();
        assert_eq!(rows.len(), 2);
        for row in rows {
            let name: String = row.get("name");
            for attribute in ["rolsuper", "rolcreaterole", "rolcreatedb", "rolreplication", "rolbypassrls"] {
                assert!(!row.get::<bool, _>(attribute), "{name} has {attribute}");
            }
            assert!(row.get::<bool, _>("rolcanlogin"), "{name} can log in");
            assert_eq!(row.get::<i64, _>("memberships"), 0, "{name} holds no other role, and no role holds it");
            assert_eq!(row.get::<i64, _>("settings"), 0, "{name} has no setting of its own");
        }
    })
    .await;
}

#[tokio::test]
async fn the_application_role_cannot_change_the_schema() {
    with_database(async |database| {
        for statement in [
            "CREATE TABLE extra (x integer)",
            "CREATE TEMPORARY TABLE extra (x integer)",
            "CREATE SCHEMA extra",
            "CREATE VIEW extra AS SELECT 1",
            "CREATE SEQUENCE extra",
            "CREATE FUNCTION extra() RETURNS integer LANGUAGE sql AS 'SELECT 1'",
            "CREATE INDEX extra ON person (name)",
            "CREATE EXTENSION pgcrypto",
            "ALTER TABLE person ADD COLUMN extra integer",
            "ALTER TABLE audit_event DISABLE TRIGGER ALL",
            "ALTER DOMAIN plain_name DROP CONSTRAINT plain_name_length",
            "DROP TABLE audit_event",
            "DROP TRIGGER setup_code_change ON setup_code",
            "TRUNCATE audit_event",
            "SET ROLE observatory_owner",
            "CREATE ROLE extra",
            "ALTER ROLE observatory_app CREATEROLE",
            "CREATE DATABASE extra",
            "SELECT setup_code_change()",
            "DROP TRIGGER reset_code_change ON reset_code",
            "SELECT reset_code_change()",
        ] {
            assert_no_right(database.app.execute(statement).await, statement);
        }
        // A grant without the right to grant is no error in PostgreSQL, only a warning, and it
        // grants nothing.
        database.app.execute("GRANT SELECT ON person TO PUBLIC").await.unwrap();
        let granted: bool = query_scalar("SELECT has_table_privilege('public', 'person', 'SELECT')")
            .fetch_one(&database.app)
            .await
            .unwrap();
        assert!(!granted);
    })
    .await;
}

#[tokio::test]
async fn the_application_role_cannot_change_or_remove_what_it_must_keep() {
    with_database(async |database| {
        for statement in [
            // Facts that never change once written, and the times that the database writes.
            "UPDATE organisation SET name = 'x'",
            "UPDATE organisation SET created_at = now()",
            "UPDATE person SET email = 'x@example.com'",
            "UPDATE person SET name = 'x'",
            "UPDATE account SET emergency = false",
            "UPDATE account SET person_id = gen_random_uuid()",
            "UPDATE passkey SET credential_id = '\\x01'",
            "UPDATE passkey SET account_id = gen_random_uuid()",
            "UPDATE role_grant SET role = 'org_admin'",
            "UPDATE role_grant SET granted_at = now()",
            "UPDATE setup_code SET code_hash = 'x'",
            "UPDATE setup_code SET expires_at = now()",
            "UPDATE setup_code SET made_at = now()",
            "UPDATE setup_code SET used_at = now()",
            "UPDATE setup_code SET cancelled_at = now()",
            "UPDATE claim_ticket SET expires_at = now()",
            "UPDATE claim_ticket SET token_hash = '\\x01'",
            "UPDATE session SET expires_at = now()",
            "UPDATE session SET started_at = now()",
            "UPDATE session SET token_hash = '\\x01'",
            "UPDATE session SET account_id = gen_random_uuid()",
            "UPDATE recovery_code SET code_hash = 'x'",
            "UPDATE recovery_code SET made_at = now()",
            "UPDATE reset_code SET code_hash = 'x'",
            "UPDATE reset_code SET account_id = gen_random_uuid()",
            "UPDATE reset_code SET expires_at = now()",
            "UPDATE reset_code SET made_at = now()",
            "UPDATE reset_code SET cancelled_at = now()",
            "UPDATE setup_step SET state = 'done'",
            "UPDATE setup_step SET changed_at = now()",
            "UPDATE setting SET one_row = true",
            // Rows that are never removed.
            "DELETE FROM organisation",
            "DELETE FROM person",
            "DELETE FROM account",
            "DELETE FROM role_grant",
            "DELETE FROM setup_code",
            "DELETE FROM claim_ticket",
            "DELETE FROM recovery_code",
            "DELETE FROM reset_code",
            "DELETE FROM setup_step",
            "DELETE FROM setting",
            // A row lock needs the right to change the row. The claim locks the setup code, which
            // it may change; it cannot lock what it may not change.
            "SELECT * FROM organisation FOR UPDATE",
        ] {
            assert_no_right(database.app.execute(statement).await, statement);
        }
    })
    .await;
}

#[tokio::test]
async fn the_application_role_names_no_id_and_no_time_when_it_adds_a_row() {
    with_database(async |database| {
        let app = &database.app;
        person_with_account(app).await;
        for statement in [
            "INSERT INTO organisation (id, name) VALUES (gen_random_uuid(), 'x')",
            "INSERT INTO organisation (name, created_at) VALUES ('x', now())",
            "INSERT INTO person (organisation_id, name, email, created_at) SELECT id, 'x', 'x@example.com', now() FROM organisation",
            "INSERT INTO person (id, organisation_id, name, email) SELECT gen_random_uuid(), id, 'x', 'x@example.com' FROM organisation",
            "INSERT INTO account (person_id, created_at) SELECT id, now() FROM person",
            "INSERT INTO passkey (account_id, credential_id, credential, created_at) SELECT id, '\\x01', '{}', now() FROM account",
            "INSERT INTO role_grant (person_id, role, granted_at) SELECT id, 'org_admin', now() FROM person",
            "INSERT INTO setup_step (step, state, changed_by, changed_at) SELECT 'account', 'done', id, now() FROM person",
            "INSERT INTO setting DEFAULT VALUES",
        ] {
            assert_no_right(app.execute(statement).await, statement);
        }
    })
    .await;
}

#[tokio::test]
async fn the_application_role_may_only_add_audit_events_and_not_choose_their_id_or_time() {
    with_database(async |database| {
        for statement in [
            "INSERT INTO audit_event (action, actor, at) VALUES ('install.claimed', 'server', now() - interval '1 day')",
            "INSERT INTO audit_event (id, action, actor) OVERRIDING SYSTEM VALUE VALUES (1, 'install.claimed', 'server')",
            "INSERT INTO audit_event (action, actor, way_in, at) VALUES ('install.claimed', 'server', 'command', now())",
            "INSERT INTO audit_event (id, action, actor, way_in) OVERRIDING SYSTEM VALUE VALUES (2, 'install.claimed', 'server', 'command')",
            "UPDATE audit_event SET flagged = false",
            "UPDATE audit_event SET details = '{}'",
            "UPDATE audit_event SET way_in = 'api'",
            "UPDATE audit_event SET request_id = gen_random_uuid()",
            "UPDATE audit_event SET acting_as = 'org_admin'",
            "DELETE FROM audit_event",
            "TRUNCATE audit_event",
        ] {
            assert_no_right(database.app.execute(statement).await, statement);
        }
        database
            .app
            .execute("INSERT INTO audit_event (action, actor, way_in) VALUES ('install.claimed', 'server', 'command')")
            .await
            .unwrap();
    })
    .await;
}

#[tokio::test]
async fn the_application_role_reads_only_the_versions_of_the_record_of_the_migrations() {
    with_database(async |database| {
        let versions: Vec<i64> = query_scalar("SELECT version FROM _sqlx_migrations ORDER BY version")
            .fetch_all(&database.app)
            .await
            .unwrap();
        assert_eq!(versions, [1, 2, 3, 4, 5, 6]);
        for statement in [
            "SELECT * FROM _sqlx_migrations",
            "SELECT checksum FROM _sqlx_migrations",
            "SELECT description FROM _sqlx_migrations",
            "INSERT INTO _sqlx_migrations (version) VALUES (9999)",
            "UPDATE _sqlx_migrations SET version = version",
            "DELETE FROM _sqlx_migrations",
        ] {
            assert_no_right(database.app.execute(statement).await, statement);
        }
    })
    .await;
}

#[tokio::test]
async fn the_application_role_cannot_make_a_large_object() {
    with_database(async |database| {
        for statement in [
            "SELECT lo_create(0)",
            "SELECT lo_creat(-1)",
            "SELECT lo_from_bytea(0, 'kept by the application')",
            "SELECT lo_import('/etc/hostname')",
        ] {
            assert_no_right(database.app.execute(statement).await, statement);
        }
        // The superuser can, so the rights were taken in this database, not lost with the functions.
        let mut superuser = database.as_superuser().await;
        superuser.execute("SELECT lo_unlink(lo_create(0))").await.unwrap();
    })
    .await;
}

#[tokio::test]
async fn no_role_but_a_superuser_may_connect_to_postgres_or_template1() {
    with_database(async |database| {
        for name in ["postgres", "template1"] {
            let other = DatabaseName::new(name).unwrap();
            for role in [Role::App, Role::Owner] {
                let login = Login::new(database.server(), &other, role, database.password(role));
                let refused = db::connect(&login, 1).await.unwrap_err();
                let code = match &refused {
                    DbError::Connect { source, .. } => {
                        source.as_database_error().and_then(sqlx::error::DatabaseError::code).map(Cow::into_owned)
                    }
                    _ => None,
                };
                assert_eq!(code.as_deref(), Some(NO_RIGHT), "{name}, {role:?}: {refused}");
            }
            // The superuser still may.
            let mut superuser = database.as_superuser_in(name).await;
            superuser.execute("SELECT 1").await.unwrap();
        }
    })
    .await;
}

#[tokio::test]
async fn a_table_or_a_function_that_a_later_migration_makes_has_no_right_for_the_application() {
    with_database(async |database| {
        // What a later migration would make, as the owner makes it.
        let mut owner = database.as_owner().await;
        owner.execute("CREATE TABLE later (x integer)").await.unwrap();
        owner.execute("CREATE FUNCTION later_function() RETURNS integer LANGUAGE sql AS 'SELECT 1'").await.unwrap();
        for statement in ["SELECT * FROM later", "INSERT INTO later VALUES (1)", "SELECT later_function()"] {
            assert_no_right(database.app.execute(statement).await, statement);
        }
        // The list of rights holds the new table and function with no line, as nobody granted them,
        // but for the row type of the table: PostgreSQL's default rights do not reach it, so every
        // role may use it until the migration that made the table takes that right away.
        let mut superuser = database.as_superuser().await;
        let lines = rights(&mut superuser).await;
        assert_eq!(added(&expected(), &lines), ["PUBLIC type public.later: USAGE"]);
        owner.execute("REVOKE USAGE ON TYPE later FROM PUBLIC").await.unwrap();
        assert_eq!(rights(&mut superuser).await, expected());
    })
    .await;
}
