//! The admin commands: `prepare`, `migrate`, `setup-code` and `reset-admin`. The documentation of the parent
//! module lists them, who each logs in as, and their exit statuses.

use std::future::Future;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Subcommand};
use tokio::runtime::Builder;

use super::{FAILURE, PasswordFrom, Quoted, USAGE, app_login, fail, read_password};
use sqlx::migrate::MigrateError;
use zeroize::Zeroizing;

use crate::db::{self, DbError, Login, Role, Schema};
use crate::on_one_line;
use crate::reset::{self, MakeError};
use crate::settings::{DatabaseSettings, Settings};
use crate::setup::{self, Fault, ReplaceError};

/// The admin commands.
#[derive(Debug, Subcommand)]
pub(super) enum Admin {
    /// Make the two roles of the database with their passwords, or set them right again, and make the database, as PostgreSQL's superuser.
    Prepare(PrepareArgs),
    /// Run the migrations that have not run yet, as the owner role.
    Migrate(MigrateArgs),
    /// Make a new setup code, cancel the open one, and print the new one. Refused once the install is claimed.
    SetupCode(SettingsArgs),
    /// Make a one-time code with which the first org admin registers a new passkey, cancel the open one, and print the new one. Refused until the install is claimed.
    #[command(name = "reset-admin")]
    Reset(SettingsArgs),
}

/// The settings file, which every admin command reads.
#[derive(Debug, Args)]
pub(super) struct SettingsArgs {
    /// The settings file of the server. Its table `[database]` says where the database is.
    #[arg(long, value_name = "PATH")]
    config: PathBuf,
}

/// The options of `admin migrate`.
#[derive(Debug, Args)]
pub(super) struct MigrateArgs {
    #[command(flatten)]
    settings: SettingsArgs,

    /// The file with the password of the owner role, `observatory_owner`.
    #[arg(long, value_name = "PATH")]
    owner_password_file: PathBuf,
}

/// The options of `admin prepare`.
#[derive(Debug, Args)]
pub(super) struct PrepareArgs {
    #[command(flatten)]
    settings: SettingsArgs,

    /// The file with the password of PostgreSQL's superuser.
    #[arg(long, value_name = "PATH")]
    superuser_password_file: PathBuf,

    /// The file with the password of the owner role, `observatory_owner`. It is set as the role's password.
    #[arg(long, value_name = "PATH")]
    owner_password_file: PathBuf,

    /// The name of PostgreSQL's superuser.
    #[arg(long, value_name = "NAME", default_value = "postgres")]
    superuser: String,
}

/// Runs an admin command and returns its exit status.
pub(super) fn run(command: &Admin) -> ExitCode {
    match command {
        Admin::Prepare(arguments) => prepare(arguments),
        Admin::Migrate(arguments) => migrate(arguments),
        Admin::SetupCode(arguments) => setup_code(arguments),
        Admin::Reset(arguments) => reset_admin(arguments),
    }
}

/// A failure of an admin command: its exit status and its sentence.
type Failure = (u8, String);

/// Ends the command: status 0, or the failure's status and its sentence.
fn end(done: Result<(), Failure>) -> ExitCode {
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err((status, sentence)) => fail(status, &sentence),
    }
}

/// The settings of `path` and their `[database]`, or the failure of a settings file that
/// cannot be used.
fn database_of(path: &Path) -> Result<DatabaseSettings, Failure> {
    let settings = Settings::from_file(path).map_err(|error| (USAGE, error.to_string()))?;
    // `Settings::from_file` refuses a file without `[database]`, so this is never `None`.
    settings.database.ok_or_else(|| {
        (
            USAGE,
            format!(
                "The settings file {} has no table [database]; add it, as settings.example.toml shows.",
                Quoted(path)
            ),
        )
    })
}

/// The password of a file named on the command line, or the failure of a file that cannot be used.
fn password_of(path: &Path, option: &'static str) -> Result<db::Password, Failure> {
    read_password(path, PasswordFrom::Option(option)).map_err(|sentence| (USAGE, sentence))
}

/// Runs `work` to its end on a runtime of one thread.
fn on_a_runtime<T>(work: impl Future<Output = T>) -> Result<T, Failure> {
    let runtime = Builder::new_current_thread().enable_all().build().map_err(|error| {
        (
            FAILURE,
            format!(
                "The system gave the program no runtime ({}); free memory or raise the limits on threads and on open files, then run the command again.",
                on_one_line(&error.to_string())
            ),
        )
    })?;
    Ok(runtime.block_on(work))
}

/// `admin prepare`: the two roles and the database.
fn prepare(arguments: &PrepareArgs) -> ExitCode {
    end((|| {
        let database = database_of(&arguments.settings.config)?;
        let superuser = password_of(&arguments.superuser_password_file, "--superuser-password-file")?;
        let owner = password_of(&arguments.owner_password_file, "--owner-password-file")?;
        let app = read_password(&database.password_file, PasswordFrom::Settings(&arguments.settings.config))
            .map_err(|sentence| (USAGE, sentence))?;
        let login = Login::superuser(&database.server(), &arguments.superuser, &superuser);
        on_a_runtime(db::prepare(&login, &database.name, &owner, &app))?
            .map_err(|error| (FAILURE, explain(&error, &database, &arguments.settings.config)))
    })())
}

/// `admin migrate`: the migrations, as the owner.
fn migrate(arguments: &MigrateArgs) -> ExitCode {
    end((|| {
        let database = database_of(&arguments.settings.config)?;
        let owner = password_of(&arguments.owner_password_file, "--owner-password-file")?;
        let login = Login::new(&database.server(), &database.name, Role::Owner, &owner);
        on_a_runtime(db::migrate(&login))?
            .map_err(|error| (FAILURE, explain(&error, &database, &arguments.settings.config)))
    })())
}

/// `admin setup-code`: a new code, printed once on standard output.
fn setup_code(arguments: &SettingsArgs) -> ExitCode {
    end((|| {
        let database = database_of(&arguments.config)?;
        let login = app_login(&database, &arguments.config).map_err(|sentence| (USAGE, sentence))?;
        let made = on_a_runtime(async {
            let pool = db::connect(&login, 1).await.map_err(Made::Failed)?;
            let schema = match db::connection(&pool).await {
                Ok(mut connection) => db::schema(&mut connection).await,
                Err(error) => Err(error),
            };
            let made = match schema {
                Ok(Schema::Current) => setup::replace_code(&pool).await.map_err(Made::Refused),
                Ok(schema) => Err(Made::Schema(schema)),
                Err(error) => Err(Made::Failed(error)),
            };
            pool.close().await;
            made
        })?;
        let code = made.map_err(|error| match error {
            Made::Schema(Schema::Newer) => (
                FAILURE,
                "This program is older than the database, which a newer program migrated; run admin setup-code of that newer program.".to_owned(),
            ),
            Made::Schema(_) => (
                FAILURE,
                "The database has not had every migration of this program; run observatory-server admin migrate first, then run this command again.".to_owned(),
            ),
            Made::Failed(error) | Made::Refused(ReplaceError::Fault(Fault::Database(error))) => {
                (FAILURE, explain(&error, &database, &arguments.config))
            }
            Made::Refused(ReplaceError::AlreadyClaimed) => (
                FAILURE,
                CLAIMED.to_owned(),
            ),
            Made::Refused(fault) => (
                FAILURE,
                format!("No setup code was made ({}); run the command again.", on_one_line(&fault.to_string())),
            ),
        })?;
        // The code is saved by now. When it cannot be printed, nobody knows it, and a new run
        // replaces it. The text of the code is wiped once it is printed.
        let shown = Zeroizing::new(code.reveal());
        writeln!(io::stdout().lock(), "{}", shown.as_str()).map_err(|error| {
            (
                FAILURE,
                format!(
                    "The new setup code could not be written to standard output ({}); run the command again for another one.",
                    on_one_line(&error.to_string())
                ),
            )
        })
    })())
}

/// Why `admin setup-code` made no code.
enum Made {
    /// The pool could not be opened, or the versions could not be read.
    Failed(DbError),
    /// The database's migrations are not this program's.
    Schema(Schema),
    /// The replacement was refused, or failed.
    Refused(ReplaceError),
}

/// What `admin setup-code` says once the install is claimed.
const CLAIMED: &str = "The install is claimed already, so it needs no setup code: its first org admin's account exists. If that admin has lost the passkey, run observatory reset-admin for a code that makes a new one.";

/// What `admin reset-admin` says until the install is claimed.
const NOT_CLAIMED: &str = "The install is not claimed yet, so it has no first org admin to reset; claim it in the browser with the setup code, and run observatory setup-code for a new one.";

/// `admin reset-admin`: a new reset code for the first org admin's account, printed once on
/// standard output. It changes no passkey and no session: the code does, when it is used.
fn reset_admin(arguments: &SettingsArgs) -> ExitCode {
    end((|| {
        let database = database_of(&arguments.config)?;
        let login = app_login(&database, &arguments.config).map_err(|sentence| (USAGE, sentence))?;
        let made = on_a_runtime(async {
            let pool = db::connect(&login, 1).await.map_err(NoReset::Failed)?;
            let schema = match db::connection(&pool).await {
                Ok(mut connection) => db::schema(&mut connection).await,
                Err(error) => Err(error),
            };
            let made = match schema {
                Ok(Schema::Current) => reset::make_code(&pool).await.map_err(NoReset::Refused),
                Ok(schema) => Err(NoReset::Schema(schema)),
                Err(error) => Err(NoReset::Failed(error)),
            };
            pool.close().await;
            made
        })?;
        let code = made.map_err(|error| match error {
            NoReset::Schema(Schema::Newer) => (
                FAILURE,
                "This program is older than the database, which a newer program migrated; run admin reset-admin of that newer program.".to_owned(),
            ),
            NoReset::Schema(_) => (
                FAILURE,
                "The database has not had every migration of this program; run observatory-server admin migrate first, then run this command again.".to_owned(),
            ),
            NoReset::Failed(error) | NoReset::Refused(MakeError::Fault(reset::Fault::Database(error))) => {
                (FAILURE, explain(&error, &database, &arguments.config))
            }
            NoReset::Refused(MakeError::NotClaimed) => (FAILURE, NOT_CLAIMED.to_owned()),
            NoReset::Refused(fault) => (
                FAILURE,
                format!("No reset code was made ({}); run the command again.", on_one_line(&fault.to_string())),
            ),
        })?;
        // The code is saved by now. When it cannot be printed, nobody knows it, and a new run
        // replaces it. The text of the code is wiped once it is printed.
        let shown = Zeroizing::new(code.reveal());
        writeln!(io::stdout().lock(), "{}", shown.as_str()).map_err(|error| {
            (
                FAILURE,
                format!(
                    "The new reset code could not be written to standard output ({}); run the command again for another one.",
                    on_one_line(&error.to_string())
                ),
            )
        })
    })())
}

/// Why `admin reset-admin` made no code.
enum NoReset {
    /// The pool could not be opened, or the versions could not be read.
    Failed(DbError),
    /// The database's migrations are not this program's.
    Schema(Schema),
    /// The install is not claimed, or the command failed.
    Refused(MakeError),
}

/// The sentence for a step of the database that failed: what failed, in the words of the
/// database module, and what to do.
fn explain(error: &DbError, database: &DatabaseSettings, settings: &Path) -> String {
    let fault = on_one_line(&error.to_string());
    let fault = capitalised(&fault);
    let settings = Quoted(settings);
    match error {
        DbError::Connect { .. } => format!(
            "{fault}; check that PostgreSQL runs at {}:{}, as [database] of the settings file {settings} says, and that the password file holds the role's password, then run the command again.",
            database.host, database.port
        ),
        DbError::NotSuperuser { .. } => format!(
            "{fault}; give --superuser the name of PostgreSQL's superuser, and --superuser-password-file the file with its password."
        ),
        DbError::Busy { .. } => {
            format!("{fault}; wait until the other preparation has ended, then run the command again.")
        }
        DbError::Membership { .. } => format!("{fault}."),
        DbError::WrongRole { .. } | DbError::AppMayDoTooMuch { .. } => format!(
            "{fault}; run observatory-server admin prepare, which sets the two roles right, then run the command again."
        ),
        DbError::NotOurs { .. } | DbError::WrongLocale { .. } => format!(
            "{fault}; set name in [database] of the settings file {settings} to a database that admin prepare made, or to a name that no database has."
        ),
        DbError::Migrate(MigrateError::VersionMissing(_)) => format!(
            "{fault}; this program is older than the database, which a newer program migrated, so run admin migrate of that newer program."
        ),
        DbError::Migrate(_) => {
            format!("{fault}; fix what it reports, then run observatory-server admin migrate again.")
        }
        _ => format!(
            "{fault}; run the command again, and if it fails again, look for the cause in the log of PostgreSQL."
        ),
    }
}

/// The text with its first letter a capital, as a sentence starts.
fn capitalised(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

#[cfg(test)]
mod tests {
    use super::capitalised;

    #[test]
    fn a_sentence_starts_with_a_capital() {
        assert_eq!(capitalised("cannot log in"), "Cannot log in");
        assert_eq!(capitalised(""), "");
        assert_eq!(capitalised("\u{e9}t\u{e9}"), "\u{c9}t\u{e9}");
    }
}
