---
title: "The database: tables, rights, rules and roles"
type: component
project: observatory
status: active
paths:
  - crates/observatory-server/migrations/
  - crates/observatory-server/src/db.rs
  - crates/observatory-server/src/db/
  - crates/observatory-server/tests/database/
owner: Q
created: 2026-11-29
updated: 2026-11-29
sources:
  - crates/observatory-server/migrations/0001_install_and_claim.sql
  - crates/observatory-server/src/db.rs
  - crates/observatory-server/src/db/scram.rs
  - crates/observatory-server/tests/database/rights.rs
  - crates/observatory-server/tests/database/support.rs
  - Cargo.toml
related:
  - "[[observatory-server]]"
  - "[[back-end-gate]]"
  - "[[database-and-the-gate]]"
  - "[[database-choices]]"
  - "[[install-and-claim]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[spec-q16-one-organisation-per-install]]"
  - "[[audit-record-where-it-came-from]]"
  - "[[where-the-reset-code-is-stored]]"
  - "[[where-the-passkey-ceremony-state-lives]]"
  - "[[where-sign-in-wrong-tries-are-counted]]"
tags:
  - database
  - server
  - phase-2
---

## Purpose

PostgreSQL 19 holds every record of an install. This page describes the first migration's twelve tables, the two roles and their rights, the rules the database keeps itself, and the `db` module of the server crate that prepares the database, migrates it and connects to it.

Step A4 of [[install-and-claim]] built it ([[database-and-the-gate]]). Its design choices are proposed in [[database-choices]].

Only the tests use it today. The settings file, `serve` and `/readyz` of [[observatory-server]] do not know the database yet: step C1 adds `[database]` to the settings file, and step C2 gives `serve` its pool and `/readyz` its check.

## Responsibilities

- Hold the records of phase 2: the organisation, people, accounts, passkeys, role grants, setup codes, claim tickets, sessions, recovery codes, setup steps, the settings and the audit log.
- Keep rules that hold whatever the server does: every time, every expiry, every mark, and the rules of one.
- Give the application role exactly the rights each table names, and nothing more.

It deliberately does not:

- Store a secret. A code that a person types is an Argon2id hash. A token that a browser holds is its SHA-256 digest. A role's password is a SCRAM-SHA-256 verifier.
- Encrypt its connections. The database runs beside the server on the install's own container network, and the build has no TLS.
- Guard the audit log against the owner yet. The application cannot change or delete an audit event; the trigger that stops every role is step A5.

## Interfaces

### The two roles

| Role | Owns | May | Used by |
| --- | --- | --- | --- |
| `observatory_owner` | The database and every object in it | Change the schema | `db::migrate` |
| `observatory_app` | Nothing | Read and write what each migration grants it, and nothing more | `db::connect`, for the server |

Neither role is a superuser, may make a role or a database, may replicate, may bypass row security, holds another role or is held by one. The application role may make no table, not even a temporary one, and no large object. Each role has a password of 32 to 128 characters, each an ASCII letter, a digit, `-`, `.`, `_` or `~`.

### Order

| Step | Logged in as | What it does |
| --- | --- | --- |
| 1. `db::prepare` | A superuser of PostgreSQL, in the database `postgres` | Makes the two roles with their passwords, or sets them right again, and makes the database for the owner. An install does this once |
| 2. `db::migrate` | `observatory_owner` | Runs the migrations that have not run yet, each in a transaction of its own |
| 3. `db::connect` | `observatory_app` | Opens a pool of connections for the server |

Each step may run again, and then changes nothing it did before. `migrate` and `connect` ask the database which role they are logged in as, and refuse the wrong one. `connect` also refuses an application role that is a superuser or can act as the owner.

`prepare` does this, under an advisory lock that it waits for at most 10 seconds:

1. It refuses to go on when either role holds another role or is held by one.
2. It makes a role that does not exist. A role that exists gets its password and its attributes again, and loses every setting it has, for all databases and for each one.
3. It takes from every role the right to connect to `postgres` and `template1` and to make temporary tables there.
4. It makes the database for the owner when it does not exist: from `template0`, in UTF-8, with PostgreSQL's built-in locale `C.UTF-8`, and `C` for `LC_COLLATE` and `LC_CTYPE`. A database that exists must belong to the owner and have that encoding and those locales.
5. In the database, it takes from every role the right to make a large object.

It never sends a password. It makes each role's SCRAM-SHA-256 verifier itself (`db/scram.rs`) and sends that. Before it does, it gives its own session 19 settings (`db::QUIET_SETTINGS`) that keep its statements out of PostgreSQL's logs and views. sqlx logs no statement of that session either.

### The `db` module

| Item | What it is |
| --- | --- |
| `prepare`, `prepare_waiting` | Step 1. `prepare` waits `PREPARE_WAIT` (10 seconds) for another preparation |
| `migrate` | Step 2 |
| `connect` | Step 3. A pool of at most the number of connections given, and at least 1 |
| `Login::new` | How to log in: server, database, role and password, without TLS. Its `Debug` form hides the password |
| `Login::from_options` | A login from options that sqlx made, such as a superuser's from a URL |
| `Password::new` | A password that follows the rules above. Its `Debug` form hides it |
| `DatabaseName::new` | A small letter first, then small letters, digits and `_`, at most 63 characters |
| `Role::Owner`, `Role::App` | The two roles, and their names |
| `DbError` | Each fault. The message states the fault, and whoever calls the step adds what to do |
| `INSTALL_DATABASE` | `observatory`, the database of an install |
| `MAINTENANCE_DATABASE` | `postgres`, the database that `prepare` must be logged in to |

Never print the `PgConnectOptions` that a login is made from: their `Debug` form shows the password.

### The tables

| Table | Holds | The application may |
| --- | --- | --- |
| `organisation` | The company. One per install | Read; add `name` |
| `person` | Someone who signs in: name, work email. The email is unique whatever its letters' case | Read; add `organisation_id`, `name`, `email` |
| `account` | The spec's "Local account", one per person. The emergency mark. Its id is also the user handle of its passkeys | Read; add `id`, `person_id`, `emergency` |
| `passkey` | A passkey of an account: the credential id (1 to 1023 bytes, unique) and the passkey library's object | Read and delete; add `account_id`, `credential_id`, `credential`; change `credential` |
| `role_grant` | A role that a person holds. Phase 2 knows `org_admin` only | Read; add `person_id`, `role`, `granted_by` |
| `setup_code` | The code that claims the install, as an Argon2id hash. Its wrong tries, its cancel and its use | Read; add `code_hash`; change `wrong_tries`, `cancelled_because`, `used_by` |
| `claim_ticket` | What a browser gets for a correct code, as the digest of its token | Read; add `setup_code_id`, `token_hash` |
| `session` | A signed-in browser, as the digest of its token | Read and delete; add `account_id`, `token_hash`; change `last_used_at` |
| `recovery_code` | A one-time code of the emergency account, as an Argon2id hash | Read; add `account_id`, `code_hash`; change `used_at` |
| `setup_step` | Progress through setup: `setup_code` and `account`, each `done` once | Read; add `step`, `state`, `changed_by` |
| `setting` | One row. `single_sign_on_works`, off by default | Read; change `single_sign_on_works` |
| `audit_event` | Who did what, to what, and when. A flag for the events a person must see | Read; add `action`, `flagged`, `actor`, `person_id`, `target_kind`, `target_id`, `details` |

Besides these, the application may connect to the install's database and look into the schema `public`. It holds no other right, here or in `postgres` and `template1`, and neither does `PUBLIC`. The exact list, 50 lines, is `RIGHTS_OF_THE_APPLICATION` in `tests/database/rights.rs`, and a test compares it with the catalog. A migration that adds a table, a column grant or a right changes that list in the same change.

### Times the database gives

The application names no time column. Every time is the database's `now()`.

| Table | Made at | Ends at | Marked by a trigger |
| --- | --- | --- | --- |
| `setup_code` | `made_at` | `expires_at`, 24 hours on, at most | `cancelled_at` when a reason is given, `used_at` when a person is named |
| `claim_ticket` | `made_at` | `expires_at`, 30 minutes on, at most | — |
| `session` | `started_at` | `expires_at`, 168 hours on, at most; and 12 hours after `last_used_at` | `last_used_at` at each use |
| `recovery_code` | `made_at` | — | `used_at` |
| `organisation`, `person`, `account`, `passkey` | `created_at` | — | — |
| `role_grant`, `setup_step`, `audit_event` | `granted_at`, `changed_at`, `at` | — | — |

Intervals are written in hours or minutes, never in days: a day in PostgreSQL follows the clock changes of the session's time zone. A unit test refuses days and longer units in every migration.

### Rules of one

| Index | Rule |
| --- | --- |
| `organisation_one_per_install` | One organisation per install. A second claim fails here, whatever the code says |
| `account_one_per_person` | One account per person |
| `account_one_emergency` | One emergency account |
| `role_grant_one_by_the_claim` | One role grant without a granter: the one the claim makes |
| `role_grant_once_per_person` | A person holds a role once |
| `setup_code_one_open` | At most one setup code that is neither used nor cancelled. An expired code stays open until it is replaced |
| `setup_code_used_once` | At most one setup code is ever used: the install is claimed once |
| `setting_one_row` (a check) | One row of settings |
| `person_email_unique` | One person per work email, on `lower(email)` |
| `passkey_credential_id_unique`, `claim_ticket_token_hash_unique`, `session_token_hash_unique` | No two alike |

### Triggers

Each runs before an update of a row, for every role, with `search_path = pg_catalog`. Each breach raises SQLSTATE 23514 with the rule's name as the constraint.

| Trigger | Refuses | Writes |
| --- | --- | --- |
| `setup_code_change` | Any change of a used or cancelled code (`setup_code_closed_for_good`). Wrong tries that fall or rise by more than one (`setup_code_wrong_tries_only_rise`) | `cancelled_at` and `used_at` as `now()` |
| `session_use` | A use of a session that has ended, at `expires_at` or after 12 hours without use (`session_has_ended`) | `last_used_at` as `now()` |
| `recovery_code_use` | Any change of a used code (`recovery_code_used_for_good`) | `used_at` as `now()` |

Checks worth knowing beside them: a setup code is cancelled in the same change as its 30th wrong try, with the reason `too_many_wrong_tries` (`setup_code_cancelled_at_30_wrong_tries`); a code cannot be used once it has expired (`setup_code_used_before_it_expires`); a cancel names its reason, `replaced` or `too_many_wrong_tries`; a hash of a code must be Argon2id; a token's digest is 32 bytes.

Names of people and companies have the type `plain_name`: 1 to 200 characters, no white space at either end, and no control character, line or paragraph separator, or character that turns the direction of the text. The joiners U+200C and U+200D are allowed.

An audit event's `action` has the form `<thing>.<what_happened>`, such as `setup_code.wrong_try`. Its `actor` is `person`, `visitor` or `server`, and `person_id` is set exactly when the actor is a person. Its `details` is an object, and never holds a code, a token or a password.

### Errors

| SQLSTATE | Meaning |
| --- | --- |
| 23514 | A check, or a rule that a trigger keeps |
| 23505 | A unique rule |
| 23503 | A row that points at a row that does not exist |
| 42501 | The role has no right to the statement |

Every rule and index has a name, so the error names the rule it broke. Step C2 turns names into the API's error codes.

### The environment

sqlx takes the defaults of its connect options from `PGHOST`, `PGPORT`, `PGUSER`, `PGPASSWORD`, `PGDATABASE`, `PGHOSTADDR`, `PGSSLMODE`, `PGSSLROOTCERT`, `PGSSLCERT`, `PGSSLKEY`, `PGAPPNAME` and `PGOPTIONS`, and cannot make options without reading them. `Login::new` sets every value it can over them. Two still count: `PGHOSTADDR` sends the connection to its address instead of the host, and `PGOPTIONS` adds settings to every session. Neither may be set where the server runs.

## Depends on

- PostgreSQL 19. The gate's tests use the image `postgres:19.0-trixie`, pinned by its digest in `scripts/with-test-database.sh` ([[back-end-gate]]). The install's database container comes in step B.
- `sqlx` 0.9.1 with `postgres`, `runtime-tokio`, `migrate` and `uuid`. `base64`, `getrandom`, `hmac` and `sha2` make the password verifier.
- [[observatory-server]]: the `db` module is part of the server crate.

## Key decisions

- [[install-and-claim-technical-choices]]: PostgreSQL 19 through `sqlx`, queries checked by tests (choice 3); the audit log's rule (choice 8).
- [[install-and-claim-decisions]]: the gate's database in Docker (decision 4).
- [[database-choices]]: the 60 choices of step A4. Proposed; Q reviews them before step D.
- [[spec-q16-one-organisation-per-install]]: the schema holds one organisation per install, the spec's default answer.

## Known issues

- The server does not use the database yet: the settings file, `serve` and `/readyz` do not know it (steps C1 and C2).
- Until step A5, the owner can change and delete audit events. After A5 too, the owner can turn a trigger off, so the owner's password must stay with the one command that migrates.
- After a major upgrade of PostgreSQL, rebuild `person_email_unique` with `REINDEX`: `lower()` follows PostgreSQL's Unicode tables, which change at a major version.
- On a PostgreSQL server that other programs share, `prepare` takes the rights to `postgres` and `template1` from their roles too.
- A role's verifier is stored in `pg_authid`, and so in the write-ahead log and in backups. It lets PostgreSQL check a password; it does not give the password back.
- An extension that PostgreSQL loads at its start, such as `pgaudit`, can see every statement by its own means. The install's database container must load none.
- The application's pool logs the text of each statement at the level `debug`, as sqlx does. Step D2 decides whether that stays.
- A password with a newline at its end is refused. Step B2 strips it when it reads a password file.
- No table holds yet: the reset code of step D4 ([[where-the-reset-code-is-stored]]), the passkey ceremony's state ([[where-the-passkey-ceremony-state-lives]]), the count of wrong sign-in tries ([[where-sign-in-wrong-tries-are-counted]]). No index serves the setup code's limit of 5 wrong tries in 15 minutes; step C1 adds one on `audit_event (action, at)`.
- Fields of the spec's records that the tables leave out: "invited by" and "end date" of a Local account (phase 3), and "acting as what", "where it came from" and "before and after" of an audit record, with its sealed chain ([[audit-record-where-it-came-from]]).
