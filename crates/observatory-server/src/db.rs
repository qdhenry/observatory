//! The database: its two roles, its preparation, its migrations and the server's connections.
//!
//! The server keeps every record in PostgreSQL 19. This module is the only code that logs in to
//! it. `observatory-server admin prepare` calls [`prepare`], `admin migrate` calls [`migrate`],
//! `admin setup-code` and `admin reset-admin` call [`connect`], and `serve` opens its pool with
//! [`connect_lazily`].
//!
//! # Two roles
//!
//! | Role | Owns | May | Used by |
//! |---|---|---|---|
//! | `observatory_owner` | The database and every table in it | Change the schema | [`migrate`] |
//! | `observatory_app` | Nothing | Read and write what each migration grants it, and nothing more | [`connect`], for the server |
//!
//! Neither role is a superuser, may make a role or a database, holds another role, or has a
//! member. The application role may make no table, not even a temporary one, and no large object.
//! Each migration grants it its rights table by table, and column by column: see
//! `migrations/0001_install_and_claim.sql`. A table that a later migration adds starts with no
//! right for it, so a missing grant fails loudly, and a test compares every right it holds with
//! one written list.
//!
//! # Order
//!
//! 1. [`prepare`], as a superuser of PostgreSQL logged in to the database `postgres`: make the two
//!    roles with their passwords, or set them right again, and make the database for the owner.
//!    An install does this once.
//! 2. [`migrate`], as the owner: run the migrations that have not run yet.
//! 3. [`connect`], as the application: a pool of connections for the server.
//!
//! Each step may run again, and then changes nothing that it did before. [`migrate`] and
//! [`connect`] ask the database which role they are logged in as, and refuse the wrong one.
//!
//! # The PostgreSQL server belongs to the install
//!
//! [`prepare`] treats the PostgreSQL server as Observatory's own, as it is in an install, where it
//! runs in a container of its own. It takes from every role the right to connect to the databases
//! `postgres` and `template1` and to make temporary tables in them. A superuser keeps both, as a
//! superuser keeps every right, and neither role of Observatory needs them. On a server that other
//! programs share, their roles would then need a grant of their own.
//!
//! # Passwords
//!
//! An install makes one password for each role and keeps each in a file of its own. The file
//! belongs to the user the server runs as, who alone may read it, and it sits in a folder that
//! only root may open.
//! A [`Password`] holds one, and its `Debug` form hides it. [`Password::from_file`] reads one from
//! its file, and takes away one line break at its end, if it has one. [`prepare`] never sends a
//! password to PostgreSQL. It sends a SCRAM-SHA-256 verifier made from it, as `psql`'s
//! `\password` does. Before that, it gives its own session the settings [`QUIET_SETTINGS`], so
//! that no log of PostgreSQL and no view of what sessions run shows a statement that carries a
//! verifier; sqlx logs no statement of that session either. So no password is in a statement, in
//! a log, in a migration or in a file of the repository, and no verifier is in a log.
//!
//! What the settings cannot reach:
//!
//! - The verifier is what PostgreSQL stores for a role, in `pg_authid`, and so it is in the
//!   database's write-ahead log and in its backups. A verifier lets PostgreSQL check a password; it
//!   does not give the password back.
//! - An extension that the server loads at its start, such as `pgaudit`, can see every statement
//!   by its own means. The install's database container loads none.
//! - PostgreSQL lets a role change its own password and its own settings, and nothing can take that
//!   away. [`prepare`] sets both again on every run.
//!
//! A [`Login`] says how to log in, and its `Debug` form hides the password too. Never print the
//! `PgConnectOptions` that a login is made from: their `Debug` form shows the password.
//!
//! # The environment
//!
//! sqlx takes the defaults of its connect options from the environment variables `PGHOST`,
//! `PGPORT`, `PGUSER`, `PGPASSWORD`, `PGDATABASE`, `PGHOSTADDR`, `PGSSLMODE`, `PGSSLROOTCERT`,
//! `PGSSLCERT`, `PGSSLKEY`, `PGAPPNAME` and `PGOPTIONS`, and it has no way to make options without
//! reading them. [`Login::new`] sets every value that it can, so most of them change nothing. Two
//! still count, because sqlx can add to them and cannot clear them: `PGHOSTADDR` sends the
//! connection to its address in place of the host, and `PGOPTIONS` adds settings to every session.
//! Neither may be set where the server runs. The three certificate variables count for nothing,
//! because the build has no TLS.
//!
//! # No TLS
//!
//! The connections are not encrypted. The database runs beside the server on the install's own
//! container network. The `sqlx` dependency has no TLS feature, and [`Login::new`] turns TLS off.
//!
//! # One clock
//!
//! Every time in the database comes from the database's clock, `now()`. The application names no
//! time column when it adds a row, and a trigger writes the time when it marks something done. An
//! interval in the schema is in hours or minutes, because a day in PostgreSQL follows the clock
//! changes of the session's time zone. The `sqlx` dependency has no feature for time types,
//! because nothing needs one yet.
//!
//! # Text and locale
//!
//! [`prepare`] makes the database in UTF-8 with PostgreSQL's built-in locale `C.UTF-8`, and with
//! `C` for the locale of the operating system (`LC_COLLATE` and `LC_CTYPE`). The built-in locale
//! sorts text by its code points, which never changes, so an index that sorts text stays valid
//! when the database's container gets a new operating system. Its case mapping, which `lower()`
//! uses, and its character classes follow the Unicode tables of PostgreSQL, and those change at a
//! major version: PostgreSQL 18 moved to Unicode 16 and 19 to Unicode 17. So an index on
//! `lower(email)` must be rebuilt after a major upgrade (`REINDEX`). The checks of the schema write
//! out the characters they refuse and use no character class, so they do not change.
//!
//! Since PostgreSQL 19, full text search and `pg_trgm` classify characters by the database's own
//! locale, not by `LC_CTYPE`. What still reads `LC_COLLATE` and `LC_CTYPE` is code that calls the C
//! library itself, such as a procedural language. With `C` that code treats text as bytes, the
//! same on every system.

mod scram;

use std::borrow::Cow;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use sqlx::migrate::{MigrateError, Migration, MigrationType, Migrator};
use sqlx::pool::PoolConnection;
use sqlx::postgres::{PgConnectOptions, PgConnection, PgPool, PgPoolOptions, PgSslMode};
use sqlx::{AssertSqlSafe, ConnectOptions, Connection, Postgres, SqlSafeStr};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::files::{FileFault, read_small};

/// The name of the database that an install keeps its records in.
pub const INSTALL_DATABASE: &str = "observatory";

/// The database that [`prepare`] must be logged in to. Its advisory lock is held there.
pub const MAINTENANCE_DATABASE: &str = "postgres";

/// How long a request of the server waits for a connection of its pool, connecting included.
///
/// The pool of `serve` connects only when a connection is needed, and tries again while the
/// database refuses it, as when its container is still starting. After this time the request
/// gets `not_ready`, and so does `/readyz`: the database cannot be reached.
pub const ACQUIRE_WAIT: Duration = Duration::from_secs(5);

/// The most bytes of a password file that [`Password::from_file`] reads. A password is 128 bytes
/// at most, and 130 with a line end (`\r\n`) after it.
pub const PASSWORD_FILE_BYTES: u64 = 1024;

/// How long [`prepare`] waits for another preparation that holds the lock.
///
/// A preparation takes some milliseconds, so a wait this long means that something holds the lock
/// and does not let it go.
pub const PREPARE_WAIT: Duration = Duration::from_secs(10);

/// The key of the advisory lock that [`prepare`] holds from its start to its end.
///
/// Roles belong to the whole PostgreSQL server. Two preparations at once would make the same
/// role twice, or change it under each other, and two could make the same database. The lock
/// puts them one after the other. An advisory lock is held per database, so [`prepare`] refuses a
/// login to any database but [`MAINTENANCE_DATABASE`]. The key is the ASCII text `obs-prep`.
pub const PREPARE_LOCK: i64 = i64::from_be_bytes(*b"obs-prep");

/// The settings that [`prepare`] gives its own session, before it begins the transaction that
/// sets the passwords, so that no log or view of PostgreSQL shows a statement of that session.
///
/// They are set for the session and not for the transaction, because PostgreSQL decides at the
/// start of a transaction whether it logs the transaction (`log_transaction_sample_rate`). A test
/// compares every setting of PostgreSQL whose name starts with `log_`, `debug_` or `track_` with
/// this list and with a list of the settings that cannot show a statement, so a new version of
/// PostgreSQL with a new such setting fails the test until somebody sorts it.
///
/// `log_min_error_statement` at `panic` keeps a failed statement out of the log, and with it every
/// message that would carry its statement, such as a wait for a lock. `track_activities` keeps the
/// statement out of `pg_stat_activity`. `pg_stat_statements.track` keeps it out of that extension,
/// when the server loads it.
pub const QUIET_SETTINGS: [(&str, &str); 19] = [
    ("log_statement", "none"),
    ("log_min_duration_statement", "-1"),
    ("log_min_duration_sample", "-1"),
    ("log_statement_sample_rate", "0"),
    ("log_transaction_sample_rate", "0"),
    ("log_min_error_statement", "panic"),
    ("log_duration", "off"),
    ("log_lock_waits", "off"),
    ("log_lock_failures", "off"),
    ("log_parser_stats", "off"),
    ("log_planner_stats", "off"),
    ("log_executor_stats", "off"),
    ("log_statement_stats", "off"),
    ("debug_print_raw_parse", "off"),
    ("debug_print_parse", "off"),
    ("debug_print_rewritten", "off"),
    ("debug_print_plan", "off"),
    ("track_activities", "off"),
    ("pg_stat_statements.track", "none"),
];

/// The migrations, in the order they run: the version, the description and the SQL.
///
/// Each is a file in the crate's `migrations/` folder, named after its version in four digits
/// and its description with `_` for each space. A test holds the folder and this list to each
/// other. sqlx keeps a checksum of each migration that has run, and [`migrate`] refuses to go on
/// when a migration that ran has changed since: add a new migration, never change one.
const MIGRATIONS: [(i64, &str, &str); 6] = [
    (1, "install and claim", include_str!("../migrations/0001_install_and_claim.sql")),
    (2, "audit log", include_str!("../migrations/0002_audit_log.sql")),
    (3, "triggers always on", include_str!("../migrations/0003_triggers_always_on.sql")),
    (4, "versions for the server", include_str!("../migrations/0004_versions_for_the_server.sql")),
    (5, "session use moves forward", include_str!("../migrations/0005_session_use_moves_forward.sql")),
    (6, "reset code", include_str!("../migrations/0006_reset_code.sql")),
];

/// SQLSTATE of a statement about a table that does not exist.
const UNDEFINED_TABLE: &str = "42P01";

/// SQLSTATE of a statement that the role has no right to.
const INSUFFICIENT_PRIVILEGE: &str = "42501";

/// The attributes that [`prepare`] gives each role, every time. They are set again on a role
/// that exists, so a role that someone changed by hand gets them back.
const ROLE_ATTRIBUTES: &str =
    "LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS CONNECTION LIMIT -1 VALID UNTIL 'infinity'";

/// Clears every setting of the two roles, for all databases and for each one. `ALTER ROLE ...
/// RESET ALL` alone clears only the settings for all databases.
const RESET_ROLE_SETTINGS: &str = "
DO $$
DECLARE
    found record;
BEGIN
    FOR found IN
        SELECT r.rolname, d.datname
        FROM pg_db_role_setting s
        JOIN pg_roles r ON r.oid = s.setrole
        LEFT JOIN pg_database d ON d.oid = s.setdatabase
        WHERE r.rolname IN ('observatory_owner', 'observatory_app')
    LOOP
        IF found.datname IS NULL THEN
            EXECUTE format('ALTER ROLE %I RESET ALL', found.rolname);
        ELSE
            EXECUTE format('ALTER ROLE %I IN DATABASE %I RESET ALL', found.rolname, found.datname);
        END IF;
    END LOOP;
END
$$";

/// Takes from every role the rights to connect to the two databases that every PostgreSQL server
/// has and to make temporary tables in them. See the module documentation.
const CLOSE_THE_OTHER_DATABASES: &str = "REVOKE CONNECT, TEMPORARY ON DATABASE postgres, template1 FROM PUBLIC";

/// Takes from every role the right to run the functions that make a large object, in the database
/// of an install. Large objects live outside every table, so no grant of a migration covers them.
/// The functions belong to PostgreSQL, so only a superuser can do this, and it holds for the one
/// database. The functions that read or change a large object need a right to that object.
const NO_NEW_LARGE_OBJECTS: &str = "REVOKE EXECUTE ON FUNCTION pg_catalog.lo_create(oid), pg_catalog.lo_creat(integer), pg_catalog.lo_from_bytea(oid, bytea), pg_catalog.lo_import(text), pg_catalog.lo_import(text, oid) FROM PUBLIC";

/// What a database of an install has: its encoding, its locale provider (`b` for built-in), its
/// locale, and its `LC_COLLATE` and `LC_CTYPE`. [`prepare`] makes a database with these, and
/// refuses one that it finds with others.
const DATABASE_LOCALE: (&str, &str, &str, &str, &str) = ("UTF8", "b", "C.UTF-8", "C", "C");

/// The SQLSTATE of a statement that waited for a lock longer than `lock_timeout`.
const LOCK_NOT_AVAILABLE: &str = "55P03";

/// One of the two roles that Observatory logs in to PostgreSQL as.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Role {
    /// `observatory_owner`. It owns the database and every table in it, and runs the migrations.
    Owner,
    /// `observatory_app`. The server logs in as it, and may do what the migrations grant it.
    App,
}

impl Role {
    /// The role's name in PostgreSQL. The migrations name the application role by this name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Owner => "observatory_owner",
            Self::App => "observatory_app",
        }
    }
}

/// The password of one of the two roles. Its `Debug` form hides it, and it has no `Display`.
///
/// A password is 32 to 128 characters, each an ASCII letter, a digit, `-`, `.`, `_` or `~`.
/// These characters need no quoting in a connection URL, and the SCRAM preparation of a password
/// leaves them as they are.
#[derive(Clone)]
pub struct Password(String);

impl Password {
    /// The fewest characters a password has.
    pub const SHORTEST: usize = 32;

    /// The most characters a password has.
    pub const LONGEST: usize = 128;

    /// The password `text`, when it follows the rules above.
    ///
    /// # Errors
    ///
    /// Fails when `text` is shorter than [`Password::SHORTEST`] or longer than
    /// [`Password::LONGEST`], or has a character that the rules do not allow.
    pub fn new(text: String) -> Result<Self, PasswordError> {
        let allowed = |letter: char| letter.is_ascii_alphanumeric() || matches!(letter, '-' | '.' | '_' | '~');
        // Every allowed character is one byte, so the length in bytes is the length in characters.
        if (Self::SHORTEST..=Self::LONGEST).contains(&text.len()) && text.chars().all(allowed) {
            Ok(Self(text))
        } else {
            // A text that is refused may still be a secret, as one with a stray character.
            drop(Zeroizing::new(text));
            Err(PasswordError)
        }
    }

    /// The password in the file at `path`. One line break at the end of the file is taken away,
    /// when it has one: the host tool writes none, but a person who writes the file often adds
    /// one. The rest must follow the rules above.
    ///
    /// The path must lead to a file, or a link to one. The path is opened first, without
    /// waiting, and then the opened file is checked (`crate::files`): a folder, a named pipe and
    /// a socket are refused. At most [`PASSWORD_FILE_BYTES`] are read.
    ///
    /// # Errors
    ///
    /// Each [`PasswordFileError`] names the file and the fault, and never the content.
    pub fn from_file(path: &Path) -> Result<Self, PasswordFileError> {
        let fault = |kind| PasswordFileError { path: path.to_owned(), kind };
        // Opened first, without waiting, and the opened file checked: see `crate::files`.
        let bytes = read_small(path, PASSWORD_FILE_BYTES).map_err(|found| {
            fault(match found {
                FileFault::Missing => PasswordFileFault::Missing,
                FileFault::Folder => PasswordFileFault::Folder,
                FileFault::NotAFile => PasswordFileFault::NotAFile,
                FileFault::Forbidden => PasswordFileFault::Forbidden,
                FileFault::TooLarge => PasswordFileFault::NoPassword,
                FileFault::Unreadable(source) => PasswordFileFault::Unreadable(source),
            })
        })?;
        let text = Zeroizing::new(String::from_utf8(bytes).map_err(|refused| {
            // The bytes are wiped too when they are no text.
            refused.into_bytes().zeroize();
            fault(PasswordFileFault::NoPassword)
        })?);
        // One line end is taken away, written as a line break or as a carriage return and one.
        let password = text.strip_suffix("\r\n").or_else(|| text.strip_suffix('\n')).unwrap_or(&text);
        Self::new(password.to_owned()).map_err(|_| fault(PasswordFileFault::NoPassword))
    }
}

impl Drop for Password {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

impl ZeroizeOnDrop for Password {}

/// Why [`Password::from_file`] gave no password. The message names the file and the fault, and
/// never what the file holds. Whoever reads the file adds where its path came from.
#[derive(Debug, thiserror::Error)]
#[error("the password file {path:?} {kind}")]
#[non_exhaustive]
pub struct PasswordFileError {
    /// The path of the file.
    pub path: PathBuf,
    /// The fault.
    pub kind: PasswordFileFault,
}

/// The fault of a [`PasswordFileError`].
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum PasswordFileFault {
    /// No file has the path.
    #[error("does not exist")]
    Missing,
    /// The path is a folder.
    #[error("is a folder")]
    Folder,
    /// The path leads to a named pipe or a socket.
    #[error("is a named pipe or a socket, not a file")]
    NotAFile,
    /// This user may not read the file.
    #[error("may not be read by this user")]
    Forbidden,
    /// The system could not read the file, for a reason that has no words of its own here.
    #[error("cannot be read ({0})")]
    Unreadable(io::Error),
    /// The file does not hold a password that follows the rules of [`Password`].
    #[error(
        "does not hold a password of 32 to 128 characters, each an ASCII letter, a digit, '-', '.', '_' or '~', with at most one line break at its end"
    )]
    NoPassword,
}

impl fmt::Debug for Password {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Password(hidden)")
    }
}

/// A password that breaks the rules of [`Password`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("a database password must be 32 to 128 characters, each an ASCII letter, a digit, '-', '.', '_' or '~'")]
#[non_exhaustive]
pub struct PasswordError;

/// The name of a database: a small ASCII letter, then small letters, digits and `_`, at most 63
/// characters in all. A statement can then hold the name in quotes as it is.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DatabaseName(String);

impl DatabaseName {
    /// The most characters a name has. PostgreSQL cuts a longer name.
    pub const LONGEST: usize = 63;

    /// The name `name`, when it follows the rules above.
    ///
    /// # Errors
    ///
    /// Fails when `name` is empty, longer than [`DatabaseName::LONGEST`], does not start with a
    /// small letter, or has a character other than a small letter, a digit and `_`.
    pub fn new(name: &str) -> Result<Self, DatabaseNameError> {
        let mut letters = name.chars();
        let starts_well = letters.next().is_some_and(|first| first.is_ascii_lowercase());
        let rest_is_allowed =
            letters.all(|letter| letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == '_');
        if starts_well && rest_is_allowed && name.len() <= Self::LONGEST {
            Ok(Self(name.to_owned()))
        } else {
            Err(DatabaseNameError)
        }
    }

    /// The database of an install: [`INSTALL_DATABASE`].
    #[must_use]
    pub fn install() -> Self {
        Self(INSTALL_DATABASE.to_owned())
    }

    /// The name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A database name that breaks the rules of [`DatabaseName`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error(
    "a database name must start with a small letter, have only small letters, digits and '_', and be at most 63 characters long"
)]
#[non_exhaustive]
pub struct DatabaseNameError;

/// Where a PostgreSQL server listens: a host name or an IP address, and a port.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Server {
    /// The host name or the IP address.
    host: String,
    /// The port.
    port: u16,
}

impl Server {
    /// The server at `host` and `port`.
    #[must_use]
    pub fn new(host: &str, port: u16) -> Self {
        Self { host: host.to_owned(), port }
    }

    /// The host name or the IP address.
    #[must_use]
    pub fn host(&self) -> &str {
        &self.host
    }

    /// The port.
    #[must_use]
    pub const fn port(&self) -> u16 {
        self.port
    }
}

/// How to log in to a database: where it is, which one, as whom and with which password.
///
/// Its `Debug` form shows all of it but the password.
#[derive(Clone)]
pub struct Login(PgConnectOptions);

impl Login {
    /// The login of `role`, with its password, to `database` on `server`, without TLS.
    #[must_use]
    pub fn new(server: &Server, database: &DatabaseName, role: Role, password: &Password) -> Self {
        // `new_without_pgpass` reads the environment, and every line below replaces what it read.
        // The module documentation names the two variables that still count.
        Self(
            PgConnectOptions::new_without_pgpass()
                .host(&server.host)
                .port(server.port)
                .username(role.name())
                .password(&password.0)
                .database(database.as_str())
                .ssl_mode(PgSslMode::Disable)
                .application_name(crate::NAME),
        )
    }

    /// The login of the superuser `user` of PostgreSQL, with its password, to
    /// [`MAINTENANCE_DATABASE`] on `server`, without TLS: what [`prepare`] needs.
    #[must_use]
    pub fn superuser(server: &Server, user: &str, password: &Password) -> Self {
        Self(
            PgConnectOptions::new_without_pgpass()
                .host(&server.host)
                .port(server.port)
                .username(user)
                .password(&password.0)
                .database(MAINTENANCE_DATABASE)
                .ssl_mode(PgSslMode::Disable)
                .application_name(crate::NAME),
        )
    }

    /// A login from options that sqlx made, such as a superuser's from a connection URL.
    ///
    /// sqlx fills what the options leave out from the environment and from a `.pgpass` file.
    /// The server itself uses [`Login::new`].
    #[must_use]
    pub const fn from_options(options: PgConnectOptions) -> Self {
        Self(options)
    }

    /// The name of the user it logs in as.
    #[must_use]
    pub fn user(&self) -> &str {
        self.0.get_username()
    }

    /// Opens one connection.
    async fn connect(&self) -> Result<PgConnection, DbError> {
        self.connect_with(self.0.clone()).await
    }

    /// Opens one connection that logs no statement, at any level of the server's logs.
    async fn connect_quietly(&self) -> Result<PgConnection, DbError> {
        self.connect_with(self.0.clone().disable_statement_logging()).await
    }

    /// Opens one connection to `database`, as this login's user, that logs no statement.
    async fn connect_quietly_to(&self, database: &DatabaseName) -> Result<PgConnection, DbError> {
        self.connect_with(self.0.clone().database(database.as_str()).disable_statement_logging()).await
    }

    /// Opens one connection with these options, which are this login's own.
    async fn connect_with(&self, options: PgConnectOptions) -> Result<PgConnection, DbError> {
        options.connect().await.map_err(|source| DbError::Connect { user: self.user().to_owned(), source })
    }
}

impl fmt::Debug for Login {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Login")
            .field("user", &self.0.get_username())
            .field("host", &self.0.get_host())
            .field("port", &self.0.get_port())
            .field("database", &self.0.get_database())
            .field("password", &"hidden")
            .finish()
    }
}

/// Why a database step failed.
///
/// The messages state the fault. Whoever calls a step adds what to do about it, because that
/// depends on where the step runs.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum DbError {
    /// The database could not be reached, or refused the login.
    #[error("cannot log in to the database as {user}: {}", words_of(.source))]
    Connect {
        /// The user of the login.
        user: String,
        /// What sqlx reported.
        source: sqlx::Error,
    },
    /// [`prepare`] was given a login that is not a superuser of PostgreSQL.
    #[error("{user} is not a superuser of PostgreSQL, and only a superuser may prepare the roles and the database")]
    NotSuperuser {
        /// The user of the login.
        user: String,
    },
    /// [`prepare`] was given a login to another database than [`MAINTENANCE_DATABASE`].
    #[error("the preparation must log in to the database postgres, and the login is to the database {database}")]
    NotTheMaintenanceDatabase {
        /// The database of the login.
        database: String,
    },
    /// Another preparation held the lock longer than [`prepare`] waits.
    #[error("another preparation of the database held its lock for longer than {} milliseconds", waited.as_millis())]
    Busy {
        /// How long it waited.
        waited: Duration,
    },
    /// One of the two roles holds another role, or another role holds it.
    #[error(
        "{member} is a member of {role}, and the roles of Observatory may neither hold another role nor be held; take it back with: REVOKE {role} FROM {member}"
    )]
    Membership {
        /// The role that holds the other.
        member: String,
        /// The role that is held.
        role: String,
    },
    /// A step was given a login of the wrong role.
    #[error("{task} needs the role {}, and the login is {found}", needed.name())]
    WrongRole {
        /// What the step does, such as "running the migrations".
        task: &'static str,
        /// The role it needs.
        needed: Role,
        /// The role it is logged in as.
        found: String,
    },
    /// The application's login may do more than the application role may: [`connect`] refuses it.
    #[error("the login of the server, observatory_app, {reason}, which it must not")]
    AppMayDoTooMuch {
        /// What it may do, such as "can act as `observatory_owner`".
        reason: &'static str,
    },
    /// The database exists and belongs to another role, so it is not one that [`prepare`] made.
    #[error("the database {database} exists and belongs to {owner}, not to {}", Role::Owner.name())]
    NotOurs {
        /// The name of the database.
        database: String,
        /// The role that owns it.
        owner: String,
    },
    /// The database exists with another encoding or locale than [`prepare`] makes.
    #[error(
        "the database {database} has {found}, and Observatory needs the encoding UTF8, PostgreSQL's built-in locale C.UTF-8, and C for LC_COLLATE and LC_CTYPE"
    )]
    WrongLocale {
        /// The name of the database.
        database: String,
        /// What it has, in words.
        found: String,
    },
    /// A statement failed.
    #[error("the database could not {task}: {}", words_of(.source))]
    Statement {
        /// What the statement does, such as "make the database".
        task: &'static str,
        /// What sqlx reported.
        source: sqlx::Error,
    },
    /// The migrations failed. Each migration runs in a transaction, so a failed one left nothing.
    #[error("the migrations failed: {}", words_of_migrate(.0))]
    Migrate(#[source] MigrateError),
    /// The system gave no random bytes for the salt of a password verifier.
    #[error("the system gave no random bytes for a password verifier: {0}")]
    Random(getrandom::Error),
}

/// What sqlx reported, in words for a person: for an error of PostgreSQL, its message alone.
///
/// sqlx's own words add PostgreSQL's place in its source code, such as `at line 1371`, which
/// names a line of a C file of PostgreSQL and helps nobody who reads the sentence.
pub(crate) fn words_of(error: &sqlx::Error) -> String {
    match error {
        sqlx::Error::Database(database) => format!("error returned from database: {}", database.message()),
        other => other.to_string(),
    }
}

/// What the migrations reported, in words for a person, as [`words_of`] gives them.
fn words_of_migrate(error: &MigrateError) -> String {
    match error {
        MigrateError::Execute(source) => format!("while executing migrations: {}", words_of(source)),
        MigrateError::ExecuteMigration(source, version) => {
            format!("while executing migration {version}: {}", words_of(source))
        }
        other => other.to_string(),
    }
}

/// The error of a statement that does `task`.
fn failed(task: &'static str) -> impl FnOnce(sqlx::Error) -> DbError {
    move |source| DbError::Statement { task, source }
}

/// Makes the two roles and the database, or sets them right again, waiting at most
/// [`PREPARE_WAIT`] for another preparation. See [`prepare_waiting`].
///
/// # Errors
///
/// As [`prepare_waiting`].
pub async fn prepare(
    superuser: &Login,
    database: &DatabaseName,
    owner: &Password,
    app: &Password,
) -> Result<(), DbError> {
    prepare_waiting(superuser, database, owner, app, PREPARE_WAIT).await
}

/// Makes the two roles and the database, or sets them right again, waiting at most `wait` for
/// another preparation.
///
/// `superuser` must be a superuser of PostgreSQL, logged in to [`MAINTENANCE_DATABASE`]. In this
/// order, all under the advisory lock [`PREPARE_LOCK`]:
///
/// 1. It refuses to go on when either role holds another role or is held by one.
/// 2. A role that does not exist is made with its password. A role that exists gets its password
///    and its attributes again, and loses every setting it has, for all databases and for each.
/// 3. It takes the rights to connect to `postgres` and `template1` from every role (see the
///    module documentation).
/// 4. The database is made for the owner when it does not exist, from `template0`, in UTF-8,
///    with the built-in locale `C.UTF-8` and `C` for `LC_COLLATE` and `LC_CTYPE`. A database that
///    exists must belong to the owner and have that encoding and those locales.
/// 5. In the database, it takes from every role the right to make a large object.
///
/// Safe to run again, also by several callers at once. Only the verifiers of the passwords reach
/// PostgreSQL, and nothing logs the statements that carry them.
///
/// # Errors
///
/// Fails when `superuser` cannot log in, is not a superuser or is logged in to another database,
/// when another preparation holds the lock for longer than `wait`, when a role holds or is held by
/// another role, when a statement fails, when the system gives no random bytes, and when the
/// database exists and belongs to another role or has another encoding or locale.
pub async fn prepare_waiting(
    superuser: &Login,
    database: &DatabaseName,
    owner: &Password,
    app: &Password,
    wait: Duration,
) -> Result<(), DbError> {
    // The verifiers are made before the lock is taken: making one takes thousands of rounds of
    // HMAC, and every other preparation waits while the lock is held.
    let verifiers = [
        (Role::Owner, scram::verifier(&owner.0).map_err(DbError::Random)?),
        (Role::App, scram::verifier(&app.0).map_err(DbError::Random)?),
    ];
    let mut connection = superuser.connect_quietly().await?;
    let prepared = prepare_with(&mut connection, superuser, database, wait, &verifiers).await;
    // The work is done, or it has failed. A failure to say goodbye to the server changes neither.
    // Closing the session also lets the lock go.
    drop(connection.close().await);
    prepared
}

/// The steps of [`prepare_waiting`], on the connection that it opened, in its order.
async fn prepare_with(
    connection: &mut PgConnection,
    superuser: &Login,
    database: &DatabaseName,
    wait: Duration,
    verifiers: &[(Role, String); 2],
) -> Result<(), DbError> {
    get_ready(connection, superuser.user(), wait).await?;
    prepare_the_server(connection, verifiers).await?;
    prepare_database(connection, database).await?;
    forbid_new_large_objects(superuser, database).await
}

/// Steps 1 of [`prepare_with`]: the checks of the login, the settings of the session and the lock.
async fn get_ready(connection: &mut PgConnection, user: &str, wait: Duration) -> Result<(), DbError> {
    check_the_login(connection, user).await?;
    quiet_the_session(connection).await?;
    lock(connection, wait).await
}

/// Steps 2 of [`prepare_with`]: the roles, and the two databases that every server has.
async fn prepare_the_server(connection: &mut PgConnection, verifiers: &[(Role, String); 2]) -> Result<(), DbError> {
    refuse_memberships(connection).await?;
    prepare_roles(connection, verifiers).await?;
    sqlx::raw_sql(CLOSE_THE_OTHER_DATABASES)
        .execute(connection)
        .await
        .map_err(failed("take the rights to the databases postgres and template1 from every role"))?;
    Ok(())
}

/// Fails unless the login is a superuser in [`MAINTENANCE_DATABASE`].
async fn check_the_login(connection: &mut PgConnection, user: &str) -> Result<(), DbError> {
    let (is_superuser, database): (bool, String) =
        sqlx::query_as("SELECT rolsuper, current_database()::text FROM pg_roles WHERE rolname = current_user")
            .fetch_one(&mut *connection)
            .await
            .map_err(failed("look up the role it is logged in as"))?;
    if !is_superuser {
        return Err(DbError::NotSuperuser { user: user.to_owned() });
    }
    if database != MAINTENANCE_DATABASE {
        return Err(DbError::NotTheMaintenanceDatabase { database });
    }
    Ok(())
}

/// Gives the session [`QUIET_SETTINGS`], for the session and not for one transaction.
async fn quiet_the_session(connection: &mut PgConnection) -> Result<(), DbError> {
    let names: Vec<&str> = QUIET_SETTINGS.iter().map(|(name, _)| *name).collect();
    let values: Vec<&str> = QUIET_SETTINGS.iter().map(|(_, value)| *value).collect();
    sqlx::query("SELECT set_config(name, value, false) FROM unnest($1::text[], $2::text[]) AS setting (name, value)")
        .bind(names)
        .bind(values)
        .execute(connection)
        .await
        .map_err(failed("turn its statement logs off"))?;
    Ok(())
}

/// Takes the advisory lock [`PREPARE_LOCK`] for the session, waiting at most `wait`.
async fn lock(connection: &mut PgConnection, wait: Duration) -> Result<(), DbError> {
    sqlx::query("SELECT set_config('lock_timeout', $1, false)")
        .bind(format!("{}ms", wait.as_millis().max(1)))
        .execute(&mut *connection)
        .await
        .map_err(failed("set how long it waits for the lock"))?;
    let locked = sqlx::query("SELECT pg_advisory_lock($1)").bind(PREPARE_LOCK).execute(connection).await;
    match locked {
        Ok(_) => Ok(()),
        Err(error)
            if error.as_database_error().and_then(sqlx::error::DatabaseError::code).as_deref()
                == Some(LOCK_NOT_AVAILABLE) =>
        {
            Err(DbError::Busy { waited: wait })
        }
        Err(error) => Err(failed("take the lock of the preparation")(error)),
    }
}

/// Fails when either role holds another role or is held by one, directly. A role that is held
/// through a chain is held directly by the first role of the chain, so this finds every chain.
async fn refuse_memberships(connection: &mut PgConnection) -> Result<(), DbError> {
    let names = [Role::Owner.name(), Role::App.name()];
    let found: Option<(String, String)> = sqlx::query_as(
        "SELECT pg_get_userbyid(m.member)::text, pg_get_userbyid(m.roleid)::text
         FROM pg_auth_members m
         WHERE m.member IN (SELECT oid FROM pg_roles WHERE rolname = ANY($1))
            OR m.roleid IN (SELECT oid FROM pg_roles WHERE rolname = ANY($1))
         ORDER BY 1, 2
         LIMIT 1",
    )
    .bind(&names[..])
    .fetch_optional(connection)
    .await
    .map_err(failed("look up the memberships of the roles"))?;
    match found {
        Some((member, role)) => Err(DbError::Membership { member, role }),
        None => Ok(()),
    }
}

/// Makes or changes the two roles and clears their settings, in one transaction.
async fn prepare_roles(connection: &mut PgConnection, verifiers: &[(Role, String); 2]) -> Result<(), DbError> {
    let mut transaction = connection.begin().await.map_err(failed("begin a transaction"))?;
    for (role, verifier) in verifiers {
        prepare_role(&mut transaction, *role, verifier).await?;
    }
    sqlx::raw_sql(RESET_ROLE_SETTINGS)
        .execute(&mut *transaction)
        .await
        .map_err(failed("clear the settings of the roles"))?;
    transaction.commit().await.map_err(failed("save the roles"))
}

/// Makes `role` with the password of `verifier`, or gives it that password and the attributes
/// again.
async fn prepare_role(connection: &mut PgConnection, role: Role, verifier: &str) -> Result<(), DbError> {
    let exists: bool = sqlx::query_scalar("SELECT EXISTS (SELECT FROM pg_roles WHERE rolname = $1)")
        .bind(role.name())
        .fetch_one(&mut *connection)
        .await
        .map_err(failed("look up a role"))?;
    let verb = if exists { "ALTER" } else { "CREATE" };
    // A statement about a role takes no parameters, so the values are written into it. The name
    // is one of two constants, and the verifier holds only base64, `$` and `:`.
    let statement = format!("{verb} ROLE {} WITH {ROLE_ATTRIBUTES} PASSWORD '{verifier}'", role.name());
    sqlx::raw_sql(AssertSqlSafe(statement)).execute(connection).await.map_err(failed("make or change a role"))?;
    Ok(())
}

/// What [`prepare`] finds of a database: its owner, encoding, locale provider, locale,
/// `LC_COLLATE` and `LC_CTYPE`.
type FoundDatabase = (String, String, String, Option<String>, String, String);

/// Makes the database for the owner when it does not exist. Refuses one of another owner, or with
/// another encoding or locale than [`DATABASE_LOCALE`].
async fn prepare_database(connection: &mut PgConnection, database: &DatabaseName) -> Result<(), DbError> {
    match find_database(connection, database).await? {
        Some(found) => check_database(database, found),
        None => make_database(connection, database).await,
    }
}

/// The owner, the encoding and the locales of `database`, or `None` when it does not exist.
async fn find_database(
    connection: &mut PgConnection,
    database: &DatabaseName,
) -> Result<Option<FoundDatabase>, DbError> {
    sqlx::query_as(
        "SELECT pg_get_userbyid(datdba)::text, pg_encoding_to_char(encoding)::text, datlocprovider::text,
                datlocale, datcollate::text, datctype::text
         FROM pg_database WHERE datname = $1",
    )
    .bind(database.as_str())
    .fetch_optional(connection)
    .await
    .map_err(failed("look up the database"))
}

/// Makes `database` for the owner, with [`DATABASE_LOCALE`].
async fn make_database(connection: &mut PgConnection, database: &DatabaseName) -> Result<(), DbError> {
    let (encoding, _, locale, collate, ctype) = DATABASE_LOCALE;
    // `CREATE DATABASE` takes no parameters and runs outside a transaction. The name follows the
    // rules of `DatabaseName`, so it needs no escaping inside its quotes.
    let statement = format!(
        "CREATE DATABASE \"{}\" OWNER {} TEMPLATE template0 ENCODING '{encoding}' LOCALE_PROVIDER builtin BUILTIN_LOCALE '{locale}' LC_COLLATE '{collate}' LC_CTYPE '{ctype}'",
        database.as_str(),
        Role::Owner.name()
    );
    sqlx::raw_sql(AssertSqlSafe(statement)).execute(connection).await.map_err(failed("make the database"))?;
    Ok(())
}

/// Fails unless the database that exists belongs to the owner and has [`DATABASE_LOCALE`].
fn check_database(database: &DatabaseName, found: FoundDatabase) -> Result<(), DbError> {
    let (owner, encoding, provider, locale, collate, ctype) = found;
    if owner != Role::Owner.name() {
        return Err(DbError::NotOurs { database: database.as_str().to_owned(), owner });
    }
    let found =
        (encoding.as_str(), provider.as_str(), locale.as_deref().unwrap_or(""), collate.as_str(), ctype.as_str());
    if found != DATABASE_LOCALE {
        let provider = match found.1 {
            "b" => "built-in",
            "i" => "ICU",
            "c" => "libc",
            other => other,
        };
        return Err(DbError::WrongLocale {
            database: database.as_str().to_owned(),
            found: format!(
                "the encoding {}, the {provider} locale provider with the locale '{}', and '{}' and '{}' for LC_COLLATE and LC_CTYPE",
                found.0, found.2, found.3, found.4
            ),
        });
    }
    Ok(())
}

/// Takes from every role the right to make a large object in `database`, as the superuser.
async fn forbid_new_large_objects(superuser: &Login, database: &DatabaseName) -> Result<(), DbError> {
    let mut connection = superuser.connect_quietly_to(database).await?;
    let done = sqlx::raw_sql(NO_NEW_LARGE_OBJECTS)
        .execute(&mut connection)
        .await
        .map_err(failed("take the right to make large objects from every role"));
    drop(connection.close().await);
    done.map(|_| ())
}

/// Fails unless `connection` is logged in as `role`.
async fn require_role(connection: &mut PgConnection, role: Role, task: &'static str) -> Result<(), DbError> {
    let found: String = sqlx::query_scalar("SELECT current_user::text")
        .fetch_one(connection)
        .await
        .map_err(failed("tell which role it is logged in as"))?;
    if found == role.name() { Ok(()) } else { Err(DbError::WrongRole { task, needed: role, found }) }
}

/// Fails unless `connection` is logged in as the application role, and that role is neither a
/// superuser nor able to act as the owner.
async fn require_the_application_alone(connection: &mut PgConnection) -> Result<(), DbError> {
    let (found, superuser, owner_too): (String, bool, bool) = sqlx::query_as(
        "SELECT current_user::text, rolsuper, pg_has_role(current_user, 'observatory_owner', 'MEMBER')
         FROM pg_roles WHERE rolname = current_user",
    )
    .fetch_one(connection)
    .await
    .map_err(failed("tell which role it is logged in as"))?;
    if found != Role::App.name() {
        return Err(DbError::WrongRole { task: "serving", needed: Role::App, found });
    }
    if superuser {
        return Err(DbError::AppMayDoTooMuch { reason: "is a superuser" });
    }
    if owner_too {
        return Err(DbError::AppMayDoTooMuch { reason: "can act as observatory_owner" });
    }
    Ok(())
}

/// The migrator for [`MIGRATIONS`]. It runs each migration in a transaction of its own, and
/// holds an advisory lock of the database while it runs, so two callers at once wait for each
/// other. It refuses to go on when the database has a migration that this program does not know,
/// as after a downgrade.
fn migrator() -> Migrator {
    let migrations = MIGRATIONS
        .iter()
        .map(|&(version, description, sql)| {
            Migration::new(version, Cow::Borrowed(description), MigrationType::Simple, sql.into_sql_str(), false)
        })
        .collect();
    Migrator::with_migrations(migrations)
}

/// Runs the migrations that have not run yet, as the owner. Safe to run again: a migration that
/// has run does not run again.
///
/// # Errors
///
/// Fails when `owner` cannot log in, is not the owner role, or a migration fails. It fails too
/// when a migration that ran has changed since, or the database has a migration that this
/// program does not know. The first migration fails on a database whose schema `public` is of the
/// old kind, or where a role that is not the owner passed on a right to the database or the schema.
pub async fn migrate(owner: &Login) -> Result<(), DbError> {
    let mut connection = owner.connect().await?;
    let migrated = migrate_with(&mut connection).await;
    // As in `prepare`: closing changes nothing about what was done.
    drop(connection.close().await);
    migrated
}

/// The work of [`migrate`], on a connection that it opened.
async fn migrate_with(connection: &mut PgConnection) -> Result<(), DbError> {
    require_role(connection, Role::Owner, "running the migrations").await?;
    migrator().run(connection).await.map_err(DbError::Migrate)
}

/// A pool of at most `connections` connections, as the application. A pool of 0 connections is
/// a pool of 1.
///
/// # Errors
///
/// Fails when `app` cannot log in or is not the application role, and when the application role
/// is a superuser or can act as the owner.
pub async fn connect(app: &Login, connections: u32) -> Result<PgPool, DbError> {
    let pool = PgPoolOptions::new()
        .max_connections(connections.max(1))
        .connect_with(app.0.clone())
        .await
        .map_err(|source| DbError::Connect { user: app.user().to_owned(), source })?;
    let checked = match pool.acquire().await {
        Ok(mut connection) => require_the_application_alone(&mut connection).await,
        Err(source) => Err(DbError::Connect { user: app.user().to_owned(), source }),
    };
    match checked {
        Ok(()) => Ok(pool),
        Err(error) => {
            pool.close().await;
            Err(error)
        }
    }
}

/// How the migrations that ran on a database compare with this program's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Schema {
    /// Exactly the migrations of this program ran.
    Current,
    /// Some migrations of this program have not run, or none: `admin migrate` runs them.
    Older,
    /// A migration ran that this program does not know: a newer program migrated the database.
    Newer,
}

impl Schema {
    /// What is wrong, in words for a log line or a sentence, or `None` when nothing is.
    #[must_use]
    pub const fn fault(self) -> Option<&'static str> {
        match self {
            Self::Current => None,
            Self::Older => {
                Some("the database has not had every migration of this program; run observatory-server admin migrate")
            }
            Self::Newer => Some(
                "a newer program migrated the database, so this program is older than the database; run the program that migrated it",
            ),
        }
    }
}

/// How the migrations that ran on the database of `connection` compare with this program's.
///
/// It reads the column `version` of sqlx's record of the migrations, which migration 4 lets the
/// application read. A database without that record, or one that migration 4 has not reached, so
/// that the role has no right to read it, is [`Schema::Older`]. It takes a connection that is
/// open, and not a pool: through a pool, a login that the database refuses for lack of a right
/// would look like the missing right to read the record.
///
/// # Errors
///
/// Fails when the statement fails for another reason, as when the connection has broken.
pub async fn schema(connection: &mut PgConnection) -> Result<Schema, DbError> {
    let found: Result<Vec<i64>, sqlx::Error> =
        sqlx::query_scalar("SELECT version FROM _sqlx_migrations ORDER BY version").fetch_all(connection).await;
    match found {
        Ok(versions) => Ok(compare_versions(&versions)),
        Err(error)
            if error
                .as_database_error()
                .and_then(sqlx::error::DatabaseError::code)
                .is_some_and(|code| code == UNDEFINED_TABLE || code == INSUFFICIENT_PRIVILEGE) =>
        {
            Ok(Schema::Older)
        }
        Err(source) => Err(DbError::Statement { task: "read which migrations have run", source }),
    }
}

/// How the versions `found` of a database compare with the versions of [`MIGRATIONS`].
fn compare_versions(found: &[i64]) -> Schema {
    let ours: Vec<i64> = MIGRATIONS.iter().map(|(version, _, _)| *version).collect();
    if found.iter().any(|version| !ours.contains(version)) {
        Schema::Newer
    } else if found == ours.as_slice() {
        Schema::Current
    } else {
        Schema::Older
    }
}

/// One connection of the server's pool, waiting at most [`ACQUIRE_WAIT`] for it.
///
/// Take the connection with this before the statements of a request, so that a failure to get
/// one is a [`DbError::Connect`], which the API answers with `not_ready`, and not a failed
/// statement. Through the pool, a login that the database refuses would look like one.
///
/// # Errors
///
/// [`DbError::Connect`] when no connection could be had in time: the database cannot be reached,
/// refused the login, or the pool's check of a new connection failed.
pub async fn connection(pool: &PgPool) -> Result<PoolConnection<Postgres>, DbError> {
    pool.acquire().await.map_err(|source| DbError::Connect { user: Role::App.name().to_owned(), source })
}

/// The pool of the server: at most `connections` connections as the application, made only when
/// one is needed. A pool of 0 connections is a pool of 1. Call it inside a tokio runtime.
///
/// Unlike [`connect`] it never fails, so the server starts while the database cannot be reached
/// yet, and `/readyz` says so until it can. Each new connection is checked as [`connect`] checks
/// its first: a login that is not the application role, or an application role that is a
/// superuser or can act as the owner, is closed again. A request waits at most [`ACQUIRE_WAIT`]
/// for a connection, while the pool tries again; then it fails with [`sqlx::Error::PoolTimedOut`].
#[must_use]
pub fn connect_lazily(app: &Login, connections: u32) -> PgPool {
    PgPoolOptions::new()
        .max_connections(connections.max(1))
        .acquire_timeout(ACQUIRE_WAIT)
        .after_connect(|connection, _| {
            Box::pin(async move {
                require_the_application_alone(connection)
                    .await
                    .map_err(|error| sqlx::Error::Configuration(Box::new(error)))
            })
        })
        .connect_lazy_with(app.0.clone())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::Path;

    use super::{
        DatabaseName, Login, MIGRATIONS, PREPARE_LOCK, Password, QUIET_SETTINGS, Role, Schema, Server, compare_versions,
    };

    #[test]
    fn the_roles_have_their_names() {
        assert_eq!(Role::Owner.name(), "observatory_owner");
        assert_eq!(Role::App.name(), "observatory_app");
    }

    #[test]
    fn a_password_has_32_to_128_characters_of_the_allowed_kinds() {
        for length in [Password::SHORTEST, 64, Password::LONGEST] {
            assert!(Password::new("a".repeat(length)).is_ok(), "{length}");
        }
        assert!(Password::new("AZaz09-._~".repeat(4)).is_ok());
        for length in [0, Password::SHORTEST - 1, Password::LONGEST + 1] {
            assert!(Password::new("a".repeat(length)).is_err(), "{length}");
        }
        // Each character that a statement, a URL or SCRAM would treat in a special way.
        for letter in [' ', '\'', '"', '\\', '$', '@', ':', '/', '%', '+', '\n', '\u{e9}', '\u{2028}'] {
            let text = format!("{}{letter}", "a".repeat(Password::SHORTEST));
            assert!(Password::new(text).is_err(), "{letter:?}");
        }
    }

    #[test]
    fn a_password_and_a_login_hide_the_password_from_debug() {
        let secret = "s3cret-s3cret-s3cret-s3cret-s3cret";
        let password = Password::new(secret.to_owned()).unwrap();
        assert_eq!(format!("{password:?}"), "Password(hidden)");

        let login = Login::new(&Server::new("db.internal", 5433), &DatabaseName::install(), Role::App, &password);
        let shown = format!("{login:?}");
        assert!(!shown.contains(secret), "{shown}");
        assert_eq!(
            shown,
            r#"Login { user: "observatory_app", host: "db.internal", port: 5433, database: Some("observatory"), password: "hidden" }"#
        );
        assert_eq!(login.user(), "observatory_app");
    }

    #[test]
    fn a_database_name_can_stand_in_a_statement_as_it_is() {
        for name in ["observatory", "a", "observatory_test_0f3a", &"a".repeat(DatabaseName::LONGEST)] {
            assert_eq!(DatabaseName::new(name).map(|name| name.as_str().to_owned()), Ok(name.to_owned()));
        }
        for name in ["", "Observatory", "9lives", "_x", "a-b", "a b", "a\"b", "a;b", "\u{e9}", &"a".repeat(64)] {
            assert!(DatabaseName::new(name).is_err(), "{name:?}");
        }
        assert_eq!(DatabaseName::install().as_str(), "observatory");
    }

    #[test]
    fn every_file_in_the_migrations_folder_is_in_the_list_in_order() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("migrations");
        let files: BTreeSet<String> =
            fs::read_dir(&folder).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
        let listed: BTreeSet<String> = MIGRATIONS
            .iter()
            .map(|(version, description, _)| format!("{version:04}_{}.sql", description.replace(' ', "_")))
            .collect();
        assert_eq!(files, listed);
        for (version, description, sql) in MIGRATIONS {
            let file = folder.join(format!("{version:04}_{}.sql", description.replace(' ', "_")));
            assert_eq!(fs::read_to_string(file).unwrap(), sql);
        }
        // The versions count up from 1, without a gap.
        let versions: Vec<i64> = MIGRATIONS.iter().map(|(version, _, _)| *version).collect();
        assert_eq!(versions, (1..=i64::try_from(MIGRATIONS.len()).unwrap()).collect::<Vec<_>>());
    }

    /// Each `interval '...'` of every migration, lower-cased.
    fn intervals(sql: &str) -> Vec<String> {
        let lower = sql.to_lowercase();
        lower.split("interval '").skip(1).map(|rest| rest.split('\'').next().unwrap_or_default().to_owned()).collect()
    }

    #[test]
    fn no_interval_of_a_migration_counts_in_days_or_longer() {
        // A day of PostgreSQL follows the clock changes of the session's time zone.
        let mut counted = 0;
        for (_, _, sql) in MIGRATIONS {
            for interval in intervals(sql) {
                counted += 1;
                for unit in ["day", "week", "mon", "year", "decade", "centur", "millenn"] {
                    assert!(!interval.contains(unit), "interval '{interval}' counts in {unit}s");
                }
            }
        }
        assert!(counted >= 6, "the migrations have intervals");
        assert_eq!(intervals("now() + interval '7 days' or INTERVAL '1 Hour'"), ["7 days", "1 hour"]);
    }

    #[test]
    fn the_versions_of_a_database_are_current_older_or_newer() {
        assert_eq!(compare_versions(&[1, 2, 3, 4, 5, 6]), Schema::Current);
        for older in [&[][..], &[1], &[1, 2, 3], &[1, 2, 4], &[1, 2, 3, 4], &[1, 2, 3, 4, 5]] {
            assert_eq!(compare_versions(older), Schema::Older, "{older:?}");
        }
        for newer in [&[1, 2, 3, 4, 5, 6, 7][..], &[1, 2, 3, 4, 5, 6, 9999], &[7]] {
            assert_eq!(compare_versions(newer), Schema::Newer, "{newer:?}");
        }
        assert_eq!(Schema::Current.fault(), None);
        assert!(Schema::Older.fault().is_some_and(|fault| fault.contains("admin migrate")));
        assert!(Schema::Newer.fault().is_some_and(|fault| fault.contains("older than the database")));
    }

    #[test]
    fn the_lock_key_spells_its_name_and_the_quiet_settings_are_unique() {
        assert_eq!(PREPARE_LOCK.to_be_bytes(), *b"obs-prep");
        let names: BTreeSet<&str> = QUIET_SETTINGS.iter().map(|(name, _)| *name).collect();
        assert_eq!(names.len(), QUIET_SETTINGS.len());
    }
}
