//! What the host tool asks of the machine, behind one trait.
//!
//! [`System`] holds each question whose answer a test cannot set up for real on any machine:
//! which user runs the tool, what Docker answers, whether a port is free, what DNS says about a
//! hostname, whether a folder can be written (root can write anywhere, and the gate runs as root
//! in a Linux container), who owns a file, the time, and the random source. [`Host`] answers them
//! on the real machine. The tests answer them with a fake, so that every check can be tested:
//! Docker missing, Docker stopped, Compose missing, a port taken, a hostname that does not
//! resolve, a folder that cannot be written, not root.
//!
//! The files of an install are written for real, in the tests too: into a temporary folder.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::os::unix::fs::{self as unix_fs, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use zeroize::Zeroize;

/// How long a call of Docker may take. `docker version` answers in well under a second; a
/// daemon that is still starting can take some seconds.
pub const DOCKER_LIMIT: Duration = Duration::from_secs(30);

/// How long the tool waits for an answer on a port of this machine when it asks whether
/// something listens there.
const CONNECT_LIMIT: Duration = Duration::from_secs(1);

/// The most bytes of Docker's output that the tool reads from each stream.
const MOST_OUTPUT: u64 = 1024 * 1024;

/// The variables of Docker Compose that the tool never passes on to `docker`.
///
/// Each would change what a call of the install means: another project than the install's own,
/// another container file, more services than the call names (`COMPOSE_PROFILES=admin` would
/// start the one-off `admin` with every `up`), or variables from another file. The tool names
/// the project and the file on every call, and wants nothing else.
pub const COMPOSE_VARIABLES: [&str; 5] =
    ["COMPOSE_PROJECT_NAME", "COMPOSE_FILE", "COMPOSE_PROFILES", "COMPOSE_ENV_FILES", "COMPOSE_PROJECT_DIRECTORY"];

/// A user of the system, and that user's group, as numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct UserIds {
    /// The user's number.
    pub uid: u32,
    /// The group's number.
    pub gid: u32,
}

impl UserIds {
    /// The user and the group with these numbers.
    #[must_use]
    pub const fn new(uid: u32, gid: u32) -> Self {
        Self { uid, gid }
    }

    /// Whether this is the user root.
    #[must_use]
    pub const fn is_root(self) -> bool {
        self.uid == 0
    }
}

/// What a program that the tool ran gave back.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Ran {
    /// Whether it ended with exit status 0.
    pub succeeded: bool,
    /// What it wrote to standard output, as text.
    pub stdout: String,
    /// What it wrote to standard error, as text.
    pub stderr: String,
}

impl Ran {
    /// A program that ended with exit status 0 and wrote `stdout`.
    #[must_use]
    pub fn success(stdout: &str) -> Self {
        Self { succeeded: true, stdout: stdout.to_owned(), stderr: String::new() }
    }

    /// A program that failed and wrote `stderr`.
    #[must_use]
    pub fn failure(stderr: &str) -> Self {
        Self { succeeded: false, stdout: String::new(), stderr: stderr.to_owned() }
    }
}

/// Why a program could not be run to its end.
#[derive(Debug)]
#[non_exhaustive]
pub enum RunError {
    /// No program of that name is on the `PATH`.
    NotFound,
    /// It gave no answer within the limit, and was stopped.
    TimedOut(Duration),
    /// The system could not start it, or its output could not be read.
    Io(io::Error),
}

/// Whether a port of this machine is free.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PortState {
    /// Nothing listens on it, as far as the tool can tell.
    Free,
    /// Something listens on it.
    Taken,
    /// The machine has no such address, such as `::1` where IPv6 is off.
    NoSuchAddress,
}

/// Whether a folder can be written, and if not, why.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Writable {
    /// The folder, or the nearest folder above it that exists, can be written by this user.
    Yes,
    /// This user may not write there.
    Forbidden,
    /// The file system there is read-only.
    ReadOnly,
    /// The path, or a part of it, is a file and not a folder.
    NotAFolder,
    /// Other users may change this folder, so files written below it could be swapped.
    OpenToOthers(PathBuf),
    /// Another user owns this folder, while root installs: that user could swap the files
    /// below it, and root would then run them.
    OwnedByAnother(PathBuf),
}

/// Everything the host tool asks of the machine.
///
/// The real machine is [`Host`]. Each method says what it answers, so that a fake can answer
/// the same way.
pub trait System {
    /// The user and the group that run the tool (the effective ones).
    fn user(&self) -> UserIds;

    /// Runs `docker` with these arguments and gives back what it wrote, or why it could not run.
    /// The call has the limit [`DOCKER_LIMIT`].
    ///
    /// # Errors
    ///
    /// As [`System::docker_within`].
    fn docker(&self, arguments: &[&str]) -> Result<Ran, RunError> {
        self.docker_within(arguments, DOCKER_LIMIT)
    }

    /// Runs `docker` with these arguments, for at most `limit`, and gives back what it wrote, or
    /// why it could not run. The start uses it for the calls that take minutes: loading the
    /// images, and starting the containers, which can download them first.
    ///
    /// The program does not get the variables of Docker Compose that would choose another
    /// project, another file or more services than the call names ([`COMPOSE_VARIABLES`]).
    ///
    /// # Errors
    ///
    /// [`RunError::NotFound`] when there is no `docker` program, [`RunError::TimedOut`] when it
    /// did not end within the limit, and [`RunError::Io`] for any other failure of the system.
    fn docker_within(&self, arguments: &[&str], limit: Duration) -> Result<Ran, RunError>;

    /// Whether something listens on this TCP address of the machine.
    fn port(&self, address: SocketAddr) -> PortState;

    /// The addresses that DNS, or the system's hosts file, gives for `hostname`.
    ///
    /// # Errors
    ///
    /// Fails when the name has no address, or the system cannot resolve names.
    fn resolve(&self, hostname: &str) -> io::Result<Vec<IpAddr>>;

    /// Whether `folder` can be written by this user. When the folder does not exist yet, the
    /// answer is about the nearest folder above it that exists, where it would be made. When
    /// root asks, the folder and every folder above it must belong to root, and none may be
    /// writable by others ([`folder_rule`]).
    fn writable(&self, folder: &Path) -> Writable;

    /// The name of the account on this machine that has the user id `uid`, if one has it.
    fn account(&self, uid: u32) -> Option<String>;

    /// Whether root owns `folder`. A folder that cannot be read is not root's.
    fn root_owns(&self, folder: &Path) -> bool;

    /// Whether this machine has a program `sudo` that the user who runs the tool can start: a
    /// file of that name, which may be run, in a folder of `PATH`. A minimal server has none.
    fn has_sudo(&self) -> bool;

    /// Gives the open file to this user and group. Only root may do this.
    ///
    /// # Errors
    ///
    /// Fails when the system refuses the change.
    fn give(&self, file: &File, owner: UserIds) -> io::Result<()>;

    /// The time now.
    fn now(&self) -> SystemTime;

    /// Fills `bytes` from the operating system's random source.
    ///
    /// # Errors
    ///
    /// Fails when the system has no random source that it can read.
    fn random(&self, bytes: &mut [u8]) -> io::Result<()>;
}

/// Whether a command that a sentence names needs `sudo` in front, so that the person who types it
/// can do what the tool itself did or would do.
///
/// | The command | Needs `sudo` when |
/// |---|---|
/// | Uses Docker only, as `docker volume ls` (`folder` is `None`) | Root runs the tool, on a machine that has `sudo`. A person who typed `sudo` for the tool may not be allowed to use Docker without it; any other user has just used Docker through the tool, so needs none |
/// | Also reads the files of an install's `folder`, as `docker compose --file` and `observatory status` do | Root runs the tool, on a machine that has `sudo`; or another user runs it and root owns the folder: its files are then closed to every other user |
///
/// So a user who is not root but may use Docker gets no `sudo` for a folder of their own, and gets
/// it for a folder that root owns.
///
/// Root on a machine without a program `sudo` ([`System::has_sudo`]), as on a minimal server,
/// gets none: such a person did not become root through `sudo`, so they are root when they type
/// the next command too, and a command that starts with `sudo` would fail there with "command not
/// found". Until 2026-12-02 root was always told to type `sudo`.
#[must_use]
pub fn needs_sudo(system: &dyn System, folder: Option<&Path>) -> bool {
    if system.user().is_root() {
        return system.has_sudo();
    }
    folder.is_some_and(|folder| system.root_owns(folder))
}

/// `sudo ` for a command that only root may run and that a sentence names, as `systemctl start
/// docker`; nothing for root on a machine without a program `sudo`, who needs none and has none.
#[must_use]
pub fn sudo_for_root_only(system: &dyn System) -> &'static str {
    if system.user().is_root() && !system.has_sudo() { "" } else { "sudo " }
}

/// Whether one of `folders` holds a file `sudo` that may be run. `folders` is the value of
/// `PATH`; an empty part of it is skipped, and so is a part that is not a whole path.
fn sudo_in(folders: &std::ffi::OsStr) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::env::split_paths(folders).filter(|folder| folder.is_absolute()).any(|folder| {
        fs::metadata(folder.join("sudo")).is_ok_and(|file| file.is_file() && file.permissions().mode() & 0o111 != 0)
    })
}

/// The real machine.
#[derive(Debug, Clone, Copy, Default)]
#[non_exhaustive]
pub struct Host;

impl System for Host {
    fn user(&self) -> UserIds {
        UserIds::new(rustix::process::geteuid().as_raw(), rustix::process::getegid().as_raw())
    }

    fn docker_within(&self, arguments: &[&str], limit: Duration) -> Result<Ran, RunError> {
        run_limited("docker", arguments, limit)
    }

    fn port(&self, address: SocketAddr) -> PortState {
        port_state(address)
    }

    fn resolve(&self, hostname: &str) -> io::Result<Vec<IpAddr>> {
        // The port is only there because the system's resolver asks for one.
        let mut addresses: Vec<IpAddr> = (hostname, 443).to_socket_addrs()?.map(|address| address.ip()).collect();
        addresses.sort_unstable();
        addresses.dedup();
        Ok(addresses)
    }

    fn writable(&self, folder: &Path) -> Writable {
        writable(folder, self.user().is_root())
    }

    fn account(&self, uid: u32) -> Option<String> {
        // The accounts of the machine itself. A directory service (LDAP and the like) is not
        // read; its accounts would need `getent`, which is not on every server.
        fs::read_to_string("/etc/passwd").ok().and_then(|accounts| account_in(&accounts, uid))
    }

    fn root_owns(&self, folder: &Path) -> bool {
        use std::os::unix::fs::MetadataExt;
        fs::metadata(folder).is_ok_and(|metadata| metadata.uid() == 0)
    }

    fn has_sudo(&self) -> bool {
        // Without a `PATH` a shell looks in its own default folders; these are the usual ones.
        std::env::var_os("PATH").map_or_else(
            || sudo_in("/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin".as_ref()),
            |path| sudo_in(&path),
        )
    }

    fn give(&self, file: &File, owner: UserIds) -> io::Result<()> {
        unix_fs::fchown(file, Some(owner.uid), Some(owner.gid))
    }

    fn now(&self) -> SystemTime {
        SystemTime::now()
    }

    fn random(&self, bytes: &mut [u8]) -> io::Result<()> {
        getrandom::fill(bytes).map_err(|error| io::Error::other(error.to_string()))
    }
}

/// Runs `program` with `arguments`, its input closed and without [`COMPOSE_VARIABLES`], and
/// waits for it for at most `limit`.
///
/// One thread reads each output stream, so the program never blocks on a full pipe. A program
/// still running at the limit is killed.
fn run_limited(program: &str, arguments: &[&str], limit: Duration) -> Result<Ran, RunError> {
    let mut command = Command::new(program);
    for variable in COMPOSE_VARIABLES {
        command.env_remove(variable);
    }
    let mut child =
        command.args(arguments).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(
            |error| if error.kind() == io::ErrorKind::NotFound { RunError::NotFound } else { RunError::Io(error) },
        )?;
    let stdout = child.stdout.take().map(read_all);
    let stderr = child.stderr.take().map(read_all);
    let status = wait_within(&mut child, limit)?;
    let text = |reader: Option<thread::JoinHandle<io::Result<String>>>| -> Result<String, RunError> {
        reader.map_or_else(
            || Ok(String::new()),
            |reader| {
                reader
                    .join()
                    .map_err(|_| RunError::Io(io::Error::other("the reader of an output stream stopped")))?
                    .map_err(RunError::Io)
            },
        )
    };
    Ok(Ran { succeeded: status.success(), stdout: text(stdout)?, stderr: text(stderr)? })
}

/// Reads at most [`MOST_OUTPUT`] bytes of a stream on a thread of its own, as text.
fn read_all<R: Read + Send + 'static>(stream: R) -> thread::JoinHandle<io::Result<String>> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        stream.take(MOST_OUTPUT).read_to_end(&mut bytes)?;
        // Text that is UTF-8 keeps its bytes, and leaves no copy behind; other text is copied,
        // and its bytes are wiped. The output can hold a setup code.
        Ok(String::from_utf8(bytes).unwrap_or_else(|error| {
            let mut bytes = error.into_bytes();
            let text = String::from_utf8_lossy(&bytes).into_owned();
            bytes.zeroize();
            text
        }))
    })
}

/// Waits for `child` for at most `limit`, and kills it when the time is up.
fn wait_within(child: &mut Child, limit: Duration) -> Result<ExitStatus, RunError> {
    let started = Instant::now();
    loop {
        if let Some(status) = child.try_wait().map_err(RunError::Io)? {
            return Ok(status);
        }
        if started.elapsed() >= limit {
            // A failure to kill or to reap means the program ended meanwhile; either way it is over.
            drop(child.kill());
            drop(child.wait());
            return Err(RunError::TimedOut(limit));
        }
        thread::sleep(Duration::from_millis(20));
    }
}

/// Whether something listens on `address`.
///
/// Two ways of asking, because each misses a case that the other finds. Opening the port
/// fails when another socket listens on it, but on macOS a socket on one address of the
/// machine does not stop the tool from opening the same port on every address. Connecting
/// finds every program that answers on the machine's own address, but not one that listens on
/// another address only. A user other than root may not open a port below 1024 on Linux; then
/// the connection alone decides.
fn port_state(address: SocketAddr) -> PortState {
    let opened = TcpListener::bind(address);
    match &opened {
        Err(error) if error.kind() == io::ErrorKind::AddrInUse => return PortState::Taken,
        // No such address on this machine, or no IPv6 at all.
        Err(error) if matches!(error.kind(), io::ErrorKind::AddrNotAvailable | io::ErrorKind::Unsupported) => {
            return PortState::NoSuchAddress;
        }
        _ => {}
    }
    drop(opened);
    let own_address = if address.is_ipv4() {
        SocketAddr::from((Ipv4Addr::LOCALHOST, address.port()))
    } else {
        SocketAddr::from((Ipv6Addr::LOCALHOST, address.port()))
    };
    let target = if address.ip().is_unspecified() { own_address } else { address };
    if TcpStream::connect_timeout(&target, CONNECT_LIMIT).is_ok() { PortState::Taken } else { PortState::Free }
}

/// The name of the account with the user id `uid` in the text of `/etc/passwd`, whose lines
/// are `name:password:uid:gid:...`.
fn account_in(accounts: &str, uid: u32) -> Option<String> {
    accounts.lines().find_map(|line| {
        let mut fields = line.split(':');
        let name = fields.next()?;
        let id = fields.nth(1)?;
        (!name.starts_with('#') && id.parse::<u32>() == Ok(uid)).then(|| name.to_owned())
    })
}

/// A folder on the way to the install's folder, as [`folder_rule`] judges it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Step {
    /// The folder.
    pub path: PathBuf,
    /// The user that owns it.
    pub owner: u32,
    /// Its mode.
    pub mode: u32,
}

/// The rule for the folders on the way to an install that root makes.
///
/// `steps` go from `/` down to the install's folder, or to the nearest folder above it that
/// exists, in that order. `folder_exists` says whether the last step is the install's folder.
///
/// Every step must belong to root, and none may be writable by its group or by everyone: else
/// that user could swap a folder or a file below it, and root would then run the container file
/// that user wrote. A folder above the install's with the sticky bit (as `/tmp`) may be writable
/// by everyone, because the sticky bit keeps each entry to its owner; the install's folder itself
/// may not. `None` when every step keeps to the rule.
#[must_use]
pub fn folder_rule(steps: &[Step], folder_exists: bool) -> Option<Writable> {
    const STICKY: u32 = 0o1000;
    const GROUP_OR_OTHERS_WRITE: u32 = 0o022;
    let last = steps.len().saturating_sub(1);
    steps.iter().enumerate().find_map(|(index, step)| {
        let the_folder_itself = folder_exists && index == last;
        if step.owner != 0 {
            Some(Writable::OwnedByAnother(step.path.clone()))
        } else if step.mode & GROUP_OR_OTHERS_WRITE != 0 && (the_folder_itself || step.mode & STICKY == 0) {
            Some(Writable::OpenToOthers(step.path.clone()))
        } else {
            None
        }
    })
}

/// The folders from `/` down to `folder`, with their owners and modes. `folder` is canonical,
/// so that no step is a link.
fn steps_to(folder: &Path) -> io::Result<Vec<Step>> {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    folder
        .ancestors()
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .map(|path| {
            fs::symlink_metadata(path).map(|metadata| Step {
                path: path.to_owned(),
                owner: metadata.uid(),
                mode: metadata.permissions().mode(),
            })
        })
        .collect()
}

/// Whether this user can write into `folder`, or into the nearest folder above it that exists.
///
/// When `root` asks, [`folder_rule`] judges every folder on the way first. Then the question
/// is answered by doing it: a file is made there with a name of its own, and removed again.
/// Reading the modes alone would miss access lists and read-only file systems.
fn writable(folder: &Path, root: bool) -> Writable {
    let mut existing = folder;
    loop {
        match fs::metadata(existing) {
            Ok(metadata) if metadata.is_dir() => break,
            Ok(_) => return Writable::NotAFolder,
            Err(error) if error.kind() == io::ErrorKind::NotFound => match existing.parent() {
                Some(parent) if !parent.as_os_str().is_empty() => existing = parent,
                _ => return Writable::Forbidden,
            },
            Err(error) if error.kind() == io::ErrorKind::NotADirectory => return Writable::NotAFolder,
            Err(_) => return Writable::Forbidden,
        }
    }
    if root {
        // Links on the way are resolved first, so that the rule judges the folders themselves.
        let Ok(canonical) = fs::canonicalize(existing) else { return Writable::Forbidden };
        let Ok(steps) = steps_to(&canonical) else { return Writable::Forbidden };
        if let Some(fault) = folder_rule(&steps, existing == folder) {
            return fault;
        }
    } else if open_to_others(existing) {
        return Writable::OpenToOthers(existing.to_owned());
    }
    let probe: PathBuf = existing.join(format!(".observatory-write-check-{}", std::process::id()));
    match OpenOptions::new().write(true).create_new(true).mode(0o600).open(&probe) {
        Ok(file) => {
            drop(file);
            // The probe is ours, and the check has its answer either way.
            drop(fs::remove_file(&probe));
            Writable::Yes
        }
        Err(error) => match error.kind() {
            io::ErrorKind::ReadOnlyFilesystem => Writable::ReadOnly,
            io::ErrorKind::NotADirectory => Writable::NotAFolder,
            _ => Writable::Forbidden,
        },
    }
}

/// Whether users other than the folder's owner may add, remove or rename files in `folder`.
///
/// A folder that its group or everyone may write is open to them, unless its sticky bit is set
/// (as on `/tmp`), which keeps each file to its owner. The tool only writes into a folder of its
/// own below such a folder, and checks that folder in its turn when it exists.
fn open_to_others(folder: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    const STICKY: u32 = 0o1000;
    const GROUP_OR_OTHERS_WRITE: u32 = 0o022;
    fs::metadata(folder).is_ok_and(|metadata| {
        let mode = metadata.permissions().mode();
        mode & GROUP_OR_OTHERS_WRITE != 0 && mode & STICKY == 0
    })
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::net::{SocketAddr, TcpListener};
    use std::os::unix::fs::PermissionsExt;
    use std::time::Duration;

    use std::path::PathBuf;

    use super::{
        PortState, RunError, Step, Writable, account_in, folder_rule, open_to_others, port_state, run_limited, sudo_in,
        writable,
    };
    use crate::fake::TempFolder;

    fn step(path: &str, owner: u32, mode: u32) -> Step {
        Step { path: PathBuf::from(path), owner, mode }
    }

    #[test]
    fn root_needs_every_folder_on_the_way_owned_by_root_and_closed_to_others() {
        let usual = [step("/", 0, 0o40755), step("/etc", 0, 0o40755)];
        assert_eq!(folder_rule(&usual, false), None);
        let mut existing = usual.to_vec();
        existing.push(step("/etc/observatory", 0, 0o40755));
        assert_eq!(folder_rule(&existing, true), None);
        // A home folder of another user, above or as the install's folder.
        let home = [step("/", 0, 0o40755), step("/home", 0, 0o40755), step("/home/alice", 1000, 0o40750)];
        assert_eq!(folder_rule(&home, false), Some(Writable::OwnedByAnother(PathBuf::from("/home/alice"))));
        let mut owned = usual.to_vec();
        owned.push(step("/etc/observatory", 1000, 0o40700));
        assert_eq!(folder_rule(&owned, true), Some(Writable::OwnedByAnother(PathBuf::from("/etc/observatory"))));
        // A folder its group may write.
        let open = [step("/", 0, 0o40755), step("/srv", 0, 0o40775)];
        assert_eq!(folder_rule(&open, false), Some(Writable::OpenToOthers(PathBuf::from("/srv"))));
        // /tmp, with its sticky bit, may lie above; it may not be the install's folder itself.
        let tmp = [step("/", 0, 0o40755), step("/tmp", 0, 0o41777)];
        assert_eq!(folder_rule(&tmp, false), None);
        assert_eq!(folder_rule(&tmp, true), Some(Writable::OpenToOthers(PathBuf::from("/tmp"))));
    }

    #[test]
    fn sudo_is_found_only_as_a_file_that_may_be_run_in_a_folder_of_the_path() {
        let temporary = TempFolder::new("sudo");
        let (empty, held, closed) =
            (temporary.path().join("empty"), temporary.path().join("bin"), temporary.path().join("closed"));
        for folder in [&empty, &held, &closed] {
            fs::create_dir(folder).unwrap();
        }
        fs::write(held.join("sudo"), "#!/bin/sh\n").unwrap();
        fs::set_permissions(held.join("sudo"), fs::Permissions::from_mode(0o755)).unwrap();
        // A file of that name which may not be run is no program.
        fs::write(closed.join("sudo"), "").unwrap();
        fs::set_permissions(closed.join("sudo"), fs::Permissions::from_mode(0o644)).unwrap();
        // A folder of that name is none either.
        fs::create_dir(empty.join("other")).unwrap();
        fs::create_dir(empty.join("other").join("sudo")).unwrap();
        let path = |folders: &[&std::path::Path]| std::env::join_paths(folders).unwrap();
        assert!(sudo_in(&path(&[&empty, &held])));
        assert!(!sudo_in(&path(&[&empty, &closed, &empty.join("other")])));
        assert!(!sudo_in(&path(&[&temporary.path().join("missing")])));
        // An empty PATH, an empty part of it, and a part that is no whole path name no folder.
        assert!(!sudo_in("".as_ref()));
        assert!(!sudo_in(":bin:.".as_ref()));
    }

    #[test]
    fn the_account_with_a_user_id_is_found_in_the_list_of_accounts() {
        let accounts = "root:x:0:0:root:/root:/bin/bash\n# a comment:x:65532\nnonroot:x:65532:65532::/home/nonroot:/sbin/nologin\n";
        assert_eq!(account_in(accounts, 65532), Some("nonroot".to_owned()));
        assert_eq!(account_in(accounts, 0), Some("root".to_owned()));
        assert_eq!(account_in(accounts, 1000), None);
        assert_eq!(account_in("broken line\n", 0), None);
    }

    #[test]
    fn an_address_that_the_machine_does_not_have_is_no_such_address() {
        // 192.0.2.0/24 is for documentation, and no machine has it.
        assert_eq!(port_state("192.0.2.1:8080".parse().unwrap()), PortState::NoSuchAddress);
    }

    #[test]
    fn a_port_that_a_program_listens_on_is_taken_and_a_closed_one_is_free() {
        // Another program on this machine may take a port in the moment after this test
        // lets go of it, and the tests of the server ask the system for ports all the time.
        // So the test tries a few ports, and one of them must read as free once it is closed.
        let mut one_was_free = false;
        for _ in 0..8 {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let address = listener.local_addr().unwrap();
            assert_eq!(port_state(address), PortState::Taken);
            drop(listener);
            if port_state(address) == PortState::Free {
                one_was_free = true;
                break;
            }
        }
        assert!(one_was_free, "no port of eight read as free after its listener closed");
    }

    #[test]
    fn a_folder_that_exists_or_would_be_made_below_one_can_be_written() {
        let temporary = TempFolder::new("writable");
        assert_eq!(writable(temporary.path(), false), Writable::Yes);
        assert_eq!(writable(&temporary.path().join("not/yet/made"), false), Writable::Yes);
        // The probe leaves nothing behind.
        assert_eq!(fs::read_dir(temporary.path()).unwrap().count(), 0);
    }

    #[test]
    fn a_file_in_the_place_of_the_folder_is_not_a_folder() {
        let temporary = TempFolder::new("not-a-folder");
        let file = temporary.path().join("file");
        fs::write(&file, "").unwrap();
        assert_eq!(writable(&file, false), Writable::NotAFolder);
        assert_eq!(writable(&file.join("below"), false), Writable::NotAFolder);
    }

    #[test]
    fn a_folder_that_others_may_write_is_open_to_them_unless_it_is_sticky() {
        let temporary = TempFolder::new("open");
        let folder = temporary.path().join("shared");
        fs::create_dir(&folder).unwrap();
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o777)).unwrap();
        assert!(open_to_others(&folder));
        assert_eq!(writable(&folder, false), Writable::OpenToOthers(folder.clone()));
        // Root judges the folders by the rule, and this one belongs to the user of the test.
        if !super::System::user(&super::Host).is_root() {
            assert!(matches!(writable(&folder, true), Writable::OwnedByAnother(_)));
        }
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o1777)).unwrap();
        assert!(!open_to_others(&folder));
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(!open_to_others(&folder));
    }

    #[test]
    fn a_program_that_does_not_exist_is_not_found_and_one_that_hangs_is_stopped() {
        assert!(matches!(
            run_limited("observatory-no-such-program", &[], Duration::from_secs(5)),
            Err(RunError::NotFound)
        ));
        assert!(matches!(run_limited("sleep", &["10"], Duration::from_millis(100)), Err(RunError::TimedOut(_))));
        let ran = run_limited("sh", &["-c", "printf out; printf err >&2; exit 3"], Duration::from_secs(5)).unwrap();
        assert!(!ran.succeeded);
        assert_eq!((ran.stdout.as_str(), ran.stderr.as_str()), ("out", "err"));
    }

    #[test]
    fn the_unspecified_address_is_asked_on_the_machines_own_address() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        // Opening 0.0.0.0 may succeed beside a socket on 127.0.0.1 (macOS); the connection finds it.
        assert_eq!(port_state(SocketAddr::from(([0, 0, 0, 0], port))), PortState::Taken);
    }
}
