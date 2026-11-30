//! The built program `observatory`: its command line, its exit statuses and its two output
//! streams.
//!
//! Cargo builds the program before this file and gives its path in `CARGO_BIN_EXE_observatory`.
//! No test here reaches a check of the machine or the real Docker: each command is refused by
//! the command line, is not built yet, finds no install, or meets a stand-in for `docker`. The
//! checks and the start are tested with a fake machine inside the crate.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// The path of the built program.
const PROGRAM: &str = env!("CARGO_BIN_EXE_observatory");

/// Runs the program with `arguments` and its input closed.
fn run(arguments: &[&str]) -> Output {
    Command::new(PROGRAM).args(arguments).stdin(Stdio::null()).output().expect("the program runs")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn the_version_and_the_help_are_answers_with_status_0_on_standard_output() {
    let version = run(&["--version"]);
    assert_eq!(version.status.code(), Some(0));
    assert_eq!(stdout(&version), format!("observatory {}\n", env!("CARGO_PKG_VERSION")));
    assert_eq!(stderr(&version), "");

    let help = run(&["--help"]);
    assert_eq!(help.status.code(), Some(0));
    for command in ["install", "setup-code", "reset-admin", "status"] {
        assert!(stdout(&help).contains(command), "{}", stdout(&help));
    }
    let help = run(&["install", "--help"]);
    assert!(stdout(&help).contains("--accept-public-logs"), "{}", stdout(&help));
}

#[test]
fn reset_admin_says_that_it_is_not_built_with_status_3() {
    let output = run(&["reset-admin"]);
    assert_eq!(output.status.code(), Some(3));
    assert_eq!(
        stderr(&output),
        "error: This version of observatory cannot reset the first org admin yet; that comes with a later version, and until then the first org admin keeps the passkey made at the claim.\n"
    );
    assert_eq!(stdout(&output), "");
}

#[test]
fn status_and_setup_code_need_an_install_in_the_folder_with_status_1() {
    for command in ["status", "setup-code"] {
        let output = run(&[command, "--dir", "/srv/no-observatory-here"]);
        assert_eq!(output.status.code(), Some(1), "{command}");
        assert_eq!(
            stderr(&output),
            "error: The folder \"/srv/no-observatory-here\" holds no install (no install.toml); run observatory install first, or name the install's folder with --dir.\n"
        );
        assert_eq!(stdout(&output), "");
    }
}

/// A folder for one test in Cargo's folder for integration tests, made empty.
fn test_folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{}-{name}", std::process::id()));
    drop(fs::remove_dir_all(&folder));
    fs::create_dir_all(&folder).expect("the test folder can be made");
    folder
}

#[test]
fn no_variable_of_docker_compose_reaches_docker() {
    // A stand-in for docker, first on the PATH: it writes what it got, and fails.
    let folder = test_folder("compose-variables");
    let bin = folder.join("bin");
    fs::create_dir_all(&bin).unwrap();
    let got = folder.join("got");
    fs::write(
        bin.join("docker"),
        format!("#!/bin/sh\n{{ printf '%s\\n' \"$@\"; echo ---; env; }} > {got:?}\nexit 1\n"),
    )
    .unwrap();
    fs::set_permissions(bin.join("docker"), fs::Permissions::from_mode(0o755)).unwrap();
    let install = folder.join("install");
    fs::create_dir_all(&install).unwrap();
    fs::write(
        install.join("install.toml"),
        "file_version = 1\nproject = \"observatory-0123456789ab\"\naddress = \"http://localhost:8081\"\n",
    )
    .unwrap();
    fs::write(install.join("compose.yaml"), "name: observatory-0123456789ab\n").unwrap();
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap_or_default());
    let output = Command::new(PROGRAM)
        .args(["status", "--dir", install.to_str().unwrap()])
        .env("PATH", path)
        .env("COMPOSE_PROFILES", "admin")
        .env("COMPOSE_PROJECT_NAME", "another")
        .env("COMPOSE_FILE", "/elsewhere/compose.yaml")
        .env("COMPOSE_ENV_FILES", "/elsewhere/variables")
        .env("COMPOSE_PROJECT_DIRECTORY", "/elsewhere")
        .env("OBSERVATORY_TEST_KEPT", "yes")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let got = fs::read_to_string(&got).expect("the stand-in for docker ran");
    let (arguments, variables) = got.split_once("---\n").unwrap();
    // The first call asks which folder made the project's containers.
    assert_eq!(
        arguments.lines().collect::<Vec<_>>(),
        [
            "ps",
            "--all",
            "--filter",
            "label=com.docker.compose.project=observatory-0123456789ab",
            "--format",
            "{{.Label \"com.docker.compose.project.working_dir\"}}"
        ]
    );
    assert!(variables.lines().any(|line| line == "OBSERVATORY_TEST_KEPT=yes"), "{variables}");
    assert!(!variables.lines().any(|line| line.starts_with("COMPOSE_")), "{variables}");
    drop(fs::remove_dir_all(&folder));
}

#[test]
fn a_wrong_command_line_is_status_2_with_one_sentence_or_the_usage() {
    let output = run(&["install", "--local", "--port", "0"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stderr(&output), "error: --port: choose a port from 1 to 65535.\n");

    let output = run(&["install", "--local", "--hostname", "observatory.example.com"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).starts_with("error: the argument '--local' cannot be used with"), "{}", stderr(&output));

    let output = run(&["start"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("Usage: observatory <COMMAND>"), "{}", stderr(&output));
}
