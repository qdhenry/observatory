//! Where setup stands, for the browser that asks: the answer of `GET /api/v1/setup` (step E1).
//!
//! Each step's completion is a fact in the database, not in the browser, so a person who closes
//! the browser at any step comes back to the same place. [`of_a_browser`] reads the facts, and
//! the browser's own two cookies:
//!
//! | # | The server finds | The answer ([`SetupState`]) | The app shows |
//! |---|---|---|---|
//! | 1 | Not claimed, and no valid claim ticket | `claimed` false, `claim_ticket` false | Step 1, the setup code |
//! | 2 | Not claimed, and a valid claim ticket (as [`crate::setup::ticket::find_valid`] finds one) | `claimed` false, `claim_ticket` true | Step 2, the account |
//! | 3 | Claimed, and no session that has not ended | `claimed` true, `signed_in` false | Sign-in |
//! | 4 | Claimed, and a session that has not ended (as [`crate::session::find_live`] finds one) | `claimed` true, `signed_in` true, the company's name and `next_step` | The next open step |
//!
//! # One moment's truth
//!
//! Every fact of the answer comes from one statement, `STATE`, and so from one snapshot of the
//! database. A claim that commits while the statement runs is in the answer wholly or not at all:
//! the answer is row 2 or row 3, never "not claimed, and no ticket" for a browser whose ticket was
//! valid until the claim used its code. Its conditions are the ones that the other functions use,
//! written once: "claimed" is [`crate::setup::is_claimed`]'s, so this route and
//! `GET /api/v1/status` never disagree about one moment; a valid ticket is
//! [`crate::setup::ticket::find_valid`]'s; a live session is [`crate::session::find_live`]'s. One
//! statement is also one round trip, where three statements were.
//!
//! # What the answer gives away
//!
//! Only what its row needs. Before the claim no session can exist: a session needs an account, and
//! the claim makes the first. After the claim a ticket can claim nothing any more. So the statement
//! says that a browser holds a ticket only before the claim, and that it is signed in only after
//! it: `claim_ticket` is true only in row 2, and `signed_in` only in row 4.
//!
//! The company's name is given to a browser that is signed in, and to no other: Q's decision of
//! 2026-11-29. A visitor, and a browser that holds a claim ticket, gets `null`, even when the
//! organisation exists. Anyone who can open the install's address may see the sign-in screen, and
//! the name is not theirs to read. The statement reads the name only for a signed-in browser.
//!
//! # The next step
//!
//! `next_step` is the first of [`Step::ALL`] that `setup_step` does not hold as done, and `null`
//! when every step that this server has is done. A server of phase 2 has two, the setup code and
//! the account, and the claim marks both done, so a browser that is signed in gets `null`: no step
//! of setup is open on this server. The app knows that setup goes on with the vault, which phase 3
//! builds; the server names no step that its database cannot record.
//!
//! # Reading is no use of the session
//!
//! The statement only reads: the session's last use does not move. The app asks this route by
//! itself, when its page loads and when it is shown again, so the route must not keep a session
//! alive.

use sqlx::PgConnection;

use crate::api::SetupState;
use crate::db::DbError;
use crate::session::{self, live_session};
use crate::setup::{claimed, ticket, ticket::valid_ticket};

/// A step of setup that the database knows, in the order of setup. The names are those of the rule
/// `setup_step_known_step`; a test holds the two lists to each other.
///
/// A later phase adds its steps here and to that rule in a new migration, in one change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Step {
    /// `setup_code`: step 1, the setup code. The claim marks it done.
    SetupCode,
    /// `account`: step 2, the first org admin's account. The claim marks it done.
    Account,
}

impl Step {
    /// Every step that the database knows, in the order of setup.
    pub const ALL: [Self; 2] = [Self::SetupCode, Self::Account];

    /// The step's name in `setup_step.step` and in the answer.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::SetupCode => "setup_code",
            Self::Account => "account",
        }
    }

    /// The step of the name `name`, when the database knows one of that name.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|step| step.name() == name)
    }
}

/// The one statement of [`of_a_browser`]. `$1` is the digest of the browser's claim ticket and
/// `$2` that of its session, each `NULL` when the browser has none: a `NULL` digest matches no
/// row. It gives whether the install is claimed, whether the browser holds a valid ticket, whether
/// it is signed in, and for a signed-in browser alone the company's name and the steps that are
/// done.
const STATE: &str = concat!(
    "WITH install AS (SELECT ",
    claimed!(),
    " AS claimed), ",
    "browser AS (SELECT claimed, ",
    "NOT claimed AND EXISTS (SELECT ",
    valid_ticket!("$1"),
    ") AS claim_ticket, ",
    "claimed AND EXISTS (SELECT FROM session WHERE ",
    live_session!("$2"),
    ") AS signed_in ",
    "FROM install) ",
    "SELECT claimed, claim_ticket, signed_in, ",
    "CASE WHEN signed_in THEN (SELECT name::text FROM organisation) END, ",
    "CASE WHEN signed_in THEN ARRAY(SELECT step FROM setup_step WHERE state = 'done') END ",
    "FROM browser"
);

/// What [`STATE`] gives: claimed, a valid ticket, signed in, the company's name and the steps that
/// are done.
type Facts = (bool, bool, bool, Option<String>, Option<Vec<String>>);

/// Where setup stands for a browser whose cookies hold the claim ticket `ticket` and the session
/// `session`, when it has them. The module documentation gives the rows of the answer.
///
/// It reads, in one statement on `connection`, and writes nothing: not even the use of the session.
///
/// # Errors
///
/// Fails when the statement fails.
pub async fn of_a_browser(
    connection: &mut PgConnection,
    ticket: Option<&ticket::Token>,
    session: Option<&session::Token>,
) -> Result<SetupState, DbError> {
    let ticket = ticket.map(ticket::Token::digest);
    let session = session.map(session::Token::digest);
    let (claimed, claim_ticket, signed_in, name, done): Facts = sqlx::query_as(STATE)
        .bind(ticket.as_ref().map(<[u8; 32]>::as_slice))
        .bind(session.as_ref().map(<[u8; 32]>::as_slice))
        .fetch_one(connection)
        .await
        .map_err(|source| DbError::Statement { task: "tell where setup stands", source })?;
    if !claimed {
        return Ok(SetupState::before_the_claim(claim_ticket));
    }
    if !signed_in {
        return Ok(SetupState::signed_out());
    }
    let done: Vec<Step> = done.unwrap_or_default().iter().filter_map(|name| Step::from_name(name)).collect();
    let next = Step::ALL.into_iter().find(|step| !done.contains(step));
    Ok(SetupState::signed_in(name, next.map(Step::name)))
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::{STATE, Step};

    /// The place of each step in setup. The match names every variant, so a step added to the type
    /// does not compile here until it has its place, and then the test below fails until it is in
    /// [`Step::ALL`] at that place.
    const fn place(step: Step) -> usize {
        match step {
            Step::SetupCode => 0,
            Step::Account => 1,
        }
    }

    #[test]
    fn every_step_is_in_the_list_once_at_its_place_and_reads_back_from_its_name() {
        for (at, step) in Step::ALL.into_iter().enumerate() {
            assert_eq!(place(step), at, "{step:?}");
            assert_eq!(Step::from_name(step.name()), Some(step));
        }
        let names: HashSet<&str> = Step::ALL.iter().map(|step| step.name()).collect();
        assert_eq!(names.len(), Step::ALL.len());
        for name in names {
            assert!(name.bytes().all(|byte| byte.is_ascii_lowercase() || byte == b'_'), "{name}");
        }
        for unknown in ["", "vault", "Setup_code", "setup_code "] {
            assert_eq!(Step::from_name(unknown), None, "{unknown}");
        }
    }

    #[test]
    fn the_statement_has_the_shared_conditions_and_reads_the_name_only_when_signed_in() {
        for part in [
            "OR EXISTS (SELECT FROM organisation)",
            "t.token_hash = $1 AND t.expires_at > now()",
            "token_hash = $2 AND expires_at > now() AND last_used_at > now() - interval '12 hours'",
            "CASE WHEN signed_in THEN (SELECT name::text FROM organisation) END",
        ] {
            assert!(STATE.contains(part), "{part}: {STATE}");
        }
    }
}
