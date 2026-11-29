//! The one error type of the HTTP API.
//!
//! Every answer with a 4xx or 5xx status has the same JSON body:
//!
//! ```json
//! {"error":{"code":"not_found","request_id":"0b9f6c1e-5d0a-4f43-9d0c-2f3f6f0d7c11"}}
//! ```
//!
//! The body holds a code and no sentence. The app owns the wording and turns each code into
//! a sentence. The request id is the one in the `x-request-id` header and in the log lines
//! of the same request.
//!
//! A handler returns an [`ApiError`] and never writes this body itself. The error becomes a
//! response that has its status and no body, and the layers in [`crate::http`] write the
//! body, because they know the request id.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

/// An error that the server answers a request with.
///
/// Each error has one code, and each code has exactly one HTTP status. To add an error, add
/// a variant here and its line in the one `match` of this type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
#[non_exhaustive]
pub enum ApiError {
    /// No route has this path.
    #[error("no route has this path")]
    NotFound,
    /// The path exists and does not take this method. The answer keeps its `allow` header.
    #[error("the path does not take this method")]
    MethodNotAllowed,
    /// The request is wrong in a way that has no code of its own.
    #[error("the request cannot be used")]
    BadRequest,
    /// The server cannot do its work at the moment.
    #[error("the server is not ready")]
    NotReady,
    /// The request took longer than the server allows.
    #[error("the request took too long")]
    Timeout,
    /// The server failed while it handled the request.
    #[error("the server failed to handle the request")]
    Internal,
}

impl ApiError {
    /// The code and the status of each error. This is the only place that pairs them.
    const fn parts(self) -> (&'static str, StatusCode) {
        match self {
            Self::NotFound => ("not_found", StatusCode::NOT_FOUND),
            Self::MethodNotAllowed => ("method_not_allowed", StatusCode::METHOD_NOT_ALLOWED),
            Self::BadRequest => ("bad_request", StatusCode::BAD_REQUEST),
            Self::NotReady => ("not_ready", StatusCode::SERVICE_UNAVAILABLE),
            Self::Timeout => ("timeout", StatusCode::SERVICE_UNAVAILABLE),
            Self::Internal => ("internal", StatusCode::INTERNAL_SERVER_ERROR),
        }
    }

    /// The stable code that the error body carries.
    #[must_use]
    pub const fn code(self) -> &'static str {
        self.parts().0
    }

    /// The HTTP status of the answer.
    #[must_use]
    pub const fn status(self) -> StatusCode {
        self.parts().1
    }

    /// The error for an answer that has an error status and did not come from this type,
    /// such as a request that an axum extractor refused.
    ///
    /// 404 is [`ApiError::NotFound`] and 405 is [`ApiError::MethodNotAllowed`]. Any other
    /// 4xx is [`ApiError::BadRequest`], and any 5xx is [`ApiError::Internal`]. A status that
    /// is no error gives `None`.
    #[must_use]
    pub fn for_status(status: StatusCode) -> Option<Self> {
        if status == StatusCode::NOT_FOUND {
            Some(Self::NotFound)
        } else if status == StatusCode::METHOD_NOT_ALLOWED {
            Some(Self::MethodNotAllowed)
        } else if status.is_client_error() {
            Some(Self::BadRequest)
        } else if status.is_server_error() {
            Some(Self::Internal)
        } else {
            None
        }
    }
}

/// The response has the error's status and no body. The error itself travels in the
/// response extensions to the layer that knows the request id and writes the body.
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let mut response = self.status().into_response();
        response.extensions_mut().insert(self);
        response
    }
}

/// The JSON body of every error answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct ErrorBody<'a> {
    /// The error. It is the only key, so that an answer is an error exactly when it has it.
    pub error: ErrorDetail<'a>,
}

/// What an error answer says about the error.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct ErrorDetail<'a> {
    /// The stable code, such as `not_found`.
    pub code: &'a str,
    /// The id of the request, as in the `x-request-id` header and the log lines.
    pub request_id: &'a str,
}

impl<'a> ErrorBody<'a> {
    /// The body for `error` in answer to the request with this id.
    #[must_use]
    pub const fn new(error: ApiError, request_id: &'a str) -> Self {
        Self { error: ErrorDetail { code: error.code(), request_id } }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use axum::http::StatusCode;
    use axum::response::IntoResponse;

    use super::{ApiError, ErrorBody};

    /// Every error with the code and the status it must keep. The app depends on the codes.
    const ERRORS: [(ApiError, &str, u16); 6] = [
        (ApiError::NotFound, "not_found", 404),
        (ApiError::MethodNotAllowed, "method_not_allowed", 405),
        (ApiError::BadRequest, "bad_request", 400),
        (ApiError::NotReady, "not_ready", 503),
        (ApiError::Timeout, "timeout", 503),
        (ApiError::Internal, "internal", 500),
    ];

    #[test]
    fn each_error_has_its_code_and_its_one_status() {
        for (error, code, status) in ERRORS {
            assert_eq!(error.code(), code);
            assert_eq!(error.status().as_u16(), status);
        }
    }

    #[test]
    fn no_two_errors_share_a_code() {
        let codes: HashSet<&str> = ERRORS.iter().map(|(error, _, _)| error.code()).collect();
        assert_eq!(codes.len(), ERRORS.len());
    }

    #[test]
    fn a_code_is_lower_case_words_joined_by_underscores() {
        for (error, _, _) in ERRORS {
            let code = error.code();
            assert!(code.chars().all(|letter| letter.is_ascii_lowercase() || letter == '_'), "{code}");
            assert!(!code.starts_with('_') && !code.ends_with('_'), "{code}");
        }
    }

    #[test]
    fn the_response_has_the_status_and_carries_the_error() {
        for (error, _, status) in ERRORS {
            let response = error.into_response();
            assert_eq!(response.status().as_u16(), status);
            assert_eq!(response.extensions().get::<ApiError>(), Some(&error));
        }
    }

    #[test]
    fn a_status_without_an_error_gets_one_by_its_class() {
        let cases = [
            (StatusCode::NOT_FOUND, Some(ApiError::NotFound)),
            (StatusCode::METHOD_NOT_ALLOWED, Some(ApiError::MethodNotAllowed)),
            (StatusCode::BAD_REQUEST, Some(ApiError::BadRequest)),
            (StatusCode::UNSUPPORTED_MEDIA_TYPE, Some(ApiError::BadRequest)),
            (StatusCode::UNPROCESSABLE_ENTITY, Some(ApiError::BadRequest)),
            (StatusCode::INTERNAL_SERVER_ERROR, Some(ApiError::Internal)),
            (StatusCode::SERVICE_UNAVAILABLE, Some(ApiError::Internal)),
            (StatusCode::OK, None),
            (StatusCode::NO_CONTENT, None),
            (StatusCode::SEE_OTHER, None),
        ];
        for (status, error) in cases {
            assert_eq!(ApiError::for_status(status), error, "{status}");
        }
    }

    #[test]
    fn the_body_has_the_code_and_the_request_id_and_nothing_else() {
        let body = serde_json::to_string(&ErrorBody::new(ApiError::NotReady, "abc")).unwrap();
        assert_eq!(body, r#"{"error":{"code":"not_ready","request_id":"abc"}}"#);
    }
}
