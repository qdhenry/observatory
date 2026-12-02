//! The server's settings, read from one TOML file.
//!
//! ```toml
//! [server]
//! listen = "0.0.0.0:8080"                              # required: the IP address and the port to listen on
//! public_address = "https://observatory.example.com"   # required: the address people open in the browser
//! web_app = "/usr/share/observatory/web-app"           # optional: the folder of the web app that the server serves
//!
//! [log]
//! level = "info"            # optional: error, warn, info, debug or trace. Default: info
//!
//! [database]
//! host = "database"         # required: the host name or IP address of PostgreSQL
//! port = 5432               # optional. Default: 5432
//! name = "observatory"      # optional: the database of the install. Default: observatory
//! password_file = "/run/secrets/observatory_app_password"   # required: the application role's password
//! ```
//!
//! A key that the server does not know is an error, so a misspelled key cannot pass
//! unnoticed. For the same reason `[server]`, `[log]` and `[database]` must be tables: a list
//! in the place of one is an error. Nothing is read from environment variables: one file holds
//! every setting, so it is never unclear which value counts. `settings.example.toml` in the
//! crate's folder is a file to start from, and a test loads it.
//!
//! # No secret
//!
//! The file holds no secret, so it may be read by whoever runs the server, and logged. The
//! password of the application role is in a file of its own, which `password_file` names by its
//! whole path. The server reads it once, when it starts. The passwords of PostgreSQL's superuser
//! and of the owner role are in no setting: only the commands `admin prepare` and `admin migrate`
//! take them, each from a file named on its command line.
//!
//! A sentence about a value that is refused never shows a value that holds `@`, as an address
//! with a user name and a password does, and never the value of `password_file`, where a
//! password could have been typed by mistake.
//!
//! # The public address
//!
//! `public_address` is `https://` and a host name, with a port when it is not 443. The one
//! exception is the local trial on one machine, `http://localhost`, with a port when it is not
//! 80. A port that is the scheme's own (443, 80) is dropped, as a browser drops it. A host that a
//! browser reads as an IP address is refused, because passkeys never work on one: a last label
//! that is a number, or `0x` and hex digits. The server sends the cookie of a claim ticket with
//! `Secure` exactly when the address is https, and checks the `Host` and the `Origin` of a
//! request of the API against the address ([`crate::http`]).
//!
//! # The database's host
//!
//! `host` is a host name (letters, digits, `-` and `_` between dots), an IPv4 address, or an
//! IPv6 address in brackets, such as `[::1]`. Nothing else: no URL, no user name and no password.
//!
//! # The file
//!
//! The path must lead to a file. It is opened first, without waiting, and what was opened is
//! checked (`src/files.rs`): a folder, a named pipe and a socket are refused. So the settings
//! cannot be piped in: `--config /dev/stdin` behind a pipe and `--config <(command)` both name a
//! pipe, and both are refused. A device is read like a file, up to [`MAX_FILE_BYTES`]:
//! `/dev/null` is an empty file, and a device that has nothing to give at once, such as a
//! terminal, cannot be read.
//!
//! Every [`SettingsError`] is one sentence that names the file and says what to change.

use std::fmt;
use std::io;
use std::marker::PhantomData;
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde::de::value::MapAccessDeserializer;
use serde::de::{self, DeserializeOwned, Deserializer, MapAccess, Visitor};
use toml::de::{DeTable, DeValue};

use crate::db::{DatabaseName, Server};
use crate::files::{FileFault, read_small};
use crate::on_one_line;

/// The port that `serve --local` listens on when `--port` is not given.
pub const LOCAL_PORT: u16 = 8080;

/// The port of PostgreSQL when `[database]` names none.
pub const DATABASE_PORT: u16 = 5432;

/// An example of the value of `public_address`, used in the error sentences.
const PUBLIC_ADDRESS_EXAMPLE: &str = "\"https://observatory.example.com\"";

/// An example of the value of `password_file`, used in the error sentences.
const PASSWORD_FILE_EXAMPLE: &str = "\"/run/secrets/observatory_app_password\"";

/// An example of the value of `web_app`, used in the error sentences.
const WEB_APP_EXAMPLE: &str = "\"/usr/share/observatory/web-app\"";

/// The most characters of a host name, here and in DNS.
const LONGEST_HOST: usize = 253;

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
    /// The `[database]` table. A settings file must have it. Only [`Settings::local`] has none:
    /// `serve --local` runs without a database.
    #[serde(deserialize_with = "required_table")]
    pub database: Option<DatabaseSettings>,
}

/// The `[server]` table: how the server listens, and where people reach it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct ServerSettings {
    /// The IP address and the port to listen on. Port 0 lets the system choose a free port.
    #[serde(deserialize_with = "listen_address")]
    pub listen: SocketAddr,
    /// The address that people open in the browser, which the https front answers.
    pub public_address: PublicAddress,
    /// The whole path of the folder of the packaged web app, which the server serves at the root
    /// of its address ([`crate::http`]). The server's image holds it at [`WEB_APP_IN_IMAGE`].
    /// Without it the server serves the API and its health addresses alone, as `serve --local`
    /// does.
    #[serde(default, deserialize_with = "web_app_folder")]
    pub web_app: Option<PathBuf>,
}

/// Where the server's image holds the packaged web app (`deploy/Dockerfile`), and so the value of
/// `web_app` in the settings that an install writes.
pub const WEB_APP_IN_IMAGE: &str = "/usr/share/observatory/web-app";

/// The `[database]` table: where PostgreSQL is, and the file with the application role's password.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct DatabaseSettings {
    /// The host name or the IP address of PostgreSQL, such as `database`, the name of its
    /// container in an install.
    #[serde(deserialize_with = "database_host")]
    pub host: String,
    /// The port of PostgreSQL. Without it: [`DATABASE_PORT`].
    #[serde(default = "database_port_default", deserialize_with = "database_port")]
    pub port: u16,
    /// The database of the install. Without it: `observatory`.
    #[serde(default = "DatabaseName::install", deserialize_with = "database_name")]
    pub name: DatabaseName,
    /// The whole path of the file that holds the password of the application role,
    /// `observatory_app`: one line of 32 to 128 characters, each an ASCII letter, a digit, `-`,
    /// `.`, `_` or `~`, and at most one line break at its end.
    #[serde(deserialize_with = "password_file")]
    pub password_file: PathBuf,
}

impl DatabaseSettings {
    /// Where the PostgreSQL server listens. An IPv6 address loses its brackets, as a connection
    /// takes it.
    #[must_use]
    pub fn server(&self) -> Server {
        let host = self.host.strip_prefix('[').and_then(|rest| rest.strip_suffix(']')).unwrap_or(&self.host);
        Server::new(host, self.port)
    }
}

/// The address that people open in the browser: `https://` and a host name, or `http://localhost`
/// for the local trial, each with a port when it is not the usual one. The module documentation
/// gives the rules.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PublicAddress {
    secure: bool,
    host: String,
    port: Option<u16>,
}

impl PublicAddress {
    /// The address `text`, such as `https://observatory.example.com`, with at most a `/` at its end.
    ///
    /// # Errors
    ///
    /// Fails with the words of an error sentence when `text` breaks the rules of the module
    /// documentation.
    pub fn parse(text: &str) -> Result<Self, String> {
        let shown = shown(text);
        let wrong = || {
            format!(
                "{shown} is not an address that people open in a browser; write it like {PUBLIC_ADDRESS_EXAMPLE}, with no path"
            )
        };
        let (secure, rest) = match (text.strip_prefix("https://"), text.strip_prefix("http://")) {
            (Some(rest), _) => (true, rest),
            (None, Some(rest)) => (false, rest),
            (None, None) => return Err(wrong()),
        };
        let rest = rest.strip_suffix('/').unwrap_or(rest);
        let (host, port) = match rest.rsplit_once(':') {
            Some((host, port)) => (host, Some(port_of(port).ok_or_else(wrong)?)),
            None => (rest, None),
        };
        let host = host.to_ascii_lowercase();
        if !is_a_host_name(&host) {
            return Err(wrong());
        }
        if reads_as_an_ip_address(&host) {
            return Err(format!(
                "{shown} is an IP address to a browser, and passkeys never work on one; give the install a host name, such as {PUBLIC_ADDRESS_EXAMPLE}"
            ));
        }
        if !a_browser_keeps(&host) {
            return Err(format!(
                "{shown} has a host name that browsers do not take as it is written, such as a label \"xn--\" that is no name; give the install the host name that browsers show, such as {PUBLIC_ADDRESS_EXAMPLE}"
            ));
        }
        if !secure && host != "localhost" {
            return Err(format!(
                "{shown} uses http, which only the local trial on one machine may, as \"http://localhost\"; use https"
            ));
        }
        // The scheme's own port is dropped, as a browser drops it from the `Host` and the `Origin`.
        let port = port.filter(|port| *port != if secure { 443 } else { 80 });
        Ok(Self { secure, host, port })
    }

    /// The host and the port as a request's `Host` names them: `observatory.example.com`, or
    /// `localhost:8080`.
    #[must_use]
    pub fn authority(&self) -> String {
        self.port.map_or_else(|| self.host.clone(), |port| format!("{}:{port}", self.host))
    }

    /// Whether `host`, the value of a request's `Host` header, names this address. Letters are
    /// compared without their case, and the scheme's own port may be named or left out.
    #[must_use]
    pub fn is_named_by_host(&self, host: &str) -> bool {
        let host = host.to_ascii_lowercase();
        let own_port = if self.secure { ":443" } else { ":80" };
        let host = if self.port.is_none() { host.strip_suffix(own_port).unwrap_or(&host) } else { &host };
        host == self.authority()
    }

    /// Whether `origin`, the value of a request's `Origin` header, is this address, as a browser
    /// writes it: the scheme, the host and the port unless it is the scheme's own.
    #[must_use]
    pub fn is_the_origin(&self, origin: &str) -> bool {
        origin.eq_ignore_ascii_case(&self.to_string())
    }

    /// The address of `serve --local`: `http://localhost`, with the port unless it is 0.
    #[must_use]
    pub fn local(port: u16) -> Self {
        Self { secure: false, host: "localhost".to_owned(), port: (port != 0).then_some(port) }
    }

    /// Whether the address is https.
    #[must_use]
    pub const fn is_https(&self) -> bool {
        self.secure
    }

    /// The host name, in small letters.
    #[must_use]
    pub fn host(&self) -> &str {
        &self.host
    }

    /// The port, when the address names one.
    #[must_use]
    pub const fn port(&self) -> Option<u16> {
        self.port
    }
}

impl fmt::Display for PublicAddress {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let scheme = if self.secure { "https" } else { "http" };
        match self.port {
            Some(port) => write!(formatter, "{scheme}://{}:{port}", self.host),
            None => write!(formatter, "{scheme}://{}", self.host),
        }
    }
}

impl<'de> Deserialize<'de> for PublicAddress {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Address;

        impl Visitor<'_> for Address {
            type Value = PublicAddress;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(formatter, "an address in quotes, such as {PUBLIC_ADDRESS_EXAMPLE}")
            }

            fn visit_str<E: de::Error>(self, text: &str) -> Result<PublicAddress, E> {
                PublicAddress::parse(text).map_err(E::custom)
            }
        }

        deserializer.deserialize_str(Address)
    }
}

/// A refused value as a sentence shows it: in quotes, on one line. A value that holds `@` is not
/// shown, because it may be an address with a user name and a password.
fn shown(text: &str) -> String {
    if text.contains('@') {
        "the value, which holds an @ and so is not shown in case it holds a password,".to_owned()
    } else {
        format!("\"{}\"", on_one_line(text))
    }
}

/// Whether the parser of URLs that browsers follow (the WHATWG URL Standard, as the crate `url` has
/// it) takes the host name `host` as a domain and keeps it as it is. It refuses a label `xn--` that
/// is no valid Punycode, such as `xn--a`, and changes one that is not in its plain form. A passkey's
/// relying party must be the host exactly as the browser has it.
fn a_browser_keeps(host: &str) -> bool {
    webauthn_rs::prelude::Url::parse(&format!("https://{host}/")).is_ok_and(|url| url.domain() == Some(host))
}

/// Whether a browser reads the host name `host` as an IPv4 address: its last label is a number,
/// or `0x` and hex digits, as the URL standard says. `127.1`, `0x7f000001` and `example.0x10` are.
fn reads_as_an_ip_address(host: &str) -> bool {
    host.rsplit('.').next().is_some_and(|last| {
        last.bytes().all(|byte| byte.is_ascii_digit())
            || last.strip_prefix("0x").is_some_and(|hex| hex.bytes().all(|byte| byte.is_ascii_hexdigit()))
    })
}

/// The port of `text`: digits alone, from 1 to 65535.
fn port_of(text: &str) -> Option<u16> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    text.parse().ok().filter(|port| *port != 0)
}

/// Whether `host` is a host name of DNS in small letters: labels of 1 to 63 small letters, digits
/// and `-`, not starting or ending with `-`, joined by `.`, at most [`LONGEST_HOST`] characters.
fn is_a_host_name(host: &str) -> bool {
    let label_is_good = |label: &str| {
        (1..=63).contains(&label.len())
            && label.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
            && !label.starts_with('-')
            && !label.ends_with('-')
    };
    !host.is_empty() && host.len() <= LONGEST_HOST && host.split('.').all(label_is_good)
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

impl Table for DatabaseSettings {
    const NAME: &'static str = "the table [database]";
}

/// Reads a table that the file must have, as [`table`] reads it.
fn required_table<'de, D: Deserializer<'de>, T: Table>(deserializer: D) -> Result<Option<T>, D::Error> {
    table(deserializer).map(Some)
}

/// Reads `host` of `[database]`: 1 to 253 characters, none of them white space or a control
/// character.
fn database_host<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let host = String::deserialize(deserializer)?;
    if is_a_database_host(&host) {
        Ok(host)
    } else {
        // The value is not shown: a connection URL with a password is the likeliest wrong value.
        Err(de::Error::custom(
            "the value of `host` is not a host name, an IPv4 address or an IPv6 address in brackets, and so it is not shown; write only the host of PostgreSQL, such as \"database\", with no user name, password or port",
        ))
    }
}

/// Whether `host` is a host name of letters, digits, `-` and `_` between dots, an IPv4 address,
/// or an IPv6 address in brackets.
fn is_a_database_host(host: &str) -> bool {
    if let Some(inside) = host.strip_prefix('[').and_then(|rest| rest.strip_suffix(']')) {
        return inside.parse::<Ipv6Addr>().is_ok();
    }
    if host.parse::<Ipv4Addr>().is_ok() {
        return true;
    }
    let label_is_good = |label: &str| {
        (1..=63).contains(&label.len())
            && label.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
            && !label.starts_with('-')
            && !label.ends_with('-')
    };
    host.len() <= LONGEST_HOST && host.split('.').all(label_is_good)
}

/// The port of PostgreSQL when `[database]` names none.
const fn database_port_default() -> u16 {
    DATABASE_PORT
}

/// Reads `port` of `[database]`: a whole number from 1 to 65535.
fn database_port<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u16, D::Error> {
    let port = u16::deserialize(deserializer)?;
    if port == 0 {
        Err(de::Error::custom(format_args!("0 is not the port of PostgreSQL; write its port, such as {DATABASE_PORT}")))
    } else {
        Ok(port)
    }
}

/// Reads `name` of `[database]`, by the rules of [`DatabaseName`].
fn database_name<'de, D: Deserializer<'de>>(deserializer: D) -> Result<DatabaseName, D::Error> {
    let name = String::deserialize(deserializer)?;
    DatabaseName::new(&name).map_err(|error| de::Error::custom(format_args!("\"{}\": {error}", on_one_line(&name))))
}

/// Reads `web_app` of `[server]`: the whole path of a folder. Whether the folder is there, and
/// holds the web app, is checked when `serve` starts.
fn web_app_folder<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<PathBuf>, D::Error> {
    let text = String::deserialize(deserializer)?;
    let path = PathBuf::from(&text);
    if path.is_absolute() {
        Ok(Some(path))
    } else {
        Err(de::Error::custom(format_args!(
            "{} is not the whole path of a folder; write the whole path of the web app's folder, such as {WEB_APP_EXAMPLE}",
            shown(&text)
        )))
    }
}

/// Reads `password_file` of `[database]`: a whole path.
///
/// No sentence shows the value, of any type: a password typed here by mistake would be shown.
fn password_file<'de, D: Deserializer<'de>>(deserializer: D) -> Result<PathBuf, D::Error> {
    /// Takes a text that is a whole path, and refuses everything else without showing it.
    struct WholePath;

    /// The one sentence of every refusal.
    const REFUSED: &str = "the value of `password_file` is not the whole path of a file, and so it is not shown, in case it is a password; write the whole path of the password file, such as \"/run/secrets/observatory_app_password\"";

    impl<'de> Visitor<'de> for WholePath {
        type Value = PathBuf;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("the whole path of the password file, in quotes")
        }

        fn visit_str<E: de::Error>(self, text: &str) -> Result<PathBuf, E> {
            let path = PathBuf::from(text);
            if path.is_absolute() { Ok(path) } else { Err(E::custom(REFUSED)) }
        }

        fn visit_bool<E: de::Error>(self, _: bool) -> Result<PathBuf, E> {
            Err(E::custom(REFUSED))
        }

        fn visit_i64<E: de::Error>(self, _: i64) -> Result<PathBuf, E> {
            Err(E::custom(REFUSED))
        }

        fn visit_u64<E: de::Error>(self, _: u64) -> Result<PathBuf, E> {
            Err(E::custom(REFUSED))
        }

        fn visit_f64<E: de::Error>(self, _: f64) -> Result<PathBuf, E> {
            Err(E::custom(REFUSED))
        }

        fn visit_seq<A: de::SeqAccess<'de>>(self, _: A) -> Result<PathBuf, A::Error> {
            Err(de::Error::custom(REFUSED))
        }

        fn visit_map<A: MapAccess<'de>>(self, _: A) -> Result<PathBuf, A::Error> {
            Err(de::Error::custom(REFUSED))
        }
    }

    deserializer.deserialize_any(WholePath)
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
    /// The built-in settings for one machine: listen on `127.0.0.1` and the given port, log at
    /// the default level, and no database. Only programs on the same machine can reach that
    /// address. Without a database the server answers its health addresses, and every request
    /// that needs the database gets `not_ready`.
    #[must_use]
    pub fn local(port: u16) -> Self {
        Self {
            server: ServerSettings {
                listen: SocketAddr::from((Ipv4Addr::LOCALHOST, port)),
                public_address: PublicAddress::local(port),
                web_app: None,
            },
            log: LogSettings::default(),
            database: None,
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
        // A message of the readers can quote a value of the file. One with `@` in it may be an
        // address with a password, so such a message is replaced, whatever the key.
        let invalid = |at: Option<usize>, message: &str| SettingsError::Invalid {
            path: path.to_owned(),
            position: at.map(|index| Position::of(&text, index)),
            message: if message.contains('@') {
                "the value there is refused, and it holds an @, so it is not shown in case it holds a password; write the value as settings.example.toml shows".to_owned()
            } else {
                on_one_line(message)
            },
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
        for (key, table) in
            [("server", ServerSettings::NAME), ("log", LogSettings::NAME), ("database", DatabaseSettings::NAME)]
        {
            if let Some(value) = document.get_ref().get(key)
                && matches!(value.get_ref(), DeValue::Datetime(_))
            {
                return Err(invalid(
                    Some(value.span().start),
                    &format!("invalid type: date or time, expected {table}"),
                ));
            }
        }
        Self::deserialize(toml::Deserializer::from(document)).map_err(|error| {
            let at = error.span().map(|span| span.start);
            let message = in_the_words_of_the_file(error.message());
            invalid(at, &a_map_in_the_words_of_the_file(&message, at.and_then(|at| text.get(at..))))
        })
    }
}

/// Reads the file as text, and gives each way this can fail its own error.
fn read(path: &Path) -> Result<String, SettingsError> {
    let path_buf = || path.to_owned();
    // A link is followed, so a link to a file is a file. The module documentation says why the
    // file is opened first, and without waiting.
    let bytes = read_small(path, MAX_FILE_BYTES).map_err(|fault| match fault {
        FileFault::Missing => SettingsError::Missing { path: path_buf() },
        FileFault::Folder => SettingsError::Folder { path: path_buf() },
        FileFault::NotAFile => SettingsError::NotAFile { path: path_buf() },
        FileFault::Forbidden => SettingsError::Forbidden { path: path_buf() },
        FileFault::TooLarge => SettingsError::TooLarge { path: path_buf() },
        FileFault::Unreadable(source) => SettingsError::Unreadable { path: path_buf(), source },
    })?;
    String::from_utf8(bytes).map_err(|_| SettingsError::NotUtf8 { path: path_buf() })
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

/// The message with serde's word "map" replaced by what the file holds at the fault, where the
/// message is about a value of the wrong type: "date or time" for a date or a time, and "table"
/// for a table on one line. `value` is the file's text from the fault on.
///
/// The TOML reader hands a date on as a map with one key of its own, so `listen = 2026-01-01`
/// gave "invalid type: map, expected an IP address and a port" until 2026-12-02: a word that the
/// file and its example never use, for a value that is no table. A date or a time starts with a
/// digit, and a table on one line with `{`. Any other message is returned as it is.
fn a_map_in_the_words_of_the_file(message: &str, value: Option<&str>) -> String {
    let Some(rest) = message.strip_prefix("invalid type: map,") else {
        return message.to_owned();
    };
    match value.and_then(|value| value.chars().next()) {
        Some(first) if first.is_ascii_digit() => format!("invalid type: date or time,{rest}"),
        Some('{') => format!("invalid type: table,{rest}"),
        _ => message.to_owned(),
    }
}

/// When the fault at the byte `at` is in the value of a key whose value is text in quotes
/// (`listen`, `public_address`, `web_app`, `level`, `host`, `name` or `password_file`), and that value does
/// not start with a quote: where the value starts, and what to write in its place.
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
    let key = before_the_equals_sign.trim_end().rsplit(is_no_key_letter).next()?;
    let example = match key {
        "level" => return Some((value_at, format!("the value of `level` needs quotes around it; use {LEVELS}"))),
        "listen" => LISTEN_EXAMPLE,
        "public_address" => PUBLIC_ADDRESS_EXAMPLE,
        "host" => "\"database\"",
        "name" => "\"observatory\"",
        "password_file" => PASSWORD_FILE_EXAMPLE,
        "web_app" => WEB_APP_EXAMPLE,
        _ => return None,
    };
    let what_to_write = format!("the value of `{key}` needs quotes around it; write the value like {example}");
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

    use super::{PublicAddress, Settings, a_map_in_the_words_of_the_file, on_one_line, value_without_quotes};

    #[test]
    fn a_public_address_is_https_and_a_host_name_or_http_localhost() {
        let cases = [
            ("https://observatory.example.com", true, "observatory.example.com", None),
            ("https://Observatory.Example.COM/", true, "observatory.example.com", None),
            ("https://ops-1.example.co.uk:8443", true, "ops-1.example.co.uk", Some(8443)),
            ("https://intranet", true, "intranet", None),
            ("http://localhost", false, "localhost", None),
            ("http://localhost:8080/", false, "localhost", Some(8080)),
        ];
        for (text, secure, host, port) in cases {
            let address = PublicAddress::parse(text).unwrap();
            assert_eq!((address.is_https(), address.host(), address.port()), (secure, host, port), "{text}");
        }
        assert_eq!(PublicAddress::parse("https://A.example:444/").unwrap().to_string(), "https://a.example:444");
        assert_eq!(PublicAddress::local(0).to_string(), "http://localhost");
        assert_eq!(PublicAddress::local(9000).to_string(), "http://localhost:9000");
    }

    #[test]
    fn a_host_and_an_origin_name_the_address_as_a_browser_writes_them() {
        let https = PublicAddress::parse("https://observatory.example.com").unwrap();
        assert_eq!(https.authority(), "observatory.example.com");
        for host in ["observatory.example.com", "OBSERVATORY.example.com", "observatory.example.com:443"] {
            assert!(https.is_named_by_host(host), "{host}");
        }
        for host in
            ["observatory.example.com:80", "observatory.example.com:8443", "example.com", "observatory.example.com."]
        {
            assert!(!https.is_named_by_host(host), "{host}");
        }
        assert!(https.is_the_origin("https://observatory.example.com"));
        assert!(https.is_the_origin("HTTPS://Observatory.Example.com"));
        for origin in ["http://observatory.example.com", "https://observatory.example.com/", "null", ""] {
            assert!(!https.is_the_origin(origin), "{origin}");
        }

        let local = PublicAddress::parse("http://localhost:8080").unwrap();
        assert_eq!(local.authority(), "localhost:8080");
        assert!(local.is_named_by_host("localhost:8080") && !local.is_named_by_host("localhost"));
        assert!(local.is_the_origin("http://localhost:8080") && !local.is_the_origin("http://localhost"));
        // A port that is the scheme's own is dropped, so `Host: localhost` names `http://localhost:80`.
        let plain = PublicAddress::parse("http://localhost:80").unwrap();
        assert_eq!(plain.to_string(), "http://localhost");
        assert!(plain.is_named_by_host("localhost") && plain.is_named_by_host("localhost:80"));
    }

    #[test]
    fn a_host_that_a_browser_reads_as_an_ip_address_is_refused() {
        for text in ["https://0x7f000001", "https://127.1", "https://a.0x10", "https://a.0X", "https://10.0.0.1"] {
            assert!(PublicAddress::parse(text).expect_err(text).contains("is an IP address to a browser"), "{text}");
        }
        // A label that only starts with a number, or with 0x and more than hex digits, is a name.
        for text in ["https://0xfeed.example", "https://ops.0xzz", "https://123.example", "https://a1"] {
            assert!(PublicAddress::parse(text).is_ok(), "{text}");
        }
    }

    #[test]
    fn an_address_of_another_form_is_refused_with_what_to_write() {
        for text in [
            "",
            "observatory.example.com",
            "ftp://observatory.example.com",
            "HTTPS://observatory.example.com",
            "https://",
            "https://observatory.example.com/setup",
            "https://observatory.example.com?x=1",
            "https://user@observatory.example.com",
            "https://observatory.example.com:0",
            "https://observatory.example.com:65536",
            "https://observatory.example.com:+443",
            "https://observatory.example.com:",
            "https://-observatory.example.com",
            "https://observatory..example.com",
            "https://obs_ervatory.example.com",
            "https://b\u{fc}cher.example",
            "https://[::1]",
        ] {
            let refused = PublicAddress::parse(text).expect_err(text);
            assert!(refused.contains("is not an address that people open in a browser"), "{text}: {refused}");
        }
        for text in ["https://192.0.2.7", "https://10.0.0.1:8443", "http://127.0.0.1"] {
            assert!(PublicAddress::parse(text).expect_err(text).contains("is an IP address"), "{text}");
        }
        for text in ["http://observatory.example.com", "http://localhost.example.com"] {
            assert!(PublicAddress::parse(text).expect_err(text).contains("uses http"), "{text}");
        }
        // The sentence stays on one line whatever the value holds.
        assert!(!PublicAddress::parse("https://a\nb").unwrap_err().contains('\n'));
    }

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

    #[test]
    fn a_map_is_named_by_what_the_file_holds_there() {
        let map = "invalid type: map, expected an IP address and a port";
        assert_eq!(
            a_map_in_the_words_of_the_file(map, Some("2026-01-01\n")),
            "invalid type: date or time, expected an IP address and a port"
        );
        assert_eq!(
            a_map_in_the_words_of_the_file(map, Some("07:32:00")),
            "invalid type: date or time, expected an IP address and a port"
        );
        assert_eq!(
            a_map_in_the_words_of_the_file(map, Some("{ a = 1 }")),
            "invalid type: table, expected an IP address and a port"
        );
        // Nothing known stands there, or the message is another one: it stays as it is.
        assert_eq!(a_map_in_the_words_of_the_file(map, None), map);
        assert_eq!(a_map_in_the_words_of_the_file(map, Some("")), map);
        assert_eq!(
            a_map_in_the_words_of_the_file("invalid type: integer `3`, expected x", Some("3")),
            "invalid type: integer `3`, expected x"
        );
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
            // A date as the value of a key whose value is text: the sentence said "map" until 2026-12-02.
            assert_eq!(
                sentence(&format!("[server]\nlisten = {date}\n")),
                "The settings file FILE has a mistake at line 2, column 10: invalid type: date or time, expected an IP address and a port in quotes, such as \"0.0.0.0:8080\"."
            );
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
    /// and macOS. When the open fails, the server asks what the path leads to, so the sentence
    /// is its own.
    #[test]
    fn a_socket_is_refused_with_a_sentence_of_its_own() {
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
