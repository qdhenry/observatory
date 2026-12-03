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
updated: 2026-12-02
sources:
  - crates/observatory-server/Cargo.toml
  - crates/observatory-server/tests/serve.rs
  - crates/observatory-server/src/recovery.rs
  - crates/observatory-server/src/reset.rs
  - crates/observatory-server/src/api/reset.rs
  - crates/observatory-server/src/http/reset.rs
  - crates/observatory-server/migrations/0006_reset_code.sql
  - crates/observatory-server/tests/database/reset.rs
  - crates/observatory-server/src/sign_in.rs
  - crates/observatory-server/src/http/sign_in.rs
  - crates/observatory-server/tests/database/sign_in.rs
  - crates/observatory-server/src/passkey.rs
  - crates/observatory-server/src/setup/account.rs
  - crates/observatory-server/src/setup/state.rs
  - crates/observatory-server/src/session.rs
  - crates/observatory-server/src/cookie.rs
  - crates/observatory-server/src/http/site.rs
  - crates/observatory-server/src/cli/probe.rs
  - crates/observatory-server/tests/database/resume.rs
  - crates/observatory-server/tests/web_app.rs
  - crates/observatory-server/migrations/0005_session_use_moves_forward.sql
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
  - "[[the-record]]"
  - "[[phase-2-open-points]]"
  - "[[install-guide]]"
  - "[[sign-in-and-out]]"
  - "[[sign-in-choices]]"
  - "[[sign-in-options-in-a-signed-cookie]]"
  - "[[account-screen]]"
  - "[[request-limit-at-the-front]]"
  - "[[refusals-counted-once-an-account-has-two-passkeys]]"
  - "[[where-sign-in-wrong-tries-are-counted]]"
  - "[[a-person-acting-in-no-role]]"
  - "[[first-admin-after-the-claim]]"
  - "[[first-account-with-a-passkey]]"
  - "[[first-account-choices]]"
  - "[[first-account-decisions]]"
  - "[[setup-code-screen]]"
  - "[[setup-code-screen-choices]]"
  - "[[where-the-passkey-ceremony-state-lives]]"
  - "[[install-host-name-after-the-claim]]"
  - "[[invisible-characters-in-names-and-emails]]"
  - "[[setup-state]]"
  - "[[setup-state-choices]]"
  - "[[images-and-start]]"
  - "[[images-and-start-choices]]"
  - "[[deploy]]"
  - "[[company-name-before-sign-in]]"
  - "[[how-a-server-says-setup-is-finished]]"
  - "[[reading-the-setup-state-is-no-use-of-the-session]]"
  - "[[local-trial-cookies-shared-across-ports]]"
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
  - "[[server-route-to-the-internet]]"
  - "[[dev-server-for-the-app]]"
  - "[[account-screen-choices]]"
  - "[[emergency-rule]]"
  - "[[emergency-rule-and-reset-decisions]]"
  - "[[emergency-rule-choices]]"
  - "[[host-name-change-through-the-host-tool]]"
  - "[[reset-choices]]"
  - "[[reset-code-cancelled-after-30-wrong-tries]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[reset-options-held-by-two-browsers]]"
  - "[[sign-in-screen]]"
  - "[[sign-in-screen-choices]]"
  - "[[what-comes-after]]"
  - "[[what-comes-after-choices]]"
  - "[[browser-test-of-the-install]]"
  - "[[keys-and-sign-in]]"
  - "[[who-starts-and-looks-after-the-vault]]"
  - "[[single-sign-on-libraries-and-saml-in-the-first-release]]"
  - "[[model-provider-keys-the-live-test-and-what-leaves-the-server]]"
  - "[[phase-2-leftovers]]"
  - "[[small-choices-left-by-phase-2]]"
  - "[[wrong-reset-code-while-a-reset-holds-the-code]]"
  - "[[interviews]]"
  - "[[checklist-records-and-sample-unit]]"
tags:
  - server
  - rust
  - phase-2
---

## Purpose

The server is the program a company runs. It serves the web app and the API, applies the rules for claiming and signing in, and keeps the audit log and the database code. In an install it runs in a container, behind the https front. Was "It will serve the web app" until 2026-11-29.

Today it is the skeleton that step A3 of [[install-and-claim]] built ([[server-skeleton]]), the database module that step A4 added ([[database-and-the-gate]]), the audit module that step A5 added ([[audit-log]]), setup's first step, which steps C1 and C2 added ([[setup-codes-and-claim]]): the setup code, the claim ticket, the admin commands and two routes of the API. Was "It has no product feature yet" until 2026-11-29. Step E1 added the route that says where setup stands, and the modules `session` and `cookie` ([[setup-state]]). Step B3 added serving the web app and the two probes `healthcheck` and `status`, and the image that holds it ([[images-and-start]], [[deploy]]). Step D1 added the first account, made with a passkey in the transaction that claims the install, and the module `passkey` ([[first-account-with-a-passkey]]). Step D2 added signing in with that passkey and out again, the route that says who is signed in, and the module `sign_in` ([[sign-in-and-out]]). Step D3 added the emergency rule's second proof, a recovery code, and the module `recovery` ([[emergency-rule]]). Step D4 added the reset of the first org admin, with the module `reset`, the admin command `reset-admin`, two routes and migration 6 ([[reset-of-the-first-org-admin]]).

Step G2 checked this page line by line against the code on 2026-12-02, at the end of phase 2. Each value that the check changed keeps its old value beside it, as "was … until 2026-12-02". The last entry of "Known issues" lists what the check could not prove.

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
- Tell a browser where setup stands, through the API (step E1).
- Make the first org admin's account with a passkey, and claim the install with it, through the API, in the module `setup::account` (step D1).
- Check a new passkey against Web Authentication for the install's address, and keep the state between a passkey's two requests, in the module `passkey` (step D1).
- Sign a person in with a passkey and out again, and say who is signed in, through the API, in the module `sign_in` (step D2). It also bounds what a caller who is not signed in can make the server hold, do and write.
- Make, read and use up recovery codes, the emergency account's second proof while single sign-on works, in the module `recovery` (step D3). Phase 2 has no route that makes them: phase 3 calls `recovery::make_set` for the recovery kit.
- Make a reset code, check it, and replace the first org admin's passkeys with a new one, in the module `reset` (step D4).
- Start, find, use and end sessions, in the module `session` (step E1). Since step D1 the claim starts a session. Since step D2 a sign-in starts one and ends the browser's earlier one, a sign-out ends one, and `GET /api/v1/me` uses one. Was "Since step D1 the claim starts a session; no other route calls it but the setup state's, which only reads" until 2026-12-01, and "No route calls it yet but the setup state's, which only reads" until 2026-11-30.
- Serve the packaged web app at its root, from the setting `web_app` (step B3).
- Make and migrate the database, and make a setup code or, since step D4, a reset code, through its admin commands. Was "and make a setup code" until 2026-12-01.
- Ask the running server whether it is ready and whether it is claimed, through `healthcheck` and `status` (step B3).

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
| `observatory-server admin reset-admin --config <file>` | Logs in as the application role, as `setup-code` does. It needs the settings and the database alone: the server need not run. Cancels the open reset code with the reason `replaced`, makes a new one for the first org admin's account, and prints it on standard output once, as `XXXX-XXXX` and a line break, and nothing else. It changes no passkey and no session: the code does, when it is used. Since step D4 |
| `observatory-server healthcheck --config <file>` | Asks the running server's `/readyz`, at the address of `listen` on this machine. Prints `ready`. The container file's health check runs it. Since step B3 |
| `observatory-server status --config <file>` | Asks the running server's `GET /api/v1/status` the same way. Prints `claimed` or `not claimed`. The host tool runs it with `docker compose exec`. Since step B3 |
| `observatory-server --version` | Prints the name and the version |

`serve` takes exactly one of `--config` and `--local`, and `--port` only with `--local`. With a settings file whose `web_app` folder holds no `index.html`, `serve` stops with exit status 2: "The web app's folder … holds no index.html; set web_app in [server] of the settings file … to the folder that nsh package app --target web wrote." (since step B3).

**`serve` checks the passkeys' host at its start** (since step D1, [[first-account-with-a-passkey]]). It stops with exit status 2 when no passkey can be made at `public_address` ("The server cannot make passkeys at …; set public_address in the settings file … to an https address with a host name that browsers take as it is."), and when the stored passkeys were made for another host ("The install's passkeys were made for …, and the public address is …; a passkey works for its own host alone, so set public_address in the settings file … to an address with the host …. A port may change."). It waits at most 1 second for the database to compare them; a database that does not answer by then is compared by `/readyz`. Since step D4 the second sentence goes on: "To keep the new host, run observatory reset-admin, start the server again within the 24 hours of its code, and make a new passkey with the code at the new address." And the passkeys of an account that has an open reset code which has not expired are left out of the comparison (`passkey::relying_party_ids`). So the install's host may change after the claim by one order only: change the address, then reset; see "The reset of the first org admin". Was "So the install's host cannot change after the claim" until 2026-12-01 ([[install-host-name-after-the-claim]]).

**The two probes** (`src/cli/probe.rs`, since step B3) connect to `listen` on the machine itself (`0.0.0.0` becomes `127.0.0.1`, `[::]` becomes `[::1]`; port 0 is refused), and send `Host` with the authority of `public_address`, so the API's check of the address passes. They allow 2 seconds to connect and write, and 8 seconds from the request to the last byte of the answer, as one deadline, so a slow trickle cannot hold them; at most 64 KiB, and no `transfer-encoding`. They read no password file and write no log line. Exit status 0 when the server answered (and, for `healthcheck`, is ready), 1 when it is not ready or did not answer, 2 when the settings file cannot be used. Their sentences: "The server is not ready: /readyz answered … (…); its log line "the server is not ready" says why.", "The server is not ready, so it cannot say whether the install is claimed; its log line "the server is not ready" says why.", and "The server does not answer at … (…); check that it runs, and that listen in the settings file … is its address." Added on 2026-12-02, from the code: these are three of seven sentences. The other four are for a `listen` that ends in `:0` ("… lets the system choose the port (listen ends in :0), so a probe cannot know it; set the port in listen."), for an answer that did not finish within the 8 seconds, for an answer that is not the server's, and, for `status`, for any other answer than 200 and `not_ready` ("The server answered /api/v1/status with … (…); check public_address in [server] of the settings file …."). `status` ends with 0 only for an answer 200 that holds the status of an install; every other answer is 1. A probe that cannot write its line to standard output ends with 1.

An install runs the admin commands in the order `prepare`, `migrate`, `setup-code`. Since step B3 the host tool runs `prepare` and `migrate` in the one-off `admin` container, and `setup-code` with `docker compose exec` in the running server ([[observatory-cli]]). Each may run again: `prepare` and `migrate` then change nothing they did before, and `setup-code` replaces the open code. The superuser's and the owner's passwords are in no setting, so `serve` never holds them. No admin command writes a log line. `reset-admin` runs later, when the first org admin has lost the passkey; since step D4 the host tool runs it in the one-off container `reset`, which has no log ([[observatory-cli]]).

`admin setup-code` refuses:

- once the install is claimed, with a sentence that names `observatory reset-admin`. Since 2026-11-30 it says that the first org admin's account exists, that admin's passkey is the only way in, and a reset of that admin comes with a later version (`observatory reset-admin`); until then it said the admin signs in with the passkey made at the claim, a sign-in that step D2 builds. Since step D4, on 2026-12-01, it says: "The install is claimed already, so it needs no setup code: its first org admin's account exists. If that admin has lost the passkey, run observatory reset-admin for a code that makes a new one.";
- when some migrations have not run, with a sentence that says to run `admin migrate` first;
- when a newer program migrated the database, with a sentence that says this program is the older one.

`admin reset-admin` refuses for the same two faults of the migrations, and until the install is claimed: "The install is not claimed yet, so it has no first org admin to reset; claim it in the browser with the setup code, and run observatory setup-code for a new one."

| Exit status | Meaning |
| --- | --- |
| 0 | `serve` stopped after a stop signal, or an admin command did its work. Also after `--help` and `--version` |
| 2 | The command is wrong, or the settings file or a password file cannot be used. Since step D1 also when `serve` can make no passkey at `public_address`, or the install's passkeys were made for another host |
| 1 | Anything else: the port is in use, the system gives too few files or threads, the database cannot be reached, the install is claimed and `setup-code` refuses, the install is not claimed and `reset-admin` refuses (since step D4), or the database's migrations are not this program's. Also when a probe finds the server not ready or not answering (since step B3; added to this table on 2026-12-02), when the logs cannot be started, and when a new code cannot be written to standard output |

Every failure is one plain sentence on standard error, after `error: `, that says what to do. For a wrong command line the sentence is clap's, followed by the usage. Standard output carries only the log lines, the texts of `--help` and `--version`, the code that `admin setup-code` or `admin reset-admin` prints, and the one line of a probe. Was "and the code that `admin setup-code` or `admin reset-admin` prints" until 2026-12-02: the line of a probe was missing.

Added on 2026-12-02, from the code and `--help`:

- `--superuser` of `admin prepare` has the default `postgres`. Every other option of every command is required, but for `--port`.
- `help` is a command too, at each level: `observatory-server help` and `observatory-server admin help` print what `--help` prints.
- `serve` first asks the system for 16 open files at once (`FILES_TO_START`), and gives them back. It allows the start of its worker threads 10 seconds (`RUNTIME_START_LIMIT`). Each failure is exit status 1, with a sentence.
- `admin setup-code` and `admin reset-admin` open a pool of one connection, and close it at their end.
- A code that is made but cannot be printed stays saved. Nobody knows it, and the next run replaces it.

### Settings file

TOML. `crates/observatory-server/settings.example.toml` is the example, and a test loads it.

| Key | Required | Meaning |
| --- | --- | --- |
| `[server] listen` | Yes | The IP address and port to listen on, such as `0.0.0.0:8080` inside a container |
| `[server] public_address` | Yes | The address people open: `https://` and a host name, with a port when it is not 443, or `http://localhost` for the local trial, with a port when it is not 80. The scheme's own port is dropped. A host that a browser reads as an IP address is refused, because passkeys never work on one. Since step C2. Since step D1 a host name that browsers do not keep as written is refused too, such as a label `xn--` that is no valid Punycode; and once passkeys exist the host must stay the one they were made for, though the port may change |
| `[server] web_app` | No | The whole path of the folder of the packaged web app, which `nsh package app --target web` wrote. In the image it is `/usr/share/observatory/web-app`, and the host tool writes that. Without it, every path that no route has is `not_found`, as before. Since step B3 |
| `[log] level` | No | `error`, `warn`, `info`, `debug` or `trace`. Without it: `info` |
| `[database] host` | Yes | PostgreSQL's host: a host name, an IPv4 address, or an IPv6 address in brackets such as `[::1]`. No URL, user name, password or port. Since step C2 |
| `[database] port` | No | Without it: 5432 |
| `[database] name` | No | The install's database. Without it: `observatory` |
| `[database] password_file` | Yes | The whole path of the file with the application role's password, on one line. Read once, at the start |

The table `[database]` is required: a file without it is refused, also by `serve`. A key the server does not know is an error. The file is read once, at the start. It holds no secret: the superuser's and the owner's passwords are in no setting.

The settings file and a password file are opened first, without waiting, and the opened file is checked: a folder, a named pipe and a socket are refused. A sentence about a refused value never shows a value that holds `@`, and never the value of `password_file`, where a password could have been typed by mistake.

Added on 2026-12-02, from `src/settings.rs`, `src/files.rs` and `src/db.rs`. These checks were missing from the page:

| Key or file | Check |
| --- | --- |
| The settings file | At most 1 MiB (`MAX_FILE_BYTES`), and UTF-8 text. A device is read like a file: `/dev/null` is an empty file |
| `[server]`, `[log]`, `[database]` | Each must be a table. A list in the place of one is an error |
| `listen` | Port 0 is taken, and lets the system choose the port. The probes refuse such a file |
| `public_address` | May end in one `/`, and has no path. The host is kept in small letters: labels of 1 to 63 letters, digits and `-`, at most 253 characters in all. A port is 1 to 65535. `http` is taken for the host `localhost` alone |
| `web_app` | A whole path, one that starts at the root. Whether the folder holds `index.html` is checked when `serve` starts |
| `[database] host` | At most 253 characters. A host name may have `_` in a label. The value is never shown in a sentence |
| `[database] port` | 1 to 65535: 0 is refused |
| `[database] name` | By the rules of `DatabaseName`: at most 63 characters ([[database]]) |
| `[database] password_file` | A whole path. A value of any other type gets the same sentence, which never shows the value |
| A password file | At most 1024 bytes (`PASSWORD_FILE_BYTES`). It holds a password of 32 to 128 characters, each an ASCII letter, a digit, `-`, `.`, `_` or `~`, with at most one line break at its end |

`serve --local` uses built-in settings in place of a file: `listen` is `127.0.0.1` and the port, `public_address` is `http://localhost` with the port, and it has no `web_app` and no database.

### HTTP

| Request | Answer |
| --- | --- |
| `GET /healthz` | 200 `{"status":"ok"}`. The program runs. It checks nothing else |
| `GET /readyz` | 200 `{"status":"ready"}` when the server can do its work, else 503 with the code `not_ready`: see "When the server is ready". Was "It checks no database yet; step C2 adds that" until 2026-11-29 |
| `GET /api/v1/status` | 200 `{"claimed":false}`, or `{"claimed":true}` once the install is claimed. Once true, it never becomes false. It says nothing about the setup code. Since step C2 |
| `POST /api/v1/setup/claim` | Takes `{"code":"K7QM-4XPA"}`, the code as the person typed it. A correct code answers 200 `{"ticket_expires_in_seconds":1800}` and sets the claim ticket's cookie. Else an error answer. Since step C2 |
| `GET /api/v1/setup` | 200 with where setup stands for this browser: see "Where setup stands". Since step E1 |
| `POST /api/v1/setup/account/options` | Takes `{"name":"…","email":"…","organisation_name":"…"}` and the claim ticket's cookie. Answers 200 `{"options":{…},"expires_in_seconds":…}`, the options of a new passkey. Else an error answer: see "The first account and its passkey". Since step D1 |
| `POST /api/v1/setup/account` | Takes `{"credential":{…}}`, the browser's new passkey, and the claim ticket's cookie. Answers 200 `{"session_expires_in_seconds":604800}`, sets the session's cookie and clears the claim ticket's: the install is claimed. Else an error answer. Since step D1 |
| `POST /api/v1/sign-in/options` | Takes `{}`. Answers 200 `{"options":{…},"expires_in_seconds":600}`, the options of a sign-in, and sets the cookie that carries their signed state: see "Signing in and out". Since step D2 |
| `POST /api/v1/sign-in` | Takes `{"credential":{…}}`, the browser's answer, and the options' cookie; since step D3 also `"recovery_code":"…"`, when the account needs one. Answers 200 `{"session_expires_in_seconds":604800}`, sets the session's cookie and clears the options'. Else an error answer. Since step D2 |
| `GET /api/v1/me` | 200 `{"name":"…","email":"…","organisation_name":"…","roles":["org_admin"]}` for a signed-in browser, as a use of its session; `not_signed_in` for any other. Since step D2 |
| `POST /api/v1/sign-out` | Takes `{}`. Answers 204 and clears the session's cookie; the browser's session is ended, if it had one. Since step D2 |
| `POST /api/v1/reset/options` | Takes `{"code":"K7QM-4XPA"}`, a reset code as typed. Answers 200 `{"options":{…},"expires_in_seconds":…}`, the options of a new passkey for the first org admin's account. No cookie. See "The reset of the first org admin". Since step D4 |
| `POST /api/v1/reset` | Takes `{"code":"…","credential":{…}}`, the code again and the browser's new passkey. Answers 200 `{}`: the account's earlier passkeys and sessions are gone. No session and no cookie. Since step D4 |
| Any other path, with `web_app` set | A file of the web app, or an error answer: see "The web app". Since step B3 |
| Anything else | An error answer |

The JSON types are in `src/api.rs`: `Status`, `ClaimRequest`, `ClaimAnswer` and, since step E1, `SetupState`. Since step D1 also `AccountOptionsRequest`, `AccountOptions`, `AccountRequest` and `AccountAnswer`; `options` and `credential` are the passkey library's types, which the TypeScript types give as `Record<string, unknown>`. Since step D2 also `NoFields` (the body `{}`), `SignInOptions`, `SignInRequest`, `SignInAnswer` and `Me`. Since step D3 `SignInRequest` has the optional field `recovery_code`, of the type `TypedRecoveryCode`, which hides itself from `Debug` and is wiped when dropped. Since step D4 also `ResetOptionsRequest` and `ResetRequest`, in `src/api/reset.rs`; the answers to the reset's two routes are `AccountOptions` and `NoFields`. Each refuses a key it does not know. The app reads them through TypeScript types made from them ([[app]]).

A request body is JSON, of the type `application/json`, and each route that takes one sets its own limit: 1024 bytes for the claim (`LARGEST_BODY`), 8 KiB for the fields of step 2 (`ACCOUNT_OPTIONS_BODY`), and 32 KiB for a new passkey (`ACCOUNT_BODY`). Since step D2: 64 bytes for the body `{}` of the sign-in's options and of the sign-out (`NO_FIELDS_BODY`), and 16 KiB for a sign-in's answer (`SIGN_IN_BODY`). Since step D4: 1024 bytes for a reset code (`RESET_OPTIONS_BODY`), and 32 KiB for a reset code with its new passkey (`RESET_BODY`). Was "The route of the claim takes at most 1024 bytes (`LARGEST_BODY`, set on that route)" until 2026-11-30. Any other body is `bad_request`, and the reason is not logged, because it can quote the body.

Every answer of the routes of the API, and every error answer, carries `cache-control: no-store`. The answers of `/healthz` and `/readyz` carry it too (added on 2026-12-02, from `health` in `src/http.rs`). Every answer has the header `x-request-id`. The server makes the id; an id sent by the caller is dropped.

A handler may take 30 seconds (`REQUEST_TIMEOUT`); after that the answer is `timeout`. A handler that stops on a program fault is answered `internal`. An error answer keeps the headers that were set further in, such as `allow` on a 405.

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
- Every stored passkey was made for the host of `public_address` (since step D1). The reason names both hosts, and says to set the public address back to the passkeys' host, or, since step D4, to run `observatory reset-admin` for a new passkey at this host. Since step D4 the passkeys of an account with an open reset code that has not expired are left out.

Otherwise it answers 503 `not_ready`, and writes one log line at the level `WARN`, `the server is not ready`, whose field `reason` says which failed. A stop writes no such line.

Every error answer has this body, and nothing may keep a copy of it (`cache-control: no-store`):

```json
{"error":{"code":"not_found","request_id":"0b9f6c1e-5d0a-4f43-9d0c-2f3f6f0d7c11"}}
```

| Code | Status | When |
| --- | --- | --- |
| `not_found` | 404 | No route has the path |
| `method_not_allowed` | 405 | The path does not take the method. The answer names the methods it takes |
| `bad_request` | 400 | Any other fault of the request, such as a body that is not JSON, is larger than its route's limit (was "larger than 1024 bytes" until 2026-11-30), or has a key the type does not know |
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
| `claim_ticket_expired` | 403 | A request of step 2 from a browser without a valid claim ticket: none, one the server does not know, or one whose 30 minutes are over. Since step D1 |
| `name_malformed` | 422 | The person's name breaks the rules of a name. Since step D1 |
| `email_malformed` | 422 | The work email breaks the rules of an email. Since step D1 |
| `organisation_name_malformed` | 422 | The company's name breaks the rules of a name. Since step D1 |
| `passkey_expired` | 410 | No passkey options wait for the browser's ticket: they were used, they ran out, or the server restarted. Since step D1 |
| `passkey_refused` | 403 | The new passkey failed a check, or its credential id breaks a rule of the database. Since step D1 |
| `passkey_not_discoverable` | 422 | The browser says the new passkey cannot be found without a typed name. Since step D1 |
| `passkey_busy` | 503 | A claim is under way, 32 states of options wait already, or the claim waited 5 seconds for the code's lock. Nothing was made. Since step D1 |
| `claimed_by_you` | 409 | The install was claimed with this browser's own ticket, within its 30 minutes: the browser lost the answer. Since step D1, by Q's decision ([[first-account-decisions]]) |
| `sign_in_expired` | 410 | The browser's cookie holds no sign-in options that this server signed and that still work, or the answer is for other options than its newest: a passkey that passed used them, they ran out after 10 minutes, newer options replaced them, or the server restarted. Since step D2 |
| `sign_in_refused` | 403 | The passkey did not sign the person in. One code for every failure after the options were found, so that no answer tells whether a passkey, an account or a user handle exists. Since step D2 |
| `sign_in_busy` | 503 | The sign-in waited 5 seconds for the lock of the passkey, which another sign-in or a reset held, or 65,536 sign-ins passed in the last 10 minutes. Nothing was written. Since step D2 |
| `recovery_code_required` | 401 | The passkey passed, and the account is the emergency account while single sign-on works, so it needs a recovery code too, and the request had none. The page asks for new options, and the person uses the passkey again, with a code. Since step D2. Was "Until step D3 the server takes none, so this account cannot sign in then" until 2026-12-01 |
| `recovery_code_wrong` | 403 | The passkey passed, the account needs a recovery code, and the one of the request is wrong, was used already or replaced, or has not the form of a code. One code for all of them, so that no answer tells which. Nothing counts these tries. Since step D3 |
| `not_signed_in` | 401 | A request that acts for a person, from a browser that is not signed in: no session cookie, a session the server does not know, or one that ended after 12 hours without use or 7 days in all. Since step D2 |
| `reset_code_malformed` | 422 | A reset: what was typed has not the form of a reset code, which is a setup code's. It is no wrong try. Since step D4 |
| `reset_code_wrong` | 403 | A reset: the code is not the open one. It is a wrong try, and the 30th cancels the code. Since step D4 |
| `reset_code_expired` | 410 | A reset: no reset code is open, or the open one has expired: none was made, it was used, it expired after 24 hours, or it was cancelled after 30 wrong tries. A code that was replaced is a wrong code, as the code that replaced it is open. Since step D4 |

The table has the order of `error::ERRORS` since 2026-12-02: until then the row of `not_signed_in` stood last, and in the list it stands before the three codes of a reset.

Each code has exactly one status. The list `error::ERRORS` pairs them, in the order of the variants of `ApiError`; it is the only place that does. A handler returns `ApiError` and never writes the body itself. Five rules of the database turn into codes when a race breaks them (`error::RULES`): `organisation_one_per_install`, `setup_code_used_once`, `account_one_emergency` and `role_grant_one_by_the_claim` mean `already_claimed`, and `setup_code_used_before_it_expires` means `setup_code_expired`. Since step D1 there are seven (was five until 2026-11-30): `passkey_credential_id_length` and `passkey_credential_id_unique` mean `passkey_refused`. They stand behind the checks of the module `passkey`, so that no answer a client crafts is `internal`. The list has 31 codes since steps D3 and D4 (was 27 earlier on 2026-12-01, after step D2; 22 until 2026-12-01, and 13 until 2026-11-30). The two routes of a reset also answer the four codes of a passkey, `passkey_expired`, `passkey_refused`, `passkey_not_discoverable` and `passkey_busy`, where "claim ticket" and "claim" read as "reset code" and "reset"; and `not_found` while the install is not claimed. Since step D4 two more rules of the database turn into a code when a race breaks them, in `src/reset.rs`: `reset_code_used_before_it_expires` and `reset_code_closed_for_good` mean `reset_code_expired`.

**A new code is one line in `ApiError` and one sentence in `app/wording.ts`.** The app's type check fails until the sentence is there ([[app]]). A new type of a request or an answer takes the one derive line that `typescript` in `src/lib.rs` shows, and `python3 -I scripts/check_generated_types.py --write` then writes its TypeScript type. Each field's doc on such a type is one line, which `ts-rs` copies into the TypeScript.

### Where setup stands

`GET /api/v1/setup` (`src/setup/state.rs`, `src/http/setup.rs`, since step E1, [[setup-state]]). Its choices are proposed in [[setup-state-choices]].

| Row | The answer |
| --- | --- |
| Not claimed, no valid claim ticket | `{"claimed":false,"claim_ticket":false,"signed_in":false,"organisation_name":null,"next_step":null}` |
| Not claimed, a valid claim ticket | `{"claimed":false,"claim_ticket":true,"signed_in":false,"organisation_name":null,"next_step":null}` |
| Claimed, not signed in | `{"claimed":true,"claim_ticket":false,"signed_in":false,"organisation_name":null,"next_step":null}` |
| Claimed, signed in, in phase 2 | `{"claimed":true,"claim_ticket":false,"signed_in":true,"organisation_name":"<the company's name>","next_step":null}` |

- `claimed` uses the condition of `GET /api/v1/status`. `claim_ticket` counts only before the claim, `signed_in` only after it.
- **The company's name goes to a signed-in browser only**, by Q's decision of 2026-11-29 ([[company-name-before-sign-in]]); the statement gives `null` to every other browser.
- `next_step` is the first step of `Step::ALL` (`setup_code`, `account`) that the table `setup_step` does not mark done, for a signed-in browser; `null` when none is open, and for every other browser. In phase 2 it is `null` once the install is claimed ([[how-a-server-says-setup-is-finished]]). A newer server may name a step that an older app does not know.
- **One statement** reads `setup_code`, `organisation`, `claim_ticket`, `session` and `setup_step`, so the answer is one moment's truth. The conditions of "claimed", a valid ticket and a live session are macros shared with `setup`, `setup::ticket` and `session`.
- **It changes nothing**, not even the use of the session ([[reading-the-setup-state-is-no-use-of-the-session]]). It reads the claim cookie and the session cookie, sets no cookie, and sends `cache-control: no-store`. A request must name the public address in `Host`.
- `src/api.rs` writes the four rows' JSON into `app/api/generated/setupStateRows.ts` in a test, which the gate's check of the generated types keeps current.

### The web app

`src/http/site.rs`, since step B3 ([[images-and-start]]). With `web_app` set, the web app is the router's fallback: every route of the API and the two health addresses come first.

| Rule | Value |
| --- | --- |
| The page | `/` gives `index.html`. A folder without `index.html` is `not_found`; no folder is listed, and no path is sent to its trailing slash |
| No fallback | A missing file is `not_found`, never the page |
| The page's cache | `cache-control: no-cache` for `index.html`, `/`, any path ending in `/`, and `manifest.webmanifest`. It relies on each file's etag and time |
| Other files' cache | `cache-control: public, max-age=31536000, immutable` |
| Compressed copies | Brotli, then gzip, chosen by `accept-encoding`; every 200 and 304 has `vary: accept-encoding` |
| Types | `.wasm` is `application/wasm`; also `text/javascript`, `text/css`, `font/ttf`, `text/html`, `application/manifest+json` |
| `/api` | `/api` and every path under it are never a file, and answer `not_found` |
| Methods | GET and HEAD only; else `method_not_allowed` with `allow: GET, HEAD` |
| Whole files | `range`, `if-range`, `if-match` and `if-unmodified-since` are dropped from the request, and `accept-ranges` from the answer, so no answer is 206, 412 or 416. `if-none-match` and `if-modified-since` still give 304 |
| Names | A part of a path over 255 bytes, or a path over 1024 bytes, is `not_found`. The rules read the path after `%`-decoding, so `/index%2Ehtml` is the page and `/%61pi/` is the API; `..` is `not_found` |
| Addresses | No check of `Host` or `Origin` on the files |

Every answer of the web app, its errors included, carries these headers; the server's own routes do not:

| Header | Value |
| --- | --- |
| `content-security-policy` | `default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' blob: data:; font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'` |
| `x-content-type-options` | `nosniff` |
| `referrer-policy` | `no-referrer` |
| `cross-origin-opener-policy` | `same-origin` |
| `cross-origin-resource-policy` | `same-origin` |

`tests/web_app.rs` has 14 tests of these rules, among them that `/healthz` carries no content policy. Was "16 tests" until 2026-12-02: the file holds 14 test functions today, and `src/http/site.rs` has 3 more of its own. A path with a `%` that is not followed by two hex digits is read as it is, and bytes that are not UTF-8 after the decoding read as U+FFFD.

### Setup codes and the claim ticket

The module `setup` holds step 1 of setup (steps C1 and C2, [[setup-codes-and-claim]]). Its choices are proposed in [[claim-choices]].

**The code.** 8 symbols of Crockford's Base32, 40 bits, shown as `XXXX-XXXX`. Typed or pasted text is read leniently, in this order: the wide forms of ASCII (U+FF01 to U+FF5E) count as the ASCII they stand for; Unicode's white space, its format characters and its default-ignorable code points (as of Unicode 17.0) are dropped wherever they stand, and not counted towards the 64 characters a text may have; hyphens and dashes are dropped, the small and vertical forms of dashes among them; small letters count as capitals; `O` reads as `0`, and `I` and `L` as `1`. No step turns one symbol of the alphabet into another. The server does not apply the whole of NFKC, as the app does: the documentation of `src/setup/code.rs` says why. The characters and 51 cases are in `app/api/setup-code-reading.json`, which the server's tests and the app's tests both check ([[setup-code-screen]]). Was "spaces, tabs, hyphens and dashes are dropped, small letters count as capitals, `O` reads as `0`, and `I` and `L` as `1`" until 2026-11-30, when the joining of steps D1 and F2 widened it to match what the app sends. The database holds only its Argon2id hash (version 19, 19,456 KiB, 2 passes, 1 lane), and gives it 24 hours. Only a hash with exactly these parameters is checked.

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

**The claim ticket.** 32 random bytes. The database holds only their SHA-256 digest, and gives the ticket 30 minutes. A ticket is valid while it has not expired and its code is still open and has not expired. The code is not used up: step D1 uses it. A second correct code gives a ticket of its own, and the earlier tickets stay valid until they expire. Tickets are never removed, also not by the claim of step D1, whose `claimed_by_you` reads the claiming ticket's row ([[claim-tickets-are-never-removed]]).

| Cookie attribute | Value |
| --- | --- |
| Name | `__Host-observatory-claim` when `public_address` is https, `observatory-claim` on http |
| `Max-Age` | The seconds the ticket has left: 1800 |
| `Path` | `/` |
| `HttpOnly` | Yes: no script of the page can read the token |
| `SameSite` | `Strict` |
| `Secure` | When `public_address` is https |
| `Domain` | None |

For step D1, `ticket::lock_the_code_of` locks the ticket's code inside the claim's transaction, and `ClaimCookie::clear` (since step E1) makes the browser drop the claim cookie. `ticket::find_valid` finds the browser's ticket; the route of the setup state uses the same condition inside its one statement (was "for step E1, `ticket::find_valid` finds the browser's ticket" until 2026-11-29). Since step E1 the cookie's attributes and the token's form live in the module `cookie`, which the session shares, and the ticket's token has no `==`. Since 2026-11-30 the claim of step D1 calls `lock_the_code_of` and `ClaimCookie::clear` ([[first-account-with-a-passkey]]).

### The first account and its passkey

The modules `setup::account` and `passkey` (`src/setup/account.rs`, `src/passkey.rs`, since step D1, [[first-account-with-a-passkey]]). Their choices are proposed in [[first-account-choices]]; Q's three decisions of 2026-11-30 are facts in them ([[first-account-decisions]]).

Step 2 of setup takes two requests. The first sends the person's name, the work email and the company's name, and gets the options of a passkey. The browser makes the passkey with them. The second sends the passkey, and claims the install. The three fields go with the first request because they are fixed inside the passkey when it is made: a field refused afterwards would leave a passkey on the device for no account.

**`POST /api/v1/setup/account/options`**, in this order:

| # | When | The answer |
| --- | --- | --- |
| 1 | `Host` or `Origin` is not the public address | `wrong_host` or `wrong_origin` |
| 2 | The body is not `{"name":"…","email":"…","organisation_name":"…"}`, or is over 8 KiB | `bad_request` |
| 3 | The server has no database | `not_ready` |
| 4 | The browser sends no claim ticket's cookie | `claim_ticket_expired` |
| 5 | The name, the email or the company's name, checked in that order, breaks its rules | `name_malformed`, `email_malformed` or `organisation_name_malformed` |
| 6 | A claim is under way | `passkey_busy` |
| 7 | The ticket is not valid. For the ticket that claimed the install, within its 30 minutes: `claimed_by_you`. For any other once the install is claimed: `already_claimed`. For a ticket in time whose code is closed: `setup_code_expired`. Else | `claim_ticket_expired` |
| 8 | 32 states of options wait already, for other tickets | `passkey_busy` |
| 9 | Otherwise | 200 `{"options":{…},"expires_in_seconds":…}`, and the state is kept for the ticket, in place of its earlier one |

Each field loses white space at its ends. A name and a company's name have 1 to 200 characters, none of them a control character, a line or paragraph separator, or a character that embeds, overrides or isolates the direction of text (U+202A to U+202E, U+2066 to U+2069). An email has at most 254 characters, exactly one `@` with text on both sides, no white space and none of those characters, a dot after the `@`, and no part that starts or ends with a dot or has two in a row. Nothing is normalised ([[invisible-characters-in-names-and-emails]]).

`options` is the `publicKey` member of `navigator.credentials.create`, in the JSON form of Web Authentication Level 3, so `PublicKeyCredential.parseCreationOptionsFromJSON` reads it. `expires_in_seconds` says how long the options work: 600 at most, never past the end of the ticket or of its setup code.

| The options ask for | Value |
| --- | --- |
| The relying party | Its id is the host of `public_address`; its name is "Observatory" |
| The user | The account's id as the user handle; the work email as the name the browser shows; the person's name as the display name |
| A discoverable credential | Required |
| User verification | Required |
| Attestation | `none` |
| Algorithms | ES256, ES384, RS256, in that order |
| Time for the person | 300 seconds |

**`POST /api/v1/setup/account`**, in this order:

| # | When | The answer |
| --- | --- | --- |
| 1 | `Host` or `Origin` is not the public address | `wrong_host` or `wrong_origin` |
| 2 | The body is not `{"credential":{…}}`, or is over 32 KiB | `bad_request` |
| 3 | The server has no database | `not_ready` |
| 4 | The browser sends no claim ticket's cookie | `claim_ticket_expired` |
| 5 | No options wait for the ticket. While a claim is under way: `passkey_busy`. For a ticket that is not valid: its refusal, as in row 7 above. Else | `passkey_expired` |
| 6 | The passkey fails a check. The state of the options is used up from here on, whatever follows | `passkey_not_discoverable`, or `passkey_refused` with a log line |
| 7 | The claim's transaction waits more than 5 seconds for the code's lock | `passkey_busy` |
| 8 | In the transaction, the ticket is no longer valid, or the install is claimed | The ticket's refusal, or `already_claimed` with the event `install.claim_lost` for a lost race |
| 9 | The credential id breaks a rule of the database | `passkey_refused` |
| 10 | A fault of the database or the server | `not_ready` or `internal` |
| 11 | Otherwise | 200 `{"session_expires_in_seconds":604800}`; the session's cookie is set and the claim ticket's cleared |

`credential` is what `PublicKeyCredential.toJSON()` gives for the new passkey: `id`, `rawId`, `type`, `response.clientDataJSON`, `response.attestationObject`, `response.transports` and `clientExtensionResults`. Members the server does not use, such as `response.publicKey`, may be there.

**The checks of a passkey.** Each step of section 7.1 of Web Authentication Level 3 is mapped, in the documentation of `src/passkey.rs`, to the library or to the module. The module adds what the library lacks: an answer with a `topOrigin` is refused (the server's pages are never framed); a credential id has 1 to 1023 bytes; the key's curve fits its algorithm (ES256 on P-256, ES384 on P-384, RS256 on RSA); and a browser that says the passkey is not discoverable (`credProps.rk` is `false`) is refused. Synced passkeys are taken (Q's decision). A refusal is one word of `passkey::Refused`, never a fault: no answer a client crafts makes the server answer `internal`.

**The state between the two requests** (`passkey::Ceremonies`):

- It waits in the server's memory, under the SHA-256 digest of the claim ticket's token. A browser reaches only its own. A ticket holds one state; new options replace the earlier ones.
- It is used once: the answer takes it out before anything is checked, so a second answer finds nothing.
- It waits 600 seconds at most, never past the end of the ticket or its code.
- At most 32 states wait at once. New options drop the states of every other setup code; a claim that commits drops every state.
- **While a claim runs**, from the moment it takes its state until its task ends, failure and panic included, new options and an answer for which no options wait get `passkey_busy`. New options then would make a second passkey of the same user handle, which a device keeps in place of the one the claim stores.
- A restart loses every state, and a second server process would not see them ([[where-the-passkey-ceremony-state-lives]]).

**The account's id** is the first 16 bytes of the SHA-256 of a fixed text and the setup code's id, as a UUID of version 8. Every ticket of one code gives the passkey the same user handle, so a second try replaces the first on the device.

**The claim's transaction**, at READ COMMITTED, waiting at most 5 seconds for a lock: lock the setup code through the ticket; check that the install is not claimed; write the organisation, the person, the account with its emergency mark, the passkey, and the grant of `org_admin`; mark the code used and both steps done; start the session; record `install.claimed`; commit. A failure at any step writes nothing, and the code still works with the same ticket. Once the transaction has begun, the claim runs to its end in a task of its own, also when the browser goes away or the request runs out of time. After the commit the answer sets the session's cookie (`__Host-observatory-session` on https, `observatory-session` on http, `Max-Age=604800`) and clears the claim ticket's (`Max-Age=0`). The browser then gets row 4 of `GET /api/v1/setup`.

**The events of the claim.**

| Event | Recorded | Who, and to what | Facts | Flagged |
| --- | --- | --- | --- | --- |
| `install.claimed` | In the claim's transaction | The new person, through the API, in no role; the account | The ids `setup_code`, `claim_ticket`, `organisation`, `passkey`, `role_grant`, `session`; the word `role` (`org_admin`); the number `algorithm`; the flags `emergency`, `backup_eligible`, `backed_up` | Yes |
| `install.claim_lost` | On the pool, after the rollback of a claim whose passkey passed and which found the install claimed | A visitor, through the API; the claim ticket | The id `setup_code` | Yes |

Every other refusal records no event; a refused passkey is a log line. A browser with a stale cookie, after the claim, has no state of options, is refused `already_claimed` before any transaction, and records nothing.

**A lost answer.** The browser whose claim won but which did not get the answer still holds its claim ticket. Within that ticket's 30 minutes both routes answer it `claimed_by_you`, and give no session again: the person signs in with the passkey they made, once step D2 builds the sign-in. The event `install.claimed` names the ticket.

**What a caller can make the server do.** A request without the claim ticket's cookie is refused before anything but its body is read. With a cookie, the options request reads the ticket in one statement; an answer is checked against its options before any transaction. One ticket keeps at most one state of about one kilobyte. An answer costs one check of a signature and, once per state, one transaction of a dozen statements.

**The stored passkey** is `{"form":1,"relying_party_id":"…","library":"webauthn-rs 0.6","passkey":{…}}` in `passkey.credential` ([[database]]). `passkey::relying_party_ids` reads the relying parties back, for `serve` and `/readyz`.

**For later steps.** Built in step D4 on 2026-12-01: the reset uses `RelyingParty::start_registration` with the account's existing id, and `passkey::Ceremonies` with a key made from the open reset code's id. The note read, until then: Step D4 can use `RelyingParty` and `passkey::Ceremonies`, with a key of its own. Was "Steps D2 and D4" until 2026-12-01: step D2 uses `RelyingParty`, but keeps its state in a signed cookie, not in `Ceremonies`.

### Signing in and out

The modules `sign_in` and `passkey` (`src/sign_in.rs`, `src/passkey.rs` under "Signing in", `src/http/sign_in.rs`, since step D2, [[sign-in-and-out]]). Their choices are proposed in [[sign-in-choices]]; Q's decision of 2026-12-01 is a fact in them ([[sign-in-options-in-a-signed-cookie]]). **Read the module documentation of `src/sign_in.rs` before you change a sign-in.**

A sign-in has no typed name, and takes two requests. The first gets the options for `navigator.credentials.get`. The browser offers the passkeys it holds for the install, and the person picks one. The second sends the browser's answer, which names the account by the passkey's user handle.

**`POST /api/v1/sign-in/options`** takes the body `{}`. It reads nothing from the database, and the server keeps nothing: the cost is a challenge from the random source and one HMAC. It is answered before the claim too.

| The options ask for | Value |
| --- | --- |
| `allowCredentials` | Empty: the browser offers every passkey it holds, and a visitor learns no credential id |
| User verification | Required |
| The relying party | The host of `public_address` |
| Time for the person | 300 seconds |
| Extensions | None |
| `mediation` | Not sent: the app signs in from a button press, so the page calls `navigator.credentials.get({ publicKey: PublicKeyCredential.parseRequestOptionsFromJSON(options) })` with no `mediation` |

**The state between the two requests** lives in the browser, by Q's decision of 2026-12-01, and never in the server's memory.

| Part | Value |
| --- | --- |
| The cookie | `__Host-observatory-sign-in` on https, `observatory-sign-in` on http; `HttpOnly`, `SameSite=Strict`, `Path=/`, no `Domain`, `Secure` on https; `Max-Age=600` |
| Its value | The state as JSON and its HMAC-SHA-256, in letters, digits and `-_.` only; about 700 characters |
| The key | 32 random bytes that the server makes when it first needs them, and never writes anywhere (`sign_in::Sealer`). It is wiped when dropped |
| Reading | Nothing is read before the signature has passed. The signature is compared in constant time. At most 2048 characters are read (`LONGEST_SEALED`) |
| Its end | 600 seconds (`passkey::LIFETIME`), inside the signed value, on a clock of the server that never goes back |
| A restart | A new key: every older cookie is `sign_in_expired`. A second server process would not take the first one's ([[where-the-passkey-ceremony-state-lives]]) |
| One a browser | New options replace the cookie; an answer for the older ones is `sign_in_expired` |
| Used once | For a passkey that passes. The server remembers the digest of that challenge until its options end: 48 bytes each, at most 65,536 (`USED_ROOM`), about 3 megabytes. A refused answer uses nothing up |

Was "in the server's memory, at most 4096 states, the oldest giving way" in the first build, until 2026-12-01: a flood of requests for options then pushed real people's options out. The page holds options from the moment the sign-in screen shows, and asks for new ones when fewer than 300 seconds are left.

**`POST /api/v1/sign-in`**, in this order:

| # | When | The answer | Recorded |
| --- | --- | --- | --- |
| 1 | `Host` or `Origin` is not the public address | `wrong_host` or `wrong_origin` | — |
| 2 | The body is not `{"credential":{…}}` of an assertion, with or without the text `recovery_code` (since step D3), or is over 16 KiB | `bad_request`; the state is not used | — |
| 3 | The server has no database | `not_ready` | — |
| 4 | No cookie of a sign-in's options; one that this server did not sign, as after a restart; one that ran out, also while the sign-in waited for a connection or a lock; or one whose answer passed already | `sign_in_expired` | — |
| 5 | The client data cannot be read, is no sign-in's, is for another challenge, names a frame, or the answer names no account | `sign_in_expired` for another challenge, `sign_in_refused` for the rest | A log line |
| 6 | No passkey has the credential id under the account of the user handle | `sign_in_refused` | A log line |
| 7 | The passkey fails a check of section 7.2 of Web Authentication Level 3 | `sign_in_refused` | A log line, and the flagged event `account.sign_in_refused`, at most 10 for one account in 24 hours |
| 8 | The account needs a recovery code, and the request has none (`every_proof`) | `recovery_code_required` | A log line, and the flagged event `account.emergency_sign_in`, at most 10 refused ones for one account in 24 hours |
| 9 | The account needs a recovery code, and the one of the request is wrong, used already, replaced, or not of a code's form | `recovery_code_wrong` | As row 8 |
| 10 | The transaction waited 5 seconds for a lock, or the memory of answers that passed is full | `sign_in_busy`; nothing of the sign-in is written | For the emergency account, once its passkey passed: the flagged event `account.emergency_sign_in` with the reason `not_finished`, within the bound of row 8. Else nothing |
| 11 | Otherwise | 200 `{"session_expires_in_seconds":604800}`; the session's cookie is set and the options' cleared | The event `account.signed_in`; for a sign-in with a recovery code, the flagged event `account.emergency_sign_in` in its place |

The table has eleven rows since step D3. Until 2026-12-01 it had ten: row 8 read "The proofs are not all given (`every_proof`) | `recovery_code_required` | The flagged event `account.emergency_sign_in`", there was no row for a wrong code, and a busy sign-in recorded nothing.

`credential` is what `PublicKeyCredential.toJSON()` gives for the passkey that answered: `id`, `rawId`, `type`, `response.clientDataJSON`, `response.authenticatorData`, `response.signature`, `response.userHandle` and `clientExtensionResults`. Members the server does not use, such as `authenticatorAttachment`, may be there.

**The transaction.** Rows 6 to 11 (was 6 to 10 until 2026-12-01) run in one transaction at READ COMMITTED that waits at most 5 seconds for a lock: find the passkey by its credential id and its account, and lock its row (`FOR UPDATE`); check that no answer to these options passed already, and the answer against the passkey; then, for a refusal, count and record its event; for an answer that passed, remember its challenge, check the recovery code of an account that needs one and use it up (`recovery::use_up`, since step D3) and, once every proof is given, write the passkey's new counter and flag BS, end the browser's earlier session, start the new one, and record the sign-in; commit. The lock of the passkey's row orders every sign-in with one passkey, so the stored counter never goes back. Once the transaction has begun, the sign-in runs to its end in a task of its own, also when the browser goes away. The session's cookie is set after the commit.

**The checks of the answer.** The documentation of `src/passkey.rs` maps each of the 25 steps of section 7.2 to the library or to the module. `RelyingParty::identify` runs before the database is asked anything: the client data is UTF-8 JSON without a byte order mark, of the type `webauthn.get`, for the options' challenge, with no `crossOrigin: true` and no `topOrigin`, and the user handle is the 16 bytes of an account's id. The library checks the origin, the relying party, that the person was present and verified, the signature, the backup flags (BE must be as stored; BS may change) and the signature counter (when the answer's or the stored one is not 0, the answer's must be greater). A refusal is one word of `passkey::SignInRefused`, never a fault. A stored passkey whose `form` this program does not write is a fault, `internal`.

**One code for every failure of the passkey.** Rows 5 to 7 answer `sign_in_refused` whatever failed. The one other answer, `sign_in_expired` for another challenge, comes from the browser's own state, before the database is asked anything. The time of an answer can tell more, about a millisecond; to use that, a caller must hold a credential id and an account's id, which the server never shows.

**The browser's earlier session.** A sign-in ends the session whose cookie the browser sends, in the same transaction, whoever's it was; the event names it (`ended_session`).

**The emergency rule** (since step D3, [[emergency-rule]]; its choices are proposed in [[emergency-rule-choices]]). `every_proof` is the one place that decides whether every proof of a sign-in has passed, once the passkey has. The passkey is every proof, except for the account with the emergency mark while the setting `single_sign_on_works` is on: that account needs an unused recovery code too. Phase 2 has no way to turn the setting on but the tests, and no way to make recovery codes but `recovery::make_set`.

| Part | Value |
| --- | --- |
| Both proofs, in one request | The passkey's answer and the recovery code come together. The session starts only after both passed, in the transaction that uses the code up: a fault after the use leaves the code unused, and no session |
| The passkey first | The code is looked at only once the passkey passed every check. A caller without the passkey learns nothing of the rule |
| After `recovery_code_required` | The options are used: they work once for a passkey that passes. The page asks for new options, and the person uses the passkey again, now with a code |
| One answer for every code that does not pass | `recovery_code_wrong`: a wrong code, one that was used or replaced, and a text that is no code |
| A code for an account that needs none | Ignored, and not used up |
| The counter and the flag BS | Written only once every proof has passed |
| Every attempt is one flagged event, up to the cap of refused ones | `account.emergency_sign_in`. A sign-in with a code records it in place of `account.signed_in`, always. A refused attempt records it too, but at most 10 of one account in any 24 hours (`RECORDED_EMERGENCY_REFUSALS`), by Q's decision of 2026-12-01 ([[emergency-rule-and-reset-decisions]]). The last one recorded carries the flag `later_refusals_not_recorded`. Beyond the cap a refused attempt is a log line only |
| An attempt that did not finish | Once the emergency account's passkey has passed, a sign-in that ends busy or in a fault, or whose task ends without an answer (since 2026-12-02), saves nothing in its transaction. It records one event afterwards, on the pool, with the reason `not_finished`, within the same cap; beyond the cap it writes the log line of a refusal with that word. Before it records, it asks whether the audit log holds an event of this request's id already (`audit::recorded_in_request_within`): a commit whose answer was lost has saved the sign-in's own event, and one attempt is one event |
| No tries are refused for their number | The cap bounds what is written, not what is tried: the 11th wrong code is checked as the first was, and the right code signs in |

Until 2026-12-01 this paragraph read: "Today the passkey is every proof, except for the account with the emergency mark while the setting `single_sign_on_works` is on: that sign-in is refused with `recovery_code_required`, and records `account.emergency_sign_in` in its own transaction. The counter is not written then. Step D3 builds the recovery code there."

**No limit on wrong tries; bounds instead.** No count refuses a sign-in: a passkey cannot be guessed, and such a limit would let a stranger keep the only org admin out ([[setup-code-wrong-try-limit]]). What a caller who is not signed in can cause is bounded: a request for options keeps nothing; an answer needs a cookie that this server signed, then costs at most one check of a signature and one transaction of a few statements; and the audit log takes at most 10 refusals for one account in any 24 hours (`RECORDED_REFUSALS`, `RECORDED_REFUSALS_WITHIN`), counted with `audit::count_on_within` under the lock of the passkey's row. Beyond that, and for a refusal that names no known account, a refusal is a log line only. The count is of the account, and an account has one passkey in phase 2 ([[refusals-counted-once-an-account-has-two-passkeys]]). Proposed ([[where-sign-in-wrong-tries-are-counted]]). A flood of requests is the front's or the network's to stop ([[request-limit-at-the-front]]). Since step D3 a refused emergency sign-in has a bound of its own, 10 in the same period, counted in the same way with `audit::count_by_a_visitor_on_within`; a sign-in that passed is always recorded.

**The events of a sign-in and a sign-out.**

| Event | Who, and to what | Facts | Flagged |
| --- | --- | --- | --- |
| `account.signed_in` | The person, through the API, in no role; the account | The ids `passkey`, `session`, and `ended_session` when one was ended; the flag `backed_up` | No |
| `account.sign_in_refused` | A visitor; the account | The id `passkey`; the word `reason` | Yes |
| `account.emergency_sign_in`, refused | A visitor; the account | The id `passkey`; the word `reason`: `recovery_code_needed`, `recovery_code_wrong` or `not_finished` (the last two since step D3); on the last one recorded in the period, the flag `later_refusals_not_recorded` | Always |
| `account.emergency_sign_in`, signed in (since step D3) | The person, in no role; the account | The facts of `account.signed_in`; the id `recovery_code` of the row it used up; the number `recovery_codes_left` | Always |
| `account.signed_out` | The person, in no role; the account | The id `session` | No |

No event holds a challenge, a credential, a signature, a token, a recovery code or a typed value: the id of a recovery code is the id of its row.

**`POST /api/v1/sign-out`** takes the body `{}`. It removes the session of the browser's cookie with `session::end`, whether or not it had ended, and records `account.signed_out` when it removed one, in one transaction. The answer is 204 with the session's cookie cleared, also when the browser had no session. A page of another site cannot make the browser sign out: the route takes `POST` alone, the address check refuses another `Origin`, and the browser does not send the cookie, `SameSite=Strict`, with a request that another site starts.

**`GET /api/v1/me`** uses the session (`session::use_live`, on a connection of the pool, as a statement of its own), so the session lasts 12 more hours, never beyond its 7 days. Then it reads the person's name, work email, company and roles, the roles in the order of their names. A browser without a live session gets `not_signed_in`.

### Recovery codes

The module `recovery` (`src/recovery.rs`, since step D3, [[emergency-rule]]). Its choices are proposed in [[emergency-rule-choices]]. **Read the module documentation of `src/recovery.rs` before you change how a code is made, found or checked. A code that was made under older Argon2 parameters must keep working.**

| Part | Value |
| --- | --- |
| A code | 16 symbols of the setup code's alphabet, shown in four groups, such as `K7QM-4XPA-9D2H-TR5W`: 80 random bits. The first 4 symbols find it; the other 12 prove it |
| What a person types | Read as a setup code is, with the same functions; at most 64 characters once white space and unseen characters are dropped |
| A set | `make_set` makes ten codes (`CODES_IN_A_SET`), no two with the same finding part, under an advisory lock (`MAKE_LOCK`). A new set ends every unused code of the account, by writing it as used: the application may not delete a code |
| The hash | Argon2id, version 19, as a PHC string, of all 16 symbols. A new code takes `recovery::PARAMETERS`: 19 MiB, 2 passes, 1 lane, the recovery code's own constant |
| The salt | The first 16 bytes of the SHA-256 of a fixed text, the account's id and the finding part. So a typed code tells the server which salt its stored hash has |
| Finding a code | One statement finds the account's unused code whose hash has that salt, the fifth part of the PHC string, and locks its row. The cost in the hash is not compared |
| Checking a code | With the cost that its own hash names, when that lies between `LOWEST` (19 MiB, 2 passes, 1 lane) and `HIGHEST` (256 MiB, 16 passes, 4 lanes), on a thread that may wait. A row outside the bounds is a fault, `internal`, not a wrong code |
| Using a code up | `use_up` writes the time of the use, in the sign-in's transaction. The trigger `recovery_code_use` keeps a used code used |

| Function | What it does |
| --- | --- |
| `make_set(transaction, account)` | A new set for the account, in the caller's transaction. It records no audit event and writes no log line: the caller does. Nothing in phase 2 calls it but the tests; phase 3 calls it for the recovery kit |
| `RecoveryCode::read(typed)`, `Typed::read` | A typed code, or the three things a request can bring: nothing, an unreadable text, a code |
| `use_up(transaction, account, code)` | The id of the row it used up, or nothing for a code that does not pass |
| `unused(transaction, account)` | How many unused codes the account has |
| `RecoveryCode::reveal` | The code's text, for the one caller that shows a new set to its person |

**A code outlives the cost it was made with.** A setup code lives 24 hours, so its hash is checked only at the program's exact cost. A recovery code lies in a kit for years. So a change of `PARAMETERS` needs no migration and ends no code. `LOWEST` must never be raised, and `HIGHEST` never lowered below a cost that codes were made with; a test holds `PARAMETERS` between the two.

**What a wrong code costs.** Only a sign-in whose passkey passed reaches `use_up`. A code whose finding part matches no unused code costs one statement and no hash. A code whose finding part matches costs one check of the hash, under the locks of the passkey's row and the code's row. Nothing counts wrong codes. The time of an answer tells a holder of the passkey whether the first 4 symbols they sent are those of an unused code, and nothing of the other 12.

**No secret in a log.** A `RecoveryCode` hides itself from `Debug`, has no `Display`, and is wiped when dropped. No statement takes a code: the lookup binds the salt of a hash.

### The reset of the first org admin

The module `reset` (`src/reset.rs`, `src/api/reset.rs`, `src/http/reset.rs`, since step D4, [[reset-of-the-first-org-admin]]). Its choices are proposed in [[reset-choices]]. **Read the module documentation of `src/reset.rs` before you change a reset. The reset code reaches no log.**

Someone on the server runs `admin reset-admin`, which prints a code once. The person types it in the browser and makes a new passkey, in two requests. A reset starts no session and sets no cookie: the person then signs in with the new passkey, so every rule of the sign-in holds after a reset too.

**The code.** A reset code has a setup code's form, and the same type, `SetupCode`, makes, reads, hashes and checks it. The table `reset_code` holds its Argon2id hash, gives it its time and its 24 hours, and keeps at most one code open ([[database]]). It names the account that it resets: the first org admin's.

**A request, in order.** Both requests check the code first, in the same way.

| # | When | The answer | A wrong try? |
| --- | --- | --- | --- |
| 1 | What was typed has not the form of a code | `reset_code_malformed` | No |
| 2 | The request waited 10 seconds for its turn (`QUEUE_WAIT`) | `passkey_busy` | No: the code is not checked |
| 3 | The install is not claimed | `not_found` | No |
| 4 | No code is open, or the open code has expired | `reset_code_expired` | No |
| 5 | The code is wrong | `reset_code_wrong` | Yes: the event `reset_code.wrong_try`, and `wrong_tries` rises. The 30th cancels the code |
| 6 | The code is right | The request goes on | No |

`POST /api/v1/reset/options` goes on, still in its turn:

| # | When | The answer |
| --- | --- | --- |
| 7 | A reset is under way | `passkey_busy` |
| 8 | The code is no longer open: a reset used it, or it was replaced, since row 6 read it | `reset_code_expired` |
| 9 | Otherwise | 200 with the options |

`POST /api/v1/reset` goes on:

| # | When | The answer |
| --- | --- | --- |
| 10 | No options wait for the code: they were used, they ran out, or the server restarted | `passkey_expired`, or `passkey_busy` while a reset is under way |
| 11 | The new passkey fails a check of the module `passkey` | `passkey_refused` or `passkey_not_discoverable`, and one word in the log |
| 12 | In the transaction, the code is no longer open | `reset_code_expired` |
| 13 | The transaction waited 5 seconds for a lock (`LOCK_WAIT`) | `passkey_busy`; nothing is written |
| 14 | Otherwise | 200 `{}` |

**What a caller learns.** Rows 1 to 5 come before anything of the account is read, and say only whether the install is claimed and whether a reset code is open. That a reset is under way (rows 7 and 10) is told only to a caller whose code passed row 6. The options of row 9 carry the account's id, the person's name and their work email, as a passkey shows them. No answer names a passkey.

**The limit: 30 wrong tries of a code**, and no limit in a period, as for a setup code ([[setup-code-wrong-try-limit]]). A wrong try in either request counts. The server checks one code at a time, in the turns of `reset::Resets`; once a check has its turn, it runs in a task of its own to its end. A stranger can use a code up with 30 wrong tries, and can tell when a code is open, because rows 4 and 5 differ ([[reset-code-cancelled-after-30-wrong-tries]]).

**The state between the two requests** waits in the server's memory, in `passkey::Ceremonies` inside `Resets`. Its key is made from the open code's id, so one code holds one state, and new options replace the earlier ones. At most one state waits (`ROOM`). A state is used once, waits at most 600 seconds and never past the end of the code, and a restart loses it ([[where-the-passkey-ceremony-state-lives]]).

**No options once a reset has begun.** The new passkey is made for the account's existing id, so its user handle stays the same, and a device that held the earlier passkey replaces it with the new one. Options that are answered while a reset runs, or after it, would lock the person out: the browser would make a second passkey, which the device keeps in place of the one that the reset stores. Three rules keep that from happening, and all three hang on the turn:

- A reset counts itself under way while it still holds the turn of its code's check, and until its task has ended.
- Options keep their turn from the check of their code until their state is kept, so no reset begins in between.
- Options ask again whether the code is open, after they saw that no reset is under way.

The count of resets under way is this server's own; a second server process would not see it. Options that two browsers already hold cannot be taken back ([[reset-options-held-by-two-browsers]]).

**The reset's transaction**, at READ COMMITTED, waiting at most 5 seconds for a lock:

1. Lock the code by its id (`FOR UPDATE`), when it is still open and has not expired.
2. Delete every passkey of the account. This waits for a sign-in that holds the lock of one.
3. End every session of the account (`session::end_all_of`).
4. Store the new passkey.
5. Mark the code used.
6. Record the event `account.reset`.
7. Commit.

A failure at any step rolls everything back: the old passkeys and sessions still work, and the code still works. The state of the options is used up all the same. Two resets at the same moment with one code end with exactly one. A sign-in that waited for a reset that committed finds no passkey, and is `sign_in_refused`. Once its transaction has begun, a reset runs to its end in a task of its own. **A reset leaves the account's recovery codes as they are**, by Q's decision of 2026-12-01 ([[emergency-rule-and-reset-decisions]]).

**The events.**

| Event | Who, and to what | Facts | Flagged |
| --- | --- | --- | --- |
| `account.reset`, asked for | The server, by a command; the account | The word `stage`, `code_made`; the id `reset_code`; the id `replaced`, when an open code was cancelled | Always |
| `account.reset`, happened | A visitor; the account | The word `stage`, `passkey_replaced`; the ids `reset_code` and `passkey`; the numbers `passkeys_removed`, `sessions_ended` and `algorithm`; the flags `backup_eligible` and `backed_up` | Always |
| `reset_code.wrong_try` | A visitor; the code | The number `wrong_tries`; the flag `cancelled` | For the 30th |

**A renamed install.** The order is: change the address first, then reset. A reset before the rename would make a passkey for the old host. So a passkey of another host stops neither `serve` nor `/readyz` while its account has an open reset code that has not expired (`passkey::relying_party_ids` leaves such passkeys out). `admin reset-admin` needs the database alone, not a running server. The reset at the new address then removes those passkeys. When the code ends unused, `/readyz` is not ready again, and `serve` refuses at its next start, until a new code is made. Proven on the server only ([[install-host-name-after-the-claim]], [[host-name-change-through-the-host-tool]]).

**No secret in a log.** The typed code goes into no statement and no log line. `ResetOptionsRequest` and `ResetRequest` hide the code from `Debug` and wipe it when dropped. A refused passkey is told by one word. `admin reset-admin` prints the code on standard output, which the host tool reads from a container that has no log ([[observatory-cli]]).

### Sessions

The module `session` (`src/session.rs`, since step E1, [[setup-state]]). Its choices are proposed in [[setup-state-choices]].

**The token.** 32 random bytes from the operating system, as a claim ticket's, sent as 43 characters of URL-safe base64 without padding. The table `session` holds only its SHA-256 digest. Its `Debug` form hides it, its bytes are wiped when it is dropped, and it has no `==`. It is a type of its own, so a ticket's token cannot be given where a session's is asked for.

**The cookie.** `__Host-observatory-session` on https, `observatory-session` on http. `Max-Age` is the seconds until the session's 7 days end, 604,800 when it starts, and is not written again at a use. `Path=/`, `HttpOnly`, `SameSite=Strict`, no `Domain`, and `Secure` on https.

**Its life.** The database gives a session its start and its end: 7 days at most, and 12 hours without use. `find_live` and `use_live` ask for a session with the trigger `session_use`'s two conditions, word for word, so a session the trigger would refuse is never found. A session's token never changes and is never rotated at a use; only a new sign-in gives a browser a new token.

| Function | What it does |
| --- | --- |
| `start(executor, account)` | Starts a session for the account, in the caller's transaction; gives the token and the seconds for the cookie |
| `find_live(executor, token)` | The session of the token, when it has not ended. It only reads: no use |
| `use_live(executor, token)` | Marks a use: the session lasts 12 more hours, never beyond its 7 days |
| `end(executor, token)` | Removes the session's row, ended or not, as a sign-out does, and gives back whose it was |
| `end_all_of(executor, account)` | Removes every session of the account, as a reset does, and gives back how many |
| `SessionCookie::set`, `SessionCookie::clear` | The cookie with the token, and the same name and attributes with no value and `Max-Age=0` |

| Step | Calls | And sends |
| --- | --- | --- |
| D1, the claim | `start`, in the claim's transaction | `SessionCookie::set`, after the commit |
| D2, a sign-in | `end` of the browser's earlier session, if it sends one, then `start`, in the sign-in's transaction. Was `start` alone until 2026-12-01 | `SessionCookie::set`, after the commit |
| D2, a route that acts for the person: `GET /api/v1/me` | `use_live`, on the pool | — |
| D2, a sign-out | `end`, in the sign-out's transaction | `SessionCookie::clear`, also when no session was ended |
| D3, the emergency sign-in | `start`, only after both proofs: the passkey and, while single sign-on works, a recovery code. Built on 2026-12-01, in the sign-in's own transaction, which also uses the code up | `SessionCookie::set`, after the commit |
| D4, a reset | `end_all_of`, in the reset's transaction. Built on 2026-12-01. It starts no session | No cookie |

**A use holds the row.** A use changes the session's row, so it holds the row's lock until its transaction ends, and another use of the same session waits. So a route calls `use_live` on the pool, where the statement is a transaction of its own, and not inside a longer transaction of the request. None of these functions records an audit event: the act's own event does. Since step D1 the claim calls `start` in its transaction, and sends `SessionCookie::set` after the commit; no other route called them until step D2. Since step D2 the sign-in, the sign-out and `GET /api/v1/me` call them, as the table says. Was "no other route calls them yet" until 2026-12-01, and "No route calls them yet" until 2026-11-30.

### Cookies

The private module `cookie` (`src/cookie.rs`, since step E1) holds what the claim ticket's and the session's cookies share: the 32-byte secret and its digest, `set`, `clear` and `find`, and the attributes; only the names differ. Since step D2 the cookie of a sign-in's options (`sign_in::SignInCookie`) shares the attributes too. It carries no token but a signed value, through `set_value`, which takes ASCII letters, digits and `-_.` alone, and `find_value`.

`find` reads the bytes of each `cookie` header, not its text. A browser sends every cookie of the host in one header, also those that other servers set, and one of them may hold a byte that is not ASCII. So each part between two `;` is read on its own: its ASCII white space trimmed, its name compared byte for byte, its value used only when it is ASCII. Until 2026-11-29 the header was read as text, so one such byte in any cookie hid the claim ticket (since step C2) and, in E1's first build, the session too; the review found it ([[setup-state]]). On https only the names with the `__Host-` prefix count.

**Known limits of the local trial on `http://localhost`**, as the module documents them: a browser does not separate cookies by port, so every other server this browser opens on `localhost`, at any port, receives both cookies and can overwrite them, because the names have no `__Host-` prefix and no `Secure` there; and the cookies go over http, on this machine's own interface only. Neither holds on https ([[local-trial-cookies-shared-across-ports]]).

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
- A new passkey that fails a check writes `a new passkey was refused` at the level `WARN`, with the field `reason`: one word of the check (`challenge`, `origin`, `relying_party`, `user_presence`, `user_verification`, `algorithm`, `attestation`, `not_discoverable`, `malformed`, `taken` or `other`). It holds nothing the browser sent. Since step D1.
- No line of the passkey library or its crypto crate is written, at any level: every target that starts with `webauthn` or `crypto_glue` is turned off (`logging::SILENT_TARGETS`). At `debug` and `trace` the library writes the challenge, its state and the browser's whole answer, and its warnings quote parts of an answer. Since step D1.
- A sign-in whose passkey's answer is refused writes `a sign-in was refused` at the level `WARN`, with the fields `reason`, one word of the check (`challenge`, `origin`, `relying_party`, `user_presence`, `user_verification`, `backup`, `signature`, `counter`, `user_handle`, `unknown`, `malformed` or `other`), and `recorded`, whether the audit log took an event. It holds nothing the browser sent. Since step D2. Since step D3 the same line is written for a sign-in whose passkey passed and which was refused for its recovery code, with the reason `recovery_code_needed` or `recovery_code_wrong`; and for an emergency sign-in that did not finish beyond the cap of recorded refusals, with the reason `not_finished` and `recorded` false. The sign-in's task keeps the request's span, so the line names the request also when it is written after the browser went away.
- A reset's new passkey that fails a check writes `the new passkey of a reset was refused` at the level `WARN`, with the field `reason`, one word of the check, and nothing the browser sent. Since step D4.
- An event of a lost race that cannot be recorded writes `a request failed on a fault`, with the task `record a lost claim`; the answer is the same. Since step D1.
- The server logs the path only. It never logs a query string, a header or a body, because later steps send setup codes and tokens in those places.
- One thread writes all the log lines. A reader of the logs that stops reading holds a request up for at most 20 milliseconds, once. After that, lines wait in a queue of 1 MiB, and lines that do not fit are dropped. Nothing is said about a dropped line.

Added on 2026-12-02, from `src/http.rs`, `src/cli.rs`, `src/server.rs` and `src/logging.rs`. These lines and rules were missing from the page:

- Every line has `timestamp`, `level`, `message` and `target`, the module that wrote it. The other fields stand at the top level, beside `message`.
- The path in a log line is cut at 2048 bytes (`LOGGED_PATH_BYTES`) and the method at 32 (`LOGGED_METHOD_BYTES`), and `…` follows the part that is kept. A control character, U+2028 and U+2029 are written as their escapes, such as `\u{85}`, so one request is one line.
- `serve` writes `settings loaded` at the level `DEBUG`, with the fields `listen`, `public_address`, `web_app`, `database` (host, port and name, or `none`) and `log_level`. The settings hold no secret.
- An error answer that did not come from `ApiError`, such as a request that an axum extractor refused, writes `an error answer did not come from the error type and was given a code` at the level `DEBUG`, with the fields `status` and `code`.
- When requests are still open 8 seconds after a stop signal, the server writes `requests were still open when the time to finish ran out; they are cut off` at the level `WARN`, with the field `waited_ms`, before `stopped`.
- At its stop the server waits at most 1 second (`LONGEST_WAIT`) for the queue of log lines.
- A `sign_in_busy` answer writes no line of its own.

### Stopping

SIGTERM and Ctrl-C stop the server. It takes no new connections, lets open requests finish for at most 8 seconds, and ends with status 0. Whatever starts the server must give it at least 10 seconds to stop; the install's container file sets that.

Added on 2026-12-02, from `src/server.rs` and `src/cli.rs`: from the signal on, `/readyz` answers 503. Requests that are still open after the 8 seconds (`SHUTDOWN_GRACE`) are cut off, with a warning in the log, and the status is still 0. A second signal during the wait changes nothing. The server then waits at most 1 more second for its last log lines. The handlers of the signals are installed before the port is opened.

### The database

The library has a module `db` with three steps: `db::prepare` as a superuser of PostgreSQL, `db::migrate` as the owner role `observatory_owner`, and `db::connect` as the application role `observatory_app`. The first migration is `crates/observatory-server/migrations/0001_install_and_claim.sql`, with twelve tables, each with its own rights for the application role. The second, `0002_audit_log.sql`, adds the audit log's rules (step A5). The third, `0003_triggers_always_on.sql`, makes the three triggers of the first fire ALWAYS (also step A5). The fourth, `0004_versions_for_the_server.sql`, lets the application role read which migrations have run (step C2). The fifth, `0005_session_use_moves_forward.sql`, keeps a session's last use from moving back (step E1). The sixth, `0006_reset_code.sql`, adds the table of reset codes (step D4). [[database]] describes the roles, the tables, their rights and their rules.

Since step C2 the program uses the database. Was "The settings file, `serve` and `/readyz` do not know the database yet" until 2026-11-29.

- `serve` opens a pool of at most 10 connections as the application role, with `db::connect_lazily`: a connection is made only when one is needed, so the server starts while the database cannot be reached, and `/readyz` says so. A request waits at most 5 seconds for a connection. Each new connection is closed again unless it is the application role, not a superuser, and unable to act as the owner.
- `db::schema` compares the migrations that ran with the program's own: current, older or newer. `/readyz`, `admin setup-code` and `admin migrate` use it.
- `Password::from_file` reads a password file: one line, opened without waiting, at most 1024 bytes. The password itself has 32 to 128 characters (added on 2026-12-02; see "Settings file").
- The list `MIGRATIONS` in `src/db.rs` names the six files, and a test holds the folder and the list to each other. Migration 1 makes twelve tables and migration 6 one, `reset_code`: thirteen in all (checked on 2026-12-02).

### The audit log

The module `audit` holds the one function that writes an audit event, `record`, and six that read: `read_after`, `count_within`, `count_on_within`, `count_by_a_visitor_on_within`, `recorded_in_request_within` and `table_faults`. Was "and three that read" until 2026-12-02: steps D2 and D3 and the fixes of 2026-12-01 added three, as the table of functions below already said. Step A5 built it ([[audit-log]]); its choices are in [[audit-log-choices]], and the table's rules in [[database]].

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
| `Action` | `setup_code.wrong_try` (C1), `setup_code.made` (C1), `claim_ticket.issued` (C2), `install.claimed` (D1), `install.claim_lost` (D1, since 2026-11-30), `account.signed_in`, `account.sign_in_refused` and `account.signed_out` (D2, since 2026-12-01), `account.emergency_sign_in` (always flagged; since step D2 it records a refused attempt of the emergency account whose passkey passed, and since step D3 also a sign-in with a recovery code, from the person), `account.reset` (D4, always flagged; recorded when a reset code is made and when it is used, since 2026-12-01), `reset_code.wrong_try` (D4, since 2026-12-01), `setting.changed`. The two of C1 and C2 came on 2026-11-29 | Its actions in the one list that makes the type. An always-flagged action also goes into the database's rule, in a new migration |
| `PersonRole` | `org_admin` | A role here and in the database's type `person_role`, in one change |
| `TargetKind` | The ten tables whose rows have a `uuid` id: `reset_code` since step D4 (was nine until 2026-12-01) | A kind for each new such table. A test holds the two lists to each other |

`Action` holds twelve actions, and two of them are always flagged: `account.emergency_sign_in` and `account.reset` (counted in `src/audit.rs` on 2026-12-02). The claim flags `install.claimed` and `install.claim_lost` itself, the sign-in `account.sign_in_refused`, and the 30th wrong try of a code its own event.

Each of the three types is made from one list. A name of the wrong form stops the build. An always-flagged action is flagged by `Event::new`, and nothing unflags it.

**The details hold no free text.** A value is a `Value`: `Flag` (yes or no), `Number` (a whole number of 64 bits), `Id` (a UUID) or `Word`. A key, and a word, is a `Name`: a small ASCII letter, then small letters, digits and `_`, at most 63 characters, and neither `before` nor `after`. `Name::new` takes a `&'static str`: make each name in a constant, such as `const REASON: Name = Name::new("reason");`, so that a bad name stops the build. The database refuses any other value too.

The rule "no secret in the audit log" still rests on review: `String::leak` makes any text `'static`, a setup code in small letters without its hyphen has the form of a word, and a number or an id can be made from a secret's bytes. So give `Name::new` only text written in the source, and never put the bytes of a secret into an id or a number. An event holds no setup code, token, recovery code, password or key of a passkey.

**The functions.** Each takes the pool or one connection. Given `&mut *transaction`, it works inside that transaction.

| Function | What it does |
| --- | --- |
| `record(executor, &event)` | Writes the event, and gives back its `EventId`. The database gives its time: in a transaction, the time the transaction began. A failure names the database's rule. A failure inside a transaction aborts that transaction, on purpose: no savepoint lets the act go on without its event |
| `read_after(executor, after, at_most)` | The events after the id `after`, or from the first, in the order of their ids: at most `at_most`, each a `Recorded` or an `Unreadable` with its id and why. An event written before migration 2, or of a form this program does not write, is unreadable, and the read goes on |
| `count_within(executor, action, within)` | How many events of `action` are after `now() - within`, by the database's clock. Its statement, `COUNT_WITHIN`, uses the index `audit_event_action_at` |
| `count_on_within(executor, action, target, within)` | `count_within` for one target. Its statement, `COUNT_ON_WITHIN`, uses the same index. The sign-in counts the refusals of one account with it. Since step D2 |
| `count_by_a_visitor_on_within(executor, action, target, within)` | `count_on_within` for the events of a visitor alone. Its statement, `COUNT_BY_A_VISITOR_ON_WITHIN`, uses the same index. The sign-in counts the refused emergency sign-ins of one account with it: a refused one and one that signed the person in share an action, and only the refused one comes from a visitor. Since step D3 |
| `recorded_in_request_within(executor, action, request_id, within)` | Whether the audit log holds an event of `action` from the request `request_id`, in the period. Its statement, `RECORDED_IN_REQUEST_WITHIN`, reads the events of the action in the period through the same index, and looks at each one's request id; no index holds the request's id. It sees only events of transactions that have been saved. Added with the fixes of 2026-12-01 |
| `table_faults(executor)` | The changes of the table, since migration 2, that let events be hidden, added or dropped without an error: `RowSecurity`, `Rule`, `ChildTable`, `Unlogged`, `Triggers`, `Function`. Empty when the table is as migrated. Any role may run it, so `/readyz` can (step C2) |

The reads and the count read `ONLY audit_event`, without the rows of a child table. None of the functions writes a log line, and the statements that sqlx logs hold no value of an event.

**Where to record an event.** In the transaction of the act it records, so that both are saved or neither is. A wrong setup code (step C1): lock the code, check the hash, record the wrong try, raise `wrong_tries`, and commit, all in one transaction. The next request waits for the lock, and reads the raised count. Was "lock the code, count with `count_within`, record the wrong try ..." until 2026-11-29, when Q dropped the limit in a period; C1 counts nothing with `count_within` now. A limit of wrong sign-ins (step D2) may follow that example. Built in D2 on 2026-12-01: the sign-in counts the recorded refusals of one account with `count_on_within`, under the lock of the passkey's row, and records the refusal in that transaction; the count bounds what is written, and refuses no sign-in. Record on the pool, after the transaction has ended, only the event of an act whose transaction rolled back, such as a failed claim or a refused emergency sign-in. Since step D3 an emergency sign-in that did not finish records its event so, with the reason `not_finished`; one that was refused for its code records its event in its own transaction, which commits. Since step D1 the one such event of the claim is `install.claim_lost`, for a lost race; a refused passkey records none (Q's decision of 2026-11-30, [[first-account-decisions]]).

**The order of the events.** An id is taken when an event is written, not when its transaction commits, and a rolled-back transaction leaves a gap. So `read_after` gives every event once only to a reader that reads after every writer has ended: the tests, and the checks of step D3. A reader of a live log needs a lock that writers take, or a mark of what is visible; phase 2 builds neither.

## Depends on

- The https front (Caddy), in an install. See [[install-and-claim]].
- Third-party crates: `axum` and `tokio` (web server), `tower-http` (request id, time limit, catching faults), `tracing` (logs), `clap` (command line), `toml` and `serde` (settings). Since step A4: `sqlx` 0.9.1 (the database), and `base64`, `getrandom`, `hmac` and `sha2`, which make the password verifier of a database role. Since step A5, `sqlx` has its feature `json`, for the details of an audit event; it brings `serde` and `serde_json`, which `axum` uses already, and `Cargo.lock` did not change. They are declared once, in `[workspace.dependencies]` in the root `Cargo.toml`. Since steps C1 and C2: `argon2` 0.6.0 (the setup code's hash), `libc` 0.2.191 (one constant, `O_NONBLOCK`) and `zeroize` 1.9.2 (wiping secrets). Since step F1, `ts-rs` 12.0.1 for the tests only, so the program holds none of it. Since step B3, `tower-http` has its feature `fs`, which serves the web app's files. Added on 2026-12-02, from the crate's `Cargo.toml`: the crate also names `thiserror` 2.0.21 (the error types), `tower` (the layers), `tracing-subscriber` (the JSON lines) and `serde_json` directly; the probes read the server's JSON answers with `serde_json`. Since step D2, `hmac` and `sha2` also sign the cookie of a sign-in's options.
- Since step D1: `webauthn-rs` 0.6.2 and `webauthn-rs-proto` 0.6.2 (passkeys), with no OpenSSL. Since step D2 `webauthn-rs` has two features, and neither brings a crate: `conditional-ui`, for the sign-in with no typed name, and `danger-allow-state-serialisation`, which lets the state of a sign-in's options be written as JSON for the signed cookie. The danger in its name is a state that a client may change; the signature refuses one. `attestation` stays off. Was "with no feature" until 2026-12-01. They bring `webauthn-rs-core`, `webauthn-attestation-ca` and `crypto-glue`; all five are under MPL-2.0 ([[deploy]]). `webauthn-authenticator-rs` 0.6.2, with its feature `softpasskey`, for the tests only.
- PostgreSQL 19, through the module `db` ([[database]]). Was "From step A4: PostgreSQL" until 2026-11-29: step A4 built the module, and the program itself connects since step C2.
- The host tool `observatory` ([[observatory-cli]]) writes the server's settings file and runs its admin commands in the install's containers: `prepare` and `migrate` in the one-off `admin` container, `setup-code` and `status` with `docker compose exec` in the running server, `reset-admin` in the one-off container `reset`, which has no log (since step D4), and `healthcheck` as the container's health check (since step B3; was "(step B3)" until 2026-11-29).
- The packaged web app and the image, both built by `deploy/Dockerfile` ([[deploy]]), since step B3.
- The app ([[app]]) reads the API's JSON through TypeScript types made from `src/api.rs` and `src/error.rs`.
- Its tests of the database need the gate's throwaway PostgreSQL: `./scripts/with-test-database.sh cargo test` ([[back-end-gate]]).

## Key decisions

- [[install-and-claim-technical-choices]]: `axum` on `tokio`, and errors that carry a stable code (choices 2 and 9). PostgreSQL through `sqlx` (choice 3).
- [[server-skeleton-choices]]: the ten choices of the skeleton. Proposed by Claude and accepted by Q on 2026-11-29, with corrections to choices 1 and 6. They were proposed until then.
- [[database-choices]]: the choices of the database and the gate's database step. Proposed by Claude. Q reviews them before step D.
- [[audit-log-choices]]: the choices of the audit log. Four are Q's own decisions of 2026-11-29 ([[audit-record-where-it-came-from]]); the rest are proposed by Claude, for review before step D.
- [[claim-choices]]: the 50 choices of setup codes and the claim. Proposed by Claude, for review before step D, apart from Q's own decision of 2026-11-29 ([[setup-code-wrong-try-limit]]).
- [[setup-state-choices]]: the choices of step E1: where setup stands, sessions and cookies, migration 5. Proposed, for review before step D. Q's decision on the company's name is in [[company-name-before-sign-in]].
- [[images-and-start-choices]]: the choices of step B3: serving the web app, the probes, the image. Proposed, for review before step D.
- [[first-account-choices]]: the 56 choices of step D1: the passkey, the state between the requests, the claim's transaction. Proposed, for review before phase 2 ends, apart from Q's three decisions of 2026-11-30 ([[first-account-decisions]]).
- [[setup-code-screen-choices]]: choices 10 and 11 give the server's reading of a typed code since 2026-11-30. Proposed.
- [[sign-in-options-in-a-signed-cookie]]: Q's decision of 2026-12-01: the state of a sign-in's options lives in a signed cookie, never in the server's memory.
- [[emergency-rule-and-reset-decisions]]: Q's decisions of 2026-12-01: refused emergency sign-ins are recorded up to 10 for one account in any 24 hours, and a reset keeps the unused recovery codes.
- [[emergency-rule-choices]]: the 40 choices of step D3: the code and a set, the hash and how a code is found, the rule in a sign-in, the events. Proposed, for review before phase 2 ends, apart from Q's decision.
- [[reset-choices]]: the 47 choices of step D4: the code and its table, the routes, the limit of 30 wrong tries, the state, the transaction and the events, a renamed install, the command. Proposed, for review before phase 2 ends, apart from Q's decision.
- [[sign-in-choices]]: the 52 choices of step D2: the routes, the options, the checks, the transaction, the bounds, the events and the codes. Proposed, for review before phase 2 ends, apart from Q's decision.

## Known issues

- A request that the HTTP library cannot read does not get the error body. The library answers it itself, with an empty body, no request id and no log line: 400 for a request line, a header or a body length that is not valid, 431 for more than 100 headers, 414 for an address longer than 65,534 bytes.
- `/readyz` answers 503 after a stop signal only on a connection that has a request under way. Idle connections are closed and new ones are refused.
- At the log level `warn` or `error` the `listening` line is not written, so a port chosen by the system cannot be read from the logs.
- When the system refuses a new connection, for example because too many files are open, the server retries and logs nothing.
- The request's id sits inside `span` in a log line, not at the top level.
- The server builds for Linux and macOS only.
- While the reader of the logs keeps up, a request's log line is written before the request ends. That costs speed under heavy load: in a test build with 64 connections at once, the server answered about 40,000 requests a second with this rule and about 130,000 without it. A reader that reads slowly slows the server down to its own pace.
- When nobody reads the logs, the last line, `stopped`, is lost.
- ([[small-choices-left-by-phase-2]], row 2.) A stop signal in the first 2 milliseconds after the start ends the program with status 143 and no log line. A stop signal that arrives at the very moment the program begins to listen for signals can be lost; the program then needs a second one, or is killed when its time to stop is over. Testing could not make either happen through Docker, which takes tens of milliseconds to deliver a stop. A fix needs a new dependency, because the crate allows no unsafe code.
- A named pipe or a socket is refused as the settings file, so `--config /dev/stdin` does not work.
- The program needs to be allowed at least 16 open files, and says so when it is not.
- Since step A4, `sqlx` turns on the `log` feature of `tracing`. Each log line then also builds a record on the stack of the function that writes it, and a large function can pass the gate's limit of 4 KiB for a stack frame. The fix is to write the line from a small function of its own, as `http.rs` and `server.rs` do.
- Fixed on 2026-11-29 by step C2: the database is wired in, and `/readyz` checks it. Was "The database is not wired in: `/readyz` says ready without a database (steps C1 and C2)".
- The pool logs the text of each SQL statement at the level `debug`, as `sqlx` does. The text holds no value. Step D2 decides whether that stays. Not decided in D2, on 2026-12-01: nothing changed, and it is still open; since 2026-12-02 it is asked of Q in [[small-choices-left-by-phase-2]], row 1. Was "Once the pool is wired in, it logs ..." until 2026-11-29.
- Fixed on 2026-11-29 by steps C1 and C2: the audit module is called by the setup code and the claim ticket. Was "The audit module is not wired in: nothing calls it yet but the tests".
- `serve --local` has no database, so no route of the API works there: each answers `not_ready`. To try the API on one machine, run `serve --config` with a settings file and a database.
- Claim tickets are never removed, and whoever holds the code can make as many as they like, each with an audit event ([[claim-tickets-are-never-removed]]).
- A person on the network can use up each setup code with 30 wrong tries; an admin then makes a new one with `observatory setup-code` ([[setup-code-wrong-try-limit]]).
- A flood of tries waits in one queue, so it delays the rightful person's try too: each waits at most 10 seconds, then gets `busy`.
- The bytes of a request that the HTTP library holds, which include a typed code, are not wiped from memory.
- Fixed on 2026-11-30 by step D1: the two routes of step 2 set limits of their own, 8 KiB and 32 KiB. The known issue read, until 2026-11-30: "The body limit of 1024 bytes (`LARGEST_BODY`) is set on the route of the claim. Each later route that takes a body sets a limit of its own; step D1's passkey routes need a larger one."
- Fixed on 2026-11-29 by step E1: `GET /api/v1/setup` exists, and a real install lands the app on step 1 ([[setup-state]]). The known issue read, until 2026-11-29: "`GET /api/v1/setup`, which the app asks first, does not exist until step E1. A real server answers the app `not_found` until then ([[app]])."
- No server of phase 2 can say that setup is finished: `next_step` is `null` once the install is claimed ([[how-a-server-says-setup-is-finished]]).
- Reading the setup state is no use of the session, so a person is signed out 12 hours after their last real action, even with the page open ([[reading-the-setup-state-is-no-use-of-the-session]]).
- On the local trial, every other server on `localhost` receives Observatory's cookies and can overwrite them ([[local-trial-cookies-shared-across-ports]]).
- Fixed on 2026-12-01 by step D2: a person signs in again, and out, through the API ([[sign-in-and-out]]). The app's sign-in screen is step F4. Until 2026-12-01 this read: "Fixed in part on 2026-11-30 by step D1: the claim creates a session. No route signs a person in again yet; step D2 does ([[first-admin-after-the-claim]])." The known issue read, until 2026-11-30: "No route creates a session yet; steps D1 and D2 do."
- The states of step 2's passkey options live in the server's memory: a restart loses them, and a second server process would not see them ([[where-the-passkey-ceremony-state-lives]]). Since step D2 a sign-in's state is in a signed cookie instead; a restart ends those too, as the key is new, and a second server process would not take the first one's cookies.
- ([[small-choices-left-by-phase-2]], row 7.) A sign-out that a browser sends at the same moment as a sign-in, from another tab, can clear the cookie of the session that the sign-in just started, when its answer comes last. That session then lives on the server with no browser that knows it, until it ends after 12 hours without use. Found by a review on 2026-12-01, and stated in `src/sign_in.rs`.
- The count of recorded refusals is of the account, but ordered by the lock of the passkey's row: right while an account has one passkey ([[refusals-counted-once-an-account-has-two-passkeys]]).
- Fixed on 2026-12-01 by step D3: the emergency account signs in with its passkey and a recovery code while `single_sign_on_works` is on ([[emergency-rule]]). The known issue read, until then: "The emergency account cannot sign in while `single_sign_on_works` is on, until step D3 builds the recovery code. Phase 2 turns the setting on only in tests." What is left: no install can turn the setting on or make a set of recovery codes, so the rule has run in tests only; phase 3 does both.
- The https front has no rate limit. A flood of requests is the front's or the network's to stop ([[request-limit-at-the-front]]).
- Changed on 2026-12-01 by step D4: the install's host name may change after the claim by one order, rename and then reset; without an open reset code `serve` still refuses to start. It is proven on the server only, and it gives only the first org admin a new passkey ([[install-host-name-after-the-claim]], [[host-name-change-through-the-host-tool]]). The known issue read, until then: "The install's host name cannot change after the claim: `serve` refuses to start."
- A stranger can use up each reset code with 30 wrong tries, and can tell when a code is open; someone on the server then makes a new one with `observatory reset-admin` ([[reset-code-cancelled-after-30-wrong-tries]]).
- A caller whose reset code is wrong gets `passkey_busy`, not `reset_code_wrong`, when a reset holds the code's row for longer than the lock wait: the wrong try cannot be counted in time. The module's documentation promises such a caller the answer of its own text. Found on 2026-12-02 by reading `src/reset.rs`; not changed, because each fix changes an answer of the API and touches [[reset-choices]], choice 20 ([[wrong-reset-code-while-a-reset-holds-the-code]]).
- Fixed on 2026-12-02 ([[phase-2-leftovers]]): a sign-in whose task ends without an answer, as when it panics, after the emergency account's passkey passed now records the flagged event `account.emergency_sign_in` with the reason `not_finished`, as every other emergency sign-in that did not finish does. Until then such an attempt left no event: only the task knew that the passkey had passed. The task now writes it where `finish` reads it too (`in_a_task` in `src/sign_in.rs`). The answer is unchanged, `internal`. Three unit tests of `in_a_task` hold it.
- Fixed on 2026-12-02 ([[phase-2-leftovers]]): a date or a time as the value of a key whose value is text, as `listen = 2026-01-01`, is called "date or time" in the sentence about the settings file, and a table on one line "table". It read "invalid type: map", a word that the file never uses ([[server-skeleton]], "Follow-ups").
- Options of a reset that two browsers already hold cannot be taken back. Two devices that reset at the same moment remain a stated limit, recovered by `observatory reset-admin` ([[reset-options-held-by-two-browsers]]).
- The state of a reset's options, and the count of resets under way, live in the server's memory, as step 2's state does: a restart loses the state, and a second server process would see neither.
- The audit log is silent about refused emergency sign-ins beyond 10 of one account in 24 hours, by Q's decision; the 10th event says so, and the server's log has a line for each ([[emergency-rule-and-reset-decisions]]).
- The time of an answer tells a holder of the emergency account's passkey whether the first 4 symbols of a recovery code they sent are those of an unused code ([[emergency-rule-choices]], choice 29).
- Fixed on 2026-12-01, after a review of the fixes (in `de82dd5`): an emergency sign-in whose commit answer was lost could leave two events, and one that did not finish beyond the cap left no log line ([[emergency-rule]]). What is left: a commit that is still under way on the database when the server asks is not seen, and then leaves two events; and a sign-in that was saved while its answer was lost leaves a session that no browser knows, which ends after 12 hours without use.
- Names take zero-width characters and direction marks, and nothing is normalised ([[invisible-characters-in-names-and-emails]]).
- No passkey of a real device has been sent to the routes of step 2 yet, nor to the sign-in's: the tests use a software passkey, and the end-to-end run a virtual one.
- Fixed on 2026-11-30: the doc comment of `Action::InstallClaimed` in `src/audit.rs` lists the facts `backup_eligible` and `backed_up` too. The known issue read, until 2026-11-30: "The doc comment of `Action::InstallClaimed` in `src/audit.rs` leaves out the facts `backup_eligible` and `backed_up`, which the claim records; `src/setup/account.rs` has the full list. Found on 2026-11-30, not fixed, because the record changes no code."
- The page's cache relies on each file's etag and time; a reproducible build with fixed file times would serve an old page.
- Fixed on 2026-11-29: the comment of the probe's `ANSWER_LIMIT` says that it limits the whole answer, from the end of the request to the answer's last byte, as the code and the module's documentation do. The known issue read, until 2026-11-29: "The comment of the probe's `ANSWER_LIMIT` says "each part of the answer"; the code applies it to the whole answer, as the module's documentation says. Found on 2026-11-29, not fixed, because the record changes no code." The same day, the documentation of `RIGHTS_OF_THE_APPLICATION` in `tests/database/rights.rs` was wrapped by hand to the file's width: one line of it was 161 characters, and `cargo fmt` does not wrap comments.
- A request of the web app answers 404 for `/favicon.ico`; the app has none. Since step F5 (2026-12-01) the app's page names an icon of its own, among the files of the site, so no page of the app asks for `/favicon.ico`. The path itself still answers 404 ([[what-comes-after]]).
- `audit::read_after` is complete only once every transaction that writes events has ended. It is not a reader for a live log.
- The rule "no secret in an audit event" rests on review as well as on the types (see "The audit log").
- The three examples that must not compile name no error code, because the stable rustdoc of the pinned toolchain, 1.99.1, does not check one. Each passes for any error.
- The known issues of the database are listed in [[database]].
- Fixed on 2026-12-02, later that day, in a change that may touch code: each of the five comments below now says what the code does, and so do the module documentation of `src/db.rs` (it names `admin reset-admin` as a caller of `connect` too) and the documentation of `Action` in `src/audit.rs` (one action of step C1 and one of step C2, was "two that step C1 added") ([[the-record]]). The known issue read, until then: Found by the check of 2026-12-02 (step G2), and not fixed, because the record changes no code. Five comments in the code are behind the code:
  - `src/cli.rs`, lines 3 to 12: the list of commands in the module documentation has no line for `admin reset-admin`. The table below it has one.
  - `settings.example.toml`, line 5: "The admin commands read the same file: admin prepare, admin migrate and admin setup-code." leaves out `admin reset-admin` and the two probes.
  - `src/http.rs`, lines 464 to 471: the documentation of `readyz` lists three checks. The function also checks the migrations and the passkeys' host, as the module documentation says.
  - `src/server.rs`, the "Errors" part of the documentation of `run`: it leaves out the two failures of the passkeys' host, `NoRelyingParty` and `OtherRelyingParty`.
  - `src/error.rs`, the documentation of `LOCK_NOT_AVAILABLE`: it names the try of a setup code, the claim and the sign-in. The reset sets a lock wait too, and answers `passkey_busy`.
- What the check of 2026-12-02 could not prove. It read the code and ran `--help`; it ran no test, no gate and no server.
  - The measured numbers on this page: the 40,000 and 130,000 requests a second, the 2 milliseconds after the start, "about 700 characters" of a sign-in's cookie, "about one kilobyte" of a state, and "about a millisecond" of a sign-in's time.
  - The HTTP library's own answers (400, 431, 414) and the types of the web app's files. `tests/serve.rs` and `tests/web_app.rs` hold them; the check read the tests and did not run them.
  - That Chrome loads the packaged app with no violation of the content policy.
  - The rules, triggers and rights of the database, which [[database]] describes. The check counted the tables and the migrations only.
  - The counts of choices on the decision pages under "Key decisions" (50, 56, 40, 47 and 52).
  - What the host tool and the container file do with the server: the 10 seconds to stop, the containers `admin` and `reset`, and the health check ([[observatory-cli]], [[deploy]]).
