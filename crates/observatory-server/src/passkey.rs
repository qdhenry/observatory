//! Passkeys: the relying party's side of Web Authentication, through the library `webauthn-rs` 0.6 (accepted
//! choice 5 of `wiki/decisions/install-and-claim-technical-choices.md`).
//!
//! A passkey is made in two requests. In the first, the server makes a challenge and sends the
//! browser the options for `navigator.credentials.create`. In the second, the browser sends the new
//! passkey, and the server checks it against the state of the first. [`RelyingParty`] makes the
//! options and checks the answer. The state waits between the two requests in [`Ceremonies`], in
//! the server's memory. Step D1 makes the first account this way ([`crate::setup::account`]); the
//! sign-in of step D2 and the new passkey of step D4 can use the same two parts.
//!
//! # The relying party
//!
//! The relying party's id is the host of `[server] public_address`, and the one origin that it
//! takes is that address, with its scheme and its port: `https://observatory.example.com`, or
//! `http://localhost:8080` for a local trial. A page of a subdomain or of another port is refused.
//! The settings refuse an address that a browser reads as an IP address, on which a passkey never
//! works, and a host name that the parser of URLs refuses or changes, such as `xn--a.example`, so
//! every address that they take has a relying party; `serve` stops at its start when one has none.
//! The id of the relying party is stored with each passkey ([`NewPasskey::stored`]), and `serve`
//! refuses a public address of another host once passkeys exist ([`relying_party_ids`]): every
//! passkey works for its relying party's id alone.
//!
//! # What a new passkey must be
//!
//! | Option | Value | Why |
//! |---|---|---|
//! | Discoverable credential | required (`residentKey` `required`) | A sign-in has no typed name: the browser must find the passkey by itself, and give back the account's id |
//! | User verification | required | The passkey is the only proof of the first org admin, so the device must check the person (a fingerprint, a face or a PIN), not only that someone touched it |
//! | Attestation | `none` | Observatory keeps no list of trusted makers of authenticators, so a statement of the maker would be checked against nothing. The passkeys of phones and computers that sync carry none anyway, and asking for one makes some browsers ask the person for leave |
//! | Algorithms | ES256, ES384 and RS256, in that order | The three that the library checks, in Rust code of its own crates. ES256 is the one phones and computers use; RS256 is Windows Hello's. Ed25519 is left out because the library does not offer it |
//! | Device | any | A passkey of this device, of a phone nearby, or of a security key that can keep a discoverable credential |
//! | Time for the person | 300 seconds | The library's default, which Web Authentication Level 3 recommends |
//!
//! # What is checked, step by step
//!
//! Web Authentication Level 3 (W3C Recommendation of 25 August 2026), section 7.1, lists what a
//! relying party checks of a new passkey. Each failure is a [`Refused`] word, never a fault: a
//! client can craft any answer, so no answer may make the server answer `internal`.
//!
//! | Step | What | Where |
//! |---|---|---|
//! | 1, 2 | The options, and the browser's call | [`RelyingParty::start_registration`]; the page of the app |
//! | 3, 4 | The answer is an attestation; its extension outputs | The JSON form of the body; the library |
//! | 5, 6 | The client data is UTF-8 JSON | The library (`malformed`) |
//! | 7 | Its type is `webauthn.create` | The library (`malformed`) |
//! | 8 | Its challenge is the options' | The library (`challenge`) |
//! | 9 | Its origin is the public address, scheme and port included | The library (`origin`) |
//! | 10 | `crossOrigin` is not `true`: the server is never framed | The library (`origin`) |
//! | 11 | `topOrigin` is absent, for the same reason | This module (`origin`), as the library does not check it |
//! | 12, 13 | The hash of the client data; the attestation object is CBOR | The library (`malformed`) |
//! | 14 | The hash of the relying party's id | The library (`relying_party`) |
//! | 15, 16 | The person was present, and verified | The library (`user_presence`, `user_verification`) |
//! | 17 | A passkey that is not backed up when it may not be | The library (`malformed`) |
//! | 18, 19 | The backup flags as a policy | Synced passkeys are taken (Q's decision of 2026-11-30); the flags go into the event of the claim |
//! | 20 | The key's algorithm is one that the options offer | The library (`algorithm`); this module ties the curve to it as well: ES256 on P-256, ES384 on P-384, RS256 on RSA |
//! | 21, 22 | The attestation's format and its statement | The library (`attestation`, `malformed`) |
//! | 23, 24 | The trust in the attestation | `none` is asked for and taken: see the table above |
//! | 25 | The credential id has 1 to 1023 bytes | This module (`malformed`): the library takes 0 to 4096 |
//! | 26 | No other passkey has the credential id | The database's rule `passkey_credential_id_unique`, as the refusal `taken` |
//! | 27 to 29 | The record is made and stored | The claim's transaction ([`crate::setup::account`]); the length rule of the database stands behind step 25 |
//!
//! This module adds one more check: a browser that says the passkey is not discoverable
//! (`credProps.rk` is `false`) is refused, for sign-in could never find it. A browser that says
//! nothing about it passes, because a browser that cannot make a discoverable credential fails the
//! request itself.
//!
//! # How long options last
//!
//! A state waits at most [`LIFETIME`]: the browser's [`TIMEOUT`] and as long again for the person
//! to fill in the form and press, so that a challenge never outlives the prompt it was made for by
//! much. The app asks for new options when fewer than [`TIMEOUT`] are left.
//!
//! # No secret in a log
//!
//! The library writes the challenge, its state and the browser's whole answer into log lines at the
//! levels `debug` and `trace`, and quotes parts of an answer in its warnings, so [`crate::logging`]
//! turns every line of the library off, at every level. This module writes no log line, and a
//! [`Registration`] and a [`NewPasskey`] hide themselves from `Debug`. A refused answer is told by
//! one word of [`Refused`], which the caller may log.

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use sqlx::postgres::PgExecutor;
use sqlx::types::{JsonValue, Uuid};
use webauthn_rs::DEFAULT_AUTHENTICATOR_TIMEOUT;
use webauthn_rs::prelude::{
    COSEAlgorithm, COSEKeyType, ECDSACurve, Passkey, PasskeyRegistration, RegisterPublicKeyCredential, Url, Webauthn,
    WebauthnBuilder, WebauthnError,
};
use webauthn_rs_proto::{PublicKeyCredentialCreationOptions, ResidentKeyRequirement};

use crate::db::DbError;
use crate::settings::PublicAddress;

/// The name of the relying party that the browser may show when it makes a passkey: the product's.
pub const RELYING_PARTY_NAME: &str = "Observatory";

/// How long the browser gives the person to make the passkey: the options' `timeout`, the
/// library's default of 300 seconds.
pub const TIMEOUT: Duration = DEFAULT_AUTHENTICATOR_TIMEOUT;

/// How long a state of options waits at most: [`TIMEOUT`] twice, 600 seconds. The module
/// documentation says why.
pub const LIFETIME: Duration = Duration::from_secs(600);

/// The mark of the form in which [`NewPasskey::stored`] writes a passkey for `passkey.credential`.
/// A later form, as for another version of the library, gets the next number.
pub const STORED_FORM: i64 = 1;

/// The most bytes of a credential id, as step 25 of section 7.1 allows.
pub const LONGEST_CREDENTIAL_ID: usize = 1023;

/// The options that the browser passes to `navigator.credentials.create` as `publicKey`.
///
/// Their JSON is the form of Web Authentication Level 3, `PublicKeyCredentialCreationOptionsJSON`:
/// bytes as base64 for URLs, without padding.
pub type CreationOptions = PublicKeyCredentialCreationOptions;

/// The relying party of one install: the checks of Web Authentication for its public address.
///
/// A clone shares the same checks.
#[derive(Clone)]
pub struct RelyingParty {
    webauthn: Arc<Webauthn>,
    /// The relying party's id: the host of the public address.
    id: Arc<str>,
}

/// The relying party could not be made for the public address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the server cannot make passkeys for its public address")]
#[non_exhaustive]
pub struct NoRelyingParty;

/// The library could not make the options of a new passkey.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the passkey library could not make the options of a new passkey")]
#[non_exhaustive]
pub struct NoOptions;

impl RelyingParty {
    /// The relying party of `address`: the module documentation says what it takes.
    ///
    /// # Errors
    ///
    /// [`NoRelyingParty`] when the library refuses the address. The settings refuse every address
    /// that it would refuse, so this is a fault of the program; a test holds the two to each other.
    pub fn for_address(address: &PublicAddress) -> Result<Self, NoRelyingParty> {
        let origin = Url::parse(&address.to_string()).map_err(|_| NoRelyingParty)?;
        let webauthn = WebauthnBuilder::new(address.host(), &origin)
            .and_then(|builder| builder.rp_name(RELYING_PARTY_NAME).build())
            .map_err(|_| NoRelyingParty)?;
        Ok(Self { webauthn: Arc::new(webauthn), id: Arc::from(address.host()) })
    }

    /// The relying party's id: the host of the public address, such as `observatory.example.com`.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The options of a new passkey for the account `account`, and the state that checks the answer.
    ///
    /// The account's id is the passkey's user handle, which the browser gives back at each sign-in.
    /// `user_name` is what the browser shows to pick the passkey, the work email; `display_name` is
    /// the person's name. Neither comes back, and the server checks neither in the answer. The module
    /// documentation gives the options.
    ///
    /// # Errors
    ///
    /// [`NoOptions`] when the library fails, as for an empty name.
    pub fn start_registration(
        &self,
        account: Uuid,
        user_name: &str,
        display_name: &str,
    ) -> Result<(Box<CreationOptions>, Registration), NoOptions> {
        let (challenge, state) =
            self.webauthn.start_passkey_registration(account, user_name, display_name, None).map_err(|_| NoOptions)?;
        let mut options = Box::new(challenge.public_key);
        // The library asks for a credential that is not discoverable, to spare the room of
        // security keys. Sign-in needs one that is: see the module documentation.
        if let Some(selection) = options.authenticator_selection.as_mut() {
            selection.resident_key = Some(ResidentKeyRequirement::Required);
            selection.require_resident_key = true;
        }
        Ok((options, Registration(Box::new(state))))
    }

    /// Checks the browser's answer `answer` against the state `state` of its options, and gives back
    /// the new passkey.
    ///
    /// # Errors
    ///
    /// [`Refused`] when the answer fails a check of the module documentation.
    pub fn finish_registration(
        &self,
        answer: &RegisterPublicKeyCredential,
        state: &Registration,
    ) -> Result<NewPasskey, Refused> {
        let passkey = self.webauthn.finish_passkey_registration(answer, &state.0).map_err(|error| refused(&error))?;
        if has_a_top_origin(&answer.response.client_data_json) {
            return Err(Refused::Origin);
        }
        if !(1..=LONGEST_CREDENTIAL_ID).contains(&passkey.cred_id().len()) {
            return Err(Refused::Malformed);
        }
        if !curve_fits_algorithm(&passkey) {
            return Err(Refused::Algorithm);
        }
        let not_discoverable = answer.extensions.cred_props.as_ref().and_then(|props| props.rk) == Some(false);
        if not_discoverable {
            return Err(Refused::NotDiscoverable);
        }
        // The library's form always writes as JSON; a form without the two flags is a library of
        // another version, and refused, not stored half understood.
        let library = serde_json::to_value(&passkey).map_err(|_| Refused::Other)?;
        let flag = |name: &str| library.pointer(&format!("/cred/{name}")).and_then(JsonValue::as_bool);
        let (Some(backup_eligible), Some(backed_up)) = (flag("backup_eligible"), flag("backup_state")) else {
            return Err(Refused::Other);
        };
        Ok(NewPasskey {
            passkey: Box::new(passkey),
            library,
            relying_party: Arc::clone(&self.id),
            backup_eligible,
            backed_up,
        })
    }
}

/// Whether the client data `client_data` names a `topOrigin`: the page that frames the one that
/// made the passkey. The server's pages are never framed, so step 11 of section 7.1 refuses it.
fn has_a_top_origin(client_data: &[u8]) -> bool {
    serde_json::from_slice::<JsonValue>(client_data).is_ok_and(|data| data.get("topOrigin").is_some())
}

/// Whether the curve of the passkey's key is the one its algorithm names: ES256 on P-256, ES384 on
/// P-384, RS256 on an RSA key. The library checks the algorithm alone, so a key named ES256 on
/// P-384 would pass it and could never sign in.
fn curve_fits_algorithm(passkey: &Passkey) -> bool {
    let key = passkey.get_public_key();
    matches!(
        (&key.type_, &key.key),
        (COSEAlgorithm::ES256, COSEKeyType::EC_EC2(ec2)) if matches!(ec2.curve, ECDSACurve::SECP256R1)
    ) || matches!(
        (&key.type_, &key.key),
        (COSEAlgorithm::ES384, COSEKeyType::EC_EC2(ec2)) if matches!(ec2.curve, ECDSACurve::SECP384R1)
    ) || matches!((&key.type_, &key.key), (COSEAlgorithm::RS256, COSEKeyType::RSA(_)))
}

/// The ids of the relying parties that the stored passkeys were made for, sorted, each once:
/// `[]` before the claim. `serve` compares them with its public address's host at its start.
///
/// # Errors
///
/// Fails when the statement fails.
pub async fn relying_party_ids<'c>(executor: impl PgExecutor<'c>) -> Result<Vec<String>, DbError> {
    sqlx::query_scalar("SELECT DISTINCT coalesce(credential->>'relying_party_id', '') FROM passkey ORDER BY 1")
        .fetch_all(executor)
        .await
        .map_err(|source| DbError::Statement { task: "read the relying parties of the passkeys", source })
}

impl fmt::Debug for RelyingParty {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("RelyingParty").finish_non_exhaustive()
    }
}

/// The state of the options of one new passkey: the challenge, and what the answer must be.
///
/// It is kept on the server, in [`Ceremonies`], and never sent. Its `Debug` form hides it.
pub struct Registration(Box<PasskeyRegistration>);

impl fmt::Debug for Registration {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Registration(hidden)")
    }
}

/// A passkey that passed every check, before it is stored. Its `Debug` form hides it.
pub struct NewPasskey {
    /// The library's passkey.
    passkey: Box<Passkey>,
    /// The library's own JSON form of it.
    library: JsonValue,
    /// The id of the relying party it was made for.
    relying_party: Arc<str>,
    /// Whether the authenticator may back it up, as a passkey that syncs (the flag BE).
    backup_eligible: bool,
    /// Whether it is backed up (the flag BS).
    backed_up: bool,
}

impl NewPasskey {
    /// The credential id that the authenticator chose: 1 to 1023 bytes. The browser sends it at each
    /// sign-in, and the database keeps it unique.
    #[must_use]
    pub fn credential_id(&self) -> &[u8] {
        self.passkey.cred_id().as_slice()
    }

    /// The number of the key's algorithm in COSE, such as -7 for ES256.
    #[must_use]
    pub fn algorithm(&self) -> i64 {
        i64::from(*self.passkey.cred_algorithm() as i32)
    }

    /// Whether the authenticator may back the passkey up, as a passkey that syncs does.
    #[must_use]
    pub const fn backup_eligible(&self) -> bool {
        self.backup_eligible
    }

    /// Whether the passkey is backed up.
    #[must_use]
    pub const fn backed_up(&self) -> bool {
        self.backed_up
    }

    /// The passkey as `passkey.credential` holds it: `{"form":1,"relying_party_id":"...",
    /// "library":"webauthn-rs 0.6","passkey":{...}}`, the library's own form under `passkey`.
    ///
    /// The mark [`STORED_FORM`] tells this form from a later one, and the relying party's id is the
    /// one that [`relying_party_ids`] reads back. None of it is secret, and it is still kept out of
    /// logs and the audit log.
    #[must_use]
    pub fn stored(&self) -> JsonValue {
        serde_json::json!({
            "form": STORED_FORM,
            "relying_party_id": &*self.relying_party,
            "library": "webauthn-rs 0.6",
            "passkey": self.library,
        })
    }
}

impl fmt::Debug for NewPasskey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("NewPasskey(hidden)")
    }
}

/// Why the browser's answer was refused, as one word that a log line may hold.
///
/// Each answer that the library refuses gets the word of its check. The words hold nothing of the
/// answer, so a log line with one quotes nothing that a browser sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
#[non_exhaustive]
pub enum Refused {
    /// `challenge`: the answer is for another challenge, as for older options, or another browser's.
    #[error("the answer is for another challenge")]
    Challenge,
    /// `origin`: the answer was made on a page of another origin, or in another site's frame.
    #[error("the answer was made on a page of another origin")]
    Origin,
    /// `relying_party`: the passkey is for another relying party's id.
    #[error("the passkey is for another relying party")]
    RelyingParty,
    /// `user_presence`: the authenticator says nobody was there.
    #[error("the authenticator says nobody was there")]
    UserPresence,
    /// `user_verification`: the authenticator did not check the person.
    #[error("the authenticator did not check the person")]
    UserVerification,
    /// `algorithm`: the passkey's key is of an algorithm that the options did not offer.
    #[error("the passkey's key is of an algorithm that was not offered")]
    Algorithm,
    /// `attestation`: the maker's statement about the passkey is wrong.
    #[error("the attestation of the passkey is wrong")]
    Attestation,
    /// `not_discoverable`: the browser says that the passkey cannot be found without a typed name.
    #[error("the browser says the passkey is not discoverable")]
    NotDiscoverable,
    /// `malformed`: the answer cannot be read, or is not an answer to `navigator.credentials.create`,
    /// or its credential id is empty or longer than 1023 bytes.
    #[error("the answer cannot be read")]
    Malformed,
    /// `taken`: another passkey has the same credential id.
    #[error("another passkey has the same credential id")]
    Taken,
    /// `other`: any other check of the library.
    #[error("the answer failed a check of the passkey library")]
    Other,
}

impl Refused {
    /// The word of the refusal, as the variant's documentation names it.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Challenge => "challenge",
            Self::Origin => "origin",
            Self::RelyingParty => "relying_party",
            Self::UserPresence => "user_presence",
            Self::UserVerification => "user_verification",
            Self::Algorithm => "algorithm",
            Self::Attestation => "attestation",
            Self::NotDiscoverable => "not_discoverable",
            Self::Malformed => "malformed",
            Self::Taken => "taken",
            Self::Other => "other",
        }
    }
}

/// The refusal of an answer that the library refused with `error`.
const fn refused(error: &WebauthnError) -> Refused {
    match error {
        WebauthnError::MismatchedChallenge | WebauthnError::ChallengeNotFound => Refused::Challenge,
        WebauthnError::InvalidRPOrigin | WebauthnError::CredentialCrossOrigin => Refused::Origin,
        WebauthnError::InvalidRPIDHash => Refused::RelyingParty,
        WebauthnError::UserNotPresent => Refused::UserPresence,
        WebauthnError::UserNotVerified | WebauthnError::InconsistentUserVerificationPolicy => Refused::UserVerification,
        // The library cannot check an Ed25519 key at all, and says so with the error of its keys
        // for SSH, before it compares the algorithm with the options.
        WebauthnError::CredentialAlteredAlgFromRequest
        | WebauthnError::COSEKeyInvalidAlgorithm
        | WebauthnError::COSEKeyEDUnsupported
        | WebauthnError::SshPublicKeyEDUnsupported
        | WebauthnError::CredentialInsecureCryptography => Refused::Algorithm,
        WebauthnError::InvalidClientDataType
        | WebauthnError::MissingAttestationCredentialData
        | WebauthnError::ParseBase64Failure(_)
        | WebauthnError::ParseCBORFailure(_)
        | WebauthnError::ParseJSONFailure(_)
        | WebauthnError::ParseNOMFailure
        | WebauthnError::ParseInsufficientBytesAvailable
        | WebauthnError::COSEKeyInvalidCBORValue
        | WebauthnError::COSEKeyInvalidType
        | WebauthnError::COSEKeyECDSAXYInvalid
        | WebauthnError::COSEKeyRSANEInvalid
        | WebauthnError::COSEKeyECDSAInvalidCurve
        | WebauthnError::COSEKeyEDDSAXInvalid
        | WebauthnError::COSEKeyEDDSAInvalidCurve
        | WebauthnError::EcdsaPointInvalid
        | WebauthnError::RsaParametersInvalid => Refused::Malformed,
        WebauthnError::AttestationNotSupported
        | WebauthnError::AttestationStatementMapInvalid
        | WebauthnError::AttestationStatementResponseMissing
        | WebauthnError::AttestationStatementResponseInvalid
        | WebauthnError::AttestationStatementSigMissing
        | WebauthnError::AttestationStatementSigInvalid
        | WebauthnError::AttestationStatementVerMissing
        | WebauthnError::AttestationStatementVerInvalid
        | WebauthnError::AttestationStatementVerUnsupported
        | WebauthnError::AttestationStatementX5CMissing
        | WebauthnError::AttestationStatementX5CInvalid
        | WebauthnError::AttestationStatementAlgMissing
        | WebauthnError::AttestationStatementCertInfoMissing
        | WebauthnError::AttestationStatementMissingExtension
        | WebauthnError::AttestationStatementPubAreaMissing
        | WebauthnError::AttestationStatementAlgMismatch
        | WebauthnError::AttestationStatementAlgInvalid
        | WebauthnError::AttestationCredentialSubjectKeyMismatch
        | WebauthnError::SignatureInvalid => Refused::Attestation,
        _ => Refused::Other,
    }
}

/// The key of a state in [`Ceremonies`]: the SHA-256 digest of the token that the browser holds.
///
/// Step D1 gives the claim ticket's ([`crate::setup::ticket::Token::digest`]). So a state belongs
/// to one ticket, and a browser can reach only the state of its own.
pub type Key = [u8; 32];

/// The states of the ceremonies under way, in the server's memory: each waits from the first request
/// of a ceremony to its second, and is used once.
///
/// - A key holds at most one state. A new state for a key replaces the one it had, so a browser that
///   asks for new options can use only the newest.
/// - A state is taken out by [`Ceremonies::take`], which no state survives: a second answer to the
///   same options finds nothing, also when the first failed.
/// - A state is kept until the moment its caller gives, at most: step D1 gives the end of the claim
///   ticket. An expired state is never given back, and is dropped at the next [`Ceremonies::keep`].
/// - At most `room` states that have not expired wait at once. A new state for another key is then
///   refused with [`Full`], so the memory that they take has a bound.
///
/// The states are lost when the server stops, and a second server process would not see them; the
/// question `wiki/questions/where-the-passkey-ceremony-state-lives.md` weighs both. A clone shares
/// the states of the value it was cloned from.
pub struct Ceremonies<S> {
    states: Arc<Mutex<HashMap<Key, Waiting<S>>>>,
    room: usize,
}

/// One state, and the moment from which it no longer counts.
struct Waiting<S> {
    state: S,
    until: Instant,
}

/// [`Ceremonies::keep`] found no room: as many states as it may hold wait already, for other keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("too many passkey requests wait for their answer")]
#[non_exhaustive]
pub struct Full;

impl<S> Ceremonies<S> {
    /// An empty store that holds at most `room` states at once.
    #[must_use]
    pub fn new(room: usize) -> Self {
        Self { states: Arc::new(Mutex::new(HashMap::new())), room }
    }

    /// Keeps `state` for `key` until `until`, in place of the state that `key` had, and drops every
    /// state that has expired or for which `alongside` says no: step D1 drops the states of every
    /// other setup code than the one of `state`, as only one code is open at a time.
    ///
    /// # Errors
    ///
    /// [`Full`] when `room` states that have not expired wait already for other keys. The state is
    /// then not kept, and the state that `key` had, if any, stays.
    pub fn keep(&self, key: Key, state: S, until: Instant, alongside: impl Fn(&S) -> bool) -> Result<(), Full> {
        let now = Instant::now();
        let mut states = self.states.lock().unwrap_or_else(PoisonError::into_inner);
        states.retain(|_, waiting| waiting.until > now && alongside(&waiting.state));
        let full = !states.contains_key(&key) && states.len() >= self.room;
        // The state that `key` had, if any, is dropped after the lock is given back.
        let replaced = if full { None } else { states.insert(key, Waiting { state, until }) };
        drop(states);
        drop(replaced);
        if full { Err(Full) } else { Ok(()) }
    }

    /// Drops every state, as step D1 does once the install is claimed: the states of other tickets
    /// could claim nothing, and hold what other people typed.
    pub fn clear(&self) {
        let dropped = std::mem::take(&mut *self.states.lock().unwrap_or_else(PoisonError::into_inner));
        drop(dropped);
    }

    /// Takes the state of `key` out, when it has one that has not expired. The state is gone after,
    /// whatever the caller does with it.
    #[must_use]
    pub fn take(&self, key: &Key) -> Option<S> {
        let waiting = self.states.lock().unwrap_or_else(PoisonError::into_inner).remove(key)?;
        (waiting.until > Instant::now()).then_some(waiting.state)
    }

    /// How many states wait, expired ones among them until the next [`Ceremonies::keep`] drops them.
    #[must_use]
    pub fn len(&self) -> usize {
        self.states.lock().unwrap_or_else(PoisonError::into_inner).len()
    }

    /// Whether no state waits.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl<S> Clone for Ceremonies<S> {
    fn clone(&self) -> Self {
        Self { states: Arc::clone(&self.states), room: self.room }
    }
}

/// Shows how many states wait, and nothing of them.
impl<S> fmt::Debug for Ceremonies<S> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Ceremonies")
            .field("waiting", &self.len())
            .field("room", &self.room)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use sqlx::types::Uuid;

    use super::{Ceremonies, Full, Refused, RelyingParty};
    use crate::settings::PublicAddress;

    const LATER: Duration = Duration::from_mins(5);

    #[test]
    fn every_address_that_the_settings_take_has_a_relying_party() {
        // Labels at the edges of the rules: Punycode that is valid, invalid or not in its plain
        // form, hyphens, digits, the longest label, and names of many labels.
        let long = "a".repeat(63);
        let labels = [
            "a",
            "observatory",
            "a-b",
            "a--b",
            "1a",
            "a1",
            "0",
            "xn--a",
            "xn--",
            "xn--bcher-kva",
            "xn--ls8h",
            "xn--zca",
            "xn--nxasmq6b",
            "xn--a-ecp",
            "xn--abc-",
            "xn---",
            "xn--11b4c3d",
            "xn--BCHER-KVA",
            long.as_str(),
        ];
        let mut hosts: Vec<String> = Vec::new();
        for label in labels {
            hosts.extend([
                label.to_owned(),
                format!("{label}.example"),
                format!("observatory.{label}"),
                format!("a.{label}.b"),
            ]);
        }
        hosts.push(format!("{long}.{long}.{long}.{}", "a".repeat(61)));
        hosts.push(format!("{long}.{long}.{long}.{}", "a".repeat(62)));
        let mut taken = 0_usize;
        for host in &hosts {
            for text in [format!("https://{host}"), format!("https://{host}:8443")] {
                let Ok(address) = PublicAddress::parse(&text) else { continue };
                taken = taken.saturating_add(1);
                assert!(RelyingParty::for_address(&address).is_ok(), "{text}");
            }
        }
        assert!(taken > 50, "the case list still has addresses that the settings take: {taken}");
        for text in ["https://xn--a.example", "https://xn--.example", "https://xn--abc-.example"] {
            assert!(PublicAddress::parse(text).is_err(), "{text}");
        }
        for text in ["http://localhost", "http://localhost:8080", "https://xn--bcher-kva.example"] {
            assert!(RelyingParty::for_address(&PublicAddress::parse(text).unwrap()).is_ok(), "{text}");
        }
    }

    #[test]
    fn the_options_ask_for_a_discoverable_credential_verified_without_attestation() {
        let address = PublicAddress::parse("https://observatory.example.com").unwrap();
        let party = RelyingParty::for_address(&address).unwrap();
        let account = Uuid::from_u128(7);
        let (options, state) = party.start_registration(account, "ada@example.com", "Ada Byron").unwrap();
        let json = serde_json::to_value(&options).unwrap();
        let at = |pointer: &str| json.pointer(pointer).cloned().unwrap_or_default();
        assert_eq!(at("/rp"), serde_json::json!({ "name": "Observatory", "id": "observatory.example.com" }));
        assert_eq!(at("/user/name"), "ada@example.com");
        assert_eq!(at("/user/displayName"), "Ada Byron");
        // The user handle is the account's id, as base64 for URLs without padding.
        assert_eq!(at("/user/id"), "AAAAAAAAAAAAAAAAAAAABw");
        assert_eq!(
            at("/authenticatorSelection"),
            serde_json::json!({ "residentKey": "required", "requireResidentKey": true, "userVerification": "required" })
        );
        assert_eq!(at("/attestation"), "none");
        let algorithms: Vec<i64> = at("/pubKeyCredParams")
            .as_array()
            .unwrap()
            .iter()
            .map(|param| {
                assert_eq!(param.get("type").unwrap(), "public-key");
                param.get("alg").and_then(serde_json::Value::as_i64).unwrap()
            })
            .collect();
        assert_eq!(algorithms, [-7, -35, -257]);
        assert_eq!(at("/timeout"), 300_000);
        assert_eq!(at("/extensions/credProps"), true);
        let challenge = at("/challenge");
        let challenge = challenge.as_str().unwrap();
        assert_eq!(challenge.len(), 43, "32 bytes, as base64 for URLs without padding");
        assert!(challenge.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_')));
        // No member is `null`, which `PublicKeyCredential.parseCreationOptionsFromJSON` would refuse.
        assert!(!json.to_string().contains("null"), "{json}");
        assert_eq!(format!("{state:?}"), "Registration(hidden)");
        assert!(!format!("{party:?}").contains("observatory"));
    }

    #[test]
    fn two_starts_give_two_challenges() {
        let address = PublicAddress::parse("http://localhost:8080").unwrap();
        let party = RelyingParty::for_address(&address).unwrap();
        let first = party.start_registration(Uuid::from_u128(1), "a@example.com", "A").unwrap().0;
        let second = party.start_registration(Uuid::from_u128(1), "a@example.com", "A").unwrap().0;
        assert_ne!(first.challenge, second.challenge);
        assert_eq!(first.rp.id, "localhost");
    }

    #[test]
    fn a_state_is_taken_once_and_a_new_one_for_the_same_key_replaces_the_old() {
        let store = Ceremonies::new(4);
        let later = Instant::now() + LATER;
        store.keep([1; 32], "first", later, |_| true).unwrap();
        store.keep([1; 32], "second", later, |_| true).unwrap();
        assert_eq!(store.len(), 1);
        assert_eq!(store.take(&[1; 32]), Some("second"));
        assert_eq!(store.take(&[1; 32]), None);
        assert_eq!(store.take(&[2; 32]), None);
        assert!(store.is_empty());
    }

    #[test]
    fn an_expired_state_is_never_given_back_and_frees_its_room() {
        let store = Ceremonies::new(1);
        store.keep([1; 32], 1, Instant::now(), |_| true).unwrap();
        assert_eq!(store.take(&[1; 32]), None);
        store.keep([1; 32], 1, Instant::now(), |_| true).unwrap();
        // The expired state of key 1 is dropped, so key 2 finds room.
        store.keep([2; 32], 2, Instant::now() + LATER, |_| true).unwrap();
        assert_eq!(store.len(), 1);
        assert_eq!(store.take(&[2; 32]), Some(2));
    }

    #[test]
    fn a_full_store_refuses_a_new_key_and_keeps_replacing_its_own() {
        let store = Ceremonies::new(2);
        let later = Instant::now() + LATER;
        store.keep([1; 32], 1, later, |_| true).unwrap();
        store.keep([2; 32], 2, later, |_| true).unwrap();
        assert_eq!(store.keep([3; 32], 3, later, |_| true), Err(Full));
        assert_eq!(store.keep([2; 32], 22, later, |_| true), Ok(()));
        let clone = store.clone();
        assert_eq!(clone.take(&[2; 32]), Some(22));
        assert_eq!(store.take(&[1; 32]), Some(1));
        assert_eq!(format!("{store:?}"), "Ceremonies { waiting: 0, room: 2, .. }");
    }

    #[test]
    fn a_new_state_drops_the_states_it_may_not_stand_beside_and_clear_drops_all() {
        let store = Ceremonies::new(2);
        let later = Instant::now() + LATER;
        // Two states of code 1 fill the store; a state of code 2 drops them and finds room.
        store.keep([1; 32], (1, "a"), later, |_| true).unwrap();
        store.keep([2; 32], (1, "b"), later, |_| true).unwrap();
        store.keep([3; 32], (2, "c"), later, |(code, _)| *code == 2).unwrap();
        assert_eq!(store.len(), 1);
        assert_eq!(store.take(&[1; 32]), None);
        store.keep([4; 32], (2, "d"), later, |(code, _)| *code == 2).unwrap();
        store.clear();
        assert!(store.is_empty());
        assert_eq!(store.take(&[3; 32]), None);
    }

    #[test]
    fn each_refusal_has_a_word_of_its_own() {
        let all = [
            Refused::Challenge,
            Refused::Origin,
            Refused::RelyingParty,
            Refused::UserPresence,
            Refused::UserVerification,
            Refused::Algorithm,
            Refused::Attestation,
            Refused::NotDiscoverable,
            Refused::Malformed,
            Refused::Taken,
            Refused::Other,
        ];
        let words: std::collections::HashSet<&str> = all.iter().map(|refused| refused.word()).collect();
        assert_eq!(words.len(), all.len());
        for word in words {
            assert!(word.bytes().all(|byte| byte.is_ascii_lowercase() || byte == b'_'), "{word}");
        }
    }
}
