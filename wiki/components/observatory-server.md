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
  - crates/observatory-server/migrations/0004_versions_for_the_server.sql
  - crates/observatory-server/settings.example.toml
  - crates/observatory-server/src/setup.rs
  - crates/observatory-server/src/setup/code.rs
  - crates/observatory-server/src/setup/ticket.rs
  - crates/observatory-server/src/api.rs
  - crates/observatory-server/src/http/setup.rs
  - crates/observatory-server/src/cli/admin.rs
  - crates/observatory-server/src/files.rs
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
  - "[[setup-codes-and-claim]]"
  - "[[claim-choices]]"
  - "[[setup-code-wrong-try-limit]]"
  - "[[observatory-cli]]"
  - "[[host-tool]]"
  - "[[app]]"
  - "[[app-shell]]"
  - "[[claim-tickets-are-never-removed]]"
  - "[[company-name-before-sign-in]]"
  - "[[server-route-to-the-internet]]"
  - "[[dev-server-for-the-app]]"
tags:
  - server
  - rust
  - phase-2
---

## Purpose

The server is the program a company runs. It will serve the web app and the API, apply the rules for claiming and signing in, and keep the audit log and the database code. In an install it runs in a container, behind the https front.

Today it is the skeleton that step A3 of [[install-and-claim]] built ([[server-skeleton]]), the database module that step A4 added ([[database-and-the-gate]]), the audit module that step A5 added ([[audit-log]]), and setup's first step, which steps C1 and C2 added ([[setup-codes-and-claim]]): the setup code, the claim ticket, the admin commands and two routes of the API. Was "It has no product feature yet" until 2026-11-29.

## Responsibilities

- Read its settings and start listening.
- Answer two health addresses.
- Give every request an id, and every error answer one shape.
- Write its logs as JSON lines.
- Stop cleanly on a stop signal.
- Prepare the database, run its migrations and open the application's pool of connections, in the module `db`. It is described in [[database]]. `serve` and the admin commands call it since step C2. Was "Nothing calls it yet but the tests" until 2026-11-29.
- Record audit events and read them back, in the module `audit`. The setup code and the claim ticket record their events since steps C1 and C2. Was "Nothing calls it yet but the tests" until 2026-11-29.
- Make, check and cancel setup codes, and give a claim ticket for a correct code, in the module `setup` (steps C1 and C2).
- Answer whether the install is claimed, and take a setup code, through the API.
- Make and migrate the database, and make a setup code, through its admin commands.

It deliberately does not:

- Hold a certificate or speak https. The https front does.
- Limit how long a client may take to send a request. The https front does. The server must not face the internet without it.
- Read its settings from environment variables. Was "Read anything from environment variables" until 2026-11-29. Our own code reads none. But the database library, `sqlx`, reads twelve `PG*` variables for the defaults of its connect options, and cannot make options without reading them. Since step C2, `serve` and the admin commands connect to the database, so the program reads them. `PGHOSTADDR` and `PGOPTIONS` must not be set where it runs ([[database]]); the install's container file sets no `PG*` variable. Was "Today `serve` still reads none ... Once `serve` connects to the database (step C2), it reads them" until 2026-11-29. `ts-rs` reads `TS_RS_EXPORT_DIR`, in the tests only.
- Put a sentence for a person into an error answer. The app owns the wording.

## Interfaces

### Command line

| Command | What it does |
| --- | --- |
| `observatory-server serve --config <file>` | Reads the settings file. An install starts the server this way |
| `observatory-server serve --local` | Built-in settings for one machine: `127.0.0.1`, port 8080. `--port <n>` chooses another port, and `--port 0` lets the system choose. It has no database: `/healthz` answers 200, `/readyz` 503, and every route of the API `not_ready`. A server with a database needs a settings file |
| `observatory-server admin prepare --config <file> --superuser-password-file <file> --owner-password-file <file> [--superuser <name>]` | Makes the roles and the database, as PostgreSQL's superuser (`postgres` unless `--superuser` names another), logged in to the database `postgres`. It sets the passwords of the owner and of the application, whose password comes from the settings |
| `observatory-server admin migrate --config <file> --owner-password-file <file>` | Runs the migrations as the owner role, `observatory_owner`. Refuses a database that a newer program migrated |
| `observatory-server admin setup-code --config <file>` | Logs in as the application role, as `serve` does. Cancels the open setup code with the reason `replaced`, makes a new one, and prints it on standard output once, as `XXXX-XXXX` and a line break, and nothing else |
| `observatory-server --version` | Prints the name and the version |

`serve` takes exactly one of `--config` and `--local`, and `--port` only with `--local`.

An install runs the admin commands in the order `prepare`, `migrate`, `setup-code`. Each may run again: `prepare` and `migrate` then change nothing they did before, and `setup-code` replaces the open code. The superuser's and the owner's passwords are in no setting, so `serve` never holds them. No admin command writes a log line.

`admin setup-code` refuses:

- once the install is claimed, with a sentence that names `observatory reset-admin`;
- when some migrations have not run, with a sentence that says to run `admin migrate` first;
- when a newer program migrated the database, with a sentence that says this program is the older one.

| Exit status | Meaning |
| --- | --- |
| 0 | `serve` stopped after a stop signal, or an admin command did its work. Also after `--help` and `--version` |
| 2 | The command is wrong, or the settings file or a password file cannot be used |
| 1 | Anything else: the port is in use, the system gives too few files or threads, the database cannot be reached, the install is claimed and `setup-code` refuses, or the database's migrations are not this program's |

Every failure is one plain sentence on standard error, after `error: `, that says what to do. Standard output carries only the log lines, the texts of `--help` and `--version`, and the code that `admin setup-code` prints.

### Settings file

TOML. `crates/observatory-server/settings.example.toml` is the example, and a test loads it.

| Key | Required | Meaning |
| --- | --- | --- |
| `[server] listen` | Yes | The IP address and port to listen on, such as `0.0.0.0:8080` inside a container |
| `[server] public_address` | Yes | The address people open: `https://` and a host name, with a port when it is not 443, or `http://localhost` for the local trial, with a port when it is not 80. The scheme's own port is dropped. A host that a browser reads as an IP address is refused, because passkeys never work on one. Since step C2 |
| `[log] level` | No | `error`, `warn`, `info`, `debug` or `trace`. Without it: `info` |
| `[database] host` | Yes | PostgreSQL's host: a host name, an IPv4 address, or an IPv6 address in brackets such as `[::1]`. No URL, user name, password or port. Since step C2 |
| `[database] port` | No | Without it: 5432 |
| `[database] name` | No | The install's database. Without it: `observatory` |
| `[database] password_file` | Yes | The whole path of the file with the application role's password, on one line. Read once, at the start |

The table `[database]` is required: a file without it is refused, also by `serve`. A key the server does not know is an error. The file is read once, at the start. It holds no secret: the superuser's and the owner's passwords are in no setting.

The settings file and a password file are opened first, without waiting, and the opened file is checked: a folder, a named pipe and a socket are refused. A sentence about a refused value never shows a value that holds `@`, and never the value of `password_file`, where a password could have been typed by mistake.

### HTTP

| Request | Answer |
| --- | --- |
| `GET /healthz` | 200 `{"status":"ok"}`. The program runs. It checks nothing else |
| `GET /readyz` | 200 `{"status":"ready"}` when the server can do its work, else 503 with the code `not_ready`: see "When the server is ready". Was "It checks no database yet; step C2 adds that" until 2026-11-29 |
| `GET /api/v1/status` | 200 `{"claimed":false}`, or `{"claimed":true}` once the install is claimed. Once true, it never becomes false. It says nothing about the setup code. Since step C2 |
| `POST /api/v1/setup/claim` | Takes `{"code":"K7QM-4XPA"}`, the code as the person typed it. A correct code answers 200 `{"ticket_expires_in_seconds":1800}` and sets the claim ticket's cookie. Else an error answer. Since step C2 |
| Anything else | An error answer |

The JSON types are in `src/api.rs`: `Status`, `ClaimRequest` and `ClaimAnswer`. Each refuses a key it does not know. The app reads them through TypeScript types made from them ([[app]]).

A request body is JSON, of the type `application/json`. The route of the claim takes at most 1024 bytes (`LARGEST_BODY`, set on that route). Any other body is `bad_request`, and the reason is not logged, because it can quote the body.

Every answer of the routes of the API, and every error answer, carries `cache-control: no-store`. Every answer has the header `x-request-id`. The server makes the id; an id sent by the caller is dropped.

**The routes of the API need the database.** A server without one, as `serve --local` runs, answers them with `not_ready`.

**The address checks.** A request of the API is refused, before any of it is read, when it was not sent to the install's public address:

- `wrong_host` (421) when its `Host` is not the host and the port of `public_address`. Behind the https front, which passes the `Host` on as the browser sent it, that is the address in the browser. A request to another name of the same server, as from a page of another site whose name points at it (DNS rebinding), gets this too.
- `wrong_origin` (403) when it may change something (any method but `GET` and `HEAD`) and has an `Origin` that is not `public_address`, `Origin: null` included. A request without an `Origin` passes: every browser sends one with a `POST`.

The two health addresses check neither. A server without a database checks nothing.

**When the server is ready.** `/readyz` answers 200 when all of these hold:

- The server has not begun to stop.
- It has a database: `serve --local` has none.
- The database answers within 5 seconds, as the application role.
- The migrations that ran on it are exactly this program's. The reason says to run `admin migrate` when some have not run, and that this program is older than the database when a newer program migrated it.
- Its audit log's table is as migrated: `audit::table_faults` finds nothing. A database that was not migrated fails this too.

Otherwise it answers 503 `not_ready`, and writes one log line at the level `WARN`, `the server is not ready`, whose field `reason` says which failed. A stop writes no such line.

Every error answer has this body, and nothing may keep a copy of it (`cache-control: no-store`):

```json
{"error":{"code":"not_found","request_id":"0b9f6c1e-5d0a-4f43-9d0c-2f3f6f0d7c11"}}
```

| Code | Status | When |
| --- | --- | --- |
| `not_found` | 404 | No route has the path |
| `method_not_allowed` | 405 | The path does not take the method. The answer names the methods it takes |
| `bad_request` | 400 | Any other fault of the request, such as a body that is not JSON, is larger than 1024 bytes, or has a key the type does not know |
| `not_ready` | 503 | The server cannot do its work at the moment: it has no database, cannot get a connection within 5 seconds, or the database cannot work (SQLSTATE classes 08, 53 and 57P, 40001, 40P01, and 42P01 for a database that is not migrated) |
| `timeout` | 503 | The request took longer than 30 seconds |
| `internal` | 500 | The server failed, also when a handler stopped on a program fault, or a stored hash cannot be checked |
| `setup_code_malformed` | 422 | What was typed has not the form of a setup code. Since step C2 |
| `setup_code_wrong` | 403 | The code is not the open one. Since step C2 |
| `setup_code_expired` | 410 | No code is open, or the open one has expired. A code is closed once it is used, replaced, or cancelled after 30 wrong tries. Since step C2 |
| `already_claimed` | 409 | The install is claimed already. Since step C2 |
| `busy` | 503 | The try waited 10 seconds for its turn, or 5 seconds for the code's lock, and was not made. Since step C2 |
| `wrong_host` | 421 | The request's `Host` is not the host of the public address. Since step C2 |
| `wrong_origin` | 403 | The request's `Origin` is not the public address. Since step C2 |

Each code has exactly one status. The list `error::ERRORS` pairs them, in the order of the variants of `ApiError`; it is the only place that does. A handler returns `ApiError` and never writes the body itself. Five rules of the database turn into codes when a race breaks them (`error::RULES`): `organisation_one_per_install`, `setup_code_used_once`, `account_one_emergency` and `role_grant_one_by_the_claim` mean `already_claimed`, and `setup_code_used_before_it_expires` means `setup_code_expired`.

**A new code is one line in `ApiError` and one sentence in `app/wording.ts`.** The app's type check fails until the sentence is there ([[app]]). A new type of a request or an answer takes the one derive line that `typescript` in `src/lib.rs` shows, and `python3 -I scripts/check_generated_types.py --write` then writes its TypeScript type.

### Setup codes and the claim ticket

The module `setup` holds step 1 of setup (steps C1 and C2, [[setup-codes-and-claim]]). Its choices are proposed in [[claim-choices]].

**The code.** 8 symbols of Crockford's Base32, 40 bits, shown as `XXXX-XXXX`. Typed text is read leniently: spaces, tabs, hyphens and dashes are dropped, small letters count as capitals, `O` reads as `0`, and `I` and `L` as `1`. The database holds only its Argon2id hash (version 19, 19,456 KiB, 2 passes, 1 lane), and gives it 24 hours. Only a hash with exactly these parameters is checked.

**A try**, in this order:

| # | When | The answer | A wrong try? |
| --- | --- | --- | --- |
| 1 | What was typed has not the form of a code | `setup_code_malformed` | No |
| 2 | The try waited 10 s for its turn, or 5 s for the code's lock | `busy` | No |
| 3 | The install is claimed | `already_claimed` | No |
| 4 | No code is open, or the open code has expired | `setup_code_expired` | No |
| 5 | The code is wrong | `setup_code_wrong` | Yes: the event `setup_code.wrong_try`, and the code's `wrong_tries` rises. The 30th cancels the code, and its event is flagged |
| 6 | The code is right | 200, a ticket, and the event `claim_ticket.issued` | No |

There is no limit of wrong tries in a period: Q dropped it on 2026-11-29 ([[setup-code-wrong-try-limit]]). Was "5 wrong tries in any 15 minutes for the whole install" until then.

**One try at a time.** A server checks one try at a time. A try waits for its turn without holding a connection. Once it has its turn, it runs in a task of its own until its transaction ends: a client that leaves, the request's 30 seconds and the stop do not cut it short, so every checked try is counted. Rows 3 to 6 run in one transaction at READ COMMITTED: lock the open code, ask whether the install is claimed, check the hash, record a wrong try, raise `wrong_tries`, commit.

**The claim ticket.** 32 random bytes. The database holds only their SHA-256 digest, and gives the ticket 30 minutes. A ticket is valid while it has not expired and its code is still open and has not expired. The code is not used up: step D1 uses it. A second correct code gives a ticket of its own, and the earlier tickets stay valid until they expire. Tickets are never removed ([[claim-tickets-are-never-removed]]).

| Cookie attribute | Value |
| --- | --- |
| Name | `__Host-observatory-claim` when `public_address` is https, `observatory-claim` on http |
| `Max-Age` | The seconds the ticket has left: 1800 |
| `Path` | `/` |
| `HttpOnly` | Yes: no script of the page can read the token |
| `SameSite` | `Strict` |
| `Secure` | When `public_address` is https |
| `Domain` | None |

For step D1, `ticket::lock_the_code_of` locks the ticket's code inside the claim's transaction; for step E1, `ticket::find_valid` finds the browser's ticket.

**No secret in a log.** The typed code goes into no statement: only its hash is compared, in the program. A token goes into a statement only as its digest, as a bound value. None of these functions writes a log line. Codes, tokens, typed codes and passwords are wiped from memory when they are dropped (`zeroize`); the bytes of a request that the HTTP library holds are not.

### Logs

One JSON object per line on standard output.

```json
{"timestamp":"2026-11-29T03:32:45.784243Z","level":"INFO","message":"request finished","status":404,"duration_us":53,"target":"observatory_server::http","span":{"method":"GET","path":"/nope","request_id":"204f60fe-263e-4c29-87c6-76c0f37e6112","name":"request"}}
```

- A request writes one line when it is finished, with its status and its duration in microseconds. The request's id, method and path are in the object `span`.
- The server writes `listening` at the start (with the address and the version), `shutting down` when a stop signal arrives (with the signal's name), and `stopped` at the end.
- A program fault inside a request is one line at the level `ERROR`.
- A fault of the database or the program inside a request is one line at the level `ERROR`, `a request failed on a fault`, with the fields `task` and `fault`. The fault's words hold no value that the request sent. Since step C2.
- `/readyz` writes `the server is not ready` at the level `WARN`, with the field `reason`, each time it is not ready, except after a stop has begun. Since step C2.
- The server logs the path only. It never logs a query string, a header or a body, because later steps send setup codes and tokens in those places.
- One thread writes all the log lines. A reader of the logs that stops reading holds a request up for at most 20 milliseconds, once. After that, lines wait in a queue of 1 MiB, and lines that do not fit are dropped. Nothing is said about a dropped line.

### Stopping

SIGTERM and Ctrl-C stop the server. It takes no new connections, lets open requests finish for at most 8 seconds, and ends with status 0. Whatever starts the server must give it at least 10 seconds to stop; the install's container file sets that.

### The database

The library has a module `db` with three steps: `db::prepare` as a superuser of PostgreSQL, `db::migrate` as the owner role `observatory_owner`, and `db::connect` as the application role `observatory_app`. The first migration is `crates/observatory-server/migrations/0001_install_and_claim.sql`, with twelve tables, each with its own rights for the application role. The second, `0002_audit_log.sql`, adds the audit log's rules (step A5). The third, `0003_triggers_always_on.sql`, makes the three triggers of the first fire ALWAYS (also step A5). The fourth, `0004_versions_for_the_server.sql`, lets the application role read which migrations have run (step C2). [[database]] describes the roles, the tables, their rights and their rules.

Since step C2 the program uses the database. Was "The settings file, `serve` and `/readyz` do not know the database yet" until 2026-11-29.

- `serve` opens a pool of at most 10 connections as the application role, with `db::connect_lazily`: a connection is made only when one is needed, so the server starts while the database cannot be reached, and `/readyz` says so. A request waits at most 5 seconds for a connection. Each new connection is closed again unless it is the application role, not a superuser, and unable to act as the owner.
- `db::schema` compares the migrations that ran with the program's own: current, older or newer. `/readyz`, `admin setup-code` and `admin migrate` use it.
- `Password::from_file` reads a password file: one line, opened without waiting, at most 1024 bytes.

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
| `Action` | `setup_code.wrong_try` (C1), `setup_code.made` (C1), `claim_ticket.issued` (C2), `install.claimed` (D1), `account.emergency_sign_in` (D3, always flagged), `account.reset` (D4, always flagged), `setting.changed`. The two of C1 and C2 came on 2026-11-29 | Its actions in the one list that makes the type. An always-flagged action also goes into the database's rule, in a new migration |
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

**Where to record an event.** In the transaction of the act it records, so that both are saved or neither is. A wrong setup code (step C1): lock the code, check the hash, record the wrong try, raise `wrong_tries`, and commit, all in one transaction. The next request waits for the lock, and reads the raised count. Was "lock the code, count with `count_within`, record the wrong try ..." until 2026-11-29, when Q dropped the limit in a period; C1 counts nothing with `count_within` now. A limit of wrong sign-ins (step D2) may follow that example. Record on the pool, after the transaction has ended, only the event of an act whose transaction rolled back, such as a failed claim or a refused emergency sign-in.

**The order of the events.** An id is taken when an event is written, not when its transaction commits, and a rolled-back transaction leaves a gap. So `read_after` gives every event once only to a reader that reads after every writer has ended: the tests, and the checks of step D3. A reader of a live log needs a lock that writers take, or a mark of what is visible; phase 2 builds neither.

## Depends on

- The https front (Caddy), in an install. See [[install-and-claim]].
- Third-party crates: `axum` and `tokio` (web server), `tower-http` (request id, time limit, catching faults), `tracing` (logs), `clap` (command line), `toml` and `serde` (settings). Since step A4: `sqlx` 0.9.1 (the database), and `base64`, `getrandom`, `hmac` and `sha2`, which make the password verifier of a database role. Since step A5, `sqlx` has its feature `json`, for the details of an audit event; it brings `serde` and `serde_json`, which `axum` uses already, and `Cargo.lock` did not change. They are declared once, in `[workspace.dependencies]` in the root `Cargo.toml`. Since steps C1 and C2: `argon2` 0.6.0 (the setup code's hash), `libc` 0.2.191 (one constant, `O_NONBLOCK`) and `zeroize` 1.9.2 (wiping secrets). Since step F1, `ts-rs` 12.0.1 for the tests only, so the program holds none of it.
- PostgreSQL 19, through the module `db` ([[database]]). Was "From step A4: PostgreSQL" until 2026-11-29: step A4 built the module, and the program itself connects since step C2.
- The host tool `observatory` ([[observatory-cli]]) writes the server's settings file and runs its admin commands in the install's containers (step B3).
- The app ([[app]]) reads the API's JSON through TypeScript types made from `src/api.rs` and `src/error.rs`.
- Its tests of the database need the gate's throwaway PostgreSQL: `./scripts/with-test-database.sh cargo test` ([[back-end-gate]]).

## Key decisions

- [[install-and-claim-technical-choices]]: `axum` on `tokio`, and errors that carry a stable code (choices 2 and 9). PostgreSQL through `sqlx` (choice 3).
- [[server-skeleton-choices]]: the ten choices of the skeleton. Proposed by Claude and accepted by Q on 2026-11-29, with corrections to choices 1 and 6. They were proposed until then.
- [[database-choices]]: the choices of the database and the gate's database step. Proposed by Claude. Q reviews them before step D.
- [[audit-log-choices]]: the choices of the audit log. Four are Q's own decisions of 2026-11-29 ([[audit-record-where-it-came-from]]); the rest are proposed by Claude, for review before step D.
- [[claim-choices]]: the 50 choices of setup codes and the claim. Proposed by Claude, for review before step D, apart from Q's own decision of 2026-11-29 ([[setup-code-wrong-try-limit]]).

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
- Fixed on 2026-11-29 by step C2: the database is wired in, and `/readyz` checks it. Was "The database is not wired in: `/readyz` says ready without a database (steps C1 and C2)".
- The pool logs the text of each SQL statement at the level `debug`, as `sqlx` does. The text holds no value. Step D2 decides whether that stays. Was "Once the pool is wired in, it logs ..." until 2026-11-29.
- Fixed on 2026-11-29 by steps C1 and C2: the audit module is called by the setup code and the claim ticket. Was "The audit module is not wired in: nothing calls it yet but the tests".
- `serve --local` has no database, so no route of the API works there: each answers `not_ready`. To try the API on one machine, run `serve --config` with a settings file and a database.
- Claim tickets are never removed, and whoever holds the code can make as many as they like, each with an audit event ([[claim-tickets-are-never-removed]]).
- A person on the network can use up each setup code with 30 wrong tries; an admin then makes a new one with `observatory setup-code` ([[setup-code-wrong-try-limit]]).
- A flood of tries waits in one queue, so it delays the rightful person's try too: each waits at most 10 seconds, then gets `busy`.
- The bytes of a request that the HTTP library holds, which include a typed code, are not wiped from memory.
- The body limit of 1024 bytes (`LARGEST_BODY`) is set on the route of the claim. Each later route that takes a body sets a limit of its own; step D1's passkey routes need a larger one.
- `GET /api/v1/setup`, which the app asks first, does not exist until step E1. A real server answers the app `not_found` until then ([[app]]).
- `audit::read_after` is complete only once every transaction that writes events has ended. It is not a reader for a live log.
- The rule "no secret in an audit event" rests on review as well as on the types (see "The audit log").
- The three examples that must not compile name no error code, because the stable rustdoc of the pinned toolchain, 1.99.1, does not check one. Each passes for any error.
- The known issues of the database are listed in [[database]].
