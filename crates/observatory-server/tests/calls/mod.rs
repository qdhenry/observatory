//! One request to a router in memory, and what came back. Shared by the test files that
//! call the router without a socket.
//!
//! Like `logs`, every test file that says `mod calls;` compiles its own copy, so the module
//! holds only what all of them use. It needs `mod logs;` beside it.

use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Method, Request, StatusCode};
use observatory_server::error::ApiError;
use observatory_server::settings::LogLevel;
use serde_json::Value;
use tower::ServiceExt;

use crate::logs::{Capture, at};

/// What one request produced: the answer, and the log lines written while it ran.
pub(crate) struct Answer {
    pub(crate) status: StatusCode,
    pub(crate) headers: HeaderMap,
    pub(crate) body: String,
    pub(crate) logs: Vec<Value>,
}

impl Answer {
    /// The one value of a header. Two values of the same header fail the test.
    pub(crate) fn header(&self, name: &str) -> Option<&str> {
        let mut values = self.headers.get_all(name).iter();
        let first = values.next()?;
        assert!(values.next().is_none(), "the answer has the header {name} more than once");
        Some(first.to_str().expect("the header is text"))
    }

    /// The request id of the answer's `x-request-id` header. It must be there, once, and
    /// have the form of a UUID: the server makes it, and never takes the caller's.
    pub(crate) fn request_id(&self) -> &str {
        let id = self.header("x-request-id").expect("the answer has a request id");
        let has_uuid_form = id.len() == 36
            && id.char_indices().all(|(index, letter)| match index {
                8 | 13 | 18 | 23 => letter == '-',
                _ => letter.is_ascii_hexdigit(),
            });
        assert!(has_uuid_form, "the request id is a UUID: {id}");
        id
    }

    /// The value at a JSON pointer such as `/span/path` in log line `index`, or null.
    pub(crate) fn log(&self, index: usize, pointer: &str) -> &Value {
        self.logs.get(index).map_or(&Value::Null, |line| at(line, pointer))
    }
}

/// Sends one request to `app` in memory, with the logs captured at `level`.
pub(crate) async fn call_at(level: LogLevel, app: Router, request: Request<Body>) -> Answer {
    let (capture, _guard) = Capture::start(level);
    let response = app.oneshot(request).await.expect("the router cannot fail");
    let (head, body) = response.into_parts();
    let body = axum::body::to_bytes(body, 64 * 1024).await.expect("the body is short");
    let body = String::from_utf8(body.to_vec()).expect("the body is UTF-8");
    Answer { status: head.status, headers: head.headers, body, logs: capture.lines() }
}

/// Sends one request to `app` in memory, with the logs captured at the default level.
pub(crate) async fn call(app: Router, request: Request<Body>) -> Answer {
    call_at(LogLevel::Info, app, request).await
}

/// A request with no body.
pub(crate) fn request(method: Method, path: &str) -> Request<Body> {
    Request::builder().method(method).uri(path).body(Body::empty()).expect("the request is valid")
}

/// A `GET` request.
pub(crate) fn get(path: &str) -> Request<Body> {
    request(Method::GET, path)
}

/// Asserts that the answer is the error answer for `error`, whole: the status, the headers
/// and every byte of the body. Asserts too that the header, the body and every log line of
/// the request carry the same request id, and that the last log line reports the status.
pub(crate) fn assert_error(answer: &Answer, error: ApiError) {
    let id = answer.request_id();
    assert_eq!(answer.status, error.status());
    assert_eq!(answer.header("content-type"), Some("application/json"));
    assert_eq!(answer.header("cache-control"), Some("no-store"));
    assert_eq!(answer.body, format!(r#"{{"error":{{"code":"{}","request_id":"{id}"}}}}"#, error.code()));

    for line in &answer.logs {
        assert_eq!(at(line, "/span/request_id"), id, "{line}");
    }
    let last = answer.logs.last().expect("the request wrote a log line");
    assert_eq!(at(last, "/message"), "request finished");
    assert_eq!(at(last, "/status"), error.status().as_u16());
}
