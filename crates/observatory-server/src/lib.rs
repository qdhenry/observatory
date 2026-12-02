//! The Observatory back end.
//!
//! Features are added by the steps of the plan in `wiki/plans/install-and-claim.md`. Today the
//! server has the first two steps of setup: the setup code, and the claim ticket that a correct
//! code gives (steps C1 and C2); then the first org admin's account, made with a passkey in the
//! transaction that claims the install and signs the person in (step D1). It tells a browser where
//! setup stands (step E1). A person signs in with that passkey and out again, and the browser can
//! ask who is signed in (step D2). While single sign-on works, the first org admin's account needs
//! a recovery code beside its passkey (step D3). A code made on the server resets the first org
//! admin: with it that admin registers a new passkey in place of the old ones (step D4).
//!
//! The program `observatory-server serve` reads its settings, listens for HTTP requests,
//! answers two health addresses and the first routes of the API, writes its logs as JSON lines
//! and stops on SIGTERM or Ctrl-C. In an install it runs in a container behind an https front,
//! and the install tool writes its settings file. It must not face the internet directly: see
//! [`http`]. Its `admin` commands prepare and migrate the database, and make a setup code or a
//! reset code.
//!
//! | Module | What it holds |
//! |---|---|
//! | [`cli`] | The command line, the exit statuses and the sentence of each failure. |
//! | [`settings`] | The settings file. |
//! | [`db`] | The database: its two roles, its preparation, its migrations and the server's connections. |
//! | [`audit`] | The audit log: the one function that records an event, the ways to read events back, and the check that its table is as migrated. |
//! | [`setup`] | Setup codes and claim tickets: making a code, trying one, and the limit of 30 wrong tries of a code. Where setup stands for a browser. The first account, made with a passkey, which claims the install. |
//! | [`passkey`] | Passkeys: the checks of Web Authentication for the install's address, and the states of the requests that wait for the browser's answer. |
//! | [`session`] | Sessions: the token and the cookie of a browser that is signed in, starting a session, and finding one that has not ended. |
//! | [`sign_in`] | Signing in with a passkey and out again, who is signed in, the emergency rule, and the bounds on what a caller who is not signed in can cause. |
//! | [`recovery`] | Recovery codes, the emergency account's second proof while single sign-on works: making a set, reading a typed one, and using one up. |
//! | [`reset`] | The reset of the first org admin: the one-time code that `admin reset-admin` makes, its limit of 30 wrong tries, and the new passkey that takes the place of the old ones. |
//! | [`api`] | The JSON shapes of the API's requests and answers, from which the app's types are made. |
//! | [`http`] | The routes, the layers around them and the request id. |
//! | [`error`] | The one error type of the HTTP API and the body of an error answer. |
//! | [`logging`] | The log format, the way of the lines to standard output, and panics as log lines. |
//! | [`server`] | Start, the stop signals and the time that open requests get to finish. |
//!
//! The server runs on Linux and macOS. It does not build for other systems, because it
//! stops on Unix signals.

#![forbid(unsafe_code)]

#[cfg(not(unix))]
compile_error!("observatory-server builds for Linux and macOS only: it stops on the Unix signals SIGTERM and SIGINT.");

pub mod api;
pub mod audit;
pub mod cli;
mod cookie;
pub mod db;
pub mod error;
mod files;
pub mod http;
pub mod logging;
pub mod passkey;
pub mod recovery;
pub mod reset;
pub mod server;
pub mod session;
pub mod settings;
pub mod setup;
pub mod sign_in;

/// The name of this service, taken from the crate name.
pub const NAME: &str = env!("CARGO_PKG_NAME");

/// The version of this service, taken from the workspace version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Where the tests write the app's TypeScript types.
///
/// A request or answer type of the API joins the app's types with one attribute:
///
/// ```text
/// #[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = crate::typescript::export_to()))]
/// ```
///
/// `ts-rs` then makes a test, `export_bindings_<type>`, that writes the type, and every type it
/// names, into [`typescript::folder`]. Only the tests derive the trait, so the program holds no
/// part of `ts-rs`. `scripts/check_generated_types.py` runs those tests into a folder of its own,
/// and compares it with `app/api/generated/`, which the app imports. The gate fails when the two
/// differ, and `python3 -I scripts/check_generated_types.py --write` copies the new files over.
#[cfg(test)]
pub(crate) mod typescript {
    use std::path::PathBuf;

    /// The variable that names the folder. `ts-rs` reads it too.
    const EXPORT_DIR: &str = "TS_RS_EXPORT_DIR";

    /// The folder `TS_RS_EXPORT_DIR` names, as the script sets it for each run. Without it, a plain
    /// `cargo test` writes into `typescript/` of this build's target folder, so it changes no file
    /// that git keeps, and a build in a container writes into the container's own target folder.
    pub(crate) fn folder() -> PathBuf {
        if let Some(folder) = std::env::var_os(EXPORT_DIR) {
            return PathBuf::from(folder);
        }
        // A test program is `<target>/<profile>/deps/<name>`: its third folder up is the target folder.
        let program = std::env::current_exe().expect("a test program knows where it is");
        program
            .ancestors()
            .nth(3)
            .expect("a test program lies three folders below the target folder")
            .join("typescript")
    }

    /// [`folder`] as `ts-rs`'s `export_to` takes it. With `TS_RS_EXPORT_DIR` it is relative, and
    /// `ts-rs` puts it under that folder; without, it is the absolute path, which `ts-rs` keeps.
    pub(crate) fn export_to() -> String {
        if std::env::var_os(EXPORT_DIR).is_some() { "./".to_owned() } else { format!("{}/", folder().display()) }
    }
}

/// Whether a character must be written as its escape wherever the server shows text that
/// somebody else chose: the path of a request in a log line, and a key or a value of the
/// settings file in an error sentence.
///
/// These are the control characters, among them the line break, `ESC` and U+009B, which
/// starts a control sequence in a terminal as `ESC [` does, and U+0085. They are also the
/// line separator U+2028 and the paragraph separator U+2029, which are no control characters
/// and still end a line in many log readers and editors. Shown as they are, they would
/// break one line into two, or steer the terminal that shows the text.
pub(crate) const fn must_be_escaped(letter: char) -> bool {
    letter.is_control() || matches!(letter, '\u{2028}' | '\u{2029}')
}

/// The text with every character that [`must_be_escaped`] written as its escape, such
/// as `\n`.
///
/// It is for text that somebody else chose and that goes into an error sentence: a key or
/// a value of the settings file, and the words of a library. The sentence must stay on one
/// line and must not steer the terminal that shows it.
pub(crate) fn on_one_line(text: &str) -> String {
    let mut line = String::with_capacity(text.len());
    for letter in text.chars() {
        if must_be_escaped(letter) {
            line.extend(letter.escape_default());
        } else {
            line.push(letter);
        }
    }
    line
}

#[cfg(test)]
mod tests {
    use super::{NAME, VERSION, must_be_escaped};

    #[test]
    fn the_service_has_its_name_and_a_version() {
        assert_eq!(NAME, "observatory-server");
        assert_ne!(VERSION, "");
    }

    #[test]
    fn control_characters_and_the_two_line_separators_must_be_escaped() {
        for letter in
            ['\0', '\t', '\n', '\r', '\u{1b}', '\u{7f}', '\u{80}', '\u{85}', '\u{9b}', '\u{9f}', '\u{2028}', '\u{2029}']
        {
            assert!(must_be_escaped(letter), "{letter:?}");
        }
    }

    #[test]
    fn every_other_character_is_shown_as_it_is() {
        // The last four are the neighbours of the characters that are escaped.
        for letter in [' ', '/', 'a', '\u{e9}', '\u{65e5}', '~', '\u{a0}', '\u{2027}', '\u{202a}'] {
            assert!(!must_be_escaped(letter), "{letter:?}");
        }
    }
}
