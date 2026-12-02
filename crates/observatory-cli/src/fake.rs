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
//!
//! The calls of the start, and of `status`, `setup-code` and `reset-admin`, are answered by rules: a call that
//! holds every word of a rule, as whole arguments, gets the rule's answer, the newest rule first.
//! [`FakeSystem::new`] has a rule for each, so that the start succeeds: the server's image is
//! there, every step of Compose succeeds, the install is not claimed, and the setup code is
//! [`CODE`]. A test adds a rule to change one answer ([`FakeSystem::docker_answers_when`]).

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
use crate::templates::{DATABASE, FRONT};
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

/// The setup code that the fake server's `admin setup-code` prints.
pub(crate) const CODE: &str = "7KQ4-M9TX";

/// The reset code that the fake server's `admin reset-admin` prints.
pub(crate) const RESET_CODE: &str = "R3SE-TC0D";

/// What the fake `docker compose ps` gives: the three services, running, the server and the
/// database healthy.
pub(crate) const ALL_RUNNING: &str = "database\trunning\thealthy\nfront\trunning\t\nserver\trunning\thealthy\n";

/// The rules of a start that succeeds, oldest first.
fn start_rules() -> Vec<(Vec<String>, Result<Ran, RunError>)> {
    let rule =
        |words: &[&str], answer: Result<Ran, RunError>| (words.iter().map(|word| (*word).to_owned()).collect(), answer);
    vec![
        rule(&["image", "inspect", FRONT.local], Ok(Ran::success(&format!("{}\n", FRONT.ids[0])))),
        rule(&["image", "inspect", DATABASE.local], Ok(Ran::success(&format!("{}\n", DATABASE.ids[0])))),
        rule(&["image", "inspect"], Ok(Ran::success("sha256:3f2a\n"))),
        rule(&["load"], Ok(Ran::success("Loaded image: observatory-server:0.1.0\n"))),
        rule(&["compose", "up"], Ok(Ran::success(""))),
        rule(&["compose", "run", "prepare"], Ok(Ran::success(""))),
        rule(&["compose", "run", "migrate"], Ok(Ran::success(""))),
        rule(&["compose", "exec", "status"], Ok(Ran::success("not claimed\n"))),
        rule(&["compose", "exec", "setup-code"], Ok(Ran::success(&format!("{CODE}\n")))),
        rule(&["compose", "run", "reset-admin"], Ok(Ran::success(&format!("{RESET_CODE}\n")))),
        rule(&["compose", "ps"], Ok(Ran::success(ALL_RUNNING))),
    ]
}

/// The key of a fake answer of Docker for a call: its first argument, and `ps --all` apart.
fn key(arguments: &[&str]) -> String {
    let first = arguments.first().copied().unwrap_or_default();
    if first == "ps" && arguments.contains(&"--all") { "ps --all".to_owned() } else { first.to_owned() }
}

/// A rule of the fake Docker: the words a call must hold, and its answers in turn.
type Rule = (Vec<String>, RefCell<VecDeque<Result<Ran, RunError>>>);

/// A machine whose answers a test chooses.
pub(crate) struct FakeSystem {
    user: UserIds,
    account: Option<(u32, String)>,
    docker: HashMap<String, Result<Ran, RunError>>,
    rules: Vec<Rule>,
    docker_asked: RefCell<Vec<String>>,
    docker_calls: RefCell<Vec<(Vec<String>, Duration)>>,
    taken: HashSet<SocketAddr>,
    missing: HashSet<SocketAddr>,
    ports_asked: RefCell<Vec<SocketAddr>>,
    dns: Option<Vec<IpAddr>>,
    writable: Writable,
    now: SystemTime,
    counting: bool,
    random: Cell<u64>,
    given: RefCell<Vec<(u64, UserIds)>>,
    roots: HashSet<PathBuf>,
    sudo: bool,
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
            rules: start_rules()
                .into_iter()
                .map(|(words, answer)| (words, RefCell::new(VecDeque::from([answer]))))
                .collect(),
            docker_asked: RefCell::new(Vec::new()),
            docker_calls: RefCell::new(Vec::new()),
            taken: HashSet::new(),
            missing: HashSet::new(),
            ports_asked: RefCell::new(Vec::new()),
            dns: Some(vec!["93.184.216.34".parse().expect("an address")]),
            writable: Writable::Yes,
            now: SystemTime::UNIX_EPOCH.checked_add(NOW).expect("a time"),
            counting: false,
            random: Cell::new(0x9e37_79b9_7f4a_7c15),
            given: RefCell::new(Vec::new()),
            roots: HashSet::new(),
            sudo: true,
        }
    }

    /// Root owns this folder, whoever runs the tool.
    pub(crate) fn root_owns_folder(mut self, folder: &str) -> Self {
        self.roots.insert(PathBuf::from(folder));
        self
    }

    /// The machine has no program `sudo`, as a minimal server. A machine of [`FakeSystem::new`] has one.
    pub(crate) fn without_sudo(mut self) -> Self {
        self.sudo = false;
        self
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

    /// A call of Docker that holds every one of `words`, as whole arguments, gets `answer`. The
    /// rule comes before every earlier one.
    pub(crate) fn docker_answers_when(self, words: &[&str], answer: Result<Ran, RunError>) -> Self {
        self.docker_answers_in_turn(words, vec![answer])
    }

    /// As [`FakeSystem::docker_answers_when`], with one answer for each call in turn; the last
    /// answer stays for every later call.
    pub(crate) fn docker_answers_in_turn(mut self, words: &[&str], answers: Vec<Result<Ran, RunError>>) -> Self {
        self.rules.insert(0, (words.iter().map(|word| (*word).to_owned()).collect(), RefCell::new(answers.into())));
        self
    }

    /// The keys of the calls of Docker, in order.
    pub(crate) fn docker_asked(&self) -> Vec<String> {
        self.docker_asked.borrow().clone()
    }

    /// The calls of Docker, in order: their arguments joined by spaces, and their time limits.
    pub(crate) fn docker_calls(&self) -> Vec<(String, Duration)> {
        self.docker_calls.borrow().iter().map(|(arguments, limit)| (arguments.join(" "), *limit)).collect()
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

    fn docker_within(&self, arguments: &[&str], limit: Duration) -> Result<Ran, RunError> {
        let key = key(arguments);
        self.docker_asked.borrow_mut().push(key.clone());
        self.docker_calls.borrow_mut().push((arguments.iter().map(|argument| (*argument).to_owned()).collect(), limit));
        let rule = self.rules.iter().find(|(words, _)| words.iter().all(|word| arguments.contains(&word.as_str())));
        match rule {
            Some((_, answers)) => {
                let mut answers = answers.borrow_mut();
                if answers.len() > 1 {
                    answers.pop_front().unwrap_or_else(|| Err(RunError::Io(io::Error::other("no fake answer"))))
                } else {
                    answers.front().map_or_else(|| Err(RunError::Io(io::Error::other("no fake answer"))), copy)
                }
            }
            None => self.docker.get(&key).map_or_else(|| Err(RunError::Io(io::Error::other("no fake answer"))), copy),
        }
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

    /// The folders of a test belong to the test's pretended user, whoever runs the tests, but for
    /// those that [`FakeSystem::root_owns_folder`] gave to root.
    /// So a test gives the same sentences when root runs it, as in the Linux gate's container.
    fn root_owns(&self, folder: &Path) -> bool {
        self.user.is_root() || self.roots.contains(folder)
    }

    fn has_sudo(&self) -> bool {
        self.sudo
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
