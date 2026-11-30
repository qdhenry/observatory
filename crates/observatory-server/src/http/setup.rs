//! The routes of setup: whether the install is claimed, the setup code, where setup stands, and
//! the first account with its passkey.

use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::http::header::{CACHE_CONTROL, SET_COOKIE};
use axum::response::{AppendHeaders, IntoResponse};
use tracing::warn;

use super::{AppState, Database, JsonBody, NO_STORE, RequestUuid, database_fault, log_fault};
use crate::api::{
    AccountAnswer, AccountOptions, AccountOptionsRequest, AccountRequest, ClaimAnswer, ClaimRequest, Status,
};
use crate::db;
use crate::error::ApiError;
use crate::session::SessionCookie;
use crate::setup::account::{self, AccountError, Refusal, Typed};
use crate::setup::ticket::Token;
use crate::setup::{self, Fault, TryError};

/// `GET /api/v1/status`: whether the install is claimed.
pub(super) async fn status(State(state): State<AppState>) -> Result<impl IntoResponse, ApiError> {
    let database = state.database()?;
    let fault = |error| database_fault("tell whether it is claimed", &error);
    let mut connection = db::connection(&database.pool).await.map_err(fault)?;
    let claimed = setup::is_claimed(&mut *connection).await.map_err(fault)?;
    Ok(([(CACHE_CONTROL, NO_STORE)], Json(Status::new(claimed))))
}

/// `POST /api/v1/setup/claim`: tries the setup code of the body, and gives the browser a claim
/// ticket when it is right. [`crate::setup`] says what each answer means.
pub(super) async fn claim(
    State(state): State<AppState>,
    RequestUuid(request_id): RequestUuid,
    JsonBody(request): JsonBody<ClaimRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let database = state.database()?;
    match setup::try_code(&database.pool, &database.checks, &request.code, request_id).await {
        Ok(accepted) => {
            let issued = accepted.ticket;
            let cookie = database.cookie.set(&issued.token, issued.seconds);
            Ok(([(SET_COOKIE, cookie), (CACHE_CONTROL, NO_STORE)], Json(ClaimAnswer::new(issued.seconds))))
        }
        Err(TryError::Refused(refusal)) => Err(refusal.api_error()),
        Err(TryError::Fault(Fault::Database(error))) => Err(database_fault("try a setup code", &error)),
        Err(TryError::Fault(fault)) => {
            log_fault("try a setup code", &fault);
            Err(fault.api_error())
        }
    }
}

/// `GET /api/v1/setup`: where setup stands, for the browser that asks, by its cookies.
/// [`crate::setup::state`] says what each answer means. It reads, and changes nothing: not even
/// the use of the session.
pub(super) async fn state(State(state): State<AppState>, headers: HeaderMap) -> Result<impl IntoResponse, ApiError> {
    let database = state.database()?;
    let ticket = database.cookie.token_in(&headers);
    let session = SessionCookie::new(database.address.is_https()).token_in(&headers);
    let fault = |error| database_fault("tell where setup stands", &error);
    let mut connection = db::connection(&database.pool).await.map_err(fault)?;
    let answer = setup::state::of_a_browser(&mut connection, ticket.as_ref(), session.as_ref()).await.map_err(fault)?;
    Ok(([(CACHE_CONTROL, NO_STORE)], Json(answer)))
}

/// `POST /api/v1/setup/account/options`: the options of a new passkey for the person of the body,
/// for a browser with a valid claim ticket. [`crate::setup::account`] says what each answer means.
pub(super) async fn account_options(
    State(state): State<AppState>,
    headers: HeaderMap,
    JsonBody(request): JsonBody<AccountOptionsRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let database = state.database()?;
    let token = claim_ticket_of(database, &headers)?;
    let typed = Typed::read(&request.name, &request.email, &request.organisation_name).map_err(Refusal::api_error)?;
    drop(request);
    let party = &database.passkeys;
    // Boxed, so that the future of the statements does not make this frame larger than the gate allows.
    match Box::pin(account::options(&database.pool, party, &database.accounts, &token, typed)).await {
        Ok(made) => Ok(([(CACHE_CONTROL, NO_STORE)], Json(AccountOptions::new(made.options, made.seconds)))),
        Err(error) => Err(account_error("make the options of a passkey", error)),
    }
}

/// `POST /api/v1/setup/account`: checks the new passkey of the body against the options of the
/// browser's claim ticket, and claims the install with it. After the commit the answer sets the
/// cookie of the new session and clears the claim ticket's. [`crate::setup::account`] says what
/// each answer means.
pub(super) async fn account(
    State(state): State<AppState>,
    RequestUuid(request_id): RequestUuid,
    headers: HeaderMap,
    JsonBody(request): JsonBody<AccountRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let database = state.database()?;
    let token = claim_ticket_of(database, &headers)?;
    let party = &database.passkeys;
    let creating = account::create(&database.pool, party, &database.accounts, &token, &request.credential, request_id);
    // Boxed, as in `account_options`.
    let created = Box::pin(creating).await.map_err(|error| account_error("claim the install", error))?;
    let session = SessionCookie::new(database.address.is_https()).set(&created.session.token, created.session.seconds);
    let cookies = AppendHeaders([(SET_COOKIE, session), (SET_COOKIE, database.cookie.clear())]);
    Ok((cookies, [(CACHE_CONTROL, NO_STORE)], Json(AccountAnswer::new(created.session.seconds))))
}

/// The token of the browser's claim ticket, or `claim_ticket_expired` for a browser without one.
fn claim_ticket_of(database: &Database, headers: &HeaderMap) -> Result<Token, ApiError> {
    database.cookie.token_in(headers).ok_or(ApiError::ClaimTicketExpired)
}

/// The answer to a failed request of step 2: the refusal's error, with a log line that names the
/// check for a refused passkey, or the fault's error, logged as a fault.
fn account_error(task: &'static str, error: AccountError) -> ApiError {
    match error {
        AccountError::Refused(Refusal::Passkey(refused)) => {
            log_refused_passkey(refused.word());
            Refusal::Passkey(refused).api_error()
        }
        AccountError::Refused(refusal) => refusal.api_error(),
        AccountError::Fault(account::Fault::Database(error)) => database_fault(task, &error),
        AccountError::Fault(fault) => {
            log_fault(task, &fault);
            fault.api_error()
        }
    }
}

/// The line of a new passkey that failed a check, at the level `WARN`: the one word of the check
/// ([`crate::passkey::Refused::word`]), and nothing that the browser sent.
fn log_refused_passkey(reason: &'static str) {
    warn!(reason, "a new passkey was refused");
}
