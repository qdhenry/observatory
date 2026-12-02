//! The router, called in memory: the two health addresses, every error code, the request
//! id and the log line of a request.
//!
//! The routes that must fail, wait or answer in an odd way are made here and put behind the
//! server's layers with `with_layers`. They are not in the server's own router.
//!
//! The server's own router runs here without a database, as `serve --local` runs it. The tests
//! of the routes with a database are in `tests/database/claim.rs`.

mod calls;
mod logs;

use std::collections::BTreeSet;
use std::time::Duration;

use axum::body::Body;
use axum::http::header::{CONTENT_TYPE, LOCATION, RETRY_AFTER};
use axum::http::{HeaderValue, Method, Request, StatusCode};
use axum::routing::{get as on_get, post};
use axum::{Json, Router};
use observatory_server::error::{ApiError, ERRORS};
use observatory_server::http::{
    AppState, LOGGED_METHOD_BYTES, LOGGED_PATH_BYTES, REQUEST_TIMEOUT, Readiness, X_REQUEST_ID, router, with_layers,
};
use observatory_server::settings::LogLevel;
use serde_json::Value;
use tower::ServiceExt;

use crate::calls::{Answer, assert_error, call, call_at, get, request};
use crate::logs::{Capture, at};

/// The server's own router, without a database.
fn app() -> Router {
    router(AppState::without_database(Readiness::new()))
}

/// A `POST` request with a JSON body.
fn post_json(path: &str, body: &str) -> Request<Body> {
    Request::builder()
        .method(Method::POST)
        .uri(path)
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_owned()))
        .expect("the request is valid")
}

/// The keys of a JSON object, in order.
fn keys(value: &Value) -> BTreeSet<&str> {
    value.as_object().map(|object| object.keys().map(String::as_str).collect()).unwrap_or_default()
}

/// Asserts a health answer: 200, the status as JSON and nothing else, and no copy kept.
fn assert_health(answer: &Answer, status: &str) {
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(answer.body, format!(r#"{{"status":"{status}"}}"#));
    assert_eq!(answer.header("content-type"), Some("application/json"));
    assert_eq!(answer.header("cache-control"), Some("no-store"));
    let id = answer.request_id();
    assert_eq!(answer.logs.len(), 1);
    assert_eq!(answer.log(0, "/span/request_id"), id);
    assert_eq!(answer.log(0, "/status"), 200);
}

/// A router with one `GET` route at `/test` that answers with `error`, behind the server's layers.
fn answering_with(error: ApiError) -> Router {
    with_layers(Router::new().route("/test", on_get(move || async move { error })))
}

/// What the server's router writes to the log for one request, byte for byte.
///
/// `Answer` holds the log lines after they were read as JSON. A test of the line itself
/// needs the bytes: a character that JSON may hold as it is can still be a line break to
/// the program that shows the log.
async fn log_text_of(request: Request<Body>) -> String {
    let (capture, _guard) = Capture::start(LogLevel::Info);
    let _answer = app().oneshot(request).await.expect("the router cannot fail");
    capture.text()
}

/// A router with one `GET` route at `/test` that waits for `time` and then answers 200.
fn waiting_for(time: Duration) -> Router {
    with_layers(Router::new().route(
        "/test",
        on_get(move || async move {
            tokio::time::sleep(time).await;
            "done"
        }),
    ))
}

#[tokio::test]
async fn healthz_says_ok() {
    assert_health(&call(app(), get("/healthz")).await, "ok");
}

/// `/readyz` says ready only with a database; `tests/database/claim.rs` shows that case.
#[tokio::test]
async fn readyz_without_a_database_is_not_ready_and_one_warning_says_why() {
    let answer = call(app(), get("/readyz")).await;
    assert_error(&answer, ApiError::NotReady);
    assert_eq!(answer.logs.len(), 2);
    assert_eq!(answer.log(0, "/level"), "WARN");
    assert_eq!(answer.log(0, "/message"), "the server is not ready");
    assert_eq!(answer.log(0, "/reason"), "the server runs without a database, as serve --local does");
}

#[tokio::test]
async fn readyz_says_not_ready_once_the_stop_has_begun() {
    let readiness = Readiness::new();
    let app = router(AppState::without_database(readiness.clone()));
    assert!(readiness.is_ready());
    readiness.begin_shutdown();
    assert!(!readiness.is_ready());
    let answer = call(app.clone(), get("/readyz")).await;
    assert_error(&answer, ApiError::NotReady);
    // Once the stop has begun, nothing else is asked, and only the request's own line is written.
    assert_eq!(answer.logs.len(), 1);

    // `/healthz` says only that the process is up, so it does not change.
    assert_health(&call(app, get("/healthz")).await, "ok");
}

#[tokio::test]
async fn the_routes_of_the_api_without_a_database_are_not_ready() {
    assert_error(&call(app(), get("/api/v1/status")).await, ApiError::NotReady);
    assert_error(&call(app(), post_json("/api/v1/setup/claim", r#"{"code":"K7QM-4XPA"}"#)).await, ApiError::NotReady);
    assert_error(&call(app(), get("/api/v1/setup")).await, ApiError::NotReady);
    // The routes of the sign-in (step D2), each with a body that it can read.
    let answer = r#"{"credential":{"id":"AQID","rawId":"AQID","type":"public-key","response":{"authenticatorData":"AA","clientDataJSON":"e30","signature":"AA"}}}"#;
    for (path, body) in [("/api/v1/sign-in/options", "{}"), ("/api/v1/sign-in", answer), ("/api/v1/sign-out", "{}")] {
        assert_error(&call(app(), post_json(path, body)).await, ApiError::NotReady);
    }
    assert_error(&call(app(), get("/api/v1/me")).await, ApiError::NotReady);
}

/// The two routes of a reset (step D4), each with a body that it can read: without a database
/// they are not ready, and they take POST alone.
#[tokio::test]
async fn the_routes_of_a_reset_without_a_database_are_not_ready_and_take_post_alone() {
    let reset = r#"{"code":"K7QM-4XPA","credential":{"id":"AQID","rawId":"AQID","type":"public-key","response":{"attestationObject":"AA","clientDataJSON":"e30"}}}"#;
    for (path, body) in [("/api/v1/reset/options", r#"{"code":"K7QM-4XPA"}"#), ("/api/v1/reset", reset)] {
        assert_error(&call(app(), post_json(path, body)).await, ApiError::NotReady);
        assert_error(&call(app(), post_json(path, r#"{"code":"K7QM-4XPA","more":1}"#)).await, ApiError::BadRequest);
        for method in [Method::GET, Method::HEAD, Method::PUT, Method::DELETE, Method::PATCH, Method::OPTIONS] {
            let answer = call(app(), request(method.clone(), path)).await;
            assert_eq!(answer.status, ApiError::MethodNotAllowed.status(), "{method} {path}");
            assert_eq!(answer.header("allow"), Some("POST"), "{method} {path}");
        }
    }
}

/// The body of the claim is read before anything else, so these hold with a database too.
#[tokio::test]
async fn a_claim_whose_body_cannot_be_read_is_a_bad_request_and_its_body_is_not_logged() {
    let secret = "K7QM-4XPA";
    let too_large = format!(r#"{{"code":"{secret}","pad":"{}"}}"#, "x".repeat(2000));
    for body in [
        "",
        "K7QM-4XPA",
        r#"{"code":"K7QM-4XPA""#,
        r#"{"code":12345678}"#,
        r#"{"Code":"K7QM-4XPA"}"#,
        r#"{"code":"K7QM-4XPA","remember":true}"#,
        r#"["K7QM-4XPA", "more"]"#,
        too_large.as_str(),
    ] {
        let answer = call_at(LogLevel::Trace, app(), post_json("/api/v1/setup/claim", body)).await;
        assert_error(&answer, ApiError::BadRequest);
        let logged = serde_json::to_string(&answer.logs).unwrap();
        assert!(!logged.contains("K7QM") && !logged.contains("12345678"), "{body}: {logged}");
        assert!(!answer.body.contains("K7QM"), "{body}: {}", answer.body);
    }
    // A body of another type than JSON is refused too, whatever it holds.
    let as_text = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/setup/claim")
        .header(CONTENT_TYPE, "text/plain")
        .body(Body::from(r#"{"code":"K7QM-4XPA"}"#))
        .unwrap();
    assert_error(&call(app(), as_text).await, ApiError::BadRequest);
    let without_type =
        Request::builder().method(Method::POST).uri("/api/v1/setup/claim").body(Body::from(r#"{"code":"K"}"#)).unwrap();
    assert_error(&call(app(), without_type).await, ApiError::BadRequest);
}

#[tokio::test]
async fn head_gets_the_headers_of_get_and_no_body() {
    let answer = call(app(), request(Method::HEAD, "/healthz")).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(answer.body, "");
    assert_eq!(answer.header("content-type"), Some("application/json"));
    assert_eq!(answer.header("cache-control"), Some("no-store"));
    assert_eq!(answer.log(0, "/span/request_id"), answer.request_id());
}

#[tokio::test]
async fn an_unknown_path_is_not_found() {
    for path in [
        "/",
        "/nope",
        "/healthz/",
        "/healthz/more",
        "/HEALTHZ",
        "/readyz.json",
        "/api",
        "/api/v1",
        "/api/v1/status/",
        "/api/v1/setup/",
        "/api/v1/setup/state",
        "/api/v2/status",
    ] {
        assert_error(&call(app(), get(path)).await, ApiError::NotFound);
    }
    // An unknown path is not found whatever the method, so the answer does not tell which paths exist.
    for method in [Method::POST, Method::PUT, Method::DELETE, Method::PATCH, Method::OPTIONS] {
        assert_error(&call(app(), request(method, "/nope")).await, ApiError::NotFound);
    }
}

#[tokio::test]
async fn a_wrong_method_is_method_not_allowed_and_keeps_the_allow_header() {
    for path in ["/healthz", "/readyz", "/api/v1/status", "/api/v1/setup", "/api/v1/me"] {
        for method in [Method::POST, Method::PUT, Method::DELETE, Method::PATCH, Method::OPTIONS] {
            let answer = call(app(), request(method, path)).await;
            assert_error(&answer, ApiError::MethodNotAllowed);
            assert_eq!(answer.header("allow"), Some("GET,HEAD"));
        }
    }
    // The claim takes POST alone. An OPTIONS of another site's page gets no answer that lets it
    // send the claim: the server knows no CORS.
    for method in [Method::GET, Method::HEAD, Method::PUT, Method::DELETE, Method::PATCH, Method::OPTIONS] {
        let answer = call(app(), request(method.clone(), "/api/v1/setup/claim")).await;
        assert_eq!(answer.status, ApiError::MethodNotAllowed.status(), "{method}");
        assert_eq!(answer.header("allow"), Some("POST"), "{method}");
        assert_eq!(answer.header("access-control-allow-origin"), None, "{method}");
    }
    // The sign-in and the sign-out take POST alone: a link or an image of another site's page, which
    // the browser sends as a GET, signs nobody out.
    for path in ["/api/v1/sign-in/options", "/api/v1/sign-in", "/api/v1/sign-out"] {
        for method in [Method::GET, Method::HEAD, Method::PUT, Method::DELETE, Method::PATCH, Method::OPTIONS] {
            let answer = call(app(), request(method.clone(), path)).await;
            assert_eq!(answer.status, ApiError::MethodNotAllowed.status(), "{method} {path}");
            assert_eq!(answer.header("allow"), Some("POST"), "{method} {path}");
        }
    }
}

#[tokio::test]
async fn a_method_that_no_route_takes_gets_the_error_body_whatever_its_name() {
    // `get` in lower case is a method of its own: the names of methods are told apart by case.
    for name in ["TRACE", "CONNECT", "BREW", "PROPFIND", "get", "G!#$%&'*+-.^_`|~"] {
        let method = Method::from_bytes(name.as_bytes()).unwrap();

        let known_path = call(app(), request(method.clone(), "/healthz")).await;
        assert_error(&known_path, ApiError::MethodNotAllowed);
        assert_eq!(known_path.header("allow"), Some("GET,HEAD"), "{name}");
        assert_eq!(known_path.log(0, "/span/method"), name);

        assert_error(&call(app(), request(method, "/nope")).await, ApiError::NotFound);
    }
}

#[tokio::test]
async fn a_path_that_only_resembles_a_health_address_is_not_found() {
    // The router compares the path as it was sent. It does not decode `%68` to `h`, join
    // two slashes or follow `..`, so none of these reaches a route.
    let paths = [
        "//healthz",
        "/healthz//",
        "/%68ealthz",
        "/healthz%2F",
        "/healthz%00",
        "/healthz%20",
        "/../healthz",
        "/a/../healthz",
        "/healthz/..",
        "/./healthz",
        "/healthz/.",
        "/healthz;x=1",
        "/healthz.",
        "/Healthz",
        "//readyz",
        "/readyz/",
    ];
    for path in paths {
        let answer = call(app(), get(path)).await;
        assert_error(&answer, ApiError::NotFound);
        assert_eq!(answer.log(0, "/span/path"), path, "the log has the path as it was sent");
    }
}

#[tokio::test]
async fn a_query_string_does_not_change_which_route_answers() {
    assert_health(&call(app(), get("/healthz?")).await, "ok");
    assert_health(&call(app(), get("/healthz?x=1&next=/readyz")).await, "ok");
    assert_error(&call(app(), get("/readyz?healthz")).await, ApiError::NotReady);
    assert_error(&call(app(), get("/nope?/healthz")).await, ApiError::NotFound);
}

#[tokio::test]
async fn every_error_a_handler_returns_gets_its_status_and_the_one_body() {
    for (error, _, _) in ERRORS {
        assert_error(&call(answering_with(error), get("/test")).await, error);
    }
}

#[tokio::test]
async fn the_server_makes_the_request_id_and_drops_the_callers() {
    let mut from_caller = get("/healthz");
    from_caller.headers_mut().append(X_REQUEST_ID, "from-the-caller".parse().unwrap());
    from_caller.headers_mut().append(X_REQUEST_ID, "a-second-one".parse().unwrap());
    let answer = call(app(), from_caller).await;
    // `request_id` fails on two values and on a value that is no UUID.
    assert_eq!(answer.log(0, "/span/request_id"), answer.request_id());

    let mut from_caller = get("/nope");
    from_caller.headers_mut().insert(X_REQUEST_ID, "00000000-0000-4000-8000-000000000000".parse().unwrap());
    let answer = call(app(), from_caller).await;
    assert_error(&answer, ApiError::NotFound);
    assert_ne!(answer.request_id(), "00000000-0000-4000-8000-000000000000");
}

#[tokio::test]
async fn a_request_id_from_the_caller_is_dropped_whatever_it_holds() {
    // No value here shares a run of letters with an id that the server makes: such an id
    // has the digits and the letters `a` to `f`, in lower case.
    let long = "z".repeat(60_000);
    // The fifth value is not UTF-8, and the sixth copies the body of an error answer.
    let values: [&[u8]; 7] = [
        b"",
        b"from-the-caller",
        b"one, two, three",
        long.as_bytes(),
        b"zz\xe9",
        b"{\"error\":{\"code\":\"internal\",\"request_id\":\"from-the-caller\"}}",
        b"FFFFFFFF-FFFF-4FFF-8FFF-FFFFFFFFFFFF",
    ];
    for path in ["/healthz", "/nope"] {
        for value in values {
            let mut from_caller = get(path);
            from_caller.headers_mut().insert(X_REQUEST_ID, HeaderValue::from_bytes(value).unwrap());
            let answer = call(app(), from_caller).await;

            // `request_id` fails on two values and on a value that is no UUID.
            let id = answer.request_id();
            assert_eq!(answer.logs.len(), 1);
            assert_eq!(answer.log(0, "/span/request_id"), id);
            let written = format!("{}{}", answer.body, answer.log(0, ""));
            for part in ["from-the-caller", "one, two", "zz", "FFFF"] {
                assert!(!written.contains(part), "{part} is in the body or the log: {written}");
            }
        }
    }
}

#[tokio::test]
async fn each_request_gets_an_id_of_its_own() {
    let app = app();
    let mut ids = BTreeSet::new();
    for _ in 0..20 {
        ids.insert(call(app.clone(), get("/healthz")).await.request_id().to_owned());
    }
    assert_eq!(ids.len(), 20);
}

#[tokio::test]
async fn a_finished_request_is_one_json_line_with_these_keys() {
    let answer = call(app(), get("/healthz")).await;
    assert_eq!(answer.logs.len(), 1);
    let line = answer.logs.first().unwrap();

    // The fields of the line are at the top level, beside the message. There is no list of spans.
    assert_eq!(
        keys(line),
        BTreeSet::from(["duration_us", "level", "message", "span", "status", "target", "timestamp"])
    );
    assert_eq!(answer.log(0, "/level"), "INFO");
    assert_eq!(answer.log(0, "/message"), "request finished");
    assert_eq!(answer.log(0, "/status"), 200);
    assert!(answer.log(0, "/duration_us").is_u64());
    assert_eq!(answer.log(0, "/target"), "observatory_server::http");
    assert!(answer.log(0, "/timestamp").as_str().is_some_and(|time| time.ends_with('Z')));

    assert_eq!(keys(answer.log(0, "/span")), BTreeSet::from(["method", "name", "path", "request_id"]));
    assert_eq!(answer.log(0, "/span/name"), "request");
    assert_eq!(answer.log(0, "/span/method"), "GET");
    assert_eq!(answer.log(0, "/span/path"), "/healthz");
    assert_eq!(answer.log(0, "/span/request_id"), answer.request_id());
}

#[tokio::test]
async fn the_log_has_the_path_and_never_the_query_string_a_header_or_the_body() {
    let secret_request = |path: &str| {
        Request::builder()
            .method(Method::POST)
            .uri(path)
            .header("authorization", "Bearer secret-in-a-header")
            .header("cookie", "session=secret-in-a-cookie")
            .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(Body::from("code=secret-in-the-body"))
            .unwrap()
    };
    for (path, logged_path, status) in [
        ("/nope?setup_code=secret-in-the-query", "/nope", 404),
        ("/healthz?token=secret-in-the-query#secret-in-the-fragment", "/healthz", 405),
    ] {
        // `trace` is the level that logs the most.
        let answer = call_at(LogLevel::Trace, app(), secret_request(path)).await;
        assert_eq!(answer.status.as_u16(), status);
        assert_eq!(answer.log(0, "/span/path"), logged_path);
        for line in &answer.logs {
            let line = line.to_string();
            assert!(!line.contains("secret"), "{line}");
            assert!(!line.contains('?'), "{line}");
        }
        assert!(!answer.body.contains("secret"), "{}", answer.body);
    }
}

#[tokio::test]
async fn a_long_path_and_a_long_method_are_cut_in_the_log() {
    let long_path = format!("/{}", "a".repeat(60_000));
    let answer = call(app(), get(&long_path)).await;
    assert_error(&answer, ApiError::NotFound);
    let logged = answer.log(0, "/span/path").as_str().unwrap();
    assert_eq!(logged.len(), LOGGED_PATH_BYTES.saturating_add("…".len()));
    assert!(long_path.starts_with(logged.trim_end_matches('…')) && logged.ends_with('…'), "{logged}");

    let long_method = Method::from_bytes("A".repeat(1000).as_bytes()).unwrap();
    let answer = call(app(), request(long_method, "/healthz")).await;
    assert_error(&answer, ApiError::MethodNotAllowed);
    assert_eq!(answer.log(0, "/span/method"), format!("{}…", "A".repeat(LOGGED_METHOD_BYTES)).as_str());

    // A path at the limit is logged whole.
    let path_at_the_limit = format!("/{}", "a".repeat(LOGGED_PATH_BYTES.saturating_sub(1)));
    let answer = call(app(), get(&path_at_the_limit)).await;
    assert_eq!(answer.log(0, "/span/path"), path_at_the_limit.as_str());
}

#[tokio::test]
async fn a_path_that_holds_json_stays_text_inside_the_one_log_line() {
    // The caller chooses the path. A quote and a backslash in it must not end the text it
    // is written in, or the caller could add fields and lines of its own to the log.
    let path = "/\"},{\"level\":\"ERROR\",\"message\":\"forged\",\"x\":\"\\";
    let text = log_text_of(get(path)).await;

    assert!(text.ends_with('\n'), "{text}");
    assert_eq!(text.matches('\n').count(), 1, "one request is one line: {text}");
    let line: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(at(&line, "/span/path"), path);
    assert_eq!(at(&line, "/level"), "INFO");
    assert_eq!(at(&line, "/message"), "request finished");
    assert_eq!(at(&line, "/status"), 404);
}

/// A path may hold characters above ASCII, and four of those are a line break or a control
/// code to the program that shows the log: U+0085 (next line), U+2028 and U+2029 (line and
/// paragraph separator) end a line in many log readers and editors, and U+009B starts a
/// control sequence in a terminal, as `ESC [` does. JSON allows all four as they are, so
/// the JSON writer does not escape them. The server escapes them itself in the path it
/// logs (`for_the_log` in `http.rs`), as the settings file's sentences do for the same
/// reason (`on_one_line` in `settings.rs`).
#[tokio::test]
async fn a_control_character_or_a_line_separator_in_the_path_is_escaped_in_the_log() {
    let path = "/a\u{85}b\u{9b}31mc\u{2028}d\u{2029}e";
    let text = log_text_of(get(path)).await;

    let line = text.strip_suffix('\n').unwrap();
    assert!(serde_json::from_str::<Value>(line).is_ok(), "{line:?}");
    let as_they_came: Vec<char> =
        line.chars().filter(|letter| letter.is_control() || matches!(letter, '\u{2028}' | '\u{2029}')).collect();
    assert!(as_they_came.is_empty(), "the log line holds these characters unescaped: {as_they_came:?}");
}

#[tokio::test]
async fn an_error_line_keeps_its_request_id_at_the_quietest_log_level() {
    // The route logs at `error`. At the level `error` nothing below it is written, and the
    // line must still say which request it belongs to.
    let app = with_layers(Router::new().route(
        "/test",
        on_get(|| async {
            tracing::error!("the handler reports a failure");
            ApiError::Internal
        }),
    ));
    let answer = call_at(LogLevel::Error, app, get("/test")).await;
    assert_eq!(answer.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(answer.logs.len(), 1, "the line of the finished request is below the level");
    assert_eq!(answer.log(0, "/message"), "the handler reports a failure");
    assert_eq!(answer.log(0, "/span/request_id"), answer.request_id());
}

#[tokio::test]
async fn an_error_answer_that_did_not_come_from_the_error_type_gets_a_code_and_that_codes_status() {
    let app = with_layers(
        Router::new()
            .route("/teapot", on_get(|| async { StatusCode::IM_A_TEAPOT }))
            .route("/unprocessable", on_get(|| async { (StatusCode::UNPROCESSABLE_ENTITY, "the handler's own words") }))
            .route("/gone-missing", on_get(|| async { StatusCode::NOT_FOUND }))
            .route("/no-such-method", on_get(|| async { StatusCode::METHOD_NOT_ALLOWED }))
            .route("/bad-gateway", on_get(|| async { StatusCode::BAD_GATEWAY }))
            .route("/unavailable", on_get(|| async { StatusCode::SERVICE_UNAVAILABLE })),
    );
    for (path, error) in [
        ("/teapot", ApiError::BadRequest),
        ("/unprocessable", ApiError::BadRequest),
        ("/gone-missing", ApiError::NotFound),
        ("/no-such-method", ApiError::MethodNotAllowed),
        ("/bad-gateway", ApiError::Internal),
        // A handler's own 503 is not the 503 of the time limit.
        ("/unavailable", ApiError::Internal),
    ] {
        assert_error(&call(app.clone(), get(path)).await, error);
    }
}

#[tokio::test]
async fn a_request_that_an_extractor_refuses_is_a_bad_request() {
    let app = with_layers(Router::new().route("/echo", post(|Json(value): Json<Value>| async move { Json(value) })));
    let post_to_echo = |content_type: Option<&str>, body: &'static str| {
        let request = Request::builder().method(Method::POST).uri("/echo");
        let request = match content_type {
            Some(content_type) => request.header(CONTENT_TYPE, content_type),
            None => request,
        };
        request.body(Body::from(body)).unwrap()
    };

    // axum answers these with 400, 415 and 422, each with a sentence as its body.
    let broken_json = call(app.clone(), post_to_echo(Some("application/json"), "{")).await;
    assert_error(&broken_json, ApiError::BadRequest);
    let no_content_type = call(app.clone(), post_to_echo(None, "{}")).await;
    assert_error(&no_content_type, ApiError::BadRequest);

    let accepted = call(app, post_to_echo(Some("application/json"), r#"{"kept":true}"#)).await;
    assert_eq!(accepted.status, StatusCode::OK);
    assert_eq!(accepted.body, r#"{"kept":true}"#);
}

#[tokio::test]
async fn an_error_answer_keeps_the_handlers_other_headers_and_loses_those_of_its_body() {
    let app = with_layers(Router::new().route(
        "/busy",
        on_get(|| async {
            let headers = [(RETRY_AFTER, "5"), (CONTENT_TYPE, "text/plain")];
            (StatusCode::TOO_MANY_REQUESTS, headers, "the handler's own words")
        }),
    ));
    let answer = call(app, get("/busy")).await;
    assert_error(&answer, ApiError::BadRequest);
    assert_eq!(answer.header("retry-after"), Some("5"));
    assert_eq!(answer.header("content-length"), Some("84"), "the length of the error body, not of the replaced one");
    assert_eq!(answer.body.len(), 84);
}

#[tokio::test]
async fn a_code_given_to_an_answer_is_logged_at_debug_with_the_first_status() {
    let app = with_layers(Router::new().route("/teapot", on_get(|| async { StatusCode::IM_A_TEAPOT })));
    let answer = call_at(LogLevel::Debug, app.clone(), get("/teapot")).await;
    assert_error(&answer, ApiError::BadRequest);
    assert_eq!(answer.logs.len(), 2);
    assert_eq!(answer.log(0, "/level"), "DEBUG");
    assert_eq!(answer.log(0, "/status"), 418);
    assert_eq!(answer.log(0, "/code"), "bad_request");

    // An answer that came from the error type needs no such line.
    let answer = call_at(LogLevel::Debug, app, get("/nope")).await;
    assert_error(&answer, ApiError::NotFound);
    assert_eq!(answer.logs.len(), 1);
}

#[tokio::test]
async fn an_answer_that_is_no_error_passes_unchanged() {
    let app = with_layers(
        Router::new()
            .route("/plain", on_get(|| async { "hello" }))
            .route("/empty", on_get(|| async { StatusCode::NO_CONTENT }))
            .route("/moved", on_get(|| async { (StatusCode::SEE_OTHER, [(LOCATION, "/plain")]) })),
    );

    let plain = call(app.clone(), get("/plain")).await;
    assert_eq!(plain.status, StatusCode::OK);
    assert_eq!(plain.body, "hello");
    assert_eq!(plain.header("content-type"), Some("text/plain; charset=utf-8"));
    assert_eq!(plain.header("cache-control"), None);
    assert_eq!(plain.log(0, "/span/request_id"), plain.request_id());

    let empty = call(app.clone(), get("/empty")).await;
    assert_eq!((empty.status, empty.body.as_str()), (StatusCode::NO_CONTENT, ""));
    assert_eq!(empty.log(0, "/status"), 204);

    let moved = call(app, get("/moved")).await;
    assert_eq!((moved.status, moved.body.as_str()), (StatusCode::SEE_OTHER, ""));
    assert_eq!(moved.header("location"), Some("/plain"));
    assert_eq!(moved.log(0, "/span/request_id"), moved.request_id());
}

#[test]
fn a_handler_gets_30_seconds() {
    assert_eq!(REQUEST_TIMEOUT, Duration::from_secs(30));
}

/// The clock of this test is tokio's and starts paused. When every task waits, tokio moves
/// the clock to the next timer at once, so the test does not wait 30 seconds.
#[tokio::test(start_paused = true)]
async fn a_handler_that_takes_longer_than_the_limit_is_a_timeout() {
    let one_second = Duration::from_secs(1);

    let too_slow = call(waiting_for(REQUEST_TIMEOUT.saturating_add(one_second)), get("/test")).await;
    assert_error(&too_slow, ApiError::Timeout);
    assert_eq!(too_slow.status, StatusCode::SERVICE_UNAVAILABLE);

    let never = with_layers(Router::new().route("/test", on_get(std::future::pending::<StatusCode>)));
    assert_error(&call(never, get("/test")).await, ApiError::Timeout);

    let in_time = call(waiting_for(REQUEST_TIMEOUT.saturating_sub(one_second)), get("/test")).await;
    assert_eq!(in_time.status, StatusCode::OK);
    assert_eq!(in_time.body, "done");
}

/// `with_layers` says: add every route first. This is what happens otherwise.
#[tokio::test]
async fn a_route_added_after_the_layers_is_outside_them() {
    let app = app().route("/late", on_get(|| async { "late" }));

    let late = call(app.clone(), get("/late")).await;
    assert_eq!(late.status, StatusCode::OK);
    assert_eq!(late.header("x-request-id"), None, "no layer ran");
    assert_eq!(late.logs, Vec::<Value>::new());

    let wrong_method = call(app, request(Method::POST, "/late")).await;
    assert_eq!(wrong_method.status, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(wrong_method.body, "", "the 405 that axum writes by itself has no body");
}
