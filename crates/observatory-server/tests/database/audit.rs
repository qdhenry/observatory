//! The audit log of migration 2 and of `observatory_server::audit`: no role changes or removes an
//! event, each new rule refuses what it should, the one function records each kind of event and
//! reads it back, in a transaction and on the pool, the check of the table finds what it should,
//! and a database that holds events of the first migration migrates and keeps them as they were
//! written.
//!
//! Every statement runs as the application role, through its pool, unless the test is about the
//! owner or a superuser.

use std::collections::BTreeSet;
use std::time::{Duration, UNIX_EPOCH};

use observatory_server::audit::{
    self, Action, Caller, Details, Event, EventId, Name, Origin, PersonRole, Recorded, TableFault, Target, TargetKind,
    Unreadable, Value,
};
use observatory_server::db::{self, DbError, Role};
use serde_json::json;
use sqlx::migrate::{Migration, MigrationType, Migrator};
use sqlx::postgres::{PgConnection, PgPool, PgQueryResult};
use sqlx::types::Uuid;
use sqlx::{AssertSqlSafe, Connection, Executor, Row, SqlSafeStr, query, query_scalar};

use crate::support::{
    CHECK, FOREIGN_KEY, assert_breaks, assert_no_right, keep_the_lines_of_this_thread, person_with_account, rights,
    setup_code, with_database, with_database_without_migrations,
};

/// The rule that the triggers of migration 2 keep.
const KEPT: &str = "audit_event_kept_for_good";

/// SQLSTATE of a statement that waited for a lock longer than `lock_timeout`.
const LOCK_NOT_AVAILABLE: &str = "55P03";

/// SQLSTATE of a statement in a transaction that an earlier statement aborted.
const IN_FAILED_TRANSACTION: &str = "25P02";

/// A word that only the event of the test of the logs holds.
const WORD_FOR_THE_LOG: Name = Name::new("a_word_that_only_this_event_holds");

const WITH_RECOVERY_CODE: Name = Name::new("with_recovery_code");
const OUTCOME: Name = Name::new("outcome");
const SINGLE_SIGN_ON_WORKS: Name = Name::new("single_sign_on_works");
const ACCOUNT: Name = Name::new("account");
const PASSKEYS_REMOVED: Name = Name::new("passkeys_removed");
const PASSKEY: Name = Name::new("passkey");

/// The id of the `n`th request of a test.
const fn request(n: u128) -> Uuid {
    Uuid::from_u128(0x5e55_0000_0000_4000_8000_0000_0000_0000 | n)
}

/// A wrong setup code that a visitor typed, in the `n`th request.
const fn wrong_try(code: Uuid, n: u128) -> Event {
    Event::new(Action::SetupCodeWrongTry, Origin::Api { request_id: request(n), caller: Caller::Visitor })
        .on(Target::new(TargetKind::SetupCode, code))
}

/// The events of a read, each of which must be readable.
fn readable(read: Vec<Result<Recorded, Unreadable>>) -> Vec<Recorded> {
    read.into_iter().collect::<Result<_, _>>().expect("every event is one this program reads")
}

/// Every event of the log, read back.
async fn every_event(app: &PgPool) -> Vec<Recorded> {
    readable(audit::read_after(app, None, 1000).await.expect("the events are read"))
}

/// The ids of these events.
fn ids(events: &[Recorded]) -> Vec<EventId> {
    events.iter().map(|recorded| recorded.id).collect()
}

/// Every column of every event as the database stores it, in their order: what no change may touch.
async fn stored(connection: &mut PgConnection) -> Vec<String> {
    query_scalar("SELECT to_jsonb(e)::text FROM audit_event e ORDER BY id")
        .fetch_all(connection)
        .await
        .expect("the events are read")
}

/// Locks the setup code `code`, as step C1 does before it counts the wrong tries.
async fn lock_the_code(connection: &mut PgConnection, code: Uuid) {
    query("SELECT id FROM setup_code WHERE id = $1 FOR UPDATE")
        .bind(code)
        .execute(connection)
        .await
        .expect("the application may lock a setup code");
}

#[tokio::test]
async fn an_update_a_delete_and_a_truncate_of_an_audit_event_fail_for_both_roles() {
    with_database(async |database| {
        let app = &database.app;
        let code = setup_code(app).await;
        audit::record(app, &wrong_try(code, 1)).await.unwrap();
        let mut superuser = database.as_superuser().await;
        let before = stored(&mut superuser).await;
        let changes = [
            "UPDATE audit_event SET flagged = true",
            "UPDATE audit_event SET details = '{}'",
            "UPDATE audit_event SET at = now()",
            "UPDATE audit_event SET request_id = NULL, way_in = 'command', actor = 'server'",
            "DELETE FROM audit_event",
            "TRUNCATE audit_event",
        ];
        // The application has no right to any of them.
        for statement in changes {
            assert_no_right(app.execute(statement).await, statement);
        }
        // The owner, logged in as itself, has every right to its table, and the trigger refuses
        // each change all the same, however it is put.
        let mut owner = database.logged_in_as_owner().await;
        for statement in changes.into_iter().chain([
            "TRUNCATE audit_event RESTART IDENTITY",
            // `audit_event` points at `person`, so this reaches it.
            "TRUNCATE person CASCADE",
            "MERGE INTO audit_event USING (SELECT 1) AS one ON true WHEN MATCHED THEN UPDATE SET flagged = true",
            "MERGE INTO audit_event USING (SELECT 1) AS one ON true WHEN MATCHED THEN DELETE",
            "INSERT INTO audit_event OVERRIDING SYSTEM VALUE SELECT * FROM audit_event ON CONFLICT (id) DO UPDATE SET flagged = true",
        ]) {
            assert_breaks(owner.execute(statement).await, CHECK, KEPT);
        }
        assert_eq!(stored(&mut superuser).await, before);
        // A statement that changes no row changes nothing, and passes.
        let none = owner.execute("UPDATE audit_event SET flagged = true WHERE false").await.unwrap();
        assert_eq!(none.rows_affected(), 0);
    })
    .await;
}

#[tokio::test]
async fn the_trigger_refuses_the_application_too_once_it_has_the_right() {
    with_database(async |database| {
        let code = setup_code(&database.app).await;
        audit::record(&database.app, &wrong_try(code, 1)).await.unwrap();
        let mut superuser = database.as_superuser().await;
        for statement in ["UPDATE audit_event SET flagged = true", "DELETE FROM audit_event", "TRUNCATE audit_event"] {
            // The grant is never saved: no other statement of the test sees it.
            let mut transaction = superuser.begin().await.unwrap();
            transaction.execute("GRANT UPDATE, DELETE, TRUNCATE ON audit_event TO observatory_app").await.unwrap();
            transaction.execute("SET LOCAL ROLE observatory_app").await.unwrap();
            let refused = transaction.execute(statement).await;
            transaction.rollback().await.unwrap();
            assert_breaks(refused, CHECK, KEPT);
        }
        assert_eq!(every_event(&database.app).await.len(), 1);
    })
    .await;
}

#[tokio::test]
async fn a_superuser_is_refused_too_also_with_ordinary_triggers_turned_off() {
    with_database(async |database| {
        let code = setup_code(&database.app).await;
        audit::record(&database.app, &wrong_try(code, 1)).await.unwrap();
        let mut superuser = database.as_superuser().await;
        let before = stored(&mut superuser).await;
        let changes = ["UPDATE audit_event SET flagged = true", "DELETE FROM audit_event", "TRUNCATE audit_event"];
        for statement in changes {
            assert_breaks(superuser.execute(statement).await, CHECK, KEPT);
        }
        // `replica` turns ordinary triggers off for the session. These fire ALWAYS.
        superuser.execute("SET session_replication_role = replica").await.unwrap();
        for statement in changes {
            assert_breaks(superuser.execute(statement).await, CHECK, KEPT);
        }
        assert_eq!(stored(&mut superuser).await, before);
    })
    .await;
}

#[tokio::test]
async fn the_owner_can_still_change_the_tables_definition_for_example_turn_the_trigger_off_or_rewrite_a_column() {
    with_database(async |database| {
        let app = &database.app;
        let code = setup_code(app).await;
        audit::record(app, &wrong_try(code, 1)).await.unwrap();
        let kept = every_event(app).await;
        // Two of the changes that the rule cannot stop. Each is undone again, as nobody may keep it.
        let mut owner = database.logged_in_as_owner().await;
        let mut transaction = owner.begin().await.unwrap();
        transaction.execute("ALTER TABLE audit_event DISABLE TRIGGER audit_event_refuse_update").await.unwrap();
        let changed = transaction.execute("UPDATE audit_event SET flagged = true").await.unwrap();
        assert_eq!(changed.rows_affected(), 1);
        transaction.rollback().await.unwrap();

        // A rewrite of a column fires no trigger.
        let mut transaction = owner.begin().await.unwrap();
        transaction
            .execute("ALTER TABLE audit_event ALTER COLUMN details TYPE jsonb USING '{\"rewritten\": true}'")
            .await
            .unwrap();
        let rewritten: String =
            query_scalar("SELECT details::text FROM audit_event").fetch_one(&mut *transaction).await.unwrap();
        assert_eq!(rewritten, r#"{"rewritten": true}"#);
        transaction.rollback().await.unwrap();

        assert_eq!(every_event(app).await, kept);
    })
    .await;
}

#[tokio::test]
async fn the_functions_of_the_rules_run_in_pg_catalog_and_the_triggers_always_fire() {
    with_database(async |database| {
        let mut superuser = database.as_superuser().await;
        let triggers: Vec<(String, String)> = sqlx::query_as(
            "SELECT pg_get_triggerdef(oid), tgenabled::text FROM pg_trigger
             WHERE tgrelid = 'audit_event'::regclass AND NOT tgisinternal ORDER BY tgname",
        )
        .fetch_all(&mut superuser)
        .await
        .unwrap();
        assert_eq!(
            triggers,
            [
                (
                    "CREATE TRIGGER audit_event_refuse_delete BEFORE DELETE ON public.audit_event FOR EACH ROW EXECUTE FUNCTION audit_event_refuse_change()".to_owned(),
                    "A".to_owned()
                ),
                (
                    "CREATE TRIGGER audit_event_refuse_truncate BEFORE TRUNCATE ON public.audit_event FOR EACH STATEMENT EXECUTE FUNCTION audit_event_refuse_change()".to_owned(),
                    "A".to_owned()
                ),
                (
                    "CREATE TRIGGER audit_event_refuse_update BEFORE UPDATE ON public.audit_event FOR EACH ROW EXECUTE FUNCTION audit_event_refuse_change()".to_owned(),
                    "A".to_owned()
                ),
            ]
        );
        // The function of the triggers: nobody may run it. The function of a check: the
        // application may, because a check runs it with the rights of the role that writes.
        for (function, volatility, app_may) in
            [("audit_event_refuse_change()", "v", false), ("audit_event_details_have_their_form(jsonb)", "i", true)]
        {
            let (settings, found): (Vec<String>, String) = sqlx::query_as(
                "SELECT proconfig::text[], provolatile::text FROM pg_proc WHERE oid = $1::regprocedure",
            )
            .bind(function)
            .fetch_one(&mut superuser)
            .await
            .unwrap();
            assert_eq!(settings, ["search_path=pg_catalog"], "{function}");
            assert_eq!(found, volatility, "{function}");
            for (role, may) in [("public", false), ("observatory_app", app_may)] {
                let can: bool = query_scalar("SELECT has_function_privilege($1, $2, 'EXECUTE')")
                    .bind(role)
                    .bind(function)
                    .fetch_one(&mut superuser)
                    .await
                    .unwrap();
                assert_eq!(can, may, "{role} {function}");
            }
        }
        let statement = "SELECT audit_event_refuse_change()";
        assert_no_right(database.app.execute(statement).await, statement);
    })
    .await;
}

#[tokio::test]
async fn record_writes_each_kind_of_event_and_read_after_gives_each_back() {
    with_database(async |database| {
        let app = &database.app;
        let (ada, account) = person_with_account(app).await;
        let organisation: Uuid = query_scalar("SELECT id FROM organisation").fetch_one(app).await.unwrap();
        let code = setup_code(app).await;
        let old_passkey = Uuid::from_u128(0x0bad_c0de);
        let ada_in = |acting_as, n| Origin::Api { request_id: request(n), caller: Caller::Person { id: ada, acting_as } };
        let events = [
            // A visitor, through the API, about a setup code: not flagged, and no details.
            wrong_try(code, 1),
            // A person in no role, through the API, with facts: always flagged.
            Event::new(Action::EmergencySignIn, ada_in(None, 2))
                .on(Target::new(TargetKind::Account, account))
                .with_details(
                    Details::new()
                        .fact(WITH_RECOVERY_CODE, Value::Flag(true))
                        .fact(OUTCOME, Value::Word(Name::new("refused"))),
                ),
            // A person acting as the org admin, flagged by the caller, without a target, with what
            // changed as before and after.
            Event::new(Action::SettingChanged, ada_in(Some(PersonRole::OrgAdmin), 3))
                .flag()
                .with_details(Details::new().change(
                    SINGLE_SIGN_ON_WORKS,
                    Some(Value::Flag(false)),
                    Some(Value::Flag(true)),
                )),
            // A person in no role, about the organisation, with an id among the facts: not flagged.
            Event::new(Action::InstallClaimed, ada_in(None, 4))
                .on(Target::new(TargetKind::Organisation, organisation))
                .with_details(Details::new().fact(ACCOUNT, Value::Id(account))),
            // A command on the server, with a number and a change to nothing: always flagged.
            Event::new(Action::AccountReset, Origin::Command).on(Target::new(TargetKind::Account, account)).with_details(
                Details::new()
                    .fact(PASSKEYS_REMOVED, Value::Number(2))
                    .change(PASSKEY, Some(Value::Id(old_passkey)), None),
            ),
        ];
        let mut recorded = Vec::new();
        for event in &events {
            recorded.push(audit::record(app, event).await.unwrap());
        }
        assert!(recorded.is_sorted(), "{recorded:?}");

        let read = every_event(app).await;
        assert_eq!(ids(&read), recorded);
        assert_eq!(read.iter().map(|recorded| recorded.event.clone()).collect::<Vec<Event>>(), events);
        // Each in a transaction of its own, so the times do not fall.
        assert!(read.windows(2).all(|pair| pair.first().map(|first| first.at) <= pair.last().map(|last| last.at)));
        // From an id on, and at most a number of them.
        let rest = readable(audit::read_after(app, recorded.get(2).copied(), 1).await.unwrap());
        assert_eq!(ids(&rest), recorded.get(3..4).unwrap());

        // The time, to the microsecond, as the database writes it in its own words.
        let seconds: String = query_scalar("SELECT extract(epoch FROM at)::text FROM audit_event WHERE id = $1")
            .bind(recorded.first().unwrap().get())
            .fetch_one(app)
            .await
            .unwrap();
        let since_1970 = read.first().unwrap().at.duration_since(UNIX_EPOCH).unwrap();
        assert_eq!(format!("{}.{:06}", since_1970.as_secs(), since_1970.subsec_micros()), seconds);

        // The columns as the database holds them.
        let rows = query(
            "SELECT format('%s flagged=%s actor=%s person=%s as=%s way_in=%s request=%s target=%s/%s',
                           action, flagged::text, actor, person_id, acting_as, way_in, request_id, target_kind, target_id) AS line,
                    details::text AS details
             FROM audit_event ORDER BY id",
        )
        .fetch_all(app)
        .await
        .unwrap();
        let lines: Vec<String> = rows.iter().map(|row| row.get("line")).collect();
        let details: Vec<serde_json::Value> =
            rows.iter().map(|row| serde_json::from_str(row.get("details")).unwrap()).collect();
        assert_eq!(
            lines,
            [
                format!(
                    "setup_code.wrong_try flagged=false actor=visitor person= as= way_in=api request={} target=setup_code/{code}",
                    request(1)
                ),
                format!(
                    "account.emergency_sign_in flagged=true actor=person person={ada} as= way_in=api request={} target=account/{account}",
                    request(2)
                ),
                format!(
                    "setting.changed flagged=true actor=person person={ada} as=org_admin way_in=api request={} target=/",
                    request(3)
                ),
                format!(
                    "install.claimed flagged=false actor=person person={ada} as= way_in=api request={} target=organisation/{organisation}",
                    request(4)
                ),
                format!(
                    "account.reset flagged=true actor=server person= as= way_in=command request= target=account/{account}"
                ),
            ]
        );
        assert_eq!(
            details,
            [
                json!({}),
                json!({"with_recovery_code": true, "outcome": "refused"}),
                json!({"before": {"single_sign_on_works": false}, "after": {"single_sign_on_works": true}}),
                json!({"account": account.to_string()}),
                json!({"passkeys_removed": 2, "before": {"passkey": old_passkey.to_string()}, "after": {"passkey": null}}),
            ]
        );
    })
    .await;
}

#[tokio::test]
async fn the_database_takes_every_action_role_and_kind_of_target_of_the_program() {
    with_database(async |database| {
        let app = &database.app;
        let (ada, _) = person_with_account(app).await;
        for action in Action::ALL {
            audit::record(app, &Event::new(action, Origin::Command)).await.unwrap();
        }
        for (n, role) in (1..).zip(PersonRole::ALL) {
            let origin =
                Origin::Api { request_id: request(n), caller: Caller::Person { id: ada, acting_as: Some(role) } };
            audit::record(app, &Event::new(Action::SettingChanged, origin)).await.unwrap();
            // The grant of a role takes each role of the program too: the two columns share a type.
            query("INSERT INTO role_grant (person_id, role, granted_by) VALUES ($1, $2, $1)")
                .bind(ada)
                .bind(role.name())
                .execute(app)
                .await
                .unwrap();
        }
        for (n, kind) in (1..).zip(TargetKind::ALL) {
            let event = Event::new(Action::AccountReset, Origin::Command).on(Target::new(kind, request(n)));
            audit::record(app, &event).await.unwrap();
        }
        assert_eq!(every_event(app).await.len(), Action::ALL.len() + PersonRole::ALL.len() + TargetKind::ALL.len());

        // A kind of target is the name of a table whose rows have a `uuid` id, and each such table
        // is a kind.
        let mut superuser = database.as_superuser().await;
        let tables: Vec<String> = query_scalar(
            "SELECT table_name::text FROM information_schema.columns
             WHERE table_schema = 'public' AND column_name = 'id' AND data_type = 'uuid' ORDER BY 1",
        )
        .fetch_all(&mut superuser)
        .await
        .unwrap();
        let mut kinds: Vec<&str> = TargetKind::ALL.iter().map(|kind| kind.name()).collect();
        kinds.sort_unstable();
        assert_eq!(tables, kinds);
    })
    .await;
}

/// The columns of an audit event that the rules of migration 2 are about, as the application
/// writes them with a statement of its own.
#[derive(Debug, Clone, Copy)]
struct Columns {
    action: &'static str,
    flagged: bool,
    actor: &'static str,
    person_id: Option<Uuid>,
    acting_as: Option<&'static str>,
    way_in: Option<&'static str>,
    request_id: Option<Uuid>,
    details: &'static str,
}

impl Columns {
    /// A visitor's event through the API, which breaks no rule.
    const fn visitor() -> Self {
        Self {
            action: "install.claimed",
            flagged: false,
            actor: "visitor",
            person_id: None,
            acting_as: None,
            way_in: Some("api"),
            request_id: Some(request(1)),
            details: "{}",
        }
    }

    /// The event of a command on the server, which breaks no rule.
    const fn command() -> Self {
        Self { actor: "server", way_in: Some("command"), request_id: None, ..Self::visitor() }
    }

    /// The event of `person`, acting as `acting_as`, through the API, which breaks no rule when
    /// the role is known.
    const fn person(person: Uuid, acting_as: Option<&'static str>) -> Self {
        Self { actor: "person", person_id: Some(person), acting_as, ..Self::visitor() }
    }

    /// The event with these details, which breaks no rule when they have their form.
    const fn with(details: &'static str) -> Self {
        Self { details, ..Self::visitor() }
    }

    /// Writes the event as the application.
    async fn insert(self, app: &PgPool) -> Result<PgQueryResult, sqlx::Error> {
        query(
            "INSERT INTO audit_event (action, flagged, actor, person_id, acting_as, way_in, request_id, details)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8::jsonb)",
        )
        .bind(self.action)
        .bind(self.flagged)
        .bind(self.actor)
        .bind(self.person_id)
        .bind(self.acting_as)
        .bind(self.way_in)
        .bind(self.request_id)
        .bind(self.details)
        .execute(app)
        .await
    }
}

#[tokio::test]
async fn a_new_event_states_its_way_in_which_is_the_api_or_a_command() {
    with_database(async |database| {
        let app = &database.app;
        assert_breaks(
            Columns { way_in: None, ..Columns::visitor() }.insert(app).await,
            CHECK,
            "audit_event_way_in_is_given",
        );
        // Without a request id, so that the rule of the request id holds.
        for way_in in ["app", "API", "", "command "] {
            assert_breaks(
                Columns { way_in: Some(way_in), request_id: None, ..Columns::visitor() }.insert(app).await,
                CHECK,
                "audit_event_known_way_in",
            );
        }
        Columns::visitor().insert(app).await.unwrap();
        Columns::command().insert(app).await.unwrap();
    })
    .await;
}

#[tokio::test]
async fn a_request_to_the_api_has_its_id_which_is_not_nil_and_a_command_has_none() {
    with_database(async |database| {
        let app = &database.app;
        let (ada, _) = person_with_account(app).await;
        for columns in [
            Columns { request_id: None, ..Columns::visitor() },
            Columns { request_id: None, ..Columns::person(ada, None) },
            Columns { request_id: Some(request(2)), ..Columns::command() },
        ] {
            assert_breaks(columns.insert(app).await, CHECK, "audit_event_request_id_with_the_api");
        }
        assert_breaks(
            Columns { request_id: Some(Uuid::nil()), ..Columns::visitor() }.insert(app).await,
            CHECK,
            "audit_event_request_id_is_not_nil",
        );
        // The type of the request id allows the nil UUID, and the database refuses it.
        let nil = Event::new(Action::InstallClaimed, Origin::Api { request_id: Uuid::nil(), caller: Caller::Visitor });
        match audit::record(app, &nil).await {
            Err(DbError::Statement { source, .. }) => {
                assert_breaks(Err::<(), _>(source), CHECK, "audit_event_request_id_is_not_nil");
            }
            other => unreachable!("the nil UUID is refused as a request id: {other:?}"),
        }
    })
    .await;
}

#[tokio::test]
async fn whoever_runs_a_command_is_the_server_and_the_server_acts_only_by_command() {
    with_database(async |database| {
        let app = &database.app;
        let (ada, _) = person_with_account(app).await;
        for columns in [
            Columns { actor: "visitor", ..Columns::command() },
            Columns { actor: "person", person_id: Some(ada), ..Columns::command() },
            Columns { actor: "server", ..Columns::visitor() },
        ] {
            assert_breaks(columns.insert(app).await, CHECK, "audit_event_server_acts_by_command");
        }
    })
    .await;
}

#[tokio::test]
async fn only_a_person_acts_in_a_role_and_only_in_a_known_one() {
    with_database(async |database| {
        let app = &database.app;
        let (ada, _) = person_with_account(app).await;
        for columns in [
            Columns { acting_as: Some("org_admin"), ..Columns::visitor() },
            Columns { acting_as: Some("org_admin"), ..Columns::command() },
        ] {
            assert_breaks(columns.insert(app).await, CHECK, "audit_event_only_a_person_acts_in_a_role");
        }
        for role in ["auditor", "Org_admin", "org_admin ", ""] {
            assert_breaks(Columns::person(ada, Some(role)).insert(app).await, CHECK, "person_role_known");
        }
        Columns::person(ada, Some("org_admin")).insert(app).await.unwrap();
        Columns::person(ada, None).insert(app).await.unwrap();
    })
    .await;
}

#[tokio::test]
async fn before_and_after_come_together_as_objects_that_name_the_same_fields() {
    with_database(async |database| {
        let app = &database.app;
        // Each differs between its two sides, so that it breaks this rule alone.
        for details in [
            r#"{"before": {"a": 1}}"#,
            r#"{"after": {"a": 1}}"#,
            r#"{"before": {}, "after": {"a": 1}}"#,
            r#"{"before": {"a": 1}, "after": {"b": 1}}"#,
            r#"{"before": {"a": 1}, "after": {"a": 1, "b": 2}}"#,
            r#"{"before": [1], "after": [2]}"#,
            r#"{"before": null, "after": {"a": 1}}"#,
            r#"{"before": 1, "after": 2}"#,
            r#"{"before": {"a": 1}, "after": "a"}"#,
        ] {
            assert_breaks(
                Columns::with(details).insert(app).await,
                CHECK,
                "audit_event_before_and_after_have_their_shape",
            );
        }
        for details in [
            r#"{"before": {"a": 1}, "after": {"a": 1}}"#,
            r#"{"before": {"a": null, "b": true}, "after": {"a": null, "b": true}}"#,
        ] {
            assert_breaks(Columns::with(details).insert(app).await, CHECK, "audit_event_before_differs_from_after");
        }
        for details in [
            "{}",
            r#"{"reason": "replaced"}"#,
            r#"{"reason": "replaced", "before": {"a": null, "b": 1}, "after": {"b": 2, "a": "x"}}"#,
            r#"{"before": {"a": 1, "b": 2}, "after": {"a": 1, "b": 3}}"#,
        ] {
            Columns::with(details).insert(app).await.unwrap();
        }
    })
    .await;
}

#[tokio::test]
async fn every_value_of_the_details_is_a_flag_a_whole_number_an_id_or_a_word() {
    with_database(async |database| {
        let app = &database.app;
        for details in [
            // A key that is no name.
            r#"{"Reason": "replaced"}"#,
            r#"{"9reason": 1}"#,
            r#"{"a reason": 1}"#,
            // Free text, a word that is no name, and a word kept for the changes.
            r#"{"reason": "K7QM-4XPA the setup code"}"#,
            r#"{"reason": "Replaced"}"#,
            r#"{"reason": "before"}"#,
            // An id with capital letters, and one without its hyphens.
            r#"{"account": "01234567-89AB-CDEF-0123-456789ABCDEF"}"#,
            r#"{"account": "0123456789abcdef0123456789abcdef"}"#,
            // A fraction, a whole number written as one, and numbers outside 64 bits.
            r#"{"count": 1.5}"#,
            r#"{"count": 1.0}"#,
            r#"{"count": 9223372036854775808}"#,
            r#"{"count": -9223372036854775809}"#,
            r#"{"count": 1e30}"#,
            // An empty fact, a list and an object.
            r#"{"reason": null}"#,
            r#"{"reason": [1]}"#,
            r#"{"reason": {"a": 1}}"#,
            // The same inside what changed.
            r#"{"before": {"a": "Free words"}, "after": {"a": 1}}"#,
            r#"{"before": {"A": 1}, "after": {"A": 2}}"#,
            r#"{"before": {"a": [1]}, "after": {"a": [2]}}"#,
        ] {
            assert_breaks(Columns::with(details).insert(app).await, CHECK, "audit_event_details_have_their_form");
        }
        Columns::with(
            r#"{"reason": "replaced", "yes": true, "least": -9223372036854775808, "most": 9223372036854775807,
                "account": "01234567-89ab-cdef-0123-456789abcdef", "before": {"a": null}, "after": {"a": 0}}"#,
        )
        .insert(app)
        .await
        .unwrap();
    })
    .await;
}

#[tokio::test]
async fn the_details_are_at_most_8192_bytes() {
    with_database(async |database| {
        let app = &database.app;
        // Facts `f1`, `f2` and on, each a number: names and values of the form that the rules take.
        let insert = |facts: i32| {
            let app = app.clone();
            async move {
                query(
                    "INSERT INTO audit_event (action, actor, way_in, details)
                     SELECT 'install.claimed', 'server', 'command', jsonb_object_agg('f' || n, n) FROM generate_series(1, $1) AS n
                     RETURNING octet_length(details::text)",
                )
                .bind(facts)
                .fetch_one(&app)
                .await
            }
        };
        let near: i32 = insert(600).await.unwrap().get(0);
        assert!((7000..=8192).contains(&near), "{near}");
        assert_breaks(insert(700).await, CHECK, "audit_event_details_at_most_8192_bytes");
    })
    .await;
}

#[tokio::test]
async fn an_action_that_is_always_flagged_is_flagged_in_the_database_too() {
    with_database(async |database| {
        let app = &database.app;
        for action in Action::ALL {
            let unflagged = Columns { action: action.name(), ..Columns::command() }.insert(app).await;
            if action.is_always_flagged() {
                assert_breaks(unflagged, CHECK, "audit_event_always_flagged_action_is_flagged");
                Columns { action: action.name(), flagged: true, ..Columns::command() }.insert(app).await.unwrap();
            } else {
                unflagged.unwrap();
            }
        }
        // The rule names exactly the actions that the program always flags.
        let mut superuser = database.as_superuser().await;
        let rule: String = query_scalar(
            "SELECT pg_get_constraintdef(oid) FROM pg_constraint WHERE conname = 'audit_event_always_flagged_action_is_flagged'",
        )
        .fetch_one(&mut superuser)
        .await
        .unwrap();
        let named: BTreeSet<&str> = rule.split('\'').skip(1).step_by(2).collect();
        let flagged: BTreeSet<&str> =
            Action::ALL.into_iter().filter(|action| action.is_always_flagged()).map(Action::name).collect();
        assert_eq!(named, flagged, "{rule}");
    })
    .await;
}

#[tokio::test]
async fn the_rules_for_new_events_alone_are_not_valid_and_the_others_are_valid() {
    with_database(async |database| {
        let mut superuser = database.as_superuser().await;
        let checks: Vec<(String, bool)> = sqlx::query_as(
            "SELECT conname::text, convalidated FROM pg_constraint
             WHERE conrelid = 'audit_event'::regclass AND contype = 'c' ORDER BY conname",
        )
        .fetch_all(&mut superuser)
        .await
        .unwrap();
        let not_valid: Vec<&str> = checks.iter().filter(|(_, valid)| !valid).map(|(name, _)| name.as_str()).collect();
        assert_eq!(
            not_valid,
            [
                "audit_event_always_flagged_action_is_flagged",
                "audit_event_before_and_after_have_their_shape",
                "audit_event_before_differs_from_after",
                "audit_event_details_at_most_8192_bytes",
                "audit_event_details_have_their_form",
                "audit_event_way_in_is_given",
            ]
        );
        assert_eq!(checks.len(), 17, "{checks:?}");
    })
    .await;
}

#[tokio::test]
async fn an_event_in_a_transaction_goes_with_it_when_it_rolls_back_and_stays_when_it_commits() {
    with_database(async |database| {
        let app = &database.app;
        let code = setup_code(app).await;
        let mut transaction = app.begin().await.unwrap();
        let dropped = audit::record(&mut *transaction, &wrong_try(code, 1)).await.unwrap();
        // The transaction sees its own event.
        assert_eq!(audit::read_after(&mut *transaction, None, 10).await.unwrap().len(), 1);
        transaction.rollback().await.unwrap();
        assert_eq!(every_event(app).await, Vec::<Recorded>::new());

        let mut transaction = app.begin().await.unwrap();
        let kept = audit::record(&mut *transaction, &wrong_try(code, 2)).await.unwrap();
        transaction.commit().await.unwrap();
        let read = every_event(app).await;
        assert_eq!(
            read.iter().map(|recorded| (recorded.id, recorded.event.clone())).collect::<Vec<_>>(),
            [(kept, wrong_try(code, 2))]
        );
        // An id is never given twice, also not after a rollback, so the ids of the log can have gaps.
        assert!(kept > dropped);
    })
    .await;
}

#[tokio::test]
async fn a_wrong_try_recorded_under_the_lock_of_the_code_is_seen_by_the_next_count() {
    with_database(async |database| {
        let app = &database.app;
        let code = setup_code(app).await;
        let window = Duration::from_mins(15);
        // The first request, as step C1 handles it: lock the code, count, record, raise the count
        // of the code, all in one transaction.
        let mut first = app.begin().await.unwrap();
        lock_the_code(&mut first, code).await;
        assert_eq!(audit::count_within(&mut *first, Action::SetupCodeWrongTry, window).await.unwrap(), 0);
        audit::record(&mut *first, &wrong_try(code, 1)).await.unwrap();
        query("UPDATE setup_code SET wrong_tries = wrong_tries + 1 WHERE id = $1")
            .bind(code)
            .execute(&mut *first)
            .await
            .unwrap();
        // The second request at the same moment: it waits for the lock, then counts.
        let pool = app.clone();
        let second = tokio::spawn(async move {
            let mut second = pool.begin().await.unwrap();
            lock_the_code(&mut second, code).await;
            let counted = audit::count_within(&mut *second, Action::SetupCodeWrongTry, window).await.unwrap();
            second.rollback().await.unwrap();
            counted
        });
        database.until_a_session_waits_for_a_lock().await;
        first.commit().await.unwrap();
        // Once it holds the lock, its count sees the first request's event.
        assert_eq!(second.await.unwrap(), 1);
    })
    .await;
}

#[tokio::test]
async fn an_event_that_commits_after_a_later_id_was_read_is_not_read_after_that_id() {
    with_database(async |database| {
        let app = &database.app;
        let code = setup_code(app).await;
        // The first transaction takes an id, and commits later.
        let mut first = app.begin().await.unwrap();
        let early = audit::record(&mut *first, &wrong_try(code, 1)).await.unwrap();
        // Another takes the next id, and commits at once. A reader then sees it alone.
        let late = audit::record(app, &wrong_try(code, 2)).await.unwrap();
        assert!(early < late);
        assert_eq!(ids(&every_event(app).await), [late]);
        first.commit().await.unwrap();
        // A read after the id it saw never gives the event of the first transaction.
        assert_eq!(ids(&readable(audit::read_after(app, Some(late), 10).await.unwrap())), Vec::<EventId>::new());
        // Read once both have ended, the log holds both, in the order of their ids.
        assert_eq!(ids(&every_event(app).await), [early, late]);
    })
    .await;
}

#[tokio::test]
async fn an_event_of_an_act_whose_transaction_failed_is_recorded_on_the_pool_after_it() {
    with_database(async |database| {
        let app = &database.app;
        let (ada, account) = person_with_account(app).await;
        // An emergency sign-in that is refused part way: its transaction fails.
        let mut transaction = app.begin().await.unwrap();
        assert!(transaction.execute("INSERT INTO organisation (name) VALUES ('Southwind')").await.is_err());
        let refused = Event::new(
            Action::EmergencySignIn,
            Origin::Api { request_id: request(1), caller: Caller::Person { id: ada, acting_as: None } },
        )
        .on(Target::new(TargetKind::Account, account))
        .with_details(Details::new().fact(OUTCOME, Value::Word(Name::new("refused"))));
        // That transaction takes no more statements, so the event cannot go there.
        let failed = audit::record(&mut *transaction, &refused).await.unwrap_err();
        assert!(matches!(&failed, DbError::Statement { task: "record an audit event", .. }), "{failed:?}");
        transaction.rollback().await.unwrap();
        // On the pool, after the transaction, it is kept.
        let id = audit::record(app, &refused).await.unwrap();
        assert_eq!(ids(&every_event(app).await), [id]);
    })
    .await;
}

#[tokio::test]
async fn a_record_that_fails_inside_a_transaction_aborts_that_transaction() {
    with_database(async |database| {
        let app = &database.app;
        let code = setup_code(app).await;
        let mut transaction = app.begin().await.unwrap();
        let nobody =
            Origin::Api { request_id: request(1), caller: Caller::Person { id: Uuid::nil(), acting_as: None } };
        audit::record(&mut *transaction, &Event::new(Action::InstallClaimed, nobody)).await.unwrap_err();
        // The act that the event was for cannot go on without it.
        let after = transaction
            .execute(query("UPDATE setup_code SET wrong_tries = wrong_tries + 1 WHERE id = $1").bind(code))
            .await;
        let error = after.expect_err("the transaction is aborted");
        assert_eq!(
            error.as_database_error().and_then(sqlx::error::DatabaseError::code).as_deref(),
            Some(IN_FAILED_TRANSACTION)
        );
        transaction.rollback().await.unwrap();
        let tries: i32 = query_scalar("SELECT wrong_tries FROM setup_code").fetch_one(app).await.unwrap();
        assert_eq!(tries, 0);
    })
    .await;
}

#[tokio::test]
async fn an_event_that_breaks_a_rule_of_the_database_is_refused_with_the_rules_name() {
    with_database(async |database| {
        let nobody =
            Origin::Api { request_id: request(1), caller: Caller::Person { id: Uuid::nil(), acting_as: None } };
        let refused = audit::record(&database.app, &Event::new(Action::InstallClaimed, nobody)).await.unwrap_err();
        assert!(refused.to_string().starts_with("the database could not record an audit event: "), "{refused}");
        match refused {
            DbError::Statement { source, .. } => {
                assert_breaks(Err::<(), _>(source), FOREIGN_KEY, "audit_event_person_exists");
            }
            other => unreachable!("a refused statement is a DbError::Statement: {other:?}"),
        }
    })
    .await;
}

#[tokio::test]
async fn count_within_counts_the_events_of_one_action_in_the_last_period() {
    with_database(async |database| {
        let app = &database.app;
        let code = setup_code(app).await;
        // The owner writes a wrong try of 16 minutes ago: the application cannot choose a time.
        let mut owner = database.logged_in_as_owner().await;
        owner
            .execute(
                "INSERT INTO audit_event (action, actor, way_in, request_id, at)
                 VALUES ('setup_code.wrong_try', 'visitor', 'api', gen_random_uuid(), now() - interval '16 minutes')",
            )
            .await
            .unwrap();
        audit::record(app, &wrong_try(code, 1)).await.unwrap();
        audit::record(app, &wrong_try(code, 2)).await.unwrap();
        audit::record(app, &Event::new(Action::AccountReset, Origin::Command)).await.unwrap();
        let count = |action, minutes| audit::count_within(app, action, Duration::from_mins(minutes));
        assert_eq!(count(Action::SetupCodeWrongTry, 15).await.unwrap(), 2);
        assert_eq!(count(Action::SetupCodeWrongTry, 20).await.unwrap(), 3);
        assert_eq!(count(Action::AccountReset, 15).await.unwrap(), 1);
        assert_eq!(count(Action::InstallClaimed, 15).await.unwrap(), 0);
        // The period ends at the time of the statement, which is after every event above.
        assert_eq!(count(Action::SetupCodeWrongTry, 0).await.unwrap(), 0);
        // The times read back are the database's: the old event is 16 minutes before the next.
        let read = every_event(app).await;
        let gap = read.get(1).unwrap().at.duration_since(read.first().unwrap().at).unwrap();
        assert!((Duration::from_secs(959)..Duration::from_mins(17)).contains(&gap), "{gap:?}");
    })
    .await;
}

#[tokio::test]
async fn the_statement_of_the_count_uses_the_index_on_the_action_and_the_time() {
    with_database(async |database| {
        let mut transaction = database.app.begin().await.unwrap();
        // The table is nearly empty, so the planner would read it whole; this makes it show its
        // index instead.
        transaction.execute("SET LOCAL enable_seqscan = off").await.unwrap();
        let plan: Vec<String> = query_scalar(AssertSqlSafe(format!("EXPLAIN {}", audit::COUNT_WITHIN)))
            .bind(Action::SetupCodeWrongTry.name())
            .bind(900.0_f64)
            .fetch_all(&mut *transaction)
            .await
            .unwrap();
        let plan = plan.join("\n");
        // Not only the index's name: with sequential scans off, the planner would walk the whole
        // index for a statement that it cannot serve. The index must find the rows by both columns.
        let condition =
            "Index Cond: ((action = 'setup_code.wrong_try'::text) AND (at > (now() - '00:15:00'::interval)))";
        assert!(plan.contains("audit_event_action_at") && plan.contains(condition), "{plan}");
        transaction.rollback().await.unwrap();
    })
    .await;
}

/// A refused emergency sign-in and one that signed the person in share an action. The count of the
/// refused ones takes those of a visitor alone, on one target, and still finds them by the index.
#[tokio::test]
async fn the_count_of_a_visitor_s_events_on_one_target_leaves_a_person_s_out_and_uses_the_same_index() {
    with_database(async |database| {
        let app = &database.app;
        let (ada, account) = person_with_account(app).await;
        let other = Uuid::from_u128(2);
        let on = |account| Target::new(TargetKind::Account, account);
        let refused = |account| {
            Event::new(Action::EmergencySignIn, Origin::Api { request_id: request(1), caller: Caller::Visitor })
                .on(on(account))
        };
        let person = Caller::Person { id: ada, acting_as: None };
        let signed_in =
            Event::new(Action::EmergencySignIn, Origin::Api { request_id: request(2), caller: person }).on(on(account));
        for event in [refused(account), signed_in.clone(), refused(account), signed_in, refused(other)] {
            audit::record(app, &event).await.unwrap();
        }
        let day = Duration::from_hours(24);
        let by_a_visitor =
            |account| audit::count_by_a_visitor_on_within(app, Action::EmergencySignIn, on(account), day);
        assert_eq!((by_a_visitor(account).await.unwrap(), by_a_visitor(other).await.unwrap()), (2, 1));
        // The count of every event of the action on the target takes the person's too.
        assert_eq!(audit::count_on_within(app, Action::EmergencySignIn, on(account), day).await.unwrap(), 4);
        let none =
            audit::count_by_a_visitor_on_within(app, Action::EmergencySignIn, on(account), Duration::from_secs(0));
        assert_eq!(none.await.unwrap(), 0);

        let mut transaction = database.app.begin().await.unwrap();
        transaction.execute("SET LOCAL enable_seqscan = off").await.unwrap();
        let plan: Vec<String> = query_scalar(AssertSqlSafe(format!("EXPLAIN {}", audit::COUNT_BY_A_VISITOR_ON_WITHIN)))
            .bind(Action::EmergencySignIn.name())
            .bind(TargetKind::Account.name())
            .bind(account)
            .bind(86_400.0_f64)
            .fetch_all(&mut *transaction)
            .await
            .unwrap();
        let plan = plan.join("\n");
        let condition =
            "Index Cond: ((action = 'account.emergency_sign_in'::text) AND (at > (now() - '24:00:00'::interval)))";
        assert!(plan.contains("audit_event_action_at") && plan.contains(condition), "{plan}");
        assert!(plan.contains("actor = 'visitor'::text"), "{plan}");
        transaction.rollback().await.unwrap();
    })
    .await;
}

/// The sign-in asks whether a request left an emergency sign-in already, before it records that
/// the attempt did not finish. The answer is for one action and one request, in the period, sees
/// only what is saved, and comes from the index of the counts.
#[tokio::test]
async fn whether_a_request_left_an_event_of_an_action_is_one_statement_on_the_index_of_the_counts() {
    with_database(async |database| {
        let app = &database.app;
        let (ada, account) = person_with_account(app).await;
        let on_the_account = Target::new(TargetKind::Account, account);
        let person = Caller::Person { id: ada, acting_as: None };
        let signed_in = |n| {
            Event::new(Action::EmergencySignIn, Origin::Api { request_id: request(n), caller: person })
                .on(on_the_account)
        };
        let refused =
            Event::new(Action::SignInRefused, Origin::Api { request_id: request(2), caller: Caller::Visitor })
                .on(on_the_account)
                .flag();
        audit::record(app, &signed_in(1)).await.unwrap();
        audit::record(app, &refused).await.unwrap();
        let day = Duration::from_hours(24);
        let left = async |action, n| audit::recorded_in_request_within(app, action, request(n), day).await.unwrap();
        // The action and the request must both be the event's.
        assert!(left(Action::EmergencySignIn, 1).await);
        assert!(!left(Action::EmergencySignIn, 2).await);
        assert!(left(Action::SignInRefused, 2).await);
        assert!(!left(Action::SignInRefused, 1).await);
        // An event before the period is not looked at.
        let none = audit::recorded_in_request_within(app, Action::EmergencySignIn, request(1), Duration::from_secs(0));
        assert!(!none.await.unwrap());
        // An event of a transaction that still runs is not seen; once it is saved, it is.
        let mut running = app.begin().await.unwrap();
        audit::record(&mut *running, &signed_in(3)).await.unwrap();
        assert!(!left(Action::EmergencySignIn, 3).await);
        running.commit().await.unwrap();
        assert!(left(Action::EmergencySignIn, 3).await);

        let mut transaction = database.app.begin().await.unwrap();
        transaction.execute("SET LOCAL enable_seqscan = off").await.unwrap();
        let plan: Vec<String> = query_scalar(AssertSqlSafe(format!("EXPLAIN {}", audit::RECORDED_IN_REQUEST_WITHIN)))
            .bind(Action::EmergencySignIn.name())
            .bind(request(1))
            .bind(86_400.0_f64)
            .fetch_all(&mut *transaction)
            .await
            .unwrap();
        let plan = plan.join("\n");
        let condition =
            "Index Cond: ((action = 'account.emergency_sign_in'::text) AND (at > (now() - '24:00:00'::interval)))";
        assert!(plan.contains("audit_event_action_at") && plan.contains(condition), "{plan}");
        assert!(plan.contains("Filter: (request_id = "), "{plan}");
        transaction.rollback().await.unwrap();
    })
    .await;
}

#[tokio::test]
async fn the_count_on_one_target_uses_the_same_index_and_counts_that_target_alone() {
    with_database(async |database| {
        let app = &database.app;
        let (one, other) = (Uuid::from_u128(1), Uuid::from_u128(2));
        let refused = |account| {
            Event::new(Action::SignInRefused, Origin::Api { request_id: request(1), caller: Caller::Visitor })
                .on(Target::new(TargetKind::Account, account))
                .flag()
        };
        for account in [one, one, other] {
            audit::record(app, &refused(account)).await.unwrap();
        }
        // An event of another action, or of another kind of target with the same id, is not counted.
        let on_the_code =
            Event::new(Action::SetupCodeWrongTry, Origin::Command).on(Target::new(TargetKind::SetupCode, one));
        audit::record(app, &on_the_code).await.unwrap();
        let count = |account| {
            audit::count_on_within(
                app,
                Action::SignInRefused,
                Target::new(TargetKind::Account, account),
                Duration::from_hours(24),
            )
        };
        assert_eq!((count(one).await.unwrap(), count(other).await.unwrap()), (2, 1));
        let window = Duration::from_secs(0);
        let none = audit::count_on_within(app, Action::SignInRefused, Target::new(TargetKind::Account, one), window);
        assert_eq!(none.await.unwrap(), 0);

        let mut transaction = database.app.begin().await.unwrap();
        transaction.execute("SET LOCAL enable_seqscan = off").await.unwrap();
        let plan: Vec<String> = query_scalar(AssertSqlSafe(format!("EXPLAIN {}", audit::COUNT_ON_WITHIN)))
            .bind(Action::SignInRefused.name())
            .bind(TargetKind::Account.name())
            .bind(one)
            .bind(86_400.0_f64)
            .fetch_all(&mut *transaction)
            .await
            .unwrap();
        let plan = plan.join("\n");
        let condition =
            "Index Cond: ((action = 'account.sign_in_refused'::text) AND (at > (now() - '24:00:00'::interval)))";
        assert!(plan.contains("audit_event_action_at") && plan.contains(condition), "{plan}");
        transaction.rollback().await.unwrap();
    })
    .await;
}

#[tokio::test]
async fn the_reads_and_the_count_leave_out_the_rows_of_a_child_table_and_the_check_finds_it() {
    with_database(async |database| {
        let app = &database.app;
        let code = setup_code(app).await;
        audit::record(app, &wrong_try(code, 1)).await.unwrap();
        assert_eq!(audit::table_faults(app).await.unwrap(), Vec::<TableFault>::new());
        // The owner makes a child table, which shares the columns, with an event of its own that no
        // trigger guards.
        let mut owner = database.logged_in_as_owner().await;
        for statement in [
            "CREATE TABLE audit_event_more () INHERITS (audit_event)",
            "INSERT INTO audit_event_more (id, action, actor, way_in, request_id)
             VALUES (1000, 'setup_code.wrong_try', 'visitor', 'api', gen_random_uuid())",
        ] {
            owner.execute(statement).await.unwrap();
        }
        // A read of the table without ONLY sees the child's row.
        let all: i64 = query_scalar("SELECT count(*) FROM audit_event").fetch_one(app).await.unwrap();
        assert_eq!(all, 2);
        assert_eq!(every_event(app).await.len(), 1);
        assert_eq!(audit::count_within(app, Action::SetupCodeWrongTry, Duration::from_mins(15)).await.unwrap(), 1);
        assert_eq!(audit::table_faults(app).await.unwrap(), [TableFault::ChildTable]);
    })
    .await;
}

#[tokio::test]
async fn the_check_of_the_table_finds_each_change_that_hides_adds_or_drops_events() {
    with_database(async |database| {
        // As migrated: no fault, for the application, which reads the catalogs that the check reads.
        assert_eq!(audit::table_faults(&database.app).await.unwrap(), Vec::<TableFault>::new());
        let other_body = "CREATE OR REPLACE FUNCTION audit_event_refuse_change() RETURNS trigger LANGUAGE plpgsql
                          SET search_path = pg_catalog AS $$ BEGIN RETURN NULL; END $$";
        let cases: [(&[&str], TableFault); 16] = [
            (&["ALTER TABLE audit_event ENABLE ROW LEVEL SECURITY"], TableFault::RowSecurity),
            (&["ALTER TABLE audit_event FORCE ROW LEVEL SECURITY"], TableFault::RowSecurity),
            (&["CREATE POLICY see_none ON audit_event FOR SELECT USING (false)"], TableFault::RowSecurity),
            (&["CREATE RULE drop_new AS ON INSERT TO audit_event DO INSTEAD NOTHING"], TableFault::Rule),
            (&["CREATE TABLE audit_event_more () INHERITS (audit_event)"], TableFault::ChildTable),
            (&["ALTER TABLE audit_event SET UNLOGGED"], TableFault::Unlogged),
            (&["ALTER TABLE audit_event DISABLE TRIGGER audit_event_refuse_update"], TableFault::Triggers),
            (&["ALTER TABLE audit_event ENABLE TRIGGER audit_event_refuse_delete"], TableFault::Triggers),
            (&["ALTER TABLE audit_event ENABLE REPLICA TRIGGER audit_event_refuse_truncate"], TableFault::Triggers),
            (&["DROP TRIGGER audit_event_refuse_truncate ON audit_event"], TableFault::Triggers),
            (
                &[
                    "CREATE TRIGGER audit_event_extra BEFORE INSERT ON audit_event FOR EACH ROW EXECUTE FUNCTION audit_event_refuse_change()",
                    "ALTER TABLE audit_event ENABLE ALWAYS TRIGGER audit_event_extra",
                ],
                TableFault::Triggers,
            ),
            (
                &[
                    "DROP TRIGGER audit_event_refuse_update ON audit_event",
                    "CREATE TRIGGER audit_event_refuse_update BEFORE UPDATE ON audit_event FOR EACH ROW WHEN (false) EXECUTE FUNCTION audit_event_refuse_change()",
                    "ALTER TABLE audit_event ENABLE ALWAYS TRIGGER audit_event_refuse_update",
                ],
                TableFault::Triggers,
            ),
            (
                &[
                    "DROP TRIGGER audit_event_refuse_update ON audit_event",
                    "CREATE TRIGGER audit_event_refuse_update BEFORE UPDATE OF flagged ON audit_event FOR EACH ROW EXECUTE FUNCTION audit_event_refuse_change()",
                    "ALTER TABLE audit_event ENABLE ALWAYS TRIGGER audit_event_refuse_update",
                ],
                TableFault::Triggers,
            ),
            (&[other_body], TableFault::Function),
            (&["ALTER FUNCTION audit_event_refuse_change() SECURITY DEFINER"], TableFault::Function),
            (&["ALTER FUNCTION audit_event_refuse_change() RESET search_path"], TableFault::Function),
        ];
        let mut owner = database.logged_in_as_owner().await;
        for (statements, fault) in cases {
            // Each change in a transaction of its own, checked inside it, and undone.
            let mut transaction = owner.begin().await.unwrap();
            for statement in statements {
                transaction.execute(*statement).await.unwrap();
            }
            let found = audit::table_faults(&mut *transaction).await.unwrap();
            transaction.rollback().await.unwrap();
            assert_eq!(found, [fault], "{statements:?}");
        }
        // A change that the owner keeps is found by the application too.
        owner.execute("ALTER TABLE audit_event ENABLE ROW LEVEL SECURITY").await.unwrap();
        assert_eq!(audit::table_faults(&database.app).await.unwrap(), [TableFault::RowSecurity]);
        owner.execute("ALTER TABLE audit_event DISABLE ROW LEVEL SECURITY").await.unwrap();
        assert_eq!(audit::table_faults(&database.app).await.unwrap(), Vec::<TableFault>::new());
        assert_eq!(
            TableFault::ChildTable.to_string(),
            "the audit log has a child table, whose rows a read of it can include and no trigger guards"
        );
    })
    .await;
}

#[tokio::test]
async fn a_role_is_added_the_way_the_migration_says_without_waiting_for_the_audit_log() {
    with_database(async |database| {
        let app = &database.app;
        let (ada, _) = person_with_account(app).await;
        // A request that writes an event and a grant, and has not ended: it holds both tables.
        let mut writing = app.begin().await.unwrap();
        audit::record(&mut *writing, &Event::new(Action::AccountReset, Origin::Command)).await.unwrap();
        query("INSERT INTO role_grant (person_id, role) VALUES ($1, 'org_admin')")
            .bind(ada)
            .execute(&mut *writing)
            .await
            .unwrap();
        let mut owner = database.logged_in_as_owner().await;
        owner.execute("SET lock_timeout = '2s'").await.unwrap();
        // The three statements of `migrations/0002_audit_log.sql`, in a transaction that is undone.
        let mut adding = owner.begin().await.unwrap();
        for statement in [
            "ALTER DOMAIN person_role ADD CONSTRAINT person_role_known_next CHECK (VALUE IN ('org_admin', 'auditor')) NOT VALID",
            "ALTER DOMAIN person_role DROP CONSTRAINT person_role_known",
            "ALTER DOMAIN person_role RENAME CONSTRAINT person_role_known_next TO person_role_known",
        ] {
            adding.execute(statement).await.unwrap();
        }
        // The new role is known, and the rule keeps its name.
        query("SELECT 'auditor'::person_role").execute(&mut *adding).await.unwrap();
        assert_breaks(query("SELECT 'nobody'::person_role").execute(&mut *adding).await, CHECK, "person_role_known");
        adding.rollback().await.unwrap();
        // The other way waits for every request that writes the audit log.
        owner.execute("SET lock_timeout = '200ms'").await.unwrap();
        let mut adding = owner.begin().await.unwrap();
        let waited = adding
            .execute("ALTER DOMAIN person_role ADD CONSTRAINT person_role_known_next CHECK (VALUE IN ('org_admin', 'auditor'))")
            .await
            .expect_err("a rule that checks the rows waits for the lock of the tables");
        adding.rollback().await.unwrap();
        assert_eq!(waited.as_database_error().and_then(sqlx::error::DatabaseError::code).as_deref(), Some(LOCK_NOT_AVAILABLE));
        writing.commit().await.unwrap();
    })
    .await;
}

#[tokio::test]
async fn an_event_that_this_program_does_not_write_is_given_as_unreadable_with_its_id_and_the_read_goes_on() {
    with_database(async |database| {
        let app = &database.app;
        let first = audit::record(app, &Event::new(Action::InstallClaimed, Origin::Command)).await.unwrap();
        // Two events of a form that the database takes and this program does not write: an action
        // and a kind of target that it does not know.
        let mut strangers = Vec::new();
        for statement in [
            "INSERT INTO audit_event (action, actor, way_in) VALUES ('install.renamed', 'server', 'command') RETURNING id",
            "INSERT INTO audit_event (action, actor, way_in, target_kind, target_id)
             VALUES ('install.claimed', 'server', 'command', 'unit', gen_random_uuid()) RETURNING id",
        ] {
            strangers.push(query_scalar::<_, i64>(statement).fetch_one(app).await.unwrap());
        }
        let last = audit::record(app, &Event::new(Action::AccountReset, Origin::Command)).await.unwrap();

        let read = audit::read_after(app, None, 10).await.unwrap();
        assert_eq!(read.len(), 4);
        let mut read = read.into_iter();
        assert_eq!(read.next().map(|one| one.map(|recorded| recorded.id)), Some(Ok(first)));
        for (stranger, why) in strangers
            .iter()
            .zip(["its action is not one this program knows", "its target is of a kind this program does not know"])
        {
            let unreadable = read.next().unwrap().unwrap_err();
            assert_eq!((unreadable.id.get(), unreadable.why), (*stranger, why));
            assert_eq!(unreadable.to_string(), format!("the audit event {stranger} cannot be read: {why}"));
            // A reader steps past it by its id.
            let after = audit::read_after(app, Some(unreadable.id), 10).await.unwrap();
            assert_eq!(after.last().map(|one| one.as_ref().map(|recorded| recorded.id).ok()), Some(Some(last)));
        }
        assert_eq!(read.next().map(|one| one.map(|recorded| recorded.id)), Some(Ok(last)));
    })
    .await;
}

#[tokio::test]
async fn recording_reading_and_counting_events_logs_none_of_their_values() {
    with_database(async |database| {
        let app = &database.app;
        let (ada, _) = person_with_account(app).await;
        let lines = keep_the_lines_of_this_thread();
        let request_id = request(0x7e57);
        let origin =
            Origin::Api { request_id, caller: Caller::Person { id: ada, acting_as: Some(PersonRole::OrgAdmin) } };
        let event = Event::new(Action::SettingChanged, origin)
            .with_details(Details::new().fact(OUTCOME, Value::Word(WORD_FOR_THE_LOG)));
        audit::record(app, &event).await.unwrap();
        audit::read_after(app, None, 10).await.unwrap();
        audit::count_within(app, Action::SettingChanged, Duration::from_secs(60)).await.unwrap();
        audit::table_faults(app).await.unwrap();
        let text = lines.text();
        // The capture sees the statements that sqlx logs.
        for statement in
            ["INSERT INTO audit_event", "SELECT id, (extract(epoch", "SELECT count(*) FROM ONLY audit_event"]
        {
            assert!(text.contains(statement), "{statement}: {text}");
        }
        for value in
            [request_id.to_string(), ada.to_string(), WORD_FOR_THE_LOG.as_str().to_owned(), "org_admin".to_owned()]
        {
            assert!(!text.contains(&value), "{value}: {text}");
        }
    })
    .await;
}

#[tokio::test]
async fn a_database_with_events_of_the_first_migration_migrates_and_keeps_them_as_they_were_written() {
    with_database_without_migrations(async |database| {
        // Migration 1 alone, as the program of step A4 ran it.
        let mut owner = database.logged_in_as_owner().await;
        let first = Migration::new(
            1,
            "install and claim".into(),
            MigrationType::Simple,
            include_str!("../../migrations/0001_install_and_claim.sql").into_sql_str(),
            false,
        );
        Migrator::with_migrations(vec![first]).run(&mut owner).await.unwrap();

        // Events of the first migration's form, as the application could write them then: no way
        // in, no request id and no role, details that the first migration did not shape, and an
        // action that is now always flagged, not flagged.
        let app = &database.app;
        let (ada, account) = person_with_account(app).await;
        let code = setup_code(app).await;
        query("INSERT INTO role_grant (person_id, role) VALUES ($1, 'org_admin')").bind(ada).execute(app).await.unwrap();
        for (statement, id) in [
            (
                "INSERT INTO audit_event (action, actor, target_kind, target_id) VALUES ('setup_code.wrong_try', 'visitor', 'setup_code', $1)",
                code,
            ),
            (
                "INSERT INTO audit_event (action, flagged, actor, person_id, details) VALUES ('account.emergency_sign_in', true, 'person', $1, '{\"with_recovery_code\": true, \"note\": \"Free words\"}')",
                ada,
            ),
            (
                "INSERT INTO audit_event (action, actor, target_kind, target_id, details) VALUES ('account.reset', 'server', 'account', $1, '{\"before\": \"free words of the first migration\"}')",
                account,
            ),
        ] {
            query(statement).bind(id).execute(app).await.unwrap();
        }
        let mut superuser = database.as_superuser().await;
        let before = stored(&mut superuser).await;
        assert_eq!(before.len(), 3);
        let files = "SELECT pg_relation_filenode('audit_event')::bigint, pg_relation_filenode('role_grant')::bigint";
        let files_before: (i64, i64) = sqlx::query_as(files).fetch_one(&mut superuser).await.unwrap();

        db::migrate(&database.login(Role::Owner)).await.unwrap();

        let versions: Vec<i64> = query_scalar("SELECT version FROM _sqlx_migrations ORDER BY version")
            .fetch_all(&mut superuser)
            .await
            .unwrap();
        assert_eq!(versions, [1, 2, 3, 4, 5, 6]);
        // The migration wrote both tables anew, as its header says.
        let files_after: (i64, i64) = sqlx::query_as(files).fetch_one(&mut superuser).await.unwrap();
        assert!(files_after.0 != files_before.0 && files_after.1 != files_before.1, "{files_before:?} {files_after:?}");
        // Each old event has what it had, and nothing in its three new columns.
        let kept: Vec<String> = query_scalar(
            "SELECT (to_jsonb(e) - 'acting_as' - 'way_in' - 'request_id')::text FROM audit_event e ORDER BY id",
        )
        .fetch_all(&mut superuser)
        .await
        .unwrap();
        assert_eq!(kept, before);
        let empty: i64 = query_scalar(
            "SELECT count(*) FROM audit_event WHERE acting_as IS NULL AND way_in IS NULL AND request_id IS NULL",
        )
        .fetch_one(&mut superuser)
        .await
        .unwrap();
        assert_eq!(empty, 3);
        // The old rows are why the rules for new events stay NOT VALID: they would fail.
        for rule in [
            "audit_event_way_in_is_given",
            "audit_event_before_and_after_have_their_shape",
            "audit_event_details_have_their_form",
            "audit_event_always_flagged_action_is_flagged",
        ] {
            let mut transaction = superuser.begin().await.unwrap();
            let validated =
                transaction.execute(AssertSqlSafe(format!("ALTER TABLE audit_event VALIDATE CONSTRAINT {rule}"))).await;
            transaction.rollback().await.unwrap();
            assert_breaks(validated, CHECK, rule);
        }
        // The grant of the role kept its role, and has the type the audit log shares.
        let role: (String, String) =
            sqlx::query_as("SELECT role, pg_typeof(role)::text FROM role_grant").fetch_one(app).await.unwrap();
        assert_eq!(role, ("org_admin".to_owned(), "person_role".to_owned()));

        // From now on the rules hold: a new event states its way in, and the old ones are kept.
        assert_breaks(
            query("INSERT INTO audit_event (action, actor) VALUES ('install.claimed', 'server')").execute(app).await,
            CHECK,
            "audit_event_way_in_is_given",
        );
        let mut owner = database.logged_in_as_owner().await;
        assert_breaks(owner.execute("UPDATE audit_event SET way_in = 'api'").await, CHECK, KEPT);
        // This program reads no event that has no way in, and says so for each, by its id.
        let id = audit::record(app, &wrong_try(code, 1)).await.unwrap();
        let read = audit::read_after(app, None, 10).await.unwrap();
        let unreadable: Vec<&'static str> =
            read.iter().filter_map(|one| one.as_ref().err()).map(|unreadable| unreadable.why).collect();
        assert_eq!(unreadable, ["it was written before the way in of an event was recorded"; 3]);
        assert_eq!(read.last().map(|one| one.as_ref().map(|recorded| recorded.id).ok()), Some(Some(id)));
        // The rights are those of a database that was made with both migrations, and the table is
        // as migrated.
        assert_eq!(rights(&mut superuser).await, crate::rights::expected());
        assert_eq!(audit::table_faults(app).await.unwrap(), Vec::<TableFault>::new());
    })
    .await;
}
