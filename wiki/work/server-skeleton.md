---
title: "Server skeleton"
type: work-item
project: observatory
status: done
plan: "[[install-and-claim]]"
owner: Q
started: 2026-11-28
finished: 2026-11-29
refs:
  - crates/observatory-server/src/lib.rs
  - crates/observatory-server/src/cli.rs
  - crates/observatory-server/src/settings.rs
  - crates/observatory-server/src/http.rs
  - crates/observatory-server/src/error.rs
  - crates/observatory-server/src/logging.rs
  - crates/observatory-server/src/server.rs
  - crates/observatory-server/settings.example.toml
  - crates/observatory-server/tests/
  - Cargo.toml
  - Cargo.lock
  - scripts/check_suppressions.py
  - scripts/tests/test_check_suppressions.py
  - scripts/lint.sh
created: 2026-11-29
updated: 2026-12-02
sources:
  - https://docs.rs/axum/0.8.9/axum/
  - https://docs.rs/tower-http/0.7.1/tower_http/
  - https://docs.rs/tracing-subscriber/0.3.23/tracing_subscriber/
  - https://docs.rs/tracing-appender/0.2.5/tracing_appender/
related:
  - "[[install-and-claim]]"
  - "[[observatory-server]]"
  - "[[server-skeleton-choices]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[ci-paused-on-github]]"
  - "[[database-and-the-gate]]"
  - "[[back-end-gate]]"
  - "[[phase-2-leftovers]]"
tags:
  - server
  - rust
  - gate
  - phase-2
---

## What was done

The server now starts, reads its settings, answers two health addresses, gives every error one shape, writes its logs as JSON lines and stops cleanly. This carries out step A3 of the [[install-and-claim|phase 2 plan]]. The part is described in [[observatory-server]], and its design choices are in [[server-skeleton-choices]].

- **Start.** `observatory-server serve --config <file>` reads a TOML settings file. `observatory-server serve --local` runs on one machine with built-in settings; `--port` chooses the port.
- **Health.** `/healthz` says the program runs. `/readyz` says it can do its work.
- **Errors.** Every error answer holds a code and the request's id, and no sentence. The app will own the sentences.
- **Request id.** The server makes one for every request. It is in a header of the answer, in the error body and in every log line of the request. An id sent by the caller is dropped.
- **Logs.** One JSON object per line. The path of a request is logged, never a query string, a header or a body.
- **Stopping.** On SIGTERM or Ctrl-C the server takes no new connections, lets open requests finish for at most 8 seconds, and ends with status 0.
- **Failures.** Each is one plain sentence that names the fix, with an exit status that tells a wrong command or settings file (2) from anything else (1).

The step also repaired the gate: its check for lint suppressions wrongly failed on an attribute that the code formatter wraps over several lines.

## Changes

Not committed when this page was written; the commit that adds this page carries all of them.

| File | Change |
| --- | --- |
| `crates/observatory-server/src/` | `cli.rs`, `settings.rs`, `http.rs`, `error.rs`, `logging.rs` and `server.rs` are new. `lib.rs` and `main.rs` changed; `main.rs` is nine lines |
| `crates/observatory-server/tests/` | New: tests of the routes, the settings, serving and stopping, and the built program |
| `crates/observatory-server/settings.example.toml` | New. The example settings file; a test loads it |
| `Cargo.toml`, `Cargo.lock` | The first third-party crates, declared once in `[workspace.dependencies]`: 11 direct ones, 86 packages in all |
| `scripts/check_suppressions.py`, `scripts/tests/test_check_suppressions.py` | New. The gate's suppression check and its 41 tests |
| `scripts/lint.sh` | The suppression step calls the script |
| `README.md`, `CLAUDE.md`, `.github/workflows/rust.yml` | The new commands and conventions; one comment |

## Verification

- **The plan's check.** "`cargo run -p observatory-server -- serve --local` answers `/healthz`; a test proves an unknown path returns the error shape." Both were run by hand, and both are tests: one starts the built program with `serve --local --port 0` and asks `/healthz` over a real connection.
- **The gate.** `./scripts/lint.sh` ends with "The gate passed.": 142 tests of the server, 41 of the suppression check and 52 of the licence check. The server's tests ran ten times in a row without a failure.
- **Licences and advisories.** No crate is rejected and none needs MPL-2.0. `cargo-deny --locked --workspace check advisories` passes; it was run by hand because CI is paused ([[ci-paused-on-github]]).
- **Research first.** A trial program proved the web library's current behaviour under this repository's lint rules before the server was written.
- **An attack on the server.** A separate testing agent checked each of the ten design choices against the built program and tried to break it. It found nine defects in two rounds, all now fixed and covered by tests. The first six:
  1. With nobody reading its log lines, the server stopped answering after about 250 requests and could not be stopped. Log lines are now written by one thread of their own, and are dropped when the reader does not keep up.
  2. The reason given for the 8-second limit was wrong for Docker Desktop, which killed the container after about 3 seconds. The documentation now states what the container file must set.
  3. A settings file with a list in the place of a table was accepted, and a stray value passed unnoticed.
  4. Four characters in a request's path could break a log line in two.
  5. A named pipe as the settings file made the start wait for ever.
  6. An address without quotes in the settings file gave a message nobody could act on.
- **The second round** attacked the fixes and the new log queue. With nobody reading the logs, 100,000 requests were answered, memory stayed flat, and a stop signal ended the program with status 0 after one second. It found three more defects, all of low weight:
  1. With too few open files allowed, the start ended on a program fault with no sentence.
  2. When standard output was a pipe that does not wait, two log lines could merge into one that is not JSON.
  3. A date in the place of a table gave a sentence with a name from inside the TOML reader.
- **By hand, after the last fix.** `serve --local --port 0` answered `/healthz` and `/readyz`, an unknown path with a query string got 404 with the error shape, the caller's own request id was dropped, the log held the path without the query string, and SIGTERM ended the program cleanly.
- **Linux.** The tests pass in an `ubuntu:24.04` container, as a normal user and as root, and the program was driven by hand there.

## Deviations from the plan

- **No dependency for non-blocking logs.** The usual crate for it prints at the stop when its queue is full, which would hang on a stalled reader. The server has a small log queue of its own, with tests.
- **More than the step names.** A request id that ignores the caller's, a 30-second limit on a request, a clean stop with a time limit, and program faults as log lines. Each is part of what later steps rely on.
- **The gate's suppression check** was moved into a script with tests. It was not part of the step; the step's own code met the fault.
- **Checks at the start.** The program checks that it may open 16 files, and gives the system 10 seconds to grant its threads. Both turn a start that would end on a program fault, or hang, into one sentence.

## Follow-ups

- [[server-skeleton-choices]] stayed proposed at first, by Q's choice of 2026-11-29. Q accepted all ten later the same day, with corrections to choices 1 and 6.
- Step B2: the container file must give the server at least 10 seconds to stop. Done by step B2 ([[observatory-cli]]); noted here on 2026-12-02.
- Step A4 adds the database to `/readyz` and to the settings file. Not done in A4 (2026-11-29, [[database-and-the-gate]]): step C1 adds the database's settings, and step C2 the pool and the check of `/readyz`.
- Found in A4 on 2026-11-29: `sqlx` turns on the `log` feature of `tracing`, which pushed `write_error_body` and `serve` over the limit for a stack frame. Their log lines moved into small functions of their own, behaviour unchanged. An x86-64 container on Q's Mac runs under an emulator, and two tests of `tests/binary.rs` fail there for reasons of the emulator; the helper `healthz_on` now tries an interrupted read again.
- Known limits are listed in [[observatory-server]]. Two are worth a look when the product is under load or its start is scripted: the cost of writing each request's log line before the request ends, and a stop signal in the first 2 milliseconds.
- A date as the value of `listen` still gives a sentence that says "map". Nothing else is known to be open. Fixed on 2026-12-02 ([[phase-2-leftovers]]): the sentence says "date or time" (`a_map_in_the_words_of_the_file` in `src/settings.rs`, with two tests).
