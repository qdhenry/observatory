//! The Observatory host tool, the program `observatory`.
//!
//! A company runs it on its own Linux server, as root: `sudo observatory install`. It checks
//! the server, asks two things (the hostname, and how to get the https certificate), and writes
//! the install's files into `/etc/observatory/`: the server's settings, the container file, the
//! https front's file, and the database passwords. The container file has five services: the
//! https front, the server, the database, a one-off `admin` for the server's own commands, and a
//! one-off `reset`, which prints a reset code and writes no log.
//! Then it starts Observatory ([`start`]) and prints the address and the first setup code.
//! `observatory status`, `observatory setup-code` and `observatory reset-admin` look after the
//! running install ([`running`]).
//!
//! The program holds no database or passkey code. For work on the database it calls the server
//! program inside a container: the one-off `admin`, the one-off `reset`, or the running server.
//!
//! | Module | What it holds |
//! |---|---|
//! | [`cli`] | The command line, the exit statuses and the sentence of each failure. |
//! | [`install`] | The install: the checks, the two questions, the images, the files, then the start. |
//! | [`checks`] | The checks of the server: root, Docker, its Compose plugin, the folder and the ports. |
//! | [`hostname`] | The hostname: its form, its address in DNS, and whether a public certificate can name it. |
//! | [`certificate`] | The company's own certificate and key: reading them, and judging them. |
//! | [`secrets`] | The database passwords: how they are made, written and read again. |
//! | [`layout`] | The files of an install folder, with their paths and modes, and how each is written. |
//! | [`record`] | `install.toml`, the record of an install, and the install's own Compose project. |
//! | [`templates`] | The texts of the files, filled with the answers. |
//! | [`start`] | The start: the images, the containers, the database, and the first setup code. |
//! | [`running`] | The commands for an install that runs: `status`, `setup-code` and `reset-admin`. |
//! | [`system`] | What the host tool asks of the machine, behind a trait that the tests fake. |
//! | [`terminal`] | What the host tool says and asks, behind a trait that the tests fake. |
//!
//! The host tool runs on Linux, where an install lives, and on macOS, where a developer tries
//! `install --local`.

#![forbid(unsafe_code)]

#[cfg(not(unix))]
compile_error!("observatory builds for Linux and macOS only: it sets Unix file modes and owners.");

pub mod certificate;
pub mod checks;
pub mod cli;
pub mod hostname;
pub mod install;
pub mod layout;
pub mod record;
pub mod running;
pub mod secrets;
pub mod start;
pub mod system;
pub mod templates;
pub mod terminal;

#[cfg(test)]
mod fake;

use std::fmt;
use std::path::Path;

/// The name of the program.
pub const PROGRAM: &str = "observatory";

/// The version of the host tool, taken from the workspace version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Whether a character must be written as its escape wherever the host tool shows text that
/// somebody else chose: a hostname that was typed, a path, the words of Docker.
///
/// These are the control characters, among them the line break, `ESC` and U+009B, which starts
/// a control sequence in a terminal as `ESC [` does, and the line and paragraph separators
/// U+2028 and U+2029. Shown as they are, they would break a sentence into two lines, or steer
/// the terminal that shows it. The server has the same rule (`observatory_server::on_one_line`).
const fn must_be_escaped(letter: char) -> bool {
    letter.is_control() || matches!(letter, '\u{2028}' | '\u{2029}')
}

/// The text with each control character and each line or paragraph separator written as its
/// escape, such as `\n`, so that text somebody else chose stays on one line and cannot steer the
/// terminal.
#[must_use]
pub fn on_one_line(text: &str) -> String {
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

/// A path as a sentence shows it: in quotes, with every control character escaped.
///
/// This is the `Debug` form of the path, as the server's sentences show paths too.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub struct Quoted<'a>(pub &'a Path);

impl fmt::Display for Quoted<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.0, formatter)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{Quoted, VERSION, on_one_line};

    #[test]
    fn the_tool_has_a_version() {
        assert_ne!(VERSION, "");
    }

    #[test]
    fn control_characters_and_the_two_line_separators_are_escaped() {
        assert_eq!(on_one_line("a\nb\u{1b}[31mc\u{2028}d"), "a\\nb\\u{1b}[31mc\\u{2028}d");
        assert_eq!(on_one_line("caf\u{e9} \u{65e5}"), "caf\u{e9} \u{65e5}");
    }

    #[test]
    fn a_path_is_shown_in_quotes_on_one_line() {
        assert_eq!(Quoted(Path::new("/etc/observatory")).to_string(), "\"/etc/observatory\"");
        assert_eq!(Quoted(Path::new("/tmp/a\nb")).to_string(), "\"/tmp/a\\nb\"");
    }
}
