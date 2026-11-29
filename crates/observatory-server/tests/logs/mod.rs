//! Log capture, shared by the test files that read log lines.
//!
//! Every test file that says `mod logs;` compiles its own copy of this module. An item here
//! that one of those files does not use fails `dead_code` in that file, so the module holds
//! only what all of them use.

use std::io;
use std::sync::{Arc, Mutex};

use observatory_server::logging;
use observatory_server::settings::LogLevel;
use serde_json::Value;
use tracing::subscriber::DefaultGuard;

/// A log writer that keeps what it is given, so that a test can read the lines.
#[derive(Clone, Default)]
pub(crate) struct Capture(Arc<Mutex<Vec<u8>>>);

impl io::Write for Capture {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.0.lock().map_err(|_| io::Error::other("the capture lock is poisoned"))?.extend_from_slice(buffer);
        Ok(buffer.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Capture {
    /// Starts a capture in the server's own log format, at `level`. It lasts until the
    /// guard is dropped.
    ///
    /// The capture covers the current thread only. `#[tokio::test]` runs the test and every
    /// task it spawns on one thread, so the capture sees all of them, and it sees nothing
    /// of the other tests, which run on other threads.
    pub(crate) fn start(level: LogLevel) -> (Self, DefaultGuard) {
        let capture = Self::default();
        let writer = capture.clone();
        let guard = tracing::subscriber::set_default(logging::subscriber(level, move || writer.clone()));
        (capture, guard)
    }

    /// Everything captured so far, byte for byte as the server wrote it.
    pub(crate) fn text(&self) -> String {
        let bytes = self.0.lock().expect("the capture lock is not poisoned").clone();
        String::from_utf8(bytes).expect("log lines are UTF-8")
    }

    /// Every captured line, parsed. A line that is not one JSON object fails the test.
    pub(crate) fn lines(&self) -> Vec<Value> {
        self.text()
            .lines()
            .map(|line| {
                let value: Value = serde_json::from_str(line).expect("each log line is JSON");
                assert!(value.is_object(), "a log line is one JSON object: {line}");
                value
            })
            .collect()
    }
}

/// The value at a JSON pointer such as `/span/request_id`, or null when there is none.
pub(crate) fn at<'value>(value: &'value Value, pointer: &str) -> &'value Value {
    value.pointer(pointer).unwrap_or(&Value::Null)
}
