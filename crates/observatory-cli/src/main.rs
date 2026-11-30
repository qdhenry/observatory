//! The `observatory` program. Its command line is in [`observatory_cli::cli`].

#![forbid(unsafe_code)]

use std::process::ExitCode;

fn main() -> ExitCode {
    observatory_cli::cli::main()
}
