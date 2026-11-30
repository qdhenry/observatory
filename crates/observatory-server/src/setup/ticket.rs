//! The claim ticket: what a browser gets for a correct setup code, and the cookie that carries it.
//!
//! A ticket is 32 random bytes from the operating system's random source, its token. The browser
//! holds the token in the cookie [`ClaimCookie`], written in base64 for URLs without padding, 43
//! characters. The database holds only the token's SHA-256 digest (`claim_ticket.token_hash`),
//! and gives the ticket its time and its 30 minutes. A [`Token`] never shows itself by accident:
//! its `Debug` form hides it.
//!
//! # A valid ticket
//!
//! A ticket is valid while it has not expired and its setup code is still open and has not
//! expired. A ticket of a code that was replaced, cancelled or used claims nothing. Step E1 asks
//! [`find_valid`] for the browser's ticket. Step D1, which makes the first account, locks the
//! ticket's code with [`lock_the_code_of`] inside its own transaction, and marks the code used in
//! that same transaction. Two claims at the same moment then wait for each other on the lock of
//! the code, and the second finds no open code: exactly one claim makes an account.
//!
//! # The cookie
//!
//! | Attribute | Value | Why |
//! |---|---|---|
//! | Name | `__Host-observatory-claim` on https, `observatory-claim` on http | The prefix `__Host-` makes the browser take the cookie only from an https page of this very host, with `Path=/` and no `Domain`, so no other site or subdomain can set it in its place. It needs `Secure`, so the local trial on `http://localhost` uses the name without it |
//! | `Max-Age` | The seconds the ticket has left: 1800 | The browser drops the cookie when the ticket has expired |
//! | `Path` | `/` | `__Host-` requires it. The server reads the cookie only on the routes of setup |
//! | `HttpOnly` | Yes | No script of the page can read the token |
//! | `SameSite` | `Strict` | The browser sends the cookie only with requests that this site itself starts |
//! | `Secure` | When the public address is https | The browser sends the cookie over https only. The local trial runs on `http://localhost`, where a browser may refuse a `Secure` cookie |
//! | `Domain` | None | The cookie belongs to this host alone |

use std::fmt;

use axum::http::header::COOKIE;
use axum::http::{HeaderMap, HeaderValue};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use sha2::{Digest, Sha256};
use sqlx::postgres::PgExecutor;
use sqlx::types::Uuid;
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::db::DbError;

/// How many random bytes a token has.
pub const TOKEN_BYTES: usize = 32;

/// How many characters a token has in the cookie.
pub const TOKEN_CHARACTERS: usize = 43;

/// The secret of a claim ticket, which the browser holds. Its `Debug` form hides it.
#[derive(Clone, PartialEq, Eq)]
pub struct Token([u8; TOKEN_BYTES]);

impl Token {
    /// A new token from the operating system's random source.
    ///
    /// # Errors
    ///
    /// Fails when the system gives no random bytes.
    pub fn make() -> Result<Self, getrandom::Error> {
        let mut bytes = [0_u8; TOKEN_BYTES];
        getrandom::fill(&mut bytes)?;
        Ok(Self(bytes))
    }

    /// The token as the cookie holds it: base64 for URLs, without padding.
    #[must_use]
    pub fn cookie_value(&self) -> String {
        URL_SAFE_NO_PAD.encode(self.0)
    }

    /// The token of a cookie's value, when the value has the form that [`Token::cookie_value`]
    /// writes.
    #[must_use]
    pub fn from_cookie_value(value: &str) -> Option<Self> {
        if value.len() != TOKEN_CHARACTERS {
            return None;
        }
        let mut bytes = URL_SAFE_NO_PAD.decode(value).ok()?;
        let token = <[u8; TOKEN_BYTES]>::try_from(bytes.as_slice()).ok().map(Self);
        bytes.zeroize();
        token
    }

    /// The SHA-256 digest of the token's bytes, which the database holds.
    #[must_use]
    pub fn digest(&self) -> [u8; 32] {
        Sha256::digest(self.0).into()
    }
}

impl Drop for Token {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

impl ZeroizeOnDrop for Token {}

impl fmt::Debug for Token {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Token(hidden)")
    }
}

/// The cookie that carries a claim ticket's token. The module documentation gives its attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClaimCookie {
    secure: bool,
}

impl ClaimCookie {
    /// The name of the cookie when the public address is https.
    pub const SECURE_NAME: &'static str = "__Host-observatory-claim";

    /// The name of the cookie when the public address is http, as the local trial's is.
    pub const PLAIN_NAME: &'static str = "observatory-claim";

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
        let secure = if self.secure { "; Secure" } else { "" };
        let text = format!(
            "{}={}; Max-Age={seconds}; Path=/; HttpOnly; SameSite=Strict{secure}",
            self.name(),
            token.cookie_value()
        );
        // The text has only ASCII letters, digits and `-_=;/ ` in it, which a header value takes.
        HeaderValue::from_str(&text).unwrap_or_else(|_| HeaderValue::from_static(""))
    }

    /// The token of the first cookie of this name in the `cookie` headers of a request that has
    /// the form of a token. A cookie of this name with another value is passed over.
    #[must_use]
    pub fn token_in(self, headers: &HeaderMap) -> Option<Token> {
        headers
            .get_all(COOKIE)
            .iter()
            .filter_map(|header| header.to_str().ok())
            .flat_map(|cookies| cookies.split(';'))
            .filter_map(|cookie| cookie.trim().split_once('='))
            .filter(|(name, _)| *name == self.name())
            .find_map(|(_, value)| Token::from_cookie_value(value))
    }
}

/// A claim ticket as the database holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Ticket {
    /// The ticket's id.
    pub id: Uuid,
    /// The id of the setup code that it was given for.
    pub setup_code: Uuid,
}

/// A ticket that was just written, with its token.
#[derive(Debug)]
#[non_exhaustive]
pub struct Issued {
    /// The ticket.
    pub ticket: Ticket,
    /// Its token, for the cookie.
    pub token: Token,
    /// How many seconds it lasts, as the database gave it: 1800.
    pub seconds: u32,
}

/// Writes a new ticket for the setup code `setup_code`. The database gives it its time and its
/// 30 minutes.
///
/// # Errors
///
/// Fails when the system gives no random bytes, or when the statement fails.
pub(crate) async fn issue<'c>(executor: impl PgExecutor<'c>, setup_code: Uuid) -> Result<Issued, DbError> {
    let token = Token::make().map_err(DbError::Random)?;
    let (id, seconds): (Uuid, i32) = sqlx::query_as(
        "INSERT INTO claim_ticket (setup_code_id, token_hash) VALUES ($1, $2)
         RETURNING id, extract(epoch FROM expires_at - made_at)::integer",
    )
    .bind(setup_code)
    .bind(token.digest().as_slice())
    .fetch_one(executor)
    .await
    .map_err(|source| DbError::Statement { task: "write a claim ticket", source })?;
    let seconds = u32::try_from(seconds).unwrap_or(0);
    Ok(Issued { ticket: Ticket { id, setup_code }, token, seconds })
}

/// The conditions of a valid ticket, which [`find_valid`] and [`lock_the_code_of`] share.
const VALID: &str = "FROM claim_ticket t JOIN setup_code c ON c.id = t.setup_code_id
     WHERE t.token_hash = $1 AND t.expires_at > now()
       AND c.used_at IS NULL AND c.cancelled_at IS NULL AND c.expires_at > now()";

/// The ticket of `token`, when it is valid: the module documentation says when that is.
///
/// # Errors
///
/// Fails when the statement fails.
pub async fn find_valid<'c>(executor: impl PgExecutor<'c>, token: &Token) -> Result<Option<Ticket>, DbError> {
    let statement = format!("SELECT t.id, t.setup_code_id {VALID}");
    sqlx::query_as(sqlx::AssertSqlSafe(statement))
        .bind(token.digest().as_slice())
        .fetch_optional(executor)
        .await
        .map(|found: Option<(Uuid, Uuid)>| found.map(|(id, setup_code)| Ticket { id, setup_code }))
        .map_err(|source| DbError::Statement { task: "find a claim ticket", source })
}

/// The ticket of `token`, when it is valid, after its setup code was locked (`FOR UPDATE`) in the
/// transaction of `executor`. Step D1 calls it at the start of the claim's transaction.
///
/// A second transaction that calls it for a ticket of the same code waits until the first ends.
/// When the first marked the code used, the second then finds no valid ticket.
///
/// # Errors
///
/// Fails when the statement fails.
pub async fn lock_the_code_of<'c>(executor: impl PgExecutor<'c>, token: &Token) -> Result<Option<Ticket>, DbError> {
    let statement = format!("SELECT t.id, t.setup_code_id {VALID} FOR UPDATE OF c");
    sqlx::query_as(sqlx::AssertSqlSafe(statement))
        .bind(token.digest().as_slice())
        .fetch_optional(executor)
        .await
        .map(|found: Option<(Uuid, Uuid)>| found.map(|(id, setup_code)| Ticket { id, setup_code }))
        .map_err(|source| DbError::Statement { task: "lock the setup code of a claim ticket", source })
}

#[cfg(test)]
mod tests {
    use axum::http::header::COOKIE;
    use axum::http::{HeaderMap, HeaderValue};

    use super::{ClaimCookie, TOKEN_CHARACTERS, Token};

    /// Compiles only for a type that is wiped from memory when it is dropped.
    const fn is_wiped_on_drop<T: zeroize::ZeroizeOnDrop>() {}

    #[test]
    fn a_token_is_43_characters_in_the_cookie_and_reads_back() {
        let token = Token::make().unwrap();
        let value = token.cookie_value();
        assert_eq!(value.len(), TOKEN_CHARACTERS);
        assert!(value.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_')), "{value}");
        assert_eq!(Token::from_cookie_value(&value), Some(token.clone()));
        assert_ne!(Token::make().unwrap(), token);
        assert_eq!(format!("{token:?}"), "Token(hidden)");
        is_wiped_on_drop::<Token>();
    }

    #[test]
    fn a_cookie_value_of_another_form_is_no_token() {
        let good = Token::make().unwrap().cookie_value();
        let long = format!("{good}A");
        let short = good.get(1..).unwrap_or_default().to_owned();
        let padded = format!("{short}=");
        for value in ["", "x", long.as_str(), short.as_str(), padded.as_str(), &"!".repeat(TOKEN_CHARACTERS)] {
            assert_eq!(Token::from_cookie_value(value), None, "{value}");
        }
    }

    #[test]
    fn the_cookie_has_its_attributes_and_the_secure_one_its_prefix() {
        let token = Token::make().unwrap();
        let value = token.cookie_value();
        assert_eq!(
            ClaimCookie::new(true).set(&token, 1800),
            HeaderValue::from_str(&format!(
                "__Host-observatory-claim={value}; Max-Age=1800; Path=/; HttpOnly; SameSite=Strict; Secure"
            ))
            .unwrap()
        );
        assert_eq!(
            ClaimCookie::new(false).set(&token, 1800),
            HeaderValue::from_str(&format!(
                "observatory-claim={value}; Max-Age=1800; Path=/; HttpOnly; SameSite=Strict"
            ))
            .unwrap()
        );
    }

    #[test]
    fn the_token_is_found_among_the_cookies_of_a_request_by_the_cookies_name() {
        let token = Token::make().unwrap();
        let value = token.cookie_value();
        let headers = |cookies: &[&str]| {
            let mut headers = HeaderMap::new();
            for cookie in cookies {
                headers.append(COOKIE, HeaderValue::from_str(cookie).unwrap());
            }
            headers
        };
        let (secure, plain) = (ClaimCookie::new(true), ClaimCookie::new(false));
        let both = headers(&[&format!("other=1; __Host-observatory-claim={value}; observatory-claim=nothing")]);
        assert_eq!(secure.token_in(&both), Some(token.clone()));
        assert_eq!(plain.token_in(&both), None);
        // In a second header, and after a cookie of the same name whose value is no token.
        let second = headers(&["a=b", &format!("observatory-claim=bad;observatory-claim={value}")]);
        assert_eq!(plain.token_in(&second), Some(token));
        assert_eq!(secure.token_in(&second), None);
        assert_eq!(plain.token_in(&HeaderMap::new()), None);
    }
}
