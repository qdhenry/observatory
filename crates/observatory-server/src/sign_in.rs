//! Signing in with a passkey and out again, and who is signed in (step D2).
//!
//! A sign-in has no typed name, and takes two requests:
//!
//! 1. `POST /api/v1/sign-in/options` with the body `{}`. [`options`] makes the options for
//!    `navigator.credentials.get` ([`crate::passkey`], "Signing in"), keeps their state in the
//!    server's memory ([`Ceremonies`]) under a new token, and the answer gives the browser that
//!    token in a cookie of its own ([`SignInCookie`]). It reads nothing from the database.
//! 2. `POST /api/v1/sign-in` with the browser's answer. [`finish`] takes the state of the cookie's
//!    token out, checks the answer, and signs the person in, in one transaction.
//!
//! `POST /api/v1/sign-out` ends the browser's session ([`sign_out`]), and `GET /api/v1/me` says who
//! is signed in ([`who_is_signed_in`]), which is a use of the session.
//!
//! # The state between the two requests
//!
//! - **Where.** In the server's memory, in [`passkey::Ceremonies`], as step D1's options are. A
//!   restart loses every state, and a second server process would not see them
//!   (`wiki/questions/where-the-passkey-ceremony-state-lives.md`). The browser then gets
//!   `sign_in_expired`, asks for new options, and the person presses again.
//! - **The key.** The SHA-256 digest of a token of 32 random bytes, made new for each set of
//!   options and sent in the cookie `__Host-observatory-sign-in` (`observatory-sign-in` on http),
//!   `HttpOnly`, `SameSite=Strict`, with the attributes of the session's cookie (`crate::cookie`)
//!   and `Max-Age` the state's life. A sign-in has no claim ticket, and no other secret that the
//!   browser holds before it is signed in. So the options belong to the browser that asked for
//!   them: another browser, without that cookie, reaches only its own options, and an answer that
//!   leaks without the cookie signs nobody in. A new token for each set, and not one cookie for
//!   good, so that a token that leaks names nothing for long.
//! - **One a browser.** New options of the same browser drop the state that its cookie named, so a
//!   browser holds at most one, and an answer made for its older options is refused (`challenge`).
//! - **How long.** [`passkey::LIFETIME`], 600 seconds: the browser's 300 for the person and as long
//!   again, as for step D1. The page holds the options from the moment the sign-in screen shows,
//!   because the press must call the browser at once, and asks for new ones when fewer than
//!   [`passkey::TIMEOUT`] are left. The cookie's `Max-Age` is the same.
//! - **Used once.** [`finish`] takes the state out before it checks anything, so a second answer to
//!   the same options finds none, also when the first failed.
//! - **How many.** At most [`ROOM`], about a few hundred bytes each: a megabyte or two at most.
//!   When the room is full, new options drop the oldest state, never refuse:
//!   [`passkey::Ceremonies::keep_dropping_the_oldest`] says why. A refusal would let one caller who
//!   asks [`ROOM`] times in ten minutes keep everybody out.
//!
//! # A sign-in, in order
//!
//! | # | When | The answer | Recorded |
//! |---|---|---|---|
//! | 1 | `Host` or `Origin` is not the public address | `wrong_host` or `wrong_origin` | — |
//! | 2 | The body is not `{"credential":{…}}` of an assertion, or is over [`crate::http::SIGN_IN_BODY`] | `bad_request`; the state is not used | — |
//! | 3 | The server has no database | `not_ready` | — |
//! | 4 | No cookie of a sign-in's options, or no state for it: none made, used, run out, dropped for newer, or lost at a restart | `sign_in_expired` | — |
//! | 5 | The client data cannot be read, is no sign-in's, is for another challenge, names a frame, or the answer names no account ([`passkey::RelyingParty::identify`]) | `sign_in_expired` for another challenge, `sign_in_refused` for the rest | A log line |
//! | 6 | No passkey has the credential id under the account of the user handle: an unknown credential, a deleted passkey, or a user handle that is not its account's | `sign_in_refused` | A log line |
//! | 7 | The passkey fails a check of section 7.2 | `sign_in_refused` | A log line, and the flagged event `account.sign_in_refused`, at most [`RECORDED_REFUSALS`] for one account in [`RECORDED_REFUSALS_WITHIN`] |
//! | 8 | The proofs are not all given ([`every_proof`]) | `recovery_code_required` | The flagged event `account.emergency_sign_in` |
//! | 9 | The transaction waited [`LOCK_WAIT`] for a lock | `sign_in_busy`; nothing is written | — |
//! | 10 | Otherwise | 200 `{"session_expires_in_seconds":604800}`, the session's cookie set and the options' cleared | The event `account.signed_in` |
//!
//! Steps 6 to 10 run in one transaction at READ COMMITTED that waits at most [`LOCK_WAIT`] for a
//! lock: find the passkey by its credential id and its account, and lock its row (`FOR UPDATE`);
//! check the answer against it; then, for a refusal, count and record its event; for a sign-in,
//! write the passkey's new counter and flag BS, end the browser's earlier session, start the new
//! one ([`session::start`]), and record `account.signed_in`; commit. The lock of the passkey's row
//! orders every sign-in with one passkey: the second reads the counter that the first wrote, so the
//! stored counter never goes back, and no two refusals take the same place in the count. Once the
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
//! [`every_proof`] is the one place that decides whether every proof of a sign-in has passed, once
//! the passkey has. Today the passkey is every proof, but for the account with the emergency mark
//! while the setting `single_sign_on_works` is on: the plan's emergency rule asks a recovery code
//! of it too, and a flagged event for every attempt. Step D3 builds the recovery code. Until then
//! such a sign-in is refused with `recovery_code_required`, after the passkey passed, and records
//! the flagged event `account.emergency_sign_in` in its own transaction: the passkey alone never
//! signs the emergency account in while single sign-on works. Phase 2 has no way to turn the
//! setting on but the tests. The counter is not written then, as section 7.2 defers its updates
//! until every check of the relying party has passed.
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
//! - **Starts** ([`options`]): no statement; a challenge and a token from the random source; one
//!   state for 600 seconds; at most [`ROOM`] states in all, the oldest giving way.
//! - **Answers** ([`finish`]): each needs a state, and uses it up, so each costs at most one check
//!   of a signature and one transaction of a few statements. An answer without a state is refused
//!   before anything is read but its body.
//! - **The audit log**, which no role may ever shorten. A refused passkey of an account that the
//!   server knows (row 7) is a flagged event, for a person must see that someone holds the account's
//!   credential id and presents a proof that fails; but at most [`RECORDED_REFUSALS`] of one account
//!   in any [`RECORDED_REFUSALS_WITHIN`], counted from the audit log with
//!   [`audit::count_on_within`] under the lock of the passkey's row. Beyond that a refusal is a log
//!   line only (`recorded` false). A refusal that names no account the server knows (rows 5 and 6)
//!   is never an event: anyone could write as many as they liked.
//!
//! # The events
//!
//! | Event | From | To | Facts | Flagged |
//! |---|---|---|---|---|
//! | `account.signed_in` | The person, through the API, in no role | The account | The ids `passkey`, `session`, and `ended_session` when one was ended; the flag `backed_up` | No |
//! | `account.sign_in_refused` | A visitor: nobody was signed in | The account | The id `passkey`; the word `reason` ([`SignInRefused::word`]) | Yes |
//! | `account.emergency_sign_in` | A visitor | The account | The id `passkey`; the word `reason`, `recovery_code_needed` | Always |
//! | `account.signed_out` | The person, in no role | The account | The id `session` | No |
//!
//! No event holds a challenge, a credential, a signature, a token or a typed value. A refusal is
//! one log line at the level `WARN`, `a sign-in was refused`, with the field `reason` (the word)
//! and `recorded` (whether an event was written), and nothing that the browser sent.
//!
//! # Signing out
//!
//! [`sign_out`] removes the session of the browser's cookie with [`session::end`], whether or not it
//! had ended, and records `account.signed_out` when it removed one, in one transaction. The answer
//! is 204 with the session's cookie cleared, also when the browser had no session, or one that was
//! gone already. A page of another site cannot make the browser sign out: the route takes `POST`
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

use std::fmt;
use std::time::{Duration, Instant};

use axum::http::{HeaderMap, HeaderValue};
use sqlx::postgres::PgPool;
use sqlx::types::{Json, JsonValue, Uuid};
use sqlx::{Connection, PgConnection, Postgres, Transaction};
use zeroize::ZeroizeOnDrop;

use crate::api::Me;
use crate::audit::{self, Action, Caller, Details, Event, Name, Origin, Target, TargetKind, Value};
use crate::cookie::{self, Secret};
use crate::db::{self, DbError};
use crate::error::ApiError;
use crate::passkey::{
    self, Assertion, NoOptions, Proven, RelyingParty, RequestOptions, SignIn, SignInRefused, StoredPasskey, UnknownForm,
};
use crate::session;
use crate::setup::{LOCK_WAIT, failed, wait_for_locks_at_most};

/// The most states of sign-in options that wait at once, for all browsers together. A person needs
/// one; each takes a few hundred bytes.
pub const ROOM: usize = 4096;

/// How many refused sign-ins of one account the audit log records in any
/// [`RECORDED_REFUSALS_WITHIN`]. The module documentation says why there is a bound.
pub const RECORDED_REFUSALS: i64 = 10;

/// The period of [`RECORDED_REFUSALS`]: 24 hours.
pub const RECORDED_REFUSALS_WITHIN: Duration = Duration::from_hours(24);

/// The facts of the sign-in's events.
const PASSKEY: Name = Name::new("passkey");
const SESSION: Name = Name::new("session");
const ENDED_SESSION: Name = Name::new("ended_session");
const BACKED_UP: Name = Name::new("backed_up");
const REASON: Name = Name::new("reason");
/// The reason of an emergency sign-in that the passkey alone cannot make.
const RECOVERY_CODE_NEEDED: Name = Name::new("recovery_code_needed");

/// The secret that ties a sign-in's options to the browser that asked for them.
///
/// Its `Debug` form hides it, and its 32 bytes are wiped from memory when it is dropped;
/// `crate::cookie` says what that does not cover. It has no `==`: compare two tokens by their
/// digests.
#[derive(Clone)]
pub struct Token(Secret);

impl Token {
    /// A new token from the operating system's random source.
    ///
    /// # Errors
    ///
    /// Fails when the system gives no random bytes.
    pub fn make() -> Result<Self, getrandom::Error> {
        Secret::make().map(Self)
    }

    /// The token as the cookie holds it: base64 for URLs, without padding.
    #[must_use]
    pub fn cookie_value(&self) -> String {
        self.0.cookie_value()
    }

    /// The token of a cookie's value, when the value has the form that [`Token::cookie_value`]
    /// writes.
    #[must_use]
    pub fn from_cookie_value(value: &str) -> Option<Self> {
        Secret::from_cookie_value(value).map(Self)
    }

    /// The SHA-256 digest of the token's bytes: the key of its state in [`Ceremonies`].
    #[must_use]
    pub fn digest(&self) -> [u8; 32] {
        self.0.digest()
    }
}

/// The bytes are wiped by the secret of `crate::cookie` that holds them, when it is dropped.
impl ZeroizeOnDrop for Token {}

impl fmt::Debug for Token {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Token(hidden)")
    }
}

/// The cookie that carries the token of a sign-in's options. The module documentation gives its
/// attributes.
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

    /// The value of the `set-cookie` header that gives the browser `token` for `seconds`.
    #[must_use]
    pub fn set(self, token: &Token, seconds: u32) -> HeaderValue {
        cookie::set(self.name(), &token.0, seconds, self.secure)
    }

    /// The value of the `set-cookie` header that makes the browser drop the cookie.
    #[must_use]
    pub fn clear(self) -> HeaderValue {
        cookie::clear(self.name(), self.secure)
    }

    /// The token of the first cookie of this name in the `cookie` headers of a request that has
    /// the form of a token, read as [`session::SessionCookie::token_in`] reads its own.
    #[must_use]
    pub fn token_in(self, headers: &HeaderMap) -> Option<Token> {
        cookie::find(headers, self.name()).map(Token)
    }
}

/// The states of the sign-ins' options, under the digests of their tokens. A clone shares them.
pub type Ceremonies = passkey::Ceremonies<SignIn>;

/// An empty store of states for the sign-in, with room for [`ROOM`]. The server makes one, when it
/// starts.
#[must_use]
pub fn ceremonies() -> Ceremonies {
    passkey::Ceremonies::new(ROOM)
}

/// Why a sign-in was refused. The module documentation says when each comes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
#[non_exhaustive]
pub enum Refusal {
    /// No options wait for the browser: no cookie, or no state for its token.
    #[error("no sign-in options wait for this browser")]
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
    /// The passkey passed, and the account needs a proof beside it that cannot be given:
    /// [`every_proof`].
    #[error("the account needs a recovery code beside its passkey")]
    RecoveryCodeNeeded,
    /// The sign-in waited [`LOCK_WAIT`] for a lock.
    #[error("the sign-in waited too long for a lock")]
    Busy,
}

impl Refusal {
    /// The error that the API answers with.
    #[must_use]
    pub const fn api_error(self) -> ApiError {
        match self {
            Self::Expired | Self::Passkey { refused: SignInRefused::Challenge, .. } => ApiError::SignInExpired,
            Self::Passkey { .. } => ApiError::SignInRefused,
            Self::RecoveryCodeNeeded => ApiError::RecoveryCodeRequired,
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
    /// The system gave no random bytes for the token.
    #[error("the system gave no random bytes: {0}")]
    Random(getrandom::Error),
    /// The stored passkey is of a form that this program does not write.
    #[error(transparent)]
    StoredForm(#[from] UnknownForm),
    /// The task of a sign-in ended without an answer, as when it panicked.
    #[error("the task of a sign-in ended without an answer")]
    Task,
}

impl Fault {
    /// The error that the API answers with: `not_ready` when the database cannot be reached, and
    /// `internal` for every other fault.
    #[must_use]
    pub fn api_error(&self) -> ApiError {
        match self {
            Self::Database(error) => ApiError::for_database(error),
            Self::Options(_) | Self::Random(_) | Self::StoredForm(_) | Self::Task => ApiError::Internal,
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

/// The options of a sign-in that [`options`] offers, for `POST /api/v1/sign-in/options`.
#[non_exhaustive]
pub struct Offered {
    /// The options for `navigator.credentials.get`.
    pub options: Box<RequestOptions>,
    /// How many seconds they work: [`passkey::LIFETIME`].
    pub seconds: u32,
    /// The token of their state, for the cookie.
    pub token: Token,
}

impl fmt::Debug for Offered {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Offered").field("seconds", &self.seconds).finish_non_exhaustive()
    }
}

/// Makes the options of a sign-in, and keeps their state in `ceremonies` under a new token, in
/// place of the state of the browser's `earlier` token. It sends no statement.
///
/// # Errors
///
/// [`Fault::Options`] when the library fails, and [`Fault::Random`] when the system gives no random
/// bytes.
pub fn options(party: &RelyingParty, ceremonies: &Ceremonies, earlier: Option<&Token>) -> Result<Offered, Fault> {
    let (options, state) = party.start_sign_in()?;
    let token = Token::make().map_err(Fault::Random)?;
    if let Some(earlier) = earlier {
        drop(ceremonies.take(&earlier.digest()));
    }
    let now = Instant::now();
    let until = now.checked_add(passkey::LIFETIME).unwrap_or(now);
    ceremonies.keep_dropping_the_oldest(token.digest(), state, until);
    let seconds = u32::try_from(passkey::LIFETIME.as_secs()).unwrap_or(u32::MAX);
    Ok(Offered { options, seconds, token })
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

/// What the browser sends with its answer, in its cookies: the token of its sign-in's options, and
/// the token of its earlier session, when it has one.
#[derive(Debug)]
#[non_exhaustive]
pub struct Cookies {
    /// The token of the options ([`SignInCookie`]).
    pub options: Token,
    /// The token of the browser's session ([`session::SessionCookie`]), which a sign-in ends.
    pub session: Option<session::Token>,
}

impl Cookies {
    /// The cookies with the options' token `options` and the session's token `session`.
    #[must_use]
    pub const fn new(options: Token, session: Option<session::Token>) -> Self {
        Self { options, session }
    }
}

/// What a sign-in needs in its task: the answer and its state, the account and the credential id
/// that the answer names, the browser's earlier session, and the request's id.
struct Attempt {
    answer: Box<Assertion>,
    state: SignIn,
    account: Uuid,
    credential_id: Vec<u8>,
    earlier_session: Option<session::Token>,
    request_id: Uuid,
}

/// Checks the browser's answer `answer` against the options of its cookies' token, and signs the
/// person in, in the request `request_id`. The session of the cookies, if any, is ended.
///
/// The module documentation gives the order, and what each refusal leaves behind.
///
/// # Errors
///
/// [`SignInError::Refused`] for each refusal of the module documentation, and
/// [`SignInError::Fault`] when the database or the server fails. Nothing of the sign-in is written
/// then, but for the event of a refusal.
pub async fn finish(
    pool: &PgPool,
    party: &RelyingParty,
    ceremonies: &Ceremonies,
    cookies: Cookies,
    answer: Box<Assertion>,
    request_id: Uuid,
) -> Result<SignedIn, SignInError> {
    let Cookies { options, session: earlier_session } = cookies;
    let Some(state) = ceremonies.take(&options.digest()) else {
        return Err(Refusal::Expired.into());
    };
    let (account, credential_id) = match party.identify(&answer, &state) {
        Ok((account, credential_id)) => (account, credential_id.to_vec()),
        Err(refused) => return Err(Refusal::Passkey { refused, recorded: false }.into()),
    };
    let attempt = Attempt { answer, state, account, credential_id, earlier_session, request_id };
    let (pool, party) = (pool.clone(), party.clone());
    // From here on the sign-in is the task's. Dropping its handle, as a request that goes away or
    // runs out of time does, leaves the task running to its end.
    let task = tokio::spawn(async move { sign_in_to_the_end(&pool, &party, attempt).await });
    task.await.map_err(|_| Fault::Task)?
}

/// The work of [`finish`] in its task: a connection of the pool, and the transaction on it.
async fn sign_in_to_the_end(pool: &PgPool, party: &RelyingParty, attempt: Attempt) -> Result<SignedIn, SignInError> {
    let mut connection = db::connection(pool).await?;
    let mut transaction = connection.begin().await.map_err(failed("begin a sign-in's transaction"))?;
    let ended = Box::pin(sign_in_in(&mut transaction, party, attempt)).await;
    end_the_sign_in(transaction, ended).await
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
async fn sign_in_in(
    transaction: &mut PgConnection,
    party: &RelyingParty,
    attempt: Attempt,
) -> Result<Result<SignedIn, Refusal>, SignInError> {
    let Attempt { answer, state, account, credential_id, earlier_session, request_id } = attempt;
    wait_for_locks_at_most(transaction, LOCK_WAIT).await?;
    let Some(found) = find_and_lock(transaction, account, &credential_id).await? else {
        return Ok(Err(Refusal::Passkey { refused: SignInRefused::Unknown, recorded: false }));
    };
    let checked = Box::pin(check_every_proof(transaction, party, &found, &answer, state, request_id)).await?;
    let (stored, proven) = match checked {
        Ok(checked) => checked,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let signing_in = sign_the_person_in(transaction, &found, stored, &proven, earlier_session.as_ref(), request_id);
    Box::pin(signing_in).await.map(Ok)
}

/// Checks the answer `answer` against the passkey `found` and the state `state`, and then every
/// other proof ([`every_proof`]). A refusal records its event, and gives the refusal; once every
/// proof has passed, it gives the stored passkey and what the answer proved.
async fn check_every_proof(
    transaction: &mut PgConnection,
    party: &RelyingParty,
    found: &Found,
    answer: &Assertion,
    state: SignIn,
    request_id: Uuid,
) -> Result<Result<(StoredPasskey, Proven), Refusal>, SignInError> {
    let stored = StoredPasskey::read(&found.credential).map_err(Fault::from)?;
    let proven = match party.finish_sign_in(answer, state, &stored) {
        Ok(proven) => proven,
        Err(refused) => {
            let recorded = record_a_refusal(transaction, found, refused, request_id).await?;
            return Ok(Err(Refusal::Passkey { refused, recorded }));
        }
    };
    if every_proof(found) == Proofs::RecoveryCodeNeeded {
        record_an_emergency_sign_in(transaction, found, request_id).await?;
        return Ok(Err(Refusal::RecoveryCodeNeeded));
    }
    Ok(Ok((stored, proven)))
}

/// Signs the person of `found` in, once every proof has passed: writes the passkey's new counter
/// and flag BS, ends the browser's `earlier_session`, starts the new session, and records
/// `account.signed_in`.
async fn sign_the_person_in(
    transaction: &mut PgConnection,
    found: &Found,
    mut stored: StoredPasskey,
    proven: &Proven,
    earlier_session: Option<&session::Token>,
    request_id: Uuid,
) -> Result<SignedIn, SignInError> {
    if let Some(updated) = stored.after(proven) {
        update_the_passkey(transaction, found.passkey, updated).await?;
    }
    let ended = match earlier_session {
        Some(token) => session::end(&mut *transaction, token).await?,
        None => None,
    };
    let started = session::start(&mut *transaction, found.account).await?;
    record_the_sign_in(transaction, found, &started, ended, proven, request_id).await?;
    Ok(SignedIn { session: started, person: found.person })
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
    /// Every proof has passed: the person may be signed in.
    All,
    /// The account needs a recovery code beside the passkey, which cannot be given until step D3.
    RecoveryCodeNeeded,
}

/// Whether every proof of a sign-in has passed, now that the passkey of `found` has: the one place
/// that decides it.
///
/// The passkey is every proof, but for the account with the emergency mark while the setting
/// `single_sign_on_works` is on, which needs a recovery code too (the plan's emergency rule). Step
/// D3 extends this function: it takes the recovery code that the request may then carry, checks
/// it, uses it up in the sign-in's transaction, and gives [`Proofs::All`] when it passes. Until
/// then the passkey alone never signs that account in while single sign-on works.
const fn every_proof(found: &Found) -> Proofs {
    if found.emergency && found.single_sign_on_works { Proofs::RecoveryCodeNeeded } else { Proofs::All }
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
/// account whose passkey passed and which needs a recovery code beside it.
async fn record_an_emergency_sign_in(
    transaction: &mut PgConnection,
    found: &Found,
    request_id: Uuid,
) -> Result<(), DbError> {
    let details =
        Details::new().fact(PASSKEY, Value::Id(found.passkey)).fact(REASON, Value::Word(RECOVERY_CODE_NEEDED));
    let visitor = Origin::Api { request_id, caller: Caller::Visitor };
    let event = Event::new(Action::EmergencySignIn, visitor)
        .on(Target::new(TargetKind::Account, found.account))
        .with_details(details);
    audit::record(transaction, &event).await.map(drop)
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

/// Records the event `account.signed_in` of the sign-in of `found`, which started the session
/// `started` and ended the browser's earlier session `ended`, if any.
async fn record_the_sign_in(
    transaction: &mut PgConnection,
    found: &Found,
    started: &session::Started,
    ended: Option<session::Session>,
    proven: &Proven,
    request_id: Uuid,
) -> Result<(), DbError> {
    let mut details = Details::new()
        .fact(PASSKEY, Value::Id(found.passkey))
        .fact(SESSION, Value::Id(started.session.id))
        .fact(BACKED_UP, Value::Flag(proven.backed_up()));
    if let Some(ended) = ended {
        details = details.fact(ENDED_SESSION, Value::Id(ended.id));
    }
    let person = Caller::Person { id: found.person, acting_as: None };
    let event = Event::new(Action::SignedIn, Origin::Api { request_id, caller: person })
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

    use super::{Refusal, SignInCookie, Token, reason};
    use crate::error::ApiError;
    use crate::passkey::SignInRefused;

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
        assert_eq!(Refusal::RecoveryCodeNeeded.api_error(), ApiError::RecoveryCodeRequired);
        assert_eq!(Refusal::Busy.api_error(), ApiError::SignInBusy);
    }

    #[test]
    fn the_cookie_of_the_options_has_its_attributes_and_hides_its_token() {
        let token = Token::make().unwrap();
        let value = token.cookie_value();
        assert_eq!(value.len(), 43);
        assert_eq!(Token::from_cookie_value(&value).map(|read| read.digest()), Some(token.digest()));
        assert_eq!(format!("{token:?}"), "Token(hidden)");
        assert_eq!(
            SignInCookie::new(true).set(&token, 600).to_str().unwrap(),
            format!("__Host-observatory-sign-in={value}; Max-Age=600; Path=/; HttpOnly; SameSite=Strict; Secure")
        );
        assert_eq!(
            SignInCookie::new(false).clear().to_str().unwrap(),
            "observatory-sign-in=; Max-Age=0; Path=/; HttpOnly; SameSite=Strict"
        );
    }
}
