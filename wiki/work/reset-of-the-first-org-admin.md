---
title: "The reset of the first org admin: a one-time code and a new passkey"
type: work-item
project: observatory
status: done
plan: "[[install-and-claim]]"
owner: Q
started: 2026-12-01
finished: 2026-12-01
refs:
  - afb2157
  - e928704
  - c22cacb
  - a7f3fbc
  - de82dd5
  - crates/observatory-server/migrations/0006_reset_code.sql
  - crates/observatory-server/src/reset.rs
  - crates/observatory-server/src/api/reset.rs
  - crates/observatory-server/src/http/reset.rs
  - crates/observatory-server/src/http.rs
  - crates/observatory-server/src/api.rs
  - crates/observatory-server/src/error.rs
  - crates/observatory-server/src/audit.rs
  - crates/observatory-server/src/passkey.rs
  - crates/observatory-server/src/server.rs
  - crates/observatory-server/src/db.rs
  - crates/observatory-server/src/cli.rs
  - crates/observatory-server/src/cli/admin.rs
  - crates/observatory-server/src/lib.rs
  - crates/observatory-server/tests/database/reset.rs
  - crates/observatory-server/tests/database/rights.rs
  - crates/observatory-server/tests/database/program.rs
  - crates/observatory-server/tests/http.rs
  - crates/observatory-cli/src/running.rs
  - crates/observatory-cli/src/running/tests.rs
  - crates/observatory-cli/src/start.rs
  - crates/observatory-cli/src/cli.rs
  - crates/observatory-cli/src/templates.rs
  - crates/observatory-cli/src/fake.rs
  - crates/observatory-cli/templates/compose.yaml
  - crates/observatory-cli/tests/golden/
  - crates/observatory-cli/tests/binary.rs
  - app/api/generated/ResetOptionsRequest.ts
  - app/api/generated/ResetRequest.ts
  - app/api/generated/ErrorCode.ts
  - app/wording.ts
created: 2026-12-01
updated: 2026-12-02
sources:
  - crates/observatory-server/src/reset.rs
  - crates/observatory-server/src/api/reset.rs
  - crates/observatory-server/src/http/reset.rs
  - crates/observatory-server/src/passkey.rs
  - crates/observatory-server/src/cli/admin.rs
  - crates/observatory-server/migrations/0006_reset_code.sql
  - crates/observatory-server/tests/database/reset.rs
  - crates/observatory-cli/src/running.rs
  - crates/observatory-cli/src/start.rs
  - crates/observatory-cli/templates/compose.yaml
  - git log main..de82dd5
related:
  - "[[install-guide]]"
  - "[[install-and-claim]]"
  - "[[reset-choices]]"
  - "[[emergency-rule-and-reset-decisions]]"
  - "[[emergency-rule]]"
  - "[[emergency-rule-choices]]"
  - "[[sign-in-screen]]"
  - "[[sign-in-screen-choices]]"
  - "[[sign-in-and-out]]"
  - "[[sign-in-choices]]"
  - "[[first-account-with-a-passkey]]"
  - "[[first-account-choices]]"
  - "[[setup-codes-and-claim]]"
  - "[[images-and-start]]"
  - "[[host-tool]]"
  - "[[observatory-server]]"
  - "[[observatory-cli]]"
  - "[[database]]"
  - "[[deploy]]"
  - "[[app]]"
  - "[[back-end-gate]]"
  - "[[audit-log]]"
  - "[[install-and-claim-decisions]]"
  - "[[setup-code-wrong-try-limit]]"
  - "[[where-the-reset-code-is-stored]]"
  - "[[where-the-passkey-ceremony-state-lives]]"
  - "[[install-host-name-after-the-claim]]"
  - "[[first-admin-after-the-claim]]"
  - "[[reset-code-cancelled-after-30-wrong-tries]]"
  - "[[host-name-change-through-the-host-tool]]"
  - "[[reset-admin-on-an-install-written-before-the-reset-service]]"
  - "[[reset-options-held-by-two-browsers]]"
  - "[[install-proven-on-x86-64]]"
  - "[[ci-paused-on-github]]"
  - "[[where-sign-in-wrong-tries-are-counted]]"
  - "[[browser-test-of-the-install]]"
  - "[[recovery-kit-shown-once]]"
  - "[[sign-in-test-and-turning-single-sign-on-on]]"
  - "[[phase-2-leftovers]]"
  - "[[wrong-reset-code-while-a-reset-holds-the-code]]"
tags:
  - server
  - host-tool
  - passkeys
  - sign-in
  - database
  - audit
  - phase-2
---

## What was done

A first org admin who has lost the passkey has a way back. Someone on the server runs `observatory reset-admin`, which prints a one-time code. With that code the admin makes a new passkey in the browser. The new passkey takes the place of the old ones, and every session of the account ends. This carries out step D4 of the [[install-and-claim|phase 2 plan]]. The server is described in [[observatory-server]], the host tool in [[observatory-cli]], the new table in [[database]], and the new service of the container file in [[deploy]]. The builder's design choices are proposed in [[reset-choices]]. Q's decision of 2026-12-01 on the recovery codes is a fact here ([[emergency-rule-and-reset-decisions]]).

A reset starts no session. The person registers the new passkey, then signs in with it through the ordinary sign-in, so the emergency rule still holds after a reset ([[emergency-rule]]). The screen for it is step F4's ([[sign-in-screen]]).

**The reset code, and migration 6** (`migrations/0006_reset_code.sql`, the table `reset_code`).

| Part | What was built |
| --- | --- |
| Its form | A setup code's: 8 symbols without look-alikes, shown as `XXXX-XXXX`, 40 random bits. The same type, `SetupCode`, makes, reads, hashes and checks it |
| What the database holds | Only the Argon2id hash, the account that the code resets, its time, its expiry 24 hours on, its wrong tries, its cancel and its use |
| One open code | For the whole install (`reset_code_one_open`). An expired code stays open until it is replaced; `admin reset-admin` cancels the open code with the reason `replaced` before it makes the next |
| A closed code | Used or cancelled, it never changes again. The trigger `reset_code_change` keeps that for every role, and fires ALWAYS |
| The application's rights | Read; add `account_id` and `code_hash`; change `wrong_tries`, `cancelled_because` and `used_at`. It never removes a code |
| The list of rights | `tests/database/rights.rs` has its lines for the table. USAGE on the row type is taken from `PUBLIC`. `TargetKind` has `reset_code`, the tenth kind |

**The two routes** (`src/http/reset.rs`, `src/api/reset.rs`).

| Route | Body, and its limit | Answer |
| --- | --- | --- |
| `POST /api/v1/reset/options` | `{"code":"…"}`, at most 1024 bytes | 200 `{"options":{…},"expires_in_seconds":…}`, the options of a new passkey, at most 600 seconds and fewer when the code ends sooner. No cookie |
| `POST /api/v1/reset` | `{"code":"…","credential":{…}}`, at most 32 KiB | 200 `{}`: the account's earlier passkeys and sessions are gone. No session and no cookie |

**A request, in order** (`src/reset.rs`). Both requests check the code first, in the same way.

| # | When | The answer | A wrong try? |
| --- | --- | --- | --- |
| 1 | What was typed has not the form of a code | `reset_code_malformed` (422) | No |
| 2 | The request waited 10 seconds for its turn | `passkey_busy` | No |
| 3 | The install is not claimed | `not_found` | No |
| 4 | No code is open, or the open code has expired | `reset_code_expired` (410) | No |
| 5 | The code is wrong | `reset_code_wrong` (403) | Yes: the event `reset_code.wrong_try`. The 30th cancels the code |
| 6 | The code is right | The request goes on | No |

The options then answer `passkey_busy` while a reset is under way, and `reset_code_expired` when the code closed since it was read. The reset then answers `passkey_expired` when no options wait for the code, `passkey_refused` or `passkey_not_discoverable` when the new passkey fails a check, `reset_code_expired` when another reset used the code, and `passkey_busy` when it waited 5 seconds for a lock.

**What a caller learns.** Rows 1 to 5 come before anything of the account is read. They say only whether the install is claimed, which `GET /api/v1/status` says to anyone, and whether a reset code is open. That a reset is under way is told only to a caller whose code passed.

**The limit on wrong tries.** The 30th wrong try cancels the code, and there is no limit in a period, as for a setup code ([[setup-code-wrong-try-limit]]). A wrong try in either request counts. The server checks one code at a time, in turns, and a check that has its turn runs to its end in a task of its own, so that every wrong code is counted. A review found what the limit costs: a stranger can use up each new reset code with 30 requests, and can see when a code is open, because "no open code" and "wrong code" answer differently. It is kept as built and put to Q ([[reset-code-cancelled-after-30-wrong-tries]]).

**The state between the two requests** waits in the server's memory, in `passkey::Ceremonies`, as step 2's does. Its key is made from the open code's id, and there is room for one: one code is open at a time. Only the holder of a correct code can ask for options, so no flood reaches it. A restart loses it, and the person presses again.

**No options once a reset has begun.** The new passkey is made for the account's existing id, so a device that held the earlier passkey replaces it with the new one. Options that were answered while a reset ran would let the browser make a second passkey, which the device keeps in place of the one that the reset stored; the code, used by then, could store no other, and the admin would be locked out. So a reset counts itself under way from inside the turn of its code's check, options are answered inside their own turn, and options ask again whether the code is open.

**The reset's transaction**, at READ COMMITTED, waiting at most 5 seconds for a lock:

1. Lock the code by its id, when it is still open and has not expired.
2. Delete every passkey of the account. This waits for a sign-in that holds the lock of one.
3. End every session of the account (`session::end_all_of`).
4. Store the new passkey.
5. Mark the code used.
6. Record the event `account.reset`.
7. Commit.

A failure at any step rolls everything back: the old passkeys and sessions still work, and the code still works. Two resets at the same moment with one code end with exactly one. A sign-in that waited for a reset that committed finds no passkey, and is refused as an unknown credential is. Once its transaction has begun, a reset runs to its end in a task of its own.

**The recovery codes stay**, by Q's decision of 2026-12-01: a code that was unused before the reset still works after it, beside the new passkey.

**The audit events.**

| Event | From | Target | Facts | Flagged |
| --- | --- | --- | --- | --- |
| `account.reset`, asked for | The server, by a command | The account | The word `stage`, `code_made`; the id `reset_code`; the id `replaced` of the open code it cancelled, when there was one | Always |
| `account.reset`, happened | A visitor: whoever typed the code proved only the code | The account | The word `stage`, `passkey_replaced`; the ids `reset_code` and `passkey`; the numbers `passkeys_removed`, `sessions_ended` and `algorithm`; the flags `backup_eligible` and `backed_up` | Always |
| `reset_code.wrong_try`, new | A visitor | The code | The number `wrong_tries`; the flag `cancelled` | For the 30th, which cancels the code |

A code that was asked for and never used leaves the first event alone. No event holds a code, a key or a token.

**A renamed install: rename first, then reset.** A passkey works for the host it was made for, and since step D1 `serve` refuses a public address of another host while a stored passkey names the old one ([[install-host-name-after-the-claim]]). A reset before the rename would make a passkey for the old host. So the order is: change the address, run `reset-admin`, start the server, and make a new passkey with the code at the new address. For that, `serve` and `/readyz` leave out the passkeys of an account that has an open reset code which has not expired. When the code ends unused, `/readyz` is not ready again, and `serve` refuses at its next start, until a new code is made. This is proven on the server, in a database test; it has not been driven through the host tool ([[host-name-change-through-the-host-tool]]).

**The server's command** (`src/cli/admin.rs`). `observatory-server admin reset-admin --config <file>` logs in as the application role, needs the settings and the database alone, and prints the new code once on standard output. It refuses until the install is claimed, with a sentence that names `observatory setup-code`, and when the database's migrations are not exactly this program's.

**The host tool** (`src/running.rs`, `src/start.rs`). `observatory reset-admin [--dir <folder>]` works now; until this step it said that it is not built, with exit status 3, which is gone.

| Part | What was built |
| --- | --- |
| What it needs | The install's folder, and the database running and healthy. Not the server |
| When the server runs and says the install is not claimed | It refuses, and names the address and `observatory setup-code` |
| How the code is made | `docker compose run --rm --no-deps -T reset admin reset-admin --config /etc/observatory/settings.toml`, in the one-off container `reset` |
| What it prints | The address, "enter this code where the sign-in asks for a reset code", the code with "works once, and at most until <time> UTC", what the code does, and "Any earlier reset code no longer works." |
| When the server does not run | The code is made all the same, and the last line is the command that starts the server |
| After the claim | `observatory setup-code`, and the last line of an install that finds the install claimed, name `reset-admin` |

**The service `reset` of the container file** (`templates/compose.yaml`). A fifth service, beside the https front, the server, the database and `admin`. It runs the server's image for this one command, under the profile `admin`, never restarted, read-only, with every capability dropped. It holds the application's password alone, and it logs nowhere: its log driver is `none`. Docker writes what a container with a log prints into the container's log file, and the reset code must reach no log. An install whose files were written before this step has no such service ([[reset-admin-on-an-install-written-before-the-reset-service]]).

**Three new error codes** (`src/error.rs`): `reset_code_malformed` (422), `reset_code_wrong` (403) and `reset_code_expired` (410). With step D3's one, the server's list has 31 codes (was 27 until 2026-12-01).

## Changes

Built on the branch `agent-a0b69c11526a0e5eb` (`afb2157`), merged into `emergency-reset-and-sign-in` (`e928704`), fixed after the reviews (`c22cacb`), and joined with step F4 (`a7f3fbc`). The module documentation of `src/reset.rs` gained what its rules cannot do in `de82dd5`.

| File | Change |
| --- | --- |
| `migrations/0006_reset_code.sql` | New. The table, its rules, the trigger enabled ALWAYS, the grants, USAGE on the row type taken from `PUBLIC` |
| `src/reset.rs` | New. `make_code`, `options`, `finish`, `Resets` (the turns, the state and the count of resets under way), the refusals, the transaction, the events. In `c22cacb`: no options once a reset has begun, the code read again, and nothing of a running reset told to a caller without the code |
| `src/api/reset.rs`, `src/api.rs` | New: `ResetOptionsRequest` and `ResetRequest`, each with the derive line for TypeScript; each hides its code, and wipes it when dropped |
| `src/http/reset.rs`, `src/http.rs` | The two routes with their body limits, inside the check of the address; the log line of a reset's refused passkey; `/readyz`'s reason names `observatory reset-admin` |
| `src/passkey.rs`, `src/server.rs` | `relying_party_ids` leaves out the passkeys of an account with an open reset code that has not expired |
| `src/error.rs` | Three codes |
| `src/audit.rs` | The action `reset_code.wrong_try`; the target kind `reset_code`; the doc of `account.reset` |
| `src/db.rs` | Migration 6 in the program's list |
| `src/cli.rs`, `src/cli/admin.rs` | `admin reset-admin`; the sentences after the claim and before it; the sentence of another host names the reset |
| `tests/database/reset.rs` | New. 16 database tests |
| `tests/database/rights.rs`, `program.rs`, `triggers.rs`, `main.rs`, `tests/http.rs` | The new rights, the command, the trigger, and the new routes without a database |
| `crates/observatory-cli/src/running.rs`, `start.rs`, `cli.rs`, `fake.rs` | `reset_admin`, `make_reset_code`, `print_reset_code`, `RESET_SERVICE`; no exit status 3. In `c22cacb`: the service `reset` in place of `admin` for the command |
| `crates/observatory-cli/templates/compose.yaml`, `src/templates.rs`, `tests/golden/*/compose.yaml` | The service `reset`, with a test that it logs nowhere and holds one password |
| `crates/observatory-cli/src/running/tests.rs`, `tests/binary.rs` | Six new tests: five of `reset-admin`, and one of `setup-code` after the claim; the test of exit status 3 is gone |
| `app/api/generated/` | `ResetOptionsRequest.ts`, `ResetRequest.ts`, and the new codes |
| `app/wording.ts` | A sentence for each of the three codes. At the joining, step F4's sentences were kept |

## Verification

- **The plan's check: after a reset the old passkey and sessions no longer work, the new passkey does, and the audit log holds a flagged event. Met.** `after_a_reset_the_old_passkey_and_every_session_no_longer_work_the_new_passkey_signs_in_and_the_audit_log_holds_flagged_events`, in `tests/database/reset.rs`.
- **Beyond the check**, the 16 tests of that file prove:
  - before the claim both routes are `not_found`, and `reset-admin` makes no code;
  - each refusal of a code has its error code, and only a wrong code is a wrong try;
  - the 30th wrong try cancels the code, and 29 leave the right code working;
  - an answer without options, or with a refused passkey, writes nothing, and the code still works;
  - a failure at each statement of the reset, and at its commit, writes nothing, and the code still works;
  - two resets at once with one code end with exactly one;
  - a sign-in that waited for a reset that committed finds no passkey and is refused, which the plan's note at D4 asked to test;
  - a reset that waits too long for the lock of a passkey is busy and writes nothing;
  - options asked while a reset's code is checked are refused once the reset is under way;
  - a recovery code made before a reset still signs the emergency account in after it, with the new passkey;
  - each route limits its body, checks the address and refuses an unknown field;
  - an install whose host name changed starts with an open reset code, and the reset gives it a passkey of the new host;
  - a reset code that ended unused no longer lets another host start;
  - the table's rows, rights and rules are as the migration says.
- **The host tool's tests** (`src/running/tests.rs`, `src/templates.rs`) prove that `reset-admin` prints the address and a new code and says what the code does, refuses an install that is not claimed, needs the database and not the server, never shows what the server's command printed when that is no code, and that the container which prints the code logs nowhere and holds the application's password alone. The stored container files pass `docker compose config` in the real-tools test.
- **Docker's log driver, observed** by the builder of the fix on Docker 29.7.2: with the driver `local`, the daemon's log file of the one-off container held the printed text; with `none`, no log file existed, and `docker compose run -T` still delivered the output.
- **The builder's gates.** The builder ran `./scripts/lint.sh` and `./scripts/gate-in-linux.sh` in its worktree and reported that both passed.
- **The full gate on the joined branch, at `a7f3fbc`,** passed on Q's Mac on 2026-12-01: 456 app tests, 20 in the step of the generated types, and cargo tests of 179, 4, 3, 204, 24, 247, 30, 1, 4, 9, 33, 14, 1 and 3 per file.
- **The Linux gate at `a7f3fbc`** failed in one self-test of `scripts/with-test-database.sh`, `test_ctrl_backslash_which_reaches_the_script_and_the_command`: the script did not end within 30 seconds. The machine was busy with two reviewers at the time. Everything before that self-test passed. It is run again after the fixes ([[back-end-gate]]).
- **The full gate after the fixes:** passed on Q's Mac on `de82dd5`, the last commit that changes what runs, as the agent that made the last fixes reported it: 480 app tests, 250 database tests and 204 unit tests of the server, none failed. One line of the host tool's crate documentation changed after it (five services, not four); the format check, the doc build and clippy of that crate passed with it.
- **The Linux gate after the fixes** (`./scripts/gate-in-linux.sh`): passed on `de82dd5`, in an `ubuntu:24.04` container on Linux for arm64, with the machine quiet: 480 app tests, 20 in the step of the generated types, and cargo tests of 179, 4, 3, 204, 24, 250, 30, 1, 4, 9, 33, 14, 1 and 3 per file. The run before it, on `a7f3fbc` with two reviewers at work, failed in one self-test of `scripts/with-test-database.sh` (`test_ctrl_backslash_which_reaches_the_script_and_the_command`: the script did not end within 30 seconds); that failure did not come back. x86-64 is not proven.
- **In a real browser, on a local install, with `observatory reset-admin`:** done on `de82dd5`, in Chromium driven by Playwright with a virtual authenticator of the browser (CTAP 2, internal, with user verification), against a local install from `deploy/build.sh` at `http://localhost:8086`. `observatory reset-admin --dir <folder>` printed the address, a code in the form of a setup code, and that it works once and at most 24 hours. Typed in small letters with a space, one symbol wrong, the code answered `reset_code_wrong`; typed right, it gave options; the browser made a new passkey for the same account; the reset answered 200 and started no session; the sign-in with the new passkey then worked; the same code sent again answered `reset_code_expired`. The logs of every container of the install held neither the setup code nor the reset code. No passkey of a real device was used.
- **Not verified:** the rename has not been driven through the host tool. `reset-admin` has not run on an install whose files were written before this step. No passkey of a real device has been used. x86-64 is not proven ([[install-proven-on-x86-64]]). CI is paused ([[ci-paused-on-github]]).

### How it was built and reviewed

How the three steps were built in parallel is recorded in [[emergency-rule]]. D4 was built on the branch `agent-a0b69c11526a0e5eb`.

Two cold reviews read D4, one lens each, and a third read the fixes. Their reports are not kept in the repository; the findings are as the coordinator relayed them on 2026-12-01.

| # | Review | Finding | What was done |
| --- | --- | --- | --- |
| 1 | External boundaries | No bypass, no takeover, no crafted 500 | — |
| 2 | External boundaries | A stranger can use up each new reset code with 30 requests, and can tell when a code is open | Kept as built, as a proposed choice ([[reset-choices]], choices 17 to 19), and put to Q ([[reset-code-cancelled-after-30-wrong-tries]]) |
| 3 | External boundaries | The reset code passed through Docker's log driver: the one-off `admin` container wrote it into its log file | Fixed in `c22cacb`: a one-off service `reset` with the log driver `none` and the application's password alone |
| 4 | External boundaries | A caller without a code could learn that a reset runs | Fixed in `c22cacb` |
| 5 | Concurrency | Options answered while a reset's code was being checked could let a second passkey replace the stored one on the device, and lock the admin out | Fixed in `c22cacb`: no options once a reset has begun, and the code is read again |
| 6 | The six fixes of `c22cacb`, read again | Fixes 2, 3 and 4 hold, in the coordinator's numbering of the six. Options that two browsers already hold cannot be taken back: the second browser can still make a passkey after the first one's reset | Narrowed in the app, in `de82dd5`: the reset's screen drops the options it holds and checks its code again when the page is shown again, before its button may make a passkey ([[sign-in-screen]]). The module documentation of `src/reset.rs` now says what its rules cannot do. Two devices, or two tabs, that make their passkeys at the same moment remain a stated limit, recovered by `observatory reset-admin` ([[reset-options-held-by-two-browsers]]) |

### Joined with steps D3 and F4

D3 and D4 conflicted in `src/error.rs`, `src/lib.rs`, the sign-in's tests and the generated error codes; both sides were kept. With F4 the conflict was in `app/wording.ts`: F4's sentences were kept for the three reset codes, because they name the form's button, and the generated `ResetOptionsRequest`, `ResetRequest` and `AccountOptions` took the place of F4's hand-written shapes ([[sign-in-screen]]).

## Deviations from the plan

- **A reset starts no session.** The plan said that with the code "the first org admin registers a new passkey"; it did not say whether that signs the person in. The coordinating session chose no session, in the API contract, so that the emergency rule holds after a reset. Proposed ([[reset-choices]], choice 13).
- **The reset is two flagged events, not one**: when the code is made, and when it is used. The plan's note at D4 named one, from the command.
- **A limit of 30 wrong tries**, as for a setup code. The plan named none for the reset.
- **A fifth service in the container file**, `reset`, which logs nowhere. The plan has four.
- **The host tool makes the code in a one-off container**, not with `exec` in the running server as `setup-code` does, so that it works while the server refuses to start.
- **`serve` and `/readyz` ignore the passkeys of an account with an open reset code.** The plan's note at D4 asked to decide the order of the rename and the reset; this is the answer that was built.
- **The state of the options is keyed by the code's id**, not by a token of the browser. The plan's note said "a key of its own".
- **The recovery codes stay**, by Q's decision.
- **The host tool's exit status 3 is gone.**

## Follow-ups

- Q reviews [[reset-choices]] before the phase ends.
- New open questions from this step: [[reset-code-cancelled-after-30-wrong-tries]], [[host-name-change-through-the-host-tool]], [[reset-admin-on-an-install-written-before-the-reset-service]] and [[reset-options-held-by-two-browsers]].
- The install guide of step G2 must give the order "rename, then reset", and say that a reset code works once, within 24 hours.
- Found while this record was written, not fixed, because this work changes no code: the crate documentation of the host tool (`crates/observatory-cli/src/lib.rs`) still says that the container file has four services. It has five. Fixed on 2026-12-01: `src/lib.rs` names the five services ([[observatory-cli]], "Known issues"); noted here on 2026-12-02.
- Done: the three placeholders are filled; "Verification" holds the gates' results. Checked on 2026-12-02 by the sweep ([[phase-2-leftovers]]). The line read, until then: "The coordinator fills the three placeholders above."
- Owed: a run on an x86-64 machine ([[install-proven-on-x86-64]]).
