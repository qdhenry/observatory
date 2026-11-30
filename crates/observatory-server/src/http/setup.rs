//! The routes of setup's first step: whether the install is claimed, and the setup code.

use axum::Json;
use axum::extract::State;
use axum::http::header::{CACHE_CONTROL, SET_COOKIE};
use axum::response::IntoResponse;

use super::{AppState, JsonBody, NO_STORE, RequestUuid, database_fault, log_fault};
use crate::api::{ClaimAnswer, ClaimRequest, Status};
use crate::db;
use crate::error::ApiError;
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
