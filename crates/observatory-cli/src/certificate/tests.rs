//! The tests of [`super::judge`] and its parts.
//!
//! Each test makes the certificates it needs with rcgen, at fixed dates around the fake clock,
//! 2026-11-29 12:00 UTC. The RSA keys and the two certificates that ring cannot sign are in
//! `tests/fixtures/`, made for the tests by `tests/fixtures/make-fixtures.sh`.

use std::path::Path;
use std::time::SystemTime;

use rcgen::{
    BasicConstraints, CertificateParams, DistinguishedName, DnType, ExtendedKeyUsagePurpose, IsCa, Issuer, KeyPair,
    PKCS_ECDSA_P256_SHA256, PKCS_ECDSA_P384_SHA384, PKCS_ED25519, PKCS_RSA_SHA256, date_time_ymd,
};

use super::{Supplied, blocks, covers, judge, pem, read};
use crate::fake::{NOW, TempFolder};
use crate::hostname::Hostname;

/// The hostname of the tests.
const HOST: &str = "observatory.example.com";

/// An RSA key of 2048 bits, in PKCS #8.
const RSA_2048_KEY: &str = include_str!("../../tests/fixtures/rsa-2048-key.txt");

fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH.checked_add(NOW).expect("a time")
}

fn host() -> Hostname {
    Hostname::parse(HOST).expect("a hostname")
}

/// A name with only a common name.
fn named(common_name: &str) -> DistinguishedName {
    let mut name = DistinguishedName::new();
    name.push(DnType::CommonName, common_name);
    name
}

/// The parameters of a certificate for a web server with these names: valid from 2026-10-01 to
/// 2027-02-27, for server authentication, with the first name as its common name.
fn server(names: &[&str]) -> CertificateParams {
    let mut params =
        CertificateParams::new(names.iter().map(|name| (*name).to_owned()).collect::<Vec<_>>()).expect("names");
    params.not_before = date_time_ymd(2026, 10, 1);
    params.not_after = date_time_ymd(2027, 2, 27);
    params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
    params.distinguished_name = named(names.first().copied().unwrap_or(HOST));
    params
}

/// An authority that can sign certificates, with its own certificate in PEM.
struct Authority {
    params: CertificateParams,
    key: KeyPair,
    pem: String,
}

impl Authority {
    /// A root authority, which signs itself.
    fn root(name: &str) -> Self {
        let key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).expect("a key");
        let params = Self::params(name);
        let pem = params.self_signed(&key).expect("a certificate").pem();
        Self { params, key, pem }
    }

    /// An authority that `above` signs.
    fn below(name: &str, above: &Self) -> Self {
        let key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).expect("a key");
        let params = Self::params(name);
        let pem = params.signed_by(&key, &above.issuer()).expect("a certificate").pem();
        Self { params, key, pem }
    }

    fn params(name: &str) -> CertificateParams {
        let mut params = CertificateParams::new(Vec::<String>::new()).expect("no names");
        params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        params.distinguished_name = named(name);
        params.not_before = date_time_ymd(2025, 1, 1);
        params.not_after = date_time_ymd(2030, 1, 1);
        params
    }

    fn issuer(&self) -> Issuer<'_, &KeyPair> {
        Issuer::from_params(&self.params, &self.key)
    }

    /// A certificate with `params` and `key`, signed by this authority, in PEM.
    fn sign(&self, params: &CertificateParams, key: &KeyPair) -> String {
        params.signed_by(key, &self.issuer()).expect("a certificate").pem()
    }
}

/// A P-256 key.
fn p256() -> KeyPair {
    KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).expect("a key")
}

/// The usual case: a certificate for [`HOST`] signed by an authority, the chain in the file.
fn usual() -> (String, String) {
    let authority = Authority::root("Observatory Test Authority");
    let key = p256();
    (authority.sign(&server(&[HOST]), &key) + &authority.pem, key.serialize_pem())
}

/// Judges the texts as the files `certificate.pem` and `key.pem` for [`HOST`] at the fake time.
fn judged(certificate: &str, key: &str) -> Result<Supplied, String> {
    judged_for(certificate, key, &host())
}

fn judged_for(certificate: &str, key: &str, hostname: &Hostname) -> Result<Supplied, String> {
    judge(
        (Path::new("certificate.pem"), certificate.as_bytes()),
        (Path::new("key.pem"), key.as_bytes()),
        hostname,
        now(),
    )
}

/// The one refusal of a judgement that must fail.
fn refusal(certificate: &str, key: &str) -> String {
    judged(certificate, key).expect_err("refused")
}

/// The warnings of a judgement that must pass.
fn warnings(certificate: &str, key: &str) -> Vec<String> {
    judged(certificate, key).expect("passed").warnings
}

/// The PEM of the inner key that a PKCS #8 key wraps, with `label`: PKCS #1 for RSA, SEC1 for EC.
fn inner(pkcs8_pem: &str, label: &str) -> String {
    use x509_cert::der::Decode as _;
    let found = blocks(pkcs8_pem.as_bytes()).expect("PEM");
    let block = found.first().expect("a block");
    let info = pkcs8::PrivateKeyInfoRef::from_der(&block.der).expect("PKCS #8");
    pem(label, info.private_key.as_bytes()).as_str().to_owned()
}

#[test]
fn a_certificate_with_its_chain_and_its_key_passes_without_a_warning() {
    let (certificate, key) = usual();
    let supplied = judged(&certificate, &key).unwrap();
    assert_eq!(supplied.covered_by, HOST);
    assert_eq!(supplied.until, "2027-02-27");
    assert_eq!(supplied.days_left, 89);
    assert_eq!(supplied.warnings, Vec::<String>::new());
    assert_eq!(supplied.chain.matches("-----BEGIN CERTIFICATE-----").count(), 2);
    assert!(supplied.expose_key().starts_with("-----BEGIN PRIVATE KEY-----\n"));
    // What the install writes is read the same way again.
    let again = judged(&supplied.chain, supplied.expose_key()).unwrap();
    assert_eq!(again.warnings, Vec::<String>::new());
}

#[test]
fn the_debug_form_of_a_judged_certificate_shows_no_part_of_its_key() {
    let (certificate, key) = usual();
    let supplied = judged(&certificate, &key).unwrap();
    let shown = format!("{supplied:?}");
    for line in supplied.expose_key().lines().filter(|line| !line.starts_with("-----")) {
        assert!(!shown.contains(line), "{shown}");
    }
    assert!(shown.starts_with("Supplied {"), "{shown}");
}

#[test]
fn a_p384_key_passes() {
    let authority = Authority::root("Observatory Test Authority");
    let key = KeyPair::generate_for(&PKCS_ECDSA_P384_SHA384).unwrap();
    let certificate = authority.sign(&server(&[HOST]), &key) + &authority.pem;
    assert_eq!(warnings(&certificate, &key.serialize_pem()), Vec::<String>::new());
}

#[test]
fn an_rsa_key_passes_in_pkcs8_and_in_pkcs1_and_is_written_as_pkcs8() {
    let authority = Authority::root("Observatory Test Authority");
    let key = KeyPair::from_pem_and_sign_algo(RSA_2048_KEY, &PKCS_RSA_SHA256).unwrap();
    let certificate = authority.sign(&server(&[HOST]), &key) + &authority.pem;
    assert_eq!(warnings(&certificate, RSA_2048_KEY), Vec::<String>::new());
    let pkcs1 = inner(RSA_2048_KEY, "RSA PRIVATE KEY");
    let supplied = judged(&certificate, &pkcs1).unwrap();
    assert!(supplied.expose_key().starts_with("-----BEGIN PRIVATE KEY-----\n"), "{}", supplied.expose_key());
    assert!(judged(&certificate, supplied.expose_key()).is_ok());
}

#[test]
fn an_ec_key_in_the_sec1_form_passes_with_and_without_its_curve() {
    let (certificate, key) = usual();
    // ring writes the inner key without its curve; the length of its secret number names the curve.
    let without_curve = inner(&key, "EC PRIVATE KEY");
    let supplied = judged(&certificate, &without_curve).unwrap();
    assert!(judged(&certificate, supplied.expose_key()).is_ok());
    // The form that OpenSSL writes names its curve.
    let with_curve = {
        use x509_cert::der::{Decode as _, Encode as _};
        let found = blocks(without_curve.as_bytes()).unwrap();
        let mut parsed = sec1::EcPrivateKey::from_der(&found.first().unwrap().der).unwrap();
        parsed.parameters = Some(sec1::EcParameters::NamedCurve(super::P256));
        pem("EC PRIVATE KEY", &parsed.to_der().unwrap()).as_str().to_owned()
    };
    assert!(judged(&certificate, &with_curve).is_ok());
    // A key of another curve, without its curve, is read on its own curve, and belongs to no
    // certificate of the file.
    let other_curve = KeyPair::generate_for(&PKCS_ECDSA_P384_SHA384).unwrap().serialize_pem();
    assert!(
        refusal(&certificate, &inner(&other_curve, "EC PRIVATE KEY")).contains("does not belong to the certificate")
    );
    // A P-384 key without its curve passes with its own certificate.
    let authority = Authority::root("Observatory Test Authority");
    let p384 = KeyPair::generate_for(&PKCS_ECDSA_P384_SHA384).unwrap();
    let p384_certificate = authority.sign(&server(&[HOST]), &p384) + &authority.pem;
    assert!(judged(&p384_certificate, &inner(&p384.serialize_pem(), "EC PRIVATE KEY")).is_ok());
}

#[test]
fn a_file_with_the_issuers_certificate_first_is_put_in_order_with_a_warning() {
    let authority = Authority::root("Observatory Test Authority");
    let key = p256();
    let leaf = authority.sign(&server(&[HOST]), &key);
    let supplied = judged(&format!("{}{leaf}", authority.pem), &key.serialize_pem()).unwrap();
    assert_eq!(
        supplied.warnings,
        [
            "The certificate for the key came after another certificate in \"certificate.pem\"; the install puts it first in its copy, and other programs may need the file in that order too."
        ]
    );
    // The copy has the key's certificate first, and then the authority's.
    let reordered = blocks(supplied.chain.as_bytes()).unwrap();
    let first_der = blocks(leaf.as_bytes()).unwrap().remove(0).der;
    assert_eq!(reordered.first().unwrap().der.as_slice(), first_der.as_slice());
    assert_eq!(reordered.len(), 2);
    // Read again, the copy needs no change.
    assert_eq!(judged(&supplied.chain, supplied.expose_key()).unwrap().warnings, Vec::<String>::new());
}

#[test]
fn the_authority_at_the_top_of_the_chain_is_named_and_a_self_signed_certificate_names_none() {
    let root = Authority::root("Observatory Test Root");
    let middle = Authority::below("Observatory Test Intermediate", &root);
    let key = p256();
    let leaf = middle.sign(&server(&[HOST]), &key);
    let key_pem = key.serialize_pem();
    // Without the root in the file, the issuer of the last certificate; with it, the root itself.
    assert_eq!(
        judged(&format!("{leaf}{}", middle.pem), &key_pem).unwrap().authority.as_deref(),
        Some("Observatory Test Root")
    );
    assert_eq!(
        judged(&format!("{leaf}{}{}", middle.pem, root.pem), &key_pem).unwrap().authority.as_deref(),
        Some("Observatory Test Root")
    );
    // The certificate alone names only its own issuer; what is above it, the file does not say.
    assert_eq!(judged(&leaf, &key_pem).unwrap().authority.as_deref(), Some("Observatory Test Intermediate"));
    let alone = server(&[HOST]).self_signed(&key).unwrap().pem();
    assert_eq!(judged(&alone, &key_pem).unwrap().authority, None);
}

#[test]
fn a_certificate_that_has_expired_is_not_valid_yet_or_expires_within_a_week_is_refused() {
    let authority = Authority::root("Observatory Test Authority");
    let key = p256();
    let dated = |from: (i32, u8, u8), until: (i32, u8, u8)| {
        let mut params = server(&[HOST]);
        params.not_before = date_time_ymd(from.0, from.1, from.2);
        params.not_after = date_time_ymd(until.0, until.1, until.2);
        authority.sign(&params, &key) + &authority.pem
    };
    let key_pem = key.serialize_pem();
    assert_eq!(
        refusal(&dated((2026, 1, 1), (2026, 11, 1)), &key_pem),
        "The certificate expired on 2026-11-01; renew it, then run the install again."
    );
    assert_eq!(
        refusal(&dated((2026, 12, 10), (2027, 3, 1)), &key_pem),
        "The certificate is valid only from 2026-12-10; check the clock of this server, or wait until then."
    );
    assert_eq!(
        refusal(&dated((2026, 10, 1), (2026, 12, 2)), &key_pem),
        "The certificate expires on 2026-12-02, in 2 days, which is too soon for a new install; renew it, then run the install again."
    );
    // Within 30 days: a warning, and the install goes on.
    assert_eq!(
        warnings(&dated((2026, 10, 1), (2026, 12, 19)), &key_pem),
        [
            "The certificate expires on 2026-12-19, in 19 days; renew it before then, and give the new files to observatory install --rewrite-files."
        ]
    );
}

#[test]
fn a_certificate_for_another_hostname_is_refused_with_its_names() {
    let authority = Authority::root("Observatory Test Authority");
    let key = p256();
    let certificate = authority.sign(&server(&["other.example.com", "www.example.com"]), &key) + &authority.pem;
    assert_eq!(
        refusal(&certificate, &key.serialize_pem()),
        "The certificate is for other.example.com, www.example.com, not for observatory.example.com; give a certificate for observatory.example.com, or run the install again with the hostname that it is for."
    );
}

#[test]
fn a_wildcard_covers_exactly_one_label() {
    let authority = Authority::root("Observatory Test Authority");
    let key = p256();
    let certificate = authority.sign(&server(&["*.example.com"]), &key) + &authority.pem;
    let key_pem = key.serialize_pem();
    assert_eq!(judged(&certificate, &key_pem).unwrap().covered_by, "*.example.com");
    for hostname in ["example.com", "a.observatory.example.com"] {
        let hostname = Hostname::parse(hostname).unwrap();
        let sentence = judged_for(&certificate, &key_pem, &hostname).unwrap_err();
        assert!(sentence.starts_with("The certificate is for *.example.com, not for "), "{sentence}");
    }
}

#[test]
fn one_of_several_subject_alternative_names_covers_the_hostname_whatever_its_capitals() {
    let authority = Authority::root("Observatory Test Authority");
    let key = p256();
    let certificate = authority.sign(&server(&["www.example.com", "Observatory.Example.com"]), &key) + &authority.pem;
    assert_eq!(judged(&certificate, &key.serialize_pem()).unwrap().covered_by, "Observatory.Example.com");
}

#[test]
fn a_hostname_in_the_common_name_only_is_refused_because_browsers_ignore_it() {
    let authority = Authority::root("Observatory Test Authority");
    let key = p256();
    let mut params = server(&[]);
    params.distinguished_name = named(HOST);
    let certificate = authority.sign(&params, &key) + &authority.pem;
    assert_eq!(
        refusal(&certificate, &key.serialize_pem()),
        "The certificate names observatory.example.com only as its common name, which browsers ignore; ask for a certificate that names it as a subject alternative name."
    );
}

#[test]
fn a_key_that_does_not_belong_to_the_certificate_is_refused() {
    let (certificate, _) = usual();
    let mismatch = "The key in \"key.pem\" does not belong to the certificate in \"certificate.pem\"; give the key that was made with this certificate.";
    assert_eq!(refusal(&certificate, &p256().serialize_pem()), mismatch);
    assert_eq!(refusal(&certificate, RSA_2048_KEY), mismatch);
    // An RSA certificate with another RSA key.
    let authority = Authority::root("Observatory Test Authority");
    let rsa = KeyPair::from_pem_and_sign_algo(RSA_2048_KEY, &PKCS_RSA_SHA256).unwrap();
    let rsa_certificate = authority.sign(&server(&[HOST]), &rsa);
    let other = include_str!("../../tests/fixtures/rsa-1024-key.txt");
    assert_eq!(refusal(&rsa_certificate, other), mismatch);
}

#[test]
fn a_key_of_a_kind_that_browsers_do_not_take_is_refused() {
    let authority = Authority::root("Observatory Test Authority");
    let ed25519 = KeyPair::generate_for(&PKCS_ED25519).unwrap();
    let certificate = authority.sign(&server(&[HOST]), &ed25519) + &authority.pem;
    assert_eq!(
        refusal(&certificate, &ed25519.serialize_pem()),
        "The certificate has a key that browsers do not accept for https (Ed25519); use a certificate with an RSA key, or an ECDSA key on the curve P-256 or P-384."
    );
    let (certificate, _) = usual();
    assert_eq!(
        refusal(&certificate, &ed25519.serialize_pem()),
        "The key in \"key.pem\" is of a kind that the install cannot use (Ed25519); give the RSA or ECDSA key of the certificate."
    );
}

#[test]
fn a_key_with_a_passphrase_an_ssh_key_and_two_keys_are_refused() {
    let (certificate, key) = usual();
    let cases = [
        (
            "-----BEGIN ENCRYPTED PRIVATE KEY-----\nMIIB\n-----END ENCRYPTED PRIVATE KEY-----\n".to_owned(),
            "\"key.pem\" is protected with a passphrase, which the https front cannot type; remove it (openssl pkey -in \"key.pem\" -out key.pem), then give the new file.",
        ),
        (
            "-----BEGIN RSA PRIVATE KEY-----\nProc-Type: 4,ENCRYPTED\nDEK-Info: AES-128-CBC,0011\n\nMIIB\n-----END RSA PRIVATE KEY-----\n".to_owned(),
            "\"key.pem\" is protected with a passphrase, which the https front cannot type; remove it (openssl pkey -in \"key.pem\" -out key.pem), then give the new file.",
        ),
        (
            "-----BEGIN OPENSSH PRIVATE KEY-----\nb3BlbnNzaA==\n-----END OPENSSH PRIVATE KEY-----\n".to_owned(),
            "\"key.pem\" is an SSH key, not the key of a certificate; give the key file of the certificate.",
        ),
        (
            format!("{key}{}", p256().serialize_pem()),
            "\"key.pem\" holds more than one private key; give a file with the certificate's key alone.",
        ),
        (
            certificate.clone(),
            "\"key.pem\" holds no private key in PEM form, the text that starts with -----BEGIN PRIVATE KEY-----; give the key file of the certificate.",
        ),
    ];
    for (key, sentence) in cases {
        assert_eq!(refusal(&certificate, &key), sentence, "{key}");
    }
    // A key file that also holds the certificate is fine.
    assert!(judged(&certificate, &format!("{certificate}{key}")).is_ok());
}

#[test]
fn files_that_are_not_pem_or_are_damaged_are_refused_with_what_to_do() {
    let (certificate, key) = usual();
    let der = blocks(certificate.as_bytes()).unwrap().remove(0).der;
    // The DER of a certificate is not text; `judge` reads bytes, so the test passes them as bytes.
    let der_judged =
        judge((Path::new("certificate.pem"), &der), (Path::new("key.pem"), key.as_bytes()), &host(), now());
    assert_eq!(
        der_judged.unwrap_err(),
        "\"certificate.pem\" holds a certificate in the binary form DER; convert it to PEM (openssl x509 -inform der -in \"certificate.pem\" -out certificate.pem), then give that file."
    );
    assert_eq!(
        refusal("", &key),
        "\"certificate.pem\" holds no certificate in PEM form, the text that starts with -----BEGIN CERTIFICATE-----; give the certificate in that form."
    );
    let damaged = "\"certificate.pem\" is damaged: a part of it cannot be read as a certificate; give the file as the certificate authority sent it.";
    assert_eq!(refusal("-----BEGIN CERTIFICATE-----\n!!!!\n-----END CERTIFICATE-----\n", &key), damaged);
    assert_eq!(refusal("-----BEGIN CERTIFICATE-----\nMIIB\n", &key), damaged);
    assert_eq!(refusal("-----BEGIN CERTIFICATE-----\nMIIB\n-----END PRIVATE KEY-----\n", &key), damaged);
    assert_eq!(refusal("-----BEGIN CERTIFICATE-----\nAAAA\n-----END CERTIFICATE-----\n", &key), damaged);
    let key_der = blocks(key.as_bytes()).unwrap().remove(0).der;
    let key_judged =
        judge((Path::new("certificate.pem"), certificate.as_bytes()), (Path::new("key.pem"), &key_der), &host(), now());
    assert!(key_judged.unwrap_err().starts_with("\"key.pem\" holds a key in the binary form DER"));
}

#[test]
fn a_certificate_file_that_also_holds_a_key_gives_only_its_certificates() {
    let (certificate, key) = usual();
    let supplied = judged(&format!("{key}{certificate}"), &key).unwrap();
    assert!(!supplied.chain.contains("PRIVATE KEY"), "{}", supplied.chain);
    assert_eq!(supplied.chain.matches("-----BEGIN CERTIFICATE-----").count(), 2);
}

#[test]
fn a_self_signed_certificate_is_warned_about() {
    let key = p256();
    let certificate = server(&[HOST]).self_signed(&key).unwrap().pem();
    let found = warnings(&certificate, &key.serialize_pem());
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found.first().unwrap().starts_with("The certificate is self-signed, so browsers trust it only on devices"),
        "{found:?}"
    );
}

#[test]
fn a_certificate_without_its_issuer_is_warned_about_with_the_issuers_name() {
    let authority = Authority::root("Observatory Test Authority");
    let key = p256();
    let alone = authority.sign(&server(&[HOST]), &key);
    assert_eq!(
        warnings(&alone, &key.serialize_pem()),
        [
            "The certificate file holds no certificate of the authority that issued it (Observatory Test Authority), so browsers that do not know that authority already will not trust it; add the issuing certificates after the certificate in the file."
        ]
    );
}

#[test]
fn a_chain_in_order_passes_and_one_out_of_order_is_warned_about() {
    let root = Authority::root("Observatory Test Root");
    let middle = Authority::below("Observatory Test Intermediate", &root);
    let key = p256();
    let leaf = middle.sign(&server(&[HOST]), &key);
    let key_pem = key.serialize_pem();
    assert_eq!(warnings(&format!("{leaf}{}", middle.pem), &key_pem), Vec::<String>::new());
    assert_eq!(warnings(&format!("{leaf}{}{}", middle.pem, root.pem), &key_pem), Vec::<String>::new());
    assert_eq!(
        warnings(&format!("{leaf}{}{}", root.pem, middle.pem), &key_pem),
        [
            "The certificates in the file are not in order, and some browsers will not trust them; put the certificate first, then the certificate that issued it, and so on."
        ]
    );
}

#[test]
fn the_extended_key_usage_must_allow_a_web_server() {
    let authority = Authority::root("Observatory Test Authority");
    let key = p256();
    let with = |uses: Vec<ExtendedKeyUsagePurpose>| {
        let mut params = server(&[HOST]);
        params.extended_key_usages = uses;
        judged(&(authority.sign(&params, &key) + &authority.pem), &key.serialize_pem())
            .map(|supplied| supplied.warnings)
    };
    assert_eq!(
        with(Vec::new()),
        Ok(vec![
            "The certificate does not say that it is for web servers (it has no extended key usage), and Safari refuses such a certificate; ask for one with the usage server authentication.".to_owned()
        ])
    );
    // Every browser refuses a certificate whose usage excludes web servers: the install does too.
    assert_eq!(
        with(vec![ExtendedKeyUsagePurpose::ClientAuth]),
        Err("The certificate is not allowed for web servers (its extended key usage lacks server authentication), and every browser refuses it; ask for a certificate with the usage server authentication.".to_owned())
    );
    assert_eq!(with(vec![ExtendedKeyUsagePurpose::Any]), Ok(Vec::new()));
    assert_eq!(with(vec![ExtendedKeyUsagePurpose::ClientAuth, ExtendedKeyUsagePurpose::ServerAuth]), Ok(Vec::new()));
}

#[test]
fn a_certificate_valid_for_more_than_825_days_is_warned_about() {
    let authority = Authority::root("Observatory Test Authority");
    let key = p256();
    let mut params = server(&[HOST]);
    params.not_before = date_time_ymd(2026, 1, 1);
    params.not_after = date_time_ymd(2029, 1, 1);
    assert_eq!(
        warnings(&(authority.sign(&params, &key) + &authority.pem), &key.serialize_pem()),
        [
            "The certificate is valid for 1096 days, more than the 825 that Safari accepts, so Safari will refuse it; ask for one that is valid for at most 825 days."
        ]
    );
}

#[test]
fn a_weak_rsa_key_and_a_sha1_signature_are_refused_because_every_browser_refuses_them() {
    assert_eq!(
        refusal(
            include_str!("../../tests/fixtures/rsa-1024-certificate.txt"),
            include_str!("../../tests/fixtures/rsa-1024-key.txt"),
        ),
        "The certificate's RSA key has 1024 bits, and every browser refuses fewer than 2048; ask for a certificate with a key of 2048 bits or more."
    );
    assert_eq!(
        refusal(
            include_str!("../../tests/fixtures/sha1-certificate.txt"),
            include_str!("../../tests/fixtures/sha1-key.txt")
        ),
        "The certificate file holds a certificate signed with SHA-1 or MD5, which every browser refuses; ask for certificates signed with SHA-256."
    );
}

#[test]
fn a_name_covers_a_hostname_as_browsers_read_it() {
    assert!(covers("observatory.example.com", "observatory.example.com"));
    assert!(covers("OBSERVATORY.example.com.", "observatory.example.com"));
    assert!(covers("*.example.com", "observatory.example.com"));
    assert!(!covers("*.example.com", "example.com"));
    assert!(!covers("*.example.com", "a.observatory.example.com"));
    assert!(!covers("*.com", "example.com"));
    assert!(!covers("obs*.example.com", "observatory.example.com"));
    assert!(!covers("*.*.example.com", "a.b.example.com"));
}

#[test]
fn pem_is_written_in_lines_of_64_and_read_back_the_same() {
    let bytes: Vec<u8> = (0..=255).collect();
    let text = pem("CERTIFICATE", &bytes).as_str().to_owned();
    assert!(text.lines().all(|line| line.len() <= 64), "{text}");
    let found = blocks(text.replace('\n', "\r\n").as_bytes()).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found.first().unwrap().der.as_slice(), bytes.as_slice());
    // Text around the blocks is skipped, as OpenSSL does.
    let found = blocks(format!("Bag Attributes\n  friendlyName: x\n{text}trailing words\n").as_bytes()).unwrap();
    assert_eq!(found.first().unwrap().label, "CERTIFICATE");
}

#[test]
fn a_file_is_read_up_to_one_mebibyte_and_a_missing_one_or_a_folder_says_so() {
    let folder = TempFolder::new("certificate-read");
    let missing = folder.path().join("missing.pem");
    assert_eq!(read(&missing).unwrap_err(), format!("{missing:?} does not exist; check the path, then try again."));
    assert_eq!(
        read(Path::new("~/certificates/observatory.pem")).unwrap_err(),
        "\"~/certificates/observatory.pem\" does not exist; type the full path, without ~ at its start, then try again."
    );
    assert_eq!(
        read(folder.path()).unwrap_err(),
        format!("{:?} is a folder; give the path of the file itself.", folder.path())
    );
    let large = folder.path().join("large.pem");
    std::fs::write(&large, vec![b'a'; 1024 * 1024 + 1]).unwrap();
    assert!(read(&large).unwrap_err().contains("is larger than 1 MiB"));
    let fine = folder.path().join("fine.pem");
    std::fs::write(&fine, "text").unwrap();
    assert_eq!(read(&fine).unwrap().as_slice(), b"text");
}
