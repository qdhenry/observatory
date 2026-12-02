//! The commands for an install that runs: `status`, `setup-code` and `reset-admin`.
//!
//! Each reads the install's record, `install.toml`, for its Compose project and its address,
//! checks that the folder is the install's own, and calls Docker Compose as the start does
//! ([`crate::start::Containers`]). A command that a sentence names starts with `sudo` when the
//! install belongs to root.
//!
//! **The folder.** Before any other call, a command checks that the folder holds `compose.yaml`
//! beside `install.toml`, and that Docker holds no container of the install's project that was
//! made from another folder: a copy of an install's `install.toml` elsewhere must not reach the
//! install it names.
//!
//! **`status`** says what runs and whether the install is claimed:
//!
//! ```text
//! Observatory at http://localhost:8081, from the folder "/srv/observatory":
//! ✓ The database runs and is healthy
//! ✓ The server runs and is ready
//! ✓ The front runs
//! The install is not claimed yet: open http://localhost:8081 and enter the setup code that the install printed; observatory setup-code makes a new one.
//! ```
//!
//! What runs comes from `docker compose ps`. Whether the install is claimed comes from the
//! server's own `GET /api/v1/status`, asked inside the running server
//! (`observatory-server status`): the server publishes no port, and refuses a request of the API
//! whose `Host` is not its public address. It ends with exit status 0 when all three run and the
//! server is ready, and else with 1 and a sentence that names the fix.
//!
//! **`setup-code`** checks that the database and the server run, and that the install is not
//! claimed, then makes a new setup code inside the running server, which cancels the open one,
//! and prints it as the install does.
//!
//! **`reset-admin`** checks that the database runs, and, when the server runs too, that the
//! install is claimed. It then makes a new reset code for the first org admin with the server's
//! `admin reset-admin`, in the one-off container `reset`, which logs nowhere, so that the code
//! reaches no log of Docker's. The new code cancels the open one. The command prints the address
//! and the code:
//!
//! ```text
//!
//! Open http://localhost:8081, and enter this code where the sign-in asks for a reset code:
//!
//!     7KQ4-M9TX    works once, and at most until 2026-11-30 12:00 UTC
//!
//! With it the first org admin makes a new passkey. That removes the admin's earlier passkeys and signs the admin out everywhere. Until the code is used, nothing changes.
//!
//! Any earlier reset code no longer works.
//! ```
//!
//! It needs no running server, so that an install whose host name changed can be reset: the
//! server refuses to start while a passkey names the old host, until a reset code is open. The
//! command then ends with the command that starts the server.

use std::path::Path;

use crate::checks::Ours;
use crate::cli::Failure;
use crate::layout::{COMPOSE, Layout, RECORD};
use crate::record::{self, Record};
use crate::start::{self, Containers};
use crate::system::{DOCKER_LIMIT, Ran, RunError, System};
use crate::terminal::Terminal;
use crate::{Quoted, on_one_line};

/// The `docker compose ps` format that [`status`] reads: the service, its state and its health.
const PS_FORMAT: &str = "{{.Service}}\t{{.State}}\t{{.Health}}";

/// The services that run, in the order `status` names them, with what a sentence calls each.
const SERVICES: [(&str, &str); 3] = [("database", "The database"), ("server", "The server"), ("front", "The front")];

/// The install in `folder`: its record and its containers, once the folder is its own.
fn install_in(system: &dyn System, folder: &Path) -> Result<(Record, Containers), Failure> {
    let layout = Layout::new(folder);
    let record = record::read(&layout.file(RECORD)).map_err(Failure::failed)?.ok_or_else(|| {
        Failure::failed(format!(
            "The folder {} holds no install (no install.toml); run observatory install first, or name the install's folder with --dir.",
            Quoted(folder)
        ))
    })?;
    if !layout.file(COMPOSE).is_file() {
        return Err(Failure::failed(format!(
            "The folder {} holds the record of an install but no compose.yaml; run the install command that made it again with --rewrite-files, which writes its files again and keeps its passwords.",
            Quoted(folder)
        )));
    }
    let containers = Containers::new(system, &layout, record.project.as_str())?;
    the_folder_is_its_own(system, &containers, folder)?;
    Ok((record, containers))
}

/// Checks that Docker holds no container of the install's project that another folder made.
fn the_folder_is_its_own(system: &dyn System, containers: &Containers, folder: &Path) -> Result<(), Failure> {
    let label = format!("label=com.docker.compose.project={}", containers.project());
    let listed = system.docker(&[
        "ps",
        "--all",
        "--filter",
        &label,
        "--format",
        "{{.Label \"com.docker.compose.project.working_dir\"}}",
    ]);
    let ran = match listed {
        Ok(ran) if ran.succeeded => ran,
        other => return Err(not_listed(containers, &other)),
    };
    let ours = Ours::new(containers.project(), folder);
    if let Some(other) = ran.stdout.lines().map(str::trim).find(|dir| !dir.is_empty() && !ours.made_here(dir)) {
        return Err(Failure::failed(format!(
            "The folder {} holds a copy of the record of the install {}, which runs from the folder {:?}; run the command there, with --dir {:?}.",
            Quoted(folder),
            containers.project(),
            on_one_line(other),
            on_one_line(other)
        )));
    }
    Ok(())
}

/// `observatory status`.
///
/// # Errors
///
/// Fails when the folder holds no install of its own, when Docker cannot list the containers, or
/// when a service does not run or the server is not ready.
pub fn status(system: &dyn System, terminal: &mut dyn Terminal, folder: &Path) -> Result<(), Failure> {
    let (record, containers) = install_in(system, folder)?;
    let lines = listed(system, &containers)?;
    terminal.say(&format!("Observatory at {}, from the folder {}:", on_one_line(&record.address), Quoted(folder)));
    let mut all_well = true;
    for (service, name) in SERVICES {
        let (line, well) = service_line(&lines, service, name);
        all_well &= well;
        terminal.say(&line);
    }
    if !all_well {
        return Err(not_running(&containers));
    }
    say_whether_claimed(system, terminal, &containers, &record)
}

/// The sentence for an install of which a part does not run or is not ready.
fn not_running(containers: &Containers) -> Failure {
    Failure::failed(format!(
        "Part of Observatory is not running or not ready; start it with {}, or see why with {}.",
        containers.compose_hint("up --detach --wait"),
        containers.compose_hint("logs")
    ))
}

/// The sentence for a list of the containers that Docker did not give. It says to run the
/// command with `sudo` only when the install belongs to root ([`Containers::sudo`]).
fn not_listed(containers: &Containers, outcome: &Result<Ran, RunError>) -> Failure {
    Failure::failed(format!(
        "Docker did not list the containers of this install ({}); check that docker info works{}.",
        match outcome {
            Ok(ran) => start::reason(ran),
            Err(error) => start::run_error(error),
        },
        if containers.sudo().is_empty() { "" } else { ", and run the command with sudo in front" }
    ))
}

/// What `docker compose ps` lists for the install, in [`PS_FORMAT`].
fn listed(system: &dyn System, containers: &Containers) -> Result<String, Failure> {
    match containers.compose(system, &["ps", "--all", "--format", PS_FORMAT], DOCKER_LIMIT) {
        Ok(ran) if ran.succeeded => Ok(ran.stdout),
        other => Err(not_listed(containers, &other)),
    }
}

/// The line of `status` for `service`, which a sentence calls `name`, and whether it is well.
fn service_line(lines: &str, service: &str, name: &str) -> (String, bool) {
    let found = lines.lines().find_map(|line| {
        let mut parts = line.split('\t');
        (parts.next()? == service).then(|| (parts.next().unwrap_or_default(), parts.next().unwrap_or_default()))
    });
    match found {
        Some(("running", "healthy")) if service == "server" => (format!("✓ {name} runs and is ready"), true),
        Some(("running", "healthy")) => (format!("✓ {name} runs and is healthy"), true),
        Some(("running", "")) if service == "front" => (format!("✓ {name} runs"), true),
        Some(("running", health)) => {
            let health = if health.is_empty() { "without a health check".to_owned() } else { on_one_line(health) };
            (format!("✗ {name} runs, but is {health}"), false)
        }
        Some((state, _)) => (format!("✗ {name} is not running ({})", on_one_line(state)), false),
        None => (format!("✗ {name} has no container"), false),
    }
}

/// The last line of `status`: whether the install is claimed, as the running server says.
fn say_whether_claimed(
    system: &dyn System,
    terminal: &mut dyn Terminal,
    containers: &Containers,
    record: &Record,
) -> Result<(), Failure> {
    match start::claimed(system, containers) {
        Ok(true) => terminal.say("✓ The install is claimed"),
        Ok(false) => terminal.say(&format!(
            "The install is not claimed yet: open {} and enter the setup code that the install printed; {} makes a new one.",
            on_one_line(&record.address),
            containers.tool_hint("setup-code")
        )),
        Err(reason) => {
            return Err(Failure::failed(format!(
                "The server runs, but did not say whether the install is claimed ({reason}); see why with {}.",
                containers.compose_hint("logs server")
            )));
        }
    }
    Ok(())
}

/// The sentence of `setup-code` after the claim. `reset_admin` is the command that resets the
/// first org admin, as a sentence names it.
fn claimed(reset_admin: &str) -> Failure {
    Failure::failed(format!(
        "The install is claimed already, so it needs no setup code: its first org admin's account exists. If that admin has lost the passkey, run {reset_admin} for a code that makes a new one."
    ))
}

/// `observatory setup-code`.
///
/// # Errors
///
/// Fails when the folder holds no install of its own, when the database or the server does not
/// run, when the install is claimed, or when the server makes no code.
pub fn setup_code(system: &dyn System, terminal: &mut dyn Terminal, folder: &Path) -> Result<(), Failure> {
    let (record, containers) = install_in(system, folder)?;
    let lines = listed(system, &containers)?;
    let again = containers.tool_hint("setup-code");
    let start_it = containers.compose_hint("up --detach --wait");
    if !service_line(&lines, "database", "").1 {
        return Err(Failure::failed(format!(
            "The database is not running or not healthy, so the server cannot make a setup code; start it with {start_it}, then run {again} again."
        )));
    }
    if !service_line(&lines, "server", "").1 {
        return Err(Failure::failed(format!(
            "Observatory's server is not running or not ready, so it cannot make a setup code; start it with {start_it}, then run {again} again."
        )));
    }
    match start::claimed(system, &containers) {
        Ok(false) => {}
        Ok(true) => return Err(claimed(&containers.tool_hint("reset-admin"))),
        Err(reason) => {
            return Err(Failure::failed(format!(
                "The server did not say whether the install is claimed ({reason}); see why with {}, then run {again} again.",
                containers.compose_hint("logs server")
            )));
        }
    }
    let code = start::make_code(system, &containers).map_err(|reason| {
        Failure::failed(format!(
            "The server made no setup code ({reason}); see why with {}, then run {again} again.",
            containers.compose_hint("logs server")
        ))
    })?;
    start::print_code(terminal, &on_one_line(&record.address), &code, system.now());
    terminal.say("");
    terminal.say("Any earlier setup code no longer works.");
    Ok(())
}

/// `observatory reset-admin`.
///
/// # Errors
///
/// Fails when the folder holds no install of its own, when the database does not run, when the
/// install is not claimed, or when the server's command makes no code.
pub fn reset_admin(system: &dyn System, terminal: &mut dyn Terminal, folder: &Path) -> Result<(), Failure> {
    let (record, containers) = install_in(system, folder)?;
    let lines = listed(system, &containers)?;
    let again = containers.tool_hint("reset-admin");
    let start_it = containers.compose_hint("up --detach --wait");
    if !service_line(&lines, "database", "").1 {
        return Err(Failure::failed(format!(
            "The database is not running or not healthy, so no reset code can be made; start it with {start_it}, then run {again} again."
        )));
    }
    // The server need not run. When it does, it says whether there is an admin to reset; when it
    // does not, the server's command says so itself.
    let server_runs = service_line(&lines, "server", "").1;
    if server_runs && start::claimed(system, &containers) == Ok(false) {
        return Err(not_claimed(&record, &containers));
    }
    let code = start::make_reset_code(system, &containers).map_err(|reason| {
        Failure::failed(format!("No reset code was made ({reason}); fix that, then run {again} again."))
    })?;
    start::print_reset_code(terminal, &on_one_line(&record.address), &code, system.now());
    terminal.say("");
    terminal.say("Any earlier reset code no longer works.");
    if !server_runs {
        terminal.say("");
        terminal.say(&format!(
            "Observatory's server is not running or not ready; start it with {start_it} before the code is entered."
        ));
    }
    Ok(())
}

/// The sentence of `reset-admin` for an install that is not claimed.
fn not_claimed(record: &Record, containers: &Containers) -> Failure {
    Failure::failed(format!(
        "The install is not claimed yet, so it has no first org admin to reset: open {} and enter the setup code that the install printed; {} makes a new one.",
        on_one_line(&record.address),
        containers.tool_hint("setup-code")
    ))
}

#[cfg(test)]
mod tests;
