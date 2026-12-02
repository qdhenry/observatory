//! Signing in with a passkey and out again, and who is signed in (step D2).
//!
//! A sign-in has no typed name, and takes two requests:
//!
//! 1. `POST /api/v1/sign-in/options` with the body `{}`. [`options`] makes the options for
//!    `navigator.credentials.get` ([`crate::passkey`], "Signing in"), and the answer gives the
//!    browser their state in a cookie of its own ([`SignInCookie`]), signed by the server
//!    ([`Sealer`]). It reads nothing from the database, and the server keeps nothing.
//! 2. `POST /api/v1/sign-in` with the browser's answer, and a recovery code when the account needs
//!    one. [`finish`] checks the cookie's signature, reads the state from it, checks the answer and
//!    the code, and signs the person in, in one transaction.
//!
//! `POST /api/v1/sign-out` ends the browser's session ([`sign_out`]), and `GET /api/v1/me` says who
//! is signed in ([`who_is_signed_in`]), which is a use of the session.
//!
//! # The state between the two requests
//!
//! - **Where.** In the browser, in the cookie `__Host-observatory-sign-in` (`observatory-sign-in`
//!   on http), `HttpOnly`, `SameSite=Strict`, with the attributes of the session's cookie
//!   (`crate::cookie`) and `Max-Age` the state's life. The server holds no state of a sign-in that
//!   has not passed. Q decided so on 2026-12-01: anyone may ask for options, so a store of them in
//!   the server's memory, which must have a bound, could be emptied by a caller who is not signed
//!   in and asks in a loop, and nobody could sign in while that lasted
//!   (`wiki/decisions/sign-in-options-in-a-signed-cookie.md`). Was "in the server's memory, at most
//!   4096 states, the oldest giving way" until that day. Step D1's options stay in the server's
//!   memory: only a browser with a claim ticket can ask for them.
//! - **The signature.** The cookie's value is the state as JSON and its HMAC-SHA-256 under 32
//!   random bytes that the server makes when it first needs them, and never writes anywhere
//!   ([`Sealer`]). The state holds the challenge and what the answer must fulfil, so a client that
//!   could change it could choose its challenge, and replay an answer it once saw, or drop the
//!   check of the person. The server reads nothing of a cookie before its signature has passed,
//!   and compares the signature in constant time. The state is no secret: the challenge goes to the
//!   page in the options anyway.
//! - **A restart** makes new random bytes, so every cookie signed before it is refused, and a
//!   second server process would not take the first one's
//!   (`wiki/questions/where-the-passkey-ceremony-state-lives.md`). The browser then gets
//!   `sign_in_expired`, asks for new options, and the person presses again.
//! - **One a browser.** New options replace the cookie, so a browser holds one state, and an answer
//!   made for its older options is refused (`challenge`).
//! - **How long.** [`passkey::LIFETIME`], 600 seconds: the browser's 300 for the person and as long
//!   again, as for step D1. The page holds the options from the moment the sign-in screen shows,
//!   because the press must call the browser at once, and asks for new ones when fewer than
//!   [`passkey::TIMEOUT`] are left. The end is inside the signed value, counted on the server's
//!   own clock that never goes back; the cookie's `Max-Age` is the same.
//! - **Used once, when the passkey passes.** The one thing the server remembers is the challenge
//!   of each answer whose passkey passed every check, until its options end ([`Sealer::use_once`]):
//!   a second answer to the same options is then `sign_in_expired`, so one answer never starts two
//!   sessions, nor writes two events. Only a person who holds a passkey of the install can add to
//!   that memory, one entry of 48 bytes for each sign-in, at most [`USED_ROOM`]; when it is full, a
//!   sign-in answers `sign_in_busy`. An answer that is refused uses nothing up: a caller may try
//!   the same options again, which gains nothing, as each try is a signature that the stored
//!   passkey does not take. Was "used once, also when the first answer failed" until 2026-12-01.
//!
//! # A sign-in, in order
//!
//! | # | When | The answer | Recorded |
//! |---|---|---|---|
//! | 1 | `Host` or `Origin` is not the public address | `wrong_host` or `wrong_origin` | — |
//! | 2 | The body is not `{"credential":{…}}` of an assertion, with or without the text `recovery_code`, or is over [`crate::http::SIGN_IN_BODY`] | `bad_request`; the state is not used | — |
//! | 3 | The server has no database | `not_ready` | — |
//! | 4 | No cookie of a sign-in's options, or one that this server did not sign, as after a restart; one that ran out; or one whose answer passed already | `sign_in_expired` | — |
//! | 5 | The client data cannot be read, is no sign-in's, is for another challenge, names a frame, or the answer names no account ([`passkey::RelyingParty::identify`]) | `sign_in_expired` for another challenge, `sign_in_refused` for the rest | A log line |
//! | 6 | No passkey has the credential id under the account of the user handle: an unknown credential, a deleted passkey, or a user handle that is not its account's | `sign_in_refused` | A log line |
//! | 7 | The passkey fails a check of section 7.2 | `sign_in_refused` | A log line, and the flagged event `account.sign_in_refused`, at most [`RECORDED_REFUSALS`] for one account in [`RECORDED_REFUSALS_WITHIN`] |
//! | 8 | The account needs a recovery code, and the request has none (`every_proof`) | `recovery_code_required` | A log line, and the flagged event `account.emergency_sign_in`, at most [`RECORDED_EMERGENCY_REFUSALS`] refused ones for one account in [`RECORDED_REFUSALS_WITHIN`] |
//! | 9 | The account needs a recovery code, and the one of the request is wrong, used already, replaced, or not of a code's form (`every_proof`) | `recovery_code_wrong` | As row 8 |
//! | 10 | The transaction waited [`LOCK_WAIT`] for a lock, or the memory of answers that passed is full ([`USED_ROOM`]) | `sign_in_busy`; nothing of the sign-in is written | For the emergency account, once its passkey passed: the flagged event `account.emergency_sign_in` with the reason `not_finished`, within the bound of row 8, and beyond it a log line. Else nothing |
//! | 11 | Otherwise | 200 `{"session_expires_in_seconds":604800}`, the session's cookie set and the options' cleared | The event `account.signed_in`; for a sign-in with a recovery code, the flagged event `account.emergency_sign_in` in its place |
//!
//! Steps 6 to 11 run in one transaction at READ COMMITTED that waits at most [`LOCK_WAIT`] for a
//! lock: find the passkey by its credential id and its account, and lock its row (`FOR UPDATE`);
//! check that no answer to these options passed already, and the answer against the passkey; then,
//! for a refusal, count and record its event; for an answer that passed, remember its challenge
//! ([`Sealer::use_once`]), check the recovery code of an account that needs one and use it up
//! ([`recovery::use_up`]), and, once every proof has passed, write the passkey's new counter and flag
//! BS, end the browser's earlier session, start the new one ([`session::start`]), and record
//! the sign-in; commit. The lock of the passkey's row
//! orders every sign-in with one passkey: the second reads the counter that the first wrote, so the
//! stored counter never goes back, and no two refusals of one passkey take the same place in the
//! count. The count is of the account, and an account has one passkey in phase 2. The step that
//! first gives an account a second passkey must order the count by the account: two refusals at
//! once, one for each passkey, could else both read 9 and record an 11th. Once the
//! transaction has begun, the sign-in runs to its end in a task of its own, also when the browser
//! goes away, as step D1's claim does. The caller sets the session's cookie after the commit.
//!
//! **One code for every failure of the passkey.** Steps 5 to 7 answer `sign_in_refused` whatever
//! failed, so no answer tells whether a credential, an account or a user handle exists. The one
//! other answer, `sign_in_expired` for another challenge, comes from a check of the browser's own
//! state before the database is asked anything, so it tells nothing of them either; it sends a
//! page whose options another tab replaced back for new ones, as an expired state does. The time of
//! an answer can tell more: a credential that the server knows costs a check of a signature and a
//! few statements more than one it does not, about a millisecond. To use that, a caller must hold a
//! credential id and an account's id, each 16 random bytes or more that the server never shows.
//!
//! **The browser's earlier session.** A sign-in ends the session whose cookie the browser sends, in
//! the same transaction, whoever's it was. The browser can hold one session cookie, which the new
//! one replaces, so the old session would live on for up to 7 days with no browser that knows it
//! is there, and be of use only to someone who copied its token. The event names it
//! (`ended_session`).
//!
//! # The emergency rule (step D3)
//!
//! `every_proof` is the one place that decides whether every proof of a sign-in has passed, once
//! the passkey has. The passkey is every proof, but for the account with the emergency mark while
//! the setting `single_sign_on_works` is on: the plan's emergency rule asks a recovery code of it
//! too ([`crate::recovery`]), and a flagged event for every attempt. Phase 2 has no way to turn the
//! setting on but the tests, and no way to make recovery codes but [`recovery::make_set`], which
//! phase 3 calls for the recovery kit.
//!
//! - **Both proofs, in one request.** The passkey's answer and the recovery code come together.
//!   The session starts only after both passed, in the transaction that uses the code up: a fault
//!   after the use leaves the code unused, and no session.
//! - **The passkey first.** The code is looked at only once the passkey passed every check, so
//!   only a holder of the emergency account's passkey can have a code checked, and a caller without
//!   it learns nothing of the rule: every failure of the passkey stays `sign_in_refused`.
//! - **After `recovery_code_required`**, the options are used: they work once for a passkey that
//!   passes. The page asks for new options, and the person uses the passkey again, now with a code.
//! - **One answer for every code that does not pass**, `recovery_code_wrong`: a wrong code, one
//!   that was used or replaced, and a text that is no code. No answer tells which.
//! - **A code for an account that needs none** is ignored, and not used up: an account without
//!   the emergency mark, or any account while single sign-on does not work.
//! - **The counter** of the passkey and its flag BS are written only once every proof has passed,
//!   as section 7.2 defers its updates until every check of the relying party has passed. A sign-in
//!   that is refused for its code writes its event and nothing else.
//! - **Every attempt is one flagged event, up to the cap of refused ones**,
//!   `account.emergency_sign_in`. Each sign-in with a code records it in place of
//!   `account.signed_in`, always. Each refused attempt records it too, the answers of rows 8 and
//!   9, but at most [`RECORDED_EMERGENCY_REFUSALS`] of one account in any
//!   [`RECORDED_REFUSALS_WITHIN`]: Q decided so on 2026-12-01, because a holder of the passkey
//!   could else fill a log that nobody may shorten. The last one recorded carries the flag
//!   `later_refusals_not_recorded`, so that a reader knows that the log may be silent about more.
//!   Beyond the cap a refused attempt is a log line only. Was "every attempt is one flagged event"
//!   until that day. An answer sent a second time is no attempt: its options were used.
//! - **An attempt that did not finish is recorded too.** Once the passkey of the emergency account
//!   has passed, the sign-in can still end without an answer about the code: the memory of answers
//!   that passed is full, a wait for a lock ran out, a statement failed, the commit did, or the
//!   sign-in's task ended without an answer, as when it panicked (since 2026-12-02; until then a
//!   task that panicked left no event). The transaction then saves nothing, also no event. So the sign-in records one afterwards, in a
//!   transaction of its own on the pool, with the reason `not_finished`, as a refused attempt
//!   within the same cap. Beyond the cap it is a log line only, as every refused attempt is: the
//!   line of a refusal, with the word `not_finished` and `recorded` false, written where that
//!   transaction decides not to record. When that write fails as well, the request answers as it
//!   would have, and the fault that is logged names both failures ([`Fault::Unrecorded`]).
//! - **A commit whose answer was lost leaves one event, not two.** A commit can succeed on the
//!   database while its answer never reaches the server, as when the connection breaks in
//!   between. The server then takes the sign-in as not finished, although its transaction was
//!   saved, with its event. So the transaction on the pool first asks whether the audit log holds
//!   an `account.emergency_sign_in` of this request's id already
//!   ([`audit::recorded_in_request_within`], one statement on the index of the counts), and
//!   records nothing when it does: one attempt is one event. The request still answers with the
//!   fault, and the browser gets no session cookie: the person signs in again, with another code,
//!   and the session that was saved ends unused after 12 hours. A commit that is still under way
//!   on the database when the server asks is not seen, and then leaves two events.
//! - **No tries are refused for their number.** [`crate::recovery`] says what a wrong code
//!   costs, a statement and at most one check of a hash for a caller who holds the passkey, and why
//!   a limit on tries would let that caller keep the rightful person out. The cap bounds what is
//!   written, not what is tried: the 11th wrong code is checked as the first was, and the right
//!   code signs in.
//!
//! # The limit on wrong tries
//!
//! A passkey cannot be guessed: a wrong try is a signature that the stored key does not take, and
//! finding one that it takes is as hard as breaking the key. So no count of wrong tries stands
//! between the person and a sign-in: a limit that refused sign-ins of an account after some wrong
//! tries would let anyone who learned its credential id and account id keep the only org admin out
//! with a few requests, which is what Q dropped the setup code's limit in a period for
//! (`wiki/decisions/setup-code-wrong-try-limit.md`). What is limited instead is what a caller who
//! is not signed in can make the server hold, do and write:
//!
//! - **Starts** ([`options`]): no statement; a challenge from the random source and one HMAC;
//!   nothing is kept.
//! - **Answers** ([`finish`]): each needs a cookie that this server signed, which costs one HMAC to
//!   check; then at most one check of a passkey's signature and one transaction of a few
//!   statements. An answer without such a cookie is refused before anything is read but its body.
//!   A flood of requests is the front's or the network's to stop, as for every route; none of them
//!   can take another person's options away.
//! - **The audit log**, which no role may ever shorten. A refused passkey of an account that the
//!   server knows (row 7) is a flagged event, for a person must see that someone holds the account's
//!   credential id and presents a proof that fails; but at most [`RECORDED_REFUSALS`] of one account
//!   in any [`RECORDED_REFUSALS_WITHIN`], counted from the audit log with
//!   [`audit::count_on_within`] under the lock of the passkey's row. Beyond that a refusal is a log
//!   line only (`recorded` false). A refusal that names no account the server knows (rows 5 and 6)
//!   is never an event: anyone could write as many as they liked. A refused emergency sign-in
//!   (rows 8 to 10) has a bound of its own, [`RECORDED_EMERGENCY_REFUSALS`] in the same period,
//!   counted in the same way with [`audit::count_by_a_visitor_on_within`]: the refused events and
//!   the sign-ins share one action, and only the refused ones come from a visitor. A sign-in
//!   that passed is always recorded: each uses up one of ten codes.
//!
//! # The events
//!
//! | Event | From | To | Facts | Flagged |
//! |---|---|---|---|---|
//! | `account.signed_in` | The person, through the API, in no role | The account | The ids `passkey`, `session`, and `ended_session` when one was ended; the flag `backed_up` | No |
//! | `account.sign_in_refused` | A visitor: nobody was signed in | The account | The id `passkey`; the word `reason` ([`SignInRefused::word`]) | Yes |
//! | `account.emergency_sign_in`, refused | A visitor: nobody was signed in | The account | The id `passkey`; the word `reason`, `recovery_code_needed` (row 8), `recovery_code_wrong` (row 9) or `not_finished` (row 10); on the last one recorded in the period, the flag `later_refusals_not_recorded` | Always |
//! | `account.emergency_sign_in`, signed in | The person, in no role | The account | The facts of `account.signed_in`; the id `recovery_code` of the code it used up; the number `recovery_codes_left` that the account has unused after it | Always |
//! | `account.signed_out` | The person, in no role | The account | The id `session` | No |
//!
//! No event holds a challenge, a credential, a signature, a token, a recovery code or a typed value:
//! the id of a recovery code is the id of its row, which the database made. A refusal is
//! one log line at the level `WARN`, `a sign-in was refused`, with the field `reason` (the word)
//! and `recorded` (whether an event was written), and nothing that the browser sent. The refusals
//! of rows 7 to 9 have this line, and so has an emergency sign-in that did not finish (row 10)
//! beyond the cap, which has no event. The task of a sign-in runs in the request's span, so the
//! line names the request also when it is written after the browser went away.
//!
//! # Signing out
//!
//! [`sign_out`] removes the session of the browser's cookie with [`session::end`], whether or not it
//! had ended, and records `account.signed_out` when it removed one, in one transaction. The answer
//! is 204 with the session's cookie cleared, also when the browser had no session, or one that was
//! gone already. So a sign-out that a browser sends at the same moment as a sign-in, from another
//! tab, can clear the cookie of the session that the sign-in just started, when its answer comes
//! last: that session then lives on the server with no browser that knows it, until it ends after
//! 12 hours without use. The server cannot tell which answer the browser handles last, and the
//! person, who asked to sign out, is signed out. A page of another site cannot make the browser sign out: the route takes `POST`
//! alone, the address check of [`crate::http::router`] refuses an `Origin` that is not the public
//! address, and the browser does not send the cookie, `SameSite=Strict`, with a request that
//! another site starts.
//!
//! # Who is signed in
//!
//! [`who_is_signed_in`] uses the session ([`session::use_live`], on a connection of the pool, as a
//! statement of its own), so the session lasts 12 more hours, never beyond its 7 days; then it
//! reads the person's name, work email, company and roles. A browser without a live session gets
//! nothing, and the route answers `not_signed_in`.

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use axum::http::{HeaderMap, HeaderValue};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use sqlx::postgres::PgPool;
use sqlx::types::{Json, JsonValue, Uuid};
use sqlx::{Connection, PgConnection, Postgres, Transaction};
use tracing::{Instrument, Span, warn};
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::api::Me;
use crate::audit::{self, Action, Caller, Details, Event, Name, Origin, Target, TargetKind, Value};
use crate::cookie;
use crate::db::{self, DbError};
use crate::error::ApiError;
use crate::passkey::{
    self, Assertion, NoOptions, Proven, RelyingParty, RequestOptions, SignIn, SignInRefused, StoredPasskey, UnknownForm,
};
use crate::recovery::{self, Typed};
use crate::session;
use crate::setup::{LOCK_WAIT, failed, wait_for_locks_at_most};

/// The most answers that passed whose challenges the server remembers at once.
///
/// [`Sealer::use_once`] keeps one for each sign-in of the last [`passkey::LIFETIME`], 48 bytes
/// each, so 3 megabytes at most. Only a person who holds a passkey of the install can add one.
pub const USED_ROOM: usize = 65_536;

/// The most characters of the cookie of a sign-in's options that the server reads. A value that
/// [`Sealer::seal`] writes has about 700; a longer one is not this server's.
pub const LONGEST_SEALED: usize = 2048;

/// How many refused sign-ins of one account the audit log records in any
/// [`RECORDED_REFUSALS_WITHIN`]. The module documentation says why there is a bound.
pub const RECORDED_REFUSALS: i64 = 10;

/// How many refused emergency sign-ins of one account the audit log records in any
/// [`RECORDED_REFUSALS_WITHIN`].
///
/// The refused ones are those refused for the recovery code, and those that did not finish. A
/// sign-in that passed is always recorded, and is not counted. The module documentation says why
/// there is a bound.
pub const RECORDED_EMERGENCY_REFUSALS: i64 = 10;

/// The period of [`RECORDED_REFUSALS`] and of [`RECORDED_EMERGENCY_REFUSALS`]: 24 hours.
pub const RECORDED_REFUSALS_WITHIN: Duration = Duration::from_hours(24);

/// The facts of the sign-in's events.
const PASSKEY: Name = Name::new("passkey");
const SESSION: Name = Name::new("session");
const ENDED_SESSION: Name = Name::new("ended_session");
const BACKED_UP: Name = Name::new("backed_up");
const REASON: Name = Name::new("reason");
/// The reason of an emergency sign-in that the passkey alone cannot make.
const RECOVERY_CODE_NEEDED: Name = Name::new("recovery_code_needed");
/// The reason of an emergency sign-in whose recovery code did not pass.
const RECOVERY_CODE_WRONG: Name = Name::new("recovery_code_wrong");
/// The reason of an emergency sign-in whose passkey passed and which then ended without an answer
/// about its recovery code.
const NOT_FINISHED: Name = Name::new("not_finished");
/// The flag of the last refused emergency sign-in that is recorded in a period: later ones of the
/// period are not in the audit log.
const LATER_REFUSALS_NOT_RECORDED: Name = Name::new("later_refusals_not_recorded");
/// The fact of an emergency sign-in that passed: the recovery code that it used up.
const RECOVERY_CODE: Name = Name::new("recovery_code");
/// The fact of an emergency sign-in that passed: the unused recovery codes that the account has left.
const RECOVERY_CODES_LEFT: Name = Name::new("recovery_codes_left");

/// The secret that signs the states of the sign-ins' options: 32 random bytes, wiped from memory
/// when dropped. It is never written anywhere.
struct Signing([u8; 32]);

impl Signing {
    /// New bytes from the operating system's random source.
    fn make() -> Result<Self, getrandom::Error> {
        let mut bytes = [0_u8; 32];
        getrandom::fill(&mut bytes)?;
        Ok(Self(bytes))
    }

    /// The HMAC-SHA-256 of `message` under the secret, ready to give its tag or to check one.
    fn mac(&self, message: &[u8]) -> Option<Hmac<Sha256>> {
        // HMAC takes a secret of any length, so this is always `Some`.
        let mut mac = Hmac::<Sha256>::new_from_slice(&self.0).ok()?;
        mac.update(message);
        Some(mac)
    }
}

impl Drop for Signing {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

impl ZeroizeOnDrop for Signing {}

/// What a [`Sealer`] shares between its clones.
struct Sealing {
    /// The secret, made when the first options are sealed.
    signing: OnceLock<Signing>,
    /// The moment this sealer was made: the ends of the options are counted from it, on a clock
    /// that never goes back.
    born: Instant,
    /// The digests of the challenges whose answers passed, each until its options end.
    used: Mutex<HashMap<[u8; 32], Instant>>,
    /// The most entries of `used`.
    room: usize,
}

/// Signs the state of a sign-in's options for the browser's cookie, and checks it on its return.
///
/// It also remembers which options were answered by a passkey that passed. The module
/// documentation, "The state between the two requests", says why. A clone shares the secret and
/// the memory. The server makes one, when it starts.
#[derive(Clone)]
pub struct Sealer(Arc<Sealing>);

/// The options of a cookie that [`Sealer::open`] took: their state, and when they end.
#[derive(Debug)]
#[non_exhaustive]
pub struct Opened {
    /// The state that checks the answer.
    pub state: SignIn,
    /// The moment the options end.
    pub until: Instant,
}

/// Why [`Sealer::use_once`] did not take the options.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum NotUsed {
    /// An answer to the same options passed already.
    #[error("an answer to these options passed already")]
    Already,
    /// The memory of answers that passed holds as many as it may.
    #[error("the memory of answers that passed is full")]
    Full,
    /// The options have ended, so nothing would remember that they were used.
    #[error("the options have ended")]
    Ended,
}

impl Default for Sealer {
    fn default() -> Self {
        Self::new()
    }
}

impl Sealer {
    /// A sealer that remembers at most [`USED_ROOM`] answers that passed.
    #[must_use]
    pub fn new() -> Self {
        Self::with_room(USED_ROOM)
    }

    /// A sealer that remembers at most `room` answers that passed.
    #[must_use]
    pub fn with_room(room: usize) -> Self {
        Self(Arc::new(Sealing {
            signing: OnceLock::new(),
            born: Instant::now(),
            used: Mutex::new(HashMap::new()),
            room,
        }))
    }

    /// The secret, made at its first use.
    fn signing(&self) -> Result<&Signing, getrandom::Error> {
        if let Some(signing) = self.0.signing.get() {
            return Ok(signing);
        }
        let made = Signing::make()?;
        // When two requests make one at once, the first to arrive is kept, and the other is wiped.
        Ok(self.0.signing.get_or_init(|| made))
    }

    /// The cookie's value for `state`, which works for `life` from now: the state and its end as
    /// JSON, and the HMAC of that under the secret, each as base64 for URLs, with a `.` between.
    ///
    /// # Errors
    ///
    /// [`Fault::Random`] when the system gives no random bytes for the secret, and
    /// [`Fault::Options`] when the state cannot be written, which its types do not allow.
    pub fn seal(&self, state: &SignIn, life: Duration) -> Result<String, Fault> {
        let signing = self.signing().map_err(Fault::Random)?;
        let until = self.0.born.elapsed().saturating_add(life).as_millis();
        let written = state.written().ok_or(Fault::Options(NoOptions))?;
        let sealed = serde_json::json!({ "until": u64::try_from(until).unwrap_or(u64::MAX), "sign_in": written });
        let message = sealed.to_string().into_bytes();
        let tag = signing.mac(&message).ok_or(Fault::Options(NoOptions))?.finalize().into_bytes();
        Ok(format!("{}.{}", URL_SAFE_NO_PAD.encode(&message), URL_SAFE_NO_PAD.encode(tag)))
    }

    /// The options of the cookie's value `value`: `None` unless this sealer signed it, it has not
    /// run out, and no answer to it passed already. Nothing of the value is read before its
    /// signature has passed, but its two parts as base64.
    #[must_use]
    pub fn open(&self, value: &str) -> Option<Opened> {
        if value.len() > LONGEST_SEALED {
            return None;
        }
        let (message, tag) = value.split_once('.')?;
        let message = URL_SAFE_NO_PAD.decode(message).ok()?;
        let tag = URL_SAFE_NO_PAD.decode(tag).ok()?;
        // No secret yet means that this server sealed nothing yet.
        self.0.signing.get()?.mac(&message)?.verify_slice(&tag).ok()?;
        let sealed: JsonValue = serde_json::from_slice(&message).ok()?;
        let until = self.0.born.checked_add(Duration::from_millis(sealed.get("until")?.as_u64()?))?;
        if until <= Instant::now() {
            return None;
        }
        let state = SignIn::read(sealed.get("sign_in")?)?;
        if self.is_used(&state.challenge_digest()) {
            return None;
        }
        Some(Opened { state, until })
    }

    /// Whether an answer to the options of the challenge with the digest `challenge` passed already.
    #[must_use]
    pub fn is_used(&self, challenge: &[u8; 32]) -> bool {
        let used = self.0.used.lock().unwrap_or_else(PoisonError::into_inner);
        used.get(challenge).is_some_and(|until| *until > Instant::now())
    }

    /// Whether the options of the challenge with the digest `challenge`, which end at `until`,
    /// work no more: they have ended, or an answer to them passed already. One reading of the
    /// clock decides both, so no moment lies between the end of the options and the end of the
    /// memory of their use.
    #[must_use]
    pub fn is_spent(&self, challenge: &[u8; 32], until: Instant) -> bool {
        let now = Instant::now();
        let used = self.0.used.lock().unwrap_or_else(PoisonError::into_inner);
        until <= now || used.get(challenge).is_some_and(|ends| *ends > now)
    }

    /// Remembers until `until` that an answer to the options of the challenge with the digest
    /// `challenge` passed, and drops what it remembered of options that have ended.
    ///
    /// # Errors
    ///
    /// [`NotUsed::Already`] when one passed already, [`NotUsed::Full`] when the memory holds as
    /// many as it may, and [`NotUsed::Ended`] when `until` has come: the memory of a challenge ends
    /// with its options, so an answer that waited past their end, as for a lock, must not pass
    /// then. It remembers nothing new in each case.
    pub fn use_once(&self, challenge: [u8; 32], until: Instant) -> Result<(), NotUsed> {
        let now = Instant::now();
        let mut used = self.0.used.lock().unwrap_or_else(PoisonError::into_inner);
        used.retain(|_, ends| *ends > now);
        let taken = if until <= now {
            Err(NotUsed::Ended)
        } else if used.contains_key(&challenge) {
            Err(NotUsed::Already)
        } else if used.len() >= self.0.room {
            Err(NotUsed::Full)
        } else {
            used.insert(challenge, until);
            Ok(())
        };
        drop(used);
        taken
    }
}

impl fmt::Debug for Sealer {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Sealer").field("room", &self.0.room).finish_non_exhaustive()
    }
}

/// The cookie that carries the signed state of a sign-in's options. The module documentation gives
/// its attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignInCookie {
    secure: bool,
}

impl SignInCookie {
    /// The name of the cookie when the public address is https.
    pub const SECURE_NAME: &'static str = "__Host-observatory-sign-in";

    /// The name of the cookie when the public address is http, as the local trial's is.
    pub const PLAIN_NAME: &'static str = "observatory-sign-in";

    /// The cookie of a server whose public address is https when `secure` says so.
    #[must_use]
    pub const fn new(secure: bool) -> Self {
        Self { secure }
    }

    /// The cookie's name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        if self.secure { Self::SECURE_NAME } else { Self::PLAIN_NAME }
    }

    /// The value of the `set-cookie` header that gives the browser `sealed`, as [`Sealer::seal`]
    /// wrote it, for `seconds`.
    #[must_use]
    pub fn set(self, sealed: &str, seconds: u32) -> HeaderValue {
        cookie::set_value(self.name(), sealed, seconds, self.secure)
    }

    /// The value of the `set-cookie` header that makes the browser drop the cookie.
    #[must_use]
    pub fn clear(self) -> HeaderValue {
        cookie::clear(self.name(), self.secure)
    }

    /// The value of the first cookie of this name in the `cookie` headers of a request that is not
    /// longer than [`LONGEST_SEALED`], read as [`session::SessionCookie::token_in`] reads its own.
    /// [`Sealer::open`] says whether it is this server's.
    #[must_use]
    pub fn value_in(self, headers: &HeaderMap) -> Option<String> {
        cookie::find_value(headers, self.name(), |value| (value.len() <= LONGEST_SEALED).then(|| value.to_owned()))
    }
}

/// Why a sign-in was refused. The module documentation says when each comes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
#[non_exhaustive]
pub enum Refusal {
    /// The browser holds no options that work: no cookie, one that this server did not sign, one
    /// that ran out, or one whose answer passed already.
    #[error("the browser holds no sign-in options that work")]
    Expired,
    /// The passkey's answer failed a check.
    #[error("the passkey's answer was refused: {refused}")]
    Passkey {
        /// The check that failed.
        refused: SignInRefused,
        /// Whether the audit log recorded the refusal: only for an account the server knows, and
        /// within [`RECORDED_REFUSALS`].
        recorded: bool,
    },
    /// The passkey passed, and the account needs a recovery code beside it, which the request did
    /// not have: `every_proof`.
    #[error("the account needs a recovery code beside its passkey")]
    RecoveryCodeNeeded {
        /// Whether the audit log recorded the refusal: within [`RECORDED_EMERGENCY_REFUSALS`].
        recorded: bool,
    },
    /// The passkey passed, and the recovery code of the request did not: it is wrong, used already,
    /// replaced, or not of a code's form.
    #[error("the recovery code is wrong or was used already")]
    RecoveryCodeWrong {
        /// Whether the audit log recorded the refusal: within [`RECORDED_EMERGENCY_REFUSALS`].
        recorded: bool,
    },
    /// The sign-in waited [`LOCK_WAIT`] for a lock, or the memory of answers that passed is full.
    #[error("the sign-in waited too long for a lock, or too many sign-ins passed at once")]
    Busy,
}

impl Refusal {
    /// The error that the API answers with.
    #[must_use]
    pub const fn api_error(self) -> ApiError {
        match self {
            Self::Expired | Self::Passkey { refused: SignInRefused::Challenge, .. } => ApiError::SignInExpired,
            Self::Passkey { .. } => ApiError::SignInRefused,
            Self::RecoveryCodeNeeded { .. } => ApiError::RecoveryCodeRequired,
            Self::RecoveryCodeWrong { .. } => ApiError::RecoveryCodeWrong,
            Self::Busy => ApiError::SignInBusy,
        }
    }
}

/// A fault of the server or the database in a sign-in: no answer about the request.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Fault {
    /// A statement failed, or the database could not be reached.
    #[error(transparent)]
    Database(#[from] DbError),
    /// The passkey library could not make the options.
    #[error(transparent)]
    Options(#[from] NoOptions),
    /// The system gave no random bytes for the secret that signs the options.
    #[error("the system gave no random bytes: {0}")]
    Random(getrandom::Error),
    /// The stored passkey is of a form that this program does not write.
    #[error(transparent)]
    StoredForm(#[from] UnknownForm),
    /// The stored hash of a recovery code could not be checked.
    #[error(transparent)]
    RecoveryCode(#[from] recovery::HashError),
    /// The task of a sign-in ended without an answer, as when it panicked.
    #[error("the task of a sign-in ended without an answer")]
    Task,
    /// An emergency sign-in whose passkey passed did not finish, and the event that says so could
    /// not be recorded either. The request answers as `ended` alone would.
    #[error("an emergency sign-in did not finish ({ended}), and its audit event could not be recorded: {source}")]
    Unrecorded {
        /// How the sign-in ended: busy, or on a fault.
        ended: Box<SignInError>,
        /// Why the event was not recorded.
        source: DbError,
    },
}

impl Fault {
    /// The error that the API answers with: `not_ready` when the database cannot be reached, and
    /// `internal` for every other fault. An emergency sign-in whose event could not be recorded
    /// answers as the sign-in ended.
    #[must_use]
    pub fn api_error(&self) -> ApiError {
        match self {
            Self::Database(error) => ApiError::for_database(error),
            Self::Options(_) | Self::Random(_) | Self::StoredForm(_) | Self::RecoveryCode(_) | Self::Task => {
                ApiError::Internal
            }
            Self::Unrecorded { ended, .. } => match ended.as_ref() {
                SignInError::Refused(refusal) => refusal.api_error(),
                SignInError::Fault(fault) => fault.api_error(),
            },
        }
    }
}

/// Why a sign-in gave no options or no session.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum SignInError {
    /// The sign-in was refused.
    #[error(transparent)]
    Refused(Refusal),
    /// A fault stopped it.
    #[error(transparent)]
    Fault(#[from] Fault),
}

impl From<Refusal> for SignInError {
    fn from(refusal: Refusal) -> Self {
        Self::Refused(refusal)
    }
}

/// A failed statement is a refusal when it waited too long for a lock, and a fault otherwise. No
/// rule of the database can break on what a client sends: the sign-in writes only what the server
/// made.
impl From<DbError> for SignInError {
    fn from(error: DbError) -> Self {
        match ApiError::for_database(&error) {
            ApiError::Busy => Self::Refused(Refusal::Busy),
            _ => Self::Fault(Fault::Database(error)),
        }
    }
}

/// A fault of a recovery code's check: a failed statement as any other of the sign-in, so that a
/// wait for the lock of the code is [`Refusal::Busy`], and a hash that cannot be checked as a fault.
impl From<recovery::Fault> for SignInError {
    fn from(fault: recovery::Fault) -> Self {
        match fault {
            recovery::Fault::Database(error) => error.into(),
            recovery::Fault::Hash(error) => Self::Fault(Fault::RecoveryCode(error)),
        }
    }
}

/// The options of a sign-in that [`options`] offers, for `POST /api/v1/sign-in/options`.
#[non_exhaustive]
pub struct Offered {
    /// The options for `navigator.credentials.get`.
    pub options: Box<RequestOptions>,
    /// How many seconds they work: [`passkey::LIFETIME`].
    pub seconds: u32,
    /// Their signed state, for the cookie.
    pub sealed: String,
}

impl fmt::Debug for Offered {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Offered").field("seconds", &self.seconds).finish_non_exhaustive()
    }
}

/// Makes the options of a sign-in, and signs their state with `sealer` for the browser's cookie.
/// It sends no statement, and keeps nothing.
///
/// # Errors
///
/// [`Fault::Options`] when the library fails, and [`Fault::Random`] when the system gives no random
/// bytes.
pub fn options(party: &RelyingParty, sealer: &Sealer) -> Result<Offered, Fault> {
    let (options, state) = party.start_sign_in()?;
    let signed = sealer.seal(&state, passkey::LIFETIME)?;
    let seconds = u32::try_from(passkey::LIFETIME.as_secs()).unwrap_or(u32::MAX);
    Ok(Offered { options, seconds, sealed: signed })
}

/// A sign-in that is done: the session it started, and whose it is.
#[derive(Debug)]
#[non_exhaustive]
pub struct SignedIn {
    /// The new session, with its token for the cookie.
    pub session: session::Started,
    /// The person's id.
    pub person: Uuid,
}

/// What the browser sends with its answer, in its cookies: the signed state of its sign-in's
/// options, and the token of its earlier session, when it has one.
#[derive(Debug)]
#[non_exhaustive]
pub struct Cookies {
    /// The signed state of the options ([`SignInCookie`]).
    pub options: String,
    /// The token of the browser's session ([`session::SessionCookie`]), which a sign-in ends.
    pub session: Option<session::Token>,
}

impl Cookies {
    /// The cookies with the options' signed state `options` and the session's token `session`.
    #[must_use]
    pub const fn new(options: String, session: Option<session::Token>) -> Self {
        Self { options, session }
    }
}

/// What the browser sends as the proofs of a sign-in, in its body: the passkey's answer, and what
/// the body brought as a recovery code.
#[derive(Debug)]
#[non_exhaustive]
pub struct Presented {
    /// The passkey's answer to the options.
    pub passkey: Box<Assertion>,
    /// The recovery code of the body, as [`Typed::read`] read it.
    pub recovery_code: Typed,
}

impl Presented {
    /// The proofs of a body with the passkey's answer `passkey` and the recovery code
    /// `recovery_code`.
    #[must_use]
    pub const fn new(passkey: Box<Assertion>, recovery_code: Typed) -> Self {
        Self { passkey, recovery_code }
    }
}

/// What a sign-in needs in its task: the answer and its state, when its options end, the account
/// and the credential id that the answer names, the recovery code of the request, the browser's
/// earlier session, and the request's id.
struct Attempt {
    answer: Box<Assertion>,
    recovery_code: Typed,
    state: SignIn,
    until: Instant,
    account: Uuid,
    credential_id: Vec<u8>,
    earlier_session: Option<session::Token>,
    request_id: Uuid,
}

/// Checks the proofs `presented` of a sign-in, and signs the person in, in the request `request_id`.
///
/// The passkey's answer is checked against the options of the browser's cookies, which `sealer`
/// signed, and the recovery code when the account needs one. The session of the cookies, if any,
/// is ended. The module documentation gives the order, and what each refusal leaves behind.
///
/// # Errors
///
/// [`SignInError::Refused`] for each refusal of the module documentation, and
/// [`SignInError::Fault`] when the database or the server fails. Nothing of the sign-in is written
/// then, but for the event of a refusal.
pub async fn finish(
    pool: &PgPool,
    party: &RelyingParty,
    sealer: &Sealer,
    cookies: Cookies,
    presented: Presented,
    request_id: Uuid,
) -> Result<SignedIn, SignInError> {
    let Cookies { options, session: earlier_session } = cookies;
    let Presented { passkey: answer, recovery_code } = presented;
    let Some(Opened { state, until }) = sealer.open(&options) else {
        return Err(Refusal::Expired.into());
    };
    let (account, credential_id) = match party.identify(&answer, &state) {
        Ok((account, credential_id)) => (account, credential_id.to_vec()),
        Err(refused) => return Err(Refusal::Passkey { refused, recorded: false }.into()),
    };
    let attempt = Attempt { answer, recovery_code, state, until, account, credential_id, earlier_session, request_id };
    let checks = Checks { party: party.clone(), sealer: sealer.clone() };
    let pool = pool.clone();
    // From here on the sign-in is the task's. Dropping its handle, as a request that goes away or
    // runs out of time does, leaves the task running to its end. It keeps the request's span, so
    // that a line it writes names the request.
    //
    // The task and this function share `passed`: the task writes there that the emergency
    // account's passkey passed, so that this function knows it also when the task ends without
    // an answer.
    let passed = Arc::new(OnceLock::new());
    let (in_the_task, for_the_task) = (pool.clone(), Arc::clone(&passed));
    let to_the_end = async move { sign_in_to_the_end(&in_the_task, &checks, attempt, &for_the_task).await };
    let recording = |passed, error| async move { record_that_it_did_not_finish(&pool, passed, error).await };
    Box::pin(in_a_task(to_the_end.instrument(Span::current()), &passed, recording)).await
}

/// Runs the sign-in `work` in a task of its own and gives back what it ended with.
///
/// A task that ends without an answer, as when it panicked, is the fault [`Fault::Task`]. Its
/// transaction was dropped, so it saved nothing, also no event. When the task had written into
/// `passed` by then that the passkey of the emergency account passed, the attempt has to leave an
/// event all the same: `record` then records it, as for every emergency sign-in that did not
/// finish ([`record_that_it_did_not_finish`]), and gives the error that the request ends with.
/// Until 2026-12-02 such a sign-in left no event.
async fn in_a_task<W, R, F>(work: W, passed: &OnceLock<PassedPasskey>, record: R) -> Result<SignedIn, SignInError>
where
    W: Future<Output = Result<SignedIn, SignInError>> + Send + 'static,
    R: FnOnce(PassedPasskey, SignInError) -> F,
    F: Future<Output = SignInError>,
{
    match tokio::spawn(work).await {
        Ok(ended) => ended,
        Err(_) => match passed.get() {
            Some(passed) => Err(record(*passed, Fault::Task.into()).await),
            None => Err(Fault::Task.into()),
        },
    }
}

/// What checks a sign-in's answer: the relying party, and the sealer that knows which options were
/// answered already.
struct Checks {
    party: RelyingParty,
    sealer: Sealer,
}

/// The work of [`finish`] in its task: the sign-in in its transaction, and then, for an emergency
/// sign-in whose passkey passed and which did not finish, the event that says so.
async fn sign_in_to_the_end(
    pool: &PgPool,
    checks: &Checks,
    attempt: Attempt,
    passed: &OnceLock<PassedPasskey>,
) -> Result<SignedIn, SignInError> {
    // The connection of the sign-in goes back to the pool before the event asks for one.
    let ended = Box::pin(sign_in_on(pool, checks, attempt, passed)).await;
    match (ended, passed.get().copied()) {
        (Err(error), Some(passed)) if did_not_finish(&error) => {
            Err(Box::pin(record_that_it_did_not_finish(pool, passed, error)).await)
        }
        (ended, _) => ended,
    }
}

/// The sign-in on a connection of the pool, in the transaction on it. `passed` is set as
/// `check_every_proof` sets it.
async fn sign_in_on(
    pool: &PgPool,
    checks: &Checks,
    attempt: Attempt,
    passed: &OnceLock<PassedPasskey>,
) -> Result<SignedIn, SignInError> {
    let mut connection = db::connection(pool).await?;
    let mut transaction = connection.begin().await.map_err(failed("begin a sign-in's transaction"))?;
    let ended = Box::pin(sign_in_in(&mut transaction, checks, attempt, passed)).await;
    end_the_sign_in(transaction, ended).await
}

/// The passkey of the emergency account that passed every check in a sign-in that needs a recovery
/// code too, in the request `request_id`: what the event of an attempt that did not finish names.
#[derive(Debug, Clone, Copy)]
struct PassedPasskey {
    account: Uuid,
    passkey: Uuid,
    request_id: Uuid,
}

/// Whether a sign-in that ended with `error` ended without an answer about its proofs: it was
/// busy, or met a fault. Its transaction saved nothing then, also no event.
const fn did_not_finish(error: &SignInError) -> bool {
    matches!(error, SignInError::Refused(Refusal::Busy) | SignInError::Fault(_))
}

/// Records that the emergency sign-in with the passkey `passed`, which ended with `error`, did not
/// finish, and gives back the error that the request ends with: `error`, or, when the event could
/// not be recorded either, the fault that holds both.
///
/// Beyond the cap of recorded refusals the attempt leaves no event, so it leaves the line of a
/// refusal here, where that is decided: the request's answer, `sign_in_busy` or a fault, does not
/// carry it.
async fn record_that_it_did_not_finish(pool: &PgPool, passed: PassedPasskey, error: SignInError) -> SignInError {
    match Box::pin(not_finished_on(pool, passed)).await {
        Ok(NotFinished::BeyondTheCap) => {
            log_refused(NOT_FINISHED.as_str(), false);
            error
        }
        Ok(NotFinished::Recorded | NotFinished::SavedAfterAll) => error,
        Err(source) => Fault::Unrecorded { ended: Box::new(error), source }.into(),
    }
}

/// The line of a sign-in that was refused, at the level `WARN`: the one word `reason` of the check
/// that failed or of the emergency rule's refusal, whether the audit log recorded it, and nothing
/// that the browser sent. The module documentation, "The events", says which refusals have it.
pub(crate) fn log_refused(reason: &str, recorded: bool) {
    warn!(reason, recorded, "a sign-in was refused");
}

/// What became of the event of an emergency sign-in that did not finish.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NotFinished {
    /// The event was recorded, with the reason `not_finished`.
    Recorded,
    /// [`RECORDED_EMERGENCY_REFUSALS`] refused ones are recorded in the period already: no event.
    BeyondTheCap,
    /// The audit log holds an emergency sign-in of this request already: the sign-in's own
    /// transaction was saved after all, and only the answer to its commit was lost. No second event.
    SavedAfterAll,
}

/// The transaction of [`record_that_it_did_not_finish`], on a connection of the pool. Gives back
/// what became of the event: it records one within [`RECORDED_EMERGENCY_REFUSALS`], unless the
/// request has one already.
async fn not_finished_on(pool: &PgPool, passed: PassedPasskey) -> Result<NotFinished, DbError> {
    let mut connection = db::connection(pool).await?;
    let mut transaction = connection.begin().await.map_err(failed("begin a transaction"))?;
    match not_finished_in(&mut transaction, passed).await {
        Ok(recorded) => {
            transaction.commit().await.map_err(failed("save the event of an emergency sign-in that did not finish"))?;
            Ok(recorded)
        }
        Err(error) => {
            drop(transaction.rollback().await);
            Err(error)
        }
    }
}

/// The statements of [`not_finished_on`], inside its transaction.
///
/// First it asks whether the audit log holds an emergency sign-in of this request already. A
/// sign-in whose commit failed by the server's knowledge may have been saved on the database, when
/// only the answer to the commit was lost; its event then stands for the attempt, and a second one
/// would make one attempt look like two. The question is one statement on the index that serves
/// the count of the refusals, which reads the same few rows.
///
/// Then it locks the passkey's row, as a sign-in does, so that the count of the recorded refusals
/// has its order here too. A passkey that a reset removed meanwhile locks nothing, and the event
/// is recorded all the same.
async fn not_finished_in(transaction: &mut PgConnection, passed: PassedPasskey) -> Result<NotFinished, DbError> {
    wait_for_locks_at_most(transaction, LOCK_WAIT).await?;
    let saved_after_all = audit::recorded_in_request_within(
        &mut *transaction,
        Action::EmergencySignIn,
        passed.request_id,
        RECORDED_REFUSALS_WITHIN,
    )
    .await?;
    if saved_after_all {
        return Ok(NotFinished::SavedAfterAll);
    }
    sqlx::query("SELECT FROM passkey WHERE id = $1 FOR UPDATE")
        .bind(passed.passkey)
        .execute(&mut *transaction)
        .await
        .map_err(failed("lock the passkey of an emergency sign-in that did not finish"))?;
    let recorded = record_a_refused_emergency_sign_in(transaction, passed, NOT_FINISHED).await?;
    Ok(if recorded { NotFinished::Recorded } else { NotFinished::BeyondTheCap })
}

/// Ends the transaction of a sign-in as `ended` says. A sign-in and a refusal are saved, with what
/// they wrote: the session and its event, or the event of the refusal, or nothing. A fault saves
/// nothing.
async fn end_the_sign_in(
    transaction: Transaction<'_, Postgres>,
    ended: Result<Result<SignedIn, Refusal>, SignInError>,
) -> Result<SignedIn, SignInError> {
    match ended {
        Ok(ended) => {
            transaction.commit().await.map_err(failed("save the sign-in"))?;
            Ok(ended?)
        }
        Err(error) => {
            // A failed rollback leaves nothing either: the connection ends.
            drop(transaction.rollback().await);
            Err(error)
        }
    }
}

/// The passkey that a sign-in found and locked, and what the sign-in needs of its account.
struct Found {
    /// The passkey's id.
    passkey: Uuid,
    /// The stored form of the passkey.
    credential: JsonValue,
    /// The account's id: the user handle.
    account: Uuid,
    /// The person of the account.
    person: Uuid,
    /// Whether the account has the emergency mark.
    emergency: bool,
    /// Whether the setting `single_sign_on_works` is on.
    single_sign_on_works: bool,
}

/// The statement that finds the passkey of the credential id `$1` whose account is `$2`, the user
/// handle, with its account and the one setting, and locks the passkey's row until the
/// transaction ends. A credential id of another account, or of none, finds nothing.
const FIND_AND_LOCK: &str = "SELECT p.id, p.credential, a.person_id, a.emergency, s.single_sign_on_works \
     FROM passkey p JOIN account a ON a.id = p.account_id CROSS JOIN setting s \
     WHERE p.credential_id = $1 AND p.account_id = $2 FOR UPDATE OF p";

/// What [`FIND_AND_LOCK`] gives.
type FoundRow = (Uuid, JsonValue, Uuid, bool, bool);

/// The statements of a sign-in inside its transaction, in the order of the module documentation.
/// It gives the sign-in, or the refusal, that the transaction saves; or an error, which saves
/// nothing.
///
/// `passed` is set as `check_every_proof` sets it.
async fn sign_in_in(
    transaction: &mut PgConnection,
    checks: &Checks,
    attempt: Attempt,
    passed_passkey: &OnceLock<PassedPasskey>,
) -> Result<Result<SignedIn, Refusal>, SignInError> {
    let Attempt { answer, recovery_code, state, until, account, credential_id, earlier_session, request_id } = attempt;
    wait_for_locks_at_most(transaction, LOCK_WAIT).await?;
    let Some(found) = find_and_lock(transaction, account, &credential_id).await? else {
        return Ok(Err(Refusal::Passkey { refused: SignInRefused::Unknown, recorded: false }));
    };
    let given = Given { answer: &answer, recovery_code, state, until, request_id };
    let passed = match Box::pin(check_every_proof(transaction, checks, &found, given, passed_passkey)).await? {
        Ok(passed) => passed,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let signing_in = sign_the_person_in(transaction, &found, passed, earlier_session.as_ref(), request_id);
    Box::pin(signing_in).await.map(Ok)
}

/// What the browser gave for one sign-in: its answer, its recovery code, the state of its options
/// and their end, in the request `request_id`.
struct Given<'a> {
    answer: &'a Assertion,
    recovery_code: Typed,
    state: SignIn,
    until: Instant,
    request_id: Uuid,
}

/// A sign-in whose proofs have all passed: the stored passkey, what the answer proved, and the
/// recovery code that the sign-in used up, when the account needed one.
struct Passed {
    stored: StoredPasskey,
    proven: Proven,
    recovery_code: Option<Uuid>,
}

/// Checks the answer of `given` against the passkey `found` and the state of its options, and then
/// every other proof ([`every_proof`]). A refusal records its event, and gives the refusal; once
/// every proof has passed, it gives the stored passkey, what the answer proved, and the recovery
/// code that it used up.
///
/// The options work once for a passkey that passes. Under the lock of the passkey's row, an answer
/// to options that another answer used meanwhile, or that ended while it waited, is
/// `sign_in_expired` before the passkey is checked: checked first, a replay of a passkey that counts would fail the counter, and record a
/// refusal that nobody made. An answer that passes is remembered before anything else comes of it,
/// so it can neither start two sessions nor record two emergency sign-ins.
///
/// `passed_passkey` is set once the passkey of an account that needs a recovery code has passed
/// in an answer that is no replay: from then on the attempt has to leave an event. When this
/// sign-in then ends busy or on a fault, its transaction saves none, and the caller records one.
async fn check_every_proof(
    transaction: &mut PgConnection,
    checks: &Checks,
    found: &Found,
    given: Given<'_>,
    passed_passkey: &OnceLock<PassedPasskey>,
) -> Result<Result<Passed, Refusal>, SignInError> {
    let Given { answer, recovery_code, state, until, request_id } = given;
    let challenge = state.challenge_digest();
    // The options may have ended while this sign-in waited for a connection or for the lock.
    if checks.sealer.is_spent(&challenge, until) {
        return Ok(Err(Refusal::Expired));
    }
    let stored = StoredPasskey::read(&found.credential).map_err(Fault::from)?;
    let proven = match checks.party.finish_sign_in(answer, state, &stored) {
        Ok(proven) => proven,
        Err(refused) => {
            let recorded = record_a_refusal(transaction, found, refused, request_id).await?;
            return Ok(Err(Refusal::Passkey { refused, recorded }));
        }
    };
    let emergency = needs_a_recovery_code(found).then_some(PassedPasskey {
        account: found.account,
        passkey: found.passkey,
        request_id,
    });
    match checks.sealer.use_once(challenge, until) {
        Ok(()) => {}
        // A replay, or an answer that came too late: no attempt, and no event.
        Err(NotUsed::Already | NotUsed::Ended) => return Ok(Err(Refusal::Expired)),
        Err(NotUsed::Full) => {
            note_that_it_passed(passed_passkey, emergency);
            return Ok(Err(Refusal::Busy));
        }
    }
    note_that_it_passed(passed_passkey, emergency);
    let needed = match Box::pin(every_proof(transaction, found, recovery_code)).await? {
        Proofs::Passkey => return Ok(Ok(Passed { stored, proven, recovery_code: None })),
        Proofs::Both { recovery_code } => {
            return Ok(Ok(Passed { stored, proven, recovery_code: Some(recovery_code) }));
        }
        Proofs::RecoveryCodeNeeded => true,
        Proofs::RecoveryCodeWrong => false,
    };
    let reason = if needed { RECOVERY_CODE_NEEDED } else { RECOVERY_CODE_WRONG };
    let passed = PassedPasskey { account: found.account, passkey: found.passkey, request_id };
    let recorded = record_a_refused_emergency_sign_in(transaction, passed, reason).await?;
    Ok(Err(if needed { Refusal::RecoveryCodeNeeded { recorded } } else { Refusal::RecoveryCodeWrong { recorded } }))
}

/// Writes into `passed` that the passkey `emergency` of the emergency account passed, for the one
/// who records the attempt when this sign-in does not finish. An account that needs no recovery
/// code has no `emergency`, and writes nothing. A sign-in writes at most once.
fn note_that_it_passed(passed: &OnceLock<PassedPasskey>, emergency: Option<PassedPasskey>) {
    if let Some(emergency) = emergency {
        passed.get_or_init(|| emergency);
    }
}

/// Signs the person of `found` in, once every proof has passed: writes the passkey's new counter
/// and flag BS, ends the browser's `earlier_session`, starts the new session, and records
/// `account.signed_in`, or `account.emergency_sign_in` for a sign-in that used a recovery code up.
async fn sign_the_person_in(
    transaction: &mut PgConnection,
    found: &Found,
    passed: Passed,
    earlier_session: Option<&session::Token>,
    request_id: Uuid,
) -> Result<SignedIn, SignInError> {
    let Passed { mut stored, proven, recovery_code } = passed;
    if let Some(updated) = stored.after(&proven) {
        update_the_passkey(transaction, found.passkey, updated).await?;
    }
    let ended = match earlier_session {
        Some(token) => session::end(&mut *transaction, token).await?,
        None => None,
    };
    let started = session::start(&mut *transaction, found.account).await?;
    let done = Done {
        session: started.session.id,
        ended_session: ended.map(|ended| ended.id),
        backed_up: proven.backed_up(),
        recovery_code,
    };
    Box::pin(record_the_sign_in(transaction, found, done, request_id)).await?;
    Ok(SignedIn { session: started, person: found.person })
}

/// What a sign-in did, for its event: the session it started, the browser's earlier session that it
/// ended, whether the passkey is backed up, and the recovery code that it used up.
struct Done {
    session: Uuid,
    ended_session: Option<Uuid>,
    backed_up: bool,
    recovery_code: Option<Uuid>,
}

/// The passkey of the credential id `credential_id` whose account is `account`, locked, or `None`.
async fn find_and_lock(
    transaction: &mut PgConnection,
    account: Uuid,
    credential_id: &[u8],
) -> Result<Option<Found>, DbError> {
    let row: Option<FoundRow> = sqlx::query_as(FIND_AND_LOCK)
        .bind(credential_id)
        .bind(account)
        .fetch_optional(transaction)
        .await
        .map_err(failed("find the passkey of a sign-in"))?;
    Ok(row.map(|(passkey, credential, person, emergency, single_sign_on_works)| Found {
        passkey,
        credential,
        account,
        person,
        emergency,
        single_sign_on_works,
    }))
}

/// What the proofs of a sign-in come to, once its passkey has passed every check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Proofs {
    /// The passkey is every proof of this account now: the person may be signed in.
    Passkey,
    /// The account needed a recovery code beside the passkey, and the request's passed and is used
    /// up: the person may be signed in.
    Both {
        /// The id of the code that was used up.
        recovery_code: Uuid,
    },
    /// The account needs a recovery code beside the passkey, and the request had none.
    RecoveryCodeNeeded,
    /// The account needs a recovery code beside the passkey, and the request's did not pass.
    RecoveryCodeWrong,
}

/// Whether the account of `found` needs a recovery code beside its passkey: the account with the
/// emergency mark, while the setting `single_sign_on_works` is on (the plan's emergency rule).
const fn needs_a_recovery_code(found: &Found) -> bool {
    found.emergency && found.single_sign_on_works
}

/// Whether every proof of a sign-in has passed, now that the passkey of `found` has: the one place
/// that decides it. `typed` is what the request brought as a recovery code.
///
/// The passkey is every proof, but for an account that needs a recovery code
/// ([`needs_a_recovery_code`]). For any other account `typed` is ignored, and nothing is used up.
/// For that account, a code that is one of its unused codes passes, and is used up in the
/// sign-in's transaction ([`recovery::use_up`]); no code, and a code that does not pass, are the two
/// refusals of the emergency rule. A text that is no code costs no statement.
async fn every_proof(transaction: &mut PgConnection, found: &Found, typed: Typed) -> Result<Proofs, SignInError> {
    if !needs_a_recovery_code(found) {
        return Ok(Proofs::Passkey);
    }
    let code = match typed {
        Typed::Nothing => return Ok(Proofs::RecoveryCodeNeeded),
        Typed::Unreadable => return Ok(Proofs::RecoveryCodeWrong),
        Typed::Code(code) => code,
    };
    let used = Box::pin(recovery::use_up(transaction, found.account, code)).await?;
    Ok(used.map_or(Proofs::RecoveryCodeWrong, |recovery_code| Proofs::Both { recovery_code }))
}

/// A refusal's word as a fact of an audit event. Each word is text of the source, and a test holds
/// every one to the rules of a name, so this never panics.
const fn reason(refused: SignInRefused) -> Name {
    Name::new(refused.word())
}

/// Records the flagged event `account.sign_in_refused` of the refused passkey of `found`, unless
/// [`RECORDED_REFUSALS`] of the account are recorded within [`RECORDED_REFUSALS_WITHIN`] already.
/// Gives back whether it recorded one. The lock of the passkey's row orders the count.
async fn record_a_refusal(
    transaction: &mut PgConnection,
    found: &Found,
    refused: SignInRefused,
    request_id: Uuid,
) -> Result<bool, DbError> {
    let target = Target::new(TargetKind::Account, found.account);
    let recorded =
        audit::count_on_within(&mut *transaction, Action::SignInRefused, target, RECORDED_REFUSALS_WITHIN).await?;
    if recorded >= RECORDED_REFUSALS {
        return Ok(false);
    }
    let details = Details::new().fact(PASSKEY, Value::Id(found.passkey)).fact(REASON, Value::Word(reason(refused)));
    let visitor = Origin::Api { request_id, caller: Caller::Visitor };
    let event = Event::new(Action::SignInRefused, visitor).on(target).with_details(details).flag();
    audit::record(transaction, &event).await.map(|_| true)
}

/// Records the event `account.emergency_sign_in`, always flagged, of a sign-in of the emergency
/// account whose passkey `passed` and which signed nobody in, with the word `reason`: no recovery
/// code was given, the one that was given did not pass, or the sign-in did not finish.
///
/// It records nothing when [`RECORDED_EMERGENCY_REFUSALS`] refused ones of the account are
/// recorded within [`RECORDED_REFUSALS_WITHIN`] already, and gives back whether it recorded one.
/// The last one that it records in a period carries the flag `later_refusals_not_recorded`. The
/// lock of the passkey's row, which the caller holds, orders the count. Only the refused events
/// are counted, those from a visitor: a sign-in that passed has the same action, and is always
/// recorded.
async fn record_a_refused_emergency_sign_in(
    transaction: &mut PgConnection,
    passed: PassedPasskey,
    reason: Name,
) -> Result<bool, DbError> {
    let target = Target::new(TargetKind::Account, passed.account);
    let action = Action::EmergencySignIn;
    let recorded =
        audit::count_by_a_visitor_on_within(&mut *transaction, action, target, RECORDED_REFUSALS_WITHIN).await?;
    if recorded >= RECORDED_EMERGENCY_REFUSALS {
        return Ok(false);
    }
    let mut details = Details::new().fact(PASSKEY, Value::Id(passed.passkey)).fact(REASON, Value::Word(reason));
    if recorded.saturating_add(1) >= RECORDED_EMERGENCY_REFUSALS {
        details = details.fact(LATER_REFUSALS_NOT_RECORDED, Value::Flag(true));
    }
    let visitor = Origin::Api { request_id: passed.request_id, caller: Caller::Visitor };
    let event = Event::new(action, visitor).on(target).with_details(details);
    audit::record(transaction, &event).await.map(|_| true)
}

/// Writes the stored form `updated` of the passkey `passkey`: its new counter and flag BS.
async fn update_the_passkey(transaction: &mut PgConnection, passkey: Uuid, updated: JsonValue) -> Result<(), DbError> {
    sqlx::query("UPDATE passkey SET credential = $2 WHERE id = $1")
        .bind(passkey)
        .bind(Json(updated))
        .execute(transaction)
        .await
        .map(drop)
        .map_err(failed("write the passkey's counter"))
}

/// Records the event of the sign-in of `found`, which did `done`, from the person, in no role.
///
/// It is `account.signed_in`, or, for a sign-in that used a recovery code up,
/// `account.emergency_sign_in`, which is always flagged, with the code's id and how many unused
/// codes the account has left.
async fn record_the_sign_in(
    transaction: &mut PgConnection,
    found: &Found,
    done: Done,
    request_id: Uuid,
) -> Result<(), DbError> {
    let mut details = Details::new()
        .fact(PASSKEY, Value::Id(found.passkey))
        .fact(SESSION, Value::Id(done.session))
        .fact(BACKED_UP, Value::Flag(done.backed_up));
    if let Some(ended) = done.ended_session {
        details = details.fact(ENDED_SESSION, Value::Id(ended));
    }
    let action = if let Some(code) = done.recovery_code {
        let left = recovery::unused(transaction, found.account).await?;
        details = details.fact(RECOVERY_CODE, Value::Id(code)).fact(RECOVERY_CODES_LEFT, Value::Number(left));
        Action::EmergencySignIn
    } else {
        Action::SignedIn
    };
    let person = Caller::Person { id: found.person, acting_as: None };
    let event = Event::new(action, Origin::Api { request_id, caller: person })
        .on(Target::new(TargetKind::Account, found.account))
        .with_details(details);
    audit::record(transaction, &event).await.map(drop)
}

/// Ends the session of `token`, as a sign-out does, and records `account.signed_out` when there
/// was one to end, in one transaction, in the request `request_id`. Gives back the session it ended.
///
/// # Errors
///
/// Fails when a statement fails, and then ends nothing.
pub async fn sign_out(
    pool: &PgPool,
    token: &session::Token,
    request_id: Uuid,
) -> Result<Option<session::Session>, DbError> {
    let mut connection = db::connection(pool).await?;
    let mut transaction = connection.begin().await.map_err(failed("begin a sign-out's transaction"))?;
    let ended = session::end(&mut *transaction, token).await?;
    if let Some(ended) = ended {
        record_the_sign_out(&mut transaction, ended, request_id).await?;
    }
    transaction.commit().await.map_err(failed("save the sign-out"))?;
    Ok(ended)
}

/// Records the event `account.signed_out` of the session `ended`, inside the sign-out's transaction.
async fn record_the_sign_out(
    transaction: &mut PgConnection,
    ended: session::Session,
    request_id: Uuid,
) -> Result<(), DbError> {
    let person: Uuid = sqlx::query_scalar("SELECT person_id FROM account WHERE id = $1")
        .bind(ended.account)
        .fetch_one(&mut *transaction)
        .await
        .map_err(failed("find the person of a session"))?;
    let caller = Caller::Person { id: person, acting_as: None };
    let event = Event::new(Action::SignedOut, Origin::Api { request_id, caller })
        .on(Target::new(TargetKind::Account, ended.account))
        .with_details(Details::new().fact(SESSION, Value::Id(ended.id)));
    audit::record(transaction, &event).await.map(drop)
}

/// The statement that reads the person of the account `$1`, the company and the person's roles.
const PERSON_OF_AN_ACCOUNT: &str = "SELECT p.name::text, p.email::text, o.name::text, \
     ARRAY(SELECT g.role::text FROM role_grant g WHERE g.person_id = p.id ORDER BY 1) \
     FROM account a JOIN person p ON p.id = a.person_id JOIN organisation o ON o.id = p.organisation_id \
     WHERE a.id = $1";

/// What [`PERSON_OF_AN_ACCOUNT`] gives.
type PersonRow = (String, String, String, Vec<String>);

/// Who is signed in with the session of `token`, after a use of it.
///
/// `None` when the session has ended or does not exist. Each statement is one of its own on a
/// connection of the pool: the use holds the session's row only for its statement.
///
/// # Errors
///
/// Fails when a statement fails.
pub async fn who_is_signed_in(pool: &PgPool, token: &session::Token) -> Result<Option<Me>, DbError> {
    let mut connection = db::connection(pool).await?;
    let Some(session) = session::use_live(&mut *connection, token).await? else {
        return Ok(None);
    };
    let row: Option<PersonRow> = sqlx::query_as(PERSON_OF_AN_ACCOUNT)
        .bind(session.account)
        .fetch_optional(&mut *connection)
        .await
        .map_err(failed("read who is signed in"))?;
    Ok(row.map(|(name, email, organisation_name, roles)| Me::new(name, email, organisation_name, roles)))
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use std::time::{Duration, Instant};

    use base64::Engine;
    use base64::engine::general_purpose::URL_SAFE_NO_PAD;

    use std::sync::{Arc, Mutex, OnceLock};

    use sqlx::types::Uuid;

    use super::{
        Fault, LONGEST_SEALED, NotUsed, PassedPasskey, Refusal, Sealer, SignInCookie, SignInError, SignedIn, in_a_task,
        reason,
    };
    use crate::error::ApiError;
    use crate::passkey::{self, RelyingParty, SignIn, SignInRefused};
    use crate::settings::PublicAddress;

    /// Compiles only for a type that is wiped from memory when it is dropped.
    const fn is_wiped_on_drop<T: zeroize::ZeroizeOnDrop>() {}

    /// `value` with the character at `at` changed to another letter of base64.
    fn changed_at(value: &str, at: usize) -> String {
        let mut bytes = value.as_bytes().to_vec();
        let byte = bytes.get_mut(at).expect("the value is that long");
        *byte = if *byte == b'A' { b'B' } else { b'A' };
        String::from_utf8(bytes).expect("the value is ASCII")
    }

    /// The state of new options of a sign-in at `http://localhost`.
    fn new_state() -> SignIn {
        let address = PublicAddress::parse("http://localhost").unwrap();
        RelyingParty::for_address(&address).unwrap().start_sign_in().unwrap().1
    }

    #[test]
    fn a_sealed_state_opens_with_its_challenge_and_its_end_and_only_for_the_server_that_signed_it() {
        is_wiped_on_drop::<super::Signing>();
        let sealer = Sealer::new();
        // Before this server sealed anything it has no secret, and takes no value.
        assert!(sealer.open("e30.AAAA").is_none());
        let state = new_state();
        let before = Instant::now();
        let value = sealer.seal(&state, passkey::LIFETIME).unwrap();
        assert!(value.len().saturating_mul(2) < LONGEST_SEALED, "{}", value.len());
        assert!(value.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.')));
        let opened = sealer.open(&value).expect("this sealer signed it");
        assert_eq!(opened.state.challenge_digest(), state.challenge_digest());
        let life = opened.until.duration_since(before);
        assert!(
            life.saturating_add(Duration::from_secs(1)) > passkey::LIFETIME && life <= passkey::LIFETIME,
            "{life:?}"
        );
        // A clone shares the secret; another server, as after a restart, has another.
        let (twin, sent) = (sealer.clone(), value.clone());
        let opened_elsewhere = std::thread::spawn(move || twin.open(&sent).is_some()).join().unwrap();
        assert!(opened_elsewhere);
        let other = Sealer::new();
        drop(other.seal(&new_state(), passkey::LIFETIME).unwrap());
        assert!(other.open(&value).is_none());
        assert_eq!(format!("{sealer:?}"), "Sealer { room: 65536, .. }");
    }

    #[test]
    fn a_value_that_was_changed_cut_made_up_or_is_too_long_does_not_open() {
        let sealer = Sealer::new();
        let value = sealer.seal(&new_state(), passkey::LIFETIME).unwrap();
        let (message, tag) = value.split_once('.').unwrap();
        // Every character of the state and of the signature counts.
        let places =
            [0, 20, message.len().saturating_sub(1), message.len().saturating_add(1), value.len().saturating_sub(2)];
        for at in places {
            assert!(sealer.open(&changed_at(&value, at)).is_none(), "{at}");
        }
        // A state with a later end under the old signature.
        let json: serde_json::Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(message).unwrap()).unwrap();
        let mut later = json;
        later.as_object_mut().unwrap().insert("until".to_owned(), serde_json::json!(u64::MAX));
        let forged = format!("{}.{tag}", URL_SAFE_NO_PAD.encode(later.to_string()));
        assert!(sealer.open(&forged).is_none());
        // The parts alone, swapped, empty, or signed by a server of the caller's own.
        let own = Sealer::new().seal(&new_state(), passkey::LIFETIME).unwrap();
        let own_tag = own.split_once('.').unwrap().1;
        let cases = [
            String::new(),
            ".".to_owned(),
            message.to_owned(),
            format!("{message}."),
            format!(".{tag}"),
            format!("{tag}.{message}"),
            format!("{message}.{own_tag}"),
            format!("{message}.{}", tag.get(1..).unwrap()),
            format!("{value}{}", "A".repeat(LONGEST_SEALED)),
        ];
        for case in cases {
            assert!(sealer.open(&case).is_none(), "{case}");
        }
        assert!(sealer.open(&value).is_some());
    }

    #[test]
    fn options_that_ran_out_do_not_open() {
        let sealer = Sealer::new();
        let value = sealer.seal(&new_state(), Duration::ZERO).unwrap();
        assert!(sealer.open(&value).is_none());
        let short = sealer.seal(&new_state(), Duration::from_millis(30)).unwrap();
        assert!(sealer.open(&short).is_some());
        std::thread::sleep(Duration::from_millis(40));
        assert!(sealer.open(&short).is_none());
    }

    #[test]
    fn options_whose_answer_passed_work_no_more_and_the_memory_has_a_bound_that_empties_itself() {
        let sealer = Sealer::with_room(2);
        let state = new_state();
        let value = sealer.seal(&state, passkey::LIFETIME).unwrap();
        let opened = sealer.open(&value).unwrap();
        let challenge = state.challenge_digest();
        assert!(!sealer.is_used(&challenge));
        assert_eq!(sealer.use_once(challenge, opened.until), Ok(()));
        assert!(sealer.is_used(&challenge));
        assert_eq!(sealer.use_once(challenge, opened.until), Err(NotUsed::Already));
        assert!(sealer.open(&value).is_none());
        // Other options are not touched by it.
        let other = sealer.seal(&new_state(), passkey::LIFETIME).unwrap();
        assert!(sealer.open(&other).is_some());
        // The memory is full at its bound, and takes more once the options it holds have ended.
        let now = Instant::now();
        assert_eq!(sealer.use_once([1; 32], now + Duration::from_millis(30)), Ok(()));
        assert_eq!(sealer.use_once([2; 32], now + passkey::LIFETIME), Err(NotUsed::Full));
        assert!(!sealer.is_used(&[2; 32]));
        std::thread::sleep(Duration::from_millis(40));
        assert!(!sealer.is_used(&[1; 32]));
        assert_eq!(sealer.use_once([2; 32], now + passkey::LIFETIME), Ok(()));
        // Options that ended while their answer waited, as for a lock, work no more: the memory of
        // their use ended with them, so a second answer could else pass after the first.
        let ended = Instant::now();
        assert!(sealer.is_spent(&[1; 32], ended));
        assert!(sealer.is_spent(&[3; 32], ended));
        assert_eq!(sealer.use_once([1; 32], ended), Err(NotUsed::Ended));
        assert_eq!(sealer.use_once([3; 32], ended), Err(NotUsed::Ended));
        assert!(!sealer.is_spent(&[3; 32], ended + passkey::LIFETIME));
        assert!(sealer.is_spent(&[2; 32], ended + passkey::LIFETIME));
    }

    #[test]
    fn every_refusal_s_word_is_a_name_of_the_audit_log() {
        let names: HashSet<String> =
            SignInRefused::ALL.iter().map(|refused| reason(*refused).as_str().to_owned()).collect();
        assert_eq!(names.len(), SignInRefused::ALL.len());
    }

    #[test]
    fn another_challenge_is_expired_and_every_other_failure_of_the_passkey_is_one_code() {
        assert_eq!(Refusal::Expired.api_error(), ApiError::SignInExpired);
        for refused in SignInRefused::ALL {
            for recorded in [false, true] {
                let expected =
                    if refused == SignInRefused::Challenge { ApiError::SignInExpired } else { ApiError::SignInRefused };
                assert_eq!(Refusal::Passkey { refused, recorded }.api_error(), expected, "{refused:?}");
            }
        }
        assert_eq!(Refusal::RecoveryCodeNeeded { recorded: true }.api_error(), ApiError::RecoveryCodeRequired);
        // Every recovery code that does not pass is one code, whatever was wrong with it.
        assert_eq!(Refusal::RecoveryCodeWrong { recorded: false }.api_error(), ApiError::RecoveryCodeWrong);
        assert_eq!(Refusal::Busy.api_error(), ApiError::SignInBusy);
    }

    #[test]
    fn the_cookie_of_the_options_has_its_attributes_and_takes_a_sealed_value_alone() {
        let value = Sealer::new().seal(&new_state(), passkey::LIFETIME).unwrap();
        assert_eq!(
            SignInCookie::new(true).set(&value, 600).to_str().unwrap(),
            format!("__Host-observatory-sign-in={value}; Max-Age=600; Path=/; HttpOnly; SameSite=Strict; Secure")
        );
        assert_eq!(
            SignInCookie::new(false).clear().to_str().unwrap(),
            "observatory-sign-in=; Max-Age=0; Path=/; HttpOnly; SameSite=Strict"
        );
        // A value that could end the cookie early, or add an attribute, is never written.
        assert_eq!(SignInCookie::new(false).set("a; Max-Age=9", 600).to_str().unwrap(), "");
        // The cookie is read whole from a request, among others, unless it is too long.
        let mut headers = axum::http::HeaderMap::new();
        let all = format!("other=1; observatory-sign-in={value}; observatory-session=x");
        headers.insert(axum::http::header::COOKIE, all.parse().unwrap());
        assert_eq!(SignInCookie::new(false).value_in(&headers), Some(value));
        assert_eq!(SignInCookie::new(true).value_in(&headers), None);
        let long = format!("observatory-sign-in={}", "A".repeat(LONGEST_SEALED + 1));
        headers.insert(axum::http::header::COOKIE, long.parse().unwrap());
        assert_eq!(SignInCookie::new(false).value_in(&headers), None);
    }

    /// No answer of a sign-in. A test's task panics on it, as a fault in a sign-in's task would.
    const fn no_answer() -> Option<Result<SignedIn, SignInError>> {
        None
    }

    /// The passkey of an emergency account, as a sign-in writes it once the passkey passed.
    fn a_passed_passkey() -> PassedPasskey {
        PassedPasskey { account: Uuid::from_u128(1), passkey: Uuid::from_u128(2), request_id: Uuid::from_u128(3) }
    }

    /// Runs `work` through `in_a_task`, and gives how it ended and what was handed over to be
    /// recorded. The recording gives back `sign_in_busy`, so that a test tells its error apart.
    async fn ended_and_recorded<W>(
        work: W,
        passed: &OnceLock<PassedPasskey>,
    ) -> (Result<SignedIn, SignInError>, Vec<(PassedPasskey, String)>)
    where
        W: Future<Output = Result<SignedIn, SignInError>> + Send + 'static,
    {
        let recorded = Mutex::new(Vec::new());
        let record = |passed: PassedPasskey, error: SignInError| {
            recorded.lock().unwrap().push((passed, error.to_string()));
            async { SignInError::Refused(Refusal::Busy) }
        };
        let ended = in_a_task(work, passed, record).await;
        (ended, recorded.into_inner().unwrap())
    }

    #[tokio::test]
    async fn a_sign_in_task_that_panics_after_the_emergency_passkey_passed_has_its_attempt_recorded() {
        let passed = Arc::new(OnceLock::new());
        let in_the_task = Arc::clone(&passed);
        let work = async move {
            in_the_task.get_or_init(a_passed_passkey);
            no_answer().expect("the task of this test ends here, as a fault in a sign-in would end it")
        };
        let (ended, recorded) = ended_and_recorded(work, &passed).await;
        // What the recording gives is what the request ends with.
        assert!(matches!(ended, Err(SignInError::Refused(Refusal::Busy))), "{ended:?}");
        let [(named, error)] = recorded.as_slice() else { unreachable!("one attempt is recorded: {recorded:?}") };
        assert_eq!(
            (named.account, named.passkey, named.request_id),
            (Uuid::from_u128(1), Uuid::from_u128(2), Uuid::from_u128(3))
        );
        assert_eq!(error, &Fault::Task.to_string());
    }

    #[tokio::test]
    async fn a_sign_in_task_that_panics_before_a_passkey_passed_is_a_fault_and_records_nothing() {
        let passed = Arc::new(OnceLock::new());
        let work = async { no_answer().expect("the task of this test ends here, before any passkey passed") };
        let (ended, recorded) = ended_and_recorded(work, &passed).await;
        assert!(matches!(ended, Err(SignInError::Fault(Fault::Task))), "{ended:?}");
        assert!(recorded.is_empty(), "{recorded:?}");
    }

    #[tokio::test]
    async fn a_sign_in_task_that_ends_with_an_answer_gives_it_and_the_task_records_nothing_more() {
        // The task itself records an attempt that did not finish; `in_a_task` adds nothing to it.
        let passed = Arc::new(OnceLock::new());
        let in_the_task = Arc::clone(&passed);
        let work = async move {
            in_the_task.get_or_init(a_passed_passkey);
            Err(SignInError::Refused(Refusal::Expired))
        };
        let (ended, recorded) = ended_and_recorded(work, &passed).await;
        assert!(matches!(ended, Err(SignInError::Refused(Refusal::Expired))), "{ended:?}");
        assert!(recorded.is_empty(), "{recorded:?}");
    }
}
