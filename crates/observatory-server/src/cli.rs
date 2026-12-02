//! The command line of the `observatory-server` program.
//!
//! ```text
//! observatory-server serve --config <PATH>
//! observatory-server serve --local [--port <PORT>]
//! observatory-server admin prepare --config <PATH> --superuser-password-file <PATH> --owner-password-file <PATH> [--superuser <NAME>]
//! observatory-server admin migrate --config <PATH> --owner-password-file <PATH>
//! observatory-server admin setup-code --config <PATH>
//! observatory-server admin reset-admin --config <PATH>
//! observatory-server healthcheck --config <PATH>
//! observatory-server status --config <PATH>
//! observatory-server --version
//! ```
//!
//! `serve --config` reads the settings file at `<PATH>`. An install starts the server this
//! way. `serve --local` uses built-in settings for one machine: it listens on `127.0.0.1`,
//! on port 8080 unless `--port` names another, and `--port 0` lets the system choose. It has no
//! database: it answers its health addresses, `/readyz` says it is not ready, and every route of
//! the API answers `not_ready`. A server with a database needs a settings file.
//! `serve` takes exactly one of `--config` and `--local`, and `--port` only with `--local`.
//!
//! # The admin commands
//!
//! Each does its work on the database of the settings file and ends. An install runs them on the
//! server, inside the server's container, in this order: `prepare`, `migrate`, then `setup-code`
//! for the first code. Each may run again: `prepare` and `migrate` then change nothing they did
//! before, and `setup-code` replaces the open code. `reset-admin` runs later, when the first org
//! admin has lost the passkey: it makes a reset code, and replaces the open one ([`crate::reset`]).
//!
//! | Command | Logs in as | Needs |
//! |---|---|---|
//! | `prepare` | PostgreSQL's superuser, `postgres` unless `--superuser` names another, in the database `postgres` | The superuser's and the owner's password files on the command line, and the application's from the settings. It sets the passwords of both roles |
//! | `migrate` | The owner role, `observatory_owner` | The owner's password file on the command line |
//! | `setup-code` | The application role, `observatory_app`, as `serve` does | The settings alone. It prints the new code on standard output, and nothing else: the code once, as `XXXX-XXXX` and a line break |
//! | `reset-admin` | The application role, as `setup-code` does | The settings alone, and the database: the server need not run. It prints the new reset code as `setup-code` prints its code |
//!
//! `setup-code` refuses once the install is claimed, with a sentence that names
//! `observatory reset-admin`; `reset-admin` refuses until the install is claimed, with a sentence
//! that names `observatory setup-code`. Each refuses too when the database's migrations are not exactly this
//! program's: when some have not run, its sentence says to run `admin migrate` first, and when a
//! newer program migrated the database, it says that this program is the older one. The superuser's and the owner's passwords are in no setting, so
//! `serve` never holds them. No admin command writes a log line.
//!
//! # The probes
//!
//! `healthcheck` and `status` ask the running server at the address of its settings file, on the
//! machine itself, with one `GET` each: `/readyz`, and `/api/v1/status` with the `Host` of
//! `public_address`. The container's health check runs `healthcheck`, which prints `ready` and
//! ends with status 0 when the server is ready. The host tool runs `status` inside the running
//! container, and it prints `claimed` or `not claimed`. Neither reads a password file or writes a
//! log line. `src/cli/probe.rs` has the details.
//!
//! # Exit status
//!
//! | Status | Meaning |
//! |---|---|
//! | 0 | The server stopped after SIGTERM or Ctrl-C, or an admin command did its work. Also after `--help` and `--version`. |
//! | 2 | The command line is wrong, or the settings file or a password file cannot be used. |
//! | 1 | Anything else, for example the port is in use, the system gives the server too few files or threads to start, the database cannot be reached, the install is claimed and `setup-code` refuses, the install is not claimed and `reset-admin` refuses, the database's migrations are not this program's, or a probe finds the server not ready or not answering. |
//!
//! Every failure is one sentence on standard error, after `error: `, that says what to do.
//! For a wrong command line the sentence is clap's, followed by the usage. Standard output
//! carries only the log lines, the texts of `--help` and `--version`, the code that
//! `admin setup-code` or `admin reset-admin` prints, and the one line of a probe.
//!
//! # What the start needs from the system
//!
//! `serve` first asks the system for [`FILES_TO_START`] open files at once, and gives them
//! back. A limit on open files that is too low (`ulimit -n`) is then a failure with a
//! sentence, before anything else is done. Without the question, the limit would show
//! half-way through the start, inside a library that ends the program on it with a panic.
//!
//! The same library panics when the system gives it too few threads. That panic becomes a
//! failure with a sentence too, and it is one log line, as every panic is. When the system
//! gave some of the threads and not all, the library does not come back from its panic at
//! all. The worker threads are therefore started by a thread of their own, and `serve` waits
//! for it for at most [`RUNTIME_START_LIMIT`], so that this start ends too, with the sentence.

use std::any::Any;
use std::ffi::OsString;
use std::fmt;
use std::io::{self, Write};
use std::os::unix::net::UnixStream;
use std::panic::{self, UnwindSafe};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

mod admin;
mod probe;

use clap::{Args, Parser, Subcommand};
use tokio::runtime::{Builder, Runtime};
use tracing::debug;

use crate::db::{Login, Password, PasswordFileError, Role};
use crate::logging::{self, InitError};
use crate::server::{self, ServeError};
use crate::settings::{DatabaseSettings, LOCAL_PORT, Settings, SettingsError};
use crate::{NAME, VERSION, on_one_line};

/// The exit status for a wrong command line and for a settings file that cannot be used.
const USAGE: u8 = 2;

/// The exit status for every other failure.
const FAILURE: u8 = 1;

/// How many pairs of sockets `serve` opens at once to learn whether the limit on open files
/// leaves it enough. Each pair is two files.
const SOCKET_PAIRS_TO_START: usize = 8;

/// How many files the server must be able to open when it starts, beside the ones it has.
///
/// The start itself opens seven: for the port, for the stop signals and for waiting on the
/// system. The number here is more than that on purpose. It leaves room for a change in the
/// libraries, and a server that could start and then open no file for its first connection
/// is of no use.
pub const FILES_TO_START: usize = 2 * SOCKET_PAIRS_TO_START;

/// How long the start of the worker threads may take. It takes about a millisecond. The
/// limit only ends a start that would otherwise wait for ever: the module documentation
/// says when that happens.
pub const RUNTIME_START_LIMIT: Duration = Duration::from_secs(10);

/// The Observatory server.
#[derive(Debug, Parser)]
#[command(name = NAME, version = VERSION)]
struct Cli {
    /// What the program does.
    #[command(subcommand)]
    command: Command,
}

/// The commands of the program.
#[derive(Debug, Subcommand)]
enum Command {
    /// Run the server until Ctrl-C or SIGTERM stops it.
    Serve(ServeArgs),
    /// Work on the database of an install, then end. An install runs these inside the server's container.
    #[command(subcommand)]
    Admin(admin::Admin),
    /// Ask the running server at the address of its settings whether it is ready, and end with status 0 when it is. The container's health check runs it.
    Healthcheck(probe::ProbeArgs),
    /// Ask the running server at the address of its settings whether the install is claimed, and print "claimed" or "not claimed".
    Status(probe::ProbeArgs),
}

/// The options of `serve`.
#[derive(Debug, Args)]
struct ServeArgs {
    /// Where the settings come from.
    #[command(flatten)]
    source: SourceArgs,

    /// With --local, listen on this port and not on 8080. 0 lets the system choose a free port.
    #[arg(long, value_name = "PORT", conflicts_with = "config")]
    port: Option<u16>,
}

/// Where `serve` takes its settings from. Exactly one of the two must be given.
#[derive(Debug, Args)]
#[group(required = true, multiple = false)]
struct SourceArgs {
    /// Read the settings from this file.
    #[arg(long, value_name = "PATH")]
    config: Option<PathBuf>,

    /// Use the built-in settings for one machine: listen on 127.0.0.1, port 8080.
    #[arg(long)]
    local: bool,
}

/// Where the settings of one `serve` come from, after the command line was checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Source<'a> {
    /// `--local`, with the port from `--port` or the default.
    Local {
        /// The port to listen on.
        port: u16,
    },
    /// `--config`, with its path.
    File(&'a Path),
}

/// A path as a sentence shows it: in quotes, with every control character escaped.
///
/// This is the `Debug` form of the path, which the sentences of
/// [`SettingsError`] use too. A path with a space or a line break stays readable and on one line.
struct Quoted<'a>(&'a Path);

impl fmt::Display for Quoted<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.0, formatter)
    }
}

impl ServeArgs {
    /// Where the settings come from. clap has made sure that exactly one source was given.
    fn source(&self) -> Source<'_> {
        self.source
            .config
            .as_deref()
            .map_or_else(|| Source::Local { port: self.port.unwrap_or(LOCAL_PORT) }, Source::File)
    }
}

impl Source<'_> {
    /// The settings of this source.
    fn settings(self) -> Result<Settings, SettingsError> {
        match self {
            Self::Local { port } => Ok(Settings::local(port)),
            Self::File(path) => Settings::from_file(path),
        }
    }

    /// How to make the server listen on `port`, which is a description such as `another port`.
    fn listen_on(self, port: &str) -> String {
        match self {
            Self::Local { .. } => format!("choose {port} with --port"),
            Self::File(path) => format!("set {port} in \"listen\" in the settings file {}", Quoted(path)),
        }
    }

    /// What to do about the public address: change it in the settings file to `what`.
    fn set_the_address(self, what: &str) -> String {
        match self {
            Self::Local { .. } => format!("run the server with a settings file whose public_address is {what}"),
            Self::File(path) => format!("set public_address in the settings file {} to {what}", Quoted(path)),
        }
    }

    /// The sentence for a failure of `serve`: what went wrong, and what to do.
    ///
    /// What to do depends on the source. With `--local` the port comes from `--port`, and
    /// with `--config` the address and the port come from the settings file.
    ///
    /// An address that cannot be opened has four cases, told apart by the kind of the
    /// system's error. The port is the fault when the address is in use, and when the port is
    /// below 1024 and the user may not open it. The address is the fault when the machine
    /// does not have it. Every other kind gets the system's own words and what can be
    /// changed, and no guess at which of the two is wrong.
    fn explain(self, error: &ServeError) -> String {
        match error {
            ServeError::Listen { address, source } => match (source.kind(), self) {
                (io::ErrorKind::AddrInUse, _) => format!(
                    "The address {address} is already in use; stop the program that uses it, or {}.",
                    self.listen_on("another port")
                ),
                (io::ErrorKind::PermissionDenied, _) if address.port() < 1024 => format!(
                    "This user may not listen on port {}; {}.",
                    address.port(),
                    self.listen_on("a port from 1024 up")
                ),
                (io::ErrorKind::AddrNotAvailable, Self::File(path)) => format!(
                    "This machine has no address {}; change \"listen\" in the settings file {} to an address of this machine, or to 0.0.0.0 for every address.",
                    address.ip(),
                    Quoted(path)
                ),
                // With `--local` the address is the program's own, so only the port can be changed.
                (_, Self::Local { .. }) => format!(
                    "The server cannot listen on {address} ({source}); fix what the system reports, or choose another port with --port."
                ),
                (_, Self::File(path)) => format!(
                    "The server cannot listen on {address} ({source}); fix what the system reports, or change the address or the port in \"listen\" in the settings file {}.",
                    Quoted(path)
                ),
            },
            ServeError::Signals(source) => {
                format!("The server cannot watch for the stop signals ({source}); start it again.")
            }
            ServeError::Serve(source) => format!("The server stopped on a system error ({source}); start it again."),
            ServeError::NoRelyingParty { address } => format!(
                "The server cannot make passkeys at {address}; {}.",
                self.set_the_address("an https address with a host name that browsers take as it is")
            ),
            ServeError::OtherRelyingParty { address, ids } => format!(
                "The install's passkeys were made for {ids}, and the public address is {address}; a passkey works for its own host alone, so {}. A port may change. To keep the new host, run observatory reset-admin, start the server again within the 24 hours of its code, and make a new passkey with the code at the new address.",
                self.set_the_address(&format!("an address with the host {ids}"))
            ),
        }
    }
}

/// Runs the program with these arguments, the program's own name first, and returns its
/// exit status. `main` passes the arguments of the process.
///
/// The module documentation lists the commands and the exit statuses. The function never
/// ends the process itself: it returns, so that every value is dropped in order.
pub fn run<I, T>(arguments: I) -> ExitCode
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    match Cli::try_parse_from(arguments) {
        Ok(Cli { command: Command::Serve(arguments) }) => serve(&arguments),
        Ok(Cli { command: Command::Admin(command) }) => admin::run(&command),
        Ok(Cli { command: Command::Healthcheck(arguments) }) => probe::healthcheck(&arguments),
        Ok(Cli { command: Command::Status(arguments) }) => probe::status(&arguments),
        Err(refusal) => print_refusal(&refusal),
    }
}

/// Where the path of a password file came from, as a sentence names it.
#[derive(Debug, Clone, Copy)]
enum PasswordFrom<'a> {
    /// `password_file` in `[database]` of the settings file at this path.
    Settings(&'a Path),
    /// The option of the command line with this name, such as `--owner-password-file`.
    Option(&'static str),
}

/// The password in the file at `path`, or the sentence of a failure that names the file, the
/// fault and where the path came from.
fn read_password(path: &Path, from: PasswordFrom<'_>) -> Result<Password, String> {
    Password::from_file(path).map_err(|error| explain_password_file(&error, from))
}

/// The sentence for a password file that cannot be used.
fn explain_password_file(error: &PasswordFileError, from: PasswordFrom<'_>) -> String {
    let fix = match from {
        PasswordFrom::Settings(settings) => {
            format!("check password_file in [database] of the settings file {}", Quoted(settings))
        }
        PasswordFrom::Option(option) => format!("check the path given to {option}"),
    };
    format!("The password file {} {}; {fix}.", Quoted(&error.path), on_one_line(&error.kind.to_string()))
}

/// The login of the application role to the database of `database`, with the password from its
/// password file.
fn app_login(database: &DatabaseSettings, settings: &Path) -> Result<Login, String> {
    let password = read_password(&database.password_file, PasswordFrom::Settings(settings))?;
    Ok(Login::new(&database.server(), &database.name, Role::App, &password))
}

/// Prints what clap answers in place of a parsed command line, and returns the exit status.
///
/// The answer is the text of `--help` or `--version` on standard output, which is no
/// failure, or a usage error on standard error.
fn print_refusal(refusal: &clap::Error) -> ExitCode {
    let printed = refusal.print();
    if refusal.use_stderr() {
        ExitCode::from(USAGE)
    } else if printed.is_ok() {
        ExitCode::SUCCESS
    } else {
        // The help or the version was asked for and could not be written.
        ExitCode::from(FAILURE)
    }
}

/// The sentence for logs that could not be started.
fn explain_logs(error: &InitError) -> String {
    match error {
        InitError::NoThread(source) => format!(
            "The system gave the server no thread for its logs ({source}); free memory or raise the limit on threads, then start it again."
        ),
        InitError::AlreadyStarted(source) => {
            format!("The server cannot start its logs ({source}); start it again.")
        }
    }
}

/// Asks the system for [`FILES_TO_START`] open files at once, and gives them back.
///
/// The module documentation says why. A pair of sockets is two files that need nothing
/// else from the system: no path and no port.
fn open_the_files_to_start() -> io::Result<()> {
    // The pairs are held together until all of them are open, and closed together here.
    let all_at_once: Vec<(UnixStream, UnixStream)> =
        (0..SOCKET_PAIRS_TO_START).map(|_| UnixStream::pair()).collect::<io::Result<_>>()?;
    drop(all_at_once);
    Ok(())
}

/// Starts the worker threads and what they need to wait on the system.
fn start_runtime() -> Result<Runtime, String> {
    start_within(RUNTIME_START_LIMIT, || Builder::new_multi_thread().enable_all().build())
}

/// Runs `build` on a thread of its own and waits for the runtime for at most `limit`.
///
/// The library reports some refusals of the system as an error and panics on others: when
/// the system gives it too few threads, and when it gives it no file for the stop signals.
/// After some of those panics it never comes back: it waits for the worker threads that it
/// did start, and they never end. On the thread of `serve` that would hold the program for
/// ever, with a log line about a panic and no sentence. On a thread of its own it only
/// holds that thread, and `serve` goes on to its sentence when the time is up.
fn start_within<B>(limit: Duration, build: B) -> Result<Runtime, String>
where
    B: FnOnce() -> io::Result<Runtime> + UnwindSafe + Send + 'static,
{
    let (tell, told) = mpsc::channel();
    let starter = thread::Builder::new().name("runtime-start".to_owned()).spawn(move || {
        // When this fails, the wait below is over, and the start has failed already.
        let _told_or_given_up = tell.send(panic::catch_unwind(build));
    });
    if let Err(error) = starter {
        return Err(too_few_threads_or_files(&error));
    }
    told.recv_timeout(limit).map_or_else(
        |_| Err(too_few_threads_or_files(&format_args!("the worker threads had not started after {limit:?}"))),
        runtime_or_sentence,
    )
}

/// The runtime, or the sentence for a runtime that could not be started. An error of the
/// library and a panic of the library end in the same sentence, with its words in it.
fn runtime_or_sentence(started: thread::Result<io::Result<Runtime>>) -> Result<Runtime, String> {
    match started {
        Ok(Ok(runtime)) => Ok(runtime),
        Ok(Err(error)) => Err(too_few_threads_or_files(&error)),
        Err(panic) => Err(too_few_threads_or_files(&reason_of(panic.as_ref()))),
    }
}

/// The sentence for a runtime that could not be started, with the reason on its one line.
fn too_few_threads_or_files(reason: &dyn fmt::Display) -> String {
    format!(
        "The system gave the server too few threads or files to start ({}); free memory or raise the limits on threads and on open files, then start it again.",
        on_one_line(&reason.to_string())
    )
}

/// The message of a panic, as far as the panic carried one as text.
fn reason_of(panic: &(dyn Any + Send)) -> &str {
    panic
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| panic.downcast_ref::<&str>().copied())
        .unwrap_or("the library gave no reason")
}

/// Runs `serve`: loads the settings, starts the logs and serves until the server is stopped.
fn serve(arguments: &ServeArgs) -> ExitCode {
    let source = arguments.source();
    // First of all, because every later step opens files: the settings file among them.
    if let Err(error) = open_the_files_to_start() {
        return fail(
            FAILURE,
            &format!(
                "The server cannot open the {FILES_TO_START} files that it needs to start ({error}); raise the limit on open files (ulimit -n), then start it again."
            ),
        );
    }
    let settings = match source.settings() {
        Ok(settings) => settings,
        Err(error) => return fail(USAGE, &error.to_string()),
    };
    if let (Some(folder), Source::File(path)) = (&settings.server.web_app, source)
        && let Err(sentence) = check_web_app(folder, path)
    {
        return fail(USAGE, &sentence);
    }
    // A settings file always has `[database]`; `--local` has none. The password is read once, here.
    let database = match (&settings.database, source) {
        (Some(database), Source::File(path)) => match app_login(database, path) {
            Ok(login) => Some(login),
            Err(sentence) => return fail(USAGE, &sentence),
        },
        _ => None,
    };
    let log = match logging::init(settings.log.level) {
        Ok(log) => log,
        Err(error) => return fail(FAILURE, &explain_logs(&error)),
    };
    log_settings(&settings);
    let runtime = match start_runtime() {
        Ok(runtime) => runtime,
        Err(sentence) => {
            // A panic of the library is a log line by now. It gets the same wait as the last
            // lines of a server that stops.
            log.drain();
            return fail(FAILURE, &sentence);
        }
    };
    let served = runtime.block_on(server::run(&settings, database.as_ref()));
    // A request that is still open after the time to finish must not keep the process
    // alive, so the runtime ends without waiting for its tasks.
    runtime.shutdown_background();
    // The last lines, `stopped` among them, may still wait for a reader that fell behind.
    // The wait has an end, so a reader that never reads does not hold the stop up.
    log.drain();
    match served {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // An address that the settings may not have is a settings file that cannot be used.
            let status = match error {
                ServeError::NoRelyingParty { .. } | ServeError::OtherRelyingParty { .. } => USAGE,
                _ => FAILURE,
            };
            fail(status, &source.explain(&error))
        }
    }
}

/// Checks that `folder`, the web app's folder from the settings file at `settings`, holds the
/// page `index.html`, so that a wrong path stops the start with a sentence and not every visitor
/// with `not_found`.
fn check_web_app(folder: &Path, settings: &Path) -> Result<(), String> {
    if folder.join("index.html").is_file() {
        return Ok(());
    }
    Err(format!(
        "The web app's folder {} holds no index.html; set web_app in [server] of the settings file {} to the folder that nsh package app --target web wrote.",
        Quoted(folder),
        Quoted(settings)
    ))
}

/// The `settings loaded` line at the level `debug`. The settings hold no secret, so they may be
/// logged; the line shows which values are in use. The database is `none` for `serve --local`.
fn log_settings(settings: &Settings) {
    let database = settings.database.as_ref().map_or_else(
        || "none".to_owned(),
        |database| format!("{}:{}/{}", database.host, database.port, database.name.as_str()),
    );
    let web_app =
        settings.server.web_app.as_ref().map_or_else(|| "none".to_owned(), |folder| folder.display().to_string());
    debug!(
        listen = %settings.server.listen,
        public_address = %settings.server.public_address,
        web_app,
        database,
        log_level = settings.log.level.name(),
        "settings loaded"
    );
}

/// Writes the one sentence of a failure to standard error and returns the exit status.
fn fail(status: u8, sentence: &str) -> ExitCode {
    // When standard error cannot be written, there is nobody to tell. The exit status still
    // says that the program failed, and how.
    drop(writeln!(io::stderr().lock(), "error: {sentence}"));
    ExitCode::from(status)
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::net::SocketAddr;
    use std::path::Path;
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    use clap::Parser;
    use clap::error::ErrorKind;

    use super::{
        Cli, Command, FILES_TO_START, Source, explain_logs, open_the_files_to_start, runtime_or_sentence,
        start_runtime, start_within,
    };
    use crate::logging::InitError;
    use crate::server::ServeError;

    /// Parses `observatory-server serve <arguments>`, or returns the kind of clap's refusal.
    fn serve(arguments: &[&str]) -> Result<Cli, ErrorKind> {
        Cli::try_parse_from([&["observatory-server", "serve"], arguments].concat()).map_err(|refusal| refusal.kind())
    }

    /// Asserts that `serve <arguments>` is accepted and takes its settings from `expected`.
    fn assert_source(arguments: &[&str], expected: Source<'_>) {
        let cli = serve(arguments).expect("the command line is accepted");
        let Command::Serve(serve) = &cli.command else { unreachable!("`serve` parses as serve") };
        assert_eq!(serve.source(), expected, "{arguments:?}");
    }

    /// Parses `observatory-server admin <arguments>`, or returns the kind of clap's refusal.
    fn admin(arguments: &[&str]) -> Result<Cli, ErrorKind> {
        Cli::try_parse_from([&["observatory-server", "admin"], arguments].concat()).map_err(|refusal| refusal.kind())
    }

    #[test]
    fn the_admin_commands_take_the_settings_file_and_the_password_files_they_need() {
        for arguments in [
            &["setup-code", "--config", "s.toml"][..],
            &["reset-admin", "--config", "s.toml"],
            &["migrate", "--config", "s.toml", "--owner-password-file", "/o"],
            &["prepare", "--config", "s.toml", "--owner-password-file", "/o", "--superuser-password-file", "/s"],
            &[
                "prepare",
                "--config",
                "s.toml",
                "--owner-password-file",
                "/o",
                "--superuser-password-file",
                "/s",
                "--superuser",
                "admin",
            ],
        ] {
            let cli = admin(arguments).expect("the command line is accepted");
            assert!(matches!(cli.command, Command::Admin(_)), "{arguments:?}");
        }
        for (arguments, kind) in [
            (&[][..], ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand),
            (&["setup-code"], ErrorKind::MissingRequiredArgument),
            (&["setup-code", "--config", "s.toml", "--owner-password-file", "/o"], ErrorKind::UnknownArgument),
            (&["migrate", "--config", "s.toml"], ErrorKind::MissingRequiredArgument),
            (&["prepare", "--config", "s.toml", "--owner-password-file", "/o"], ErrorKind::MissingRequiredArgument),
            (&["reset-admin"], ErrorKind::MissingRequiredArgument),
            (&["reset-admin", "--config", "s.toml", "--owner-password-file", "/o"], ErrorKind::UnknownArgument),
            (&["reset", "--config", "s.toml"], ErrorKind::InvalidSubcommand),
            (&["setup-code", "--local"], ErrorKind::UnknownArgument),
        ] {
            assert_eq!(admin(arguments).map(drop), Err(kind), "{arguments:?}");
        }
    }

    fn refusal(arguments: &[&str]) -> ErrorKind {
        serve(arguments).expect_err("the command line is refused")
    }

    fn listen_failure(kind: io::ErrorKind, address: &str) -> ServeError {
        let address: SocketAddr = address.parse().expect("the test address is valid");
        ServeError::Listen { address, source: io::Error::from(kind) }
    }

    #[test]
    fn serve_takes_a_settings_file() {
        assert_source(
            &["--config", "/etc/observatory/settings.toml"],
            Source::File(Path::new("/etc/observatory/settings.toml")),
        );
        assert_source(&["--config=relative.toml"], Source::File(Path::new("relative.toml")));
    }

    #[test]
    fn serve_local_listens_on_port_8080_unless_port_names_another() {
        assert_source(&["--local"], Source::Local { port: 8080 });
        assert_source(&["--local", "--port", "9000"], Source::Local { port: 9000 });
        assert_source(&["--port", "0", "--local"], Source::Local { port: 0 });
        assert_source(&["--local", "--port=65535"], Source::Local { port: 65535 });
    }

    #[test]
    fn serve_refuses_neither_source_and_both() {
        assert_eq!(refusal(&[]), ErrorKind::MissingRequiredArgument);
        assert_eq!(refusal(&["--local", "--config", "settings.toml"]), ErrorKind::ArgumentConflict);
        assert_eq!(refusal(&["--config", "settings.toml", "--local"]), ErrorKind::ArgumentConflict);
    }

    #[test]
    fn serve_refuses_a_port_without_local() {
        assert_eq!(refusal(&["--port", "9000"]), ErrorKind::MissingRequiredArgument);
        assert_eq!(refusal(&["--config", "settings.toml", "--port", "9000"]), ErrorKind::ArgumentConflict);
        assert_eq!(refusal(&["--port", "9000", "--config", "settings.toml"]), ErrorKind::ArgumentConflict);
    }

    #[test]
    fn serve_refuses_a_port_that_is_no_port() {
        for port in ["65536", "eighty", "80.5", "0x50", " 80", ""] {
            assert_eq!(refusal(&["--local", "--port", port]), ErrorKind::ValueValidation, "{port:?}");
        }
        assert_eq!(refusal(&["--local", "--port=-1"]), ErrorKind::ValueValidation);
        // clap reads `-1` after a space as an option of its own, and there is none of that name.
        assert_eq!(refusal(&["--local", "--port", "-1"]), ErrorKind::UnknownArgument);
        assert_eq!(refusal(&["--local", "--port"]), ErrorKind::InvalidValue);
        assert_eq!(refusal(&["--local", "--port", "80", "--port", "81"]), ErrorKind::ArgumentConflict);
    }

    #[test]
    fn serve_refuses_a_source_given_twice_and_an_empty_path() {
        assert_eq!(refusal(&["--local", "--local"]), ErrorKind::ArgumentConflict);
        assert_eq!(refusal(&["--config", "a.toml", "--config", "b.toml"]), ErrorKind::ArgumentConflict);
        assert_eq!(refusal(&["--config", ""]), ErrorKind::InvalidValue);
        assert_eq!(refusal(&["--config"]), ErrorKind::InvalidValue);
    }

    #[test]
    fn the_program_refuses_what_it_does_not_know() {
        let kind = |arguments: &[&str]| {
            Cli::try_parse_from([&["observatory-server"], arguments].concat()).expect_err("refused").kind()
        };
        assert_eq!(kind(&[]), ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand);
        assert_eq!(kind(&["run"]), ErrorKind::InvalidSubcommand);
        assert_eq!(kind(&["--local"]), ErrorKind::UnknownArgument);
        assert_eq!(kind(&["serve", "--local", "--verbose"]), ErrorKind::UnknownArgument);
        assert_eq!(kind(&["serve", "--local", "extra"]), ErrorKind::UnknownArgument);
    }

    #[test]
    fn version_and_help_are_answers_and_not_failures() {
        let answer = |arguments: &[&str]| {
            let refusal = Cli::try_parse_from([&["observatory-server"], arguments].concat()).expect_err("answered");
            (refusal.kind(), refusal.use_stderr(), refusal.to_string())
        };
        let (kind, on_stderr, text) = answer(&["--version"]);
        assert_eq!((kind, on_stderr), (ErrorKind::DisplayVersion, false));
        assert_eq!(text, format!("observatory-server {}\n", crate::VERSION));

        let (kind, on_stderr, text) = answer(&["--help"]);
        assert_eq!((kind, on_stderr), (ErrorKind::DisplayHelp, false));
        assert!(text.contains("Usage: observatory-server <COMMAND>"), "{text}");

        let (kind, on_stderr, text) = answer(&["serve", "--help"]);
        assert_eq!((kind, on_stderr), (ErrorKind::DisplayHelp, false));
        for option in ["--config <PATH>", "--local", "--port <PORT>"] {
            assert!(text.contains(option), "{text}");
        }
    }

    #[test]
    fn a_port_in_use_names_the_address_and_the_way_to_choose_another() {
        let in_use = listen_failure(io::ErrorKind::AddrInUse, "127.0.0.1:8080");
        assert_eq!(
            Source::Local { port: 8080 }.explain(&in_use),
            "The address 127.0.0.1:8080 is already in use; stop the program that uses it, or choose another port with --port."
        );
        let in_use = listen_failure(io::ErrorKind::AddrInUse, "0.0.0.0:8080");
        assert_eq!(
            Source::File(Path::new("/etc/observatory/settings.toml")).explain(&in_use),
            "The address 0.0.0.0:8080 is already in use; stop the program that uses it, or set another port in \"listen\" in the settings file \"/etc/observatory/settings.toml\"."
        );
    }

    #[test]
    fn a_port_this_user_may_not_open_names_the_ports_that_work() {
        let forbidden = listen_failure(io::ErrorKind::PermissionDenied, "127.0.0.1:80");
        assert_eq!(
            Source::Local { port: 80 }.explain(&forbidden),
            "This user may not listen on port 80; choose a port from 1024 up with --port."
        );
        assert_eq!(
            Source::File(Path::new("s.toml")).explain(&forbidden),
            "This user may not listen on port 80; set a port from 1024 up in \"listen\" in the settings file \"s.toml\"."
        );
    }

    #[test]
    fn an_address_this_machine_does_not_have_names_the_addresses_that_work() {
        let unknown = listen_failure(io::ErrorKind::AddrNotAvailable, "203.0.113.7:8080");
        assert_eq!(
            Source::File(Path::new("s.toml")).explain(&unknown),
            "This machine has no address 203.0.113.7; change \"listen\" in the settings file \"s.toml\" to an address of this machine, or to 0.0.0.0 for every address."
        );
    }

    /// macOS answers `listen = "255.255.255.255:8080"` with a kind of error that has no
    /// sentence of its own. The fault is the address there, so the sentence must not send
    /// the reader to the port alone.
    #[test]
    fn a_listen_failure_of_any_other_kind_gives_the_systems_words_and_what_can_be_changed() {
        let odd = listen_failure(io::ErrorKind::InvalidInput, "255.255.255.255:8080");
        assert_eq!(
            Source::File(Path::new("s.toml")).explain(&odd),
            "The server cannot listen on 255.255.255.255:8080 (invalid input parameter); fix what the system reports, or change the address or the port in \"listen\" in the settings file \"s.toml\"."
        );
        let odd = listen_failure(io::ErrorKind::InvalidInput, "127.0.0.1:8080");
        assert_eq!(
            Source::Local { port: 8080 }.explain(&odd),
            "The server cannot listen on 127.0.0.1:8080 (invalid input parameter); fix what the system reports, or choose another port with --port."
        );
    }

    #[test]
    fn an_address_without_passkeys_or_of_another_host_than_the_passkeys_names_the_setting_to_change() {
        let file = Source::File(Path::new("s.toml"));
        let none = ServeError::NoRelyingParty { address: "https://xn--a.example".to_owned() };
        assert_eq!(
            file.explain(&none),
            "The server cannot make passkeys at https://xn--a.example; set public_address in the settings file \"s.toml\" to an https address with a host name that browsers take as it is."
        );
        let other = ServeError::OtherRelyingParty {
            address: "https://new.example.com".to_owned(),
            ids: "observatory.example.com".to_owned(),
        };
        assert_eq!(
            file.explain(&other),
            "The install's passkeys were made for observatory.example.com, and the public address is https://new.example.com; a passkey works for its own host alone, so set public_address in the settings file \"s.toml\" to an address with the host observatory.example.com. A port may change. To keep the new host, run observatory reset-admin, start the server again within the 24 hours of its code, and make a new passkey with the code at the new address."
        );
    }

    #[test]
    fn a_kind_outside_the_case_that_has_its_own_sentence_gets_the_general_one() {
        let general = "The server cannot listen on ";
        // Permission denied has its own sentence only for a port below 1024.
        let forbidden = listen_failure(io::ErrorKind::PermissionDenied, "0.0.0.0:8080");
        let sentence = Source::File(Path::new("s.toml")).explain(&forbidden);
        assert!(sentence.starts_with(general) && sentence.contains("the address or the port"), "{sentence}");
        // With `--local` the address is the program's own, so the reader is not told to change it.
        let no_such_address = listen_failure(io::ErrorKind::AddrNotAvailable, "127.0.0.1:8080");
        let sentence = Source::Local { port: 8080 }.explain(&no_such_address);
        assert!(
            sentence.starts_with(general) && sentence.ends_with("or choose another port with --port."),
            "{sentence}"
        );
    }

    /// The two ways in which the library refuses to start: with an error, and with a panic.
    /// Both end in the same sentence, with the words of the library in it.
    #[test]
    fn a_runtime_that_cannot_be_started_is_one_sentence_whether_the_library_fails_or_panics() {
        let sentence = |started| runtime_or_sentence(started).expect_err("the runtime did not start");
        let around = |reason: &str| {
            format!(
                "The system gave the server too few threads or files to start ({reason}); free memory or raise the limits on threads and on open files, then start it again."
            )
        };

        assert_eq!(sentence(Ok(Err(io::Error::from(io::ErrorKind::OutOfMemory)))), around("out of memory"));
        // The message of a panic is a `String` when it was formatted, and a `&str` when it was not.
        let formatted = Box::new("OS can't spawn worker thread: no threads left".to_owned());
        assert_eq!(sentence(Err(formatted)), around("OS can't spawn worker thread: no threads left"));
        assert_eq!(sentence(Err(Box::new("failed to create UnixStream"))), around("failed to create UnixStream"));
        assert_eq!(sentence(Err(Box::new(24_i32))), around("the library gave no reason"));
        // The words of the library stay on the one line of the sentence.
        assert_eq!(sentence(Err(Box::new("two\nlines"))), around("two\\nlines"));
    }

    /// The library does not come back from some of its panics. A start that never ends must
    /// still end in the sentence, when its time is up.
    #[test]
    fn a_start_of_the_worker_threads_that_never_ends_is_the_same_sentence_after_its_time() {
        let never_ends = || {
            // Nothing is ever sent, and the sending end stays alive, so this waits for ever.
            let (_never_used, never) = mpsc::channel::<()>();
            never.recv().map_err(io::Error::other)?;
            Err(io::Error::other("not reached"))
        };
        let limit = Duration::from_millis(50);
        let started = Instant::now();
        let sentence = start_within(limit, never_ends).expect_err("the start has no end");
        assert!(started.elapsed() >= limit, "{:?}", started.elapsed());
        assert_eq!(
            sentence,
            "The system gave the server too few threads or files to start (the worker threads had not started after 50ms); free memory or raise the limits on threads and on open files, then start it again."
        );
    }

    #[test]
    fn with_the_usual_limits_the_files_are_there_and_the_runtime_starts() {
        assert_eq!(FILES_TO_START, 16);
        open_the_files_to_start().expect("a test may open 16 files");
        assert!(start_runtime().is_ok());
    }

    #[test]
    fn logs_that_cannot_be_started_are_one_sentence_that_says_what_to_do() {
        let no_thread = InitError::NoThread(io::Error::from(io::ErrorKind::WouldBlock));
        assert_eq!(
            explain_logs(&no_thread),
            "The system gave the server no thread for its logs (operation would block); free memory or raise the limit on threads, then start it again."
        );
    }

    #[test]
    fn every_other_failure_is_one_sentence_that_says_what_to_do() {
        let local = Source::Local { port: 8080 };
        let other = [
            listen_failure(io::ErrorKind::PermissionDenied, "127.0.0.1:8080"),
            listen_failure(io::ErrorKind::AddrNotAvailable, "127.0.0.1:8080"),
            listen_failure(io::ErrorKind::OutOfMemory, "127.0.0.1:8080"),
            ServeError::Signals(io::Error::from(io::ErrorKind::Other)),
            ServeError::Serve(io::Error::from(io::ErrorKind::Other)),
        ];
        for error in &other {
            let sentence = local.explain(error);
            assert!(
                sentence.starts_with("The server cannot") || sentence.starts_with("The server stopped"),
                "{sentence}"
            );
            assert!(sentence.ends_with("with --port.") || sentence.ends_with("start it again."), "{sentence}");
            assert!(!sentence.contains('\n'), "{sentence}");
        }
    }
}
