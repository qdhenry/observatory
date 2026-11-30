//! The server on a real socket, inside the test process: the start, a request over TCP and
//! the stop.
//!
//! The stop comes from a channel here and not from a signal, and the time that open requests
//! get is the test's own. `tests/binary.rs` runs the built program with real signals.
//!
//! No HTTP client crate is needed. A test writes the request bytes to a `TcpStream`.

mod logs;

use std::future::Future;
use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::routing::get as on_get;
use observatory_server::VERSION;
use observatory_server::http::{AppState, Readiness, with_layers};
use observatory_server::server::{SHUTDOWN_GRACE, StopSignal, serve};
use observatory_server::settings::LogLevel;
use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Mutex, Notify, oneshot};
use tokio::task::{JoinHandle, yield_now};
use tokio::time::timeout;

use crate::logs::{Capture, at};

/// No step of a test takes this long unless the server is broken. It only ends a test that
/// would otherwise wait for ever.
const LIMIT: Duration = Duration::from_secs(10);

/// Each test holds this lock while its server runs.
///
/// A test asserts that the port of a stopped server refuses connections. The system could
/// give that same port to the server of another test in this file at that moment. With one
/// server at a time it cannot.
static ONE_SERVER_AT_A_TIME: Mutex<()> = Mutex::const_new(());

/// The server's own router, without a database: these tests are about the socket, the stop and
/// the layers, and the database tests run a server with a database.
fn router(readiness: Readiness) -> Router {
    observatory_server::http::router(AppState::without_database(readiness))
}

/// Waits for `step`, and fails the test if it does not finish within [`LIMIT`].
async fn within<F: Future>(step: F) -> F::Output {
    timeout(LIMIT, step).await.expect("the step finishes in time")
}

/// A server on a free port of this machine.
struct Running {
    address: SocketAddr,
    readiness: Readiness,
    stop: oneshot::Sender<StopSignal>,
    served: JoinHandle<io::Result<()>>,
}

impl Running {
    /// Starts a server for the routes that `app` makes. Open requests get `grace` to finish.
    async fn start(app: impl FnOnce(Readiness) -> Router, grace: Duration) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("a free port exists");
        let address = listener.local_addr().expect("the listener has an address");
        let readiness = Readiness::new();
        let (stop, stopped) = oneshot::channel();
        let stop_signal = async move { stopped.await.unwrap_or(StopSignal::Terminate) };
        let served = tokio::spawn(serve(listener, app(readiness.clone()), readiness.clone(), stop_signal, grace));
        Self { address, readiness, stop, served }
    }

    /// Sends the stop signal and waits until the stop has begun: the server is not ready
    /// and takes no new connections. Returns the task that ends when the server has stopped.
    async fn begin_stop(self, signal: StopSignal) -> JoinHandle<io::Result<()>> {
        self.stop.send(signal).expect("the server still waits for the stop");
        within(async {
            while self.readiness.is_ready() {
                yield_now().await;
            }
        })
        .await;
        within(async {
            while TcpStream::connect(self.address).await.is_ok() {
                yield_now().await;
            }
        })
        .await;
        self.served
    }
}

/// Waits until the server has stopped. `serve` must return `Ok`.
async fn stopped(served: JoinHandle<io::Result<()>>) {
    within(served).await.expect("the server task did not panic").expect("serve returns Ok after a stop");
}

/// Sends raw bytes and returns everything the server sends until the connection closes.
async fn exchange(address: SocketAddr, request: &[u8]) -> String {
    let mut stream = TcpStream::connect(address).await.expect("the server accepts the connection");
    stream.write_all(request).await.expect("the request is sent");
    let mut answer = Vec::new();
    // The server may reset a connection after it refused the request. What was read until
    // then is the answer, so the result of the read is not needed.
    let _closed_or_reset = within(stream.read_to_end(&mut answer)).await;
    String::from_utf8_lossy(&answer).into_owned()
}

/// A `GET` request that asks the server to close the connection after the answer.
fn get(path: &str) -> Vec<u8> {
    format!("GET {path} HTTP/1.1\r\nhost: test\r\nconnection: close\r\n\r\n").into_bytes()
}

/// The messages of the log lines, in order.
fn messages(lines: &[Value]) -> Vec<&str> {
    lines.iter().filter_map(|line| at(line, "/message").as_str()).collect()
}

/// One answer of the server over TCP, taken apart.
struct Reply {
    status_line: String,
    headers: Vec<(String, String)>,
    body: String,
}

impl Reply {
    /// Every value of the header with this name, in order.
    fn all(&self, name: &str) -> Vec<&str> {
        self.headers.iter().filter(|(header, _)| header == name).map(|(_, value)| value.as_str()).collect()
    }

    /// The one value of the header. A header that is missing, or there twice, gives the empty text.
    fn header(&self, name: &str) -> &str {
        match self.all(name).as_slice() {
            [value] => value,
            _ => "",
        }
    }
}

/// Takes apart every answer that came over one connection. Each answer gives the length of
/// its body in `content-length`. The answer to `HEAD` gives a length and has no body, so it
/// can only be read as the last answer of a connection.
fn replies(text: &str) -> Vec<Reply> {
    let mut replies = Vec::new();
    let mut rest = text;
    while let Some((head, after)) = rest.split_once("\r\n\r\n") {
        let mut lines = head.split("\r\n");
        let status_line = lines.next().unwrap_or_default().to_owned();
        let headers: Vec<(String, String)> = lines
            .filter_map(|line| line.split_once(": "))
            .map(|(name, value)| (name.to_owned(), value.to_owned()))
            .collect();
        let length = headers
            .iter()
            .find(|(name, _)| name == "content-length")
            .and_then(|(_, value)| value.parse::<usize>().ok())
            .unwrap_or_default();
        let (body, next) = after.split_at_checked(length).unwrap_or((after, ""));
        replies.push(Reply { status_line, headers, body: body.to_owned() });
        rest = next;
    }
    replies
}

/// The one answer that came over a connection.
fn reply(text: &str) -> Reply {
    let mut replies = replies(text);
    assert_eq!(replies.len(), 1, "the server sent one answer: {text}");
    replies.pop().expect("the list has one answer")
}

/// Asserts that the reply is the error answer for `code`, whole: the status line, the
/// headers, and every byte of the body with the id of the `x-request-id` header in it.
fn assert_error_reply(reply: &Reply, status_line: &str, code: &str) {
    assert_eq!(reply.status_line, status_line);
    assert_eq!(reply.header("content-type"), "application/json");
    assert_eq!(reply.header("cache-control"), "no-store");
    let id = reply.header("x-request-id");
    assert_eq!(id.len(), 36, "the answer has one request id, and the server made it: {id}");
    assert_eq!(reply.body, format!(r#"{{"error":{{"code":"{code}","request_id":"{id}"}}}}"#));
}

/// The lines of the log that say a request finished.
fn finished(lines: &[Value]) -> Vec<&Value> {
    lines.iter().filter(|line| at(line, "/message") == "request finished").collect()
}

/// Routes with one address, `/held`, whose handler tells `entered` that it runs and then
/// waits for `release`.
fn held_route(entered: &Arc<Notify>, release: &Arc<Notify>) -> Router {
    let (entered, release) = (Arc::clone(entered), Arc::clone(release));
    with_layers(Router::new().route(
        "/held",
        on_get(move || {
            let (entered, release) = (Arc::clone(&entered), Arc::clone(&release));
            async move {
                entered.notify_one();
                release.notified().await;
                "released"
            }
        }),
    ))
}

#[tokio::test]
async fn it_answers_over_tcp_and_stops_on_the_signal() {
    let _one_at_a_time = ONE_SERVER_AT_A_TIME.lock().await;
    let (capture, _guard) = Capture::start(LogLevel::Info);
    let running = Running::start(router, SHUTDOWN_GRACE).await;
    let address = running.address;

    let answer = exchange(address, &get("/healthz")).await;
    assert!(answer.starts_with("HTTP/1.1 200 OK\r\n"), "{answer}");
    assert!(answer.ends_with("\r\n\r\n{\"status\":\"ok\"}"), "{answer}");

    // The first line says where the server really listens, and its version.
    let logs = capture.lines();
    assert_eq!(messages(&logs), ["listening", "request finished"]);
    assert_eq!(at(logs.first().unwrap(), "/address"), address.to_string().as_str());
    assert_eq!(at(logs.first().unwrap(), "/version"), VERSION);
    let id = at(logs.last().unwrap(), "/span/request_id").as_str().unwrap();
    assert!(answer.contains(&format!("\r\nx-request-id: {id}\r\n")), "{answer}");

    let answer = exchange(address, &get("/nope")).await;
    assert!(answer.starts_with("HTTP/1.1 404 Not Found\r\n"), "{answer}");
    let logs = capture.lines();
    let id = at(logs.last().unwrap(), "/span/request_id").as_str().unwrap();
    assert!(
        answer.ends_with(&format!("\r\n\r\n{{\"error\":{{\"code\":\"not_found\",\"request_id\":\"{id}\"}}}}")),
        "{answer}"
    );

    // A connection that is open and has sent nothing does not hold the stop back.
    let idle = TcpStream::connect(address).await.unwrap();

    stopped(running.begin_stop(StopSignal::Interrupt).await).await;
    let logs = capture.lines();
    assert_eq!(messages(&logs), ["listening", "request finished", "request finished", "shutting down", "stopped"]);
    assert_eq!(at(logs.get(3).unwrap(), "/signal"), "SIGINT");
    assert!(logs.iter().all(|line| at(line, "/level") == "INFO"), "no warning: nothing was cut off");
    drop(idle);
}

#[tokio::test]
async fn a_request_that_is_open_when_the_stop_begins_may_finish() {
    let _one_at_a_time = ONE_SERVER_AT_A_TIME.lock().await;
    let (capture, _guard) = Capture::start(LogLevel::Info);
    let (entered, release) = (Arc::new(Notify::new()), Arc::new(Notify::new()));
    let running = Running::start(|_| held_route(&entered, &release), SHUTDOWN_GRACE).await;

    let mut client = TcpStream::connect(running.address).await.unwrap();
    client.write_all(&get("/held")).await.unwrap();
    within(entered.notified()).await;

    // The stop begins while the handler still waits. `begin_stop` proves that the server
    // takes no new connections by then.
    let served = running.begin_stop(StopSignal::Terminate).await;
    assert_eq!(messages(&capture.lines()), ["listening", "shutting down"]);
    assert!(!served.is_finished(), "the server waits for the open request");

    release.notify_one();
    let mut answer = String::new();
    within(client.read_to_string(&mut answer)).await.unwrap();
    assert!(answer.starts_with("HTTP/1.1 200 OK\r\n"), "{answer}");
    assert!(answer.ends_with("\r\n\r\nreleased"), "{answer}");

    stopped(served).await;
    let logs = capture.lines();
    assert_eq!(messages(&logs), ["listening", "shutting down", "request finished", "stopped"]);
    assert_eq!(at(logs.get(1).unwrap(), "/signal"), "SIGTERM");
    assert!(logs.iter().all(|line| at(line, "/level") == "INFO"), "no warning: nothing was cut off");
}

#[tokio::test]
async fn a_request_that_does_not_finish_in_time_is_cut_off() {
    let _one_at_a_time = ONE_SERVER_AT_A_TIME.lock().await;
    let (capture, _guard) = Capture::start(LogLevel::Info);
    let (entered, never_released) = (Arc::new(Notify::new()), Arc::new(Notify::new()));
    let grace = Duration::from_millis(100);
    let running = Running::start(|_| held_route(&entered, &never_released), grace).await;

    let mut client = TcpStream::connect(running.address).await.unwrap();
    client.write_all(&get("/held")).await.unwrap();
    within(entered.notified()).await;

    // Without the limit, `serve` would wait for this request without an end.
    stopped(running.begin_stop(StopSignal::Terminate).await).await;

    let logs = capture.lines();
    assert_eq!(
        messages(&logs),
        [
            "listening",
            "shutting down",
            "requests were still open when the time to finish ran out; they are cut off",
            "stopped"
        ]
    );
    assert_eq!(at(logs.get(2).unwrap(), "/level"), "WARN");
    assert_eq!(at(logs.get(2).unwrap(), "/waited_ms"), 100);
}

/// The HTTP library answers these itself. The answer has no body and no request id, the
/// router and its layers never run, and no log line is written. The module documentation
/// of `http` says so, and this test holds it to that.
#[tokio::test]
async fn the_http_library_answers_a_request_that_is_not_http_by_itself() {
    let _one_at_a_time = ONE_SERVER_AT_A_TIME.lock().await;
    let (capture, _guard) = Capture::start(LogLevel::Info);
    let running = Running::start(router, SHUTDOWN_GRACE).await;
    let address = running.address;

    let many_headers = format!("GET /healthz HTTP/1.1\r\nhost: test\r\n{}\r\n", "x-a: b\r\n".repeat(101));
    let long_address = format!("GET /{} HTTP/1.1\r\nhost: test\r\n\r\n", "a".repeat(70_000));
    let cases: [(&[u8], &str); 5] = [
        (b"this is not http\r\n\r\n", "400 Bad Request"),
        (b"GET /healthz HTTP/9.9\r\nhost: test\r\n\r\n", "400 Bad Request"),
        (b"GET /healthz HTTP/1.1\r\nhost test\r\n\r\n", "400 Bad Request"),
        (many_headers.as_bytes(), "431 Request Header Fields Too Large"),
        (long_address.as_bytes(), "414 URI Too Long"),
    ];
    for (request, status) in cases {
        let answer = exchange(address, request).await;
        let (head, body) = answer.split_once("\r\n\r\n").unwrap();
        assert!(head.starts_with(&format!("HTTP/1.1 {status}\r\n")), "{answer}");
        assert!(!head.contains("x-request-id"), "{answer}");
        assert_eq!(body, "");
    }
    assert_eq!(messages(&capture.lines()), ["listening"], "no log line for any of them");

    // The server still answers afterwards.
    let answer = exchange(address, &get("/healthz")).await;
    assert!(answer.starts_with("HTTP/1.1 200 OK\r\n"), "{answer}");

    stopped(running.begin_stop(StopSignal::Terminate).await).await;
}

/// The tests in `tests/http.rs` call the router in memory. Here the same answers come
/// through the HTTP library, for the forms of request that it lets through.
#[tokio::test]
async fn every_form_of_request_that_reaches_the_router_gets_the_one_error_body() {
    let _one_at_a_time = ONE_SERVER_AT_A_TIME.lock().await;
    let (capture, _guard) = Capture::start(LogLevel::Info);
    let running = Running::start(router, SHUTDOWN_GRACE).await;
    let address = running.address;

    let not_found = ("HTTP/1.1 404 Not Found", "not_found");
    let wrong_method = ("HTTP/1.1 405 Method Not Allowed", "method_not_allowed");
    let cases: [(&[u8], (&str, &str)); 15] = [
        // HTTP/1.0 has no `host` header and closes the connection by itself.
        (b"GET /nope HTTP/1.0\r\n\r\n", ("HTTP/1.0 404 Not Found", "not_found")),
        (
            b"PUT /readyz HTTP/1.0\r\ncontent-length: 0\r\n\r\n",
            ("HTTP/1.0 405 Method Not Allowed", "method_not_allowed"),
        ),
        // HTTP/1.1 without the `host` header.
        (b"GET /nope HTTP/1.1\r\nconnection: close\r\n\r\n", not_found),
        // A body on GET, a body in chunks, a body with both ways to give its length, and a
        // body that the client holds back until the server says `100 Continue`.
        (b"GET /nope HTTP/1.1\r\nhost: test\r\nconnection: close\r\ncontent-length: 5\r\n\r\nhello", not_found),
        (
            b"POST /nope HTTP/1.1\r\nhost: test\r\nconnection: close\r\ntransfer-encoding: chunked\r\n\r\n5\r\nhello\r\n0\r\n\r\n",
            not_found,
        ),
        (
            b"POST /healthz HTTP/1.1\r\nhost: test\r\nconnection: close\r\ntransfer-encoding: chunked\r\ncontent-length: 5\r\n\r\n5\r\nhello\r\n0\r\n\r\n",
            wrong_method,
        ),
        (
            b"POST /readyz HTTP/1.1\r\nhost: test\r\nconnection: close\r\nexpect: 100-continue\r\ncontent-length: 5\r\n\r\n",
            wrong_method,
        ),
        // The methods that mean something to a proxy, and one that means nothing to anybody.
        (b"OPTIONS * HTTP/1.1\r\nhost: test\r\nconnection: close\r\n\r\n", not_found),
        (b"OPTIONS /healthz HTTP/1.1\r\nhost: test\r\nconnection: close\r\n\r\n", wrong_method),
        (b"TRACE /healthz HTTP/1.1\r\nhost: test\r\nconnection: close\r\n\r\n", wrong_method),
        (b"CONNECT example.test:443 HTTP/1.1\r\nhost: example.test:443\r\nconnection: close\r\n\r\n", not_found),
        (b"BREW /nope HTTP/1.1\r\nhost: test\r\nconnection: close\r\n\r\n", not_found),
        // An address with its scheme and host, as a client sends it to a proxy.
        (b"GET http://example.test/nope HTTP/1.1\r\nhost: test\r\nconnection: close\r\n\r\n", not_found),
        // Two slashes, and a letter above ASCII.
        (b"GET //healthz HTTP/1.1\r\nhost: test\r\nconnection: close\r\n\r\n", not_found),
        (b"GET /\xc3\xa9 HTTP/1.1\r\nhost: test\r\nconnection: close\r\n\r\n", not_found),
    ];
    for (request, (status_line, code)) in cases {
        let answer = exchange(address, request).await;
        assert_error_reply(&reply(&answer), status_line, code);
    }
    assert_eq!(finished(&capture.lines()).len(), cases.len(), "one log line for each request");

    stopped(running.begin_stop(StopSignal::Terminate).await).await;
}

#[tokio::test]
async fn requests_sent_at_once_on_one_connection_are_answered_in_order_each_with_its_own_id() {
    let _one_at_a_time = ONE_SERVER_AT_A_TIME.lock().await;
    let (capture, _guard) = Capture::start(LogLevel::Info);
    let running = Running::start(router, SHUTDOWN_GRACE).await;

    let three_requests = b"GET /nope HTTP/1.1\r\nhost: test\r\n\r\n\
        POST /healthz HTTP/1.1\r\nhost: test\r\ncontent-length: 0\r\n\r\n\
        HEAD /nope HTTP/1.1\r\nhost: test\r\nconnection: close\r\n\r\n";
    let answer = exchange(running.address, three_requests).await;
    let replies = replies(&answer);
    assert_eq!(replies.len(), 3, "{answer}");
    let (first, second, third) = (replies.first().unwrap(), replies.get(1).unwrap(), replies.get(2).unwrap());

    assert_error_reply(first, "HTTP/1.1 404 Not Found", "not_found");
    assert_error_reply(second, "HTTP/1.1 405 Method Not Allowed", "method_not_allowed");
    assert_eq!(second.header("allow"), "GET,HEAD");
    // The answer to HEAD has the headers of the error answer to GET, and no body.
    assert_eq!(third.status_line, "HTTP/1.1 404 Not Found");
    assert_eq!(third.header("content-type"), "application/json");
    assert_eq!(third.header("cache-control"), "no-store");
    assert_eq!(third.header("content-length"), first.header("content-length"));
    assert_eq!(third.body, "");

    // Three ids, and the log has them in the same order.
    let ids = [first.header("x-request-id"), second.header("x-request-id"), third.header("x-request-id")];
    assert_eq!(ids.map(str::len), [36, 36, 36], "{ids:?}");
    assert!(first.header("x-request-id") != second.header("x-request-id"), "{ids:?}");
    assert!(second.header("x-request-id") != third.header("x-request-id"), "{ids:?}");
    assert!(first.header("x-request-id") != third.header("x-request-id"), "{ids:?}");
    let logs = capture.lines();
    let logged: Vec<(&str, &str)> = finished(&logs)
        .into_iter()
        .map(|line| {
            (
                at(line, "/span/method").as_str().unwrap_or_default(),
                at(line, "/span/request_id").as_str().unwrap_or_default(),
            )
        })
        .collect();
    let (first_id, second_id, third_id) = (ids.first().unwrap(), ids.get(1).unwrap(), ids.get(2).unwrap());
    assert_eq!(logged, [("GET", *first_id), ("POST", *second_id), ("HEAD", *third_id)]);

    stopped(running.begin_stop(StopSignal::Terminate).await).await;
}

/// Later steps send setup codes and tokens in the query string, in headers and in bodies.
/// Over a real connection, with the loudest log level, none of it reaches the log, and the
/// caller's request id reaches neither the log nor the answer, however its header is spelled.
#[tokio::test]
async fn the_log_and_the_answer_hold_nothing_that_the_caller_sent_except_the_path() {
    let _one_at_a_time = ONE_SERVER_AT_A_TIME.lock().await;
    let (capture, _guard) = Capture::start(LogLevel::Trace);
    let running = Running::start(router, SHUTDOWN_GRACE).await;

    let requests: [(&[u8], &str, &str); 2] = [
        (
            b"GET http://user:secret-in-the-address@example.test/healthz?token=secret-in-the-query HTTP/1.1\r\n\
              host: secret-in-the-host.test\r\n\
              X-Request-ID: secret-id-1\r\n\
              x-request-id: secret-id-2\r\n\
              X-REQUEST-ID: secret-id-3\r\n\
              authorization: Bearer secret-in-a-header\r\n\
              connection: close\r\n\r\n",
            "HTTP/1.1 200 OK",
            "/healthz",
        ),
        (
            b"POST /nope?setup_code=secret-in-the-query HTTP/1.1\r\n\
              host: test\r\n\
              cookie: session=secret-in-a-cookie\r\n\
              x-request-id: secret-id-4\r\n\
              content-type: application/json\r\n\
              content-length: 29\r\n\
              connection: close\r\n\r\n\
              {\"code\":\"secret-in-the-body\"}",
            "HTTP/1.1 404 Not Found",
            "/nope",
        ),
    ];
    for (request, status_line, path) in requests {
        let answer = exchange(running.address, request).await;
        let reply = reply(&answer);
        assert_eq!(reply.status_line, status_line);
        assert_eq!(reply.all("x-request-id").len(), 1, "{answer}");
        assert!(!answer.contains("secret"), "{answer}");

        let logs = capture.lines();
        let line = finished(&logs).pop().unwrap();
        assert_eq!(at(line, "/span/path"), path);
        assert_eq!(at(line, "/span/request_id"), reply.header("x-request-id"));
    }
    for line in capture.lines() {
        let line = line.to_string();
        assert!(!line.contains("secret") && !line.contains("example.test") && !line.contains('?'), "{line}");
    }

    stopped(running.begin_stop(StopSignal::Terminate).await).await;
}

/// The two limits of the HTTP library that the module documentation of `http` gives in
/// numbers, each from both sides: the last request that reaches the router, and the first
/// that the library answers by itself.
#[tokio::test]
async fn the_http_library_takes_100_headers_and_an_address_of_65534_bytes_and_no_more() {
    let _one_at_a_time = ONE_SERVER_AT_A_TIME.lock().await;
    let (capture, _guard) = Capture::start(LogLevel::Info);
    let running = Running::start(router, SHUTDOWN_GRACE).await;
    let address = running.address;

    // `connection` is one of the headers.
    let with_headers = |count: usize| {
        format!("GET /nope HTTP/1.1\r\n{}connection: close\r\n\r\n", "x-a: b\r\n".repeat(count.saturating_sub(1)))
    };
    // The slash is one of the bytes.
    let with_address = |length: usize| {
        format!("GET /{} HTTP/1.1\r\nhost: test\r\nconnection: close\r\n\r\n", "a".repeat(length.saturating_sub(1)))
    };

    for within_the_limit in [with_headers(100), with_address(65_534)] {
        let answer = exchange(address, within_the_limit.as_bytes()).await;
        assert_error_reply(&reply(&answer), "HTTP/1.1 404 Not Found", "not_found");
    }
    let over_the_limit = [
        (with_headers(101), "HTTP/1.1 431 Request Header Fields Too Large"),
        (with_address(65_535), "HTTP/1.1 414 URI Too Long"),
    ];
    for (request, status_line) in over_the_limit {
        let answer = exchange(address, request.as_bytes()).await;
        let reply = reply(&answer);
        assert_eq!((reply.status_line.as_str(), reply.body.as_str()), (status_line, ""));
        assert_eq!(reply.all("x-request-id"), Vec::<&str>::new(), "{}", reply.status_line);
    }
    assert_eq!(messages(&capture.lines()), ["listening", "request finished", "request finished"]);

    stopped(running.begin_stop(StopSignal::Terminate).await).await;
}

/// The module documentation of `http` has a table of the requests that the HTTP library
/// answers by itself, with an empty body, no request id and no log line. This test sends
/// the kinds that the test of the request line above does not: a header the library cannot
/// read, a body length it cannot use, and an address it cannot read. It also sends the
/// opening of HTTP/2, which gets no answer at all. The test holds the library to the table.
#[tokio::test]
async fn the_http_library_also_answers_a_bad_header_and_a_bad_body_length_by_itself() {
    let _one_at_a_time = ONE_SERVER_AT_A_TIME.lock().await;
    let (capture, _guard) = Capture::start(LogLevel::Info);
    let running = Running::start(router, SHUTDOWN_GRACE).await;
    let address = running.address;

    let cases: [&[u8]; 8] = [
        // A control character in a header's value, and a header that goes on in the next line.
        b"GET /healthz HTTP/1.1\r\nhost: test\r\nx-a: a\x01b\r\n\r\n",
        b"GET /healthz HTTP/1.1\r\nhost: test\r\nx-a: a\r\n b\r\n\r\n",
        // A body length that is no number, two lengths that differ, and a length below zero.
        b"POST /healthz HTTP/1.1\r\nhost: test\r\ncontent-length: five\r\n\r\n",
        b"POST /healthz HTTP/1.1\r\nhost: test\r\ncontent-length: 5\r\ncontent-length: 6\r\n\r\nhello!",
        b"POST /healthz HTTP/1.1\r\nhost: test\r\ncontent-length: -1\r\n\r\n",
        // A body whose encoding does not end in chunks.
        b"POST /healthz HTTP/1.1\r\nhost: test\r\ntransfer-encoding: gzip\r\n\r\n",
        // An address with a space in it, and an address that is not UTF-8.
        b"GET /a b HTTP/1.1\r\nhost: test\r\n\r\n",
        b"GET /\xff\xfe HTTP/1.1\r\nhost: test\r\n\r\n",
    ];
    for request in cases {
        let answer = exchange(address, request).await;
        let (head, body) = answer.split_once("\r\n\r\n").unwrap();
        assert!(head.starts_with("HTTP/1.1 400 Bad Request\r\n"), "{answer}");
        assert!(!head.contains("x-request-id"), "{answer}");
        assert_eq!(body, "");
    }
    // The opening of HTTP/2: the server closes the connection and sends nothing.
    assert_eq!(exchange(address, b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n").await, "");
    assert_eq!(messages(&capture.lines()), ["listening"], "no log line for any of them");

    // The server still answers afterwards.
    let answer = exchange(address, &get("/healthz")).await;
    assert!(answer.starts_with("HTTP/1.1 200 OK\r\n"), "{answer}");

    stopped(running.begin_stop(StopSignal::Terminate).await).await;
}
