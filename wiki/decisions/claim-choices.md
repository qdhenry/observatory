---
title: "Setup codes and the claim: choices made in steps C1 and C2"
type: decision
project: observatory
status: proposed
decided-date:
decided-by:
supersedes:
created: 2026-11-29
updated: 2026-12-02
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
  - crates/observatory-server/src/audit.rs
  - crates/observatory-server/migrations/0004_versions_for_the_server.sql
  - git log f996dc2..e14c633
related:
  - "[[phase-2-open-points]]"
  - "[[install-guide]]"
  - "[[setup-code-screen-choices]]"
  - "[[first-account-choices]]"
  - "[[setup-code-screen]]"
  - "[[first-account-with-a-passkey]]"
  - "[[install-and-claim]]"
  - "[[setup-codes-and-claim]]"
  - "[[observatory-server]]"
  - "[[database]]"
  - "[[setup-code-wrong-try-limit]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[server-skeleton-choices]]"
  - "[[audit-log-choices]]"
  - "[[database-choices]]"
  - "[[claim-tickets-are-never-removed]]"
  - "[[company-name-before-sign-in]]"
  - "[[setup-state]]"
  - "[[images-and-start-choices]]"
  - "[[setup-state-choices]]"
  - "[[emergency-rule-choices]]"
  - "[[reset-choices]]"
  - "[[keys-and-sign-in]]"
  - "[[how-an-invite-link-reaches-a-person]]"
  - "[[macos-app-link-scheme-app-id-and-session-hand-over]]"
  - "[[phase-2-choices-that-phase-3-builds-on]]"
tags:
  - server
  - setup
  - security
  - phase-2
---

## Context

Steps C1 and C2 of [[install-and-claim]] build the setup code, the claim ticket and the two routes of setup's first step. Earlier decisions fix the frame:

- Choice 7 of [[install-and-claim-technical-choices]], accepted: 8 characters without look-alikes, an Argon2id hash, a code cancelled after 30 wrong tries, used up when the account is made, and a 30-minute claim ticket for a correct code.
- Choice 9, accepted: the server answers with a stable code, and the app owns the sentence. [[server-skeleton-choices]], accepted: one error shape, one status per code.
- Choices 33 to 37 of [[audit-log-choices]], proposed: an event goes in the transaction of its act.
- **Q's decision of 2026-11-29, accepted:** no limit of wrong tries in a period ([[setup-code-wrong-try-limit]]).

Claude made the other choices below while building the two steps on 2026-11-29 ([[setup-codes-and-claim]]). One agent built them, and a second reviewed them by attacking a running server; the choices include what the review changed. Every row is proposed until Q accepts it, apart from the one marked as Q's.

### How to review

The choices are in six groups, one per sitting. Each row names the option not taken and why. Where the code gives no reason, the row says "Claude's reading".

| Sitting | Group | Choices |
| --- | --- | --- |
| 1 | The setup code | 1 to 10 |
| 2 | One try at a time | 11 to 17 |
| 3 | The claim ticket | 18 to 25 |
| 4 | The routes, the address checks and the error codes | 26 to 34 |
| 5 | Settings, the pool and readiness | 35 to 42 |
| 6 | The admin commands, secrets and the audit log | 43 to 50 |

### Weigh these most

| # | Why |
| --- | --- |
| 9 | No limit in a period is Q's decision. A person on the network can still use up each code with 30 wrong tries, and the admin must make a new one |
| 11 | One check at a time for the whole server. A crowd of tries waits, and after 10 seconds gets `busy`, so a flood delays the rightful person too |
| 14 | A try runs to its end when its client leaves. This closed the review's worst finding |
| 21 | A second correct code gives a ticket of its own, and the earlier tickets stay valid. Tickets are never removed: [[claim-tickets-are-never-removed]] |
| 28 | A request without an `Origin` passes the check of the origin |
| 41 | `/readyz` refuses a database whose migrations are not exactly the program's. An install upgraded in the wrong order is not ready until `admin migrate` runs |
| 44 | `admin setup-code` prints the code alone, and nothing keeps it. The install must print it to the person at once |

## Decision

Build setup codes and the claim on the 50 choices below.

### 1. The setup code

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 1 | A code is 8 symbols of Crockford's Base32: the digits and the capitals without `I`, `L`, `O` and `U`. 40 bits, from 5 random bytes of the system, so each symbol is equally likely. Shown as `XXXX-XXXX` | 12 digits, which choice 7 of [[install-and-claim-technical-choices]] weighed: the prototype and the spec show letters and digits |
| 2 | Typed text is cleaned before it is read: every space, tab, no-break space, hyphen, Unicode dash (U+2010 to U+2015) and minus sign (U+2212) is dropped; small letters count as capitals; `O` reads as `0`, and `I` and `L` as `1` | An exact match: a person may leave out the hyphen, and a text editor may turn it into a dash |
| 3 | Text that is not 8 symbols of the alphabet is refused (`setup_code_malformed`) before any code is looked at, and is no wrong try | Count it: it learns nothing about a code |
| 4 | The hash is Argon2id, version 19, 19,456 KiB of memory, 2 passes, 1 lane, 32 bytes, with a salt of 16 random bytes, of the 8 symbols without the hyphen. These are the lowest values that OWASP's guide recommends, and the `argon2` crate's defaults. A check takes some tens of milliseconds | A higher cost: wrong tries are already bounded to 30 per code, one at a time, so a higher cost would only slow the person with the right code |
| 5 | Only a stored hash with exactly these parameters is checked. Any other is `internal`, logged, and counts nothing | Check any Argon2id hash: a row with a memory cost of gigabytes would make each try take that much memory |
| 6 | The database gives a code its time and its 24 hours (spec decision O4). The server names no time | The server's clock: two clocks ([[database-choices]], choice 11) |
| 7 | Only a try that is checked against the hash counts as a wrong try. A try when the install is claimed, or when no code is open, is not counted | Count every try: a try with no code to guess tells nothing, and counting it would only burn the code that the person is about to make |
| 8 | A replaced code is checked against the open code that replaced it, so typing it is a wrong try | Tell an old code from any other: the server keeps no way to |
| 9 | **No limit of wrong tries in a period. Q's decision of 2026-11-29, accepted** ([[setup-code-wrong-try-limit]]). The error code `too_many_tries` went with it | A limit of 5 in 15 minutes for the whole install, which the first build had: it let one person keep the rightful person out for as long as they liked |
| 10 | The 30th wrong try cancels the code in the same statement that counts it, with the reason `too_many_wrong_tries`. Only that try's event is flagged. Every later try answers `setup_code_expired` unchecked, until someone runs `admin setup-code` | Flag every wrong try: Claude's reading, the flag marks what a person must see, and one guess is not that. The 5th of the window was flagged too, until the window went |

### 2. One try at a time

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 11 | A server checks one try at a time, in the one turn of its `Checks`. So the work of Argon2 that tries can cause is about one core and 19 MiB at a time | Checks side by side: a crowd of tries would take as many cores and as much memory as it liked |
| 12 | A try waits for its turn at most 10 seconds, holding no connection of the pool while it waits, then answers `busy` (503), unchecked and uncounted | A queue without a limit: requests would pile up. Holding a connection while waiting: a queue of tries would take the pool from `/readyz` and the other routes |
| 13 | Inside its transaction a try waits for any lock at most 5 seconds (`lock_timeout`), then answers `busy`, uncounted | Wait for the lock without a limit: a claim that holds it could hold every try |
| 14 | A try that has its turn runs in a task of its own until its transaction ends, and the check runs on a thread that may wait. A client that leaves, the request's 30 seconds and the server's stop do not cut it short. Only the end of the process does, and its transaction then rolls back | Cancel the try with its request, as the first build did. The review found that a client who hung up after sending was checked but never counted |
| 15 | The try's transaction, at PostgreSQL's default level READ COMMITTED: lock the open code (`SELECT ... FOR UPDATE`), ask whether the install is claimed, check the hash, record a wrong try, raise `wrong_tries`, commit. Another try or a claim waits for the lock, and reads the raised count | Ask about the claim before the lock: a try that waited for a claim would not see it |
| 16 | A wrong code and a right code cost the same, one check of the hash. The refusals that check no hash each have an answer of their own, so the time tells nothing that the answer does not | — |
| 17 | `audit::count_within` and the index `audit_event_action_at` are kept, though C1 no longer counts with them. The module's example now shows a limit in a period for step D2 | Remove them: Claude's reading, a limit of wrong sign-ins (D2) may use them |

### 3. The claim ticket

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 18 | A correct code gives a ticket and does not use up the code. Step D1 uses the code, in the transaction that makes the first account. This is accepted choice 7 | — |
| 19 | A ticket is 32 random bytes, its token. The browser holds it as 43 characters of base64 for URLs. The database holds only its SHA-256 digest, and gives it 30 minutes | Keep the token: Claude's reading, a read of the database would give working tickets. A slow hash: Claude's reading, the token has 256 random bits, so a digest is enough |
| 20 | A ticket is valid while it has not expired, and its code is still open and has not expired. A ticket of a code that was replaced, cancelled or used claims nothing | — |
| 21 | A second correct code gives a ticket of its own. The earlier tickets stay valid until they expire. Each issue is an audit event | Replace the earlier ticket: Claude's reading, a person may type the code in two browsers. Tickets are never removed, and whoever holds the code can make any number: [[claim-tickets-are-never-removed]] |
| 22 | The cookie is `__Host-observatory-claim` on https, with `Secure`, and `observatory-claim` on http. Both `HttpOnly`, `SameSite=Strict`, `Path=/`, no `Domain`, and `Max-Age` the seconds left (1800) | `Secure` on http: the local trial runs on `http://localhost`, where a browser may refuse a `Secure` cookie, and the prefix `__Host-` needs `Secure` |
| 23 | The answer's body is `{"ticket_expires_in_seconds":1800}`. The token is only in the cookie | The token in the body: a script of the page could read it |
| 24 | Step D1 finds the ticket through the cookie, locks the ticket's code first (`ticket::lock_the_code_of`) in its transaction, and marks the code used there. Two claims at the same moment then wait on that lock, and the second finds no open code | — |
| 25 | Step E1 asks `ticket::find_valid` for the browser's ticket | — |

### 4. The routes, the address checks and the error codes

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 26 | `GET /api/v1/status` says only whether the install is claimed, which anyone may know. It says nothing about the code | — |
| 27 | A request of the API whose `Host` is not the host and port of `public_address` answers `wrong_host` (421), before any of it is read. A request to another name of the same server, as from a page whose name points at it (DNS rebinding), gets it too | No check: another site's page could reach the API through a name of its own |
| 28 | A request that may change something (any method but `GET` and `HEAD`) and has an `Origin` that is not `public_address` answers `wrong_origin` (403). `Origin: null` is refused. A request without an `Origin` passes | Require an `Origin`: every browser sends one with a `POST`, so such a request comes from a program, and refusing it would stop only a program that has the code anyway |
| 29 | `/healthz` and `/readyz` check neither header, because a health check asks them at the server's own address | — |
| 30 | A request body is JSON, of the type `application/json`. The route of the claim takes at most 1024 bytes, a limit set on that route alone. Anything else is `bad_request`, and the reason is not logged, because it can quote the body | A larger limit: Claude's reading, the claim's body is a few bytes. Step D1's passkey routes need their own, larger limit |
| 31 | Seven new codes, each with one status: `setup_code_malformed` 422, `setup_code_wrong` 403, `setup_code_expired` 410, `already_claimed` 409, `busy` 503, `wrong_host` 421, `wrong_origin` 403. Thirteen in all. One list, `error::ERRORS`, pairs each code with its status | — |
| 32 | Five rules of the database turn into codes when a race breaks them: four mean `already_claimed`, and `setup_code_used_before_it_expires` means `setup_code_expired`. A test holds each name to a rule of the schema | Map every rule to `internal`: the first steps check first, and meet these rules only in a race, where they are the true answer |
| 33 | A database that cannot work at the moment answers `not_ready`: SQLSTATE classes 08, 53 and 57P, 40001, 40P01, and 42P01 (a table missing because the database is not migrated). A lock waited for too long (55P03) is `busy` | `internal` for every fault of the database: the person would read "something went wrong" where waiting helps |
| 34 | Every answer of these routes, and every error, carries `cache-control: no-store` | — |

### 5. Settings, the pool and readiness

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 35 | `[server] public_address` is required: `https://` and a host name, with a port when it is not 443, or `http://localhost` for the local trial. The scheme's own port is dropped. A host that a browser reads as an IP address is refused, because passkeys never work on one | An IP address: passkeys need a host name (spec decision O18). The key was meant for D1 ([[server-skeleton-choices]]); the cookie and the address checks need it now |
| 36 | `[database]` has `host` (required: a host name, an IPv4 address or a bracketed IPv6 address), `port` (5432), `name` (`observatory`) and `password_file` (required, a whole path) | A URL: it can hold a user name and a password |
| 37 | A sentence about a refused value never shows a value that holds `@`, and never the value of `password_file`, where a password could have been typed by mistake | Quote every refused value, as before: a password could reach a terminal or a log |
| 38 | The settings file and a password file are opened first, without waiting (`O_NONBLOCK`), and the opened file is checked: a folder, a named pipe and a socket are refused | Check the path, then open it: the path could be swapped in between. Open without `O_NONBLOCK`: a named pipe would hold the program |
| 39 | `serve` opens a pool of at most 10 connections as the application role, made only when one is needed. It starts while the database cannot be reached. A request waits at most 5 seconds for a connection. Each new connection is closed again unless it is the application role, not a superuser, and unable to act as the owner | Connect at the start: the server would not start until the database did, and `/readyz` could not say why |
| 40 | `serve --local` has no database. `/healthz` answers 200, `/readyz` 503, and every route of the API `not_ready`. It checks no `Host` and no `Origin` | A database for `--local`: it would need settings, which `--local` exists to avoid |
| 41 | `/readyz` is ready only when the server has not begun to stop, has a database, the database answers within 5 seconds, its migrations are exactly the program's, and its audit table is as migrated (`audit::table_faults` finds nothing). Else 503 and one `WARN` line, `the server is not ready`, whose `reason` says which failed | Check the database only: a program older or newer than its database would fail on some request instead, with no sentence |
| 42 | Migration 4 grants the application role `SELECT` on the column `version` of `_sqlx_migrations`, and nothing else of it. A database that has not reached migration 4 gives "no right", which the server reads as "older than the program" | Run the check as the owner: `serve` must never hold the owner's password |

### 6. The admin commands, secrets and the audit log

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 43 | Three commands of the server program: `admin prepare` logs in as PostgreSQL's superuser in the database `postgres`, `admin migrate` as the owner, `admin setup-code` as the application role. The superuser's and the owner's passwords come from files named on the command line, never from the settings, so `serve` never holds them | One command that does all three: it would need every password, and run them where the application's alone would do |
| 44 | `admin setup-code` cancels the open code with the reason `replaced`, makes a new one, and prints it alone on standard output: `XXXX-XXXX` and a line break. Nothing keeps the code | Keep the code to print it again: a stored code is a secret on the disk |
| 45 | `admin setup-code` refuses once the install is claimed, with a sentence that names `observatory reset-admin`. It refuses too when the migrations are not exactly the program's, and says what to run | — |
| 46 | Two runs of `admin setup-code` at once replace one code after the other, each under an advisory lock, and leave one open code | — |
| 47 | The admin commands' exit statuses are those of `serve`: 0 done, 2 for a command line, settings or password file that cannot be used, 1 for anything else. No admin command writes a log line | A status of their own for "claimed": Claude's reading, the program keeps one set of statuses, and the sentence says which fault it was. Step B3 may need to tell them apart |
| 48 | Two new audit actions. `claim_ticket.issued`: a visitor got a ticket, the target, with the code's id as the fact `setup_code`. `setup_code.made`: a command made a code, the target, with the replaced code's id as the fact `replaced`. A wrong try's event holds the facts `wrong_tries` and `cancelled` | No event for a ticket: each ticket can claim the install, so each is worth a record |
| 49 | No code reaches a statement, a log or the audit log: only its hash is compared, in the program. A token reaches a statement only as its digest, as a bound value. A test searches the log and the audit log for both | — |
| 50 | Codes, tokens, typed codes and passwords are wiped from memory when they are dropped (`zeroize`). The bytes of a request that the HTTP library holds are not | Leave them: a dump of memory would hold them |

## Options considered

Each row above names the option not taken for that choice. Two options concern the steps as a whole:

| Option | Why not |
| --- | --- |
| Count wrong tries per caller address, under a higher limit for the whole install | Claude's recommendation to Q on 2026-11-29. Q chose the simpler rule: no limit in a period ([[setup-code-wrong-try-limit]]) |
| Use the code up when it is typed | Turned down in accepted choice 7: a browser closed between steps 1 and 2 would lock the install |

## Consequences

- The work is recorded in [[setup-codes-and-claim]]. The server is described in [[observatory-server]], and migration 4 in [[database]].
- Q reviews these choices before step D of [[install-and-claim]] starts, with [[database-choices]], [[audit-log-choices]], [[host-tool-choices]] and [[app-shell-choices]].
- If a choice changes, the steps that build on it change first: 18 to 25 affect D1 and E1; 26 to 34 affect D and F2 to F4; 35 to 42 affect B3; 43 to 47 affect B3 and D4.
- The spec does not describe the claim ticket or the try limits yet. Step G2 of the plan brings it in line: the cancel after 30 wrong tries, and no other limit.
- Choices of [[server-skeleton-choices]] that this work completes: the public address came in C2, not D1; `/readyz` checks the database from C2; seven new error codes. Each has a dated note there.
