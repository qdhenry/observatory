//! The tests of `status`, `setup-code` and `reset-admin`, on the fake machine, against an install that the fake
//! install wrote.

use std::fs;
use std::path::Path;

use super::{reset_admin, setup_code, status};
use crate::cli::{Failure, Status};
use crate::fake::{CODE, FakeSystem, FakeTerminal, RESET_CODE, TempFolder};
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
fn after_the_claim_setup_code_names_the_command_that_resets_the_first_org_admin() {
    let folder = TempFolder::new("setup-code-claimed");
    installed(folder.path());
    let claimed = machine().docker_answers_when(&["compose", "exec", "status"], Ok(Ran::success("claimed\n")));
    let failure = setup_code(&claimed, &mut FakeTerminal::silent(), folder.path()).unwrap_err();
    assert_eq!(failure.status, Status::Failed);
    assert_eq!(
        sentence(&failure, folder.path()),
        "The install is claimed already, so it needs no setup code: its first org admin's account exists. If that admin has lost the passkey, run observatory reset-admin --dir \"D\" for a code that makes a new one."
    );
    assert!(!failure.sentence.contains("later version"), "the reset is built");
    assert!(claimed.docker_calls().iter().all(|(call, _)| !call.contains("admin setup-code")));
}

/// A fake machine whose install is claimed.
fn claimed_machine() -> FakeSystem {
    machine().docker_answers_when(&["compose", "exec", "status"], Ok(Ran::success("claimed\n")))
}

#[test]
fn reset_admin_prints_the_address_and_a_new_code_and_says_what_the_code_does() {
    let folder = TempFolder::new("reset-admin");
    installed(folder.path());
    let system = claimed_machine();
    let mut terminal = FakeTerminal::silent();
    assert_eq!(reset_admin(&system, &mut terminal, folder.path()), Ok(()));
    assert_eq!(
        terminal.lines(),
        [
            "",
            "Open http://localhost:8081, and enter this code where the sign-in asks for a reset code:",
            "",
            &format!("    {RESET_CODE}    works once, and at most until 2026-11-30 12:00 UTC"),
            "",
            "With it the first org admin makes a new passkey. That removes the admin's earlier passkeys and signs the admin out everywhere. Until the code is used, nothing changes.",
            "",
            "Any earlier reset code no longer works.",
        ]
    );
    // The server's command runs in the one-off container that has no log, with the settings, and
    // nothing else: the container `admin` has a log, into which Docker would write the code.
    let calls = system.docker_calls();
    let made: Vec<&String> =
        calls.iter().map(|(call, _)| call).filter(|call| call.contains("admin reset-admin")).collect();
    assert_eq!(made.len(), 1, "{made:?}");
    assert!(
        made.iter().all(|call| call
            .ends_with("run --rm --no-deps -T reset admin reset-admin --config /etc/observatory/settings.toml")),
        "{made:?}"
    );
    assert!(calls.iter().all(|(call, _)| !call.contains("setup-code")), "no setup code is made");
}

#[test]
fn reset_admin_refuses_an_install_that_is_not_claimed_and_makes_no_code() {
    let folder = TempFolder::new("reset-admin-unclaimed");
    installed(folder.path());
    let system = machine();
    let failure = reset_admin(&system, &mut FakeTerminal::silent(), folder.path()).unwrap_err();
    assert_eq!(failure.status, Status::Failed);
    assert_eq!(
        sentence(&failure, folder.path()),
        "The install is not claimed yet, so it has no first org admin to reset: open http://localhost:8081 and enter the setup code that the install printed; observatory setup-code --dir \"D\" makes a new one."
    );
    assert!(system.docker_calls().iter().all(|(call, _)| !call.contains("admin reset-admin")));
}

#[test]
fn reset_admin_needs_the_database_and_not_the_server() {
    let folder = TempFolder::new("reset-admin-down");
    installed(folder.path());
    let down = |listed: &str| claimed_machine().docker_answers_when(&["compose", "ps"], Ok(Ran::success(listed)));
    let database = down("database\texited\t\nserver\trunning\tunhealthy\nfront\trunning\t\n");
    assert_eq!(
        sentence(&reset_admin(&database, &mut FakeTerminal::silent(), folder.path()).unwrap_err(), folder.path()),
        "The database is not running or not healthy, so no reset code can be made; start it with docker compose --file \"D/compose.yaml\" up --detach --wait, then run observatory reset-admin --dir \"D\" again."
    );
    assert!(database.docker_calls().iter().all(|(call, _)| !call.contains("admin reset-admin")));
    // The server does not run, as after a change of the host name: the code is made all the same,
    // the server is not asked anything, and the last line says how to start it.
    let server = down("database\trunning\thealthy\nserver\trestarting\t\nfront\tcreated\t\n");
    let mut terminal = FakeTerminal::silent();
    assert_eq!(reset_admin(&server, &mut terminal, folder.path()), Ok(()));
    let lines = terminal.lines();
    assert!(lines.iter().any(|line| line.contains(RESET_CODE)), "{lines:?}");
    assert_eq!(
        lines.last().unwrap().replace(folder.path().to_str().unwrap(), "D"),
        "Observatory's server is not running or not ready; start it with docker compose --file \"D/compose.yaml\" up --detach --wait before the code is entered."
    );
    assert!(server.docker_calls().iter().all(|(call, _)| !call.contains(" exec ")), "the server is not asked");
}

#[test]
fn a_reset_code_that_the_server_does_not_make_gives_its_reason_and_never_what_it_printed() {
    let folder = TempFolder::new("reset-admin-refused");
    installed(folder.path());
    let refused = "error: The install is not claimed yet, so it has no first org admin to reset; claim it in the browser with the setup code, and run observatory setup-code for a new one.";
    let failed = claimed_machine()
        .docker_answers_when(&["compose", "run", "reset-admin"], Ok(Ran::failure(&format!("{refused}\n"))));
    let failure = reset_admin(&failed, &mut FakeTerminal::silent(), folder.path()).unwrap_err();
    // The server's own sentence is the reason, without its `error: ` and its full stop.
    assert_eq!(
        sentence(&failure, folder.path()),
        "No reset code was made (The install is not claimed yet, so it has no first org admin to reset; claim it in the browser with the setup code, and run observatory setup-code for a new one); fix that, then run observatory reset-admin --dir \"D\" again."
    );
    // Something that is no code is not shown.
    let odd = claimed_machine()
        .docker_answers_when(&["compose", "run", "reset-admin"], Ok(Ran::success("not a code at all\n")));
    let failure = reset_admin(&odd, &mut FakeTerminal::silent(), folder.path()).unwrap_err();
    assert!(
        failure.sentence.starts_with(
            "No reset code was made (the server's reset-admin command printed something that is not a reset code);"
        ),
        "{}",
        failure.sentence
    );
    assert!(!failure.sentence.contains("not a code at all"), "{}", failure.sentence);
}

#[test]
fn reset_admin_reaches_no_install_from_a_folder_without_one_or_a_copy_of_its_record() {
    let folder = TempFolder::new("reset-admin-none");
    let failure = reset_admin(&machine(), &mut FakeTerminal::silent(), folder.path()).unwrap_err();
    assert_eq!(
        failure.sentence,
        format!(
            "The folder {:?} holds no install (no install.toml); run observatory install first, or name the install's folder with --dir.",
            folder.path()
        )
    );
    installed(folder.path());
    let elsewhere =
        claimed_machine().docker_answers_when(&["ps", "--all"], Ok(Ran::success("/srv/the-real-install\n")));
    let failure = reset_admin(&elsewhere, &mut FakeTerminal::silent(), folder.path()).unwrap_err();
    assert!(
        failure.sentence.contains("holds a copy of the record of the install observatory-"),
        "{}",
        failure.sentence
    );
    assert!(elsewhere.docker_calls().iter().all(|(call, _)| !call.contains("admin reset-admin")), "no code is made");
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
