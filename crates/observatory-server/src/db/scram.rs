//! The SCRAM-SHA-256 verifier that PostgreSQL keeps for a role's password (RFC 5802 and RFC 7677).
//!
//! `CREATE ROLE ... PASSWORD '<verifier>'` stores a verifier as it is. So the password itself
//! never reaches PostgreSQL: it is in no statement, in no log of PostgreSQL and in no statistics
//! of statements. This is how `psql`'s `\password` sets a password, and what the PostgreSQL
//! documentation advises.
//!
//! A verifier lets PostgreSQL check a password, and does not give the password back. It is
//! `SCRAM-SHA-256$<iterations>:<salt>$<stored key>:<server key>`, with the salt and both keys in
//! base64.
//!
//! PostgreSQL prepares a password with `SASLprep` (RFC 4013) before it checks it. For the
//! characters that [`super::Password`] allows, ASCII letters, digits, `-`, `.`, `_` and `~`,
//! `SASLprep` changes nothing, so the password's bytes are used as they are.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use hmac::{Hmac, KeyInit, Mac};
use sha2::{Digest, Sha256};

/// How many rounds of HMAC make the salted password. 4096 is PostgreSQL's own default
/// (`scram_iterations`) and the least that RFC 7677 allows.
pub(crate) const ITERATIONS: u32 = 4096;

/// The length of the random salt, in bytes. PostgreSQL makes salts of the same length.
const SALT_BYTES: usize = 16;

/// A new verifier for `password`, with a new random salt.
///
/// # Errors
///
/// Fails when the system gives no random bytes for the salt.
pub(crate) fn verifier(password: &str) -> Result<String, getrandom::Error> {
    let mut salt = [0_u8; SALT_BYTES];
    getrandom::fill(&mut salt)?;
    Ok(verifier_with(password.as_bytes(), &salt, ITERATIONS))
}

/// The verifier for `password` with this salt and number of rounds.
fn verifier_with(password: &[u8], salt: &[u8], iterations: u32) -> String {
    let salted = salted_password(password, salt, iterations);
    let client_key = hmac(&salted, b"Client Key");
    let stored_key = Sha256::digest(client_key);
    let server_key = hmac(&salted, b"Server Key");
    format!(
        "SCRAM-SHA-256${iterations}:{}${}:{}",
        STANDARD.encode(salt),
        STANDARD.encode(stored_key),
        STANDARD.encode(server_key)
    )
}

/// `Hi()` of RFC 5802: PBKDF2 with HMAC-SHA-256, for one block of 32 bytes.
fn salted_password(password: &[u8], salt: &[u8], iterations: u32) -> [u8; 32] {
    let mut first_message = Vec::with_capacity(salt.len().saturating_add(4));
    first_message.extend_from_slice(salt);
    first_message.extend_from_slice(&1_u32.to_be_bytes());
    let mut round = hmac(password, &first_message);
    let mut salted = round;
    for _ in 1..iterations {
        round = hmac(password, &round);
        for (byte, next) in salted.iter_mut().zip(round) {
            *byte ^= next;
        }
    }
    salted
}

/// HMAC-SHA-256 of `message` under `key`.
fn hmac(key: &[u8], message: &[u8]) -> [u8; 32] {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC takes a key of any length");
    mac.update(message);
    mac.finalize().into_bytes().into()
}

#[cfg(test)]
mod tests {
    use super::{ITERATIONS, salted_password, verifier, verifier_with};

    /// The hex form of bytes, for comparing with a published value.
    fn hex(bytes: &[u8]) -> String {
        bytes.iter().fold(String::new(), |text, byte| text + &format!("{byte:02x}"))
    }

    #[test]
    fn the_salted_password_is_pbkdf2_with_hmac_sha256() {
        // RFC 7914, section 11: PBKDF2-HMAC-SHA256 with P = "passwd", S = "salt", c = 1.
        assert_eq!(
            hex(&salted_password(b"passwd", b"salt", 1)),
            "55ac046e56e3089fec1691c22544b605f94185216dde0465e68b9d57c20dacbc"
        );
        // Two rounds, as Python's hashlib.pbkdf2_hmac computes them.
        assert_eq!(
            hex(&salted_password(b"passwd", b"salt", 2)),
            "2d412f896e76685e30df569f0a740634e31f031f749d607d9e44210bffb91a6a"
        );
    }

    #[test]
    fn the_verifier_has_the_form_and_the_keys_that_postgresql_expects() {
        // Computed with Python's hashlib and hmac, from the definitions in RFC 5802.
        assert_eq!(
            verifier_with(b"pencil", b"0123456789abcdef", ITERATIONS),
            "SCRAM-SHA-256$4096:MDEyMzQ1Njc4OWFiY2RlZg==$nQpbZ77WudtqufPwikHXGRt6g2QJ4zns8bZLw273DRM=:jn2amWP1q1h+jgjy0YTO14S6/F02SV7taipOeB7ef20="
        );
    }

    #[test]
    fn each_verifier_has_a_new_salt_and_never_the_password() {
        let password = "a-password-that-must-not-show-up-anywhere";
        let first = verifier(password).unwrap();
        let second = verifier(password).unwrap();
        assert_ne!(first, second);
        for made in [first, second] {
            assert!(made.starts_with("SCRAM-SHA-256$4096:"), "{made}");
            assert!(!made.contains(password));
            // Only base64 and the separators: the verifier goes into a statement in quotes.
            assert!(made.chars().all(|letter| letter.is_ascii_alphanumeric() || "+/=$:-".contains(letter)), "{made}");
        }
    }
}
