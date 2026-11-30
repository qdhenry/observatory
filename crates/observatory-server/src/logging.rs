//! Logs: one JSON object per line on standard output.
//!
//! ```json
//! {"timestamp":"2026-11-29T02:41:28.364090Z","level":"INFO","message":"request finished","status":200,"duration_us":71,"target":"observatory_server::http","span":{"method":"GET","path":"/healthz","request_id":"b490e61f-35e8-41f3-9cec-b385e50c2292","name":"request"}}
//! ```
//!
//! - `timestamp`, `level`, `message` and `target` are on every line. `target` is the module
//!   that wrote the line.
//! - The other fields of a line are at the top level of the object, beside `message`.
//! - A line written while a request is handled has the object `span` with the `request_id`,
//!   the `method` and the `path` of the request.
//!
//! The server never logs a query string, a header or a body. Later steps send setup codes
//! and tokens in those places.
//!
//! The lines of the passkey library and of its crypto crate are never written, at any level:
//! every target that starts with [`SILENT_TARGETS`]. At `debug` and `trace` the library writes a
//! passkey's challenge, its state and the browser's whole answer, and its warnings quote parts of
//! an answer. [`crate::passkey`] says what is logged in their place.
//!
//! A panic is one such line too, at the level `ERROR`. See [`log_panics`].
//!
//! # A reader that does not keep up
//!
//! A write to standard output waits when the pipe to the reader of the log is full. If a
//! request wrote its own line, a reader that stopped reading would stop every request, and
//! the stop of the server too. So one thread writes all the lines, and every other thread
//! only hands its line over to it. [`init`] starts that thread, and [`LogQueue`] is the way
//! to it.
//!
//! - While the reader keeps up, a line is on standard output before the call that logged
//!   it returns. The `listening` line appears at once, and a process that ends right after
//!   a line loses nothing.
//! - When one write has waited for the reader for [`SLOW_WRITE`], nothing waits for the log
//!   any more. The lines wait in a queue, and **a line that does not fit in
//!   [`QUEUE_BYTES`] is dropped**. So a reader that stops reading costs the requests under
//!   way at most [`SLOW_WRITE`], once, and costs the later ones nothing. Once the queue is
//!   empty again, the first rule holds again.
//! - At its stop the server waits for the queue for at most [`LONGEST_WAIT`]. Its last
//!   lines are written when the reader is there, and the stop is not held up when it is not.
//!   **When nobody reads the log and the pipe is full, the last lines are lost, the
//!   `stopped` line among them.** The process can also end in the middle of a line then, so
//!   the last line that such a reader finds later may be cut off.
//! - A line that cannot be written at all, because the reader has gone away, is dropped too.
//!
//! Nothing is said about a dropped line anywhere. The server keeps answering.
//!
//! # A line is written whole or not at all
//!
//! The thread that writes never starts a line after a part of another one, so two lines
//! never run into one.
//!
//! - Standard output can be in a mode that does not wait: a write to a full pipe then fails
//!   at once, after the system has taken the part of the line that still fitted. The thread
//!   that writes waits for [`RETRY_AFTER`] and goes on with the rest of the same line, as
//!   often as it takes. To the rest of the server this is a slow write like any other.
//! - When the output fails for good in the middle of a line, for example because the reader
//!   went away, the rest of that line is dropped. The log then holds one line that is cut
//!   off. If the output works again later, the thread that writes puts a line break after
//!   the part, so that the next line starts on a line of its own. A line that follows while
//!   that line break cannot be written is dropped whole.

use std::collections::VecDeque;
use std::io::{self, Write};
use std::panic;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use tracing::subscriber::SetGlobalDefaultError;
use tracing::{Level, Subscriber, error};
use tracing_subscriber::filter::{LevelFilter, Targets};
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::layer::SubscriberExt;

use crate::settings::LogLevel;

/// How long one write to standard output may take before the server stops waiting for its
/// log. A write to a reader that keeps up takes some microseconds.
pub const SLOW_WRITE: Duration = Duration::from_millis(20);

/// The most bytes of log lines that wait for a reader that does not keep up. A line that
/// does not fit is dropped. The limit keeps a reader that never reads from filling the
/// memory.
pub const QUEUE_BYTES: usize = 1024 * 1024;

/// The longest that anything waits for the log: the stop of the server for its last lines,
/// and a thread for its own line in the case that the system does not run the thread that
/// writes.
pub const LONGEST_WAIT: Duration = Duration::from_secs(1);

/// How long the thread that writes waits before it tries again, when standard output does
/// not wait and has no room for the rest of a line.
pub const RETRY_AFTER: Duration = Duration::from_millis(5);

/// The starts of the targets whose lines are never written. The module documentation says why.
///
/// They are the passkey library's crates (`webauthn_rs`, `webauthn_rs_core`, `webauthn_rs_proto`,
/// `webauthn_attestation_ca`) and its crypto crate.
pub const SILENT_TARGETS: [&str; 2] = ["webauthn", "crypto_glue"];

/// Builds the subscriber that writes lines of the level `level` and above to `writer`, but never a
/// line of [`SILENT_TARGETS`].
///
/// [`init`] installs it for the whole process. A test installs it for one thread with
/// `tracing::subscriber::set_default` and its own writer, and reads the lines back.
pub fn subscriber<W>(level: LogLevel, writer: W) -> impl Subscriber + Send + Sync + 'static
where
    W: for<'writer> MakeWriter<'writer> + Send + Sync + 'static,
{
    let silent = SILENT_TARGETS.iter().fold(Targets::new().with_default(tracing_level(level)), |targets, target| {
        targets.with_target(*target, LevelFilter::OFF)
    });
    tracing_subscriber::fmt()
        .json()
        .flatten_event(true)
        .with_current_span(true)
        .with_span_list(false)
        // Without this, a line that cannot be written is reported as plain text on standard
        // error, once for every line, and that report panics when standard error cannot be
        // written either.
        .log_internal_errors(false)
        .with_max_level(tracing_level(level))
        .with_writer(writer)
        .finish()
        .with(silent)
}

/// The `tracing` level of a level from the settings.
const fn tracing_level(level: LogLevel) -> Level {
    match level {
        LogLevel::Error => Level::ERROR,
        LogLevel::Warn => Level::WARN,
        LogLevel::Info => Level::INFO,
        LogLevel::Debug => Level::DEBUG,
        LogLevel::Trace => Level::TRACE,
    }
}

/// Why [`init`] could not start the logs.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum InitError {
    /// The system gave the process no thread to write the log lines with.
    #[error("the system gave no thread for writing the log lines: {0}")]
    NoThread(#[source] io::Error),
    /// The process already has its logs. That happens only when [`init`] is called twice.
    #[error("the logs were started before: {0}")]
    AlreadyStarted(#[source] SetGlobalDefaultError),
}

/// Starts logging for the whole process: JSON lines on standard output, and panics as log
/// lines.
///
/// Call it once, before the first log line. The lines go through the [`LogQueue`] that is
/// returned. The caller needs it for one thing, [`LogQueue::drain`] before the process ends,
/// and may drop it otherwise: the lines are written all the same.
///
/// # Errors
///
/// Fails when the system gives no thread for writing the lines, and when the process
/// already has its logs.
pub fn init(level: LogLevel) -> Result<LogQueue, InitError> {
    let queue = LogQueue::start(io::stdout()).map_err(InitError::NoThread)?;
    if let Err(error) = tracing::subscriber::set_global_default(subscriber(level, queue.clone())) {
        queue.shared.close();
        return Err(InitError::AlreadyStarted(error));
    }
    log_panics();
    Ok(queue)
}

/// The way of the log lines to standard output.
///
/// It is a queue, and the one thread that writes what is in it. The module documentation
/// says why, and what happens to a line when the reader of the log does not keep up.
/// [`init`] makes it. A clone shares the queue of the value it was cloned from.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct LogQueue {
    shared: Arc<Shared>,
}

/// What the threads that log and the thread that writes share.
#[derive(Debug, Default)]
struct Shared {
    state: Mutex<State>,
    /// Wakes the thread that writes: a line was handed over, or the queue was closed.
    handed_over: Condvar,
    /// Wakes the threads that wait for a line: the thread that writes is done with one, or
    /// has ended.
    done_with_a_line: Condvar,
}

/// The queue, and how far the thread that writes has come.
#[derive(Debug, Default)]
struct State {
    /// The lines that wait to be written, the oldest first.
    waiting: VecDeque<Vec<u8>>,
    /// The bytes of the lines in `waiting`.
    waiting_bytes: usize,
    /// How many lines were taken into the queue so far.
    taken: u64,
    /// How many lines the thread that writes is done with: written, or failed and dropped.
    done: u64,
    /// When the write that is under way began. Empty between two writes.
    writing_since: Option<Instant>,
    /// The reader does not keep up, so no thread waits for its line.
    behind: bool,
    /// The thread that writes has ended, or was told to end. No line is taken any more.
    closed: bool,
}

impl LogQueue {
    /// Starts the thread that writes the lines to `output`.
    fn start<O: Write + Send + 'static>(output: O) -> io::Result<Self> {
        let shared = Arc::new(Shared::default());
        let of_the_thread = Arc::clone(&shared);
        // The thread is not joined. It ends with the process, or when the queue is closed.
        thread::Builder::new()
            .name("log-writer".to_owned())
            .spawn(move || write_lines(&of_the_thread, output))
            .map(|_not_joined| Self { shared })
    }

    /// Hands one line over to the thread that writes.
    ///
    /// While the reader keeps up, this returns when the line is written. It never waits for
    /// a reader that does not keep up: the module documentation gives the rules.
    fn hand_over(&self, line: &[u8]) {
        let shared = &*self.shared;
        let mut state = shared.state();
        // An empty queue takes a line of any size. A line larger than the whole queue would
        // otherwise be dropped every time.
        let fits = state.waiting.is_empty() || state.waiting_bytes.saturating_add(line.len()) <= QUEUE_BYTES;
        if state.closed || !fits {
            return;
        }
        state.waiting.push_back(line.to_vec());
        state.waiting_bytes = state.waiting_bytes.saturating_add(line.len());
        state.taken = state.taken.saturating_add(1);
        let mine = state.taken;
        shared.handed_over.notify_one();

        let handed_over = Instant::now();
        while state.done < mine && !state.behind && !state.closed {
            let write_lasts = state.writing_since.map_or(Duration::ZERO, |since| since.elapsed());
            if write_lasts >= SLOW_WRITE || handed_over.elapsed() >= LONGEST_WAIT {
                // From here on no thread waits for its line, until the queue is empty again.
                state.behind = true;
                break;
            }
            state = shared.wait_for_a_line(state, SLOW_WRITE.saturating_sub(write_lasts));
        }
        drop(state);
    }

    /// Waits until every line that was handed over so far is written, for at most
    /// [`LONGEST_WAIT`].
    ///
    /// The command line calls it last, before the process ends. The lines of a reader that
    /// fell behind and reads again are then written, the `stopped` line among them. Without
    /// a reader the wait ends after [`LONGEST_WAIT`], and the lines are lost with the process.
    pub fn drain(&self) {
        self.drain_for(LONGEST_WAIT);
    }

    /// Waits until every line that was handed over so far is written, for at most `patience`.
    fn drain_for(&self, patience: Duration) {
        let shared = &*self.shared;
        let mut state = shared.state();
        let last = state.taken;
        let asked = Instant::now();
        while state.done < last && !state.closed {
            let Some(left) = patience.checked_sub(asked.elapsed()) else {
                break;
            };
            state = shared.wait_for_a_line(state, left);
        }
        drop(state);
    }
}

impl Shared {
    /// The state, locked.
    ///
    /// A lock is poisoned when a thread panicked while it held it. The state is a queue and
    /// some counters, which are whole after every step, so the state is used all the same:
    /// the logs must work best when something has gone wrong.
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Waits until the thread that writes is done with a line or has ended, for at most
    /// `patience`. The caller checks what has changed.
    fn wait_for_a_line<'state>(
        &self,
        state: MutexGuard<'state, State>,
        patience: Duration,
    ) -> MutexGuard<'state, State> {
        match self.done_with_a_line.wait_timeout(state, patience) {
            Ok((state, _timed_out)) => state,
            Err(poisoned) => poisoned.into_inner().0,
        }
    }

    /// The next line to write. Waits for one while the queue is empty. Returns nothing when
    /// the queue is closed and empty.
    fn next_line(&self) -> Option<Vec<u8>> {
        let mut state = self.state();
        loop {
            if let Some(line) = state.waiting.pop_front() {
                state.waiting_bytes = state.waiting_bytes.saturating_sub(line.len());
                state.writing_since = Some(Instant::now());
                return Some(line);
            }
            if state.closed {
                return None;
            }
            state = self.handed_over.wait(state).unwrap_or_else(PoisonError::into_inner);
        }
    }

    /// Records that the line from [`Shared::next_line`] is written, or failed and dropped.
    fn done_with_the_line(&self) {
        let mut state = self.state();
        state.done = state.done.saturating_add(1);
        state.writing_since = None;
        if state.waiting.is_empty() {
            // The reader has caught up.
            state.behind = false;
        }
        drop(state);
        self.done_with_a_line.notify_all();
    }

    /// Closes the queue: it takes no line any more, no thread waits for one, and the thread
    /// that writes ends once it has written the lines that wait.
    fn close(&self) {
        self.state().closed = true;
        self.handed_over.notify_all();
        self.done_with_a_line.notify_all();
    }
}

/// What the thread that writes runs: it writes each line of the queue to `output`, until the
/// queue is closed.
fn write_lines(shared: &Shared, mut output: impl Write) {
    /// Closes the queue when the thread ends, however it ends. A thread that waited for its
    /// line would otherwise wait for a line that nothing writes.
    struct CloseAtTheEnd<'shared>(&'shared Shared);

    impl Drop for CloseAtTheEnd<'_> {
        fn drop(&mut self) {
            self.0.close();
        }
    }

    let _closes_the_queue = CloseAtTheEnd(shared);
    // Whether the output ends in a part of a line: it failed for good after it had taken a
    // part. The next line then needs a line break in front of it.
    let mut after_a_part = false;
    while let Some(line) = shared.next_line() {
        if after_a_part {
            after_a_part = !matches!(write_whole(&mut output, b"\n"), Written::Whole);
        }
        // A line that cannot be written is dropped: its reader has gone away, and there is
        // nobody to tell.
        if !after_a_part {
            after_a_part = matches!(write_whole(&mut output, &line), Written::InPart);
        }
        shared.done_with_the_line();
    }
}

/// What became of the bytes that [`write_whole`] was given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Written {
    /// The output took every byte.
    Whole,
    /// The output failed for good before it took a byte.
    Not,
    /// The output took a part and then failed for good. The rest is dropped.
    InPart,
}

/// Writes all of `bytes` to `output`, however many writes that takes, and flushes it.
///
/// An output that does not wait takes what fits and refuses the rest with
/// [`io::ErrorKind::WouldBlock`]. This waits for [`RETRY_AFTER`] then and goes on with the
/// rest, so the bytes are written whole. Every other failure is for good, and ends the
/// writing.
///
/// `write_all` of the standard library does not serve here: it gives up at the first
/// refusal and does not say how much the output had taken by then.
fn write_whole(output: &mut impl Write, bytes: &[u8]) -> Written {
    let mut rest = bytes;
    loop {
        // After the last byte comes the flush, which an output that does not wait can refuse too.
        let step = if rest.is_empty() { output.flush().map(|()| None) } else { output.write(rest).map(Some) };
        match step {
            Ok(None) => return Written::Whole,
            Ok(Some(taken)) if taken > 0 => rest = rest.get(taken..).unwrap_or_default(),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => thread::sleep(RETRY_AFTER),
            // The output failed for good, or it took nothing and gave no reason.
            Ok(Some(_)) | Err(_) => {
                return match rest.len() {
                    left if left == bytes.len() => Written::Not,
                    // Every byte is in the hands of the output, which writes what it holds
                    // before anything else. Only its flush failed.
                    0 => Written::Whole,
                    _ => Written::InPart,
                };
            }
        }
    }
}

impl<'writer> MakeWriter<'writer> for LogQueue {
    type Writer = &'writer Self;

    fn make_writer(&'writer self) -> Self::Writer {
        self
    }
}

/// The log format writes each line whole, with one call of `write`, and that call hands
/// the line over. It never fails: a line that cannot be written is dropped.
impl Write for &LogQueue {
    fn write(&mut self, line: &[u8]) -> io::Result<usize> {
        self.hand_over(line);
        Ok(line.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Replaces the panic hook of the process, so that a panic becomes one log line.
///
/// The line has the level `ERROR`, the message `the server panicked`, and two fields:
/// `panic` is the message of the panic, and `location` is the file, the line and the column
/// where it happened. A panic inside a request also has the request's `span`, because the
/// hook runs where the panic happens.
///
/// The standard hook writes plain text to standard error, which no log reader can parse.
/// After this call nothing of a panic is written to standard error.
///
/// The hook is one for the whole process. In a test binary it also takes the message of a
/// failed assertion away from the test output, so a test that calls this belongs in a test
/// file of its own.
pub fn log_panics() {
    panic::set_hook(Box::new(|info| {
        let message = info.payload_as_str().unwrap_or("the panic carried no message");
        let location = info.location().map(ToString::to_string);
        error!(panic = message, location = location.as_deref(), "the server panicked");
    }));
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::io::{self, Write};
    use std::sync::mpsc;
    use std::sync::{Arc, Condvar, Mutex};
    use std::thread;
    use std::time::{Duration, Instant};

    use super::{LogQueue, QUEUE_BYTES, SLOW_WRITE, Written, subscriber, write_whole};
    use crate::settings::LogLevel;

    /// No step of a test takes this long unless the queue is broken. It only ends a test
    /// that would otherwise wait for ever.
    const LIMIT: Duration = Duration::from_secs(30);

    /// The bytes that a subscriber of a test wrote.
    #[derive(Clone, Default)]
    struct Kept(Arc<Mutex<Vec<u8>>>);

    impl Write for Kept {
        fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
            self.0.lock().map_err(|_| io::Error::other("the lock is poisoned"))?.extend_from_slice(buffer);
            Ok(buffer.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn no_line_of_the_passkey_library_or_its_crypto_crate_is_written_at_any_level() {
        let kept = Kept::default();
        let writer = kept.clone();
        tracing::subscriber::with_default(subscriber(LogLevel::Trace, move || writer.clone()), || {
            tracing::error!(target: "webauthn_rs_core::core", "silent error");
            tracing::trace!(target: "webauthn_rs_core::core", "silent state");
            tracing::warn!(target: "webauthn_rs::interface", "silent warning");
            tracing::debug!(target: "webauthn_rs_proto::attest", "silent answer");
            tracing::error!(target: "webauthn_attestation_ca", "silent chain");
            tracing::info!(target: "crypto_glue::x509::chain", "silent certificate");
            tracing::trace!(target: "observatory_server::passkey", "our own line");
        });
        let text = String::from_utf8(kept.0.lock().unwrap().clone()).unwrap();
        assert!(text.contains("our own line"), "{text}");
        assert!(!text.contains("silent"), "{text}");
    }

    /// Standard output with a reader that a test can stop and take away.
    ///
    /// While the reader is stopped, a write waits, as a write to a full pipe does. When the
    /// reader has gone, a write fails, as a write to a closed pipe does.
    #[derive(Clone, Default)]
    struct Output(Arc<(Mutex<Reader>, Condvar)>);

    #[derive(Default)]
    struct Reader {
        read: Vec<u8>,
        stopped: bool,
        gone: bool,
    }

    impl Output {
        /// Changes the reader, and wakes a write that waits for it.
        fn set(&self, change: impl FnOnce(&mut Reader)) {
            let (reader, changed) = &*self.0;
            change(&mut reader.lock().unwrap());
            changed.notify_all();
        }

        /// Everything the reader has read so far.
        fn read(&self) -> String {
            String::from_utf8(self.0.0.lock().unwrap().read.clone()).unwrap()
        }
    }

    impl Write for Output {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            let (reader, changed) = &*self.0;
            let mut reader = reader.lock().map_err(|_| io::Error::other("the lock of the test output is poisoned"))?;
            while reader.stopped {
                reader =
                    changed.wait(reader).map_err(|_| io::Error::other("the lock of the test output is poisoned"))?;
            }
            if reader.gone {
                return Err(io::ErrorKind::BrokenPipe.into());
            }
            reader.read.extend_from_slice(bytes);
            drop(reader);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// A queue that writes to an output of the test.
    fn queue() -> (LogQueue, Output) {
        let output = Output::default();
        (LogQueue::start(output.clone()).unwrap(), output)
    }

    /// Hands one line over, as the log format does: with one call of `write`.
    fn log(mut queue: &LogQueue, line: &str) {
        queue.write_all(line.as_bytes()).unwrap();
    }

    /// Runs `step` on a thread of its own and returns how long it took. Fails the test when
    /// the step is not done within [`LIMIT`], so that a queue that holds its caller fails
    /// the test and does not hang it.
    fn timed(step: impl FnOnce() + Send + 'static) -> Duration {
        let (done, is_done) = mpsc::channel();
        let started = Instant::now();
        thread::spawn(move || {
            step();
            // When this fails, the test has given up waiting and has failed already.
            let _sent_or_given_up = done.send(());
        });
        is_done.recv_timeout(LIMIT).expect("the step returns in time");
        started.elapsed()
    }

    #[test]
    fn while_the_reader_keeps_up_a_line_is_written_before_the_call_returns() {
        let (queue, output) = queue();
        log(&queue, "one\n");
        assert_eq!(output.read(), "one\n");
        log(&queue, "two\n");
        log(&queue, "three\n");
        assert_eq!(output.read(), "one\ntwo\nthree\n");
    }

    #[test]
    fn many_threads_at_once_lose_no_line_and_mix_no_two_lines() {
        let (queue, output) = queue();
        let threads: Vec<_> = (0..8)
            .map(|thread| {
                let queue = queue.clone();
                thread::spawn(move || {
                    for line in 0..200 {
                        log(&queue, &format!("thread {thread} line {line}\n"));
                    }
                })
            })
            .collect();
        for thread in threads {
            thread.join().unwrap();
        }

        let read = output.read();
        assert_eq!(read.lines().count(), 1600);
        // Each thread finds its own lines whole and in the order it wrote them.
        for thread in 0..8 {
            let start = format!("thread {thread} line ");
            let lines: Vec<&str> = read.lines().filter_map(|line| line.strip_prefix(start.as_str())).collect();
            let expected: Vec<String> = (0..200).map(|line| line.to_string()).collect();
            assert_eq!(lines, expected);
        }
    }

    #[test]
    fn a_reader_that_stops_holds_no_caller_and_the_lines_that_do_not_fit_are_dropped() {
        let (queue, output) = queue();
        output.set(|reader| reader.stopped = true);

        // 3,000 lines of 1 KiB are three times what the queue holds. If each call waited
        // for the reader for `SLOW_WRITE`, the calls would take a minute.
        let line = |number: usize| format!("{number:04} {}\n", "x".repeat(1018));
        assert_eq!(line(0).len(), 1024);
        let calls = {
            let queue = queue.clone();
            timed(move || {
                for number in 0..3000 {
                    log(&queue, &line(number));
                }
            })
        };
        assert!(calls < SLOW_WRITE.saturating_mul(500), "the calls waited for the reader: {calls:?}");
        assert_eq!(output.read(), "", "the reader has read nothing");

        // The reader reads again. It gets the lines that fitted, the oldest first and
        // without a gap, and none of the lines that did not fit.
        output.set(|reader| reader.stopped = false);
        queue.drain_for(LIMIT);
        let read = output.read();
        let kept = read.lines().count();
        // The first line was taken out of the queue to be written, so one more than fits is kept.
        assert_eq!(kept, QUEUE_BYTES.div_euclid(1024).saturating_add(1));
        let expected: String = (0..kept).map(line).collect();
        assert_eq!(read, expected);

        // The queue is empty again, so a line is written before the call returns, as at the start.
        log(&queue, "after\n");
        assert!(output.read().ends_with("\nafter\n"));
    }

    #[test]
    fn the_wait_for_the_last_lines_has_an_end_when_nobody_reads() {
        let (queue, output) = queue();
        output.set(|reader| reader.stopped = true);
        log(&queue, "stopped\n");

        let patience = Duration::from_millis(50);
        let waited = {
            let queue = queue.clone();
            timed(move || queue.drain_for(patience))
        };
        assert!(waited >= patience, "the line is not written, so the wait lasts its whole time: {waited:?}");
        assert_eq!(output.read(), "");

        // With a reader, the same wait ends as soon as the line is written.
        output.set(|reader| reader.stopped = false);
        queue.drain_for(LIMIT);
        assert_eq!(output.read(), "stopped\n");
    }

    #[test]
    fn a_line_that_cannot_be_written_is_dropped_and_the_next_one_is_written() {
        let (queue, output) = queue();
        output.set(|reader| reader.gone = true);
        log(&queue, "lost\n");
        log(&queue, "lost too\n");
        queue.drain_for(LIMIT);
        assert_eq!(output.read(), "");

        output.set(|reader| reader.gone = false);
        log(&queue, "written\n");
        assert_eq!(output.read(), "written\n");
    }

    #[test]
    fn an_empty_queue_takes_a_line_larger_than_the_whole_queue() {
        let (queue, output) = queue();
        let large = format!("{}\n", "x".repeat(QUEUE_BYTES));
        log(&queue, &large);
        assert_eq!(output.read().len(), QUEUE_BYTES.saturating_add(1));
    }

    #[test]
    fn a_closed_queue_takes_no_line_holds_no_caller_and_its_thread_ends() {
        let (queue, output) = queue();
        log(&queue, "before\n");
        queue.shared.close();
        let calls = {
            let queue = queue.clone();
            timed(move || {
                log(&queue, "after\n");
                queue.drain_for(LIMIT);
            })
        };
        assert!(calls < LIMIT);
        assert_eq!(output.read(), "before\n");

        // The thread that writes holds the second reference to what the queue shares, and
        // gives it up when it ends.
        let started = Instant::now();
        while Arc::strong_count(&queue.shared) > 1 {
            assert!(started.elapsed() < LIMIT, "the thread that writes did not end");
            thread::yield_now();
        }
    }

    /// What an output of the kind [`Scripted`] does with one call of `write`.
    enum Answer {
        /// Take at most this many of the bytes that are offered.
        Take(usize),
        /// Refuse for now, as an output that does not wait does when it has no room.
        NoRoom,
        /// Fail for good, as a pipe does whose reader has gone away.
        Fail,
    }

    /// An output that follows a script: one answer for each call of `write`, in order. When
    /// the script is over, it takes everything. A clone shares what was taken.
    #[derive(Clone, Default)]
    struct Scripted {
        script: Arc<Mutex<VecDeque<Answer>>>,
        taken: Arc<Mutex<Vec<u8>>>,
        flush_fails: bool,
    }

    impl Scripted {
        fn new(script: impl IntoIterator<Item = Answer>) -> Self {
            Self { script: Arc::new(Mutex::new(script.into_iter().collect())), ..Self::default() }
        }

        /// Everything the output has taken so far.
        fn taken(&self) -> String {
            String::from_utf8(self.taken.lock().unwrap().clone()).unwrap()
        }
    }

    impl Write for Scripted {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            let poisoned = || io::Error::other("a lock of the scripted output is poisoned");
            let answer = self.script.lock().map_err(|_| poisoned())?.pop_front();
            let most = match answer {
                Some(Answer::NoRoom) => return Err(io::ErrorKind::WouldBlock.into()),
                Some(Answer::Fail) => return Err(io::ErrorKind::BrokenPipe.into()),
                Some(Answer::Take(most)) => most,
                None => usize::MAX,
            };
            let part = bytes.get(..bytes.len().min(most)).unwrap_or_default();
            self.taken.lock().map_err(|_| poisoned())?.extend_from_slice(part);
            Ok(part.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            if self.flush_fails { Err(io::ErrorKind::BrokenPipe.into()) } else { Ok(()) }
        }
    }

    #[test]
    fn an_output_that_does_not_wait_gets_the_rest_of_the_same_line_before_the_next_line() {
        use Answer::{NoRoom, Take};
        let output = Scripted::new([Take(4), NoRoom, NoRoom, Take(3), NoRoom, Take(1), NoRoom]);
        let queue = LogQueue::start(output.clone()).unwrap();
        log(&queue, "the first line\n");
        log(&queue, "the second line\n");
        log(&queue, "the third line\n");
        queue.drain_for(LIMIT);
        assert_eq!(output.taken(), "the first line\nthe second line\nthe third line\n");
    }

    /// The decision for an output that fails for good in the middle of a line: the part
    /// stays, the rest is dropped, and the next line starts after a line break.
    #[test]
    fn an_output_that_fails_in_the_middle_of_a_line_leaves_a_cut_line_and_the_next_line_starts_on_its_own() {
        use Answer::{Fail, Take};
        let output = Scripted::new([Take(4), Fail]);
        let queue = LogQueue::start(output.clone()).unwrap();
        log(&queue, "one whole line\n");
        queue.drain_for(LIMIT);
        assert_eq!(output.taken(), "one ", "the part that the output took before it failed");

        log(&queue, "two\n");
        log(&queue, "three\n");
        queue.drain_for(LIMIT);
        assert_eq!(output.taken(), "one \ntwo\nthree\n", "one line break ends the cut line, and only one");
    }

    #[test]
    fn a_line_that_follows_while_the_cut_line_cannot_be_ended_is_dropped_whole() {
        use Answer::{Fail, Take};
        // The output fails in the first line, and again when the line break is tried.
        let output = Scripted::new([Take(4), Fail, Fail]);
        let queue = LogQueue::start(output.clone()).unwrap();
        log(&queue, "one whole line\n");
        log(&queue, "two\n");
        log(&queue, "three\n");
        queue.drain_for(LIMIT);
        assert_eq!(output.taken(), "one \nthree\n");
    }

    #[test]
    fn writing_says_whether_the_output_took_all_none_or_a_part() {
        use Answer::{Fail, NoRoom, Take};
        let written = |script: Vec<Answer>| {
            let mut output = Scripted::new(script);
            (write_whole(&mut output, b"a line\n"), output.taken())
        };
        assert_eq!(written(vec![]), (Written::Whole, "a line\n".to_owned()));
        assert_eq!(written(vec![Take(1), Take(1), NoRoom, Take(3)]), (Written::Whole, "a line\n".to_owned()));
        assert_eq!(written(vec![Fail]), (Written::Not, String::new()));
        assert_eq!(written(vec![NoRoom, Fail]), (Written::Not, String::new()));
        // An output that takes nothing and gives no reason has failed too.
        assert_eq!(written(vec![Take(0)]), (Written::Not, String::new()));
        assert_eq!(written(vec![Take(2), Fail]), (Written::InPart, "a ".to_owned()));
        assert_eq!(written(vec![Take(6), NoRoom, Take(0)]), (Written::InPart, "a line".to_owned()));

        // An output that took every byte holds the whole line, also when its flush fails.
        let mut output = Scripted { flush_fails: true, ..Scripted::default() };
        assert_eq!(write_whole(&mut output, b"a line\n"), Written::Whole);
        assert_eq!(output.taken(), "a line\n");
    }
}
