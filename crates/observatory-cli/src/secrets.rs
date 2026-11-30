//! The database passwords: how they are made, and how one is read again.
//!
//! An install has three, one for each role of PostgreSQL that Observatory uses:
//!
//! | Role | File in `secrets/` | Docker secret | Read by |
//! |---|---|---|---|
//! | PostgreSQL's superuser `postgres` | `database-superuser-password` | `database_superuser_password` | The database container, once, when it makes its data; the server's `admin` commands |
//! | The owner `observatory_owner` | `database-owner-password` | `database_owner_password` | The server's `admin` commands, which migrate |
//! | The application `observatory_app` | `database-app-password` | `database_app_password` | The running server; the `admin` commands |
//!
//! # How a password is made
//!
//! [`LENGTH`] characters, each chosen by one byte of the operating system's random source from
//! the 64 characters `A–Z a–z 0–9 - _`. 64 divides 256, so every character is equally likely,
//! and the password holds 384 bits. The server allows 32 to 128 characters from
//! `A–Z a–z 0–9 - . _ ~` (`observatory_server::db::Password`); these 64 are a part of that.
//!
//! # What the file holds
//!
//! The password and nothing else: no line break at the end. A reader strips one line break at
//! the end if a person added one, as the server does, and refuses anything else ([`Password::read`]).
//!
//! A password is never printed, logged, or put into a sentence. Its `Debug` form hides it, and
//! its text, and the random bytes it was made from, are wiped from memory when dropped (`zeroize`).

use std::fmt;

use zeroize::Zeroizing;

use crate::system::System;

/// How many characters the install's passwords have.
pub const LENGTH: usize = 64;

/// The characters that a password the install makes is drawn from: 64 of them.
const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// The fewest characters of a password that the server accepts.
pub const SHORTEST: usize = 32;

/// The most characters of a password that the server accepts.
pub const LONGEST: usize = 128;

/// One of the three roles of PostgreSQL that has a password.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DatabaseRole {
    /// PostgreSQL's superuser, `postgres`.
    Superuser,
    /// The owner of Observatory's database, `observatory_owner`.
    Owner,
    /// The role of the running server, `observatory_app`.
    App,
}

impl DatabaseRole {
    /// The three roles, in the order the install makes their passwords.
    pub const ALL: [Self; 3] = [Self::Superuser, Self::Owner, Self::App];

    /// The name of the role's password file in the folder `secrets/`.
    #[must_use]
    pub const fn file_name(self) -> &'static str {
        match self {
            Self::Superuser => "database-superuser-password",
            Self::Owner => "database-owner-password",
            Self::App => "database-app-password",
        }
    }

    /// The name of the Docker secret, and so of the file in `/run/secrets/` in a container.
    #[must_use]
    pub const fn secret_name(self) -> &'static str {
        match self {
            Self::Superuser => "database_superuser_password",
            Self::Owner => "database_owner_password",
            Self::App => "database_app_password",
        }
    }
}

/// A database password. Its `Debug` form hides it, and its text is wiped from memory when it
/// is dropped.
#[derive(Clone, PartialEq, Eq)]
pub struct Password(Zeroizing<String>);

impl Password {
    /// Makes a new password of [`LENGTH`] characters from the system's random source. The
    /// random bytes are wiped from memory as soon as the text is made.
    ///
    /// # Errors
    ///
    /// Fails when the random source cannot be read.
    pub fn make(system: &dyn System) -> std::io::Result<Self> {
        let mut bytes = Zeroizing::new([0_u8; LENGTH]);
        system.random(bytes.as_mut())?;
        let mut text = Zeroizing::new(String::with_capacity(LENGTH));
        // `byte & 63` is below 64, so `get` always finds a character; the fallback is never taken.
        for byte in bytes.iter() {
            text.push(char::from(*ALPHABET.get(usize::from(byte & 63)).unwrap_or(&b'A')));
        }
        Ok(Self(text))
    }

    /// The password in the text of a password file, when it follows the server's rules.
    /// One line break at the end, `\n` or `\r\n`, is stripped first.
    ///
    /// # Errors
    ///
    /// Fails when the text, without that line break, is shorter than [`SHORTEST`] or longer
    /// than [`LONGEST`] characters, or has a character other than an ASCII letter, a digit,
    /// `-`, `.`, `_` or `~`.
    pub fn read(text: &str) -> Result<Self, PasswordError> {
        let text = text.strip_suffix('\n').map_or(text, |text| text.strip_suffix('\r').unwrap_or(text));
        let allowed = |byte: u8| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~');
        if (SHORTEST..=LONGEST).contains(&text.len()) && text.bytes().all(allowed) {
            Ok(Self(Zeroizing::new(text.to_owned())))
        } else {
            Err(PasswordError)
        }
    }

    /// The password, to write into its file. Nothing else may use it.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Password {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Password(hidden)")
    }
}

/// A text that is not a password the server would accept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct PasswordError;

impl fmt::Display for PasswordError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "a database password has {SHORTEST} to {LONGEST} characters, each an ASCII letter, a digit, '-', '.', '_' or '~'"
        )
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::{ALPHABET, DatabaseRole, LENGTH, Password, PasswordError};
    use crate::fake::FakeSystem;

    #[test]
    fn a_new_password_has_64_characters_from_the_alphabet_and_the_server_accepts_it() {
        let password = Password::make(&FakeSystem::new()).unwrap();
        assert_eq!(password.expose().len(), LENGTH);
        assert!(password.expose().bytes().all(|byte| ALPHABET.contains(&byte)));
        // The server's own rule, from its own crate.
        assert!(observatory_server::db::Password::new(password.expose().to_owned()).is_ok());
    }

    #[test]
    fn every_character_of_the_alphabet_can_come_and_each_once() {
        // A random source that gives the bytes 0 to 255 in turn gives each character four times.
        let system = FakeSystem::new().random_counting();
        let mut seen = HashSet::new();
        for _ in 0..4 {
            seen.extend(Password::make(&system).unwrap().expose().bytes());
        }
        assert_eq!(seen.len(), 64);
        assert_eq!(ALPHABET.iter().collect::<HashSet<_>>().len(), 64);
    }

    #[test]
    fn two_new_passwords_differ() {
        let system = FakeSystem::new();
        assert_ne!(Password::make(&system).unwrap(), Password::make(&system).unwrap());
    }

    #[test]
    fn a_password_never_shows_in_its_debug_form() {
        let password = Password::make(&FakeSystem::new()).unwrap();
        let shown = format!("{password:?}");
        assert_eq!(shown, "Password(hidden)");
        assert!(!shown.contains(password.expose()));
    }

    #[test]
    fn a_file_is_read_with_one_line_break_at_its_end_stripped_and_nothing_else() {
        let text = "a".repeat(40);
        assert_eq!(Password::read(&text).map(|password| password.expose().len()), Ok(40));
        assert_eq!(Password::read(&format!("{text}\n")).map(|password| password.expose().len()), Ok(40));
        assert_eq!(Password::read(&format!("{text}\r\n")).map(|password| password.expose().len()), Ok(40));
        for refused in [
            format!("{text}\n\n"),
            format!(" {text}"),
            format!("{text} "),
            "a".repeat(31),
            "a".repeat(129),
            format!("{text}!"),
            format!("{text}\u{e9}"),
            String::new(),
        ] {
            assert_eq!(Password::read(&refused), Err(PasswordError), "{refused:?}");
        }
        assert_eq!(Password::read(&format!("{}-._~", "A".repeat(28))).map(|password| password.expose().len()), Ok(32));
    }

    #[test]
    fn each_role_has_its_file_and_its_secret() {
        let files: Vec<&str> = DatabaseRole::ALL.iter().map(|role| role.file_name()).collect();
        assert_eq!(files, ["database-superuser-password", "database-owner-password", "database-app-password"]);
        for role in DatabaseRole::ALL {
            assert_eq!(role.secret_name(), role.file_name().replace('-', "_"));
        }
    }
}
