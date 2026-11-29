//! The Observatory back end.
//!
//! Today this crate is the skeleton of the server. It has no Observatory features yet.
//! Features are added by the steps of the plan in `wiki/plans/install-and-claim.md`.
//!
//! The program `observatory-server serve` reads its settings, listens for HTTP requests,
//! answers two health addresses, writes its logs as JSON lines and stops on SIGTERM or
//! Ctrl-C. In an install it runs in a container behind an https front, and the install tool
//! writes its settings file. It must not face the internet directly: see [`http`].
//!
//! | Module | What it holds |
//! |---|---|
//! | [`cli`] | The command line, the exit statuses and the sentence of each failure. |
//! | [`settings`] | The settings file. |
//! | [`db`] | The database: its two roles, its preparation, its migrations and the server's connections. Nothing calls it yet but the tests. |
//! | [`audit`] | The audit log: the one function that records an event, the ways to read events back, and the check that its table is as migrated. Nothing calls it yet but the tests. |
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

pub mod audit;
pub mod cli;
pub mod db;
pub mod error;
pub mod http;
pub mod logging;
pub mod server;
pub mod settings;

/// The name of this service, taken from the crate name.
pub const NAME: &str = env!("CARGO_PKG_NAME");

/// The version of this service, taken from the workspace version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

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
