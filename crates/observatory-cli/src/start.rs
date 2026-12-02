//! The start of an install: the images, the containers, the database, and the first setup code.
//!
//! The install calls [`images`] once every answer is in and before any file is written, then
//! writes the files, then calls [`start`]. The later commands `status`, `setup-code` and
//! `reset-admin` ([`crate::running`]) use the same calls of Docker Compose.
//!
//! | # | Step | The call of Docker | What a run of the install again does after it fails |
//! |---|---|---|---|
//! | 1 | Check the images file against `SHA256SUMS` beside it, and load it, when `--images` names one | `docker load --input <file>` | Nothing was written: the same command again |
//! | 2 | The server's image is there | `docker image inspect <image>` | The same command again |
//! | 3 | The Caddy and PostgreSQL images are the pinned ones, under tags of the tool's own ([`crate::templates::Pinned`]); without an images file the install downloads them by their pinned digest | `docker image inspect`, `docker pull <pin>`, `docker tag` | The same command again |
//! | 4 | Start the database, and wait until it is healthy | `docker compose ... up --detach --wait database` | The same command with `--rewrite-files`: the passwords and the project are kept, and every container is made again |
//! | 5 | Make the roles and the database | `docker compose ... run --rm --no-deps -T admin admin prepare ...` | The same, with `--rewrite-files`; `prepare` changes nothing it did before |
//! | 6 | Run the migrations | `docker compose ... run --rm --no-deps -T admin admin migrate ...` | The same, with `--rewrite-files`; `migrate` runs only what has not run |
//! | 7 | Start the server and the front, and wait until the server's health check passes | `docker compose ... up --detach --wait --no-deps server front` | The same, with `--rewrite-files` |
//! | 8 | Ask whether the install is claimed | `docker compose ... exec -T server observatory-server status ...` | `observatory setup-code` |
//! | 9 | Make the first setup code, unless the install is claimed | `docker compose ... exec -T server observatory-server admin setup-code ...` | `observatory setup-code` |
//!
//! After `--rewrite-files`, steps 4 and 7 add `--force-recreate`: each written file reaches its
//! container as a mount of the file, and a file written again is a new file, which a running
//! container does not see until it is made again.
//!
//! Every call names the install's project and its container file, and the tool passes on no
//! variable of Docker Compose ([`crate::system::COMPOSE_VARIABLES`]). Every command that a
//! sentence names starts with `sudo` when the install belongs to root.
//!
//! **Ctrl-C.** From step 4 on, Ctrl-C and a stop signal do not end the tool at once: Docker's
//! command, which gets the same Ctrl-C, ends, and the tool then says in one sentence which step
//! was stopped and how to finish ([`Interrupt`]).
//!
//! **No new passwords.** The start makes no password and writes no file. A run again after a
//! failure goes through `--rewrite-files`, which keeps the passwords of the folder.
//!
//! **The setup code** is made inside the running server (step 9), whose output Docker keeps in
//! no log, unlike the output of a container started for one command, which Docker writes into
//! that container's log. The reset code is made in a container started for one command, because
//! the server need not run for it; that container, [`RESET_SERVICE`], is the one that has no log
//! ([`make_reset_code`]). The tool reads the setup code, checks
//! its form, prints it once, and wipes its own copies when it is done with them: the text it read
//! from Docker, the code, and the line it printed. It cannot wipe the copies that it does not
//! hold: the buffers that grew while the output was read (each move to a larger one leaves the
//! old one as it was), the pipe from Docker in the system, Docker's own processes, the server's,
//! and the terminal that shows the line. No sentence of a failure holds the code: a failure
//! quotes only what a program wrote on standard error.
//!
//! **The end**, in the words of the prototype's screen 18, without its line about the vault,
//! which comes in phase 3:
//!
//! ```text
//! ✓ Database is ready
//! ✓ Observatory is running at https://observatory.example.com
//!
//! Open https://observatory.example.com and enter this code:
//!
//!     7KQ4-M9TX    works until the first account is made, and at most until 2026-11-30 12:00 UTC
//! ```
//!
//! The prototype says "works once". That is not exact: a correct code is not used up when it is
//! typed, and it works until step 2 makes the first account, within its 24 hours. The line says
//! so, as the app's step 1 does.

use std::fs::File;
use std::io::{self, Read};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime};

use sha2::{Digest, Sha256};
use signal_hook::SigId;
use x509_cert::der::DateTime;
use zeroize::Zeroizing;

use crate::cli::Failure;
use crate::layout::{COMPOSE, DEFAULT_FOLDER, Layout};
use crate::secrets::DatabaseRole;
use crate::system::{Ran, RunError, System, needs_sudo};
use crate::templates::{
    Answers, DATABASE, FRONT, PROGRAM_IN_IMAGE, Pinned, SECRETS_IN_CONTAINER, SETTINGS_IN_CONTAINER,
};
use crate::terminal::Terminal;
use crate::{Quoted, on_one_line};

/// How long loading the images from a file may take: some hundred megabytes.
pub const LOAD_LIMIT: Duration = Duration::from_mins(20);

/// How long a start of containers, or a download of a pinned image, may take.
pub const UP_LIMIT: Duration = Duration::from_mins(30);

/// How long, in seconds, Docker Compose waits for the started containers to be healthy.
///
/// It is the value of `--wait-timeout`. The database is healthy within a minute. The server's
/// health check probes every second for its first 60 seconds, and then counts three failed
/// probes, 30 seconds apart and of up to 10 seconds each, before the server is unhealthy.
pub const WAIT_SECONDS: &str = "300";

/// How long `admin prepare`, `admin migrate` and `admin reset-admin` may take.
pub const ADMIN_LIMIT: Duration = Duration::from_mins(5);

/// How long a command inside the running server may take: `status` and `admin setup-code`.
pub const EXEC_LIMIT: Duration = Duration::from_mins(2);

/// How long a setup code and a reset code work: the database gives each code 24 hours.
pub const CODE_LIFETIME: Duration = Duration::from_hours(24);

/// The last line of an install that finds the install claimed already.
pub const CLAIMED_AT_THE_END: &str = "The install is claimed already, so it needs no setup code: its first org admin's account exists, and observatory reset-admin makes a code for a new passkey if that admin has lost theirs.";

/// The file beside an images file that `deploy/build.sh` writes with the checksums of its files.
pub const SUMS: &str = "SHA256SUMS";

/// The most characters of a program's words that a sentence quotes.
const MOST_QUOTED: usize = 400;

/// The symbols of a setup code: Crockford's Base32, without `I`, `L`, `O` and `U`.
const CODE_SYMBOLS: &str = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// The install's containers, as Docker Compose knows them: the install's project and its
/// container file, and whether the install belongs to root.
#[derive(Debug, Clone)]
pub struct Containers {
    project: String,
    file: String,
    folder: String,
    root: bool,
}

impl Containers {
    /// The containers of the install in `layout`'s folder, of the Compose project `project`.
    /// The install belongs to root when root runs the tool, or owns the folder
    /// ([`needs_sudo`]).
    ///
    /// # Errors
    ///
    /// Fails when the folder's path is not text, which Docker Compose needs.
    pub fn new(system: &dyn System, layout: &Layout, project: &str) -> Result<Self, Failure> {
        let file = layout.file(COMPOSE);
        let text = |path: &Path| {
            path.to_str().map(str::to_owned).ok_or_else(|| {
                Failure::failed(format!(
                    "The path {} is not text, which Docker Compose needs; choose another folder with --dir.",
                    Quoted(path)
                ))
            })
        };
        let root = needs_sudo(system, Some(layout.folder()));
        Ok(Self { project: project.to_owned(), file: text(&file)?, folder: text(layout.folder())?, root })
    }

    /// The install's Compose project.
    #[must_use]
    pub fn project(&self) -> &str {
        &self.project
    }

    /// `sudo ` when the install belongs to root, for the commands that a sentence names.
    #[must_use]
    pub const fn sudo(&self) -> &'static str {
        if self.root { "sudo " } else { "" }
    }

    /// A command of Docker Compose for the install, as a sentence names it: `[sudo ]docker compose
    /// --file "<file>" <rest>`.
    #[must_use]
    pub fn compose_hint(&self, rest: &str) -> String {
        format!("{}docker compose --file {:?} {rest}", self.sudo(), self.file)
    }

    /// A command of this tool for the install, as a sentence names it: `[sudo ]observatory
    /// <command>`, with `--dir` when the folder is not the default one.
    #[must_use]
    pub fn tool_hint(&self, command: &str) -> String {
        let dir = if self.folder == DEFAULT_FOLDER { String::new() } else { format!(" --dir {:?}", self.folder) };
        format!("{}observatory {command}{dir}", self.sudo())
    }

    /// Runs `docker compose` with the project, the file and `rest`, for at most `limit`.
    ///
    /// # Errors
    ///
    /// As [`System::docker_within`].
    pub fn compose(&self, system: &dyn System, rest: &[&str], limit: Duration) -> Result<Ran, RunError> {
        let mut arguments = vec!["compose", "--project-name", self.project.as_str(), "--file", self.file.as_str()];
        arguments.extend_from_slice(rest);
        system.docker_within(&arguments, limit)
    }

    /// Runs the program `observatory-server` inside the running server with `rest`.
    ///
    /// # Errors
    ///
    /// As [`System::docker_within`].
    pub fn in_the_server(&self, system: &dyn System, rest: &[&str]) -> Result<Ran, RunError> {
        let mut arguments = vec!["exec", "-T", "server", PROGRAM_IN_IMAGE];
        arguments.extend_from_slice(rest);
        arguments.extend_from_slice(&["--config", SETTINGS_IN_CONTAINER]);
        self.compose(system, &arguments, EXEC_LIMIT)
    }
}

/// Ctrl-C and the stop signal, while the start runs.
///
/// While a value lives, SIGINT and SIGTERM set its flag and no longer end the tool. Docker's
/// command, in the same group of processes, still gets Ctrl-C and ends; the step then sees the
/// flag and says which step was stopped. Dropping the value gives both signals their usual
/// action back.
#[derive(Debug)]
pub struct Interrupt {
    asked: Arc<AtomicBool>,
    handlers: Vec<SigId>,
}

impl Interrupt {
    /// Watches SIGINT and SIGTERM from now until the value is dropped. A signal whose watch the
    /// system refuses keeps its usual action.
    #[must_use]
    pub fn watch() -> Self {
        let asked = Arc::new(AtomicBool::new(false));
        let handlers = [signal_hook::consts::SIGINT, signal_hook::consts::SIGTERM]
            .into_iter()
            .filter_map(|signal| signal_hook::flag::register(signal, Arc::clone(&asked)).ok())
            .collect();
        Self { asked, handlers }
    }

    /// A watch on which a stop was asked for already, for the tests.
    #[cfg(test)]
    pub(crate) fn asked_already() -> Self {
        Self { asked: Arc::new(AtomicBool::new(true)), handlers: Vec::new() }
    }

    /// Whether a stop was asked for.
    #[must_use]
    pub fn asked(&self) -> bool {
        self.asked.load(Ordering::SeqCst)
    }
}

impl Drop for Interrupt {
    fn drop(&mut self) {
        for handler in self.handlers.drain(..) {
            signal_hook::low_level::unregister(handler);
        }
    }
}

/// What a call of Docker that failed said, on one line, as a sentence quotes it.
///
/// That is the program's own sentence after `error: ` when it wrote one, else the last line it
/// wrote on standard error. Standard output is never quoted: the setup code is written there.
#[must_use]
pub fn reason(ran: &Ran) -> String {
    let lines: Vec<&str> = ran.stderr.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
    let chosen = lines.iter().rev().find_map(|line| line.strip_prefix("error: ")).or_else(|| lines.last().copied());
    chosen.map_or_else(|| "it gave no reason".to_owned(), |line| quoted(line.trim_end_matches('.')))
}

/// Why a call of Docker could not be run to its end, on one line.
#[must_use]
pub fn run_error(error: &RunError) -> String {
    match error {
        RunError::NotFound => "there is no docker program on this machine".to_owned(),
        RunError::TimedOut(limit) => format!("it did not end within {} seconds", limit.as_secs()),
        RunError::Io(error) => quoted(&error.to_string()),
    }
}

/// The reason of a call that failed, whichever way it failed.
fn why(outcome: &Result<Ran, RunError>) -> String {
    match outcome {
        Ok(ran) => reason(ran),
        Err(error) => run_error(error),
    }
}

/// The text on one line, cut to [`MOST_QUOTED`] characters.
fn quoted(text: &str) -> String {
    let line = on_one_line(text);
    if line.chars().count() <= MOST_QUOTED {
        line
    } else {
        format!("{}…", line.chars().take(MOST_QUOTED).collect::<String>())
    }
}

/// Steps 1 to 3: the images file, the server's image, and the pinned images.
///
/// The install calls it before it writes any file, so that a run again after a failure here is
/// the same command. Without `--images`, Docker must have the server's image already: this phase
/// builds it in the repository (`deploy/build.sh`) and never downloads it.
///
/// # Errors
///
/// Fails when the images file does not match its checksum or cannot be loaded, when Docker has no
/// server's image, or when a pinned image cannot be had as pinned.
pub fn images(
    system: &dyn System,
    terminal: &mut dyn Terminal,
    images: Option<&Path>,
    server_image: &str,
) -> Result<(), Failure> {
    if let Some(file) = images {
        check_the_sums(terminal, file)?;
        load(system, terminal, file)?;
    }
    match (id_of(system, server_image)?, images) {
        (Some(_), _) => terminal.say(&format!("✓ Docker has the server's image {server_image}")),
        (None, None) => {
            return Err(Failure::failed(format!(
                "Docker has no image {server_image}, and the install does not download it in this phase; build it with deploy/build.sh in a copy of the Observatory repository, then run the install again with --images and the file that the script wrote."
            )));
        }
        (None, Some(file)) => {
            return Err(Failure::failed(format!(
                "The images file {} holds no image {server_image}; give the file that deploy/build.sh wrote for this version, or name the image in it with --server-image.",
                Quoted(file)
            )));
        }
    }
    for pinned in [FRONT, DATABASE] {
        ensure_pinned(system, terminal, &pinned, images)?;
    }
    Ok(())
}

/// Docker's id of the image `reference`, or `None` when Docker has no such image.
fn id_of(system: &dyn System, reference: &str) -> Result<Option<String>, Failure> {
    let inspected = system.docker(&["image", "inspect", "--format", "{{.Id}}", reference]);
    match &inspected {
        Ok(ran) if ran.succeeded => Ok(Some(ran.stdout.trim().to_owned())),
        Ok(ran) if missing(ran) => Ok(None),
        _ => Err(Failure::failed(format!(
            "Docker did not say whether it has the image {reference} ({}); check that docker info works, then run the install again.",
            why(&inspected)
        ))),
    }
}

/// Whether `docker image inspect` failed because there is no such image.
fn missing(ran: &Ran) -> bool {
    let words = ran.stderr.to_lowercase();
    words.contains("no such image") || words.contains("no such object") || words.contains("not found")
}

/// Step 3 for one pinned image: its tag of the tool's own holds exactly the pinned image.
///
/// With an images file, the file must have brought it. Without one, the install downloads the
/// image by its pinned digest, unless Docker has it already, and gives it the tag. Either way,
/// Docker's id of the tagged image must be one of [`Pinned::ids`].
fn ensure_pinned(
    system: &dyn System,
    terminal: &mut dyn Terminal,
    pinned: &Pinned,
    file: Option<&Path>,
) -> Result<(), Failure> {
    let Pinned { name, reference, local, ids } = *pinned;
    let is_pinned = |id: &Option<String>| id.as_deref().is_some_and(|id| ids.contains(&id));
    let found = id_of(system, local)?;
    if !is_pinned(&found) {
        if let Some(file) = file {
            let what = if found.is_some() { "a different" } else { "no" };
            return Err(Failure::failed(format!(
                "The images file {} holds {what} {name} image {local} than the one this version pins, so nothing was written; give the file that deploy/build.sh of this version wrote.",
                Quoted(file)
            )));
        }
        if id_of(system, reference)?.is_none() {
            terminal.say(&format!("Downloading the {name} image from Docker Hub; this can take some minutes."));
            let pulled = system.docker_within(&["pull", "--quiet", reference], UP_LIMIT);
            if !pulled.as_ref().is_ok_and(|ran| ran.succeeded) {
                return Err(Failure::failed(format!(
                    "Docker could not download the {name} image from Docker Hub ({}); check this server's connection to the internet, or bring the images in a file of deploy/build.sh with --images, then run the install again.",
                    why(&pulled)
                )));
            }
        }
        let tagged = system.docker(&["tag", reference, local]);
        if !tagged.as_ref().is_ok_and(|ran| ran.succeeded) {
            return Err(Failure::failed(format!(
                "Docker could not give the {name} image the tag {local} ({}); check that docker info works, then run the install again.",
                why(&tagged)
            )));
        }
        if !is_pinned(&id_of(system, local)?) {
            return Err(Failure::failed(format!(
                "Docker's {name} image is not the one this version pins ({reference}), so nothing was written; remove the image (docker image rm {reference} {local}), then run the install again, which downloads it anew."
            )));
        }
    }
    terminal.say(&format!("✓ Docker has the {name} image that this version pins, as {local}"));
    Ok(())
}

/// Checks the images file against its line in `SHA256SUMS` beside it, or says in one line that
/// it was not checked.
fn check_the_sums(terminal: &mut dyn Terminal, file: &Path) -> Result<(), Failure> {
    let sums = file.with_file_name(SUMS);
    let name = file.file_name().and_then(|name| name.to_str()).unwrap_or_default();
    let text = match std::fs::read_to_string(&sums) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            terminal.warn(&format!("The images file {} was not checked: no {SUMS} lies beside it.", Quoted(file)));
            return Ok(());
        }
        Err(error) => {
            return Err(Failure::failed(format!(
                "{} cannot be read ({}); copy it again with the images file, then run the install again.",
                Quoted(&sums),
                on_one_line(&error.to_string())
            )));
        }
    };
    let expected = text.lines().find_map(|line| {
        let (sum, rest) = line.trim().split_once(char::is_whitespace)?;
        (rest.trim_start().trim_start_matches('*') == name).then(|| sum.to_ascii_lowercase())
    });
    let Some(expected) = expected else {
        terminal.warn(&format!(
            "The images file {} was not checked: {SUMS} beside it has no line for {name}.",
            Quoted(file)
        ));
        return Ok(());
    };
    let actual = sha256_of(file).map_err(|error| {
        Failure::failed(format!(
            "The images file {} cannot be read ({}); copy it again, then run the install again.",
            Quoted(file),
            on_one_line(&error.to_string())
        ))
    })?;
    if actual != expected {
        return Err(Failure::failed(format!(
            "The images file {} does not match its line in {SUMS} beside it, so it is damaged or another file; copy it again from the machine that built it, then run the install again.",
            Quoted(file)
        )));
    }
    terminal.say(&format!("✓ The images file matches its line in {SUMS}"));
    Ok(())
}

/// The SHA-256 of the file at `path`, in small hex digits.
fn sha256_of(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut chunk = vec![0_u8; 1024 * 1024];
    loop {
        let read = file.read(&mut chunk)?;
        if read == 0 {
            break;
        }
        hasher.update(chunk.get(..read).unwrap_or_default());
    }
    let mut text = String::with_capacity(64);
    for byte in hasher.finalize() {
        for half in [byte >> 4, byte & 0x0f] {
            text.push(char::from_digit(u32::from(half), 16).unwrap_or('0'));
        }
    }
    Ok(text)
}

/// Loads the images in `file` into Docker.
fn load(system: &dyn System, terminal: &mut dyn Terminal, file: &Path) -> Result<(), Failure> {
    if !file.is_file() {
        return Err(Failure::failed(format!(
            "The images file {} does not exist or is not a file; give the file that deploy/build.sh wrote with --images.",
            Quoted(file)
        )));
    }
    let Some(path) = file.to_str() else {
        return Err(Failure::failed(format!(
            "The path {} is not text, which Docker needs; move the images file to a path that is, and give that with --images.",
            Quoted(file)
        )));
    };
    terminal.say(&format!("Loading the images from {}; this can take a minute.", Quoted(file)));
    let loaded = system.docker_within(&["load", "--input", path], LOAD_LIMIT);
    match &loaded {
        Ok(ran) if ran.succeeded => {
            terminal.say(&format!("✓ Docker loaded the images from {}", Quoted(file)));
            Ok(())
        }
        _ => Err(Failure::failed(format!(
            "Docker could not load the images from {} ({}); check that the file is the one that deploy/build.sh wrote, then run the install again.",
            Quoted(file),
            why(&loaded)
        ))),
    }
}

/// Steps 4 to 9: starts the install in `layout`'s folder, and prints its address and first code.
///
/// `recreate` is `--rewrite-files`, after which every container is made again. Ctrl-C is watched
/// while it runs ([`Interrupt`]).
///
/// # Errors
///
/// Fails with a sentence that names the fix at the first step that fails, or that is stopped.
/// The module documentation says what a run again does after each.
pub fn start(
    system: &dyn System,
    terminal: &mut dyn Terminal,
    layout: &Layout,
    answers: &Answers<'_>,
    recreate: bool,
) -> Result<(), Failure> {
    let interrupt = Interrupt::watch();
    start_with(system, terminal, layout, answers, recreate, &interrupt)
}

/// [`start`], with the watch of Ctrl-C given.
pub(crate) fn start_with(
    system: &dyn System,
    terminal: &mut dyn Terminal,
    layout: &Layout,
    answers: &Answers<'_>,
    recreate: bool,
    interrupt: &Interrupt,
) -> Result<(), Failure> {
    let steps = Steps { system, containers: Containers::new(system, layout, answers.project.as_str())?, interrupt };
    steps.database(terminal, recreate)?;
    steps.server(terminal, recreate)?;
    let address = answers.site.address();
    terminal.say(&format!("✓ Observatory is running at {address}"));
    steps.first_code(terminal, &address)
}

/// The steps of the start after the files, with what each needs.
struct Steps<'a> {
    system: &'a dyn System,
    containers: Containers,
    interrupt: &'a Interrupt,
}

impl Steps<'_> {
    /// The outcome of a call, or its failure: the sentence that `failed` makes from its reason,
    /// or, when Ctrl-C stopped it, the sentence that says which step was stopped (`doing`).
    fn expect(
        &self,
        doing: &str,
        outcome: Result<Ran, RunError>,
        failed: impl FnOnce(&str) -> String,
    ) -> Result<Ran, Failure> {
        if self.interrupt.asked() {
            return Err(self.stopped(doing));
        }
        match outcome {
            Ok(ran) if ran.succeeded => Ok(ran),
            other => Err(Failure::failed(failed(&why(&other)))),
        }
    }

    /// The sentence of a start that Ctrl-C stopped while it was `doing` this.
    fn stopped(&self, doing: &str) -> Failure {
        Failure::failed(format!(
            "The install was stopped while it {doing}; its files and passwords are kept, so finish it by running the same install command again with --rewrite-files, or take it down with {}.",
            self.containers.compose_hint("down")
        ))
    }

    /// What a failure after the files says to do, at its end.
    const AGAIN: &'static str = "then run the same install command again with --rewrite-files";

    /// Steps 4 to 6: the database, its roles and its migrations.
    fn database(&self, terminal: &mut dyn Terminal, recreate: bool) -> Result<(), Failure> {
        terminal.say("Starting the database, and waiting until it is healthy.");
        let mut up = vec!["up", "--detach", "--wait", "--wait-timeout", WAIT_SECONDS];
        if recreate {
            up.push("--force-recreate");
        }
        up.push("database");
        let logs = self.containers.compose_hint("logs database");
        self.expect("started the database", self.containers.compose(self.system, &up, UP_LIMIT), |reason| {
            format!("The database did not start ({reason}); see why with {logs}, {}.", Self::AGAIN)
        })?;
        let secret = |role: DatabaseRole| format!("{SECRETS_IN_CONTAINER}/{}", role.secret_name());
        let (superuser, owner) = (secret(DatabaseRole::Superuser), secret(DatabaseRole::Owner));
        let prepared =
            self.admin("prepare", &[("--superuser-password-file", &superuser), ("--owner-password-file", &owner)]);
        self.expect("prepared the database", prepared, |reason| {
            format!("The database could not be prepared ({reason}); fix that, {}.", Self::AGAIN)
        })?;
        let migrated = self.admin("migrate", &[("--owner-password-file", &owner)]);
        self.expect("migrated the database", migrated, |reason| {
            format!("The database could not be migrated ({reason}); fix that, {}.", Self::AGAIN)
        })?;
        terminal.say("✓ Database is ready");
        Ok(())
    }

    /// Runs `admin <command>` in the one-off container `admin`, with these password files.
    fn admin(&self, command: &str, passwords: &[(&str, &str)]) -> Result<Ran, RunError> {
        let mut arguments =
            vec!["run", "--rm", "--no-deps", "-T", "admin", "admin", command, "--config", SETTINGS_IN_CONTAINER];
        for &(option, path) in passwords {
            arguments.push(option);
            arguments.push(path);
        }
        self.containers.compose(self.system, &arguments, ADMIN_LIMIT)
    }

    /// Step 7: the server and the front, until the server's health check passes.
    fn server(&self, terminal: &mut dyn Terminal, recreate: bool) -> Result<(), Failure> {
        terminal.say("Starting the server and the front, and waiting until the server is ready.");
        let mut up = vec!["up", "--detach", "--wait", "--wait-timeout", WAIT_SECONDS, "--no-deps"];
        if recreate {
            up.push("--force-recreate");
        }
        up.extend_from_slice(&["server", "front"]);
        let logs = self.containers.compose_hint("logs server front");
        let started = self.containers.compose(self.system, &up, UP_LIMIT);
        self.expect("started the server and the front", started, |reason| {
            format!("Observatory did not become ready ({reason}); see why with {logs}, {}.", Self::AGAIN)
        })?;
        Ok(())
    }

    /// Steps 8 and 9: the first setup code, printed with the address, unless the install is claimed.
    fn first_code(&self, terminal: &mut dyn Terminal, address: &str) -> Result<(), Failure> {
        let code_again = format!("make one with {}", self.containers.tool_hint("setup-code"));
        let is_claimed = claimed(self.system, &self.containers);
        if self.interrupt.asked() {
            return Err(Failure::failed(format!(
                "The install was stopped while it asked the server for the first setup code; Observatory runs, so {code_again}."
            )));
        }
        let is_claimed = is_claimed.map_err(|reason| {
            Failure::failed(format!(
                "Observatory runs, but did not say whether it is claimed ({reason}); if it is not, {code_again}."
            ))
        })?;
        if is_claimed {
            terminal.say("");
            terminal.say(CLAIMED_AT_THE_END);
            return Ok(());
        }
        let code = make_code(self.system, &self.containers);
        if self.interrupt.asked() {
            return Err(Failure::failed(format!(
                "The install was stopped while it made the first setup code; Observatory runs, so {code_again}."
            )));
        }
        let code = code.map_err(|reason| {
            Failure::failed(format!(
                "Observatory runs, but its first setup code could not be made ({reason}); {code_again}."
            ))
        })?;
        print_code(terminal, address, &code, self.system.now());
        Ok(())
    }
}

/// Whether the install is claimed, as the running server says (`observatory-server status`).
///
/// # Errors
///
/// Fails with the reason when the server cannot be asked, or answers otherwise.
pub fn claimed(system: &dyn System, containers: &Containers) -> Result<bool, String> {
    let asked = containers.in_the_server(system, &["status"]);
    match &asked {
        Ok(ran) if ran.succeeded => match ran.stdout.trim() {
            "claimed" => Ok(true),
            "not claimed" => Ok(false),
            _ => Err("the server's status command gave an answer that the tool does not know".to_owned()),
        },
        _ => Err(why(&asked)),
    }
}

/// Makes a new setup code inside the running server (`observatory-server admin setup-code`),
/// which cancels the open one, and gives it back in the form `XXXX-XXXX`.
///
/// # Errors
///
/// Fails with the reason when the command fails, or prints something that is not a setup code.
/// The reason never holds what the command printed on standard output.
pub fn make_code(system: &dyn System, containers: &Containers) -> Result<Zeroizing<String>, String> {
    printed_code(
        containers.in_the_server(system, &["admin", "setup-code"]),
        "the server's setup-code command printed something that is not a setup code",
    )
}

/// The service of `compose.yaml` that runs `admin reset-admin`: a one-off container that logs
/// nowhere. The template says why.
pub const RESET_SERVICE: &str = "reset";

/// Makes a new reset code for the first org admin (`observatory-server admin reset-admin`), which
/// cancels the open one, and gives it back in the form `XXXX-XXXX`.
///
/// The command runs in a one-off container, as `admin prepare` and `admin migrate` do, and not
/// inside the running server: it needs the database alone, so it also works while the server
/// does not start, as after a change of the install's host name. The container is not theirs,
/// `admin`, but [`RESET_SERVICE`], which logs nowhere: Docker writes what a container with a log
/// prints into its log file, where the code would lie until `--rm` removes the container.
///
/// # Errors
///
/// Fails with the reason when the command fails, or prints something that is not a code. The
/// reason never holds what the command printed on standard output.
pub fn make_reset_code(system: &dyn System, containers: &Containers) -> Result<Zeroizing<String>, String> {
    let arguments =
        ["run", "--rm", "--no-deps", "-T", RESET_SERVICE, "admin", "reset-admin", "--config", SETTINGS_IN_CONTAINER];
    printed_code(
        containers.compose(system, &arguments, ADMIN_LIMIT),
        "the server's reset-admin command printed something that is not a reset code",
    )
}

/// The code that a command of the server printed on its standard output, or the reason why there
/// is none: the command failed, or printed `not_a_code`'s case, something that is no code.
fn printed_code(asked: Result<Ran, RunError>, not_a_code: &str) -> Result<Zeroizing<String>, String> {
    match asked {
        Ok(ran) => {
            let Ran { succeeded, stdout, stderr } = ran;
            let printed = Zeroizing::new(stdout);
            let line = printed.trim();
            if !succeeded {
                return Err(reason(&Ran { succeeded, stdout: String::new(), stderr }));
            }
            if is_a_setup_code(line) { Ok(Zeroizing::new(line.to_owned())) } else { Err(not_a_code.to_owned()) }
        }
        Err(error) => Err(run_error(&error)),
    }
}

/// Whether `text` has the form of a setup code: four symbols, a hyphen, four symbols.
fn is_a_setup_code(text: &str) -> bool {
    text.len() == 9
        && text
            .char_indices()
            .all(|(index, symbol)| if index == 4 { symbol == '-' } else { CODE_SYMBOLS.contains(symbol) })
}

/// Prints the address and the code, in the words of the prototype. The line with the code is
/// wiped once it is written.
pub fn print_code(terminal: &mut dyn Terminal, address: &str, code: &str, now: SystemTime) {
    terminal.say("");
    terminal.say(&format!("Open {address} and enter this code:"));
    terminal.say("");
    let line = Zeroizing::new(format!(
        "    {code}    works until the first account is made, and at most until {}",
        until(now)
    ));
    terminal.say(&line);
}

/// Prints the address and the reset code `code`, and what the code does. The line with the code
/// is wiped once it is written.
pub fn print_reset_code(terminal: &mut dyn Terminal, address: &str, code: &str, now: SystemTime) {
    terminal.say("");
    terminal.say(&format!("Open {address}, and enter this code where the sign-in asks for a reset code:"));
    terminal.say("");
    let line = Zeroizing::new(format!("    {code}    works once, and at most until {}", until(now)));
    terminal.say(&line);
    terminal.say("");
    terminal.say("With it the first org admin makes a new passkey. That removes the admin's earlier passkeys and signs the admin out everywhere. Until the code is used, nothing changes.");
}

/// When a code made at `now` stops working, in UTC, to the minute: `2026-11-30 12:00 UTC`. The
/// database gives each code [`CODE_LIFETIME`] from the moment it saves it, a moment after `now`.
fn until(now: SystemTime) -> String {
    now.checked_add(CODE_LIFETIME)
        .and_then(|end| end.duration_since(SystemTime::UNIX_EPOCH).ok())
        .and_then(|since| DateTime::from_unix_duration(since).ok())
        .map_or_else(
            || "24 hours from now".to_owned(),
            |end| {
                format!(
                    "{:04}-{:02}-{:02} {:02}:{:02} UTC",
                    end.year(),
                    end.month(),
                    end.day(),
                    end.hour(),
                    end.minutes()
                )
            },
        )
}

#[cfg(test)]
mod tests;
