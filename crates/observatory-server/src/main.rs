//! The `observatory-server` program. Its command line is in [`observatory_server::cli`].

#![forbid(unsafe_code)]

use std::process::ExitCode;

fn main() -> ExitCode {
    observatory_server::cli::run(std::env::args_os())
}
