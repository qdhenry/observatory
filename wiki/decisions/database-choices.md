---
title: "Database and the gate: choices made in step A4"
type: decision
project: observatory
status: proposed
decided-date:
decided-by:
supersedes:
created: 2026-11-29
updated: 2026-12-02
sources:
  - crates/observatory-server/migrations/0001_install_and_claim.sql
  - crates/observatory-server/src/db.rs
  - crates/observatory-server/src/db/scram.rs
  - crates/observatory-server/tests/database/
  - scripts/with-test-database.sh
  - scripts/with-test-database.py
  - scripts/tests/test_with_test_database.py
  - scripts/lint.sh
  - Cargo.toml
  - https://www.rfc-editor.org/rfc/rfc5802
  - https://www.rfc-editor.org/rfc/rfc7677
related:
  - "[[phase-2-open-points]]"
  - "[[first-account-choices]]"
  - "[[install-and-claim]]"
  - "[[database-and-the-gate]]"
  - "[[database]]"
  - "[[back-end-gate]]"
  - "[[observatory-server]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[install-and-claim-decisions]]"
  - "[[server-skeleton-choices]]"
  - "[[spec-q16-one-organisation-per-install]]"
  - "[[audit-record-where-it-came-from]]"
  - "[[where-the-reset-code-is-stored]]"
  - "[[where-the-passkey-ceremony-state-lives]]"
  - "[[where-sign-in-wrong-tries-are-counted]]"
  - "[[audit-log]]"
  - "[[audit-log-choices]]"
  - "[[when-the-audit-chain-is-sealed]]"
  - "[[claim-choices]]"
  - "[[images-and-start-choices]]"
  - "[[setup-state-choices]]"
  - "[[keys-and-sign-in]]"
  - "[[single-sign-on-people-accounts-roles-and-sessions]]"
  - "[[how-an-invite-link-reaches-a-person]]"
  - "[[phase-2-choices-that-phase-3-builds-on]]"
tags:
  - database
  - gate
  - architecture
  - phase-2
---

## Context

Step A4 of [[install-and-claim]] adds the database and gives the gate a PostgreSQL for its tests. Three earlier decisions fix the frame:

- Choice 3 of [[install-and-claim-technical-choices]]: PostgreSQL 19 through `sqlx` 0.9, with queries checked by tests against a real database in the gate.
- Choice 8 of the same page: the application's role may only add and read audit events, and a trigger refuses changes from every role. The trigger is step A5. Step A5 built it on 2026-11-29: [[audit-log]], with its own choices in [[audit-log-choices]].
- Decision 4 of [[install-and-claim-decisions]]: the gate starts a PostgreSQL in Docker, and Docker must be running wherever the gate runs.

They leave the details below open. Claude made these choices while building the step on 2026-11-29 ([[database-and-the-gate]]). Two agents built the two halves, the database and the gate's script, and two more reviewed each half; the choices below include what the reviews changed.

Q chose on 2026-11-29 to record them as proposed, and to review them before step D of the plan starts. One row is Q's own and is decided: on 2026-11-29 Q allowed the test code to drop its own test databases (choice 43). Q was asked because a safety guard on Q's machine refuses a typed `DROP DATABASE`.

### How to review

The choices are in seven groups, one per sitting. Each row names the option not taken and why. Where the code gives no reason, the row says "Claude's reading".

| Sitting | Group | Choices |
| --- | --- | --- |
| 1 | Roles and rights | 1 to 10 |
| 2 | What the database keeps to itself: times, expiries, marks | 11 to 17 |
| 3 | The tables' rules | 18 to 29 |
| 4 | How the roles are made and the passwords handled | 30 to 39 |
| 5 | Dependencies | 40 to 42 |
| 6 | Test design | 43 to 48 |
| 7 | The gate's database script | 49 to 60 |

### Weigh these most

| # | Why |
| --- | --- |
| 18 | One organisation per install is built into the schema. It is the spec's default answer to the open question Q16, not Q's answer |
| 37 | The server and the database talk without TLS. That holds only while they share one machine |
| 6 | Observatory treats the PostgreSQL server as its own, and takes rights from every role on it. That is wrong on a server other programs share |
| 39 | `sqlx` reads `PG*` environment variables. That meets choice 1 of [[server-skeleton-choices]], "nothing is read from environment variables" |
| 49 | Plain `cargo test` no longer runs the database tests; the script does. Decision 4 weighed "a second script for database tests" and turned it down |
| 36 | The locale choice means a `REINDEX` after every major upgrade of PostgreSQL |
| 15 | Rules kept by triggers stop the application, and the owner's ordinary changes. The owner can still turn a trigger off |
| 24 | Codes are hashed with Argon2id, tokens with SHA-256 |
| 29 | The tables hold only what phase 2 uses, not every field of the spec's records |

## Decision

Build the database and the gate's database step on the 60 choices below.

### 1. Roles and rights

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 1 | Two roles with fixed names. `observatory_owner` owns the database and every object in it, and runs the migrations. `observatory_app` owns nothing; the server logs in as it | One role for both: the server could change the schema and remove the rules that guard the tables. A name chosen per install: the migrations name the application role in their grants, and a fixed name keeps them plain SQL |
| 2 | Neither role is a superuser, may make a role or a database, may replicate or bypass row security, holds another role or is held by one. `db::prepare` refuses a membership with a sentence that names the `REVOKE`. `db::connect` refuses an application login that is a superuser or can act as the owner | Trust the roles as found: a role that holds the owner's role has the owner's rights |
| 3 | Rights column by column. The application adds a row only through the columns its grant names, and changes only the columns its grant names | Rights on whole tables: the application could choose ids, times and marks itself. The review found exactly that in the first version |
| 4 | No default grants. A table that a later migration makes starts with no right for the application, and a new function with no right for anyone but the owner. So the application cannot read sqlx's record of the migrations either | Default grants to the application: a forgotten grant would pass unseen. With none, it fails loudly in the tests of the step that adds the table |
| | *Completed in step A5 on 2026-11-29:* the same holds for types. A new type or domain gives no role the right to use it, and migration 2 took that right from every type of the schema. PostgreSQL's default rights do not reach the row type of a table made later, so the migration that makes a table runs `REVOKE USAGE ON TYPE <table> FROM PUBLIC` itself ([[audit-log-choices]], choice 27) | |
| 5 | One written list holds every right that the application and every role (`PUBLIC`) have: 54 lines (was 50 until 2026-11-29: step A5 added three column grants of `audit_event` and the right to run the function of a check). A test compares it with the catalog: the right to grant on, every schema but PostgreSQL's own, columns, functions, types (since A5: the domains and the row types of the tables), default rights, large objects, grants of settings, the databases `postgres` and `template1`, and the memberships of both roles | Tests of a sample of rights. The first version was a sample, and the review found rights it could not see |
| 6 | The PostgreSQL server belongs to the install. `db::prepare` takes from every role the right to connect to `postgres` and `template1` and to make temporary tables there, and in the install's database the right to make large objects | PostgreSQL's defaults: every role may connect to those databases, and a large object lies outside every table, so no grant covers it. The cost: on a server that other programs share, their roles would need grants of their own |
| 7 | In the install's database, only the application connects besides the owner. Nobody makes temporary tables. Only the owner makes objects in the schema `public`; the application may only look into it | PostgreSQL's defaults, which let every role connect and make temporary tables |
| 8 | The first migration stops on a schema `public` of the old kind, which a restored or upgraded database can have: owned by the superuser, and open to every role | A warning: on such a schema the owner cannot take away the right to make objects, and the revokes only warn. The review found that it only warned |
| 9 | The first migration checks the result of its revokes, and stops when a right survived | Assume them: a right that another role passed on survives a revoke by the owner |
| 10 | The application may delete passkeys and sessions, and no other row. Foreign keys do not cascade, so a reset deletes the account's passkeys and sessions by name | Keep them and mark them ended: spec decision O19 says the old passkeys are removed. Cascades: Claude's reading, the application cannot delete an account, so a cascade would have nothing to start from |

### 2. What the database keeps to itself: times, expiries, marks

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 11 | Every time comes from the database's clock, `now()`. The application names no time column when it adds a row, and no time when it marks a row done | Times from the server: two clocks, and the application could write any time. The review found that the application role could choose its own times |
| 12 | Each expiry is a default of its table, with a check that caps it: a setup code 24 hours, a claim ticket 30 minutes, a session 168 hours | Expiries computed by the server: a fault there could make a code last longer. The check holds whatever a statement says |
| 13 | An interval in a check or a default is in hours or minutes. A unit test refuses days, weeks, months and longer in every migration | `interval '7 days'`: a day in PostgreSQL is a day of the session's time zone, 23 or 25 hours long when the clocks change. The review found the first version did this |
| 14 | Triggers write the time of each mark. The application cancels a setup code by giving the reason, uses it by naming the person, and uses a recovery code by setting `used_at`. The trigger writes `now()` each time, and the time a session is used | The application writes the time: see choice 11 |
| 15 | Marks are for good. A used or cancelled setup code never changes again. Its wrong tries rise by exactly one and never fall. A used recovery code stays used. A session that has ended, at its expiry or after 12 hours without use, cannot be used again | The rules in the server's code alone. Choice 8 of [[install-and-claim-technical-choices]] already prefers a database rule, which holds when application code is wrong. The review found that the application could undo marks |
| | *Found in step A5 on 2026-11-29:* the three triggers that keep these marks have PostgreSQL's ordinary setting, so a superuser session with `session_replication_role` set to `replica` turns them off. The audit log's triggers are enabled ALWAYS, and fire then too. Making these three ALWAYS needs a new migration ([[audit-log-choices]], choice 17). Not decided | |
| | *Fixed later on 2026-11-29:* migration 3 (`0003_triggers_always_on.sql`) enables `setup_code_change`, `session_use` and `recovery_code_use` ALWAYS, so the marks hold also under `replica`, and a test proves it. A later migration makes each trigger or rule ALWAYS in the same file. `replica` still turns off the foreign keys, which PostgreSQL keeps with triggers that only a superuser may change ([[audit-log]]). The note above stays as it was found | |
| 16 | A rule that a trigger keeps raises SQLSTATE 23514 with its own name as the constraint, as a check does. Every rule and every index has a name | A trigger's default error: the server could not tell which rule broke, so it could not turn it into an error code |
| 17 | Each function of the schema runs with `search_path = pg_catalog`, and nobody but the owner may run it | The caller's search path: an object in another schema could stand in for a function it calls |
| | *Changed in step A5 on 2026-11-29:* the function of a check, `audit_event_details_have_their_form(jsonb)`, may also be run by the application, because a check runs a function with the rights of the role that writes the row. The functions of the triggers stay the owner's alone, and nobody may run `audit_event_refuse_change()` ([[audit-log-choices]], choices 15 and 18) | |

### 3. The tables' rules

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 18 | One organisation per install: a unique index on a constant (`organisation_one_per_install`). Only `person` has a column for the organisation. This is the spec's default answer to Q16, which is open: [[spec-q16-one-organisation-per-install]] | A column for the organisation on every table: every row belongs to the one organisation. If Q16 is answered "no", the tables change |
| 19 | Rules of one: at most one open setup code, at most one used setup code ever, one account per person, one emergency account, one role grant made by the claim, one row of settings. Each is a unique index | The claim's transaction alone: a second claim must fail in the database, whatever the code does |
| 20 | An expired setup code stays open until it is replaced. `admin setup-code` cancels the open code, with the reason `replaced`, before it adds the next | An index that counts an expired code as closed: an index cannot depend on the time, because `now()` changes |
| 21 | The 30th wrong try and the cancel are one change: a check refuses 30 wrong tries without the reason `too_many_wrong_tries` | Two statements: Claude's reading, a fault between them would leave a code at 30 tries that still works |
| 22 | A type `plain_name` for the names of people and companies: 1 to 200 characters, no white space at either end, no control character, line or paragraph separator, or character that turns the direction of the text. The joiners U+200C and U+200D are allowed. The refused characters are written out | PostgreSQL's character classes: their Unicode tables change between versions. Refusing the joiners: names in Persian and the Indic scripts need them |
| 23 | A work email gets a loose check of its form (one `@`, at most 254 characters, no white space or control character) and a unique index on `lower(email)`. The server checks more | A full check of the address in SQL: the database only keeps out what is plainly not an address |
| 24 | No secret is stored. A code that a person types (setup code, recovery code) is an Argon2id hash, and a check refuses any other form. A token that a browser holds (claim ticket, session) is its SHA-256 digest, 32 bytes | A fast hash for codes: a code typed from paper is short, and a fast hash would let a stolen copy of the database be searched. Argon2id for tokens: Claude's reading, a token is long and random, so its digest cannot be searched, and the check on every request stays fast |
| 25 | The server chooses an account's id. It is the user handle of the account's passkeys, and the passkey is made before the claim writes the account | An id made by the database: it would not exist yet when the passkey needs it |
| 26 | A passkey is kept as the passkey library stores it, in one `jsonb` object, with the credential id beside it for the look-up. None of it is secret | A column per field: the library owns that form, and each sign-in writes it again |
| 27 | The settings are one row, with one column per setting | A row per setting: Claude's reading, a column gives each setting its own type and default, checked by the database |
| 28 | An audit event has an id and a time from the database, an action of the form `<thing>.<what_happened>`, an actor (`person`, `visitor` or `server`), the person when the actor is one, a target (kind and id, both or neither), a flag, and a `details` object that never holds a code, a token or a password | The spec's whole audit record now. It also names "acting as what", "where it came from" and "what changed as before and after", and a sealed chain (G8). They wait for an answer: [[audit-record-where-it-came-from]] |
| | *Completed in step A5 on 2026-11-29,* by Q's answer of the same day to [[audit-record-where-it-came-from]]. An event also records the role the person acted in (`acting_as`), the way in (`api` or `command`) and the request's id, and keeps what changed under `before` and `after` in its details. The details hold only flags, whole numbers, ids and words, at most 8192 bytes, and no role can change or delete an event. The sealed chain (G8) is left out of phase 2: [[when-the-audit-chain-is-sealed]]. See [[audit-log-choices]] | |
| 29 | The tables hold what phase 2 uses. The spec's record "Local account" also names "invited by" and "end date"; they come with invites in phase 3 | Every field of the spec's records now: columns nobody writes, and rules nobody tests |

### 4. How the roles are made and the passwords handled

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 30 | Three steps, each safe to run again. `db::prepare`, as a superuser logged in to the database `postgres`, makes the roles and the database. `db::migrate`, as the owner, runs the migrations. `db::connect`, as the application, opens the server's pool. `migrate` and `connect` ask the database which role they are, and refuse the wrong one | The database that the PostgreSQL image makes from `POSTGRES_DB`: it belongs to the image's superuser, and `prepare` refuses a database of another owner. One step that does all three: Claude's reading, the server would then hold the superuser's password for as long as it runs |
| 31 | `prepare` makes the SCRAM-SHA-256 verifier of each password itself, with a new 16-byte salt and 4096 rounds, and sends only the verifier. `psql`'s `\password` sets a password the same way | `CREATE ROLE ... PASSWORD '<password>'`: the password would be in the statement, and so in PostgreSQL's logs, its view of running sessions and its statement statistics. The cost: 121 lines of SCRAM code here, tested against the values in RFC 7914, against values computed with Python, and by logging in with the result |
| 32 | Before the transaction that sets the verifiers, `prepare` gives its session 19 settings that keep its statements out of every log and view, for the whole session. A test sorts every setting whose name starts with `log_`, `debug_` or `track_` into that list or into a list of 37 that cannot show a statement, so a new version of PostgreSQL with a new such setting fails the test | The settings for one transaction: PostgreSQL decides at the start of a transaction whether it logs it. The review found two sampling settings that logged the role statements |
| 33 | `prepare` holds an advisory lock (`obs-prep`) from its start to its end, waits for it at most 10 seconds, and refuses a login to any database but `postgres`, where it holds the lock | No lock: two preparations at once would make the same role twice. A lock in whatever database: an advisory lock is held per database, so two preparations in different databases would not wait for each other. The review found the lock weaker than documented |
| 34 | On every run, `prepare` gives each role its attributes and its password again, and clears every setting of both roles, for all databases and for each one | Make a role once and leave it: PostgreSQL lets a role change its own password and its own settings, and nothing can take that away. The review found that memberships and role settings were not set right again |
| 35 | A password is 32 to 128 characters, each an ASCII letter, a digit, `-`, `.`, `_` or `~` | Any characters: these need no quoting in a connection URL, and the preparation that SCRAM applies to a password leaves them as they are, so no code for it is needed |
| 36 | The database is made from `template0`, in UTF-8, with PostgreSQL's built-in locale `C.UTF-8`, and `C` for `LC_COLLATE` and `LC_CTYPE`. A database found with another owner, encoding or locale is refused | The operating system's locale, or ICU: their sort order can change when the database's container gets a new operating system, and that breaks indexes on text. The cost: `lower()` follows PostgreSQL's Unicode tables, which change at a major version (18 moved to Unicode 16, 19 to Unicode 17), so the index on `lower(email)` needs a `REINDEX` after a major upgrade |
| 37 | No TLS between the server and the database. The database runs beside the server, on the install's own container network | TLS: a TLS feature of `sqlx` with bundled root certificates brings a licence outside the list (`CDLA-Permissive-2.0`, found in A1). If the database ever runs on another machine, this choice must change |
| 38 | A `Password` and a `Login` hide the password from their `Debug` form. An error names the user, never the password | sqlx's own connect options: their `Debug` form shows the password, so they are never printed |
| 39 | `sqlx` takes the defaults of its connect options from twelve `PG*` environment variables, and cannot make options without reading them. `Login::new` sets every value it can over them. Two still count: `PGHOSTADDR` sends the connection to another address, and `PGOPTIONS` adds settings to every session. Neither may be set where the server runs | No way was found to stop the reading. This meets choice 1 of [[server-skeleton-choices]]; Q is asked about it there |

### 5. Dependencies

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 40 | `sqlx` 0.9.1 with the features `postgres`, `runtime-tokio`, `migrate` and `uuid`, and no others | `macros` and `derive`: queries checked at build time need a database or a cache file then, and choice 3 checks queries by tests. `json` and the time types: nothing needs them yet. A TLS feature: see choice 37 |
| | *Changed in step A5 on 2026-11-29:* `sqlx` also has `json`, which writes and reads the details of an audit event. It brings `serde` and `serde_json`, which `axum` uses already, and `Cargo.lock` did not change. Was "and no others" until 2026-11-29. The time types are still off ([[audit-log-choices]], choice 39) | |
| 41 | The migrations are files in `crates/observatory-server/migrations/`, built into the program with `include_str!` from a list. A unit test holds the folder and the list to each other. sqlx keeps a checksum of each migration that ran, and refuses one that changed since: add a migration, never change one | sqlx's `migrate!` macro: it needs the `macros` feature |
| 42 | `base64`, `getrandom`, `hmac` and `sha2` make the verifier. `sqlx` already depends on each of them | A crate for SCRAM or PBKDF2: Claude's reading, one more package, where these four come with `sqlx` anyway |

### 6. Test design

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 43 | Each database test gets a database of its own, named `observatory_test_` and 32 random hex digits, and drops it when the test ends: after a pass, a failure or a panic. A guard refuses to drop any name of another form, and works only on the server of the variable. A test that passes and leaves a database behind fails. **Q's decision of 2026-11-29, accepted** | One shared database with each test in a transaction that is rolled back: the tests of `prepare` and `migrate` need whole databases. Leaving the databases to the throwaway server: before the drop was added, a full run left 74 databases, and the server used 1.09 GiB of memory, against 233 MiB with it |
| 44 | A database test fails, and does not skip, when `OBSERVATORY_TEST_DATABASE_URL` is missing. It fails with one sentence that names the script | Skip: a run without a database would pass and prove nothing |
| 45 | At most 8 tests hold a database at once. An advisory lock (`obs-test`) ties the test processes on one server together: each test holds it shared, and a test that changes the two roles holds it alone | No limit: a test holds up to five connections, and PostgreSQL allows 100 by default |
| 46 | In the tests, each role's password is the SHA-256 of the URL and the role's name | A random password per test: the roles belong to the whole server, and tests at the same moment must give them the same password |
| 47 | The database tests are one test program, `tests/database/`, in six files | A program per file: the tests run in parallel and share their helpers whole only inside one program |
| 48 | A test that reads the server's log lines installs one global subscriber, and keeps the lines per thread | A subscriber per thread: `tracing` decides once for each line in the code whether anyone listens, and asks the thread that reaches it first, so lines would be missed |

### 7. The gate's database script

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 49 | A script of its own, `scripts/with-test-database.sh COMMAND`, starts the server, runs the command beside it and removes the server. The gate calls it. A person runs the tests alone with `./scripts/with-test-database.sh cargo test`; plain `cargo test` fails the database tests | The server started inside `lint.sh`: Claude's reading, the tests could not run without the whole gate. A server that stays up between runs: Claude's reading, what one run left would reach the next. Decision 4 weighed "a second script for database tests" and turned it down as two commands to remember. The gate is still one command, but the tests alone now need the script |
| 50 | The image is pinned once, by its tag and by the digest of the list for all platforms (`postgres:19.0-trixie@sha256:4ea94de5…`), so the same line works on an arm64 Mac and on x86-64. The self-test checks that the server is PostgreSQL 19 | The tag alone: the bytes behind a tag can change |
| 51 | The data is in memory, so the image's volume is never made. The port is open to 127.0.0.1 only. Each container has a random name, a port that Docker chooses, and a label | A volume: Claude's reading, data on a disk that a killed run would leave behind. A port on every address: other machines on the network could reach the server. A fixed name or port: runs at the same time would collide |
| 52 | The password is new on every run: 32 random bytes as 64 hex digits. The script hands it to the container through a pipe, into a file in memory, and removes the file once PostgreSQL answers. It is never on a command line, in the container's settings or on a disk. Every connection over the network needs it, also one from inside the container | `POSTGRES_PASSWORD`: `docker inspect` shows it. No password: any process that reaches the port could log in |
| 53 | The server counts as ready when it listens on all addresses, asked over the socket file inside the container. Then the script finds the address from the caller's side: 127.0.0.1 and the published port first, then the container's address and port 5432. A probe counts only PostgreSQL's one-byte answer to a request for TLS | The first answer: the image starts PostgreSQL twice, first for its set-up. 127.0.0.1 alone: inside the `ubuntu:24.04` container that stands in for CI, 127.0.0.1 is that container's own |
| 54 | Exit status: the command's own. 125 when the script itself fails. 126 when the command cannot be run, and 127 when there is no such command, as `env` does | 1 for the script's own failures: it could not be told apart from a failed test. The review found 1 on two paths |
| 55 | On SIGINT, SIGTERM, SIGHUP and SIGQUIT the script signals the command and every process below it, waits at most 10 seconds, kills what is left, removes the server, and then ends by the same signal | The command alone: the review found that grandchildren of the command kept running, and that Ctrl-\ under the bash of macOS (3.2) left the container |
| 56 | The container's input is a pipe that only the script holds. When the script dies without cleaning up, as on SIGKILL, the input ends and PostgreSQL stops. Each start removes stopped containers with the label that are older than 120 seconds, with their volumes | `docker container prune`: Docker runs one prune at a time, so two gates that start together would collide, and a prune leaves volumes behind |
| 57 | The Docker calls of a run have time limits: 60 seconds for the start, 30 seconds for each removal | No limits: a Docker that stops answering would hold the gate for ever. Three kinds of call still have none; see Consequences |
| 58 | The sentence "Start Docker, then run the gate again." comes only when Docker cannot reach its daemon. A refused user, a missing `docker` command and a failed download each get a sentence of their own. Any other fault quotes the first line of Docker's own message | One sentence for every fault. The review found that every Docker error said "Start Docker", which misleads when Docker runs |
| 59 | The gate checks Docker as its first step, and downloads the image there, in the open, once. The script's self-test (43 tests) runs before the tests | The check at the test step: the person would learn it only after the minutes that clippy takes. The review found the first download hidden inside the self-test |
| 60 | A Python helper does what bash 3.2 cannot do well: give the command its Ctrl-C back, end by a signal, walk the tree of processes, put time limits on Docker, probe PostgreSQL and remove old containers. The script needs `python3`. Inside a container, the script works when that container has Docker's socket, runs as root and is on Docker's default network | Bash alone: bash 3.2, the one macOS has, cannot undo the ignored Ctrl-C of a command it starts in the background. The gate already needs Python 3.11 or newer |

## Options considered

Each row above names the option not taken for that choice. Three options concern the step as a whole:

| Option | Why not |
| --- | --- |
| Queries checked when the code is compiled | Turned down in choice 3 of [[install-and-claim-technical-choices]]. It needs the `macros` feature and a database or a cache file at build time |
| The database tests' server started from Rust, by a test library that drives Docker | Claude's reading: one more dependency under the licence check, and the gate's other steps could not use the server. The script also serves the container that stands in for CI |
| The database wired into the settings file, `serve` and `/readyz` in this step | Not done on purpose. The step's check is about the tables, and the server needs the database first in step C. Step C1 adds `[database]` to the settings file, and C2 gives `serve` its pool and `/readyz` its check |

## Rows that Q accepted

On 2026-12-03 Q accepted, as written, rows 18 (one organisation per install), 29 (the fields left for phase 3: "invited by", "end date"), 30 and every row after it (the roles and their passwords) ([[phase-2-choices-that-phase-3-builds-on]]). Q chose to accept the rows that the question page names, so that phase 3's contract (step A3 of [[keys-and-sign-in]]) could be written; Q did not read the other rows, and every other row of this page stays `proposed`. The page's status stays `proposed` because not all its rows are accepted.

## Consequences

- The work is recorded in [[database-and-the-gate]]. The tables, rights and roles are described in [[database]], and the gate in [[back-end-gate]].
- Q reviews these choices before step D of [[install-and-claim]] starts, one group per sitting.
- The plan holds notes for the later steps that these choices shape: A5, B2, B3, C1, C2, D1 to D4 and G1.
- Two choices of [[server-skeleton-choices]] meet this step: choice 1 (no environment variables) meets choice 39 here, and choice 6 (`/readyz` checks the database from A4) moves to step C2. Q is asked about both separately.
- The step added 100 packages to `Cargo.lock`. None is under MPL-2.0, and no licence joined the list.
- Known limits of the script: the first `docker version`, the image's look-up and download, and the removal of old containers have no time limit. A run killed by SIGKILL leaves a stopped container until a later run removes it, two minutes on.
- If a choice changes, the steps that build on it change first: 1 to 10 affect A5 and C2; 11 to 29 affect C and D; 30 to 39 affect B2 and B3; 43 to 60 affect every step's tests.
- Open questions this step left: [[spec-q16-one-organisation-per-install]], [[audit-record-where-it-came-from]], [[where-the-reset-code-is-stored]], [[where-the-passkey-ceremony-state-lives]], [[where-sign-in-wrong-tries-are-counted]].
- Step A5 changed or completed six of these choices on 2026-11-29, each with a dated row under it: 4 and 5 (the rights of types), 15 (the triggers of migration 1 fire ALWAYS since migration 3; was "the triggers of migration 1 are not ALWAYS" until 2026-11-29), 17 (the application may run the function of a check), 28 (what an audit event records) and 40 (`sqlx` gains `json`). Its own choices are in [[audit-log-choices]], for review with these before step D.
