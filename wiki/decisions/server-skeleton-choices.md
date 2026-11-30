---
title: "Server skeleton: choices for settings, errors, logs and stopping"
type: decision
project: observatory
status: accepted
decided-date: 2026-11-29
decided-by: Q
supersedes:
created: 2026-11-28
updated: 2026-11-29
sources:
  - https://docs.rs/axum/0.8.9/axum/
  - https://docs.rs/tower-http/0.7.1/tower_http/request_id/index.html
  - https://docs.rs/tracing-subscriber/0.3.23/tracing_subscriber/fmt/format/struct.Json.html
  - https://docs.docker.com/reference/cli/docker/container/stop/
  - crates/observatory-server/src/lib.rs
  - crates/observatory-server/settings.example.toml
related:
  - "[[install-and-claim]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[server-skeleton]]"
  - "[[observatory-server]]"
  - "[[database-and-the-gate]]"
  - "[[database-choices]]"
  - "[[database]]"
  - "[[setup-codes-and-claim]]"
  - "[[claim-choices]]"
  - "[[app-shell]]"
  - "[[app-shell-choices]]"
tags:
  - server
  - architecture
  - phase-2
---

## Context

Step A3 of [[install-and-claim]] builds the server's skeleton: it starts, reads its settings, answers two health addresses, writes logs and shapes its errors. The plan and the accepted [[install-and-claim-technical-choices|technical choices]] fix the web library (`axum` on `tokio`) and that errors carry a stable code. They leave the details below open. Every later step builds on these details, so they are written down here.

Claude made these choices while building the step on 2026-11-28. They are proposed until Q accepts them. Q was asked on 2026-11-29 and chose to keep them proposed: work continues on them, they stay open to change, and Q is asked again before the app starts to depend on the error shape (step F1 of the plan). Q accepted all ten later on 2026-11-29, with two corrections of wording, to choices 1 and 6, that step A4 had brought to light; the status was proposed until then. Research the same day proved each one in a small trial program under this repository's lint rules.

## Decision

Build the server skeleton on these ten choices.

| # | Subject | Choice |
| --- | --- | --- |
| 1 | Settings file | TOML. Two keys today: where to listen, and the log level. An unknown key is an error. Our own code reads nothing from environment variables, and the install sets no `PG*` variable in the server's container. Was "Nothing is read from environment variables" until 2026-11-29: the database library reads the `PG*` variables itself, and two of them cannot be overridden. |
| 2 | How it starts | `observatory-server serve --config <file>` in an install. `observatory-server serve --local` on one machine, with built-in settings and `--port` to choose the port. Exactly one of the two. |
| 3 | Error answers | Every error answer has one shape: a code and the request's id. The app turns the code into a sentence. Each code has exactly one HTTP status. |
| 4 | Request id | The server makes one for every request and sends it back in a header. An id sent by the caller is dropped. |
| 5 | Logs | One JSON object per line on standard output. A request's line holds the path, the method, the status, the duration and the id. Query strings, headers and bodies are never logged. A reader of the logs that stops reading holds a request up for at most 20 milliseconds, once. After that, lines wait in a queue of 1 MiB, and lines that do not fit are dropped. |
| 6 | Health addresses | `/healthz` says the program runs. `/readyz` says it can do its work; it answers 503 once stopping has begun, and from step C2 when the database cannot be reached. Was "from step A4" until 2026-11-29: step A4 did not connect `serve` to the database. |
| 7 | A request that takes too long | After 30 seconds the server answers 503 with the code `timeout`. |
| 8 | Stopping | On a stop signal the server takes no new connections and lets open requests finish for at most 8 seconds. Then it stops. Whatever starts the server must give it at least 10 seconds to stop. |
| 9 | A program fault inside a request | The person gets 500 with the code `internal`. The fault is one log line with its message and place. |
| 10 | Exit codes | 0 after a clean stop. 2 for a wrong command or a settings file that cannot be used. 1 for anything else. Each failure is one plain sentence that names the fix. |

## Options considered

| # | Other option | Why the choice was preferred |
| --- | --- | --- |
| 1 | YAML or JSON | TOML is the usual format for Rust programs, allows comments, and its reader reports the line and column of a mistake |
| 1 | Environment variables | The plan rules out secrets in the environment, and two places for settings make it unclear which one counts |
| 2 | A default path for the settings file | A path fixed inside the program hides which file is in use. The install's container file names it |
| 3 | The request id only in a header | An error pasted into a support message would lose its id |
| 4 | Keep an id the caller sends | A caller could choose ids that collide with, or imitate, other requests in the logs |
| 5 | Human-readable log lines when run locally | A second format is a second thing to test, and JSON lines read well enough |
| 5 | The request id at the top level of each line | It needs a log formatter written here. The standard one nests it in `span`, where log tools can still reach it |
| 7 | No limit | One stuck request would hold its connection for ever |
| 5 | Wait until a log line is written | Testing showed the server then stops answering when nobody reads its logs, and cannot be stopped |
| 8 | Wait for open requests without a limit | The web library's own stop waits for ever, and a container is killed some seconds after it is asked to stop. Was "Docker kills a container 10 seconds after asking it to stop" until testing on 2026-11-28 measured about 3 seconds with Docker Desktop |

## Consequences

- Later steps add keys to the settings file (the database in A4, the public address for passkeys in D1) and codes to the error list (C2 and D). A new key or code is added in one place each.
- The app (step F1) reads the code and the id from the error answer. The types are generated from the Rust types then.
- A request that the HTTP library cannot read does not get the error shape. The library answers it itself with an empty body, before any of this code runs: 400 for a request line, a header or a body length that is not valid, 431 for more than 100 headers, 414 for an address longer than 65,534 bytes. In an install the https front answers such requests first. Was "three answers" until testing found the other cases.
- The container file of the install (step B2) must set the time a container gets to stop to at least 10 seconds. Docker Desktop on Q's Mac killed the container after about 3 seconds without that setting, before the server had finished.
- The server sets no limit on how long a client may take to send its request. The https front does. The server must not face the internet without it.
- The work is recorded in [[server-skeleton]], and the part is described in [[observatory-server]].
- Found in step A4 on 2026-11-29 ([[database-and-the-gate]]). They were recorded as found, not decided. Q accepted the first two as corrections to choices 1 and 6 later the same day, and the table above now carries them:
  - Choice 1 says nothing is read from environment variables. The database library, `sqlx`, takes the defaults of its connect options from twelve `PG*` variables, and cannot make options without reading them. The server's `db` module sets every value it can over them; `PGHOSTADDR` and `PGOPTIONS` still count. Today `serve` does not reach that code, so the program reads no variable yet. Once `serve` connects to the database (step C2), it will. See [[database]] and choice 39 of [[database-choices]].
  - Choice 6 says `/readyz` answers 503 "from step A4 when the database cannot be reached". Step A4 did not wire the database into `serve`, so `/readyz` checks no database yet. The check moves to step C2, which gives `serve` its pool.
  - The first consequence above names A4 for the database's key in the settings file. That key moves to step C1.
- Found in steps C1 and C2 on 2026-11-29 ([[setup-codes-and-claim]]). Recorded as built, for Q to weigh in [[claim-choices]]; the table above is unchanged:
  - The settings gained `[server] public_address` in step C2, not in D1 as the first consequence says: the claim ticket's cookie and the checks of `Host` and `Origin` need it. `[database]` came in C2 as well, with `host`, `port`, `name` and `password_file`, and is required. So the settings file has seven keys now, not two.
  - Choice 6: `/readyz` checks the database since step C2, as the correction said. It also requires the program's migrations exactly, and an audit table as migrated. `serve --local` has no database, so its `/readyz` answers 503 `not_ready` from the start, and every route of the API answers `not_ready`. Before step C2, `serve --local` answered 200 at `/readyz`.
  - Choice 3: seven new error codes, as the first consequence foresaw: `setup_code_malformed` (422), `setup_code_wrong` (403), `setup_code_expired` (410), `already_claimed` (409), `busy` (503), `wrong_host` (421) and `wrong_origin` (403). Each still has exactly one status, in one list, `error::ERRORS` ([[observatory-server]]).
  - Choice 10: the admin commands use the same exit statuses: 0 done, 2 for a command line, settings file or password file that cannot be used, 1 for anything else.
  - Choice 5: two new log lines: `the server is not ready` at `WARN`, with its `reason`, and `a request failed on a fault` at `ERROR`.
