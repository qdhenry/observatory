---
title: "Audit log"
type: work-item
project: observatory
status: done
plan: "[[install-and-claim]]"
owner: Q
started: 2026-11-29
finished: 2026-11-29
refs:
  - crates/observatory-server/migrations/0002_audit_log.sql
  - crates/observatory-server/migrations/0003_triggers_always_on.sql
  - crates/observatory-server/src/audit.rs
  - crates/observatory-server/tests/database/triggers.rs
  - crates/observatory-server/src/db.rs
  - crates/observatory-server/src/lib.rs
  - crates/observatory-server/tests/database/audit.rs
  - crates/observatory-server/tests/database/rights.rs
  - crates/observatory-server/tests/database/support.rs
  - crates/observatory-server/tests/database/setup.rs
  - crates/observatory-server/tests/database/tables.rs
  - crates/observatory-server/tests/database/main.rs
  - Cargo.toml
created: 2026-11-29
updated: 2026-11-29
sources:
  - crates/observatory-server/migrations/0002_audit_log.sql
  - crates/observatory-server/migrations/0003_triggers_always_on.sql
  - crates/observatory-server/src/audit.rs
  - crates/observatory-server/src/db.rs
  - crates/observatory-server/tests/database/audit.rs
  - crates/observatory-server/tests/database/triggers.rs
  - crates/observatory-server/tests/database/rights.rs
  - crates/observatory-server/tests/database/support.rs
  - Cargo.toml
related:
  - "[[install-and-claim]]"
  - "[[audit-log-choices]]"
  - "[[database]]"
  - "[[observatory-server]]"
  - "[[database-choices]]"
  - "[[database-and-the-gate]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[audit-record-where-it-came-from]]"
  - "[[when-the-audit-chain-is-sealed]]"
  - "[[when-old-audit-events-are-removed]]"
  - "[[removing-a-person-named-in-the-audit-log]]"
  - "[[a-person-acting-in-no-role]]"
  - "[[spec-q20-audit-records-system-logs-traces]]"
  - "[[spec-q07-roles-fixed-set-organisation-define]]"
  - "[[ci-paused-on-github]]"
  - "[[onboarding-flow]]"
  - "[[setup-codes-and-claim]]"
  - "[[sign-in-and-out]]"
  - "[[refusals-counted-once-an-account-has-two-passkeys]]"
  - "[[emergency-rule]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[browser-test-of-the-install]]"
  - "[[blanking-a-passage-and-the-copies-outside-the-database]]"
  - "[[interviews]]"
  - "[[checklist-records-and-sample-unit]]"
tags:
  - database
  - audit
  - rust
  - phase-2
---

## What was done

The server crate has its audit log. No role can change or remove an audit event, and one function records each event. This carries out step A5 of the [[install-and-claim|phase 2 plan]], and completes choice 8 of [[install-and-claim-technical-choices]]. The table and its rules are described in [[database]], and the module in [[observatory-server]]. The design choices are in [[audit-log-choices]]: proposed, apart from Q's own four of 2026-11-29.

Q answered [[audit-record-where-it-came-from]] on 2026-11-29, before the step started. The step builds that answer:

| Q's answer | What the step built |
| --- | --- |
| Where it came from: the way in and the request's id | Columns `way_in` (`api` or `command`) and `request_id` (the server's own UUID of the request) |
| Acting as what: a column for the role | Column `acting_as`, of a new type `person_role` that `role_grant.role` shares |
| Before and after inside the details | Keys `before` and `after` in `details`, with a fixed shape |
| No sealed chain in phase 2 | None built. See [[when-the-audit-chain-is-sealed]] |

**The second migration** (`0002_audit_log.sql`):

- **Three triggers** refuse every change of an event, for every role: `audit_event_refuse_update` and `audit_event_refuse_delete` for each row, `audit_event_refuse_truncate` for the statement. Each calls `audit_event_refuse_change()` and raises SQLSTATE 23514 with the rule `audit_event_kept_for_good`. They are enabled ALWAYS, so they fire also when a superuser sets `session_replication_role` to `replica`.
- **Three columns**, eleven new rules and a new type. Six of the rules are NOT VALID, so the events written under migration 1 are left as they were.
- **The details have a fixed form**, checked by the function `audit_event_details_have_their_form(jsonb)`: each value is a flag, a whole number, an id or a word. Free text is refused. Details are at most 8192 bytes.
- **The index `audit_event_action_at`** on `(action, at)`, for the count of step C1.
- **No role but the owner may use a type** of the schema: USAGE is taken from `PUBLIC` on every type, and on every type made later.

**The module `audit`** of the server crate:

- `record` writes an event, on the pool or inside a caller's transaction.
- `read_after` reads events back in the order of their ids.
- `count_within` counts the recent events of one action.
- `table_faults` finds six changes of the table that would let events be hidden, added or dropped without an error.
- A typed `Event` holds only what the database takes: a command has no request id and no person, and only a person acts in a role.

**A defect found while this record was written, and fixed the same day: the third migration** (`0003_triggers_always_on.sql`). Writing this page showed that the three triggers of migration 1 (`setup_code_change`, `session_use`, `recovery_code_use`) were not enabled ALWAYS, unlike the audit log's. A superuser who set `session_replication_role` to `replica` turned them off for the session. The migration's own comment names what that allowed: raise a setup code's wrong tries by more than one, use an ended session again, or make a used recovery code unused. Migration 3 enables all three ALWAYS. Migration 1 stays as it was committed.

- **From now on, a migration that makes a trigger or a rule makes it ALWAYS in the same file.** The test `every_trigger_and_rule_of_the_schema_fires_always` fails until it does. The schema has no rule.
- **What `replica` still turns off: the foreign keys.** PostgreSQL keeps a foreign key with triggers of its own, and only a superuser may change those. The owner, which runs the migrations, is none, so no migration can make them ALWAYS. A session in `replica` can then write a row that points at nothing, or remove a row that others point at. A check, NOT NULL, a unique index and the rule of a domain rest on no trigger, and still hold.
- **Who may set it.** Only a superuser, or a role that a superuser gave the right with `GRANT SET ON PARAMETER`. Neither of Observatory's roles may. The test of the rights would find such a grant to the application. A superuser can do anything to the database in any case.

## Changes

Not committed when this page was written; the commit that adds this page carries all of them.

| File | Change |
| --- | --- |
| `crates/observatory-server/migrations/0002_audit_log.sql` | New. The triggers and their function, the type `person_role`, three columns, eleven rules, the function of the details, the index, the grants, and USAGE taken from every type |
| `crates/observatory-server/src/audit.rs` | New. The module, with 14 unit tests and 4 doc tests |
| `crates/observatory-server/migrations/0003_triggers_always_on.sql` | New. Enables the three triggers of migration 1 ALWAYS. The fix of the defect above |
| `crates/observatory-server/src/db.rs` | The second and third migrations join the list `MIGRATIONS` |
| `crates/observatory-server/src/lib.rs` | Names the module |
| `crates/observatory-server/tests/database/audit.rs` | New. 30 database tests |
| `crates/observatory-server/tests/database/triggers.rs` | New. 3 database tests: every trigger and rule fires ALWAYS; the rules of the three triggers hold under `replica`; what `replica` still turns off, and who may set it |
| `crates/observatory-server/tests/database/rights.rs` | The list of rights has 54 lines (was 50 until 2026-11-29) and covers types. Two new tests; four changed. Its comment says that migration 3 grants nothing |
| `crates/observatory-server/tests/database/support.rs` | The read of the rights covers types. A login as the owner role itself (`logged_in_as_owner`). The capture of log lines, moved here from `setup.rs` |
| `crates/observatory-server/tests/database/setup.rs`, `tables.rs`, `main.rs` | The capture moved out; the migrations run are 1, 2 and 3; the role's rule is now `person_role_known`; the inserts of events give their way in and request id; `main.rs` names the modules `audit` and `triggers` |
| `Cargo.toml` | `sqlx` gains the feature `json`. `Cargo.lock` did not change |

## Verification

- **The plan's check: tests prove an update and a delete of an audit event fail for both roles. Met.** The test `an_update_a_delete_and_a_truncate_of_an_audit_event_fail_for_both_roles` writes an event, then:
  - As the application role, an update, a delete and a truncate each fail with "no right" (SQLSTATE 42501).
  - As the owner role, logged in with its own password, each fails on the trigger (23514, `audit_event_kept_for_good`). So do `TRUNCATE ... RESTART IDENTITY`, `TRUNCATE person CASCADE`, a `MERGE` that updates, a `MERGE` that deletes, and `INSERT ... ON CONFLICT DO UPDATE`.
  - Every column of the event is the same afterwards.

  Other tests prove the same for a superuser, also with `session_replication_role` set to `replica`, and for the application role once it is given the right. The reviewing agent ran these checks itself and confirmed them.
- **The full gate passed before migration 3** on 2026-11-29, with every fix of the review in. It passed on Q's Mac (`./scripts/lint.sh`), and in an `ubuntu:24.04` container on Linux for arm64 (`./scripts/gate-in-linux.sh`). Both runs gave the same counts:

  | Tests | Count |
  | --- | --- |
  | Self-tests: suppressions, licences, the database script | 41, 52, 43 |
  | Server crate: unit tests | 75 (14 of them new) |
  | Server crate: `binary`, `database`, `http` | 23, 104 (32 of them new, 30 on the audit log), 27 |
  | Server crate: `panic`, `panic_process`, `serve`, `settings` | 1, 4, 9, 27 |
  | Doc tests | 4: the example for step C1, which is compiled and not run, and 3 that must not compile |

  The gate had passed once before on Q's Mac, after the first build.
- **After migration 3.** The builder ran the gate on Q's Mac: 107 database tests (was 104 before the fix; the 3 new ones are in `triggers.rs`), 75 unit tests and 4 doc tests. The three new tests show:
  - With `session_replication_role` set to `replica`, a superuser's change that passes every check of its table is still refused by the trigger: wrong tries that rise by two (`setup_code_wrong_tries_only_rise`), the use of an ended session (`session_has_ended`), and a used recovery code made unused (`recovery_code_used_for_good`).
  - No trigger and no rule of the schema is left without ALWAYS. The schema has six triggers. A trigger or a rule made without ALWAYS fails the test.
  - Under `replica`, rows that point at nothing go in, and a row that others point at goes out. A check, the rule of a domain and a unique index still refuse. Neither the owner role nor the application role may set `replica`.
- **The final run on both machines, after migration 3:** on 2026-11-29 the full gate (`./scripts/lint.sh`) passed on Q's Mac and, through `./scripts/gate-in-linux.sh`, in an `ubuntu:24.04` container on Linux for arm64. Both runs gave 107 database tests, 75 unit tests and 23 tests of the program. x86-64 remains unproven, as recorded for step A4.
- **x86-64 is not proven**, as recorded for A4 in [[database-and-the-gate]]. CI is paused ([[ci-paused-on-github]]), and the first run on GitHub's x86-64 runner is still owed.
- **Each fix has a test that fails without it.** To prove it, the building agent broke ten of the fixes again in place: seventeen test failures in all.
- **Licences.** `Cargo.lock` did not change, so no package came in. The licence check passed in the gate.

### How it was built and reviewed

One agent built the step. A second agent then reviewed it on its own, and ran the plan's check itself. The review found nine defects and several points to weigh. All were fixed or decided. The first two were the most serious.

1. **The module advised recording a wrong setup code on the pool after its transaction ended.** That would have let requests that arrive together pass step C1's limit of 5 wrong tries in 15 minutes: each would count before the others' events were saved. A crash between the commit and the record would also have lost the event. Now the module says to record it inside the transaction that holds the code's lock, after the count. A test with two connections proves that the second request waits for the lock and then counts the first request's event.
2. **Paging by id skips an event that commits after a later id was read.** Now documented: an event takes its id when its insert runs, and becomes visible when its transaction commits. `read_after` is complete only once every writer has ended. A test shows the case.
3. **The list of what the owner can still do read as complete, and was not.** It lacked row security, dropping a column, an unlogged table, a child table, a rule, restarting the ids and dropping the domain's rule. Now the list says "for example" in the module and "The list is not complete" in the migration. The reads and the count use `FROM ONLY`, and `table_faults` reports a changed table definition.
4. **The wiki was not updated in the same change.** This record answers it.
5. **A test comment claimed that a new action left out of the list would stop the build.** It would not. Now the type `Action`, its names, its list and its always-flagged set all come from one list, by a macro.
6. **A sentence claimed that a `Name` can only be made from text fixed at build time.** That was false: `String::leak` makes any text `'static`. The sentence is corrected. The module now says that the rule "no secret in the details" rests on review, and that the database's own check of the details' form refuses free text.
7. **No test showed the trigger refusing the application role.** The application's change failed earlier, for lack of rights. Now a test grants the rights inside a transaction that is rolled back, and shows the trigger's refusal.
8. **The test of the index ran on a copy of the count's statement.** Now it runs on the real statement, `audit::COUNT_WITHIN`, and requires the index's condition on both the action and the time.
9. **A failed `record` inside a caller's transaction aborts that transaction, and this was not documented.** Now it is, with a test.

The points decided beyond the defects are choices in [[audit-log-choices]]:

| Point | Choice |
| --- | --- |
| The safe three-statement way to add a role | 24 |
| The migration's rewrites of two tables | 23 |
| Five rules of the database for what the types never write | 29 |
| `read_after` gives one result per row | 36 |
| The event's time on `Recorded` | 36 |
| Types in the list of rights, with USAGE taken from `PUBLIC` | 27 |

Two points could not be done as asked:

- **A `Name` made only when the program is built.** No sound way exists to make one. `Name::new` is a `const fn` from a `&'static str`: a bad name in a constant stops the build, and a bad name made at run time panics. The module's documentation now says the rule "no secret in the details" rests on review, and names what the types do not keep out.
- **The must-not-compile examples pinned to their error codes.** The stable rustdoc of the pinned toolchain, 1.99.1, does not check an error code: an example with a wrong code passed. Each example is kept to one short line instead, so that its error can only be the one meant.

## Deviations from the plan

- **More than one function.** The plan names one function that records an event. `record` is that function. `read_after`, `count_within` and `table_faults` read; they write nothing.
- **Q's answer added to the table.** Three columns, the shape of before and after, and the form of the details come from [[audit-record-where-it-came-from]], answered after the plan was written.
- **The index is built here, not in C1.** The plan's note at C1 said C1 adds the index on `audit_event (action, at)`; `count_within` needs it, so A5 adds it.
- **A shared type for roles.** `role_grant.role` takes the new type `person_role`. Its rule `person_role_known` replaces the first migration's `role_grant_known_role`, which no longer exists.
- **The rights of types.** USAGE on every type of the schema is taken from `PUBLIC`. The list of rights grew from 50 to 54 lines, and a later migration that makes a table must take USAGE from that table's row type itself.
- **The migration rewrites two tables.** It rewrites `role_grant` and `audit_event` under an exclusive lock. That is harmless while no install exists. A later column of `audit_event` must avoid a rewrite: see the note for later migrations in the plan.
- **More than the plan's check.** The tests also cover truncate, `MERGE`, `ON CONFLICT DO UPDATE`, cascades, a superuser and `session_replication_role`.
- **A third migration, not in the plan.** It fixes the defect found while this record was written: the three triggers of migration 1 now fire ALWAYS. It touches the rules of step A4, not the audit log.
- **Two review points not done as asked**: see above.

## Follow-ups

- Q reviews [[audit-log-choices]], with [[database-choices]], before step D starts.
- **Owed: the first run on GitHub's x86-64 runner after CI returns** ([[ci-paused-on-github]]).
- New open questions from this step:
  - [[when-old-audit-events-are-removed]]: the spec keeps audit records 7 years by default, and no role can delete an event.
  - [[removing-a-person-named-in-the-audit-log]]: a person named in any event can never be deleted.
  - [[a-person-acting-in-no-role]]: the spec does not say whether a person may act in no role; A5 allows it.
  - [[when-the-audit-chain-is-sealed]] gained what a chain cannot rely on: event ids have gaps and are not in the order of commit.
- The plan holds a note at each later step that this one shapes: C1, C2, D1, D2, D3, D4 and G1, and one for every later migration. Since migration 3, that note also says that a migration makes its trigger or rule ALWAYS in the same file.
- A comment in migration 1 says "Step A5 adds the trigger". It is out of date, and migration 1 cannot be edited: `sqlx` refuses a migration that changed after it ran.
- Fixed on 2026-11-29 by migration 3: the three triggers of migration 1 (setup code, session, recovery code) fire ALWAYS, as A5's do. Was "The three triggers of migration 1 are not enabled ALWAYS, unlike A5's. A superuser session with `session_replication_role` set to `replica` turns them off. Q weighs this in [[audit-log-choices]]." until 2026-11-29. Left, because no migration can change it: `replica` still turns off the foreign keys, for a superuser ([[database]]).
