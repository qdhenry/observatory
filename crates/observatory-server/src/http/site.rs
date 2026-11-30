//! The packaged web app, served at the root of the server's address.
//!
//! The settings name the folder that `nsh package app --target web` wrote (`[server] web_app`).
//! The server then answers every path that no route of its own has with a file of that folder,
//! on the API's own address: the app's paths are relative, and its cookies go to the page's own
//! origin. Without the setting, such a path is `not_found`, as before.
//!
//! | Rule | What the server does |
//! |---|---|
//! | `/` | The folder's `index.html` |
//! | Any other path | The file at that path in the folder, or `not_found`. No path falls back to the page: the app does not route by its address (`app/nsh.json` sets no `web.history`) |
//! | `/api` and every path under `/api/` | Never a file: `not_found` from the API, whatever the folder holds |
//! | `/healthz`, `/readyz` | Never a file: they are routes of the server |
//! | A method other than `GET` and `HEAD` | `method_not_allowed`, with `allow: GET, HEAD` |
//! | A path with `..`, or a part that names a root | `not_found`: nothing outside the folder is read |
//! | A folder without `index.html` | `not_found`: no folder is listed, and none is redirected |
//! | A part of the path over 255 bytes, or a path over 1024 | `not_found`: no file has such a name |
//! | `range`, `if-range`, `if-match`, `if-unmodified-since` | Dropped: a file is sent whole, so no answer is 206, 412 or 416. `if-none-match` and `if-modified-since` still give 304 |
//! | `index.html` (also as `/`) and `manifest.webmanifest` | `cache-control: no-cache`: the browser asks again each time, so a new release is seen at once |
//! | Every other file | `cache-control: public, max-age=31536000, immutable`: NSH names each after its content, or puts it in a folder named so |
//! | A browser that accepts `br` or `gzip` | The copy that NSH compressed beforehand (`.br`, `.gz`), with `content-encoding`. Every 200 and 304 of a file says `vary: accept-encoding` |
//! | `.wasm` | `content-type: application/wasm`, which the browser needs to compile it while it downloads |
//!
//! Every rule reads the path after its `%` escapes, as the file service does: `/index%2Ehtml` is
//! the page, and `/%61pi/` is the API.
//!
//! Every answer of the web app also carries [`CONTENT_SECURITY_POLICY`] and the headers of
//! [`SECURITY_HEADERS`]. An error answer gets the server's error body, as every error answer
//! does, and keeps these headers.
//!
//! The web app's files are not checked against the `Host` or the `Origin` of the request, as the
//! routes of the API are: they are the same for everyone, and the API refuses a request that a
//! page at another address sends. The log line of a request holds its path only, as for every
//! request ([`super::with_layers`]).

use std::path::Path;

use axum::body::Body;
use axum::extract::Request;
use axum::http::header::{
    ACCEPT_RANGES, ALLOW, CACHE_CONTROL, CONTENT_SECURITY_POLICY as CSP_HEADER, IF_MATCH, IF_RANGE,
    IF_UNMODIFIED_SINCE, RANGE, REFERRER_POLICY, VARY, X_CONTENT_TYPE_OPTIONS,
};
use axum::http::{HeaderName, HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use tower::ServiceExt;
use tower_http::services::ServeDir;

use crate::error::ApiError;

/// The `cache-control` of the page and the manifest: asked for again each time.
///
/// The browser may keep a copy, but asks the server each time whether it is still current. NSH's
/// hosting rules ask for it, so that a new release reaches every browser on its next load.
///
/// The question rests on what the file service sends with each file: an `etag` made of the file's
/// time and size, and `last-modified`, the file's time. The image keeps the times at which
/// `nsh package` wrote the files, so each build gives the page a new time. A build that gave its
/// files fixed times, as a reproducible build does, would break this rule: a new page of the same
/// size would keep the old tag, and a browser would be told that its old copy is current. Such a
/// build needs a tag made from the content, or `no-store` here.
pub const PAGE_CACHE: HeaderValue = HeaderValue::from_static("no-cache");

/// The `cache-control` of every other file: kept for a year, and never asked for again.
///
/// NSH names each such file after its content, or puts it in a folder named so, so a new release
/// has new names.
pub const FILE_CACHE: HeaderValue = HeaderValue::from_static("public, max-age=31536000, immutable");

/// The content security policy of the web app.
///
/// What NSH 0.7.2's packaged page needs, as `nsh package` prints it, and as Chrome confirmed on
/// 2026-11-29 by loading the packaged app from an install with no violation: scripts and the
/// WebAssembly runtime from the server itself
/// (`'wasm-unsafe-eval'` lets the page compile its own `.wasm`, and no other code), and images
/// that the runtime makes as `blob:` and `data:` addresses. Everything else comes from the
/// server itself or not at all: no plug-in, no `<base>`, no form sent anywhere, and no page of
/// another site may show this one in a frame.
pub const CONTENT_SECURITY_POLICY: &str = "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' blob: data:; font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";

/// The other headers of every answer of the web app.
///
/// - `x-content-type-options: nosniff`: the browser takes each file as the type the server names.
/// - `referrer-policy: no-referrer`: a link out of the app tells the other site nothing.
/// - `cross-origin-opener-policy: same-origin`: a page of another site that opened this one gets
///   no handle on it.
/// - `cross-origin-resource-policy: same-origin`: a page of another site cannot load these files.
pub const SECURITY_HEADERS: [(HeaderName, HeaderValue); 4] = [
    (X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")),
    (REFERRER_POLICY, HeaderValue::from_static("no-referrer")),
    (HeaderName::from_static("cross-origin-opener-policy"), HeaderValue::from_static("same-origin")),
    (HeaderName::from_static("cross-origin-resource-policy"), HeaderValue::from_static("same-origin")),
];

/// The longest part of a path between two `/` that a file of the web app can have: the systems'
/// limit on a name. A longer part names no file, and the system would refuse to look.
const LONGEST_NAME: usize = 255;

/// The longest path that names a file of the web app. The app's paths are far shorter.
const LONGEST_PATH: usize = 1024;

/// The headers of a request that ask for part of a file, or for it only under a condition that
/// would make the answer 412. The web app's files are small and sent whole, so the server drops
/// them: every answer of a file is then 200, 304 or an error of the one shape.
const DROPPED: [HeaderName; 4] = [RANGE, IF_RANGE, IF_MATCH, IF_UNMODIFIED_SINCE];

/// The methods that a file of the web app takes.
const FILE_METHODS: HeaderValue = HeaderValue::from_static("GET, HEAD");

/// The web app's folder, ready to serve.
#[derive(Debug, Clone)]
pub(crate) struct WebApp {
    files: ServeDir,
}

impl WebApp {
    /// The web app in `folder`, which [`crate::cli`] has checked holds an `index.html`.
    pub(crate) fn new(folder: &Path) -> Self {
        let files = ServeDir::new(folder)
            .append_index_html_on_directories(true)
            .redirect_to_trailing_slash(false)
            .precompressed_br()
            .precompressed_gzip();
        Self { files }
    }

    /// The answer to a request that no route of the server has, by the rules of the module
    /// documentation.
    pub(crate) async fn answer(self, mut request: Request) -> Response {
        // The rules read the path as the file service does, after its `%` escapes.
        let path = decoded(request.uri().path());
        if let Some(refused) = refused(&request, &path) {
            return refused;
        }
        let cache = if is_the_page(&path) { PAGE_CACHE } else { FILE_CACHE };
        for name in DROPPED {
            request.headers_mut().remove(name);
        }
        // Boxed: the file service's future is large, and the request's own stays small.
        let Ok(answer) = Box::pin(self.files.oneshot(request)).await;
        finished(answer.map(Body::new), cache)
    }
}

/// The answer to a request that no file can answer: a path of the API or too long, or a method
/// other than `GET` and `HEAD`. `None` for a request that the file service answers.
fn refused(request: &Request, path: &str) -> Option<Response> {
    if is_never_a_file(path) || is_too_long(path) {
        return Some(with_headers(ApiError::NotFound.into_response()));
    }
    if !matches!(*request.method(), Method::GET | Method::HEAD) {
        let mut answer = ApiError::MethodNotAllowed.into_response();
        answer.headers_mut().insert(ALLOW, FILE_METHODS);
        return Some(with_headers(answer));
    }
    None
}

/// The file service's answer with the web app's headers: `cache` and `vary` on a file or a 304,
/// no `accept-ranges`, and the headers of [`with_headers`].
fn finished(mut answer: Response, cache: HeaderValue) -> Response {
    answer.headers_mut().remove(ACCEPT_RANGES);
    if answer.status().is_success() || answer.status() == StatusCode::NOT_MODIFIED {
        answer.headers_mut().insert(CACHE_CONTROL, cache);
        // The file service sends it with a whole file; a 304 answer must name it too.
        answer.headers_mut().insert(VARY, HeaderValue::from_static("accept-encoding"));
    }
    with_headers(answer)
}

/// The answer with the content security policy and [`SECURITY_HEADERS`].
fn with_headers(mut answer: Response) -> Response {
    let headers = answer.headers_mut();
    headers.insert(CSP_HEADER, HeaderValue::from_static(CONTENT_SECURITY_POLICY));
    for (name, value) in SECURITY_HEADERS {
        headers.insert(name, value);
    }
    answer
}

/// The path with each `%` and two hex digits replaced by its byte, as the file service reads it.
/// A `%` without two hex digits stays as it is; bytes that are not UTF-8 become U+FFFD.
fn decoded(path: &str) -> String {
    let bytes = path.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while let Some(&byte) = bytes.get(at) {
        let hex =
            |offset: usize| bytes.get(at.saturating_add(offset)).and_then(|digit| char::from(*digit).to_digit(16));
        if let (b'%', Some(high), Some(low)) = (byte, hex(1), hex(2)) {
            out.push(u8::try_from(high.saturating_mul(16).saturating_add(low)).unwrap_or(b'%'));
            at = at.saturating_add(3);
        } else {
            out.push(byte);
            at = at.saturating_add(1);
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Whether `path` is longer than any file of the web app can be: the whole, or one of its parts.
fn is_too_long(path: &str) -> bool {
    path.len() > LONGEST_PATH || path.split('/').any(|part| part.len() > LONGEST_NAME)
}

/// Whether `path` belongs to the API, whose unknown paths are never a file of the web app.
fn is_never_a_file(path: &str) -> bool {
    path == "/api" || path.starts_with("/api/")
}

/// Whether `path` names the page or the manifest, which the browser must ask for again each
/// time: a folder (its `index.html`), `index.html` itself, or `manifest.webmanifest`.
fn is_the_page(path: &str) -> bool {
    let last = path.rsplit('/').next().unwrap_or_default();
    matches!(last, "" | "index.html" | "manifest.webmanifest")
}

#[cfg(test)]
mod tests {
    use super::{decoded, is_never_a_file, is_the_page, is_too_long};

    #[test]
    fn a_path_is_read_after_its_escapes_and_a_part_too_long_for_a_name_is_too_long() {
        assert_eq!(decoded("/index%2Ehtml"), "/index.html");
        assert_eq!(decoded("/%61pi/v1"), "/api/v1");
        assert_eq!(decoded("/100%"), "/100%");
        assert_eq!(decoded("/%zz%4"), "/%zz%4");
        assert_eq!(decoded("/%ff"), "/\u{fffd}");
        assert!(!is_too_long(&format!("/{}", "a".repeat(255))));
        assert!(is_too_long(&format!("/{}", "a".repeat(256))));
        assert!(is_too_long(&"/a".repeat(513)));
    }

    #[test]
    fn the_api_and_every_path_under_it_are_never_a_file() {
        for path in ["/api", "/api/", "/api/v1/status", "/api/anything"] {
            assert!(is_never_a_file(path), "{path}");
        }
        for path in ["/", "/apis", "/api.js", "/app.e94ddbd80c.js", "/x/api/y"] {
            assert!(!is_never_a_file(path), "{path}");
        }
    }

    #[test]
    fn the_page_and_the_manifest_are_asked_for_again_and_every_other_file_is_kept() {
        for path in ["/", "/index.html", "/manifest.webmanifest", "/assets/"] {
            assert!(is_the_page(path), "{path}");
        }
        for path in ["/nsh.f7172ac639.wasm", "/app.e94ddbd80c.js", "/browser.de8aa0f5a1/dom.js", "/index.html.br"] {
            assert!(!is_the_page(path), "{path}");
        }
    }
}
