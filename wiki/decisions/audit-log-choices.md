---
title: "Audit log: choices made in step A5"
type: decision
project: observatory
status: proposed
decided-date:
decided-by:
supersedes:
created: 2026-11-29
updated: 2026-12-02
sources:
  - crates/observatory-server/migrations/0002_audit_log.sql
  - crates/observatory-server/migrations/0003_triggers_always_on.sql
  - crates/observatory-server/migrations/0001_install_and_claim.sql
  - crates/observatory-server/src/audit.rs
  - crates/observatory-server/tests/database/audit.rs
  - crates/observatory-server/tests/database/triggers.rs
  - crates/observatory-server/tests/database/rights.rs
  - Cargo.toml
  - docs/spec/functional-spec.md
related:
  - "[[phase-2-open-points]]"
  - "[[first-account-decisions]]"
  - "[[first-account-choices]]"
  - "[[install-and-claim]]"
  - "[[audit-log]]"
  - "[[database]]"
  - "[[observatory-server]]"
  - "[[database-choices]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[audit-record-where-it-came-from]]"
  - "[[when-the-audit-chain-is-sealed]]"
  - "[[when-old-audit-events-are-removed]]"
  - "[[removing-a-person-named-in-the-audit-log]]"
  - "[[a-person-acting-in-no-role]]"
  - "[[spec-q07-roles-fixed-set-organisation-define]]"
  - "[[claim-choices]]"
  - "[[setup-codes-and-claim]]"
  - "[[images-and-start-choices]]"
  - "[[setup-state-choices]]"
  - "[[sign-in-choices]]"
  - "[[emergency-rule-and-reset-decisions]]"
  - "[[emergency-rule-choices]]"
  - "[[keys-and-sign-in]]"
  - "[[model-provider-keys-the-live-test-and-what-leaves-the-server]]"
  - "[[phase-2-choices-that-phase-3-builds-on]]"
  - "[[blanking-a-passage-and-the-copies-outside-the-database]]"
  - "[[interviews]]"
  - "[[checklist-records-and-sample-unit]]"
tags:
  - database
  - audit
  - architecture
  - phase-2
---

## Context

Step A5 of [[install-and-claim]] adds the audit log's rule and the one function that records an event. Three earlier decisions fix the frame:

- Choice 8 of [[install-and-claim-technical-choices]], accepted: the application's role may only add and read audit events, and a trigger refuses changes from every role.
- Choice 28 of [[database-choices]], proposed: the first migration's table `audit_event`, which left out "acting as what", "where it came from" and "before and after".
- Q's answer to [[audit-record-where-it-came-from]] on 2026-11-29: the way in and the request's id, a column for the role, before and after inside the details, and no sealed chain in phase 2.

Claude made the other choices below while building the step on 2026-11-29 ([[audit-log]]). One agent built the step and a second reviewed it; the choices include what the review changed.

The four rows that are Q's own are decided, and are marked so. Every other row is proposed until Q accepts it.

### How to review

The choices are in five groups, one per sitting. Each row names the option not taken and why. Where the code gives no reason, the row says "Claude's reading".

| Sitting | Group | Choices |
| --- | --- | --- |
| 1 | What an event records | 1 to 10 |
| 2 | The details | 11 to 15 |
| 3 | What no role can change, and what the owner still can | 16 to 21 |
| 4 | The migration: old events, locks, rights | 22 to 28 |
| 5 | The module `audit` | 29 to 40 |

### Weigh these most

| # | Why |
| --- | --- |
| 19 | The owner can still change the table's definition, and a superuser anything. Nothing shows such a change afterwards. That is the sealed chain, which Q left out of phase 2 |
| 6 | A person may act in no role. The spec does not say so: [[a-person-acting-in-no-role]] |
| 10 | Nothing checks that a person holds the role they act in, or that a target exists |
| 12 | "No secret in the details" rests on review. The types keep free text out, but cannot keep out every secret |
| 34 | An event goes in the transaction of its act, and a failed record aborts that transaction. Step C1's limit depends on this order |
| 35 | `read_after` is complete only once every writer has ended. A live reader, such as the Logs page, needs more |
| 25 | A role or an action that any event names can never be removed or renamed. That meets [[spec-q07-roles-fixed-set-organisation-define]] |
| 17 | Every trigger fires ALWAYS since migration 3, and every later one must. A superuser's `replica` still turns off the foreign keys, which no migration can change. Was "A5's triggers fire ALWAYS. The three of migration 1 do not, so a superuser can turn those off for a session" until 2026-11-29 |
| 22 | Six rules are NOT VALID, so the events of migration 1 keep their old form for good |
| 27 | No role but the owner may use a type. Every later table must take that right from its row type |

## Decision

Build the audit log on the 40 choices below.

### 1. What an event records

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 1 | Where it came from is the way in, `api` or `command` (`way_in`), and the server's own id of the request (`request_id`), the UUID in its `x-request-id` header and its log lines. **Q's decision of 2026-11-29, accepted** ([[audit-record-where-it-came-from]]) | The caller's network address: it would be personal data kept for as long as the audit log (Q's reason) |
| 2 | Acting as what is a column, `acting_as`. **Q's decision of 2026-11-29, accepted** ([[audit-record-where-it-came-from]]) | — |
| 3 | What changed is kept inside `details`, under the keys `before` and `after`. No column of its own. **Q's decision of 2026-11-29, accepted** ([[audit-record-where-it-came-from]]) | — |
| 4 | No sealed chain in phase 2. **Q's decision of 2026-11-29, accepted** ([[audit-record-where-it-came-from]], [[when-the-audit-chain-is-sealed]]) | The chain of feature G8 now |
| 5 | `acting_as` and `role_grant.role` share one type, the domain `person_role`, with one rule, `person_role_known`. Phase 2 knows one role, `org_admin`. The rule replaces the first migration's `role_grant_known_role` | A check on each column: two lists of the roles, which a later phase could change apart |
| 6 | A person may act in no role: `acting_as` is then empty, as at a sign-in | A role on every event of a person: Claude's reading, a person who signs in has chosen no role yet. The spec does not say: [[a-person-acting-in-no-role]] |
| 7 | Only a person acts in a role. A visitor and the server act in none (`audit_event_only_a_person_acts_in_a_role`) | — |
| 8 | Whoever runs a command on the server acts as the server, and the server acts only by a command (`audit_event_server_acts_by_command`). A later phase in which the server acts by itself, such as on a schedule, changes this rule and `audit_event_known_way_in` in one migration | A person named at a command: the command line knows no signed-in person |
| 9 | A request to the API has its id, and a command has none (`audit_event_request_id_with_the_api`). The id is never the nil UUID (`audit_event_request_id_is_not_nil`) | — |
| 10 | The database takes an event that is wrong in fact: a person acting in a role they do not hold, and a target that does not exist. It checks the form of an action and of a kind of target, not the list | Claude's reading: a target can be a row of nine tables, which one foreign key cannot name, and a check of the role would read `role_grant` at every write. The server's code must get these right |

### 2. The details

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 11 | Each value in the details is a flag (`true` or `false`), a whole number that fits in 64 bits, an id (a UUID, with hyphens and small letters) or a word. No free text, no fraction, no list, no object. The Rust types write only these, and the rule `audit_event_details_have_their_form` refuses anything else | Free text: people read the audit log for years and it cannot be changed, so a secret written there could never be taken out |
| 12 | A key and a word are a `Name`: a small ASCII letter, then small letters, digits and `_`, at most 63 characters, and neither `before` nor `after`. `Name::new` is a `const fn` from a `&'static str`: a bad name in a constant stops the build, and one made at run time panics. The rule "no secret" still rests on review: `String::leak` makes any text `'static`, a setup code in small letters without its hyphen has the form of a word, and a number or an id can be made from a secret's bytes | A `Name` made only at build time: the review asked for it, and no sound way exists |
| 13 | `before` and `after` come together, each an object of at least one field, and both name the same fields. A field that was empty, or is empty after, holds null (`audit_event_before_and_after_have_their_shape`). The two sides differ (`audit_event_before_differs_from_after`). Name only the fields that changed | — |
| 14 | Details are at most 8192 bytes, counted as the text that PostgreSQL gives back (`audit_event_details_at_most_8192_bytes`) | No limit: Claude's reading, details are a few facts, and a large object would be a mistake |
| 15 | The function of that rule, `audit_event_details_have_their_form(jsonb)`, runs with `search_path = pg_catalog`, is IMMUTABLE, and may be run by the application and the owner only | Nobody but the owner, as choice 17 of [[database-choices]] says of every function: a check runs a function with the rights of the role that writes the row, so the application needs the right |

### 3. What no role can change, and what the owner still can

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 16 | Three triggers: `audit_event_refuse_update` and `audit_event_refuse_delete` before each row, and `audit_event_refuse_truncate` before the statement. Each calls `audit_event_refuse_change()`, which raises SQLSTATE 23514 with the rule `audit_event_kept_for_good`. So an `UPDATE`, a `DELETE`, a `MERGE`, a `TRUNCATE`, also one that a `CASCADE` reaches, and an `INSERT ... ON CONFLICT DO UPDATE` are refused. A statement that changes no row passes | Row triggers alone: `TRUNCATE` fires no row trigger |
| 17 | The triggers are enabled ALWAYS: they fire also in a session whose `session_replication_role` is `replica`. **Fixed on 2026-11-29 for the rest of the schema:** migration 3 enables the three triggers of migration 1 ALWAYS too, and from now on a migration that makes a trigger or a rule makes it ALWAYS in the same file; the test `every_trigger_and_rule_of_the_schema_fires_always` fails until it does. `replica` still turns off the foreign keys: PostgreSQL keeps them with triggers of its own, which only a superuser may change. Only a superuser, or a role given `SET` on the parameter, may set `replica` | The default: with that one setting, a superuser turns ordinary triggers off for a session. Was "The three triggers of migration 1 are of that default kind; making them ALWAYS needs a new migration" until 2026-11-29 |
| 18 | Nobody may run `audit_event_refuse_change()`. The migration takes the right again, although the default rights of migration 1 take it already | Rest on the default: someone could have changed it |
| 19 | What the rule cannot stop is written down, in the migration and in the module. The owner owns the table, and can change its definition in any way: row security, a child table, a rule, a trigger turned off or dropped, its function replaced, a column dropped or rewritten, an unlogged table, ids restarted, an event added with any id and time, the table dropped. A superuser can do all that and more. Nothing shows such a change afterwards. The owner's password stays with the one command that migrates | The sealed chain of feature G8, which makes such a change visible. Q left it out of phase 2 ([[when-the-audit-chain-is-sealed]]) |
| 20 | `audit::table_faults` finds six changes that hide, add or drop events without an error: row security or a policy; a rule; a child table; an unlogged table; triggers that are not exactly the three, each ALWAYS, with no condition, no list of columns and no arguments, calling the right function; and a changed function (its language, `SECURITY DEFINER`, its search path or its body). It reads only catalogs that every role may read, so step C2's `/readyz` can call it. It does not find every change | No check: such a change would pass unseen. The body is compared with a copy in the Rust code, and a unit test holds the copy to the migration |
| 21 | The reads and the count read `ONLY audit_event`, without the rows of any child table | A plain read: the rows of a child table, which no trigger guards, would count |

### 4. The migration: old events, locks, rights

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 22 | Events written before migration 2 keep what they had. Their three new columns are empty, which says that those facts were not recorded then. Six rules are NOT VALID, so PostgreSQL checks them on every new row and never on the old ones: the way in is given, before and after have their shape and differ, the details have their form and their size, and an always-flagged action is flagged. The other five new rules pass on an old row, because a test of an empty column is unknown | Fill in the old rows: an event never changes. Validate the six rules: an older event could break them. `read_after` gives each old event as unreadable, with its id |
| 23 | The migration rewrites `role_grant` and `audit_event`, each under an ACCESS EXCLUSIVE lock. Harmless now: no install exists, and a migration runs before `serve` starts. A later column of `audit_event` is of a plain type with a check of its own, added NOT VALID | A later column of a domain with a rule: PostgreSQL rewrites the table to check it, and holds every audit write while it copies every event |
| 24 | A new role takes three statements, which lock neither table and read no row: add the new rule NOT VALID under another name, drop `person_role_known`, rename the new rule to `person_role_known`. A test runs them while a request holds both tables | Add the rule without NOT VALID: it takes a SHARE lock on both tables and reads every event, which holds every audit write until it ends. The rename keeps the name that the server turns into its error codes |
| 25 | A role, an action or a kind of target that any event names can never be removed or renamed: the event keeps the name for good, and the program must still read it. The step that first writes an action may still rename it or change its flag | — |
| 26 | The index `audit_event_action_at` on `(action, at)` is made here. A test checks that the count's statement finds its rows by both columns | In step C1, as the plan's note said: `count_within` is built here and needs it |
| 27 | No role but the owner may use a type of the schema: the domains `plain_name` and `person_role`, and the row type of each table. The default rights take the right from every later type and domain. They do not reach the row type of a later table, so the migration that makes a table runs `REVOKE USAGE ON TYPE <table> FROM PUBLIC`, and the test of the rights fails until it does. The migration stops when the right survived. The list of rights covers types since this step: the domains and the row types of the tables, not the array types | PostgreSQL's default, by which every role may use a new type: Claude's reading of the migration's comment, nobody but the owner makes objects here, and no statement of the application needs the right |
| 28 | The application may add the three new columns, and still names no id and no time | — |

### 5. The module `audit`

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 29 | One typed `Event`: an `Action`, an `Origin` (`Api { request_id, caller }` or `Command`), a `Caller` (`Person { id, acting_as }` or `Visitor`), a `Target` of a `TargetKind`, the flag and the `Details`. The types hold only events that the database takes, so a command with a request id, a visitor in a role or the server through the API does not compile. The database still checks with five rules of its own what the types never write: `audit_event_way_in_is_given`, `audit_event_known_way_in`, `audit_event_request_id_with_the_api`, `audit_event_server_acts_by_command` and `audit_event_only_a_person_acts_in_a_role` | Columns as plain values: a wrong event would fail only when it is written. The types alone, without the five rules: Claude's reading, a statement that does not come through the module, such as one typed by hand or written by a later program, would pass |
| 30 | Actions, roles and kinds of target are each made from one list, by a macro: the type, its list `ALL`, its names and the way back from a name. A constant checks the form of every name when the program is built. Phase 2 has five actions, each with the step that first writes it: `setup_code.wrong_try` (C1), `install.claimed` (D1), `account.emergency_sign_in` (D3), `account.reset` (D4) and `setting.changed` | Names written in several places: they could go out of step |
| 31 | `account.emergency_sign_in` and `account.reset` are always flagged. `Event::new` flags them itself, and nothing unflags an event. The database refuses one of them unflagged (`audit_event_always_flagged_action_is_flagged`). A test holds that rule's list to the program's | The flag left to the caller: Claude's reading, an event that a person must see could be left unflagged |
| 32 | A kind of target is the name of a table whose rows have a `uuid` id: nine kinds. A test holds the list to the tables | — |
| 33 | `record` takes the pool or one connection. Given a transaction, the event is saved or dropped with it. When `record` fails inside a transaction, that transaction is aborted, on purpose: no savepoint | A savepoint: it would let the act go on without its event |
| 34 | Record an event in the transaction of its act. Step C1 locks the code, counts with `count_within`, records the wrong try and raises `wrong_tries`, in one transaction. Record on the pool, after the transaction, only the event of an act whose transaction rolled back, such as a failed claim or a refused emergency sign-in | Record after the commit, on the pool, which the first version advised for a wrong setup code. The review found that requests arriving together would then each count before the others' events were saved, and pass the limit of 5 in 15 minutes. A crash between the commit and the record would also lose the event |
| 35 | `read_after(after, at_most)` reads in the order of the ids, and is complete only for a reader that reads after every transaction that writes events has ended: the tests, and the checks of step D3. An id is taken when the event is written, not when it commits, and an id that a rolled-back transaction took is never used. `at` is the time its transaction began | Paging by id for a live reader. The review found that it skips an event that commits after a later id was read. A reader of a live log needs a lock that writers take, or a mark of what is visible, such as `pg_snapshot_xmin(pg_current_snapshot())`. Phase 2 builds neither |
| 36 | `read_after` gives one result per row: a `Recorded`, or an `Unreadable` with its id and why, and it reads on. A `Recorded` holds the event, its id and its time `at`, to the microsecond. An event of migration 1, or one whose action, role, kind of target or details this program does not write, is unreadable | Fail the whole read: Claude's reading, one strange event would hide every later one |
| 37 | `count_within(action, within)` counts the events after `now() - within`, by the database's clock. In a transaction, `now()` is the time it began | The server's clock: two clocks, as choice 11 of [[database-choices]] says |
| 38 | The module writes no log line. sqlx's statement log holds the text of each statement, which has no values in it. A test checks that no value reaches the log | — |
| 39 | `sqlx` gains its feature `json`, to write and read the details. It brings `serde` and `serde_json`, which `axum` uses already, and `Cargo.lock` did not change. The time types stay off, so a time is read as microseconds since 1970 | A `::jsonb` cast of text, which the plan's note at D1 named: Claude's reading, the feature costs no new package |
| 40 | The examples that must not compile name no error code. Each is one short line, so its error can only be the one meant | Pinned error codes: the stable rustdoc of the pinned toolchain, 1.99.1, does not check them. An example with a wrong code passed |

## Options considered

Each row above names the option not taken for that choice. Two options concern the step as a whole:

| Option | Why not |
| --- | --- |
| The sealed chain of feature G8 now | Q's decision of 2026-11-29: not in phase 2 ([[when-the-audit-chain-is-sealed]]) |
| The audit rules in the server's code alone | Turned down in choice 8 of [[install-and-claim-technical-choices]]: a database rule holds even when application code is wrong |

## Consequences

- The work is recorded in [[audit-log]]. The table is described in [[database]], and the module in [[observatory-server]].
- Q reviews these choices with [[database-choices]] before step D of [[install-and-claim]] starts.
- Choices of [[database-choices]] that this step changes or completes: 4 and 5 (rights of types; the list grew from 50 to 54 lines), 15 (the triggers of migration 1 now fire ALWAYS, by migration 3; was "the triggers of migration 1 are not ALWAYS" until 2026-11-29), 17 (the application may run the function of a check), 28 (the audit event's columns) and 40 (`sqlx` gains `json`). Each has a dated note there.
- The plan holds notes for the later steps that these choices shape: C1, C2, D1 to D4, G1, and every later migration.
- If a choice changes, the steps that build on it change first: 1 to 10 affect C1, C2 and D; 11 to 15 affect every step that writes details; 22 to 28 affect every later migration; 33 to 37 affect C1 and D3.
- Open questions this step left: [[when-old-audit-events-are-removed]], [[removing-a-person-named-in-the-audit-log]], [[a-person-acting-in-no-role]], and new facts on [[when-the-audit-chain-is-sealed]].
