//! The HTTP surface: the routes, the layers around them and the error body.
//!
//! # Routes
//!
//! | Request | Answer |
//! |---|---|
//! | `GET /healthz` | 200 `{"status":"ok"}`. The process is up. It checks nothing else. |
//! | `GET /readyz` | 200 `{"status":"ready"}` when the server can do its work. 503 with the code `not_ready` when it cannot: see "When the server is ready". |
//! | `GET /api/v1/status` | 200 [`crate::api::Status`]: whether the install is claimed. |
//! | `POST /api/v1/setup/claim` | 200 [`crate::api::ClaimAnswer`] and the cookie of a claim ticket, for a correct setup code in a [`crate::api::ClaimRequest`]. Else an error answer: see [`crate::setup`]. |
//! | `GET /api/v1/setup` | 200 [`crate::api::SetupState`]: where setup stands, for the browser that asks, by its cookies. See [`crate::setup::state`]. |
//! | `POST /api/v1/setup/account/options` | 200 [`crate::api::AccountOptions`], the options of a new passkey, for a browser with a valid claim ticket and the fields of a [`crate::api::AccountOptionsRequest`]. See [`crate::setup::account`]. |
//! | `POST /api/v1/setup/account` | 200 [`crate::api::AccountAnswer`], the cookie of a new session and the claim ticket's cookie cleared, for the new passkey of a [`crate::api::AccountRequest`]: the install is claimed. See [`crate::setup::account`]. |
//! | `POST /api/v1/sign-in/options` | 200 [`crate::api::SignInOptions`] and the cookie of the options, for the body [`crate::api::NoFields`]. See [`crate::sign_in`]. |
//! | `POST /api/v1/sign-in` | 200 [`crate::api::SignInAnswer`], the cookie of a new session and the options' cookie cleared, for the passkey's answer of a [`crate::api::SignInRequest`]. See [`crate::sign_in`]. |
//! | `GET /api/v1/me` | 200 [`crate::api::Me`]: who is signed in on this browser, as a use of its session. `not_signed_in` for any other browser. See [`crate::sign_in`]. |
//! | `POST /api/v1/sign-out` | 204 and the session's cookie cleared, for the body [`crate::api::NoFields`]: the browser's session is ended, if it had one. See [`crate::sign_in`]. |
//! | `POST /api/v1/reset/options` | 200 [`crate::api::AccountOptions`], the options of a new passkey, for the reset code of a [`crate::api::reset::ResetOptionsRequest`]. See [`crate::reset`]. |
//! | `POST /api/v1/reset` | 200 [`crate::api::NoFields`], for the reset code and the new passkey of a [`crate::api::reset::ResetRequest`]: the account's earlier passkeys and sessions are gone. No session and no cookie. See [`crate::reset`]. |
//!
//! Every other request gets an error answer, unless the settings name the folder of the web app
//! (`[server] web_app`): then a `GET` or a `HEAD` of any other path outside `/api/` gets a file of
//! the web app, `/` its page. The rules, with their headers, are in [`site`]. The body of every
//! error answer is described in [`crate::error`]. Every answer of these routes, and every error
//! answer, carries `cache-control: no-store`.
//!
//! A request body is JSON, of the type `application/json`, and each route that takes one sets its
//! own limit: [`LARGEST_BODY`] for the setup code, [`ACCOUNT_OPTIONS_BODY`] for the fields of step
//! 2, [`ACCOUNT_BODY`] for a new passkey, [`NO_FIELDS_BODY`] for the empty bodies of the sign-in's
//! options and of the sign-out, [`SIGN_IN_BODY`] for a sign-in's answer, [`RESET_OPTIONS_BODY`] for a
//! reset code and [`RESET_BODY`] for a reset code with its new passkey. Any other body is
//! `bad_request`, and the reason is not logged: it can quote the body.
//!
//! The routes of the API need the database. A server without one, as `serve --local` runs,
//! answers them with `not_ready`.
//!
//! A request of the API whose `Host` is not the host of `public_address` gets `wrong_host`, and
//! one that may change something and whose `Origin` is another gets `wrong_origin`: see
//! [`router`].
//!
//! # When the server is ready
//!
//! `/readyz` answers 200 when all of these hold, and else `not_ready`, with one log line at the
//! level `WARN`, `the server is not ready`, whose field `reason` says which failed:
//!
//! - The server has not begun to stop. (Then it writes no such line.)
//! - It has a database: `serve --local` has none.
//! - The database answers within [`crate::db::ACQUIRE_WAIT`], as the application role.
//! - The migrations that ran on it are exactly this program's ([`crate::db::schema`]): the reason
//!   says to run `admin migrate` when some have not run, and that this program is older than the
//!   database when a newer program migrated it.
//! - Its audit log's table is as migrated: [`crate::audit::table_faults`] finds nothing. A
//!   database that was not migrated fails this too, as its table is missing.
//! - Every stored passkey was made for the host of `public_address`
//!   ([`crate::passkey::relying_party_ids`]): the reason names both hosts. The passkeys of an account
//!   with an open reset code are left out, so that a reset can give an install whose host name
//!   changed a passkey for its new host ([`crate::reset`]).
//!
//! # Request id
//!
//! The server makes an id for every request. The id is in the `x-request-id` header of the
//! answer, in the body of an error answer and in every log line of the request. An
//! `x-request-id` header that the caller sends is dropped: a caller could otherwise choose
//! an id that imitates another request in the logs.
//!
//! # What the server does not limit
//!
//! The server sets no limit on how long a client may take to send its request headers. The
//! https front in front of the server sets that limit. The server must not face the
//! internet directly.
//!
//! # Answers without the error body
//!
//! A request that the HTTP library cannot read never reaches the code of this crate. The
//! library answers it itself, with an empty body, or closes the connection without an
//! answer. Such a request gets no request id and no log line. In an install the https front
//! answers such requests first. The cases:
//!
//! | The library cannot read | Its answer |
//! |---|---|
//! | The request line: it is not HTTP, or it names a version of HTTP that does not exist | 400 |
//! | A header: no colon, a control character in the value, or a value that goes on in the next line | 400 |
//! | The length of the body: not a number, below zero, two lengths that differ, or an encoding that does not end in chunks | 400 |
//! | The address: a space in it, or bytes that are not UTF-8 | 400 |
//! | More than 100 headers | 431 |
//! | An address longer than 65,534 bytes | 414 |
//! | The opening of HTTP/2, which the server does not speak | None: the library closes the connection |
//!
//! `tests/serve.rs` sends one request of each kind and holds the library to this table.

mod reset;
mod setup;
mod sign_in;
pub mod site;

use std::any::Any;
use std::borrow::Cow;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use axum::extract::{DefaultBodyLimit, FromRequest, FromRequestParts, Request, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_ENCODING, CONTENT_LENGTH, CONTENT_RANGE, CONTENT_TYPE, HOST, ORIGIN};
use axum::http::request::Parts;
use axum::http::{HeaderName, HeaderValue, Method, Response as HttpResponse, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Serialize;
use serde::de::DeserializeOwned;
use sqlx::PgPool;
use sqlx::types::Uuid;
use tower::ServiceBuilder;
use tower_http::catch_panic::CatchPanicLayer;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, RequestId, SetRequestIdLayer};
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::TraceLayer;
use tracing::{Level, Span, debug, info, span, warn};

use crate::audit::{self, TableFault};
use crate::db::{self, DbError, Schema};
use crate::error::{ApiError, ErrorBody};
use crate::must_be_escaped;
use crate::passkey::{NoRelyingParty, RelyingParty};
use crate::settings::PublicAddress;
use crate::setup::ticket::ClaimCookie;
use crate::setup::{Checks, account};

/// The header that carries the request id on every answer.
pub const X_REQUEST_ID: HeaderName = HeaderName::from_static("x-request-id");

/// How long a handler may take. After that the answer is 503 with the code `timeout`.
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// The most bytes of the body of `POST /api/v1/setup/claim`. A setup code and its JSON are some 20
/// bytes; a larger body is `bad_request`, and is not read further.
pub const LARGEST_BODY: usize = 1024;

/// The most bytes of the body of `POST /api/v1/setup/account/options`.
///
/// It holds three fields of at most 200, 254 and 200 characters. Each character takes at most 12
/// bytes in JSON, as two escapes `\uXXXX` of a character outside the first plane, so 654 such
/// characters and the field names fit in 8 KiB.
pub const ACCOUNT_OPTIONS_BODY: usize = 8 * 1024;

/// The most bytes of the body of `POST /api/v1/setup/account`, a new passkey.
///
/// Its largest form has a credential id of 1023 bytes three times over, an RSA key, and the
/// attestation of a TPM with its chain of certificates, all as base64: under 16 KiB. The limit is
/// twice that, and keeps the work of reading a body far below a millisecond.
pub const ACCOUNT_BODY: usize = 32 * 1024;

/// The most bytes of the body `{}` of `POST /api/v1/sign-in/options` and `POST /api/v1/sign-out`,
/// white space included.
pub const NO_FIELDS_BODY: usize = 64;

/// The most bytes of the body of `POST /api/v1/sign-in`, the passkey's answer.
///
/// Its largest form has a credential id of 1023 bytes twice over, a signature of a 4096-bit RSA
/// key, a user handle of 64 bytes and the client data of a long address, all as base64: under 6
/// KiB. The limit leaves room for extension outputs that the browser adds unasked.
pub const SIGN_IN_BODY: usize = 16 * 1024;

/// The most bytes of the body of `POST /api/v1/reset/options`: a reset code and its JSON, some 20
/// bytes, as [`LARGEST_BODY`] is for a setup code.
pub const RESET_OPTIONS_BODY: usize = LARGEST_BODY;

/// The most bytes of the body of `POST /api/v1/reset`: a reset code and a new passkey. The limit
/// of [`ACCOUNT_BODY`] is twice a passkey's largest form, so the code's some 20 bytes fit in it.
pub const RESET_BODY: usize = ACCOUNT_BODY;

/// The `cache-control` value of every answer of the routes and of every error answer: nothing
/// may keep a copy.
const NO_STORE: HeaderValue = HeaderValue::from_static("no-store");

/// The most bytes of a request's path that a log line holds. A longer path is cut there,
/// and `…` follows the part that is kept.
///
/// The caller chooses the path, and it can be tens of thousands of bytes long. Without the
/// cut, one request could write a log line of that size, and log readers split or drop
/// lines that long.
///
/// The bytes are counted as the log holds the path, after the escapes below. A character
/// that would break the line, or steer the terminal that shows it, is written as its
/// escape, such as `\u{85}` and `\u{2028}`. Every other character is logged as it was sent.
pub const LOGGED_PATH_BYTES: usize = 2048;

/// The most bytes of a request's method that a log line holds. A longer method is cut
/// there, like the path at [`LOGGED_PATH_BYTES`].
pub const LOGGED_METHOD_BYTES: usize = 32;

/// Whether the server has begun to stop. `/readyz` reports it, beside the database.
///
/// A clone shares the state of the value it was cloned from.
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct Readiness {
    stopping: Arc<AtomicBool>,
}

impl Readiness {
    /// The state of a server that has just started: not stopping.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Records that the server has begun to stop. It is not ready from then on.
    pub fn begin_shutdown(&self) {
        self.stopping.store(true, Ordering::SeqCst);
    }

    /// Whether the server has not begun to stop. The server is ready when this holds and its
    /// database passes the check of `/readyz` (see the module documentation).
    #[must_use]
    pub fn is_ready(&self) -> bool {
        !self.stopping.load(Ordering::SeqCst)
    }
}

/// What the routes share: whether the server stops, and for a server with a database, what its
/// routes of the API need. A clone shares all of it.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct AppState {
    readiness: Readiness,
    database: Option<Database>,
    /// The packaged web app, served at the root, when the settings name its folder ([`site`]).
    web_app: Option<site::WebApp>,
}

/// What the routes of the API of a server with a database need.
#[derive(Debug, Clone)]
struct Database {
    /// The pool of the application role.
    pool: PgPool,
    /// The address that people open, against which each request of the API is checked.
    address: PublicAddress,
    /// The cookie of a claim ticket, `Secure` when the address is https.
    cookie: ClaimCookie,
    /// The turns of the tries of setup codes: one at a time.
    checks: Checks,
    /// The checks of passkeys for the address.
    passkeys: RelyingParty,
    /// The states of the passkey options of step 2, until the browser's answer.
    accounts: account::Ceremonies,
    /// What signs the states of the sign-ins' options, and knows which were answered already.
    sign_ins: crate::sign_in::Sealer,
    /// The turns and the state of the resets of the first org admin.
    resets: crate::reset::Resets,
}

impl AppState {
    /// The state of a server with the pool `pool`, which people reach at `address`.
    ///
    /// # Errors
    ///
    /// [`NoRelyingParty`] when no passkey can be made at `address`. The settings refuse every such
    /// address, and `serve` stops at its start if one comes through all the same.
    pub fn new(readiness: Readiness, pool: PgPool, address: PublicAddress) -> Result<Self, NoRelyingParty> {
        let cookie = ClaimCookie::new(address.is_https());
        let passkeys = RelyingParty::for_address(&address)?;
        let database = Database {
            pool,
            address,
            cookie,
            checks: Checks::new(),
            passkeys,
            accounts: account::ceremonies(),
            sign_ins: crate::sign_in::Sealer::new(),
            resets: crate::reset::Resets::new(),
        };
        Ok(Self { readiness, database: Some(database), web_app: None })
    }

    /// The same state, with the packaged web app in `folder` served at the root ([`site`]).
    /// `serve` checks first that the folder holds an `index.html`.
    #[must_use]
    pub fn with_web_app(self, folder: &std::path::Path) -> Self {
        Self { web_app: Some(site::WebApp::new(folder)), ..self }
    }

    /// The state of a server without a database, as `serve --local` runs. It answers its health
    /// addresses, is never ready, and answers every route of the API with `not_ready`. It checks
    /// no `Host` and no `Origin`: nothing of the API does any work.
    #[must_use]
    pub const fn without_database(readiness: Readiness) -> Self {
        Self { readiness, database: None, web_app: None }
    }

    /// What the routes of the API need, or `not_ready` for a server without a database.
    fn database(&self) -> Result<&Database, ApiError> {
        self.database.as_ref().ok_or(ApiError::NotReady)
    }
}

/// The server's routes inside its layers.
///
/// A request of the API is refused, before any of it is read, when it was not sent to the
/// install's public address:
///
/// - `wrong_host` when its `Host` is not the host and the port of `public_address`. Behind the
///   https front, which passes the `Host` on as the browser sent it, that is the address in the
///   browser. A request to another name of the same server, as from a page of another site whose
///   name points at it (DNS rebinding), gets this too.
/// - `wrong_origin` when it may change something (any method but `GET` and `HEAD`) and has an
///   `Origin` that is not `public_address`: another site's page sent it, or a page that the
///   browser gives no origin, which sends `Origin: null`. A request without an `Origin` passes:
///   every browser sends one with a `POST`, so such a request does not come from a page, and
///   refusing it would stop only a program that has the code anyway.
///
/// The two health addresses check neither, because a health check asks them at the server's own
/// address. A server without a database checks nothing: its routes of the API answer `not_ready`.
pub fn router(state: AppState) -> Router {
    let api = api_routes(&state);
    let web_app = state.web_app.clone();
    let routes =
        Router::new().route("/healthz", get(healthz)).route("/readyz", get(readyz)).merge(api).with_state(state);
    // The web app answers every path that no route has; without it, such a path is `not_found`.
    match web_app {
        Some(web_app) => layered(routes.fallback(move |request: Request| web_app.clone().answer(request))),
        None => with_layers(routes),
    }
}

/// The routes of the API, each with the body limit of its own, behind the check of the address. A
/// function of its own to keep the frame of [`router`] small.
fn api_routes(state: &AppState) -> Router<AppState> {
    setup_routes()
        .merge(sign_in_routes())
        .merge(reset_routes())
        .route_layer(middleware::from_fn_with_state(state.clone(), check_the_address))
}

/// The routes of setup: whether the install is claimed, the setup code, where setup stands, and
/// the first account. A function of its own, as the routes of the sign-in are, to keep each frame
/// below the gate's limit.
fn setup_routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/status", get(setup::status))
        .route("/api/v1/setup/claim", post(setup::claim).layer(DefaultBodyLimit::max(LARGEST_BODY)))
        .route("/api/v1/setup", get(setup::state))
        .route(
            "/api/v1/setup/account/options",
            post(setup::account_options).layer(DefaultBodyLimit::max(ACCOUNT_OPTIONS_BODY)),
        )
        .route("/api/v1/setup/account", post(setup::account).layer(DefaultBodyLimit::max(ACCOUNT_BODY)))
}

/// The routes of signing in and out, and of who is signed in.
fn sign_in_routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/sign-in/options", post(sign_in::options).layer(DefaultBodyLimit::max(NO_FIELDS_BODY)))
        .route("/api/v1/sign-in", post(sign_in::sign_in).layer(DefaultBodyLimit::max(SIGN_IN_BODY)))
        .route("/api/v1/me", get(sign_in::me))
        .route("/api/v1/sign-out", post(sign_in::sign_out).layer(DefaultBodyLimit::max(NO_FIELDS_BODY)))
}

/// The two routes of a reset of the first org admin.
fn reset_routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/reset/options", post(reset::options).layer(DefaultBodyLimit::max(RESET_OPTIONS_BODY)))
        .route("/api/v1/reset", post(reset::reset).layer(DefaultBodyLimit::max(RESET_BODY)))
}

/// Refuses a request of the API that was not sent to the install's public address, as
/// [`router`] says.
async fn check_the_address(State(state): State<AppState>, request: Request, next: Next) -> Response {
    if let Some(database) = &state.database
        && let Err(error) = the_address_fits(&database.address, &request)
    {
        return error.into_response();
    }
    next.run(request).await
}

/// The check of [`check_the_address`] for the address `address`.
fn the_address_fits(address: &PublicAddress, request: &Request) -> Result<(), ApiError> {
    let headers = request.headers();
    let host = headers.get(HOST).and_then(|host| host.to_str().ok());
    if !host.is_some_and(|host| address.is_named_by_host(host)) {
        return Err(ApiError::WrongHost);
    }
    let may_change = !matches!(*request.method(), Method::GET | Method::HEAD);
    if may_change
        && let Some(origin) = headers.get(ORIGIN)
        && !origin.to_str().is_ok_and(|origin| address.is_the_origin(origin))
    {
        return Err(ApiError::WrongOrigin);
    }
    Ok(())
}

/// Puts the server's layers around `routes`, and answers every path and method that
/// `routes` does not have with the error body.
///
/// [`router`] uses it for the server's own routes. A test uses it to put a route of its
/// own, such as one that panics, behind the same layers.
///
/// Add every route before this call. A route that is added to the result is outside the
/// layers: its answers have no request id, no log line and no error body.
///
/// On the way in, a request passes the layers in this order:
///
/// 1. Drop an `x-request-id` header from the caller. The next layer keeps a header it finds.
/// 2. Make the request id. It is stored on the request.
/// 3. Copy the id to the answer. This layer is outside every layer that can make an answer,
///    so no answer leaves without the header.
/// 4. Open the log span that holds the id, the method and the path, and log one line when
///    the answer is ready. Every log line written further in carries the span.
/// 5. Write the error body. This layer is outside the two below, so it also covers a
///    handler that took too long and a handler that panicked.
/// 6. Stop a handler after [`REQUEST_TIMEOUT`]. The layer on each side of this one exists
///    to tell its answer apart from a handler's own 503.
/// 7. Catch a panic and answer 500. The panic hook of [`crate::logging`] has logged it by
///    then, inside the span of step 4.
pub fn with_layers(routes: Router) -> Router {
    layered(routes.fallback(not_found))
}

/// [`with_layers`] for `routes` that have their fallback already: the web app's, in [`router`].
fn layered(routes: Router) -> Router {
    routes.method_not_allowed_fallback(method_not_allowed).layer(
        ServiceBuilder::new()
            .map_request(drop_caller_request_id)
            .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
            .layer(PropagateRequestIdLayer::x_request_id())
            .layer(
                TraceLayer::new_for_http()
                    .make_span_with(request_span)
                    .on_request(())
                    .on_response(log_response)
                    .on_body_chunk(())
                    .on_eos(())
                    .on_failure(()),
            )
            .layer(middleware::from_fn(write_error_body))
            .map_response(name_the_timeout)
            .layer(TimeoutLayer::with_status_code(ApiError::Timeout.status(), REQUEST_TIMEOUT))
            .map_response(mark_as_answered)
            .layer(CatchPanicLayer::custom(|_panic: Box<dyn Any + Send>| ApiError::Internal.into_response())),
    )
}

/// The body of a health answer.
#[derive(Debug, Serialize)]
struct Health {
    status: &'static str,
}

/// A health answer: the status as JSON, and nothing may keep a copy of it.
fn health(status: &'static str) -> impl IntoResponse {
    ([(CACHE_CONTROL, NO_STORE)], Json(Health { status }))
}

/// `GET /healthz`: the process is up.
async fn healthz() -> impl IntoResponse {
    health("ok")
}

/// `GET /readyz`: the server can do its work, or it cannot.
///
/// It is ready when all of these hold, and answers `not_ready` with one log line at the level
/// `WARN` that says which failed:
///
/// - The server has not begun to stop.
/// - It has a database: `serve --local` has none.
/// - The database answers within [`crate::db::ACQUIRE_WAIT`], as the application role.
/// - The database's migrations are this program's: [`db::schema`] says [`Schema::Current`]. A
///   database that was not migrated, or that a newer or older program migrated, fails here.
/// - Its audit log's table is as migrated: [`audit::table_faults`] finds nothing.
/// - Every stored passkey was made for the host of the public address, as `passkeys_fit` checks.
async fn readyz(State(state): State<AppState>) -> Result<impl IntoResponse, ApiError> {
    if !state.readiness.is_ready() {
        return Err(ApiError::NotReady);
    }
    let Some(database) = &state.database else {
        log_not_ready(&"the server runs without a database, as serve --local does");
        return Err(ApiError::NotReady);
    };
    let mut connection = match db::connection(&database.pool).await {
        Ok(connection) => connection,
        Err(error) => {
            log_not_ready(&error);
            return Err(ApiError::NotReady);
        }
    };
    match db::schema(&mut connection).await {
        Ok(Schema::Current) => {}
        Ok(schema) => {
            log_not_ready(&schema.fault().unwrap_or("the database's migrations are not this program's"));
            return Err(ApiError::NotReady);
        }
        Err(error) => {
            log_not_ready(&error);
            return Err(ApiError::NotReady);
        }
    }
    match audit::table_faults(&mut *connection).await {
        Ok(faults) if faults.is_empty() => passkeys_fit(database, &mut connection).await.map(|()| health("ready")),
        Ok(faults) => {
            log_table_faults(&faults);
            Err(ApiError::NotReady)
        }
        Err(error) => {
            log_not_ready(&error);
            Err(ApiError::NotReady)
        }
    }
}

/// The last check of `/readyz`: every stored passkey was made for the host of the public address.
/// `serve` checks it at its start too; this check holds for a server that started before its
/// database answered. A passkey works for its own host alone, so a server at another host could
/// sign nobody in.
async fn passkeys_fit(database: &Database, connection: &mut sqlx::PgConnection) -> Result<(), ApiError> {
    match crate::passkey::relying_party_ids(&mut *connection).await {
        Ok(ids) if ids.iter().all(|id| id == database.passkeys.id()) => Ok(()),
        Ok(ids) => {
            let reason = format!(
                "the install's passkeys were made for {}, and the public address's host is {}; set the public address back to that host, or run observatory reset-admin for a new passkey at this host",
                ids.join(", "),
                database.passkeys.id()
            );
            log_not_ready(&reason);
            Err(ApiError::NotReady)
        }
        Err(error) => {
            log_not_ready(&error);
            Err(ApiError::NotReady)
        }
    }
}

/// The line of a `/readyz` that is not ready, with the reason. A function of its own to keep the
/// frame of [`readyz`] small (see [`log_a_code_given`]).
fn log_not_ready(reason: &dyn std::fmt::Display) {
    warn!(reason = %reason, "the server is not ready");
}

/// The line of a `/readyz` whose audit log's table has changed, with each change.
fn log_table_faults(faults: &[TableFault]) {
    let reason = faults.iter().map(ToString::to_string).collect::<Vec<String>>().join("; ");
    warn!(reason, "the server is not ready");
}

/// Logs a fault of the database or the program inside a request, at the level `ERROR`.
///
/// The words are those of the error: what failed, and what PostgreSQL or the system said. They
/// hold no value that a request sent: the server sends no code and no token to the database, only
/// the digest of a token, as a bound value, and a message of PostgreSQL about a rule names the
/// rule and not the row.
fn log_fault(task: &'static str, fault: &dyn std::fmt::Display) {
    tracing::error!(task, fault = %fault, "a request failed on a fault");
}

/// The error for a step of the database that failed inside a request, logged as [`log_fault`]
/// logs it when it is a fault and not a refusal that a rule gave.
fn database_fault(task: &'static str, error: &DbError) -> ApiError {
    let answer = ApiError::for_database(error);
    if matches!(answer, ApiError::NotReady | ApiError::Internal) {
        log_fault(task, error);
    }
    answer
}

/// The server's own id of a request, as a UUID: the one in its `x-request-id` header and its log
/// lines. The audit log records it with each event of the request.
///
/// A request always has one, made by the layers of [`with_layers`]. A request without one is a
/// fault of the program, and answered with `internal`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RequestUuid(pub(crate) Uuid);

impl<S: Send + Sync> FromRequestParts<S> for RequestUuid {
    type Rejection = ApiError;

    fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> impl std::future::Future<Output = Result<Self, ApiError>> + Send {
        let found = parts
            .extensions
            .get::<RequestId>()
            .and_then(|id| id.header_value().to_str().ok())
            .and_then(|id| Uuid::try_parse(id).ok())
            .map(Self)
            .ok_or(ApiError::Internal);
        std::future::ready(found)
    }
}

/// A JSON body of the type `T`. Any fault of the body is `bad_request`, and its reason, which can
/// quote the body, is dropped: no log line and no answer holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct JsonBody<T>(pub(crate) T);

impl<S: Send + Sync, T: DeserializeOwned> FromRequest<S> for JsonBody<T> {
    type Rejection = ApiError;

    async fn from_request(request: Request, state: &S) -> Result<Self, ApiError> {
        Json::<T>::from_request(request, state).await.map(|Json(value)| Self(value)).map_err(|_| ApiError::BadRequest)
    }
}

/// Answers a path that no route has.
async fn not_found() -> ApiError {
    ApiError::NotFound
}

/// Answers a method that the path does not take. axum adds the `allow` header.
async fn method_not_allowed() -> ApiError {
    ApiError::MethodNotAllowed
}

/// Step 1 of [`with_layers`].
fn drop_caller_request_id(mut request: Request) -> Request {
    request.headers_mut().remove(X_REQUEST_ID);
    request
}

/// The id that step 2 of [`with_layers`] stored on the request.
fn request_id(request: &Request) -> &str {
    request.extensions().get::<RequestId>().and_then(|id| id.header_value().to_str().ok()).unwrap_or_default()
}

/// The log span of one request. It holds the id, the method and the path.
///
/// The path is logged without its query string, and no header and no body is logged: later
/// steps send codes and tokens in those places. The method and the path are cut to
/// [`LOGGED_METHOD_BYTES`] and [`LOGGED_PATH_BYTES`], and [`for_the_log`] escapes what
/// would break the line.
///
/// The span has the level `ERROR` so that it exists at every log level. A span below the
/// log level is not made, and then an error line of the request would lose its request id.
fn request_span(request: &Request) -> Span {
    span!(
        Level::ERROR,
        "request",
        request_id = request_id(request),
        method = for_the_log(request.method().as_str(), LOGGED_METHOD_BYTES).as_ref(),
        path = for_the_log(request.uri().path(), LOGGED_PATH_BYTES).as_ref(),
    )
}

/// The text as a log line holds it. [`LOGGED_PATH_BYTES`] says why.
///
/// - A character that [`must_be_escaped`] is written as its escape, such as `\u{85}`. One
///   request is then one line, whatever its path holds, and a terminal can show the line.
///   JSON allows these characters as they are, so the JSON writer does not escape them.
/// - A text of more than `most` bytes, counted after the escapes, is cut: the log holds its
///   start, of at most `most` bytes, followed by `…`. The cut never splits a character or
///   an escape.
fn for_the_log(text: &str, most: usize) -> Cow<'_, str> {
    if text.len() <= most && !text.chars().any(must_be_escaped) {
        return Cow::Borrowed(text);
    }
    let mut logged = String::with_capacity(text.len().min(most).saturating_add("…".len()));
    for letter in text.chars() {
        let escaped = must_be_escaped(letter);
        let bytes = if escaped { letter.escape_default().len() } else { letter.len_utf8() };
        if logged.len().saturating_add(bytes) > most {
            logged.push('…');
            break;
        }
        if escaped {
            logged.extend(letter.escape_default());
        } else {
            logged.push(letter);
        }
    }
    Cow::Owned(logged)
}

/// Logs the one line of a finished request: its status and how long it took.
fn log_response(response: &Response, latency: Duration, _span: &Span) {
    let duration_us = u64::try_from(latency.as_micros()).unwrap_or(u64::MAX);
    info!(status = response.status().as_u16(), duration_us, "request finished");
}

/// Marks an answer that a handler or the panic layer made. It sits just inside the timeout layer.
#[derive(Debug, Clone, Copy)]
struct Answered;

/// The inner side of step 6 of [`with_layers`]: every answer that reaches the timeout layer
/// from the inside gets the mark.
fn mark_as_answered<B>(mut response: HttpResponse<B>) -> HttpResponse<B> {
    response.extensions_mut().insert(Answered);
    response
}

/// The outer side of step 6 of [`with_layers`]: an answer without the mark was made by the
/// timeout layer itself, so it gets [`ApiError::Timeout`].
///
/// The timeout layer answers with a bare 503. Without the mark, that answer could not be
/// told apart from a handler that returns 503 on its own.
fn name_the_timeout<B>(mut response: HttpResponse<B>) -> HttpResponse<B> {
    if response.extensions_mut().remove::<Answered>().is_none() {
        response.extensions_mut().insert(ApiError::Timeout);
    }
    response
}

/// Step 5 of [`with_layers`]: gives every error answer the one error body, whoever made the
/// answer.
///
/// An answer that came from an [`ApiError`] carries the error. An answer with a 4xx or 5xx
/// status that carries none gets one from [`ApiError::for_status`], and its status becomes
/// the status of that error, so that each code keeps exactly one status.
///
/// The answer keeps the headers that the inner layers set, such as `allow` on a 405. It
/// loses the headers that described the body that is replaced.
async fn write_error_body(request: Request, next: Next) -> Response {
    let request_id = request_id(&request).to_owned();
    let response = next.run(request).await;
    let status = response.status();
    let carried = response.extensions().get::<ApiError>().copied();
    let Some(error) = carried.or_else(|| ApiError::for_status(status)) else {
        return response;
    };
    if carried.is_none() {
        log_a_code_given(status, error);
    }
    let (mut inner, _replaced_body) = response.into_parts();
    for name in [CONTENT_TYPE, CONTENT_LENGTH, CONTENT_ENCODING, CONTENT_RANGE, CACHE_CONTROL] {
        inner.headers.remove(name);
    }
    let body = Json(ErrorBody::new(error, &request_id));
    let mut answer = (error.status(), [(CACHE_CONTROL, NO_STORE)], body).into_response();
    answer.headers_mut().extend(inner.headers);
    answer
}

/// The debug line of [`write_error_body`] for an error answer that came without an
/// [`ApiError`].
///
/// It is a function of its own to keep the frame of [`write_error_body`] small. `sqlx` turns on
/// the `log` feature of `tracing`, and with it every log line also builds a record for the `log`
/// crate on the stack of the function that writes the line.
fn log_a_code_given(status: StatusCode, error: ApiError) {
    debug!(
        status = status.as_u16(),
        code = error.code(),
        "an error answer did not come from the error type and was given a code"
    );
}

#[cfg(test)]
mod tests {
    use super::for_the_log;

    #[test]
    fn a_text_within_the_limit_is_logged_whole() {
        assert_eq!(for_the_log("", 4), "");
        assert_eq!(for_the_log("/abc", 4), "/abc");
        assert_eq!(for_the_log("/é", 3), "/é");
    }

    #[test]
    fn a_text_over_the_limit_is_cut_and_marked() {
        assert_eq!(for_the_log("/abcd", 4), "/abc…");
        assert_eq!(for_the_log("/abcd", 0), "…");
    }

    #[test]
    fn a_cut_never_splits_a_character() {
        // `é` is two bytes. A limit that falls inside it keeps neither of them.
        assert_eq!(for_the_log("/éé", 2), "/…");
        assert_eq!(for_the_log("/éé", 3), "/é…");
        assert_eq!(for_the_log("/éé", 4), "/é…");
    }

    #[test]
    fn a_character_that_would_break_the_line_is_logged_as_its_escape() {
        assert_eq!(
            for_the_log("/a\u{85}b\u{9b}31mc\u{2028}d\u{2029}e", 100),
            "/a\\u{85}b\\u{9b}31mc\\u{2028}d\\u{2029}e"
        );
        // The HTTP library lets none of these three through. The log would hold them as escapes too.
        assert_eq!(for_the_log("/a\nb\u{1b}[31m\u{7f}", 100), "/a\\nb\\u{1b}[31m\\u{7f}");
    }

    #[test]
    fn every_other_character_is_logged_as_it_was_sent() {
        // A quote and a backslash are left to the JSON writer, which escapes them in the line.
        for text in ["/é/日本", "/a b", "/\"quoted\"", "/back\\slash", "/\u{a0}\u{2027}\u{202a}"] {
            assert_eq!(for_the_log(text, 100), text);
        }
    }

    #[test]
    fn the_limit_counts_the_bytes_after_the_escapes_and_a_cut_never_splits_an_escape() {
        // `\u{85}` is six bytes in the log, and two as it was sent.
        assert_eq!(for_the_log("/\u{85}", 7), "/\\u{85}");
        assert_eq!(for_the_log("/\u{85}", 6), "/…");
        assert_eq!(for_the_log("/\u{85}\u{85}", 12), "/\\u{85}…");
        assert_eq!(for_the_log("/\u{85}\u{85}", 13), "/\\u{85}\\u{85}");
        assert_eq!(for_the_log("\u{2028}", 0), "…");
    }
}
