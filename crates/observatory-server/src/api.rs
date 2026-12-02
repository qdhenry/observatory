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
//! | `GET /api/v1/setup` | None; the cookies of the claim ticket and of the session, when the browser has them | 200 [`SetupState`] |
//! | `POST /api/v1/setup/account/options` | [`AccountOptionsRequest`], at most [`crate::http::ACCOUNT_OPTIONS_BODY`] bytes, and the cookie of the claim ticket | 200 [`AccountOptions`] |
//! | `POST /api/v1/setup/account` | [`AccountRequest`], at most [`crate::http::ACCOUNT_BODY`] bytes, and the cookie of the claim ticket | 200 [`AccountAnswer`], the cookie of the new session, and the claim ticket's cookie cleared |
//! | `POST /api/v1/sign-in/options` | [`NoFields`], at most [`crate::http::NO_FIELDS_BODY`] bytes | 200 [`SignInOptions`] and the cookie of the sign-in's options, which holds their state under the server's signature |
//! | `POST /api/v1/sign-in` | [`SignInRequest`], with a recovery code when the account needs one, at most [`crate::http::SIGN_IN_BODY`] bytes, and the cookie of the sign-in's options | 200 [`SignInAnswer`], the cookie of the new session, and the cookie of the options cleared |
//! | `GET /api/v1/me` | None; the cookie of the session | 200 [`Me`] |
//! | `POST /api/v1/sign-out` | [`NoFields`], at most [`crate::http::NO_FIELDS_BODY`] bytes; the cookie of the session, when the browser has it | 204, and the session's cookie cleared |
//! | `POST /api/v1/reset/options` | [`reset::ResetOptionsRequest`], at most [`crate::http::RESET_OPTIONS_BODY`] bytes | 200 [`AccountOptions`], the options of the new passkey; no cookie |
//! | `POST /api/v1/reset` | [`reset::ResetRequest`], at most [`crate::http::RESET_BODY`] bytes | 200 [`NoFields`]: the account is reset. No session and no cookie: the person signs in with the new passkey |
//!
//! A body with a field that its struct does not have is refused, as a body without a field that
//! it needs is. `serde` also reads a JSON list of the values in the order of the fields, such as
//! `["K7QM-4XPA"]`; the app sends an object, and the list says nothing more.

pub mod reset;

use std::fmt;

use serde::{Deserialize, Serialize};
use webauthn_rs::prelude::RegisterPublicKeyCredential;
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::passkey::{Assertion, CreationOptions, RequestOptions};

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
    /// The setup code as typed or pasted. Case, dashes, white space, invisible and wide characters do not matter.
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

/// The answer to `GET /api/v1/setup`: where setup stands, for the browser that asks.
///
/// [`crate::setup::state`] says when each row comes, and why each field is what it is:
///
/// | Row | The answer |
/// |---|---|
/// | Not claimed, no valid claim ticket | `{"claimed":false,"claim_ticket":false,"signed_in":false,"organisation_name":null,"next_step":null}` |
/// | Not claimed, a valid claim ticket | `{"claimed":false,"claim_ticket":true,"signed_in":false,"organisation_name":null,"next_step":null}` |
/// | Claimed, not signed in | `{"claimed":true,"claim_ticket":false,"signed_in":false,"organisation_name":null,"next_step":null}` |
/// | Claimed, signed in, in phase 2 | `{"claimed":true,"claim_ticket":false,"signed_in":true,"organisation_name":"Northwind Freight","next_step":null}` |
///
/// The company's name goes to a browser that is signed in, and to no other, also once the name is
/// saved: Q's decision of 2026-11-29. `next_step` is `null` when no step that this server has is
/// open, as in phase 2 once the install is claimed, and for every browser that is not signed in.
/// A newer server may name a step that an older app does not know.
//
// Each field's documentation is one line: `ts-rs` keeps each line of it in a value of its own, and
// longer ones made a function of its derive larger than the gate allows (4 KiB, `large_stack_frames`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = crate::typescript::export_to()))]
#[non_exhaustive]
pub struct SetupState {
    /// Whether the install is claimed, as `GET /api/v1/status` says. Once `true`, it is never `false` again.
    pub claimed: bool,
    /// Whether this browser holds a valid claim ticket. Always `false` once the install is claimed.
    pub claim_ticket: bool,
    /// Whether this browser is signed in: its session has not ended. Always `false` before the claim.
    pub signed_in: bool,
    /// The company's name, for a browser that is signed in. `null` for every other browser.
    pub organisation_name: Option<String>,
    /// Signed in: the first step this server has that is not done. `null` when none is open.
    pub next_step: Option<String>,
}

impl SetupState {
    /// Rows 1 and 2: the install is not claimed, and the browser holds a valid claim ticket when
    /// `claim_ticket` says so.
    #[must_use]
    pub const fn before_the_claim(claim_ticket: bool) -> Self {
        Self { claimed: false, claim_ticket, signed_in: false, organisation_name: None, next_step: None }
    }

    /// Row 3: the install is claimed, and the browser is not signed in.
    #[must_use]
    pub const fn signed_out() -> Self {
        Self { claimed: true, claim_ticket: false, signed_in: false, organisation_name: None, next_step: None }
    }

    /// Row 4: the install is claimed, and the browser is signed in. `organisation_name` is the
    /// company's name and `next_step` the first step that is not done, when there are.
    #[must_use]
    pub fn signed_in(organisation_name: Option<String>, next_step: Option<&str>) -> Self {
        Self {
            claimed: true,
            claim_ticket: false,
            signed_in: true,
            organisation_name,
            next_step: next_step.map(str::to_owned),
        }
    }
}

/// The body of `POST /api/v1/setup/account/options`, step 2 of setup:
/// `{"name":"Ada Byron","email":"ada@northwind.example","organisation_name":"Northwind Freight"}`.
///
/// [`crate::setup::account`] gives the rules of each field, and says why the options of the
/// passkey are asked for with them. White space at the ends of a field is dropped. Its `Debug`
/// form hides the fields.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = crate::typescript::export_to()))]
#[non_exhaustive]
pub struct AccountOptionsRequest {
    /// The person's name: 1 to 200 characters on one line.
    pub name: String,
    /// The person's work email, such as `ada@northwind.example`: at most 254 characters.
    pub email: String,
    /// The company's name: 1 to 200 characters on one line.
    pub organisation_name: String,
}

impl AccountOptionsRequest {
    /// The body for the person `name` with the work email `email`, of the company `organisation_name`.
    #[must_use]
    pub const fn new(name: String, email: String, organisation_name: String) -> Self {
        Self { name, email, organisation_name }
    }
}

impl fmt::Debug for AccountOptionsRequest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("AccountOptionsRequest(hidden)")
    }
}

/// The answer to `POST /api/v1/setup/account/options`: the options of a new passkey.
///
/// `{"options":{"rp":{...},"user":{...},"challenge":"...",...},"expires_in_seconds":1740}`.
/// `options` is the `publicKey` member of `navigator.credentials.create`, in the JSON form of
/// Web Authentication Level 3, so `PublicKeyCredential.parseCreationOptionsFromJSON(options)` reads it; no
/// member is `null`. [`crate::passkey`] says what it asks of the passkey. The options work once,
/// for the browser's claim ticket, until `expires_in_seconds` are over; new options replace them.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = crate::typescript::export_to()))]
#[non_exhaustive]
pub struct AccountOptions {
    /// The options for `navigator.credentials.create({ publicKey })`, bytes as base64 for URLs.
    #[cfg_attr(test, ts(type = "Record<string, unknown>"))]
    pub options: Box<CreationOptions>,
    /// How many seconds the options work: until the claim ticket or its setup code ends.
    pub expires_in_seconds: u32,
}

impl AccountOptions {
    /// The answer with `options`, which work for `seconds`.
    #[must_use]
    pub const fn new(options: Box<CreationOptions>, seconds: u32) -> Self {
        Self { options, expires_in_seconds: seconds }
    }
}

impl fmt::Debug for AccountOptions {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AccountOptions")
            .field("expires_in_seconds", &self.expires_in_seconds)
            .finish_non_exhaustive()
    }
}

/// The body of `POST /api/v1/setup/account`: `{"credential":{...}}`, the browser's new passkey.
///
/// `credential` is what `PublicKeyCredential.toJSON()` gives for the passkey that
/// `navigator.credentials.create` made with the options: `id`, `rawId`, `type`,
/// `response.clientDataJSON`, `response.attestationObject`, `response.transports` and
/// `clientExtensionResults`, bytes as base64 for URLs. Members that the server does not use, such
/// as `response.publicKey`, may be there. Its `Debug` form hides it.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = crate::typescript::export_to()))]
#[non_exhaustive]
pub struct AccountRequest {
    /// The new passkey, as `PublicKeyCredential.toJSON()` gives it.
    #[cfg_attr(test, ts(type = "Record<string, unknown>"))]
    pub credential: RegisterPublicKeyCredential,
}

impl AccountRequest {
    /// The body for the browser's new passkey `credential`.
    #[must_use]
    pub const fn new(credential: RegisterPublicKeyCredential) -> Self {
        Self { credential }
    }
}

impl fmt::Debug for AccountRequest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("AccountRequest(hidden)")
    }
}

/// The answer to a claim: `{"session_expires_in_seconds":604800}`.
///
/// The install is claimed, and the browser is signed in as its first org admin: the answer sets the
/// cookie of the new session ([`crate::session`]) and clears the cookie of the claim ticket. `GET
/// /api/v1/setup` then answers row 4, with the company's name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = crate::typescript::export_to()))]
#[non_exhaustive]
pub struct AccountAnswer {
    /// How many seconds the new session lasts at most: 604800, 7 days, and 12 hours without use.
    pub session_expires_in_seconds: u32,
}

impl AccountAnswer {
    /// The answer for a session that lasts at most `seconds`.
    #[must_use]
    pub const fn new(seconds: u32) -> Self {
        Self { session_expires_in_seconds: seconds }
    }
}

/// The body of a request that takes no field: `{}`, as `POST /api/v1/sign-in/options` and `POST
/// /api/v1/sign-out` take it. A field of any name is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = crate::typescript::export_to()))]
#[non_exhaustive]
pub struct NoFields {}

impl NoFields {
    /// The body `{}`.
    #[must_use]
    pub const fn new() -> Self {
        Self {}
    }
}

/// The answer to `POST /api/v1/sign-in/options`: the options of a sign-in with a passkey.
///
/// `{"options":{"challenge":"...","timeout":300000,"rpId":"...","allowCredentials":[],"userVerification":"required"},"expires_in_seconds":600}`.
/// `options` is the `publicKey` member of `navigator.credentials.get`, in the JSON form of Web
/// Authentication Level 3, so `PublicKeyCredential.parseRequestOptionsFromJSON(options)` reads it;
/// no member is `null`. The page passes no `mediation`: [`crate::passkey`] says why. The answer
/// also sets the cookie that carries the options' state, signed by the server ([`crate::sign_in`]):
/// the answer to them must come with it. They work until `expires_in_seconds` are over, and once
/// for a passkey that passes; new options replace the cookie.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = crate::typescript::export_to()))]
#[non_exhaustive]
pub struct SignInOptions {
    /// The options for `navigator.credentials.get({ publicKey })`, bytes as base64 for URLs.
    #[cfg_attr(test, ts(type = "Record<string, unknown>"))]
    pub options: Box<RequestOptions>,
    /// How many seconds the options work: 600. Ask for new ones when fewer than 300 are left.
    pub expires_in_seconds: u32,
}

impl SignInOptions {
    /// The answer with `options`, which work for `seconds`.
    #[must_use]
    pub const fn new(options: Box<RequestOptions>, seconds: u32) -> Self {
        Self { options, expires_in_seconds: seconds }
    }
}

impl fmt::Debug for SignInOptions {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SignInOptions")
            .field("expires_in_seconds", &self.expires_in_seconds)
            .finish_non_exhaustive()
    }
}

/// The text of a recovery code as a person typed it, in a [`SignInRequest`]: a string in JSON.
///
/// Its `Debug` form hides it, and it is wiped from memory when it is dropped; the bytes of the
/// request as they came in, which the HTTP library holds, are not.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TypedRecoveryCode(String);

impl TypedRecoveryCode {
    /// The typed text `typed`.
    #[must_use]
    pub const fn new(typed: String) -> Self {
        Self(typed)
    }

    /// The text, for [`crate::recovery::Typed::read`] alone.
    #[must_use]
    pub fn as_typed(&self) -> &str {
        &self.0
    }
}

impl Drop for TypedRecoveryCode {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

impl ZeroizeOnDrop for TypedRecoveryCode {}

impl fmt::Debug for TypedRecoveryCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("TypedRecoveryCode(hidden)")
    }
}

/// The body of `POST /api/v1/sign-in`: `{"credential":{...}}`, the browser's answer, or
/// `{"credential":{...},"recovery_code":"K7QM-4XPA-9D2H-TR5W"}` with a recovery code.
///
/// `credential` is what `PublicKeyCredential.toJSON()` gives for the passkey that
/// `navigator.credentials.get` used with the options: `id`, `rawId`, `type`,
/// `response.clientDataJSON`, `response.authenticatorData`, `response.signature`,
/// `response.userHandle` and `clientExtensionResults`, bytes as base64 for URLs. Members that the
/// server does not use, such as `authenticatorAttachment`, may be there.
///
/// `recovery_code` is sent after the server answered `recovery_code_required`, with a new answer of
/// the passkey to new options. A body without it is as valid as before step D3. The server reads
/// it as [`crate::recovery`] says, and ignores it for an account that needs none. The `Debug` form
/// of the body hides both.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = crate::typescript::export_to()))]
#[non_exhaustive]
pub struct SignInRequest {
    /// The browser's answer, as `PublicKeyCredential.toJSON()` gives it.
    #[cfg_attr(test, ts(type = "Record<string, unknown>"))]
    pub credential: Assertion,
    /// A recovery code as typed, at most 64 characters. Case, dashes and white space do not matter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional, as = "Option<String>"))]
    pub recovery_code: Option<TypedRecoveryCode>,
}

impl SignInRequest {
    /// The body for the browser's answer `credential`, with no recovery code.
    #[must_use]
    pub const fn new(credential: Assertion) -> Self {
        Self { credential, recovery_code: None }
    }

    /// The body with the recovery code `typed`, as the person typed it.
    #[must_use]
    pub fn with_recovery_code(mut self, typed: String) -> Self {
        self.recovery_code = Some(TypedRecoveryCode::new(typed));
        self
    }
}

impl fmt::Debug for SignInRequest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SignInRequest(hidden)")
    }
}

/// The answer to a sign-in: `{"session_expires_in_seconds":604800}`.
///
/// The browser is signed in: the answer sets the cookie of the new session ([`crate::session`]),
/// and clears the cookie of the sign-in's options. `GET /api/v1/setup` then answers row 4.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = crate::typescript::export_to()))]
#[non_exhaustive]
pub struct SignInAnswer {
    /// How many seconds the new session lasts at most: 604800, 7 days, and 12 hours without use.
    pub session_expires_in_seconds: u32,
}

impl SignInAnswer {
    /// The answer for a session that lasts at most `seconds`.
    #[must_use]
    pub const fn new(seconds: u32) -> Self {
        Self { session_expires_in_seconds: seconds }
    }
}

/// The answer to `GET /api/v1/me`: who is signed in on this browser.
///
/// `{"name":"Ada Byron","email":"ada@northwind.example","organisation_name":"Northwind Freight","roles":["org_admin"]}`.
/// Only a browser that is signed in gets it, and the request is a use of its session
/// ([`crate::session::use_live`]); every other browser gets `not_signed_in`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = crate::typescript::export_to()))]
#[non_exhaustive]
pub struct Me {
    /// The person's name, as step 2 of setup took it.
    pub name: String,
    /// The person's work email.
    pub email: String,
    /// The company's name.
    pub organisation_name: String,
    /// The roles the person holds, in the order of their names, such as `["org_admin"]`.
    pub roles: Vec<String>,
}

impl Me {
    /// The person `name`, with the work email `email`, of the company `organisation_name`, who holds
    /// the roles `roles`.
    #[must_use]
    pub const fn new(name: String, email: String, organisation_name: String, roles: Vec<String>) -> Self {
        Self { name, email, organisation_name, roles }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        AccountAnswer, AccountOptionsRequest, AccountRequest, ClaimAnswer, ClaimRequest, SetupState, SignInRequest,
        Status, TypedRecoveryCode,
    };

    /// The four rows of the plan's table, in its order: what the row is, and the JSON that the
    /// server answers with, which the documentation of [`SetupState`] shows too. The test below
    /// holds each to its constructor, and `export_bindings_setup_state_rows` writes what the
    /// constructors give for the app's test, so the app reads the server's own rows.
    const ROWS: [(&str, &str); 4] = [
        (
            "not claimed, no ticket",
            r#"{"claimed":false,"claim_ticket":false,"signed_in":false,"organisation_name":null,"next_step":null}"#,
        ),
        (
            "not claimed, a valid ticket",
            r#"{"claimed":false,"claim_ticket":true,"signed_in":false,"organisation_name":null,"next_step":null}"#,
        ),
        (
            "claimed, not signed in",
            r#"{"claimed":true,"claim_ticket":false,"signed_in":false,"organisation_name":null,"next_step":null}"#,
        ),
        (
            "claimed, signed in, in phase 2",
            r#"{"claimed":true,"claim_ticket":false,"signed_in":true,"organisation_name":"Northwind Freight","next_step":null}"#,
        ),
    ];

    /// The state of each row of [`ROWS`], from the constructors that the server uses.
    fn row_states() -> [SetupState; 4] {
        [
            SetupState::before_the_claim(false),
            SetupState::before_the_claim(true),
            SetupState::signed_out(),
            SetupState::signed_in(Some("Northwind Freight".to_owned()), None),
        ]
    }

    #[test]
    fn each_row_of_the_setup_state_is_its_json() {
        for ((row, json), state) in ROWS.into_iter().zip(row_states()) {
            assert_eq!(serde_json::to_string(&state).unwrap(), json, "{row}");
            assert_eq!(serde_json::from_str::<SetupState>(json).unwrap(), state, "{row}");
        }
        let next = SetupState::signed_in(None, Some("account"));
        let json =
            r#"{"claimed":true,"claim_ticket":false,"signed_in":true,"organisation_name":null,"next_step":"account"}"#;
        assert_eq!(serde_json::to_string(&next).unwrap(), json);
    }

    /// Writes `setupStateRows.ts`: the four rows as the server writes their JSON, for the app's
    /// test of its reader and its landing. The name starts as the tests that `ts-rs` makes do, so
    /// that `scripts/check_generated_types.py` runs it with them, and the gate fails when the app's
    /// copy is not what the server gives.
    #[test]
    fn export_bindings_setup_state_rows() {
        let lines: Vec<String> = ROWS
            .into_iter()
            .zip(row_states())
            .map(|((row, _), state)| {
                let json = serde_json::to_string(&state).unwrap();
                let (row, json) = (serde_json::to_string(row).unwrap(), serde_json::to_string(&json).unwrap());
                format!("  {{ row: {row}, json: {json} }},")
            })
            .collect();
        let text = format!(
            "// This file was generated from crates/observatory-server/src/api.rs. Do not edit this file manually.\n\
             \n\
             /**\n * The four rows of `GET /api/v1/setup`, in the order of the plan's table, as the server writes their JSON.\n */\n\
             export const setupStateRows: readonly {{ readonly row: string; readonly json: string }}[] = [\n{}\n];\n",
            lines.join("\n")
        );
        let folder = crate::typescript::folder();
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("setupStateRows.ts"), text).unwrap();
    }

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

    #[test]
    fn the_shapes_of_step_2_are_their_json_and_hide_what_was_typed() {
        let json = r#"{"name":"Ada Byron","email":"ada@northwind.example","organisation_name":"Northwind Freight"}"#;
        let request: AccountOptionsRequest = serde_json::from_str(json).unwrap();
        let typed = ("Ada Byron".to_owned(), "ada@northwind.example".to_owned(), "Northwind Freight".to_owned());
        assert_eq!(request, AccountOptionsRequest::new(typed.0, typed.1, typed.2));
        assert_eq!(serde_json::to_string(&request).unwrap(), json);
        assert_eq!(format!("{request:?}"), "AccountOptionsRequest(hidden)");
        for body in [
            "{}",
            r#"{"name":"Ada","email":"a@b.c"}"#,
            r#"{"name":"Ada","email":"a@b.c","organisation_name":"N","x":1}"#,
        ] {
            assert!(serde_json::from_str::<AccountOptionsRequest>(body).is_err(), "{body}");
        }
        assert_eq!(
            serde_json::to_string(&AccountAnswer::new(604_800)).unwrap(),
            r#"{"session_expires_in_seconds":604800}"#
        );
        for body in ["{}", r#"{"credential":{}}"#, r#"{"credential":null}"#] {
            assert!(serde_json::from_str::<AccountRequest>(body).is_err(), "{body}");
        }
    }

    /// A passkey's answer as a browser's `toJSON()` writes it; nothing checks what it holds here.
    const ASSERTION: &str = r#"{"id":"AQ","rawId":"AQ","type":"public-key","response":{"clientDataJSON":"e30","authenticatorData":"AA","signature":"AA","userHandle":null},"clientExtensionResults":{}}"#;

    #[test]
    fn a_sign_in_s_body_may_have_a_recovery_code_and_is_as_valid_without_one() {
        fn is_wiped_on_drop<T: zeroize::ZeroizeOnDrop>() {}
        is_wiped_on_drop::<TypedRecoveryCode>();
        let bare: SignInRequest = serde_json::from_str(&format!(r#"{{"credential":{ASSERTION}}}"#)).unwrap();
        assert_eq!(bare.recovery_code, None);
        // A body without a code is written without the field, as before step D3.
        let written = serde_json::to_value(&bare).unwrap();
        assert_eq!(written.as_object().unwrap().keys().collect::<Vec<_>>(), ["credential"]);
        let null: SignInRequest =
            serde_json::from_str(&format!(r#"{{"credential":{ASSERTION},"recovery_code":null}}"#)).unwrap();
        assert_eq!(null.recovery_code, None);
        let typed = " k7qm 4xpa-9d2h-tr5w ";
        let with: SignInRequest =
            serde_json::from_str(&format!(r#"{{"credential":{ASSERTION},"recovery_code":"{typed}"}}"#)).unwrap();
        assert_eq!(with.recovery_code.as_ref().map(TypedRecoveryCode::as_typed), Some(typed));
        let again = SignInRequest::new(with.credential.clone()).with_recovery_code(typed.to_owned());
        assert_eq!(serde_json::to_value(&again).unwrap().get("recovery_code"), Some(&serde_json::json!(typed)));
        // Neither the answer nor the code shows in `Debug`.
        assert_eq!(format!("{with:?}"), "SignInRequest(hidden)");
        assert_eq!(format!("{:?}", with.recovery_code), "Some(TypedRecoveryCode(hidden))");
        for body in [
            format!(r#"{{"credential":{ASSERTION},"recovery_code":12345678}}"#),
            format!(r#"{{"credential":{ASSERTION},"recovery_code":["K7QM"]}}"#),
            format!(r#"{{"credential":{ASSERTION},"code":"K7QM-4XPA-9D2H-TR5W"}}"#),
            r#"{"recovery_code":"K7QM-4XPA-9D2H-TR5W"}"#.to_owned(),
        ] {
            assert!(serde_json::from_str::<SignInRequest>(&body).is_err(), "{body}");
        }
    }
}
