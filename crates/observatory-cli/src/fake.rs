//! The fake machine and the fake person that the tests use, and temporary folders.
//!
//! [`FakeSystem::new`] is a server where every check passes: root, no account with the server's
//! user id, Docker Engine 29.7.2 on Linux with Compose 5.5.1, no container and no volume, free
//! ports on every address and on `::1`, a hostname at 93.184.216.34, a folder that can be
//! written, and the time 2026-11-29 12:00 UTC. Each test changes what it needs with the methods
//! that start the line.
//!
//! Docker's answers are chosen by the call: `info`, `compose`, `ps` (the running containers),
//! `ps --all` (the containers of a project) and `volume` (the volumes of a project).

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::{self, File};
use std::io;
use std::net::{IpAddr, SocketAddr};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};

use crate::system::{PortState, Ran, RunError, System, UserIds, Writable};
use crate::terminal::Terminal;

/// 2026-11-29 12:00:00 UTC, the time of the fake machine, as hours since 1970.
pub(crate) const NOW: Duration = Duration::from_hours(498_876);

/// A copy of a fake answer of Docker. `RunError` holds an `io::Error`, which cannot be copied.
fn copy(answer: &Result<Ran, RunError>) -> Result<Ran, RunError> {
    match answer {
        Ok(ran) => Ok(ran.clone()),
        Err(RunError::NotFound) => Err(RunError::NotFound),
        Err(RunError::TimedOut(limit)) => Err(RunError::TimedOut(*limit)),
        Err(RunError::Io(error)) => Err(RunError::Io(io::Error::new(error.kind(), error.to_string()))),
    }
}

/// What `docker info` gives on the fake server: Docker Engine 29.7.2 on Linux, run as root.
pub(crate) const ENGINE: &str =
    "29.7.2\n/var/lib/docker\nUbuntu 24.04.3 LTS\nname=apparmor\nname=seccomp,profile=builtin\nname=cgroupns\n";

/// The key of a fake answer of Docker for a call: its first argument, and `ps --all` apart.
fn key(arguments: &[&str]) -> String {
    let first = arguments.first().copied().unwrap_or_default();
    if first == "ps" && arguments.contains(&"--all") { "ps --all".to_owned() } else { first.to_owned() }
}

/// A machine whose answers a test chooses.
pub(crate) struct FakeSystem {
    user: UserIds,
    account: Option<(u32, String)>,
    docker: HashMap<String, Result<Ran, RunError>>,
    docker_asked: RefCell<Vec<String>>,
    taken: HashSet<SocketAddr>,
    missing: HashSet<SocketAddr>,
    ports_asked: RefCell<Vec<SocketAddr>>,
    dns: Option<Vec<IpAddr>>,
    writable: Writable,
    now: SystemTime,
    counting: bool,
    random: Cell<u64>,
    given: RefCell<Vec<(u64, UserIds)>>,
}

impl FakeSystem {
    /// A server where every check passes.
    pub(crate) fn new() -> Self {
        let mut docker = HashMap::new();
        docker.insert("info".to_owned(), Ok(Ran::success(ENGINE)));
        docker.insert("compose".to_owned(), Ok(Ran::success("5.5.1\n")));
        docker.insert("ps".to_owned(), Ok(Ran::success("")));
        docker.insert("ps --all".to_owned(), Ok(Ran::success("")));
        docker.insert("volume".to_owned(), Ok(Ran::success("")));
        Self {
            user: UserIds::new(0, 0),
            account: None,
            docker,
            docker_asked: RefCell::new(Vec::new()),
            taken: HashSet::new(),
            missing: HashSet::new(),
            ports_asked: RefCell::new(Vec::new()),
            dns: Some(vec!["93.184.216.34".parse().expect("an address")]),
            writable: Writable::Yes,
            now: SystemTime::UNIX_EPOCH.checked_add(NOW).expect("a time"),
            counting: false,
            random: Cell::new(0x9e37_79b9_7f4a_7c15),
            given: RefCell::new(Vec::new()),
        }
    }

    /// The tool runs as this user.
    pub(crate) fn running_as(mut self, user: UserIds) -> Self {
        self.user = user;
        self
    }

    /// The machine has an account with this user id and name.
    pub(crate) fn with_account(mut self, uid: u32, name: &str) -> Self {
        self.account = Some((uid, name.to_owned()));
        self
    }

    /// Docker answers the call with the key `key` (`info`, `compose`, `ps`, `ps --all`, `volume`) so.
    pub(crate) fn docker_answers(mut self, key: &str, answer: Result<Ran, RunError>) -> Self {
        self.docker.insert(key.to_owned(), answer);
        self
    }

    /// The keys of the calls of Docker, in order.
    pub(crate) fn docker_asked(&self) -> Vec<String> {
        self.docker_asked.borrow().clone()
    }

    /// Something listens on this address.
    pub(crate) fn port_taken(mut self, address: &str) -> Self {
        self.taken.insert(address.parse().expect("an address and a port"));
        self
    }

    /// The machine has no such address, as `::1` where IPv6 is off.
    pub(crate) fn address_missing(mut self, address: &str) -> Self {
        self.missing.insert(address.parse().expect("an address and a port"));
        self
    }

    /// DNS gives no address for any name.
    pub(crate) fn without_dns(mut self) -> Self {
        self.dns = None;
        self
    }

    /// DNS gives these addresses for any name.
    pub(crate) fn resolves_to(mut self, addresses: &[&str]) -> Self {
        self.dns = Some(addresses.iter().map(|address| address.parse().expect("an address")).collect());
        self
    }

    /// The folder answers so when asked whether it can be written.
    pub(crate) fn folder_is(mut self, writable: Writable) -> Self {
        self.writable = writable;
        self
    }

    /// The time of the machine.
    pub(crate) fn at(mut self, now: SystemTime) -> Self {
        self.now = now;
        self
    }

    /// The random source gives the bytes 0, 1, 2, ... in turn, from 0 again after 255.
    pub(crate) fn random_counting(mut self) -> Self {
        self.counting = true;
        self.random.set(0);
        self
    }

    /// The addresses that were asked about, in order.
    pub(crate) fn ports_asked(&self) -> Vec<SocketAddr> {
        self.ports_asked.borrow().clone()
    }

    /// The files that were given to another owner: the number of each file (its inode) and the owner.
    pub(crate) fn given(&self) -> Vec<(u64, UserIds)> {
        self.given.borrow().clone()
    }
}

impl System for FakeSystem {
    fn user(&self) -> UserIds {
        self.user
    }

    fn docker(&self, arguments: &[&str]) -> Result<Ran, RunError> {
        let key = key(arguments);
        self.docker_asked.borrow_mut().push(key.clone());
        self.docker.get(&key).map_or_else(|| Err(RunError::Io(io::Error::other("no fake answer"))), copy)
    }

    fn port(&self, address: SocketAddr) -> PortState {
        self.ports_asked.borrow_mut().push(address);
        if self.missing.contains(&address) {
            PortState::NoSuchAddress
        } else if self.taken.contains(&address) {
            PortState::Taken
        } else {
            PortState::Free
        }
    }

    fn resolve(&self, _hostname: &str) -> io::Result<Vec<IpAddr>> {
        self.dns.clone().ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no such name"))
    }

    fn writable(&self, _folder: &Path) -> Writable {
        self.writable.clone()
    }

    fn account(&self, uid: u32) -> Option<String> {
        self.account.as_ref().filter(|(id, _)| *id == uid).map(|(_, name)| name.clone())
    }

    fn give(&self, file: &File, owner: UserIds) -> io::Result<()> {
        self.given.borrow_mut().push((file.metadata()?.ino(), owner));
        Ok(())
    }

    fn now(&self) -> SystemTime {
        self.now
    }

    fn random(&self, bytes: &mut [u8]) -> io::Result<()> {
        for byte in bytes {
            let state = self.random.get();
            if self.counting {
                *byte = u8::try_from(state & 0xff).unwrap_or_default();
                self.random.set(state.wrapping_add(1));
            } else {
                // xorshift64: enough to make two passwords differ, which is all a test asks.
                let next = state ^ (state << 13);
                let next = next ^ (next >> 7);
                let next = next ^ (next << 17);
                self.random.set(next);
                *byte = next.to_le_bytes()[0];
            }
        }
        Ok(())
    }
}

/// A person who answers from a list, and whose screen the test can read.
pub(crate) struct FakeTerminal {
    can_ask: bool,
    answers: VecDeque<String>,
    lines: Vec<String>,
    warnings: Vec<String>,
    questions: Vec<String>,
}

impl FakeTerminal {
    /// A terminal that cannot be asked: the input of a script.
    pub(crate) fn silent() -> Self {
        Self {
            can_ask: false,
            answers: VecDeque::new(),
            lines: Vec::new(),
            warnings: Vec::new(),
            questions: Vec::new(),
        }
    }

    /// A person who types these answers, in order, and then ends the input.
    pub(crate) fn answering(answers: &[&str]) -> Self {
        Self { can_ask: true, answers: answers.iter().map(|answer| (*answer).to_owned()).collect(), ..Self::silent() }
    }

    /// The lines of progress, in order.
    pub(crate) fn lines(&self) -> &[String] {
        &self.lines
    }

    /// The warnings, in order.
    pub(crate) fn warnings(&self) -> &[String] {
        &self.warnings
    }

    /// The questions that were asked, in order.
    pub(crate) fn questions(&self) -> &[String] {
        &self.questions
    }
}

impl Terminal for FakeTerminal {
    fn can_ask(&self) -> bool {
        self.can_ask
    }

    fn say(&mut self, line: &str) {
        self.lines.push(line.to_owned());
    }

    fn warn(&mut self, sentence: &str) {
        self.warnings.push(sentence.to_owned());
    }

    fn ask(&mut self, question: &str) -> io::Result<Option<String>> {
        self.questions.push(question.to_owned());
        Ok(self.answers.pop_front().map(|answer| answer.trim().to_owned()))
    }
}

/// A new, empty folder for one test, removed with everything in it when the value is dropped.
pub(crate) struct TempFolder(PathBuf);

impl TempFolder {
    /// A folder whose name starts with `name`.
    pub(crate) fn new(name: &str) -> Self {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let count = COUNT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("observatory-cli-{name}-{}-{count}", std::process::id()));
        // A folder left by an earlier run with the same number would mix two tests.
        drop(fs::remove_dir_all(&path));
        fs::create_dir_all(&path).expect("a temporary folder");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).expect("its mode");
        Self(path)
    }

    /// The folder.
    pub(crate) fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        // A folder that cannot be removed is left for the system to clear; the test has its answer.
        drop(fs::remove_dir_all(&self.0));
    }
}
