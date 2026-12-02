---
title: "Setup codes and the claim routes"
type: work-item
project: observatory
status: done
plan: "[[install-and-claim]]"
owner: Q
started: 2026-11-29
finished: 2026-11-29
refs:
  - 833392d
  - be48192
  - 9d9cd73
  - 4c0274c
  - 02859c2
  - e14c633
  - crates/observatory-server/src/setup.rs
  - crates/observatory-server/src/setup/code.rs
  - crates/observatory-server/src/setup/ticket.rs
  - crates/observatory-server/src/api.rs
  - crates/observatory-server/src/http.rs
  - crates/observatory-server/src/http/setup.rs
  - crates/observatory-server/src/cli.rs
  - crates/observatory-server/src/cli/admin.rs
  - crates/observatory-server/src/settings.rs
  - crates/observatory-server/src/error.rs
  - crates/observatory-server/src/db.rs
  - crates/observatory-server/src/files.rs
  - crates/observatory-server/src/audit.rs
  - crates/observatory-server/src/server.rs
  - crates/observatory-server/src/lib.rs
  - crates/observatory-server/migrations/0004_versions_for_the_server.sql
  - crates/observatory-server/settings.example.toml
  - crates/observatory-server/tests/database/claim.rs
  - crates/observatory-server/tests/database/program.rs
  - Cargo.toml
created: 2026-11-29
updated: 2026-11-29
sources:
  - crates/observatory-server/src/setup.rs
  - crates/observatory-server/src/setup/code.rs
  - crates/observatory-server/src/setup/ticket.rs
  - crates/observatory-server/src/api.rs
  - crates/observatory-server/src/http.rs
  - crates/observatory-server/src/cli.rs
  - crates/observatory-server/src/settings.rs
  - crates/observatory-server/src/error.rs
  - crates/observatory-server/src/db.rs
  - crates/observatory-server/src/files.rs
  - crates/observatory-server/migrations/0004_versions_for_the_server.sql
  - crates/observatory-server/tests/database/claim.rs
  - crates/observatory-server/tests/database/program.rs
  - Cargo.toml
  - git log f996dc2..e14c633
related:
  - "[[setup-code-screen]]"
  - "[[first-account-with-a-passkey]]"
  - "[[install-and-claim]]"
  - "[[claim-choices]]"
  - "[[observatory-server]]"
  - "[[database]]"
  - "[[setup-code-wrong-try-limit]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[server-skeleton-choices]]"
  - "[[audit-log]]"
  - "[[audit-log-choices]]"
  - "[[host-tool]]"
  - "[[app-shell]]"
  - "[[back-end-gate]]"
  - "[[claim-tickets-are-never-removed]]"
  - "[[ci-paused-on-github]]"
  - "[[onboarding-flow]]"
  - "[[setup-state]]"
  - "[[reset-of-the-first-org-admin]]"
tags:
  - server
  - setup
  - rust
  - phase-2
---

## What was done

The server makes, checks and cancels setup codes, and gives a claim ticket for a correct code. This carries out steps C1 and C2 of the [[install-and-claim|phase 2 plan]]. The server is described in [[observatory-server]], and the database's part in [[database]]. The design choices are in [[claim-choices]]: proposed, apart from Q's decision of 2026-11-29 ([[setup-code-wrong-try-limit]]).

**Step C1: the setup code** (`src/setup.rs`, `src/setup/code.rs`).

| Part | What was built |
| --- | --- |
| The code | 8 symbols of Crockford's Base32 (the digits and the capitals without `I`, `L`, `O` and `U`), 40 bits from the system's random source. Shown as `XXXX-XXXX` |
| What a person types | Spaces, tabs, hyphens and dashes are dropped. Small letters count as capitals. `O` reads as `0`, and `I` and `L` as `1`. Anything else is not a code, and is refused before any code is looked at |
| The hash | Argon2id, version 19, 19,456 KiB of memory, 2 passes, 1 lane, 32 bytes, with a salt of 16 random bytes. A stored hash with other parameters is not checked at all |
| Its life | The database gives it 24 hours. The 30th wrong try cancels it, with the reason `too_many_wrong_tries`, and that try's event is flagged. No limit of wrong tries in a period: Q dropped it ([[setup-code-wrong-try-limit]]) |
| One check at a time | A try waits for the server's one turn for at most 10 seconds, then answers `busy`. Inside its transaction it waits for the code's lock for at most 5 seconds, then answers `busy` too |
| A try runs to its end | Once a try has its turn, it runs in a task of its own until its transaction ends. A client that leaves, the request's 30 seconds and the server's stop do not cut it short. So every try whose hash is checked is counted |
| `admin setup-code` | Cancels the open code with the reason `replaced`, makes a new one, records `setup_code.made`, and prints the code alone. Refuses once the install is claimed, with a sentence that names `observatory reset-admin` |
| `admin prepare`, `admin migrate` | Make the database as PostgreSQL's superuser, then migrate it as the owner. Each password comes from a file named on the command line |

**Step C2: the claim routes** (`src/api.rs`, `src/http.rs`, `src/http/setup.rs`, `src/setup/ticket.rs`).

| Part | What was built |
| --- | --- |
| `serve` | Opens a pool of 10 connections as the application role, made only when needed. It starts while the database cannot be reached |
| `GET /api/v1/status` | `{"claimed":false}` or `{"claimed":true}` |
| `POST /api/v1/setup/claim` | Takes `{"code":"..."}`. A correct code answers `{"ticket_expires_in_seconds":1800}` and sets the claim ticket's cookie. The code is not used up. A second correct code gives a ticket of its own |
| The claim ticket | 32 random bytes. The browser holds them in an HttpOnly cookie, `SameSite=Strict`, named `__Host-observatory-claim` on https and `observatory-claim` on http. The database holds only their SHA-256 digest, and gives the ticket 30 minutes |
| `/readyz` | Ready only with a database that answers within 5 seconds, whose migrations are exactly the program's, and whose audit table is as migrated |
| The address checks | A request of the API must name `public_address` in `Host` (else `wrong_host`, 421). One that may change something and has an `Origin` must name it there too (else `wrong_origin`, 403) |
| Settings | `[server] public_address` and the table `[database]` with `host`, `port`, `name` and `password_file` |
| `serve --local` | Has no database. `/healthz` answers 200, `/readyz` 503, and every route of the API `not_ready` |
| Error codes | 13 in all, 7 of them new. One list, `error::ERRORS`, pairs each code with its status |
| Audit actions | Two new: `claim_ticket.issued` and `setup_code.made` |
| Migration 4 | `0004_versions_for_the_server.sql` lets the application role read the column `version` of sqlx's record of the migrations, and nothing else of it |

**Secrets.** No code and no token reaches a log or the audit log. A token reaches the database only as its digest, as a bound value. Settings sentences never show a value that holds `@`, or the value of `password_file`. Password files and the settings file are opened without waiting, and the opened file is checked. Codes, tokens and passwords are wiped from memory when they are dropped (`zeroize`).

## Changes

Committed on the branch `integrate-b-c-f1`: `833392d` (the first build), `be48192` (the review's fixes), `9d9cd73` (Q's decision: no limit in a period), then the merges `4c0274c`, `02859c2` and `e14c633`.

| File | Change |
| --- | --- |
| `src/setup.rs` | New. The try of a code, its order and its turns; `replace_code` for `admin setup-code` |
| `src/setup/code.rs` | New. The code, how typed text is read, the hash and its parameters |
| `src/setup/ticket.rs` | New. The ticket, its token and its cookie; `find_valid` for step E1, `lock_the_code_of` for step D1 |
| `src/api.rs` | New. The JSON types `Status`, `ClaimRequest` and `ClaimAnswer`, each with the one derive line for TypeScript |
| `src/http.rs`, `src/http/setup.rs` | The two routes, the address checks, the body limit (1024 bytes of JSON), `/readyz` with the database, and the log line for a fault |
| `src/cli.rs`, `src/cli/admin.rs` | The three admin commands, their exit statuses and their sentences |
| `src/settings.rs` | `public_address` and `[database]`. A refused value that could hold a secret is not shown |
| `src/error.rs` | Seven new codes, the list `ERRORS`, the rules whose names become codes, and the database's faults that mean "not ready" |
| `src/db.rs` | `connect_lazily`, the check of the migrations (`schema`), `Password::from_file`, and sentences without PostgreSQL's source line |
| `src/files.rs` | New. Opens a small file without waiting, and checks what was opened |
| `src/audit.rs` | Two new actions. The module's example no longer describes a limit of C1 |
| `src/server.rs`, `src/lib.rs` | The pool of 10. The module `typescript` for the generated types |
| `migrations/0004_versions_for_the_server.sql` | New. One grant |
| `settings.example.toml` | The new keys, each explained |
| `tests/database/claim.rs` | New. Database tests of the try, the ticket, the routes and `/readyz` |
| `tests/database/program.rs` | New. Tests of the built program: the admin commands, `serve` with a database, and their exit statuses |
| `tests/database/rights.rs` | The list of rights has 55 lines (was 54 until 2026-11-29) |
| `tests/binary.rs`, `tests/http.rs`, `tests/serve.rs`, `tests/settings.rs` | The new keys and codes. Tests that need a database moved to `program.rs` |
| `Cargo.toml` | New: `argon2` 0.6.0, `libc` 0.2.191 (one constant), `zeroize` 1.9.2. `ts-rs` 12.0.1 for the tests only |

## Verification

- **The plan's check for C1: tests for a wrong, expired, used and cancelled code, the 5-in-15-minutes limit and the 30-try cancel. Met, without the limit.** Q dropped the limit before the step ended ([[setup-code-wrong-try-limit]]). The tests in `tests/database/claim.rs` show:
  - A wrong code is refused, counted, and recorded with the request's id.
  - An expired code is refused whether it is right or wrong, and is no wrong try. So is any code when none is open.
  - A replaced code is a wrong code, and the new one works.
  - Once the install is claimed, every try answers `already_claimed`, and the status says so.
  - 29 wrong tries in a row leave the right code working, and the 30th cancels it. After that even the right code is expired.
  - 31 wrong tries at the same moment count exactly 30, and the 31st finds the code cancelled.
  - Wrong tries of earlier codes, and many recent ones, stop no try of a new code.
- **The plan's check for C2: tests for each error code, and two claims at the same moment end with exactly one account. Met in part.** A test of every error goes through `error::ERRORS`. The claim that makes an account is step D1. Here a test plays D1's transaction (`claim_as_step_d1_will`): two claims at the same moment wait on the lock of the code, and only the first finds it. The check is finished in D1.
- **Tries that no review should be able to break.** A try whose request is dropped after its check is still counted and recorded. Tries that wait for the lock leave the pool to `/readyz`. A try that waits too long for the lock is `busy`, and is not counted. A stored hash with other parameters is `internal`, logged, and counts nothing.
- **No secret in a log.** `neither_the_log_nor_the_audit_log_holds_a_code_or_a_token`, and `serve_with_a_database_is_ready_takes_the_code_and_logs_no_code_and_no_token` on the built program. A password typed into the settings by mistake is shown nowhere.
- **The full gate on the merged branch passed on 2026-11-29**, on Q's Mac (`./scripts/lint.sh`) and, through `./scripts/gate-in-linux.sh`, in an `ubuntu:24.04` container on Linux for arm64. Both gave the same counts:

  | Tests of the server crate | Count |
  | --- | --- |
  | Unit tests | 115 (was 75 after A5) |
  | `database` | 152 (was 107) |
  | `binary`, `http`, `settings` | 22, 29, 32 (were 23, 27, 27) |
  | `panic`, `panic_process`, `serve` | 1, 4, 9 |
  | Doc tests | 4 |

  The same run passed the host tool's tests ([[host-tool]]) and the app's ([[app-shell]]).
- **x86-64 is not proven**, as recorded for A4 in [[database-and-the-gate]]. CI is paused ([[ci-paused-on-github]]); the first run on GitHub's x86-64 runner is still owed.
- **Licences.** `argon2`, `libc` and `zeroize` passed the licence step of the gate.

### How it was built and reviewed

One agent built C1 and C2 in a git worktree of its own, while two others built steps B and F1 ([[host-tool]], [[app-shell]]). A second agent then reviewed the step on its own, and attacked a running server. The review's report is not kept in the repository. Its worst finding, as the coordinator recorded it on 2026-11-29: a try that the client cancelled was checked but never counted, so a client that hung up after sending could make about 1,700 uncounted checks in 10 seconds. The builder fixed every finding in `be48192`:

| # | Defect | Fix |
| --- | --- | --- |
| 1 | A try cancelled by the client, by the request's time limit or by the stop was checked but not counted | The try waits for the server's one turn (at most 10 s, then `busy`), takes its connection only then, and runs to its end in a task of its own |
| 2 | A try could wait for the code's lock without limit | It waits at most 5 s, then answers `busy`, uncounted |
| 3 | A stored hash with other parameters was checked, so a row with a cost of gigabytes would have run | Only a hash with exactly the program's parameters is checked |
| 4 | A refused settings value could show a password | No value that holds `@`, and never the value of `password_file`, is shown. `host` takes a host name, an IPv4 address or a bracketed IPv6 address only |
| 5 | `public_address` took a host that a browser reads as an IP address, and kept the scheme's own port | Refused, and dropped |
| 6 | A named pipe in place of a password file or the settings could hold the program | The file is opened without waiting, and the opened file is checked |
| 7 | Another site's page, or another name of the same server, could reach the API | `wrong_host` and `wrong_origin` |
| 8 | `/readyz` and `admin setup-code` could not tell a database older or newer than the program | Migration 4, and both refuse such a database with a sentence that says what to run |
| 9 | Sentences quoted PostgreSQL's source line | Dropped |
| 10 | Codes, tokens and passwords stayed in memory | `zeroize` wipes them |

At first the fix also flagged the 5th wrong try of the 15-minute window. Q then dropped the window on the review's evidence ([[setup-code-wrong-try-limit]]), and `9d9cd73` removed it: the error code `too_many_tries` and the fact `wrong_tries_lately` are gone, and only the 30th wrong try is flagged.

## Deviations from the plan

- **No limit of wrong tries in a period.** Q's decision of 2026-11-29 ([[setup-code-wrong-try-limit]]). `audit::count_within` and the index `audit_event_action_at` are no longer used by C1.
- **One check of a hash at a time, and the error code `busy`.** Not in the plan. It bounds the work of Argon2 that a crowd of requests can cause ([[claim-choices]]).
- **The `Host` and `Origin` checks, and the codes `wrong_host` and `wrong_origin`.** Not in the plan. Found by the review.
- **Migration 4.** Not in the plan. The note at C2 said the application role could not read the migrations' versions; now it reads that one column.
- **`public_address` came in C2**, not in D1 as [[server-skeleton-choices]] expected, because the cookie and the address checks need it.
- **`admin prepare` and `admin migrate` were built here.** The plan's note at B3 named them; C1 needed a database to test against the program.
- **A second correct code gives a ticket of its own**, and the earlier tickets stay valid until they expire. The plan did not say.
- **Two claims at the same moment.** The check ends in D1; here the lock it rests on is proven.

## Follow-ups

- Q reviews [[claim-choices]] before step D.
- Owed: the first run on GitHub's x86-64 runner after CI returns ([[ci-paused-on-github]]).
- New open question from this step: [[claim-tickets-are-never-removed]].
- The plan holds notes for D1, D2, E1 and F2 that this step shapes.
- `serve` now reads the `PG*` environment variables through `sqlx`. `PGHOSTADDR` and `PGOPTIONS` must not be set where it runs ([[observatory-server]]).
