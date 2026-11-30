//! The company's own certificate and key: reading them, and judging them.
//!
//! The install takes a certificate file and a key file, both in PEM, the text form that starts
//! with `-----BEGIN`. The certificate file holds the certificate first, then the certificates of
//! the authorities that issued it (the chain), as Caddy expects. [`judge`] reads both and checks:
//!
//! **Refused** (the install stops, with one sentence that says what to do):
//!
//! - A file that is not PEM, is damaged, or holds no certificate or no key.
//! - A key that is protected with a passphrase, is an SSH key, or is not RSA or ECDSA on P-256
//!   or P-384. The certificate's key must be one of those kinds too: browsers take no other.
//! - A key that belongs to no certificate in the file. For RSA the modulus and the exponent are
//!   compared; for ECDSA the public point is derived from the private key and compared. When the
//!   key belongs to a certificate that is not the first, that certificate is moved to the front
//!   of the install's copy, with a warning.
//! - A certificate that does not name the hostname among its subject alternative names
//!   (wildcards as browsers read them: `*.example.com` covers `a.example.com`, but neither
//!   `example.com` nor `a.b.example.com`). Browsers ignore the common name.
//! - A certificate that every browser refuses: its extended key usage excludes web servers, its
//!   RSA key has fewer than 2048 bits, or a certificate of the chain is signed with SHA-1 or MD5.
//! - A certificate that has expired, is not valid yet, or expires within [`REFUSE_WITHIN`].
//!
//! **Warned about** (the install goes on; some browsers or devices may not trust it):
//!
//! - It is self-signed, or the file holds no certificate of its issuer, or the certificates in
//!   the file are not in order.
//! - It does not say that it is for web servers (no extended key usage), which Safari refuses.
//! - It is valid for more than [`LONGEST_VALIDITY_DAYS`] days, which Safari refuses.
//! - It expires within [`WARN_WITHIN`].
//!
//! Whether the company's devices trust the authority that issued it, the tool cannot know: it
//! knows no device's list of trusted authorities. So [`Supplied::authority`] names that
//! authority, and the install says that every device must trust it. No signature is checked;
//! the order of the chain is judged by its names.
//!
//! The install writes the certificates again, one PEM block each and nothing else, and the key
//! as PKCS #8 (`-----BEGIN PRIVATE KEY-----`), whichever of the three usual forms it came in. So
//! a certificate file that also holds a key never puts that key where others can read it. The
//! bytes of the key file and of the key are wiped from memory when they are dropped, and no
//! type that holds them has a `Debug` form that shows them.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;
use std::time::{Duration, SystemTime};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use x509_cert::Certificate;
use x509_cert::der::asn1::{AnyRef, ObjectIdentifier, OctetStringRef};
use x509_cert::der::{Decode, Encode};
use x509_cert::ext::pkix::name::GeneralName;
use x509_cert::ext::pkix::{ExtendedKeyUsage, SubjectAltName};
use x509_cert::spki::{AlgorithmIdentifierRef, SubjectPublicKeyInfoOwned};
use x509_cert::time::Time;
use zeroize::Zeroizing;

use crate::Quoted;
use crate::hostname::Hostname;

/// The largest certificate or key file that the install reads, in bytes.
pub const MOST_BYTES: u64 = 1024 * 1024;

/// A certificate that expires within this time is refused: a new install would break soon.
pub const REFUSE_WITHIN: Duration = Duration::from_secs(7 * DAY);

/// A certificate that expires within this time gets a warning: renew it soon.
pub const WARN_WITHIN: Duration = Duration::from_secs(30 * DAY);

/// The longest validity that Safari accepts for a certificate of a web server, in days.
pub const LONGEST_VALIDITY_DAYS: u64 = 825;

/// The fewest bits of an RSA key that browsers accept.
const FEWEST_RSA_BITS: usize = 2048;

/// Seconds in a day.
const DAY: u64 = 24 * 60 * 60;

/// rsaEncryption (RFC 8017).
const RSA: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.1.1");
/// id-ecPublicKey (RFC 5480).
const EC: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.10045.2.1");
/// The curve P-256, secp256r1.
const P256: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.10045.3.1.7");
/// The curve P-384, secp384r1.
const P384: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.3.132.0.34");
/// The curve P-521, secp521r1, which browsers do not take.
const P521: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.3.132.0.35");
/// id-kp-serverAuth (RFC 5280): the certificate is for a web server.
const SERVER_AUTH: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.3.6.1.5.5.7.3.1");
/// anyExtendedKeyUsage (RFC 5280): any use.
const ANY_USE: ObjectIdentifier = ObjectIdentifier::new_unwrap("2.5.29.37.0");

/// The signature algorithms that browsers no longer accept: MD2, MD5 and SHA-1 with RSA, ECDSA
/// with SHA-1, DSA with SHA-1, and the old OIW name of SHA-1 with RSA.
const WEAK_SIGNATURES: [ObjectIdentifier; 6] = [
    ObjectIdentifier::new_unwrap("1.2.840.113549.1.1.2"),
    ObjectIdentifier::new_unwrap("1.2.840.113549.1.1.4"),
    ObjectIdentifier::new_unwrap("1.2.840.113549.1.1.5"),
    ObjectIdentifier::new_unwrap("1.2.840.10045.4.1"),
    ObjectIdentifier::new_unwrap("1.2.840.10040.4.3"),
    ObjectIdentifier::new_unwrap("1.3.14.3.2.29"),
];

/// A certificate and key that passed [`judge`], ready to be written.
#[non_exhaustive]
pub struct Supplied {
    /// The certificates, in PEM, as the install writes them: the key's certificate first.
    pub chain: String,
    /// The key, in PEM, as PKCS #8. A secret, wiped from memory when dropped.
    key: Zeroizing<String>,
    /// The name of the certificate that covers the hostname, such as `*.example.com`.
    pub covered_by: String,
    /// The day the certificate expires, such as `2027-02-27`.
    pub until: String,
    /// The whole days that remain until then.
    pub days_left: u64,
    /// The authority at the top of the chain, which every device must trust. `None` for a
    /// self-signed certificate, which a warning of its own covers.
    pub authority: Option<String>,
    /// The reasons why some browsers or devices may not trust the certificate, and what the
    /// install changed in its copy. Each is one sentence.
    pub warnings: Vec<String>,
}

impl Supplied {
    /// The key, in PEM, to write into its file. Nothing else may use it.
    #[must_use]
    pub fn expose_key(&self) -> &str {
        &self.key
    }
}

impl std::fmt::Debug for Supplied {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Supplied")
            .field("covered_by", &self.covered_by)
            .field("until", &self.until)
            .field("authority", &self.authority)
            .field("warnings", &self.warnings)
            .finish_non_exhaustive()
    }
}

/// Reads a certificate or key file that the person named. The bytes are wiped from memory when
/// they are dropped, as a key file's must be.
///
/// # Errors
///
/// Fails with a sentence when the file does not exist, is a folder, may not be read, or is
/// larger than [`MOST_BYTES`].
pub fn read(path: &Path) -> Result<Zeroizing<Vec<u8>>, String> {
    let shown = Quoted(path);
    let unreadable = |error: &io::Error| match error.kind() {
        // The tool does not read the person's home folder from the environment, so it does not expand `~`.
        io::ErrorKind::NotFound if path.starts_with("~") => {
            format!("{shown} does not exist; type the full path, without ~ at its start, then try again.")
        }
        io::ErrorKind::NotFound => format!("{shown} does not exist; check the path, then try again."),
        io::ErrorKind::PermissionDenied => {
            format!("This user may not read {shown}; run the install with sudo in front.")
        }
        io::ErrorKind::IsADirectory => format!("{shown} is a folder; give the path of the file itself."),
        _ => format!("{shown} cannot be read ({error}); check the path, then try again."),
    };
    let metadata = fs::metadata(path).map_err(|error| unreadable(&error))?;
    if metadata.is_dir() {
        return Err(format!("{shown} is a folder; give the path of the file itself."));
    }
    if !metadata.is_file() {
        return Err(format!("{shown} is not a file; give the path of the file itself."));
    }
    let mut bytes = Zeroizing::new(Vec::new());
    File::open(path)
        .and_then(|file| file.take(MOST_BYTES.saturating_add(1)).read_to_end(&mut bytes))
        .map_err(|error| unreadable(&error))?;
    if u64::try_from(bytes.len()).is_ok_and(|length| length > MOST_BYTES) {
        return Err(format!(
            "{shown} is larger than 1 MiB, which is too large for a certificate or a key; check the path."
        ));
    }
    Ok(bytes)
}

/// One PEM block: its label, whether it has header lines (which only an old form of an
/// encrypted key has), and its bytes, which are wiped from memory when dropped. It has no
/// `Debug` form, because a block may hold a key.
struct Block {
    label: String,
    has_headers: bool,
    der: Zeroizing<Vec<u8>>,
}

/// Why a file has no PEM blocks to give.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PemFault {
    /// No `-----BEGIN` line. The file may be in the binary form DER.
    Missing {
        /// Whether the file starts as DER does, with a SEQUENCE.
        looks_like_der: bool,
    },
    /// A block has no end line, or its text is not base64.
    Damaged,
}

/// The PEM blocks in `text`, in order. Text outside the blocks is skipped, as OpenSSL does. A
/// text that is not UTF-8 is no PEM; it is read where it lies, never copied.
fn blocks(text: &[u8]) -> Result<Vec<Block>, PemFault> {
    let missing = || PemFault::Missing { looks_like_der: text.first() == Some(&0x30) };
    let text = std::str::from_utf8(text).map_err(|_| missing())?;
    let mut found = Vec::new();
    let mut open: Option<(String, bool, Zeroizing<String>)> = None;
    for line in text.lines().map(str::trim) {
        match open.take() {
            None => {
                if let Some(label) = line.strip_prefix("-----BEGIN ").and_then(|rest| rest.strip_suffix("-----")) {
                    open = Some((label.to_owned(), false, Zeroizing::new(String::new())));
                }
            }
            Some((label, has_headers, mut base64)) => {
                if let Some(end) = line.strip_prefix("-----END ").and_then(|rest| rest.strip_suffix("-----")) {
                    if end != label {
                        return Err(PemFault::Damaged);
                    }
                    let der = Zeroizing::new(STANDARD.decode(base64.as_bytes()).map_err(|_| PemFault::Damaged)?);
                    found.push(Block { label, has_headers, der });
                } else if line.contains(':') {
                    open = Some((label, true, base64));
                } else {
                    base64.push_str(line);
                    open = Some((label, has_headers, base64));
                }
            }
        }
    }
    if open.is_some() {
        return Err(PemFault::Damaged);
    }
    if found.is_empty() {
        return Err(missing());
    }
    Ok(found)
}

/// `der` as a PEM block with `label`: base64 in lines of 64 characters. The text is wiped from
/// memory when dropped, as the key's must be.
fn pem(label: &str, der: &[u8]) -> Zeroizing<String> {
    let base64 = Zeroizing::new(STANDARD.encode(der));
    let mut text = Zeroizing::new(format!("-----BEGIN {label}-----\n"));
    for line in base64.as_bytes().chunks(64) {
        // Every byte of base64 is ASCII, so each line is text.
        text.push_str(std::str::from_utf8(line).unwrap_or_default());
        text.push('\n');
    }
    text.push_str("-----END ");
    text.push_str(label);
    text.push_str("-----\n");
    text
}

/// A public key of a kind that the install can compare.
#[derive(Debug, Clone, PartialEq, Eq)]
enum PublicKey {
    /// RSA, by its modulus and its public exponent, without leading zeros.
    Rsa { modulus: Vec<u8>, exponent: Vec<u8> },
    /// ECDSA on P-256.
    P256(p256::PublicKey),
    /// ECDSA on P-384.
    P384(p384::PublicKey),
}

impl PublicKey {
    /// The bits of an RSA modulus. `None` for another kind of key.
    fn rsa_bits(&self) -> Option<usize> {
        let Self::Rsa { modulus, .. } = self else { return None };
        let first = modulus.first().copied().unwrap_or(0);
        let leading = usize::try_from(first.leading_zeros()).unwrap_or(0);
        Some(modulus.len().saturating_mul(8).saturating_sub(leading))
    }
}

/// The name of a kind of key, for a sentence that refuses it.
fn kind_of_key(algorithm: ObjectIdentifier, curve: Option<ObjectIdentifier>) -> String {
    match (algorithm.to_string().as_str(), curve) {
        ("1.3.101.112", _) => "Ed25519".to_owned(),
        ("1.3.101.113", _) => "Ed448".to_owned(),
        ("1.2.840.113549.1.1.10", _) => "RSA-PSS".to_owned(),
        ("1.2.840.10040.4.1", _) => "DSA".to_owned(),
        ("1.2.840.10045.2.1", Some(P521)) => "ECDSA on the curve P-521".to_owned(),
        ("1.2.840.10045.2.1", Some(curve)) => format!("ECDSA on the curve {curve}"),
        (other, _) => format!("the algorithm {other}"),
    }
}

/// The public key of a certificate, or the name of its kind when the install cannot use it.
fn certificate_key(info: &SubjectPublicKeyInfoOwned) -> Result<PublicKey, String> {
    let bits = info.subject_public_key.as_bytes().ok_or_else(|| "a damaged key".to_owned())?;
    let curve =
        info.algorithm.parameters.as_ref().and_then(|parameters| parameters.decode_as::<ObjectIdentifier>().ok());
    match (info.algorithm.oid, curve) {
        (RSA, _) => {
            let key = pkcs1::RsaPublicKey::<pkcs1::UintRef<'_>>::from_der(bits)
                .map_err(|_| "a damaged RSA key".to_owned())?;
            Ok(PublicKey::Rsa {
                modulus: key.modulus.as_bytes().to_vec(),
                exponent: key.public_exponent.as_bytes().to_vec(),
            })
        }
        (EC, Some(P256)) => {
            p256::PublicKey::from_sec1_bytes(bits).map(PublicKey::P256).map_err(|_| "a damaged ECDSA key".to_owned())
        }
        (EC, Some(P384)) => {
            p384::PublicKey::from_sec1_bytes(bits).map(PublicKey::P384).map_err(|_| "a damaged ECDSA key".to_owned())
        }
        (algorithm, curve) => Err(kind_of_key(algorithm, curve)),
    }
}

/// Why a key file cannot be used, before it is compared with the certificate.
#[derive(Debug, Clone, PartialEq, Eq)]
enum KeyFault {
    /// The file holds no private key in PEM.
    Missing { looks_like_der: bool },
    /// The file is damaged.
    Damaged,
    /// The key is protected with a passphrase.
    Encrypted,
    /// It is an SSH key.
    Ssh,
    /// The file holds more than one key.
    Several,
    /// The key is of a kind the install cannot use, by its name.
    Kind(String),
}

/// A private key: the public key that belongs to it, and the key as PKCS #8, which is wiped from
/// memory when dropped. It has no `Debug` form.
struct PrivateKey {
    public: PublicKey,
    pkcs8: Zeroizing<Vec<u8>>,
}

/// The one private key in a key file.
fn private_key(text: &[u8]) -> Result<PrivateKey, KeyFault> {
    let blocks = blocks(text).map_err(|fault| match fault {
        PemFault::Missing { looks_like_der } => KeyFault::Missing { looks_like_der },
        PemFault::Damaged => KeyFault::Damaged,
    })?;
    let mut keys = Vec::new();
    for block in &blocks {
        match block.label.as_str() {
            "ENCRYPTED PRIVATE KEY" => return Err(KeyFault::Encrypted),
            "OPENSSH PRIVATE KEY" => return Err(KeyFault::Ssh),
            "PRIVATE KEY" | "RSA PRIVATE KEY" | "EC PRIVATE KEY" if block.has_headers => {
                return Err(KeyFault::Encrypted);
            }
            "PRIVATE KEY" | "RSA PRIVATE KEY" | "EC PRIVATE KEY" => keys.push(block),
            _ => {}
        }
    }
    let key = match keys.as_slice() {
        [] => return Err(KeyFault::Missing { looks_like_der: false }),
        [key] => *key,
        _ => return Err(KeyFault::Several),
    };
    match key.label.as_str() {
        "PRIVATE KEY" => from_pkcs8(&key.der),
        "RSA PRIVATE KEY" => {
            let public = rsa_public(&key.der)?;
            Ok(PrivateKey { public, pkcs8: wrap(RSA, AnyRef::NULL, &key.der)? })
        }
        _ => {
            let parsed = sec1::EcPrivateKey::from_der(&key.der).map_err(|_| KeyFault::Damaged)?;
            // A key without its curve names it by the length of its secret number.
            let curve = match (parsed.parameters.and_then(sec1::EcParameters::named_curve), parsed.private_key.len()) {
                (Some(curve), _) => curve,
                (None, 32) => P256,
                (None, 48) => P384,
                (None, 66) => P521,
                (None, _) => return Err(KeyFault::Damaged),
            };
            let public = ec_public(curve, parsed.private_key)?;
            Ok(PrivateKey { public, pkcs8: wrap(EC, AnyRef::from(&curve), &key.der)? })
        }
    }
}

/// A key in the PKCS #8 form.
fn from_pkcs8(der: &[u8]) -> Result<PrivateKey, KeyFault> {
    let info = pkcs8::PrivateKeyInfoRef::from_der(der).map_err(|_| KeyFault::Damaged)?;
    let inner = info.private_key.as_bytes();
    let public = match info.algorithm.oid {
        RSA => rsa_public(inner)?,
        EC => {
            let curve = info
                .algorithm
                .parameters
                .and_then(|parameters| parameters.decode_as::<ObjectIdentifier>().ok())
                .ok_or(KeyFault::Damaged)?;
            let parsed = sec1::EcPrivateKey::from_der(inner).map_err(|_| KeyFault::Damaged)?;
            ec_public(curve, parsed.private_key)?
        }
        other => {
            let curve =
                info.algorithm.parameters.and_then(|parameters| parameters.decode_as::<ObjectIdentifier>().ok());
            return Err(KeyFault::Kind(kind_of_key(other, curve)));
        }
    };
    Ok(PrivateKey { public, pkcs8: Zeroizing::new(der.to_vec()) })
}

/// The public key of an RSA private key in the PKCS #1 form.
fn rsa_public(der: &[u8]) -> Result<PublicKey, KeyFault> {
    let key = pkcs1::RsaPrivateKey::<pkcs1::UintRef<'_>>::from_der(der).map_err(|_| KeyFault::Damaged)?;
    Ok(PublicKey::Rsa { modulus: key.modulus.as_bytes().to_vec(), exponent: key.public_exponent.as_bytes().to_vec() })
}

/// The public key of an EC private key, derived from its secret number on `curve`. The secret
/// keys of `p256` and `p384` wipe themselves when dropped.
fn ec_public(curve: ObjectIdentifier, secret: &[u8]) -> Result<PublicKey, KeyFault> {
    match curve {
        P256 => p256::SecretKey::from_slice(secret)
            .map(|key| PublicKey::P256(key.public_key()))
            .map_err(|_| KeyFault::Damaged),
        P384 => p384::SecretKey::from_slice(secret)
            .map(|key| PublicKey::P384(key.public_key()))
            .map_err(|_| KeyFault::Damaged),
        other => Err(KeyFault::Kind(kind_of_key(EC, Some(other)))),
    }
}

/// A key in the form PKCS #1 or SEC1, wrapped as PKCS #8 with its algorithm.
fn wrap(algorithm: ObjectIdentifier, parameters: AnyRef<'_>, inner: &[u8]) -> Result<Zeroizing<Vec<u8>>, KeyFault> {
    let info = pkcs8::PrivateKeyInfoRef {
        algorithm: AlgorithmIdentifierRef { oid: algorithm, parameters: Some(parameters) },
        private_key: OctetStringRef::new(inner).map_err(|_| KeyFault::Damaged)?,
        public_key: None,
    };
    info.to_der().map(Zeroizing::new).map_err(|_| KeyFault::Damaged)
}

/// The day of a certificate's time, such as `2027-02-27`.
fn day(time: &Time) -> String {
    let date = time.to_date_time();
    format!("{:04}-{:02}-{:02}", date.year(), date.month(), date.day())
}

/// Whether `name` from a certificate covers `hostname`, as browsers read it (RFC 6125): the
/// same name, or a wildcard `*.` that stands for exactly the first label.
fn covers(name: &str, hostname: &str) -> bool {
    let name = name.trim_end_matches('.').to_ascii_lowercase();
    if name == hostname {
        return true;
    }
    let Some(rest) = name.strip_prefix("*.") else { return false };
    let Some((first, below)) = hostname.split_once('.') else { return false };
    !first.is_empty() && below == rest && rest.contains('.')
}

/// The names of a certificate in its subject alternative names, as text.
fn dns_names(certificate: &Certificate) -> Result<Vec<String>, ()> {
    let names = certificate.tbs_certificate().get_extension::<SubjectAltName>().map_err(|_| ())?;
    Ok(names
        .map(|(_, SubjectAltName(names))| {
            names
                .into_iter()
                .filter_map(|name| match name {
                    GeneralName::DnsName(name) => Some(name.as_str().to_owned()),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default())
}

/// The common name of a certificate's subject or issuer, or the whole name when it has none.
fn shown_name(name: &x509_cert::name::Name) -> String {
    match name.common_name() {
        Ok(Some(common)) => common.value().into_owned(),
        _ => name.to_string(),
    }
}

/// Whether a certificate names itself as its issuer.
fn self_signed(certificate: &Certificate) -> bool {
    let tbs = certificate.tbs_certificate();
    tbs.subject() == tbs.issuer()
}

/// Reads the certificate and the key, and judges them for `hostname` at the time `now`.
///
/// The paths are only for the sentences; the texts are what was read from them.
///
/// # Errors
///
/// Fails with one sentence for each case that the module documentation lists as refused.
pub fn judge(
    certificate_file: (&Path, &[u8]),
    key_file: (&Path, &[u8]),
    hostname: &Hostname,
    now: SystemTime,
) -> Result<Supplied, String> {
    let (certificate_path, certificate_text) = certificate_file;
    let (key_path, key_text) = key_file;
    let (mut chain, mut ders) = read_chain(certificate_path, certificate_text)?;
    let (key, index) = matching_key(&chain, certificate_path, key_path, key_text)?;
    let mut warnings = Vec::new();
    if index > 0 {
        put_first(&mut chain, &mut ders, index);
        warnings.push(format!(
            "The certificate for the key came after another certificate in {}; the install puts it first in its copy, and other programs may need the file in that order too.",
            Quoted(certificate_path)
        ));
    }
    let leaf = chain.first().ok_or_else(|| no_certificate(certificate_path))?;
    let covered_by = covering_name(leaf, certificate_path, hostname)?;
    refused_by_browsers(&chain, &key.public)?;
    let dates = dates(leaf, now)?;
    warnings.extend(trust_warnings(&chain, dates.validity));
    if dates.left < WARN_WITHIN {
        warnings.push(format!(
            "The certificate expires on {}, in {} days; renew it before then, and give the new files to observatory install --rewrite-files.",
            dates.until, dates.days_left
        ));
    }
    let mut chain_pem = String::new();
    for der in &ders {
        chain_pem.push_str(&pem("CERTIFICATE", der));
    }
    Ok(Supplied {
        chain: chain_pem,
        key: pem("PRIVATE KEY", &key.pkcs8),
        covered_by,
        until: dates.until,
        days_left: dates.days_left,
        authority: authority(&chain),
        warnings,
    })
}

/// The one key of the key file, and the place in the chain of the certificate that it belongs to.
fn matching_key(
    chain: &[Certificate],
    certificate_path: &Path,
    key_path: &Path,
    key_text: &[u8],
) -> Result<(PrivateKey, usize), String> {
    let publics: Vec<Option<PublicKey>> = chain
        .iter()
        .map(|certificate| certificate_key(certificate.tbs_certificate().subject_public_key_info()).ok())
        .collect();
    // When the first certificate has a key of a kind that browsers do not take, and the key
    // matches no other certificate, the fault is that certificate's: its sentence comes first.
    let first_refused = || leaf_key(chain.first().ok_or_else(|| no_certificate(certificate_path))?).map(|_| ());
    let key = match read_key(key_path, key_text) {
        Ok(key) => key,
        Err(sentence) => {
            first_refused()?;
            return Err(sentence);
        }
    };
    let Some(index) = publics.iter().position(|public| public.as_ref() == Some(&key.public)) else {
        first_refused()?;
        return Err(format!(
            "The key in {} does not belong to the certificate in {}; give the key that was made with this certificate.",
            Quoted(key_path),
            Quoted(certificate_path)
        ));
    };
    Ok((key, index))
}

/// Moves the certificate at `index` to the front, and its bytes with it; the others keep their
/// order behind it.
fn put_first(chain: &mut [Certificate], ders: &mut [Vec<u8>], index: usize) {
    if index < chain.len() && index < ders.len() {
        chain.get_mut(..=index).unwrap_or_default().rotate_right(1);
        ders.get_mut(..=index).unwrap_or_default().rotate_right(1);
    }
}

/// The authority at the top of the chain: the subject of a self-signed last certificate, or the
/// issuer of the last one. `None` when the certificate itself is self-signed.
fn authority(chain: &[Certificate]) -> Option<String> {
    let leaf = chain.first()?;
    if self_signed(leaf) {
        return None;
    }
    let last = chain.last()?;
    let tbs = last.tbs_certificate();
    Some(shown_name(if self_signed(last) { tbs.subject() } else { tbs.issuer() }))
}

/// The sentence for a certificate file that holds no certificate.
fn no_certificate(path: &Path) -> String {
    format!(
        "{} holds no certificate in PEM form, the text that starts with -----BEGIN CERTIFICATE-----; give the certificate in that form.",
        Quoted(path)
    )
}

/// The sentence for a certificate file that cannot be read.
fn damaged_certificate(path: &Path) -> String {
    format!(
        "{} is damaged: a part of it cannot be read as a certificate; give the file as the certificate authority sent it.",
        Quoted(path)
    )
}

/// The certificates of the file, in order, and the bytes of each. At least one.
fn read_chain(path: &Path, text: &[u8]) -> Result<(Vec<Certificate>, Vec<Vec<u8>>), String> {
    let all = blocks(text).map_err(|fault| match fault {
        PemFault::Missing { looks_like_der: true } => format!(
            "{shown} holds a certificate in the binary form DER; convert it to PEM (openssl x509 -inform der -in {shown} -out certificate.pem), then give that file.",
            shown = Quoted(path)
        ),
        PemFault::Missing { looks_like_der: false } => no_certificate(path),
        PemFault::Damaged => damaged_certificate(path),
    })?;
    let mut chain = Vec::new();
    let mut ders = Vec::new();
    for block in all.iter().filter(|block| block.label == "CERTIFICATE") {
        chain.push(Certificate::from_der(&block.der).map_err(|_| damaged_certificate(path))?);
        ders.push(block.der.to_vec());
    }
    if chain.is_empty() {
        return Err(no_certificate(path));
    }
    Ok((chain, ders))
}

/// The public key of the certificate, when browsers accept its kind.
fn leaf_key(leaf: &Certificate) -> Result<PublicKey, String> {
    certificate_key(leaf.tbs_certificate().subject_public_key_info()).map_err(|kind| {
        format!(
            "The certificate has a key that browsers do not accept for https ({kind}); use a certificate with an RSA key, or an ECDSA key on the curve P-256 or P-384."
        )
    })
}

/// The one private key of the key file.
fn read_key(path: &Path, text: &[u8]) -> Result<PrivateKey, String> {
    let shown = Quoted(path);
    private_key(text).map_err(|fault| match fault {
        KeyFault::Missing { looks_like_der: true } => format!(
            "{shown} holds a key in the binary form DER; convert it to PEM (openssl pkey -inform der -in {shown} -out key.pem), then give that file."
        ),
        KeyFault::Missing { looks_like_der: false } => format!(
            "{shown} holds no private key in PEM form, the text that starts with -----BEGIN PRIVATE KEY-----; give the key file of the certificate."
        ),
        KeyFault::Damaged => {
            format!("{shown} is damaged: its key cannot be read; give the key file as it was made with the certificate.")
        }
        KeyFault::Encrypted => format!(
            "{shown} is protected with a passphrase, which the https front cannot type; remove it (openssl pkey -in {shown} -out key.pem), then give the new file."
        ),
        KeyFault::Ssh => format!("{shown} is an SSH key, not the key of a certificate; give the key file of the certificate."),
        KeyFault::Several => format!("{shown} holds more than one private key; give a file with the certificate's key alone."),
        KeyFault::Kind(kind) => format!(
            "The key in {shown} is of a kind that the install cannot use ({kind}); give the RSA or ECDSA key of the certificate."
        ),
    })
}

/// The name among the certificate's subject alternative names that covers `hostname`.
fn covering_name(leaf: &Certificate, path: &Path, hostname: &Hostname) -> Result<String, String> {
    let names = dns_names(leaf).map_err(|()| damaged_certificate(path))?;
    if let Some(name) = names.iter().find(|name| covers(name, hostname.as_str())) {
        return Ok(name.clone());
    }
    if names.is_empty() && covers(&shown_name(leaf.tbs_certificate().subject()), hostname.as_str()) {
        return Err(format!(
            "The certificate names {hostname} only as its common name, which browsers ignore; ask for a certificate that names it as a subject alternative name."
        ));
    }
    let listed = if names.is_empty() { "no hostname".to_owned() } else { names.join(", ") };
    Err(format!(
        "The certificate is for {listed}, not for {hostname}; give a certificate for {hostname}, or run the install again with the hostname that it is for."
    ))
}

/// Refuses a certificate that every browser refuses: one whose extended key usage excludes web
/// servers, one with an RSA key of fewer than 2048 bits, and a chain with a certificate signed
/// with SHA-1 or MD5. A self-signed certificate at the end of a longer chain is a root, whose own
/// signature browsers do not check.
fn refused_by_browsers(chain: &[Certificate], public: &PublicKey) -> Result<(), String> {
    let Some(leaf) = chain.first() else { return Ok(()) };
    if let Ok(Some((_, ExtendedKeyUsage(uses)))) = leaf.tbs_certificate().get_extension::<ExtendedKeyUsage>()
        && !uses.iter().any(|usage| *usage == SERVER_AUTH || *usage == ANY_USE)
    {
        return Err(
            "The certificate is not allowed for web servers (its extended key usage lacks server authentication), and every browser refuses it; ask for a certificate with the usage server authentication."
                .to_owned(),
        );
    }
    if let Some(bits) = public.rsa_bits().filter(|bits| *bits < FEWEST_RSA_BITS) {
        return Err(format!(
            "The certificate's RSA key has {bits} bits, and every browser refuses fewer than {FEWEST_RSA_BITS}; ask for a certificate with a key of {FEWEST_RSA_BITS} bits or more."
        ));
    }
    let signed_weakly = chain
        .iter()
        .filter(|certificate| !self_signed(certificate) || chain.len() == 1)
        .any(|certificate| WEAK_SIGNATURES.contains(&certificate.signature_algorithm().oid));
    if signed_weakly {
        return Err(
            "The certificate file holds a certificate signed with SHA-1 or MD5, which every browser refuses; ask for certificates signed with SHA-256."
                .to_owned(),
        );
    }
    Ok(())
}

/// When a certificate that may be used ends, and how long it is valid in all.
struct Dates {
    /// The day it expires, such as `2027-02-27`.
    until: String,
    /// The whole days that remain.
    days_left: u64,
    /// The time that remains.
    left: Duration,
    /// The time from its first to its last moment.
    validity: Duration,
}

/// The dates of the certificate at the time `now`, when it may be used now and for long enough.
fn dates(leaf: &Certificate, now: SystemTime) -> Result<Dates, String> {
    let validity = leaf.tbs_certificate().validity();
    let now = now.duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default();
    let (starts, ends) = (validity.not_before.to_unix_duration(), validity.not_after.to_unix_duration());
    let until = day(&validity.not_after);
    if now < starts {
        return Err(format!(
            "The certificate is valid only from {}; check the clock of this server, or wait until then.",
            day(&validity.not_before)
        ));
    }
    let Some(left) = ends.checked_sub(now).filter(|left| !left.is_zero()) else {
        return Err(format!("The certificate expired on {until}; renew it, then run the install again."));
    };
    let days_left = left.as_secs().checked_div(DAY).unwrap_or(0);
    if left < REFUSE_WITHIN {
        return Err(format!(
            "The certificate expires on {until}, in {days_left} days, which is too soon for a new install; renew it, then run the install again."
        ));
    }
    Ok(Dates { until, days_left, left, validity: ends.saturating_sub(starts) })
}

/// The reasons why some browsers or devices may not trust a chain that passed every check, each
/// one sentence.
fn trust_warnings(chain: &[Certificate], validity: Duration) -> Vec<String> {
    let mut warnings = Vec::new();
    let Some(leaf) = chain.first() else { return warnings };
    let tbs = leaf.tbs_certificate();
    if self_signed(leaf) {
        warnings.push(
            "The certificate is self-signed, so browsers trust it only on devices where someone added it by hand, and passkeys fail on every other device; a certificate from an authority that the company's devices trust avoids this."
                .to_owned(),
        );
    } else if chain.len() == 1 {
        warnings.push(format!(
            "The certificate file holds no certificate of the authority that issued it ({}), so browsers that do not know that authority already will not trust it; add the issuing certificates after the certificate in the file.",
            shown_name(tbs.issuer())
        ));
    }
    let in_order = chain.windows(2).all(|pair| match pair {
        [certificate, issuing] => certificate.tbs_certificate().issuer() == issuing.tbs_certificate().subject(),
        _ => true,
    });
    if !in_order {
        warnings.push(
            "The certificates in the file are not in order, and some browsers will not trust them; put the certificate first, then the certificate that issued it, and so on."
                .to_owned(),
        );
    }
    if matches!(tbs.get_extension::<ExtendedKeyUsage>(), Ok(None)) {
        warnings.push(
            "The certificate does not say that it is for web servers (it has no extended key usage), and Safari refuses such a certificate; ask for one with the usage server authentication."
                .to_owned(),
        );
    }
    let days = validity.as_secs().checked_div(DAY).unwrap_or(0);
    if days > LONGEST_VALIDITY_DAYS {
        warnings.push(format!(
            "The certificate is valid for {days} days, more than the {LONGEST_VALIDITY_DAYS} that Safari accepts, so Safari will refuse it; ask for one that is valid for at most {LONGEST_VALIDITY_DAYS} days."
        ));
    }
    warnings
}

#[cfg(test)]
mod tests;
