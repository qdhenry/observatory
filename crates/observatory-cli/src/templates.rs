//! The texts of the install's files, filled with the answers.
//!
//! The templates are files in the crate's folder `templates/`, compiled into the program, so
//! that the host tool is one file and the templates change together with the code that fills
//! them. Each is plain text with places to fill:
//!
//! - `{{name}}` inside a line is replaced by a value.
//! - A line that holds only `{{name}}` is replaced by a block of lines, each with the
//!   indentation of that line. An empty block removes the line.
//!
//! The values put into a template are checked before: a hostname has letters, digits, hyphens
//! and dots only ([`crate::hostname`]), an image name follows Docker's grammar of a reference
//! ([`image`]), and a project name is `observatory-` and twelve small hex digits
//! ([`crate::record::Project`]). So no value can break the form of a file. The tests compare
//! each file with a stored example (`tests/golden/`) for each way of getting the certificate,
//! and run the stored examples through the real `docker compose config` and `caddy validate`
//! (`tests/real_tools.rs`).
//!
//! | File | Template | Holds |
//! |---|---|---|
//! | `settings.toml` | `templates/settings.toml` | The server's settings, read by `observatory-server serve --config` |
//! | `compose.yaml` | `templates/compose.yaml` | The five services: the https front, the server, the database, `admin` for the server's commands, and `reset` for the one of them that prints a secret and has no log |
//! | `Caddyfile` | `templates/Caddyfile` | The https front's file, formatted as `caddy fmt` writes it |
//! | `install.toml` | `templates/install.toml` | What the install set up, for the host tool's later commands |

use crate::VERSION;
use crate::hostname::Hostname;
use crate::record::Project;
use crate::secrets::DatabaseRole;
use crate::system::UserIds;

/// The image of the https front: Caddy 2, pinned by its tag and by the digest of its list for
/// every platform, as Docker Hub gave it on 2026-11-29.
pub const FRONT_IMAGE: &str =
    "caddy:2.11.9-alpine@sha256:003a97808e781aa9f7e75cc2f43d34d461099031faf5e20faefb9f61126836f0";

/// The image of the database: PostgreSQL 19, the same tag and digest that the gate's tests run
/// against (`scripts/with-test-database.sh`). The two move together.
pub const DATABASE_IMAGE: &str =
    "postgres:19.0-trixie@sha256:4ea94de574c17f0372722806c949757050fbb1cd7648410fe45d6bba275cc00e";

/// An image that the install runs exactly as pinned, under a tag of its own.
///
/// The container file names the image by [`Pinned::local`], a tag that only this tool makes,
/// so that no tag a person uses is moved, and Compose never downloads an image
/// (`pull_policy: never`). The install makes the tag from the pinned reference when it downloads
/// the image, or finds it in an images file of `deploy/build.sh`, and in both cases runs the
/// image only when Docker's id of it is one of [`Pinned::ids`].
///
/// Docker's id of an image differs between its two stores of images: the containerd store gives
/// the digest of the list of platforms, or of one platform's manifest when the image came from a
/// file with one platform; the older store gives the digest of the platform's configuration. All
/// of them follow from the pinned digest at the registry, which names the list, which names each
/// manifest, which names its configuration; so a match on any of them is as strong as the pin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Pinned {
    /// What a sentence calls the image, such as `Caddy`.
    pub name: &'static str,
    /// The image at Docker Hub, by its tag and the digest of its list of platforms.
    pub reference: &'static str,
    /// The tag of this tool's own that the container file names.
    pub local: &'static str,
    /// The ids that Docker may give the pinned image: the list's digest, then for linux/amd64 and
    /// linux/arm64 the manifest's digest and the configuration's digest.
    pub ids: [&'static str; 5],
}

/// The https front's image, pinned: Caddy 2.11.9 on Alpine. The digests were read from Docker Hub
/// on 2026-11-29 (`docker buildx imagetools inspect --raw`).
pub const FRONT: Pinned = Pinned {
    name: "Caddy",
    reference: FRONT_IMAGE,
    local: "observatory-front:2.11.9-alpine",
    ids: [
        "sha256:003a97808e781aa9f7e75cc2f43d34d461099031faf5e20faefb9f61126836f0",
        "sha256:fc9cbc100585871d18d4e451cca7021785c90a7006087427ae5ceb3e4efe6424",
        "sha256:5813f7eb9b94fac4970f9f576695fe1ed1d53d41586fd3eaa350caf7c4627d9c",
        "sha256:9ee998103a2bc0d4392bbe9738b4069da1562d6920b3cd8088cfd098a8270120",
        "sha256:6e5bf6e6409f03049c41cf4b4c29fbd27b21c8551a900bdbceef3c3a5890b9df",
    ],
};

/// The database's image, pinned: PostgreSQL 19.0 on Debian 13, read as for [`FRONT`].
pub const DATABASE: Pinned = Pinned {
    name: "PostgreSQL",
    reference: DATABASE_IMAGE,
    local: "observatory-database:19.0-trixie",
    ids: [
        "sha256:4ea94de574c17f0372722806c949757050fbb1cd7648410fe45d6bba275cc00e",
        "sha256:3fb624f672a1cb628d0bdc0f533cffad31345421eedf16ab1f85ed1ea0d07d2e",
        "sha256:d4bc84774caeb69f85d1453368c340824392d6ca9bca20ba8594b7f47ffa39e2",
        "sha256:7a2d71c02bf63a2296900a86e9a2c889a3eea22f9004e1ea343ceb4586aa57e6",
        "sha256:0b9282c26220c9d285240dd8bc8158c6faac4fa49ddfb76d3b335b2215239f60",
    ],
};

/// The port that the server listens on inside its container.
pub const SERVER_PORT: u16 = 8080;

/// The user and group that the server's container runs as in an install made by root.
///
/// The container file sets it, whatever user the image names, and the install gives the
/// database password files to it. Docker mounts a secret from a file as the file is on the
/// server, with its owner and its mode (Compose ignores `uid`, `gid` and `mode` for such a
/// secret outside Swarm), so on Linux only this user, and root, can read a password inside a
/// container. On Docker Desktop for macOS the files reach the containers through its file
/// sharing, which does not keep owners: there any user in a container can read them. 65532 is
/// the user `nonroot` of the distroless images; the install refuses a server where an account
/// has that number ([`crate::checks::server_account`]). When a user other than root runs
/// `install --local`, the server runs as that user instead.
pub const SERVER_USER: UserIds = UserIds::new(65532, 65532);

/// The database's host in the server's settings: the name of its service in the container
/// file, on the internal network `database`.
pub const DATABASE_HOST: &str = "database";

/// The port of PostgreSQL inside the database's container.
pub const DATABASE_PORT: u16 = 5432;

/// The database of an install, which the server's `admin prepare` makes
/// (`observatory_server::db::INSTALL_DATABASE`).
pub const DATABASE_NAME: &str = "observatory";

/// Where a container finds a Docker secret.
pub const SECRETS_IN_CONTAINER: &str = "/run/secrets";

/// Where the server and its commands find the settings file inside their containers. The
/// container file mounts `settings.toml` there.
pub const SETTINGS_IN_CONTAINER: &str = "/etc/observatory/settings.toml";

/// Where the server's image holds the program `observatory-server` (`deploy/Dockerfile`).
///
/// The image's entrypoint is this program; a command run inside the running container, and the
/// container's health check, name it.
pub const PROGRAM_IN_IMAGE: &str = "/usr/local/bin/observatory-server";

/// Where the server's image holds the packaged web app (`deploy/Dockerfile`), which the settings
/// name (`observatory_server::settings::WEB_APP_IN_IMAGE`).
pub const WEB_APP_IN_IMAGE: &str = "/usr/share/observatory/web-app";

/// The most characters of the name part of an image reference, by Docker's rules.
const LONGEST_IMAGE_NAME: usize = 255;

/// The most characters of a tag, by Docker's rules.
const LONGEST_TAG: usize = 128;

/// The default image of the server: built by this repository, with the host tool's version.
#[must_use]
pub fn default_server_image() -> String {
    format!("observatory-server:{VERSION}")
}

/// The image reference `text`, when it follows Docker's grammar of a reference
/// (`github.com/distribution/reference`): `[domain/]path[:tag][@digest]`.
///
/// - A path is components of small letters and digits, joined by `/`. Inside a component, a
///   `.`, a `_`, two `_` or any number of `-` may join two runs of letters and digits.
/// - The first component is a domain when there is more than one and it has a `.` or a `:`, or
///   is `localhost`: parts of letters, digits and inner hyphens joined by `.`, and an optional
///   `:` and port.
/// - A tag is 1 to 128 letters, digits, `_`, `.` and `-`, and does not start with `.` or `-`.
/// - A digest is an algorithm, `:`, and at least 32 hexadecimal digits; for `sha256`, exactly 64.
///
/// A domain written as a bracketed IPv6 address is refused.
///
/// # Errors
///
/// Fails with a sentence when the text is no such reference.
pub fn image(text: &str) -> Result<String, String> {
    if is_reference(text) {
        Ok(text.to_owned())
    } else {
        Err(format!(
            "{:?} is not the name of an image; give a name such as observatory-server:{VERSION}.",
            crate::on_one_line(text)
        ))
    }
}

/// Whether `text` is an image reference by Docker's grammar.
fn is_reference(text: &str) -> bool {
    let (rest, digest) = match text.split_once('@') {
        Some((rest, digest)) => (rest, Some(digest)),
        None => (text, None),
    };
    if digest.is_some_and(|digest| !is_digest(digest)) {
        return false;
    }
    // The tag follows the last `:` after the last `/`; a `:` before it belongs to a domain's port.
    let after_slash = rest.rfind('/').map_or(0, |slash| slash.saturating_add(1));
    let last_part = rest.get(after_slash..).unwrap_or_default();
    let (name, tag) = last_part.rfind(':').map_or((rest, None), |colon| {
        (
            rest.get(..after_slash.saturating_add(colon)).unwrap_or_default(),
            Some(last_part.get(colon.saturating_add(1)..).unwrap_or_default()),
        )
    });
    if tag.is_some_and(|tag| !is_tag(tag)) {
        return false;
    }
    !name.is_empty() && name.len() <= LONGEST_IMAGE_NAME && is_name(name)
}

/// Whether `name` is `[domain/]path`.
fn is_name(name: &str) -> bool {
    let parts: Vec<&str> = name.split('/').collect();
    let (domain, path) = match parts.split_first() {
        Some((first, path))
            if !path.is_empty() && (first.contains('.') || first.contains(':') || *first == "localhost") =>
        {
            (Some(*first), path)
        }
        _ => (None, parts.as_slice()),
    };
    domain.is_none_or(is_domain) && !path.is_empty() && path.iter().all(|component| is_path_component(component))
}

/// Whether `domain` is `host[:port]`, the host of letters, digits and inner hyphens joined by dots.
fn is_domain(domain: &str) -> bool {
    let (host, port) = match domain.split_once(':') {
        Some((host, port)) => (host, Some(port)),
        None => (domain, None),
    };
    let label = |label: &str| {
        !label.is_empty()
            && label.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            && !label.starts_with('-')
            && !label.ends_with('-')
    };
    port.is_none_or(|port| !port.is_empty() && port.bytes().all(|byte| byte.is_ascii_digit()))
        && host.split('.').all(label)
}

/// Whether `component` is runs of small letters and digits joined by `.`, `_`, `__` or `-`s.
fn is_path_component(component: &str) -> bool {
    let alphanumeric = |byte: &u8| byte.is_ascii_lowercase() || byte.is_ascii_digit();
    let bytes = component.as_bytes();
    let mut at = 0_usize;
    loop {
        // A run of letters and digits.
        let run = bytes.get(at..).unwrap_or_default().iter().take_while(|byte| alphanumeric(byte)).count();
        if run == 0 {
            return false;
        }
        at = at.saturating_add(run);
        let Some(&separator) = bytes.get(at) else { return true };
        let length = match separator {
            b'_' if bytes.get(at.saturating_add(1)) == Some(&b'_') => 2,
            b'.' | b'_' => 1,
            b'-' => bytes.get(at..).unwrap_or_default().iter().take_while(|byte| **byte == b'-').count(),
            _ => return false,
        };
        at = at.saturating_add(length);
    }
}

/// Whether `tag` is a tag: a word character first, then word characters, `.` and `-`.
fn is_tag(tag: &str) -> bool {
    let word = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_';
    tag.len() <= LONGEST_TAG
        && tag.bytes().next().is_some_and(word)
        && tag.bytes().all(|byte| word(byte) || matches!(byte, b'.' | b'-'))
}

/// Whether `digest` is `algorithm:hex`.
fn is_digest(digest: &str) -> bool {
    let Some((algorithm, hex)) = digest.split_once(':') else { return false };
    let component = |part: &str| {
        part.bytes().next().is_some_and(|byte| byte.is_ascii_alphabetic())
            && part.bytes().all(|byte| byte.is_ascii_alphanumeric())
    };
    let algorithm_ok = algorithm.split(['+', '.', '_', '-']).all(component);
    let hex_ok = hex.len() >= 32 && hex.bytes().all(|byte| byte.is_ascii_hexdigit());
    algorithm_ok && hex_ok && (algorithm != "sha256" || hex.len() == 64)
}

/// How the https front gets its certificate, with what it needs.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum Site<'a> {
    /// The automatic certificate for the hostname.
    Automatic(&'a Hostname),
    /// The company's own certificate for the hostname.
    Own(&'a Hostname),
    /// No certificate: `http://localhost`, on this port of the machine.
    Local {
        /// The port of the machine.
        port: u16,
        /// Whether the machine has the IPv6 address `::1`, where the trial is published too.
        ipv6: bool,
    },
}

impl Site<'_> {
    /// The address that people open.
    #[must_use]
    pub fn address(&self) -> String {
        match self {
            Self::Automatic(hostname) | Self::Own(hostname) => format!("https://{hostname}"),
            Self::Local { port: 80, .. } => "http://localhost".to_owned(),
            Self::Local { port, .. } => format!("http://localhost:{port}"),
        }
    }

    /// The word for the certificate in `install.toml`.
    const fn certificate(&self) -> &'static str {
        match self {
            Self::Automatic(_) => "automatic",
            Self::Own(_) => "own",
            Self::Local { .. } => "none",
        }
    }
}

/// Everything the files are filled with.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub struct Answers<'a> {
    /// How the front gets its certificate.
    pub site: Site<'a>,
    /// The install's Compose project.
    pub project: &'a Project,
    /// The image of the server.
    pub server_image: &'a str,
    /// The user and group that the server's container runs as.
    pub server_user: UserIds,
}

impl<'a> Answers<'a> {
    /// The answers.
    #[must_use]
    pub const fn new(site: Site<'a>, project: &'a Project, server_image: &'a str, server_user: UserIds) -> Self {
        Self { site, project, server_image, server_user }
    }
}

/// What fills a place in a template.
enum Fill<'a> {
    /// A value inside a line.
    Text(&'a str),
    /// A block of lines in place of a line.
    Lines(&'a [String]),
}

/// The template with each place filled. A place without a value stays as it is, which the
/// tests would find.
fn fill(template: &str, values: &[(&str, Fill<'_>)]) -> String {
    let mut text = String::with_capacity(template.len());
    for line in template.lines() {
        let trimmed = line.trim_start();
        let indentation = line.get(..line.len().saturating_sub(trimmed.len())).unwrap_or_default();
        let block = values.iter().find_map(|(name, value)| match value {
            Fill::Lines(lines) if trimmed == format!("{{{{{name}}}}}") => Some(*lines),
            _ => None,
        });
        if let Some(lines) = block {
            for inner in lines {
                // An empty line of a block stays empty, without the indentation.
                if !inner.is_empty() {
                    text.push_str(indentation);
                    text.push_str(inner);
                }
                text.push('\n');
            }
            continue;
        }
        let mut line = line.to_owned();
        for (name, value) in values {
            if let Fill::Text(value) = value {
                line = line.replace(&format!("{{{{{name}}}}}"), value);
            }
        }
        text.push_str(&line);
        text.push('\n');
    }
    text
}

/// The server's settings file. Its `public_address` is the address that people open
/// ([`Site::address`]), as the server compares it with the `Host` and the `Origin` of each request.
#[must_use]
pub fn settings(answers: &Answers<'_>) -> String {
    let port = SERVER_PORT.to_string();
    let address = answers.site.address();
    let database_port = DATABASE_PORT.to_string();
    fill(
        include_str!("../templates/settings.toml"),
        &[
            ("server_port", Fill::Text(&port)),
            ("public_address", Fill::Text(&address)),
            ("web_app", Fill::Text(WEB_APP_IN_IMAGE)),
            ("database_host", Fill::Text(DATABASE_HOST)),
            ("database_port", Fill::Text(&database_port)),
            ("database_name", Fill::Text(DATABASE_NAME)),
            ("app_password_secret", Fill::Text(DatabaseRole::App.secret_name())),
        ],
    )
}

/// Lines of text, owned.
fn lines(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| (*text).to_owned()).collect()
}

/// The https front's file.
///
/// A local trial serves `http://localhost` alone, because the server answers only at the host of
/// its `public_address` ([`Site::address`]), and a passkey needs a name, not an address. The
/// machine's own addresses, `127.0.0.1`, and `::1` where the front is published there, send the
/// browser to the same path at that public address, with its port. A request with any other name
/// is cut off, so that a web page elsewhere cannot reach the trial through a name that points here.
#[must_use]
pub fn caddyfile(answers: &Answers<'_>) -> String {
    let (global, site, tls, other_hosts): (Vec<String>, String, Vec<String>, Vec<String>) = match answers.site {
        Site::Automatic(hostname) => (Vec::new(), hostname.to_string(), Vec::new(), Vec::new()),
        Site::Own(hostname) => (
            lines(&["# The company's own certificate: the front asks no outside party about it.", "ocsp_stapling off"]),
            hostname.to_string(),
            vec![format!("tls {CERTIFICATE_IN_FRONT} /run/secrets/{TLS_KEY_SECRET}")],
            Vec::new(),
        ),
        Site::Local { ipv6, .. } => {
            let machine = if ipv6 { "http://127.0.0.1, http://[::1]" } else { "http://127.0.0.1" };
            let mut other_hosts = lines(&[
                "",
                "# The server answers at localhost alone, and passkeys need a name, not an address.",
                "# So the machine's own addresses send the browser to the same path at localhost.",
            ]);
            other_hosts.extend([format!("{machine} {{"), format!("\tredir {}{{uri}}", answers.site.address())]);
            other_hosts.extend(lines(&[
                "}",
                "",
                "# Any other name is refused, so that a web page elsewhere cannot reach the trial through a name of its own.",
                ":80 {",
                "\tabort",
                "}",
            ]));
            (
                lines(&["# A trial on this machine has no certificate.", "auto_https off"]),
                "http://localhost".to_owned(),
                Vec::new(),
                other_hosts,
            )
        }
    };
    let port = SERVER_PORT.to_string();
    fill(
        include_str!("../templates/Caddyfile"),
        &[
            ("global_options", Fill::Lines(&global)),
            ("site", Fill::Text(&site)),
            ("site_tls", Fill::Lines(&tls)),
            ("server_port", Fill::Text(&port)),
            ("other_hosts", Fill::Lines(&other_hosts)),
        ],
    )
}

/// Where the front finds the company's certificate inside its container.
const CERTIFICATE_IN_FRONT: &str = "/etc/caddy/certificate.pem";

/// The name of the Docker config that holds the company's certificate.
const TLS_CERTIFICATE_CONFIG: &str = "tls_certificate";

/// The name of the Docker secret that holds the company's key.
pub const TLS_KEY_SECRET: &str = "tls_key";

/// The blocks of the container file that differ between the ways of getting the certificate.
struct ComposeBlocks {
    /// The ports that the front publishes.
    front_ports: Vec<String>,
    /// The front's configs beside its Caddyfile: the company's certificate.
    front_configs: Vec<String>,
    /// The front's secrets: the company's key.
    front_secrets: Vec<String>,
    /// The config of the company's certificate.
    tls_config: Vec<String>,
    /// The secret of the company's key.
    tls_secret: Vec<String>,
}

impl ComposeBlocks {
    /// The blocks for `site`.
    fn of(site: Site<'_>) -> Self {
        let front_ports = match site {
            Site::Automatic(_) | Site::Own(_) => vec!["- \"80:80\"".to_owned(), "- \"443:443\"".to_owned()],
            // The machine's own addresses only: no other machine can reach a trial. Both of
            // them, so that `localhost` leads here whichever of the two the browser takes.
            Site::Local { port, ipv6: true } => {
                vec![format!("- \"127.0.0.1:{port}:80\""), format!("- \"[::1]:{port}:80\"")]
            }
            Site::Local { port, ipv6: false } => vec![format!("- \"127.0.0.1:{port}:80\"")],
        };
        if !matches!(site, Site::Own(_)) {
            return Self {
                front_ports,
                front_configs: Vec::new(),
                front_secrets: Vec::new(),
                tls_config: Vec::new(),
                tls_secret: Vec::new(),
            };
        }
        Self {
            front_ports,
            front_configs: vec![
                format!("- source: {TLS_CERTIFICATE_CONFIG}"),
                format!("  target: {CERTIFICATE_IN_FRONT}"),
            ],
            front_secrets: vec!["secrets:".to_owned(), format!("  - {TLS_KEY_SECRET}")],
            tls_config: vec![format!("{TLS_CERTIFICATE_CONFIG}:"), "  file: ./tls/certificate.pem".to_owned()],
            tls_secret: vec![format!("{TLS_KEY_SECRET}:"), "  file: ./secrets/tls-key.pem".to_owned()],
        }
    }
}

/// The container file.
#[must_use]
pub fn compose(answers: &Answers<'_>) -> String {
    let blocks = ComposeBlocks::of(answers.site);
    let user = format!("{}:{}", answers.server_user.uid, answers.server_user.gid);
    let text = fill(
        include_str!("../templates/compose.yaml"),
        &[
            ("project", Fill::Text(answers.project.as_str())),
            ("front_image", Fill::Text(FRONT.local)),
            ("front_ports", Fill::Lines(&blocks.front_ports)),
            ("front_configs", Fill::Lines(&blocks.front_configs)),
            ("front_secrets", Fill::Lines(&blocks.front_secrets)),
            ("server_image", Fill::Text(answers.server_image)),
            ("server_user", Fill::Text(&user)),
            ("program", Fill::Text(PROGRAM_IN_IMAGE)),
            ("database_image", Fill::Text(DATABASE.local)),
            ("tls_config", Fill::Lines(&blocks.tls_config)),
            ("tls_secret", Fill::Lines(&blocks.tls_secret)),
        ],
    );
    debug_assert!(DatabaseRole::ALL.iter().all(|role| text.contains(role.secret_name())));
    text
}

/// The record of what the install set up.
#[must_use]
pub fn record(answers: &Answers<'_>) -> String {
    let address = answers.site.address();
    fill(
        include_str!("../templates/install.toml"),
        &[
            ("version", Fill::Text(VERSION)),
            ("project", Fill::Text(answers.project.as_str())),
            ("address", Fill::Text(&address)),
            ("certificate", Fill::Text(answers.site.certificate())),
            ("server_image", Fill::Text(answers.server_image)),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::{
        Answers, DATABASE_IMAGE, FRONT_IMAGE, Fill, SERVER_USER, Site, caddyfile, compose, fill, image, record,
        settings,
    };
    use crate::hostname::Hostname;
    use crate::record::Project;
    use crate::system::UserIds;

    fn project() -> Project {
        Project::parse("observatory-0123456789ab").unwrap()
    }

    #[test]
    fn a_place_in_a_line_takes_a_value_and_a_place_alone_on_its_line_takes_a_block() {
        let block = ["a: 1".to_owned(), String::new(), "b: 2".to_owned()];
        let text = fill(
            "x: {{x}}\n  {{block}}\n  {{empty}}\nend {{x}}\n",
            &[("x", Fill::Text("7")), ("block", Fill::Lines(&block)), ("empty", Fill::Lines(&[]))],
        );
        assert_eq!(text, "x: 7\n  a: 1\n\n  b: 2\nend 7\n");
    }

    #[test]
    fn every_place_of_every_template_is_filled() {
        let hostname = Hostname::parse("observatory.example.com").unwrap();
        let project = project();
        for site in [Site::Automatic(&hostname), Site::Own(&hostname), Site::Local { port: 80, ipv6: true }] {
            let answers = Answers::new(site, &project, "observatory-server:0.1.0", SERVER_USER);
            for text in [settings(&answers), caddyfile(&answers), compose(&answers), record(&answers)] {
                assert!(!text.contains("{{"), "{text}");
            }
        }
    }

    #[test]
    fn the_address_has_no_port_for_80_and_https_for_a_hostname() {
        let hostname = Hostname::parse("observatory.example.com").unwrap();
        assert_eq!(Site::Automatic(&hostname).address(), "https://observatory.example.com");
        assert_eq!(Site::Own(&hostname).address(), "https://observatory.example.com");
        assert_eq!(Site::Local { port: 80, ipv6: true }.address(), "http://localhost");
        assert_eq!(Site::Local { port: 8081, ipv6: false }.address(), "http://localhost:8081");
    }

    #[test]
    fn a_local_trial_publishes_its_port_on_both_of_the_machines_own_addresses_when_it_has_both() {
        let project = project();
        let both = compose(&Answers::new(
            Site::Local { port: 8081, ipv6: true },
            &project,
            "observatory-server:0.1.0",
            UserIds::new(501, 20),
        ));
        assert!(both.contains("      - \"127.0.0.1:8081:80\"\n      - \"[::1]:8081:80\"\n"), "{both}");
        assert!(!both.contains("443"), "{both}");
        assert!(both.contains("user: \"501:20\""), "{both}");
        let only_ipv4 = compose(&Answers::new(
            Site::Local { port: 8081, ipv6: false },
            &project,
            "observatory-server:0.1.0",
            UserIds::new(501, 20),
        ));
        assert!(only_ipv4.contains("      - \"127.0.0.1:8081:80\"\n"), "{only_ipv4}");
        assert!(!only_ipv4.contains("[::1]"), "{only_ipv4}");
    }

    #[test]
    fn the_local_front_serves_localhost_alone_sends_the_machines_addresses_there_and_cuts_off_every_other_name() {
        let project = project();
        for (port, ipv6, machine, address) in [
            (80, true, "http://127.0.0.1, http://[::1]", "http://localhost"),
            (8081, true, "http://127.0.0.1, http://[::1]", "http://localhost:8081"),
            (8081, false, "http://127.0.0.1", "http://localhost:8081"),
        ] {
            let answers = Answers::new(Site::Local { port, ipv6 }, &project, "x", SERVER_USER);
            let text = caddyfile(&answers);
            // Only localhost reaches the server: the one name that the server's settings name.
            assert!(text.contains("\nhttp://localhost {\n\treverse_proxy server:8080\n}\n"), "{text}");
            assert_eq!(text.matches("reverse_proxy").count(), 1, "{text}");
            assert!(settings(&answers).contains(&format!("public_address = \"{address}\"\n")));
            // The machine's addresses send the browser to the same path there, with the port.
            assert!(text.contains(&format!("\n{machine} {{\n\tredir {address}{{uri}}\n}}\n")), "{text}");
            assert_eq!(text.contains("[::1]"), ipv6, "{text}");
            assert!(text.contains("\n:80 {\n\tabort\n}\n"), "{text}");
        }
    }

    #[test]
    fn the_front_asks_no_outside_party_about_the_companys_certificate() {
        let hostname = Hostname::parse("observatory.example.com").unwrap();
        let project = project();
        let own = caddyfile(&Answers::new(Site::Own(&hostname), &project, "x", SERVER_USER));
        assert!(own.contains("\n\tocsp_stapling off\n"), "{own}");
        let automatic = caddyfile(&Answers::new(Site::Automatic(&hostname), &project, "x", SERVER_USER));
        assert!(!automatic.contains("ocsp_stapling"), "{automatic}");
        for text in [own, automatic] {
            assert!(text.contains("\n\tadmin off\n"), "{text}");
        }
    }

    #[test]
    fn the_images_are_pinned_by_tag_and_digest() {
        for pinned in [FRONT_IMAGE, DATABASE_IMAGE] {
            let (tag, digest) = pinned.split_once("@sha256:").unwrap();
            assert!(tag.contains(':'), "{pinned}");
            assert_eq!(digest.len(), 64, "{pinned}");
            assert!(digest.bytes().all(|byte| byte.is_ascii_hexdigit()), "{pinned}");
            assert!(image(pinned).is_ok(), "{pinned}");
        }
        assert!(FRONT_IMAGE.starts_with("caddy:2."));
        assert!(DATABASE_IMAGE.starts_with("postgres:19."));
    }

    #[test]
    fn each_pinned_image_has_a_tag_of_its_own_and_its_ids_follow_from_its_pin() {
        for pinned in [super::FRONT, super::DATABASE] {
            let (tagged, digest) = pinned.reference.split_once('@').unwrap();
            let (_, tag) = tagged.split_once(':').unwrap();
            assert_eq!(pinned.ids[0], digest, "the first id is the pinned list");
            assert!(pinned.local.starts_with("observatory-") && pinned.local.ends_with(&format!(":{tag}")));
            for id in pinned.ids {
                assert!(id.starts_with("sha256:") && id.len() == 71, "{id}");
            }
            let project = project();
            let text = compose(&Answers::new(Site::Local { port: 80, ipv6: true }, &project, "x", SERVER_USER));
            assert!(text.contains(&format!("    image: {}\n    pull_policy: never\n", pinned.local)), "{text}");
            assert!(!text.contains(pinned.reference), "{text}");
        }
        let project = project();
        let text = compose(&Answers::new(Site::Local { port: 80, ipv6: true }, &project, "x", SERVER_USER));
        assert_eq!(text.matches("pull_policy: never").count(), 5, "no service downloads its image: {text}");
    }

    #[test]
    fn the_database_image_is_the_one_the_gate_tests_against() {
        let script = include_str!("../../../scripts/with-test-database.sh");
        assert!(
            script.contains(&format!("POSTGRES_IMAGE=\"{DATABASE_IMAGE}\"")),
            "scripts/with-test-database.sh pins another image"
        );
    }

    #[test]
    fn an_image_reference_follows_dockers_grammar() {
        for name in [
            "observatory-server:0.1.0",
            "a",
            "observatory_server",
            "observatory__server",
            "observatory---server",
            "ops/observatory-server",
            "registry.example.com:5000/ops/observatory-server:1.0",
            "localhost/observatory-server",
            "localhost:5000/observatory-server",
            "observatory-server@sha256:003a97808e781aa9f7e75cc2f43d34d461099031faf5e20faefb9f61126836f0",
            "observatory-server:1.0@sha256:003a97808e781aa9f7e75cc2f43d34d461099031faf5e20faefb9f61126836f0",
            "observatory-server:_latest",
            "Registry.Example.com/ops/x",
        ] {
            assert_eq!(image(name), Ok(name.to_owned()), "{name:?}");
        }
        for name in [
            "",
            "-",
            "a:",
            "@x",
            "a@sha256:abc",
            "a@sha256:003a97808e781aa9f7e75cc2f43d34d4",
            "a:-tag",
            "a:.tag",
            "Observatory-server",
            "observatory-server-",
            "observatory..server",
            "observatory._server",
            "/observatory",
            "ops//observatory",
            "name with space",
            "name\"quote",
            "name\nline",
            "[::1]:5000/observatory",
            "registry-.example.com/x",
            "registry.example.com:/x",
            &format!("a:{}", "t".repeat(129)),
            &"a".repeat(256),
        ] {
            assert!(image(name).is_err(), "{name:?}");
        }
        assert_eq!(
            image("bad name"),
            Err(format!(
                "\"bad name\" is not the name of an image; give a name such as observatory-server:{}.",
                crate::VERSION
            ))
        );
    }

    #[test]
    fn the_server_image_is_quoted_in_the_container_file() {
        let project = project();
        let text = compose(&Answers::new(Site::Local { port: 80, ipv6: false }, &project, "ops/x:1", SERVER_USER));
        // The server, and the two containers of its commands.
        assert_eq!(text.matches("    image: \"ops/x:1\"\n").count(), 3, "{text}");
    }

    #[test]
    fn the_settings_the_install_writes_are_read_by_the_servers_own_reader_for_every_route() {
        let hostname = Hostname::parse("observatory.example.com").unwrap();
        let project = project();
        let folder = crate::fake::TempFolder::new("settings");
        let path = folder.path().join("settings.toml");
        for (site, address) in [
            (Site::Automatic(&hostname), "https://observatory.example.com"),
            (Site::Own(&hostname), "https://observatory.example.com"),
            (Site::Local { port: 80, ipv6: true }, "http://localhost"),
            (Site::Local { port: 8081, ipv6: false }, "http://localhost:8081"),
        ] {
            let answers = Answers::new(site, &project, "observatory-server:0.1.0", SERVER_USER);
            // The address that the install prints, the server compares with each request.
            assert_eq!(site.address(), address);
            std::fs::write(&path, settings(&answers)).unwrap();
            let read = observatory_server::settings::Settings::from_file(&path).expect("the server reads the settings");
            assert_eq!(read.server.listen.to_string(), "0.0.0.0:8080");
            assert_eq!(read.server.public_address.to_string(), address);
            // The web app where the image holds it, which is where the server's own constant says.
            assert_eq!(read.server.web_app.as_deref(), Some(std::path::Path::new(super::WEB_APP_IN_IMAGE)));
            assert_eq!(super::WEB_APP_IN_IMAGE, observatory_server::settings::WEB_APP_IN_IMAGE);
            let database = read.database.expect("the table [database]");
            assert_eq!(database.host, "database");
            assert_eq!(database.port, 5432);
            assert_eq!(database.name.as_str(), "observatory");
            assert_eq!(database.password_file, std::path::PathBuf::from("/run/secrets/database_app_password"));
        }
    }

    #[test]
    fn the_server_has_a_health_check_by_its_own_program_and_the_front_waits_until_it_passes() {
        let project = project();
        let text = compose(&Answers::new(Site::Local { port: 80, ipv6: true }, &project, "x", SERVER_USER));
        let probe = format!(
            "      test: [\"CMD\", \"{}\", \"healthcheck\", \"--config\", \"{}\"]\n",
            super::PROGRAM_IN_IMAGE,
            super::SETTINGS_IN_CONTAINER
        );
        assert!(text.contains(&probe), "{text}");
        // More than the 5 seconds that /readyz waits for the database.
        assert!(text.contains(&format!("{probe}      interval: 30s\n      timeout: 10s\n")), "{text}");
        assert!(text.contains("    depends_on:\n      server:\n        condition: service_healthy\n"), "{text}");
        assert!(text.contains(&format!("        target: {}\n", super::SETTINGS_IN_CONTAINER)), "{text}");
    }

    #[test]
    fn the_image_holds_the_program_and_the_web_app_where_the_files_name_them() {
        let dockerfile = include_str!("../../../deploy/Dockerfile");
        assert!(
            dockerfile.contains(&format!("/out/${{TARGETARCH}}/observatory-server {}\n", super::PROGRAM_IN_IMAGE)),
            "deploy/Dockerfile puts the program elsewhere"
        );
        assert!(dockerfile.contains(&format!("ENTRYPOINT [\"{}\"]\n", super::PROGRAM_IN_IMAGE)));
        assert!(
            dockerfile.contains(&format!("/out/Observatory/ {}/\n", super::WEB_APP_IN_IMAGE)),
            "deploy/Dockerfile puts the web app elsewhere"
        );
        assert!(dockerfile.contains(&format!("USER {}:{}\n", SERVER_USER.uid, SERVER_USER.gid)));
    }

    #[test]
    fn the_database_settings_name_what_the_container_file_holds() {
        let hostname = Hostname::parse("observatory.example.com").unwrap();
        let project = project();
        let answers = Answers::new(Site::Automatic(&hostname), &project, "observatory-server:0.1.0", SERVER_USER);
        let compose = compose(&answers);
        // The database's service, and the secret that the server and its commands get.
        assert!(compose.contains("\n  database:\n    image: "), "{compose}");
        assert!(compose.contains("      - database_app_password\n"), "{compose}");
        assert_eq!(observatory_server::db::INSTALL_DATABASE, super::DATABASE_NAME);
    }

    /// The lines of the service `name` in the container file `text`: from its name to the next
    /// line that is not its own.
    fn service<'a>(text: &'a str, name: &str) -> &'a str {
        let start = text.find(&format!("\n  {name}:\n")).expect("the file has the service");
        let own = text.get(start.saturating_add(1)..).unwrap_or_default();
        let end = own
            .match_indices('\n')
            .map(|(at, _)| at.saturating_add(1))
            .find(|at| own.get(*at..).is_some_and(|rest| !rest.starts_with("    ") && !rest.starts_with('\n')))
            .unwrap_or(own.len());
        own.get(..end).unwrap_or_default()
    }

    /// Docker writes what a container with a log prints into the container's log file. The reset
    /// code is printed by a one-off container, so that container must have no log.
    #[test]
    fn the_container_that_prints_the_reset_code_logs_nowhere_and_holds_the_application_s_password_alone() {
        let project = project();
        let text = compose(&Answers::new(Site::Local { port: 80, ipv6: true }, &project, "x", SERVER_USER));
        let reset = service(&text, crate::start::RESET_SERVICE);
        assert!(reset.contains("\n    logging:\n      driver: none\n"), "{reset}");
        assert!(reset.contains("\n    secrets:\n      - database_app_password\n    networks:\n"), "{reset}");
        // Only a one-off run starts it, and it never comes back by itself.
        assert!(reset.contains("\n    profiles:\n      - admin\n    restart: \"no\"\n"), "{reset}");
        // Every other service has a log, and no other has none.
        assert_eq!(text.matches("      driver: none\n").count(), 1, "{text}");
        for name in ["front", "server", "database", "admin"] {
            assert!(service(&text, name).contains("\n    logging:\n      driver: local\n"), "{name}");
        }
    }
}
