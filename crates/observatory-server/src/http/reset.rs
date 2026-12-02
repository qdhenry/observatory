//! The two routes of a reset of the first org admin. [`crate::reset`] says what each answer means.

use axum::Json;
use axum::extract::State;
use axum::http::header::CACHE_CONTROL;
use axum::response::IntoResponse;
use tracing::warn;

use super::{AppState, JsonBody, NO_STORE, RequestUuid, log_fault};
use crate::api::reset::{ResetOptionsRequest, ResetRequest};
use crate::api::{AccountOptions, NoFields};
use crate::error::ApiError;
use crate::reset::{self, Refusal, ResetError};

/// `POST /api/v1/reset/options`: the options of a new passkey for the account that the reset code
/// of the body names. It sets no cookie.
pub(super) async fn options(
    State(state): State<AppState>,
    RequestUuid(request_id): RequestUuid,
    JsonBody(request): JsonBody<ResetOptionsRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let database = state.database()?;
    let asking = reset::options(&database.pool, &database.passkeys, &database.resets, &request.code, request_id);
    // Boxed, so that the future of the statements does not make this frame larger than the gate allows.
    match Box::pin(asking).await {
        Ok(made) => Ok(([(CACHE_CONTROL, NO_STORE)], Json(AccountOptions::new(made.options, made.seconds)))),
        Err(error) => Err(reset_error("make the options of a reset's passkey", error)),
    }
}

/// `POST /api/v1/reset`: checks the reset code of the body again and its new passkey against the
/// options of the code, and resets the account. It starts no session and sets no cookie: the
/// person signs in with the new passkey.
pub(super) async fn reset(
    State(state): State<AppState>,
    RequestUuid(request_id): RequestUuid,
    JsonBody(request): JsonBody<Box<ResetRequest>>,
) -> Result<impl IntoResponse, ApiError> {
    let database = state.database()?;
    let finishing = reset::finish(
        &database.pool,
        &database.passkeys,
        &database.resets,
        &request.code,
        &request.credential,
        request_id,
    );
    // Boxed, as in `options`.
    Box::pin(finishing).await.map_err(|error| reset_error("reset the first org admin", error))?;
    Ok(([(CACHE_CONTROL, NO_STORE)], Json(NoFields::new())))
}

/// The answer to a failed request of a reset: the refusal's error, with a log line that names the
/// check for a refused passkey, or the fault's error, logged as a fault.
fn reset_error(task: &'static str, error: ResetError) -> ApiError {
    match error {
        ResetError::Refused(Refusal::Passkey(refused)) => {
            log_refused_passkey(refused.word());
            Refusal::Passkey(refused).api_error()
        }
        ResetError::Refused(refusal) => refusal.api_error(),
        // Every fault is logged, and answered `not_ready` or `internal`: a rule of the database
        // that a request can break is a refusal by then (`crate::reset`).
        ResetError::Fault(fault) => {
            log_fault(task, &fault);
            fault.api_error()
        }
    }
}

/// The line of a reset's new passkey that failed a check, at the level `WARN`: the one word of the
/// check ([`crate::passkey::Refused::word`]), and nothing that the browser sent.
fn log_refused_passkey(reason: &'static str) {
    warn!(reason, "the new passkey of a reset was refused");
}
