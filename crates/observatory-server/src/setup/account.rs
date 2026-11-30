//! Step 2 of setup: the first org admin's account, made with a passkey (step D1).
//!
//! The browser holds a claim ticket from step 1 ([`crate::setup::ticket`]). Step 2 takes two
//! requests:
//!
//! 1. `POST /api/v1/setup/account/options` with the person's name, the work email and the company's
//!    name. [`options`] checks the three ([`Typed::read`]) and the ticket, makes the options of a new
//!    passkey, and keeps their state for the ticket ([`Ceremonies`]).
//! 2. `POST /api/v1/setup/account` with the browser's new passkey. [`create`] takes the state of the
//!    ticket out, checks the passkey against it ([`crate::passkey`]), and claims the install in one
//!    transaction, which signs the person in.
//!
//! # Why the first request takes the three fields
//!
//! The browser shows the name and the email when the person picks a passkey at sign-in, and they
//! are fixed inside the passkey when it is made. So they must be checked before the passkey is
//! made: a field that the server refuses after it would leave a passkey on the device for an
//! account that never came to be. The app asks for the options once the three fields are filled
//! in and pass its own checks, again after each change, and lets the button be pressed only while
//! it holds the options of the fields as they are. The press then calls the browser at once, as
//! the question `wiki/questions/nsh-passkey-user-activation.md` asks. The second request takes no
//! typed field: the claim writes the fields that the state of the options holds, so the account is
//! what the passkey shows.
//!
//! # The typed fields
//!
//! [`Typed::read`] takes the three as the database's rules do, after it drops white space at both
//! ends. The name and the company's name are a `plain_name`: 1 to 200 characters, none of them a
//! control character (U+0000 to U+001F, U+007F to U+009F), a line or paragraph separator (U+2028,
//! U+2029) or a character that turns the direction of the text (U+202A to U+202E, U+2066 to
//! U+2069). The email has at most 254 characters, exactly one `@` with text on both sides, and
//! none of those characters nor white space, as the rule `person_email_has_its_form` asks. The
//! server checks more than the rule, as its comment says it would: the part after the `@` has a
//! dot, and neither part starts or ends with a dot or has two dots in a row. Each field has its
//! own refusal and error code. No refusal and no log line holds what was typed.
//!
//! # The state between the two requests
//!
//! The state of the options waits in the server's memory, in [`Ceremonies`], under the digest of
//! the claim ticket's token. So it belongs to one ticket: another browser, with another ticket,
//! reaches only its own. It is used once: [`create`] takes it out before it checks anything, so a
//! second answer to the same options finds nothing. New options for the same ticket replace the
//! earlier ones. A restart of the server loses them: the browser then asks for new options, and the
//! person presses again.
//!
//! - **How long.** At most [`crate::passkey::LIFETIME`], 600 seconds: the browser's 300 seconds for
//!   the person, and as long again to fill in the form and press. Never past the end of the claim
//!   ticket, nor of its setup code when that comes first. The answer's `expires_in_seconds` says it.
//! - **How many.** At most [`ROOM`] at once. New options drop the states of every other setup code,
//!   since only one code is open at a time: the tickets of a code that was replaced keep no room.
//! - **After the claim.** A claim that commits drops every state: they could claim nothing, and
//!   they hold what other people typed.
//! - **While a claim runs.** From the moment a claim takes its state until its task ends, failure
//!   and panic included, new options are refused with `passkey_busy`, and so is an answer without
//!   options. New options then would make a second passkey with the same user handle, which a
//!   device keeps in place of the first, the one that the claim stores.
//!
//! The account's id, which the passkey carries as its user handle, is made from the setup code's id
//! ([`account_of`]), so every passkey of every ticket of one code has the same one. A device keeps
//! one passkey per relying party and user handle, so a second try, in a second tab or with a new
//! ticket of the same code, replaces the passkey of the first on the device, and leaves none behind
//! for an account that does not exist.
//!
//! # The claim's transaction
//!
//! [`create`] runs the claim in one transaction, at PostgreSQL's default level, READ COMMITTED,
//! which waits at most [`crate::setup::LOCK_WAIT`] for a lock, in this order:
//!
//! 1. Lock the setup code through the ticket ([`crate::setup::ticket::lock_the_code_of`]). The
//!    ticket must still be valid, and its code still open and not expired: the code is checked
//!    again.
//! 2. Check that the install is not claimed.
//! 3. Write the organisation, the person, the account with its emergency mark, the passkey, and
//!    the person's grant of the role `org_admin`.
//! 4. Mark the code used by the person, and every step of [`crate::setup::state::Step::ALL`] done.
//! 5. Start the person's session ([`crate::session::start`]).
//! 6. Record the event `install.claimed` ([`crate::audit::record`]).
//! 7. Commit.
//!
//! A failure at any step rolls everything back: nothing is written, and the code still works with
//! the same ticket. The state of the options is used up all the same, so the browser asks for new
//! options before the next try. Two claims at the same moment, with two tickets of the same code,
//! wait for each other at step 1; the second then finds no valid ticket, and is refused as the
//! install is claimed. Exactly one account is made.
//!
//! The one exception to "nothing is written": a claim that loses that race records the flagged
//! event `install.claim_lost` on the pool, after its rollback (Q's decision of 2026-11-30).
//!
//! Once its transaction has begun, a claim runs to its end in a task of its own, also when the
//! browser goes away or the request runs out of time, so it commits or rolls back as a whole. The
//! caller sets the session's cookie and clears the claim ticket's after the commit.
//!
//! # The audit events
//!
//! The event of a claim is `install.claimed`, recorded inside its transaction, so the claim and its
//! event are saved together or not at all. It comes from the new person, through the API, in no
//! role: the person acted by the proof of the setup code, and the role `org_admin` is what the act
//! gave them, which the fact `role` names. Its target is the account. Its facts are the ids of the
//! setup code, the claim ticket, the organisation, the passkey, the role grant and the session, the
//! word `org_admin`, the number of the passkey's algorithm, and the flags `emergency`,
//! `backup_eligible` and `backed_up` (a synced passkey is taken: Q's decision of 2026-11-30). It is
//! flagged, for a person must see that the install was claimed. It holds no typed value, no key and
//! no token.
//!
//! A claim that **lost the race** records `install.claim_lost`: the rule is a claim whose passkey
//! passed its checks, and whose transaction then found the install claimed. Only a claim that took
//! its state before the winner committed can do so, as the winner drops every state; so a browser
//! with a stale cookie, hours later, has no state, is refused `already_claimed` before any
//! transaction, and records nothing. The event comes from a visitor, through the API; its target
//! is the claim ticket and its one fact the setup code's id. It is flagged. Every other refusal,
//! a refused passkey among them, records no event: a refused passkey is a line of the log.
//!
//! # A lost answer
//!
//! The browser whose claim won, but which did not get the answer, still holds its claim ticket,
//! as the answer would have cleared its cookie. Within that ticket's own 30 minutes, both requests
//! answer it `claimed_by_you`: the event `install.claimed` names the ticket. No session is given
//! again: the person signs in with the passkey they made. Every other ticket, and every browser
//! without one, gets `already_claimed`.
//!
//! # What a caller can make the server do
//!
//! A request without the cookie of a claim ticket is refused before anything is read but its body.
//! With a cookie, the first request checks the typed fields, then reads what it needs of the ticket
//! in one statement (`FACTS_OF_A_TICKET`). The second checks the passkey against the ticket's
//! options before its transaction, and reads that one statement only to tell why no options wait.
//! A ticket that is not valid is refused, and nothing is kept. A ticket needs the setup code. One
//! ticket keeps at most one state of about one kilobyte, and every ticket together at most
//! [`ROOM`]; a request for new options costs one read and the library's work on a challenge. An
//! answer costs one check of a signature by the library, and one transaction of a dozen
//! statements, once per state.

use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};
use sqlx::postgres::{PgExecutor, PgPool};
use sqlx::types::uuid::Builder;
use sqlx::types::{Json, Uuid};
use sqlx::{Connection, PgConnection, Postgres, Transaction};
use webauthn_rs::prelude::RegisterPublicKeyCredential;

use crate::audit::{self, Action, Caller, Details, Event, Name, Origin, PersonRole, Target, TargetKind, Value};
use crate::db::{self, DbError};
use crate::error::ApiError;
use crate::passkey::{self, CreationOptions, NewPasskey, NoOptions, Refused, Registration, RelyingParty};
use crate::session;
use crate::setup::state::Step;
use crate::setup::ticket::{self, Token, valid_ticket};
use crate::setup::{LOCK_WAIT, claimed, failed, is_claimed, wait_for_locks_at_most};

/// The most characters of a person's name and of a company's name, as the domain `plain_name` has.
pub const LONGEST_NAME: usize = 200;

/// The most characters of a work email, as the rule `person_email_has_its_form` has.
pub const LONGEST_EMAIL: usize = 254;

/// The most states of options that wait at once, for all claim tickets together. A claim needs one;
/// a few browsers of the same company with a ticket each need a few.
pub const ROOM: usize = 32;

/// What the account's id is made from, before the setup code's id: see [`account_of`].
const ACCOUNT_OF_CODE: &[u8] = b"observatory-server: the first account of setup code ";

/// The facts of the event `install.claimed`.
const SETUP_CODE: Name = Name::new("setup_code");
const CLAIM_TICKET: Name = Name::new("claim_ticket");
const ORGANISATION: Name = Name::new("organisation");
const PASSKEY: Name = Name::new("passkey");
const ROLE_GRANT: Name = Name::new("role_grant");
const ROLE: Name = Name::new("role");
const SESSION: Name = Name::new("session");
const ALGORITHM: Name = Name::new("algorithm");
const EMERGENCY: Name = Name::new("emergency");
const BACKUP_ELIGIBLE: Name = Name::new("backup_eligible");
const BACKED_UP: Name = Name::new("backed_up");
/// The word of the role that the claim grants.
const ORG_ADMIN: Name = Name::new(PersonRole::OrgAdmin.name());

/// Why a request of step 2 was refused. The module documentation says when each comes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
#[non_exhaustive]
pub enum Refusal {
    /// The browser holds no valid claim ticket: none at all, one the server does not know, or one
    /// whose 30 minutes are over.
    #[error("the browser holds no valid claim ticket")]
    NoTicket,
    /// The ticket's setup code is closed or expired: it was replaced or cancelled, or its 24 hours
    /// are over.
    #[error("the setup code of the claim ticket no longer works")]
    CodeClosed,
    /// The install is claimed already.
    #[error("the install is claimed already")]
    AlreadyClaimed,
    /// The install is claimed, by a claim of this very ticket, within the ticket's 30 minutes: the
    /// browser lost the answer of its own claim.
    #[error("the install was claimed with this claim ticket")]
    ClaimedByYou,
    /// The person's name breaks the rules of a plain name.
    #[error("the name breaks the rules of a name")]
    Name,
    /// The work email breaks the rules of an email.
    #[error("the work email breaks the rules of an email")]
    Email,
    /// The company's name breaks the rules of a plain name.
    #[error("the company's name breaks the rules of a name")]
    OrganisationName,
    /// No options wait for the ticket: they were used, they ran out of time, or the server restarted.
    #[error("no passkey options wait for this claim ticket")]
    NoOptions,
    /// The new passkey failed a check.
    #[error("the new passkey was refused: {0}")]
    Passkey(Refused),
    /// The server keeps as many options as it may already, or the claim waited too long for the lock
    /// of the setup code.
    #[error("the server is busy with other passkeys")]
    Busy,
}

impl Refusal {
    /// The error that the API answers with.
    #[must_use]
    pub const fn api_error(self) -> ApiError {
        match self {
            Self::NoTicket => ApiError::ClaimTicketExpired,
            Self::CodeClosed => ApiError::SetupCodeExpired,
            Self::AlreadyClaimed => ApiError::AlreadyClaimed,
            Self::ClaimedByYou => ApiError::ClaimedByYou,
            Self::Name => ApiError::NameMalformed,
            Self::Email => ApiError::EmailMalformed,
            Self::OrganisationName => ApiError::OrganisationNameMalformed,
            Self::NoOptions => ApiError::PasskeyExpired,
            Self::Passkey(Refused::NotDiscoverable) => ApiError::PasskeyNotDiscoverable,
            Self::Passkey(_) => ApiError::PasskeyRefused,
            Self::Busy => ApiError::PasskeyBusy,
        }
    }
}

/// A fault of the server or the database in step 2: no answer about the request.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Fault {
    /// A statement failed, or the database could not be reached.
    #[error(transparent)]
    Database(#[from] DbError),
    /// The passkey library could not make the options.
    #[error(transparent)]
    Options(#[from] NoOptions),
    /// The locked ticket is not the ticket of the options, which the digest of one token never allows.
    #[error("the claim ticket of the passkey options is not the ticket that was locked")]
    WrongTicket,
    /// The task of a claim ended without an answer, as when it panicked.
    #[error("the task of a claim ended without an answer")]
    Task,
}

impl Fault {
    /// The error that the API answers with: `not_ready` when the database cannot be reached, and
    /// `internal` for every other fault.
    #[must_use]
    pub fn api_error(&self) -> ApiError {
        match self {
            Self::Database(error) => ApiError::for_database(error),
            Self::Options(_) | Self::WrongTicket | Self::Task => ApiError::Internal,
        }
    }
}

/// Why a request of step 2 gave no options or no account.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum AccountError {
    /// The request was refused.
    #[error(transparent)]
    Refused(Refusal),
    /// A fault stopped the request.
    #[error(transparent)]
    Fault(#[from] Fault),
}

impl From<Refusal> for AccountError {
    fn from(refusal: Refusal) -> Self {
        Self::Refused(refusal)
    }
}

/// A failed statement is a refusal when a rule that names one broke, as when a claim races another,
/// and a fault otherwise.
impl From<DbError> for AccountError {
    fn from(error: DbError) -> Self {
        match ApiError::for_database(&error) {
            ApiError::AlreadyClaimed => Self::Refused(Refusal::AlreadyClaimed),
            ApiError::SetupCodeExpired => Self::Refused(Refusal::CodeClosed),
            // Only a lock that the claim waited for too long: the lock of the setup code.
            ApiError::Busy => Self::Refused(Refusal::Busy),
            // The rules of a passkey's credential id, behind the checks of `crate::passkey`, so that
            // no answer a client crafts can make the server answer `internal`.
            ApiError::PasskeyRefused if broken_rule(&error) == Some(CREDENTIAL_ID_UNIQUE) => {
                Self::Refused(Refusal::Passkey(Refused::Taken))
            }
            ApiError::PasskeyRefused => Self::Refused(Refusal::Passkey(Refused::Malformed)),
            _ => Self::Fault(Fault::Database(error)),
        }
    }
}

/// The rule of the database that keeps credential ids unique.
const CREDENTIAL_ID_UNIQUE: &str = "passkey_credential_id_unique";

/// The name of the rule that a failed statement broke, if it broke one.
fn broken_rule(error: &DbError) -> Option<&str> {
    match error {
        DbError::Statement { source: sqlx::Error::Database(database), .. } => database.constraint(),
        _ => None,
    }
}

/// The three fields of step 2, as [`Typed::read`] took them. Its `Debug` form hides them.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Typed {
    name: String,
    email: String,
    organisation_name: String,
}

impl Typed {
    /// The fields `name`, `email` and `organisation_name` as the person typed them, each without
    /// white space at its ends, when they follow the rules of the module documentation.
    ///
    /// # Errors
    ///
    /// [`Refusal::Name`], [`Refusal::Email`] or [`Refusal::OrganisationName`] for the first field,
    /// in that order, that breaks its rules.
    pub fn read(name: &str, email: &str, organisation_name: &str) -> Result<Self, Refusal> {
        let name = plain_name(name).ok_or(Refusal::Name)?;
        let email = work_email(email).ok_or(Refusal::Email)?;
        let organisation_name = plain_name(organisation_name).ok_or(Refusal::OrganisationName)?;
        Ok(Self { name: name.to_owned(), email: email.to_owned(), organisation_name: organisation_name.to_owned() })
    }

    /// The person's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The work email.
    #[must_use]
    pub fn email(&self) -> &str {
        &self.email
    }

    /// The company's name.
    #[must_use]
    pub fn organisation_name(&self) -> &str {
        &self.organisation_name
    }
}

impl fmt::Debug for Typed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Typed(hidden)")
    }
}

/// Whether `letter` is one of the 25 characters that Unicode calls white space, as the database's
/// rules write them out.
const fn is_white_space(letter: char) -> bool {
    matches!(
        letter,
        '\t'..='\r'
            | ' '
            | '\u{85}'
            | '\u{a0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200a}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202f}'
            | '\u{205f}'
            | '\u{3000}'
    )
}

/// Whether `letter` may stand nowhere in a name or an email: a control character, a line or
/// paragraph separator, or a character that turns the direction of the text. U+0000 is one too:
/// PostgreSQL's text cannot hold it at all.
const fn is_hidden(letter: char) -> bool {
    matches!(
        letter,
        '\0'..='\u{1f}' | '\u{7f}'..='\u{9f}' | '\u{2028}' | '\u{2029}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'
    )
}

/// `typed` without white space at its ends, when it is a plain name: 1 to [`LONGEST_NAME`]
/// characters, none of them a hidden character of the module documentation.
#[must_use]
pub fn plain_name(typed: &str) -> Option<&str> {
    let name = typed.trim_matches(is_white_space);
    let length = name.chars().count();
    ((1..=LONGEST_NAME).contains(&length) && !name.chars().any(is_hidden)).then_some(name)
}

/// `typed` without white space at its ends, when it is a work email by the rules of the module
/// documentation.
#[must_use]
pub fn work_email(typed: &str) -> Option<&str> {
    let email = typed.trim_matches(is_white_space);
    let plain = email.chars().all(|letter| !is_white_space(letter) && !is_hidden(letter));
    if email.chars().count() > LONGEST_EMAIL || !plain {
        return None;
    }
    let (local, domain) = email.split_once('@')?;
    // Each part is labels between dots, none of them empty; this also refuses an empty part.
    let dotted = |part: &str| part.split('.').all(|label| !label.is_empty());
    (!domain.contains('@') && domain.contains('.') && dotted(local) && dotted(domain)).then_some(email)
}

/// The id of the account that a claim with a ticket of the setup code `code` makes.
///
/// It is the first 16 bytes of the SHA-256 of a fixed text of this module and the code's id, as a
/// UUID of version 8, so it is the id of no other record. Every ticket of one code, and every set of
/// options of each, names the same account: a device that replaces a passkey of the same relying
/// party and user handle then keeps one passkey for it, also after a second tab or a new ticket
/// (see the module documentation). The code's id is no secret: the events of the code name it.
#[must_use]
pub fn account_of(code: Uuid) -> Uuid {
    let digest = Sha256::new().chain_update(ACCOUNT_OF_CODE).chain_update(code.as_bytes()).finalize();
    // A digest of SHA-256 has 32 bytes, so it always has the first 16.
    let bytes = digest.as_slice().first_chunk::<16>().copied().unwrap_or([0; 16]);
    // Version 8 and the variant of RFC 9562, with the other bits of `bytes`.
    Builder::from_custom_bytes(bytes).into_uuid()
}

/// The state of one set of options, as it waits in [`Ceremonies`] for the browser's answer.
///
/// It holds the passkey's state, the ticket, its setup code and the account, and the typed fields
/// that the claim writes. Its `Debug` form hides it.
#[non_exhaustive]
pub struct Waiting {
    registration: Registration,
    ticket: Uuid,
    code: Uuid,
    account: Uuid,
    typed: Typed,
}

impl fmt::Debug for Waiting {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Waiting(hidden)")
    }
}

/// What step 2 keeps in the server's memory: the states of the options, under the digest of each
/// claim ticket's token, and how many claims are under way. A clone shares both.
#[derive(Debug, Clone)]
pub struct Ceremonies {
    states: passkey::Ceremonies<Waiting>,
    claims: Arc<AtomicUsize>,
}

/// An empty store of states for step 2, with room for [`ROOM`]. The server makes one, when it starts.
#[must_use]
pub fn ceremonies() -> Ceremonies {
    Ceremonies { states: passkey::Ceremonies::new(ROOM), claims: Arc::new(AtomicUsize::new(0)) }
}

/// One claim under way, from the moment its state is taken until its task ends, also by a panic:
/// the count of [`Ceremonies`] is one higher while it lives.
struct UnderWay(Arc<AtomicUsize>);

impl UnderWay {
    /// Counts a claim of `ceremonies` as under way.
    fn begin(ceremonies: &Ceremonies) -> Self {
        ceremonies.claims.fetch_add(1, Ordering::SeqCst);
        Self(Arc::clone(&ceremonies.claims))
    }
}

impl Drop for UnderWay {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

impl Ceremonies {
    /// Whether a claim is under way.
    fn a_claim_is_under_way(&self) -> bool {
        self.claims.load(Ordering::SeqCst) > 0
    }
}

/// The options of a new passkey that [`options`] offers, for `POST /api/v1/setup/account/options`.
#[non_exhaustive]
pub struct Offered {
    /// The options for `navigator.credentials.create`.
    pub options: Box<CreationOptions>,
    /// How many seconds they work: [`passkey::LIFETIME`] at most, and never past the end of the
    /// claim ticket or its setup code.
    pub seconds: u32,
    /// The id of the account that a claim with them makes, which the passkey carries.
    pub account: Uuid,
}

impl fmt::Debug for Offered {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Offered").field("seconds", &self.seconds).finish_non_exhaustive()
    }
}

/// The one statement that tells all that step 2 needs to know of the token `$1`: whether the
/// install is claimed; whether this ticket claimed it, within its 30 minutes; whether a ticket of
/// the token is within its 30 minutes; and for a valid ticket its id, its code's id, and the
/// seconds that both still last. A token without a ticket costs this one statement.
const FACTS_OF_A_TICKET: &str = concat!(
    "WITH valid AS (SELECT t.id AS ticket, c.id AS code, ",
    "greatest(floor(extract(epoch FROM least(t.expires_at, c.expires_at) - now())), 0)::integer AS seconds ",
    valid_ticket!("$1"),
    "), mine AS (SELECT id FROM claim_ticket WHERE token_hash = $1 AND expires_at > now()) ",
    "SELECT ",
    claimed!(),
    ", EXISTS (SELECT FROM ONLY audit_event e JOIN mine ON e.details->>'claim_ticket' = mine.id::text ",
    "WHERE e.action = 'install.claimed'), ",
    "EXISTS (SELECT FROM mine), (SELECT ticket FROM valid), (SELECT code FROM valid), (SELECT seconds FROM valid)"
);

/// What [`FACTS_OF_A_TICKET`] gives.
type FactRow = (bool, bool, bool, Option<Uuid>, Option<Uuid>, Option<i32>);

/// A valid ticket: its id, its setup code's id, and the seconds that both still last.
#[derive(Debug, Clone, Copy)]
struct Valid {
    ticket: Uuid,
    code: Uuid,
    seconds: u32,
}

/// The valid ticket of `token`, or the refusal of a token without one: `claimed_by_you` for the
/// ticket whose claim won within its 30 minutes, `already_claimed` for any other once the install
/// is claimed, `setup_code_expired` for a ticket in time whose code is closed, and
/// `claim_ticket_expired` for the rest.
async fn facts_of<'c>(executor: impl PgExecutor<'c>, token: &Token) -> Result<Result<Valid, Refusal>, DbError> {
    let (claimed, mine, in_time, ticket, code, seconds): FactRow = sqlx::query_as(FACTS_OF_A_TICKET)
        .bind(token.digest().as_slice())
        .fetch_one(executor)
        .await
        .map_err(failed("find what a claim ticket may do"))?;
    let seconds = seconds.and_then(|seconds| u32::try_from(seconds).ok()).unwrap_or(0);
    Ok(match (ticket, code) {
        (Some(ticket), Some(code)) if !claimed => Ok(Valid { ticket, code, seconds }),
        _ if claimed && mine => Err(Refusal::ClaimedByYou),
        _ if claimed => Err(Refusal::AlreadyClaimed),
        _ if in_time => Err(Refusal::CodeClosed),
        _ => Err(Refusal::NoTicket),
    })
}

/// Makes the options of a new passkey for the person of `typed`, whose browser holds the claim
/// ticket `token`, and keeps their state in `ceremonies` in place of the ticket's earlier one.
///
/// # Errors
///
/// [`AccountError::Refused`] while a claim is under way and when the store is full
/// ([`Refusal::Busy`]), and when the ticket is not valid (the module documentation says which refusal);
/// [`AccountError::Fault`] when the database or the library fails.
pub async fn options(
    pool: &PgPool,
    party: &RelyingParty,
    ceremonies: &Ceremonies,
    token: &Token,
    typed: Typed,
) -> Result<Offered, AccountError> {
    // New options while a claim runs would make a second passkey of the same user handle, which
    // the device keeps in place of the first one, the one that the claim stores.
    if ceremonies.a_claim_is_under_way() {
        return Err(Refusal::Busy.into());
    }
    let valid = valid_ticket_of(pool, token).await?;
    let account = account_of(valid.code);
    let (options, registration) =
        party.start_registration(account, typed.email(), typed.name()).map_err(Fault::from)?;
    let seconds = valid.seconds.min(u32::try_from(passkey::LIFETIME.as_secs()).unwrap_or(u32::MAX));
    let now = Instant::now();
    let until = now.checked_add(Duration::from_secs(u64::from(seconds))).unwrap_or(now);
    let waiting = Waiting { registration, ticket: valid.ticket, code: valid.code, account, typed };
    // Only one code is open at a time, so the states of every other code could claim nothing.
    let code = valid.code;
    ceremonies.states.keep(token.digest(), waiting, until, |other| other.code == code).map_err(|_| Refusal::Busy)?;
    Ok(Offered { options, seconds, account })
}

/// The valid ticket of `token`, or its refusal, in one statement on a connection of the pool.
async fn valid_ticket_of(pool: &PgPool, token: &Token) -> Result<Valid, AccountError> {
    let mut connection = db::connection(pool).await?;
    Ok(facts_of(&mut *connection, token).await??)
}

/// A claim that is done: the session that it started, and the ids of what it made.
#[derive(Debug)]
#[non_exhaustive]
pub struct Created {
    /// The new person's session, with its token for the cookie.
    pub session: session::Started,
    /// The organisation's id.
    pub organisation: Uuid,
    /// The person's id.
    pub person: Uuid,
    /// The account's id, which the passkey carries as its user handle.
    pub account: Uuid,
}

/// Checks the browser's new passkey `answer` against the options of the claim ticket `token`, and
/// claims the install with it, in the request `request_id`.
///
/// The module documentation gives the order, and what each failure leaves behind.
///
/// # Errors
///
/// [`AccountError::Refused`] when no options wait for the ticket ([`Refusal::NoOptions`], the
/// ticket's own refusal, or [`Refusal::Busy`] while a claim is under way), when the passkey fails a
/// check ([`Refusal::Passkey`]), or when the claim is refused in its transaction;
/// [`AccountError::Fault`] when the database or the server fails. Nothing is written, but for the
/// event of a lost race.
pub async fn create(
    pool: &PgPool,
    party: &RelyingParty,
    ceremonies: &Ceremonies,
    token: &Token,
    answer: &RegisterPublicKeyCredential,
    request_id: Uuid,
) -> Result<Created, AccountError> {
    let Some(waiting) = ceremonies.states.take(&token.digest()) else {
        return Err(no_options(pool, ceremonies, token).await);
    };
    let under_way = UnderWay::begin(ceremonies);
    let Waiting { registration, ticket, code, account, typed } = waiting;
    let passkey = party.finish_registration(answer, &registration).map_err(Refusal::Passkey)?;
    let claim = Claim { token: token.clone(), ticket, code, account, typed, passkey, request_id };
    let (pool, states) = (pool.clone(), ceremonies.states.clone());
    // From here on the claim is the task's. Dropping its handle, as a request that goes away or
    // runs out of time does, leaves the task running to its end; `under_way` ends with it.
    let task = tokio::spawn(async move {
        let claimed = claim_to_the_end(&pool, &claim).await;
        after_the_claim(&pool, &states, &claim, &claimed).await;
        drop(under_way);
        claimed
    });
    task.await.map_err(|_| Fault::Task)?
}

/// The refusal of an answer for which no options wait: `passkey_busy` while a claim is under way,
/// for the claim may be this browser's own, and else the ticket's own refusal, or
/// [`Refusal::NoOptions`] for a valid ticket.
async fn no_options(pool: &PgPool, ceremonies: &Ceremonies, token: &Token) -> AccountError {
    if ceremonies.a_claim_is_under_way() {
        return Refusal::Busy.into();
    }
    match valid_ticket_of(pool, token).await {
        Ok(_) => Refusal::NoOptions.into(),
        Err(error) => error,
    }
}

/// What a claim writes, once its passkey passed.
struct Claim {
    token: Token,
    ticket: Uuid,
    code: Uuid,
    account: Uuid,
    typed: Typed,
    passkey: NewPasskey,
    request_id: Uuid,
}

/// The work of [`create`] in its task: a connection of the pool, and the transaction on it.
async fn claim_to_the_end(pool: &PgPool, claim: &Claim) -> Result<Created, AccountError> {
    let mut connection = db::connection(pool).await?;
    claim_on(&mut connection, claim).await
}

/// What follows a claim's transaction, in its task: a claim that won drops every state, which could
/// claim nothing any more and hold what other people typed; a claim that lost the race records the
/// flagged event `install.claim_lost` on the pool, as its own transaction rolled back.
async fn after_the_claim(
    pool: &PgPool,
    states: &passkey::Ceremonies<Waiting>,
    claim: &Claim,
    claimed: &Result<Created, AccountError>,
) {
    match claimed {
        Ok(_) => states.clear(),
        Err(AccountError::Refused(Refusal::AlreadyClaimed)) => {
            let visitor = Origin::Api { request_id: claim.request_id, caller: Caller::Visitor };
            let event = Event::new(Action::ClaimLost, visitor)
                .on(Target::new(TargetKind::ClaimTicket, claim.ticket))
                .with_details(Details::new().fact(SETUP_CODE, Value::Id(claim.code)))
                .flag();
            if let Err(error) = audit::record(pool, &event).await {
                log_unrecorded(&error);
            }
        }
        Err(_) => {}
    }
}

/// The line of an event of a lost race that could not be recorded. The answer is the same.
fn log_unrecorded(error: &DbError) {
    tracing::error!(task = "record a lost claim", fault = %error, "a request failed on a fault");
}

/// The transaction of [`create`], on a connection of the pool.
async fn claim_on(connection: &mut PgConnection, claim: &Claim) -> Result<Created, AccountError> {
    let mut transaction = connection.begin().await.map_err(failed("begin the claim's transaction"))?;
    let claimed = Box::pin(claim_in(&mut transaction, claim)).await;
    end_the_claim(transaction, claimed).await
}

/// Ends the transaction of a claim as `claimed` says: saves everything, or nothing.
async fn end_the_claim(
    transaction: Transaction<'_, Postgres>,
    claimed: Result<Created, AccountError>,
) -> Result<Created, AccountError> {
    match claimed {
        Ok(created) => {
            transaction.commit().await.map_err(failed("save the claim"))?;
            Ok(created)
        }
        Err(error) => {
            // Nothing was written. A failed rollback leaves nothing either: the connection ends.
            drop(transaction.rollback().await);
            Err(error)
        }
    }
}

/// The statements of the claim, inside its transaction, in the order of the module documentation:
/// the lock and the checks, the writes, then the session and the event.
///
/// Each statement is in a function of its own, and each part too, so that each frame stays below
/// the gate's limit: the future of one statement is some hundreds of bytes.
async fn claim_in(transaction: &mut PgConnection, claim: &Claim) -> Result<Created, AccountError> {
    let setup_code = lock_and_check(transaction, claim).await?;
    let mut made = Box::pin(write_the_claim(transaction, claim, setup_code)).await?;
    let started = session::start(&mut *transaction, claim.account).await?;
    made.session = started.session.id;
    record_the_claim(transaction, claim, &made).await?;
    Ok(Created { session: started, organisation: made.organisation, person: made.person, account: claim.account })
}

/// Steps 1 and 2 of the claim: locks the setup code through the ticket, and checks that the ticket
/// is still valid and the install not claimed. Gives back the id of the setup code.
async fn lock_and_check(transaction: &mut PgConnection, claim: &Claim) -> Result<Uuid, AccountError> {
    wait_for_locks_at_most(transaction, LOCK_WAIT).await?;
    let Some(locked) = ticket::lock_the_code_of(&mut *transaction, &claim.token).await? else {
        let refusal = match facts_of(&mut *transaction, &claim.token).await? {
            // Valid a moment ago, and its code still open: the install was claimed meanwhile.
            Ok(_) => Refusal::AlreadyClaimed,
            Err(refusal) => refusal,
        };
        return Err(refusal.into());
    };
    if locked.id != claim.ticket {
        return Err(Fault::WrongTicket.into());
    }
    if is_claimed(&mut *transaction).await? {
        return Err(Refusal::AlreadyClaimed.into());
    }
    Ok(locked.setup_code)
}

/// Steps 3 and 4 of the claim: writes the organisation, the person, the account, the passkey and
/// the role, and marks the code `setup_code` used and the steps done. Gives back their ids.
async fn write_the_claim(
    transaction: &mut PgConnection,
    claim: &Claim,
    setup_code: Uuid,
) -> Result<Made, AccountError> {
    let (organisation, person) = write_the_people(transaction, claim).await?;
    let (passkey, role_grant) = write_the_proofs(transaction, claim, person).await?;
    use_the_code(transaction, setup_code, person).await?;
    mark_the_steps_done(transaction, person).await?;
    let algorithm = claim.passkey.algorithm();
    Ok(Made { setup_code, organisation, person, passkey, role_grant, session: Uuid::nil(), algorithm })
}

/// Writes the organisation, the person and the account of `claim`, and gives back the ids of the
/// first two.
async fn write_the_people(transaction: &mut PgConnection, claim: &Claim) -> Result<(Uuid, Uuid), DbError> {
    let organisation = write_the_organisation(transaction, claim.typed.organisation_name()).await?;
    let person = write_the_person(transaction, organisation, &claim.typed).await?;
    write_the_account(transaction, claim.account, person).await?;
    Ok((organisation, person))
}

/// Writes the passkey of `claim` and grants its person `person` the role `org_admin`, and gives
/// back the ids of the passkey and of the grant.
async fn write_the_proofs(
    transaction: &mut PgConnection,
    claim: &Claim,
    person: Uuid,
) -> Result<(Uuid, Uuid), AccountError> {
    let passkey = write_the_passkey(transaction, claim.account, &claim.passkey).await?;
    let role_grant = grant_org_admin(transaction, person).await?;
    Ok((passkey, role_grant))
}

/// The ids that a claim made, for its event. `session` is set once the session has started.
struct Made {
    setup_code: Uuid,
    organisation: Uuid,
    person: Uuid,
    passkey: Uuid,
    role_grant: Uuid,
    session: Uuid,
    algorithm: i64,
}

/// Writes the organisation of the name `name`, and gives back its id.
async fn write_the_organisation(transaction: &mut PgConnection, name: &str) -> Result<Uuid, DbError> {
    sqlx::query_scalar("INSERT INTO organisation (name) VALUES ($1) RETURNING id")
        .bind(name)
        .fetch_one(transaction)
        .await
        .map_err(failed("write the organisation"))
}

/// Writes the person of `typed` in the organisation `organisation`, and gives back the person's id.
async fn write_the_person(transaction: &mut PgConnection, organisation: Uuid, typed: &Typed) -> Result<Uuid, DbError> {
    sqlx::query_scalar("INSERT INTO person (organisation_id, name, email) VALUES ($1, $2, $3) RETURNING id")
        .bind(organisation)
        .bind(typed.name())
        .bind(typed.email())
        .fetch_one(transaction)
        .await
        .map_err(failed("write the person"))
}

/// Writes the account `account` of the person `person`, with the emergency mark.
async fn write_the_account(transaction: &mut PgConnection, account: Uuid, person: Uuid) -> Result<(), DbError> {
    sqlx::query("INSERT INTO account (id, person_id, emergency) VALUES ($1, $2, true)")
        .bind(account)
        .bind(person)
        .execute(transaction)
        .await
        .map(drop)
        .map_err(failed("write the account"))
}

/// Writes the passkey `passkey` of the account `account`, and gives back its id.
async fn write_the_passkey(
    transaction: &mut PgConnection,
    account: Uuid,
    passkey: &NewPasskey,
) -> Result<Uuid, AccountError> {
    let stored = passkey.stored();
    let id = sqlx::query_scalar(
        "INSERT INTO passkey (account_id, credential_id, credential) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(account)
    .bind(passkey.credential_id())
    .bind(Json(stored))
    .fetch_one(transaction)
    .await
    .map_err(failed("write the passkey"))?;
    Ok(id)
}

/// Grants the person `person` the role `org_admin`, as the one grant of the claim, and gives back
/// the grant's id.
async fn grant_org_admin(transaction: &mut PgConnection, person: Uuid) -> Result<Uuid, DbError> {
    sqlx::query_scalar("INSERT INTO role_grant (person_id, role, granted_by) VALUES ($1, $2, NULL) RETURNING id")
        .bind(person)
        .bind(PersonRole::OrgAdmin.name())
        .fetch_one(transaction)
        .await
        .map_err(failed("grant the role org_admin"))
}

/// Marks the setup code `code` used by the person `person`. The database writes the time, and
/// refuses a code that has expired by then.
async fn use_the_code(transaction: &mut PgConnection, code: Uuid, person: Uuid) -> Result<(), DbError> {
    sqlx::query("UPDATE setup_code SET used_by = $2 WHERE id = $1")
        .bind(code)
        .bind(person)
        .execute(transaction)
        .await
        .map(drop)
        .map_err(failed("mark the setup code used"))
}

/// Marks every step of [`Step::ALL`] done by the person `person`.
async fn mark_the_steps_done(transaction: &mut PgConnection, person: Uuid) -> Result<(), DbError> {
    let steps: Vec<&str> = Step::ALL.iter().map(|step| step.name()).collect();
    sqlx::query(
        "INSERT INTO setup_step (step, state, changed_by) SELECT step, 'done', $2 FROM unnest($1::text[]) AS step",
    )
    .bind(steps)
    .bind(person)
    .execute(transaction)
    .await
    .map(drop)
    .map_err(failed("mark the steps of setup done"))
}

/// Records the event `install.claimed` of `claim`, with the ids of what it `made`.
async fn record_the_claim(transaction: &mut PgConnection, claim: &Claim, made: &Made) -> Result<(), DbError> {
    let details = Details::new()
        .fact(SETUP_CODE, Value::Id(made.setup_code))
        .fact(CLAIM_TICKET, Value::Id(claim.ticket))
        .fact(ORGANISATION, Value::Id(made.organisation))
        .fact(PASSKEY, Value::Id(made.passkey))
        .fact(ROLE_GRANT, Value::Id(made.role_grant))
        .fact(ROLE, Value::Word(ORG_ADMIN))
        .fact(SESSION, Value::Id(made.session))
        .fact(ALGORITHM, Value::Number(made.algorithm))
        .fact(EMERGENCY, Value::Flag(true))
        .fact(BACKUP_ELIGIBLE, Value::Flag(claim.passkey.backup_eligible()))
        .fact(BACKED_UP, Value::Flag(claim.passkey.backed_up()));
    let person = Caller::Person { id: made.person, acting_as: None };
    let event = Event::new(Action::InstallClaimed, Origin::Api { request_id: claim.request_id, caller: person })
        .on(Target::new(TargetKind::Account, claim.account))
        .with_details(details)
        .flag();
    audit::record(transaction, &event).await.map(drop)
}

#[cfg(test)]
mod tests {
    use sqlx::types::Uuid;

    use super::{LONGEST_EMAIL, LONGEST_NAME, Refusal, Typed, account_of, plain_name, work_email};
    use crate::error::ApiError;
    use crate::passkey::Refused;

    #[test]
    fn a_plain_name_loses_its_white_space_at_the_ends_and_keeps_the_rest() {
        assert_eq!(plain_name("  Ada Byron\u{3000}"), Some("Ada Byron"));
        assert_eq!(plain_name("Zoë\u{200d}Ng"), Some("Zoë\u{200d}Ng"));
        assert_eq!(plain_name(&"é".repeat(LONGEST_NAME)).map(str::len), Some(2 * LONGEST_NAME));
    }

    #[test]
    fn a_name_that_is_empty_too_long_or_holds_a_hidden_character_is_refused() {
        let long = "a".repeat(LONGEST_NAME + 1);
        for typed in [
            "",
            " \t ",
            "\u{a0}",
            long.as_str(),
            "Ada\nByron",
            "Ada\0",
            "Ada\u{202e}nyB",
            "Ada\u{2028}Byron",
            "a\u{9f}",
        ] {
            assert_eq!(plain_name(typed), None, "{typed:?}");
        }
    }

    #[test]
    fn a_work_email_has_one_at_a_dot_after_it_and_no_empty_labels() {
        assert_eq!(work_email(" ada@northwind.example "), Some("ada@northwind.example"));
        assert_eq!(
            work_email("Ada.Byron+setup@mail.northwind.example"),
            Some("Ada.Byron+setup@mail.northwind.example")
        );
        assert_eq!(work_email("zoë@exämple.com"), Some("zoë@exämple.com"));
        let longest = format!("{}@example.com", "a".repeat(LONGEST_EMAIL - "@example.com".len()));
        assert_eq!(work_email(&longest), Some(longest.as_str()));
        let too_long = format!("a{longest}");
        for typed in [
            "",
            "ada",
            "@example.com",
            "ada@",
            "ada@localhost",
            "ada@@example.com",
            "ada@example@example.com",
            "ada byron@example.com",
            "ada@example..com",
            ".ada@example.com",
            "ada.@example.com",
            "ada@.example.com",
            "ada@example.com.",
            "ada\u{a0}x@example.com",
            "ada\u{202e}@example.com",
            "ada\0@example.com",
            too_long.as_str(),
        ] {
            assert_eq!(work_email(typed), None, "{typed:?}");
        }
    }

    #[test]
    fn the_fields_are_checked_in_the_order_of_the_form_and_hidden_from_debug() {
        assert_eq!(Typed::read("", "", ""), Err(Refusal::Name));
        assert_eq!(Typed::read("Ada", "", ""), Err(Refusal::Email));
        assert_eq!(Typed::read("Ada", "ada@example.com", "\n"), Err(Refusal::OrganisationName));
        let typed = Typed::read(" Ada ", "ada@example.com", "Northwind Freight").unwrap();
        assert_eq!(
            (typed.name(), typed.email(), typed.organisation_name()),
            ("Ada", "ada@example.com", "Northwind Freight")
        );
        assert_eq!(format!("{typed:?}"), "Typed(hidden)");
    }

    #[test]
    fn the_account_of_a_setup_code_is_fixed_of_version_8_and_not_the_code() {
        let code = Uuid::from_u128(0x0123_4567_89ab_4def_8123_4567_89ab_cdef);
        let account = account_of(code);
        assert_eq!(account_of(code), account);
        assert_ne!(account, code);
        assert_ne!(account_of(Uuid::from_u128(1)), account);
        assert_eq!(account.get_version_num(), 8);
        assert_eq!(account.get_variant(), sqlx::types::uuid::Variant::RFC4122);
    }

    #[test]
    fn each_refusal_has_its_error_code() {
        let pairs = [
            (Refusal::NoTicket, ApiError::ClaimTicketExpired),
            (Refusal::CodeClosed, ApiError::SetupCodeExpired),
            (Refusal::AlreadyClaimed, ApiError::AlreadyClaimed),
            (Refusal::ClaimedByYou, ApiError::ClaimedByYou),
            (Refusal::Name, ApiError::NameMalformed),
            (Refusal::Email, ApiError::EmailMalformed),
            (Refusal::OrganisationName, ApiError::OrganisationNameMalformed),
            (Refusal::NoOptions, ApiError::PasskeyExpired),
            (Refusal::Passkey(Refused::Challenge), ApiError::PasskeyRefused),
            (Refusal::Passkey(Refused::Origin), ApiError::PasskeyRefused),
            (Refusal::Passkey(Refused::NotDiscoverable), ApiError::PasskeyNotDiscoverable),
            (Refusal::Busy, ApiError::PasskeyBusy),
        ];
        for (refusal, error) in pairs {
            assert_eq!(refusal.api_error(), error, "{refusal:?}");
        }
    }
}
