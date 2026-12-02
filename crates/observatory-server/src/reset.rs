//! The reset of the first org admin (step D4): a one-time code, made on the server, with which
//! that admin registers a new passkey in place of the ones they had.
//!
//! Someone on the server runs `observatory-server admin reset-admin`, which calls [`make_code`]
//! and prints the code once. The person types the code in the browser and makes a new passkey, in
//! two requests, as step 2 of setup does:
//!
//! 1. `POST /api/v1/reset/options` with the code. [`options`] checks the code, makes the options
//!    of a new passkey for the account that the code names, and keeps their state ([`Resets`]).
//! 2. `POST /api/v1/reset` with the same code and the browser's new passkey. [`finish`] checks the
//!    code again, takes the state out, checks the passkey against it ([`crate::passkey`]), and
//!    resets the account in one transaction.
//!
//! A reset starts no session and sets no cookie. The person then signs in with the new passkey
//! through the ordinary sign-in ([`crate::sign_in`]), so every rule of the sign-in holds after a
//! reset too: while single sign-on works, the emergency account still needs its recovery code.
//!
//! # The code
//!
//! A reset code has the form of a setup code, and is made, read, hashed and checked by the same
//! type, [`SetupCode`]: 8 symbols without look-alikes, shown as `XXXX-XXXX`, 40 random bits, read
//! from what a person typed by the rules of `app/api/setup-code-reading.json`. The database holds
//! only its Argon2id hash (`reset_code.code_hash`), gives it its time and its 24 hours, and keeps
//! at most one code open (migration 6). It names the account that it resets: the first org admin's,
//! which is the account with the emergency mark.
//!
//! # A request, in order
//!
//! Both requests check the code first, in the same way. Each refusal is a [`Refusal`], and the API
//! turns each into an error code.
//!
//! | # | When | The answer | A wrong try? |
//! |---|---|---|---|
//! | 1 | What was typed has not the form of a code | `reset_code_malformed` | No: no code was looked at |
//! | 2 | The request waited [`QUEUE_WAIT`] for its turn | `passkey_busy` | No: the code is not checked |
//! | 3 | The install is not claimed | `not_found` | No: there is no account to reset |
//! | 4 | No code is open, or the open code has expired. A code is closed once it is used, replaced or cancelled after [`TRIES_PER_CODE`] wrong tries | `reset_code_expired` | No: there is no code to guess |
//! | 5 | The code is wrong | `reset_code_wrong` | Yes: the event `reset_code.wrong_try`, and the code's `wrong_tries` rises. The 30th cancels the code |
//! | 6 | The code is right | The request goes on | No |
//!
//! `POST /api/v1/reset/options` goes on, still in its turn:
//!
//! | # | When | The answer |
//! |---|---|---|
//! | 7 | A reset is under way | `passkey_busy` |
//! | 8 | The code is no longer open: a reset used it, or it was replaced, since row 6 read it | `reset_code_expired` |
//! | 9 | Otherwise | 200 with the options |
//!
//! `POST /api/v1/reset` goes on:
//!
//! | # | When | The answer |
//! |---|---|---|
//! | 10 | No options wait for the code: they were used, they ran out, or the server restarted | `passkey_expired`, or `passkey_busy` while a reset is under way |
//! | 11 | The new passkey fails a check of [`crate::passkey`] | `passkey_refused` or `passkey_not_discoverable`, and one word in the log |
//! | 12 | In the transaction, the code is no longer open: another reset used it, or it was replaced | `reset_code_expired` |
//! | 13 | The transaction waited [`LOCK_WAIT`] for a lock, as for the lock of a passkey that a sign-in holds | `passkey_busy`; nothing is written |
//! | 14 | Otherwise | 200 `{}` |
//!
//! A code that was replaced is checked against the open code that replaced it, so typing it is a
//! wrong try (row 5): the server keeps no way to tell an old code from any other.
//!
//! No answer tells more about the account than the holder of a correct code may know. Rows 1 to 5
//! come before anything of the account is read, and say only whether the install is claimed, which
//! `GET /api/v1/status` says to anyone, and whether a reset code is open. The options of row 9
//! carry the account's id, the person's name and their work email, as a passkey shows them: the
//! holder of a correct code is about to take the account over, and learns them. No answer names a
//! passkey: the options exclude none. That a reset is under way (rows 7 and 10) is told only to
//! a caller whose code passed row 6: a caller without the code gets the answer of rows 1 to 5 that
//! its own text deserves, whatever the server is doing.
//!
//! # The limit: 30 wrong tries of a code
//!
//! A reset code has the limit that a setup code has, for the same reasons
//! (`wiki/decisions/setup-code-wrong-try-limit.md`): the 30th wrong try cancels the code, and there
//! is no limit in a period. A code has 40 bits, so 30 tries find it once in about 36 thousand
//! million codes; without the cancel, a server that checks some tens of codes a second would give
//! a stranger about two million tries in the code's 24 hours, for the one account that owns the
//! install. A limit in a period would let a stranger keep the rightful person out for as long as
//! they liked, which Q refused for the setup code. What a stranger can still do is use a code up
//! with 30 wrong tries; the person on the server then runs `reset-admin` again, and the event of
//! the 30th wrong try is flagged. A wrong try in either request counts.
//!
//! The server checks one code at a time, in the turns of its [`Resets`], so wrong tries cost at
//! most 30 checks of Argon2 for each code that the server makes, one at a time. A request waits at
//! most [`QUEUE_WAIT`] for its turn. Once it has its turn, the check runs in a task of its own to
//! its end, whatever becomes of the request, so that every code that is checked and wrong is
//! counted and recorded.
//!
//! The hash is checked outside any transaction, against the open code as one statement read it. A
//! wrong try is then counted in one statement that changes only a code that is still open, with
//! its event, in a transaction of its own. The reset's own transaction locks the code by its id
//! and asks again that it is open and not expired: a code's hash never changes (the application
//! may not change it, and the trigger `reset_code_change` refuses anyone who tries), so the code
//! that was checked is the code that is used.
//!
//! # The state between the two requests
//!
//! The state of the options waits in the server's memory, in [`Resets`], as step 2's waits
//! (`wiki/questions/where-the-passkey-ceremony-state-lives.md`): only the holder of a correct code
//! can ask for options, so no flood reaches it. Its key is made from the open code's id, so one
//! code holds one state, and new options replace the earlier ones. Only one code is open at a
//! time, so at most [`ROOM`] state waits; new options drop the state of any other code. A state
//! is used once: [`finish`] takes it out before it checks the passkey. It waits at most
//! [`crate::passkey::LIFETIME`], and never past the end of the code. A restart of the server loses
//! it: the browser then asks for new options, and the person presses again.
//!
//! The new passkey is made for the account's existing id, so its user handle stays the same: a
//! device that held the earlier passkey replaces it with the new one. So options that are answered
//! while a reset runs, or after it, would lock the person out: the browser would make a second
//! passkey with the same user handle, which the device keeps in place of the first, the one that
//! the reset stores, and the code, used by then, could store no other. Three rules keep that from
//! happening from the moment a reset begins, and all three hang on the turn:
//!
//! - **A reset is under way from inside its turn.** [`finish`] counts itself under way while it
//!   still holds the turn of its code's check, and until its task has ended.
//! - **Options are answered inside their turn.** [`options`] keeps its turn from the check of its
//!   code until the state of its options is kept. So no reset begins in between, and a reset that
//!   began earlier is seen: the options are refused with `passkey_busy` (row 7).
//! - **Options ask again whether the code is open** (row 8), after they saw that no reset is under
//!   way: a reset that ended between the check of their code and that look has committed by then,
//!   and its code is used.
//!
//! **What the rules cannot do.** They hold from the moment a reset begins: from then on no options
//! are given for its code. Options that a browser holds already cannot be taken back. Two browsers,
//! or two tabs of one, can each check the code and hold options before either makes its passkey;
//! when one of them resets, the other can still have the device make a passkey with the options it
//! holds, which takes the stored one's place on the device, and which the server refuses, as the
//! code is used (row 4). The app narrows that: when its page is shown again, as a tab that
//! was in the background is, it drops the options it holds and checks the code again before its
//! button may make a passkey (`app/setup/resetFlow.ts`), and finds the code used. Two devices, or
//! two tabs, that make their passkeys at the same moment remain. The person is then locked out
//! until someone runs `observatory reset-admin` on the server again, for a new code.
//!
//! The count of resets under way is this server's own: a second server process on the same
//! database would not see it, as it would not see the state of the options either
//! (`wiki/questions/where-the-passkey-ceremony-state-lives.md`).
//!
//! # The reset's transaction
//!
//! [`finish`] resets the account in one transaction at READ COMMITTED, which waits at most
//! [`LOCK_WAIT`] for a lock, in this order:
//!
//! 1. Lock the code by its id (`FOR UPDATE`), when it is still open and has not expired.
//! 2. Delete every passkey of the account. This waits for a sign-in that holds the lock of one.
//! 3. End every session of the account ([`crate::session::end_all_of`]).
//! 4. Store the new passkey.
//! 5. Mark the code used.
//! 6. Record the event `account.reset`.
//! 7. Commit.
//!
//! A failure at any step rolls everything back: nothing is written, the old passkeys and sessions
//! still work, and the code still works. The state of the options is used up all the same, so the
//! browser asks for new options before the next try. A reset leaves the account's recovery codes as
//! they are: Q decided so on 2026-12-01. A code that was unused before the reset still works after
//! it, beside the new passkey, and a database test holds this. Two resets at the same moment with one code
//! end with exactly one: the state is taken once, and behind it the lock of the code orders the
//! transactions, of which the second finds the code used. Once its transaction has begun, a reset
//! runs to its end in a task of its own, also when the browser goes away.
//!
//! A sign-in locks the row of its passkey and then writes a session; the reset deletes the
//! passkeys and then the sessions, in the same order, so the two cannot wait for each other in a
//! ring. A sign-in that waited for a reset that committed finds no passkey, and is refused as an
//! unknown credential is (`sign_in_refused`); a database test holds this.
//!
//! # The audit events
//!
//! The action `account.reset` is always flagged, and is recorded twice, so that the audit log
//! shows a reset that was asked for and a reset that happened:
//!
//! - **Asked for.** [`make_code`] records it in the transaction that writes the code, from the
//!   server by a command ([`Origin::Command`]). Its target is the account. Its facts are the word
//!   `stage` (`code_made`), the id `reset_code`, and the id `replaced` of the open code that it
//!   cancelled, when there was one.
//! - **Happened.** [`finish`] records it in the reset's transaction, from a visitor through the
//!   API: whoever typed the code proved only the code, and the reset exists because the person's
//!   own proof is gone. Its target is the account. Its facts are the word `stage`
//!   (`passkey_replaced`), the ids `reset_code` and `passkey` (the new one), the numbers
//!   `passkeys_removed` and `sessions_ended`, the number `algorithm` of the new passkey's key, and
//!   the flags `backup_eligible` and `backed_up`.
//!
//! A code that was asked for and never used leaves the first event alone. A wrong try records
//! `reset_code.wrong_try`, from a visitor, on the code, with the facts `wrong_tries` and
//! `cancelled`; the 30th is flagged. No event holds a code, a key or a token.
//!
//! # A renamed install
//!
//! A passkey works for the host it was made for, and `serve` refuses a public address of another
//! host while a stored passkey names the old one. The order for an install whose host name
//! changed is: change the address first, then reset. A reset before the rename would make a
//! passkey for the old host. So a passkey of another host does not stop `serve`, nor `/readyz`,
//! while its account has an open reset code that has not expired
//! ([`crate::passkey::relying_party_ids`] leaves such passkeys out): `admin reset-admin` is the
//! word of the person on the server that those passkeys go. It needs the database alone, not a
//! running server. The reset at the new address then removes them. When the code ends unused,
//! `/readyz` is not ready again, and `serve` refuses at its next start, until a new code is made.
//!
//! # No secret in a log
//!
//! The typed code goes into no statement and no log line: only its hash is compared, here. A
//! refused passkey is told by one word. None of these functions writes a log line.

use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};
use sqlx::postgres::PgPool;
use sqlx::types::{Json, Uuid};
use sqlx::{Connection, PgConnection, Postgres, Transaction};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use webauthn_rs::prelude::RegisterPublicKeyCredential;

use crate::audit::{self, Action, Caller, Details, Event, Name, Origin, Target, TargetKind, Value};
use crate::db::{self, DbError};
use crate::error::ApiError;
use crate::passkey::{self, CreationOptions, NewPasskey, NoOptions, Refused, Registration, RelyingParty};
use crate::session;
use crate::setup::code::{HashError, SetupCode};
use crate::setup::{claimed, failed, wait_for_locks_at_most};

/// How many wrong tries cancel a code, with the reason `too_many_wrong_tries`. The database checks
/// the same number (`reset_code_cancelled_at_30_wrong_tries`).
pub const TRIES_PER_CODE: i32 = 30;

/// How long a request waits for its turn to have its code checked.
pub const QUEUE_WAIT: Duration = crate::setup::QUEUE_WAIT;

/// How long a transaction of a reset waits for a lock, such as the lock of a passkey that a
/// sign-in holds, before the request is given up as [`Refusal::Busy`].
pub const LOCK_WAIT: Duration = crate::setup::LOCK_WAIT;

/// The most states of options that wait at once: one, as only one code is open at a time.
pub const ROOM: usize = 1;

/// The key of the advisory lock that [`make_code`] holds for its transaction, so that two runs of
/// `admin reset-admin` at once replace one code after the other. The key is the ASCII text
/// `obs-rset`.
pub const REPLACE_LOCK: i64 = i64::from_be_bytes(*b"obs-rset");

/// What the key of a state is made from, before the code's id: see [`key_of`].
const STATE_OF_CODE: &[u8] = b"observatory-server: the new passkey of reset code ";

/// The fact of both events `account.reset`: which of the two it is.
const STAGE: Name = Name::new("stage");
/// The word of the event that [`make_code`] records.
const CODE_MADE: Name = Name::new("code_made");
/// The word of the event that [`finish`] records.
const PASSKEY_REPLACED: Name = Name::new("passkey_replaced");
/// The fact of both events: the reset code.
const RESET_CODE: Name = Name::new("reset_code");
/// The fact of a new code's event: the open code that it replaced.
const REPLACED: Name = Name::new("replaced");
/// The facts of a reset's event.
const PASSKEY: Name = Name::new("passkey");
const PASSKEYS_REMOVED: Name = Name::new("passkeys_removed");
const SESSIONS_ENDED: Name = Name::new("sessions_ended");
const ALGORITHM: Name = Name::new("algorithm");
const BACKUP_ELIGIBLE: Name = Name::new("backup_eligible");
const BACKED_UP: Name = Name::new("backed_up");
/// The facts of a wrong try's event: the code's wrong tries with this one, and whether this try
/// cancelled the code.
const WRONG_TRIES: Name = Name::new("wrong_tries");
const CANCELLED: Name = Name::new("cancelled");

/// The rules of the database that a reset meets when its code ended while it ran: the code expired
/// before the use, or was closed.
const CODE_ENDED: [&str; 2] = ["reset_code_used_before_it_expires", "reset_code_closed_for_good"];

/// The rule of the database that keeps credential ids unique.
const CREDENTIAL_ID_UNIQUE: &str = "passkey_credential_id_unique";

/// Why a request of a reset was refused. The tables of the module documentation say when.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
#[non_exhaustive]
pub enum Refusal {
    /// What was typed has not the form of a code.
    #[error("what was typed has not the form of a reset code")]
    Malformed,
    /// The install is not claimed, so it has no account to reset.
    #[error("the install is not claimed")]
    NotClaimed,
    /// No code is open, or the open code has expired.
    #[error("no reset code is open, or it has expired")]
    Expired,
    /// The code is wrong.
    #[error("the reset code is wrong")]
    Wrong,
    /// No options wait for the code: they were used, they ran out of time, or the server restarted.
    #[error("no passkey options wait for this reset code")]
    NoOptions,
    /// The new passkey failed a check.
    #[error("the new passkey was refused: {0}")]
    Passkey(Refused),
    /// The request did not get its turn in time, a reset is under way, or the reset waited too long
    /// for a lock. Nothing was written.
    #[error("the server is busy with other passkeys")]
    Busy,
}

impl Refusal {
    /// The error that the API answers with.
    #[must_use]
    pub const fn api_error(self) -> ApiError {
        match self {
            Self::Malformed => ApiError::ResetCodeMalformed,
            Self::NotClaimed => ApiError::NotFound,
            Self::Expired => ApiError::ResetCodeExpired,
            Self::Wrong => ApiError::ResetCodeWrong,
            Self::NoOptions => ApiError::PasskeyExpired,
            Self::Passkey(Refused::NotDiscoverable) => ApiError::PasskeyNotDiscoverable,
            Self::Passkey(_) => ApiError::PasskeyRefused,
            Self::Busy => ApiError::PasskeyBusy,
        }
    }
}

/// A fault of the server or the database in a reset: no answer about the request.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Fault {
    /// A statement failed, or the database could not be reached.
    #[error(transparent)]
    Database(#[from] DbError),
    /// The hash of the code could not be made or checked.
    #[error(transparent)]
    Hash(#[from] HashError),
    /// The passkey library could not make the options.
    #[error(transparent)]
    Options(#[from] NoOptions),
    /// The code names an account that the database does not hold, or another one than the options
    /// were made for, which the rules of the database never allow.
    #[error("the account of the reset code is not the account that the reset is for")]
    WrongAccount,
    /// The task of a request ended without an answer, as when it panicked.
    #[error("the task of a reset ended without an answer")]
    Task,
}

impl Fault {
    /// The error that the API answers with: `not_ready` when the database cannot be reached, and
    /// `internal` for every other fault.
    #[must_use]
    pub fn api_error(&self) -> ApiError {
        match self {
            Self::Database(error) => match ApiError::for_database(error) {
                ApiError::NotReady => ApiError::NotReady,
                _ => ApiError::Internal,
            },
            Self::Hash(_) | Self::Options(_) | Self::WrongAccount | Self::Task => ApiError::Internal,
        }
    }
}

/// Why a request of a reset gave no options or no reset.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ResetError {
    /// The request was refused.
    #[error(transparent)]
    Refused(Refusal),
    /// A fault stopped the request.
    #[error(transparent)]
    Fault(#[from] Fault),
}

impl From<Refusal> for ResetError {
    fn from(refusal: Refusal) -> Self {
        Self::Refused(refusal)
    }
}

/// A failed statement is a refusal when it waited too long for a lock, or when a rule broke whose
/// name says what is wrong with the request, and a fault otherwise.
impl From<DbError> for ResetError {
    fn from(error: DbError) -> Self {
        let rule = broken_rule(&error);
        if rule.is_some_and(|rule| CODE_ENDED.contains(&rule)) {
            return Self::Refused(Refusal::Expired);
        }
        match ApiError::for_database(&error) {
            // Only a lock that the request waited for too long.
            ApiError::Busy => Self::Refused(Refusal::Busy),
            // The rules of a passkey's credential id, behind the checks of `crate::passkey`, so that
            // no answer a client crafts can make the server answer `internal`.
            ApiError::PasskeyRefused if rule == Some(CREDENTIAL_ID_UNIQUE) => {
                Self::Refused(Refusal::Passkey(Refused::Taken))
            }
            ApiError::PasskeyRefused => Self::Refused(Refusal::Passkey(Refused::Malformed)),
            _ => Self::Fault(Fault::Database(error)),
        }
    }
}

/// The name of the rule that a failed statement broke, if it broke one.
fn broken_rule(error: &DbError) -> Option<&str> {
    match error {
        DbError::Statement { source: sqlx::Error::Database(database), .. } => database.constraint(),
        _ => None,
    }
}

/// Why [`make_code`] made no code.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum MakeError {
    /// The install is not claimed, so it has no first org admin to reset.
    #[error("the install is not claimed")]
    NotClaimed,
    /// A fault stopped the command.
    #[error(transparent)]
    Fault(#[from] Fault),
}

impl From<DbError> for MakeError {
    fn from(error: DbError) -> Self {
        Self::Fault(Fault::Database(error))
    }
}

/// The state of one set of options, as it waits in [`Resets`] for the browser's answer: the
/// passkey's state, the code and the account. Its `Debug` form hides it.
struct Waiting {
    registration: Registration,
    code: Uuid,
    account: Uuid,
}

/// What the resets keep in the server's memory.
///
/// It holds the turns of the checks of a code, one at a time; the state of the options, under a
/// key made from the open code's id; and how many resets are under way. A clone shares all three;
/// the server makes one, when it starts.
#[derive(Clone)]
pub struct Resets {
    turns: Arc<Semaphore>,
    states: passkey::Ceremonies<Waiting>,
    under_way: Arc<AtomicUsize>,
}

impl Resets {
    /// The resets of a server that has just started: one turn, free, and no state.
    #[must_use]
    pub fn new() -> Self {
        Self {
            turns: Arc::new(Semaphore::new(1)),
            states: passkey::Ceremonies::new(ROOM),
            under_way: Arc::new(AtomicUsize::new(0)),
        }
    }

    /// Whether a reset is under way.
    fn a_reset_is_under_way(&self) -> bool {
        self.under_way.load(Ordering::SeqCst) > 0
    }
}

impl Default for Resets {
    fn default() -> Self {
        Self::new()
    }
}

/// Shows how many states wait, and nothing of them.
impl fmt::Debug for Resets {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Resets").field("waiting", &self.states.len()).finish_non_exhaustive()
    }
}

/// One reset under way, from the moment its state is taken, inside the turn of its code's check,
/// until its task ends, also by a panic: the count of [`Resets`] is one higher while it lives.
struct UnderWay(Arc<AtomicUsize>);

impl UnderWay {
    /// Counts a reset of `resets` as under way.
    fn begin(resets: &Resets) -> Self {
        resets.under_way.fetch_add(1, Ordering::SeqCst);
        Self(Arc::clone(&resets.under_way))
    }
}

impl Drop for UnderWay {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// The key of the state of the options of the reset code `code`: the SHA-256 of a fixed text of
/// this module and the code's id. One code has one key, so it holds one state.
fn key_of(code: Uuid) -> passkey::Key {
    Sha256::new().chain_update(STATE_OF_CODE).chain_update(code.as_bytes()).finalize().into()
}

/// One request's turn. The check of the hash holds it on its thread until the check ends.
type Turn = Arc<OwnedSemaphorePermit>;

/// A correct code: its id, the account that it resets, and the seconds that it still lasts.
#[derive(Debug, Clone, Copy)]
struct Checked {
    code: Uuid,
    account: Uuid,
    seconds: u32,
}

/// The one statement that tells what a request needs to know before it checks a code: whether the
/// install is claimed, and of the open code, if there is one, its id, its account, its hash,
/// whether it has not expired, and the seconds that it still lasts.
const THE_OPEN_CODE: &str = concat!(
    "SELECT ",
    claimed!(),
    ", r.id, r.account_id, r.code_hash, r.expires_at > now(), ",
    "greatest(floor(extract(epoch FROM r.expires_at - now())), 0)::integer ",
    "FROM (SELECT) AS one LEFT JOIN reset_code r ON r.used_at IS NULL AND r.cancelled_at IS NULL"
);

/// What [`THE_OPEN_CODE`] gives.
type OpenRow = (bool, Option<Uuid>, Option<Uuid>, Option<String>, Option<bool>, Option<i32>);

/// The open code that a request checks: its id, its account, its hash and the seconds it lasts.
struct ToCheck {
    checked: Checked,
    hash: String,
}

/// Checks the code that a person typed, `typed`, in the request `request_id`, in a turn of
/// `resets`: rows 1 to 6 of the module documentation.
///
/// A correct code comes with the turn in which it was checked, so that the caller can do in the
/// same turn what must not cross another request's check. The turn of any other code is given
/// back before this returns.
async fn check(pool: &PgPool, resets: &Resets, typed: &str, request_id: Uuid) -> Result<(Checked, Turn), ResetError> {
    let code = SetupCode::read(typed).map_err(|_| Refusal::Malformed)?;
    // A caller that goes away while it waits for its turn leaves nothing to do: nothing has begun.
    let turn = match tokio::time::timeout(QUEUE_WAIT, Arc::clone(&resets.turns).acquire_owned()).await {
        Ok(Ok(turn)) => Arc::new(turn),
        // The turns are never closed. A closed one would give no turn either.
        Ok(Err(_)) | Err(_) => return Err(Refusal::Busy.into()),
    };
    let pool = pool.clone();
    // From here on the check is the task's. Dropping its handle, as a caller that goes away does,
    // leaves the task running to its end, so a wrong try is counted whatever becomes of the caller.
    let task = tokio::spawn(async move {
        let checked = Box::pin(check_to_the_end(&pool, &code, request_id, &turn)).await;
        // The turn of a wrong code is given back only here, once the wrong try is counted. The
        // turn of a correct code goes on to the caller, or is given back when the caller has gone.
        checked.map(|checked| (checked, turn))
    });
    task.await.map_err(|_| Fault::Task)?
}

/// The work of [`check`] in its task: reads the open code, checks the hash, and counts a wrong try.
async fn check_to_the_end(
    pool: &PgPool,
    code: &SetupCode,
    request_id: Uuid,
    turn: &Turn,
) -> Result<Checked, ResetError> {
    let mut connection = db::connection(pool).await?;
    let open = the_code_to_check(&mut connection).await??;
    if is_the_code(code, open.hash, Arc::clone(turn)).await.map_err(Fault::Hash)? {
        return Ok(open.checked);
    }
    let counted = count_a_wrong_try(&mut connection, open.checked.code, request_id).await?;
    Err(if counted { Refusal::Wrong } else { Refusal::Expired }.into())
}

/// The open code that a request may check, or the refusal of rows 3 and 4 of the module
/// documentation.
async fn the_code_to_check(connection: &mut PgConnection) -> Result<Result<ToCheck, Refusal>, DbError> {
    let (claimed, id, account, hash, in_time, seconds): OpenRow =
        sqlx::query_as(THE_OPEN_CODE).fetch_one(connection).await.map_err(failed("find the open reset code"))?;
    if !claimed {
        return Ok(Err(Refusal::NotClaimed));
    }
    let (Some(code), Some(account), Some(hash), Some(true)) = (id, account, hash, in_time) else {
        return Ok(Err(Refusal::Expired));
    };
    let seconds = seconds.and_then(|seconds| u32::try_from(seconds).ok()).unwrap_or(0);
    Ok(Ok(ToCheck { checked: Checked { code, account, seconds }, hash }))
}

/// Whether `code` is the one whose hash is `hash`, checked on a thread that may wait. The thread
/// holds `turn` until the check ends, also when the task that waits for it is dropped.
async fn is_the_code(code: &SetupCode, hash: String, turn: Turn) -> Result<bool, HashError> {
    let code = code.clone();
    tokio::task::spawn_blocking(move || {
        let matched = code.matches(&hash);
        drop(turn);
        matched
    })
    .await
    .map_err(|_| HashError::Thread)?
}

/// Counts a wrong try of the code `id`, in a transaction of its own: raises the code's wrong
/// tries, cancels it at the 30th, and records the event. `false` when the code is no longer open,
/// so that nothing was counted.
async fn count_a_wrong_try(connection: &mut PgConnection, id: Uuid, request_id: Uuid) -> Result<bool, ResetError> {
    let mut transaction = connection.begin().await.map_err(failed("begin a transaction"))?;
    match wrong_try_in(&mut transaction, id, request_id).await {
        Ok(true) => {
            transaction.commit().await.map_err(failed("save the wrong try of a reset code"))?;
            Ok(true)
        }
        Ok(false) => {
            drop(transaction.rollback().await);
            Ok(false)
        }
        Err(error) => {
            drop(transaction.rollback().await);
            Err(error.into())
        }
    }
}

/// The statements of [`count_a_wrong_try`], inside its transaction.
async fn wrong_try_in(transaction: &mut PgConnection, id: Uuid, request_id: Uuid) -> Result<bool, DbError> {
    wait_for_locks_at_most(transaction, LOCK_WAIT).await?;
    let Some(wrong_tries) = raise_the_wrong_tries(transaction, id).await? else {
        return Ok(false);
    };
    let cancels = wrong_tries >= TRIES_PER_CODE;
    let details =
        Details::new().fact(WRONG_TRIES, Value::Number(i64::from(wrong_tries))).fact(CANCELLED, Value::Flag(cancels));
    let visitor = Origin::Api { request_id, caller: Caller::Visitor };
    let event =
        Event::new(Action::ResetCodeWrongTry, visitor).on(Target::new(TargetKind::ResetCode, id)).with_details(details);
    let event = if cancels { event.flag() } else { event };
    audit::record(transaction, &event).await?;
    Ok(true)
}

/// Raises the wrong tries of the code `id` by one, when it is still open, and cancels it at the
/// 30th in the same change, as the rule `reset_code_cancelled_at_30_wrong_tries` asks. Gives back
/// the wrong tries with this one, or `None` when the code is no longer open.
async fn raise_the_wrong_tries(transaction: &mut PgConnection, id: Uuid) -> Result<Option<i32>, DbError> {
    sqlx::query_scalar(
        "UPDATE reset_code SET wrong_tries = wrong_tries + 1,
                cancelled_because = CASE WHEN wrong_tries + 1 >= $2 THEN 'too_many_wrong_tries' END
         WHERE id = $1 AND used_at IS NULL AND cancelled_at IS NULL RETURNING wrong_tries",
    )
    .bind(id)
    .bind(TRIES_PER_CODE)
    .fetch_optional(transaction)
    .await
    .map_err(failed("count a wrong reset code"))
}

/// The options of a new passkey that [`options`] offers, for `POST /api/v1/reset/options`.
#[non_exhaustive]
pub struct Offered {
    /// The options for `navigator.credentials.create`.
    pub options: Box<CreationOptions>,
    /// How many seconds they work: [`passkey::LIFETIME`] at most, and never past the end of the code.
    pub seconds: u32,
}

impl fmt::Debug for Offered {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Offered").field("seconds", &self.seconds).finish_non_exhaustive()
    }
}

/// Checks the reset code `typed`, in the request `request_id`, and makes the options of a new
/// passkey for the account that the code names.
///
/// The account's own id is the passkey's user handle. The state of the options is kept in
/// `resets`, in place of the earlier one.
///
/// # Errors
///
/// [`ResetError::Refused`] as rows 1 to 8 of the module documentation say;
/// [`ResetError::Fault`] when the database or the library fails.
pub async fn options(
    pool: &PgPool,
    party: &RelyingParty,
    resets: &Resets,
    typed: &str,
    request_id: Uuid,
) -> Result<Offered, ResetError> {
    // The turn is kept until the state of the options is kept: a reset counts itself under way
    // inside its own turn, so none begins before then.
    let (checked, turn) = Box::pin(check(pool, resets, typed, request_id)).await?;
    // New options while a reset runs would make a second passkey of the same user handle, which
    // the device keeps in place of the first one, the one that the reset stores. Only now is this
    // looked at: a caller without the code must not learn that a reset is under way.
    if resets.a_reset_is_under_way() {
        return Err(Refusal::Busy.into());
    }
    // No reset is under way, so one that ran while the code was checked has ended. If it
    // committed, the code is used, and options for it would lock the person out all the same.
    if !is_still_open(pool, checked.code).await? {
        return Err(Refusal::Expired.into());
    }
    let (email, name) = person_of(pool, checked.account).await?;
    let (options, registration) = party.start_registration(checked.account, &email, &name).map_err(Fault::from)?;
    let seconds = checked.seconds.min(u32::try_from(passkey::LIFETIME.as_secs()).unwrap_or(u32::MAX));
    let now = Instant::now();
    let until = now.checked_add(Duration::from_secs(u64::from(seconds))).unwrap_or(now);
    let code = checked.code;
    let waiting = Waiting { registration, code, account: checked.account };
    // Only one code is open at a time, so the state of any other code could reset nothing.
    resets.states.keep(key_of(code), waiting, until, |other| other.code == code).map_err(|_| Refusal::Busy)?;
    drop(turn);
    Ok(Offered { options, seconds })
}

/// Whether the reset code `code` is still open and has not expired, as one statement of its own
/// reads it: what a reset that committed before it left of the code.
async fn is_still_open(pool: &PgPool, code: Uuid) -> Result<bool, ResetError> {
    let mut connection = db::connection(pool).await?;
    let open: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT FROM reset_code
         WHERE id = $1 AND used_at IS NULL AND cancelled_at IS NULL AND expires_at > now())",
    )
    .bind(code)
    .fetch_one(&mut *connection)
    .await
    .map_err(failed("ask whether the reset code is still open"))?;
    Ok(open)
}

/// The work email and the name of the person of the account `account`, which a passkey shows.
async fn person_of(pool: &PgPool, account: Uuid) -> Result<(String, String), ResetError> {
    let mut connection = db::connection(pool).await?;
    let found: Option<(String, String)> = sqlx::query_as(
        "SELECT p.email, p.name::text FROM account a JOIN person p ON p.id = a.person_id WHERE a.id = $1",
    )
    .bind(account)
    .fetch_optional(&mut *connection)
    .await
    .map_err(failed("read the person of the account of a reset code"))?;
    found.ok_or_else(|| Fault::WrongAccount.into())
}

/// A reset that is done: the ids of what it wrote, and how much it removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Done {
    /// The account that was reset.
    pub account: Uuid,
    /// The new passkey's id.
    pub passkey: Uuid,
    /// How many passkeys of the account were removed.
    pub passkeys_removed: u64,
    /// How many sessions of the account were ended.
    pub sessions_ended: u64,
}

/// Checks the reset code `typed` again and the browser's new passkey `answer` against the options
/// of the code, and resets the account with it, in the request `request_id`.
///
/// The module documentation gives the order, and what each failure leaves behind. It starts no
/// session: the person signs in with the new passkey.
///
/// # Errors
///
/// [`ResetError::Refused`] as the tables of the module documentation say; [`ResetError::Fault`]
/// when the database or the server fails. Nothing is written then, but for a wrong try.
pub async fn finish(
    pool: &PgPool,
    party: &RelyingParty,
    resets: &Resets,
    typed: &str,
    answer: &RegisterPublicKeyCredential,
    request_id: Uuid,
) -> Result<Done, ResetError> {
    let (checked, turn) = Box::pin(check(pool, resets, typed, request_id)).await?;
    let Some(waiting) = resets.states.take(&key_of(checked.code)) else {
        // The reset under way may be this browser's own.
        let refusal = if resets.a_reset_is_under_way() { Refusal::Busy } else { Refusal::NoOptions };
        return Err(refusal.into());
    };
    let under_way = UnderWay::begin(resets);
    // The reset is under way before its turn is given back, so the next request whose code is
    // checked sees it: no options are answered from here until the reset has ended.
    drop(turn);
    let Waiting { registration, code, account } = waiting;
    if code != checked.code || account != checked.account {
        return Err(Fault::WrongAccount.into());
    }
    let passkey = party.finish_registration(answer, &registration).map_err(Refusal::Passkey)?;
    let reset = Reset { code, account, passkey, request_id };
    let (pool, states) = (pool.clone(), resets.states.clone());
    // From here on the reset is the task's. Dropping its handle, as a request that goes away or
    // runs out of time does, leaves the task running to its end; `under_way` ends with it.
    let task = tokio::spawn(async move {
        let done = Box::pin(reset_to_the_end(&pool, &reset)).await;
        if done.is_ok() {
            // The code is used: no state could reset anything any more.
            states.clear();
        }
        drop(under_way);
        done
    });
    task.await.map_err(|_| Fault::Task)?
}

/// What a reset writes, once its code and its passkey passed.
struct Reset {
    code: Uuid,
    account: Uuid,
    passkey: NewPasskey,
    request_id: Uuid,
}

/// The work of [`finish`] in its task: a connection of the pool, and the transaction on it.
async fn reset_to_the_end(pool: &PgPool, reset: &Reset) -> Result<Done, ResetError> {
    let mut connection = db::connection(pool).await?;
    let mut transaction = connection.begin().await.map_err(failed("begin the reset's transaction"))?;
    let done = Box::pin(reset_in(&mut transaction, reset)).await;
    end_the_reset(transaction, done).await
}

/// Ends the transaction of a reset as `done` says: saves everything, or nothing.
async fn end_the_reset(
    transaction: Transaction<'_, Postgres>,
    done: Result<Done, ResetError>,
) -> Result<Done, ResetError> {
    match done {
        Ok(done) => {
            transaction.commit().await.map_err(failed("save the reset"))?;
            Ok(done)
        }
        Err(error) => {
            // Nothing was written. A failed rollback leaves nothing either: the connection ends.
            drop(transaction.rollback().await);
            Err(error)
        }
    }
}

/// The statements of the reset, inside its transaction, in the order of the module documentation.
/// Each statement is in a function of its own, so that each frame stays below the gate's limit.
async fn reset_in(transaction: &mut PgConnection, reset: &Reset) -> Result<Done, ResetError> {
    Box::pin(lock_and_check(transaction, reset)).await?;
    let (passkeys_removed, sessions_ended) = Box::pin(remove_the_old(transaction, reset.account)).await?;
    let passkey = Box::pin(write_the_new(transaction, reset)).await?;
    let done = Done { account: reset.account, passkey, passkeys_removed, sessions_ended };
    Box::pin(record_the_reset(transaction, reset, &done)).await?;
    Ok(done)
}

/// Step 1 of the reset: sets how long it waits for a lock, locks the code, and checks that it is
/// still open, has not expired, and names the account of the reset.
async fn lock_and_check(transaction: &mut PgConnection, reset: &Reset) -> Result<(), ResetError> {
    wait_for_locks_at_most(transaction, LOCK_WAIT).await?;
    match lock_the_code(transaction, reset.code).await? {
        Some(account) if account == reset.account => Ok(()),
        Some(_) => Err(Fault::WrongAccount.into()),
        None => Err(Refusal::Expired.into()),
    }
}

/// Steps 2 and 3 of the reset: removes every passkey of the account `account` and ends every
/// session of it. Gives back how many of each there were.
async fn remove_the_old(transaction: &mut PgConnection, account: Uuid) -> Result<(u64, u64), DbError> {
    let passkeys_removed = remove_the_passkeys(transaction, account).await?;
    let sessions_ended = session::end_all_of(&mut *transaction, account).await?;
    Ok((passkeys_removed, sessions_ended))
}

/// Steps 4 and 5 of the reset: stores the new passkey, and marks the code used. Gives back the
/// passkey's id.
async fn write_the_new(transaction: &mut PgConnection, reset: &Reset) -> Result<Uuid, DbError> {
    let passkey = write_the_passkey(transaction, reset.account, &reset.passkey).await?;
    use_the_code(transaction, reset.code).await?;
    Ok(passkey)
}

/// Locks the reset code `id`, when it is still open and has not expired, and gives back its
/// account. A second reset with the same code waits here, and then finds the code used.
async fn lock_the_code(transaction: &mut PgConnection, id: Uuid) -> Result<Option<Uuid>, DbError> {
    sqlx::query_scalar(
        "SELECT account_id FROM reset_code
         WHERE id = $1 AND used_at IS NULL AND cancelled_at IS NULL AND expires_at > now() FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(transaction)
    .await
    .map_err(failed("lock the reset code"))
}

/// Removes every passkey of the account `account`, and gives back how many there were. It waits
/// for a sign-in that holds the lock of one.
async fn remove_the_passkeys(transaction: &mut PgConnection, account: Uuid) -> Result<u64, DbError> {
    sqlx::query("DELETE FROM passkey WHERE account_id = $1")
        .bind(account)
        .execute(transaction)
        .await
        .map(|done| done.rows_affected())
        .map_err(failed("remove the passkeys of the account"))
}

/// Writes the passkey `passkey` of the account `account`, and gives back its id.
async fn write_the_passkey(
    transaction: &mut PgConnection,
    account: Uuid,
    passkey: &NewPasskey,
) -> Result<Uuid, DbError> {
    sqlx::query_scalar("INSERT INTO passkey (account_id, credential_id, credential) VALUES ($1, $2, $3) RETURNING id")
        .bind(account)
        .bind(passkey.credential_id())
        .bind(Json(passkey.stored()))
        .fetch_one(transaction)
        .await
        .map_err(failed("write the new passkey"))
}

/// Marks the reset code `id` used. The database writes the time, and refuses a code that has
/// expired by then.
async fn use_the_code(transaction: &mut PgConnection, id: Uuid) -> Result<(), DbError> {
    sqlx::query("UPDATE reset_code SET used_at = now() WHERE id = $1")
        .bind(id)
        .execute(transaction)
        .await
        .map(drop)
        .map_err(failed("mark the reset code used"))
}

/// Records the event `account.reset` of a reset that happened, with what it `done` wrote.
async fn record_the_reset(transaction: &mut PgConnection, reset: &Reset, done: &Done) -> Result<(), DbError> {
    let count = |count: u64| Value::Number(i64::try_from(count).unwrap_or(i64::MAX));
    let details = Details::new()
        .fact(STAGE, Value::Word(PASSKEY_REPLACED))
        .fact(RESET_CODE, Value::Id(reset.code))
        .fact(PASSKEY, Value::Id(done.passkey))
        .fact(PASSKEYS_REMOVED, count(done.passkeys_removed))
        .fact(SESSIONS_ENDED, count(done.sessions_ended))
        .fact(ALGORITHM, Value::Number(reset.passkey.algorithm()))
        .fact(BACKUP_ELIGIBLE, Value::Flag(reset.passkey.backup_eligible()))
        .fact(BACKED_UP, Value::Flag(reset.passkey.backed_up()));
    let visitor = Origin::Api { request_id: reset.request_id, caller: Caller::Visitor };
    let event = Event::new(Action::AccountReset, visitor)
        .on(Target::new(TargetKind::Account, reset.account))
        .with_details(details);
    audit::record(transaction, &event).await.map(drop)
}

/// Makes a new reset code for the first org admin's account, and cancels the open one with the
/// reason `replaced`.
///
/// It writes the new code's hash and records the flagged event `account.reset` of a reset that was
/// asked for, all in one transaction. The database gives the code its time and its 24 hours.
/// `admin reset-admin` prints the code that this returns, once; nothing keeps it. It changes no
/// passkey and no session: the old passkeys work until the code is used.
///
/// Two runs at once replace one code after the other: each holds the advisory lock
/// [`REPLACE_LOCK`]. A reset that holds the lock of the open code makes it wait, and then finds no
/// open code to cancel.
///
/// # Errors
///
/// [`MakeError::NotClaimed`] when the install is not claimed, and [`MakeError::Fault`] when the
/// system gives no random bytes or a statement fails. A failure saves nothing, and the open code
/// stays open.
pub async fn make_code(pool: &PgPool) -> Result<SetupCode, MakeError> {
    let code = SetupCode::make().map_err(Fault::Hash)?;
    let made = code.clone();
    let hash = tokio::task::spawn_blocking(move || made.hash())
        .await
        .map_err(|_| Fault::Hash(HashError::Thread))?
        .map_err(Fault::Hash)?;
    Box::pin(make_on(pool, &hash)).await?;
    Ok(code)
}

/// The transaction of [`make_code`], on a connection of the pool, with the new code's hash.
async fn make_on(pool: &PgPool, hash: &str) -> Result<(), MakeError> {
    let mut connection = db::connection(pool).await?;
    let mut transaction = connection.begin().await.map_err(failed("begin a transaction"))?;
    match Box::pin(make_in(&mut transaction, hash)).await {
        Ok(true) => {
            transaction.commit().await.map_err(failed("save the new reset code"))?;
            Ok(())
        }
        Ok(false) => {
            drop(transaction.rollback().await);
            Err(MakeError::NotClaimed)
        }
        Err(error) => {
            drop(transaction.rollback().await);
            Err(error.into())
        }
    }
}

/// The statements of [`make_code`], inside its transaction. `false` when the install is not
/// claimed: no account has the emergency mark, which the claim gives the first org admin's.
async fn make_in(transaction: &mut PgConnection, hash: &str) -> Result<bool, DbError> {
    wait_for_another_run(transaction).await?;
    let Some(account) = the_first_org_admin(transaction).await? else {
        return Ok(false);
    };
    let replaced = cancel_the_open_code(transaction).await?;
    let id = write_the_code(transaction, account, hash).await?;
    let details = Details::new().fact(STAGE, Value::Word(CODE_MADE)).fact(RESET_CODE, Value::Id(id));
    let details = match replaced {
        Some(old) => details.fact(REPLACED, Value::Id(old)),
        None => details,
    };
    let event = Event::new(Action::AccountReset, Origin::Command)
        .on(Target::new(TargetKind::Account, account))
        .with_details(details);
    audit::record(transaction, &event).await?;
    Ok(true)
}

/// Takes the advisory lock [`REPLACE_LOCK`] for the transaction, waiting for a run that holds it.
async fn wait_for_another_run(transaction: &mut PgConnection) -> Result<(), DbError> {
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(REPLACE_LOCK)
        .execute(transaction)
        .await
        .map(drop)
        .map_err(failed("wait for another run of reset-admin"))
}

/// The id of the first org admin's account: the one with the emergency mark, which the claim
/// makes. `None` before the claim.
async fn the_first_org_admin(transaction: &mut PgConnection) -> Result<Option<Uuid>, DbError> {
    sqlx::query_scalar("SELECT id FROM account WHERE emergency")
        .fetch_optional(transaction)
        .await
        .map_err(failed("find the first org admin's account"))
}

/// Cancels the open reset code, if there is one, with the reason `replaced`, and gives back its id.
async fn cancel_the_open_code(transaction: &mut PgConnection) -> Result<Option<Uuid>, DbError> {
    sqlx::query_scalar(
        "UPDATE reset_code SET cancelled_because = 'replaced' WHERE used_at IS NULL AND cancelled_at IS NULL RETURNING id",
    )
    .fetch_optional(transaction)
    .await
    .map_err(failed("cancel the open reset code"))
}

/// Writes a new reset code for the account `account` with the hash `hash`, and gives back its id.
async fn write_the_code(transaction: &mut PgConnection, account: Uuid, hash: &str) -> Result<Uuid, DbError> {
    sqlx::query_scalar("INSERT INTO reset_code (account_id, code_hash) VALUES ($1, $2) RETURNING id")
        .bind(account)
        .bind(hash)
        .fetch_one(transaction)
        .await
        .map_err(failed("write the new reset code"))
}

#[cfg(test)]
mod tests {
    use sqlx::types::Uuid;

    use super::{Fault, REPLACE_LOCK, ROOM, Refusal, Resets, TRIES_PER_CODE, key_of};
    use crate::db::DbError;
    use crate::error::ApiError;
    use crate::passkey::{NoOptions, Refused};

    #[test]
    fn each_refusal_has_its_error_code_and_none_is_a_fault() {
        let pairs = [
            (Refusal::Malformed, ApiError::ResetCodeMalformed),
            (Refusal::NotClaimed, ApiError::NotFound),
            (Refusal::Expired, ApiError::ResetCodeExpired),
            (Refusal::Wrong, ApiError::ResetCodeWrong),
            (Refusal::NoOptions, ApiError::PasskeyExpired),
            (Refusal::Passkey(Refused::Challenge), ApiError::PasskeyRefused),
            (Refusal::Passkey(Refused::Taken), ApiError::PasskeyRefused),
            (Refusal::Passkey(Refused::NotDiscoverable), ApiError::PasskeyNotDiscoverable),
            (Refusal::Busy, ApiError::PasskeyBusy),
        ];
        for (refusal, error) in pairs {
            assert_eq!(refusal.api_error(), error, "{refusal:?}");
        }
    }

    #[test]
    fn a_fault_is_internal_unless_the_database_cannot_be_reached() {
        let gone = DbError::Statement { task: "test", source: sqlx::Error::PoolTimedOut };
        assert_eq!(Fault::Database(gone).api_error(), ApiError::NotReady);
        let odd = DbError::Statement { task: "test", source: sqlx::Error::RowNotFound };
        assert_eq!(Fault::Database(odd).api_error(), ApiError::Internal);
        for fault in [Fault::Options(NoOptions), Fault::WrongAccount, Fault::Task] {
            assert_eq!(fault.api_error(), ApiError::Internal, "{fault}");
        }
    }

    #[test]
    fn the_limit_is_the_setup_code_s_and_the_lock_key_spells_its_name() {
        assert_eq!(TRIES_PER_CODE, crate::setup::TRIES_PER_CODE);
        assert_eq!(REPLACE_LOCK.to_be_bytes(), *b"obs-rset");
        assert_ne!(REPLACE_LOCK, crate::setup::REPLACE_LOCK);
    }

    #[test]
    fn a_code_has_one_key_of_its_own_and_the_resets_start_empty() {
        let code = Uuid::from_u128(0x0123_4567_89ab_4def_8123_4567_89ab_cdef);
        assert_eq!(key_of(code), key_of(code));
        assert_ne!(key_of(code), key_of(Uuid::from_u128(1)));
        assert_ne!(key_of(code).as_slice(), code.as_bytes().as_slice());
        let resets = Resets::new();
        assert!(resets.states.is_empty() && !resets.a_reset_is_under_way());
        assert_eq!(ROOM, 1);
        assert_eq!(format!("{resets:?}"), "Resets { waiting: 0, .. }");
    }
}
