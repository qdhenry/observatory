//! The built program `observatory`: its command line, its exit statuses and its two output
//! streams.
//!
//! Cargo builds the program before this file and gives its path in `CARGO_BIN_EXE_observatory`.
//! No test here reaches a check of the machine: each command either is refused by the command
//! line, or is one that is not built yet. The checks themselves are tested with a fake machine
//! inside the crate.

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
fn the_commands_that_need_the_running_install_say_that_they_are_not_built_with_status_3() {
    for (arguments, sentence) in [
        (
            &["setup-code"][..],
            "error: This version of observatory cannot make a setup code yet, because starting the install is not built; the install will print the first code when it starts Observatory.\n",
        ),
        (
            &["reset-admin"][..],
            "error: This version of observatory cannot reset the first org admin yet, because starting the install is not built.\n",
        ),
        (
            &["status", "--dir", "/srv/observatory"][..],
            "error: This version of observatory cannot say what runs yet, because starting the install is not built; to see the containers, run docker compose --file \"/srv/observatory/compose.yaml\" ps.\n",
        ),
    ] {
        let output = run(arguments);
        assert_eq!(output.status.code(), Some(3), "{arguments:?}");
        assert_eq!(stderr(&output), sentence);
        assert_eq!(stdout(&output), "");
    }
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
