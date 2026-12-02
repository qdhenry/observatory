//! The checks of the server, before the install asks anything or writes anything.
//!
//! | Check | Passes when | Failure sentence starts with |
//! |---|---|---|
//! | [`user`] | The tool runs as root. `--local` needs no root | "The install must run as root" |
//! | [`server_account`] | When root installs: no account has the user id the server runs as, 65532 | "The account … on this server has the user id 65532" |
//! | [`docker`] | `docker info` reaches Docker Engine 28.3.3 or newer, which runs as root, without remapped user ids, and is not the snap package | "Docker is not installed", "Docker is installed but not running", "This user may not use Docker", "Docker … lets other machines …", "Docker on this server runs rootless", "… remaps user ids", "… is the snap package", "Docker did not answer" |
//! | [`compose`] | `docker compose version` gives version 2.20.2 or newer | "Docker's Compose plugin is missing", "Docker Compose … is too old" |
//! | [`folder`] | The install's folder, or the folder above it where it would be made, can be written; when root installs, root owns every folder on the way and only root may change them | "This user may not write to", "… is on a file system that cannot be written", "… is a file", "The folder … can be changed by other users", "The folder … belongs to another user" |
//! | [`project`] | Docker holds no container of the install's project that another folder made, and no volume of it that this folder did not make | "Docker already has containers of this install's project", "Docker already holds the volumes" |
//! | [`ports`] | TCP ports 80 and 443 are free on every address; with `--local`, the chosen port on `127.0.0.1` and `::1`. Both by asking the system and by reading Docker's own list of published ports | "Port 80 is in use by …" |
//!
//! Each passed check writes one line that starts with `✓`. The first check that fails ends the
//! install with its one sentence, which says what to do, and exit status 1. The hostname is
//! checked when it is asked ([`crate::hostname`]), and the company's own certificate when its
//! files are given ([`crate::certificate`]).
//!
//! **Why Docker 28.3.3.** Before Docker Engine 28.0.0, other machines on the server's network
//! could reach ports published only to the server itself, such as `127.0.0.1:80`
//! (release notes of 28.0.0, moby/moby#49325). In 28.2.0 to 28.3.2 a reload of firewalld opened
//! them again (CVE-2025-54388, GHSA-x4rx-4gw3-53p4). 28.3.3 fixed that. A trial publishes on
//! `127.0.0.1` and `::1` only, and the database must never be reached from outside.

use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use std::path::Path;

use crate::cli::Failure;
use crate::system::{PortState, Ran, RunError, System, UserIds, Writable, needs_sudo, sudo_for_root_only};
use crate::templates::SERVER_USER;
use crate::terminal::Terminal;
use crate::{Quoted, on_one_line};

/// The oldest Docker Compose that reads the container file.
///
/// Version 1 was a separate program, `docker-compose`; the plugin `docker compose` starts at 2.
/// The server's health check sets `start_interval`, which Compose reads from 2.20.2 on (with
/// Docker Engine 25 or newer, below [`OLDEST_DOCKER`]); an older one refuses the file.
pub const OLDEST_COMPOSE: [u32; 3] = [2, 20, 2];

/// The oldest Docker Engine that keeps ports published to the server itself from other machines
/// on its network, also after a reload of firewalld. The module documentation says why.
pub const OLDEST_DOCKER: [u32; 3] = [28, 3, 3];

/// Where Docker installed from the snap package keeps its data.
const SNAP_ROOT: &str = "/var/snap/docker/";

/// The ports that the install's https front will publish.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Ports {
    /// An install: TCP ports 80 and 443, on every address of the server.
    Install,
    /// `--local`: this TCP port, on `127.0.0.1` and `::1` only.
    Local(u16),
}

/// The ports of an install.
const INSTALL_PORTS: [u16; 2] = [80, 443];

/// The install that the checks are for: its Compose project and its folder. A container of
/// this project made from this folder is this install's own.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub struct Ours<'a> {
    /// The install's Compose project.
    pub project: &'a str,
    /// The install's folder, absolute.
    pub folder: &'a Path,
}

impl<'a> Ours<'a> {
    /// The install with this project, in this folder.
    #[must_use]
    pub const fn new(project: &'a str, folder: &'a Path) -> Self {
        Self { project, folder }
    }

    /// Whether `working_dir`, from Compose's label on a container, is this install's folder.
    pub(crate) fn made_here(&self, working_dir: &str) -> bool {
        let there = Path::new(working_dir);
        there == self.folder
            || matches!((there.canonicalize(), self.folder.canonicalize()), (Ok(there), Ok(here)) if there == here)
    }
}

/// Checks that the tool runs as root, unless `--local` asked for none, and returns the user.
///
/// An install writes to `/etc/observatory`, makes files that only root can read, and needs
/// ports 80 and 443. A trial with `--local` can run as any user who may use Docker.
///
/// # Errors
///
/// Fails when root is needed and the user is another.
pub fn user(system: &dyn System, terminal: &mut dyn Terminal, needs_root: bool) -> Result<UserIds, Failure> {
    let user = system.user();
    if user.is_root() {
        terminal.say("✓ Running as root");
    } else if needs_root {
        return Err(Failure::failed(
            "The install must run as root, to use ports 80 and 443 and to keep its passwords from other users; run it again with sudo in front.",
        ));
    }
    Ok(user)
}

/// Checks that no account on the server has the user id that the server's container runs as.
///
/// The install calls it when root installs. Such an account could read the database passwords
/// through the running container, whose processes run with that id.
///
/// # Errors
///
/// Fails when an account has that id.
pub fn server_account(system: &dyn System, terminal: &mut dyn Terminal) -> Result<(), Failure> {
    let uid = SERVER_USER.uid;
    if let Some(name) = system.account(uid) {
        return Err(Failure::failed(format!(
            "The account {:?} on this server has the user id {uid}, which the server's container runs as, so that account could read the database passwords through the running container; give the account another user id, or remove it, then run the install again.",
            on_one_line(&name)
        )));
    }
    terminal.say(&format!("✓ No account on this server has the user id {uid}, which the server runs as"));
    Ok(())
}

/// What `docker info` says about the engine.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Engine {
    version: String,
    root_dir: String,
    operating_system: String,
    security_options: Vec<String>,
}

/// The `docker info` format that [`engine`] reads: one value on each line, then one security
/// option on each line.
const INFO_FORMAT: &str =
    "{{.ServerVersion}}\n{{.DockerRootDir}}\n{{.OperatingSystem}}\n{{range .SecurityOptions}}{{.}}\n{{end}}";

/// The engine in the output of [`INFO_FORMAT`].
fn engine(stdout: &str) -> Option<Engine> {
    let mut lines = stdout.lines().map(str::trim);
    let version = lines.next().filter(|version| !version.is_empty())?.to_owned();
    let root_dir = lines.next().unwrap_or_default().to_owned();
    let operating_system = lines.next().unwrap_or_default().to_owned();
    let security_options = lines.filter(|line| !line.is_empty()).map(str::to_owned).collect();
    Some(Engine { version, root_dir, operating_system, security_options })
}

/// The first three numbers of a version such as `29.7.2`, `28.3.3-ce` or `26.1.5+dfsg1`.
fn version_numbers(version: &str) -> Option<[u32; 3]> {
    let mut numbers = version.trim_start_matches('v').split('.').map(|part| {
        let digits: String = part.chars().take_while(char::is_ascii_digit).collect();
        digits.parse::<u32>().ok()
    });
    let major = numbers.next()??;
    Some([major, numbers.next().flatten().unwrap_or(0), numbers.next().flatten().unwrap_or(0)])
}

/// Checks that Docker is installed, that its daemon answers, and that the install can run on it.
///
/// That is Docker Engine 28.3.3 or newer, run as root, without remapped user ids, and not the
/// snap package. Docker Desktop passes with a warning.
///
/// # Errors
///
/// Fails when there is no `docker` program, when its daemon cannot be reached, when this user
/// may not use it, when it answers in a way the tool does not know, or when it is of a kind or
/// version the install cannot run on.
pub fn docker(system: &dyn System, terminal: &mut dyn Terminal) -> Result<(), Failure> {
    let ran = system.docker(&["info", "--format", INFO_FORMAT]).map_err(|error| match error {
        RunError::NotFound => Failure::failed(
            "Docker is not installed on this server; install Docker Engine (https://docs.docker.com/engine/install/), then run the install again.",
        ),
        RunError::TimedOut(limit) => Failure::failed(format!(
            "Docker did not answer within {} seconds; check that `docker info` works, then run the install again.",
            limit.as_secs()
        )),
        RunError::Io(error) => Failure::failed(format!(
            "Docker could not be run ({}); check that `docker info` works, then run the install again.",
            on_one_line(&error.to_string())
        )),
    })?;
    let Some(engine) = ran.succeeded.then(|| engine(&ran.stdout)).flatten() else {
        return Err(docker_failed(system, &ran));
    };
    let version = on_one_line(&engine.version);
    let Some(numbers) = version_numbers(&engine.version) else {
        return Err(Failure::failed(format!(
            "Docker gave a version that the install cannot read ({version}); check that `docker info` works, then run the install again."
        )));
    };
    if numbers < OLDEST_DOCKER {
        let [major, minor, patch] = OLDEST_DOCKER;
        return Err(Failure::failed(format!(
            "Docker {version} lets other machines on this server's network reach ports that are published to this server only; update Docker Engine to {major}.{minor}.{patch} or newer (https://docs.docker.com/engine/install/), then run the install again."
        )));
    }
    let has = |option: &str| engine.security_options.iter().any(|line| line.split(',').any(|part| part == option));
    if engine.root_dir.starts_with(SNAP_ROOT) {
        return Err(Failure::failed(
            "Docker on this server is the snap package, which is confined and cannot mount the install's files from most folders; install Docker Engine from Docker's own packages (https://docs.docker.com/engine/install/), then run the install again.",
        ));
    }
    if has("name=rootless") {
        return Err(Failure::failed(
            "Docker on this server runs rootless, so the containers would see the install's password files under other user ids and could not read them; the install does not support rootless Docker yet, so run it with Docker Engine that runs as root.",
        ));
    }
    if has("name=userns") {
        return Err(Failure::failed(
            "Docker on this server remaps user ids (userns-remap), so the containers would see the install's password files under other user ids and could not read them; the install does not support remapped ids yet, so run it with a Docker Engine that does not remap them.",
        ));
    }
    terminal.say(&format!("✓ Docker {version} is running"));
    if engine.operating_system == "Docker Desktop" {
        terminal.warn(
            "This is Docker Desktop, whose file sharing does not keep the owners of files, so inside a container any user can read the install's passwords; use Docker Engine on a Linux server for an install that holds real data.",
        );
    }
    Ok(())
}

/// The sentence for a failed `docker info`, read from what it wrote to standard error.
fn docker_failed(system: &dyn System, ran: &Ran) -> Failure {
    match docker_fault(&ran.stderr) {
        DockerFault::NotRunning => Failure::failed(format!(
            "Docker is installed but not running; start it ({}systemctl start docker on most Linux servers), then run the install again.",
            sudo_for_root_only(system)
        )),
        DockerFault::NoPermission => Failure::failed(
            "This user may not use Docker; run the install with sudo in front, or add the user to the group docker.",
        ),
        DockerFault::Other(words) => Failure::failed(format!(
            "Docker did not answer as expected ({words}); check that `docker info` works, then run the install again."
        )),
    }
}

/// What a failed call of Docker means.
#[derive(Debug, Clone, PartialEq, Eq)]
enum DockerFault {
    /// The client cannot reach the daemon: it is stopped, or its socket is missing.
    NotRunning,
    /// The daemon's socket refuses this user.
    NoPermission,
    /// Anything else, with the first line of Docker's words.
    Other(String),
}

/// Reads why a call of Docker failed from what it wrote to standard error.
///
/// Docker 29 writes "failed to connect to the docker API at … if the daemon is running"; older
/// versions write "Cannot connect to the Docker daemon at …. Is the docker daemon running?".
/// A socket that this user may not open gives "permission denied" in both.
fn docker_fault(stderr: &str) -> DockerFault {
    let words = stderr.to_lowercase();
    if words.contains("permission denied") {
        DockerFault::NoPermission
    } else if words.contains("failed to connect to the docker api")
        || words.contains("cannot connect to the docker daemon")
        || words.contains("daemon is running")
        || words.contains("docker daemon running")
    {
        DockerFault::NotRunning
    } else {
        DockerFault::Other(first_line(stderr))
    }
}

/// The first line of a program's words that is not empty, on one line, or a stand-in.
fn first_line(words: &str) -> String {
    words
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map_or_else(|| "it gave no reason".to_owned(), on_one_line)
}

/// Checks that Docker's Compose plugin is installed, at [`OLDEST_COMPOSE`] or newer.
///
/// # Errors
///
/// Fails when the plugin is missing, too old, or answers in a way the tool does not know.
pub fn compose(system: &dyn System, terminal: &mut dyn Terminal) -> Result<(), Failure> {
    let ran = system.docker(&["compose", "version", "--short"]).map_err(|error| match error {
        RunError::NotFound => Failure::failed(
            "Docker is not installed on this server; install Docker Engine (https://docs.docker.com/engine/install/), then run the install again.",
        ),
        RunError::TimedOut(limit) => Failure::failed(format!(
            "Docker Compose did not answer within {} seconds; check that `docker compose version` works, then run the install again.",
            limit.as_secs()
        )),
        RunError::Io(error) => Failure::failed(format!(
            "Docker Compose could not be run ({}); check that `docker compose version` works, then run the install again.",
            on_one_line(&error.to_string())
        )),
    })?;
    if !ran.succeeded {
        let words = ran.stderr.to_lowercase();
        if words.contains("unknown command") || words.contains("is not a docker command") {
            return Err(Failure::failed(
                "Docker's Compose plugin is missing; install it (the package docker-compose-plugin), then run the install again.",
            ));
        }
        return Err(Failure::failed(format!(
            "Docker Compose did not answer as expected ({}); check that `docker compose version` works, then run the install again.",
            first_line(&ran.stderr)
        )));
    }
    let version = ran.stdout.trim().trim_start_matches('v');
    match version_numbers(version) {
        Some(numbers) if numbers >= OLDEST_COMPOSE => {
            terminal.say(&format!("✓ Docker Compose {} is installed", on_one_line(version)));
            Ok(())
        }
        Some(_) => Err(Failure::failed(format!(
            "Docker Compose {} is too old; install version {} or newer (the package docker-compose-plugin), then run the install again.",
            on_one_line(version),
            OLDEST_COMPOSE.map(|number| number.to_string()).join(".")
        ))),
        None => Err(Failure::failed(format!(
            "Docker Compose gave a version that the install cannot read ({}); check that `docker compose version` works, then run the install again.",
            first_line(version)
        ))),
    }
}

/// Checks that the install's folder can be written, or made, and that root's rule for the
/// folders on the way holds ([`crate::system::folder_rule`]).
///
/// # Errors
///
/// Fails when this user may not write there, the file system is read-only, a file stands in the
/// place of the folder, other users may change a folder on the way, or, when root installs,
/// another user owns one.
pub fn folder(system: &dyn System, terminal: &mut dyn Terminal, folder: &Path) -> Result<(), Failure> {
    let shown = Quoted(folder);
    match system.writable(folder) {
        Writable::Yes => {
            terminal.say(&format!("✓ The folder {shown} can be written"));
            Ok(())
        }
        Writable::Forbidden => Err(Failure::failed(format!(
            "This user may not write to {shown}; run the install with sudo in front, or choose another folder with --dir."
        ))),
        Writable::ReadOnly => Err(Failure::failed(format!(
            "{shown} is on a file system that cannot be written; choose another folder with --dir."
        ))),
        Writable::NotAFolder => Err(Failure::failed(format!(
            "{shown} is a file, or lies below one, and not a folder; choose a folder with --dir."
        ))),
        Writable::OpenToOthers(at) => Err(Failure::failed(format!(
            "The folder {} can be changed by other users, who could then swap the install's files; make it writable by its owner only (chmod go-w {}), then run the install again.",
            Quoted(&at),
            Quoted(&at)
        ))),
        Writable::OwnedByAnother(at) => Err(Failure::failed(format!(
            "The folder {} belongs to another user, who could then swap the files that root writes below it; choose a folder that root owns, such as /etc/observatory, with --dir.",
            Quoted(&at)
        ))),
    }
}

/// The lines of a call of Docker that must answer, or the sentence for one that did not.
fn docker_lines(system: &dyn System, arguments: &[&str], what: &str) -> Result<Vec<String>, Failure> {
    match system.docker(arguments) {
        Ok(ran) if ran.succeeded => {
            Ok(ran.stdout.lines().map(str::trim).filter(|line| !line.is_empty()).map(str::to_owned).collect())
        }
        Ok(ran) => Err(Failure::failed(format!(
            "Docker did not list {what} ({}); check that `docker info` works, then run the install again.",
            first_line(&ran.stderr)
        ))),
        Err(_) => Err(Failure::failed(format!(
            "Docker did not list {what}; check that `docker info` works, then run the install again."
        ))),
    }
}

/// Checks that Docker holds nothing of the install's project that this folder did not make.
///
/// No container of the project may come from another folder, and, when `made_here` is false,
/// no volume of it may exist. `made_here` says whether this folder's `install.toml` names the
/// project, so that its database may be this folder's.
///
/// # Errors
///
/// Fails when such a container or volume exists, or when Docker does not list them.
pub fn project(
    system: &dyn System,
    terminal: &mut dyn Terminal,
    ours: &Ours<'_>,
    made_here: bool,
) -> Result<(), Failure> {
    let label = format!("label=com.docker.compose.project={}", ours.project);
    let folders = docker_lines(
        system,
        &["ps", "--all", "--filter", &label, "--format", "{{.Label \"com.docker.compose.project.working_dir\"}}"],
        "its containers",
    )?;
    if let Some(other) = folders.iter().find(|folder| !ours.made_here(folder)) {
        // The command it names reads the container file of the other folder, which may be root's
        // while this user is not root, as when a trial meets an install.
        let sudo = if needs_sudo(system, Some(Path::new(other))) { "sudo " } else { "" };
        let other = on_one_line(other);
        return Err(Failure::failed(format!(
            "Docker already has containers of this install's project {} that were made from the folder {other:?}; run the install there with --dir {other:?}, or remove those containers ({sudo}docker compose --file {other:?}/compose.yaml down), then run the install again.",
            ours.project
        )));
    }
    let volumes = docker_lines(system, &["volume", "ls", "--filter", &label, "--format", "{{.Name}}"], "its volumes")?;
    if !made_here && !volumes.is_empty() {
        return Err(Failure::failed(format!(
            "Docker already holds the volumes of this install's project {} ({}), which this folder did not make, and whose database was made with other passwords; use the folder that made them, or move this folder's install.toml back, then run the install again.",
            ours.project,
            on_one_line(&volumes.join(", "))
        )));
    }
    terminal.say(&format!("✓ Docker holds nothing of another install under this install's project {}", ours.project));
    Ok(())
}

/// A running container that publishes ports on the machine, from `docker ps`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Container {
    /// Its name.
    name: String,
    /// The Compose project it belongs to, when it belongs to one.
    project: Option<String>,
    /// The folder that Compose made it from, when Compose made it.
    working_dir: Option<String>,
    /// The TCP ports of the machine that it publishes, each as a range from the first to the last.
    tcp_ports: Vec<(u16, u16)>,
}

impl Container {
    /// Whether the container publishes the TCP port `port` of the machine.
    fn publishes(&self, port: u16) -> bool {
        self.tcp_ports.iter().any(|&(first, last)| (first..=last).contains(&port))
    }

    /// Whether the container is this install's own: of its project, made from its folder.
    fn is(&self, ours: &Ours<'_>) -> bool {
        self.project.as_deref() == Some(ours.project)
            && self.working_dir.as_deref().is_some_and(|dir| ours.made_here(dir))
    }
}

/// The `docker ps` format that [`container`] reads: the name, the Compose project, the folder
/// it was made from, and the ports.
const PS_FORMAT: &str = "{{.Names}}\t{{.Label \"com.docker.compose.project\"}}\t{{.Label \"com.docker.compose.project.working_dir\"}}\t{{.Ports}}";

/// One line of [`PS_FORMAT`].
fn container(line: &str) -> Option<Container> {
    let mut parts = line.splitn(4, '\t');
    let name = parts.next()?.trim();
    if name.is_empty() {
        return None;
    }
    let mut optional = || parts.next().map(str::trim).filter(|part| !part.is_empty()).map(str::to_owned);
    let project = optional();
    let working_dir = optional();
    let tcp_ports = optional().map(|column| published_tcp_ports(&column)).unwrap_or_default();
    Some(Container { name: name.to_owned(), project, working_dir, tcp_ports })
}

/// The TCP ports of the machine in Docker's column of ports, such as
/// `0.0.0.0:80->80/tcp, [::]:80->80/tcp, 0.0.0.0:8000-8001->8000-8001/tcp, 5432/tcp`.
///
/// An entry without `->` is a port of the container that is not published, and counts for nothing.
fn published_tcp_ports(column: &str) -> Vec<(u16, u16)> {
    let mut ports = Vec::new();
    for entry in column.split(',').map(str::trim) {
        let Some((machine, container)) = entry.split_once("->") else { continue };
        if !container.ends_with("/tcp") {
            continue;
        }
        let Some((_, range)) = machine.rsplit_once(':') else { continue };
        let (first, last) = range.split_once('-').unwrap_or((range, range));
        if let (Ok(first), Ok(last)) = (first.parse::<u16>(), last.parse::<u16>()) {
            ports.push((first, last));
        }
    }
    ports
}

/// Checks that the ports the https front will publish are free, and gives whether the machine
/// has the address `::1`, where a trial is published too.
///
/// Each port is asked twice: of the system, by opening it, and of Docker, by reading its own
/// list of published ports, which also holds a port that Docker publishes without the userland
/// proxy and so without a socket. A port that this install's own front publishes (its project,
/// made from its folder) counts as free: the start will replace that container.
///
/// # Errors
///
/// Fails when another program or another container holds a port, or Docker does not list its
/// containers.
pub fn ports(system: &dyn System, terminal: &mut dyn Terminal, ports: Ports, ours: &Ours<'_>) -> Result<bool, Failure> {
    let addresses: Vec<(u16, SocketAddr)> = match ports {
        Ports::Install => INSTALL_PORTS
            .iter()
            .flat_map(|&port| {
                [
                    (port, SocketAddr::from((Ipv4Addr::UNSPECIFIED, port))),
                    (port, SocketAddr::from((Ipv6Addr::UNSPECIFIED, port))),
                ]
            })
            .collect(),
        Ports::Local(port) => vec![
            (port, SocketAddr::from((Ipv4Addr::LOCALHOST, port))),
            (port, SocketAddr::from((Ipv6Addr::LOCALHOST, port))),
        ],
    };
    let states: Vec<(u16, SocketAddr, PortState)> =
        addresses.into_iter().map(|(port, address)| (port, address, system.port(address))).collect();
    let ipv6_loopback = !states.iter().any(|(_, address, state)| {
        *address == SocketAddr::from((Ipv6Addr::LOCALHOST, address.port())) && *state == PortState::NoSuchAddress
    });
    let running: Vec<Container> = docker_lines(system, &["ps", "--format", PS_FORMAT], "its containers")?
        .iter()
        .filter_map(|line| container(line))
        .collect();
    let mut wanted: Vec<u16> = states.iter().map(|(port, ..)| *port).collect();
    wanted.dedup();
    let mut held_by_ours = false;
    for port in wanted {
        let taken_on: Option<SocketAddr> = states
            .iter()
            .find(|(each, _, state)| *each == port && *state == PortState::Taken)
            .map(|(_, address, _)| *address);
        match running.iter().find(|container| container.publishes(port)) {
            Some(container) if container.is(ours) => held_by_ours = true,
            Some(container) => return Err(port_in_use_by_container(ports, port, &container.name)),
            None if taken_on.is_some() => return Err(port_in_use(system, ports, port)),
            None => {}
        }
    }
    let mut line = match ports {
        Ports::Install => "✓ Ports 80 and 443 are free".to_owned(),
        Ports::Local(port) if ipv6_loopback => format!("✓ Port {port} of this machine is free on 127.0.0.1 and ::1"),
        Ports::Local(port) => format!("✓ Port {port} of this machine is free on 127.0.0.1 (this machine has no ::1)"),
    };
    if held_by_ours {
        // A trial's front speaks http, and holds one port.
        line.push_str(match ports {
            Ports::Install => " (this install's own https front holds them now)",
            Ports::Local(_) => " (this install's own front holds it now)",
        });
    }
    terminal.say(&line);
    Ok(ipv6_loopback)
}

/// The sentence for a port that a program outside Docker holds.
fn port_in_use(system: &dyn System, ports: Ports, port: u16) -> Failure {
    match ports {
        Ports::Install => Failure::failed(format!(
            "Port {port} is in use by another program on this server; stop that program ({}ss -ltnp 'sport = :{port}' shows which), then run the install again.",
            sudo_for_root_only(system)
        )),
        Ports::Local(_) => Failure::failed(format!(
            "Port {port} of this machine is in use by another program; stop that program, or choose another port with --port."
        )),
    }
}

/// The sentence for a port that another Docker container publishes.
fn port_in_use_by_container(ports: Ports, port: u16, name: &str) -> Failure {
    let name = on_one_line(name);
    match ports {
        Ports::Install => Failure::failed(format!(
            "Port {port} is in use by the Docker container {name:?}; stop it (docker stop {name}), then run the install again."
        )),
        Ports::Local(_) => Failure::failed(format!(
            "Port {port} of this machine is in use by the Docker container {name:?}; stop it (docker stop {name}), or choose another port with --port."
        )),
    }
}

#[cfg(test)]
mod tests;
