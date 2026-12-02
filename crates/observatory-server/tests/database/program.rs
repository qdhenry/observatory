//! The built program with a database: the admin commands `prepare`, `migrate` and `setup-code`,
//! and `serve` with its pool, each run as the install runs it, with its settings file and its
//! password files.
//!
//! Cargo builds the program before the tests and gives its path in
//! `CARGO_BIN_EXE_observatory-server`. Every server here listens on a port that the system
//! chooses, and reads it from the `listening` line.

use std::ffi::OsStr;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Output, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use observatory_server::audit::{self, Action, Origin};
use observatory_server::db::{self, DatabaseName, Login, Role};
use observatory_server::setup::code::SetupCode;
use observatory_server::setup::{self};
use serde_json::Value;
use sqlx::query_scalar;

use crate::paths::{TestFile, quoted, test_path};
use crate::support::{TestDatabase, person_with_account, with_database};

/// The path of the built program.
const PROGRAM: &str = env!("CARGO_BIN_EXE_observatory-server");

/// No step of a test takes this long unless the program is broken.
const LIMIT: Duration = Duration::from_secs(30);

/// The files that a run of the program needs: the settings and the three password files.
struct Files {
    settings: TestFile,
    app: TestFile,
    owner: TestFile,
    superuser: TestFile,
    superuser_name: String,
}

impl Files {
    /// The files for the database `name` on the test's server, logging at `level`, with the
    /// passwords that every test gives the roles. `port` replaces the server's port when given.
    fn new(database: &TestDatabase, name: &DatabaseName, level: &str, port: Option<u16>) -> Self {
        let stem = name.as_str();
        // Each file ends with a line break, as a file that a person writes often does, and the
        // server takes it away. The host tool writes its files without one.
        let password_file =
            |role: &str, text: &str| TestFile::new(&format!("{stem}-{role}.password"), format!("{text}\n"));
        let app = password_file("app", &database.password_text(Role::App));
        let owner = password_file("owner", &database.password_text(Role::Owner));
        let (superuser_name, superuser_password) = database.superuser_name_and_password();
        let superuser = password_file("superuser", &superuser_password);
        let settings = TestFile::new(
            &format!("{stem}.toml"),
            format!(
                "[server]\nlisten = \"127.0.0.1:0\"\npublic_address = \"http://localhost\"\n\n[log]\nlevel = \"{level}\"\n\n[database]\nhost = {:?}\nport = {}\nname = \"{stem}\"\npassword_file = {:?}\n",
                database.server().host(),
                port.unwrap_or_else(|| database.server().port()),
                text(app.path()),
            ),
        );
        Self { settings, app, owner, superuser, superuser_name }
    }

    /// `admin prepare` with these files.
    fn prepare(&self) -> Output {
        run(&[
            "admin".as_ref(),
            "prepare".as_ref(),
            "--config".as_ref(),
            self.settings.path().as_os_str(),
            "--superuser-password-file".as_ref(),
            self.superuser.path().as_os_str(),
            "--owner-password-file".as_ref(),
            self.owner.path().as_os_str(),
            "--superuser".as_ref(),
            self.superuser_name.as_ref(),
        ])
    }

    /// `admin migrate` with these files.
    fn migrate(&self) -> Output {
        run(&[
            "admin".as_ref(),
            "migrate".as_ref(),
            "--config".as_ref(),
            self.settings.path().as_os_str(),
            "--owner-password-file".as_ref(),
            self.owner.path().as_os_str(),
        ])
    }

    /// `admin setup-code` with these files.
    fn setup_code(&self) -> Output {
        run(&["admin".as_ref(), "setup-code".as_ref(), "--config".as_ref(), self.settings.path().as_os_str()])
    }

    /// `admin reset-admin` with these files.
    fn reset_admin(&self) -> Output {
        run(&["admin".as_ref(), "reset-admin".as_ref(), "--config".as_ref(), self.settings.path().as_os_str()])
    }

    /// `serve --config` with these files.
    fn serve(&self) -> Running {
        Running::start(&["serve".as_ref(), "--config".as_ref(), self.settings.path().as_os_str()])
    }
}

/// A path as text, for a settings file.
fn text(path: &Path) -> &str {
    path.to_str().expect("the test folder's path is text")
}

/// Runs the program to its end.
fn run(arguments: &[&OsStr]) -> Output {
    Command::new(PROGRAM).args(arguments).stdin(Stdio::null()).output().expect("the program runs")
}

/// What a run left on its two outputs, as text.
fn outputs(output: &Output) -> (String, String) {
    let text = |bytes: &[u8]| String::from_utf8(bytes.to_vec()).expect("the program writes text");
    (text(&output.stdout), text(&output.stderr))
}

/// Asserts that a run did its work: status 0, and nothing on standard error.
fn assert_done(output: &Output) {
    let (stdout, stderr) = outputs(output);
    assert_eq!(output.status.code(), Some(0), "{stdout} {stderr}");
    assert_eq!(stderr, "");
}

/// The code that `admin setup-code` printed: its one line.
fn printed_code(output: &Output) -> SetupCode {
    assert_done(output);
    let (stdout, _) = outputs(output);
    let code = stdout.strip_suffix('\n').expect("the code ends with a line break");
    assert!(!code.contains('\n'), "one line only: {stdout:?}");
    let read = SetupCode::read(code).expect("the program prints a code");
    assert_eq!(read.reveal(), code, "the code is printed as XXXX-XXXX");
    read
}

/// The server, running. One thread reads each output, and dropping the value kills the server.
struct Running {
    child: Child,
    stdout: Receiver<String>,
    stderr: Option<JoinHandle<String>>,
}

/// What the server left when it ended.
struct Ended {
    status: ExitStatus,
    stdout: Vec<String>,
    stderr: String,
}

impl Running {
    fn start(arguments: &[&OsStr]) -> Self {
        let mut child = Command::new(PROGRAM)
            .args(arguments)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the program starts");
        let stdout = child.stdout.take().expect("standard output is a pipe");
        let mut stderr = child.stderr.take().expect("standard error is a pipe");
        let (sender, lines) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                if sender.send(line.expect("standard output is text")).is_err() {
                    break;
                }
            }
        });
        let stderr = thread::spawn(move || {
            let mut text = String::new();
            stderr.read_to_string(&mut text).expect("standard error is text");
            text
        });
        Self { child, stdout: lines, stderr: Some(stderr) }
    }

    /// Takes the lines up to `listening`, and returns the address in it and the lines before it.
    fn listening(&self) -> (String, Vec<String>) {
        let mut before = Vec::new();
        loop {
            let line = self.stdout.recv_timeout(LIMIT).expect("the server writes its lines in time");
            let value: Value = serde_json::from_str(&line).expect("every line is JSON");
            if value.pointer("/message").and_then(Value::as_str) == Some("listening") {
                return (value.pointer("/address").and_then(Value::as_str).unwrap_or_default().to_owned(), before);
            }
            before.push(line);
        }
    }

    /// Sends the signal `name`, `TERM` or `INT`, through the shell's `kill`.
    fn signal(&self, name: &str) {
        let sent = Command::new("sh").arg("-c").arg(format!("kill -{name} {}", self.child.id())).status();
        assert!(sent.is_ok_and(|status| status.success()), "the signal {name} is sent");
    }

    /// Waits until the server has ended.
    fn ended(mut self) -> Ended {
        let started = Instant::now();
        let mut stdout = Vec::new();
        loop {
            match self.stdout.recv_timeout(LIMIT.saturating_sub(started.elapsed())) {
                Ok(line) => stdout.push(line),
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Err(mpsc::RecvTimeoutError::Timeout) => unreachable!("the server did not end in time: {stdout:#?}"),
            }
        }
        let status = self.child.wait().expect("the server can be waited for");
        let stderr = self.stderr.take().expect("the server ends once").join().expect("standard error was read");
        Ended { status, stdout, stderr }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        // Both fail when the server has ended already, and then there is nothing to do.
        drop(self.child.kill());
        drop(self.child.wait());
    }
}

impl Ended {
    /// The lines of standard output as JSON.
    fn lines(&self) -> Vec<Value> {
        self.stdout.iter().map(|line| serde_json::from_str(line).expect("every line is JSON")).collect()
    }

    /// The messages of the lines, in order.
    fn messages(&self) -> Vec<String> {
        self.lines()
            .iter()
            .map(|line| line.pointer("/message").and_then(Value::as_str).unwrap_or_default().to_owned())
            .collect()
    }
}

/// Sends `request`, whole, and returns the whole answer.
fn exchange(address: &str, request: &str) -> String {
    let mut stream = TcpStream::connect(address).expect("the server takes the connection");
    stream.set_read_timeout(Some(LIMIT)).expect("the read gets a time limit");
    stream.write_all(request.as_bytes()).expect("the request is sent");
    let mut answer = String::new();
    stream.read_to_string(&mut answer).expect("the server answers and closes the connection");
    answer
}

/// `GET <path>`, answered.
fn get(address: &str, path: &str) -> String {
    exchange(address, &format!("GET {path} HTTP/1.1\r\nhost: localhost\r\nconnection: close\r\n\r\n"))
}

/// `POST /api/v1/setup/claim` with the typed code `typed`, answered.
fn claim(address: &str, typed: &str) -> String {
    let body = serde_json::json!({ "code": typed }).to_string();
    exchange(
        address,
        &format!(
            "POST /api/v1/setup/claim HTTP/1.1\r\nhost: localhost\r\nconnection: close\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{body}",
            body.len()
        ),
    )
}

/// The value of a header in a raw answer, or the empty text.
fn header<'answer>(answer: &'answer str, name: &str) -> &'answer str {
    let start = format!("{name}: ");
    let head = answer.split_once("\r\n\r\n").map_or(answer, |(head, _)| head);
    head.lines().find_map(|line| line.strip_prefix(start.as_str())).unwrap_or_default()
}

/// The body of a raw answer.
fn body(answer: &str) -> &str {
    answer.split_once("\r\n\r\n").map_or("", |(_, body)| body)
}

/// Waits until the server at `address` takes no new connections.
fn wait_until_refused(address: &str) {
    let started = Instant::now();
    while TcpStream::connect(address).is_ok() {
        assert!(started.elapsed() < LIMIT, "the server still takes new connections");
        thread::sleep(Duration::from_millis(5));
    }
}

/// A port of this machine that nothing listens on.
fn closed_port() -> u16 {
    let free = TcpListener::bind("127.0.0.1:0").expect("a free port exists");
    free.local_addr().expect("the listener has an address").port()
}

/// The order of an install, on a database that nothing has touched: prepare, migrate, the first
/// code. Each command may run again, and a second `setup-code` replaces the code.
#[tokio::test]
async fn the_admin_commands_prepare_migrate_and_make_a_code_as_the_install_runs_them() {
    with_database(async |database| {
        let name = database.another_database();
        let files = Files::new(database, &name, "info", None);
        for output in [files.prepare(), files.prepare(), files.migrate(), files.migrate()] {
            assert_done(&output);
            assert_eq!(outputs(&output).0, "", "these commands print nothing");
        }
        let first = printed_code(&files.setup_code());

        let app = db::connect(&Login::new(database.server(), &name, Role::App, database.password(Role::App)), 1)
            .await
            .expect("the application logs in to the new database");
        let open_hash = || {
            query_scalar::<_, String>("SELECT code_hash FROM setup_code WHERE used_at IS NULL AND cancelled_at IS NULL")
                .fetch_one(&app)
        };
        assert_eq!(first.matches(&open_hash().await.unwrap()).ok(), Some(true));

        let second = printed_code(&files.setup_code());
        assert_ne!(first, second);
        assert_eq!(second.matches(&open_hash().await.unwrap()).ok(), Some(true));
        let replaced: i64 = query_scalar("SELECT count(*) FROM setup_code WHERE cancelled_because = 'replaced'")
            .fetch_one(&app)
            .await
            .unwrap();
        assert_eq!(replaced, 1);
        let made: Vec<Origin> = audit::read_after(&app, None, 100)
            .await
            .unwrap()
            .into_iter()
            .filter_map(Result::ok)
            .filter(|recorded| recorded.event.action() == Action::SetupCodeMade)
            .map(|recorded| recorded.event.origin())
            .collect();
        assert_eq!(made, [Origin::Command, Origin::Command]);
        app.close().await;
    })
    .await;
}

#[tokio::test]
async fn admin_setup_code_refuses_once_the_install_is_claimed_and_names_reset_admin() {
    with_database(async |database| {
        let files = Files::new(database, database.name(), "info", None);
        printed_code(&files.setup_code());
        let open: sqlx::types::Uuid =
            query_scalar("SELECT id FROM setup_code WHERE used_at IS NULL AND cancelled_at IS NULL")
                .fetch_one(&database.app)
                .await
                .unwrap();
        let (person, _) = person_with_account(&database.app).await;
        sqlx::query("UPDATE setup_code SET used_by = $2 WHERE id = $1")
            .bind(open)
            .bind(person)
            .execute(&database.app)
            .await
            .unwrap();
        let refused = files.setup_code();
        assert_eq!(refused.status.code(), Some(1));
        assert_eq!(
            outputs(&refused),
            (
                String::new(),
                "error: The install is claimed already, so it needs no setup code: its first org admin's account exists. If that admin has lost the passkey, run observatory reset-admin for a code that makes a new one.\n".to_owned()
            )
        );
        assert!(setup::is_claimed(&database.app).await.unwrap());
    })
    .await;
}

#[tokio::test]
async fn admin_reset_admin_refuses_until_the_install_is_claimed_then_prints_a_code_and_replaces_the_open_one() {
    with_database(async |database| {
        let files = Files::new(database, database.name(), "info", None);
        let refused = files.reset_admin();
        assert_eq!(refused.status.code(), Some(1));
        assert_eq!(
            outputs(&refused),
            (
                String::new(),
                "error: The install is not claimed yet, so it has no first org admin to reset; claim it in the browser with the setup code, and run observatory setup-code for a new one.\n".to_owned()
            )
        );
        let rows: i64 = query_scalar("SELECT count(*) FROM reset_code").fetch_one(&database.app).await.unwrap();
        assert_eq!(rows, 0);

        // The first org admin's account is the one with the emergency mark.
        let (_, account) = person_with_account(&database.app).await;
        let first = printed_code(&files.reset_admin());
        let open = || {
            sqlx::query_as::<_, (sqlx::types::Uuid, String, sqlx::types::Uuid)>(
                "SELECT id, code_hash, account_id FROM reset_code WHERE used_at IS NULL AND cancelled_at IS NULL",
            )
            .fetch_one(&database.app)
        };
        let (first_id, hash, of) = open().await.unwrap();
        assert_eq!(first.matches(&hash).ok(), Some(true));
        assert_eq!(of, account);
        let second = printed_code(&files.reset_admin());
        assert_ne!(first, second);
        let (second_id, hash, _) = open().await.unwrap();
        assert_eq!(second.matches(&hash).ok(), Some(true));
        let replaced: Vec<sqlx::types::Uuid> =
            query_scalar("SELECT id FROM reset_code WHERE cancelled_because = 'replaced'")
                .fetch_all(&database.app)
                .await
                .unwrap();
        assert_eq!(replaced, [first_id]);
        // Each run records the flagged event of a reset that was asked for, from the command.
        let asked: Vec<_> = audit::read_after(&database.app, None, 100)
            .await
            .unwrap()
            .into_iter()
            .filter_map(Result::ok)
            .filter(|recorded| recorded.event.action() == Action::AccountReset)
            .collect();
        assert_eq!(asked.len(), 2);
        for (recorded, code) in asked.iter().zip([first_id, second_id]) {
            assert_eq!(recorded.event.origin(), Origin::Command);
            assert!(recorded.event.is_flagged());
            assert_eq!(recorded.event.target().map(audit::Target::id), Some(account));
            let facts = recorded.event.details().facts();
            assert_eq!(facts.get(&audit::Name::new("reset_code")), Some(&audit::Value::Id(code)));
            assert_eq!(facts.get(&audit::Name::new("stage")), Some(&audit::Value::Word(audit::Name::new("code_made"))));
        }
        // The command changed no passkey and no session, and printed nothing but the code.
        let (stdout, stderr) = outputs(&files.reset_admin());
        assert_eq!((stdout.len(), stderr.as_str()), (10, ""));
    })
    .await;
}

#[tokio::test]
async fn an_admin_command_with_a_file_it_cannot_use_ends_with_status_2_and_names_the_file() {
    with_database(async |database| {
        let files = Files::new(database, database.name(), "info", None);
        let missing = test_path(&format!("{}-missing.password", database.name().as_str()));
        let settings = quoted(files.settings.path());

        // The settings file.
        let no_settings = run(&["admin".as_ref(), "setup-code".as_ref(), "--config".as_ref(), missing.as_os_str()]);
        assert_eq!(no_settings.status.code(), Some(2));
        assert_eq!(
            outputs(&no_settings).1,
            format!("error: The settings file {} does not exist; check the path given to --config.\n", quoted(&missing))
        );

        // The application's password file, which the settings name: missing, then not a password.
        let app = files.app.path().to_owned();
        std::fs::remove_file(&app).unwrap();
        let without = files.setup_code();
        assert_eq!(without.status.code(), Some(2));
        assert_eq!(
            outputs(&without).1,
            format!(
                "error: The password file {} does not exist; check password_file in [database] of the settings file {settings}.\n",
                quoted(&app)
            )
        );
        std::fs::write(&app, "a short secret\n").unwrap();
        let unusable = files.setup_code();
        assert_eq!(unusable.status.code(), Some(2));
        let sentence = outputs(&unusable).1;
        assert!(sentence.contains("does not hold a password of 32 to 128 characters"), "{sentence}");
        assert!(!sentence.contains("short secret"), "the sentence never shows what the file holds: {sentence}");

        // The owner's and the superuser's, which the command line names.
        let without_owner = run(&[
            "admin".as_ref(),
            "migrate".as_ref(),
            "--config".as_ref(),
            files.settings.path().as_os_str(),
            "--owner-password-file".as_ref(),
            missing.as_os_str(),
        ]);
        assert_eq!(without_owner.status.code(), Some(2));
        assert_eq!(
            outputs(&without_owner).1,
            format!("error: The password file {} does not exist; check the path given to --owner-password-file.\n", quoted(&missing))
        );
        let without_superuser = run(&[
            "admin".as_ref(),
            "prepare".as_ref(),
            "--config".as_ref(),
            files.settings.path().as_os_str(),
            "--superuser-password-file".as_ref(),
            missing.as_os_str(),
            "--owner-password-file".as_ref(),
            files.owner.path().as_os_str(),
        ]);
        assert_eq!(without_superuser.status.code(), Some(2));
        assert!(outputs(&without_superuser).1.ends_with("check the path given to --superuser-password-file.\n"));
    })
    .await;
}

#[tokio::test]
async fn an_admin_command_whose_login_is_refused_ends_with_status_1_and_says_what_to_check() {
    with_database(async |database| {
        let files = Files::new(database, database.name(), "info", None);
        let wrong = "wrong-wrong-wrong-wrong-wrong-wrong\n";
        std::fs::write(files.app.path(), wrong).unwrap();
        let refused = files.setup_code();
        assert_eq!(refused.status.code(), Some(1));
        let (stdout, sentence) = outputs(&refused);
        assert_eq!(stdout, "");
        let server = database.server();
        assert!(sentence.starts_with("error: Cannot log in to the database as observatory_app: "), "{sentence}");
        assert!(
            sentence.contains(&format!("check that PostgreSQL runs at {}:{}", server.host(), server.port())),
            "{sentence}"
        );
        assert!(!sentence.contains("wrong-wrong"), "{sentence}");
        assert_eq!(sentence.matches('\n').count(), 1, "{sentence}");

        std::fs::write(files.owner.path(), wrong).unwrap();
        let refused = files.migrate();
        assert_eq!(refused.status.code(), Some(1));
        assert!(outputs(&refused).1.starts_with("error: Cannot log in to the database as observatory_owner: "));
        std::fs::write(files.superuser.path(), wrong).unwrap();
        assert_eq!(files.prepare().status.code(), Some(1));
    })
    .await;
}

/// The install's flow on the server's side: the server starts, says it is ready, takes a wrong
/// and a right code, and its log holds neither code nor token, also at the level `debug`, where
/// sqlx logs each statement.
#[tokio::test]
async fn serve_with_a_database_is_ready_takes_the_code_and_logs_no_code_and_no_token() {
    with_database(async |database| {
        let files = Files::new(database, database.name(), "debug", None);
        let server = files.serve();
        let (address, before) = server.listening();

        let ready = get(&address, "/readyz");
        assert!(ready.starts_with("HTTP/1.1 200 OK\r\n"), "{ready}");
        assert_eq!(body(&ready), r#"{"status":"ready"}"#);
        assert_eq!(body(&get(&address, "/api/v1/status")), r#"{"claimed":false}"#);

        let code = printed_code(&files.setup_code());
        let shown = code.reveal();
        let wrong = format!("{}{}", shown.get(..8).unwrap(), if shown.ends_with('A') { "B" } else { "A" });
        let refused = claim(&address, &wrong.to_lowercase());
        assert!(refused.starts_with("HTTP/1.1 403 Forbidden\r\n"), "{refused}");
        assert!(body(&refused).starts_with(r#"{"error":{"code":"setup_code_wrong","#), "{refused}");
        let accepted = claim(&address, &shown);
        assert!(accepted.starts_with("HTTP/1.1 200 OK\r\n"), "{accepted}");
        assert_eq!(body(&accepted), r#"{"ticket_expires_in_seconds":1800}"#);
        let cookie = header(&accepted, "set-cookie");
        assert!(
            cookie.starts_with("observatory-claim=")
                && cookie.ends_with("; Max-Age=1800; Path=/; HttpOnly; SameSite=Strict"),
            "{cookie}"
        );
        let token =
            cookie.strip_prefix("observatory-claim=").and_then(|rest| rest.split(';').next()).unwrap().to_owned();

        server.signal("TERM");
        let ended = server.ended();
        assert_eq!(ended.status.code(), Some(0));
        assert_eq!(ended.stderr, "");
        let log = [before, ended.stdout].concat().join("\n");
        // The log holds the statements of the try, so it would show a value if one were there.
        assert!(log.contains("FOR UPDATE") && log.contains("INSERT INTO claim_ticket"), "{log}");
        for secret in
            [shown.clone(), shown.replace('-', ""), shown.to_lowercase().replace('-', ""), wrong.to_lowercase(), token]
        {
            assert!(!log.contains(secret.as_str()), "the log holds {secret}");
        }
    })
    .await;
}

/// `serve` connects only when a request needs the database, so it starts while the database
/// cannot be reached, as when its container is still starting, and `/readyz` says why.
#[tokio::test]
async fn serve_starts_while_the_database_cannot_be_reached_and_readyz_says_why() {
    with_database(async |database| {
        let files = Files::new(database, database.name(), "info", Some(closed_port()));
        let server = files.serve();
        let (address, _) = server.listening();
        assert!(get(&address, "/healthz").starts_with("HTTP/1.1 200 OK\r\n"));
        let readyz = get(&address, "/readyz");
        assert!(readyz.starts_with("HTTP/1.1 503 Service Unavailable\r\n"), "{readyz}");
        server.signal("TERM");
        let ended = server.ended();
        assert_eq!(ended.status.code(), Some(0));
        let warning = ended
            .lines()
            .into_iter()
            .find(|line| line.pointer("/message").and_then(Value::as_str) == Some("the server is not ready"))
            .expect("one line says why");
        let reason = warning.pointer("/reason").and_then(Value::as_str).unwrap_or_default();
        assert!(reason.contains("pool timed out"), "{reason}");
    })
    .await;
}

#[tokio::test]
async fn serve_with_a_password_file_it_cannot_use_ends_with_status_2() {
    with_database(async |database| {
        let files = Files::new(database, database.name(), "info", None);
        std::fs::write(files.app.path(), "").unwrap();
        let ended = files.serve().ended();
        assert_eq!(ended.status.code(), Some(2));
        assert_eq!(ended.stdout, Vec::<String>::new(), "the server never started its log");
        assert!(
            ended.stderr.starts_with("error: The password file ")
                && ended.stderr.ends_with(&format!(
                    "check password_file in [database] of the settings file {}.\n",
                    quoted(files.settings.path())
                )),
            "{}",
            ended.stderr
        );
    })
    .await;
}

/// After the stop signal `/readyz` answers 503. Only a connection that was open before the
/// signal can ask: the server takes no new ones, and it closes a connection that waits for
/// its next request. So the connection here has sent half a request to `/readyz`, and sends
/// the rest after the signal. It runs with a database, because only then is `/readyz` ready
/// before the signal. (It was in `tests/binary.rs` with `serve --local` until step C2.)
///
/// As in the test of the 8 seconds, the server must have read the half request before the
/// signal. If it has not, it closes the connection at once, nothing is proven, and the
/// test starts again.
///
/// The same run proves that more signals during the stop change nothing: the answer comes
/// after a second SIGTERM and a SIGINT, and the status is still 0.
#[tokio::test]
async fn readyz_answers_not_ready_on_a_connection_that_was_open_when_the_stop_began() {
    with_database(async |database| {
        let files = Files::new(database, database.name(), "info", None);
        let mut answered = false;
        for _attempt in 0..10 {
            let server = files.serve();
            let (address, _) = server.listening();
            let mut open = TcpStream::connect(&address).unwrap();
            open.set_read_timeout(Some(LIMIT)).unwrap();
            open.write_all(b"GET /readyz HTTP/1.1\r\nhost: test\r\n").unwrap();
            let ready = get(&address, "/readyz");
            assert!(ready.starts_with("HTTP/1.1 200 OK\r\n"), "{ready}");

            server.signal("TERM");
            wait_until_refused(&address);
            server.signal("TERM");
            server.signal("INT");

            // Both fail when the server has closed the connection already. The answer is then empty.
            drop(open.write_all(b"\r\n"));
            let mut answer = String::new();
            drop(open.read_to_string(&mut answer));
            let ended = server.ended();
            assert_eq!(ended.status.code(), Some(0), "a clean stop, also after three signals");
            assert_eq!(ended.stderr, "");
            if answer.is_empty() {
                // The server had not read the half request yet. Nothing is proven.
                assert_eq!(ended.messages(), ["request finished", "shutting down", "stopped"]);
                continue;
            }

            assert!(answer.starts_with("HTTP/1.1 503 Service Unavailable\r\n"), "{answer}");
            let id = header(&answer, "x-request-id");
            assert_eq!(body(&answer), format!("{{\"error\":{{\"code\":\"not_ready\",\"request_id\":\"{id}\"}}}}"));
            assert_eq!(header(&answer, "cache-control"), "no-store");
            assert_eq!(header(&answer, "connection"), "close", "the server closes the connection after this answer");
            // One `shutting down` line for three signals, and no warning: nothing was cut off.
            assert_eq!(ended.messages(), ["request finished", "shutting down", "request finished", "stopped"]);
            let lines = ended.lines();
            assert_eq!(lines.get(1).and_then(|line| line.pointer("/signal")).and_then(Value::as_str), Some("SIGTERM"));
            assert_eq!(lines.get(2).and_then(|line| line.pointer("/status")).and_then(Value::as_u64), Some(503));
            assert_eq!(
                lines.get(2).and_then(|line| line.pointer("/span/request_id")).and_then(Value::as_str),
                Some(id)
            );
            answered = true;
            break;
        }
        assert!(answered, "in 10 runs the server never read the half request before the signal");
    })
    .await;
}

/// A database that `admin prepare` made and `admin migrate` has not reached: `setup-code` names the
/// command that is missing, and `/readyz` of a server says the same (see `claim.rs`).
#[tokio::test]
async fn admin_setup_code_on_a_database_that_is_not_migrated_says_to_run_admin_migrate() {
    with_database(async |database| {
        let name = database.another_database();
        let files = Files::new(database, &name, "info", None);
        assert_done(&files.prepare());
        let refused = files.setup_code();
        assert_eq!(refused.status.code(), Some(1));
        assert_eq!(
            outputs(&refused),
            (
                String::new(),
                "error: The database has not had every migration of this program; run observatory-server admin migrate first, then run this command again.\n".to_owned()
            )
        );
    })
    .await;
}

/// A database that a newer program migrated: this program's `setup-code` and `migrate` refuse,
/// and say that the program is the older one.
#[tokio::test]
async fn a_database_that_a_newer_program_migrated_is_refused_by_setup_code_and_by_migrate() {
    with_database(async |database| {
        let files = Files::new(database, database.name(), "info", None);
        let mut owner = database.logged_in_as_owner().await;
        sqlx::Executor::execute(
            &mut owner,
            "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time)
             VALUES (9999, 'from a newer program', true, '\\x00', 1)",
        )
        .await
        .unwrap();
        let refused = files.setup_code();
        assert_eq!(refused.status.code(), Some(1));
        assert_eq!(
            outputs(&refused).1,
            "error: This program is older than the database, which a newer program migrated; run admin setup-code of that newer program.\n"
        );
        let refused = files.migrate();
        assert_eq!(refused.status.code(), Some(1));
        let sentence = outputs(&refused).1;
        assert!(sentence.ends_with("this program is older than the database, which a newer program migrated, so run admin migrate of that newer program.\n"), "{sentence}");
    })
    .await;
}

/// A password typed into `password_file`, and a connection URL with its password in `host`: the
/// commands refuse the settings, and no output shows the password.
#[tokio::test]
async fn a_password_in_the_settings_by_mistake_is_shown_nowhere() {
    with_database(async |database| {
        let secret = database.password_text(Role::App);
        let server = database.server();
        let settings = |name: &str, host: &str, password_file: &str| {
            TestFile::new(
                &format!("{}-{name}.toml", database.name().as_str()),
                format!(
                    "[server]\nlisten = \"127.0.0.1:0\"\npublic_address = \"http://localhost\"\n\n[log]\nlevel = \"debug\"\n\n[database]\nhost = \"{host}\"\nport = {}\npassword_file = \"{password_file}\"\n",
                    server.port()
                ),
            )
        };
        let typed = settings("typed", server.host(), &secret);
        let url = format!("observatory_app:{secret}@{}", server.host());
        let in_host = settings("in-host", &url, "/run/secrets/observatory_app_password");
        for file in [&typed, &in_host] {
            let refused = run(&["admin".as_ref(), "setup-code".as_ref(), "--config".as_ref(), file.path().as_os_str()]);
            assert_eq!(refused.status.code(), Some(2));
            let (stdout, stderr) = outputs(&refused);
            assert!(!stdout.contains(&secret) && !stderr.contains(&secret), "{stderr}");
            assert!(stderr.contains("not shown"), "{stderr}");
            let ended = Running::start(&["serve".as_ref(), "--config".as_ref(), file.path().as_os_str()]).ended();
            assert_eq!(ended.status.code(), Some(2));
            assert_eq!(ended.stdout, Vec::<String>::new(), "the server writes no line, the debug line of the settings neither");
            assert!(!ended.stderr.contains(&secret), "{}", ended.stderr);
        }
    })
    .await;
}
