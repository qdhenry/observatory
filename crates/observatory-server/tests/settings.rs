//! The settings file: what is accepted, the defaults, and the sentence of each error.

mod paths;

use std::fs;
use std::net::SocketAddr;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};

use observatory_server::settings::{DATABASE_PORT, LOCAL_PORT, LogLevel, MAX_FILE_BYTES, Position, Settings};

use crate::paths::{TestFile, quoted, test_path};

/// The required key of `[server]` beside `listen`, on one line.
const PUBLIC: &str = "public_address = \"https://observatory.example.com\"\n";

/// The `[database]` table with its two required keys, on three lines after an empty one.
const DATABASE: &str = "\n[database]\nhost = \"database\"\npassword_file = \"/run/secrets/observatory_app_password\"\n";

/// The smallest file that is accepted: seven lines.
const MINIMAL: &str = "[server]\nlisten = \"127.0.0.1:9000\"\npublic_address = \"https://observatory.example.com\"\n\n[database]\nhost = \"database\"\npassword_file = \"/run/secrets/observatory_app_password\"\n";

/// A file with `listen` set to `value`, and every other required key.
fn with_listen(value: &str) -> String {
    format!("[server]\nlisten = \"{value}\"\n{PUBLIC}{DATABASE}")
}

/// The settings of a file with this content. The file must be accepted.
fn load(name: &str, content: &str) -> Settings {
    let file = TestFile::new(name, content);
    Settings::from_file(file.path()).expect("the file is accepted")
}

/// The sentence for the file at `path`, which must be refused.
///
/// Every sentence is one line, ends with a full stop and names the file. To compare whole
/// sentences, the file's path is replaced by `FILE`.
fn refusal_of(path: &Path) -> String {
    let sentence = Settings::from_file(path).expect_err("the file is refused").to_string();
    assert!(!sentence.contains('\n'), "the sentence is one line: {sentence}");
    assert!(sentence.ends_with('.'), "the sentence ends with a full stop: {sentence}");
    let quoted = quoted(path);
    assert!(sentence.contains(&quoted), "the sentence names the file: {sentence}");
    sentence.replace(&quoted, "FILE")
}

/// The sentence for a file with this content, which must be refused.
fn refusal(name: &str, content: impl AsRef<[u8]>) -> String {
    refusal_of(TestFile::new(name, content).path())
}

/// A link that a test made. It is removed when the value is dropped.
struct TestLink(PathBuf);

impl TestLink {
    /// Makes a link named `name` in the test folder that points at `target`.
    fn new(name: &str, target: &Path) -> Self {
        let link = Self(test_path(name));
        symlink(target, &link.0).expect("the test folder takes a link");
        link
    }
}

impl Drop for TestLink {
    fn drop(&mut self) {
        // A link that is gone already needs no removal.
        drop(fs::remove_file(&self.0));
    }
}

/// The sentence for a mistake in the content, without the part that every such sentence
/// starts with. What is left is the line, the column and what is wrong.
fn mistake(name: &str, content: &str) -> String {
    let start = "The settings file FILE has a mistake at ";
    let sentence = refusal(name, content);
    assert!(sentence.starts_with(start), "{sentence}");
    sentence.replacen(start, "", 1)
}

#[test]
fn the_example_file_is_accepted() {
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("settings.example.toml");
    let settings = Settings::from_file(&example).unwrap();
    assert_eq!(settings.server.listen, SocketAddr::from(([0, 0, 0, 0], 8080)));
    assert_eq!(settings.server.public_address.to_string(), "https://observatory.example.com");
    assert_eq!(settings.log.level, LogLevel::Info);
    let database = settings.database.expect("the example has a database");
    assert_eq!((database.host.as_str(), database.port, database.name.as_str()), ("database", 5432, "observatory"));
    assert_eq!(database.password_file, Path::new("/run/secrets/observatory_app_password"));
}

#[test]
fn the_database_has_a_port_and_a_name_unless_the_file_names_others() {
    let database = load("database-defaults.toml", MINIMAL).database.unwrap();
    assert_eq!(DATABASE_PORT, 5432);
    assert_eq!((database.host.as_str(), database.port, database.name.as_str()), ("database", 5432, "observatory"));
    assert_eq!(database.server().host(), "database");

    let other = load(
        "database-others.toml",
        &format!(
            "[server]\nlisten = \"127.0.0.1:9000\"\n{PUBLIC}\n[database]\nhost = \"10.0.0.5\"\nport = 6543\nname = \"observatory_two\"\npassword_file = \"/etc/observatory/secrets/app\"\n"
        ),
    )
    .database
    .unwrap();
    assert_eq!((other.host.as_str(), other.port, other.name.as_str()), ("10.0.0.5", 6543, "observatory_two"));
    assert_eq!(other.password_file, Path::new("/etc/observatory/secrets/app"));
}

#[test]
fn a_bad_value_in_the_database_table_is_refused_with_what_to_write() {
    let database = |lines: &str| format!("[server]\nlisten = \"127.0.0.1:9000\"\n{PUBLIC}\n[database]\n{lines}");
    let password = "password_file = \"/run/secrets/observatory_app_password\"\n";
    let cases = [
        (format!("host = \"\"\n{password}"), HOST_REFUSED),
        (format!("host = \"data base\"\n{password}"), HOST_REFUSED),
        (format!("host = \"database:5432\"\n{password}"), HOST_REFUSED),
        (format!("host = \"/var/run/postgresql\"\n{password}"), HOST_REFUSED),
        (format!("host = \"::1\"\n{password}"), HOST_REFUSED),
        (
            format!("host = \"database\"\nport = 0\n{password}"),
            "line 7, column 8: 0 is not the port of PostgreSQL; write its port, such as 5432.",
        ),
        (
            format!("host = \"database\"\nport = 70000\n{password}"),
            "line 7, column 8: invalid value: integer `70000`, expected u16.",
        ),
        (
            format!("host = \"database\"\nname = \"Observatory\"\n{password}"),
            "line 7, column 8: \"Observatory\": a database name must start with a small letter, have only small letters, digits and '_', and be at most 63 characters long.",
        ),
        ("host = \"database\"\npassword_file = \"secrets/app\"\n".to_owned(), FILE_REFUSED_7),
        (
            "host = \"database\"\npassword_file = /run/secrets/app\n".to_owned(),
            "line 7, column 17: the value of `password_file` needs quotes around it; write the value like \"/run/secrets/observatory_app_password\".",
        ),
        (
            format!("host = \"database\"\n{password}password = \"x\"\n"),
            "line 8, column 1: unknown key `password`, expected one of `host`, `port`, `name`, `password_file`.",
        ),
        (password.to_owned(), "line 5, column 1: the key `host` is missing."),
        ("host = \"database\"\n".to_owned(), "line 5, column 1: the key `password_file` is missing."),
    ];
    for (lines, sentence) in cases {
        assert_eq!(mistake("database-bad.toml", &database(&lines)), sentence, "{lines}");
    }
}

/// What a sentence says when `host` or `password_file` is refused, at line 6 or 7, column 8 or 17.
const HOST_REFUSED: &str = concat!(
    "line 6, column 8: ",
    "the value of `host` is not a host name, an IPv4 address or an IPv6 address in brackets, and so it is not shown; write only the host of PostgreSQL, such as \"database\", with no user name, password or port."
);
const FILE_REFUSED_7: &str = concat!(
    "line 7, column 17: ",
    "the value of `password_file` is not the whole path of a file, and so it is not shown, in case it is a password; write the whole path of the password file, such as \"/run/secrets/observatory_app_password\"."
);

/// What a sentence says when `host` is refused, without its place.
const HOST_TEXT: &str = "the value of `host` is not a host name, an IPv4 address or an IPv6 address in brackets, and so it is not shown; write only the host of PostgreSQL, such as \"database\", with no user name, password or port.";

#[test]
fn the_host_of_the_database_is_a_host_name_an_ipv4_address_or_an_ipv6_address_in_brackets() {
    let database = |host: &str| {
        format!(
            "[server]\nlisten = \"127.0.0.1:9000\"\n{PUBLIC}\n[database]\nhost = \"{host}\"\npassword_file = \"/run/x\"\n"
        )
    };
    for (host, server) in [
        ("database", "database"),
        ("observatory_database-1", "observatory_database-1"),
        ("db.internal.example", "db.internal.example"),
        ("10.0.0.5", "10.0.0.5"),
        ("[::1]", "::1"),
        ("[fd00::5]", "fd00::5"),
    ] {
        let settings = load("host-good.toml", &database(host)).database.unwrap();
        assert_eq!(settings.host, host);
        assert_eq!(settings.server().host(), server, "a connection takes an IPv6 address without its brackets");
    }
}

/// A connection URL with its password in `host`, a password typed into `password_file`: neither
/// sentence shows the value.
#[test]
fn a_refused_value_that_may_hold_a_password_is_not_shown() {
    let secret = "Zq8vN2wL5xR7tY3pK9mB4cD6fG1hJ0sA";
    let host = format!(
        "[server]\nlisten = \"127.0.0.1:9000\"\n{PUBLIC}\n[database]\nhost = \"observatory_app:{secret}@database\"\npassword_file = \"/run/x\"\n"
    );
    let typed = format!(
        "[server]\nlisten = \"127.0.0.1:9000\"\n{PUBLIC}\n[database]\nhost = \"database\"\npassword_file = \"{secret}\"\n"
    );
    let as_a_number = format!(
        "[server]\nlisten = \"127.0.0.1:9000\"\n{PUBLIC}\n[database]\nhost = \"database\"\npassword_file = 41528370\n"
    );
    let in_listen = format!("[server]\nlisten = \"postgres://observatory_app:{secret}@database\"\n{PUBLIC}{DATABASE}");
    let in_address = format!(
        "[server]\nlisten = \"127.0.0.1:9000\"\npublic_address = \"https://ada:{secret}@observatory.example.com\"\n{DATABASE}"
    );
    let in_a_table = format!("server = \"postgres://observatory_app:{secret}@database\"\n{DATABASE}");
    for (name, content) in [
        ("hidden-host.toml", host),
        ("hidden-file.toml", typed),
        ("hidden-number.toml", as_a_number),
        ("hidden-listen.toml", in_listen),
        ("hidden-address.toml", in_address),
        ("hidden-table.toml", in_a_table),
    ] {
        let sentence = mistake(name, &content);
        assert!(!sentence.contains(secret) && !sentence.contains("41528370"), "{name}: {sentence}");
        assert!(sentence.contains("not shown"), "{name}: {sentence}");
    }
}

#[test]
fn the_web_app_is_a_whole_path_and_may_be_left_out() {
    assert_eq!(load("web-app-none.toml", MINIMAL).server.web_app, None);
    let with_web_app = |value: &str| {
        format!(
            "[server]\nlisten = \"127.0.0.1:9000\"\npublic_address = \"https://observatory.example.com\"\nweb_app = {value}\n{DATABASE}"
        )
    };
    let image = load("web-app-image.toml", &with_web_app("\"/usr/share/observatory/web-app\""));
    assert_eq!(image.server.web_app.as_deref(), Some(Path::new(observatory_server::settings::WEB_APP_IN_IMAGE)));
    assert_eq!(
        mistake("web-app-relative.toml", &with_web_app("\"web-app\"")),
        "line 4, column 11: \"web-app\" is not the whole path of a folder; write the whole path of the web app's folder, such as \"/usr/share/observatory/web-app\"."
    );
    assert_eq!(
        mistake("web-app-unquoted.toml", &with_web_app("/srv/web-app")),
        "line 4, column 11: the value of `web_app` needs quotes around it; write the value like \"/usr/share/observatory/web-app\"."
    );
}

#[test]
fn the_public_address_of_the_file_is_https_or_http_localhost() {
    let with_address =
        |value: &str| format!("[server]\nlisten = \"127.0.0.1:9000\"\npublic_address = \"{value}\"\n{DATABASE}");
    let local = load("public-local.toml", &with_address("http://localhost:8080"));
    assert!(!local.server.public_address.is_https());
    assert!(load("public-https.toml", &with_address("https://ops.example.com")).server.public_address.is_https());
    assert_eq!(
        mistake("public-http.toml", &with_address("http://ops.example.com")),
        "line 3, column 18: \"http://ops.example.com\" uses http, which only the local trial on one machine may, as \"http://localhost\"; use https."
    );
    assert_eq!(
        mistake("public-ip.toml", &with_address("https://192.0.2.7")),
        "line 3, column 18: \"https://192.0.2.7\" is an IP address to a browser, and passkeys never work on one; give the install a host name, such as \"https://observatory.example.com\"."
    );
    // A browser reads these as IP addresses too.
    for value in ["https://0x7f000001", "https://127.1", "https://observatory.0x10", "https://ops.example.0X1f"] {
        assert!(
            mistake("public-ip-like.toml", &with_address(value)).contains("is an IP address to a browser"),
            "{value}"
        );
    }
    // The scheme's own port is dropped, as a browser drops it.
    assert_eq!(
        load("public-443.toml", &with_address("https://ops.example.com:443")).server.public_address.port(),
        None
    );
    assert_eq!(
        mistake("public-path.toml", &with_address("https://ops.example.com/observatory")),
        "line 3, column 18: \"https://ops.example.com/observatory\" is not an address that people open in a browser; write it like \"https://observatory.example.com\", with no path."
    );
    assert_eq!(
        mistake(
            "public-no-quotes.toml",
            &format!("[server]\nlisten = \"127.0.0.1:9000\"\npublic_address = https://x.example\n{DATABASE}")
        ),
        "line 3, column 18: the value of `public_address` needs quotes around it; write the value like \"https://observatory.example.com\"."
    );
}

#[test]
fn the_log_level_is_info_unless_the_file_names_another() {
    assert_eq!(load("level-no-table.toml", MINIMAL).log.level, LogLevel::Info);
    assert_eq!(load("level-empty-table.toml", &format!("{MINIMAL}[log]\n")).log.level, LogLevel::Info);

    let levels = [
        ("error", LogLevel::Error),
        ("warn", LogLevel::Warn),
        ("info", LogLevel::Info),
        ("debug", LogLevel::Debug),
        ("trace", LogLevel::Trace),
    ];
    for (name, level) in levels {
        let settings = load(&format!("level-{name}.toml"), &format!("{MINIMAL}[log]\nlevel = \"{name}\"\n"));
        assert_eq!(settings.log.level, level);
        assert_eq!(level.name(), name);
        assert_eq!(LogLevel::from_name(name), Some(level));
    }
}

#[test]
fn listen_is_an_ip_address_and_a_port() {
    let listen = |name: &str, value: &str| load(name, &with_listen(value)).server.listen;
    assert_eq!(listen("listen-v4.toml", "127.0.0.1:9000"), SocketAddr::from(([127, 0, 0, 1], 9000)));
    assert_eq!(listen("listen-all.toml", "0.0.0.0:80"), SocketAddr::from(([0, 0, 0, 0], 80)));
    assert_eq!(listen("listen-system-port.toml", "127.0.0.1:0"), SocketAddr::from(([127, 0, 0, 1], 0)));
    assert_eq!(listen("listen-v6.toml", "[::1]:9000"), "[::1]:9000".parse::<SocketAddr>().unwrap());
}

#[test]
fn the_tables_may_come_in_any_order_and_in_any_toml_form() {
    let reordered = load(
        "reordered.toml",
        &format!("{}\n[log]\nlevel = \"warn\"\n\n[server]\n{PUBLIC}listen = \"127.0.0.1:9000\"\n", DATABASE.trim()),
    );
    let inline = load(
        "inline.toml",
        "server = { listen = \"127.0.0.1:9000\", public_address = \"https://observatory.example.com\" }\nlog = { level = \"warn\" }\ndatabase = { host = \"database\", password_file = \"/run/secrets/observatory_app_password\" }\n",
    );
    let dotted = load(
        "dotted.toml",
        "server.listen = \"127.0.0.1:9000\"\nserver.public_address = \"https://observatory.example.com\"\nlog.level = \"warn\"\ndatabase.host = \"database\"\ndatabase.password_file = \"/run/secrets/observatory_app_password\"\n",
    );
    let windows_line_ends = load("crlf.toml", &format!("{MINIMAL}[log]\nlevel = \"warn\"\n").replace('\n', "\r\n"));
    assert_eq!(reordered.log.level, LogLevel::Warn);
    assert_eq!(reordered, inline);
    assert_eq!(reordered, dotted);
    assert_eq!(reordered, windows_line_ends);
}

#[test]
fn the_local_settings_listen_on_this_machine_only() {
    assert_eq!(LOCAL_PORT, 8080);
    let local = Settings::local(LOCAL_PORT);
    assert_eq!(local.server.listen, SocketAddr::from(([127, 0, 0, 1], 8080)));
    assert_eq!(local.server.public_address.to_string(), "http://localhost:8080");
    assert_eq!(local.log.level, LogLevel::Info);
    assert_eq!(local.database, None, "serve --local runs without a database");
    assert_eq!(Settings::local(0).server.listen.port(), 0);
}

#[test]
fn a_missing_file_is_refused() {
    let missing = test_path("no-such-file.toml");
    assert_eq!(refusal_of(&missing), "The settings file FILE does not exist; check the path given to --config.");
}

#[test]
fn a_folder_is_refused() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"));
    assert_eq!(refusal_of(folder), "FILE is a folder; give --config the path of the settings file itself.");
}

#[test]
fn a_file_that_this_user_may_not_read_is_refused() {
    let file = TestFile::new("forbidden.toml", MINIMAL);
    fs::set_permissions(file.path(), fs::Permissions::from_mode(0o000)).unwrap();
    // The administrator of a system may read every file, so for that user there is nothing to refuse.
    if fs::read(file.path()).is_err() {
        assert_eq!(
            refusal_of(file.path()),
            "This user may not read the settings file FILE; change the file's permissions, or run the server as a user that may read it."
        );
    }
}

#[test]
fn a_file_that_is_not_utf8_is_refused() {
    let latin1 = b"[server]\nlisten = \"127.0.0.1:9000\" # caf\xe9\n";
    assert_eq!(refusal("not-utf8.toml", latin1), "The settings file FILE is not UTF-8 text; save it as UTF-8.");
}

#[test]
fn a_file_over_the_size_limit_is_refused_and_one_at_the_limit_is_read() {
    assert_eq!(MAX_FILE_BYTES, 1024 * 1024);
    let limit = usize::try_from(MAX_FILE_BYTES).unwrap();
    let padded =
        |length: usize| format!("{MINIMAL}#{}", "x".repeat(length.saturating_sub(MINIMAL.len()).saturating_sub(1)));

    let at_the_limit = padded(limit);
    assert_eq!(at_the_limit.len(), limit);
    assert_eq!(load("at-the-limit.toml", &at_the_limit).server.listen.port(), 9000);

    let over_the_limit = padded(limit.saturating_add(1));
    assert_eq!(over_the_limit.len(), limit.saturating_add(1));
    assert_eq!(
        refusal("over-the-limit.toml", &over_the_limit),
        "FILE is larger than 1048576 bytes, which is too large for a settings file; check the path given to --config."
    );
}

#[test]
fn an_unknown_key_is_refused_with_its_place_and_the_keys_that_exist() {
    assert_eq!(
        refusal("unknown-key.toml", "[server]\nlisten = \"127.0.0.1:9000\"\nprot = 8080\n"),
        "The settings file FILE has a mistake at line 3, column 1: unknown key `prot`, expected one of `listen`, `public_address`, `web_app`."
    );
    assert_eq!(
        mistake("unknown-table.toml", &format!("{MINIMAL}\n[sever]\nx = 1\n")),
        "line 9, column 2: unknown key `sever`, expected one of `server`, `log`, `database`."
    );
    assert_eq!(
        mistake("unknown-top-level-key.toml", "listen = \"127.0.0.1:9000\"\n"),
        "line 1, column 1: unknown key `listen`, expected one of `server`, `log`, `database`."
    );
    assert_eq!(
        mistake("unknown-log-key.toml", &format!("{MINIMAL}[log]\nlevle = \"info\"\n")),
        "line 9, column 1: unknown key `levle`, expected `level`."
    );
    // The names are lower case, as TOML keys are told apart by case.
    assert_eq!(
        mistake("upper-case-key.toml", "[server]\nListen = \"127.0.0.1:9000\"\n"),
        "line 2, column 1: unknown key `Listen`, expected one of `listen`, `public_address`, `web_app`."
    );
}

#[test]
fn a_missing_key_is_refused_with_its_name() {
    assert_eq!(mistake("empty.toml", ""), "line 1, column 1: the key `server` is missing.");
    assert_eq!(mistake("only-a-comment.toml", "# nothing yet\n"), "line 1, column 1: the key `server` is missing.");
    assert_eq!(mistake("only-log.toml", "[log]\nlevel = \"info\"\n"), "line 1, column 1: the key `server` is missing.");
    assert_eq!(mistake("no-listen.toml", "# a comment\n[server]\n"), "line 2, column 1: the key `listen` is missing.");
    assert_eq!(
        mistake("no-public-address.toml", &format!("[server]\nlisten = \"127.0.0.1:9000\"\n{DATABASE}")),
        "line 1, column 1: the key `public_address` is missing."
    );
    // Only `serve --local` runs without a database. A settings file must say where it is.
    assert_eq!(
        mistake("no-database.toml", &format!("[server]\nlisten = \"127.0.0.1:9000\"\n{PUBLIC}")),
        "line 1, column 1: the key `database` is missing."
    );
}

#[test]
fn a_value_of_the_wrong_type_is_refused_with_the_right_form() {
    assert_eq!(
        mistake("listen-number.toml", "[server]\nlisten = 8080\n"),
        "line 2, column 10: invalid type: integer `8080`, expected an IP address and a port in quotes, such as \"0.0.0.0:8080\"."
    );
    assert_eq!(
        mistake("listen-list.toml", "[server]\nlisten = [\"127.0.0.1:9000\"]\n"),
        "line 2, column 10: invalid type: sequence, expected an IP address and a port in quotes, such as \"0.0.0.0:8080\"."
    );
    assert_eq!(
        mistake("level-number.toml", &format!("{MINIMAL}[log]\nlevel = 3\n")),
        "line 9, column 9: invalid type: integer `3`, expected one of \"error\", \"warn\", \"info\", \"debug\" or \"trace\"."
    );
    assert_eq!(
        mistake(
            "database-text.toml",
            &format!("database = \"postgres\"\n[server]\nlisten = \"127.0.0.1:9000\"\n{PUBLIC}")
        ),
        "line 1, column 12: invalid type: string \"postgres\", expected the table [database]."
    );
    assert_eq!(
        mistake("public-address-number.toml", "[server]\nlisten = \"127.0.0.1:9000\"\npublic_address = 443\n"),
        "line 3, column 18: invalid type: integer `443`, expected an address in quotes, such as \"https://observatory.example.com\"."
    );
    assert_eq!(
        mistake("server-text.toml", "server = \"127.0.0.1:9000\"\n"),
        "line 1, column 10: invalid type: string \"127.0.0.1:9000\", expected the table [server]."
    );
    assert_eq!(
        mistake("log-text.toml", &format!("log = \"info\"\n{MINIMAL}")),
        "line 1, column 7: invalid type: string \"info\", expected the table [log]."
    );
}

#[test]
fn a_bad_address_is_refused_with_an_example_of_a_good_one() {
    let cases = [
        ("a-host-name", "localhost:8080"),
        ("no-port", "0.0.0.0"),
        ("only-a-port", "8080"),
        ("port-too-large", "0.0.0.0:65536"),
        ("a-url", "http://0.0.0.0:8080"),
        ("spaces", " 0.0.0.0:8080 "),
        ("nothing", ""),
    ];
    for (name, value) in cases {
        assert_eq!(
            mistake(&format!("address-{name}.toml"), &format!("[server]\nlisten = \"{value}\"\n")),
            format!(
                "line 2, column 10: \"{value}\" is not an IP address and a port; write the value like \"0.0.0.0:8080\"."
            )
        );
    }
}

#[test]
fn a_bad_level_is_refused_with_the_levels_that_exist() {
    for (name, value) in [("a-word", "verbose"), ("upper-case", "INFO"), ("a-number", "3"), ("nothing", "")] {
        assert_eq!(
            mistake(&format!("level-bad-{name}.toml"), &format!("{MINIMAL}[log]\nlevel = \"{value}\"\n")),
            format!(
                "line 9, column 9: \"{value}\" is not a log level; use \"error\", \"warn\", \"info\", \"debug\" or \"trace\"."
            )
        );
    }
}

#[test]
fn text_that_is_not_toml_is_refused_with_its_place() {
    assert_eq!(
        mistake("no-quotes.toml", "[server]\nlisten = 0.0.0.0:8080\n"),
        "line 2, column 10: the value of `listen` needs quotes around it; write the value like \"0.0.0.0:8080\"."
    );
    assert_eq!(
        mistake("open-string.toml", "[server]\nlisten = \"0.0.0.0:8080\n"),
        "line 2, column 23: invalid basic string, expected `\"`."
    );
    assert_eq!(
        mistake("open-table.toml", "[server\nlisten = \"0.0.0.0:8080\"\n"),
        "line 1, column 8: unclosed table, expected `]`."
    );
    assert_eq!(
        mistake("no-value.toml", "[server]\nlisten =\n"),
        "line 2, column 9: string values must be quoted, expected literal string."
    );
    assert_eq!(
        mistake(
            "key-twice.toml",
            &format!("[server]\nlisten = \"127.0.0.1:9000\"\nlisten = \"127.0.0.1:9001\"\n{PUBLIC}")
        ),
        "line 3, column 1: duplicate key."
    );
    assert_eq!(mistake("table-twice.toml", &format!("{MINIMAL}[server]\n")), "line 8, column 2: duplicate key.");
}

#[test]
fn a_sentence_stays_on_one_line_whatever_the_file_holds() {
    // A quoted key may hold a line break and a terminal control code. Both are shown as escapes.
    assert_eq!(
        mistake("control-characters.toml", "[server]\nlisten = \"127.0.0.1:9000\"\n\"a\\nb\\u001b[31m\" = 1\n"),
        "line 3, column 1: unknown key `a\\nb\\u{1b}[31m`, expected one of `listen`, `public_address`, `web_app`."
    );
    assert_eq!(
        mistake(
            "control-characters-in-a-host.toml",
            &format!("[server]\nlisten = \"127.0.0.1:9000\"\n{PUBLIC}\n[database]\nhost = \"a\\nb\"\n")
        ),
        format!("line 6, column 8: {HOST_TEXT}")
    );
    assert_eq!(
        mistake("control-characters-in-a-value.toml", "[server]\nlisten = \"a\\nb\"\n"),
        "line 2, column 10: \"a\\nb\" is not an IP address and a port; write the value like \"0.0.0.0:8080\"."
    );
}

/// The `toml` crate writes the line and the column into its own message and has no function
/// that returns them. `Position::of` follows the crate's rules. This test holds the two
/// together, with faults at the places where counting goes wrong: the end of the file, a
/// character of several bytes, a tab and a Windows line end.
#[test]
fn the_line_and_the_column_are_the_ones_the_toml_crate_gives() {
    let texts = [
        "",
        "\n",
        "\n\n\n",
        "# only a comment",
        "[server]",
        "[server]\n",
        "[server]\nlisten = 8080\n",
        "[server]\nlisten = 8080",
        "[server]\r\nlisten = 8080\r\n",
        "[server]\n\tlisten = 8080\n",
        "[server]\nlisten =",
        "[server]\nlisten =\n",
        "[server]\nlisten = \"0.0.0.0:8080",
        "[server]\nlisten = \"0.0.0.0:8080\n",
        "[server",
        "[server\n",
        "[server]\nlisten = \"127.0.0.1:9000\"\nclé = 1\n",
        "[server]\nlisten = \"127.0.0.1:9000\"\nc = é\n",
        "[server]\nlisten = \"127.0.0.1:9000\"\n\"clé\" = 1\n",
        "[server]\nlisten = \"127.0.0.1:9000\" # café\nprot = 1\n",
        "[server]\nlisten = \"é\"\n",
        "[server]\nlisten = \"127.0.0.1:9000\"\né",
        "é",
        "[server]\nlisten = \"127.0.0.1:9000\"\n[log]\nlevel = \"loud\"\n",
        "[server]\nlisten = \"127.0.0.1:9000\"\n\n\n[sever]\n",
        "\u{feff}[server]\nlisten = 8080\n",
        "x = 1\n[server]\nlisten = \"127.0.0.1:9000\"\n",
        "[server]\nlisten = \"127.0.0.1:9000\"\nlisten = \"127.0.0.1:9001\"",
        "[server]\nlisten = '''\n\n\n",
        "= 1",
        "[server]\nlisten = \"127.0.0.1:9000\"\n=",
        // A character of several bytes at the fault, after others on the same line.
        "\"é\" = é\n",
        "[server]\n\"éé\" = é",
        "[server]\nlisten = \"127.0.0.1:9000\"\n\"é\" = \"é\" é\n",
    ];
    for text in texts {
        let error = toml::from_str::<Settings>(text).expect_err("every text here has a fault");
        let span = error.span().expect("the toml crate says where the fault is");
        let ours = Position::of(text, span.start);

        // The first line of the crate's own message is `TOML parse error at line 2, column 10`.
        let message = error.to_string();
        let first_line = message.lines().next().unwrap();
        assert_eq!(first_line, format!("TOML parse error at line {}, column {}", ours.line, ours.column), "{text:?}");
    }
}

#[test]
fn a_byte_order_mark_single_quotes_and_a_missing_last_line_end_are_accepted() {
    let plain = load("plain.toml", MINIMAL);
    // Some editors on Windows start a UTF-8 file with a byte order mark.
    assert_eq!(load("byte-order-mark.toml", &format!("\u{feff}{MINIMAL}")), plain);
    assert_eq!(load("single-quotes.toml", &MINIMAL.replace('"', "'")), plain);
    assert_eq!(load("no-last-line-end.toml", MINIMAL.trim_end()), plain);
    assert_eq!(
        load(
            "spaces-tabs-and-comments.toml",
            &format!("  [server]  # the server\n\n\tlisten\t=\t\"127.0.0.1:9000\"   # where\n{PUBLIC}{DATABASE}")
        ),
        plain
    );
}

#[test]
fn a_link_to_the_file_is_followed_and_a_link_to_nothing_is_a_missing_file() {
    let file = TestFile::new("link-target.toml", MINIMAL);
    let link = TestLink::new("link.toml", file.path());
    assert_eq!(Settings::from_file(&link.0).unwrap().server.listen.port(), 9000);

    let to_nothing = TestLink::new("link-to-nothing.toml", &test_path("no-such-target.toml"));
    assert_eq!(refusal_of(&to_nothing.0), "The settings file FILE does not exist; check the path given to --config.");
}

/// A fault that has no sentence of its own still gets one that names the file, gives the
/// system's words and says what to do. Here the path goes through a file as if it were a
/// folder, which the system refuses on Linux and on macOS alike.
#[test]
fn a_path_that_the_system_cannot_open_is_refused_with_the_systems_reason() {
    let file = TestFile::new("not-a-folder.toml", MINIMAL);
    let sentence = refusal_of(&file.path().join("settings.toml"));
    assert!(sentence.starts_with("The settings file FILE cannot be read (Not a directory"), "{sentence}");
    assert!(sentence.ends_with("); check the path given to --config."), "{sentence}");
}

#[test]
fn a_path_with_spaces_and_other_characters_is_read_and_named_on_one_line() {
    // A space, letters above ASCII, quotes, a backslash and a line break: every one may
    // be in the name of a file.
    let name = "a name with spaces, \u{e9}, \u{65e5}\u{672c}, \"quotes\", a \\ and\na line break.toml";
    assert_eq!(load(name, MINIMAL).server.listen.port(), 9000);

    // `refusal_of` fails when the sentence has a line break or does not name the file.
    let missing = test_path(&format!("missing {name}"));
    assert_eq!(refusal_of(&missing), "The settings file FILE does not exist; check the path given to --config.");
    assert_eq!(
        refusal(&format!("mistaken {name}"), "[server]\n"),
        "The settings file FILE has a mistake at line 1, column 1: the key `listen` is missing."
    );
    // The line break of the name is shown as the two characters `\n`.
    let shown = quoted(&missing);
    assert!(shown.contains("and\\na line break") && !shown.contains('\n'), "{shown}");
}

/// A device is a wrong path too. The empty one reads as an empty file, and the endless one
/// stops at the size limit.
#[test]
fn a_device_is_refused_like_a_file_with_the_same_content() {
    assert_eq!(
        refusal_of(Path::new("/dev/null")),
        "The settings file FILE has a mistake at line 1, column 1: the key `server` is missing."
    );
    assert_eq!(
        refusal_of(Path::new("/dev/zero")),
        "FILE is larger than 1048576 bytes, which is too large for a settings file; check the path given to --config."
    );
}

/// A table of the settings file is `[server]` with its keys. serde alone also takes a list
/// in its place and reads the values by their position: `server = ["127.0.0.1:9000"]`
/// would be accepted, and so would a second value that nothing reads. A file in a form
/// that the documentation does not have would then pass, and a stray value would pass
/// unnoticed, which is what refusing unknown keys is meant to prevent. So the settings
/// take a table and nothing else in that place (`table` in `settings.rs`).
#[test]
fn a_list_in_the_place_of_a_table_is_refused() {
    let server_list = "server = [\"127.0.0.1:9000\", \"https://observatory.example.com\"]\n";
    let files = [
        ("list-server.toml", format!("{server_list}{DATABASE}")),
        (
            "list-server-and-more.toml",
            format!(
                "server = [\"127.0.0.1:9000\", \"https://observatory.example.com\", \"a value that nothing reads\"]\n{DATABASE}"
            ),
        ),
        ("list-log.toml", format!("log = [\"debug\"]\n{MINIMAL}")),
        ("list-log-empty.toml", format!("log = []\n{MINIMAL}")),
        (
            "list-database.toml",
            format!(
                "database = [\"database\", 5432, \"observatory\", \"/run/secrets/observatory_app_password\"]\n[server]\nlisten = \"127.0.0.1:9000\"\n{PUBLIC}"
            ),
        ),
    ];
    let accepted: Vec<String> = files
        .into_iter()
        .filter(|(name, content)| Settings::from_file(TestFile::new(name, content).path()).is_ok())
        .map(|(_, content)| content)
        .collect();
    assert_eq!(accepted, Vec::<String>::new(), "these files were accepted");
}

/// The likeliest mistake in the file is an address without its quotes. The TOML reader's
/// own sentence for it is "invalid float, expected nothing", which says neither what is
/// wrong nor what to do. The settings put their own sentence in its place, which asks for
/// the quotes, as every other sentence about `listen` shows a right value in quotes.
#[test]
fn an_address_without_quotes_is_refused_with_a_sentence_that_asks_for_quotes() {
    for (name, address) in
        [("no-quotes-every-address.toml", "0.0.0.0:8080"), ("no-quotes-local.toml", "127.0.0.1:8080")]
    {
        let sentence = mistake(name, &format!("[server]\nlisten = {address}\n"));
        assert!(sentence.contains("quote"), "the sentence does not ask for quotes: {sentence}");
    }
}

/// A date is a value of TOML, and the TOML reader hands it on as a table with one key of
/// its own, `$__toml_private_datetime`. A date in the place of `[server]` or `[log]` is
/// then taken for a table, and the sentence names that key as an unknown one. The key is
/// not in the file, so the sentence sends its reader looking for something that is not
/// there. Every other wrong value in that place gets "expected the table [server]".
///
/// This test fails until a date in the place of a table gets a sentence without that name.
#[test]
fn a_date_in_the_place_of_a_table_is_refused_without_a_name_from_inside_the_toml_reader() {
    let files = [
        ("date-server.toml", "server = 1979-05-27\n".to_owned()),
        ("date-log.toml", format!("log = 1979-05-27T07:32:00Z\n{MINIMAL}")),
    ];
    for (name, content) in files {
        let sentence = mistake(name, &content);
        assert!(!sentence.contains("toml_private"), "{sentence}");
    }
}

/// A table of the settings file may be written on one line, as `server = { listen = ... }`.
/// An address without its quotes there is the same mistake as on a line of its own, and it
/// gets the same sentence, with the place where the value starts. So does a log level
/// without its quotes.
#[test]
fn a_value_without_quotes_inside_a_table_on_one_line_gets_the_sentence_that_asks_for_quotes() {
    let listen = "the value of `listen` needs quotes around it; write the value like \"0.0.0.0:8080\".";
    let level =
        "the value of `level` needs quotes around it; use \"error\", \"warn\", \"info\", \"debug\" or \"trace\".";

    assert_eq!(
        mistake("no-quotes-own-line.toml", "[server]\nlisten = 0.0.0.0:8080\n"),
        format!("line 2, column 10: {listen}")
    );
    assert_eq!(
        mistake("no-quotes-one-line.toml", "server = { listen = 0.0.0.0:8080 }\n"),
        format!("line 1, column 21: {listen}")
    );
    assert_eq!(
        mistake("no-quotes-one-line-second.toml", "log = { level = \"info\" }\nserver = { listen = [::1]:8080 }\n"),
        format!("line 2, column 21: {listen}")
    );
    assert_eq!(
        mistake("no-quotes-one-line-level.toml", &format!("log = {{ level = info }}\n{MINIMAL}")),
        format!("line 1, column 17: {level}")
    );
    assert_eq!(
        mistake("no-quotes-own-line-level.toml", &format!("{MINIMAL}[log]\nlevel = info\n")),
        format!("line 9, column 9: {level}")
    );
    assert_eq!(
        mistake("no-quotes-one-line-host.toml", "database = { host = database }\n"),
        "line 1, column 21: the value of `host` needs quotes around it; write the value like \"database\"."
    );

    // With its quotes, the same table is accepted.
    let one_line = format!(
        "server = {{ listen = \"0.0.0.0:8080\", public_address = \"https://observatory.example.com\" }}\n{DATABASE}"
    );
    assert_eq!(load("quotes-one-line.toml", &one_line).server.listen.port(), 8080);
}
