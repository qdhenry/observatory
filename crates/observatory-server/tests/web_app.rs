//! The packaged web app, served by the server's own router in memory: every rule of
//! `observatory_server::http::site`, with its headers.
//!
//! Each test makes a folder that looks like what `nsh package app --target web` writes: the page,
//! the manifest, files named after their content, the copies compressed beforehand, a folder of
//! the runtime, and a folder of assets without a page. Beside the folder lies a file that no
//! request may reach.

mod calls;
mod logs;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::Router;
use axum::body::Body;
use axum::http::header::{ACCEPT_ENCODING, IF_MODIFIED_SINCE};
use axum::http::{HeaderName, Method, Request, StatusCode};
use observatory_server::error::ApiError;
use observatory_server::http::site::{CONTENT_SECURITY_POLICY, FILE_CACHE, PAGE_CACHE};
use observatory_server::http::{AppState, Readiness, router};

use crate::calls::{Answer, assert_error, call, get, request};

/// A folder for one test, removed when the value is dropped. It holds `site/`, the web app, and
/// `secret.txt` beside it.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let count = COUNT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("observatory-web-app-{name}-{}-{count}", std::process::id()));
        drop(fs::remove_dir_all(&path));
        let site = path.join("site");
        for (file, text) in [
            ("index.html", "<!doctype html><title>Observatory</title>"),
            ("manifest.webmanifest", "{\"name\":\"Observatory\"}"),
            ("nsh.f7172ac639.wasm", "wasm"),
            ("app.e94ddbd80c.js", "plain"),
            ("app.e94ddbd80c.js.br", "brotli"),
            ("app.e94ddbd80c.js.gz", "gzip"),
            ("nsh-page.4597b7ce7d.css", "body{}"),
            ("browser.de8aa0f5a1/dom.js", "dom"),
            ("assets/assets/fonts/DMSans-Variable.8cd08d97e8.ttf", "font"),
            // A file where the API is: no request may get it.
            ("api/v1/hidden", "not for anyone"),
        ] {
            let at = site.join(file);
            fs::create_dir_all(at.parent().expect("a folder")).expect("the folder is made");
            fs::write(at, text).expect("the file is written");
        }
        fs::write(path.join("secret.txt"), "outside the web app").expect("the file is written");
        Self(path)
    }

    fn site(&self) -> PathBuf {
        self.0.join("site")
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        drop(fs::remove_dir_all(&self.0));
    }
}

/// The server's own router, without a database, serving the web app in `folder`.
fn app(folder: &Path) -> Router {
    router(AppState::without_database(Readiness::new()).with_web_app(folder))
}

/// A `GET` of `path` with the header `name: value`.
fn get_with(path: &str, name: impl axum::http::header::IntoHeaderName, value: &str) -> Request<Body> {
    let mut request = get(path);
    request.headers_mut().insert(name, value.parse().expect("a header value"));
    request
}

/// Asserts the headers that every answer of the web app carries.
fn assert_security_headers(answer: &Answer) {
    assert_eq!(answer.header("content-security-policy"), Some(CONTENT_SECURITY_POLICY));
    assert_eq!(answer.header("x-content-type-options"), Some("nosniff"));
    assert_eq!(answer.header("referrer-policy"), Some("no-referrer"));
    assert_eq!(answer.header("cross-origin-opener-policy"), Some("same-origin"));
    assert_eq!(answer.header("cross-origin-resource-policy"), Some("same-origin"));
}

/// Asserts a file of the web app: 200, its bytes, its type and its `cache-control`.
fn assert_file(answer: &Answer, body: &str, content_type: &str, cache: &str) {
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
    assert_eq!(answer.body, body);
    assert_eq!(answer.header("content-type"), Some(content_type));
    assert_eq!(answer.header("cache-control"), Some(cache));
    assert_security_headers(answer);
    // Every answer has a request id, and one log line.
    answer.request_id();
    assert_eq!(answer.logs.len(), 1);
}

#[tokio::test]
async fn the_root_is_the_page_and_the_browser_asks_for_it_again_each_time() {
    let folder = Folder::new("root");
    let page = "<!doctype html><title>Observatory</title>";
    let page_cache = PAGE_CACHE;
    let page_cache = page_cache.to_str().unwrap();
    assert_file(&call(app(&folder.site()), get("/")).await, page, "text/html", page_cache);
    assert_file(&call(app(&folder.site()), get("/index.html")).await, page, "text/html", page_cache);
    assert_file(
        &call(app(&folder.site()), get("/manifest.webmanifest")).await,
        "{\"name\":\"Observatory\"}",
        "application/manifest+json",
        page_cache,
    );
}

#[tokio::test]
async fn every_other_file_is_kept_for_a_year_and_wasm_has_its_own_type() {
    let folder = Folder::new("files");
    let kept = FILE_CACHE;
    let kept = kept.to_str().unwrap();
    for (path, body, content_type) in [
        ("/nsh.f7172ac639.wasm", "wasm", "application/wasm"),
        ("/app.e94ddbd80c.js", "plain", "text/javascript"),
        ("/nsh-page.4597b7ce7d.css", "body{}", "text/css"),
        ("/browser.de8aa0f5a1/dom.js", "dom", "text/javascript"),
        ("/assets/assets/fonts/DMSans-Variable.8cd08d97e8.ttf", "font", "font/ttf"),
    ] {
        assert_file(&call(app(&folder.site()), get(path)).await, body, content_type, kept);
    }
}

#[tokio::test]
async fn a_browser_that_accepts_a_compressed_copy_gets_the_one_nsh_made() {
    let folder = Folder::new("compressed");
    for (accepted, body, encoding) in
        [("br", "brotli", Some("br")), ("gzip", "gzip", Some("gzip")), ("identity", "plain", None)]
    {
        let answer = call(app(&folder.site()), get_with("/app.e94ddbd80c.js", ACCEPT_ENCODING, accepted)).await;
        assert_eq!(answer.status, StatusCode::OK);
        assert_eq!(answer.body, body, "{accepted}");
        assert_eq!(answer.header("content-encoding"), encoding, "{accepted}");
        assert_eq!(answer.header("content-type"), Some("text/javascript"), "{accepted}");
        assert_eq!(answer.header("vary"), Some("accept-encoding"), "{accepted}");
    }
}

#[tokio::test]
async fn a_file_that_is_not_there_is_not_found_with_the_error_body_and_the_headers() {
    let folder = Folder::new("missing");
    let answer = call(app(&folder.site()), get("/nsh.0000000000.wasm")).await;
    assert_error(&answer, ApiError::NotFound);
    assert_security_headers(&answer);
}

#[tokio::test]
async fn no_path_under_the_api_is_ever_a_file_and_the_routes_keep_their_answers() {
    let folder = Folder::new("api");
    for path in ["/api", "/api/", "/api/v1/hidden", "/api/v1/nope"] {
        let answer = call(app(&folder.site()), get(path)).await;
        assert_error(&answer, ApiError::NotFound);
        assert!(!answer.body.contains("not for anyone"), "{path}");
    }
    // The routes of the server answer as without the web app.
    let status = call(app(&folder.site()), get("/api/v1/status")).await;
    assert_error(&status, ApiError::NotReady);
    let health = call(app(&folder.site()), get("/healthz")).await;
    assert_eq!((health.status, health.body.as_str()), (StatusCode::OK, r#"{"status":"ok"}"#));
    assert_eq!(health.header("content-security-policy"), None);
    assert_error(&call(app(&folder.site()), get("/readyz")).await, ApiError::NotReady);
    assert_error(&call(app(&folder.site()), request(Method::POST, "/healthz")).await, ApiError::MethodNotAllowed);
}

#[tokio::test]
async fn a_file_takes_get_and_head_only() {
    let folder = Folder::new("methods");
    for method in [Method::POST, Method::PUT, Method::DELETE, Method::PATCH, Method::OPTIONS] {
        let answer = call(app(&folder.site()), request(method.clone(), "/")).await;
        assert_error(&answer, ApiError::MethodNotAllowed);
        assert_eq!(answer.header("allow"), Some("GET, HEAD"), "{method}");
    }
    let head = call(app(&folder.site()), request(Method::HEAD, "/")).await;
    assert_eq!(head.status, StatusCode::OK);
    assert_eq!(head.body, "");
    assert_eq!(head.header("cache-control"), PAGE_CACHE.to_str().ok());
}

#[tokio::test]
async fn no_path_leads_out_of_the_folder() {
    let folder = Folder::new("traversal");
    for path in [
        "/../secret.txt",
        "/%2e%2e/secret.txt",
        "/%2E%2E/secret.txt",
        "/..%2fsecret.txt",
        "/browser.de8aa0f5a1/../../secret.txt",
        "/browser.de8aa0f5a1/%2e%2e/%2e%2e/secret.txt",
        "//secret.txt",
        "/%2fsecret.txt",
        "/%00",
        "/index.html%00.js",
        "/..\\secret.txt",
    ] {
        let answer = call(app(&folder.site()), get(path)).await;
        assert_error(&answer, ApiError::NotFound);
        assert!(!answer.body.contains("outside the web app"), "{path}");
    }
}

#[tokio::test]
async fn a_folder_is_neither_listed_nor_redirected() {
    let folder = Folder::new("folders");
    for path in ["/assets", "/assets/", "/browser.de8aa0f5a1", "/browser.de8aa0f5a1/"] {
        let answer = call(app(&folder.site()), get(path)).await;
        assert_error(&answer, ApiError::NotFound);
        assert_eq!(answer.header("location"), None, "{path}");
    }
}

#[tokio::test]
async fn a_page_the_browser_has_is_answered_with_not_modified_and_still_asked_for_again() {
    let folder = Folder::new("not-modified");
    let first = call(app(&folder.site()), get("/")).await;
    let modified = first.header("last-modified").expect("the page has a time").to_owned();
    let again = call(app(&folder.site()), get_with("/", IF_MODIFIED_SINCE, &modified)).await;
    assert_eq!(again.status, StatusCode::NOT_MODIFIED);
    assert_eq!(again.header("cache-control"), PAGE_CACHE.to_str().ok());
    assert_security_headers(&again);
    assert_eq!(again.header("vary"), Some("accept-encoding"));
}

#[tokio::test]
async fn the_log_line_of_a_file_holds_its_path_and_never_its_query() {
    let folder = Folder::new("log");
    let answer = call(app(&folder.site()), get("/index.html?code=K7QM-4XPA")).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(answer.log(0, "/span/path"), "/index.html");
    assert_eq!(answer.log(0, "/status"), 200);
    let line = answer.logs.first().expect("one line").to_string();
    assert!(!line.contains("K7QM"), "{line}");
}

#[tokio::test]
async fn a_name_too_long_for_a_file_is_not_found_and_no_fault() {
    let folder = Folder::new("long");
    for path in [format!("/{}", "a".repeat(256)), format!("/x/{}.js", "b".repeat(300)), "/a".repeat(600)] {
        let answer = call(app(&folder.site()), get(&path)).await;
        assert_error(&answer, ApiError::NotFound);
        assert!(answer.logs.iter().all(|line| line.get("level").and_then(serde_json::Value::as_str) != Some("ERROR")));
    }
}

#[tokio::test]
async fn a_file_is_always_sent_whole_so_no_range_or_condition_makes_another_answer() {
    let folder = Folder::new("range");
    for (name, value) in [
        ("range", "bytes=0-1"),
        ("range", "bytes=999-"),
        ("if-range", "\"x\""),
        ("if-match", "\"nothing\""),
        ("if-unmodified-since", "Thu, 01 Jan 1970 00:00:00 GMT"),
    ] {
        let answer =
            call(app(&folder.site()), get_with("/app.e94ddbd80c.js", HeaderName::from_static(name), value)).await;
        assert_eq!((answer.status, answer.body.as_str()), (StatusCode::OK, "plain"), "{name}");
        assert_eq!(answer.header("content-range"), None, "{name}");
        assert_eq!(answer.header("accept-ranges"), None, "{name}");
    }
}

#[tokio::test]
async fn the_rules_read_the_path_after_its_escapes() {
    let folder = Folder::new("escapes");
    let page = call(app(&folder.site()), get("/index%2Ehtml")).await;
    assert_eq!(page.status, StatusCode::OK);
    assert_eq!(page.header("cache-control"), PAGE_CACHE.to_str().ok());
    let hidden = call(app(&folder.site()), get("/%61pi/v1/hidden")).await;
    assert_error(&hidden, ApiError::NotFound);
    assert!(!hidden.body.contains("not for anyone"));
}

#[tokio::test]
async fn without_the_web_app_the_root_is_not_found_as_before() {
    let answer = call(router(AppState::without_database(Readiness::new())), get("/")).await;
    assert_error(&answer, ApiError::NotFound);
    assert_eq!(answer.header("content-security-policy"), None);
}
