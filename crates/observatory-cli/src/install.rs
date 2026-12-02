//! The install: the checks, the two questions, the images, the files, and the start.
//!
//! [`install`] runs these steps in order, and stops at the first that fails:
//!
//! 1. **The checks** ([`crate::checks`]): root (not for `--local`), no account with the server's
//!    user id (when root installs), Docker, its Compose plugin, the folder, an earlier install in
//!    the folder, Docker's containers and volumes of the install's project, and the ports.
//! 2. **The two questions**, or their answers from the options: the hostname, which must
//!    resolve ([`crate::hostname`]), and how to get the certificate. The automatic certificate
//!    needs a name that a public authority will issue a certificate for, and the person's
//!    agreement that the hostname appears in public certificate logs; a private address on this
//!    server is a warning only. The company's own needs a certificate and a key that pass
//!    [`crate::certificate::judge`]. `--local` asks nothing. Every route says, in one sentence,
//!    whether the install downloads images (`download_notice`): the automatic route at the
//!    end of its notice, the company's own after the certificate, and `--local` here.
//! 3. **The images** ([`crate::start::images`]): the images file of `--images`, checked against
//!    `SHA256SUMS` beside it and loaded into Docker; the server's image, which Docker must have;
//!    and the pinned Caddy and PostgreSQL images. Without `--images` the install downloads each
//!    pinned image by its digest, unless Docker has it already; with `--images` it downloads
//!    nothing. Nothing is written before this step, so that a run again after a failure here is
//!    the same command.
//! 4. **The files** ([`crate::layout`] says where and how): the passwords, the certificate and
//!    key, the settings, the https front's file, the container file, and `install.toml`, last.
//! 5. **The start** ([`crate::start::start`]): the database, its roles and its migrations, the
//!    server and the front, and the first setup code, which the install prints with the address.
//!    After a failure here the sentence says to run the same command again with
//!    `--rewrite-files`, which keeps the passwords and the project.
//!
//! **An earlier install.** When the folder already holds the files of an install, the install
//! refuses, so that it never replaces a working install by accident. With `--rewrite-files` it
//! asks its questions again and writes every file again, but keeps the install's Compose
//! project and its database passwords as they are: the database was made with them. When the
//! folder has no `install.toml`, the earlier install never reached the start, and a missing
//! password file is made anew; when it has one, a missing password file is refused, because a
//! new password could not open the database.
//!
//! **Asking.** The tool asks only when its input is a terminal. A wrong answer that was typed
//! gets its sentence and the question again. An option of the wrong form, and a question that
//! cannot be asked, end the install with exit status 2. A fact that an option leads to, such as
//! a hostname without an address, a certificate that is refused, or a name for which no
//! automatic certificate exists, ends it with exit status 1, as every failed check does. Nothing
//! is written before every answer is in.

use std::net::IpAddr;
use std::path::{Path, PathBuf};

use crate::certificate::{self, Supplied};
use crate::checks::{self, Ours, Ports};
use crate::cli::Failure;
use crate::hostname::{self, Hostname};
use crate::layout::{
    self, CADDYFILE, COMPOSE, FOLDER_MODE, Folder, Layout, PLAIN_MODE, RECORD, SECRET_MODE, SECRETS, SECRETS_MODE,
    SETTINGS, TLS, TLS_CERTIFICATE, TLS_KEY,
};
use crate::record::{self, Project};
use crate::secrets::{DatabaseRole, Password};
use crate::start;
use crate::system::{System, needs_sudo};
use crate::templates::{self, Answers, SERVER_USER, Site};
use crate::terminal::Terminal;
use crate::{Quoted, on_one_line};

/// How the https front gets its certificate, as an option names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Route {
    /// A free public certificate, which the front gets by itself.
    Automatic,
    /// The company's own certificate and key.
    Own,
}

/// The answers that came as options, for an install on a server.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Given {
    /// `--hostname`.
    pub hostname: Option<String>,
    /// `--certificate`, or the route that the other options imply.
    pub route: Option<Route>,
    /// `--certificate-file`.
    pub certificate_file: Option<PathBuf>,
    /// `--key-file`.
    pub key_file: Option<PathBuf>,
    /// `--accept-public-logs`.
    pub accept_public_logs: bool,
}

/// What kind of install.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Mode {
    /// `--local`: a trial on this machine at `http://localhost`, on this port.
    Local {
        /// The port of the machine.
        port: u16,
    },
    /// An install on a server, with the answers that came as options.
    Server(Given),
}

/// Everything `observatory install` was asked to do.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Request {
    /// The folder of the install's files.
    pub folder: PathBuf,
    /// What kind of install.
    pub mode: Mode,
    /// The server's image.
    pub server_image: String,
    /// `--rewrite-files`: write the files of an earlier install again, and keep its passwords.
    pub rewrite_files: bool,
    /// `--images`: a file of images that `docker load` reads, as `deploy/build.sh` writes it.
    pub images: Option<PathBuf>,
    /// `--accept-earlier-data`: go on with a new install while Docker holds the data of another.
    pub accept_earlier_data: bool,
}

/// The answers to the two questions.
enum Chosen {
    /// The automatic certificate for the hostname.
    Automatic(Hostname),
    /// The company's own certificate for the hostname.
    Own(Hostname, Box<Supplied>),
    /// `--local`.
    Local(u16),
}

impl Chosen {
    /// How the front gets its certificate, for the templates. `ipv6` says whether the machine
    /// has `::1`, where a trial is published too.
    const fn site(&self, ipv6: bool) -> Site<'_> {
        match self {
            Self::Automatic(hostname) => Site::Automatic(hostname),
            Self::Own(hostname, _) => Site::Own(hostname),
            Self::Local(port) => Site::Local { port: *port, ipv6 },
        }
    }
}

/// The passwords of an earlier install that the install keeps, by role.
type Kept = Vec<(DatabaseRole, Password)>;

/// What the install found of an earlier install in its folder.
#[derive(Default)]
struct Earlier {
    /// The passwords it keeps.
    kept: Kept,
    /// The project of the earlier install, from its `install.toml`.
    project: Option<Project>,
}

/// Runs `observatory install`.
///
/// # Errors
///
/// Fails with the sentence of the first step that fails.
pub fn install(system: &dyn System, terminal: &mut dyn Terminal, request: &Request) -> Result<(), Failure> {
    let layout = Layout::new(&request.folder);
    let ports = match request.mode {
        Mode::Local { port } => Ports::Local(port),
        Mode::Server(_) => Ports::Install,
    };
    let user = checks::user(system, terminal, matches!(request.mode, Mode::Server(_)))?;
    if user.is_root() {
        checks::server_account(system, terminal)?;
    }
    checks::docker(system, terminal)?;
    checks::compose(system, terminal)?;
    checks::folder(system, terminal, layout.folder())?;
    // Root runs the server as its own user. Anyone else, in a trial, runs it as themselves.
    let server_user = if user.is_root() { SERVER_USER } else { user };
    let earlier = earlier_install(terminal, &layout, request.rewrite_files)?;
    let recorded = earlier.project.is_some();
    let project = match earlier.project {
        Some(project) => project,
        None => Project::make(system).map_err(|error| random_failed(&error))?,
    };
    let ours = Ours::new(project.as_str(), layout.folder());
    checks::project(system, terminal, &ours, recorded)?;
    if !recorded {
        earlier_data(system, terminal, &project, request.accept_earlier_data)?;
    }
    let ipv6 = checks::ports(system, terminal, ports, &ours)?;

    let downloads = download_notice(request);
    let chosen = match &request.mode {
        // A trial asks nothing, so it says where the questions would be asked.
        Mode::Local { port } => {
            terminal.say(&downloads);
            Chosen::Local(*port)
        }
        Mode::Server(given) => ask(system, terminal, given, &downloads)?,
    };
    let answers = Answers::new(chosen.site(ipv6), &project, &request.server_image, server_user);
    let supplied = match &chosen {
        Chosen::Own(_, supplied) => Some(supplied.as_ref()),
        _ => None,
    };
    start::images(system, terminal, request.images.as_deref(), &request.server_image)?;
    write(system, terminal, &layout, &answers, supplied, &earlier.kept)?;
    start::start(system, terminal, &layout, &answers, request.rewrite_files)
}

/// The sentence for a random source that cannot be read.
fn random_failed(error: &std::io::Error) -> Failure {
    Failure::failed(format!(
        "The system's random source cannot be read ({}), so the install cannot make its names and passwords; run the install again.",
        on_one_line(&error.to_string())
    ))
}

/// Looks for an earlier install in the folder. Refuses it unless `--rewrite-files` was given;
/// then reads its record and its passwords, which the install keeps. It only reads: nothing is
/// written before every answer is in.
fn earlier_install(terminal: &mut dyn Terminal, layout: &Layout, rewrite_files: bool) -> Result<Earlier, Failure> {
    let present = layout.present();
    let Some(first) = present.first() else { return Ok(Earlier::default()) };
    if !rewrite_files {
        return Err(Failure::failed(format!(
            "The folder {} already holds an install ({first} is there); to write its files again and keep its passwords, run the install again with --rewrite-files.",
            Quoted(layout.folder())
        )));
    }
    let record = record::read(&layout.file(RECORD)).map_err(Failure::failed)?;
    let mut kept = Vec::new();
    for role in DatabaseRole::ALL {
        let path = layout.password(role);
        if std::fs::symlink_metadata(&path).is_ok() {
            kept.push((role, layout::read_password(&path).map_err(Failure::failed)?));
        } else if record.is_some() {
            return Err(Failure::failed(format!(
                "The folder {} holds the record of an install (install.toml), but its password file {} is missing, and a new password could not open the database that the install may have made; put the file back from a backup, then run the install again.",
                Quoted(layout.folder()),
                Quoted(&path)
            )));
        }
    }
    terminal.say(&format!(
        "✓ The folder holds an earlier install; its files will be written again, and its {} kept",
        match kept.len() {
            0 => "passwords, if any, are".to_owned(),
            1 => "one database password is".to_owned(),
            count => format!("{count} database passwords are"),
        }
    ));
    Ok(Earlier { kept, project: record.map(|record| record.project) })
}

/// The `docker volume ls` format that [`earlier_data`] reads: the Compose project of each volume.
const PROJECT_OF_A_VOLUME: &str = "{{.Label \"com.docker.compose.project\"}}";

/// For a new install: when Docker holds the volumes of another Observatory project, such as an
/// earlier install whose folder is gone, says so in one sentence and asks whether to go on.
/// `--accept-earlier-data` agrees beforehand. Nothing is written before the answer.
fn earlier_data(
    system: &dyn System,
    terminal: &mut dyn Terminal,
    project: &Project,
    accepted: bool,
) -> Result<(), Failure> {
    let listed = system.docker(&[
        "volume",
        "ls",
        "--filter",
        "label=com.docker.compose.project",
        "--format",
        PROJECT_OF_A_VOLUME,
    ]);
    let Ok(ran) = listed.as_ref().map_err(|_| ()).and_then(|ran| if ran.succeeded { Ok(ran) } else { Err(()) }) else {
        return Err(Failure::failed(
            "Docker did not list its volumes; check that docker info works, then run the install again.",
        ));
    };
    let mut others: Vec<&str> = ran
        .stdout
        .lines()
        .map(str::trim)
        .filter(|name| *name != project.as_str() && record::Project::parse(name).is_some())
        .collect();
    others.sort_unstable();
    others.dedup();
    let Some(first) = others.first() else { return Ok(()) };
    // The command it names uses Docker alone, and reads no file of a folder.
    let sudo = if needs_sudo(system, None) { "sudo " } else { "" };
    let notice = format!(
        "Docker holds the data of an earlier install of Observatory that this folder did not make (the project {}): its database is still in the volume {first}_database, and {sudo}docker volume ls --filter label=com.docker.compose.project={first} shows its volumes; this install makes a new project beside it, and does not use that data.",
        others.join(", ")
    );
    if accepted {
        terminal.say(&format!("✓ Agreed with --accept-earlier-data: {notice}"));
        return Ok(());
    }
    if !terminal.can_ask() {
        return Err(Failure::usage(format!(
            "Docker holds the data of an earlier install of Observatory (the project {}), and the install cannot ask whether to make a new one beside it, because its input is not a terminal; give --accept-earlier-data to go on.",
            others.join(", ")
        )));
    }
    terminal.say("");
    terminal.say(&notice);
    loop {
        match answer(terminal, "Go on with a new install beside it? Type yes or no: ")?.to_ascii_lowercase().as_str() {
            "yes" | "y" => return Ok(()),
            "no" | "n" => {
                return Err(Failure::failed(
                    "The install stopped, and nothing was written; to use the earlier install's data, put back the folder that made it, whose install.toml names its project, and run the install there with --rewrite-files.",
                ));
            }
            _ => {}
        }
    }
}

/// The sentence for a question that cannot be asked, which names the option that answers it.
fn cannot_ask(option: &str, what: &str) -> Failure {
    Failure::usage(format!(
        "The install cannot ask for {what}, because its input is not a terminal; give it with {option}."
    ))
}

/// One line of an answer, or the end of the install when the input has ended.
fn answer(terminal: &mut dyn Terminal, question: &str) -> Result<String, Failure> {
    match terminal.ask(question) {
        Ok(Some(answer)) => Ok(answer),
        Ok(None) => Err(Failure::failed("The install stopped, because no answer came; nothing was written.")),
        Err(error) => Err(Failure::failed(format!(
            "The answer could not be read ({}), so nothing was written; run the install again.",
            on_one_line(&error.to_string())
        ))),
    }
}

/// Asks the two questions, or takes their answers from the options. `downloads` is the sentence
/// about the images ([`download_notice`]).
fn ask(system: &dyn System, terminal: &mut dyn Terminal, given: &Given, downloads: &str) -> Result<Chosen, Failure> {
    let (hostname, addresses) = ask_hostname(system, terminal, given)?;
    loop {
        let route = match given.route {
            Some(route) => route,
            None if !terminal.can_ask() => {
                return Err(cannot_ask(
                    "--certificate automatic or --certificate own",
                    "the way to get the certificate",
                ));
            }
            None => ask_route(terminal)?,
        };
        let chosen = match route {
            Route::Automatic => ask_automatic(terminal, given, &hostname, &addresses, downloads)?,
            Route::Own => ask_own(system, terminal, given, &hostname, downloads)?,
        };
        if let Some(chosen) = chosen {
            return Ok(chosen);
        }
        // The automatic certificate could not be had, or was turned down: ask the route again.
    }
}

/// The hostname and its addresses.
fn ask_hostname(
    system: &dyn System,
    terminal: &mut dyn Terminal,
    given: &Given,
) -> Result<(Hostname, Vec<IpAddr>), Failure> {
    if let Some(text) = &given.hostname {
        let hostname = Hostname::parse(text).map_err(|error| Failure::usage(format!("--hostname: {error}")))?;
        let addresses = hostname::addresses(system, &hostname).map_err(Failure::failed)?;
        terminal.say(&format!("✓ {hostname} points at {}", hostname::shown(&addresses)));
        return Ok((hostname, addresses));
    }
    if !terminal.can_ask() {
        return Err(cannot_ask("--hostname", "the hostname"));
    }
    terminal.say("");
    terminal.say("What hostname will people open Observatory at? It needs a record in DNS that points at this server.");
    loop {
        let typed = answer(terminal, "Hostname: ")?;
        let checked = Hostname::parse(&typed)
            .map_err(|error| error.to_string())
            .and_then(|hostname| hostname::addresses(system, &hostname).map(|addresses| (hostname, addresses)));
        match checked {
            Ok((hostname, addresses)) => {
                terminal.say(&format!("✓ {hostname} points at {}", hostname::shown(&addresses)));
                return Ok((hostname, addresses));
            }
            Err(sentence) => terminal.say(&format!("✗ {sentence}")),
        }
    }
}

/// Asks how to get the certificate.
fn ask_route(terminal: &mut dyn Terminal) -> Result<Route, Failure> {
    terminal.say("");
    terminal.say("How will Observatory get its https certificate?");
    terminal.say("  1  Automatic: free, from a public certificate authority. This server must be reachable from the internet on ports 80 and 443.");
    terminal.say("  2  The company's own: you give a certificate file and its key file.");
    loop {
        match answer(terminal, "Type 1 or 2: ")?.to_ascii_lowercase().as_str() {
            "1" | "automatic" => return Ok(Route::Automatic),
            "2" | "own" => return Ok(Route::Own),
            _ => {}
        }
    }
}

/// The sentence that every route says about the images, which tells whether the install calls
/// outside the company's network for them.
///
/// Without `--images`, the install downloads each pinned image by its digest in step 3, unless
/// Docker has it already ([`crate::start::images`]). The sentence names the images of the front
/// (Caddy) and the database (PostgreSQL) only: the install never downloads the server's image,
/// which Docker must have. With `--images`, the install downloads nothing: it stops when the file
/// does not bring every image. A trial says "this machine", an install on a server "this server".
fn download_notice(request: &Request) -> String {
    let machine = if matches!(request.mode, Mode::Local { .. }) { "machine" } else { "server" };
    if request.images.is_some() {
        "The install downloads no image: the images file holds every image that it needs.".to_owned()
    } else {
        format!(
            "The install downloads the pinned Caddy and PostgreSQL images from Docker Hub, over the internet, unless this {machine} has them already."
        )
    }
}

/// What the person agrees to with the automatic certificate, and then the sentence about the
/// images, `downloads`.
fn public_notice(hostname: &Hostname, downloads: &str) -> String {
    format!(
        "The automatic certificate comes from a public certificate authority, Let's Encrypt or ZeroSSL: the https front asks it over the internet for the certificate, and again every few weeks to renew it, and the hostname {hostname} then appears in public certificate logs, where anyone can read it. {downloads}"
    )
}

/// The automatic certificate: a name that a public authority will name, and the person's
/// agreement. `None` when the person should choose again.
fn ask_automatic(
    terminal: &mut dyn Terminal,
    given: &Given,
    hostname: &Hostname,
    addresses: &[IpAddr],
    downloads: &str,
) -> Result<Option<Chosen>, Failure> {
    match hostname::public_certificate_possible(hostname, addresses) {
        Ok(None) => {}
        Ok(Some(warning)) => terminal.warn(&warning),
        Err(sentence) if given.route.is_some() || !terminal.can_ask() => return Err(Failure::failed(sentence)),
        Err(sentence) => {
            terminal.say(&format!("✗ {sentence}"));
            return Ok(None);
        }
    }
    if given.accept_public_logs {
        terminal.say(&format!("✓ Agreed with --accept-public-logs: {}", public_notice(hostname, downloads)));
        return Ok(Some(Chosen::Automatic(hostname.clone())));
    }
    if !terminal.can_ask() {
        return Err(Failure::usage(format!(
            "The automatic certificate puts the hostname {hostname} into public certificate logs, and the install cannot ask whether that is right, because its input is not a terminal; give --accept-public-logs to agree, or choose --certificate own."
        )));
    }
    terminal.say("");
    terminal.say(&public_notice(hostname, downloads));
    loop {
        match answer(terminal, "Go on with the automatic certificate? Type yes or no: ")?.to_ascii_lowercase().as_str()
        {
            "yes" | "y" => return Ok(Some(Chosen::Automatic(hostname.clone()))),
            "no" | "n" if given.route.is_some() => {
                return Err(Failure::failed(
                    "The install stopped, and nothing was written, because the automatic certificate needs the hostname in public certificate logs; to avoid that, run it again with --certificate own.",
                ));
            }
            "no" | "n" => {
                terminal.say("Then choose the company's own certificate.");
                return Ok(None);
            }
            _ => {}
        }
    }
}

/// The company's own certificate and key, read and judged.
fn ask_own(
    system: &dyn System,
    terminal: &mut dyn Terminal,
    given: &Given,
    hostname: &Hostname,
    downloads: &str,
) -> Result<Option<Chosen>, Failure> {
    if let (Some(certificate_file), Some(key_file)) = (&given.certificate_file, &given.key_file) {
        let supplied = judged(system, certificate_file, key_file, hostname).map_err(Failure::failed)?;
        return Ok(Some(own(terminal, hostname, supplied, downloads)));
    }
    if !terminal.can_ask() {
        return Err(cannot_ask("--certificate-file and --key-file", "the certificate and its key"));
    }
    terminal.say("");
    terminal.say("Give the paths of the two files, in PEM form.");
    loop {
        let certificate_file =
            answer(terminal, "Certificate file (the certificate first, then the certificates that issued it): ")?;
        let key_file = answer(terminal, "Key file (without a passphrase): ")?;
        match judged(system, Path::new(&certificate_file), Path::new(&key_file), hostname) {
            Ok(supplied) => return Ok(Some(own(terminal, hostname, supplied, downloads))),
            Err(sentence) => terminal.say(&format!("✗ {sentence}")),
        }
    }
}

/// Reads both files and judges them.
fn judged(
    system: &dyn System,
    certificate_file: &Path,
    key_file: &Path,
    hostname: &Hostname,
) -> Result<Supplied, String> {
    let certificate_text = certificate::read(certificate_file)?;
    let key_text = certificate::read(key_file)?;
    certificate::judge((certificate_file, &certificate_text), (key_file, &key_text), hostname, system.now())
}

/// Says what was found in a certificate that passed, with its warnings, names the authority that
/// every device must trust, and then says `downloads`, the sentence about the images.
fn own(terminal: &mut dyn Terminal, hostname: &Hostname, supplied: Supplied, downloads: &str) -> Chosen {
    let covered_by =
        if supplied.covered_by == hostname.as_str() { String::new() } else { format!(" (as {})", supplied.covered_by) };
    terminal.say(&format!(
        "✓ The certificate covers {hostname}{covered_by} until {}, in {} days, and the key belongs to it",
        supplied.until, supplied.days_left
    ));
    for warning in &supplied.warnings {
        terminal.warn(warning);
    }
    if let Some(authority) = &supplied.authority {
        terminal.warn(&format!(
            "The certificate was issued by {}; every device that opens Observatory must trust that authority, and passkeys fail on a device that does not.",
            on_one_line(authority)
        ));
    }
    terminal.say(downloads);
    Chosen::Own(hostname.clone(), Box::new(supplied))
}

/// The sentence for a file that could not be written.
fn not_written(path: &Path, error: &std::io::Error) -> Failure {
    Failure::failed(format!(
        "{} could not be written ({}); check the folder, then run the install again.",
        Quoted(path),
        on_one_line(&error.to_string())
    ))
}

/// Writes the files of the install, each relative to the folder, which is opened once
/// ([`Folder::open_or_make`]).
///
/// The order: the passwords, the certificate and key, the settings, the front's file, the
/// container file, and `install.toml` last, so that its presence means every other file is there.
///
/// # Errors
///
/// Fails with a sentence for the first file that cannot be written.
fn write(
    system: &dyn System,
    terminal: &mut dyn Terminal,
    layout: &Layout,
    answers: &Answers<'_>,
    supplied: Option<&Supplied>,
    kept: &Kept,
) -> Result<(), Failure> {
    let folder =
        Folder::open_or_make(layout.folder(), FOLDER_MODE).map_err(|error| not_written(layout.folder(), &error))?;
    let secrets = folder.folder(SECRETS, SECRETS_MODE, true).map_err(|error| not_written(&layout.secrets(), &error))?;
    write_passwords(system, terminal, layout, &secrets, answers, kept)?;
    write_certificate(system, terminal, layout, &folder, &secrets, supplied)?;
    for (name, text) in [
        (SETTINGS, templates::settings(answers)),
        (CADDYFILE, templates::caddyfile(answers)),
        (COMPOSE, templates::compose(answers)),
        (RECORD, templates::record(answers)),
    ] {
        let path = layout.file(name);
        folder
            .write_file(system, name, text.as_bytes(), PLAIN_MODE, None)
            .map_err(|error| not_written(&path, &error))?;
        terminal.say(&format!("✓ Wrote {}", Quoted(&path)));
    }
    Ok(())
}

/// Makes the database passwords that are not kept, and gives the kept ones their mode and owner
/// again. When root installs, each password goes to the server's user (see [`crate::layout`]).
fn write_passwords(
    system: &dyn System,
    terminal: &mut dyn Terminal,
    layout: &Layout,
    secrets: &Folder,
    answers: &Answers<'_>,
    kept: &Kept,
) -> Result<(), Failure> {
    let root = system.user().is_root();
    let owner = root.then_some(answers.server_user);
    let mut made = 0_usize;
    for role in DatabaseRole::ALL {
        let path = layout.password(role);
        if kept.iter().any(|(kept, _)| *kept == role) {
            secrets.secure_secret(system, role.file_name(), owner).map_err(|error| not_written(&path, &error))?;
            continue;
        }
        let password = Password::make(system).map_err(|error| random_failed(&error))?;
        secrets
            .write_new_secret(system, role.file_name(), password.expose().as_bytes(), owner)
            .map_err(|error| not_written(&path, &error))?;
        made = made.saturating_add(1);
    }
    let who = if root { "only root" } else { "only this user" };
    let shown = Quoted(secrets.path());
    let passwords = |count: usize| {
        if count == 1 { "one database password".to_owned() } else { format!("{count} database passwords") }
    };
    terminal.say(&match (made, kept.len()) {
        (_, 0) => format!("✓ Made the three database passwords in {shown}, which {who} can open"),
        (0, _) => format!("✓ Kept the three database passwords in {shown}, which {who} can open"),
        (made, kept) => {
            format!("✓ Kept {} and made {} in {shown}, which {who} can open", passwords(kept), passwords(made))
        }
    });
    Ok(())
}

/// Writes the company's certificate and key, or removes the copies that an earlier install
/// made when this one takes no certificate of the company's.
fn write_certificate(
    system: &dyn System,
    terminal: &mut dyn Terminal,
    layout: &Layout,
    folder: &Folder,
    secrets: &Folder,
    supplied: Option<&Supplied>,
) -> Result<(), Failure> {
    let certificate_path = layout.tls_certificate();
    let key_path = layout.tls_key();
    if let Some(supplied) = supplied {
        let tls = folder.folder(TLS, FOLDER_MODE, false).map_err(|error| not_written(&layout.file(TLS), &error))?;
        tls.write_file(system, TLS_CERTIFICATE, supplied.chain.as_bytes(), PLAIN_MODE, None)
            .map_err(|error| not_written(&certificate_path, &error))?;
        secrets
            .write_file(system, TLS_KEY, supplied.expose_key().as_bytes(), SECRET_MODE, None)
            .map_err(|error| not_written(&key_path, &error))?;
        terminal.say(&format!(
            "✓ Wrote the certificate to {} and its key to {}",
            Quoted(&certificate_path),
            Quoted(&key_path)
        ));
        return Ok(());
    }
    let removed_certificate = if std::fs::symlink_metadata(layout.file(TLS)).is_ok() {
        let tls = folder.folder(TLS, FOLDER_MODE, false).map_err(|error| not_written(&layout.file(TLS), &error))?;
        tls.remove_if_there(TLS_CERTIFICATE).map_err(|error| not_written(&certificate_path, &error))?
    } else {
        false
    };
    let removed_key = secrets.remove_if_there(TLS_KEY).map_err(|error| not_written(&key_path, &error))?;
    if removed_certificate || removed_key {
        terminal.say("✓ Removed the copies of the company's certificate and key that the earlier install used");
    }
    Ok(())
}

#[cfg(test)]
mod tests;
