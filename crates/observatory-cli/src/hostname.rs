//! The hostname that people open Observatory at.
//!
//! Passkeys need a hostname and an https certificate that browsers trust; an IP address never
//! works (decision O18 of the spec). So the install takes a full hostname in DNS, such as
//! `observatory.example.com`, and checks three things:
//!
//! 1. Its form ([`Hostname::parse`]): ASCII letters, digits, hyphens and dots, at least two
//!    labels, no scheme, port, path or wildcard, and not an IP address. Capitals become small
//!    letters, and a dot at the end is dropped.
//! 2. That it resolves to an address ([`addresses`]).
//! 3. For the automatic certificate only ([`public_certificate_possible`]): that it is not a
//!    name for private networks (`.local`, `.internal`, `.home.arpa`, `.lan`, `.corp`, ...),
//!    which no public authority will name in a certificate. Then, whether at least one of its
//!    addresses, as this server's own resolver gives them, can be reached from the internet.
//!    When none can, that is a warning and not a refusal: the server's own hosts file often
//!    gives a private address for the server's name (Debian and Ubuntu write `127.0.1.1`), and a
//!    company's own DNS may answer otherwise than the public DNS that the authority asks.
//!    Whether the public address leads to this server, and whether ports 80 and 443 are open
//!    from outside, the tool cannot tell without a call outside the company's network; the start
//!    finds out.

use std::fmt;
use std::net::IpAddr;

use crate::on_one_line;
use crate::system::System;

/// The most characters a hostname has, by the rules of DNS.
const LONGEST: usize = 253;

/// The most characters a label (the part between two dots) has.
const LONGEST_LABEL: usize = 63;

/// Names for private networks, testing and documentation. No public certificate authority
/// issues a certificate for a name under them. `localhost`, `local`, `internal` and `home.arpa`
/// are the ones for which Caddy uses its own authority
/// (<https://caddyserver.com/docs/automatic-https>); `test`, `example` and `invalid` are
/// reserved by RFC 6761; `lan` and `corp` belong to no one in public DNS and are common inside
/// companies.
const PRIVATE_SUFFIXES: [&str; 9] =
    ["localhost", "local", "internal", "home.arpa", "lan", "corp", "test", "example", "invalid"];

/// A hostname of the right form: small ASCII letters, digits, hyphens and dots.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hostname(String);

impl Hostname {
    /// The hostname in `text`, when it has the right form.
    ///
    /// # Errors
    ///
    /// Fails with the reason when the text is empty, has a scheme, a path, a port or a
    /// wildcard, is an IP address, has a character other than an ASCII letter, a digit, a
    /// hyphen or a dot, has a label that is empty, too long or starts or ends with a hyphen, is
    /// too long, or has a single label.
    pub fn parse(text: &str) -> Result<Self, HostnameError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(HostnameError::Empty);
        }
        if text.contains("://") {
            return Err(HostnameError::WithScheme);
        }
        if text.parse::<IpAddr>().is_ok()
            || text.trim_start_matches('[').trim_end_matches(']').parse::<IpAddr>().is_ok()
        {
            return Err(HostnameError::IpAddress);
        }
        if text.contains('/') {
            return Err(HostnameError::WithPath);
        }
        if text.contains(':') {
            return Err(HostnameError::WithPort);
        }
        if text.contains('*') {
            return Err(HostnameError::Wildcard);
        }
        let name = text.strip_suffix('.').unwrap_or(text).to_ascii_lowercase();
        if !name.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'.')) {
            return Err(HostnameError::Letters(text.to_owned()));
        }
        if name.len() > LONGEST {
            return Err(HostnameError::TooLong);
        }
        for label in name.split('.') {
            if label.is_empty() || label.len() > LONGEST_LABEL || label.starts_with('-') || label.ends_with('-') {
                return Err(HostnameError::Label(label.to_owned()));
            }
        }
        if name == "localhost" || name.ends_with(".localhost") {
            return Err(HostnameError::Localhost);
        }
        if !name.contains('.') {
            return Err(HostnameError::OneLabel(name));
        }
        // An address such as 10.0.0.1 has the form of a name, but its last label is a number,
        // which no top-level domain is.
        if name.rsplit('.').next().is_some_and(|last| last.bytes().all(|byte| byte.is_ascii_digit())) {
            return Err(HostnameError::IpAddress);
        }
        Ok(Self(name))
    }

    /// The hostname as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether the name lies under a name that DNS reserves for private networks, testing or
    /// documentation, such as `observatory.internal`.
    #[must_use]
    pub fn is_private_name(&self) -> bool {
        // A name of one label is a private one too; `parse` refuses it before, but the rule holds.
        !self.0.contains('.')
            || PRIVATE_SUFFIXES
                .iter()
                .any(|suffix| self.0 == *suffix || self.0.strip_suffix(suffix).is_some_and(|rest| rest.ends_with('.')))
    }
}

impl fmt::Display for Hostname {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// Why a text is not a hostname the install can use. Each message is one sentence that says
/// what to type instead.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum HostnameError {
    /// Nothing was typed.
    Empty,
    /// It starts with `https://` or another scheme.
    WithScheme,
    /// It has a path.
    WithPath,
    /// It has a port.
    WithPort,
    /// It has a `*`.
    Wildcard,
    /// It is an IP address.
    IpAddress,
    /// It has a character outside the allowed ones. The text as typed.
    Letters(String),
    /// It is longer than 253 characters.
    TooLong,
    /// A label is empty, longer than 63 characters, or starts or ends with a hyphen.
    Label(String),
    /// It is `localhost`, or a name under it.
    Localhost,
    /// It has a single label, such as `observatory`.
    OneLabel(String),
}

impl fmt::Display for HostnameError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("Type the hostname that people will open, such as observatory.example.com."),
            Self::WithScheme => formatter
                .write_str("Type the hostname alone, without https:// in front, such as observatory.example.com."),
            Self::WithPath => formatter
                .write_str("Type the hostname alone, without a path after it, such as observatory.example.com."),
            Self::WithPort => {
                formatter.write_str("Type the hostname without a port; Observatory answers on the ports 80 and 443.")
            }
            Self::Wildcard => formatter
                .write_str("Type the one hostname that people will open, without a *, such as observatory.example.com."),
            Self::IpAddress => formatter.write_str(
                "An IP address cannot be used, because passkeys need a hostname; give the server a name in DNS and type that.",
            ),
            Self::Letters(text) => write!(
                formatter,
                "{:?} has a character that a hostname cannot hold; use the letters a to z, digits, hyphens and dots, and write a name with other letters in its xn-- form.",
                on_one_line(text)
            ),
            Self::TooLong => formatter.write_str("A hostname has at most 253 characters; type a shorter one."),
            Self::Label(label) => write!(
                formatter,
                "The part {:?} of the hostname cannot be used: each part between two dots has 1 to 63 characters, and starts and ends with a letter or a digit.",
                on_one_line(label)
            ),
            Self::Localhost => formatter.write_str(
                "localhost is this machine only; to try Observatory on this machine, run the install with --local, and otherwise type the server's hostname.",
            ),
            Self::OneLabel(name) => write!(
                formatter,
                "Type the full hostname, with its domain, such as {}.example.com.",
                on_one_line(name)
            ),
        }
    }
}

/// The addresses of `hostname`, or the sentence for a name without one.
///
/// # Errors
///
/// Fails when DNS, or the system's hosts file, gives no address for the name.
pub fn addresses(system: &dyn System, hostname: &Hostname) -> Result<Vec<IpAddr>, String> {
    match system.resolve(hostname.as_str()) {
        Ok(addresses) if !addresses.is_empty() => Ok(addresses),
        _ => Err(format!(
            "The hostname {hostname} has no address in DNS; add an A or AAAA record for it that points at this server, then try again."
        )),
    }
}

/// The addresses as the line of a passed check shows them: at most three, then how many more.
#[must_use]
pub fn shown(addresses: &[IpAddr]) -> String {
    let mut shown: Vec<String> = addresses.iter().take(3).map(IpAddr::to_string).collect();
    let more = addresses.len().saturating_sub(3);
    if more > 0 {
        shown.push(format!("{more} more"));
    }
    shown.join(", ")
}

/// Whether a public certificate authority can issue a certificate for `hostname` at these addresses.
///
/// `Ok(None)` when nothing speaks against it, `Ok(Some(warning))` when this server's resolver
/// gives no public address, which the module documentation explains.
///
/// # Errors
///
/// Fails when the name is one for private networks, which no public authority names.
pub fn public_certificate_possible(hostname: &Hostname, addresses: &[IpAddr]) -> Result<Option<String>, String> {
    if hostname.is_private_name() {
        return Err(format!(
            "{hostname} is a name for private networks, so no public certificate authority will issue a certificate for it; choose the company's own certificate."
        ));
    }
    if addresses.iter().copied().any(is_public) {
        return Ok(None);
    }
    Ok(Some(format!(
        "On this server {hostname} points at {}, which the internet cannot reach, often because of the server's own hosts file (Debian and Ubuntu write 127.0.1.1 there for the server's name) or a company DNS of its own; the certificate authority asks public DNS, so go on if the name's public record points at this server, and choose the company's own certificate otherwise.",
        shown(addresses)
    )))
}

/// Whether an address can be reached from the internet.
///
/// It must lie in none of the special ranges of the IANA registries for IPv4 and IPv6, such as
/// private, shared, loopback, link-local, documentation, benchmarking, multicast or reserved ones.
#[must_use]
pub fn is_public(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(address) => {
            let [first, second, third, _] = address.octets();
            let special = [
                first == 0,                                     // 0.0.0.0/8, this network
                first == 100 && (64..=127).contains(&second),   // 100.64.0.0/10, shared (carrier-grade NAT)
                first == 192 && second == 0 && third == 0,      // 192.0.0.0/24, protocol assignments
                first == 192 && second == 0 && third == 2,      // 192.0.2.0/24, documentation
                first == 192 && second == 88 && third == 99,    // 192.88.99.0/24, old 6to4 relays
                first == 198 && (second == 18 || second == 19), // 198.18.0.0/15, benchmarking
                first == 198 && second == 51 && third == 100,   // 198.51.100.0/24, documentation
                first == 203 && second == 0 && third == 113,    // 203.0.113.0/24, documentation
                first >= 224, // 224.0.0.0/4 multicast, 240.0.0.0/4 reserved, broadcast
                address.is_private() || address.is_loopback() || address.is_link_local(),
            ];
            !special.contains(&true)
        }
        IpAddr::V6(address) => {
            if let Some(mapped) = address.to_ipv4_mapped() {
                return is_public(IpAddr::V4(mapped));
            }
            let [first, second, ..] = address.segments();
            let special = [
                address.is_loopback() || address.is_unspecified(),
                first == 0x0064 && second == 0xff9b, // 64:ff9b::/96 and /48, translation to IPv4
                first == 0x0100,                     // 100::/64, discard
                first == 0x2001 && second == 0x0db8, // 2001:db8::/32, documentation
                first == 0x2001 && second < 0x0200,  // 2001::/23, protocol assignments
                first == 0x3fff && second < 0x1000,  // 3fff::/20, documentation
                first & 0xfe00 == 0xfc00,            // fc00::/7, unique local
                first & 0xffc0 == 0xfe80,            // fe80::/10, link-local
                first & 0xffc0 == 0xfec0,            // fec0::/10, the old site-local
                first & 0xff00 == 0xff00,            // ff00::/8, multicast
            ];
            !special.contains(&true)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::net::IpAddr;

    use super::{Hostname, HostnameError, addresses, is_public, public_certificate_possible, shown};
    use crate::fake::FakeSystem;

    fn ip(text: &str) -> IpAddr {
        text.parse().unwrap()
    }

    #[test]
    fn a_full_hostname_is_taken_in_small_letters_without_its_last_dot() {
        for (typed, kept) in [
            ("observatory.example.com", "observatory.example.com"),
            ("  Observatory.Example.COM.  ", "observatory.example.com"),
            ("ops-1.eu.example.co.uk", "ops-1.eu.example.co.uk"),
            ("xn--bcher-kva.example", "xn--bcher-kva.example"),
        ] {
            assert_eq!(Hostname::parse(typed).map(|name| name.as_str().to_owned()), Ok(kept.to_owned()), "{typed:?}");
        }
    }

    #[test]
    fn every_other_form_is_refused_with_what_to_type_instead() {
        for (typed, error) in [
            ("", HostnameError::Empty),
            ("   ", HostnameError::Empty),
            ("https://observatory.example.com", HostnameError::WithScheme),
            ("observatory.example.com/setup", HostnameError::WithPath),
            ("observatory.example.com:8443", HostnameError::WithPort),
            ("*.example.com", HostnameError::Wildcard),
            ("203.0.113.7", HostnameError::IpAddress),
            ("2001:db8::7", HostnameError::IpAddress),
            ("[2001:db8::7]", HostnameError::IpAddress),
            ("10.0.0", HostnameError::IpAddress),
            ("büro.example.com", HostnameError::Letters("büro.example.com".to_owned())),
            ("my_server.example.com", HostnameError::Letters("my_server.example.com".to_owned())),
            ("observatory..example.com", HostnameError::Label(String::new())),
            ("-observatory.example.com", HostnameError::Label("-observatory".to_owned())),
            ("localhost", HostnameError::Localhost),
            ("app.localhost", HostnameError::Localhost),
            ("observatory", HostnameError::OneLabel("observatory".to_owned())),
        ] {
            assert_eq!(Hostname::parse(typed), Err(error), "{typed:?}");
        }
        assert_eq!(
            Hostname::parse(&format!("{}.example.com", "a".repeat(64))),
            Err(HostnameError::Label("a".repeat(64)))
        );
        // 253 characters is the most; 263 is too many.
        assert!(Hostname::parse(&format!("{}com", "abcdefghi.".repeat(25))).is_ok());
        assert_eq!(Hostname::parse(&format!("{}com", "abcdefghi.".repeat(26))), Err(HostnameError::TooLong));
    }

    #[test]
    fn each_refusal_is_one_sentence() {
        for error in [
            HostnameError::Empty,
            HostnameError::WithScheme,
            HostnameError::WithPath,
            HostnameError::WithPort,
            HostnameError::Wildcard,
            HostnameError::IpAddress,
            HostnameError::Letters("a\nb".to_owned()),
            HostnameError::TooLong,
            HostnameError::Label("-a".to_owned()),
            HostnameError::Localhost,
            HostnameError::OneLabel("observatory".to_owned()),
        ] {
            let sentence = error.to_string();
            assert!(sentence.ends_with('.') && !sentence.contains('\n'), "{sentence}");
        }
        assert_eq!(
            HostnameError::OneLabel("observatory".to_owned()).to_string(),
            "Type the full hostname, with its domain, such as observatory.example.com."
        );
    }

    #[test]
    fn names_for_private_networks_are_known() {
        for name in [
            "observatory.internal",
            "server.local",
            "ops.home.arpa",
            "a.b.test",
            "example",
            "observatory.lan",
            "observatory.corp",
            "observatory",
        ] {
            let name = Hostname(name.to_owned());
            assert!(name.is_private_name(), "{name}");
        }
        for name in
            ["observatory.example.com", "internal.example.com", "mylocal.io", "contest.org", "plan.corporate.com"]
        {
            assert!(!Hostname(name.to_owned()).is_private_name(), "{name}");
        }
    }

    #[test]
    fn a_name_without_an_address_says_to_add_its_record() {
        let name = Hostname::parse("observatory.example.com").unwrap();
        assert_eq!(
            addresses(&FakeSystem::new().without_dns(), &name),
            Err("The hostname observatory.example.com has no address in DNS; add an A or AAAA record for it that points at this server, then try again.".to_owned())
        );
        assert_eq!(addresses(&FakeSystem::new(), &name), Ok(vec![ip("93.184.216.34")]));
    }

    #[test]
    fn the_automatic_certificate_needs_a_public_name_and_warns_without_a_public_address() {
        let name = Hostname::parse("observatory.example.com").unwrap();
        assert_eq!(public_certificate_possible(&name, &[ip("93.184.216.34")]), Ok(None));
        assert_eq!(public_certificate_possible(&name, &[ip("10.1.2.3"), ip("2606:4700::1111")]), Ok(None));
        // Debian's hosts file, and a company DNS of its own: a warning, and the person may go on.
        assert_eq!(
            public_certificate_possible(&name, &[ip("127.0.1.1"), ip("192.168.1.9")]),
            Ok(Some("On this server observatory.example.com points at 127.0.1.1, 192.168.1.9, which the internet cannot reach, often because of the server's own hosts file (Debian and Ubuntu write 127.0.1.1 there for the server's name) or a company DNS of its own; the certificate authority asks public DNS, so go on if the name's public record points at this server, and choose the company's own certificate otherwise.".to_owned()))
        );
        let private = Hostname::parse("observatory.internal").unwrap();
        assert_eq!(
            public_certificate_possible(&private, &[ip("93.184.216.34")]),
            Err("observatory.internal is a name for private networks, so no public certificate authority will issue a certificate for it; choose the company's own certificate.".to_owned())
        );
    }

    #[test]
    fn the_special_ranges_of_both_registries_are_not_public() {
        for address in [
            "0.1.2.3",
            "10.0.0.1",
            "172.16.5.4",
            "192.168.0.1",
            "100.64.0.1",
            "100.127.255.254",
            "127.0.0.1",
            "127.0.1.1",
            "169.254.1.1",
            "0.0.0.0",
            "192.0.0.8",
            "192.0.2.7",
            "192.88.99.1",
            "198.18.0.1",
            "198.19.255.1",
            "198.51.100.7",
            "203.0.113.7",
            "224.0.0.1",
            "239.255.255.250",
            "240.0.0.1",
            "255.255.255.255",
            "::",
            "::1",
            "64:ff9b::808:808",
            "100::1",
            "2001:db8::7",
            "2001::1",
            "3fff::1",
            "fd12:3456::1",
            "fe80::1",
            "fec0::1",
            "ff02::1",
            "::ffff:10.0.0.1",
        ] {
            assert!(!is_public(ip(address)), "{address}");
        }
        for address in [
            "93.184.216.34",
            "100.128.0.1",
            "8.8.8.8",
            "223.255.255.1",
            "2606:4700::1111",
            "2001:4860::8888",
            "::ffff:8.8.8.8",
        ] {
            assert!(is_public(ip(address)), "{address}");
        }
    }

    #[test]
    fn at_most_three_addresses_are_shown() {
        let many: Vec<IpAddr> = (1..=5).map(|last| ip(&format!("203.0.113.{last}"))).collect();
        assert_eq!(shown(&many), "203.0.113.1, 203.0.113.2, 203.0.113.3, 2 more");
        assert_eq!(shown(many.get(..1).unwrap()), "203.0.113.1");
    }
}
