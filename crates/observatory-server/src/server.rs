//! Running the server and stopping it.
//!
//! # Start
//!
//! [`run`] opens the port and then logs one line, `listening`, with the address it really
//! bound and the version. With port 0 the system chooses the port, and this line is where a
//! caller reads it.
//!
//! [`run`] installs the handlers for the stop signals first, before it opens the port. A
//! stop signal that arrives while the port opens is kept, and stops the server as soon as it
//! serves. A stop signal that arrives before that, in the first milliseconds of the process,
//! ends the process at once, and its status is then not 0.
//!
//! # Stop
//!
//! SIGTERM and Ctrl-C (SIGINT) stop the server. From the signal on:
//!
//! 1. `/readyz` answers 503, and the server logs `shutting down` with the signal's name.
//! 2. The server takes no new connections.
//! 3. Requests that are open may finish, for at most [`SHUTDOWN_GRACE`].
//! 4. The server logs `stopped` and the process ends with status 0. If requests were still
//!    open when the time ran out, it logs a warning first and cuts them off.
//!
//! A second signal during step 3 changes nothing: the wait is short and has a fixed end.
//!
//! # Where the server may run
//!
//! The server sets no limit on how long a client may take to send its request headers,
//! because the https front in front of it does. A client that sends half a request and
//! stops keeps its connection until the server stops. The server must not face the internet
//! directly.

use std::future::{Future, IntoFuture};
use std::io;
use std::net::SocketAddr;
use std::time::Duration;

use axum::Router;
use tokio::net::TcpListener;
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::oneshot;
use tracing::{info, warn};

use crate::VERSION;
use crate::db::{self, Login};
use crate::http::{AppState, Readiness, router};
use crate::settings::Settings;

/// The most connections that the server holds to the database at once.
///
/// Each request holds at most one, while it runs. The tries of a setup code take one at a time,
/// in their turns ([`crate::setup::Checks`]), and hold no connection while they wait for a turn,
/// so a burst of tries leaves the others to `/readyz` and the other routes.
pub const POOL_CONNECTIONS: u32 = 10;

/// How long open requests may take to finish after the stop signal.
///
/// It is a fixed value and not a setting, and it sets a requirement on whatever starts the
/// server: after the stop signal, the server must get at least 10 seconds before it is
/// killed. It is then gone in time, with status 0 and with its last log lines written. The
/// container file of an install sets that time (`stop_grace_period`). Do not rely on the
/// default of the program that runs the container: it can be shorter than this value.
pub const SHUTDOWN_GRACE: Duration = Duration::from_secs(8);

/// The signal that told the server to stop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum StopSignal {
    /// SIGTERM. Docker and `kill` send it.
    Terminate,
    /// SIGINT. Ctrl-C in a terminal sends it.
    Interrupt,
}

impl StopSignal {
    /// The name of the signal, as the `shutting down` log line gives it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Terminate => "SIGTERM",
            Self::Interrupt => "SIGINT",
        }
    }
}

/// Why [`run`] ended with a failure.
///
/// The messages here state the fault. The command line adds what to do about it, because
/// that depends on where the settings came from. See [`crate::cli`].
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ServeError {
    /// The handlers for the stop signals could not be installed.
    #[error("the server cannot watch for the stop signals: {0}")]
    Signals(#[source] io::Error),
    /// The address could not be opened.
    #[error("the server cannot listen on {address}: {source}")]
    Listen {
        /// The address from the settings.
        address: SocketAddr,
        /// What the system reported. Its kind tells a port in use from the other causes.
        source: io::Error,
    },
    /// The system failed while the server ran.
    #[error("the server stopped on a system error: {0}")]
    Serve(#[source] io::Error),
}

/// Opens the address of the settings and serves the server's routes until SIGTERM or
/// Ctrl-C. Open requests then get [`SHUTDOWN_GRACE`] to finish.
///
/// `database` is the login of the application role, from `[database]` of the settings, or
/// `None` for a server without a database, as `serve --local` runs. The pool connects only when
/// a request needs it ([`db::connect_lazily`]), so the server starts while the database cannot
/// be reached yet, and `/readyz` says so.
///
/// Logging must be started first. See [`crate::logging::init`].
///
/// # Errors
///
/// Fails when the handlers for the stop signals cannot be installed, when the address
/// cannot be opened (for example because the port is in use), or when the system fails
/// while the server runs.
pub async fn run(settings: &Settings, database: Option<&Login>) -> Result<(), ServeError> {
    // The handlers come first. A stop signal that arrives while the port opens is then kept
    // and stops the server as soon as it serves.
    let stop = stop_signal().map_err(ServeError::Signals)?;
    let address = settings.server.listen;
    let listener = TcpListener::bind(address).await.map_err(|source| ServeError::Listen { address, source })?;
    let readiness = Readiness::new();
    let state = database.map_or_else(
        || AppState::without_database(readiness.clone()),
        |login| {
            let pool = db::connect_lazily(login, POOL_CONNECTIONS);
            AppState::new(readiness.clone(), pool, settings.server.public_address.clone())
        },
    );
    let state = match &settings.server.web_app {
        Some(folder) => state.with_web_app(folder),
        None => state,
    };
    serve(listener, router(state), readiness, stop, SHUTDOWN_GRACE).await.map_err(ServeError::Serve)
}

/// Serves `app` on `listener` until `stop` completes, then stops as the module
/// documentation describes, with `grace` as the time that open requests get to finish.
///
/// `readiness` must be the one that `app` reports, so that `/readyz` answers 503 from the
/// moment the stop begins. [`run`] calls this with the server's own routes, the real signals
/// and [`SHUTDOWN_GRACE`]. A test passes routes, a stop and a time of its own.
///
/// When the time runs out, the function returns while the open requests still run. They end
/// when the runtime ends. The command line ends the runtime right after.
///
/// # Errors
///
/// Fails when the listener cannot report its address, or when the system fails while the
/// server runs.
pub async fn serve<S>(
    listener: TcpListener,
    app: Router,
    readiness: Readiness,
    stop: S,
    grace: Duration,
) -> io::Result<()>
where
    S: Future<Output = StopSignal> + Send + 'static,
{
    let address = listener.local_addr()?;
    log_listening(address);

    // The channel carries no value. Its sender is dropped when the stop begins, and that
    // wakes the receiver, which starts the clock on the open requests.
    let (stop_began, stop_begins) = oneshot::channel::<()>();
    let begin_stop = async move {
        let signal = stop.await;
        readiness.begin_shutdown();
        info!(signal = signal.name(), "shutting down");
        drop(stop_began);
    };
    let out_of_time = async move {
        let _sender_dropped = stop_begins.await;
        tokio::time::sleep(grace).await;
    };

    // `axum::serve` alone waits for open requests without an end. The second branch is the end.
    tokio::select! {
        served = axum::serve(listener, app).with_graceful_shutdown(begin_stop).into_future() => served?,
        () = out_of_time => log_cut_off(grace),
    }
    log_stopped();
    Ok(())
}

// The three log lines of `serve` are functions of their own to keep the frame of `serve` small.
// `sqlx` turns on the `log` feature of `tracing`, and with it every log line also builds a record
// for the `log` crate on the stack of the function that writes the line.

/// The `listening` line, with the address that the server really bound.
fn log_listening(address: SocketAddr) {
    info!(%address, version = VERSION, "listening");
}

/// The warning when open requests were cut off after `grace`.
fn log_cut_off(grace: Duration) {
    warn!(waited_ms = millis(grace), "requests were still open when the time to finish ran out; they are cut off");
}

/// The `stopped` line, the last one.
fn log_stopped() {
    info!("stopped");
}

/// A duration in whole milliseconds, for a log field.
fn millis(duration: Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}

/// Installs the handlers for SIGTERM and SIGINT now, and returns a future that completes
/// with the first of the two that arrives.
///
/// Call it inside a tokio runtime. From this call on, the two signals no longer end the
/// process by themselves, for as long as the process lives.
///
/// # Errors
///
/// Fails when the system refuses to install a handler.
pub fn stop_signal() -> io::Result<impl Future<Output = StopSignal> + Send + 'static> {
    let mut terminate = signal(SignalKind::terminate())?;
    let mut interrupt = signal(SignalKind::interrupt())?;
    Ok(async move {
        tokio::select! {
            _ = terminate.recv() => StopSignal::Terminate,
            _ = interrupt.recv() => StopSignal::Interrupt,
        }
    })
}
