//! The tests of the install, from the checks to the files, on the fake machine.
//!
//! The files are written for real, into a temporary folder. The settings, the container file,
//! the https front's file and `install.toml` are compared with the stored examples in
//! `tests/golden/<case>/`, after the install's random project name is replaced by
//! [`GOLDEN_PROJECT`]. After a deliberate change of a template, write the examples again with
//! `OBSERVATORY_WRITE_GOLDEN=1 cargo test -p observatory-cli golden`, and read the change in the
//! diff before it is committed.

use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};

use rcgen::{
    BasicConstraints, CertificateParams, DistinguishedName, DnType, ExtendedKeyUsagePurpose, IsCa, Issuer, KeyPair,
    PKCS_ECDSA_P256_SHA256, date_time_ymd,
};

use super::{Given, Mode, Request, Route, install};
use crate::cli::{Failure, Status};
use crate::fake::{FakeSystem, FakeTerminal, TempFolder};
use crate::record;
use crate::secrets::DatabaseRole;
use crate::system::{Ran, RunError, UserIds, Writable};

const HOST: &str = "observatory.example.com";

/// The image that every test names, so that the stored examples do not change with the version.
const IMAGE: &str = "observatory-server:0.1.0";

/// The project name that the stored examples hold in place of the random one.
const GOLDEN_PROJECT: &str = "observatory-000000000000";

/// The files that the stored examples hold.
const COMPARED: [&str; 4] = ["settings.toml", "compose.yaml", "Caddyfile", "install.toml"];

fn request(folder: &Path, mode: Mode) -> Request {
    Request {
        folder: folder.to_owned(),
        mode,
        server_image: IMAGE.to_owned(),
        rewrite_files: false,
        images: None,
        accept_earlier_data: false,
    }
}

fn rewrite(folder: &Path, mode: Mode) -> Request {
    Request { rewrite_files: true, ..request(folder, mode) }
}

/// An install with the automatic certificate, every answer given as an option.
fn automatic() -> Mode {
    Mode::Server(Given {
        hostname: Some(HOST.to_owned()),
        route: Some(Route::Automatic),
        accept_public_logs: true,
        ..Given::default()
    })
}

/// An install with the company's own certificate from these files.
fn own(certificate: &Path, key: &Path) -> Mode {
    Mode::Server(Given {
        hostname: Some(HOST.to_owned()),
        route: Some(Route::Own),
        certificate_file: Some(certificate.to_owned()),
        key_file: Some(key.to_owned()),
        ..Given::default()
    })
}

/// The parameters of a certificate for [`HOST`], valid from 2026-10-01 to 2027-02-27.
fn server_params() -> CertificateParams {
    let mut params = CertificateParams::new(vec![HOST.to_owned()]).unwrap();
    params.not_before = date_time_ymd(2026, 10, 1);
    params.not_after = date_time_ymd(2027, 2, 27);
    params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
    let mut name = DistinguishedName::new();
    name.push(DnType::CommonName, HOST);
    params.distinguished_name = name;
    params
}

/// A self-signed certificate for [`HOST`] and its key, written into `folder`.
fn certificate_files(folder: &Path) -> (PathBuf, PathBuf) {
    let key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).unwrap();
    let certificate = folder.join("certificate.pem");
    let key_file = folder.join("key.pem");
    fs::write(&certificate, server_params().self_signed(&key).unwrap().pem()).unwrap();
    fs::write(&key_file, key.serialize_pem()).unwrap();
    (certificate, key_file)
}

/// A certificate for [`HOST`] that the authority "Example Company Root" issued, with that
/// authority's certificate after it, and its key, written into `folder`.
fn issued_files(folder: &Path) -> (PathBuf, PathBuf) {
    let root_key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).unwrap();
    let mut root = CertificateParams::new(Vec::<String>::new()).unwrap();
    root.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    let mut name = DistinguishedName::new();
    name.push(DnType::CommonName, "Example Company Root");
    root.distinguished_name = name;
    let root_pem = root.self_signed(&root_key).unwrap().pem();
    let key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).unwrap();
    let leaf = server_params().signed_by(&key, &Issuer::from_params(&root, &root_key)).unwrap().pem();
    let certificate = folder.join("chain.pem");
    let key_file = folder.join("key.pem");
    fs::write(&certificate, format!("{leaf}{root_pem}")).unwrap();
    fs::write(&key_file, key.serialize_pem()).unwrap();
    (certificate, key_file)
}

fn mode_of(path: &Path) -> u32 {
    fs::symlink_metadata(path).unwrap().permissions().mode() & 0o7777
}

/// The project that the install in `folder` wrote into its record.
fn project_of(folder: &Path) -> String {
    record::read(&folder.join("install.toml")).unwrap().unwrap().project.as_str().to_owned()
}

/// Compares the written files with the stored examples of `case`, or writes the examples.
fn assert_golden(case: &str, folder: &Path) {
    let golden = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden").join(case);
    let project = project_of(folder);
    for name in COMPARED {
        let written = fs::read_to_string(folder.join(name)).unwrap().replace(&project, GOLDEN_PROJECT);
        let example = golden.join(name);
        if std::env::var_os("OBSERVATORY_WRITE_GOLDEN").is_some() {
            fs::create_dir_all(&golden).unwrap();
            fs::write(&example, &written).unwrap();
            continue;
        }
        let expected =
            fs::read_to_string(&example).expect("the stored example exists; write it with OBSERVATORY_WRITE_GOLDEN=1");
        assert_eq!(written, expected, "{case}/{name} differs from its stored example");
    }
}

/// Every file in `folder`, by its path in the folder, with its bytes.
fn snapshot(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut found = Vec::new();
    let mut waiting = vec![folder.to_owned()];
    while let Some(next) = waiting.pop() {
        for entry in fs::read_dir(&next).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                waiting.push(path);
            } else {
                found.push((path.strip_prefix(folder).unwrap().to_owned(), fs::read(&path).unwrap()));
            }
        }
    }
    found.sort();
    found
}

#[test]
fn golden_automatic_certificate() {
    let folder = TempFolder::new("golden-automatic");
    let mut terminal = FakeTerminal::silent();
    let ended = install(&FakeSystem::new(), &mut terminal, &request(folder.path(), automatic()));
    assert_eq!(ended, Ok(()));
    assert_golden("automatic", folder.path());
}

#[test]
fn golden_own_certificate() {
    let source = TempFolder::new("golden-own-source");
    let (certificate, key) = certificate_files(source.path());
    let folder = TempFolder::new("golden-own");
    let mut terminal = FakeTerminal::silent();
    let ended = install(&FakeSystem::new(), &mut terminal, &request(folder.path(), own(&certificate, &key)));
    assert_eq!(ended, Ok(()));
    assert_golden("own", folder.path());
}

#[test]
fn golden_local_trial() {
    let folder = TempFolder::new("golden-local");
    let system = FakeSystem::new().running_as(UserIds::new(501, 20));
    let ended = install(&system, &mut FakeTerminal::silent(), &request(folder.path(), Mode::Local { port: 80 }));
    assert_eq!(ended, Ok(()));
    assert_golden("local", folder.path());
}

#[test]
fn an_install_says_each_step_from_the_checks_to_the_setup_code() {
    let folder = TempFolder::new("transcript");
    let mut terminal = FakeTerminal::silent();
    install(&FakeSystem::new(), &mut terminal, &request(folder.path(), automatic())).unwrap();
    let project = project_of(folder.path());
    let at = |name: &str| format!("{:?}", folder.path().join(name));
    let expected = [
        "✓ Running as root".to_owned(),
        "✓ No account on this server has the user id 65532, which the server runs as".to_owned(),
        "✓ Docker 29.7.2 is running".to_owned(),
        "✓ Docker Compose 5.5.1 is installed".to_owned(),
        format!("✓ The folder {:?} can be written", folder.path()),
        format!("✓ Docker holds nothing of another install under this install's project {project}"),
        "✓ Ports 80 and 443 are free".to_owned(),
        "✓ observatory.example.com points at 93.184.216.34".to_owned(),
        "✓ Agreed with --accept-public-logs: The automatic certificate comes from a public certificate authority, Let's Encrypt or ZeroSSL: the https front asks it over the internet for the certificate, and again every few weeks to renew it, and the hostname observatory.example.com then appears in public certificate logs, where anyone can read it. The install downloads the pinned Caddy and PostgreSQL images from Docker Hub, over the internet, unless this server has them already.".to_owned(),
        "✓ Docker has the server's image observatory-server:0.1.0".to_owned(),
        "✓ Docker has the Caddy image that this version pins, as observatory-front:2.11.9-alpine".to_owned(),
        "✓ Docker has the PostgreSQL image that this version pins, as observatory-database:19.0-trixie".to_owned(),
        format!("✓ Made the three database passwords in {}, which only root can open", at("secrets")),
        format!("✓ Wrote {}", at("settings.toml")),
        format!("✓ Wrote {}", at("Caddyfile")),
        format!("✓ Wrote {}", at("compose.yaml")),
        format!("✓ Wrote {}", at("install.toml")),
        "Starting the database, and waiting until it is healthy.".to_owned(),
        "✓ Database is ready".to_owned(),
        "Starting the server and the front, and waiting until the server is ready.".to_owned(),
        "✓ Observatory is running at https://observatory.example.com".to_owned(),
        String::new(),
        "Open https://observatory.example.com and enter this code:".to_owned(),
        String::new(),
        "    7KQ4-M9TX    works until the first account is made, and at most until 2026-11-30 12:00 UTC".to_owned(),
    ];
    assert_eq!(terminal.lines(), expected);
    assert_eq!(terminal.warnings(), Vec::<String>::new());
    assert!(record::Project::parse(&project).is_some(), "{project}");
}

/// What every route on a server says about the images without `--images`.
const DOWNLOAD_ON_A_SERVER: &str = "The install downloads the pinned Caddy and PostgreSQL images from Docker Hub, over the internet, unless this server has them already.";

/// What every route says about the images with `--images`, on a server and in a trial.
const NO_DOWNLOAD: &str = "The install downloads no image: the images file holds every image that it needs.";

/// The place of the one line of progress that holds `sentence`. No warning and no question holds it.
fn said_once(terminal: &FakeTerminal, sentence: &str) -> usize {
    assert!(!terminal.warnings().iter().chain(terminal.questions()).any(|other| other.contains(sentence)));
    let places: Vec<usize> =
        terminal.lines().iter().enumerate().filter(|(_, line)| line.contains(sentence)).map(|(at, _)| at).collect();
    assert_eq!(places.len(), 1, "said once: {sentence}\n{:#?}", terminal.lines());
    places.first().copied().unwrap()
}

/// The line of progress at `at`, or an empty one.
fn line_at(terminal: &FakeTerminal, at: usize) -> &str {
    terminal.lines().get(at).map_or("", String::as_str)
}

/// Runs every route with the images file `images`, or without one, and checks that each says the
/// sentence about the images once, in its place: `on_a_server` on a server, `on_the_machine` in
/// a trial.
fn every_route_says(images: Option<&Path>, on_a_server: &str, on_the_machine: &str) {
    let with_images = |request: Request| Request { images: images.map(Path::to_owned), ..request };

    // The automatic route, agreed by option: the line of the agreement ends with it.
    let folder = TempFolder::new("download-automatic");
    let mut terminal = FakeTerminal::silent();
    install(&FakeSystem::new(), &mut terminal, &with_images(request(folder.path(), automatic()))).unwrap();
    let line = line_at(&terminal, said_once(&terminal, on_a_server));
    assert!(line.starts_with("✓ Agreed with --accept-public-logs: The automatic certificate comes from"), "{line}");
    assert!(line.ends_with(&format!("where anyone can read it. {on_a_server}")), "{line}");

    // The automatic route, asked: the notice before the question ends with it.
    let folder = TempFolder::new("download-automatic-asked");
    let mut terminal = FakeTerminal::answering(&[HOST, "1", "yes"]);
    let asked = with_images(request(folder.path(), Mode::Server(Given::default())));
    install(&FakeSystem::new(), &mut terminal, &asked).unwrap();
    let line = line_at(&terminal, said_once(&terminal, on_a_server));
    assert!(line.starts_with("The automatic certificate comes from"), "{line}");
    assert!(line.ends_with(on_a_server), "{line}");

    // The company's own, by option and asked: its own line, right after the certificate's.
    let source = TempFolder::new("download-own-source");
    let (certificate, key) = certificate_files(source.path());
    let typed = [HOST, "2", certificate.to_str().unwrap(), key.to_str().unwrap()];
    for (mut terminal, mode) in [
        (FakeTerminal::silent(), own(&certificate, &key)),
        (FakeTerminal::answering(&typed), Mode::Server(Given::default())),
    ] {
        let folder = TempFolder::new("download-own");
        install(&FakeSystem::new(), &mut terminal, &with_images(request(folder.path(), mode))).unwrap();
        let at = said_once(&terminal, on_a_server);
        assert_eq!(line_at(&terminal, at), on_a_server);
        assert!(
            line_at(&terminal, at.saturating_sub(1)).starts_with("✓ The certificate covers observatory.example.com")
        );
    }

    // The local trial asks nothing: its own line, after the checks and before the images.
    let folder = TempFolder::new("download-local");
    let system = FakeSystem::new().running_as(UserIds::new(501, 20));
    let mut terminal = FakeTerminal::silent();
    install(&system, &mut terminal, &with_images(request(folder.path(), Mode::Local { port: 8081 }))).unwrap();
    let at = said_once(&terminal, on_the_machine);
    assert_eq!(line_at(&terminal, at), on_the_machine);
    assert_eq!(line_at(&terminal, at.saturating_sub(1)), "✓ Port 8081 of this machine is free on 127.0.0.1 and ::1");
    let next = if images.is_some() { "Loading the images from " } else { "✓ Docker has the server's image " };
    assert!(line_at(&terminal, at.saturating_add(1)).starts_with(next), "{:#?}", terminal.lines());
    assert!(!terminal.lines().iter().any(|line| line.contains("this server")), "{:#?}", terminal.lines());
}

#[test]
fn without_an_images_file_every_route_says_once_that_the_install_downloads_the_pinned_images() {
    every_route_says(None, DOWNLOAD_ON_A_SERVER, &DOWNLOAD_ON_A_SERVER.replace("this server", "this machine"));
}

#[test]
fn with_an_images_file_every_route_says_once_that_the_install_downloads_no_image() {
    let source = TempFolder::new("download-none-source");
    let images = source.path().join("observatory-images-0.1.0-arm64.tar");
    fs::write(&images, "images").unwrap();
    every_route_says(Some(&images), NO_DOWNLOAD, NO_DOWNLOAD);
}

#[test]
fn two_installs_get_two_projects_so_neither_takes_over_the_others_containers() {
    let first = TempFolder::new("project-first");
    let second = TempFolder::new("project-second");
    let system = FakeSystem::new();
    install(&system, &mut FakeTerminal::silent(), &request(first.path(), automatic())).unwrap();
    install(&system, &mut FakeTerminal::silent(), &request(second.path(), automatic())).unwrap();
    assert_ne!(project_of(first.path()), project_of(second.path()));
    let compose = fs::read_to_string(first.path().join("compose.yaml")).unwrap();
    assert!(compose.contains(&format!("\nname: {}\n", project_of(first.path()))), "{compose}");
}

#[test]
fn the_passwords_are_files_that_only_root_can_open_and_the_servers_user_can_read() {
    let folder = TempFolder::new("secrets");
    let system = FakeSystem::new();
    install(&system, &mut FakeTerminal::silent(), &request(folder.path(), automatic())).unwrap();
    let secrets = folder.path().join("secrets");
    assert_eq!(mode_of(&secrets), 0o700);
    let mut inodes = Vec::new();
    let mut passwords = Vec::new();
    for role in DatabaseRole::ALL {
        let path = secrets.join(role.file_name());
        assert_eq!(mode_of(&path), 0o400, "{path:?}");
        let text = fs::read_to_string(&path).unwrap();
        assert_eq!(text.len(), 64, "no line break at the end");
        assert!(observatory_server::db::Password::new(text.clone()).is_ok());
        passwords.push(text);
        inodes.push((fs::metadata(&path).unwrap().ino(), UserIds::new(65532, 65532)));
    }
    // Each of the three went to the server's user, and nothing else did.
    assert_eq!(system.given(), inodes);
    passwords.sort();
    passwords.dedup();
    assert_eq!(passwords.len(), 3, "three different passwords");
    // The plain files are readable by the containers.
    for name in COMPARED {
        assert_eq!(mode_of(&folder.path().join(name)), 0o644, "{name}");
    }
    assert_eq!(mode_of(folder.path()), 0o700, "the folder existed already and keeps its mode");
}

#[test]
fn a_missing_folder_is_made_with_its_mode_on_the_way() {
    let temporary = TempFolder::new("made");
    let folder = temporary.path().join("srv/observatory");
    install(&FakeSystem::new(), &mut FakeTerminal::silent(), &request(&folder, automatic())).unwrap();
    assert_eq!(mode_of(&folder), 0o755);
    assert_eq!(mode_of(&temporary.path().join("srv")), 0o755);
}

#[test]
fn no_password_or_key_appears_in_any_file_but_its_own_or_on_the_screen() {
    let source = TempFolder::new("leak-source");
    let (certificate, key) = certificate_files(source.path());
    let folder = TempFolder::new("leak");
    let mut terminal = FakeTerminal::silent();
    install(&FakeSystem::new(), &mut terminal, &request(folder.path(), own(&certificate, &key))).unwrap();
    let secrets: Vec<String> = DatabaseRole::ALL
        .iter()
        .map(|role| fs::read_to_string(folder.path().join("secrets").join(role.file_name())).unwrap())
        .collect();
    let tls_key = fs::read_to_string(folder.path().join("secrets/tls-key.pem")).unwrap();
    let key_body = tls_key.lines().nth(1).unwrap().to_owned();
    for name in [COMPARED.as_slice(), &["tls/certificate.pem"]].concat() {
        let text = fs::read_to_string(folder.path().join(name)).unwrap();
        for secret in secrets.iter().chain([&key_body]) {
            assert!(!text.contains(secret.as_str()), "{name} holds a secret");
        }
    }
    let screen = [terminal.lines(), terminal.warnings()].concat().join("\n");
    for secret in secrets.iter().chain([&key_body]) {
        assert!(!screen.contains(secret.as_str()));
    }
}

#[test]
fn the_companys_certificate_and_key_are_written_with_their_modes_and_the_key_stays_with_root() {
    let source = TempFolder::new("own-source");
    let (certificate, key) = certificate_files(source.path());
    let folder = TempFolder::new("own");
    let system = FakeSystem::new();
    let mut terminal = FakeTerminal::silent();
    install(&system, &mut terminal, &request(folder.path(), own(&certificate, &key))).unwrap();
    let written_certificate = folder.path().join("tls/certificate.pem");
    let written_key = folder.path().join("secrets/tls-key.pem");
    assert_eq!(mode_of(&written_certificate), 0o644);
    assert_eq!(mode_of(&written_key), 0o400);
    assert!(fs::read_to_string(&written_key).unwrap().starts_with("-----BEGIN PRIVATE KEY-----\n"));
    assert_eq!(fs::read_to_string(&written_certificate).unwrap(), fs::read_to_string(&certificate).unwrap());
    let key_inode = fs::metadata(&written_key).unwrap().ino();
    assert!(
        system.given().iter().all(|(inode, _)| *inode != key_inode),
        "the https front runs as root and keeps the key to root"
    );
    // The self-signed certificate is warned about once, and the install goes on.
    assert_eq!(terminal.warnings().len(), 1, "{:?}", terminal.warnings());
    assert!(terminal.warnings().first().unwrap().starts_with("The certificate is self-signed"));
    assert!(terminal.lines().iter().any(|line| line
        == "✓ The certificate covers observatory.example.com until 2027-02-27, in 89 days, and the key belongs to it"));
}

#[test]
fn a_certificate_from_the_companys_authority_names_that_authority_and_what_every_device_needs() {
    let source = TempFolder::new("authority-source");
    let (certificate, key) = issued_files(source.path());
    let folder = TempFolder::new("authority");
    let mut terminal = FakeTerminal::silent();
    install(&FakeSystem::new(), &mut terminal, &request(folder.path(), own(&certificate, &key))).unwrap();
    assert_eq!(
        terminal.warnings(),
        [
            "The certificate was issued by Example Company Root; every device that opens Observatory must trust that authority, and passkeys fail on a device that does not."
        ]
    );
}

#[test]
fn a_trial_by_another_user_keeps_every_file_with_that_user_and_runs_the_server_as_that_user() {
    let folder = TempFolder::new("local-user");
    let system = FakeSystem::new().running_as(UserIds::new(501, 20));
    let mut terminal = FakeTerminal::silent();
    install(&system, &mut terminal, &request(folder.path(), Mode::Local { port: 8081 })).unwrap();
    assert_eq!(system.given(), Vec::new());
    let compose = fs::read_to_string(folder.path().join("compose.yaml")).unwrap();
    assert!(compose.contains("    user: \"501:20\"\n"), "{compose}");
    assert!(compose.contains("      - \"127.0.0.1:8081:80\"\n      - \"[::1]:8081:80\"\n"), "{compose}");
    assert!(terminal.lines().iter().any(|line| line.ends_with("which only this user can open")));
    assert!(!terminal.lines().iter().any(|line| line == "✓ Running as root"));
    assert!(!terminal.lines().iter().any(|line| line.starts_with("✓ No account")));
    assert!(
        fs::read_to_string(folder.path().join("install.toml")).unwrap().contains("address = \"http://localhost:8081\"")
    );
}

#[test]
fn a_trial_on_a_machine_without_ipv6_publishes_on_127_0_0_1_only() {
    let folder = TempFolder::new("local-ipv4");
    let system = FakeSystem::new().address_missing("[::1]:80");
    install(&system, &mut FakeTerminal::silent(), &request(folder.path(), Mode::Local { port: 80 })).unwrap();
    let compose = fs::read_to_string(folder.path().join("compose.yaml")).unwrap();
    assert!(compose.contains("      - \"127.0.0.1:80:80\"\n    configs:"), "{compose}");
}

#[test]
fn a_second_install_into_the_same_folder_is_refused_and_changes_nothing() {
    let folder = TempFolder::new("rerun");
    install(&FakeSystem::new(), &mut FakeTerminal::silent(), &request(folder.path(), automatic())).unwrap();
    let before = snapshot(folder.path());
    let ended = install(&FakeSystem::new(), &mut FakeTerminal::silent(), &request(folder.path(), automatic()));
    assert_eq!(
        ended,
        Err(Failure {
            status: Status::Failed,
            sentence: format!(
                "The folder {:?} already holds an install (settings.toml is there); to write its files again and keep its passwords, run the install again with --rewrite-files.",
                folder.path()
            ),
        })
    );
    assert_eq!(snapshot(folder.path()), before);
}

#[test]
fn rewrite_files_writes_the_files_again_and_keeps_every_password_and_the_project_as_they_were() {
    let folder = TempFolder::new("rewrite");
    install(&FakeSystem::new(), &mut FakeTerminal::silent(), &request(folder.path(), automatic())).unwrap();
    let project = project_of(folder.path());
    let passwords: Vec<Vec<u8>> = DatabaseRole::ALL
        .iter()
        .map(|role| fs::read(folder.path().join("secrets").join(role.file_name())).unwrap())
        .collect();
    // A password file that someone loosened is kept to root again.
    let owner_file = folder.path().join("secrets/database-owner-password");
    fs::set_permissions(&owner_file, fs::Permissions::from_mode(0o644)).unwrap();
    let local = rewrite(folder.path(), Mode::Local { port: 8081 });
    let mut terminal = FakeTerminal::silent();
    assert_eq!(install(&FakeSystem::new(), &mut terminal, &local), Ok(()));
    let kept: Vec<Vec<u8>> = DatabaseRole::ALL
        .iter()
        .map(|role| fs::read(folder.path().join("secrets").join(role.file_name())).unwrap())
        .collect();
    assert_eq!(kept, passwords);
    assert_eq!(project_of(folder.path()), project);
    assert_eq!(mode_of(&owner_file), 0o400);
    assert!(fs::read_to_string(folder.path().join("compose.yaml")).unwrap().contains("127.0.0.1:8081:80"));
    let lines = terminal.lines().join("\n");
    assert!(
        lines.contains(
            "✓ The folder holds an earlier install; its files will be written again, and its 3 database passwords are kept"
        ),
        "{lines}"
    );
    assert!(lines.contains("✓ Kept the three database passwords in "), "{lines}");
}

#[test]
fn a_rewrite_that_stops_at_a_question_changes_nothing() {
    let folder = TempFolder::new("rewrite-stopped");
    install(&FakeSystem::new(), &mut FakeTerminal::silent(), &request(folder.path(), automatic())).unwrap();
    let owner_file = folder.path().join("secrets/database-owner-password");
    fs::set_permissions(&owner_file, fs::Permissions::from_mode(0o644)).unwrap();
    let before = snapshot(folder.path());
    // The person gives no hostname: the input ends at the first question.
    let asked = rewrite(folder.path(), Mode::Server(Given::default()));
    let ended = install(&FakeSystem::new(), &mut FakeTerminal::answering(&[]), &asked).unwrap_err();
    assert_eq!(ended.sentence, "The install stopped, because no answer came; nothing was written.");
    assert_eq!(snapshot(folder.path()), before);
    assert_eq!(mode_of(&owner_file), 0o644, "not even a mode changed");
}

#[test]
fn rewrite_files_refuses_a_missing_password_beside_a_record_and_one_of_the_wrong_form() {
    let folder = TempFolder::new("rewrite-missing");
    install(&FakeSystem::new(), &mut FakeTerminal::silent(), &request(folder.path(), automatic())).unwrap();
    let app = folder.path().join("secrets/database-app-password");
    fs::remove_file(&app).unwrap();
    let before = snapshot(folder.path());
    let ended =
        install(&FakeSystem::new(), &mut FakeTerminal::silent(), &rewrite(folder.path(), automatic())).unwrap_err();
    assert_eq!(
        ended,
        Failure {
            status: Status::Failed,
            sentence: format!(
                "The folder {:?} holds the record of an install (install.toml), but its password file {app:?} is missing, and a new password could not open the database that the install may have made; put the file back from a backup, then run the install again.",
                folder.path()
            ),
        }
    );
    assert_eq!(snapshot(folder.path()), before, "no new password was made");

    fs::write(&app, "too short").unwrap();
    let ended =
        install(&FakeSystem::new(), &mut FakeTerminal::silent(), &rewrite(folder.path(), automatic())).unwrap_err();
    assert_eq!(ended.status, Status::Failed);
    assert!(ended.sentence.contains("does not hold a database password of the right form"), "{}", ended.sentence);
    assert_eq!(fs::read_to_string(&app).unwrap(), "too short", "a refused password is left as it is");
}

#[test]
fn a_folder_with_only_the_secrets_of_a_broken_install_counts_as_an_install_and_its_missing_passwords_are_made() {
    let folder = TempFolder::new("broken");
    fs::create_dir(folder.path().join("secrets")).unwrap();
    fs::write(folder.path().join("secrets/database-superuser-password"), "s".repeat(64)).unwrap();
    let ended =
        install(&FakeSystem::new(), &mut FakeTerminal::silent(), &request(folder.path(), automatic())).unwrap_err();
    assert!(ended.sentence.contains("(secrets/ is there)"), "{}", ended.sentence);
    // No install.toml: the earlier install never reached the start, so no database holds the passwords yet.
    let mut terminal = FakeTerminal::silent();
    install(&FakeSystem::new(), &mut terminal, &rewrite(folder.path(), automatic())).unwrap();
    assert_eq!(fs::read_to_string(folder.path().join("secrets/database-superuser-password")).unwrap(), "s".repeat(64));
    assert_eq!(fs::read_to_string(folder.path().join("secrets/database-app-password")).unwrap().len(), 64);
    assert!(
        terminal
            .lines()
            .iter()
            .any(|line| line.starts_with("✓ Kept one database password and made 2 database passwords in ")),
        "{:?}",
        terminal.lines()
    );
}

#[test]
fn a_record_that_cannot_be_read_ends_a_rewrite() {
    let folder = TempFolder::new("bad-record");
    install(&FakeSystem::new(), &mut FakeTerminal::silent(), &request(folder.path(), automatic())).unwrap();
    fs::write(folder.path().join("install.toml"), "project = [\n").unwrap();
    let ended =
        install(&FakeSystem::new(), &mut FakeTerminal::silent(), &rewrite(folder.path(), automatic())).unwrap_err();
    assert!(ended.sentence.contains("cannot be read as the record of an install"), "{}", ended.sentence);
}

#[test]
fn a_rewrite_refuses_containers_of_its_project_that_another_folder_made() {
    let folder = TempFolder::new("copied");
    install(&FakeSystem::new(), &mut FakeTerminal::silent(), &request(folder.path(), automatic())).unwrap();
    let system = FakeSystem::new().docker_answers("ps --all", Ok(Ran::success("/srv/the-original\n")));
    let ended = install(&system, &mut FakeTerminal::silent(), &rewrite(folder.path(), automatic())).unwrap_err();
    assert!(ended.sentence.contains("that were made from the folder \"/srv/the-original\""), "{}", ended.sentence);
}

#[test]
fn rewrite_files_with_the_automatic_certificate_removes_the_copies_of_the_companys() {
    let source = TempFolder::new("switch-source");
    let (certificate, key) = certificate_files(source.path());
    let folder = TempFolder::new("switch");
    install(&FakeSystem::new(), &mut FakeTerminal::silent(), &request(folder.path(), own(&certificate, &key))).unwrap();
    assert!(folder.path().join("secrets/tls-key.pem").exists());
    let mut terminal = FakeTerminal::silent();
    install(&FakeSystem::new(), &mut terminal, &rewrite(folder.path(), automatic())).unwrap();
    assert!(!folder.path().join("secrets/tls-key.pem").exists());
    assert!(!folder.path().join("tls/certificate.pem").exists());
    assert!(terminal.lines().iter().any(|line| line.starts_with("✓ Removed the copies of the company's certificate")));
    assert_golden("automatic", folder.path());
}

#[test]
fn the_first_check_that_fails_ends_the_install_before_anything_is_written() {
    let folder = TempFolder::new("first-check");
    let target = folder.path().join("install");
    let old = crate::fake::ENGINE.replacen("29.7.2", "27.5.1", 1);
    let cases: [(FakeSystem, &str); 7] = [
        (FakeSystem::new().running_as(UserIds::new(1000, 1000)), "The install must run as root"),
        (
            FakeSystem::new().with_account(65532, "nonroot"),
            "The account \"nonroot\" on this server has the user id 65532",
        ),
        (FakeSystem::new().docker_answers("info", Err(RunError::NotFound)), "Docker is not installed"),
        (FakeSystem::new().docker_answers("info", Ok(Ran::success(&old))), "Docker 27.5.1 lets other machines"),
        (
            FakeSystem::new().folder_is(Writable::OwnedByAnother(PathBuf::from("/home/alice"))),
            "The folder \"/home/alice\" belongs to another user",
        ),
        (FakeSystem::new().folder_is(Writable::Forbidden), "This user may not write to"),
        (FakeSystem::new().port_taken("0.0.0.0:443"), "Port 443 is in use"),
    ];
    for (system, start) in cases {
        let ended = install(&system, &mut FakeTerminal::silent(), &request(&target, automatic())).unwrap_err();
        assert_eq!(ended.status, Status::Failed);
        assert!(ended.sentence.starts_with(start), "{}", ended.sentence);
        assert!(!target.exists(), "{start}: nothing is written");
    }
}

#[test]
fn a_person_answers_the_questions_and_a_wrong_answer_is_asked_again() {
    let folder = TempFolder::new("asked");
    let given = Mode::Server(Given::default());
    let mut terminal = FakeTerminal::answering(&["https://observatory.example.com", HOST, "3", "1", "maybe", "yes"]);
    let ended = install(&FakeSystem::new(), &mut terminal, &request(folder.path(), given));
    assert_eq!(ended, Ok(()));
    assert_eq!(
        terminal.questions(),
        [
            "Hostname: ",
            "Hostname: ",
            "Type 1 or 2: ",
            "Type 1 or 2: ",
            "Go on with the automatic certificate? Type yes or no: ",
            "Go on with the automatic certificate? Type yes or no: "
        ]
    );
    assert!(
        terminal.lines().iter().any(
            |line| line == "✗ Type the hostname alone, without https:// in front, such as observatory.example.com."
        )
    );
    assert!(
        terminal
            .lines()
            .iter()
            .any(|line| line.starts_with("The automatic certificate comes from a public certificate authority"))
    );
    assert_golden("automatic", folder.path());
}

#[test]
fn a_person_who_turns_the_automatic_certificate_down_chooses_the_companys_own() {
    let source = TempFolder::new("declined-source");
    let (certificate, key) = certificate_files(source.path());
    let folder = TempFolder::new("declined");
    let missing = source.path().join("missing.pem");
    let mut terminal = FakeTerminal::answering(&[
        HOST,
        "1",
        "no",
        "2",
        missing.to_str().unwrap(),
        key.to_str().unwrap(),
        certificate.to_str().unwrap(),
        key.to_str().unwrap(),
    ]);
    let ended = install(&FakeSystem::new(), &mut terminal, &request(folder.path(), Mode::Server(Given::default())));
    assert_eq!(ended, Ok(()));
    assert!(terminal.lines().iter().any(|line| line == "Then choose the company's own certificate."));
    assert!(
        terminal
            .lines()
            .iter()
            .any(|line| line == &format!("✗ {missing:?} does not exist; check the path, then try again."))
    );
    assert!(folder.path().join("secrets/tls-key.pem").exists());
}

#[test]
fn a_person_who_turns_down_the_automatic_certificate_that_an_option_chose_ends_the_install() {
    let folder = TempFolder::new("declined-option");
    let chosen =
        Mode::Server(Given { hostname: Some(HOST.to_owned()), route: Some(Route::Automatic), ..Given::default() });
    let mut terminal = FakeTerminal::answering(&["no"]);
    let ended = install(&FakeSystem::new(), &mut terminal, &request(folder.path(), chosen)).unwrap_err();
    assert_eq!(
        ended,
        Failure {
            status: Status::Failed,
            sentence: "The install stopped, and nothing was written, because the automatic certificate needs the hostname in public certificate logs; to avoid that, run it again with --certificate own.".to_owned(),
        }
    );
    assert_eq!(terminal.questions(), ["Go on with the automatic certificate? Type yes or no: "]);
}

#[test]
fn a_private_address_on_this_server_is_a_warning_and_the_install_goes_on() {
    // Debian writes 127.0.1.1 for the server's own name into /etc/hosts.
    let folder = TempFolder::new("private-address");
    let system = FakeSystem::new().resolves_to(&["127.0.1.1"]);
    let mut terminal = FakeTerminal::silent();
    let ended = install(&system, &mut terminal, &request(folder.path(), automatic()));
    assert_eq!(ended, Ok(()));
    assert_eq!(terminal.warnings().len(), 1);
    assert!(
        terminal.warnings().first().unwrap().starts_with("On this server observatory.example.com points at 127.0.1.1")
    );
}

#[test]
fn a_private_name_sends_the_person_back_to_the_choice_and_fails_when_the_option_chose() {
    let folder = TempFolder::new("private-name");
    let mut terminal = FakeTerminal::answering(&["observatory.internal", "1"]);
    let ended = install(&FakeSystem::new(), &mut terminal, &request(folder.path(), Mode::Server(Given::default())))
        .unwrap_err();
    // The person was asked for the route again, and the input then ended.
    assert_eq!(terminal.questions(), ["Hostname: ", "Type 1 or 2: ", "Type 1 or 2: "]);
    assert!(
        terminal.lines().iter().any(|line| line.starts_with("✗ observatory.internal is a name for private networks"))
    );
    assert_eq!(
        ended,
        Failure {
            status: Status::Failed,
            sentence: "The install stopped, because no answer came; nothing was written.".to_owned()
        }
    );
    assert!(!folder.path().join("secrets").exists());

    let by_option = Mode::Server(Given {
        hostname: Some("observatory.internal".to_owned()),
        route: Some(Route::Automatic),
        accept_public_logs: true,
        ..Given::default()
    });
    let ended =
        install(&FakeSystem::new(), &mut FakeTerminal::silent(), &request(folder.path(), by_option)).unwrap_err();
    assert_eq!(ended.status, Status::Failed);
    assert!(ended.sentence.ends_with("choose the company's own certificate."), "{}", ended.sentence);
}

#[test]
fn without_a_terminal_every_missing_answer_names_its_option_in_one_sentence() {
    let folder = TempFolder::new("no-terminal");
    let ask = |given: Given| {
        install(&FakeSystem::new(), &mut FakeTerminal::silent(), &request(folder.path(), Mode::Server(given)))
            .unwrap_err()
    };
    let usage = |sentence: &str| Failure { status: Status::Usage, sentence: sentence.to_owned() };
    assert_eq!(
        ask(Given::default()),
        usage("The install cannot ask for the hostname, because its input is not a terminal; give it with --hostname.")
    );
    let with_host = Given { hostname: Some(HOST.to_owned()), ..Given::default() };
    assert_eq!(
        ask(with_host.clone()),
        usage(
            "The install cannot ask for the way to get the certificate, because its input is not a terminal; give it with --certificate automatic or --certificate own."
        )
    );
    assert_eq!(
        ask(Given { route: Some(Route::Own), ..with_host.clone() }),
        usage(
            "The install cannot ask for the certificate and its key, because its input is not a terminal; give it with --certificate-file and --key-file."
        )
    );
    assert_eq!(
        ask(Given { route: Some(Route::Automatic), ..with_host }),
        usage(
            "The automatic certificate puts the hostname observatory.example.com into public certificate logs, and the install cannot ask whether that is right, because its input is not a terminal; give --accept-public-logs to agree, or choose --certificate own."
        )
    );
    assert!(!folder.path().join("secrets").exists());
}

#[test]
fn a_hostname_option_of_the_wrong_form_is_a_usage_failure_and_one_without_an_address_a_failed_check() {
    let folder = TempFolder::new("hostname-option");
    let with = |hostname: &str| Mode::Server(Given { hostname: Some(hostname.to_owned()), ..Given::default() });
    let ended = install(&FakeSystem::new(), &mut FakeTerminal::silent(), &request(folder.path(), with("203.0.113.7")))
        .unwrap_err();
    assert_eq!(ended.status, Status::Usage);
    assert!(ended.sentence.starts_with("--hostname: An IP address cannot be used"), "{}", ended.sentence);
    let ended =
        install(&FakeSystem::new().without_dns(), &mut FakeTerminal::silent(), &request(folder.path(), with(HOST)))
            .unwrap_err();
    assert_eq!(ended.status, Status::Failed);
    assert!(
        ended.sentence.starts_with("The hostname observatory.example.com has no address in DNS"),
        "{}",
        ended.sentence
    );
}

#[test]
fn a_certificate_refused_by_option_ends_the_install_with_status_1_and_writes_nothing() {
    let source = TempFolder::new("refused-source");
    let (certificate, _) = certificate_files(source.path());
    let other = source.path().join("other-key.pem");
    fs::write(&other, KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).unwrap().serialize_pem()).unwrap();
    let folder = TempFolder::new("refused");
    let ended =
        install(&FakeSystem::new(), &mut FakeTerminal::silent(), &request(folder.path(), own(&certificate, &other)))
            .unwrap_err();
    assert_eq!(ended.status, Status::Failed);
    assert!(ended.sentence.contains("does not belong to the certificate"), "{}", ended.sentence);
    assert!(!folder.path().join("secrets").exists());
}

#[test]
fn a_certificate_that_is_about_to_expire_is_refused_at_the_time_of_the_machine() {
    let source = TempFolder::new("clock-source");
    let (certificate, key) = certificate_files(source.path());
    let folder = TempFolder::new("clock");
    // 2027-02-24 12:00 UTC: two and a half days before the certificate expires.
    let late = std::time::SystemTime::UNIX_EPOCH.checked_add(std::time::Duration::from_hours(500_964)).unwrap();
    let ended = install(
        &FakeSystem::new().at(late),
        &mut FakeTerminal::silent(),
        &request(folder.path(), own(&certificate, &key)),
    )
    .unwrap_err();
    assert_eq!(
        ended.sentence,
        "The certificate expires on 2027-02-27, in 2 days, which is too soon for a new install; renew it, then run the install again."
    );
}
