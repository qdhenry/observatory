//! Step 1 of setup: the setup code that claims a fresh install, and the claim ticket that a correct
//! code gives.
//!
//! The install makes the first code with `observatory-server admin setup-code`, which calls
//! [`replace_code`]; the same command replaces an unused code. The person types the code in the
//! browser, and `POST /api/v1/setup/claim` calls [`try_code`]. A correct code gives the browser a
//! claim ticket for 30 minutes ([`ticket`]). The code is not used up: step 2, the first account
//! with its passkey, uses it in the transaction that makes the account ([`account`], step D1).
//!
//! [`state`] tells a browser where setup stands, for `GET /api/v1/setup` (step E1).
//!
//! # A try
//!
//! [`try_code`] answers a try in this order. Each refusal is a [`Refusal`], and the API turns each
//! into an error code.
//!
//! | # | When | The answer | A wrong try? |
//! |---|---|---|---|
//! | 1 | What was typed has not the form of a code ([`code::SetupCode::read`]) | [`Refusal::Malformed`] | No: no code was looked at |
//! | 2 | The try waited [`QUEUE_WAIT`] for its turn, or [`LOCK_WAIT`] for the lock of the code | [`Refusal::Busy`] | No: the code is not checked |
//! | 3 | The install is claimed | [`Refusal::AlreadyClaimed`] | No |
//! | 4 | No code is open, or the open code has expired. A code is closed once it is used, replaced or cancelled after 30 wrong tries | [`Refusal::Expired`] | No: there is no code to guess |
//! | 5 | The code is wrong | [`Refusal::Wrong`] | Yes: an audit event, and the code's `wrong_tries` rises. The 30th cancels the code |
//! | 6 | The code is right | A ticket, and an audit event | No |
//!
//! A code that was replaced is checked against the open code that replaced it, so typing it is a
//! wrong try (row 5), not row 4: the server keeps no way to tell an old code from any other.
//!
//! Only a code that is checked against the hash counts as a wrong try. A try with no code to guess
//! (rows 3 and 4) tells nothing about a code, so counting it would only burn the code that the
//! person is about to make. A try refused unchecked (rows 1 and 2) learns nothing.
//!
//! # The one limit: 30 wrong tries of a code
//!
//! There is no limit of wrong tries in a period. A limit for the whole install in a window, which
//! the first version had, let one person keep the rightful person out for as long as they liked,
//! by filling the window again and again, while guessing was never the risk: 30 tries against
//! 2^40 codes find the code once in about 36 thousand million codes. Q dropped it on 2026-11-29.
//!
//! What stays: the 30th wrong try of a code cancels it, in the same statement that counts it, with
//! the reason `too_many_wrong_tries`, and its event is flagged, so that a person who reads the
//! audit log sees that somebody guessed. The code is then closed: every later try answers
//! [`Refusal::Expired`] without a check, until someone on the server runs `admin setup-code`.
//!
//! So the work of Argon2 that a person without the code can cause is at most 30 checks for each
//! code that the server makes, one check at a time, as the turns below allow: about one core, and
//! one check's memory (19 MiB), while they last. The person with the right code can cause more,
//! each a ticket, also one at a time. What holds back a crowd of requests is the queue of the
//! turns: a try that waits more than [`QUEUE_WAIT`] for its turn is [`Refusal::Busy`], unchecked,
//! and a malformed code is refused before it waits.
//!
//! # One try at a time, and each to its end
//!
//! A server checks one try at a time, in the turns of its [`Checks`]. A try waits at most
//! [`QUEUE_WAIT`] for its turn, holding no connection of the pool while it waits, so a queue of
//! tries leaves the pool to `/readyz` and the other routes. A try that does not get its turn in
//! time is refused as [`Refusal::Busy`].
//!
//! Once it has its turn, the try runs in a task of its own, and holds the turn until its
//! transaction has ended: the lock of the code, the check of the hash, the record of a wrong try,
//! the raise of the code's count and the commit. The request that started it waits for that task, and cannot cut it
//! short: when the client closes its connection, when the request runs out of its 30 seconds,
//! and when the server stops, the task goes on to its end. So every try whose hash is checked is
//! counted and recorded, and at most one check of a hash runs in the server at a time. The check
//! runs on a thread that may wait, and the turn goes with it there, so that it is held until the
//! check ends whatever happens to the task. Only the end of the process cuts a try short: its
//! transaction then rolls back with its connection, and the process checks nothing more.
//!
//! # The order inside the transaction
//!
//! Rows 3 to 6 run in one transaction at PostgreSQL's default level, READ COMMITTED: lock the open
//! code (`SELECT ... FOR UPDATE`), which also reads its `wrong_tries`, check the hash, record the
//! wrong try with [`audit::record`], raise `wrong_tries`, commit. A try of another server on the
//! same database, or a claim (step D1), waits for the lock of the code, and reads the count that
//! the first try raised, so no two tries take the same place in the count, and exactly the 30th
//! cancels the code. The claimed state is asked after the lock, so a try that waited for a claim
//! sees it. The transaction waits at most [`LOCK_WAIT`] for any lock, and the try is then
//! [`Refusal::Busy`] too.
//!
//! # Time
//!
//! A wrong code and a right code cost the same: one check of the hash, which takes as long either
//! way. The refusals of rows 1 to 4 check no hash; each has an answer of its own, so the time
//! tells nothing that the answer does not. Rows 3 and 4 cost the same.
//!
//! # No secret in a log
//!
//! The typed code and the token of a ticket never reach a log or the audit log. The code goes into
//! no statement: only its hash is compared, here. The token goes into a statement only as its
//! SHA-256 digest, as a bound value, and sqlx's log of a statement holds its text and none of its
//! values. None of these functions writes a log line.

pub mod account;
pub mod code;
pub mod state;
pub mod ticket;

use std::sync::Arc;
use std::time::Duration;

use sqlx::postgres::{PgExecutor, PgPool};
use sqlx::types::Uuid;
use sqlx::{Connection, PgConnection, Postgres, Transaction};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use crate::audit::{self, Action, Caller, Details, Event, Name, Origin, Target, TargetKind, Value};
use crate::db::{self, DbError};
use crate::error::ApiError;
use code::{HashError, SetupCode};

/// How many wrong tries cancel a code, with the reason `too_many_wrong_tries`. The database checks
/// the same number (`setup_code_cancelled_at_30_wrong_tries`).
pub const TRIES_PER_CODE: i32 = 30;

/// How long a try waits for its turn. Each turn lasts some milliseconds, and some tens of them with
/// a check of the hash, so a try that waits this long waits behind many others.
pub const QUEUE_WAIT: Duration = Duration::from_secs(10);

/// How long the transaction of a try waits for a lock, such as the lock of the code that a claim
/// holds, before the try is given up as [`Refusal::Busy`].
pub const LOCK_WAIT: Duration = Duration::from_secs(5);

/// The key of the advisory lock that [`replace_code`] holds for its transaction, so that two runs
/// of `admin setup-code` at once replace one code after the other. The key is the ASCII text
/// `obs-code`.
pub const REPLACE_LOCK: i64 = i64::from_be_bytes(*b"obs-code");

/// The fact of a wrong try's event: the code's wrong tries with this one.
const WRONG_TRIES: Name = Name::new("wrong_tries");
/// The fact of a wrong try's event: whether this try cancelled the code.
const CANCELLED: Name = Name::new("cancelled");
/// The fact of a ticket's event: the code that it was given for.
const SETUP_CODE: Name = Name::new("setup_code");
/// The fact of a new code's event: the open code that it replaced.
const REPLACED: Name = Name::new("replaced");

/// Why a try of a setup code was refused. The table of the module documentation says when.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
#[non_exhaustive]
pub enum Refusal {
    /// What was typed has not the form of a code.
    #[error("what was typed has not the form of a setup code")]
    Malformed,
    /// The install is claimed already.
    #[error("the install is claimed already")]
    AlreadyClaimed,
    /// No code is open, or the open code has expired.
    #[error("no setup code is open, or it has expired")]
    Expired,
    /// The code is wrong.
    #[error("the setup code is wrong")]
    Wrong,
    /// The try did not get its turn in time, or its transaction waited too long for a lock. It
    /// was not made: the code was not checked.
    #[error("the server is busy with other tries of a setup code")]
    Busy,
}

impl Refusal {
    /// The error that the API answers with.
    #[must_use]
    pub const fn api_error(self) -> ApiError {
        match self {
            Self::Malformed => ApiError::SetupCodeMalformed,
            Self::AlreadyClaimed => ApiError::AlreadyClaimed,
            Self::Expired => ApiError::SetupCodeExpired,
            Self::Wrong => ApiError::SetupCodeWrong,
            Self::Busy => ApiError::Busy,
        }
    }
}

/// A fault of the server or the database while it worked on a setup code: no answer about the code.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Fault {
    /// A statement failed, or the database could not be reached.
    #[error(transparent)]
    Database(#[from] DbError),
    /// The hash could not be made or checked.
    #[error(transparent)]
    Hash(#[from] HashError),
    /// The task of a try ended without an answer, as when it panicked.
    #[error("the task of a try of a setup code ended without an answer")]
    Task,
}

impl Fault {
    /// The error that the API answers with: `not_ready` when the database cannot be reached,
    /// the error of a rule that [`ApiError::for_database`] names, and `internal` for every other
    /// fault.
    #[must_use]
    pub fn api_error(&self) -> ApiError {
        match self {
            Self::Database(error) => ApiError::for_database(error),
            Self::Hash(_) | Self::Task => ApiError::Internal,
        }
    }
}

/// Why [`try_code`] gave no ticket.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum TryError {
    /// The try was refused.
    #[error(transparent)]
    Refused(Refusal),
    /// A fault stopped the try.
    #[error(transparent)]
    Fault(#[from] Fault),
}

impl From<DbError> for TryError {
    fn from(error: DbError) -> Self {
        Self::Fault(Fault::Database(error))
    }
}

/// Why [`replace_code`] made no code.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ReplaceError {
    /// The install is claimed, so it takes no new code.
    #[error("the install is claimed already")]
    AlreadyClaimed,
    /// A fault stopped the replacement.
    #[error(transparent)]
    Fault(#[from] Fault),
}

impl From<DbError> for ReplaceError {
    fn from(error: DbError) -> Self {
        Self::Fault(Fault::Database(error))
    }
}

/// The condition "the install is claimed", as SQL: a setup code was used, or the organisation
/// exists. [`is_claimed`] and the one statement of [`state`] share it.
macro_rules! claimed {
    () => {
        "(EXISTS (SELECT FROM setup_code WHERE used_at IS NOT NULL) OR EXISTS (SELECT FROM organisation))"
    };
}
pub(crate) use claimed;

/// Whether the install is claimed: a setup code was used, or the organisation exists. Step D1
/// does both in one transaction; either one alone means a claim, so a second one is refused.
///
/// It is the one answer to "is the install claimed": `GET /api/v1/status` asks it, and so do the
/// try of a code and `admin setup-code`. `GET /api/v1/setup` asks the same condition inside its one
/// statement ([`state`]).
///
/// # Errors
///
/// Fails when the statement fails.
pub async fn is_claimed<'c>(executor: impl PgExecutor<'c>) -> Result<bool, DbError> {
    sqlx::query_scalar(concat!("SELECT ", claimed!()))
        .fetch_one(executor)
        .await
        .map_err(failed("tell whether the install is claimed"))
}

/// A correct code: the ticket that it gave.
#[derive(Debug)]
#[non_exhaustive]
pub struct Accepted {
    /// The ticket, with its token for the cookie and how many seconds it lasts.
    pub ticket: ticket::Issued,
}

/// The turns of the tries of setup codes in one server: one try at a time.
///
/// The module documentation says why. A clone shares the turns of the value it was cloned from;
/// the server makes one, when it starts.
#[derive(Debug, Clone)]
pub struct Checks(Arc<Semaphore>);

impl Checks {
    /// The turns of a server that has just started: one, free.
    #[must_use]
    pub fn new() -> Self {
        Self(Arc::new(Semaphore::new(1)))
    }
}

impl Default for Checks {
    fn default() -> Self {
        Self::new()
    }
}

/// One try's turn. The try holds it until its transaction has ended, and lends a clone of it to
/// the thread that checks the hash.
type Turn = Arc<OwnedSemaphorePermit>;

/// Tries the code that a person typed, `typed`, in the request `request_id` of a visitor, in a
/// turn of `checks`.
///
/// The module documentation gives the order of the checks, what counts as a wrong try, what each
/// costs, and why a try that has its turn runs to its end whatever becomes of the caller. A
/// correct code writes a ticket and the event `claim_ticket.issued`; a wrong one writes the event
/// `setup_code.wrong_try` and raises the code's wrong tries, cancelling the code at the 30th. Each
/// in one transaction with the lock of the code.
///
/// # Errors
///
/// [`TryError::Refused`] when the try is refused, and [`TryError::Fault`] when a statement fails,
/// the database cannot be reached, or the hash cannot be checked. A fault saves nothing.
pub async fn try_code(pool: &PgPool, checks: &Checks, typed: &str, request_id: Uuid) -> Result<Accepted, TryError> {
    let code = SetupCode::read(typed).map_err(|_| TryError::Refused(Refusal::Malformed))?;
    // A caller that goes away while it waits for its turn leaves nothing to do: nothing has begun.
    let turn = match tokio::time::timeout(QUEUE_WAIT, Arc::clone(&checks.0).acquire_owned()).await {
        Ok(Ok(turn)) => Arc::new(turn),
        // The turns are never closed. A closed one would give no turn either.
        Ok(Err(_)) | Err(_) => return Err(TryError::Refused(Refusal::Busy)),
    };
    let pool = pool.clone();
    // From here on the try is the task's. Dropping its handle, as a caller that goes away does,
    // leaves the task running to its end.
    let task = tokio::spawn(async move { try_to_the_end(&pool, &code, request_id, turn).await });
    task.await.map_err(|_| TryError::Fault(Fault::Task))?
}

/// The work of [`try_code`] in its task: a connection of the pool, and the transaction on it.
async fn try_to_the_end(pool: &PgPool, code: &SetupCode, request_id: Uuid, turn: Turn) -> Result<Accepted, TryError> {
    let mut connection = db::connection(pool).await?;
    try_on(&mut connection, code, request_id, turn).await
}

/// The transaction of [`try_code`], on a connection of the pool. It holds `turn` until it ends.
async fn try_on(
    connection: &mut PgConnection,
    code: &SetupCode,
    request_id: Uuid,
    turn: Turn,
) -> Result<Accepted, TryError> {
    let mut transaction = connection.begin().await.map_err(failed("begin a transaction"))?;
    let tried = steps_of_the_try(&mut transaction, code, request_id, &turn).await;
    let ended = end_the_try(transaction, tried).await;
    // The turn is given back only now, once the transaction has ended.
    drop(turn);
    ended
}

/// The statements of a try inside its transaction: how long it waits for a lock, then the checks
/// and the writes of [`try_in`]. Each step is a function of its own, so that each frame stays
/// below the gate's limit.
async fn steps_of_the_try(
    transaction: &mut PgConnection,
    code: &SetupCode,
    request_id: Uuid,
    turn: &Turn,
) -> Result<Tried, Fault> {
    wait_for_locks_at_most(transaction, LOCK_WAIT).await?;
    try_in(transaction, code, request_id, turn).await
}

/// Ends the transaction of a try as `tried` says: saves what was written, or nothing.
async fn end_the_try(
    transaction: Transaction<'_, Postgres>,
    tried: Result<Tried, Fault>,
) -> Result<Accepted, TryError> {
    match tried {
        Ok(Tried::Accepted(accepted)) => {
            transaction.commit().await.map_err(failed("save the claim ticket"))?;
            Ok(Accepted { ticket: accepted })
        }
        Ok(Tried::Wrong) => {
            transaction.commit().await.map_err(failed("save the wrong try"))?;
            Err(TryError::Refused(Refusal::Wrong))
        }
        Ok(Tried::Refused(refusal)) => {
            // Nothing was written. A failed rollback leaves nothing either: the connection ends.
            drop(transaction.rollback().await);
            Err(TryError::Refused(refusal))
        }
        Err(fault) => {
            drop(transaction.rollback().await);
            Err(TryError::Fault(fault))
        }
    }
}

/// Sets how long the statements of the transaction wait for a lock. The claim of step 2
/// ([`account`]) sets it too.
pub(crate) async fn wait_for_locks_at_most(transaction: &mut PgConnection, wait: Duration) -> Result<(), DbError> {
    sqlx::query("SELECT set_config('lock_timeout', $1, true)")
        .bind(format!("{}ms", wait.as_millis()))
        .execute(transaction)
        .await
        .map(drop)
        .map_err(failed("set how long the transaction waits for a lock"))
}

/// What a try came to inside its transaction, before the commit.
enum Tried {
    /// The code is right; the ticket is written.
    Accepted(ticket::Issued),
    /// The code is wrong; the event and the count are written.
    Wrong,
    /// The try is refused, and nothing is written.
    Refused(Refusal),
}

/// The open code, locked: its id, its hash, its wrong tries, and whether it has not expired.
type OpenCode = (Uuid, String, i32, bool);

/// The checks and the writes of [`try_code`], inside its transaction, in the order of the module
/// documentation.
///
/// Each statement is in a function of its own, so that each frame stays below the gate's limit:
/// the future of one sqlx statement is some hundreds of bytes.
async fn try_in(
    transaction: &mut PgConnection,
    code: &SetupCode,
    request_id: Uuid,
    turn: &Turn,
) -> Result<Tried, Fault> {
    let open = match the_code_to_check(transaction).await? {
        Ok(open) => open,
        Err(refusal) => return Ok(Tried::Refused(refusal)),
    };
    let visitor = Origin::Api { request_id, caller: Caller::Visitor };
    if is_the_code(code, open.hash, Arc::clone(turn)).await? {
        Ok(Tried::Accepted(accept(transaction, open.id, visitor).await?))
    } else {
        count_a_wrong_try(transaction, open.id, open.wrong_tries.saturating_add(1), visitor).await?;
        Ok(Tried::Wrong)
    }
}

/// The open code that a try may check, locked; or the refusal of rows 3 and 4 of the module
/// documentation.
async fn the_code_to_check(transaction: &mut PgConnection) -> Result<Result<ToCheck, Refusal>, DbError> {
    let open = lock_the_open_code(transaction).await?;
    if is_claimed(&mut *transaction).await? {
        return Ok(Err(Refusal::AlreadyClaimed));
    }
    let Some((id, hash, wrong_tries, true)) = open else {
        return Ok(Err(Refusal::Expired));
    };
    Ok(Ok(ToCheck { id, hash, wrong_tries }))
}

/// The open code that a try checks, as [`the_code_to_check`] found it.
struct ToCheck {
    /// The code's id.
    id: Uuid,
    /// Its hash.
    hash: String,
    /// Its wrong tries before this try.
    wrong_tries: i32,
}

/// Locks the open setup code, if there is one, and gives it back.
async fn lock_the_open_code(transaction: &mut PgConnection) -> Result<Option<OpenCode>, DbError> {
    sqlx::query_as(
        "SELECT id, code_hash, wrong_tries, expires_at > now() FROM setup_code
         WHERE used_at IS NULL AND cancelled_at IS NULL FOR UPDATE",
    )
    .fetch_optional(transaction)
    .await
    .map_err(failed("lock the open setup code"))
}

/// Writes a ticket for the right code `id`, and its event.
async fn accept(transaction: &mut PgConnection, id: Uuid, visitor: Origin) -> Result<ticket::Issued, DbError> {
    let issued = ticket::issue(&mut *transaction, id).await?;
    let event = Event::new(Action::ClaimTicketIssued, visitor)
        .on(Target::new(TargetKind::ClaimTicket, issued.ticket.id))
        .with_details(Details::new().fact(SETUP_CODE, Value::Id(id)));
    audit::record(transaction, &event).await?;
    Ok(issued)
}

/// Records a wrong try of the code `id`, which makes `wrong_tries` with it, and raises the code's
/// count. The 30th wrong try cancels the code in the same change, as the rule
/// `setup_code_cancelled_at_30_wrong_tries` asks, and its event is flagged.
async fn count_a_wrong_try(
    transaction: &mut PgConnection,
    id: Uuid,
    wrong_tries: i32,
    visitor: Origin,
) -> Result<(), DbError> {
    let cancels = wrong_tries >= TRIES_PER_CODE;
    let details =
        Details::new().fact(WRONG_TRIES, Value::Number(i64::from(wrong_tries))).fact(CANCELLED, Value::Flag(cancels));
    let event =
        Event::new(Action::SetupCodeWrongTry, visitor).on(Target::new(TargetKind::SetupCode, id)).with_details(details);
    let event = if cancels { event.flag() } else { event };
    audit::record(&mut *transaction, &event).await?;
    raise_the_wrong_tries(transaction, id, cancels).await
}

/// Raises the wrong tries of the code `id` by one, and cancels it when `cancels` says so.
async fn raise_the_wrong_tries(transaction: &mut PgConnection, id: Uuid, cancels: bool) -> Result<(), DbError> {
    sqlx::query(
        "UPDATE setup_code SET wrong_tries = wrong_tries + 1,
                cancelled_because = CASE WHEN $2 THEN 'too_many_wrong_tries' END
         WHERE id = $1",
    )
    .bind(id)
    .bind(cancels)
    .execute(transaction)
    .await
    .map(drop)
    .map_err(failed("count a wrong setup code"))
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

/// Makes a new setup code, and cancels the open one with the reason `replaced`.
///
/// It writes the new code's hash and records the event `setup_code.made`, all in one transaction.
/// The database gives the new code its time and its 24 hours. `admin setup-code` prints the code
/// that this returns, once; nothing keeps it.
///
/// Two runs at once replace one code after the other: each holds the advisory lock
/// [`REPLACE_LOCK`]. A try or a claim that holds the lock of the open code makes it wait, and the
/// claimed state is asked after that wait.
///
/// # Errors
///
/// [`ReplaceError::AlreadyClaimed`] when the install is claimed, and [`ReplaceError::Fault`] when
/// the system gives no random bytes or a statement fails. A failure saves nothing, and the open
/// code stays open.
pub async fn replace_code(pool: &PgPool) -> Result<SetupCode, ReplaceError> {
    let code = SetupCode::make().map_err(Fault::Hash)?;
    let made = code.clone();
    let hash = tokio::task::spawn_blocking(move || made.hash())
        .await
        .map_err(|_| Fault::Hash(HashError::Thread))?
        .map_err(Fault::Hash)?;
    let mut connection = db::connection(pool).await?;
    replace_on(&mut connection, &hash).await?;
    Ok(code)
}

/// The transaction of [`replace_code`], on a connection of the pool, with the new code's hash.
async fn replace_on(connection: &mut PgConnection, hash: &str) -> Result<(), ReplaceError> {
    let mut transaction = connection.begin().await.map_err(failed("begin a transaction"))?;
    match replace_in(&mut transaction, hash).await {
        Ok(true) => {
            transaction.commit().await.map_err(failed("save the new setup code"))?;
            Ok(())
        }
        Ok(false) => {
            drop(transaction.rollback().await);
            Err(ReplaceError::AlreadyClaimed)
        }
        Err(error) => {
            drop(transaction.rollback().await);
            Err(error.into())
        }
    }
}

/// The statements of [`replace_code`], inside its transaction, each in a function of its own as in
/// [`try_in`]. `false` when the install is claimed.
async fn replace_in(transaction: &mut PgConnection, hash: &str) -> Result<bool, DbError> {
    wait_for_another_replacement(transaction).await?;
    let replaced = cancel_the_open_code(transaction).await?;
    if is_claimed(&mut *transaction).await? {
        return Ok(false);
    }
    let id = write_the_code(transaction, hash).await?;
    let details = replaced.map_or_else(Details::new, |old| Details::new().fact(REPLACED, Value::Id(old)));
    let event = Event::new(Action::SetupCodeMade, Origin::Command)
        .on(Target::new(TargetKind::SetupCode, id))
        .with_details(details);
    audit::record(transaction, &event).await?;
    Ok(true)
}

/// Takes the advisory lock [`REPLACE_LOCK`] for the transaction, waiting for a replacement that
/// holds it.
async fn wait_for_another_replacement(transaction: &mut PgConnection) -> Result<(), DbError> {
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(REPLACE_LOCK)
        .execute(transaction)
        .await
        .map(drop)
        .map_err(failed("wait for another run of setup-code"))
}

/// Cancels the open setup code, if there is one, with the reason `replaced`, and gives back its id.
async fn cancel_the_open_code(transaction: &mut PgConnection) -> Result<Option<Uuid>, DbError> {
    sqlx::query_scalar(
        "UPDATE setup_code SET cancelled_because = 'replaced' WHERE used_at IS NULL AND cancelled_at IS NULL RETURNING id",
    )
    .fetch_optional(transaction)
    .await
    .map_err(failed("cancel the open setup code"))
}

/// Writes a new setup code with the hash `hash`, and gives back its id.
async fn write_the_code(transaction: &mut PgConnection, hash: &str) -> Result<Uuid, DbError> {
    sqlx::query_scalar("INSERT INTO setup_code (code_hash) VALUES ($1) RETURNING id")
        .bind(hash)
        .fetch_one(transaction)
        .await
        .map_err(failed("write the new setup code"))
}

/// The error of a statement that does `task`.
pub(crate) fn failed(task: &'static str) -> impl FnOnce(sqlx::Error) -> DbError {
    move |source| DbError::Statement { task, source }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::{REPLACE_LOCK, Refusal};
    use crate::error::ApiError;

    #[test]
    fn each_refusal_has_an_error_code_of_its_own() {
        let refusals = [Refusal::Malformed, Refusal::AlreadyClaimed, Refusal::Expired, Refusal::Wrong, Refusal::Busy];
        let errors: HashSet<ApiError> = refusals.iter().map(|refusal| refusal.api_error()).collect();
        assert_eq!(errors.len(), refusals.len());
        assert!(!errors.contains(&ApiError::Internal) && !errors.contains(&ApiError::BadRequest));
    }

    #[test]
    fn the_lock_key_spells_its_name() {
        assert_eq!(REPLACE_LOCK.to_be_bytes(), *b"obs-code");
    }
}
