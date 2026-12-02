//! The JSON shapes of the two requests of a reset (step D4). [`crate::reset`] says what each
//! answer means.
//!
//! The answer to `POST /api/v1/reset/options` is [`crate::api::AccountOptions`], the shape of the
//! options of step 2's passkey: `{"options":{...},"expires_in_seconds":600}`, at most 600 seconds
//! and fewer when the reset code ends sooner. The answer to `POST /api/v1/reset` is
//! [`crate::api::NoFields`], `{}`: it starts no session and sets no cookie.

use std::fmt;

use serde::{Deserialize, Serialize};
use webauthn_rs::prelude::RegisterPublicKeyCredential;
use zeroize::{Zeroize, ZeroizeOnDrop};

/// The body of `POST /api/v1/reset/options`: `{"code":"K7QM-4XPA"}`, the reset code.
///
/// Its `Debug` form hides the code.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = crate::typescript::export_to()))]
#[non_exhaustive]
pub struct ResetOptionsRequest {
    /// The reset code as typed or pasted, read as a setup code is: case, dashes and white space do not matter.
    pub code: String,
}

impl ResetOptionsRequest {
    /// The body for the typed code `code`.
    #[must_use]
    pub const fn new(code: String) -> Self {
        Self { code }
    }
}

/// The typed code is wiped from memory when the body is dropped. The bytes of the request as they
/// came in, which the HTTP library holds, are not.
impl Drop for ResetOptionsRequest {
    fn drop(&mut self) {
        self.code.zeroize();
    }
}

impl ZeroizeOnDrop for ResetOptionsRequest {}

impl fmt::Debug for ResetOptionsRequest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("ResetOptionsRequest").field("code", &"hidden").finish()
    }
}

/// The body of `POST /api/v1/reset`: `{"code":"K7QM-4XPA","credential":{...}}`, the reset code
/// again and the browser's new passkey.
///
/// `credential` is what `PublicKeyCredential.toJSON()` gives for the passkey that
/// `navigator.credentials.create` made with the options, as [`crate::api::AccountRequest`] takes
/// it. Its `Debug` form hides both.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = crate::typescript::export_to()))]
#[non_exhaustive]
pub struct ResetRequest {
    /// The reset code as typed or pasted: the one that the options were asked for with.
    pub code: String,
    /// The new passkey, as `PublicKeyCredential.toJSON()` gives it.
    #[cfg_attr(test, ts(type = "Record<string, unknown>"))]
    pub credential: RegisterPublicKeyCredential,
}

impl ResetRequest {
    /// The body for the typed code `code` and the browser's new passkey `credential`.
    #[must_use]
    pub const fn new(code: String, credential: RegisterPublicKeyCredential) -> Self {
        Self { code, credential }
    }
}

/// The typed code is wiped from memory when the body is dropped, as [`ResetOptionsRequest`]'s is.
impl Drop for ResetRequest {
    fn drop(&mut self) {
        self.code.zeroize();
    }
}

impl fmt::Debug for ResetRequest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ResetRequest(hidden)")
    }
}

#[cfg(test)]
mod tests {
    use super::{ResetOptionsRequest, ResetRequest};

    #[test]
    fn the_options_request_is_its_json_hides_its_code_and_is_wiped() {
        fn is_wiped_on_drop<T: zeroize::ZeroizeOnDrop>() {}
        let request: ResetOptionsRequest = serde_json::from_str(r#"{"code":"K7QM-4XPA"}"#).unwrap();
        assert_eq!(request, ResetOptionsRequest::new("K7QM-4XPA".to_owned()));
        assert_eq!(serde_json::to_string(&request).unwrap(), r#"{"code":"K7QM-4XPA"}"#);
        assert_eq!(format!("{request:?}"), r#"ResetOptionsRequest { code: "hidden" }"#);
        is_wiped_on_drop::<ResetOptionsRequest>();
    }

    #[test]
    fn a_body_with_a_field_too_many_or_too_few_is_refused() {
        for body in ["{}", r#"{"code":"K7QM-4XPA","remember":true}"#, r#"{"code":12345678}"#, r#"{"Code":"x"}"#] {
            assert!(serde_json::from_str::<ResetOptionsRequest>(body).is_err(), "{body}");
        }
        for body in [
            "{}",
            r#"{"code":"K7QM-4XPA"}"#,
            r#"{"credential":{}}"#,
            r#"{"code":"K7QM-4XPA","credential":{}}"#,
            r#"{"code":"K7QM-4XPA","credential":null}"#,
        ] {
            assert!(serde_json::from_str::<ResetRequest>(body).is_err(), "{body}");
        }
    }
}
