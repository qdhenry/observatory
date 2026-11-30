//! The tests of `status` and `setup-code`, on the fake machine, against an install that the fake
//! install wrote.

use std::fs;
use std::path::Path;

use super::{CLAIMED, setup_code, status};
use crate::cli::{Failure, Status};
use crate::fake::{CODE, FakeSystem, FakeTerminal, TempFolder};
use crate::install::{Mode, Request, install};
use crate::system::{Ran, RunError, UserIds};

/// The fake machine of a trial: every check passes, and the user is not root.
fn machine() -> FakeSystem {
    FakeSystem::new().running_as(UserIds::new(501, 20))
}

/// Installs a trial on port 8081 into `folder`.
fn installed(folder: &Path) {
    let request = Request {
        folder: folder.to_owned(),
        mode: Mode::Local { port: 8081 },
        server_image: "observatory-server:0.1.0".to_owned(),
        rewrite_files: false,
        images: None,
        accept_earlier_data: false,
    };
    install(&machine(), &mut FakeTerminal::silent(), &request).unwrap();
}

/// The sentence of a failure with the folder written as `D`.
fn sentence(failure: &Failure, folder: &Path) -> String {
    failure.sentence.replace(folder.to_str().unwrap(), "D")
}

#[test]
fn status_says_what_runs_and_whether_the_install_is_claimed() {
    let folder = TempFolder::new("status");
    installed(folder.path());
    let mut terminal = FakeTerminal::silent();
    assert_eq!(status(&machine(), &mut terminal, folder.path()), Ok(()));
    assert_eq!(
        terminal.lines(),
        [
            format!("Observatory at http://localhost:8081, from the folder {:?}:", folder.path()),
            "✓ The database runs and is healthy".to_owned(),
            "✓ The server runs and is ready".to_owned(),
            "✓ The front runs".to_owned(),
            format!(
                "The install is not claimed yet: open http://localhost:8081 and enter the setup code that the install printed; observatory setup-code --dir {:?} makes a new one.",
                folder.path().to_str().unwrap()
            ),
        ]
    );
    let claimed = machine().docker_answers_when(&["compose", "exec", "status"], Ok(Ran::success("claimed\n")));
    let mut terminal = FakeTerminal::silent();
    assert_eq!(status(&claimed, &mut terminal, folder.path()), Ok(()));
    assert_eq!(terminal.lines().last().unwrap(), "✓ The install is claimed");
    assert!(claimed.docker_calls().iter().any(|(call, _)| {
        call.ends_with(
            "exec -T server /usr/local/bin/observatory-server status --config /etc/observatory/settings.toml",
        )
    }));
}

#[test]
fn status_names_each_part_that_does_not_run_and_ends_with_the_command_that_starts_it() {
    let folder = TempFolder::new("status-stopped");
    installed(folder.path());
    let listed = "database\trunning\thealthy\nserver\texited\t\nfront\trunning\tstarting\n";
    let system = machine().docker_answers_when(&["compose", "ps"], Ok(Ran::success(listed)));
    let mut terminal = FakeTerminal::silent();
    let failure = status(&system, &mut terminal, folder.path()).unwrap_err();
    assert_eq!(
        terminal.lines().get(1..),
        Some(
            &[
                "✓ The database runs and is healthy".to_owned(),
                "✗ The server is not running (exited)".to_owned(),
                "✗ The front runs, but is starting".to_owned(),
            ][..]
        )
    );
    assert_eq!(
        sentence(&failure, folder.path()),
        "Part of Observatory is not running or not ready; start it with docker compose --file \"D/compose.yaml\" up --detach --wait, or see why with docker compose --file \"D/compose.yaml\" logs."
    );
}

#[test]
fn every_command_that_a_sentence_names_starts_with_sudo_when_root_installed() {
    let folder = TempFolder::new("status-root");
    installed(folder.path());
    // Root runs the tool: the install belongs to root.
    let root = FakeSystem::new().docker_answers_when(&["compose", "ps"], Ok(Ran::success("")));
    let failure = status(&root, &mut FakeTerminal::silent(), folder.path()).unwrap_err();
    assert_eq!(
        sentence(&failure, folder.path()),
        "Part of Observatory is not running or not ready; start it with sudo docker compose --file \"D/compose.yaml\" up --detach --wait, or see why with sudo docker compose --file \"D/compose.yaml\" logs."
    );
    let failure = setup_code(&root, &mut FakeTerminal::silent(), folder.path()).unwrap_err();
    assert!(sentence(&failure, folder.path()).ends_with("then run sudo observatory setup-code --dir \"D\" again."));
}

#[test]
fn a_folder_without_an_install_or_with_only_part_of_one_says_what_is_missing() {
    let folder = TempFolder::new("status-none");
    let expected = format!(
        "The folder {:?} holds no install (no install.toml); run observatory install first, or name the install's folder with --dir.",
        folder.path()
    );
    assert_eq!(status(&machine(), &mut FakeTerminal::silent(), folder.path()).unwrap_err().sentence, expected);
    assert_eq!(setup_code(&machine(), &mut FakeTerminal::silent(), folder.path()).unwrap_err().sentence, expected);
    // The record without its container file.
    installed(folder.path());
    fs::remove_file(folder.path().join("compose.yaml")).unwrap();
    let system = machine();
    let failure = status(&system, &mut FakeTerminal::silent(), folder.path()).unwrap_err();
    assert_eq!(
        sentence(&failure, folder.path()),
        "The folder \"D\" holds the record of an install but no compose.yaml; run the install command that made it again with --rewrite-files, which writes its files again and keeps its passwords."
    );
    assert!(system.docker_calls().is_empty(), "nothing is asked of Docker");
}

#[test]
fn a_copy_of_the_record_in_another_folder_reaches_no_install() {
    let folder = TempFolder::new("status-copy");
    installed(folder.path());
    let elsewhere = machine().docker_answers_when(&["ps", "--all"], Ok(Ran::success("/srv/the-real-install\n")));
    for failure in [
        status(&elsewhere, &mut FakeTerminal::silent(), folder.path()).unwrap_err(),
        setup_code(&elsewhere, &mut FakeTerminal::silent(), folder.path()).unwrap_err(),
    ] {
        assert!(
            failure.sentence.contains("holds a copy of the record of the install observatory-"),
            "{}",
            failure.sentence
        );
        assert!(
            failure.sentence.ends_with("which runs from the folder \"/srv/the-real-install\"; run the command there, with --dir \"/srv/the-real-install\"."),
            "{}",
            failure.sentence
        );
    }
    assert!(elsewhere.docker_calls().iter().all(|(call, _)| !call.contains("admin setup-code")), "no code is made");
}

#[test]
fn status_says_when_docker_does_not_list_the_containers_and_names_sudo_only_for_roots_install() {
    let folder = TempFolder::new("status-docker");
    installed(folder.path());
    let reason = "permission denied while trying to connect to the docker API at unix:///var/run/docker.sock";
    let denied = Ran::failure(&format!("{reason}\n"));
    // Each of the two lists that the commands ask for: the containers of the project, then what
    // Docker Compose runs.
    for words in [&["ps", "--all", "--filter"][..], &["compose", "ps"][..]] {
        // An install that is not root's: no sudo.
        let system = machine().docker_answers_when(words, Ok(denied.clone()));
        let failure = status(&system, &mut FakeTerminal::silent(), folder.path()).unwrap_err();
        assert_eq!(failure.status, Status::Failed);
        assert_eq!(
            failure.sentence,
            format!("Docker did not list the containers of this install ({reason}); check that docker info works.")
        );
        // An install that root runs: sudo.
        let root = FakeSystem::new().docker_answers_when(words, Ok(denied.clone()));
        let failure = setup_code(&root, &mut FakeTerminal::silent(), folder.path()).unwrap_err();
        assert_eq!(
            failure.sentence,
            format!(
                "Docker did not list the containers of this install ({reason}); check that docker info works, and run the command with sudo in front."
            )
        );
    }
    // A Docker that cannot be run: the same sentence, with its reason.
    let missing = machine().docker_answers_when(&["compose", "ps"], Err(RunError::NotFound));
    let failure = status(&missing, &mut FakeTerminal::silent(), folder.path()).unwrap_err();
    assert_eq!(
        failure.sentence,
        "Docker did not list the containers of this install (there is no docker program on this machine); check that docker info works."
    );
}

#[test]
fn setup_code_prints_a_new_code_as_the_install_does_and_says_that_the_old_one_is_gone() {
    let folder = TempFolder::new("setup-code");
    installed(folder.path());
    let system = machine();
    let mut terminal = FakeTerminal::silent();
    assert_eq!(setup_code(&system, &mut terminal, folder.path()), Ok(()));
    assert_eq!(
        terminal.lines(),
        [
            "",
            "Open http://localhost:8081 and enter this code:",
            "",
            &format!("    {CODE}    works until the first account is made, and at most until 2026-11-30 12:00 UTC"),
            "",
            "Any earlier setup code no longer works.",
        ]
    );
}

#[test]
fn setup_code_names_a_fix_the_person_can_use_whatever_does_not_run() {
    let folder = TempFolder::new("setup-code-down");
    installed(folder.path());
    let down = |listed: &str| machine().docker_answers_when(&["compose", "ps"], Ok(Ran::success(listed)));
    let start = "start it with docker compose --file \"D/compose.yaml\" up --detach --wait, then run observatory setup-code --dir \"D\" again.";
    let database = down("database\texited\t\nserver\trunning\tunhealthy\nfront\trunning\t\n");
    assert_eq!(
        sentence(&setup_code(&database, &mut FakeTerminal::silent(), folder.path()).unwrap_err(), folder.path()),
        format!("The database is not running or not healthy, so the server cannot make a setup code; {start}")
    );
    let server = down("database\trunning\thealthy\nserver\texited\t\nfront\trunning\t\n");
    assert_eq!(
        sentence(&setup_code(&server, &mut FakeTerminal::silent(), folder.path()).unwrap_err(), folder.path()),
        format!("Observatory's server is not running or not ready, so it cannot make a setup code; {start}")
    );
    for system in [database, server] {
        assert!(system.docker_calls().iter().all(|(call, _)| !call.contains("admin setup-code")));
    }
}

#[test]
fn after_the_claim_setup_code_says_what_is_true_until_a_reset_is_built() {
    let folder = TempFolder::new("setup-code-claimed");
    installed(folder.path());
    let claimed = machine().docker_answers_when(&["compose", "exec", "status"], Ok(Ran::success("claimed\n")));
    assert_eq!(setup_code(&claimed, &mut FakeTerminal::silent(), folder.path()), Err(Failure::failed(CLAIMED)));
    assert_eq!(
        CLAIMED,
        "The install is claimed already, so it needs no setup code: its first org admin's account exists, that admin's passkey is the only way in, and a reset of that admin comes with a later version of observatory."
    );
    assert!(!CLAIMED.contains("reset-admin"), "the command is not built yet");
    assert!(!CLAIMED.contains("sign"), "step D2 builds the sign-in");
    assert!(claimed.docker_calls().iter().all(|(call, _)| !call.contains("admin setup-code")));
}

#[test]
fn a_code_that_the_server_does_not_make_names_its_log() {
    let folder = TempFolder::new("setup-code-refused");
    installed(folder.path());
    let gone = machine().docker_answers_when(&["compose", "exec", "setup-code"], Err(RunError::NotFound));
    assert_eq!(
        sentence(&setup_code(&gone, &mut FakeTerminal::silent(), folder.path()).unwrap_err(), folder.path()),
        "The server made no setup code (there is no docker program on this machine); see why with docker compose --file \"D/compose.yaml\" logs server, then run observatory setup-code --dir \"D\" again."
    );
}
