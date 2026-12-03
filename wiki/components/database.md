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
updated: 2026-12-02
sources:
  - crates/observatory-server/migrations/0006_reset_code.sql
  - crates/observatory-server/src/reset.rs
  - crates/observatory-server/src/recovery.rs
  - crates/observatory-server/tests/database/reset.rs
  - crates/observatory-server/src/setup/account.rs
  - crates/observatory-server/src/passkey.rs
  - crates/observatory-server/migrations/0001_install_and_claim.sql
  - crates/observatory-server/migrations/0002_audit_log.sql
  - crates/observatory-server/migrations/0003_triggers_always_on.sql
  - crates/observatory-server/migrations/0004_versions_for_the_server.sql
  - crates/observatory-server/migrations/0005_session_use_moves_forward.sql
  - crates/observatory-server/src/session.rs
  - crates/observatory-server/src/setup/state.rs
  - crates/observatory-server/tests/database/resume.rs
  - crates/observatory-cli/src/start.rs
  - crates/observatory-server/src/db.rs
  - crates/observatory-server/src/setup.rs
  - crates/observatory-server/src/error.rs
  - crates/observatory-server/tests/database/claim.rs
  - crates/observatory-server/tests/database/program.rs
  - crates/observatory-server/src/db/scram.rs
  - crates/observatory-server/src/cli/admin.rs
  - crates/observatory-server/src/server.rs
  - crates/observatory-server/tests/database/tables.rs
  - crates/observatory-server/src/audit.rs
  - crates/observatory-server/tests/database/rights.rs
  - crates/observatory-server/tests/database/support.rs
  - crates/observatory-server/tests/database/audit.rs
  - crates/observatory-server/tests/database/triggers.rs
  - Cargo.toml
related:
  - "[[the-record]]"
  - "[[phase-2-open-points]]"
  - "[[install-guide]]"
  - "[[sign-in-and-out]]"
  - "[[sign-in-choices]]"
  - "[[sign-in-options-in-a-signed-cookie]]"
  - "[[refusals-counted-once-an-account-has-two-passkeys]]"
  - "[[first-account-with-a-passkey]]"
  - "[[first-account-choices]]"
  - "[[first-account-decisions]]"
  - "[[invisible-characters-in-names-and-emails]]"
  - "[[observatory-server]]"
  - "[[back-end-gate]]"
  - "[[database-and-the-gate]]"
  - "[[database-choices]]"
  - "[[audit-log]]"
  - "[[audit-log-choices]]"
  - "[[install-and-claim]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[spec-q16-one-organisation-per-install]]"
  - "[[audit-record-where-it-came-from]]"
  - "[[when-the-audit-chain-is-sealed]]"
  - "[[when-old-audit-events-are-removed]]"
  - "[[removing-a-person-named-in-the-audit-log]]"
  - "[[a-person-acting-in-no-role]]"
  - "[[where-the-reset-code-is-stored]]"
  - "[[where-the-passkey-ceremony-state-lives]]"
  - "[[where-sign-in-wrong-tries-are-counted]]"
  - "[[setup-codes-and-claim]]"
  - "[[claim-choices]]"
  - "[[setup-code-wrong-try-limit]]"
  - "[[claim-tickets-are-never-removed]]"
  - "[[observatory-cli]]"
  - "[[host-tool-choices]]"
  - "[[server-skeleton-choices]]"
  - "[[setup-state]]"
  - "[[setup-state-choices]]"
  - "[[images-and-start]]"
  - "[[images-and-start-choices]]"
  - "[[reading-the-setup-state-is-no-use-of-the-session]]"
  - "[[emergency-rule]]"
  - "[[emergency-rule-and-reset-decisions]]"
  - "[[emergency-rule-choices]]"
  - "[[reset-admin-on-an-install-written-before-the-reset-service]]"
  - "[[reset-choices]]"
  - "[[reset-code-cancelled-after-30-wrong-tries]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[keys-and-sign-in]]"
  - "[[single-sign-on-people-accounts-roles-and-sessions]]"
  - "[[phase-2-leftovers]]"
  - "[[small-choices-left-by-phase-2]]"
  - "[[interviews]]"
  - "[[checklist-records-and-sample-unit]]"
tags:
  - database
  - server
  - phase-2
---

## Purpose

PostgreSQL 19 holds every record of an install. This page describes the first migration's twelve tables, the thirteenth, `reset_code`, of the sixth migration (since step D4), the audit log's rules of the second migration, the two roles and their rights, the rules the database keeps itself, and the `db` module of the server crate that prepares the database, migrates it and connects to it.

Step A4 of [[install-and-claim]] built it ([[database-and-the-gate]]), and step A5 added the audit log's rules ([[audit-log]]). Their design choices are proposed in [[database-choices]] and [[audit-log-choices]]. The module `audit` of the server crate, which writes and reads the audit log, is described in [[observatory-server]].

| Migration | File | Step |
| --- | --- | --- |
| 1 | `migrations/0001_install_and_claim.sql` | A4: the twelve tables, the type `plain_name`, three triggers, the grants |
| 2 | `migrations/0002_audit_log.sql` | A5: the audit log's triggers, three columns and eleven rules, the type `person_role`, an index, the rights of types |
| 3 | `migrations/0003_triggers_always_on.sql` | A5: the three triggers of migration 1 fire ALWAYS. A fix found while A5's record was written |
| 4 | `migrations/0004_versions_for_the_server.sql` | C2: the application role may read the column `version` of `_sqlx_migrations`, and nothing else of it. No table, type, trigger or rule |
| 5 | `migrations/0005_session_use_moves_forward.sql` | E1: a use of a session never moves `last_used_at` back. It replaces the function of the trigger `session_use` in place, and grants nothing ([[setup-state]]) |
| 6 | `migrations/0006_reset_code.sql` | D4: the table `reset_code`, its nine checks and two indexes, the trigger `reset_code_change`, enabled ALWAYS, and the grants ([[reset-of-the-first-org-admin]]) |

The server uses the database since steps C1 and C2 ([[setup-codes-and-claim]]). `serve` opens a pool as the application role, `/readyz` checks the database, and the admin commands `prepare`, `migrate` and `setup-code` call `db::prepare`, `db::migrate` and the setup code's functions ([[observatory-server]]). Since step D4 `admin reset-admin` calls `reset::make_code`, as the application role. The install's database container comes from the host tool ([[observatory-cli]]). `serve` opens its pool with `db::connect_lazily` (`src/server.rs`), which connects only when a request needs a connection; `admin setup-code` and `admin reset-admin` open theirs with `db::connect` (`src/cli/admin.rs`). Was "Only the tests use it today. The settings file, `serve` and `/readyz` ... do not know the database yet" until 2026-11-29.

**Why migration 4.** `/readyz`, `admin setup-code` and, since step D4, `admin reset-admin` compare the migrations that ran with the program's own (`db::schema`), so that a database older or newer than the program is named as such. Was "`/readyz` and `admin setup-code`" until 2026-12-02: the page had not named `admin reset-admin` (`src/cli/admin.rs`). The application role needs to read the versions for that. A database that has not reached migration 4 gives "no right" (42501) for the read, which the server takes to mean that the database is older than the program. A database without sqlx's record of the migrations (42P01) counts as older too.

**Why migration 5.** Migration 1's trigger `session_use` wrote `now()` into `last_used_at` at each use. `now()` is the time at which the use's transaction began, not the time of the use. So a transaction that began before a second use, and changed the row after that use was saved, wrote the earlier time, and the session could end that much too early (never too late). Since migration 5 a use writes `greatest(OLD.last_used_at, now())`. The function keeps its rule word for word, still runs with `search_path = pg_catalog`, keeps its rights (the file's `REVOKE EXECUTE ... FROM PUBLIC` grants nothing), and the file enables the trigger ALWAYS again, as migration 3's rule asks. The server's module `session` holds its own condition to that rule's line ([[observatory-server]]). Step E1 added it, after the review ([[setup-state]]).

**Why migration 6** ([[reset-of-the-first-org-admin]]; its choices are proposed in [[reset-choices]]). Step D4's reset code needs a table: `setup_code` cannot hold it, because at most one setup code is ever used (`setup_code_used_once`), and the claim used that one, while a reset may happen many times. The table follows the setup code's rules, with two differences: a code names the account that it resets, and its use is a time alone (`used_at`), with no person, because whoever uses a reset code is a visitor. Each statement of the migration takes a short lock and reads no row, as the table is new. It proposes the answer to [[where-the-reset-code-is-stored]].

**Step D3 needed no migration** ([[emergency-rule]]). The table `recovery_code` of migration 1 was enough: the application adds a code with its account and its hash, and writes its use. The part of a code that finds it needs no column, because the salt of the stored hash is made from the account's id and that part, and the server finds a code by `split_part(code_hash, '$', 5)`. A new set of codes ends the old one by writing each unused code as used, since the application may not delete a code. Since step D3 a sign-in also reads and locks the recovery code that it uses up, and counts the refused emergency sign-ins of an account from the audit log. A reset writes nothing to `recovery_code`, by Q's decision of 2026-12-01 ([[emergency-rule-and-reset-decisions]]).

**Step D2 needed no migration either** ([[sign-in-and-out]]). A sign-in reads the passkey, the account and the setting `single_sign_on_works`, locks the passkey's row (`FOR UPDATE`), changes `passkey.credential` (the new counter and the flag BS), removes the browser's earlier session and adds the new one, with the rights that migration 1 gave. A sign-out removes a session. `GET /api/v1/me` marks a use of the session, and reads the person, the organisation and the role grants. The list of rights is unchanged. The state of a sign-in's options is in no table and in no memory of the server: it is in a cookie that the server signs ([[sign-in-options-in-a-signed-cookie]]).

**Step D1 needed no migration** ([[first-account-with-a-passkey]]). The claim writes the organisation, the person, the account, the passkey, the grant of `org_admin`, the use of the code, both steps and the session with the rights that migration 1 gave, in one transaction. The list of rights in `tests/database/rights.rs` is unchanged, at 55 lines, and no new table needs a `TargetKind`. What D1 settled about the records:

| Record | Since step D1 |
| --- | --- |
| `account.id` | Made by the server from the setup code's id, before the claim writes the account: the first 16 bytes of the SHA-256 of a fixed text and the code's id, as a UUID of version 8. It is the user handle of the account's passkeys. `emergency` is `true` |
| `passkey.credential` | `{"form":1,"relying_party_id":"…","library":"webauthn-rs 0.6","passkey":{…}}`, written as JSON through `sqlx`'s feature `json`. `form` marks this shape; a later shape, as for another version of the library, gets the next number. `relying_party_id` is the host of `public_address` the passkey was made for; `serve` and `/readyz` read every stored one back with `SELECT DISTINCT coalesce(credential->>'relying_party_id', '') FROM passkey`. None of it is secret, and none of it goes into a log or the audit log |
| `passkey.credential_id` | The bytes the authenticator chose: the server refuses an id outside 1 to 1023 bytes before the rule does, and maps the rules `passkey_credential_id_length` and `passkey_credential_id_unique` to `passkey_refused` |
| `person.name`, `person.email`, `organisation.name` | As typed, without white space at the ends. The server checks them as the domain `plain_name` and the rule `person_email_has_its_form` do, and checks more of an email. Nothing is normalised ([[invisible-characters-in-names-and-emails]]) |
| `setup_step` | Both steps of `Step::ALL`, `setup_code` and `account`, are marked done by the claim, by the new person |
| `role_grant` | One grant of `org_admin`, with `granted_by` empty |
| `claim_ticket` | No row is removed. The tickets of the used code stop being valid ([[claim-tickets-are-never-removed]]) |

The state between a passkey's two requests is kept in the server's memory, not in a table ([[where-the-passkey-ceremony-state-lives]]).

**Checked on 2026-12-02** (step G2 of [[install-and-claim]]). This page was read line by line against the six migrations, `tests/database/rights.rs`, `src/db.rs` and `src/audit.rs`. The sections "The columns", "Every rule by name", "Indexes that keep no rule" and "The types" are new from that reading. No test and no database ran for it. So what a test proves, and what PostgreSQL does in a session in `replica`, at a rewrite of a table or under a lock, is stated here as the migrations' comments and the tests' names state it, and was not seen again.

## Responsibilities

- Hold the records of phase 2: the organisation, people, accounts, passkeys, role grants, setup codes, claim tickets, sessions, recovery codes, setup steps, the settings and the audit log; since step D4 also reset codes.
- Keep rules that hold whatever the server does: every time, every expiry, every mark, and the rules of one. Since step A5 also: no audit event changes, and each new event has its parts in their form.
- Give the application role exactly the rights each table names, and nothing more.

It deliberately does not:

- Store a secret. A code that a person types is an Argon2id hash. A token that a browser holds is its SHA-256 digest. A role's password is a SCRAM-SHA-256 verifier.
- Encrypt its connections. The database runs beside the server on the install's own container network, and the build has no TLS.
- Stop the owner from changing the audit log's definition. Since step A5 no role can change or delete an audit event, the owner and a superuser included; but the owner can still change the table itself, and nothing shows such a change afterwards (see "What the audit log's rule cannot stop"). Was "Guard the audit log against the owner yet. The application cannot change or delete an audit event; the trigger that stops every role is step A5." until 2026-11-29.
- Hold free text in an audit event. Its details hold only flags, whole numbers, ids and words.

## Interfaces

### The two roles

| Role | Owns | May | Used by |
| --- | --- | --- | --- |
| `observatory_owner` | The database and every object in it | Change the schema | `db::migrate` |
| `observatory_app` | Nothing | Read and write what each migration grants it, and nothing more | `db::connect_lazily`, for `serve`; `db::connect`, for `admin setup-code` and `admin reset-admin`. Was "`db::connect`, for the server" until 2026-12-02 |

Neither role is a superuser, may make a role or a database, may replicate, may bypass row security, holds another role or is held by one. The application role may make no table, not even a temporary one, and no large object. `prepare` gives each role the same attributes on every run (`ROLE_ATTRIBUTES` in `db.rs`): `LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS CONNECTION LIMIT -1 VALID UNTIL 'infinity'`. Each role has a password of 32 to 128 characters, each an ASCII letter, a digit, `-`, `.`, `_` or `~`.

### Order

| Step | Logged in as | What it does |
| --- | --- | --- |
| 1. `db::prepare` | A superuser of PostgreSQL, in the database `postgres` | Makes the two roles with their passwords, or sets them right again, and makes the database for the owner. An install does this once |
| 2. `db::migrate` | `observatory_owner` | Runs the migrations that have not run yet, each in a transaction of its own. sqlx holds an advisory lock of the database meanwhile, so two callers wait for each other. It refuses to go on when a migration that ran has changed since, and when the database has a migration that the program does not know |
| 3. `db::connect` or `db::connect_lazily` | `observatory_app` | Opens a pool of connections. `connect` logs in at once and fails when it cannot. `connect_lazily` never fails: it logs in when a connection is first needed |

Each step may run again, and then changes nothing it did before. `migrate` and `connect` ask the database which role they are logged in as, and refuse the wrong one. `connect` also refuses an application role that is a superuser or can act as the owner. `connect_lazily` makes the same checks on each new connection, and closes one that fails them.

`prepare` first makes the two verifiers, logs in, and refuses a login that is not a superuser (`DbError::NotSuperuser`) or is to another database than `postgres` (`DbError::NotTheMaintenanceDatabase`). Then it quiets its session and takes the lock. The lock's key is the ASCII text `obs-prep` (`PREPARE_LOCK`).

`prepare` does this, under an advisory lock that it waits for at most 10 seconds:

1. It refuses to go on when either role holds another role or is held by one.
2. It makes a role that does not exist. A role that exists gets its password and its attributes again, and loses every setting it has, for all databases and for each one.
3. It takes from every role the right to connect to `postgres` and `template1` and to make temporary tables there.
4. It makes the database for the owner when it does not exist: from `template0`, in UTF-8, with PostgreSQL's built-in locale `C.UTF-8`, and `C` for `LC_COLLATE` and `LC_CTYPE`. A database that exists must belong to the owner and have that encoding and those locales.
5. In the database, on a second connection, it takes from every role the right to run the five functions that make a large object: `lo_create(oid)`, `lo_creat(integer)`, `lo_from_bytea(oid, bytea)`, `lo_import(text)` and `lo_import(text, oid)`.

It never sends a password. It makes each role's SCRAM-SHA-256 verifier itself (`db/scram.rs`) and sends that. It makes or changes both roles, and clears their settings, in one transaction. Before it does, it gives its own session 19 settings (`db::QUIET_SETTINGS`) that keep its statements out of PostgreSQL's logs and views. sqlx logs no statement of that session either.

### The `db` module

| Item | What it is |
| --- | --- |
| `prepare`, `prepare_waiting` | Step 1. `prepare` waits `PREPARE_WAIT` (10 seconds) for another preparation |
| `migrate` | Step 2 |
| `connect` | Step 3. A pool of at most the number of connections given, and at least 1 |
| `connect_lazily` | The pool of `serve`: the same size, made without a login. Each new connection is checked as `connect` checks its first. A request waits at most `ACQUIRE_WAIT` for a connection |
| `connection` | One connection of a pool. A failure is `DbError::Connect`, which the API answers with `not_ready` |
| `schema`, `Schema` | How the migrations that ran compare with the program's: `Current`, `Older` or `Newer`. It reads the column `version` that migration 4 grants. No record (42P01) or no right (42501) is `Older` |
| `ACQUIRE_WAIT` | 5 seconds |
| `PREPARE_LOCK` | The key of the advisory lock of `prepare`: the ASCII text `obs-prep` as a number |
| `QUIET_SETTINGS` | The 19 settings that `prepare` gives its session |
| `Login::new` | How to log in: server, database, role and password, without TLS. Its `Debug` form hides the password |
| `Login::from_options` | A login from options that sqlx made, such as a superuser's from a URL |
| `Login::superuser` | The login of a superuser of PostgreSQL to the database `postgres`, without TLS: what `prepare` needs |
| `Server::new` | Where a PostgreSQL server listens: a host name or an IP address, and a port |
| `Password::new` | A password that follows the rules above. Its `Debug` form hides it, it has no `Display`, and its memory is wiped when it is dropped |
| `Password::from_file` | The password in a file. It reads at most `PASSWORD_FILE_BYTES` (1024), takes away one line break at the end (`\n` or `\r\n`), and refuses a folder, a named pipe and a socket. Its error names the file and the fault, never the content |
| `DatabaseName::new` | A small letter first, then small letters, digits and `_`, at most 63 characters |
| `DatabaseName::install` | The name `observatory` |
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
| `account` | The spec's "Local account", one per person. The emergency mark. Its id is also the user handle of its passkeys; since step D1 the claim makes it from the setup code's id | Read; add `id`, `person_id`, `emergency` |
| `passkey` | A passkey of an account: the credential id (1 to 1023 bytes, unique) and the passkey library's object, since step D1 inside a shape with a version mark and the relying party's id | Read and delete; add `account_id`, `credential_id`, `credential`; change `credential` |
| `role_grant` | A role that a person holds. Phase 2 knows `org_admin` only. Since migration 2 `role` has the type `person_role`, which the audit log shares | Read; add `person_id`, `role`, `granted_by` |
| `setup_code` | The code that claims the install, as an Argon2id hash. Its wrong tries, its cancel and its use | Read; add `code_hash`; change `wrong_tries`, `cancelled_because`, `used_by` |
| `claim_ticket` | What a browser gets for a correct code, as the digest of its token | Read; add `setup_code_id`, `token_hash` |
| `session` | A signed-in browser, as the digest of its token | Read and delete; add `account_id`, `token_hash`; change `last_used_at` |
| `recovery_code` | A one-time code of the emergency account, as an Argon2id hash. Since step D3 the server writes and uses it (`recovery`): the hash's salt carries the part of the code that finds it, and a code is checked with the cost that its own hash names | Read; add `account_id`, `code_hash`; change `used_at` |
| `reset_code` | Since migration 6. The one-time code that resets an account, as an Argon2id hash: the account, its wrong tries, its cancel and its use. A used or cancelled code stays, as the record of the reset | Read; add `account_id`, `code_hash`; change `wrong_tries`, `cancelled_because`, `used_at` |
| `setup_step` | Progress through setup: `setup_code` and `account`, each `done` once | Read; add `step`, `state`, `changed_by` |
| `setting` | One row. `single_sign_on_works`, off by default | Read; change `single_sign_on_works` |
| `audit_event` | Who did what, acting as what, to what, where it came from, what changed, and when. A flag for the events a person must see. No role may change or delete an event (migration 2) | Read; add `action`, `flagged`, `actor`, `person_id`, `acting_as`, `way_in`, `request_id`, `target_kind`, `target_id`, `details` (the three in the middle since migration 2) |

Besides these, the application may connect to the install's database, look into the schema `public`, and run the function `audit_event_details_have_their_form(jsonb)`, which a check of the audit log calls (since migration 2). It holds no other right, here or in `postgres` and `template1`, and neither does `PUBLIC`. Since migration 4 it may also read the column `version` of sqlx's record of the migrations, `_sqlx_migrations`, and no other column of it. The exact list, 55 lines, is `RIGHTS_OF_THE_APPLICATION` in `tests/database/rights.rs`, and a test compares it with the catalog. Migration 5 grants nothing, so the list stays at 55 lines; the test of the versions the application reads now expects `[1, 2, 3, 4, 5]`. Since migration 6 the list has 61 lines: six for `reset_code`. The test knows thirteen tables, and expects the versions `[1, 2, 3, 4, 5, 6]`. Was 55 lines until 2026-12-01. Was 54 lines until 2026-11-29, when migration 4 added that one; was 50 before migration 2 added the three columns and the function. A migration that adds a table, a column grant or a right changes that list in the same change.

Since migration 2 the test also compares the rights to types: the domains and the row type of each table, not the array types. No role but the owner may use a type of the schema, not `PUBLIC` and not the application, and no statement of the application needs that right: a value goes into a column of a domain without it. Migration 2 took USAGE from every type there, and its default rights take it from every type and domain made later. They do not reach the row type of a table made later, so **a migration that makes a table also runs `REVOKE USAGE ON TYPE <table> FROM PUBLIC`**. The test of the rights fails until it does.

### The columns

Every column of each table, in the order of its migration. The table above says which of them the application may write.

| Table | Columns |
| --- | --- |
| `organisation` | `id`, `name` (`plain_name`), `created_at` |
| `person` | `id`, `organisation_id`, `name` (`plain_name`), `email`, `created_at` |
| `account` | `id`, `person_id`, `emergency` (false by default), `created_at` |
| `passkey` | `id`, `account_id`, `credential_id` (bytes), `credential` (jsonb), `created_at` |
| `role_grant` | `id`, `person_id`, `role` (`person_role` since migration 2, text before), `granted_by` (may be empty), `granted_at` |
| `setup_code` | `id`, `code_hash`, `made_at`, `expires_at`, `wrong_tries` (0 by default), `cancelled_at`, `cancelled_because`, `used_at`, `used_by` |
| `claim_ticket` | `id`, `setup_code_id`, `token_hash` (bytes), `made_at`, `expires_at` |
| `session` | `id`, `account_id`, `token_hash` (bytes), `started_at`, `last_used_at`, `expires_at` |
| `recovery_code` | `id`, `account_id`, `code_hash`, `made_at`, `used_at` |
| `reset_code` | `id`, `account_id`, `code_hash`, `made_at`, `expires_at`, `wrong_tries` (0 by default), `cancelled_at`, `cancelled_because`, `used_at` |
| `setup_step` | `step` (the primary key), `state`, `changed_by`, `changed_at` |
| `setting` | `one_row` (the primary key, always true), `single_sign_on_works` (false by default) |
| `audit_event` | `id` (a whole number of 64 bits that the database always gives), `at`, `action`, `flagged` (false by default), `actor`, `person_id`, `target_kind`, `target_id`, `details` (jsonb, `{}` by default); since migration 2 `acting_as` (`person_role`), `way_in`, `request_id` |

Every `id` but the audit event's is a UUID that the database makes with `gen_random_uuid()`, and is the primary key. Every time is a `timestamptz`. A time that a row is made with has the default `now()`, or `now()` plus the table's interval for an expiry. A time that marks something done (`cancelled_at`, `used_at`) starts empty, and a trigger writes it.

### Every rule by name

Each rule that a migration names, by table. A primary key has no name in a migration, so it has the name that PostgreSQL gives it; this page does not state those names, because no database was read for it. The rules of `audit_event` are in "The audit log" below.

| On | Checks | Rows that must exist (foreign keys) | Rules of one (unique) |
| --- | --- | --- | --- |
| `plain_name` (type) | `plain_name_length`, `plain_name_has_no_space_at_the_ends`, `plain_name_has_no_control_character` | | |
| `person_role` (type, migration 2) | `person_role_known` | | |
| `organisation` | | | `organisation_one_per_install` |
| `person` | `person_email_has_its_form` | `person_organisation_exists` | `person_email_unique` |
| `account` | | `account_person_exists` | `account_one_per_person`, `account_one_emergency` |
| `passkey` | `passkey_credential_id_length`, `passkey_credential_is_an_object` | `passkey_account_exists` | `passkey_credential_id_unique` |
| `role_grant` | `role_grant_known_role` until migration 2 dropped it for `person_role_known` | `role_grant_person_exists`, `role_grant_granter_exists` | `role_grant_once_per_person` (on the person and the role), `role_grant_one_by_the_claim` |
| `setup_code` | `setup_code_hash_is_argon2id`, `setup_code_lasts_at_most_24_hours`, `setup_code_wrong_tries_in_range` (0 to 30), `setup_code_cancelled_at_30_wrong_tries`, `setup_code_known_cancel_reason`, `setup_code_cancel_has_its_reason`, `setup_code_cancelled_after_it_was_made`, `setup_code_use_has_its_person`, `setup_code_used_before_it_expires`, `setup_code_used_or_cancelled` | `setup_code_user_exists` | `setup_code_one_open`, `setup_code_used_once` |
| `claim_ticket` | `claim_ticket_token_hash_is_sha256`, `claim_ticket_lasts_at_most_30_minutes` | `claim_ticket_code_exists` | `claim_ticket_token_hash_unique` |
| `session` | `session_token_hash_is_sha256`, `session_lasts_at_most_7_days` (168 hours), `session_used_while_it_lasts` | `session_account_exists` | `session_token_hash_unique` |
| `recovery_code` | `recovery_code_hash_is_argon2id`, `recovery_code_used_after_it_was_made` | `recovery_code_account_exists` | |
| `reset_code` (migration 6) | `reset_code_hash_is_argon2id`, `reset_code_lasts_at_most_24_hours`, `reset_code_wrong_tries_in_range` (0 to 30), `reset_code_cancelled_at_30_wrong_tries`, `reset_code_known_cancel_reason`, `reset_code_cancel_has_its_reason`, `reset_code_cancelled_after_it_was_made`, `reset_code_used_before_it_expires`, `reset_code_used_or_cancelled` | `reset_code_account_exists` | `reset_code_one_open` |
| `setup_step` | `setup_step_known_step` (`setup_code`, `account`), `setup_step_known_state` (`done`) | `setup_step_person_exists` | |
| `setting` | `setting_one_row` | | |

Seven more rules are kept by triggers and have no object of their own: `setup_code_closed_for_good`, `setup_code_wrong_tries_only_rise`, `session_has_ended`, `recovery_code_used_for_good`, `reset_code_closed_for_good`, `reset_code_keeps_what_it_was_made_with` and `reset_code_wrong_tries_only_rise`. The audit log's triggers keep an eighth, `audit_event_kept_for_good`. See "Triggers".

### Indexes that keep no rule

| Index | On | For |
| --- | --- | --- |
| `passkey_account` | `passkey (account_id)` | The passkeys of an account |
| `session_account` | `session (account_id)` | The sessions of an account |
| `recovery_code_account` | `recovery_code (account_id)` | The codes of an account |
| `reset_code_account` (migration 6) | `reset_code (account_id)` | The codes of an account |
| `audit_event_action_at` (migration 2) | `audit_event (action, at)` | The counts of the audit log; see "The audit log" |

The indexes that keep a rule of one are in "Rules of one" below.

### The types

Two, both domains over text: `plain_name` (migration 1), for the names of people and companies, and `person_role` (migration 2), for `role_grant.role` and `audit_event.acting_as`. PostgreSQL also makes a row type with each table. No role but the owner may use any of them.

### Times the database gives

The application names no time column. Every time is the database's `now()`.

| Table | Made at | Ends at | Marked by a trigger |
| --- | --- | --- | --- |
| `setup_code` | `made_at` | `expires_at`, 24 hours on, at most | `cancelled_at` when a reason is given, `used_at` when a person is named |
| `claim_ticket` | `made_at` | `expires_at`, 30 minutes on, at most | — |
| `reset_code` (since migration 6) | `made_at` | `expires_at`, 24 hours on, at most | `cancelled_at` when a reason is given, `used_at` when the use is marked |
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
| `reset_code_one_open` (since migration 6) | At most one reset code that is neither used nor cancelled, for the whole install and not for each account. An expired code stays open until it is replaced. A later phase that resets other accounts decides whether each may have a code of its own |
| `setting_one_row` (a check) | One row of settings |
| `person_email_unique` | One person per work email, on `lower(email)` |
| `passkey_credential_id_unique`, `claim_ticket_token_hash_unique`, `session_token_hash_unique` | No two alike |

### Triggers

The three of migration 1. Each runs before an update of a row, for every role, with `search_path = pg_catalog`. Each breach raises SQLSTATE 23514 with the rule's name as the constraint. Since migration 3 each fires ALWAYS: also in a session whose `session_replication_role` is `replica`, the setting with which a superuser turns ordinary triggers off. Was "They have PostgreSQL's ordinary setting, not ALWAYS, so they do not fire in a session whose `session_replication_role` is `replica`, which a superuser may set." until 2026-11-29. The audit log's triggers are below.

**Every trigger and rule fires ALWAYS.** The schema has seven triggers, three of migration 1, three of the audit log and, since migration 6, `reset_code_change`, and no rule. Was six until 2026-12-01. A later migration that makes a trigger or a rule makes it ALWAYS in the same file (`ALTER TABLE ... ENABLE ALWAYS TRIGGER ...`). The test `every_trigger_and_rule_of_the_schema_fires_always` fails until it does; it also counts the seven triggers.

**What `replica` still turns off: the foreign keys.** PostgreSQL keeps a foreign key with triggers of its own, which a session in `replica` skips. Such a session can write a row that points at a row that does not exist, or remove a row that others point at. Only a superuser may change those triggers, and the owner, which runs the migrations, is none, so no migration can make them fire ALWAYS. A check, NOT NULL, a unique index and the rule of a domain rest on no trigger, and still hold.

Only a superuser may set `session_replication_role`, or a role to which a superuser gave the right (`GRANT SET ON PARAMETER`). Neither `observatory_owner` nor `observatory_app` may; the test of the rights would find such a grant to the application. A test shows each of these (`replica_turns_off_the_foreign_keys_and_nothing_else_and_only_a_superuser_may_set_it`).

| Trigger | Refuses | Writes |
| --- | --- | --- |
| `setup_code_change` | Any change of a used or cancelled code (`setup_code_closed_for_good`). Wrong tries that fall or rise by more than one (`setup_code_wrong_tries_only_rise`) | `cancelled_at` and `used_at` as `now()` |
| `session_use` | A use of a session that has ended, at `expires_at` or after 12 hours without use (`session_has_ended`) | `last_used_at` as the later of its old value and `now()`, since migration 5. Was "`last_used_at` as `now()`" until 2026-11-29 |
| `recovery_code_use` | Any change of a used code (`recovery_code_used_for_good`) | `used_at` as `now()` |
| `reset_code_change` (migration 6) | Any change of a used or cancelled code (`reset_code_closed_for_good`). A change of its id, account, hash, time or expiry (`reset_code_keeps_what_it_was_made_with`; the page did not name the id until 2026-12-02). Wrong tries that fall or rise by more than one (`reset_code_wrong_tries_only_rise`) | `cancelled_at` and `used_at` as `now()` |

Checks worth knowing beside them: a setup code is cancelled in the same change as its 30th wrong try, with the reason `too_many_wrong_tries` (`setup_code_cancelled_at_30_wrong_tries`); a code cannot be used once it has expired (`setup_code_used_before_it_expires`); a cancel names its reason, `replaced` or `too_many_wrong_tries`; a hash of a code must be Argon2id; a token's digest is 32 bytes. A reset code has the same checks under its own names (`reset_code_cancelled_at_30_wrong_tries`, `reset_code_used_before_it_expires`, `reset_code_known_cancel_reason`, `reset_code_hash_is_argon2id`), and both kinds of code are used or cancelled, never both (`setup_code_used_or_cancelled`, `reset_code_used_or_cancelled`). Was "and one more: a code is used or cancelled, never both (`reset_code_used_or_cancelled`)" until 2026-12-02: the setup code has had the same check since migration 1. The one check that a setup code has and a reset code has not is `setup_code_use_has_its_person`, because a reset code names no person. The trigger of a setup code has no rule like `reset_code_keeps_what_it_was_made_with`: there the missing column rights alone stop the application.

Names of people and companies have the type `plain_name`: 1 to 200 characters, no white space at either end, and no control character, line or paragraph separator, or character that turns the direction of the text. The joiners U+200C and U+200D are allowed.

An audit event's `action` has the form `<thing>.<what_happened>`, such as `setup_code.wrong_try`. Its `actor` is `person`, `visitor` or `server`, and `person_id` is set exactly when the actor is a person. Its `details` is an object, and never holds a code, a token or a password. Migration 2 added the rest of its rules: see the next section.

### The audit log

Step A5 built it ([[audit-log]]), from Q's answer to [[audit-record-where-it-came-from]]. Its choices are in [[audit-log-choices]]. The server writes and reads it through the module `audit` alone ([[observatory-server]]).

**Columns.**

| Column | Holds | Since |
| --- | --- | --- |
| `id` | The event's place in the order, from the database. Taken when the event is written, not when it commits | 1 |
| `at` | The time, from the database: the time the writing transaction began | 1 |
| `action` | What happened, `<thing>.<what_happened>`, at most 100 characters | 1 |
| `flagged` | Whether a person must see it | 1 |
| `actor`, `person_id` | Who: `person` with the person's id, `visitor` or `server` | 1 |
| `acting_as` | The role the person acted in, of the type `person_role`. Empty when a person acted in no role, and always for a visitor and the server | 2 |
| `way_in` | `api` for a request to the API, `command` for a command on the server | 2 |
| `request_id` | The server's own id of the request (`x-request-id`), for the API alone | 2 |
| `target_kind`, `target_id` | To what: the name of a table and a row's id, both or neither | 1 |
| `details` | The facts, and what changed under `before` and `after` | 1 |

An event written before migration 2 has its three new columns empty, which says that these facts were not recorded then.

**Rules.** A rule that is NOT VALID holds for every event written since migration 2, and was never checked on the older ones, which could break it. No event changes, so no old one is checked later.

| Rule | Keeps | Migration | Checked on old events |
| --- | --- | --- | --- |
| `audit_event_action_form` | The form of an action | 1 | Yes |
| `audit_event_known_actor` | The actor is `person`, `visitor` or `server` | 1 | Yes |
| `audit_event_person_is_the_actor` | A person's id exactly when the actor is a person | 1 | Yes |
| `audit_event_person_exists` (foreign key) | The person exists | 1 | Yes |
| `audit_event_target_kind_form` | A kind of target is one word, at most 63 characters | 1 | Yes |
| `audit_event_target_is_whole` | A kind and an id, both or neither | 1 | Yes |
| `audit_event_details_is_an_object` | The details are an object | 1 | Yes |
| `audit_event_known_way_in` | The way in is `api` or `command` | 2 | Yes |
| `audit_event_request_id_with_the_api` | A request id exactly for the API | 2 | Yes |
| `audit_event_request_id_is_not_nil` | The request id is not the nil UUID | 2 | Yes |
| `audit_event_server_acts_by_command` | A command exactly when the actor is the server | 2 | Yes |
| `audit_event_only_a_person_acts_in_a_role` | A visitor and the server act in no role | 2 | Yes |
| `person_role_known` (of the type `person_role`) | A role is `org_admin`. Shared with `role_grant.role` | 2 | Yes |
| `audit_event_way_in_is_given` | A new event states its way in | 2 | No: NOT VALID |
| `audit_event_before_and_after_have_their_shape` | `before` and `after` come together, as objects of at least one field that name the same fields | 2 | No: NOT VALID |
| `audit_event_before_differs_from_after` | A change changes something | 2 | No: NOT VALID |
| `audit_event_details_have_their_form` | Each value is a flag, a whole number of 64 bits, an id or a word, under a key of the form of a name | 2 | No: NOT VALID |
| `audit_event_details_at_most_8192_bytes` | The details are at most 8192 bytes as text | 2 | No: NOT VALID |
| `audit_event_always_flagged_action_is_flagged` | `account.emergency_sign_in` and `account.reset` are flagged | 2 | No: NOT VALID |

The rules of migration 2 that are checked on old events pass on them all the same: a test of an empty column is unknown, and a check passes when its test is unknown. `person_role_known` replaces migration 1's check `role_grant_known_role` on `role_grant.role`, which no longer exists.

A name in the details, and a word as a value, is a small ASCII letter, then small letters, digits and `_`, at most 63 characters, and neither `before` nor `after`. An id is a UUID with hyphens and small letters. The function `audit_event_details_have_their_form(jsonb)` checks this. It is written in SQL, runs with `search_path = pg_catalog`, is IMMUTABLE and PARALLEL SAFE, and only the application and the owner may run it: a check runs a function with the rights of the role that writes the row.

**Triggers.** No role may change or remove an event: not the application, not the owner, not a superuser.

| Trigger | Fires | On |
| --- | --- | --- |
| `audit_event_refuse_update` | Before each row | `UPDATE`, a `MERGE` that updates, `INSERT ... ON CONFLICT DO UPDATE` |
| `audit_event_refuse_delete` | Before each row | `DELETE`, a `MERGE` that deletes |
| `audit_event_refuse_truncate` | Before the statement | `TRUNCATE`, also one that a `TRUNCATE ... CASCADE` of another table reaches |

Each calls `audit_event_refuse_change()`, which raises SQLSTATE 23514 with the rule `audit_event_kept_for_good`. The function runs with `search_path = pg_catalog`, and nobody may run it. The triggers are enabled ALWAYS, so they fire also when `session_replication_role` is `replica`. A statement that changes no row passes. The application meets "no right" (42501) before any trigger, as it has no right to update, delete or truncate an event.

**Index.** `audit_event_action_at` on `(action, at)`, for a count of one action in a recent period. Step C1 no longer counts with it: Q dropped the setup code's limit of 5 wrong tries in 15 minutes on 2026-11-29 ([[setup-code-wrong-try-limit]]). A limit of wrong sign-ins (step D2) may use it. Since step D2 it serves the count of the refused sign-ins of one account in 24 hours (`audit::count_on_within`, which adds the target to the condition); a test reads the plan of that statement and finds the index in it. It also serves two more statements of the module `audit`, both for the sign-in (`src/sign_in.rs`; added to this page on 2026-12-02): `count_by_a_visitor_on_within`, the count of the refused emergency sign-ins of one account, and `recorded_in_request_within`, whether an event of one action came from one request. No index holds the request's id. `audit::count_within`, the count without a target, is called by the tests alone. Every one of these reads the table `ONLY`, without child tables. Was "such as the wrong setup codes of the last 15 minutes (step C1)" until 2026-11-29.

**The actions written so far.** Since steps C1 and C2: `setup_code.wrong_try` (a visitor, on the code; the facts `wrong_tries` and `cancelled`; flagged for the 30th, which cancels the code), `setup_code.made` (a command, on the new code; the fact `replaced` names a code it cancelled) and `claim_ticket.issued` (a visitor, on the ticket; the fact `setup_code`). Since step D1 (2026-11-30): `install.claimed` (the new person, in no role, on the account; the ids `setup_code`, `claim_ticket`, `organisation`, `passkey`, `role_grant` and `session`, the word `role`, the number `algorithm`, and the flags `emergency`, `backup_eligible` and `backed_up`; flagged) and `install.claim_lost` (a visitor, on the claim ticket; the fact `setup_code`; flagged), by Q's decision ([[first-account-decisions]]). Both are flagged by the server; neither is in the rule `audit_event_always_flagged_action_is_flagged`, so no migration was needed. Since step D2 (2026-12-01): `account.signed_in` (the person, in no role, on the account; the ids `passkey`, `session` and, when one was ended, `ended_session`; the flag `backed_up`; not flagged), `account.sign_in_refused` (a visitor, on the account; the id `passkey` and the word `reason`; flagged; at most 10 for one account in any 24 hours), `account.signed_out` (the person, in no role, on the account; the id `session`; not flagged), and `account.emergency_sign_in` (a visitor, on the account; the id `passkey` and the word `reason`, `recovery_code_needed`; always flagged, by the database's rule), for a passkey of the emergency account that passed while single sign-on works ([[sign-in-and-out]]). The three new actions are names in the program's list; none is in the rule `audit_event_always_flagged_action_is_flagged`, so no migration was needed. Since step D3 (2026-12-01): `account.emergency_sign_in` is also written for a sign-in with a recovery code that passes (the person, in no role, on the account; the facts of `account.signed_in`, the id `recovery_code` and the number `recovery_codes_left`), and a refused one may have the reason `recovery_code_wrong` or `not_finished`, and the flag `later_refusals_not_recorded` on the last one recorded in a period; at most 10 refused ones of one account are recorded in any 24 hours, by Q's decision ([[emergency-rule-and-reset-decisions]]). Since step D4 (2026-12-01): `account.reset` (always flagged, by the database's rule; once from the server by a command when a reset code is made, with the word `stage`, `code_made`, and the ids `reset_code` and `replaced`; once from a visitor when the code is used, with `passkey_replaced`, the ids `reset_code` and `passkey`, the numbers `passkeys_removed`, `sessions_ended` and `algorithm`, and the flags `backup_eligible` and `backed_up`; on the account both times) and the new action `reset_code.wrong_try` (a visitor, on the code; the facts `wrong_tries` and `cancelled`; flagged for the 30th). `reset_code.wrong_try` is a name in the program's list, and `reset_code` a tenth target kind; neither needed a change of the audit log's rules. The one other action of the program's list, `setting.changed`, is written by a later step. Was "The other two actions of the program's list, `account.reset` and `setting.changed`, are written by later steps" until 2026-12-01. Was "The other three actions of the program's list, `account.emergency_sign_in`, `account.reset` and `setting.changed`, are written by later steps" until 2026-12-01. Was "The other four actions of the program's list are written by later steps" until 2026-11-30.

**The program's lists, as checked on 2026-12-02.** `audit::Action` has twelve actions: `setup_code.wrong_try`, `setup_code.made`, `claim_ticket.issued`, `install.claimed`, `install.claim_lost`, `account.signed_in`, `account.sign_in_refused`, `account.signed_out`, `account.emergency_sign_in`, `account.reset`, `reset_code.wrong_try` and `setting.changed`. Two are always flagged, `account.emergency_sign_in` and `account.reset`, and they are the two that the rule `audit_event_always_flagged_action_is_flagged` names. `audit::TargetKind` has ten kinds, one for each table whose rows have a UUID id: `organisation`, `person`, `account`, `passkey`, `role_grant`, `setup_code`, `claim_ticket`, `session`, `recovery_code` and `reset_code`. `audit::PersonRole` has one role, `org_admin`. The paragraph above holds against these lists.

**Adding to the audit log later.** Migration 2's comments say how:

- A new column is of a plain type with a check of its own, added NOT VALID. A column of a domain that has a rule makes PostgreSQL rewrite the table to check it, under an exclusive lock that holds every audit write.
- A new role takes three statements, which lock neither table and read no row: add the new rule NOT VALID under another name, drop `person_role_known`, and rename the new rule to `person_role_known`.
- A new always-flagged action changes the rule `audit_event_always_flagged_action_is_flagged` and the program's list together; a test holds them to each other.
- A new way in, such as the server acting on a schedule, changes `audit_event_known_way_in` and `audit_event_server_acts_by_command` in one migration.
- A role, an action or a kind of target that any event names can never be removed or renamed.
- A new trigger or rule fires ALWAYS, set in the same file (see "Triggers").

**What the audit log's rule cannot stop.** The owner, `observatory_owner`, owns the table, and can change its definition in any way, which fires no trigger. For example: turn on row security with a policy that hides events, make a child table whose rows no trigger guards, add a rule that drops every new event, turn a trigger off, drop it or replace its function, drop or rewrite a column (`ALTER COLUMN ... TYPE ... USING` rewrites every row), make the table unlogged, restart the ids, add an event with any id and time, or drop the table. A superuser can do all of that and more. Nothing shows such a change afterwards: that is the sealed chain of feature G8, which phase 2 does not build ([[when-the-audit-chain-is-sealed]]). The owner's password stays with the one command that migrates.

`audit::table_faults` finds six such changes: row security or a policy, a rule, a child table, an unlogged table, triggers that are not the three as migrated, and a changed function of the triggers.

### Errors

| SQLSTATE | Meaning |
| --- | --- |
| 23514 | A check, or a rule that a trigger keeps, such as `audit_event_kept_for_good` |
| 23505 | A unique rule |
| 23503 | A row that points at a row that does not exist |
| 42501 | The role has no right to the statement |

Every rule and index has a name, so the error names the rule it broke. Since step C2 the server turns five names into the API's error codes, when a race breaks them: `organisation_one_per_install`, `setup_code_used_once`, `account_one_emergency` and `role_grant_one_by_the_claim` mean `already_claimed`, and `setup_code_used_before_it_expires` means `setup_code_expired`. Since step D1, `passkey_credential_id_length` and `passkey_credential_id_unique` mean `passkey_refused`, so that no answer a client crafts is `internal` (was five names until 2026-11-30). Every other rule means `internal`. SQLSTATE classes 08, 53 and 57P, 40001, 40P01 and 42P01 mean `not_ready`, and 55P03 (a lock waited for too long) means `busy`, or `passkey_busy` in the claim of step D1, or `sign_in_busy` in a sign-in of step D2 ([[observatory-server]]). Since step D4 a reset maps three names itself (`src/reset.rs`): `reset_code_used_before_it_expires` and `reset_code_closed_for_good` mean `reset_code_expired`, for a code that ended while the reset ran, and `passkey_credential_id_unique` means `passkey_refused`. A lock waited for too long means `passkey_busy` there.

### The environment

sqlx takes the defaults of its connect options from `PGHOST`, `PGPORT`, `PGUSER`, `PGPASSWORD`, `PGDATABASE`, `PGHOSTADDR`, `PGSSLMODE`, `PGSSLROOTCERT`, `PGSSLCERT`, `PGSSLKEY`, `PGAPPNAME` and `PGOPTIONS`, and cannot make options without reading them. `Login::new` sets every value it can over them. Two still count: `PGHOSTADDR` sends the connection to its address instead of the host, and `PGOPTIONS` adds settings to every session. Neither may be set where the server runs.

## Depends on

- PostgreSQL 19. The gate's tests use the image `postgres:19.0-trixie`, pinned by its digest in `scripts/with-test-database.sh` ([[back-end-gate]]). The install's database container uses the same image, pinned by the same digest, in the container file that the host tool writes since step B2 ([[observatory-cli]]). It sits on an internal network only, publishes no port, and has its superuser's password from a file. Since step B3 the install starts it, then runs `admin prepare` and `admin migrate` in the one-off `admin` container ([[images-and-start]]); was "step B3 starts it" until 2026-11-29. Was "The install's database container comes in step B" until 2026-11-29.
- `sqlx` 0.9.1 with `postgres`, `runtime-tokio`, `migrate`, `uuid` and `json`. Was without `json` until 2026-11-29: step A5 added it, to write and read the details of an audit event; `Cargo.lock` did not change. `base64`, `getrandom`, `hmac` and `sha2` make the password verifier. `zeroize` wipes a password from memory.
- [[observatory-server]]: the `db` module is part of the server crate.

## Key decisions

- [[install-and-claim-technical-choices]]: PostgreSQL 19 through `sqlx`, queries checked by tests (choice 3); the audit log's rule (choice 8).
- [[install-and-claim-decisions]]: the gate's database in Docker (decision 4).
- [[database-choices]]: the 60 choices of step A4. Proposed; Q reviews them before step D.
- [[claim-choices]]: the choices of steps C1 and C2, among them migration 4 (choice 42). Proposed; Q reviews them before step D.
- [[setup-state-choices]]: the choices of step E1, among them migration 5. Proposed; Q reviews them before step D.
- [[audit-log-choices]]: the 40 choices of step A5. Four are Q's own and decided; the rest are proposed, for review with [[database-choices]].
- [[first-account-choices]]: the choices of step D1, among them the stored shape of a passkey and the account's id (choices 37 and 44). Proposed. [[first-account-decisions]]: Q's three decisions of 2026-11-30, two of them about audit events.
- [[sign-in-choices]]: the choices of step D2, among them the lock of the passkey's row, the count of refusals from the audit log, and the events (choices 29, 38 to 42). Proposed. [[sign-in-options-in-a-signed-cookie]]: Q's decision of 2026-12-01, which keeps a sign-in's state out of the database and the server's memory.
- [[emergency-rule-choices]]: the choices of step D3, among them the salt that carries a code's finding part, and that a new set writes the old codes as used (choices 9 and 11 to 17). Proposed.
- [[reset-choices]]: the choices of step D4, among them the table of migration 6 and its one open code (choices 2 to 8). Proposed.
- [[emergency-rule-and-reset-decisions]]: Q's decisions of 2026-12-01: the cap of recorded refused emergency sign-ins, and that a reset keeps the unused recovery codes.
- [[audit-record-where-it-came-from]]: Q's answer of 2026-11-29 on what an audit event records in phase 2.
- [[spec-q16-one-organisation-per-install]]: the schema holds one organisation per install, the spec's default answer.

## Known issues

- Fixed on 2026-11-29 by steps C1 and C2: the server uses the database. Was "The server does not use the database yet: the settings file, `serve` and `/readyz` do not know it (steps C1 and C2)".
- Claim tickets are never removed. Whoever holds the setup code can make as many as they like, each a row and an audit event ([[claim-tickets-are-never-removed]]).
- A database that has not reached migration 4 cannot tell the server its versions. The server then takes it to be older than the program, which is right for every database made by a program of step C2 or later.
- The owner can change the audit log's definition, for example turn a trigger off, and a superuser can do anything. Nothing shows it afterwards ([[when-the-audit-chain-is-sealed]]). So the owner's password must stay with the one command that migrates. Was "Until step A5, the owner can change and delete audit events. After A5 too, the owner can turn a trigger off, so the owner's password must stay with the one command that migrates." until 2026-11-29: since A5, no role can change or delete an event.
- A superuser session with `session_replication_role` set to `replica` skips the foreign keys, and no migration can change that (see "Triggers"). Every trigger of the schema fires ALWAYS since migration 3. Was "The three triggers of migration 1 are not ALWAYS, so a superuser session with `session_replication_role` set to `replica` turns them off. The audit log's are ALWAYS. Making the three ALWAYS needs a new migration. Weighed in [[audit-log-choices]], choice 17." until 2026-11-29, when migration 3 fixed it.
- A comment of migration 1 says "Step A5 adds the trigger that refuses a change or a delete from every role." It is out of date. Migration 1 cannot be edited: sqlx refuses a migration that changed after it ran.
- A comment of migration 2, above the index `audit_event_action_at`, still names "the wrong setup codes of the last 15 minutes for the whole install (step C1, `observatory_server::audit::count_within`)". Q dropped that limit on 2026-11-29, and only the tests call `count_within`. Migration 2 cannot be edited either. Found on 2026-12-02.
- The comment above `RIGHTS_OF_THE_APPLICATION` in `tests/database/rights.rs` says in its last sentence that sqlx's record of the migrations "has no line, because the application has no right to it". The list has had the line `column public._sqlx_migrations.version: SELECT` since migration 4, and the same comment says so higher up. The list is right; the sentence is out of date. Found on 2026-12-02, not fixed in that change. Fixed later that day: the sentence says that the table has one line, for its column `version` ([[the-record]]).
- No audit event can be deleted, also once its time is up: [[when-old-audit-events-are-removed]].
- A person named in any audit event can never be deleted: the foreign key refuses it, and the event cannot change ([[removing-a-person-named-in-the-audit-log]]).
- A person may act in no role in an audit event; the spec does not say whether that is right ([[a-person-acting-in-no-role]]). Nothing checks that a person holds the role they act in, or that a target exists.
- Event ids have gaps after a rollback, and are taken before the commit, so they are not in the order in which events become visible. A read by id is complete only once every writer has ended ([[observatory-server]], the module `audit`).
- Migration 2 rewrote `role_grant` and `audit_event` under an exclusive lock. A later migration must not: see "Adding to the audit log later".
- After a major upgrade of PostgreSQL, rebuild `person_email_unique` with `REINDEX`: `lower()` follows PostgreSQL's Unicode tables, which change at a major version.
- On a PostgreSQL server that other programs share, `prepare` takes the rights to `postgres` and `template1` from their roles too.
- A role's verifier is stored in `pg_authid`, and so in the write-ahead log and in backups. It lets PostgreSQL check a password; it does not give the password back.
- An extension that PostgreSQL loads at its start, such as `pgaudit`, can see every statement by its own means. The install's database container must load none.
- The application's pool logs the text of each statement at the level `debug`, as sqlx does. Step D2 decides whether that stays. Not decided in D2, on 2026-12-01; still open, and asked of Q since 2026-12-02 ([[small-choices-left-by-phase-2]], row 1).
- A password with a newline at its end is refused. `Password::from_file` strips one line break at the end when it reads a password file (since step C2), and the host tool writes each password without one (step B2). Was "Step B2 strips it when it reads a password file" until 2026-11-29.
- Fixed on 2026-12-01 by step D4: the reset code has its table, `reset_code` (migration 6). Until then this item began "No table holds yet: the reset code of step D4". What follows is the item as it stood. No table holds yet: the reset code of step D4 ([[where-the-reset-code-is-stored]]), the count of wrong sign-in tries ([[where-sign-in-wrong-tries-are-counted]]). Since step D2 the count of refused sign-ins needs no table: it is read from the audit log, as a proposed choice. The index `audit_event_action_at` exists, and no limit of the setup code uses it since Q dropped the limit in a period ([[setup-code-wrong-try-limit]]). Was "serves the setup code's limit of 5 wrong tries in 15 minutes" until 2026-11-29; was "No index serves the setup code's limit ...; step C1 adds one on `audit_event (action, at)`." before step A5 added it.
- The passkey ceremony's state has no table: since step D1 it waits in the server's memory, as a proposed choice ([[where-the-passkey-ceremony-state-lives]]). Since step D2 a sign-in's state is in a signed cookie, by Q's decision; it has no table either.
- The count of refused sign-ins is ordered by the lock of the passkey's row, which is right while an account has one passkey ([[refusals-counted-once-an-account-has-two-passkeys]]). Since step D3 the count of refused emergency sign-ins rests on the same lock.
- A recovery code is found by `split_part(code_hash, '$', 5)` over the account's unused codes, read through the index `recovery_code_account`. An account has ten unused codes at most in a set, so no index on the salt exists.
- A recovery code that a new set replaced is stored as used, with the time of the replacing: the table cannot tell a used code from a replaced one ([[small-choices-left-by-phase-2]], row 10).
- A stranger can raise the wrong tries of each reset code to 30, which cancels it ([[reset-code-cancelled-after-30-wrong-tries]]).
- Used and cancelled reset codes are never removed; each run of `admin reset-admin` adds a row ([[small-choices-left-by-phase-2]], row 6). Was listed among "No table holds yet" until 2026-11-30.
- Names take zero-width characters and direction marks, and nothing is normalised to NFC, so two emails that look the same can be two rows of `person_email_unique`. It matters once invites exist ([[invisible-characters-in-names-and-emails]]).
- A passkey written before step D1's shape would have no `relying_party_id`; `relying_party_ids` reads it as the empty host, which no public address matches. No such passkey exists: D1 is the first step that writes one.
- Fields of the spec's records that the tables leave out: "invited by" and "end date" of a Local account (phase 3), and the sealed chain of the audit log ([[when-the-audit-chain-is-sealed]]). Was "... and "acting as what", "where it came from" and "before and after" of an audit record, with its sealed chain" until 2026-11-29: step A5 added the three, by Q's answer to [[audit-record-where-it-came-from]].
