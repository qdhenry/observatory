//! A handler that panics: the answer, and the panic as one log line.
//!
//! This file holds one test, and it must stay that way. The test replaces the panic hook of
//! the whole process, as the server does. In a file with other tests, the hook would take
//! the message of their failed assertions out of the test output.

mod calls;
mod logs;

use std::panic;

use axum::Router;
use axum::http::StatusCode;
use axum::routing::get as on_get;
use observatory_server::error::ApiError;
use observatory_server::http::with_layers;
use observatory_server::logging::log_panics;

use crate::calls::{assert_error, call, get};

#[expect(clippy::panic, reason = "the handler must panic: the test proves the answer and the log line")]
async fn panics() -> StatusCode {
    panic!("the handler panics on purpose")
}

#[tokio::test]
async fn a_panic_is_an_internal_error_and_one_log_line_with_its_message_and_its_place() {
    let app = with_layers(Router::new().route("/panic", on_get(panics)).route("/fine", on_get(|| async { "fine" })));

    let standard_hook = panic::take_hook();
    log_panics();
    let answer = call(app.clone(), get("/panic")).await;
    // From here on a failed assertion prints its message again.
    panic::set_hook(standard_hook);

    // `assert_error` also proves that both log lines carry the request id of the answer.
    assert_error(&answer, ApiError::Internal);
    assert_eq!(answer.logs.len(), 2, "one line for the panic and one for the finished request");
    assert_eq!(answer.log(0, "/level"), "ERROR");
    assert_eq!(answer.log(0, "/message"), "the server panicked");
    assert_eq!(answer.log(0, "/panic"), "the handler panics on purpose");
    // The place is the file, the line and the column of the `panic!` above.
    let location = answer.log(0, "/location").as_str().unwrap();
    let mut parts = location.rsplitn(3, ':');
    let column: u32 = parts.next().unwrap().parse().unwrap();
    let line: u32 = parts.next().unwrap().parse().unwrap();
    assert!(parts.next().unwrap().ends_with("tests/panic.rs"), "{location}");
    assert!(line > 1 && column > 1, "{location}");
    assert_eq!(answer.log(0, "/span/path"), "/panic");
    assert_eq!(answer.log(1, "/level"), "INFO");
    assert_eq!(answer.log(1, "/status"), 500);

    // The panic took one request down and not the router.
    let fine = call(app, get("/fine")).await;
    assert_eq!((fine.status, fine.body.as_str()), (StatusCode::OK, "fine"));
}
