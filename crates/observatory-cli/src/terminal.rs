//! What the host tool says and asks, behind one trait.
//!
//! [`Terminal`] is the person in front of the tool. [`Console`] is the real one: progress on
//! standard output, warnings on standard error, and questions read from standard input. The
//! tests use a fake that answers from a list and keeps every line.
//!
//! The tool asks only when its input is a terminal. Otherwise, as in a script or a test of the
//! install, every answer must come from an option, and a missing one ends the install with a
//! sentence that names the option.

use std::io::{self, BufRead, IsTerminal, Write};

/// The person in front of the host tool.
pub trait Terminal {
    /// Whether the tool may ask questions: its input is a terminal.
    fn can_ask(&self) -> bool;

    /// Writes one line of progress, such as `✓ Docker 29.7.2 is running`.
    fn say(&mut self, line: &str);

    /// Writes one warning: something the person should know, which does not stop the install.
    fn warn(&mut self, sentence: &str);

    /// Writes `question` and reads one line. The answer has no line break and no white space
    /// at either end. `None` when the input has ended.
    ///
    /// # Errors
    ///
    /// Fails when the input cannot be read.
    fn ask(&mut self, question: &str) -> io::Result<Option<String>>;
}

/// The real terminal: standard input, output and error.
#[derive(Debug, Default)]
#[non_exhaustive]
pub struct Console;

impl Terminal for Console {
    fn can_ask(&self) -> bool {
        io::stdin().is_terminal()
    }

    fn say(&mut self, line: &str) {
        // When standard output cannot be written there is nobody to tell; the exit status still says how it went.
        drop(writeln!(io::stdout().lock(), "{line}"));
    }

    fn warn(&mut self, sentence: &str) {
        drop(writeln!(io::stderr().lock(), "warning: {sentence}"));
    }

    fn ask(&mut self, question: &str) -> io::Result<Option<String>> {
        let mut stdout = io::stdout().lock();
        write!(stdout, "{question}")?;
        stdout.flush()?;
        drop(stdout);
        let mut answer = String::new();
        if io::stdin().lock().read_line(&mut answer)? == 0 {
            // The question stays on its line without an answer; the next words start a new one.
            drop(writeln!(io::stdout().lock()));
            return Ok(None);
        }
        Ok(Some(answer.trim().to_owned()))
    }
}
