//! The Observatory server binary. Today it prints its name and version, then exits.

#![forbid(unsafe_code)]

use std::io::{self, Write};

fn main() -> io::Result<()> {
    writeln!(io::stdout().lock(), "{}", observatory_server::banner())
}
