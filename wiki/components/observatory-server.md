---
title: "observatory-server: the server"
type: component
project: observatory
status: active
paths:
  - crates/observatory-server/
  - Cargo.toml
owner: Q
created: 2026-11-28
updated: 2026-11-29
sources:
  - crates/observatory-server/src/lib.rs
  - crates/observatory-server/src/cli.rs
  - crates/observatory-server/src/settings.rs
  - crates/observatory-server/src/http.rs
  - crates/observatory-server/src/error.rs
  - crates/observatory-server/src/logging.rs
  - crates/observatory-server/src/server.rs
  - crates/observatory-server/src/db.rs
  - crates/observatory-server/src/db/scram.rs
  - crates/observatory-server/src/audit.rs
  - crates/observatory-server/migrations/0001_install_and_claim.sql
  - crates/observatory-server/migrations/0002_audit_log.sql
  - crates/observatory-server/migrations/0003_triggers_always_on.sql
  - crates/observatory-server/settings.example.toml
related:
  - "[[install-and-claim]]"
  - "[[server-skeleton]]"
  - "[[server-skeleton-choices]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[database]]"
  - "[[database-and-the-gate]]"
  - "[[database-choices]]"
  - "[[audit-log]]"
  - "[[audit-log-choices]]"
  - "[[audit-record-where-it-came-from]]"
  - "[[back-end-gate]]"
tags:
  - server
  - rust
  - phase-2
---

## Purpose

The server is the program a company runs. It will serve the web app and the API, apply the rules for claiming and signing in, and keep the audit log and the database code. In an install it runs in a container, behind the https front.

Today it is the skeleton that step A3 of [[install-and-claim]] built ([[server-skeleton]]), the database module that step A4 added ([[database-and-the-gate]]), and the audit module that step A5 added ([[audit-log]]). It has no product feature yet.

## Responsibilities

- Read its settings and start listening.
- Answer two health addresses.
- Give every request an id, and every error answer one shape.
- Write its logs as JSON lines.
- Stop cleanly on a stop signal.
- Prepare the database, run its migrations and open the application's pool of connections, in the module `db`. It is described in [[database]]. Nothing calls it yet but the tests.
- Record audit events and read them back, in the module `audit`. Nothing calls it yet but the tests.

It deliberately does not:

- Hold a certificate or speak https. The https front does.
- Limit how long a client may take to send a request. The https front does. The server must not face the internet without it.
- Read its settings from environment variables. Was "Read anything from environment variables" until 2026-11-29. Today `serve` still reads none. But the database library, `sqlx`, reads twelve `PG*` variables for the defaults of its connect options, and cannot make options without reading them. Once `serve` connects to the database (step C2), it reads them; `PGHOSTADDR` and `PGOPTIONS` must then not be set where it runs ([[database]]).
- Put a sentence for a person into an error answer. The app owns the wording.

## Interfaces

### Command line

| Command | What it does |
| --- | --- |
| `observatory-server serve --config <file>` | Reads the settings file. An install starts the server this way |
| `observatory-server serve --local` | Built-in settings for one machine: `127.0.0.1`, port 8080. `--port <n>` chooses another port, and `--port 0` lets the system choose |
| `observatory-server --version` | Prints the name and the version |

`serve` takes exactly one of `--config` and `--local`.

| Exit status | Meaning |
| --- | --- |
| 0 | Stopped after a stop signal. Also after `--help` and `--version` |
| 2 | The command is wrong, or the settings file cannot be used |
| 1 | Anything else, for example the port is in use |

Every failure is one plain sentence on standard error that says what to do.

### Settings file

TOML. `crates/observatory-server/settings.example.toml` is the example, and a test loads it.

| Key | Required | Meaning |
| --- | --- | --- |
| `[server] listen` | Yes | The IP address and port to listen on, such as `0.0.0.0:8080` inside a container |
| `[log] level` | No | `error`, `warn`, `info`, `debug` or `trace`. Without it: `info` |

A key the server does not know is an error. The file is read once, at the start.

### HTTP

| Request | Answer |
| --- | --- |
| `GET /healthz` | 200 `{"status":"ok"}`. The program runs. It checks nothing else |
| `GET /readyz` | 200 `{"status":"ready"}` when the server can do its work. 503 with the code `not_ready` once stopping has begun. It checks no database yet; step C2 adds that |
| Anything else | An error answer |

Every answer has the header `x-request-id`. The server makes the id; an id sent by the caller is dropped.

Every error answer has this body, and nothing may keep a copy of it (`cache-control: no-store`):

```json
{"error":{"code":"not_found","request_id":"0b9f6c1e-5d0a-4f43-9d0c-2f3f6f0d7c11"}}
```

| Code | Status | When |
| --- | --- | --- |
| `not_found` | 404 | No route has the path |
| `method_not_allowed` | 405 | The path does not take the method. The answer names the methods it takes |
| `bad_request` | 400 | Any other fault of the request. Later steps add codes of their own |
| `not_ready` | 503 | The server cannot do its work at the moment |
| `timeout` | 503 | The request took longer than 30 seconds |
| `internal` | 500 | The server failed, also when a handler stopped on a program fault |

Each code has exactly one status. In the code, a handler returns the crate's error type (`ApiError`) and never writes the body itself. A new code is one new line in that type.

### Logs

One JSON object per line on standard output.

```json
{"timestamp":"2026-11-29T03:32:45.784243Z","level":"INFO","message":"request finished","status":404,"duration_us":53,"target":"observatory_server::http","span":{"method":"GET","path":"/nope","request_id":"204f60fe-263e-4c29-87c6-76c0f37e6112","name":"request"}}
```

- A request writes one line when it is finished, with its status and its duration in microseconds. The request's id, method and path are in the object `span`.
- The server writes `listening` at the start (with the address and the version), `shutting down` when a stop signal arrives (with the signal's name), and `stopped` at the end.
- A program fault inside a request is one line at the level `ERROR`.
- The server logs the path only. It never logs a query string, a header or a body, because later steps send setup codes and tokens in those places.
- One thread writes all the log lines. A reader of the logs that stops reading holds a request up for at most 20 milliseconds, once. After that, lines wait in a queue of 1 MiB, and lines that do not fit are dropped. Nothing is said about a dropped line.

### Stopping

SIGTERM and Ctrl-C stop the server. It takes no new connections, lets open requests finish for at most 8 seconds, and ends with status 0. Whatever starts the server must give it at least 10 seconds to stop; the install's container file sets that.

### The database

The library has a module `db` with three steps: `db::prepare` as a superuser of PostgreSQL, `db::migrate` as the owner role `observatory_owner`, and `db::connect` as the application role `observatory_app`. The first migration is `crates/observatory-server/migrations/0001_install_and_claim.sql`, with twelve tables, each with its own rights for the application role. The second, `0002_audit_log.sql`, adds the audit log's rules (step A5). The third, `0003_triggers_always_on.sql`, makes the three triggers of the first fire ALWAYS (also step A5). [[database]] describes the roles, the tables, their rights and their rules.

The settings file, `serve` and `/readyz` do not know the database yet. Step C1 adds `[database]` to the settings file, and step C2 gives `serve` its pool and `/readyz` its check.

### The audit log

The module `audit` holds the one function that writes an audit event, `record`, and three that read. Step A5 built it ([[audit-log]]); its choices are in [[audit-log-choices]], and the table's rules in [[database]].

**An event.** The types hold only events that the database takes. A command with a request id, a visitor in a role, or the server sending a request to the API does not compile.

| Part | Type | Columns |
| --- | --- | --- |
| What happened | `Action` | `action` |
| Who, and where it came from | `Origin`: `Api { request_id, caller }` or `Command`. A `Caller` is `Person { id, acting_as }` or `Visitor` | `actor`, `person_id`, `way_in`, `request_id` |
| Acting as what | `PersonRole`, or `None` for no role | `acting_as` |
| To what | `Target`: a `TargetKind` and an id | `target_kind`, `target_id` |
| Whether a person must see it | the flag, by `Event::flag` | `flagged` |
| The facts, and what changed | `Details`: facts, and changes with a value before and after | `details` |
| Its id and its time | `EventId` and the time, in `Recorded` | `id`, `at` |

Make an event with `Event::new(action, origin)`, then add `.on(target)`, `.flag()` and `.with_details(details)`. Whoever runs a command on the server acts as the server, in no role.

| Type | Phase 2 holds | A later step adds |
| --- | --- | --- |
| `Action` | `setup_code.wrong_try` (C1), `install.claimed` (D1), `account.emergency_sign_in` (D3, always flagged), `account.reset` (D4, always flagged), `setting.changed` | Its actions in the one list that makes the type. An always-flagged action also goes into the database's rule, in a new migration |
| `PersonRole` | `org_admin` | A role here and in the database's type `person_role`, in one change |
| `TargetKind` | The nine tables whose rows have a `uuid` id | A kind for each new such table. A test holds the two lists to each other |

Each of the three types is made from one list. A name of the wrong form stops the build. An always-flagged action is flagged by `Event::new`, and nothing unflags it.

**The details hold no free text.** A value is a `Value`: `Flag` (yes or no), `Number` (a whole number of 64 bits), `Id` (a UUID) or `Word`. A key, and a word, is a `Name`: a small ASCII letter, then small letters, digits and `_`, at most 63 characters, and neither `before` nor `after`. `Name::new` takes a `&'static str`: make each name in a constant, such as `const REASON: Name = Name::new("reason");`, so that a bad name stops the build. The database refuses any other value too.

The rule "no secret in the audit log" still rests on review: `String::leak` makes any text `'static`, a setup code in small letters without its hyphen has the form of a word, and a number or an id can be made from a secret's bytes. So give `Name::new` only text written in the source, and never put the bytes of a secret into an id or a number. An event holds no setup code, token, recovery code, password or key of a passkey.

**The functions.** Each takes the pool or one connection. Given `&mut *transaction`, it works inside that transaction.

| Function | What it does |
| --- | --- |
| `record(executor, &event)` | Writes the event, and gives back its `EventId`. The database gives its time: in a transaction, the time the transaction began. A failure names the database's rule. A failure inside a transaction aborts that transaction, on purpose: no savepoint lets the act go on without its event |
| `read_after(executor, after, at_most)` | The events after the id `after`, or from the first, in the order of their ids: at most `at_most`, each a `Recorded` or an `Unreadable` with its id and why. An event written before migration 2, or of a form this program does not write, is unreadable, and the read goes on |
| `count_within(executor, action, within)` | How many events of `action` are after `now() - within`, by the database's clock. Its statement, `COUNT_WITHIN`, uses the index `audit_event_action_at` |
| `table_faults(executor)` | The changes of the table, since migration 2, that let events be hidden, added or dropped without an error: `RowSecurity`, `Rule`, `ChildTable`, `Unlogged`, `Triggers`, `Function`. Empty when the table is as migrated. Any role may run it, so `/readyz` can (step C2) |

The reads and the count read `ONLY audit_event`, without the rows of a child table. None of the functions writes a log line, and the statements that sqlx logs hold no value of an event.

**Where to record an event.** In the transaction of the act it records, so that both are saved or neither is. A wrong setup code (step C1): lock the code, count with `count_within`, record the wrong try, raise `wrong_tries`, and commit, all in one transaction. The next request waits for the lock, and its count then sees the event. Record on the pool, after the transaction has ended, only the event of an act whose transaction rolled back, such as a failed claim or a refused emergency sign-in.

**The order of the events.** An id is taken when an event is written, not when its transaction commits, and a rolled-back transaction leaves a gap. So `read_after` gives every event once only to a reader that reads after every writer has ended: the tests, and the checks of step D3. A reader of a live log needs a lock that writers take, or a mark of what is visible; phase 2 builds neither.

## Depends on

- The https front (Caddy), in an install. See [[install-and-claim]].
- Third-party crates: `axum` and `tokio` (web server), `tower-http` (request id, time limit, catching faults), `tracing` (logs), `clap` (command line), `toml` and `serde` (settings). Since step A4: `sqlx` 0.9.1 (the database), and `base64`, `getrandom`, `hmac` and `sha2`, which make the password verifier of a database role. Since step A5, `sqlx` has its feature `json`, for the details of an audit event; it brings `serde` and `serde_json`, which `axum` uses already, and `Cargo.lock` did not change. They are declared once, in `[workspace.dependencies]` in the root `Cargo.toml`.
- PostgreSQL 19, through the module `db` ([[database]]). Was "From step A4: PostgreSQL" until 2026-11-29: step A4 built the module, and the program itself connects from step C2.
- Its tests of the database need the gate's throwaway PostgreSQL: `./scripts/with-test-database.sh cargo test` ([[back-end-gate]]).

## Key decisions

- [[install-and-claim-technical-choices]]: `axum` on `tokio`, and errors that carry a stable code (choices 2 and 9). PostgreSQL through `sqlx` (choice 3).
- [[server-skeleton-choices]]: the ten choices of the skeleton. Proposed by Claude and accepted by Q on 2026-11-29, with corrections to choices 1 and 6. They were proposed until then.
- [[database-choices]]: the choices of the database and the gate's database step. Proposed by Claude. Q reviews them before step D.
- [[audit-log-choices]]: the choices of the audit log. Four are Q's own decisions of 2026-11-29 ([[audit-record-where-it-came-from]]); the rest are proposed by Claude, for review before step D.

## Known issues

- A request that the HTTP library cannot read does not get the error body. The library answers it itself, with an empty body, no request id and no log line: 400 for a request line, a header or a body length that is not valid, 431 for more than 100 headers, 414 for an address longer than 65,534 bytes.
- `/readyz` answers 503 after a stop signal only on a connection that has a request under way. Idle connections are closed and new ones are refused.
- At the log level `warn` or `error` the `listening` line is not written, so a port chosen by the system cannot be read from the logs.
- When the system refuses a new connection, for example because too many files are open, the server retries and logs nothing.
- The request's id sits inside `span` in a log line, not at the top level.
- The server builds for Linux and macOS only.
- While the reader of the logs keeps up, a request's log line is written before the request ends. That costs speed under heavy load: in a test build with 64 connections at once, the server answered about 40,000 requests a second with this rule and about 130,000 without it. A reader that reads slowly slows the server down to its own pace.
- When nobody reads the logs, the last line, `stopped`, is lost.
- A stop signal in the first 2 milliseconds after the start ends the program with status 143 and no log line. A stop signal that arrives at the very moment the program begins to listen for signals can be lost; the program then needs a second one, or is killed when its time to stop is over. Testing could not make either happen through Docker, which takes tens of milliseconds to deliver a stop. A fix needs a new dependency, because the crate allows no unsafe code.
- A named pipe or a socket is refused as the settings file, so `--config /dev/stdin` does not work.
- The program needs to be allowed at least 16 open files, and says so when it is not.
- Since step A4, `sqlx` turns on the `log` feature of `tracing`. Each log line then also builds a record on the stack of the function that writes it, and a large function can pass the gate's limit of 4 KiB for a stack frame. The fix is to write the line from a small function of its own, as `http.rs` and `server.rs` do.
- The database is not wired in: `/readyz` says ready without a database (steps C1 and C2).
- Once the pool is wired in, it logs the text of each SQL statement at the level `debug`, as `sqlx` does. Step D2 decides whether that stays.
- The audit module is not wired in: nothing calls it yet but the tests.
- `audit::read_after` is complete only once every transaction that writes events has ended. It is not a reader for a live log.
- The rule "no secret in an audit event" rests on review as well as on the types (see "The audit log").
- The three examples that must not compile name no error code, because the stable rustdoc of the pinned toolchain, 1.99.1, does not check one. Each passes for any error.
- The known issues of the database are listed in [[database]].
