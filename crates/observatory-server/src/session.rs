//! Sessions: a browser that is signed in, and the cookie that carries its token.
//!
//! # Who calls what
//!
//! | Step | Calls | And sends |
//! |---|---|---|
//! | D1, the claim | [`start`], in the claim's transaction | [`SessionCookie::set`], after the commit |
//! | D2, a sign-in | [`end`] of the browser's earlier session, if it sends one, then [`start`], in the sign-in's transaction ([`crate::sign_in`]) | [`SessionCookie::set`], after the commit |
//! | D2, a route that acts for the person: `GET /api/v1/me` | [`use_live`], on the pool: see "A use" | — |
//! | D2, a sign-out | [`end`], in the sign-out's transaction | [`SessionCookie::clear`], also when no session was ended |
//! | D3, the emergency sign-in | [`start`], only after both proofs: the passkey and, while single sign-on works, a recovery code. A session after the passkey alone would defeat the rule | [`SessionCookie::set`] |
//! | D4, a reset | [`end_all_of`], in the reset's transaction | — |
//!
//! None of these functions records an audit event: the claim's, the sign-in's, the sign-out's and
//! the reset's own events record the act, in the same transaction.
//!
//! A session's token never changes. A new sign-in starts a new session with a new token, and that
//! is the only time a browser gets a new one. A session is never rotated at a use: a new session
//! gets 7 new days, so rotating at each use would keep a person signed in past the 7-day limit
//! without ever signing in again.
//!
//! # The token
//!
//! A session's token is 32 random bytes from the operating system's random source, as a claim
//! ticket's is. The browser holds it in the cookie [`SessionCookie`], written in base64 for URLs
//! without padding, 43 characters. The database holds only its SHA-256 digest
//! (`session.token_hash`). A [`Token`] never shows itself by accident: its `Debug` form hides it,
//! and its 32 bytes are wiped from memory when it is dropped (`crate::cookie` says what that does
//! not cover). It has no `==`; two tokens are told apart by their digests. It is a type of its
//! own, so a claim ticket's token cannot be given where a session's is asked for.
//!
//! # When a session ends
//!
//! The database gives a session its start and its end. A session ends at `expires_at`, 168 hours
//! (7 days) after it started, and after 12 hours without use, counted from `last_used_at`. The
//! trigger `session_use` refuses to use a session that has ended, and writes the time of each use
//! itself: since migration 5 the later of the time it had and `now()`, so a use in a transaction
//! that began before another use never moves the time back.
//!
//! [`find_live`] and [`use_live`] ask for a session that has not ended, with the same two
//! conditions as the trigger: `expires_at > now()` and `last_used_at > now() - interval '12
//! hours'`. So a session that the trigger would refuse is never found, and [`use_live`] changes no
//! row of an ended session: it finds none, and the trigger has nothing to refuse.
//!
//! # A use
//!
//! [`use_live`] marks a use: the session lasts another 12 hours, never beyond its 7 days.
//! [`find_live`] only reads, and changes nothing. A route that acts for the person, as the routes
//! of step D2 and later will, uses the session. Reading where setup stands (`GET /api/v1/setup`,
//! step E1) does not: the app asks it by itself, when its page loads, when its tab is shown again
//! and when the computer wakes, so as a use it would keep a session alive for 7 days in a tab that
//! nobody touches.
//!
//! A use changes the session's row, so it holds the row's lock until its transaction ends, and
//! another use of the same session waits until then. So a route calls [`use_live`] on the pool,
//! where the statement is a transaction of its own and the lock lasts that one statement, and not
//! inside a longer transaction of the request: there every other request of the same browser
//! would wait for the whole request.
//!
//! # The cookie
//!
//! The cookie is `__Host-observatory-session` on https and `observatory-session` on http. Its
//! `Max-Age` is the seconds until the session's 7 days end, 604,800 when it starts. It is not
//! written again at a use: the 12 hours without use are kept by the server, not by the browser.
//! Its other attributes are those of the claim ticket's cookie, which `crate::cookie` gives with
//! their reasons: `Path=/`, `HttpOnly`, `SameSite=Strict`, no `Domain`, and `Secure` when the
//! public address is https. [`SessionCookie::clear`] makes the browser drop it.
//!
//! On the local trial at `http://localhost` the cookie is not kept apart by port: every other
//! server on `localhost` receives it and can overwrite it. `crate::cookie` lists the limits of the
//! local trial.

use std::fmt;

use axum::http::{HeaderMap, HeaderValue};
use sqlx::postgres::PgExecutor;
use sqlx::types::Uuid;
use zeroize::ZeroizeOnDrop;

use crate::cookie::{self, Secret};
use crate::db::DbError;

/// The secret of a session, which the browser holds.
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

    /// The SHA-256 digest of the token's bytes, which the database holds.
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

/// The cookie that carries a session's token. The module documentation gives its attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionCookie {
    secure: bool,
}

impl SessionCookie {
    /// The name of the cookie when the public address is https.
    pub const SECURE_NAME: &'static str = "__Host-observatory-session";

    /// The name of the cookie when the public address is http, as the local trial's is.
    pub const PLAIN_NAME: &'static str = "observatory-session";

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

    /// The value of the `set-cookie` header that gives the browser `token` for `seconds`: those of
    /// [`Started`].
    #[must_use]
    pub fn set(self, token: &Token, seconds: u32) -> HeaderValue {
        cookie::set(self.name(), &token.0, seconds, self.secure)
    }

    /// The value of the `set-cookie` header that makes the browser drop the cookie, as a sign-out
    /// sends it: the same name and attributes, no value, and `Max-Age=0`.
    #[must_use]
    pub fn clear(self) -> HeaderValue {
        cookie::clear(self.name(), self.secure)
    }

    /// The token of the first cookie of this name in the `cookie` headers of a request that has
    /// the form of a token. A cookie of this name with another value is passed over, and so is a
    /// cookie of the other name: on https the name without `__Host-`, which any page of the same
    /// name on http could have set. A byte that is not ASCII in another cookie hides nothing
    /// (`crate::cookie`).
    #[must_use]
    pub fn token_in(self, headers: &HeaderMap) -> Option<Token> {
        cookie::find(headers, self.name()).map(Token)
    }
}

/// A session, as the database holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Session {
    /// The session's id.
    pub id: Uuid,
    /// The id of the account that is signed in.
    pub account: Uuid,
}

/// A session that was just started, with its token.
#[derive(Debug)]
#[non_exhaustive]
pub struct Started {
    /// The session.
    pub session: Session,
    /// Its token, for the cookie.
    pub token: Token,
    /// How many seconds it lasts at most, as the database gave it: 604,800, 7 days.
    pub seconds: u32,
}

/// Starts a session for the account `account`, in the transaction of `executor`. The database gives
/// it its start and its end, 7 days on.
///
/// The caller gives the browser the cookie: `SessionCookie::set(&started.token, started.seconds)`.
/// It records no audit event; the caller records its act. The module documentation says which
/// steps call it, and when D3 may.
///
/// # Errors
///
/// Fails when the system gives no random bytes, or when the statement fails, as when no account
/// has the id.
pub async fn start<'c>(executor: impl PgExecutor<'c>, account: Uuid) -> Result<Started, DbError> {
    let token = Token::make().map_err(DbError::Random)?;
    let (id, seconds): (Uuid, i32) = sqlx::query_as(
        "INSERT INTO session (account_id, token_hash) VALUES ($1, $2)
         RETURNING id, extract(epoch FROM expires_at - started_at)::integer",
    )
    .bind(account)
    .bind(token.digest().as_slice())
    .fetch_one(executor)
    .await
    .map_err(|source| DbError::Statement { task: "start a session", source })?;
    let seconds = u32::try_from(seconds).unwrap_or(0);
    Ok(Started { session: Session { id, account }, token, seconds })
}

/// The condition of a session whose token's digest is the statement's parameter `$token` and that
/// has not ended: the negation of the trigger `session_use`'s, word for word. [`find_live`],
/// [`use_live`] and the one statement of [`crate::setup::state`] share it.
macro_rules! live_session {
    ($token:literal) => {
        concat!("token_hash = ", $token, " AND expires_at > now() AND last_used_at > now() - interval '12 hours'")
    };
}
pub(crate) use live_session;

/// The statement of [`find_live`].
const FIND_LIVE: &str = concat!("SELECT id, account_id FROM session WHERE ", live_session!("$1"));

/// The statement of [`use_live`].
const USE_LIVE: &str =
    concat!("UPDATE session SET last_used_at = now() WHERE ", live_session!("$1"), " RETURNING id, account_id");

/// The session of `token`, when it has not ended. It only reads: it is no use of the session.
///
/// # Errors
///
/// Fails when the statement fails.
pub async fn find_live<'c>(executor: impl PgExecutor<'c>, token: &Token) -> Result<Option<Session>, DbError> {
    sqlx::query_as(FIND_LIVE)
        .bind(token.digest().as_slice())
        .fetch_optional(executor)
        .await
        .map(|found: Option<(Uuid, Uuid)>| found.map(|(id, account)| Session { id, account }))
        .map_err(|source| DbError::Statement { task: "find a session", source })
}

/// The session of `token`, when it has not ended, after it was used: it lasts 12 more hours from
/// now, never beyond its 7 days. A session that has ended is not found, and no row changes.
///
/// It holds the lock of the session's row until the transaction of `executor` ends, and another
/// use of the same session waits until then. So call it on the pool, where it is a transaction of
/// its own, and not inside a request's longer transaction.
///
/// # Errors
///
/// Fails when the statement fails.
pub async fn use_live<'c>(executor: impl PgExecutor<'c>, token: &Token) -> Result<Option<Session>, DbError> {
    sqlx::query_as(USE_LIVE)
        .bind(token.digest().as_slice())
        .fetch_optional(executor)
        .await
        .map(|found: Option<(Uuid, Uuid)>| found.map(|(id, account)| Session { id, account }))
        .map_err(|source| DbError::Statement { task: "use a session", source })
}

/// Ends the session of `token`, as a sign-out does.
///
/// It removes the session's row, whether or not the session had ended already, and gives back the
/// session it removed, if there was one, so that the caller can record whose it was. The caller
/// sends [`SessionCookie::clear`] either way.
///
/// # Errors
///
/// Fails when the statement fails.
pub async fn end<'c>(executor: impl PgExecutor<'c>, token: &Token) -> Result<Option<Session>, DbError> {
    sqlx::query_as("DELETE FROM session WHERE token_hash = $1 RETURNING id, account_id")
        .bind(token.digest().as_slice())
        .fetch_optional(executor)
        .await
        .map(|found: Option<(Uuid, Uuid)>| found.map(|(id, account)| Session { id, account }))
        .map_err(|source| DbError::Statement { task: "end a session", source })
}

/// Ends every session of the account `account`, as a reset does: removes their rows, whether or
/// not they had ended. Gives back how many it removed.
///
/// # Errors
///
/// Fails when the statement fails.
pub async fn end_all_of<'c>(executor: impl PgExecutor<'c>, account: Uuid) -> Result<u64, DbError> {
    sqlx::query("DELETE FROM session WHERE account_id = $1")
        .bind(account)
        .execute(executor)
        .await
        .map(|done| done.rows_affected())
        .map_err(|source| DbError::Statement { task: "end the sessions of an account", source })
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use axum::http::header::COOKIE;
    use axum::http::{HeaderMap, HeaderValue};

    use super::{FIND_LIVE, SessionCookie, Token, USE_LIVE};
    use crate::setup::ticket;
    use crate::sign_in::SignInCookie;

    /// Compiles only for a type that is wiped from memory when it is dropped.
    const fn is_wiped_on_drop<T: zeroize::ZeroizeOnDrop>() {}

    /// The digest of the token, if any: how a test tells two tokens apart.
    fn digest_of(token: Option<Token>) -> Option<[u8; 32]> {
        token.map(|token| token.digest())
    }

    #[test]
    fn a_token_is_43_characters_in_the_cookie_reads_back_and_hides_itself() {
        let token = Token::make().unwrap();
        let value = token.cookie_value();
        assert_eq!(value.len(), 43);
        assert_eq!(digest_of(Token::from_cookie_value(&value)), Some(token.digest()));
        assert_ne!(Token::make().unwrap().digest(), token.digest());
        assert_eq!(format!("{token:?}"), "Token(hidden)");
        assert!(Token::from_cookie_value("x").is_none());
        is_wiped_on_drop::<Token>();
    }

    #[test]
    fn the_cookie_has_its_attributes_and_the_secure_one_its_prefix() {
        let token = Token::make().unwrap();
        let value = token.cookie_value();
        assert_eq!(
            SessionCookie::new(true).set(&token, 604_800),
            HeaderValue::from_str(&format!(
                "__Host-observatory-session={value}; Max-Age=604800; Path=/; HttpOnly; SameSite=Strict; Secure"
            ))
            .unwrap()
        );
        assert_eq!(
            SessionCookie::new(false).set(&token, 604_800),
            HeaderValue::from_str(&format!(
                "observatory-session={value}; Max-Age=604800; Path=/; HttpOnly; SameSite=Strict"
            ))
            .unwrap()
        );
    }

    #[test]
    fn the_cleared_cookie_has_the_same_name_and_attributes_and_no_time_left() {
        assert_eq!(
            SessionCookie::new(true).clear(),
            HeaderValue::from_static(
                "__Host-observatory-session=; Max-Age=0; Path=/; HttpOnly; SameSite=Strict; Secure"
            )
        );
        assert_eq!(
            SessionCookie::new(false).clear(),
            HeaderValue::from_static("observatory-session=; Max-Age=0; Path=/; HttpOnly; SameSite=Strict")
        );
    }

    #[test]
    fn the_token_is_found_by_the_cookie_s_own_name_only() {
        let token = Token::make().unwrap();
        let value = token.cookie_value();
        let mut headers = HeaderMap::new();
        headers.append(
            COOKIE,
            HeaderValue::from_str(&format!("observatory-claim={value}; __Host-observatory-claim={value}")).unwrap(),
        );
        // The claim ticket's cookies are not the session's, whatever they hold.
        assert!(SessionCookie::new(true).token_in(&headers).is_none());
        assert!(SessionCookie::new(false).token_in(&headers).is_none());
        headers.append(COOKIE, HeaderValue::from_str(&format!("observatory-session={value}")).unwrap());
        assert_eq!(digest_of(SessionCookie::new(false).token_in(&headers)), Some(token.digest()));
        // On https only the name with the prefix counts.
        assert!(SessionCookie::new(true).token_in(&headers).is_none());
        headers.append(COOKIE, HeaderValue::from_str(&format!("__Host-observatory-session={value}")).unwrap());
        assert_eq!(digest_of(SessionCookie::new(true).token_in(&headers)), Some(token.digest()));
    }

    #[test]
    fn the_session_s_cookie_the_claim_s_and_the_sign_in_s_have_names_of_their_own() {
        let names = [
            SessionCookie::SECURE_NAME,
            SessionCookie::PLAIN_NAME,
            ticket::ClaimCookie::SECURE_NAME,
            ticket::ClaimCookie::PLAIN_NAME,
            SignInCookie::SECURE_NAME,
            SignInCookie::PLAIN_NAME,
        ];
        for (at, name) in names.iter().enumerate() {
            assert_eq!(names.iter().filter(|other| *other == name).count(), 1, "{at}: {name}");
        }
    }

    /// The trigger refuses a use when `OLD.expires_at <= now() OR OLD.last_used_at <= now() -
    /// interval '12 hours'`. Every migration that writes the trigger's function must keep that
    /// condition, and the condition of a live session must be its negation, word for word; the
    /// database tests hold the two to each other at the very edge of each. The last migration that
    /// writes the function is the one in force: since migration 5 a use never moves the time back.
    #[test]
    fn a_live_session_is_the_negation_of_the_ended_one_in_every_migration_that_writes_the_trigger() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("migrations");
        let mut files: Vec<_> = std::fs::read_dir(&folder).unwrap().map(|entry| entry.unwrap().path()).collect();
        files.sort();
        let ended = "IF OLD.expires_at <= now() OR OLD.last_used_at <= now() - interval '12 hours' THEN";
        let mut writers = Vec::new();
        for file in &files {
            let text = std::fs::read_to_string(file).unwrap();
            if text.contains("FUNCTION session_use()") {
                assert!(
                    text.contains(ended),
                    "{} changed the trigger session_use: change LIVE with it",
                    file.display()
                );
                writers.push((file.file_name().unwrap().to_string_lossy().into_owned(), text));
            }
        }
        let names: Vec<&str> = writers.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["0001_install_and_claim.sql", "0005_session_use_moves_forward.sql"]);
        let (_, in_force) = writers.last().unwrap();
        assert!(in_force.contains("NEW.last_used_at := greatest(OLD.last_used_at, now());"), "{in_force}");
        let live = "token_hash = $1 AND expires_at > now() AND last_used_at > now() - interval '12 hours'";
        assert!(FIND_LIVE.ends_with(live), "{FIND_LIVE}");
        assert!(USE_LIVE.contains(live), "{USE_LIVE}");
    }
}
