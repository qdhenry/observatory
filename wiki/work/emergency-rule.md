---
title: "The emergency rule: recovery codes, and the second proof of the emergency account"
type: work-item
project: observatory
status: done
plan: "[[install-and-claim]]"
owner: Q
started: 2026-12-01
finished: 2026-12-01
refs:
  - 483601f
  - 23fe190
  - e928704
  - c22cacb
  - a7f3fbc
  - de82dd5
  - crates/observatory-server/src/recovery.rs
  - crates/observatory-server/src/sign_in.rs
  - crates/observatory-server/src/http/sign_in.rs
  - crates/observatory-server/src/api.rs
  - crates/observatory-server/src/error.rs
  - crates/observatory-server/src/audit.rs
  - crates/observatory-server/src/setup/code.rs
  - crates/observatory-server/src/lib.rs
  - crates/observatory-server/tests/database/sign_in.rs
  - crates/observatory-server/tests/database/audit.rs
  - app/api/generated/SignInRequest.ts
  - app/api/generated/ErrorCode.ts
  - app/api/generated/errorCodes.ts
  - app/wording.ts
created: 2026-12-01
updated: 2026-12-02
sources:
  - crates/observatory-server/src/recovery.rs
  - crates/observatory-server/src/sign_in.rs
  - crates/observatory-server/src/http/sign_in.rs
  - crates/observatory-server/src/api.rs
  - crates/observatory-server/src/error.rs
  - crates/observatory-server/src/audit.rs
  - crates/observatory-server/tests/database/sign_in.rs
  - git log main..de82dd5
related:
  - "[[install-guide]]"
  - "[[install-and-claim]]"
  - "[[emergency-rule-choices]]"
  - "[[emergency-rule-and-reset-decisions]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[reset-choices]]"
  - "[[sign-in-screen]]"
  - "[[sign-in-screen-choices]]"
  - "[[sign-in-and-out]]"
  - "[[sign-in-choices]]"
  - "[[observatory-server]]"
  - "[[database]]"
  - "[[app]]"
  - "[[back-end-gate]]"
  - "[[audit-log]]"
  - "[[setup-state]]"
  - "[[setup-code-wrong-try-limit]]"
  - "[[a-person-acting-in-no-role]]"
  - "[[where-sign-in-wrong-tries-are-counted]]"
  - "[[refusals-counted-once-an-account-has-two-passkeys]]"
  - "[[first-admin-after-the-claim]]"
  - "[[recovery-kit-and-the-vault-unlock-key]]"
  - "[[install-proven-on-x86-64]]"
  - "[[ci-paused-on-github]]"
  - "[[keys-and-sign-in]]"
  - "[[recovery-kit-shown-once]]"
  - "[[sign-in-test-and-turning-single-sign-on-on]]"
  - "[[phase-2-leftovers]]"
tags:
  - server
  - sign-in
  - recovery-codes
  - audit
  - phase-2
---

## What was done

While single sign-on works, the first org admin's account now signs in with its passkey and an unused recovery code, sent together. The passkey alone is refused, a used code is refused, and each attempt leaves a flagged event in the audit log, up to a cap of refused ones. This carries out step D3 of the [[install-and-claim|phase 2 plan]], and is the plan's check 2.3. The server is described in [[observatory-server]], and the table and the events in [[database]]. The builder's design choices are proposed in [[emergency-rule-choices]]. Q's two decisions of 2026-12-01 are facts here, not proposals ([[emergency-rule-and-reset-decisions]]).

Phase 2 has no way to turn the setting `single_sign_on_works` on, and no route that makes recovery codes. So in an install the rule never runs yet: only the tests have used it. Phase 3 hands the codes out in the recovery kit, and turns the setting on.

**The module `recovery`** (`src/recovery.rs`, new).

| Function | What it does |
| --- | --- |
| `make_set(transaction, account)` | Makes ten codes for the account, ends every code of the account that was left unused, and gives the ten back, for the one caller that shows them to their person. It runs in the caller's transaction, records no event and writes no log line |
| `RecoveryCode::read(typed)` | Reads a typed code as a setup code is read, with the same functions |
| `use_up(transaction, account, code)` | Finds the account's unused code that the typed one could be, locks its row, checks the hash, and writes the use. Gives back the row's id, or nothing for a code that does not pass |
| `unused(transaction, account)` | How many unused codes the account has |
| `RecoveryCode::reveal` | The code's text, as `XXXX-XXXX-XXXX-XXXX` |

**A code.**

| Part | What was built |
| --- | --- |
| Its form | 16 symbols of the setup code's alphabet, Crockford's Base32, shown in four groups: 19 characters. 80 random bits from the operating system |
| Its two parts | The first 4 symbols find it. The other 12 prove it: 60 bits that only the hash can tell |
| What a person may type | Small letters, spaces, dashes, wide forms of ASCII; `O` for `0`, and `I` and `L` for `1`. At most 64 characters once white space and unseen characters are dropped |
| A set | Ten codes, no two with the same first 4 symbols. A new set ends the old one: the unused codes are written as used, because the application may not delete a code. Two sets made at once come one after the other, under an advisory lock |
| What the database holds | Only the Argon2id hash, as a PHC string. No migration: the table `recovery_code` is migration 1's |
| The cost of a new hash | 19 MiB of memory, 2 passes, 1 lane (`recovery::PARAMETERS`), the recovery code's own constant |
| The salt | Not random: the first 16 bytes of the SHA-256 of a fixed text, the account's id and the first 4 symbols. So the server can tell from a typed code which stored hash to check, without a column for it |
| How a code is found | By the salt alone, the fifth part of the PHC string, in one statement that locks the row |
| How it is checked | With the cost that its own hash names, when that lies between `LOWEST` (19 MiB, 2 passes, 1 lane) and `HIGHEST` (256 MiB, 16 passes, 4 lanes). A row outside them is a fault, not a wrong code |

**A code outlives the cost it was made with.** A recovery code lies in a kit for years, and the cost of new hashes will be raised in that time. Nothing about a stored code depends on `PARAMETERS`, so a change of it needs no migration and ends no code. `LOWEST` must never be raised, and `HIGHEST` never lowered below a cost that codes were made with.

**The rule in a sign-in** (`sign_in::every_proof`, `src/sign_in.rs`). `every_proof` was the one place that step D2 left for this ([[sign-in-and-out]]).

| Part | What was built |
| --- | --- |
| The request | `POST /api/v1/sign-in` takes `{"credential":{…}}` as before, or `{"credential":{…},"recovery_code":"…"}`. A body without the field is as valid as before |
| Who needs a code | The account with the emergency mark, while `single_sign_on_works` is on. For any other account, and while the setting is off, a code is ignored and not used up |
| The passkey first | The code is looked at only once the passkey passed every check. A caller without the passkey learns nothing of the rule |
| No code | `recovery_code_required` (401). The options are used: the page asks for new ones, and the person uses the passkey again, with a code |
| A code that does not pass | `recovery_code_wrong` (403), new: a wrong code, one that was used or replaced, and a text that is no code. One answer for all, so that no answer tells which |
| Both proofs pass | The code is used up, the passkey's counter is written, and the session starts, in one transaction. A fault after the use leaves the code unused, and no session |
| Two sign-ins at once with one code | Exactly one passes |
| The counter | Written only once every proof has passed |

**No tries are counted.** Only a holder of the emergency account's passkey can have a code checked. A wrong code whose first 4 symbols match no unused code costs one statement and no hash; one whose first 4 match costs one check of the hash. So wrong codes cannot keep the server busy, and no number of them ends a code or closes the account. A count that did would let a person who took the passkey, but has no code, keep the rightful person out. The remedy for a passkey in the wrong hands is `observatory reset-admin` ([[reset-of-the-first-org-admin]]).

**The audit events.** The action is `account.emergency_sign_in`, which the database always flags.

| What happened | From | Facts | Recorded |
| --- | --- | --- | --- |
| Signed in with a code | The person, in no role | The facts of `account.signed_in`; the id `recovery_code` of the row it used up; the number `recovery_codes_left` | Always, in place of `account.signed_in`, in the sign-in's transaction |
| No code was given | A visitor | The id `passkey`; the word `reason`, `recovery_code_needed` | Up to the cap |
| The code did not pass | A visitor | The id `passkey`; the word `reason`, `recovery_code_wrong` | Up to the cap |
| The sign-in did not finish, after its passkey passed | A visitor | The id `passkey`; the word `reason`, `not_finished` | Up to the cap, in a transaction of its own on the pool |

**The cap, by Q's decision of 2026-12-01.** At most 10 refused emergency sign-ins of one account are recorded in any 24 hours (`RECORDED_EMERGENCY_REFUSALS`). The last one recorded carries the flag `later_refusals_not_recorded`. Beyond the cap a refused attempt is a log line only. The cap bounds what is written, not what is tried: the 11th wrong code is checked as the first was, and the right code signs in. The new `audit::count_by_a_visitor_on_within` counts the refused ones: they share the action with the sign-ins that passed, and only the refused ones come from a visitor.

No event, and no log line, holds a recovery code or a typed value. The id of a recovery code in an event is the id of its row.

**One new error code**: `recovery_code_wrong` (403). With step D4's three, the server's list has 31 codes (was 27 until 2026-12-01). The sentence of `recovery_code_required` changed; it is the app's ([[sign-in-screen]]).

## Changes

Built on the branch `agent-a35cf204d8d8ed345` (`483601f`), merged into `emergency-reset-and-sign-in` (`23fe190`), fixed after the review (`c22cacb`), joined with step F4 (`a7f3fbc`), and fixed again after the review of the fixes (`de82dd5`).

| File | Change |
| --- | --- |
| `src/recovery.rs` | New. The code, the set, the reading, the hash and its salt, `make_set`, `use_up`, `unused`. In `c22cacb`: the lookup by salt, the check with the stored cost within `LOWEST` and `HIGHEST`, and the constant `PARAMETERS` of its own |
| `src/sign_in.rs` | `every_proof` takes the typed code; `Presented`; the two refusals for the code; the emergency sign-in's event in place of `account.signed_in`. In `c22cacb`: the cap, the flag `later_refusals_not_recorded`, and the event of an attempt that did not finish (`not_finished`, `Fault::Unrecorded`) |
| `src/http/sign_in.rs` | Reads the body's recovery code into `recovery::Typed`; the log line of a sign-in refused for its code |
| `src/api.rs` | `SignInRequest` gains the optional `recovery_code`, of the new type `TypedRecoveryCode`, which hides itself and is wiped when dropped |
| `src/error.rs` | `recovery_code_wrong`; the doc of `recovery_code_required` |
| `src/audit.rs` | The doc of `account.emergency_sign_in`. In `c22cacb`: `count_by_a_visitor_on_within` and its statement. In `de82dd5`: `recorded_in_request_within` and its statement |
| `src/setup/code.rs` | Four functions of the reading are shared with `recovery` (`pub(crate)`) |
| `src/lib.rs` | The module `recovery` |
| `tests/database/sign_in.rs` | Nine new database tests of the rule, and the helpers that make a set and turn the setting on. In `de82dd5`: two more, 30 in the file |
| `tests/database/audit.rs` | The count of a visitor's events on one target |
| `app/api/generated/` | `SignInRequest.ts` with `recovery_code?`; the new code in `ErrorCode.ts` and `errorCodes.ts` |
| `app/wording.ts` | A sentence for `recovery_code_wrong`, and the new sentence of `recovery_code_required`. At the joining, step F4's sentences were kept for both |

## Verification

- **The plan's check 2.3: with the setting on, the passkey alone is refused, a used code is refused, and the audit log holds one flagged event per attempt. Met, with the cap that Q decided.** `while_single_sign_on_works_the_emergency_account_needs_its_passkey_and_an_unused_recovery_code` covers the passkey alone, a wrong code, the right code, a used code, and the event of each attempt. `refused_emergency_sign_ins_are_recorded_ten_a_day_the_tenth_says_so_and_one_that_passes_is_always_recorded` holds the cap. The check read "one flagged event per attempt" until 2026-12-01; it now reads "one per attempt, up to the cap of refused ones" ([[emergency-rule-and-reset-decisions]]).
- **Beyond the check**, the new database tests of `tests/database/sign_in.rs` prove:
  - of two sign-ins at once with one recovery code, exactly one passes;
  - a new set ends the codes left of the old one, a code is one account's, and a code stays unused after a rollback;
  - a code made under another cost than the program's still signs in, and a planted cost outside the bounds is not checked;
  - an emergency sign-in that finds the memory of used answers full, that waits too long for the lock of its code, or that fails at a statement or at its commit, leaves one flagged event each;
  - the count of refused emergency sign-ins looks back 24 hours, counts one account, and counts no sign-in that passed;
  - with the later fixes: an emergency sign-in whose commit succeeded and whose answer was lost leaves one event, not two; and beyond the cap, one that did not finish is a log line with its word, and no event. These two tests came with `de82dd5`; the gate after the fixes, below, is their run on record.
- **The unit tests of `src/recovery.rs`** (12) prove the form of a new code, that a set has ten codes with ten finding parts, the reading of a typed code, the hash and its cost, that a code of another cost is found and checked with its own, that a hash outside the bounds is not checked, that a code is found by its salt, and that a code hides itself and is wiped.
- **The builder's gate.** The builder ran `./scripts/lint.sh` in its worktree and reported that it passed.
- **The full gate on the joined branch, at `a7f3fbc`,** passed on Q's Mac on 2026-12-01: 456 app tests, 20 in the step of the generated types, and cargo tests of 179, 4, 3, 204, 24, 247, 30, 1, 4, 9, 33, 14, 1 and 3 per file.
- **The Linux gate at `a7f3fbc`** failed in one self-test of `scripts/with-test-database.sh`, `test_ctrl_backslash_which_reaches_the_script_and_the_command`: the script did not end within 30 seconds. The machine was busy with two reviewers at the time. Everything before that self-test passed. It is run again after the fixes ([[back-end-gate]]).
- **The full gate after the fixes:** passed on Q's Mac on `de82dd5`, the last commit that changes what runs, as the agent that made the last fixes reported it: 480 app tests, 250 database tests and 204 unit tests of the server, none failed. One line of the host tool's crate documentation changed after it (five services, not four); the format check, the doc build and clippy of that crate passed with it.
- **The Linux gate after the fixes** (`./scripts/gate-in-linux.sh`): passed on `de82dd5`, in an `ubuntu:24.04` container on Linux for arm64, with the machine quiet: 480 app tests, 20 in the step of the generated types, and cargo tests of 179, 4, 3, 204, 24, 250, 30, 1, 4, 9, 33, 14, 1 and 3 per file. The run before it, on `a7f3fbc` with two reviewers at work, failed in one self-test of `scripts/with-test-database.sh` (`test_ctrl_backslash_which_reaches_the_script_and_the_command`: the script did not end within 30 seconds); that failure did not come back. x86-64 is not proven.
- **In a real browser, on a local install:** not possible in phase 2: nothing but a test can turn `single_sign_on_works` on, so a real install never asks for a recovery code. In the browser check of the same day on `de82dd5`, in Chromium driven by Playwright with a virtual authenticator of the browser (CTAP 2, internal, with user verification), against a local install from `deploy/build.sh` at `http://localhost:8086`. the ordinary sign-in, with the passkey alone, worked before and after a reset, through the same `every_proof`. The emergency rule itself is proven by the database tests alone.
- **Not verified:** the rule has run in tests only, with a software passkey. No install can turn the setting on or make a set of codes. No passkey of a real device has been used. x86-64 is not proven ([[install-proven-on-x86-64]]). CI is paused ([[ci-paused-on-github]]).

### How it was built and reviewed

After steps D2 and F3 were merged and pushed on 2026-12-01, Q asked for D3, D4 and F4 to be built in parallel. A coordinating session fixed one API contract first. Then three agents built, each in a git worktree of its own: D3 on the branch `agent-a35cf204d8d8ed345`, D4 on `agent-a0b69c11526a0e5eb` ([[reset-of-the-first-org-admin]]), and F4 on `agent-ab328a6c739be96fb` ([[sign-in-screen]]).

The contract had an error code `recovery_code_busy`, for a limit on tries. The builder chose no limit on tries, so the code was dropped before the joining ([[emergency-rule-choices]], choices 27 and 37).

One cold review read D3 through the lens of what a client can send. Its report is not kept in the repository; the findings are as the coordinator relayed them on 2026-12-01.

| # | Finding | What was done |
| --- | --- | --- |
| 1 | No way to sign in without both proofs. No code in a log or an event | — |
| 2 | The flagged events had no bound: a holder of the passkey could fill a log that no role may shorten | Q decided the cap, of three options ([[emergency-rule-and-reset-decisions]]). Built in `c22cacb` |
| 3 | A later change of the Argon2 cost would silently end every code in every kit: a code was found by the start of its PHC string, which holds the cost, and checked only at the program's exact cost | Fixed in `c22cacb`: the lookup by salt, the check with the stored cost within bounds, and a parameter constant of the recovery code's own |
| 4 | An attempt that ended busy or in a fault left no event | Fixed in `c22cacb`: the reason `not_finished`, recorded on the pool |

A further review read the fixes of `c22cacb` again. Its findings on this step, as the coordinator relayed them, and what was done about each, in `de82dd5`:

| # | Finding | What was done |
| --- | --- | --- |
| 5 | A commit whose answer is lost can leave two events for one attempt: the sign-in's own, if the commit did happen, and `not_finished` | Fixed. Before it records `not_finished`, the sign-in asks whether the audit log holds an `account.emergency_sign_in` of this request's id already (`audit::recorded_in_request_within`, new), and records nothing when it does. The request still answers with the fault, and the browser gets no session cookie: the person signs in again, with another code, and the session that was saved ends unused after 12 hours. One case is left and stated in the module documentation: a commit that is still under way on the database when the server asks is not seen, and then leaves two events |
| 6 | An attempt that did not finish, beyond the cap, left no log line | Fixed. Beyond the cap such an attempt writes the line of a refused sign-in, `a sign-in was refused`, with the word `not_finished` and `recorded` false. The sign-in's task keeps the request's span, so the line names the request also when the browser went away |

### Joined with steps D4 and F4

The coordinating session joined the three branches on `emergency-reset-and-sign-in`. D3 and D4 conflicted in `src/error.rs`, `src/lib.rs`, the sign-in's tests and the generated error codes; both sides were kept, which gives 31 error codes. With F4 the conflict was in `app/wording.ts`: F4's sentences were kept for `recovery_code_wrong` and `recovery_code_required`, because they name the form's button ([[sign-in-screen]]).

## Deviations from the plan

- **Not every attempt is an event.** The plan's rule said that every attempt writes a flagged audit event. By Q's decision of 2026-12-01, refused ones are recorded up to 10 for one account in any 24 hours; one that passes is always recorded.
- **No limit on wrong codes.** The plan named none; the API contract had a code for one, which was dropped.
- **A successful emergency sign-in comes from the person**, and takes the place of `account.signed_in`. The plan's note at D3 left it to this step.
- **The field for the code is in the sign-in's own request**, not in a request of its own. The plan's note at D3 left both open.
- **No migration.** The salt carries the finding part, so the table needed no column.
- **`make_set` exists, and nothing in an install calls it.** The plan puts the handing out in phase 3.
- **An attempt that did not finish is recorded**, with the reason `not_finished`. Not in the plan.

## Follow-ups

- Q reviews [[emergency-rule-choices]] before the phase ends.
- Phase 3 calls `recovery::make_set` to hand out the kit, records the event of that itself, and is the first way to turn `single_sign_on_works` on. The plan holds the note.
- The screen that shows the audit log, in a later phase, must say what `later_refusals_not_recorded` means.
- The count of refused attempts is ordered by the lock of the passkey's row ([[refusals-counted-once-an-account-has-two-passkeys]]).
- Done: the three placeholders are filled; "Verification" holds the gates' results. Checked on 2026-12-02 by the sweep ([[phase-2-leftovers]]). The line read, until then: "The coordinator fills the three placeholders above."
- Owed: a run on an x86-64 machine ([[install-proven-on-x86-64]]).
