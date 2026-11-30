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

#[cfg(test)]
mod tests {
    use super::{ClaimAnswer, ClaimRequest, SetupState, Status};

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
}
