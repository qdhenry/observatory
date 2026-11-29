//! The steps around the tables: preparing the roles and the database, running the migrations,
//! and connecting. Each may run again, each refuses the wrong role and the wrong database, and no
//! password reaches PostgreSQL.

use std::cell::RefCell;
use std::io;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use observatory_server::db::{self, DbError, Login, PREPARE_LOCK, Password, QUIET_SETTINGS, Role};
use observatory_server::logging;
use observatory_server::settings::LogLevel;
use sqlx::migrate::MigrateError;
use sqlx::{AssertSqlSafe, Connection, Executor, Row, query, query_scalar};

use crate::support::{
    MISSING, TestDatabase, fresh_role_name, objects, rights, url_from, with_database, with_database_alone,
    with_database_without_migrations,
};

/// What a migrated database looks like to the superuser: its rights, its objects and the
/// versions of the migrations that ran.
async fn snapshot(database: &TestDatabase) -> (Vec<String>, Vec<String>, Vec<i64>) {
    let mut superuser = database.as_superuser().await;
    let versions = query_scalar("SELECT version FROM _sqlx_migrations ORDER BY version")
        .fetch_all(&mut superuser)
        .await
        .expect("the record of the migrations is read");
    (rights(&mut superuser).await, objects(&mut superuser).await, versions)
}

/// Prepares the roles and the database of the test again, as every test did at its start.
async fn prepare_again(database: &TestDatabase) -> Result<(), DbError> {
    db::prepare(&database.superuser(), database.name(), database.password(Role::Owner), database.password(Role::App))
        .await
}

/// Runs each statement in `connection`, which must take them all.
async fn run_all(connection: &mut sqlx::PgConnection, statements: &[String]) {
    for statement in statements {
        let done = connection.execute(AssertSqlSafe(statement.clone())).await;
        assert!(done.is_ok(), "{statement}: {done:?}");
    }
}

#[tokio::test]
async fn a_second_run_of_the_migrations_changes_nothing() {
    with_database_without_migrations(async |database| {
        let owner = database.login(Role::Owner);
        db::migrate(&owner).await.unwrap();
        let first = snapshot(database).await;
        assert_eq!(first.2, [1]);
        db::migrate(&owner).await.unwrap();
        assert_eq!(snapshot(database).await, first);
        // The migration that makes the one row of `setting` ran once.
        assert_eq!(query_scalar::<_, i64>("SELECT count(*) FROM setting").fetch_one(&database.app).await.unwrap(), 1);
    })
    .await;
}

#[tokio::test]
async fn a_second_preparation_changes_nothing_and_both_roles_still_log_in() {
    with_database(async |database| {
        let before = snapshot(database).await;
        prepare_again(database).await.unwrap();
        assert_eq!(snapshot(database).await, before);
        db::migrate(&database.login(Role::Owner)).await.unwrap();
        let app = db::connect(&database.login(Role::App), 1).await.unwrap();
        assert_eq!(
            query_scalar::<_, String>("SELECT current_user::text").fetch_one(&app).await.unwrap(),
            "observatory_app"
        );
        app.close().await;
    })
    .await;
}

#[tokio::test]
async fn preparations_at_the_same_moment_all_succeed() {
    with_database(async |database| {
        // Six at once: three for one new database, three for a database each. They make or change
        // the same two roles, and three of them make the same database.
        let shared = database.another_database();
        let names = [
            shared.clone(),
            shared.clone(),
            shared,
            database.another_database(),
            database.another_database(),
            database.another_database(),
        ];
        let mut tasks = Vec::new();
        for name in names {
            let superuser = database.superuser();
            let owner = database.password(Role::Owner).clone();
            let app = database.password(Role::App).clone();
            tasks.push(tokio::spawn(async move { db::prepare(&superuser, &name, &owner, &app).await }));
        }
        for task in tasks {
            task.await.unwrap().unwrap();
        }
        // The roles still have the passwords that every test gives them.
        db::connect(&database.login(Role::App), 1).await.unwrap().close().await;
    })
    .await;
}

#[tokio::test]
async fn the_migrations_refuse_every_role_but_the_owner() {
    with_database_without_migrations(async |database| {
        let refused = db::migrate(&database.login(Role::App)).await.unwrap_err();
        assert!(
            matches!(&refused, DbError::WrongRole { needed: Role::Owner, found, .. } if found == "observatory_app"),
            "{refused:?}"
        );
        assert_eq!(
            refused.to_string(),
            "running the migrations needs the role observatory_owner, and the login is observatory_app"
        );
        // Nothing ran: the table of the migrations does not exist yet.
        let mut superuser = database.as_superuser().await;
        let exists: bool =
            query_scalar("SELECT to_regclass('_sqlx_migrations') IS NOT NULL").fetch_one(&mut superuser).await.unwrap();
        assert!(!exists);
    })
    .await;
}

#[tokio::test]
async fn the_pool_of_the_server_refuses_every_role_but_the_application() {
    with_database(async |database| {
        let refused = db::connect(&database.login(Role::Owner), 1).await.unwrap_err();
        assert!(
            matches!(&refused, DbError::WrongRole { needed: Role::App, found, .. } if found == "observatory_owner"),
            "{refused:?}"
        );
    })
    .await;
}

#[tokio::test]
async fn only_a_superuser_in_the_database_postgres_may_prepare() {
    with_database(async |database| {
        let (owner, app) = (database.password(Role::Owner), database.password(Role::App));
        let refused = db::prepare(&database.login(Role::Owner), database.name(), owner, app).await.unwrap_err();
        assert!(matches!(&refused, DbError::NotSuperuser { user } if user == "observatory_owner"), "{refused:?}");

        // The lock of the preparation is held in `postgres`, so a preparation from another
        // database would not wait for the others.
        let refused =
            db::prepare(&database.superuser_in(database.name().as_str()), database.name(), owner, app).await.unwrap_err();
        assert!(
            matches!(&refused, DbError::NotTheMaintenanceDatabase { database: found } if found == database.name().as_str()),
            "{refused:?}"
        );
        assert_eq!(
            refused.to_string(),
            format!(
                "the preparation must log in to the database postgres, and the login is to the database {}",
                database.name().as_str()
            )
        );
    })
    .await;
}

#[tokio::test]
async fn a_preparation_waits_for_the_lock_no_longer_than_it_was_told() {
    with_database(async |database| {
        let (owner, app) = (database.password(Role::Owner), database.password(Role::App));
        let mut holder = database.as_superuser_in("postgres").await;
        query("SELECT pg_advisory_lock($1)").bind(PREPARE_LOCK).execute(&mut holder).await.unwrap();
        let started = std::time::Instant::now();
        let refused =
            db::prepare_waiting(&database.superuser(), database.name(), owner, app, Duration::from_millis(200))
                .await
                .unwrap_err();
        let waited = started.elapsed();
        query("SELECT pg_advisory_unlock($1)").bind(PREPARE_LOCK).execute(&mut holder).await.unwrap();
        assert!(matches!(refused, DbError::Busy { .. }), "{refused:?}");
        assert_eq!(
            refused.to_string(),
            "another preparation of the database held its lock for longer than 200 milliseconds"
        );
        assert!(waited >= Duration::from_millis(200) && waited < Duration::from_secs(5), "{waited:?}");
        // Once the lock is free, the preparation goes through.
        prepare_again(database).await.unwrap();
    })
    .await;
}

#[tokio::test]
async fn a_database_that_belongs_to_another_role_is_refused() {
    with_database(async |database| {
        let name = database.another_database();
        let mut superuser = database.as_superuser().await;
        superuser.execute(AssertSqlSafe(format!("CREATE DATABASE \"{}\"", name.as_str()))).await.unwrap();
        let refused =
            db::prepare(&database.superuser(), &name, database.password(Role::Owner), database.password(Role::App))
                .await
                .unwrap_err();
        let superuser_name: String = query_scalar("SELECT current_user::text").fetch_one(&mut superuser).await.unwrap();
        assert!(
            matches!(&refused, DbError::NotOurs { database, owner } if database == name.as_str() && *owner == superuser_name),
            "{refused:?}"
        );
    })
    .await;
}

#[tokio::test]
async fn a_database_with_another_locale_is_refused() {
    with_database(async |database| {
        let mut superuser = database.as_superuser().await;
        // The built-in locale with the locale of the operating system that the image chose, and
        // the locale of the C library alone.
        for (clauses, says) in [
            ("LOCALE_PROVIDER builtin BUILTIN_LOCALE 'C.UTF-8'", "the built-in locale provider"),
            ("LOCALE_PROVIDER libc LOCALE 'C'", "the libc locale provider"),
        ] {
            let name = database.another_database();
            superuser
                .execute(AssertSqlSafe(format!(
                    "CREATE DATABASE \"{}\" OWNER observatory_owner TEMPLATE template0 ENCODING 'UTF8' {clauses}",
                    name.as_str()
                )))
                .await
                .unwrap();
            let refused =
                db::prepare(&database.superuser(), &name, database.password(Role::Owner), database.password(Role::App))
                    .await
                    .unwrap_err();
            assert!(matches!(&refused, DbError::WrongLocale { .. }), "{refused:?}");
            let sentence = refused.to_string();
            assert!(sentence.contains(says) && sentence.contains("Observatory needs the encoding UTF8"), "{sentence}");
        }
    })
    .await;
}

#[tokio::test]
async fn the_database_is_utf8_with_the_builtin_locale_and_c_for_the_operating_system() {
    with_database(async |database| {
        let mut superuser = database.as_superuser().await;
        let row = query(
            "SELECT pg_encoding_to_char(encoding) AS encoding, datlocprovider::text AS provider, datlocale AS locale,
                    datcollate AS collate, datctype AS ctype
             FROM pg_database WHERE datname = current_database()",
        )
        .fetch_one(&mut superuser)
        .await
        .unwrap();
        assert_eq!(row.get::<String, _>("encoding"), "UTF8");
        // `b` is the builtin provider: PostgreSQL's own rules, not those of the operating system.
        assert_eq!(row.get::<String, _>("provider"), "b");
        assert_eq!(row.get::<Option<String>, _>("locale").as_deref(), Some("C.UTF-8"));
        assert_eq!(row.get::<String, _>("collate"), "C");
        assert_eq!(row.get::<String, _>("ctype"), "C");
    })
    .await;
}

#[tokio::test]
async fn a_schema_public_of_the_old_kind_stops_the_first_migration() {
    with_database_without_migrations(async |database| {
        // As PostgreSQL 14 and before made it, and a restored database can have it.
        let mut superuser = database.as_superuser().await;
        run_all(
            &mut superuser,
            &[
                "ALTER SCHEMA public OWNER TO CURRENT_USER".to_owned(),
                "GRANT CREATE, USAGE ON SCHEMA public TO PUBLIC".to_owned(),
            ],
        )
        .await;
        let refused = db::migrate(&database.login(Role::Owner)).await.unwrap_err();
        let sentence = refused.to_string();
        assert!(matches!(refused, DbError::Migrate(MigrateError::ExecuteMigration(_, 1))), "{sentence}");
        assert!(sentence.contains("belongs to") && sentence.contains("not to pg_database_owner"), "{sentence}");
        // The migration left nothing behind.
        let made: bool = query_scalar("SELECT to_regclass('public.organisation') IS NOT NULL")
            .fetch_one(&mut superuser)
            .await
            .unwrap();
        assert!(!made);
    })
    .await;
}

#[tokio::test]
async fn a_right_that_another_role_passed_on_to_every_role_stops_the_first_migration() {
    with_database_without_migrations(async |database| {
        // A role that was given the right with the right to grant it, and passed it on. The
        // owner's revoke does not reach that grant.
        let mut superuser = database.as_superuser().await;
        for (right, says) in [
            ("CREATE ON SCHEMA public".to_owned(), "every role may still use or make objects in the schema public"),
            (
                format!("TEMPORARY ON DATABASE \"{}\"", database.name().as_str()),
                "every role may still connect to the database",
            ),
        ] {
            let other = fresh_role_name();
            run_all(
                &mut superuser,
                &[
                    format!("CREATE ROLE {} NOLOGIN", other.as_str()),
                    format!("GRANT {right} TO {} WITH GRANT OPTION", other.as_str()),
                    format!("SET ROLE {}", other.as_str()),
                    format!("GRANT {right} TO PUBLIC"),
                    "RESET ROLE".to_owned(),
                ],
            )
            .await;
            let refused = db::migrate(&database.login(Role::Owner)).await.unwrap_err();
            let sentence = refused.to_string();
            assert!(sentence.contains(says), "{sentence}");
            run_all(&mut superuser, &[format!("REVOKE {right} FROM {} CASCADE", other.as_str())]).await;
        }
        // With the rights taken back, the migration goes through.
        db::migrate(&database.login(Role::Owner)).await.unwrap();
    })
    .await;
}

#[tokio::test]
async fn the_passwords_reach_postgresql_only_as_verifiers() {
    with_database(async |database| {
        let settings = [("scram_iterations", "4097")];
        // The control: a password sent as text, in a session with these settings, is hashed by
        // PostgreSQL itself, with 4097 rounds.
        let mut session = database.as_superuser_with(&settings).await;
        let mut transaction = session.begin().await.unwrap();
        let probe = fresh_role_name();
        transaction
            .execute(AssertSqlSafe(format!(
                "CREATE ROLE {} PASSWORD 'a-password-sent-as-text-a-password-sent-as-text'",
                probe.as_str()
            )))
            .await
            .unwrap();
        let hashed_by_postgresql: String = query_scalar("SELECT rolpassword FROM pg_authid WHERE rolname = $1")
            .bind(probe.as_str())
            .fetch_one(&mut *transaction)
            .await
            .unwrap();
        transaction.rollback().await.unwrap();
        assert!(hashed_by_postgresql.starts_with("SCRAM-SHA-256$4097:"), "{hashed_by_postgresql}");

        // A preparation from a session with the same settings stores verifiers of 4096 rounds:
        // they were made by `prepare`, which sent no password.
        db::prepare(
            &database.superuser_with(&settings),
            database.name(),
            database.password(Role::Owner),
            database.password(Role::App),
        )
        .await
        .unwrap();
        let mut superuser = database.as_superuser().await;
        for role in [Role::Owner, Role::App] {
            let stored: String = query_scalar("SELECT rolpassword FROM pg_authid WHERE rolname = $1")
                .bind(role.name())
                .fetch_one(&mut superuser)
                .await
                .unwrap();
            assert!(stored.starts_with("SCRAM-SHA-256$4096:"), "{stored}");
            // Neither the password nor a long part of it.
            let password = database.password_text(role);
            for part in password.as_bytes().chunks(16) {
                assert!(!stored.contains(std::str::from_utf8(part).unwrap()), "{stored}");
            }
        }
        // The roles log in with their passwords, so the verifiers are right.
        db::connect(&database.login(Role::App), 1).await.unwrap().close().await;
        db::migrate(&database.login(Role::Owner)).await.unwrap();
    })
    .await;
}

/// The settings of PostgreSQL whose names start with `log_`, `debug_` or `track_`, and that
/// cannot show the text of a statement of the preparation, whatever their value, once the
/// session has [`QUIET_SETTINGS`]. `log_min_error_statement` at `panic` keeps the statement out of
/// every message that would carry it, such as the one of `log_temp_files`.
const CANNOT_SHOW_A_STATEMENT: [&str; 37] = [
    "debug_assertions",
    "debug_discard_caches",
    "debug_exec_backend",
    "debug_io_direct",
    "debug_logical_replication_streaming",
    "debug_parallel_query",
    "debug_pretty_print",
    "log_autoanalyze_min_duration",
    "log_autovacuum_min_duration",
    "log_checkpoints",
    "log_connections",
    "log_destination",
    "log_directory",
    "log_disconnections",
    "log_error_verbosity",
    "log_file_mode",
    "log_filename",
    "log_hostname",
    "log_line_prefix",
    "log_min_messages",
    "log_parameter_max_length",
    "log_parameter_max_length_on_error",
    "log_recovery_conflict_waits",
    "log_replication_commands",
    "log_rotation_age",
    "log_rotation_size",
    "log_startup_progress_interval",
    "log_temp_files",
    "log_timezone",
    "log_truncate_on_rotation",
    "track_activity_query_size",
    "track_commit_timestamp",
    "track_cost_delay_timing",
    "track_counts",
    "track_functions",
    "track_io_timing",
    "track_wal_io_timing",
];

#[tokio::test]
async fn the_preparation_quiets_every_setting_of_postgresql_that_could_show_its_statements() {
    with_database(async |database| {
        let mut superuser = database.as_superuser_in("postgres").await;
        let names: Vec<String> =
            query_scalar("SELECT name FROM pg_settings WHERE name ~ '^(log_|debug_|track_)' ORDER BY name")
                .fetch_all(&mut superuser)
                .await
                .unwrap();
        // A setting that this version of PostgreSQL has, and that neither list names, is one that
        // somebody must sort: does it show statements?
        let unsorted: Vec<&String> = names
            .iter()
            .filter(|name| {
                !QUIET_SETTINGS.iter().any(|(quiet, _)| quiet == name)
                    && !CANNOT_SHOW_A_STATEMENT.contains(&name.as_str())
            })
            .collect();
        assert!(unsorted.is_empty(), "sort these settings of PostgreSQL into one of the two lists: {unsorted:?}");
        // Each quiet setting is one that this version knows, or an extension's that it may load,
        // and PostgreSQL takes its value for the whole session.
        for (name, value) in QUIET_SETTINGS {
            assert!(
                names.iter().any(|known| known == name) || name.contains('.'),
                "{name} is no setting of PostgreSQL"
            );
            let set: String = query_scalar("SELECT set_config($1, $2, false)")
                .bind(name)
                .bind(value)
                .fetch_one(&mut superuser)
                .await
                .unwrap();
            let after_a_transaction: String = {
                let mut transaction = superuser.begin().await.unwrap();
                let shown =
                    query_scalar("SELECT current_setting($1)").bind(name).fetch_one(&mut *transaction).await.unwrap();
                transaction.commit().await.unwrap();
                shown
            };
            assert_eq!((set.as_str(), after_a_transaction.as_str()), (value, value), "{name}");
        }
    })
    .await;
}

/// The log lines that one thread wrote.
#[derive(Clone, Default)]
struct Lines(Arc<Mutex<Vec<u8>>>);

impl Lines {
    fn text(&self) -> String {
        String::from_utf8(self.0.lock().expect("the lock is not poisoned").clone()).expect("log lines are UTF-8")
    }
}

thread_local! {
    /// The lines of this thread, once its test asked to keep them.
    static KEPT: RefCell<Option<Lines>> = const { RefCell::new(None) };
}

/// The log writer of the whole test program. It keeps a line for the thread that wrote it,
/// when the test on that thread asked, and drops every other line.
struct ThisThread;

impl io::Write for ThisThread {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        KEPT.with_borrow(|kept| {
            if let Some(lines) = kept {
                lines.0.lock().map_err(|_| io::Error::other("the lock is poisoned"))?.extend_from_slice(buffer);
            }
            Ok(buffer.len())
        })
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Keeps the log lines that this thread writes from now on, in the server's own format at its
/// most detailed level. `#[tokio::test]` runs a test and its tasks on one thread.
///
/// The subscriber is the global default of the test program, made once. A subscriber for one
/// thread alone would miss lines: `tracing` remembers for each line in the code whether anyone
/// listens, and while there is one subscriber it asks the thread that reaches the line first.
/// The threads of the other tests have none, so they would answer no for lines of `sqlx` that
/// they reach before this test does.
fn keep_the_lines_of_this_thread() -> Lines {
    static SUBSCRIBER: OnceLock<()> = OnceLock::new();
    SUBSCRIBER.get_or_init(|| {
        tracing::subscriber::set_global_default(logging::subscriber(LogLevel::Trace, || ThisThread))
            .expect("nothing else makes a global subscriber in the database tests");
    });
    let lines = Lines::default();
    KEPT.set(Some(lines.clone()));
    lines
}

#[tokio::test]
async fn no_log_line_of_the_server_holds_a_statement_with_a_verifier() {
    with_database(async |database| {
        let lines = keep_the_lines_of_this_thread();
        prepare_again(database).await.unwrap();
        let while_preparing = lines.text();
        for secret in ["SCRAM-SHA-256", "PASSWORD", "ROLE observatory"] {
            assert!(!while_preparing.contains(secret), "{while_preparing}");
        }

        // The capture does see the statements that sqlx logs: the pool's check of its role is one.
        db::connect(&database.login(Role::App), 1).await.unwrap().close().await;
        let all = lines.text();
        assert!(all.contains(r#""summary":"SELECT current_user::text, rolsuper,"#), "{all}");
        for role in [Role::Owner, Role::App] {
            assert!(!all.contains(&database.password_text(role)), "{all}");
        }
    })
    .await;
}

#[tokio::test]
async fn a_wrong_password_is_refused_and_not_repeated() {
    with_database(async |database| {
        let wrong = Password::new("wrong-wrong-wrong-wrong-wrong-wrong".to_owned()).unwrap();
        let login = Login::new(database.server(), database.name(), Role::App, &wrong);
        let refused = db::connect(&login, 1).await.unwrap_err();
        let sentence = refused.to_string();
        assert!(matches!(refused, DbError::Connect { .. }), "{sentence}");
        assert!(sentence.starts_with("cannot log in to the database as observatory_app: "), "{sentence}");
        assert!(!sentence.contains("wrong-wrong"), "{sentence}");
    })
    .await;
}

#[tokio::test]
async fn a_migration_that_changed_after_it_ran_is_refused() {
    with_database(async |database| {
        let mut owner = database.as_owner().await;
        owner.execute("UPDATE _sqlx_migrations SET checksum = '\\x00' WHERE version = 1").await.unwrap();
        let refused = db::migrate(&database.login(Role::Owner)).await.unwrap_err();
        assert!(matches!(refused, DbError::Migrate(MigrateError::VersionMismatch(1))), "{refused:?}");
    })
    .await;
}

#[tokio::test]
async fn a_database_with_a_migration_this_program_does_not_know_is_refused() {
    with_database(async |database| {
        // As after a downgrade: a newer program ran migration 9999.
        let mut owner = database.as_owner().await;
        owner
            .execute(
                "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time)
                 VALUES (9999, 'from a newer program', true, '\\x00', 1)",
            )
            .await
            .unwrap();
        let refused = db::migrate(&database.login(Role::Owner)).await.unwrap_err();
        assert!(matches!(refused, DbError::Migrate(MigrateError::VersionMissing(9999))), "{refused:?}");
    })
    .await;
}

#[tokio::test]
async fn a_membership_of_either_role_stops_the_preparation_and_the_pool() {
    // The two roles belong to the whole server, so this test runs alone, and sets them right
    // again before it asserts anything.
    with_database_alone(async |database| {
        let mut superuser = database.as_superuser_in("postgres").await;
        run_all(&mut superuser, &["GRANT observatory_owner TO observatory_app".to_owned()]).await;
        let can_act_as_the_owner = db::connect(&database.login(Role::App), 1).await.map(drop);
        let prepared_while_held = prepare_again(database).await;
        run_all(&mut superuser, &["REVOKE observatory_owner FROM observatory_app".to_owned()]).await;

        let other = fresh_role_name();
        run_all(
            &mut superuser,
            &[format!("CREATE ROLE {} NOLOGIN", other.as_str()), format!("GRANT observatory_app TO {}", other.as_str())],
        )
        .await;
        let prepared_while_holding = prepare_again(database).await;
        run_all(&mut superuser, &[format!("REVOKE observatory_app FROM {}", other.as_str())]).await;

        let refused = can_act_as_the_owner.unwrap_err();
        assert!(matches!(refused, DbError::AppMayDoTooMuch { reason: "can act as observatory_owner" }), "{refused:?}");
        let refused = prepared_while_held.unwrap_err();
        assert!(
            matches!(&refused, DbError::Membership { member, role } if member == "observatory_app" && role == "observatory_owner"),
            "{refused:?}"
        );
        assert_eq!(
            refused.to_string(),
            "observatory_app is a member of observatory_owner, and the roles of Observatory may neither hold another role nor be held; take it back with: REVOKE observatory_owner FROM observatory_app"
        );
        let refused = prepared_while_holding.unwrap_err();
        assert!(
            matches!(&refused, DbError::Membership { member, role } if member == other.as_str() && role == "observatory_app"),
            "{refused:?}"
        );
        // With the memberships gone, both go through again.
        prepare_again(database).await.unwrap();
        db::connect(&database.login(Role::App), 1).await.unwrap().close().await;
    })
    .await;
}

#[tokio::test]
async fn the_preparation_clears_every_setting_of_both_roles() {
    // Settings of the roles reach every session of every test, so this test runs alone.
    with_database_alone(async |database| {
        let mut superuser = database.as_superuser_in("postgres").await;
        run_all(
            &mut superuser,
            &[
                "ALTER ROLE observatory_app SET statement_timeout = '1min'".to_owned(),
                format!(
                    "ALTER ROLE observatory_owner IN DATABASE \"{}\" SET work_mem = '1MB'",
                    database.name().as_str()
                ),
                "ALTER ROLE observatory_app IN DATABASE postgres SET search_path = nowhere".to_owned(),
            ],
        )
        .await;
        let prepared = prepare_again(database).await;
        let left: i64 = query_scalar(
            "SELECT count(*) FROM pg_db_role_setting s JOIN pg_roles r ON r.oid = s.setrole
             WHERE r.rolname IN ('observatory_owner', 'observatory_app')",
        )
        .fetch_one(&mut superuser)
        .await
        .unwrap();
        // Set right by hand too, in case the preparation did not.
        run_all(
            &mut superuser,
            &[
                "ALTER ROLE observatory_app RESET ALL".to_owned(),
                format!("ALTER ROLE observatory_owner IN DATABASE \"{}\" RESET ALL", database.name().as_str()),
                "ALTER ROLE observatory_app IN DATABASE postgres RESET ALL".to_owned(),
            ],
        )
        .await;
        prepared.unwrap();
        assert_eq!(left, 0);
    })
    .await;
}

#[test]
fn a_database_test_without_the_variable_fails_with_a_sentence_that_names_the_script() {
    assert_eq!(url_from(None), Err(MISSING));
    assert_eq!(url_from(Some(String::new())), Err(MISSING));
    assert_eq!(url_from(Some("  ".to_owned())), Err(MISSING));
    assert_eq!(url_from(Some("postgres://x".to_owned())), Ok("postgres://x".to_owned()));
    assert!(MISSING.contains("./scripts/with-test-database.sh cargo test"), "{MISSING}");
    // One sentence on one line.
    assert!(!MISSING.contains('\n') && MISSING.ends_with('.') && MISSING.matches(". ").count() == 0, "{MISSING}");
}
