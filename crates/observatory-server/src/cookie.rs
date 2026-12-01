//! What the server's cookies share: the claim ticket's ([`crate::setup::ticket::ClaimCookie`]), the
//! session's ([`crate::session::SessionCookie`]), and the one of a sign-in's options
//! ([`crate::sign_in::SignInCookie`]), which has the same attributes and carries no token but a
//! signed value ([`set_value`], [`find_value`]).
//!
//! # The token
//!
//! Each cookie carries a token: 32 random bytes from the operating system's random source, written
//! in base64 for URLs without padding, 43 characters. The database holds only the token's SHA-256
//! digest, never the token. A digest is enough, and no slow hash is needed: the token has 256
//! random bits, so nobody can find a token from its digest. A [`Secret`]'s `Debug` form hides it.
//!
//! A [`Secret`] has no `==`: a comparison that stops at the first byte that differs tells by its
//! time how much of a guess was right. The server never compares tokens: the database finds a row
//! by the digest. A test compares two tokens by their digests.
//!
//! # What is wiped from memory
//!
//! When a [`Secret`] is dropped, its own 32 bytes are overwritten with zeros, and so are the bytes
//! that [`Secret::from_cookie_value`] decoded before it copied them. Nothing else is wiped:
//!
//! - the bytes left where a value was moved from: a move copies the bytes, and the old place is
//!   not cleared;
//! - the text that [`Secret::cookie_value`] gives, and the header that [`set`] writes from it;
//! - the request's `cookie` header, which the HTTP library holds;
//! - the digest, which is no secret.
//!
//! # The attributes
//!
//! Every cookie has the same attributes. Only their names and what they carry differ.
//!
//! | Attribute | Value | Why |
//! |---|---|---|
//! | Name | With the prefix `__Host-` on https, without it on http | The prefix makes the browser take the cookie only from an https page of this very host, with `Path=/` and no `Domain`, so no other site or subdomain can set it in its place. It needs `Secure`, so the local trial on `http://localhost` uses the name without it |
//! | `Max-Age` | The seconds the token has left, as the database gave them; 0 to clear it | The browser drops the cookie when the token has expired |
//! | `Path` | `/` | `__Host-` requires it |
//! | `HttpOnly` | Yes | No script of the page can read the token |
//! | `SameSite` | `Strict` | The browser sends the cookie only with requests that this site itself starts. The app's requests are of the page itself, so they carry it |
//! | `Secure` | When the public address is https | The browser sends the cookie over https only. The local trial runs on `http://localhost`, where a browser may refuse a `Secure` cookie |
//! | `Domain` | None | The cookie belongs to this host alone |
//!
//! [`clear`] writes the same name and attributes with an empty value and `Max-Age=0`: a browser
//! drops a cookie only when the name, the path and the prefix's rules match the one it holds.
//!
//! # Reading a request's cookies
//!
//! [`find`] reads the bytes of each `cookie` header, not its text. A browser sends every cookie of
//! the host in one header, also those that other servers set: on https, every site under the same
//! registered domain may set a cookie for this host without the prefix, and on the local trial
//! every server on `localhost`. One of them may hold a byte that is not ASCII, such as a word in
//! UTF-8 or in Latin-1, and the header is then no text. So each part between two `;` is read on
//! its own: its ASCII white space trimmed, its name compared byte for byte, and its value handed on
//! only when it is ASCII.
//!
//! # Known limits of the local trial on `http://localhost`
//!
//! - A browser does not separate cookies by port. Every other server that this browser opens on
//!   `localhost`, at any port, receives the claim ticket's and the session's cookies, and can
//!   overwrite them with cookies of the same names, because the names have no `__Host-` prefix and
//!   no `Secure` there.
//! - The cookies go over http, unencrypted, on this machine's own network interface only.
//!
//! Neither limit holds on https, which every install but the local trial uses.

use std::fmt;

use axum::http::header::COOKIE;
use axum::http::{HeaderMap, HeaderValue};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use sha2::{Digest, Sha256};
use zeroize::{Zeroize, ZeroizeOnDrop};

/// How many random bytes a token has.
pub(crate) const TOKEN_BYTES: usize = 32;

/// How many characters a token has in its cookie.
pub(crate) const TOKEN_CHARACTERS: usize = 43;

/// The bytes of a token. Its `Debug` form hides them, and they are wiped when it is dropped: the
/// module documentation says what that covers. It has no `==`, for the reason the module
/// documentation gives.
#[derive(Clone)]
pub(crate) struct Secret([u8; TOKEN_BYTES]);

impl Secret {
    /// New bytes from the operating system's random source.
    pub(crate) fn make() -> Result<Self, getrandom::Error> {
        let mut bytes = [0_u8; TOKEN_BYTES];
        getrandom::fill(&mut bytes)?;
        Ok(Self(bytes))
    }

    /// The bytes as the cookie holds them: base64 for URLs, without padding.
    pub(crate) fn cookie_value(&self) -> String {
        URL_SAFE_NO_PAD.encode(self.0)
    }

    /// The bytes of a cookie's value, when the value has the form that [`Secret::cookie_value`]
    /// writes.
    pub(crate) fn from_cookie_value(value: &str) -> Option<Self> {
        if value.len() != TOKEN_CHARACTERS {
            return None;
        }
        let mut bytes = URL_SAFE_NO_PAD.decode(value).ok()?;
        let secret = <[u8; TOKEN_BYTES]>::try_from(bytes.as_slice()).ok().map(Self);
        bytes.zeroize();
        secret
    }

    /// The SHA-256 digest of the bytes, which the database holds.
    pub(crate) fn digest(&self) -> [u8; 32] {
        Sha256::digest(self.0).into()
    }
}

impl Drop for Secret {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

impl ZeroizeOnDrop for Secret {}

impl fmt::Debug for Secret {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("hidden")
    }
}

/// The value of the `set-cookie` header that gives the browser the cookie `name` with `secret`
/// for `seconds`, `Secure` when `secure` says so. The module documentation gives the attributes.
pub(crate) fn set(name: &str, secret: &Secret, seconds: u32, secure: bool) -> HeaderValue {
    header(name, &secret.cookie_value(), seconds, secure)
}

/// The value of the `set-cookie` header that makes the browser drop the cookie `name`: the same
/// name and attributes as [`set`] writes, an empty value, and `Max-Age=0`.
pub(crate) fn clear(name: &str, secure: bool) -> HeaderValue {
    header(name, "", 0, secure)
}

/// The value of the `set-cookie` header that gives the browser the cookie `name` with the text
/// `value` for `seconds`, with the attributes of [`set`]. `value` must be made of ASCII letters,
/// digits and `-_.` only, as base64 for URLs is: any other text gives an empty header.
pub(crate) fn set_value(name: &str, value: &str, seconds: u32, secure: bool) -> HeaderValue {
    let fits = value.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'));
    if fits { header(name, value, seconds, secure) } else { HeaderValue::from_static("") }
}

/// The `set-cookie` header of the cookie `name` with `value` for `seconds`.
fn header(name: &str, value: &str, seconds: u32, secure: bool) -> HeaderValue {
    let secure = if secure { "; Secure" } else { "" };
    let text = format!("{name}={value}; Max-Age={seconds}; Path=/; HttpOnly; SameSite=Strict{secure}");
    // The text has only ASCII letters, digits and `-_=;/ ` in it, which a header value takes.
    HeaderValue::from_str(&text).unwrap_or_else(|_| HeaderValue::from_static(""))
}

/// The bytes of the first cookie named `name` in the `cookie` headers of a request whose value has
/// the form of a token. A cookie of this name with another value is passed over, and so is every
/// cookie whose value is not ASCII. A byte that is not ASCII in another cookie hides nothing: the
/// module documentation says why.
pub(crate) fn find(headers: &HeaderMap, name: &str) -> Option<Secret> {
    find_value(headers, name, Secret::from_cookie_value)
}

/// What `read` makes of the first cookie named `name` in the `cookie` headers of a request whose
/// value it takes. A cookie of this name whose value `read` refuses is passed over, and so is every
/// cookie whose value is not ASCII, as [`find`] passes them over.
pub(crate) fn find_value<T>(headers: &HeaderMap, name: &str, read: impl Fn(&str) -> Option<T>) -> Option<T> {
    headers
        .get_all(COOKIE)
        .iter()
        .flat_map(|header| header.as_bytes().split(|byte| *byte == b';'))
        .filter_map(|cookie| name_and_value(cookie.trim_ascii()))
        .filter(|(found, _)| *found == name.as_bytes())
        .filter_map(|(_, value)| str::from_utf8(value).ok().filter(|value| value.is_ascii()))
        .find_map(read)
}

/// The name and the value of one cookie, split at its first `=`.
fn name_and_value(cookie: &[u8]) -> Option<(&[u8], &[u8])> {
    let at = cookie.iter().position(|byte| *byte == b'=')?;
    let (name, rest) = cookie.split_at(at);
    Some((name, rest.get(1..).unwrap_or_default()))
}

#[cfg(test)]
mod tests {
    use axum::http::header::COOKIE;
    use axum::http::{HeaderMap, HeaderValue};

    use super::{Secret, TOKEN_CHARACTERS, clear, find, set};

    /// Compiles only for a type that is wiped from memory when it is dropped.
    const fn is_wiped_on_drop<T: zeroize::ZeroizeOnDrop>() {}

    /// The digest of the secret, if any: how a test tells two secrets apart.
    fn digest_of(secret: Option<&Secret>) -> Option<[u8; 32]> {
        secret.map(Secret::digest)
    }

    #[test]
    fn a_secret_is_43_characters_in_a_cookie_reads_back_and_hides_itself() {
        let secret = Secret::make().unwrap();
        let value = secret.cookie_value();
        assert_eq!(value.len(), TOKEN_CHARACTERS);
        assert!(value.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_')), "{value}");
        assert_eq!(digest_of(Secret::from_cookie_value(&value).as_ref()), Some(secret.digest()));
        assert_ne!(Secret::make().unwrap().digest(), secret.digest());
        assert_eq!(format!("{secret:?}"), "hidden");
        is_wiped_on_drop::<Secret>();
    }

    #[test]
    fn a_cookie_value_of_another_form_is_no_secret() {
        let good = Secret::make().unwrap().cookie_value();
        let long = format!("{good}A");
        let short = good.get(1..).unwrap_or_default().to_owned();
        let padded = format!("{short}=");
        for value in ["", "x", long.as_str(), short.as_str(), padded.as_str(), &"!".repeat(TOKEN_CHARACTERS)] {
            assert!(Secret::from_cookie_value(value).is_none(), "{value}");
        }
    }

    #[test]
    fn the_header_has_every_attribute_and_secure_only_when_asked() {
        let secret = Secret::make().unwrap();
        let value = secret.cookie_value();
        assert_eq!(
            set("__Host-a", &secret, 60, true),
            HeaderValue::from_str(&format!("__Host-a={value}; Max-Age=60; Path=/; HttpOnly; SameSite=Strict; Secure"))
                .unwrap()
        );
        assert_eq!(
            set("a", &secret, 60, false),
            HeaderValue::from_str(&format!("a={value}; Max-Age=60; Path=/; HttpOnly; SameSite=Strict")).unwrap()
        );
    }

    #[test]
    fn a_cleared_cookie_has_the_same_name_and_attributes_no_value_and_no_time() {
        assert_eq!(
            clear("__Host-a", true),
            HeaderValue::from_static("__Host-a=; Max-Age=0; Path=/; HttpOnly; SameSite=Strict; Secure")
        );
        assert_eq!(clear("a", false), HeaderValue::from_static("a=; Max-Age=0; Path=/; HttpOnly; SameSite=Strict"));
    }

    #[test]
    fn the_first_cookie_of_the_name_whose_value_is_a_token_is_found() {
        let secret = Secret::make().unwrap();
        let value = secret.cookie_value();
        let mut headers = HeaderMap::new();
        headers.append(COOKIE, HeaderValue::from_static("a=b"));
        headers.append(COOKIE, HeaderValue::from_str(&format!("name=bad; other={value};name={value}")).unwrap());
        assert_eq!(digest_of(find(&headers, "name").as_ref()), Some(secret.digest()));
        assert!(find(&headers, "nam").is_none());
        assert!(find(&HeaderMap::new(), "name").is_none());
    }

    /// A byte that is not ASCII in another cookie, in UTF-8 (`café`) or in Latin-1 (`é` as one
    /// byte), before or after the cookie, or in a header of its own, hides nothing.
    #[test]
    fn a_byte_that_is_not_ascii_in_another_cookie_hides_nothing() {
        let secret = Secret::make().unwrap();
        let good = format!("name={}", secret.cookie_value());
        let utf8 = "pref=caf\u{e9}".as_bytes().to_vec();
        let latin1 = b"pref=caf\xe9".to_vec();
        let join = |parts: &[&[u8]]| parts.join(&b"; "[..]);
        for header in [
            join(&[&utf8, good.as_bytes()]),
            join(&[good.as_bytes(), &utf8]),
            join(&[&latin1, good.as_bytes()]),
            join(&[good.as_bytes(), &latin1]),
            join(&[&utf8, good.as_bytes(), &latin1]),
            join(&[b"\xff=\xfe", b"\tname=", good.as_bytes(), b" "]),
        ] {
            let mut headers = HeaderMap::new();
            headers.append(COOKIE, HeaderValue::from_bytes(&header).unwrap());
            assert_eq!(digest_of(find(&headers, "name").as_ref()), Some(secret.digest()), "{header:?}");
        }
        let mut two = HeaderMap::new();
        two.append(COOKIE, HeaderValue::from_bytes(&utf8).unwrap());
        two.append(COOKIE, HeaderValue::from_str(&good).unwrap());
        assert_eq!(digest_of(find(&two, "name").as_ref()), Some(secret.digest()));
    }

    #[test]
    fn a_value_or_a_name_that_is_not_ascii_is_no_token() {
        let value = Secret::make().unwrap().cookie_value();
        let mut close = value.clone();
        close.pop();
        for header in [
            format!("name={close}\u{e9}").into_bytes(),
            [format!("name={close}").as_bytes(), &b"\xe9"[..]].concat(),
            [&b"n\xe9me="[..], value.as_bytes()].concat(),
        ] {
            let mut headers = HeaderMap::new();
            headers.append(COOKIE, HeaderValue::from_bytes(&header).unwrap());
            assert!(find(&headers, "name").is_none(), "{header:?}");
        }
    }
}
