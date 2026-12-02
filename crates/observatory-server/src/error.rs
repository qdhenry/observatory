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
//!
//! # The codes
//!
//! | Code | Status | When |
//! |---|---|---|
//! | `not_found` | 404 | No route has the path |
//! | `method_not_allowed` | 405 | The path does not take the method |
//! | `bad_request` | 400 | The request cannot be read: a body that is not JSON, not of the type `application/json`, larger than its route takes, or without a field it needs or with one it does not know. Also any other fault of the request without a code of its own |
//! | `not_ready` | 503 | The server cannot do its work at the moment: it is stopping, it has no database (`serve --local`), the database cannot be reached, or a table is missing because the database is not migrated |
//! | `timeout` | 503 | The request took longer than 30 seconds |
//! | `internal` | 500 | The server failed, also on a fault of the program |
//! | `setup_code_malformed` | 422 | What was typed has not the form of a setup code: 8 letters and digits. It is no wrong try |
//! | `setup_code_wrong` | 403 | The setup code is not the open one. It is a wrong try |
//! | `setup_code_expired` | 410 | No setup code is open, or the open one has expired: none was made, it expired, or it was cancelled after 30 wrong tries. A new one is made on the server. A code that was replaced is a wrong code, as the code that replaced it is open |
//! | `already_claimed` | 409 | The install is claimed |
//! | `busy` | 503 | The server checks one setup code at a time, and this try waited 10 seconds for its turn, or 5 seconds for the lock of the code. It was not checked, and is no wrong try. Try again in a moment |
//! | `wrong_host` | 421 | A request of the API whose `Host` is not the host of `public_address` in the settings: the address in the browser is not the install's, or the request came another way |
//! | `wrong_origin` | 403 | A request of the API that changes something and whose `Origin` is not `public_address`: another site's page sent it |
//! | `claim_ticket_expired` | 403 | Step 2 of setup, and the browser holds no valid claim ticket: no cookie, one the server does not know, or one whose 30 minutes are over. The setup code is typed again |
//! | `name_malformed` | 422 | Step 2: the person's name is empty, longer than 200 characters, or holds a control character, a line break or a character that turns the direction of the text |
//! | `email_malformed` | 422 | Step 2: the work email is longer than 254 characters, has not exactly one `@`, has no dot after it, has an empty part between dots, or holds white space or such a character |
//! | `organisation_name_malformed` | 422 | Step 2: the company's name breaks the rules of the person's name |
//! | `passkey_expired` | 410 | Step 2: no passkey options wait for the browser's claim ticket. They were used by an earlier answer, they ran out with the ticket, or the server restarted. New options are asked for |
//! | `passkey_refused` | 403 | Step 2: the new passkey failed a check: another challenge, another origin, another relying party, no check of the person, an algorithm that was not offered, or an answer that cannot be read |
//! | `passkey_not_discoverable` | 422 | Step 2: the browser says that the new passkey cannot be found without a typed name, so sign-in could never use it |
//! | `passkey_busy` | 503 | Step 2: the server keeps as many passkey options as it may, a claim is under way, or the claim waited 5 seconds for the lock of the setup code. Nothing was made. Try again in a moment |
//! | `claimed_by_you` | 409 | Step 2: the install was claimed by a claim of this browser's own claim ticket, within the ticket's 30 minutes, whose answer the browser did not get. The account exists, and the person signs in with the passkey they made. No session is given |
//! | `sign_in_expired` | 410 | Sign-in: the browser's cookie holds no sign-in options that this server signed and that still work, or the answer is for other options than its newest. A passkey that passed used them, they ran out after 10 minutes, newer options of this browser took their place, or the server restarted. New options are asked for |
//! | `sign_in_refused` | 403 | Sign-in: the passkey did not sign the person in. One code for every failure after the options were found, so that no answer tells whether a passkey, an account or a user handle exists |
//! | `sign_in_busy` | 503 | Sign-in: the sign-in waited 5 seconds for the lock of the passkey, which another sign-in or a reset held, or 65536 sign-ins passed in the last 10 minutes. Nothing was written. Try again in a moment |
//! | `recovery_code_required` | 401 | Sign-in: the passkey passed, and the account is the emergency account while single sign-on works, so it needs a recovery code too, and the request had none (step D3). The page asks for new options, and the person uses the passkey again, with a code. Was "Until step D3 the server takes none, so this account cannot sign in then" until step D3 |
//! | `recovery_code_wrong` | 403 | Sign-in: the passkey passed, the account needs a recovery code, and the one of the request is wrong, was used already or replaced, or has not the form of a code. One code for all of them, so that no answer tells which. Nothing counts these tries ([`crate::recovery`]) |
//! | `not_signed_in` | 401 | A request that acts for a person, from a browser that is not signed in: no session cookie, a session the server does not know, or one that ended after 12 hours without use or 7 days in all |
//! | `reset_code_malformed` | 422 | A reset: what was typed has not the form of a reset code, which is a setup code's: 8 letters and digits. It is no wrong try |
//! | `reset_code_wrong` | 403 | A reset: the reset code is not the open one. It is a wrong try, and the 30th cancels the code |
//! | `reset_code_expired` | 410 | A reset: no reset code is open, or the open one has expired: none was made, it was used, it expired after 24 hours, or it was cancelled after 30 wrong tries. A new one is made on the server. A code that was replaced is a wrong code, as the code that replaced it is open |
//!
//! The two routes of a reset (`crate::reset`) answer the four codes of a passkey too, `passkey_expired`,
//! `passkey_refused`, `passkey_not_discoverable` and `passkey_busy`, where step 2 reads "claim
//! ticket" and "claim" as "reset code" and "reset"; and `not_found` while the install is not claimed.
//!
//! # Faults of the database
//!
//! [`ApiError::for_database`] turns a failed statement into a code. A database that cannot be
//! reached is `not_ready`. A broken rule whose name says what is wrong with the request has the
//! code that [`RULES`] gives it. Every other fault is a fault of the program, and `internal`: the
//! rules of the audit log, for example, break only when the program is wrong.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::db::DbError;

pub use code::ApiError;

/// The error type alone, in a module of its own, so that the one expectation of a lint below covers
/// the TypeScript type that the tests derive from it, and nothing else.
mod code {
    // The derive of `ts-rs` writes the type in one function that builds a value for each variant at
    // once, as an array that it joins. With more than 20 variants that function is larger than the gate's 4 KiB
    // (`large_stack_frames`). It is compiled only for the tests, which write the app's types, and runs
    // once there; the program never holds it. The derived code is outside this crate's reach, and lint
    // levels on the enum do not reach the impl that the derive adds beside it, so the expectation sits
    // on this module, which holds the enum and nothing else.
    #![cfg_attr(
        test,
        expect(
            clippy::large_stack_frames,
            reason = "the derive of ts-rs builds a value of every variant in one function, compiled only for the tests"
        )
    )]

    /// An error that the server answers a request with.
    ///
    /// Each error has one code, and each code has exactly one HTTP status. To add an error, add
    /// a variant here, its line in the one `match` of this type, and its line in `ERRORS`. Its
    /// code must be the variant's name in snake case: the app's TypeScript type `ErrorCode` is made
    /// from the names, and a test holds the two to each other. The app needs a sentence for the new
    /// code before its own checks pass again.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
    #[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = crate::typescript::export_to(), rename = "ErrorCode", rename_all = "snake_case"))]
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
        /// What was typed has not the form of a setup code.
        #[error("what was typed has not the form of a setup code")]
        SetupCodeMalformed,
        /// The setup code is not the open one.
        #[error("the setup code is wrong")]
        SetupCodeWrong,
        /// No setup code is open, or the open one has expired.
        #[error("no setup code is open, or it has expired")]
        SetupCodeExpired,
        /// The install is claimed already.
        #[error("the install is claimed already")]
        AlreadyClaimed,
        /// The server is busy with other tries of a setup code, so this one was not made.
        #[error("the server is busy with other tries")]
        Busy,
        /// The request's `Host` is not the host of the public address.
        #[error("the request was sent to another host than the install's")]
        WrongHost,
        /// The request's `Origin` is not the public address.
        #[error("the request came from another site's page")]
        WrongOrigin,
        /// The browser holds no valid claim ticket for step 2 of setup.
        #[error("the browser holds no valid claim ticket")]
        ClaimTicketExpired,
        /// The person's name breaks the rules of a name.
        #[error("the name breaks the rules of a name")]
        NameMalformed,
        /// The work email breaks the rules of an email.
        #[error("the work email breaks the rules of an email")]
        EmailMalformed,
        /// The company's name breaks the rules of a name.
        #[error("the company's name breaks the rules of a name")]
        OrganisationNameMalformed,
        /// No passkey options wait for the browser's claim ticket.
        #[error("no passkey options wait for this browser")]
        PasskeyExpired,
        /// The new passkey failed a check.
        #[error("the new passkey failed a check")]
        PasskeyRefused,
        /// The browser says that the new passkey cannot be found without a typed name.
        #[error("the new passkey is not discoverable")]
        PasskeyNotDiscoverable,
        /// The server is busy with other passkeys, so the request made nothing.
        #[error("the server is busy with other passkeys")]
        PasskeyBusy,
        /// The install was claimed with this browser's own claim ticket.
        #[error("the install was claimed with this browser's claim ticket")]
        ClaimedByYou,
        /// The browser holds no sign-in options that work, or the answer is for other options.
        #[error("the browser holds no sign-in options that work")]
        SignInExpired,
        /// The passkey did not sign the person in.
        #[error("the passkey did not sign the person in")]
        SignInRefused,
        /// The sign-in waited too long for the lock of the passkey, so it made nothing.
        #[error("the server is busy with other sign-ins")]
        SignInBusy,
        /// The emergency account needs a recovery code beside its passkey while single sign-on works.
        #[error("the account needs a recovery code beside its passkey")]
        RecoveryCodeRequired,
        /// The recovery code of a sign-in is wrong, used already, or not of a code's form.
        #[error("the recovery code is wrong or was used already")]
        RecoveryCodeWrong,
        /// The browser is not signed in.
        #[error("the browser is not signed in")]
        NotSignedIn,
        /// What was typed has not the form of a reset code.
        #[error("what was typed has not the form of a reset code")]
        ResetCodeMalformed,
        /// The reset code is not the open one.
        #[error("the reset code is wrong")]
        ResetCodeWrong,
        /// No reset code is open, or the open one has expired.
        #[error("no reset code is open, or it has expired")]
        ResetCodeExpired,
    }
}

/// Every error with the code and the status it must keep, once each, in the order of the variants.
///
/// Clients depend on the codes: the app's TypeScript type `ErrorCode` is made from the variants'
/// names, and the app has a sentence for each code. The HTTP tests go through the list to check
/// that each error a handler returns gets its status and the one body.
///
/// The list stands apart from the one `match` that gives each error its code and its status, on
/// purpose: the tests hold the two to each other, so a code or a status changed in one place alone
/// fails them. A test also holds the list to the variants as `ts-rs` reads them, so a variant that
/// is missing here fails too.
pub const ERRORS: [(ApiError, &str, u16); 31] = [
    (ApiError::NotFound, "not_found", 404),
    (ApiError::MethodNotAllowed, "method_not_allowed", 405),
    (ApiError::BadRequest, "bad_request", 400),
    (ApiError::NotReady, "not_ready", 503),
    (ApiError::Timeout, "timeout", 503),
    (ApiError::Internal, "internal", 500),
    (ApiError::SetupCodeMalformed, "setup_code_malformed", 422),
    (ApiError::SetupCodeWrong, "setup_code_wrong", 403),
    (ApiError::SetupCodeExpired, "setup_code_expired", 410),
    (ApiError::AlreadyClaimed, "already_claimed", 409),
    (ApiError::Busy, "busy", 503),
    (ApiError::WrongHost, "wrong_host", 421),
    (ApiError::WrongOrigin, "wrong_origin", 403),
    (ApiError::ClaimTicketExpired, "claim_ticket_expired", 403),
    (ApiError::NameMalformed, "name_malformed", 422),
    (ApiError::EmailMalformed, "email_malformed", 422),
    (ApiError::OrganisationNameMalformed, "organisation_name_malformed", 422),
    (ApiError::PasskeyExpired, "passkey_expired", 410),
    (ApiError::PasskeyRefused, "passkey_refused", 403),
    (ApiError::PasskeyNotDiscoverable, "passkey_not_discoverable", 422),
    (ApiError::PasskeyBusy, "passkey_busy", 503),
    (ApiError::ClaimedByYou, "claimed_by_you", 409),
    (ApiError::SignInExpired, "sign_in_expired", 410),
    (ApiError::SignInRefused, "sign_in_refused", 403),
    (ApiError::SignInBusy, "sign_in_busy", 503),
    (ApiError::RecoveryCodeRequired, "recovery_code_required", 401),
    (ApiError::RecoveryCodeWrong, "recovery_code_wrong", 403),
    (ApiError::NotSignedIn, "not_signed_in", 401),
    (ApiError::ResetCodeMalformed, "reset_code_malformed", 422),
    (ApiError::ResetCodeWrong, "reset_code_wrong", 403),
    (ApiError::ResetCodeExpired, "reset_code_expired", 410),
];

/// The rules of the database whose names say what is wrong with a request, and the error of each.
///
/// The first five mean that the install is claimed, or that the setup code expired, while the
/// request was under way. Step D1's claim meets them when two claims race; the earlier steps check
/// first and meet them only in such a race. The last two are the rules of a passkey's credential
/// id: empty, longer than 1023 bytes, or another passkey's. The checks of `crate::passkey` come
/// first; these stand behind them, so that no answer a client crafts is `internal` (step D1, and
/// the new passkey of step D4). A test holds each name to a rule of the schema.
pub const RULES: [(&str, ApiError); 7] = [
    ("organisation_one_per_install", ApiError::AlreadyClaimed),
    ("setup_code_used_once", ApiError::AlreadyClaimed),
    ("account_one_emergency", ApiError::AlreadyClaimed),
    ("role_grant_one_by_the_claim", ApiError::AlreadyClaimed),
    ("setup_code_used_before_it_expires", ApiError::SetupCodeExpired),
    ("passkey_credential_id_length", ApiError::PasskeyRefused),
    ("passkey_credential_id_unique", ApiError::PasskeyRefused),
];

/// SQLSTATEs of a database that cannot do its work at the moment, though nothing is wrong with
/// the statement: the classes 08 (the connection), 53 (out of resources) and 57P (the server
/// stops or starts), 40001 and 40P01 (a transaction that must be tried again), and 42P01 (a
/// table that does not exist, because the database is not migrated for this program).
const UNAVAILABLE: [&str; 6] = ["08", "53", "57P", "40001", "40P01", "42P01"];

/// SQLSTATE of a statement that waited for a lock longer than its `lock_timeout`. The try of a
/// setup code ([`crate::setup`]) and the claim of step 2 ([`crate::setup::account`]) set one, and
/// each waits only for the lock of the setup code, so it means that this lock was held too long.
/// A sign-in ([`crate::sign_in`]) sets one too, and waits for the locks of the passkey and of the
/// browser's earlier session: it answers `sign_in_busy` in place of `busy`. So does the reset of
/// the first org admin ([`crate::reset`]), which waits for the lock of the reset code and for a
/// lock that a sign-in holds, as that of a passkey: it answers `passkey_busy` in place of `busy`.
const LOCK_NOT_AVAILABLE: &str = "55P03";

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
            Self::SetupCodeMalformed => ("setup_code_malformed", StatusCode::UNPROCESSABLE_ENTITY),
            Self::SetupCodeWrong => ("setup_code_wrong", StatusCode::FORBIDDEN),
            Self::SetupCodeExpired => ("setup_code_expired", StatusCode::GONE),
            Self::AlreadyClaimed => ("already_claimed", StatusCode::CONFLICT),
            Self::Busy => ("busy", StatusCode::SERVICE_UNAVAILABLE),
            Self::WrongHost => ("wrong_host", StatusCode::MISDIRECTED_REQUEST),
            Self::WrongOrigin => ("wrong_origin", StatusCode::FORBIDDEN),
            Self::ClaimTicketExpired => ("claim_ticket_expired", StatusCode::FORBIDDEN),
            Self::NameMalformed => ("name_malformed", StatusCode::UNPROCESSABLE_ENTITY),
            Self::EmailMalformed => ("email_malformed", StatusCode::UNPROCESSABLE_ENTITY),
            Self::OrganisationNameMalformed => ("organisation_name_malformed", StatusCode::UNPROCESSABLE_ENTITY),
            Self::PasskeyExpired => ("passkey_expired", StatusCode::GONE),
            Self::PasskeyRefused => ("passkey_refused", StatusCode::FORBIDDEN),
            Self::PasskeyNotDiscoverable => ("passkey_not_discoverable", StatusCode::UNPROCESSABLE_ENTITY),
            Self::PasskeyBusy => ("passkey_busy", StatusCode::SERVICE_UNAVAILABLE),
            Self::ClaimedByYou => ("claimed_by_you", StatusCode::CONFLICT),
            Self::SignInExpired => ("sign_in_expired", StatusCode::GONE),
            Self::SignInRefused => ("sign_in_refused", StatusCode::FORBIDDEN),
            Self::SignInBusy => ("sign_in_busy", StatusCode::SERVICE_UNAVAILABLE),
            Self::RecoveryCodeRequired => ("recovery_code_required", StatusCode::UNAUTHORIZED),
            Self::RecoveryCodeWrong => ("recovery_code_wrong", StatusCode::FORBIDDEN),
            Self::NotSignedIn => ("not_signed_in", StatusCode::UNAUTHORIZED),
            Self::ResetCodeMalformed => ("reset_code_malformed", StatusCode::UNPROCESSABLE_ENTITY),
            Self::ResetCodeWrong => ("reset_code_wrong", StatusCode::FORBIDDEN),
            Self::ResetCodeExpired => ("reset_code_expired", StatusCode::GONE),
        }
    }

    /// The error for a step of the database that failed: `not_ready` when no connection could be
    /// had ([`crate::db::connection`]) or the database cannot work at the moment, the error of a
    /// rule of [`RULES`], and `internal` for every other fault.
    #[must_use]
    pub fn for_database(error: &DbError) -> Self {
        match error {
            // No connection could be had: the database is gone, refuses the login, or failed the
            // check of a new connection. Each is a fault that a person fixes on the server.
            DbError::Connect { .. } => Self::NotReady,
            DbError::Statement { source, .. } => Self::for_statement(source),
            _ => Self::Internal,
        }
    }

    /// The error for a statement that failed, as [`ApiError::for_database`] gives it.
    fn for_statement(error: &sqlx::Error) -> Self {
        match error {
            sqlx::Error::Database(database) => {
                if database.code().as_deref() == Some(LOCK_NOT_AVAILABLE) {
                    return Self::Busy;
                }
                let unavailable =
                    database.code().is_some_and(|code| UNAVAILABLE.iter().any(|start| code.starts_with(start)));
                if unavailable {
                    return Self::NotReady;
                }
                let rule = database.constraint();
                RULES.iter().find(|(name, _)| Some(*name) == rule).map_or(Self::Internal, |(_, error)| *error)
            }
            // The pool waited for a connection in vain, as when the database is gone; or a new
            // connection was refused by the check of its role, which a person must fix.
            sqlx::Error::Io(_)
            | sqlx::Error::PoolTimedOut
            | sqlx::Error::PoolClosed
            | sqlx::Error::WorkerCrashed
            | sqlx::Error::Configuration(_) => Self::NotReady,
            _ => Self::Internal,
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
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = crate::typescript::export_to()))]
#[non_exhaustive]
pub struct ErrorBody<'a> {
    /// The error. It is the only key, so that an answer is an error exactly when it has it.
    pub error: ErrorDetail<'a>,
}

/// What an error answer says about the error.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = crate::typescript::export_to()))]
#[non_exhaustive]
pub struct ErrorDetail<'a> {
    /// The stable code, such as `not_found`.
    #[cfg_attr(test, ts(as = "ApiError"))]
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

    use super::{ApiError, ERRORS, ErrorBody, RULES};
    use crate::db::DbError;

    #[test]
    fn each_error_has_its_code_and_its_one_status() {
        for (error, code, status) in ERRORS {
            assert_eq!(error.code(), code);
            assert_eq!(error.status().as_u16(), status);
        }
    }

    #[test]
    fn the_list_of_every_error_is_the_list_above_in_its_order() {
        // `ts-rs` reads every variant of the type, in its order: the list must hold each one, once,
        // in the same order, with the code that `ts-rs` gives it, which the app's type then has.
        let codes: Vec<&str> = ERRORS.iter().map(|(error, _, _)| error.code()).collect();
        assert_eq!(typescript_codes(), codes, "ERRORS must list every variant, in order, with the code ts-rs gives it");
    }

    #[test]
    fn a_database_that_cannot_be_reached_is_not_ready_and_any_other_fault_is_internal() {
        let statement = |source| DbError::Statement { task: "test", source };
        let connect = |source| DbError::Connect { user: "observatory_app".to_owned(), source };
        for error in [
            statement(sqlx::Error::PoolTimedOut),
            statement(sqlx::Error::PoolClosed),
            statement(sqlx::Error::Io(std::io::Error::from(std::io::ErrorKind::ConnectionReset))),
            connect(sqlx::Error::Io(std::io::Error::from(std::io::ErrorKind::ConnectionRefused))),
            connect(sqlx::Error::Configuration("the role is wrong".into())),
        ] {
            assert_eq!(ApiError::for_database(&error), ApiError::NotReady, "{error}");
        }
        for error in [
            statement(sqlx::Error::RowNotFound),
            statement(sqlx::Error::Protocol("odd".to_owned())),
            DbError::Random(getrandom::Error::UNSUPPORTED),
        ] {
            assert_eq!(ApiError::for_database(&error), ApiError::Internal, "{error}");
        }
    }

    #[test]
    fn the_rules_that_say_what_is_wrong_are_claimed_expired_or_a_refused_passkey_and_no_other() {
        for (name, error) in RULES {
            assert!(
                matches!(error, ApiError::AlreadyClaimed | ApiError::SetupCodeExpired | ApiError::PasskeyRefused),
                "{name}"
            );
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

    /// The codes as the app's TypeScript type `ErrorCode` names them, in the order of the variants.
    ///
    /// `ts-rs` makes the type from the variants' names, and not from [`ApiError::code`], so
    /// `the_list_of_every_error_is_the_list_above_in_its_order` holds the two to each other.
    fn typescript_codes() -> Vec<String> {
        let union = <ApiError as ts_rs::TS>::inline(&ts_rs::Config::new());
        union.split(" | ").map(|code| code.trim_matches('"').to_owned()).collect()
    }

    /// Writes `errorCodes.ts`: every code as a list that the app's code can go through. A type
    /// has no value at run time, so the app's test that each code has a sentence reads this.
    ///
    /// The name starts as the tests that `ts-rs` makes do, so that
    /// `scripts/check_generated_types.py` runs this test with them.
    #[test]
    fn export_bindings_error_codes() {
        let list: Vec<String> = typescript_codes().iter().map(|code| format!("\"{code}\"")).collect();
        let text = format!(
            "// This file was generated from crates/observatory-server/src/error.rs. Do not edit this file manually.\n\
             import type {{ ErrorCode }} from \"./ErrorCode\";\n\
             \n\
             /**\n * Every code of an error answer, in the order of the server's error type.\n */\n\
             export const errorCodes: readonly ErrorCode[] = [{}];\n",
            list.join(", ")
        );
        let folder = crate::typescript::folder();
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("errorCodes.ts"), text).unwrap();
    }
}
