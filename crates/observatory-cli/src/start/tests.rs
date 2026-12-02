//! The tests of the start, on the fake machine: every step in its order, every failure with its
//! sentence, what is written before each, and what a run again does.

use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime};

use super::{ADMIN_LIMIT, EXEC_LIMIT, Interrupt, LOAD_LIMIT, UP_LIMIT, reason, start_with, until};
use crate::cli::{Failure, Status};
use crate::fake::{CODE, FakeSystem, FakeTerminal, NOW, TempFolder};
use crate::install::{Mode, Request, install};
use crate::layout::Layout;
use crate::record;
use crate::system::{DOCKER_LIMIT, Ran, RunError, UserIds};
use crate::templates::{Answers, DATABASE, FRONT, Site};

const IMAGE: &str = "observatory-server:0.1.0";

/// A trial on port 8081 into `folder`, as a user other than root.
fn trial(folder: &Path) -> Request {
    Request {
        folder: folder.to_owned(),
        mode: Mode::Local { port: 8081 },
        server_image: IMAGE.to_owned(),
        rewrite_files: false,
        images: None,
        accept_earlier_data: false,
    }
}

/// The fake machine of a trial: every check passes, and the user is not root.
fn machine() -> FakeSystem {
    FakeSystem::new().running_as(UserIds::new(501, 20))
}

/// The calls of Docker from the check of the server's image on, with the folder and the project
/// written as `F` and `P`, and their limits.
fn start_calls(system: &FakeSystem, folder: &Path) -> Vec<(String, Duration)> {
    let project = record::read(&folder.join("install.toml"))
        .ok()
        .flatten()
        .map_or_else(|| "no-project-yet".to_owned(), |record| record.project.as_str().to_owned());
    let calls = system.docker_calls();
    let first = calls.iter().position(|(call, _)| call.starts_with("image inspect") || call.starts_with("load"));
    calls
        .into_iter()
        .skip(first.unwrap_or(usize::MAX))
        .map(|(call, limit)| (call.replace(folder.to_str().unwrap(), "F").replace(&project, "P"), limit))
        .collect()
}

/// The calls of a start that succeeds, after `--rewrite-files` when `recreate`.
fn every_step(recreate: bool) -> Vec<(String, Duration)> {
    let force = if recreate { " --force-recreate" } else { "" };
    let compose = "compose --project-name P --file F/compose.yaml";
    let settings = "--config /etc/observatory/settings.toml";
    vec![
        (format!("image inspect --format {{{{.Id}}}} {IMAGE}"), DOCKER_LIMIT),
        ("image inspect --format {{.Id}} observatory-front:2.11.9-alpine".to_owned(), DOCKER_LIMIT),
        ("image inspect --format {{.Id}} observatory-database:19.0-trixie".to_owned(), DOCKER_LIMIT),
        (format!("{compose} up --detach --wait --wait-timeout 300{force} database"), UP_LIMIT),
        (
            format!(
                "{compose} run --rm --no-deps -T admin admin prepare {settings} --superuser-password-file /run/secrets/database_superuser_password --owner-password-file /run/secrets/database_owner_password"
            ),
            ADMIN_LIMIT,
        ),
        (
            format!(
                "{compose} run --rm --no-deps -T admin admin migrate {settings} --owner-password-file /run/secrets/database_owner_password"
            ),
            ADMIN_LIMIT,
        ),
        (format!("{compose} up --detach --wait --wait-timeout 300 --no-deps{force} server front"), UP_LIMIT),
        (format!("{compose} exec -T server /usr/local/bin/observatory-server status {settings}"), EXEC_LIMIT),
        (format!("{compose} exec -T server /usr/local/bin/observatory-server admin setup-code {settings}"), EXEC_LIMIT),
    ]
}

/// The lines that a start that succeeds writes after the files, for the address `address`.
fn start_lines(address: &str) -> Vec<String> {
    [
        "Starting the database, and waiting until it is healthy.",
        "✓ Database is ready",
        "Starting the server and the front, and waiting until the server is ready.",
        &format!("✓ Observatory is running at {address}"),
        "",
        &format!("Open {address} and enter this code:"),
        "",
        &format!("    {CODE}    works until the first account is made, and at most until 2026-11-30 12:00 UTC"),
    ]
    .iter()
    .map(|line| (*line).to_owned())
    .collect()
}

#[test]
fn a_start_runs_every_step_in_order_and_ends_with_the_address_and_the_code_in_the_prototypes_words() {
    let folder = TempFolder::new("start");
    let system = machine();
    let mut terminal = FakeTerminal::silent();
    assert_eq!(install(&system, &mut terminal, &trial(folder.path())), Ok(()));
    assert_eq!(start_calls(&system, folder.path()), every_step(false));
    let lines = terminal.lines();
    let image = lines.iter().position(|line| line == "✓ Docker has the server's image observatory-server:0.1.0");
    let first_file = lines.iter().position(|line| line.starts_with("✓ Wrote "));
    assert!(image.is_some() && image < first_file, "the image is checked before any file: {lines:?}");
    let record = lines.iter().position(|line| line.ends_with("install.toml\"")).expect("the record is written");
    assert_eq!(lines.get(record + 1..), Some(&start_lines("http://localhost:8081")[..]));
    // The code is printed once, and in nothing else that the person reads.
    assert_eq!(lines.iter().filter(|line| line.contains(CODE)).count(), 1);
    assert!(terminal.warnings().iter().all(|warning| !warning.contains(CODE)));
}

#[test]
fn after_rewrite_files_every_container_is_made_again() {
    let folder = TempFolder::new("start-recreate");
    install(&machine(), &mut FakeTerminal::silent(), &trial(folder.path())).unwrap();
    let system = machine();
    let again = Request { rewrite_files: true, ..trial(folder.path()) };
    assert_eq!(install(&system, &mut FakeTerminal::silent(), &again), Ok(()));
    assert_eq!(start_calls(&system, folder.path()), every_step(true));
}

/// A step that fails: the words of its call, its answer, the start of its sentence, and how many
/// calls of the start were made by then.
type Case<'a> = (&'a [&'a str], Result<Ran, RunError>, &'a str, usize);

/// The failure of a trial on `system`, and whether the record of the install was written.
fn failed(system: &FakeSystem, request: &Request) -> (Failure, bool) {
    let failure = install(system, &mut FakeTerminal::silent(), request).unwrap_err();
    (failure, request.folder.join("install.toml").exists())
}

#[test]
fn each_step_that_fails_is_one_sentence_that_names_the_fix_and_the_steps_after_it_do_not_run() {
    let stderr = |words: &str| Ok(Ran::failure(words));
    let again = "then run the same install command again with --rewrite-files.";
    let cases: [Case<'_>; 5] = [
        (
            &["compose", "up", "database"],
            stderr(" Container x-database-1  Error\ndependency failed to start: container x-database-1 is unhealthy\n"),
            "The database did not start (dependency failed to start: container x-database-1 is unhealthy); see why with docker compose --file \"F/compose.yaml\" logs database, ",
            4,
        ),
        (
            &["compose", "run", "prepare"],
            stderr("error: The database refused the password of postgres; check the superuser's password file.\n"),
            "The database could not be prepared (The database refused the password of postgres; check the superuser's password file); fix that, ",
            5,
        ),
        (
            &["compose", "run", "migrate"],
            Err(RunError::TimedOut(ADMIN_LIMIT)),
            "The database could not be migrated (it did not end within 300 seconds); fix that, ",
            6,
        ),
        (
            &["compose", "up", "server", "front"],
            stderr("container x-server-1 is unhealthy\n"),
            "Observatory did not become ready (container x-server-1 is unhealthy); see why with docker compose --file \"F/compose.yaml\" logs server front, ",
            7,
        ),
        (
            &["compose", "up", "server", "front"],
            Err(RunError::Io(std::io::Error::other("the system is out of memory"))),
            "Observatory did not become ready (the system is out of memory); see why with docker compose --file \"F/compose.yaml\" logs server front, ",
            7,
        ),
    ];
    for (words, answer, start_of_sentence, calls) in cases {
        let folder = TempFolder::new("start-fails");
        let system = machine().docker_answers_when(words, answer);
        let (failure, written) = failed(&system, &trial(folder.path()));
        assert_eq!(failure.status, Status::Failed, "{words:?}");
        let sentence = failure.sentence.replace(folder.path().to_str().unwrap(), "F");
        assert_eq!(sentence, format!("{start_of_sentence}{again}"), "{words:?}");
        assert!(written, "the files are there for the run again: {words:?}");
        assert_eq!(start_calls(&system, folder.path()), every_step(false).get(..calls).unwrap(), "{words:?}");
    }
}

#[test]
fn a_run_again_with_rewrite_files_after_a_failed_start_keeps_the_passwords_and_finishes() {
    let folder = TempFolder::new("start-again");
    let broken = machine().docker_answers_when(
        &["compose", "run", "prepare"],
        Ok(Ran::failure("error: The database cannot be reached.\n")),
    );
    failed(&broken, &trial(folder.path()));
    let passwords = || {
        ["database-superuser-password", "database-owner-password", "database-app-password"]
            .map(|name| fs::read(folder.path().join("secrets").join(name)).unwrap())
    };
    let before = passwords();
    // The same command, which a folder with an install refuses without --rewrite-files.
    let refused = install(&machine(), &mut FakeTerminal::silent(), &trial(folder.path())).unwrap_err();
    assert!(refused.sentence.contains("run the install again with --rewrite-files"), "{}", refused.sentence);
    let system = machine();
    let mut terminal = FakeTerminal::silent();
    let again = Request { rewrite_files: true, ..trial(folder.path()) };
    assert_eq!(install(&system, &mut terminal, &again), Ok(()));
    assert_eq!(passwords(), before, "the database is opened with the passwords it was made with");
    assert_eq!(start_calls(&system, folder.path()), every_step(true));
    assert_eq!(
        terminal.lines().last().unwrap(),
        &format!("    {CODE}    works until the first account is made, and at most until 2026-11-30 12:00 UTC")
    );
}

#[test]
fn a_server_that_cannot_say_whether_it_is_claimed_or_make_a_code_names_observatory_setup_code() {
    for (words, answer, expected) in [
        (
            &["compose", "exec", "status"][..],
            Ok(Ran::failure(
                "error: The server is not ready, so it cannot say whether the install is claimed; its log line says why.\n",
            )),
            "Observatory runs, but did not say whether it is claimed (The server is not ready, so it cannot say whether the install is claimed; its log line says why); if it is not, make one with observatory setup-code --dir \"F\".",
        ),
        (
            &["compose", "exec", "status"][..],
            Ok(Ran::success("maybe\n")),
            "Observatory runs, but did not say whether it is claimed (the server's status command gave an answer that the tool does not know); if it is not, make one with observatory setup-code --dir \"F\".",
        ),
        (
            &["compose", "exec", "setup-code"][..],
            Ok(Ran::failure(
                "error: The database has not had every migration of this program; run observatory-server admin migrate first, then run this command again.\n",
            )),
            "Observatory runs, but its first setup code could not be made (The database has not had every migration of this program; run observatory-server admin migrate first, then run this command again); make one with observatory setup-code --dir \"F\".",
        ),
    ] {
        let folder = TempFolder::new("start-code");
        let (failure, written) = failed(&machine().docker_answers_when(words, answer), &trial(folder.path()));
        assert_eq!(failure.sentence.replace(folder.path().to_str().unwrap(), "F"), expected);
        assert!(written);
    }
}

#[test]
fn something_printed_that_is_not_a_setup_code_is_never_shown() {
    let folder = TempFolder::new("start-not-a-code");
    let system =
        machine().docker_answers_when(&["compose", "exec", "setup-code"], Ok(Ran::success("ABCD-EFGI\nmore\n")));
    let mut terminal = FakeTerminal::silent();
    let failure = install(&system, &mut terminal, &trial(folder.path())).unwrap_err();
    assert!(failure.sentence.contains("printed something that is not a setup code"), "{}", failure.sentence);
    for shown in terminal.lines().iter().chain([&failure.sentence]) {
        assert!(!shown.contains("ABCD"), "{shown}");
    }
}

#[test]
fn an_install_that_is_claimed_already_is_started_and_gets_no_new_code() {
    let folder = TempFolder::new("start-claimed");
    let system = machine().docker_answers_when(&["compose", "exec", "status"], Ok(Ran::success("claimed\n")));
    let mut terminal = FakeTerminal::silent();
    assert_eq!(install(&system, &mut terminal, &trial(folder.path())), Ok(()));
    assert_eq!(
        terminal.lines().last().unwrap(),
        "The install is claimed already, so it needs no setup code: its first org admin's account exists, and observatory reset-admin makes a code for a new passkey if that admin has lost theirs."
    );
    // Step D2 builds the sign-in, so no line sends a person to one yet.
    assert!(terminal.lines().iter().all(|line| !line.contains("sign in")), "{:?}", terminal.lines());
    assert!(system.docker_calls().iter().all(|(call, _)| !call.contains("setup-code")));
}

#[test]
fn without_the_servers_image_the_install_stops_before_any_file_and_says_where_the_image_comes_from() {
    let folder = TempFolder::new("start-no-image");
    let no_image = || Ok(Ran::failure("Error response from daemon: No such image: observatory-server:0.1.0\n"));
    let (failure, written) =
        failed(&machine().docker_answers_when(&["image", "inspect"], no_image()), &trial(folder.path()));
    assert_eq!(
        failure.sentence,
        "Docker has no image observatory-server:0.1.0, and the install does not download it in this phase; build it with deploy/build.sh in a copy of the Observatory repository, then run the install again with --images and the file that the script wrote."
    );
    assert!(!written);
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0, "nothing is written");

    let images = folder.path().join("images.tar");
    fs::write(&images, "not really images").unwrap();
    let target = folder.path().join("install");
    let request = Request { images: Some(images.clone()), ..trial(&target) };
    let (failure, written) = failed(&machine().docker_answers_when(&["image", "inspect"], no_image()), &request);
    assert_eq!(
        failure.sentence,
        format!(
            "The images file {images:?} holds no image observatory-server:0.1.0; give the file that deploy/build.sh wrote for this version, or name the image in it with --server-image."
        )
    );
    assert!(!written && !target.exists());
}

#[test]
fn an_images_file_is_loaded_first_and_one_that_fails_stops_the_install_before_any_file() {
    let folder = TempFolder::new("start-images");
    let images = folder.path().join("observatory-images-0.1.0-arm64.tar");
    fs::write(&images, "images").unwrap();
    let target = folder.path().join("install");
    let system = machine();
    let mut terminal = FakeTerminal::silent();
    let request = Request { images: Some(images.clone()), ..trial(&target) };
    assert_eq!(install(&system, &mut terminal, &request), Ok(()));
    let calls = start_calls(&system, &target);
    assert_eq!(calls.first(), Some(&(format!("load --input {}", images.to_str().unwrap()), LOAD_LIMIT)));
    assert_eq!(calls.get(1..), Some(&every_step(false)[..]));
    assert!(terminal.lines().contains(&format!("✓ Docker loaded the images from {images:?}")));

    let broken = machine().docker_answers_when(&["load"], Ok(Ran::failure("Error: archive/tar: invalid tar header\n")));
    let other = folder.path().join("other");
    let (failure, written) = failed(&broken, &Request { images: Some(images.clone()), ..trial(&other) });
    assert_eq!(
        failure.sentence,
        format!(
            "Docker could not load the images from {images:?} (Error: archive/tar: invalid tar header); check that the file is the one that deploy/build.sh wrote, then run the install again."
        )
    );
    assert!(!written && !other.exists());

    let missing = folder.path().join("no-such.tar");
    let (failure, _) = failed(&machine(), &Request { images: Some(missing.clone()), ..trial(&other) });
    assert_eq!(
        failure.sentence,
        format!(
            "The images file {missing:?} does not exist or is not a file; give the file that deploy/build.sh wrote with --images."
        )
    );
    assert!(!other.exists());
}

#[test]
fn a_reason_is_the_programs_own_sentence_or_its_last_line_on_one_line_and_never_its_output() {
    let ran =
        |stdout: &str, stderr: &str| Ran { succeeded: false, stdout: stdout.to_owned(), stderr: stderr.to_owned() };
    assert_eq!(
        reason(&ran("", "Creating x\nerror: The database cannot be reached.\nmore\n")),
        "The database cannot be reached"
    );
    assert_eq!(
        reason(&ran("", " pulling \n\nservice \"server\" is not running\n\n")),
        "service \"server\" is not running"
    );
    assert_eq!(reason(&ran(CODE, "")), "it gave no reason");
    assert_eq!(reason(&ran("", "a\u{1b}[31mb\n")), "a\\u{1b}[31mb");
    let long = reason(&ran("", &"x".repeat(1000)));
    assert_eq!(long.chars().count(), 401);
    assert!(long.ends_with('…'));
}

#[test]
fn a_code_works_until_24_hours_after_it_was_made_in_utc_to_the_minute() {
    let at = |seconds: u64| SystemTime::UNIX_EPOCH + NOW + Duration::from_secs(seconds);
    assert_eq!(until(at(0)), "2026-11-30 12:00 UTC");
    assert_eq!(until(at(59)), "2026-11-30 12:00 UTC");
    assert_eq!(until(at(13 * 3600 + 5 * 60)), "2026-12-01 01:05 UTC");
}

/// The lines and warnings of a terminal, with `folder` written as `D`.
fn shown(terminal: &FakeTerminal, folder: &Path) -> Vec<String> {
    terminal.lines().iter().chain(terminal.warnings()).map(|line| line.replace(folder.to_str().unwrap(), "D")).collect()
}

#[test]
fn without_an_images_file_the_install_downloads_each_pinned_image_by_its_digest_and_tags_it_as_its_own() {
    let folder = TempFolder::new("start-pull");
    let missing = || Ok(Ran::failure("Error response from daemon: No such image: x\n"));
    let system = machine()
        .docker_answers_in_turn(&["image", "inspect", FRONT.local], vec![missing(), Ok(Ran::success(FRONT.ids[2]))])
        .docker_answers_when(&["image", "inspect", FRONT.reference], missing())
        .docker_answers_when(&["pull"], Ok(Ran::success("")))
        .docker_answers_when(&["tag"], Ok(Ran::success("")));
    let mut terminal = FakeTerminal::silent();
    assert_eq!(install(&system, &mut terminal, &trial(folder.path())), Ok(()));
    let calls: Vec<String> = system.docker_calls().into_iter().map(|(call, _)| call).collect();
    let pull = format!("pull --quiet {}", FRONT.reference);
    let tag = format!("tag {} {}", FRONT.reference, FRONT.local);
    let at = |wanted: &str| calls.iter().position(|call| call == wanted).expect("the call was made");
    assert!(at(&pull) < at(&tag), "downloaded, then tagged");
    assert!(system.docker_calls().iter().any(|(call, limit)| *call == pull && *limit == UP_LIMIT));
    assert!(
        terminal
            .lines()
            .contains(&"Downloading the Caddy image from Docker Hub; this can take some minutes.".to_owned())
    );
    assert!(terminal.lines().contains(
        &"✓ Docker has the Caddy image that this version pins, as observatory-front:2.11.9-alpine".to_owned()
    ));
}

#[test]
fn an_image_that_is_not_the_pinned_one_is_never_run() {
    // Downloaded and tagged, the image is still another one.
    let folder = TempFolder::new("start-not-pinned");
    let other = || Ok(Ran::success("sha256:0000000000000000000000000000000000000000000000000000000000000000\n"));
    let system = machine()
        .docker_answers_when(&["image", "inspect", DATABASE.local], other())
        .docker_answers_when(&["tag"], Ok(Ran::success("")));
    let (failure, written) = failed(&system, &trial(folder.path()));
    assert_eq!(
        failure.sentence,
        format!(
            "Docker's PostgreSQL image is not the one this version pins ({}), so nothing was written; remove the image (docker image rm {} {}), then run the install again, which downloads it anew.",
            DATABASE.reference, DATABASE.reference, DATABASE.local
        )
    );
    assert!(!written);
    // From an images file: refused at once.
    let images = folder.path().join("images.tar");
    fs::write(&images, "images").unwrap();
    let target = folder.path().join("install");
    let (failure, written) = failed(
        &machine().docker_answers_when(&["image", "inspect", FRONT.local], other()),
        &Request { images: Some(images.clone()), ..trial(&target) },
    );
    assert_eq!(
        failure.sentence,
        format!(
            "The images file {images:?} holds a different Caddy image observatory-front:2.11.9-alpine than the one this version pins, so nothing was written; give the file that deploy/build.sh of this version wrote."
        )
    );
    assert!(!written && !target.exists());
}

#[test]
fn a_pinned_image_that_cannot_be_downloaded_stops_the_install_before_any_file() {
    let folder = TempFolder::new("start-no-network");
    let missing = || Ok(Ran::failure("Error response from daemon: No such image: x\n"));
    let system = machine()
        .docker_answers_when(&["image", "inspect", FRONT.local], missing())
        .docker_answers_when(&["image", "inspect", FRONT.reference], missing())
        .docker_answers_when(&["pull"], Ok(Ran::failure("Error response from daemon: Get \"https://registry-1.docker.io/v2/\": dial tcp: lookup registry-1.docker.io: no such host\n")));
    let (failure, written) = failed(&system, &trial(folder.path()));
    assert!(
        failure
            .sentence
            .starts_with("Docker could not download the Caddy image from Docker Hub (Error response from daemon: Get"),
        "{}",
        failure.sentence
    );
    assert!(failure.sentence.ends_with("check this server's connection to the internet, or bring the images in a file of deploy/build.sh with --images, then run the install again."));
    assert!(!written);
}

#[test]
fn an_images_file_is_checked_against_its_line_in_sha256sums_when_one_lies_beside_it() {
    let folder = TempFolder::new("start-sums");
    let images = folder.path().join("observatory-images-0.1.0-arm64.tar");
    fs::write(&images, "the images").unwrap();
    // The SHA-256 of "the images".
    let sum = "2c1f04e1a3c8b5a1fd1aaf0d07d3db3a2a2b5e1a19e1e3cd70dbe4e0f0de2c55";
    let actual = super::sha256_of(&images).unwrap();
    assert_eq!(actual.len(), 64);
    assert_ne!(actual, sum, "a sum that is not the file's");
    let run = |sums: Option<String>, name: &str| {
        let sums_file = folder.path().join("SHA256SUMS");
        drop(fs::remove_file(&sums_file));
        if let Some(sums) = sums {
            fs::write(&sums_file, sums).unwrap();
        }
        let target = folder.path().join(name);
        let mut terminal = FakeTerminal::silent();
        let ended = install(&machine(), &mut terminal, &Request { images: Some(images.clone()), ..trial(&target) });
        (ended, shown(&terminal, folder.path()), target.exists())
    };
    let (ended, lines, _) = run(Some(format!("{actual}  observatory-images-0.1.0-arm64.tar\n")), "matching");
    assert_eq!(ended, Ok(()));
    assert!(lines.contains(&"✓ The images file matches its line in SHA256SUMS".to_owned()), "{lines:#?}");
    let (ended, _, written) = run(Some(format!("{sum}  observatory-images-0.1.0-arm64.tar\nffff  other\n")), "damaged");
    assert_eq!(
        ended.unwrap_err().sentence.replace(folder.path().to_str().unwrap(), "D"),
        "The images file \"D/observatory-images-0.1.0-arm64.tar\" does not match its line in SHA256SUMS beside it, so it is damaged or another file; copy it again from the machine that built it, then run the install again."
    );
    assert!(!written);
    let (ended, lines, _) = run(None, "unchecked");
    assert_eq!(ended, Ok(()));
    assert!(
        lines.contains(
            &"The images file \"D/observatory-images-0.1.0-arm64.tar\" was not checked: no SHA256SUMS lies beside it."
                .to_owned()
        ),
        "{lines:#?}"
    );
    let (ended, lines, _) = run(Some(format!("{actual}  renamed.tar\n")), "no-line");
    assert_eq!(ended, Ok(()));
    assert!(lines.contains(&"The images file \"D/observatory-images-0.1.0-arm64.tar\" was not checked: SHA256SUMS beside it has no line for observatory-images-0.1.0-arm64.tar.".to_owned()), "{lines:#?}");
}

#[test]
fn ctrl_c_during_the_start_says_which_step_was_stopped_and_how_to_finish() {
    let folder = TempFolder::new("start-stopped");
    install(&machine(), &mut FakeTerminal::silent(), &trial(folder.path())).unwrap();
    let project = record::read(&folder.path().join("install.toml")).unwrap().unwrap().project;
    let layout = Layout::new(folder.path());
    let answers = Answers::new(Site::Local { port: 8081, ipv6: true }, &project, IMAGE, UserIds::new(501, 20));
    // Docker's command ended on the Ctrl-C that the tool caught.
    let interrupted = machine().docker_answers_when(&["compose", "up", "database"], Ok(Ran::failure("canceled\n")));
    let failure =
        start_with(&interrupted, &mut FakeTerminal::silent(), &layout, &answers, false, &Interrupt::asked_already())
            .unwrap_err();
    assert_eq!(
        failure.sentence.replace(folder.path().to_str().unwrap(), "D"),
        "The install was stopped while it started the database; its files and passwords are kept, so finish it by running the same install command again with --rewrite-files, or take it down with docker compose --file \"D/compose.yaml\" down."
    );
    assert_eq!(interrupted.docker_calls().len(), 1, "no step runs after the stop");
}

#[test]
fn a_real_ctrl_c_is_caught_while_the_start_watches_for_it() {
    let interrupt = Interrupt::watch();
    assert!(!interrupt.asked());
    signal_hook::low_level::raise(signal_hook::consts::SIGINT).unwrap();
    assert!(interrupt.asked(), "the signal set the flag and did not end the tests");
}

#[test]
fn a_root_install_names_its_commands_with_sudo() {
    let folder = TempFolder::new("start-sudo");
    let request = Request {
        mode: Mode::Server(crate::install::Given {
            hostname: Some("observatory.example.com".to_owned()),
            route: Some(crate::install::Route::Automatic),
            accept_public_logs: true,
            ..crate::install::Given::default()
        }),
        ..trial(folder.path())
    };
    let system = FakeSystem::new().docker_answers_when(&["compose", "up", "database"], Ok(Ran::failure("boom\n")));
    let (failure, _) = failed(&system, &request);
    assert!(failure.sentence.contains("see why with sudo docker compose --file "), "{}", failure.sentence);
}

#[test]
fn root_on_a_machine_without_sudo_reads_the_starts_commands_without_it() {
    let folder = TempFolder::new("start-plain-root");
    let request = Request {
        mode: Mode::Server(crate::install::Given {
            hostname: Some("observatory.example.com".to_owned()),
            route: Some(crate::install::Route::Automatic),
            accept_public_logs: true,
            ..crate::install::Given::default()
        }),
        ..trial(folder.path())
    };
    let system = FakeSystem::new()
        .without_sudo()
        .docker_answers_when(&["compose", "up", "database"], Ok(Ran::failure("boom\n")));
    let (failure, _) = failed(&system, &request);
    assert!(failure.sentence.contains("see why with docker compose --file "), "{}", failure.sentence);
    assert!(!failure.sentence.contains("sudo"), "{}", failure.sentence);
}

#[test]
fn a_new_install_beside_the_data_of_an_earlier_one_says_so_and_asks_before_it_goes_on() {
    let earlier = || Ok(Ran::success("observatory-aaaaaaaaaaaa\nobservatory-aaaaaaaaaaaa\nsomething-else\n"));
    let words = ["volume", "ls", "{{.Label \"com.docker.compose.project\"}}"];
    // Without a terminal and without the option: stopped, nothing written, status 2.
    let folder = TempFolder::new("start-earlier");
    let (failure, written) = failed(&machine().docker_answers_when(&words, earlier()), &trial(folder.path()));
    assert_eq!(failure.status, Status::Usage);
    assert_eq!(
        failure.sentence,
        "Docker holds the data of an earlier install of Observatory (the project observatory-aaaaaaaaaaaa), and the install cannot ask whether to make a new one beside it, because its input is not a terminal; give --accept-earlier-data to go on."
    );
    assert!(!written);
    // With the option: said once, and the install goes on.
    let mut terminal = FakeTerminal::silent();
    let agreed = Request { accept_earlier_data: true, ..trial(folder.path()) };
    assert_eq!(install(&machine().docker_answers_when(&words, earlier()), &mut terminal, &agreed), Ok(()));
    let notice = "Docker holds the data of an earlier install of Observatory that this folder did not make (the project observatory-aaaaaaaaaaaa): its database is still in the volume observatory-aaaaaaaaaaaa_database, and docker volume ls --filter label=com.docker.compose.project=observatory-aaaaaaaaaaaa shows its volumes; this install makes a new project beside it, and does not use that data.";
    assert!(terminal.lines().contains(&format!("✓ Agreed with --accept-earlier-data: {notice}")));
    // Root, who may have typed sudo for the tool: the command it names has sudo. A user who is
    // not root has just used Docker through the tool, so the notice above has none.
    let roots = TempFolder::new("start-earlier-root");
    let mut terminal = FakeTerminal::silent();
    let agreed = Request { accept_earlier_data: true, ..trial(roots.path()) };
    assert_eq!(install(&FakeSystem::new().docker_answers_when(&words, earlier()), &mut terminal, &agreed), Ok(()));
    let with_sudo = notice.replace("and docker volume ls", "and sudo docker volume ls");
    assert!(
        terminal.lines().contains(&format!("✓ Agreed with --accept-earlier-data: {with_sudo}")),
        "{:?}",
        terminal.lines()
    );
    // Asked: no stops it before anything is written.
    let other = TempFolder::new("start-earlier-asked");
    let mut terminal = FakeTerminal::answering(&["maybe", "no"]);
    let ended = install(&machine().docker_answers_when(&words, earlier()), &mut terminal, &trial(other.path()));
    assert!(ended.unwrap_err().sentence.starts_with("The install stopped, and nothing was written;"));
    assert!(terminal.lines().contains(&notice.to_owned()));
    assert_eq!(terminal.questions().len(), 2);
    assert!(!other.path().join("install.toml").exists());
}
