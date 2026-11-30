//! The JSON shapes of the API: the body of each request, and of each answer that is no error.
//!
//! The app's types are made from these (step F1 of the plan), so each is a plain struct with
//! `serde`, and its JSON shape stays as it is. A field is added, never renamed or removed. Every
//! error answer has the one shape of [`crate::error::ErrorBody`], with a code from
//! [`crate::error::ApiError`].
//!
//! | Request | Body | Answer |
//! |---|---|---|
//! | `GET /api/v1/status` | None | 200 [`Status`] |
//! | `POST /api/v1/setup/claim` | [`ClaimRequest`], as `application/json`, at most [`crate::http::LARGEST_BODY`] bytes | 200 [`ClaimAnswer`] and the cookie of the claim ticket |
//!
//! A body with a field that its struct does not have is refused, as a body without a field that
//! it needs is. `serde` also reads a JSON list of the values in the order of the fields, such as
//! `["K7QM-4XPA"]`; the app sends an object, and the list says nothing more.

use std::fmt;

use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, ZeroizeOnDrop};

/// The answer to `GET /api/v1/status`: `{"claimed":false}`.
///
/// It says only whether the install is claimed, which anyone may know: the setup screen and the
/// sign-in screen both start from it, and so does the host tool's `status`. It says nothing about
/// the setup code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = crate::typescript::export_to()))]
#[non_exhaustive]
pub struct Status {
    /// Whether the install is claimed: its first org admin has been made with the setup code.
    /// Once it is `true`, it never becomes `false` again.
    pub claimed: bool,
}

impl Status {
    /// The status of an install that is claimed when `claimed` says so.
    #[must_use]
    pub const fn new(claimed: bool) -> Self {
        Self { claimed }
    }
}

/// The body of `POST /api/v1/setup/claim`: `{"code":"K7QM-4XPA"}`.
///
/// Its `Debug` form hides the code.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = crate::typescript::export_to()))]
#[non_exhaustive]
pub struct ClaimRequest {
    /// The setup code as the person typed it. Small letters, spaces, a missing hyphen and the
    /// letters `O`, `I` and `L` in place of the digits `0` and `1` are all read as the code.
    pub code: String,
}

impl ClaimRequest {
    /// The body for the typed code `code`.
    #[must_use]
    pub const fn new(code: String) -> Self {
        Self { code }
    }
}

/// The typed code is wiped from memory when the body is dropped. The bytes of the request as they
/// came in, which the HTTP library holds, are not.
impl Drop for ClaimRequest {
    fn drop(&mut self) {
        self.code.zeroize();
    }
}

impl ZeroizeOnDrop for ClaimRequest {}

impl fmt::Debug for ClaimRequest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("ClaimRequest").field("code", &"hidden").finish()
    }
}

/// The answer to a correct setup code: `{"ticket_expires_in_seconds":1800}`.
///
/// The answer also sets the cookie of the claim ticket, which the browser sends with step 2 of
/// setup ([`crate::setup::ticket`]). A second correct code gives a ticket of its own, and the
/// earlier tickets stay valid until they expire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = crate::typescript::export_to()))]
#[non_exhaustive]
pub struct ClaimAnswer {
    /// How many seconds the claim ticket lasts from the answer: 1800, 30 minutes. Step 2 must be
    /// finished within them, or the code typed again.
    pub ticket_expires_in_seconds: u32,
}

impl ClaimAnswer {
    /// The answer for a ticket that lasts `seconds`.
    #[must_use]
    pub const fn new(seconds: u32) -> Self {
        Self { ticket_expires_in_seconds: seconds }
    }
}

#[cfg(test)]
mod tests {
    use super::{ClaimAnswer, ClaimRequest, Status};

    #[test]
    fn each_shape_is_its_json_and_reads_back() {
        assert_eq!(serde_json::to_string(&Status::new(false)).unwrap(), r#"{"claimed":false}"#);
        assert_eq!(serde_json::to_string(&ClaimAnswer::new(1800)).unwrap(), r#"{"ticket_expires_in_seconds":1800}"#);
        let request: ClaimRequest = serde_json::from_str(r#"{"code":"K7QM-4XPA"}"#).unwrap();
        assert_eq!(request, ClaimRequest::new("K7QM-4XPA".to_owned()));
        assert_eq!(serde_json::to_string(&request).unwrap(), r#"{"code":"K7QM-4XPA"}"#);
    }

    #[test]
    fn a_body_with_a_field_too_many_or_too_few_is_refused() {
        for body in ["{}", r#"{"code":"K7QM-4XPA","remember":true}"#, r#"{"code":12345678}"#, r#"{"Code":"x"}"#] {
            assert!(serde_json::from_str::<ClaimRequest>(body).is_err(), "{body}");
        }
        assert!(serde_json::from_str::<Status>(r#"{"claimed":true,"code":"x"}"#).is_err());
    }

    #[test]
    fn the_typed_code_is_wiped_when_the_body_is_dropped() {
        fn is_wiped_on_drop<T: zeroize::ZeroizeOnDrop>() {}
        is_wiped_on_drop::<ClaimRequest>();
    }

    #[test]
    fn the_request_hides_the_code_from_debug() {
        let shown = format!("{:?}", ClaimRequest::new("K7QM-4XPA".to_owned()));
        assert_eq!(shown, r#"ClaimRequest { code: "hidden" }"#);
    }
}
