//! The routes of signing in and out, and of who is signed in. [`crate::sign_in`] says what each
//! answer means.

use axum::Json;
use axum::extract::State;
use axum::http::header::{CACHE_CONTROL, SET_COOKIE};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{AppendHeaders, IntoResponse};
use tracing::warn;

use super::{AppState, Database, JsonBody, NO_STORE, RequestUuid, database_fault, log_fault};
use crate::api::{NoFields, SignInAnswer, SignInOptions, SignInRequest, TypedRecoveryCode};
use crate::error::ApiError;
use crate::recovery::Typed;
use crate::session::SessionCookie;
use crate::sign_in::{self, Cookies, Presented, Refusal, SignInCookie, SignInError};

/// `POST /api/v1/sign-in/options`: the options of a sign-in, and the cookie that carries their
/// signed state. It takes the place of the browser's earlier cookie, if any.
pub(super) async fn options(
    State(state): State<AppState>,
    JsonBody(NoFields {}): JsonBody<NoFields>,
) -> Result<impl IntoResponse, ApiError> {
    let database = state.database()?;
    let cookie = sign_in_cookie(database);
    let offered = sign_in::options(&database.passkeys, &database.sign_ins).map_err(|fault| {
        log_fault("make the options of a sign-in", &fault);
        fault.api_error()
    })?;
    let set = cookie.set(&offered.sealed, offered.seconds);
    Ok(([(SET_COOKIE, set), (CACHE_CONTROL, NO_STORE)], Json(SignInOptions::new(offered.options, offered.seconds))))
}

/// `POST /api/v1/sign-in`: checks the passkey's answer of the body against the options of the
/// browser's cookie, and the body's recovery code when the account needs one, and signs the person in. After the commit the answer sets the cookie of the
/// new session and clears the options' cookie.
pub(super) async fn sign_in(
    State(state): State<AppState>,
    RequestUuid(request_id): RequestUuid,
    headers: HeaderMap,
    JsonBody(request): JsonBody<Box<SignInRequest>>,
) -> Result<impl IntoResponse, ApiError> {
    let database = state.database()?;
    let cookie = sign_in_cookie(database);
    let sealed = cookie.value_in(&headers).ok_or(ApiError::SignInExpired)?;
    let sessions = session_cookie(database);
    let cookies = Cookies::new(sealed, sessions.token_in(&headers));
    let presented = proofs_of(request);
    let finishing =
        sign_in::finish(&database.pool, &database.passkeys, &database.sign_ins, cookies, presented, request_id);
    // Boxed, so that the future of the statements does not make this frame larger than the gate allows.
    let signed_in = Box::pin(finishing).await.map_err(sign_in_error)?;
    let session = sessions.set(&signed_in.session.token, signed_in.session.seconds);
    let cookies = AppendHeaders([(SET_COOKIE, session), (SET_COOKIE, cookie.clear())]);
    Ok((cookies, [(CACHE_CONTROL, NO_STORE)], Json(SignInAnswer::new(signed_in.session.seconds))))
}

/// `GET /api/v1/me`: who is signed in on this browser, as a use of its session; `not_signed_in`
/// for a browser without a live session.
pub(super) async fn me(State(state): State<AppState>, headers: HeaderMap) -> Result<impl IntoResponse, ApiError> {
    let database = state.database()?;
    let token = session_cookie(database).token_in(&headers).ok_or(ApiError::NotSignedIn)?;
    let me = Box::pin(sign_in::who_is_signed_in(&database.pool, &token))
        .await
        .map_err(|error| database_fault("tell who is signed in", &error))?
        .ok_or(ApiError::NotSignedIn)?;
    Ok(([(CACHE_CONTROL, NO_STORE)], Json(me)))
}

/// `POST /api/v1/sign-out`: ends the browser's session, if it has one, and clears its cookie. A
/// browser without a session, or whose session ended already, gets the same answer.
pub(super) async fn sign_out(
    State(state): State<AppState>,
    RequestUuid(request_id): RequestUuid,
    headers: HeaderMap,
    JsonBody(NoFields {}): JsonBody<NoFields>,
) -> Result<impl IntoResponse, ApiError> {
    let database = state.database()?;
    let sessions = session_cookie(database);
    if let Some(token) = sessions.token_in(&headers) {
        Box::pin(sign_in::sign_out(&database.pool, &token, request_id))
            .await
            .map_err(|error| database_fault("sign out", &error))?;
    }
    Ok((StatusCode::NO_CONTENT, [(SET_COOKIE, sessions.clear()), (CACHE_CONTROL, NO_STORE)]))
}

/// The proofs that the body `request` brings: the passkey's answer, and its recovery code, read
/// here from the typed text, which is wiped as it is dropped.
fn proofs_of(request: Box<SignInRequest>) -> Presented {
    let SignInRequest { credential, recovery_code, .. } = *request;
    let typed = Typed::read(recovery_code.as_ref().map(TypedRecoveryCode::as_typed));
    Presented::new(Box::new(credential), typed)
}

/// The cookie of a sign-in's options at this server's address.
const fn sign_in_cookie(database: &Database) -> SignInCookie {
    SignInCookie::new(database.address.is_https())
}

/// The session's cookie at this server's address.
const fn session_cookie(database: &Database) -> SessionCookie {
    SessionCookie::new(database.address.is_https())
}

/// The answer to a failed sign-in: the refusal's error, with a log line that names the check for a
/// refused passkey, or the fault's error, logged as a fault.
fn sign_in_error(error: SignInError) -> ApiError {
    match error {
        SignInError::Refused(refusal) => {
            match refusal {
                Refusal::Passkey { refused, recorded } => log_refused_sign_in(refused.word(), recorded),
                Refusal::RecoveryCodeNeeded { recorded } => log_refused_sign_in("recovery_code_needed", recorded),
                Refusal::RecoveryCodeWrong { recorded } => log_refused_sign_in("recovery_code_wrong", recorded),
                _ => {}
            }
            refusal.api_error()
        }
        SignInError::Fault(sign_in::Fault::Database(error)) => database_fault("sign in", &error),
        SignInError::Fault(fault) => {
            log_fault("sign in", &fault);
            fault.api_error()
        }
    }
}

/// The line of a sign-in whose passkey's answer was refused, or whose passkey passed and which was
/// refused for its recovery code, at the level `WARN`: the one word of the check
/// ([`crate::passkey::SignInRefused::word`]) or of the code's refusal, whether the audit log
/// recorded it, and nothing that the browser sent.
fn log_refused_sign_in(reason: &'static str, recorded: bool) {
    warn!(reason, recorded, "a sign-in was refused");
}
