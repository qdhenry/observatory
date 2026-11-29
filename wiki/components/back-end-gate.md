---
title: "The back-end gate: scripts/lint.sh"
type: component
project: observatory
status: active
paths:
  - scripts/lint.sh
  - scripts/with-test-database.sh
  - scripts/with-test-database.py
  - scripts/check_suppressions.py
  - scripts/check_licences.py
  - scripts/tests/
  - scripts/gate-in-linux.sh
  - .github/workflows/rust.yml
owner: Q
created: 2026-11-29
updated: 2026-11-29
sources:
  - scripts/lint.sh
  - scripts/with-test-database.sh
  - scripts/with-test-database.py
  - scripts/tests/test_with_test_database.py
  - scripts/gate-in-linux.sh
  - README.md
  - CLAUDE.md
related:
  - "[[database]]"
  - "[[database-and-the-gate]]"
  - "[[database-choices]]"
  - "[[observatory-server]]"
  - "[[licence-check-in-the-gate]]"
  - "[[server-skeleton]]"
  - "[[install-and-claim-decisions]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[ci-paused-on-github]]"
  - "[[install-and-claim]]"
tags:
  - gate
  - ci
  - database
  - phase-2
---

## Purpose

`scripts/lint.sh` is the check that must pass before every commit. CI runs the same file when CI is on; it is paused since 2026-11-28 ([[ci-paused-on-github]]). This page says what the gate runs, in which order, what it needs, and how its database step works.

The gate gained its licence step in step A1 ([[licence-check-in-the-gate]]), its suppression script in A3 ([[server-skeleton]]), and its database step in A4 ([[database-and-the-gate]]).

## Responsibilities

The steps, in the order the gate runs them. The first that fails ends the gate. The last line is "The gate passed."

| # | Step | What runs |
| --- | --- | --- |
| 1 | Docker is running | `scripts/with-test-database.sh --gate --check`: Docker answers; the PostgreSQL image is downloaded the first time; stopped test databases that killed runs left behind are removed |
| 2 | Every crate root forbids unsafe code | Each `lib.rs`, `main.rs` and `src/bin/*.rs` has `#![forbid(unsafe_code)]` |
| 3 | Every crate inherits the workspace lints | Each crate's manifest has `[lints] workspace = true` |
| 4 | No suppression without a reason, and no `#[allow]` | `scripts/check_suppressions.py`, then its self-test (41 tests) |
| 5 | Licences | `cargo-deny` at exactly 0.22.2, `scripts/check_licences.py`, then its self-test (52 tests) |
| 6 | Clippy | All targets and all features, warnings as errors |
| 7 | Format | `cargo fmt --all -- --check` |
| 8 | Docs | `cargo doc` with private items and all features, warnings as errors |
| 9 | Tests | The self-test of the database script (43 tests), then `scripts/with-test-database.sh --gate cargo test --locked --workspace --all-features` |

Each `cargo` step uses `--locked`, so it fails when `Cargo.lock` is out of date. The Python scripts run with `python3 -I`.

The gate does not check security advisories, because that needs the network: `cargo-deny --locked --workspace check advisories` runs by hand while CI is paused. The check that the generated TypeScript types are current comes in step F1.

## Interfaces

### Commands

| Command | What it does |
| --- | --- |
| `./scripts/lint.sh` | The whole gate |
| `./scripts/with-test-database.sh cargo test` | The tests alone, beside a throwaway PostgreSQL 19. Plain `cargo test` has no database, and every database test fails with a sentence that names this script |
| `./scripts/with-test-database.sh --check` | Checks that Docker answers, removes old stopped test databases, and downloads the image when it is missing |
| `--gate` before either | Changes only the sentences, so that they say to run the gate again |
| `./scripts/gate-in-linux.sh` | Runs the steps of the CI workflow in an `ubuntu:24.04` container of this machine's processor type. It is the Linux check while CI is paused. It keeps the toolchain and the Linux build in the Docker volume `observatory-linux-gate`, so a later run is quick; remove the volume to start from nothing. On a processor type other than x86-64 it builds the pinned `cargo-deny` with cargo, because the workflow's install script has a ready-made build for x86-64 only |

### What the command gets

| Variable | Value |
| --- | --- |
| `OBSERVATORY_TEST_DATABASE_URL` | `postgres://postgres:<password>@<host>:<port>/postgres`: the superuser of the throwaway server, in its database `postgres` |
| `OBSERVATORY_TEST_DATABASE_CONTAINER` | The container's name, for a look with `docker exec` |

### Exit status of the database script

| Status | Meaning |
| --- | --- |
| The command's own | The command ran |
| 125 | The script itself failed: Docker, the server, a missing `python3` or helper, a wrong call |
| 126 | The command cannot be run |
| 127 | There is no such command. The script says so before a server starts |
| The signal's own | The script was stopped by SIGINT, SIGTERM, SIGHUP or SIGQUIT, and ends by that signal |

### What it says when Docker fails

| Fault | Sentence |
| --- | --- |
| Docker cannot reach its daemon | "Start Docker, then run the gate again." |
| Docker refuses the user, on a machine | Give the user access to Docker (on Linux, the group `docker`), then run the gate again |
| Docker refuses the user, inside a container | The socket belongs to root, so run the gate again as root |
| No `docker` command on the `PATH` | Install Docker, start it, then run the gate again |
| The image does not download | Check the network connection, then run the gate again |
| Anything else | Quotes the first line of Docker's own message |

Outside the gate, "the gate" reads "the command".

### How the server runs

- The image is `postgres:19.0-trixie`, pinned by the digest of its list for all platforms, in one line of `scripts/with-test-database.sh`. The first download is about 170 MB.
- The data is in memory. No volume is made.
- The port is open to 127.0.0.1 only, and Docker chooses it. Each container has a random name and the label `observatory.test-database=true`, so runs at the same time do not collide.
- The password is new on every run. The script hands it to the container through a pipe into a file in memory, and removes the file once PostgreSQL answers. It is never printed, never on a command line, never in Docker's stored settings and never on a disk. Every connection over the network needs it.
- The server counts as ready when it listens on all addresses. Then the script tries 127.0.0.1 and the published port, then the container's own address and port 5432, and takes the first where PostgreSQL answers. The second serves a gate that runs inside a container.

### How it cleans up

- When the command ends or fails, the script removes the server.
- On Ctrl-C, Ctrl-\, SIGTERM and SIGHUP, it signals the command and every process below it, waits at most 10 seconds, kills what is left, removes the server, and ends by the same signal.
- When the script dies without a chance to clean up, as on SIGKILL, the container's input ends and PostgreSQL stops. The stopped container stays until a later run removes it, once it is older than two minutes. By hand, while no run is going on: `docker rm --force --volumes $(docker ps --all --quiet --filter label=observatory.test-database=true)`.

### Inside a container

Give the container Docker's socket (`--volume /var/run/docker.sock:/var/run/docker.sock`) and the `docker.io` package, start it on Docker's default network (no `--network`), and run the gate in it as root, because the socket belongs to root there. `scripts/gate-in-linux.sh` does all of this.

## Depends on

| Need | Why |
| --- | --- |
| rustup | `rust-toolchain.toml` pins the compiler, clippy and rustfmt |
| `cargo-deny` 0.22.2, on the `PATH` | The licence step. Any other version fails |
| Python 3.11 or newer, as `python3` | The suppression check, the licence check, the self-tests, and the helper of the database script |
| Docker, running | The database tests. On a Mac, Docker Desktop |
| bash 3.2 or newer | macOS has 3.2 |

The CI workflow `.github/workflows/rust.yml` installs `cargo-deny` and runs the gate. GitHub's runner has Docker running, so the database step needs no step of its own there.

## Key decisions

- [[install-and-claim-decisions]]: decision 4, the gate starts a PostgreSQL in Docker; decision 5, the licence check.
- [[install-and-claim-technical-choices]]: choice 15, `cargo-deny` in the gate.
- [[database-choices]]: group 7, the database script. Proposed.
- [[ci-paused-on-github]]: the gate on the developer's machine is the check while CI is paused.

## Known issues

- Three kinds of Docker call have no time limit: the first `docker version`, the image's look-up and download, and the removal of old stopped containers. A Docker that stops answering there holds the gate.
- A run killed by SIGKILL leaves a stopped container for at least two minutes.
- The database script needs `python3` beside bash.
- Inside a container, the script finds the server only when that container is on Docker's default network.
- The gate in its present form has never run on GitHub's own runner; CI is paused. The run in an `ubuntu:24.04` container stands in for it.
- On Q's Mac that container is Linux for arm64, not x86-64 like GitHub's runner. An x86-64 container there runs under an emulator, and two tests of the server program in `tests/binary.rs` fail under it for reasons of the emulator. So x86-64 is proven only by the first run on GitHub's runner after CI returns (found on 2026-11-29, [[database-and-the-gate]]).
