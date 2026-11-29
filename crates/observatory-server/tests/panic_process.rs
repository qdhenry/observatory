//! A panic in a process that logs as the server does: one JSON line on standard output, and
//! nothing on standard error.
//!
//! `tests/panic.rs` reads the line of a panic through a capture on one thread. It cannot
//! see standard error, and it does not start the logs the way the program does, with
//! `logging::init`, which is for a whole process. The built program has no route that
//! panics. So this file starts its own test program a second time, as a child, and reads
//! the two streams of the child.
//!
//! The child runs one test of this file, `in_the_child_a_handler_panics`, which does its
//! work only when the variable [`IN_THE_CHILD`] is set. In an ordinary run that test does
//! nothing, so the panic hook of the test program stays as it is.
//!
//! A second child, `in_the_child_a_handler_panics_while_nobody_reads_the_log`, panics after
//! it has filled the pipe to a reader that does not read. A panic becomes a log line, so a
//! log that waited for its reader would hold the answer to that request back.

use std::env;
use std::io::{BufRead, BufReader, Read};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::routing::get as on_get;
use observatory_server::http::with_layers;
use observatory_server::logging;
use observatory_server::settings::LogLevel;
use serde_json::Value;
use tower::ServiceExt;

/// The environment variable that tells the test program that it is the child.
const IN_THE_CHILD: &str = "OBSERVATORY_TEST_PANICS_IN_THE_CHILD";

/// The name of the test that the child runs.
const CHILD_TEST: &str = "in_the_child_a_handler_panics";

/// The name of the test that the child runs when nobody reads its log.
const CHILD_TEST_NOBODY_READS: &str = "in_the_child_a_handler_panics_while_nobody_reads_the_log";

/// The value of [`IN_THE_CHILD`] for the child whose log nobody reads.
const NOBODY_READS: &str = "nobody reads";

/// What that child writes on standard error once the request that panicked has its answer.
const ANSWERED: &str = "the request that panicked has its answer";

/// How long the parent waits for [`ANSWERED`]. A working log takes some milliseconds; the
/// fault under test is that the answer never comes.
const PATIENCE: Duration = Duration::from_secs(10);

#[expect(clippy::panic, reason = "the handler must panic: the test proves what the process writes")]
async fn panics() -> StatusCode {
    panic!("the handler panics\non purpose")
}

/// The text at a JSON pointer such as `/span/request_id`, or the empty text.
fn text<'value>(value: &'value Value, pointer: &str) -> &'value str {
    value.pointer(pointer).and_then(Value::as_str).unwrap_or_default()
}

#[tokio::test]
async fn in_the_child_a_handler_panics() {
    if env::var_os(IN_THE_CHILD).is_none() {
        return;
    }
    logging::init(LogLevel::Info).unwrap();
    let app = with_layers(Router::new().route("/panic", on_get(panics)));
    let request = Request::builder().uri("/panic?token=secret").body(Body::empty()).unwrap();
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
}

#[test]
fn a_panic_is_one_json_line_on_standard_output_and_nothing_on_standard_error() {
    let child = Command::new(env::current_exe().unwrap())
        .args(["--exact", CHILD_TEST, "--nocapture"])
        .env(IN_THE_CHILD, "1")
        .output()
        .unwrap();
    let stdout = String::from_utf8(child.stdout).unwrap();
    let stderr = String::from_utf8(child.stderr).unwrap();
    assert!(child.status.success(), "the child failed.\nstandard output: {stdout}\nstandard error: {stderr}");

    // The standard panic hook would write "thread ... panicked at ..." here.
    assert_eq!(stderr, "", "nothing of the panic is on standard error");

    // The test program writes lines of its own around the log lines, and may write the
    // name of the test in front of the first one. A log line starts at its timestamp.
    let start = "{\"timestamp\"";
    let lines: Vec<Value> = stdout
        .lines()
        .filter_map(|line| line.find(start).and_then(|index| line.get(index..)))
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(lines.len(), 2, "one line for the panic and one for the finished request: {stdout}");
    let (panicked, finished) = (lines.first().unwrap(), lines.get(1).unwrap());

    assert_eq!(text(panicked, "/level"), "ERROR");
    assert_eq!(text(panicked, "/message"), "the server panicked");
    // The line break in the message of the panic is inside the JSON text, not in the output.
    assert_eq!(text(panicked, "/panic"), "the handler panics\non purpose");
    assert!(text(panicked, "/location").contains("panic_process.rs:"), "{panicked}");
    assert_eq!(text(panicked, "/span/path"), "/panic");

    assert_eq!(text(finished, "/message"), "request finished");
    assert_eq!(finished.pointer("/status").and_then(Value::as_u64), Some(500));
    assert_eq!(text(finished, "/span/request_id").len(), 36);
    assert_eq!(text(finished, "/span/request_id"), text(panicked, "/span/request_id"));
    assert!(!stdout.contains("secret"), "the query string is not logged: {stdout}");
}

#[tokio::test]
async fn in_the_child_a_handler_panics_while_nobody_reads_the_log() {
    if env::var_os(IN_THE_CHILD).is_none_or(|value| value != NOBODY_READS) {
        return;
    }
    let _log = logging::init(LogLevel::Info).unwrap();
    let app = with_layers(Router::new().route("/panic", on_get(panics)));

    // The log line of each of these requests has over 2,000 bytes. 1,500 lines are more than
    // the largest pipe and the queue behind it hold together, so by the end the pipe is
    // full, the queue is full, and lines are dropped.
    let long_path = format!("/{}", "a".repeat(2_000));
    for _ in 0..1_500 {
        let request = Request::builder().uri(long_path.as_str()).body(Body::empty()).unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    let request = Request::builder().uri("/panic").body(Body::empty()).unwrap();
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    eprintln!("{ANSWERED}");
}

/// The parent does not read the child's standard output until the child has said, on
/// standard error, that the request that panicked has its answer. Then it reads, because
/// the test program itself writes its result to standard output before it ends.
#[test]
fn a_request_that_panics_is_answered_while_nobody_reads_the_log() {
    let mut child = Command::new(env::current_exe().unwrap())
        .args(["--exact", CHILD_TEST_NOBODY_READS, "--nocapture"])
        .env(IN_THE_CHILD, NOBODY_READS)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut unread = child.stdout.take().unwrap();
    let errors = child.stderr.take().unwrap();

    // A thread reads standard error, so that the wait for the child's word has an end.
    let (send, said) = mpsc::channel();
    let listener = thread::spawn(move || {
        for line in BufReader::new(errors).lines().map_while(Result::ok) {
            if send.send(line).is_err() {
                break;
            }
        }
    });
    let answered = loop {
        match said.recv_timeout(PATIENCE) {
            Ok(line) if line == ANSWERED => break true,
            Ok(_another_line) => {}
            Err(_silent_or_ended) => break false,
        }
    };
    if !answered {
        // The child is stuck. It must not outlive the test.
        drop(child.kill());
    }
    let mut log = Vec::new();
    unread.read_to_end(&mut log).unwrap();
    let status = child.wait().unwrap();
    listener.join().unwrap();

    assert!(answered, "the request that panicked had no answer after {PATIENCE:?}, while nobody read the log");
    assert!(status.success(), "the child failed: {status}");
    // The reader came back only at the end, so the lines that did not fit are gone. Every
    // line that was kept is whole. The child may end while the last line is being written,
    // so what follows the last line break is not looked at.
    let log = String::from_utf8_lossy(&log);
    let whole_lines = log.rsplit_once('\n').map_or("", |(whole_lines, _cut_off)| whole_lines);
    let start = "{\"timestamp\"";
    let kept: Vec<&str> =
        whole_lines.lines().filter_map(|line| line.find(start).and_then(|index| line.get(index..))).collect();
    assert!(!kept.is_empty(), "the lines written before the pipe was full are there");
    for line in kept {
        let line: Value = serde_json::from_str(line).unwrap();
        assert_ne!(text(&line, "/message"), "", "{line}");
    }
}
