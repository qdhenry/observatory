//! The triggers of the schema fire ALWAYS: also in a session whose `session_replication_role` is
//! `replica`, the setting with which a superuser turns ordinary triggers off for a session. What
//! that setting still turns off, the foreign keys, and who may set it.

use sqlx::postgres::PgConnection;
use sqlx::types::Uuid;
use sqlx::{Connection, Executor, query, query_scalar};

use crate::support::{
    ARGON2ID, CHECK, UNIQUE, assert_breaks, assert_no_right, person_with_account, setup_code, with_database,
};

/// The SHA-256 digest of a token, as the tables store it.
fn digest(seed: u8) -> Vec<u8> {
    vec![seed; 32]
}

/// Every trigger of the schemas that are not PostgreSQL's own, and every rule but the one that
/// makes a view, that does not fire ALWAYS: `<table>.<name> <how it fires>`, sorted. A trigger
/// that PostgreSQL makes for a foreign key is left out, because no migration can change it.
async fn not_always(connection: &mut PgConnection) -> Vec<String> {
    query_scalar(
        "WITH schema AS (
             SELECT oid FROM pg_namespace
             WHERE nspname NOT IN ('pg_catalog', 'information_schema') AND nspname !~ '^pg_toast' AND nspname !~ '^pg_temp'
         )
         SELECT 'trigger ' || c.relname || '.' || t.tgname || ' ' || t.tgenabled::text
         FROM pg_trigger t JOIN pg_class c ON c.oid = t.tgrelid JOIN schema s ON s.oid = c.relnamespace
         WHERE NOT t.tgisinternal AND t.tgenabled <> 'A'
         UNION ALL
         SELECT 'rule ' || c.relname || '.' || r.rulename || ' ' || r.ev_enabled::text
         FROM pg_rewrite r JOIN pg_class c ON c.oid = r.ev_class JOIN schema s ON s.oid = c.relnamespace
         WHERE r.rulename <> '_RETURN' AND r.ev_enabled <> 'A'
         ORDER BY 1",
    )
    .fetch_all(connection)
    .await
    .expect("the catalog is read")
}

#[tokio::test]
async fn every_trigger_and_rule_of_the_schema_fires_always() {
    with_database(async |database| {
        let mut superuser = database.as_superuser().await;
        assert_eq!(not_always(&mut superuser).await, Vec::<String>::new());
        let triggers: i64 = query_scalar("SELECT count(*) FROM pg_trigger WHERE NOT tgisinternal")
            .fetch_one(&mut superuser)
            .await
            .unwrap();
        assert_eq!(triggers, 7, "the schema has its triggers");
        // A later migration that makes an ordinary trigger or rule, and forgets to make it ALWAYS,
        // fails this test.
        let mut owner = database.as_owner().await;
        let mut transaction = owner.begin().await.unwrap();
        for statement in [
            "CREATE TRIGGER later BEFORE UPDATE ON person FOR EACH ROW EXECUTE FUNCTION setup_code_change()",
            "CREATE RULE later AS ON UPDATE TO organisation DO ALSO NOTHING",
        ] {
            transaction.execute(statement).await.unwrap();
        }
        let found = not_always(&mut transaction).await;
        transaction.rollback().await.unwrap();
        assert_eq!(found, ["rule organisation.later O", "trigger person.later O"]);
    })
    .await;
}

#[tokio::test]
async fn the_rules_that_the_triggers_keep_hold_when_a_superuser_turns_ordinary_triggers_off() {
    with_database(async |database| {
        let app = &database.app;
        let (_, account) = person_with_account(app).await;
        let code = setup_code(app).await;
        // A session last used 13 hours ago, which has ended; the owner writes it, as the
        // application names no time.
        let mut owner = database.as_owner().await;
        let ended: Uuid = query_scalar(
            "INSERT INTO session (account_id, token_hash, started_at, last_used_at, expires_at)
             VALUES ($1, $2, now() - interval '13 hours', now() - interval '13 hours', now() + interval '155 hours')
             RETURNING id",
        )
        .bind(account)
        .bind(digest(7))
        .fetch_one(&mut owner)
        .await
        .unwrap();
        // A recovery code that is used.
        let used: Uuid = query_scalar("INSERT INTO recovery_code (account_id, code_hash) VALUES ($1, $2) RETURNING id")
            .bind(account)
            .bind(ARGON2ID)
            .fetch_one(app)
            .await
            .unwrap();
        query("UPDATE recovery_code SET used_at = now() WHERE id = $1").bind(used).execute(app).await.unwrap();

        let mut superuser = database.as_superuser().await;
        superuser.execute("SET session_replication_role = replica").await.unwrap();
        // Each change passes every check of its table, so only the trigger can refuse it.
        for (statement, id, rule) in [
            (
                "UPDATE setup_code SET wrong_tries = wrong_tries + 2 WHERE id = $1",
                code,
                "setup_code_wrong_tries_only_rise",
            ),
            ("UPDATE session SET last_used_at = now() WHERE id = $1", ended, "session_has_ended"),
            ("UPDATE recovery_code SET used_at = NULL WHERE id = $1", used, "recovery_code_used_for_good"),
        ] {
            assert_breaks(query(statement).bind(id).execute(&mut superuser).await, CHECK, rule);
        }
    })
    .await;
}

#[tokio::test]
async fn replica_turns_off_the_foreign_keys_and_nothing_else_and_only_a_superuser_may_set_it() {
    with_database(async |database| {
        let app = &database.app;
        person_with_account(app).await;
        // Neither role of Observatory may set it.
        let mut owner = database.logged_in_as_owner().await;
        let statement = "SET session_replication_role = replica";
        assert_no_right(owner.execute(statement).await, statement);
        assert_no_right(app.execute(statement).await, statement);

        let mut superuser = database.as_superuser().await;
        superuser.execute(statement).await.unwrap();
        // A foreign key is kept by triggers that PostgreSQL makes, and `replica` skips them: rows
        // that point at nothing go in, and a row that others point at goes out. None of it is saved.
        let mut transaction = superuser.begin().await.unwrap();
        for statement in [
            "INSERT INTO audit_event (action, actor, person_id, way_in, request_id)
             VALUES ('install.claimed', 'person', gen_random_uuid(), 'api', gen_random_uuid())",
            "INSERT INTO session (account_id, token_hash) VALUES (gen_random_uuid(), '\\x0000000000000000000000000000000000000000000000000000000000000000')",
            // The person's account points at the person.
            "DELETE FROM person",
        ] {
            transaction.execute(statement).await.unwrap();
        }
        transaction.rollback().await.unwrap();
        // A check, a rule of a domain and a unique index are no triggers, and still hold.
        assert_breaks(
            query("INSERT INTO setup_code (code_hash) VALUES ('K7QM-4XPA')").execute(&mut superuser).await,
            CHECK,
            "setup_code_hash_is_argon2id",
        );
        assert_breaks(
            query("INSERT INTO role_grant (person_id, role) SELECT id, 'auditor' FROM person").execute(&mut superuser).await,
            CHECK,
            "person_role_known",
        );
        assert_breaks(
            query("INSERT INTO organisation (name) VALUES ('Southwind')").execute(&mut superuser).await,
            UNIQUE,
            "organisation_one_per_install",
        );
        let set: String = query_scalar("SELECT current_setting('session_replication_role')")
            .fetch_one(&mut superuser)
            .await
            .unwrap();
        assert_eq!(set, "replica");
    })
    .await;
}
