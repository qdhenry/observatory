---
title: "Database and the gate"
type: work-item
project: observatory
status: done
plan: "[[install-and-claim]]"
owner: Q
started: 2026-11-29
finished: 2026-11-29
refs:
  - crates/observatory-server/migrations/0001_install_and_claim.sql
  - crates/observatory-server/src/db.rs
  - crates/observatory-server/src/db/scram.rs
  - crates/observatory-server/src/lib.rs
  - crates/observatory-server/src/http.rs
  - crates/observatory-server/src/server.rs
  - crates/observatory-server/tests/database/
  - crates/observatory-server/tests/binary.rs
  - crates/observatory-server/Cargo.toml
  - Cargo.toml
  - Cargo.lock
  - scripts/with-test-database.sh
  - scripts/with-test-database.py
  - scripts/tests/test_with_test_database.py
  - scripts/lint.sh
  - scripts/gate-in-linux.sh
  - .github/workflows/rust.yml
  - README.md
  - CLAUDE.md
created: 2026-11-29
updated: 2026-11-29
sources:
  - crates/observatory-server/migrations/0001_install_and_claim.sql
  - crates/observatory-server/src/db.rs
  - crates/observatory-server/tests/database/
  - scripts/with-test-database.sh
  - scripts/tests/test_with_test_database.py
  - https://docs.rs/sqlx/0.9.1/sqlx/
  - https://www.rfc-editor.org/rfc/rfc5802
  - https://www.rfc-editor.org/rfc/rfc7677
related:
  - "[[install-and-claim]]"
  - "[[database]]"
  - "[[back-end-gate]]"
  - "[[database-choices]]"
  - "[[observatory-server]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[install-and-claim-decisions]]"
  - "[[server-skeleton-choices]]"
  - "[[server-skeleton]]"
  - "[[ci-paused-on-github]]"
  - "[[licence-check-in-the-gate]]"
  - "[[security-advisories-ci-job]]"
  - "[[onboarding-flow]]"
  - "[[spec-q16-one-organisation-per-install]]"
  - "[[audit-record-where-it-came-from]]"
  - "[[where-the-reset-code-is-stored]]"
  - "[[where-the-passkey-ceremony-state-lives]]"
  - "[[where-sign-in-wrong-tries-are-counted]]"
  - "[[audit-log]]"
  - "[[app-shell]]"
  - "[[host-tool]]"
  - "[[setup-codes-and-claim]]"
  - "[[install-proven-on-x86-64]]"
tags:
  - database
  - gate
  - rust
  - phase-2
---

## What was done

The server crate has its database, and the gate runs the database tests against a throwaway PostgreSQL 19 in Docker. This carries out step A4 of the [[install-and-claim|phase 2 plan]], and decision 4 of [[install-and-claim-decisions]]. The tables, rights and roles are described in [[database]], and the gate in [[back-end-gate]]. The design choices are proposed in [[database-choices]].

**The database.**

- **The first migration** makes the twelve tables that the plan names: organisation, person, account, passkey, role grant, setup code, claim ticket, session, recovery code, setup step, setting and audit event.
- **Two roles.** `observatory_owner` owns everything and runs the migrations. `observatory_app` is the server's, and may only do what each table grants it, column by column. A test compares every right it holds with one written list.
- **The database keeps its own rules.** It writes every time and every expiry itself: 24 hours for a setup code, 30 minutes for a claim ticket, 168 hours for a session. Three triggers write the time of each mark, keep a used or cancelled setup code closed, let wrong tries rise by exactly one, keep a used recovery code used, and refuse the use of a session that has ended, also after 12 hours without use. Unique indexes allow one organisation, one open code, one used code ever, one emergency account, one grant by the claim and one row of settings.
- **The `db` module** of the server crate prepares the roles and the database as a superuser, runs the migrations as the owner, and opens the server's pool as the application. It sends PostgreSQL a SCRAM-SHA-256 verifier made in Rust, never a password.

**The gate.**

- **`scripts/with-test-database.sh COMMAND`** starts PostgreSQL 19 in Docker, runs the command with the server's address in `OBSERVATORY_TEST_DATABASE_URL`, and removes the server afterwards: after success, a failure or a signal. A Python helper beside it does what bash 3.2 cannot do well.
- **`scripts/lint.sh`** checks Docker as its first step, and downloads the image there the first time. Its test step runs the script's self-test, then `cargo test` through the script.

Q made two decisions on 2026-11-29 during the step:

- The test code may drop its own test databases. Q was asked because a safety guard on Q's machine refuses a typed `DROP DATABASE`.
- The step's choices are recorded as proposed, and Q reviews them before step D.

## Changes

Not committed when this page was written; the commit that adds this page carries all of them.

| File | Change |
| --- | --- |
| `crates/observatory-server/migrations/0001_install_and_claim.sql` | New. The twelve tables, the type `plain_name`, three triggers and the grants |
| `crates/observatory-server/src/db.rs`, `src/db/scram.rs` | New. The `db` module and the password verifier, with 10 unit tests |
| `crates/observatory-server/tests/database/` | New. 72 database tests in one program of six files |
| `crates/observatory-server/src/lib.rs` | Names the module |
| `crates/observatory-server/src/http.rs`, `src/server.rs` | Four log lines moved into small functions of their own. Behaviour unchanged; see Deviations |
| `Cargo.toml`, `crates/observatory-server/Cargo.toml`, `Cargo.lock` | `sqlx` 0.9.1 and `base64`, `getrandom`, `hmac`, `sha2`. 100 new packages |
| `scripts/with-test-database.sh`, `scripts/with-test-database.py` | New. The database step and its helper |
| `scripts/tests/test_with_test_database.py` | New. 43 tests |
| `scripts/lint.sh` | Docker first; the tests through the script |
| `scripts/gate-in-linux.sh` | New, and not in the plan. Runs the steps of `.github/workflows/rust.yml` in an `ubuntu:24.04` container of the machine's own processor type, with Docker's socket, as root, on Docker's default network. It keeps the toolchain and the Linux build in the Docker volume `observatory-linux-gate`. On a processor type other than x86-64 it builds the pinned `cargo-deny` with cargo, because `scripts/ci-install-cargo-deny.sh` installs a ready-made build for x86-64 only |
| `crates/observatory-server/tests/binary.rs` | The helper `healthz_on` tries a read again when a signal cut it short |
| `.github/workflows/rust.yml` | Two comments |
| `README.md`, `CLAUDE.md` | Docker as a need, the test command, the clean-up command, and how to run the gate in a container |

## Verification

- **The plan's check: every table has a test that writes and reads it.** Each of the twelve tables has one, named after the table, such as `organisation_keeps_a_row_written_by_the_application`. Each writes as the application role and reads the row back; for `setting`, whose one row the migration makes, the test changes that row. The 72 database tests also cover every rule, trigger and right.
- **The plan's check: CI passes on the Ubuntu runner. Met on Linux for arm64 only; x86-64 is not proven.** CI is paused ([[ci-paused-on-github]]), so the stand-in is the full gate in an `ubuntu:24.04` container. On 2026-11-29 it passed there, on Linux for arm64, the processor type of Q's Mac, run with `scripts/gate-in-linux.sh`:

  | Tests | Count |
  | --- | --- |
  | Self-tests: suppressions, licences, the database script | 41, 52, 43 |
  | Server crate: unit tests | 61 |
  | Server crate: `binary`, `database`, `http` | 23, 72, 27 |
  | Server crate: `panic`, `panic_process`, `serve`, `settings` | 1, 4, 9, 27 |

  GitHub's runner is x86-64. The first run on it after CI returns is still owed.
- **Why not x86-64.** On Q's Mac, which has Apple silicon, an x86-64 container runs under an emulator. Two older tests of the server program, from step A3 in `tests/binary.rs`, failed there for reasons of the emulator:
  - `a_start_with_too_few_open_files_is_status_1_and_a_sentence_whatever_the_limit`: the emulator needs open files of its own, and died by a signal.
  - `many_open_connections_do_not_hold_the_stop_back`: a read was cut short ("Interrupted system call").

  Every test of this step that ran under the emulator passed: the 43 self-tests of the script and the 61 unit tests. The database tests did not run in that attempt. The test helper `healthz_on` in `tests/binary.rs` now tries a read again when a signal cut it short. Earlier runs of the gate in an x86-64 container passed, for step A1 at commit `32b564f`.
- **The gate on Q's Mac.** `./scripts/lint.sh` passed on 2026-11-29 with everything in, and again after the last change. The server crate has 61 unit tests (10 of them new), 72 database tests and 91 other integration tests. The self-tests have 41 (suppressions), 52 (licences) and 43 (the database script).
- **On the way.** Two earlier runs in the container failed for reasons of the command that started the container, not of the code: it lacked the step that installs the toolchain, and a download ran out of time.
- **Licences and advisories.** The licence check passes. No new crate is under MPL-2.0, and no licence joined the list. `cargo-deny --locked --workspace check advisories` gave "advisories ok" on 2026-11-29, run by hand because CI is paused.
- **Nothing is left behind.** After a full run, no test database is left on the server. Before the tests dropped their databases, a full run left 74 of them, and the server used 1.09 GiB of memory; with the drop it used 233 MiB.
- **The self-test proves the gate's fixes.** Each fix to the script was undone again in a copy, one at a time: 23 faults, and the self-test failed on each.

### How it was built and reviewed

Two agents built the two halves at the same time, to a fixed contract: `OBSERVATORY_TEST_DATABASE_URL` holds the URL of a superuser on a throwaway PostgreSQL 19, and a database test fails, and does not skip, when the variable is missing. Two more agents then reviewed each half on its own. Each review found nine defects. All eighteen are fixed, each with a test that fails without the fix, and the reviews' smaller hardening points are in too.

The review of the database found:

1. The test of the rights was not exact: it checked a sample.
2. The application role could choose its own times and undo marks.
3. A schema `public` of the old kind only warned.
4. The test of the verifier could not fail.
5. `interval '7 days'` depended on the session's time zone.
6. The lock of the preparation was weaker than documented.
7. Two sampling settings of PostgreSQL logged the statements that make the roles.
8. A membership of a role and a role's settings were not set right again.
9. A comment named a module wrongly.

The review of the gate's script found:

1. Ctrl-\ under the bash of macOS (3.2) left the container behind.
2. A signal to the script alone left the command's grandchildren running.
3. Every Docker error said "Start Docker".
4. The first download of the image was hidden inside the self-test.
5. Two paths ended with status 1 instead of 125.
6. A stray space in a sentence.
7. The instructions for a run inside a container lacked two conditions.
8. Two comments were false.
9. The self-test told the person to rerun the wrong command.

## Deviations from the plan

- **The database step is a script of its own.** The plan says `scripts/lint.sh` starts and stops the server. It calls `scripts/with-test-database.sh`, which also runs the tests alone: `./scripts/with-test-database.sh cargo test`. Plain `cargo test` now fails the database tests, with a sentence that names the script. Decision 4 of [[install-and-claim-decisions]] weighed "a second script for database tests" and turned it down as two commands to remember; the gate is still one command. [[database-choices]] asks Q to weigh this (choice 49).
- **Docker is checked first, not at the test step**, so the gate says so before the minutes that clippy takes.
- **"Start Docker, then run the gate again."** comes only when Docker cannot reach its daemon. Every other fault gets its own sentence, because the review found that one sentence for every fault misleads.
- **The server does not use the database yet.** The settings file, `serve` and `/readyz` do not know it. Choice 6 of [[server-skeleton-choices]] said `/readyz` reports the database from step A4; that moves to step C2, and the database's settings to step C1.
- **More than the step names.** The preparation of the roles and the database, the server's pool, the password verifier, three of the triggers, the exact test of the rights, and the database's locale. The plan's step A5 still adds the audit log's trigger.
- **Existing code changed.** `sqlx` turns on the `log` feature of `tracing`. With it, each log line also builds a record on the stack of the function that writes it, which pushed two functions, `write_error_body` in `http.rs` and `serve` in `server.rs`, over the gate's limit of 4 KiB for a stack frame. Their log lines moved into small functions of their own.
- **The Linux check ran on arm64, not x86-64.** CI is paused, and an x86-64 container on Q's Mac runs under an emulator that two older tests cannot pass. So "CI passes on the Ubuntu runner" is met on Linux for arm64 in a container only.
- **A script for the Linux run.** `scripts/gate-in-linux.sh` is not in the plan. It runs the workflow's steps in a container, so that the Linux check is one command while CI is paused.
- **An older test helper changed.** `healthz_on` in `tests/binary.rs` tries an interrupted read again, which the emulator showed.

## Follow-ups

- **Owed: the first run on GitHub's x86-64 runner after CI returns.** Until then x86-64 is not proven for this step. See [[ci-paused-on-github]].

- Q reviews [[database-choices]] before step D starts, one group per sitting.
- Q is asked separately about two choices of [[server-skeleton-choices]]: choice 1, "nothing is read from environment variables", meets `sqlx`'s reading of `PG*` variables; choice 6 moves its database check to step C2.
- Open questions this step left: [[spec-q16-one-organisation-per-install]] (the schema holds one organisation, the spec's default), [[audit-record-where-it-came-from]] (A5), [[where-the-reset-code-is-stored]] (D4), [[where-the-passkey-ceremony-state-lives]] (D1, D2, D4), [[where-sign-in-wrong-tries-are-counted]] (D2).
- The plan holds a note at each later step that this one shapes: A5, B2, B3, C1, C2, D1, D2, D3, D4 and G1.
- Step A5 built the audit log's trigger on 2026-11-29: [[audit-log]]. It changed or completed choices 4, 5, 15, 17, 28 and 40 of [[database-choices]], each with a dated row there. Its migration 3 makes this step's three triggers fire ALWAYS, so a superuser's `session_replication_role = replica` no longer turns their rules off.
- Known limits of the script are listed in [[back-end-gate]]: three kinds of Docker call have no time limit, and a run killed by SIGKILL leaves a stopped container until a later run removes it.
