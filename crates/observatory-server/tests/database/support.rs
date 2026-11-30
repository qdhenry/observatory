//! A fresh database for each test, on the PostgreSQL server that the gate starts, the helpers
//! that the tests of the tables, the audit log and the rights share, and the capture of the
//! server's log lines.
//!
//! The tests read one environment variable, `OBSERVATORY_TEST_DATABASE_URL`: the URL of a
//! superuser on a throwaway PostgreSQL 19, such as
//! `postgres://postgres:<password>@127.0.0.1:<port>/postgres`. The script
//! `scripts/with-test-database.sh` starts that server and sets the variable. Without the
//! variable, a database test fails with one sentence that names the script.
//!
//! A test runs inside [`with_database`] or one of its two siblings, which make a database of its
//! own, named `observatory_test_` and 32 random hex digits. When the test ends, whether it passes,
//! fails or panics, they drop that database, and the others that the test asked for with
//! [`TestDatabase::another_database`]. They drop nothing else: [`drop_databases`] refuses every
//! name that is not of that form, and it works only on the server of the variable. A database is
//! left only when the test process is killed; the server is thrown away after the run anyway.
//!
//! The two roles belong to the whole server, so every test shares them, and `db::prepare` keeps
//! tests that run at the same moment apart while it touches them. The roles' passwords come from
//! the URL, so every test, and every test process, gives the roles the same passwords.

use std::cell::RefCell;
use std::env;
use std::fmt::{Debug, Write};
use std::io;
use std::mem;
use std::str::FromStr;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::thread;

use observatory_server::db::{self, DatabaseName, Login, Password, Role, Server};
use observatory_server::logging;
use observatory_server::settings::LogLevel;
use sha2::{Digest, Sha256};
use sqlx::postgres::{PgConnectOptions, PgConnection, PgPool};
use sqlx::types::Uuid;
use sqlx::{AssertSqlSafe, ConnectOptions, Connection, Executor, Row};
use tokio::sync::Semaphore;

/// The environment variable with the superuser's URL.
pub(crate) const VARIABLE: &str = "OBSERVATORY_TEST_DATABASE_URL";

/// What a database test says when the variable is missing.
pub(crate) const MISSING: &str = "The database tests need a PostgreSQL server: run them with ./scripts/with-test-database.sh cargo test, which starts one and sets OBSERVATORY_TEST_DATABASE_URL.";

/// How many tests may hold a database at once.
///
/// A test holds at most five connections: two in the application's pool, two of its own, and the
/// one that holds [`TESTS_LOCK`]. PostgreSQL allows 100 by default, so 8 tests at once leave room
/// for a second test process.
/// The tests beyond 8 wait for their turn, whatever `--test-threads` says.
const AT_ONCE: u32 = 8;

/// The turns of [`AT_ONCE`]. A tokio semaphore works across the runtimes of the tests.
static TURNS: Semaphore = Semaphore::const_new(AT_ONCE as usize);

/// SQLSTATE of a row that breaks a check, or a rule that a trigger keeps.
pub(crate) const CHECK: &str = "23514";
/// SQLSTATE of a row that breaks a unique rule.
pub(crate) const UNIQUE: &str = "23505";
/// SQLSTATE of a row that points at a row that does not exist.
pub(crate) const FOREIGN_KEY: &str = "23503";
/// SQLSTATE of a statement that the role has no right to.
pub(crate) const NO_RIGHT: &str = "42501";

/// A realistic Argon2id hash in the PHC format. The tests store it where a code's hash goes.
pub(crate) const ARGON2ID: &str =
    "$argon2id$v=19$m=19456,t=2,p=1$c29tZXNhbHRzb21lc2FsdA$K5Fz7m0n3sSXbXxYdS8V9mUoW0VbTZ0aC7fN0g5J1kQ";

/// The URL in the variable, or the sentence to fail with.
pub(crate) fn url_from(value: Option<String>) -> Result<String, &'static str> {
    value.filter(|url| !url.trim().is_empty()).ok_or(MISSING)
}

/// Everything that comes from the variable: the URL, the superuser's options, where the server
/// is, and the passwords of the two roles.
struct Setup {
    url: String,
    superuser: PgConnectOptions,
    server: Server,
    owner_password: Password,
    app_password: Password,
}

impl Setup {
    /// Reads the variable. Fails the test with [`MISSING`] when it is not set.
    #[expect(
        clippy::panic,
        reason = "a database test without a database must fail, not skip, and its message must be the one sentence alone"
    )]
    fn from_environment() -> Self {
        let url = url_from(env::var(VARIABLE).ok()).unwrap_or_else(|missing| panic!("{missing}"));
        let superuser = PgConnectOptions::from_str(&url).unwrap_or_else(|error| {
            panic!("{VARIABLE} is not a PostgreSQL URL ({error}); run the tests with ./scripts/with-test-database.sh cargo test.")
        });
        let server = Server::new(superuser.get_host(), superuser.get_port());
        let password = |role| Password::new(password_text(&url, role)).expect("64 hex digits make a valid password");
        let (owner_password, app_password) = (password(Role::Owner), password(Role::App));
        Self { url, superuser, server, owner_password, app_password }
    }
}

/// The password of `role` on the server of `url`: the SHA-256 of the two, in hex.
///
/// It is the same in every test and every test process, so that tests at the same moment give a
/// role the same password. Nobody without the URL can work it out.
fn password_text(url: &str, role: Role) -> String {
    hex(&Sha256::digest(format!("{url} {}", role.name())))
}

/// The start of the name of every database that a test makes. 32 small hex digits follow it.
const TEST_DATABASE_PREFIX: &str = "observatory_test_";

/// 16 random bytes as 32 small hex digits.
fn random_hex() -> String {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes).expect("the system gives random bytes");
    hex(&bytes)
}

/// A new name for a test's database: [`TEST_DATABASE_PREFIX`] and 32 random small hex digits.
fn fresh_database_name() -> DatabaseName {
    DatabaseName::new(&format!("{TEST_DATABASE_PREFIX}{}", random_hex())).expect("the name follows the rules")
}

/// A new name for a role that one test makes. Roles are not dropped: they are few and small.
pub(crate) fn fresh_role_name() -> String {
    format!("observatory_test_role_{}", random_hex())
}

/// Whether `name` is the name of a database that a test makes, and nothing else:
/// [`TEST_DATABASE_PREFIX`] followed by exactly 32 small hex digits.
pub(crate) fn is_a_test_database(name: &str) -> bool {
    name.strip_prefix(TEST_DATABASE_PREFIX).is_some_and(|digits| {
        digits.len() == 32 && digits.bytes().all(|digit| matches!(digit, b'0'..=b'9' | b'a'..=b'f'))
    })
}

/// Drops the databases `names` on the server of the variable, the one of `setup`, as its
/// superuser. A name that [`is_a_test_database`] refuses is not dropped. A database that does not
/// exist is no fault, and the sessions that are still connected to one are ended.
///
/// Each name is tried, also after one fails. The error says, one part for each name, what failed.
async fn drop_databases(setup: &Setup, names: &[DatabaseName]) -> Result<(), String> {
    if names.is_empty() {
        return Ok(());
    }
    let mut connection = setup
        .superuser
        .clone()
        .connect()
        .await
        .map_err(|error| format!("the superuser could not log in to drop them: {error}"))?;
    let mut failures = Vec::new();
    for name in names {
        if !is_a_test_database(name.as_str()) {
            failures.push(format!("{} is not the name of a test's database, so it is not dropped", name.as_str()));
            continue;
        }
        // The name has only small letters, digits and `_`, so it needs no escaping in its quotes.
        let statement = format!("DROP DATABASE IF EXISTS \"{}\" WITH (FORCE)", name.as_str());
        if let Err(error) = connection.execute(AssertSqlSafe(statement)).await {
            failures.push(format!("{}: {error}", name.as_str()));
        }
    }
    drop(connection.close().await);
    if failures.is_empty() { Ok(()) } else { Err(failures.join("; ")) }
}

/// Those of the databases `names` that exist on the server of the variable, sorted.
pub(crate) async fn existing_databases(names: &[&str]) -> Vec<String> {
    let setup = Setup::from_environment();
    let mut connection = setup.superuser.clone().connect().await.expect("the superuser can log in");
    let found = sqlx::query_scalar("SELECT datname::text FROM pg_database WHERE datname = ANY($1) ORDER BY 1")
        .bind(names)
        .fetch_all(&mut connection)
        .await
        .expect("the catalog is read");
    drop(connection.close().await);
    found
}

/// The databases that one test made, which [`run`] drops when the test ends.
#[derive(Default)]
struct Made(Mutex<Vec<DatabaseName>>);

impl Made {
    /// Adds `name` to the databases to drop. Called before the database is made, so that a test
    /// that fails while it makes one still drops it.
    fn add(&self, name: DatabaseName) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).push(name);
    }

    /// Takes the names out, so that nothing drops them twice.
    fn take(&self) -> Vec<DatabaseName> {
        mem::take(&mut *self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

/// Drops the databases that are still in [`Made`] when it is dropped itself. [`run`] drops them
/// first when the test returns, so this has work only when the test panicked, and the panic drops
/// the future of [`run`] and with it this value.
struct Cleanup {
    setup: Arc<Setup>,
    made: Arc<Made>,
}

impl Drop for Cleanup {
    fn drop(&mut self) {
        let names = self.made.take();
        if names.is_empty() {
            return;
        }
        let setup = Arc::clone(&self.setup);
        // A `drop` cannot wait for a future, and this thread may be inside a runtime of tokio
        // already, which cannot run a second one. A thread of its own runs one, and this waits.
        let dropped = thread::spawn(move || {
            tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|error| format!("no runtime to drop them in: {error}"))
                .and_then(|runtime| runtime.block_on(drop_databases(&setup, &names)))
        })
        .join();
        let failure = match dropped {
            Ok(Ok(())) => return,
            Ok(Err(failure)) => failure,
            Err(_) => "the thread that drops them panicked".to_owned(),
        };
        // Never a panic here: the test is failing already, and a second panic would end the
        // process and hide the first.
        eprintln!("The databases of a failed test were not all dropped: {failure}.");
    }
}

/// The bytes as small hex digits, two for each byte.
pub(crate) fn hex(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len().saturating_mul(2));
    for byte in bytes {
        write!(text, "{byte:02x}").expect("a String takes any text");
    }
    text
}

/// Prepares the roles and the database `name`, and runs every migration on it when `migrated`
/// says so.
async fn prepare_and_migrate(setup: &Setup, name: &DatabaseName, migrated: bool) {
    db::prepare(&Login::from_options(setup.superuser.clone()), name, &setup.owner_password, &setup.app_password)
        .await
        .expect("the test database prepares the roles and a database; is it running? Run the tests with ./scripts/with-test-database.sh cargo test");
    if migrated {
        db::migrate(&Login::new(&setup.server, name, Role::Owner, &setup.owner_password))
            .await
            .expect("the migrations run on a new database");
    }
}

/// A database of one test, and the application's pool of connections to it.
pub(crate) struct TestDatabase {
    /// The application's pool: at most two connections, logged in as `observatory_app`.
    pub(crate) app: PgPool,
    setup: Arc<Setup>,
    name: DatabaseName,
    made: Arc<Made>,
}

impl TestDatabase {
    /// A new database that the roles are prepared for, with every migration run on it when
    /// `migrated` says so. Its name goes into `made` before it is made.
    async fn make(setup: Arc<Setup>, made: Arc<Made>, migrated: bool) -> Self {
        let name = fresh_database_name();
        made.add(name.clone());
        prepare_and_migrate(&setup, &name, migrated).await;
        let app = db::connect(&Login::new(&setup.server, &name, Role::App, &setup.app_password), 2)
            .await
            .expect("the application role can log in");
        Self { app, setup, name, made }
    }

    /// A new name for another database that the test makes, which is dropped when the test ends.
    pub(crate) fn another_database(&self) -> DatabaseName {
        let name = fresh_database_name();
        self.drop_when_the_test_ends(name.clone());
        name
    }

    /// Drops the database `name` too when the test ends, if it is the name of a test's database.
    pub(crate) fn drop_when_the_test_ends(&self, name: DatabaseName) {
        self.made.add(name);
    }

    /// The name of the database.
    pub(crate) const fn name(&self) -> &DatabaseName {
        &self.name
    }

    /// Where the PostgreSQL server is.
    pub(crate) fn server(&self) -> &Server {
        &self.setup.server
    }

    /// The login of `role` to this database.
    pub(crate) fn login(&self, role: Role) -> Login {
        Login::new(&self.setup.server, &self.name, role, self.password(role))
    }

    /// The password of `role`.
    pub(crate) fn password(&self, role: Role) -> &Password {
        match role {
            Role::Owner => &self.setup.owner_password,
            // `Role` may gain a role one day. The tests know two.
            _ => &self.setup.app_password,
        }
    }

    /// The text of the password of `role`, which a `Password` never shows.
    pub(crate) fn password_text(&self, role: Role) -> String {
        password_text(&self.setup.url, role)
    }

    /// The superuser's login to the maintenance database, as `db::prepare` needs it.
    pub(crate) fn superuser(&self) -> Login {
        Login::from_options(self.setup.superuser.clone())
    }

    /// The superuser's login to the maintenance database, with these settings for its session.
    pub(crate) fn superuser_with(&self, settings: &[(&str, &str)]) -> Login {
        Login::from_options(self.setup.superuser.clone().options(settings.iter().copied()))
    }

    /// The superuser's login to `database`.
    pub(crate) fn superuser_in(&self, database: &str) -> Login {
        Login::from_options(self.setup.superuser.clone().database(database))
    }

    /// A connection to the maintenance database as the superuser, with these settings for its
    /// session, as [`TestDatabase::superuser_with`] gives them.
    pub(crate) async fn as_superuser_with(&self, settings: &[(&str, &str)]) -> PgConnection {
        self.setup
            .superuser
            .clone()
            .options(settings.iter().copied())
            .connect()
            .await
            .expect("the superuser can log in")
    }

    /// A connection to `database` as the superuser.
    pub(crate) async fn as_superuser_in(&self, database: &str) -> PgConnection {
        self.setup.superuser.clone().database(database).connect().await.expect("the superuser can log in")
    }

    /// A connection to this database as the superuser.
    pub(crate) async fn as_superuser(&self) -> PgConnection {
        self.as_superuser_in(self.name.as_str()).await
    }

    /// A connection to this database that acts as the owner: the superuser's, after `SET ROLE`.
    /// What it makes belongs to the owner, as what a migration makes does.
    pub(crate) async fn as_owner(&self) -> PgConnection {
        let mut connection = self.as_superuser().await;
        connection.execute("SET ROLE observatory_owner").await.expect("the superuser can act as the owner");
        connection
    }

    /// The name and the password of the superuser, as the URL of the variable gives them, for a
    /// test that hands them to the program, the password in a file.
    pub(crate) fn superuser_name_and_password(&self) -> (String, String) {
        let password = self
            .setup
            .url
            .split_once("://")
            .and_then(|(_, rest)| rest.split_once('@'))
            .and_then(|(user, _)| user.split_once(':'))
            .map(|(_, password)| password.to_owned())
            .expect("the URL has the form postgres://<user>:<password>@<host>:<port>/<database>");
        (self.setup.superuser.get_username().to_owned(), password)
    }

    /// Waits until a session of this test's database waits for a lock, for at most 10 seconds.
    pub(crate) async fn until_a_session_waits_for_a_lock(&self) {
        self.until_sessions_wait_for_locks(1).await;
    }

    /// Waits until `count` sessions of this test's database wait for a lock, for at most 10
    /// seconds.
    pub(crate) async fn until_sessions_wait_for_locks(&self, count: i64) {
        let mut superuser = self.as_superuser().await;
        let mut waiting = 0_i64;
        for _ in 0..500 {
            waiting = sqlx::query_scalar(
                "SELECT count(*) FROM pg_stat_activity WHERE datname = current_database() AND wait_event_type = 'Lock'",
            )
            .fetch_one(&mut superuser)
            .await
            .expect("the superuser reads the sessions");
            if waiting >= count {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
        assert!(waiting >= count, "{waiting} sessions came to wait for a lock, and not {count}");
    }

    /// A connection to this database logged in as the owner role itself, with its password, as
    /// `db::migrate` logs in. A test that is about what the owner role may do uses it, so that no
    /// superuser stands behind the session.
    pub(crate) async fn logged_in_as_owner(&self) -> PgConnection {
        PgConnectOptions::new_without_pgpass()
            .host(self.setup.server.host())
            .port(self.setup.server.port())
            .username(Role::Owner.name())
            .password(&self.password_text(Role::Owner))
            .database(self.name.as_str())
            .connect()
            .await
            .expect("the owner can log in to its database")
    }
}

/// Runs `test` with a new database that every migration ran on.
///
/// The test holds one turn of [`AT_ONCE`] from before its database is made until its pool is
/// closed.
pub(crate) async fn with_database(test: impl AsyncFnOnce(&TestDatabase)) {
    run(true, false, test).await;
}

/// Runs `test` with a new database that no migration ran on.
pub(crate) async fn with_database_without_migrations(test: impl AsyncFnOnce(&TestDatabase)) {
    run(false, false, test).await;
}

/// Runs `test` with a new database that every migration ran on, while no other test holds a
/// database: none of this program, which gives it every turn of [`AT_ONCE`], and none of another
/// test process on the same server, which [`TESTS_LOCK`] keeps out.
///
/// A test that changes the two roles themselves, which belong to the whole server, runs this way,
/// and sets the roles right again before it ends.
pub(crate) async fn with_database_alone(test: impl AsyncFnOnce(&TestDatabase)) {
    run(true, true, test).await;
}

/// The key of the advisory lock that ties the tests of every test process on one server together,
/// held in the database of the URL. A test holds it shared, and a test that runs alone holds it
/// alone. PostgreSQL queues a request to hold it alone before the shared requests that come later,
/// so such a test waits only for the tests that run when it asks. The key is the ASCII text
/// `obs-test`.
const TESTS_LOCK: i64 = i64::from_be_bytes(*b"obs-test");

/// A session of the superuser that holds [`TESTS_LOCK`], alone or shared, until it is closed.
async fn hold_the_tests_lock(setup: &Setup, alone: bool) -> PgConnection {
    let mut held = setup.superuser.clone().connect().await.expect(
        "the superuser of the test database logs in; is it running? Run the tests with ./scripts/with-test-database.sh cargo test",
    );
    let take = if alone { "SELECT pg_advisory_lock($1)" } else { "SELECT pg_advisory_lock_shared($1)" };
    sqlx::query(take).bind(TESTS_LOCK).execute(&mut held).await.expect("the lock of the tests is taken");
    held
}

/// Takes its turns and [`TESTS_LOCK`], makes the database, runs `test`, closes the pool, drops the
/// databases of the test, and gives the lock and the turns back.
///
/// The databases are dropped while the lock is still held, so a test that holds the lock alone
/// finds the databases of no finished test. When `test` panics, the future of this function is
/// dropped while the panic unwinds, and with it the locals, last made first: the pool, then the
/// [`Cleanup`], which drops the databases, then the lock and the turns.
async fn run(migrated: bool, alone: bool, test: impl AsyncFnOnce(&TestDatabase)) {
    let turn = TURNS.acquire_many(if alone { AT_ONCE } else { 1 }).await.expect("the turns are never closed");
    let setup = Arc::new(Setup::from_environment());
    let held = hold_the_tests_lock(&setup, alone).await;
    let made = Arc::new(Made::default());
    let cleanup = Cleanup { setup: Arc::clone(&setup), made: Arc::clone(&made) };
    let database = TestDatabase::make(Arc::clone(&setup), Arc::clone(&made), migrated).await;
    test(&database).await;
    database.app.close().await;
    drop(database);
    let dropped = drop_databases(&setup, &made.take()).await;
    drop(cleanup);
    // Closing the session lets the lock go.
    drop(held.close().await);
    drop(turn);
    assert_eq!(dropped, Ok(()), "The test passed, and its databases were not all dropped.");
}

/// Asserts that a statement was refused because it breaks the rule `name` of the kind `code`.
pub(crate) fn assert_breaks<T: Debug>(result: Result<T, sqlx::Error>, code: &str, name: &str) {
    let error = result.expect_err(&format!("the database must refuse what breaks {name}"));
    let database_error = error.as_database_error().expect("the error comes from the database");
    assert_eq!(database_error.code().as_deref(), Some(code), "{database_error}");
    assert_eq!(database_error.constraint(), Some(name), "{database_error}");
}

/// Asserts that a statement was refused because the role has no right to it.
pub(crate) fn assert_no_right<T: Debug>(result: Result<T, sqlx::Error>, statement: &str) {
    let error = result.expect_err(&format!("the role must have no right to: {statement}"));
    let database_error = error.as_database_error().expect("the error comes from the database");
    assert_eq!(database_error.code().as_deref(), Some(NO_RIGHT), "{statement}: {database_error}");
}

/// Writes an organisation and returns its id.
pub(crate) async fn organisation(app: &PgPool) -> Uuid {
    sqlx::query_scalar("INSERT INTO organisation (name) VALUES ('Northwind Freight') RETURNING id")
        .fetch_one(app)
        .await
        .expect("the organisation is written")
}

/// Writes a person of `organisation` with `email` and returns the person's id.
pub(crate) async fn person(app: &PgPool, organisation: Uuid, email: &str) -> Uuid {
    sqlx::query_scalar("INSERT INTO person (organisation_id, name, email) VALUES ($1, 'Ada Byron', $2) RETURNING id")
        .bind(organisation)
        .bind(email)
        .fetch_one(app)
        .await
        .expect("the person is written")
}

/// Writes an account of `person` and returns its id.
pub(crate) async fn account(app: &PgPool, person: Uuid, emergency: bool) -> Uuid {
    sqlx::query_scalar("INSERT INTO account (person_id, emergency) VALUES ($1, $2) RETURNING id")
        .bind(person)
        .bind(emergency)
        .fetch_one(app)
        .await
        .expect("the account is written")
}

/// Writes an organisation, a person with the email `ada@example.com` and the emergency account,
/// and returns the ids of the person and the account.
pub(crate) async fn person_with_account(app: &PgPool) -> (Uuid, Uuid) {
    let organisation = organisation(app).await;
    let person = person(app, organisation, "ada@example.com").await;
    (person, account(app, person, true).await)
}

/// Writes an open setup code, which the database gives its 24 hours, and returns its id.
pub(crate) async fn setup_code(app: &PgPool) -> Uuid {
    sqlx::query_scalar("INSERT INTO setup_code (code_hash) VALUES ($1) RETURNING id")
        .bind(ARGON2ID)
        .fetch_one(app)
        .await
        .expect("the setup code is written")
}

/// The value of the column `column` in the one row that `query` returns.
pub(crate) async fn value<T>(app: &PgPool, query: &'static str, column: &str) -> T
where
    T: for<'row> sqlx::Decode<'row, sqlx::Postgres> + sqlx::Type<sqlx::Postgres>,
{
    let row = sqlx::query(query).fetch_one(app).await.expect("the row is read");
    row.try_get(column).expect("the column has the type")
}

/// Every right that the application role and every role (`PUBLIC`) hold, one line each, sorted,
/// with the memberships of the two roles and the large objects they own.
///
/// A line of a right is `<grantee> <object>: <rights>`, and says of each right whether the
/// grantee may grant it on. The objects are this database and the databases `postgres` and
/// `template1`; every schema but PostgreSQL's own (`pg_catalog`, `information_schema`, the
/// `pg_toast` and `pg_temp` ones) with its tables, sequences, columns, functions and types (the
/// domains and the row types of the tables, not the array types); the default rights of objects
/// made later; the large objects; and the settings that a role may be granted.
pub(crate) async fn rights(connection: &mut PgConnection) -> Vec<String> {
    let mut lines: Vec<String> = sqlx::query_scalar(RIGHTS).fetch_all(connection).await.expect("the catalog is read");
    lines.sort();
    lines
}

/// The query of [`rights`]. `aclexplode` turns a list of rights into one row per right, and
/// `acldefault` gives the rights of an object whose list is empty, which are its defaults.
const RIGHTS: &str = r#"
WITH grantee AS (
    SELECT oid, rolname::text AS name FROM pg_roles WHERE rolname = 'observatory_app'
    UNION ALL
    SELECT 0, 'PUBLIC'
),
ours AS (
    SELECT oid FROM pg_roles WHERE rolname IN ('observatory_owner', 'observatory_app')
),
schema AS (
    SELECT oid, nspname::text AS name, nspowner, nspacl
    FROM pg_namespace
    WHERE nspname NOT IN ('pg_catalog', 'information_schema') AND nspname !~ '^pg_toast' AND nspname !~ '^pg_temp'
),
relation AS (
    SELECT c.oid, s.name || '.' || c.relname AS name, c.relkind, c.relowner, c.relacl
    FROM pg_class c JOIN schema s ON s.oid = c.relnamespace
    WHERE c.relkind IN ('r', 'p', 'v', 'm', 'f', 'S')
),
granted (who, what, privilege, grantable) AS (
    SELECT g.name, CASE WHEN d.datname = current_database() THEN 'this database' ELSE 'database ' || d.datname END,
           a.privilege_type, a.is_grantable
    FROM pg_database d
    CROSS JOIN LATERAL aclexplode(coalesce(d.datacl, acldefault('d', d.datdba))) a
    JOIN grantee g ON g.oid = a.grantee
    WHERE d.datname IN (current_database(), 'postgres', 'template1')
    UNION ALL
    SELECT g.name, 'schema ' || s.name, a.privilege_type, a.is_grantable
    FROM schema s
    CROSS JOIN LATERAL aclexplode(coalesce(s.nspacl, acldefault('n', s.nspowner))) a
    JOIN grantee g ON g.oid = a.grantee
    UNION ALL
    SELECT g.name, CASE WHEN r.relkind = 'S' THEN 'sequence ' ELSE 'table ' END || r.name, a.privilege_type, a.is_grantable
    FROM relation r
    CROSS JOIN LATERAL aclexplode(coalesce(r.relacl, acldefault((CASE WHEN r.relkind = 'S' THEN 's' ELSE 'r' END)::"char", r.relowner))) a
    JOIN grantee g ON g.oid = a.grantee
    UNION ALL
    SELECT g.name, 'column ' || r.name || '.' || att.attname, a.privilege_type, a.is_grantable
    FROM relation r
    JOIN pg_attribute att ON att.attrelid = r.oid AND att.attnum > 0 AND NOT att.attisdropped
    CROSS JOIN LATERAL aclexplode(att.attacl) a
    JOIN grantee g ON g.oid = a.grantee
    UNION ALL
    SELECT g.name, 'function ' || s.name || '.' || p.proname || '(' || pg_get_function_identity_arguments(p.oid) || ')',
           a.privilege_type, a.is_grantable
    FROM pg_proc p JOIN schema s ON s.oid = p.pronamespace
    CROSS JOIN LATERAL aclexplode(coalesce(p.proacl, acldefault('f', p.proowner))) a
    JOIN grantee g ON g.oid = a.grantee
    UNION ALL
    -- Every type, domain and row type of a table. Not an array type: it has the rights of the type
    -- of its elements, and PostgreSQL sets none of its own.
    SELECT g.name, 'type ' || s.name || '.' || t.typname, a.privilege_type, a.is_grantable
    FROM pg_type t JOIN schema s ON s.oid = t.typnamespace
    CROSS JOIN LATERAL aclexplode(coalesce(t.typacl, acldefault('T', t.typowner))) a
    JOIN grantee g ON g.oid = a.grantee
    WHERE NOT EXISTS (SELECT FROM pg_type e WHERE e.typarray = t.oid)
    UNION ALL
    SELECT g.name,
           'default for new objects of kind ' || d.defaclobjtype::text || ' that ' || pg_get_userbyid(d.defaclrole)
               || ' makes in ' || coalesce('schema ' || n.nspname, 'every schema'),
           a.privilege_type, a.is_grantable
    FROM pg_default_acl d
    LEFT JOIN pg_namespace n ON n.oid = d.defaclnamespace
    CROSS JOIN LATERAL aclexplode(d.defaclacl) a
    JOIN grantee g ON g.oid = a.grantee
    UNION ALL
    SELECT g.name, 'large object', a.privilege_type, a.is_grantable
    FROM pg_largeobject_metadata l
    CROSS JOIN LATERAL aclexplode(coalesce(l.lomacl, acldefault('L', l.lomowner))) a
    JOIN grantee g ON g.oid = a.grantee
    UNION ALL
    SELECT g.name, 'setting ' || p.parname, a.privilege_type, a.is_grantable
    FROM pg_parameter_acl p
    CROSS JOIN LATERAL aclexplode(p.paracl) a
    JOIN grantee g ON g.oid = a.grantee
)
SELECT who || ' ' || what || ': '
       || string_agg(privilege || CASE WHEN grantable THEN ' with the right to grant it' ELSE '' END, ', ' ORDER BY privilege)
FROM granted
GROUP BY who, what
UNION ALL
SELECT 'membership: ' || pg_get_userbyid(m.member) || ' holds ' || pg_get_userbyid(m.roleid)
FROM pg_auth_members m
WHERE m.member IN (SELECT oid FROM ours) OR m.roleid IN (SELECT oid FROM ours)
UNION ALL
SELECT 'large objects that ' || pg_get_userbyid(l.lomowner) || ' owns: ' || count(*)
FROM pg_largeobject_metadata l
WHERE l.lomowner IN (SELECT oid FROM ours)
GROUP BY l.lomowner
"#;

/// The log lines that one thread wrote.
#[derive(Clone, Default)]
pub(crate) struct Lines(Arc<Mutex<Vec<u8>>>);

impl Lines {
    /// The lines kept so far, as text.
    pub(crate) fn text(&self) -> String {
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
/// The subscriber is the global default of the test program, made once, for every test that
/// asks. A subscriber for one thread alone would miss lines: `tracing` remembers for each line in
/// the code whether anyone listens, and while there is one subscriber it asks the thread that
/// reaches the line first. The threads of the other tests have none, so they would answer no for
/// lines of `sqlx` that they reach before this test does.
pub(crate) fn keep_the_lines_of_this_thread() -> Lines {
    static SUBSCRIBER: OnceLock<()> = OnceLock::new();
    SUBSCRIBER.get_or_init(|| {
        tracing::subscriber::set_global_default(logging::subscriber(LogLevel::Trace, || ThisThread))
            .expect("nothing else makes a global subscriber in the database tests");
    });
    let lines = Lines::default();
    KEPT.set(Some(lines.clone()));
    lines
}

/// Every object in every schema but PostgreSQL's own, with its kind and its owner, one line
/// each, sorted.
pub(crate) async fn objects(connection: &mut PgConnection) -> Vec<String> {
    let mut lines: Vec<String> = sqlx::query_scalar(
        "WITH schema AS (
             SELECT oid, nspname FROM pg_namespace
             WHERE nspname NOT IN ('pg_catalog', 'information_schema') AND nspname !~ '^pg_toast' AND nspname !~ '^pg_temp'
         )
         SELECT 'relation ' || s.nspname || '.' || c.relname || ' (' || c.relkind::text || '): ' || pg_get_userbyid(c.relowner)
         FROM pg_class c JOIN schema s ON s.oid = c.relnamespace
         UNION ALL
         SELECT 'function ' || s.nspname || '.' || p.proname || ': ' || pg_get_userbyid(p.proowner)
         FROM pg_proc p JOIN schema s ON s.oid = p.pronamespace
         UNION ALL
         SELECT 'type ' || s.nspname || '.' || t.typname || ': ' || pg_get_userbyid(t.typowner)
         FROM pg_type t JOIN schema s ON s.oid = t.typnamespace",
    )
    .fetch_all(connection)
    .await
    .expect("the catalog is read");
    lines.sort();
    lines
}
