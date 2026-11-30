//! The built program: its command line, its exit statuses, its two output streams, and the
//! real stop signals.
//!
//! Cargo builds the program before this file and gives its path in
//! `CARGO_BIN_EXE_observatory-server`. Every server here listens on a port that the system
//! chooses, so no test needs a certain port to be free, and no test uses the network beyond
//! this machine. One test cannot learn the system's choice and finds a free port itself:
//! see `one_request_at_the_level`.
//!
//! No HTTP client crate is needed. A test writes the request to a `TcpStream`.

mod paths;

use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::paths::{TestFile, quoted, test_path};

/// The path of the built program.
const PROGRAM: &str = env!("CARGO_BIN_EXE_observatory-server");

/// No step of a test takes this long unless the program is broken. It only ends a test that
/// would otherwise wait for ever.
const LIMIT: Duration = Duration::from_secs(30);

/// The program, running.
///
/// One thread reads each output stream, so the program never blocks on a full pipe, and the
/// test can wait for a line with a time limit. Dropping the value kills the program, so a
/// failed test leaves no server behind.
struct Program {
    child: Child,
    stdout: Receiver<String>,
    stdout_reader: Option<JoinHandle<()>>,
    stderr: Option<JoinHandle<String>>,
}

/// What the program left behind when it ended.
struct Ended {
    status: ExitStatus,
    /// The lines of standard output that had not been taken with `next_line`.
    stdout: Vec<String>,
    stderr: String,
}

impl Program {
    /// Starts the program and reads everything it writes.
    fn start<A: AsRef<OsStr>>(arguments: &[A]) -> Self {
        Self::start_and_read(arguments, usize::MAX)
    }

    /// Starts the program and reads at most `lines` lines of its standard output. After
    /// that the reading end of the pipe is closed, as when the reader of the logs has gone
    /// away, and the program can write no further line.
    fn start_and_read<A: AsRef<OsStr>>(arguments: &[A], lines: usize) -> Self {
        Self::spawn(Command::new(PROGRAM).args(arguments), lines)
    }

    /// Starts the program with these environment variables beside the ones of the test, and
    /// reads everything it writes.
    fn start_in_environment<A: AsRef<OsStr>>(arguments: &[A], variables: &[(&str, &str)]) -> Self {
        Self::spawn(Command::new(PROGRAM).args(arguments).envs(variables.iter().copied()), usize::MAX)
    }

    /// Starts `command` and reads at most `lines` lines of its standard output.
    fn spawn(command: &mut Command, lines: usize) -> Self {
        let mut child = command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the program starts");
        let stdout = child.stdout.take().expect("standard output is a pipe");
        let mut stderr = child.stderr.take().expect("standard error is a pipe");
        let (sender, stdout_lines) = mpsc::channel();
        let stdout_reader = thread::spawn(move || {
            for line in BufReader::new(stdout).lines().take(lines) {
                let line = line.expect("standard output is text");
                if sender.send(line).is_err() {
                    break;
                }
            }
            // The pipe closes here, when the reader is dropped.
        });
        let stderr = thread::spawn(move || {
            let mut text = String::new();
            stderr.read_to_string(&mut text).expect("standard error is text");
            text
        });
        Self { child, stdout: stdout_lines, stdout_reader: Some(stdout_reader), stderr: Some(stderr) }
    }

    /// Starts `serve --local --port 0` and returns the program and the address it listens on.
    fn serve_local() -> (Self, String) {
        let program = Self::start(&["serve", "--local", "--port", "0"]);
        let address = program.listening();
        (program, address)
    }

    /// The next line of standard output, which must be a JSON object: the program writes
    /// nothing else there while it serves.
    fn next_line(&self) -> Value {
        let line = self.stdout.recv_timeout(LIMIT).expect("the program writes a line in time");
        let value: Value = serde_json::from_str(&line).expect("every line on standard output is JSON");
        assert!(value.is_object(), "{line}");
        value
    }

    /// Takes the `listening` line and returns the address in it.
    fn listening(&self) -> String {
        let line = self.next_line();
        assert_eq!(text(&line, "/message"), "listening", "{line}");
        assert_eq!(text(&line, "/version"), env!("CARGO_PKG_VERSION"));
        let address = text(&line, "/address").to_owned();
        assert!(!address.ends_with(":0"), "the line has the port that the system chose: {address}");
        address
    }

    /// Waits until the thread that reads standard output has finished. After
    /// `start_and_read` took its lines, the pipe is closed for certain from then on.
    fn reader_has_gone(&mut self) {
        let reader = self.stdout_reader.take().expect("the reader is waited for once");
        reader.join().expect("standard output was read");
    }

    /// Sends a signal to the program. `name` is `TERM` or `INT`.
    fn signal(&self, name: &str) {
        send_signal(self.child.id(), name);
    }

    /// Waits until the program takes connections at `address`. Returns `false` when the
    /// program ended before it did.
    fn takes_connections(&mut self, address: &str) -> bool {
        let started = Instant::now();
        loop {
            if self.child.try_wait().expect("the program can be asked for its status").is_some() {
                return false;
            }
            if TcpStream::connect(address).is_ok() {
                return true;
            }
            assert!(started.elapsed() < LIMIT, "the program neither ended nor took a connection in time");
            thread::sleep(Duration::from_millis(5));
        }
    }

    /// Waits until the program has ended, and returns its status and what it wrote.
    fn ended(mut self) -> Ended {
        // The output ends when the program closes standard output, which it does when it ends.
        let started = Instant::now();
        let mut stdout = Vec::new();
        let output_ended = loop {
            match self.stdout.recv_timeout(LIMIT.saturating_sub(started.elapsed())) {
                Ok(line) => stdout.push(line),
                Err(mpsc::RecvTimeoutError::Disconnected) => break true,
                Err(mpsc::RecvTimeoutError::Timeout) => break false,
            }
        };
        assert!(output_ended, "the program did not end in time. It wrote: {stdout:#?}");
        // The end of the output is the end of the program, unless the pipe was closed early.
        // So the wait for the status has the same time limit.
        let status = loop {
            if let Some(status) = self.child.try_wait().expect("the program can be asked for its status") {
                break status;
            }
            assert!(started.elapsed() < LIMIT, "the program did not end in time. It wrote: {stdout:#?}");
            thread::sleep(Duration::from_millis(5));
        };
        let stderr = self.stderr.take().expect("the program ends once").join().expect("standard error was read");
        Ended { status, stdout, stderr }
    }
}

impl Drop for Program {
    fn drop(&mut self) {
        // Both fail when the program has ended already, and then there is nothing to do.
        drop(self.child.kill());
        drop(self.child.wait());
    }
}

impl Ended {
    /// Each line of standard output as JSON.
    fn lines(&self) -> Vec<Value> {
        self.stdout
            .iter()
            .map(|line| serde_json::from_str(line).expect("every line on standard output is JSON"))
            .collect()
    }

    /// The messages of the log lines, in order.
    fn messages(&self) -> Vec<String> {
        self.lines().iter().map(|line| text(line, "/message").to_owned()).collect()
    }
}

/// Runs the program with arguments that make it end by itself.
fn run<A: AsRef<OsStr>>(arguments: &[A]) -> Ended {
    Program::start(arguments).ended()
}

/// Sends a signal to the process with this id. `name` is `TERM` or `INT`.
///
/// The shell sends it, with its built-in `kill`. A small container image has a shell
/// and may have no `kill` program.
fn send_signal(process: u32, name: &str) {
    let sent = Command::new("sh").arg("-c").arg(format!("kill -{name} {process}")).status();
    assert!(sent.expect("the shell runs").success(), "the signal {name} is sent");
}

/// A started program that nothing watches: no thread reads what it writes. Dropping the
/// value kills the program, so a failed test leaves no server behind.
struct Unwatched(Child);

impl Unwatched {
    /// Waits for the program to end, for at most `patience`. Returns its status, or
    /// nothing when it still runs.
    fn ended_within(&mut self, patience: Duration) -> Option<ExitStatus> {
        let started = Instant::now();
        loop {
            if let Some(status) = self.0.try_wait().expect("the program can be asked for its status") {
                return Some(status);
            }
            if started.elapsed() >= patience {
                return None;
            }
            thread::sleep(Duration::from_millis(5));
        }
    }
}

impl Drop for Unwatched {
    fn drop(&mut self) {
        // Both fail when the program has ended already, and then there is nothing to do.
        drop(self.0.kill());
        drop(self.0.wait());
    }
}

/// Removes the file at this path when the value is dropped. `TestFile` writes its file;
/// this is for a file that something else made, such as a named pipe.
struct Removed(PathBuf);

impl Drop for Removed {
    fn drop(&mut self) {
        // A file that is gone already needs no removal.
        drop(fs::remove_file(&self.0));
    }
}

/// A settings file of `content`, which starts with `[server]`, with the keys that every file
/// needs beside it, and the password file that its `[database]` names.
///
/// Nothing listens at the database's address. These tests need no database: the server connects
/// only when a request needs it, and none of them sends one. `tests/database/program.rs` runs the
/// program with a database.
struct SettingsFile {
    file: TestFile,
    _password: TestFile,
}

impl SettingsFile {
    fn new(name: &str, content: impl AsRef<str>) -> Self {
        let password = TestFile::new(&format!("{name}.password"), format!("{}\n", "a".repeat(32)));
        let content = content.as_ref().replacen("[server]\n", "[server]\npublic_address = \"http://localhost\"\n", 1);
        let database = format!(
            "\n[database]\nhost = \"127.0.0.1\"\nport = 9\npassword_file = {:?}\n",
            password.path().to_str().expect("the test folder's path is text")
        );
        Self { file: TestFile::new(name, format!("{content}{database}")), _password: password }
    }

    fn path(&self) -> &Path {
        self.file.path()
    }
}

/// How long a test waits for something that a working program does in a few milliseconds,
/// where the fault under test is that it never happens. Shorter than [`LIMIT`], so that
/// the test of a known fault does not hold the run up for long.
const PATIENCE: Duration = Duration::from_secs(10);

/// The text at a JSON pointer such as `/span/request_id`, or the empty text.
fn text<'value>(value: &'value Value, pointer: &str) -> &'value str {
    value.pointer(pointer).and_then(Value::as_str).unwrap_or_default()
}

/// Sends `GET <path>` to the server and returns the whole answer.
fn get(address: &str, path: &str) -> String {
    let mut stream = TcpStream::connect(address).expect("the server accepts the connection");
    stream.set_read_timeout(Some(LIMIT)).expect("the read gets a time limit");
    write!(stream, "GET {path} HTTP/1.1\r\nhost: {address}\r\nconnection: close\r\n\r\n").expect("the request is sent");
    let mut answer = String::new();
    stream.read_to_string(&mut answer).expect("the server answers and closes the connection");
    answer
}

/// The value of a header in a raw answer.
fn header<'answer>(answer: &'answer str, name: &str) -> &'answer str {
    let start = format!("{name}: ");
    let head = answer.split_once("\r\n\r\n").map_or(answer, |(head, _body)| head);
    head.lines().find_map(|line| line.strip_prefix(start.as_str())).expect("the answer has the header")
}

/// Sends `GET <path>` to the server and returns the whole answer, or nothing when the
/// server did not take the connection or did not answer within `patience`.
fn get_within(address: &str, path: &str, patience: Duration) -> Option<String> {
    let mut stream = TcpStream::connect(address).ok()?;
    stream.set_read_timeout(Some(patience)).ok()?;
    write!(stream, "GET {path} HTTP/1.1\r\nhost: {address}\r\nconnection: close\r\n\r\n").ok()?;
    let mut answer = String::new();
    stream.read_to_string(&mut answer).ok()?;
    Some(answer)
}

/// Sends `GET /healthz` on a connection that stays open afterwards, and waits for the answer.
fn healthz_on(stream: &mut TcpStream) {
    stream.set_read_timeout(Some(LIMIT)).expect("the read gets a time limit");
    stream.write_all(b"GET /healthz HTTP/1.1\r\nhost: test\r\n\r\n").expect("the request is sent");
    let mut answer = Vec::new();
    let mut buffer = [0_u8; 512];
    while !answer.ends_with(b"{\"status\":\"ok\"}") {
        let read = match stream.read(&mut buffer) {
            // A signal that reaches this process cuts a read short. That is not an answer
            // and not a failure, so the read is tried again.
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            read => read.expect("the server answers in time"),
        };
        assert_ne!(read, 0, "the server closed the connection before it answered");
        answer.extend_from_slice(buffer.get(..read).unwrap_or_default());
    }
}

#[test]
fn version_prints_the_name_and_the_version() {
    for flag in ["--version", "-V"] {
        let ended = run(&[flag]);
        assert_eq!(ended.status.code(), Some(0));
        assert_eq!(ended.stdout, [format!("observatory-server {}", env!("CARGO_PKG_VERSION"))]);
        assert_eq!(ended.stderr, "");
    }
}

#[test]
fn help_is_an_answer_and_not_a_failure() {
    for arguments in [&["--help"][..], &["serve", "--help"], &["help", "serve"]] {
        let ended = run(arguments);
        assert_eq!(ended.status.code(), Some(0), "{arguments:?}");
        assert!(ended.stdout.iter().any(|line| line.starts_with("Usage: observatory-server")), "{:?}", ended.stdout);
        assert_eq!(ended.stderr, "");
    }
}

#[test]
fn a_wrong_command_line_is_status_2_and_says_what_is_wrong_on_standard_error() {
    let cases: [(&[&str], &str); 10] = [
        (&["serve"], "error: the following required arguments were not provided:\n  <--config <PATH>|--local>\n"),
        (
            &["serve", "--local", "--config", "settings.toml"],
            "error: the argument '--local' cannot be used with '--config <PATH>'\n",
        ),
        (
            &["serve", "--config", "settings.toml", "--port", "9000"],
            "error: the argument '--config <PATH>' cannot be used with '--port <PORT>'\n",
        ),
        (
            &["serve", "--port", "9000"],
            "error: the following required arguments were not provided:\n  <--config <PATH>|--local>\n",
        ),
        (
            &["serve", "--local", "--port", "65536"],
            "error: invalid value '65536' for '--port <PORT>': 65536 is not in 0..=65535\n",
        ),
        (
            &["serve", "--local", "--port", "http"],
            "error: invalid value 'http' for '--port <PORT>': invalid digit found in string\n",
        ),
        (&["serve", "--local", "extra"], "error: unexpected argument 'extra' found\n"),
        (&["serve", "--config"], "error: a value is required for '--config <PATH>' but none was supplied\n"),
        (&["frobnicate"], "error: unrecognized subcommand 'frobnicate'\n"),
        (&["--local"], "error: unexpected argument '--local' found\n"),
    ];
    for (arguments, start) in cases {
        let ended = run(arguments);
        assert_eq!(ended.status.code(), Some(2), "{arguments:?}");
        assert_eq!(ended.stdout, Vec::<String>::new(), "{arguments:?}");
        assert!(ended.stderr.starts_with(start), "{arguments:?}: {}", ended.stderr);
        assert!(
            ended.stderr.contains("\nUsage: observatory-server") || ended.stderr.contains("try '--help'"),
            "{}",
            ended.stderr
        );
    }

    // Without a command the program prints its help, on standard error, as a failure.
    let ended = run::<&str>(&[]);
    assert_eq!(ended.status.code(), Some(2));
    assert_eq!(ended.stdout, Vec::<String>::new());
    assert!(ended.stderr.contains("Usage: observatory-server <COMMAND>"), "{}", ended.stderr);
}

/// The check of step A3 in the plan: `serve --local` answers `/healthz`. It has no database, so
/// `/readyz` says it is not ready, with one warning that says why, and the API is not ready.
#[test]
fn serve_local_answers_healthz_and_sigterm_stops_it_with_status_0() {
    let (program, address) = Program::serve_local();
    assert!(address.starts_with("127.0.0.1:"), "`--local` listens on this machine only: {address}");

    let healthz = get(&address, "/healthz");
    assert!(healthz.starts_with("HTTP/1.1 200 OK\r\n"), "{healthz}");
    assert!(healthz.ends_with("\r\n\r\n{\"status\":\"ok\"}"), "{healthz}");
    assert_eq!(header(&healthz, "content-type"), "application/json");
    assert_eq!(header(&healthz, "cache-control"), "no-store");

    let readyz = get(&address, "/readyz");
    assert!(readyz.starts_with("HTTP/1.1 503 Service Unavailable\r\n"), "{readyz}");
    let readyz_id = header(&readyz, "x-request-id");
    assert!(
        readyz.ends_with(&format!("{{\"error\":{{\"code\":\"not_ready\",\"request_id\":\"{readyz_id}\"}}}}")),
        "{readyz}"
    );

    let unknown = get(&address, "/nope?code=secret");
    assert!(unknown.starts_with("HTTP/1.1 404 Not Found\r\n"), "{unknown}");
    let unknown_id = header(&unknown, "x-request-id");
    assert!(
        unknown.ends_with(&format!("\r\n\r\n{{\"error\":{{\"code\":\"not_found\",\"request_id\":\"{unknown_id}\"}}}}")),
        "{unknown}"
    );

    program.signal("TERM");
    let ended = program.ended();
    assert_eq!(ended.status.code(), Some(0), "a clean stop");
    assert_eq!(ended.stderr, "", "nothing on standard error");
    assert_eq!(
        ended.messages(),
        [
            "request finished",
            "the server is not ready",
            "request finished",
            "request finished",
            "shutting down",
            "stopped"
        ]
    );

    // One line for each request, in order, each with the id that its answer carried.
    let lines = ended.lines();
    let finished: Vec<(&str, &str, Option<u64>)> = lines
        .iter()
        .filter(|line| text(line, "/message") == "request finished")
        .map(|line| {
            (text(line, "/span/path"), text(line, "/span/request_id"), line.pointer("/status").and_then(Value::as_u64))
        })
        .collect();
    assert_eq!(
        finished,
        [
            ("/healthz", header(&healthz, "x-request-id"), Some(200)),
            ("/readyz", readyz_id, Some(503)),
            ("/nope", unknown_id, Some(404)),
        ]
    );
    assert!(ended.stdout.iter().all(|line| !line.contains("secret")), "the query string is not logged");
    assert_eq!(text(lines.get(1).unwrap(), "/reason"), "the server runs without a database, as serve --local does");
    assert_eq!(text(lines.get(4).unwrap(), "/signal"), "SIGTERM");
}

#[test]
fn serve_with_a_settings_file_listens_where_the_file_says_and_ctrl_c_stops_it_with_status_0() {
    let settings = SettingsFile::new("binary-ctrl-c.toml", "[server]\nlisten = \"127.0.0.1:0\"\n");
    let program = Program::start(&[OsStr::new("serve"), OsStr::new("--config"), settings.path().as_os_str()]);
    let address = program.listening();

    let healthz = get(&address, "/healthz");
    assert!(healthz.starts_with("HTTP/1.1 200 OK\r\n"), "{healthz}");

    // Ctrl-C in a terminal sends SIGINT.
    program.signal("INT");
    let ended = program.ended();
    assert_eq!(ended.status.code(), Some(0), "a clean stop");
    assert_eq!(ended.stderr, "");
    assert_eq!(ended.messages(), ["request finished", "shutting down", "stopped"]);
    assert_eq!(text(ended.lines().get(1).unwrap(), "/signal"), "SIGINT");
}

#[test]
fn the_log_level_comes_from_the_settings_file() {
    let settings =
        SettingsFile::new("binary-debug.toml", "[server]\nlisten = \"127.0.0.1:0\"\n\n[log]\nlevel = \"debug\"\n");
    let program = Program::start(&[OsStr::new("serve"), OsStr::new("--config"), settings.path().as_os_str()]);

    // At `debug` the server logs its settings before it listens. At the default level,
    // `info`, `listening` is the first line, as every other test here sees.
    let first = program.next_line();
    assert_eq!(text(&first, "/level"), "DEBUG");
    assert_eq!(text(&first, "/message"), "settings loaded");
    assert_eq!(text(&first, "/listen"), "127.0.0.1:0");
    assert_eq!(text(&first, "/log_level"), "debug");
    let _address = program.listening();

    program.signal("TERM");
    let ended = program.ended();
    assert_eq!(ended.status.code(), Some(0));
    assert_eq!(ended.messages(), ["shutting down", "stopped"]);
}

#[test]
fn a_port_in_use_is_status_1_and_the_sentence_names_the_way_out() {
    // This listener holds its port for the whole test, so the port is in use for certain.
    let holder = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = holder.local_addr().unwrap();
    let port = address.port().to_string();

    let ended = run(&["serve", "--local", "--port", port.as_str()]);
    assert_eq!(ended.status.code(), Some(1));
    assert_eq!(
        ended.stderr,
        format!(
            "error: The address {address} is already in use; stop the program that uses it, or choose another port with --port.\n"
        )
    );
    assert_eq!(ended.stdout, Vec::<String>::new(), "no log line: the server never listened");

    let settings = SettingsFile::new("binary-port-in-use.toml", format!("[server]\nlisten = \"{address}\"\n"));
    let ended = run(&[OsStr::new("serve"), OsStr::new("--config"), settings.path().as_os_str()]);
    assert_eq!(ended.status.code(), Some(1));
    assert_eq!(
        ended.stderr,
        format!(
            "error: The address {address} is already in use; stop the program that uses it, or set another port in \"listen\" in the settings file {}.\n",
            quoted(settings.path())
        )
    );
    assert_eq!(ended.stdout, Vec::<String>::new());
    drop(holder);
}

#[test]
fn a_settings_file_that_cannot_be_used_is_status_2_and_the_sentence_names_the_file() {
    let missing = test_path("binary-no-such-file.toml");
    let ended = run(&[OsStr::new("serve"), OsStr::new("--config"), missing.as_os_str()]);
    assert_eq!(ended.status.code(), Some(2));
    assert_eq!(
        ended.stderr,
        format!("error: The settings file {} does not exist; check the path given to --config.\n", quoted(&missing))
    );
    assert_eq!(ended.stdout, Vec::<String>::new());

    let misspelled = TestFile::new("binary-misspelled.toml", "[server]\nlisten = \"127.0.0.1:0\"\nprot = 8080\n");
    let ended = run(&[OsStr::new("serve"), OsStr::new("--config"), misspelled.path().as_os_str()]);
    assert_eq!(ended.status.code(), Some(2));
    assert_eq!(
        ended.stderr,
        format!(
            "error: The settings file {} has a mistake at line 3, column 1: unknown key `prot`, expected one of `listen`, `public_address`, `web_app`.\n",
            quoted(misspelled.path())
        )
    );
    assert_eq!(ended.stdout, Vec::<String>::new());
}

#[test]
fn a_connection_that_sent_nothing_does_not_hold_the_stop_back() {
    let (program, address) = Program::serve_local();
    let idle = TcpStream::connect(&address).unwrap();

    program.signal("TERM");
    let ended = program.ended();
    assert_eq!(ended.status.code(), Some(0));
    // The warning is written only when the server gave up waiting for an open request.
    assert_eq!(ended.messages(), ["shutting down", "stopped"]);
    drop(idle);
}

/// A server must not fail because the reader of its logs has gone away. Here the reading
/// end of standard output is closed after the first line, so every later log line fails to
/// be written.
#[test]
fn the_server_keeps_answering_when_its_log_lines_cannot_be_written() {
    let mut program = Program::start_and_read(&["serve", "--local", "--port", "0"], 1);
    let address = program.listening();
    program.reader_has_gone();

    for _ in 0..3 {
        let healthz = get(&address, "/healthz");
        assert!(healthz.starts_with("HTTP/1.1 200 OK\r\n"), "{healthz}");
    }
    let unknown = get(&address, "/nope");
    assert!(unknown.starts_with("HTTP/1.1 404 Not Found\r\n"), "{unknown}");

    program.signal("TERM");
    let ended = program.ended();
    assert_eq!(ended.status.code(), Some(0), "a clean stop");
    assert_eq!(ended.stderr, "", "a line that cannot be written is dropped, and nothing is said about it");
}

/// Docker waits 10 seconds after it asks a container to stop, and then kills it. A request
/// that never ends must not keep the server alive for that long: after 8 seconds the server
/// cuts it off and ends with status 0.
///
/// The request that never ends is the first half of a request. The server holds such a
/// connection open once it has read the bytes. If the signal arrives before the server has
/// read them, the server closes the connection at once and ends with nothing to wait for:
/// the case under test did not happen, and the test starts again. A full request on a
/// second connection comes first, so that the server has had the time to read.
#[test]
fn a_request_that_never_ends_is_cut_off_after_8_seconds_and_the_status_is_still_0() {
    let mut cut_off = false;
    for _attempt in 0..10 {
        let (program, address) = Program::serve_local();
        let mut half_a_request = TcpStream::connect(&address).unwrap();
        half_a_request.write_all(b"GET /healthz HTTP/1.1\r\nhost: test\r\n").unwrap();
        let healthz = get(&address, "/healthz");
        assert!(healthz.starts_with("HTTP/1.1 200 OK\r\n"), "{healthz}");

        program.signal("TERM");
        let signalled = Instant::now();
        let ended = program.ended();
        let took = signalled.elapsed();
        assert_eq!(ended.status.code(), Some(0), "a clean stop, also when a request was cut off");
        assert_eq!(ended.stderr, "");
        drop(half_a_request);

        let lines = ended.lines();
        let Some(warning) = lines.iter().find(|line| text(line, "/level") == "WARN") else {
            // The server had not read the half request yet. Nothing was open, so nothing is proven.
            assert_eq!(ended.messages(), ["request finished", "shutting down", "stopped"]);
            continue;
        };
        assert_eq!(
            text(warning, "/message"),
            "requests were still open when the time to finish ran out; they are cut off"
        );
        assert_eq!(warning.pointer("/waited_ms").and_then(Value::as_u64), Some(8000));
        assert_eq!(ended.messages().last().map(String::as_str), Some("stopped"));
        assert!(took >= Duration::from_secs(8), "the open request got its 8 seconds: {took:?}");
        assert!(took < Duration::from_secs(10), "the server is gone before Docker kills it: {took:?}");
        cut_off = true;
        break;
    }
    assert!(cut_off, "in 10 runs the server never read the half request before the signal");
}

/// The settings file is the one place for settings. The names here are ones that a program
/// of this kind could read, each with a value that would show if the server read it.
#[test]
fn nothing_is_read_from_environment_variables() {
    let variables = [
        ("OBSERVATORY_CONFIG", "/no/such/settings.toml"),
        ("OBSERVATORY_LISTEN", "127.0.0.1:1"),
        ("OBSERVATORY_SERVER_LISTEN", "127.0.0.1:1"),
        ("OBSERVATORY_SERVER__LISTEN", "127.0.0.1:1"),
        ("LISTEN", "127.0.0.1:1"),
        ("OBSERVATORY_PORT", "1"),
        ("PORT", "1"),
        ("OBSERVATORY_LOG_LEVEL", "error"),
        ("OBSERVATORY_LOG__LEVEL", "error"),
        ("LOG_LEVEL", "error"),
        ("RUST_LOG", "error"),
    ];

    // The file says `debug`, so the server logs its settings. At `error` it would write nothing.
    let settings = SettingsFile::new(
        "binary-environment.toml",
        "[server]\nlisten = \"127.0.0.1:0\"\n\n[log]\nlevel = \"debug\"\n",
    );
    let with_a_file = [OsStr::new("serve"), OsStr::new("--config"), settings.path().as_os_str()];
    let program = Program::start_in_environment(&with_a_file, &variables);
    let first = program.next_line();
    assert_eq!(text(&first, "/message"), "settings loaded", "{first}");
    assert_eq!(text(&first, "/listen"), "127.0.0.1:0");
    assert_eq!(text(&first, "/log_level"), "debug");
    let address = program.listening();
    assert!(!address.ends_with(":1"), "the port is the system's choice, as the file says: {address}");
    program.signal("TERM");
    assert_eq!(program.ended().status.code(), Some(0));

    // `--local` logs at `info`, on a port of the system's choice.
    let program = Program::start_in_environment(&["serve", "--local", "--port", "0"], &variables);
    let address = program.listening();
    assert!(address.starts_with("127.0.0.1:") && !address.ends_with(":1"), "{address}");
    program.signal("TERM");
    assert_eq!(program.ended().status.code(), Some(0));

    // No variable stands in for `--config` or `--local`.
    let ended = Program::start_in_environment(&["serve"], &variables).ended();
    assert_eq!(ended.status.code(), Some(2));
    assert!(ended.stderr.starts_with("error: the following required arguments were not provided:"), "{}", ended.stderr);
}

/// Runs the server at a log level below `info`, sends it one request and stops it.
///
/// At such a level the server writes no `listening` line, so the test cannot learn a port
/// that the system chose. The test chooses a free port itself. Another program can take
/// that port before the server does: the server then ends by itself, or the answer is not
/// the server's, and the test tries again with another port. Returns nothing when ten
/// tries all went that way.
fn one_request_at_the_level(level: &str) -> Option<Ended> {
    for _attempt in 0..10 {
        let free = TcpListener::bind("127.0.0.1:0").expect("a free port exists");
        let address = free.local_addr().expect("the listener has an address").to_string();
        drop(free);
        let settings = SettingsFile::new(
            &format!("binary-level-{level}.toml"),
            format!("[server]\nlisten = \"{address}\"\n\n[log]\nlevel = \"{level}\"\n"),
        );
        let mut program = Program::start(&[OsStr::new("serve"), OsStr::new("--config"), settings.path().as_os_str()]);
        if !program.takes_connections(&address) {
            continue;
        }
        let unknown = get_within(&address, "/nope", LIMIT).unwrap_or_default();
        if !(unknown.starts_with("HTTP/1.1 404 Not Found\r\n") && unknown.contains("\r\nx-request-id: ")) {
            continue;
        }
        program.signal("TERM");
        return Some(program.ended());
    }
    None
}

/// The module documentation of `server` says where a caller reads the port: in the
/// `listening` line. That line has the level `info`, so at `warn` and at `error` it is not
/// written. The decision page accepts this. A start, a request with an error answer and a
/// stop then write nothing at all.
#[test]
fn at_the_levels_warn_and_error_a_start_a_request_and_a_stop_write_no_line() {
    for level in ["warn", "error"] {
        let ended = one_request_at_the_level(level).expect("in ten tries the server never got the port");
        assert_eq!(ended.status.code(), Some(0), "{level}");
        assert_eq!(ended.stdout, Vec::<String>::new(), "{level}");
        assert_eq!(ended.stderr, "", "{level}");
    }
}

#[test]
fn many_open_connections_do_not_hold_the_stop_back() {
    let (program, address) = Program::serve_local();

    // 40 connections that have had an answer and wait for their next request, and 10 that
    // have sent nothing yet.
    let mut open = Vec::new();
    for _ in 0..40 {
        let mut stream = TcpStream::connect(&address).unwrap();
        healthz_on(&mut stream);
        open.push(stream);
    }
    for _ in 0..10 {
        open.push(TcpStream::connect(&address).unwrap());
    }

    program.signal("TERM");
    let ended = program.ended();
    assert_eq!(ended.status.code(), Some(0));
    assert_eq!(ended.stderr, "");
    // The warning is written only when the server gave up waiting, after 8 seconds.
    let messages = ended.messages();
    assert_eq!(messages.len(), 42, "{messages:?}");
    assert!(messages.iter().take(40).all(|message| message == "request finished"), "{messages:?}");
    assert_eq!(messages.get(40..).unwrap(), ["shutting down", "stopped"]);
    drop(open);
}

/// The reader of the logs can stall without going away: a log collector that is stuck, or
/// a terminal that is paused. The pipe to it then fills, and a write to a full pipe waits.
/// A request that wrote its own log line would wait with it, and so would the stop. So one
/// thread writes the lines (`LogQueue` in `logging.rs`), and a line that cannot be written
/// at once holds no request back. This test holds the server to that.
#[test]
fn the_server_keeps_answering_when_nobody_reads_its_log_lines() {
    let started = Command::new(PROGRAM)
        .args(["serve", "--local", "--port", "0"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut program = Unwatched(started);

    // The test reads the first line, for the address, and then never reads again. It keeps
    // the pipe open until the end.
    let mut log = BufReader::new(program.0.stdout.take().unwrap());
    let mut first = String::new();
    log.read_line(&mut first).unwrap();
    let listening: Value = serde_json::from_str(&first).unwrap();
    let address = text(&listening, "/address").to_owned();

    // The log line of each of these requests has over 2,000 bytes. 600 lines are more than
    // a megabyte, the most that a pipe holds on Linux. A pipe usually holds 64 KiB.
    let path = format!("/{}", "a".repeat(2_000));
    for answered in 0..600 {
        let answer = get_within(&address, &path, PATIENCE);
        assert!(
            answer.as_deref().is_some_and(|answer| answer.starts_with("HTTP/1.1 404 Not Found\r\n")),
            "after {answered} answers the server gave no answer within {PATIENCE:?}"
        );
    }

    send_signal(program.0.id(), "TERM");
    let status = program.ended_within(PATIENCE);
    assert_eq!(status.and_then(|status| status.code()), Some(0), "the server stops while nobody reads its log");
    drop(log);
}

/// `settings.rs` limits what it reads, so that a wrong path, such as a device, is refused
/// and not read whole. A named pipe is another wrong path. Opening one waits until
/// something writes to it, so a server that opened it the usual way would wait for ever,
/// before its first word. The server opens the path without waiting, and then refuses the
/// opened pipe.
#[test]
fn a_named_pipe_as_the_settings_file_is_refused() {
    let pipe = test_path("binary-named-pipe.toml");
    // A system without the `mkfifo` program cannot make the pipe, and then there is nothing to test.
    if !Command::new("mkfifo").arg(&pipe).status().is_ok_and(|made| made.success()) {
        return;
    }
    let pipe = Removed(pipe);

    let started = Command::new(PROGRAM)
        .args([OsStr::new("serve"), OsStr::new("--config"), pipe.0.as_os_str()])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut program = Unwatched(started);
    let status = program.ended_within(PATIENCE);
    assert_eq!(
        status.and_then(|status| status.code()),
        Some(2),
        "the server still waits for the named pipe after {PATIENCE:?}"
    );
    let mut sentence = String::new();
    program.0.stderr.take().unwrap().read_to_string(&mut sentence).unwrap();
    assert!(sentence.starts_with("error: ") && sentence.contains(&quoted(&pipe.0)), "{sentence}");
    assert_eq!(sentence.matches('\n').count(), 1, "{sentence}");
}

#[test]
fn it_listens_on_an_ipv6_address_from_the_settings_file() {
    // A machine or a container without IPv6 cannot run this test.
    if TcpListener::bind("[::1]:0").is_err() {
        return;
    }
    let settings = SettingsFile::new("binary-ipv6.toml", "[server]\nlisten = \"[::1]:0\"\n");
    let program = Program::start(&[OsStr::new("serve"), OsStr::new("--config"), settings.path().as_os_str()]);
    let address = program.listening();
    assert!(address.starts_with("[::1]:"), "{address}");

    let healthz = get(&address, "/healthz");
    assert!(healthz.starts_with("HTTP/1.1 200 OK\r\n"), "{healthz}");

    program.signal("TERM");
    let ended = program.ended();
    assert_eq!(ended.status.code(), Some(0));
    assert_eq!(ended.messages(), ["request finished", "shutting down", "stopped"]);
}

#[test]
fn an_address_that_this_machine_does_not_have_is_status_1_and_the_sentence_names_the_way_out() {
    // 203.0.113.7 is in a range that is kept for documentation. No machine has it.
    let settings = SettingsFile::new("binary-no-such-address.toml", "[server]\nlisten = \"203.0.113.7:8080\"\n");
    let ended = run(&[OsStr::new("serve"), OsStr::new("--config"), settings.path().as_os_str()]);
    assert_eq!(ended.status.code(), Some(1));
    assert_eq!(
        ended.stderr,
        format!(
            "error: This machine has no address 203.0.113.7; change \"listen\" in the settings file {} to an address of this machine, or to 0.0.0.0 for every address.\n",
            quoted(settings.path())
        )
    );
    assert_eq!(ended.stdout, Vec::<String>::new());
}

#[test]
fn a_port_that_this_user_may_not_open_is_status_1_and_the_sentence_names_the_ports_that_work() {
    // The administrator may open every port, and so may every user on some systems. The
    // test runs only where the system refuses this test the port too.
    let refused = TcpListener::bind("127.0.0.1:1").is_err_and(|error| error.kind() == io::ErrorKind::PermissionDenied);
    if !refused {
        return;
    }
    let ended = run(&["serve", "--local", "--port", "1"]);
    assert_eq!(ended.status.code(), Some(1));
    assert_eq!(ended.stderr, "error: This user may not listen on port 1; choose a port from 1024 up with --port.\n");
    assert_eq!(ended.stdout, Vec::<String>::new());
}

/// An address that the system refuses for a reason that has no sentence of its own.
///
/// `ff02::1` is an address for many machines at once, and no program can take connections
/// on such an address. Linux and macOS both refuse it, each in its own words ("Invalid
/// argument" and "Address family not supported by protocol family"), and so does a machine
/// without IPv6. None of them reports that the address is in use, that the machine lacks it
/// or that the user may not open the port.
///
/// The sentence then gives the system's words and names both things that can be changed.
/// It used to name the port alone, which is wrong when the address is the fault.
#[test]
fn an_address_that_the_system_refuses_for_another_reason_is_status_1_and_the_sentence_names_the_address_too() {
    let settings = SettingsFile::new("binary-refused-address.toml", "[server]\nlisten = \"[ff02::1]:8080\"\n");
    let ended = run(&[OsStr::new("serve"), OsStr::new("--config"), settings.path().as_os_str()]);
    assert_eq!(ended.status.code(), Some(1));
    let end = format!(
        "); fix what the system reports, or change the address or the port in \"listen\" in the settings file {}.\n",
        quoted(settings.path())
    );
    assert!(ended.stderr.starts_with("error: The server cannot listen on [ff02::1]:8080 ("), "{}", ended.stderr);
    assert!(ended.stderr.ends_with(&end), "{}", ended.stderr);
    assert_eq!(ended.stderr.matches('\n').count(), 1, "{}", ended.stderr);
    assert_eq!(ended.stdout, Vec::<String>::new(), "no log line: the server never listened");
}

/// A pipe whose writing end does not wait: a write to it when the pipe is full fails, where
/// a write to an ordinary pipe waits for the reader. Returns the reading end, which waits
/// as usual, and the writing end.
///
/// The standard library has no call that makes a pipe of this kind, and tokio's pipes are
/// of this kind from the start. Each end is taken out of tokio's hands at once.
fn pipe_that_does_not_wait() -> (File, OwnedFd) {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_io().build().expect("a runtime starts");
    let _inside_the_runtime = runtime.enter();
    let (writing_end, reading_end) = tokio::net::unix::pipe::pipe().expect("the system gives a pipe");
    let reading_end = reading_end.into_blocking_fd().expect("the reading end is made to wait");
    let writing_end = writing_end.into_nonblocking_fd().expect("the writing end is kept as it is");
    (File::from(reading_end), writing_end)
}

/// Some programs start their children with a standard output that does not wait: a shell or
/// a job runner that set this on its own terminal or pipe hands it on. When the reader
/// falls behind, the system then takes the part of a log line that still fits and refuses
/// the rest. The server drops the rest, and the next line that is written follows the part
/// that was taken: two lines become one that is not JSON.
///
/// macOS takes a part of any write of more than 512 bytes, so the lines here are longer than
/// that. Linux takes a write of up to 4,096 bytes whole or not at all, and no log line of
/// the server is that long, so on Linux the lines stay whole as it is.
///
/// This test fails on macOS until a line that the system took a part of is finished before
/// the next one is written.
#[test]
fn a_log_line_stays_whole_when_standard_output_does_not_wait() {
    let (reading_end, writing_end) = pipe_that_does_not_wait();
    let started = Command::new(PROGRAM)
        .args(["serve", "--local", "--port", "0"])
        .stdin(Stdio::null())
        .stdout(Stdio::from(writing_end))
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut program = Unwatched(started);
    let mut log = BufReader::new(reading_end);
    let mut first = String::new();
    log.read_line(&mut first).unwrap();
    let listening: Value = serde_json::from_str(&first).unwrap();
    let address = text(&listening, "/address").to_owned();

    // Nobody reads. The log line of each request has about 570 bytes, and 600 of them are
    // five times what a pipe holds.
    let path = format!("/{}", "a".repeat(300));
    for _ in 0..600 {
        let answer = get_within(&address, &path, LIMIT).unwrap_or_default();
        assert!(answer.starts_with("HTTP/1.1 404 Not Found\r\n"), "{answer}");
    }

    // The reader reads again, to the end of the output. The lines of the next requests and
    // of the stop follow whatever the full pipe was left with.
    let reader = thread::spawn(move || log.lines().map_while(Result::ok).collect::<Vec<String>>());
    for _ in 0..50 {
        let answer = get_within(&address, &path, LIMIT).unwrap_or_default();
        assert!(answer.starts_with("HTTP/1.1 404 Not Found\r\n"), "{answer}");
    }
    send_signal(program.0.id(), "TERM");
    assert_eq!(program.ended_within(LIMIT).and_then(|status| status.code()), Some(0));

    let lines = reader.join().unwrap();
    assert!(lines.len() > 50, "{} lines were read", lines.len());
    for line in lines {
        let whole = serde_json::from_str::<Value>(&line).is_ok_and(|value| value.is_object());
        assert!(whole, "this line of {} bytes is not one JSON object: {line}", line.len());
    }
}

/// Starts the server with a limit on how many files it may have open, and returns how the
/// start went: the exit status and standard error of a start that failed, or nothing when
/// the server listened. A server that listened is stopped again.
///
/// The shell sets the limit and then becomes the server.
fn start_with_at_most_this_many_open_files(limit: u32) -> Option<Ended> {
    let becomes_the_server = "ulimit -n \"$1\" && exec \"$0\" serve --local --port 0";
    let limit = limit.to_string();
    let program =
        Program::spawn(Command::new("sh").args(["-c", becomes_the_server, PROGRAM, limit.as_str()]), usize::MAX);
    let listened = program.stdout.recv_timeout(LIMIT).is_ok_and(|line| line.contains("\"message\":\"listening\""));
    if listened {
        program.signal("TERM");
    }
    let ended = program.ended();
    if listened {
        assert_eq!(ended.status.code(), Some(0), "the server that listened stops cleanly");
        return None;
    }
    Some(ended)
}

/// The start needs a handful of open files: for the port, for the signals and for the
/// worker threads. When the system refuses one of them, the start must fail like every
/// other failure: status 1 and one sentence on standard error.
///
/// With some limits the refusal reaches the server inside a library that panics on it:
/// tokio, where it prepares to watch for signals. The status is then 101, standard error is
/// empty, and the only word is a log line about a panic.
///
/// This test fails until every refusal of a file at the start is a failure with a sentence.
/// The limits start at 4: below that, macOS ends every program before its first line.
#[test]
fn a_start_with_too_few_open_files_is_status_1_and_a_sentence_whatever_the_limit() {
    let mut failed_with_a_sentence = 0_u32;
    for limit in 4..=16 {
        let Some(ended) = start_with_at_most_this_many_open_files(limit) else {
            continue;
        };
        assert_eq!(ended.status.code(), Some(1), "limit {limit}: {:?} {}", ended.stdout, ended.stderr);
        assert!(ended.stderr.starts_with("error: The "), "limit {limit}: {}", ended.stderr);
        assert_eq!(ended.stderr.matches('\n').count(), 1, "limit {limit}: {}", ended.stderr);
        failed_with_a_sentence = failed_with_a_sentence.saturating_add(1);
    }
    assert!(failed_with_a_sentence > 0, "no limit from 4 to 16 made the start fail");
}

#[test]
fn a_web_app_folder_without_its_page_is_status_2_and_the_sentence_names_the_setting() {
    let folder = test_path("binary-no-web-app");
    let settings = SettingsFile::new(
        "binary-web-app-missing.toml",
        format!("[server]\nlisten = \"127.0.0.1:0\"\nweb_app = {:?}\n", folder.to_str().expect("text")),
    );
    let ended = run(&[OsStr::new("serve"), OsStr::new("--config"), settings.path().as_os_str()]);
    assert_eq!(ended.status.code(), Some(2));
    assert_eq!(
        ended.stderr,
        format!(
            "error: The web app's folder {} holds no index.html; set web_app in [server] of the settings file {} to the folder that nsh package app --target web wrote.\n",
            quoted(&folder),
            quoted(settings.path())
        )
    );
    assert_eq!(ended.stdout, Vec::<String>::new());
}

/// A port of this machine that was free a moment ago, for a settings file that the probes read:
/// they cannot learn a port that the system chose.
fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0").and_then(|listener| listener.local_addr()).expect("a free port").port()
}

#[test]
fn the_server_serves_its_web_app_and_the_probes_ask_it_at_the_address_of_its_settings() {
    let site = test_path("binary-web-app");
    fs::create_dir_all(&site).expect("the folder is made");
    let page = TestFile::new("binary-web-app/index.html", "<!doctype html><title>Observatory</title>");
    let port = free_port();
    let settings = SettingsFile::new(
        "binary-probes.toml",
        format!("[server]\nlisten = \"127.0.0.1:{port}\"\nweb_app = {:?}\n", site.to_str().expect("text")),
    );
    let program = Program::start(&[OsStr::new("serve"), OsStr::new("--config"), settings.path().as_os_str()]);
    let address = program.listening();

    let answer = get(&address, "/");
    assert!(answer.starts_with("HTTP/1.1 200 OK\r\n"), "{answer}");
    assert_eq!(header(&answer, "cache-control"), "no-cache");
    assert!(answer.ends_with("<title>Observatory</title>"), "{answer}");

    // Nothing answers at the database's address, so the server is not ready, and says why.
    let probe = |command: &str| run(&[OsStr::new(command), OsStr::new("--config"), settings.path().as_os_str()]);
    let healthcheck = probe("healthcheck");
    assert_eq!(healthcheck.status.code(), Some(1));
    assert_eq!(
        healthcheck.stderr,
        "error: The server is not ready: /readyz answered 503 (not_ready); its log line \"the server is not ready\" says why.\n"
    );
    let status = probe("status");
    assert_eq!(status.status.code(), Some(1));
    assert_eq!(
        status.stderr,
        "error: The server is not ready, so it cannot say whether the install is claimed; its log line \"the server is not ready\" says why.\n"
    );
    assert_eq!((healthcheck.stdout.len(), status.stdout.len()), (0, 0));

    program.signal("TERM");
    assert_eq!(program.ended().status.code(), Some(0));
    drop(page);
    drop(fs::remove_dir(&site));

    // With the server gone, the probe says that nothing answers, and names the setting.
    let gone = probe("healthcheck");
    assert_eq!(gone.status.code(), Some(1));
    assert!(
        gone.stderr.starts_with(&format!("error: The server does not answer at 127.0.0.1:{port} (")),
        "{}",
        gone.stderr
    );
}
