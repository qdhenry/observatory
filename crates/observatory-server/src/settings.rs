//! The server's settings, read from one TOML file.
//!
//! ```toml
//! [server]
//! listen = "0.0.0.0:8080"   # required: the IP address and the port to listen on
//!
//! [log]
//! level = "info"            # optional: error, warn, info, debug or trace. Default: info
//! ```
//!
//! A key that the server does not know is an error, so a misspelled key cannot pass
//! unnoticed. For the same reason `[server]` and `[log]` must be tables: a list in the place
//! of one is an error. Nothing is read from environment variables: one file holds every
//! setting, so it is never unclear which value counts. `settings.example.toml` in the
//! crate's folder is a file to start from, and a test loads it.
//!
//! The path must lead to a file. A folder, a named pipe and a socket are refused before
//! they are opened, because opening a named pipe waits until something writes to it. So the
//! settings cannot be piped in: `--config /dev/stdin` behind a pipe and
//! `--config <(command)` both name a pipe, and both are refused. A device is read like a
//! file, up to [`MAX_FILE_BYTES`]: `/dev/null` is an empty file, and a terminal waits for
//! what is typed.
//!
//! Every [`SettingsError`] is one sentence that names the file and says what to change.

use std::fmt;
use std::fs::{self, File};
use std::io::{self, Read};
use std::marker::PhantomData;
use std::net::{Ipv4Addr, SocketAddr};
use std::os::unix::fs::FileTypeExt;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde::de::value::MapAccessDeserializer;
use serde::de::{self, DeserializeOwned, Deserializer, MapAccess, Visitor};
use toml::de::{DeTable, DeValue};

use crate::on_one_line;

/// The port that `serve --local` listens on when `--port` is not given.
pub const LOCAL_PORT: u16 = 8080;

/// The largest settings file that the server reads, in bytes.
///
/// A real settings file is a few hundred bytes. The limit keeps a wrong path, such as a
/// device or a large log file, from being read into memory whole.
pub const MAX_FILE_BYTES: u64 = 1024 * 1024;

/// An example of the one value of `listen`, used in the error sentences.
const LISTEN_EXAMPLE: &str = "\"0.0.0.0:8080\"";

/// The values of `level`, as the error sentences list them.
const LEVELS: &str = "\"error\", \"warn\", \"info\", \"debug\" or \"trace\"";

/// Everything the server reads when it starts.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Settings {
    /// The `[server]` table.
    #[serde(deserialize_with = "table")]
    pub server: ServerSettings,
    /// The `[log]` table. The file may leave it out.
    #[serde(default, deserialize_with = "table")]
    pub log: LogSettings,
}

/// The `[server]` table: how the server listens.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct ServerSettings {
    /// The IP address and the port to listen on. Port 0 lets the system choose a free port.
    #[serde(deserialize_with = "listen_address")]
    pub listen: SocketAddr,
}

/// The `[log]` table: what the server logs.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct LogSettings {
    /// The least severe level that is logged. The file may leave it out.
    #[serde(default)]
    pub level: LogLevel,
}

/// A table of the settings file.
trait Table: DeserializeOwned {
    /// What an error sentence calls the table.
    const NAME: &'static str;
}

impl Table for ServerSettings {
    const NAME: &'static str = "the table [server]";
}

impl Table for LogSettings {
    const NAME: &'static str = "the table [log]";
}

/// Reads the value of `server` or `log`, and refuses every value that is not a table.
///
/// serde alone fills a struct from a list too, by the position of each value. The file
/// `server = ["127.0.0.1:9000", "stray"]` would then be accepted, and the stray value would
/// pass unnoticed, which is what refusing unknown keys is meant to prevent. So this takes a
/// table and nothing else, and leaves the keys inside the table to the struct.
///
/// One value gets past it: a date. The TOML reader hands a date on as a table, with one key
/// of its own. [`Settings::from_file`] refuses a date in the place of a table before the
/// text comes here.
fn table<'de, D: Deserializer<'de>, T: Table>(deserializer: D) -> Result<T, D::Error> {
    struct OnlyATable<T>(PhantomData<T>);

    impl<'de, T: Table> Visitor<'de> for OnlyATable<T> {
        type Value = T;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str(T::NAME)
        }

        fn visit_map<A: MapAccess<'de>>(self, keys: A) -> Result<T, A::Error> {
            T::deserialize(MapAccessDeserializer::new(keys))
        }
    }

    deserializer.deserialize_map(OnlyATable(PhantomData))
}

/// How much the server logs. Each level also logs everything the levels above it log.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LogLevel {
    /// Only failures.
    Error,
    /// Failures and warnings.
    Warn,
    /// Also one line for each request, and the lines for start and stop. The default.
    #[default]
    Info,
    /// Also details for finding a fault.
    Debug,
    /// Everything.
    Trace,
}

impl LogLevel {
    /// The level with this name in the settings file. The names are lower case.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "error" => Some(Self::Error),
            "warn" => Some(Self::Warn),
            "info" => Some(Self::Info),
            "debug" => Some(Self::Debug),
            "trace" => Some(Self::Trace),
            _ => None,
        }
    }

    /// The name of the level in the settings file.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warn => "warn",
            Self::Info => "info",
            Self::Debug => "debug",
            Self::Trace => "trace",
        }
    }
}

impl<'de> Deserialize<'de> for LogLevel {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct LevelName;

        impl Visitor<'_> for LevelName {
            type Value = LogLevel;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(formatter, "one of {LEVELS}")
            }

            fn visit_str<E: de::Error>(self, name: &str) -> Result<LogLevel, E> {
                LogLevel::from_name(name)
                    .ok_or_else(|| E::custom(format_args!("{name:?} is not a log level; use {LEVELS}")))
            }
        }

        deserializer.deserialize_str(LevelName)
    }
}

/// Reads `listen`. The sentences of its errors say what a right value looks like.
fn listen_address<'de, D: Deserializer<'de>>(deserializer: D) -> Result<SocketAddr, D::Error> {
    struct Address;

    impl Visitor<'_> for Address {
        type Value = SocketAddr;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(formatter, "an IP address and a port in quotes, such as {LISTEN_EXAMPLE}")
        }

        fn visit_str<E: de::Error>(self, text: &str) -> Result<SocketAddr, E> {
            text.parse().map_err(|_| {
                E::custom(format_args!(
                    "{text:?} is not an IP address and a port; write the value like {LISTEN_EXAMPLE}"
                ))
            })
        }
    }

    deserializer.deserialize_str(Address)
}

impl Settings {
    /// The built-in settings for one machine: listen on `127.0.0.1` and the given port, and
    /// log at the default level. Only programs on the same machine can reach that address.
    #[must_use]
    pub fn local(port: u16) -> Self {
        Self {
            server: ServerSettings { listen: SocketAddr::from((Ipv4Addr::LOCALHOST, port)) },
            log: LogSettings::default(),
        }
    }

    /// Reads the settings from the file at `path`.
    ///
    /// # Errors
    ///
    /// Fails when the file does not exist, is a folder, a named pipe or a socket, may not be
    /// read, is larger than [`MAX_FILE_BYTES`] or is not UTF-8 text. Fails when the content
    /// is not TOML, has a key the server does not know, lacks a required key, or has a value
    /// of the wrong type or form. Each error is one sentence that names the file. For a
    /// fault in the content the sentence also names the line and the column.
    pub fn from_file(path: &Path) -> Result<Self, SettingsError> {
        let text = read(path)?;
        // A message can quote a key of the file, and a quoted key can hold a line break or a
        // terminal control code. `on_one_line` keeps the sentence on its one line.
        let invalid = |at: Option<usize>, message: &str| SettingsError::Invalid {
            path: path.to_owned(),
            position: at.map(|index| Position::of(&text, index)),
            message: on_one_line(message),
        };
        // The same two steps as `toml::from_str`, apart: the first fails when the text is not
        // TOML, and only then can the fault be a value without its quotes.
        let document = DeTable::parse(&text).map_err(|error| {
            let at = error.span().map(|span| span.start);
            match at.and_then(|at| value_without_quotes(&text, at)) {
                Some((value_at, what_to_write)) => invalid(Some(value_at), &what_to_write),
                None => invalid(at, error.message()),
            }
        })?;
        // Between the steps, a date in the place of a table is refused. The second step
        // cannot tell the two apart: the TOML reader hands a date on as a table with one key
        // of its own, and the sentence would name that key, which is not in the file.
        for (key, table) in [("server", ServerSettings::NAME), ("log", LogSettings::NAME)] {
            if let Some(value) = document.get_ref().get(key)
                && matches!(value.get_ref(), DeValue::Datetime(_))
            {
                return Err(invalid(
                    Some(value.span().start),
                    &format!("invalid type: date or time, expected {table}"),
                ));
            }
        }
        Self::deserialize(toml::Deserializer::from(document))
            .map_err(|error| invalid(error.span().map(|span| span.start), &in_the_words_of_the_file(error.message())))
    }
}

/// Reads the file as text, and gives each way this can fail its own error.
fn read(path: &Path) -> Result<String, SettingsError> {
    let unreadable = |source: io::Error| match source.kind() {
        io::ErrorKind::NotFound => SettingsError::Missing { path: path.to_owned() },
        // Only when a folder took the place of the file after the kind was asked, below.
        io::ErrorKind::IsADirectory => SettingsError::Folder { path: path.to_owned() },
        io::ErrorKind::PermissionDenied => SettingsError::Forbidden { path: path.to_owned() },
        _ => SettingsError::Unreadable { path: path.to_owned(), source },
    };
    // The kind of the file is asked before the file is opened. Opening a named pipe waits
    // until something writes to it, so the server would wait for ever, before its first word.
    // `metadata` follows a link, so a link to a file is a file.
    let kind = fs::metadata(path).map_err(unreadable)?.file_type();
    if kind.is_dir() {
        return Err(SettingsError::Folder { path: path.to_owned() });
    }
    if kind.is_fifo() || kind.is_socket() {
        return Err(SettingsError::NotAFile { path: path.to_owned() });
    }
    let file = File::open(path).map_err(unreadable)?;
    // The limit is one byte over the largest file, so that a file over the limit can be told
    // from one at it. It also ends the reading of a device that never ends, such as `/dev/zero`.
    let mut bytes = Vec::new();
    let read = file.take(MAX_FILE_BYTES.saturating_add(1)).read_to_end(&mut bytes).map_err(unreadable)?;
    if u64::try_from(read).is_ok_and(|read| read > MAX_FILE_BYTES) {
        return Err(SettingsError::TooLarge { path: path.to_owned() });
    }
    String::from_utf8(bytes).map_err(|_| SettingsError::NotUtf8 { path: path.to_owned() })
}

/// The message with "field" replaced by "key", the word that the settings file and its
/// example use.
///
/// serde writes two of its messages with "field": `unknown field` for a key the server does
/// not know, and `missing field` for a key the file lacks. A message that starts in any other
/// way is returned as it is.
fn in_the_words_of_the_file(message: &str) -> String {
    let unknown =
        || message.strip_prefix("unknown field ").map(|key_and_expected| format!("unknown key {key_and_expected}"));
    let missing = || message.strip_prefix("missing field ").map(|key| format!("the key {key} is missing"));
    unknown().or_else(missing).unwrap_or_else(|| message.to_owned())
}

/// When the fault at the byte `at` is in the value of `listen` or of `level`, and that value
/// does not start with a quote: where the value starts, and what to write in its place.
///
/// The likeliest mistake in the file is `listen = 0.0.0.0:8080`. The TOML reader takes the
/// start of that value for a number and says "invalid float, expected nothing", which names
/// neither the mistake nor the fix.
///
/// The key and the value are the ones on both sides of the last `=` before the fault, on
/// the line of the fault. That is the key alone, the key after its table as in
/// `server.listen`, and the key inside a table on one line, as in
/// `server = { listen = 0.0.0.0:8080 }`. Every other fault keeps the words of the TOML
/// reader.
fn value_without_quotes(text: &str, at: usize) -> Option<(usize, String)> {
    // A line break belongs to the line it ends, as in `Position::of`.
    let at = at.min(text.len());
    let line_start = text.get(..at)?.rfind('\n').map_or(0, |line_break| line_break.saturating_add(1));
    let line = text.get(line_start..)?.lines().next()?;
    let before_the_fault = line.get(..at.saturating_sub(line_start).min(line.len()))?;
    let (before_the_equals_sign, _) = before_the_fault.rsplit_once('=')?;
    let value = line.get(before_the_equals_sign.len().saturating_add(1)..)?.trim_start();
    let value_at = line_start.saturating_add(line.len().saturating_sub(value.len()));
    if value.is_empty() || value.starts_with(['"', '\'']) {
        return None;
    }
    // The key is the run of letters, digits, `_` and `-` that ends before the `=`.
    let is_no_key_letter = |letter: char| !(letter.is_ascii_alphanumeric() || matches!(letter, '_' | '-'));
    let what_to_write = match before_the_equals_sign.trim_end().rsplit(is_no_key_letter).next() {
        Some("listen") => {
            format!("the value of `listen` needs quotes around it; write the value like {LISTEN_EXAMPLE}")
        }
        Some("level") => format!("the value of `level` needs quotes around it; use {LEVELS}"),
        _ => return None,
    };
    Some((value_at, what_to_write))
}

/// A place in the settings file. Lines and columns are counted from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Position {
    /// The line.
    pub line: usize,
    /// The column, counted in characters. [`Position::of`] names the one exception.
    pub column: usize,
}

impl Position {
    /// The line and the column of the byte at `index` in `text`.
    ///
    /// The `toml` crate reports where a fault is as a byte index. Its own message turns the
    /// index into a line and a column, and it has no function that returns the two numbers.
    /// This function follows the same rules, so the numbers are the ones the `toml` crate
    /// gives. A test compares the two for faults of every kind.
    ///
    /// The rules, which matter at the edges: an index past the end counts from the last
    /// byte, and a line break belongs to the line it ends. The one exception to counting
    /// characters: when the character at the index has several bytes, the column counts the
    /// bytes before it on its line.
    #[must_use]
    pub fn of(text: &str, index: usize) -> Self {
        let bytes = text.as_bytes();
        let Some(last) = bytes.len().checked_sub(1) else {
            return Self { line: 1, column: index.saturating_add(1) };
        };
        let at = index.min(last);
        let past_the_end = index.saturating_sub(at);
        let before = bytes.get(..at).unwrap_or_default();
        let line_start = before.iter().rposition(|byte| *byte == b'\n').map_or(0, |newline| newline.saturating_add(1));
        // `line_start` is 0 or follows a line break, so it never splits a character.
        let lines_before = text.get(..line_start).map_or(0, |earlier| earlier.matches('\n').count());
        // The characters from the start of the line up to the one at `at`. When that one has
        // several bytes, the slice ends inside it and is not text, and the `toml` crate then
        // counts bytes. So does this.
        let column = bytes
            .get(line_start..=at)
            .and_then(|line| str::from_utf8(line).ok())
            .map_or_else(|| at.saturating_sub(line_start), |line| line.chars().count().saturating_sub(1));
        Self { line: lines_before.saturating_add(1), column: column.saturating_add(past_the_end).saturating_add(1) }
    }
}

/// Writes ` at line 3, column 1` for a known place, and nothing for an unknown one.
fn place(position: Option<&Position>) -> String {
    position.map_or_else(String::new, |at| format!(" at line {}, column {}", at.line, at.column))
}

/// Why the settings could not be loaded. Each message is one sentence that names the file
/// and says what to change.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum SettingsError {
    /// No file has this path.
    #[error("The settings file {path:?} does not exist; check the path given to --config.")]
    Missing {
        /// The path that was given.
        path: PathBuf,
    },
    /// The path is a folder.
    #[error("{path:?} is a folder; give --config the path of the settings file itself.")]
    Folder {
        /// The path that was given.
        path: PathBuf,
    },
    /// The path leads to a named pipe or a socket.
    #[error("{path:?} is a named pipe or a socket, not a file; give --config the path of the settings file itself.")]
    NotAFile {
        /// The path that was given.
        path: PathBuf,
    },
    /// The user that runs the server may not read the file.
    #[error(
        "This user may not read the settings file {path:?}; change the file's permissions, or run the server as a user that may read it."
    )]
    Forbidden {
        /// The path that was given.
        path: PathBuf,
    },
    /// The system could not read the file, for a reason that has no sentence of its own.
    #[error("The settings file {path:?} cannot be read ({source}); check the path given to --config.")]
    Unreadable {
        /// The path that was given.
        path: PathBuf,
        /// What the system reported.
        source: io::Error,
    },
    /// The file is larger than [`MAX_FILE_BYTES`].
    #[error(
        "{path:?} is larger than {MAX_FILE_BYTES} bytes, which is too large for a settings file; check the path given to --config."
    )]
    TooLarge {
        /// The path that was given.
        path: PathBuf,
    },
    /// The file is not UTF-8 text.
    #[error("The settings file {path:?} is not UTF-8 text; save it as UTF-8.")]
    NotUtf8 {
        /// The path that was given.
        path: PathBuf,
    },
    /// The content is not valid settings.
    #[error("The settings file {path:?} has a mistake{}: {message}.", place(.position.as_ref()))]
    Invalid {
        /// The path that was given.
        path: PathBuf,
        /// Where the mistake is, when the `toml` crate knows it.
        position: Option<Position>,
        /// What is wrong, and for the server's own keys what a right value looks like.
        message: String,
    },
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::fs;
    use std::os::unix::net::UnixListener;
    use std::process;

    use super::{Settings, on_one_line, value_without_quotes};

    /// What the TOML reader and the settings say about a text that must be refused.
    fn message(text: &str) -> String {
        toml::from_str::<Settings>(text).expect_err("the text is refused").message().to_owned()
    }

    /// Where the TOML reader finds the fault in a text that is not TOML.
    fn fault_at(text: &str) -> usize {
        toml::Deserializer::parse(text).err().and_then(|error| error.span()).expect("the text is not TOML").start
    }

    /// The place of the value without quotes in `text` and the start of what to write, for
    /// the fault that the TOML reader finds.
    fn asks_for_quotes(text: &str) -> Option<(usize, String)> {
        value_without_quotes(text, fault_at(text))
            .map(|(value_at, what_to_write)| (value_at, what_to_write.chars().take(21).collect()))
    }

    #[test]
    fn a_value_that_is_not_a_table_in_the_place_of_a_table_names_the_table() {
        let listen = "[server]\nlisten = \"127.0.0.1:9000\"\n";
        assert_eq!(message("server = [\"127.0.0.1:9000\"]\n"), "invalid type: sequence, expected the table [server]");
        assert_eq!(message("server = []\n"), "invalid type: sequence, expected the table [server]");
        assert_eq!(message("server = 8080\n"), "invalid type: integer `8080`, expected the table [server]");
        assert_eq!(message("server = true\n"), "invalid type: boolean `true`, expected the table [server]");
        // `[[server]]` is TOML for a list of tables.
        assert_eq!(
            message("[[server]]\nlisten = \"127.0.0.1:9000\"\n"),
            "invalid type: sequence, expected the table [server]"
        );
        assert_eq!(
            message(&format!("log = [\"debug\"]\n{listen}")),
            "invalid type: sequence, expected the table [log]"
        );
        assert_eq!(message(&format!("log = 3\n{listen}")), "invalid type: integer `3`, expected the table [log]");
    }

    #[test]
    fn a_value_of_listen_or_level_without_quotes_is_found_with_its_place() {
        // The place is the byte where the value starts.
        assert_eq!(
            asks_for_quotes("[server]\nlisten = 0.0.0.0:8080\n"),
            Some((18, "the value of `listen`".to_owned()))
        );
        assert_eq!(asks_for_quotes("server.listen=127.0.0.1:8080"), Some((14, "the value of `listen`".to_owned())));
        assert_eq!(
            asks_for_quotes("[server]\n\tlisten\t=\t[::1]:8080 # where\n"),
            Some((19, "the value of `listen`".to_owned()))
        );
        assert_eq!(
            asks_for_quotes("[server]\r\nlisten = localhost:8080\r\n"),
            Some((19, "the value of `listen`".to_owned()))
        );
        assert_eq!(asks_for_quotes("[log]\nlevel = info\n"), Some((14, "the value of `level` ".to_owned())));
    }

    #[test]
    fn every_other_fault_keeps_the_words_of_the_toml_reader() {
        let kept = [
            // The value has its first quote, or there is no value at all.
            "[server]\nlisten = \"0.0.0.0:8080\n",
            "[server]\nlisten = '0.0.0.0:8080\n",
            "[server]\nlisten =\n",
            "[server]\nlisten =   \n",
            // The key is not one whose value is text in quotes.
            "[server]\nport = 0.0.0.0:8080\n",
            // The fault is not in a value.
            "[server\nlisten = \"0.0.0.0:8080\"\n",
            "listen 0.0.0.0:8080",
        ];
        for text in kept {
            assert_eq!(asks_for_quotes(text), None, "{text:?}");
        }
        // A fault before the value, and a place past the end of the text.
        assert_eq!(value_without_quotes("listen = 0.0.0.0:8080", 3), None);
        assert_eq!(value_without_quotes("listen = 0.0.0.0:8080", 9).map(|(value_at, _)| value_at), Some(9));
        assert_eq!(value_without_quotes("listen = 0.0.0.0:8080", usize::MAX).map(|(value_at, _)| value_at), Some(9));
        assert_eq!(value_without_quotes("listen = 0.0.0.0:8080\n", usize::MAX), None);
    }

    #[test]
    fn a_sentence_shows_a_line_separator_as_its_escape() {
        assert_eq!(on_one_line("a\u{2028}b\u{2029}c\u{85}d\u{9b}e\nf"), "a\\u{2028}b\\u{2029}c\\u{85}d\\u{9b}e\\nf");
        assert_eq!(on_one_line("unknown key `caf\u{e9}`"), "unknown key `caf\u{e9}`");
    }

    #[test]
    fn a_value_without_quotes_inside_a_table_on_one_line_is_found_with_its_place() {
        assert_eq!(
            asks_for_quotes("server = { listen = 0.0.0.0:8080 }\n"),
            Some((20, "the value of `listen`".to_owned()))
        );
        assert_eq!(
            asks_for_quotes("log = { level = \"info\" }\nserver={listen=127.0.0.1:8080}"),
            Some((40, "the value of `listen`".to_owned()))
        );
        assert_eq!(
            asks_for_quotes("[server]\nlisten = \"0.0.0.0:8080\"\nlog = { level = info }\n"),
            Some((49, "the value of `level` ".to_owned()))
        );
        // The key before the last `=` is another one, or it is in quotes.
        assert_eq!(asks_for_quotes("server = { listen = \"0.0.0.0:8080\", port = 0.0.0.0:8080 }\n"), None);
        assert_eq!(asks_for_quotes("server = { \"listen\" = 0.0.0.0:8080 }\n"), None);
    }

    /// A date in the place of `[server]` or `[log]`, in each of the four forms that TOML has.
    /// The sentence names the table that is expected, as for every other wrong value there.
    #[test]
    fn a_date_or_a_time_in_the_place_of_a_table_is_refused_with_the_table_that_is_expected() {
        let path = env::temp_dir().join(format!("observatory-settings-{}-date.toml", process::id()));
        let sentence = |content: &str| {
            fs::write(&path, content).unwrap();
            let sentence = Settings::from_file(&path).expect_err("a date is no table").to_string();
            fs::remove_file(&path).unwrap();
            sentence.replace(&format!("{path:?}"), "FILE")
        };
        for date in ["1979-05-27", "1979-05-27T07:32:00Z", "1979-05-27T07:32:00", "07:32:00"] {
            assert_eq!(
                sentence(&format!("server = {date}\n")),
                "The settings file FILE has a mistake at line 1, column 10: invalid type: date or time, expected the table [server]."
            );
            assert_eq!(
                sentence(&format!("log = {date}\n[server]\nlisten = \"127.0.0.1:9000\"\n")),
                "The settings file FILE has a mistake at line 1, column 7: invalid type: date or time, expected the table [log]."
            );
        }
        // A date where text is expected names nothing from inside the TOML reader either.
        let sentence = sentence("[server]\nlisten = 1979-05-27\n");
        assert!(sentence.contains("line 2, column 10: invalid type: ") && !sentence.contains("toml"), "{sentence}");
    }

    /// Opening a socket fails by itself, with words of the system that differ between Linux
    /// and macOS. The server asks for the kind of the file first, so the sentence is its own.
    #[test]
    fn a_socket_is_refused_before_it_is_opened() {
        let path = env::temp_dir().join(format!("observatory-settings-{}.sock", process::id()));
        // A socket left behind by an earlier run would make the next line fail.
        drop(fs::remove_file(&path));
        let socket = UnixListener::bind(&path).unwrap();
        let sentence = Settings::from_file(&path).expect_err("a socket is refused").to_string();
        drop(socket);
        fs::remove_file(&path).unwrap();
        assert_eq!(
            sentence,
            format!(
                "{path:?} is a named pipe or a socket, not a file; give --config the path of the settings file itself."
            )
        );
    }
}
