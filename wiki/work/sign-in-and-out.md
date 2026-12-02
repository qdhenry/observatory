---
title: "Sign in with a passkey and out again, and who is signed in"
type: work-item
project: observatory
status: done
plan: "[[install-and-claim]]"
owner: Q
started: 2026-11-30
finished: 2026-12-01
refs:
  - b0a5634
  - f7b9104
  - 369fdac
  - 8f4f9a5
  - 0aad729
  - crates/observatory-server/src/sign_in.rs
  - crates/observatory-server/src/passkey.rs
  - crates/observatory-server/src/http.rs
  - crates/observatory-server/src/http/sign_in.rs
  - crates/observatory-server/src/api.rs
  - crates/observatory-server/src/error.rs
  - crates/observatory-server/src/audit.rs
  - crates/observatory-server/src/cookie.rs
  - crates/observatory-server/src/session.rs
  - crates/observatory-server/src/lib.rs
  - crates/observatory-server/tests/database/sign_in.rs
  - crates/observatory-server/tests/database/audit.rs
  - crates/observatory-server/tests/http.rs
  - Cargo.toml
  - app/wording.ts
  - app/wording.test.ts
  - app/api/generated/NoFields.ts
  - app/api/generated/SignInOptions.ts
  - app/api/generated/SignInRequest.ts
  - app/api/generated/SignInAnswer.ts
  - app/api/generated/Me.ts
created: 2026-12-01
updated: 2026-12-02
sources:
  - crates/observatory-server/src/sign_in.rs
  - crates/observatory-server/src/passkey.rs
  - crates/observatory-server/src/http.rs
  - crates/observatory-server/src/http/sign_in.rs
  - crates/observatory-server/src/api.rs
  - crates/observatory-server/src/error.rs
  - crates/observatory-server/src/audit.rs
  - crates/observatory-server/src/cookie.rs
  - crates/observatory-server/src/session.rs
  - crates/observatory-server/tests/database/sign_in.rs
  - Cargo.toml
  - app/wording.ts
  - git log fc64453..0aad729
related:
  - "[[install-and-claim]]"
  - "[[sign-in-choices]]"
  - "[[sign-in-options-in-a-signed-cookie]]"
  - "[[account-screen]]"
  - "[[account-screen-choices]]"
  - "[[observatory-server]]"
  - "[[database]]"
  - "[[app]]"
  - "[[back-end-gate]]"
  - "[[first-account-with-a-passkey]]"
  - "[[first-account-choices]]"
  - "[[first-account-decisions]]"
  - "[[setup-state]]"
  - "[[setup-state-choices]]"
  - "[[audit-log]]"
  - "[[setup-code-wrong-try-limit]]"
  - "[[where-the-passkey-ceremony-state-lives]]"
  - "[[where-sign-in-wrong-tries-are-counted]]"
  - "[[a-person-acting-in-no-role]]"
  - "[[request-limit-at-the-front]]"
  - "[[refusals-counted-once-an-account-has-two-passkeys]]"
  - "[[first-admin-after-the-claim]]"
  - "[[reading-the-setup-state-is-no-use-of-the-session]]"
  - "[[install-proven-on-x86-64]]"
  - "[[ci-paused-on-github]]"
  - "[[emergency-rule]]"
  - "[[emergency-rule-and-reset-decisions]]"
  - "[[emergency-rule-choices]]"
  - "[[reset-choices]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[sign-in-screen]]"
  - "[[sign-in-screen-choices]]"
  - "[[keys-and-sign-in]]"
  - "[[phase-2-leftovers]]"
tags:
  - server
  - passkeys
  - sign-in
  - sessions
  - audit
  - phase-2
---

## What was done

A person can now sign in to a claimed install with the passkey they made, sign out again, and a browser can ask who is signed in. All three go through the API. This carries out step D2 of the [[install-and-claim|phase 2 plan]]. The server is described in [[observatory-server]], and the new actions of the audit log in [[database]]. The builder's design choices are proposed in [[sign-in-choices]]. Q's decision of 2026-12-01 on where the options' state lives is a fact here, not a proposal ([[sign-in-options-in-a-signed-cookie]]).

The app's sign-in screen is step F4, and is still a placeholder. So a person cannot sign in through the app yet: today only the tests have used these routes.

**The four routes** (`src/http/sign_in.rs`, `src/api.rs`).

| Route | Body, and its limit | Answer |
| --- | --- | --- |
| `POST /api/v1/sign-in/options` | `{}`, at most 64 bytes | 200 `{"options":{…},"expires_in_seconds":600}`, and the cookie of the sign-in's options. `options` is the `publicKey` member of `navigator.credentials.get`, in the JSON form of Web Authentication Level 3 |
| `POST /api/v1/sign-in` | `{"credential":{…}}`, what `PublicKeyCredential.toJSON()` gives for the passkey that answered, at most 16 KiB, and the options' cookie | 200 `{"session_expires_in_seconds":604800}`. The answer sets the session's cookie and clears the options' |
| `GET /api/v1/me` | None; the session's cookie | 200 `{"name":"…","email":"…","organisation_name":"…","roles":["org_admin"]}`. It is a use of the session. Any other browser gets `not_signed_in` |
| `POST /api/v1/sign-out` | `{}`, at most 64 bytes; the session's cookie, when the browser has it | 204, and the session's cookie cleared, also when no session was ended |

**The options** (`passkey::RelyingParty::start_sign_in`). A sign-in has no typed name. `allowCredentials` is empty, so the browser offers every passkey it holds for the install, and a visitor learns no credential id. User verification is required. The browser gives the person 300 seconds. No extension is asked for, and no `mediation` is sent: the app signs in from a button press. `webauthn-rs` takes the feature `conditional-ui` for the start without a typed name; it brings no crate.

**The state between the two requests** (`sign_in::Sealer`, `sign_in::SignInCookie`). By Q's decision of 2026-12-01 the server keeps no state of a sign-in that has not passed ([[sign-in-options-in-a-signed-cookie]]).

| Part | What was built |
| --- | --- |
| Where | The browser's cookie `__Host-observatory-sign-in` (`observatory-sign-in` on http): `HttpOnly`, `SameSite=Strict`, `Path=/`, `Max-Age` the state's 600 seconds |
| Its value | The state as JSON and its HMAC-SHA-256, under 32 random bytes that the server makes when it first needs them and never writes anywhere |
| Reading it | Nothing is read before the signature has passed; the signature is compared in constant time; at most 2048 characters are read |
| A restart | New random bytes: every older cookie is refused with `sign_in_expired`, and the person presses again |
| One a browser | New options replace the cookie. An answer for the older ones is `sign_in_expired` |
| Used once | For a passkey that passes: the server remembers the digest of that challenge until its options end, at most 65,536 of them (`USED_ROOM`). A refused answer uses nothing up |
| Options that end while their answer waits | Refused with `sign_in_expired`, since `0aad729`. The memory of a used challenge ends with its options, so an answer that waited past their end, as for a lock, could else pass after another had. One reading of the clock decides both (`Sealer::is_spent`) |
| The crate feature | `danger-allow-state-serialisation` of `webauthn-rs`, which lets the state be written as JSON. It brings no crate |

Until 2026-12-01 the state waited in the server's memory: at most 4096 states, the oldest giving way (`passkey::Ceremonies::keep_dropping_the_oldest`, now gone). Step D1's options stay in memory.

**A sign-in, in order** (`sign_in::finish`). The module documentation has the full table of ten rows.

1. The address checks, the body and its limit, and the database, as for every route.
2. The cookie: one that this server signed, that has not run out, and whose answer has not passed already. Else `sign_in_expired`.
3. `RelyingParty::identify`, before the database is asked anything: the client data, its type, its challenge, no frame, and a user handle that is an account's id.
4. In one transaction at READ COMMITTED, waiting at most 5 seconds for a lock: find the passkey by its credential id and its account together, and lock its row.
5. Check the answer against the stored passkey, by section 7.2 of Web Authentication Level 3.
6. Decide whether every proof is given (`every_proof`).
7. Write the passkey's new counter and flag BS, end the browser's earlier session, start the new one, record `account.signed_in`, and commit.

Once its transaction has begun, a sign-in runs to its end in a task of its own, also when the browser goes away. The session's cookie is set after the commit.

**The checks of the answer** (`src/passkey.rs`, "Signing in"). The module's table maps each of the 25 steps of section 7.2 to the library or to the module. The module adds: `crossOrigin` must not be `true` and `topOrigin` must be absent, since the server's pages are never framed; a byte order mark in the client data is refused; the flag BE must be as stored, while BS may change, because synced passkeys are taken ([[first-account-decisions]]); a signature counter that does not rise is refused. A refusal is one word of `SignInRefused`, of twelve: `challenge`, `origin`, `relying_party`, `user_presence`, `user_verification`, `backup`, `signature`, `counter`, `user_handle`, `unknown`, `malformed`, `other`. No answer that a client crafts makes the server answer `internal`.

**One code for every failure of the passkey.** Whatever failed, the answer is `sign_in_refused`, so no answer tells whether a credential, an account or a user handle exists. The one other answer is `sign_in_expired` for an answer to another challenge, which the server knows from the browser's own state alone.

**The limit on wrong tries.** No count of wrong tries stands between a person and a sign-in. A passkey cannot be guessed, and a limit that refused an account's sign-ins would let anyone who learned its ids keep the only org admin out, which is what Q dropped the setup code's limit in a period for ([[setup-code-wrong-try-limit]]). What is bounded instead is what a caller who is not signed in can make the server hold, do and write:

| What | The bound |
| --- | --- |
| A request for options | No statement, one challenge and one HMAC; nothing is kept |
| An answer | Needs a cookie that this server signed; then at most one check of a signature and one transaction of a few statements |
| The audit log | A refused passkey of an account that the server knows is the flagged event `account.sign_in_refused`, at most 10 for one account in any 24 hours, counted from the audit log under the lock of the passkey's row. Beyond that, and for a refusal that names no known account, a log line only |

This proposes an answer to [[where-sign-in-wrong-tries-are-counted]], which stays open until Q accepts it.

**The browser's earlier session.** A sign-in ends the session whose cookie the browser sends, in the same transaction, whoever's it was. The new cookie replaces the old one, so the old session would otherwise live for up to 7 days with no browser that knows it.

**The emergency rule, until step D3.** `every_proof` is the one place that decides whether every proof of a sign-in has passed. Today the passkey is every proof, except for the account with the emergency mark while the setting `single_sign_on_works` is on. Such a sign-in is refused with `recovery_code_required` after its passkey passed, and records the flagged event `account.emergency_sign_in` in its own transaction. The counter is not written then. Phase 2 has no way to turn the setting on but the tests.

**The audit events.**

| Event | From | Target | Facts | Flagged |
| --- | --- | --- | --- | --- |
| `account.signed_in` | The person, through the API, in no role | The account | The ids `passkey` and `session`, and `ended_session` when one was ended; the flag `backed_up` | No |
| `account.sign_in_refused` | A visitor | The account | The id `passkey`; the word `reason` | Yes |
| `account.emergency_sign_in` | A visitor | The account | The id `passkey`; the word `reason`, `recovery_code_needed` | Always |
| `account.signed_out` | The person, in no role | The account | The id `session` | No |

No event holds a challenge, a credential, a signature, a token or a typed value. A refusal is one log line at `WARN`, `a sign-in was refused`, with the fields `reason` and `recorded`. The person acts in no role in these events, which answers [[a-person-acting-in-no-role]] for this step, as a proposal.

**Five new error codes** (`src/error.rs`): `sign_in_expired` (410), `sign_in_refused` (403), `sign_in_busy` (503), `recovery_code_required` (401) and `not_signed_in` (401). The server's list has 27 codes (was 22 until 2026-12-01). Each has its sentence in `app/wording.ts`.

**No migration.** The tables and rights of migration 1 were enough. `audit::count_on_within` is new: the count of one action on one target in a period, served by the index `audit_event_action_at`.

## Changes

Committed on the branch `sign-in-and-account-screen`: `b0a5634` (the first build, from the branch `agent-a21c8c9f6679efdeb`), the merges `f7b9104` and `e6238c5`, `369fdac` (the joining with step F3), `8f4f9a5` (the signed cookie), and `0aad729` (a sign-in whose options ended while it waited is refused).

| File | Change |
| --- | --- |
| `src/sign_in.rs` | New. The four functions of the routes, `Sealer`, `SignInCookie`, the transaction, `every_proof`, the events, and the bounds. In `8f4f9a5`: the signed cookie in place of the memory store. In `0aad729`: `Sealer::is_spent` in place of `is_used`, and `NotUsed::Ended` |
| `src/passkey.rs` | "Signing in": `start_sign_in`, `identify`, `finish_sign_in`, `SignIn`, `StoredPasskey`, `Proven`, `SignInRefused`, and the table of section 7.2. In `8f4f9a5`: `SignIn::written` and `read`, and `Ceremonies::keep_dropping_the_oldest` removed |
| `src/http.rs`, `src/http/sign_in.rs` | The four routes with their body limits, before the layers, inside the check of the address; the log line of a refused sign-in. The routes of setup and of the sign-in are two functions, to keep each stack frame below the gate's limit |
| `src/api.rs` | `NoFields`, `SignInOptions`, `SignInRequest`, `SignInAnswer`, `Me`, each with the derive line for TypeScript |
| `src/error.rs` | Five codes |
| `src/audit.rs` | The actions `account.signed_in`, `account.sign_in_refused` and `account.signed_out`; `count_on_within` |
| `src/cookie.rs` | In `8f4f9a5`: `set_value` and `find_value`, for a cookie that carries a signed value and no token |
| `src/session.rs`, `src/lib.rs` | The documentation of who calls what; the module `sign_in` |
| `tests/database/sign_in.rs` | New. 19 database tests |
| `tests/database/audit.rs`, `tests/http.rs` | The count on one target uses the index; the new routes without a database, and `POST` alone |
| `Cargo.toml` | `webauthn-rs` takes the features `conditional-ui` (`b0a5634`) and `danger-allow-state-serialisation` (`8f4f9a5`). `Cargo.lock` is unchanged |
| `app/api/generated/` | The five new types, and the new codes. In `0aad729`: the comment of `SignInOptions.ts` follows the Rust type's, which `8f4f9a5` had changed |
| `app/wording.ts`, `app/wording.test.ts` | A sentence for each new code, and a test of them. In `369fdac`: the sentence of `claimed_by_you` promises no sign-in again |

## Verification

- **The plan's check: tests for passkey sign-in, `GET /api/v1/me`, sign-out, session expiry and a limit on wrong tries, including a session that is ended on the server and then refused. Met, with the limit as built.** `the_first_org_admin_signs_out_signs_in_again_with_the_passkey_of_the_claim_and_the_server_says_who` covers the sign-in, `me` and the sign-out. `me_answers_a_session_until_12_hours_without_use_and_until_its_7_days_and_moves_its_last_use` covers the expiry. `a_session_ended_on_the_server_is_refused_at_once` is the named case. The limit is the bound on recorded refusals, not a count that refuses sign-ins: `refused_sign_ins_are_recorded_ten_a_day_for_an_account_and_never_keep_the_rightful_person_out`.
- **Beyond the check**, the 19 tests of `tests/database/sign_in.rs` prove:
  - on https the cookies of the sign-in have the `__Host-` prefix and are `Secure`;
  - every failed check of a known passkey is `sign_in_refused`, recorded, flagged, and signs nobody in;
  - an unknown credential, another account's handle, a deleted passkey and no handle are refused alike and recorded nowhere;
  - an answer without this server's options, or for other options, is `sign_in_expired`, and options work once for a passkey that passes;
  - a sign-in's answer sent to the claim, and a new passkey sent to the sign-in, are refused;
  - a real browser's `toJSON()`, with members the server does not use, is taken;
  - a new sign-in ends the browser's earlier session and leaves other browsers alone;
  - the count of recorded refusals looks back 24 hours to the edge, and counts one account;
  - a flood of requests for options takes nobody's options away, and asks nothing of the database;
  - two sign-ins at once with one passkey take their turns, and the stored counter never goes back;
  - a sign-in racing a sign-out of the same session ends it once and keeps the new one;
  - while single sign-on works, the passkey alone never signs the emergency account in;
  - each route keeps its body limit and the address checks, and a refused body uses no state;
  - before the claim, options are given and every answer is refused;
  - neither the log nor the audit log holds a challenge, a credential, a signature or a token.
- **The sealer's unit tests** in `src/sign_in.rs` prove that a sealed state opens only for the server that signed it; that a value that was changed, cut, made up or is too long does not open; that options that ran out do not open; and that the memory of passed answers has a bound that empties itself.
- **The software passkey** is `webauthn-authenticator-rs`, in memory, as for step D1.
- **The full gate before the signed-cookie change.** On 2026-12-01 the full gate (`./scripts/lint.sh`) passed on Q's Mac on the joined branch, at commit `369fdac`, as the coordinator relayed it: 285 app tests, and cargo tests of 173, 5, 3, 180, 24, 220, 29, 1, 4, 9, 33, 14, 1 and 3.
- **After the signed-cookie change**, at commit `8f4f9a5`, as the coordinator relayed it: the server crate's tests passed (183 unit tests, 24, 220 database tests, and the rest), and `nsh test app` passed with 304 tests.
- **Commit `0aad729`** came while this record was written. It adds assertions to the sealer's unit test of the bound. No result of a run on it was relayed for this record; the placeholders below are for the coordinator's results.
- **The full gate:** passed on Q's Mac on 2026-12-01, on `0aad729`, the last commit of code: 304 app tests, 18 in the step of the generated types, and cargo tests of 173, 5, 3, 183, 24, 220, 29, 1, 4, 9, 33, 14, 1 and 3 per file.
- **The Linux gate** (`./scripts/gate-in-linux.sh`): passed on 2026-12-01 on `0aad729`, in an `ubuntu:24.04` container on Linux for arm64, with the same counts as on the Mac. x86-64 is not proven.
- **The review of the signed-cookie change:** one cold review of the change, through the lens of what a client can send, on 2026-12-01. It found no way to forge, change or replay the cookie, no crafted input that gives `internal`, and nothing of the cookie in a log. It found one defect of low severity: in the last milliseconds of the options' life, a second answer that waited for the passkey's lock could pass after the first, because the memory of a used challenge ended with the options. Fixed in `0aad729` with a test: `Sealer::is_spent` reads the clock once for both, and `Sealer::use_once` refuses options that have ended. The fix itself was not reviewed again.
- **In a real browser, on a local install** (sign-out and sign-in through the API, after step 2 made the account): done on 2026-12-01, on `0aad729`, in the same browser session as step F3's check, by `fetch` calls from the page: `GET /api/v1/me` answered the first org admin; `POST /api/v1/sign-out` answered 204, and `GET /api/v1/me` then `not_signed_in`; `POST /api/v1/sign-in/options` answered 200, and no cookie was visible to the page's script; `navigator.credentials.get` with the options, read by `PublicKeyCredential.parseRequestOptionsFromJSON`, gave an answer that `POST /api/v1/sign-in` took with 200; the same answer sent again got `sign_in_expired`; `GET /api/v1/me` and `GET /api/v1/setup` (row 4) then answered as signed in. No passkey of a real device was used.
- **Not verified:** no passkey of a real device (Touch ID, a phone, a security key) has been used. No person has signed in through the app: its sign-in screen is step F4. x86-64 is not proven, as for A4 ([[install-proven-on-x86-64]]). CI is paused ([[ci-paused-on-github]]).

### How it was built and reviewed

One agent built D2 on 2026-11-30 in a git worktree of its own (the branch `agent-a21c8c9f6679efdeb`), while another built step F3 ([[account-screen]]). Both stopped before committing, with no wiki record. On 2026-12-01 Q asked for both to be finished and merged into main. A coordinating session committed each (`b0a5634`, `bb3798c`) and joined them on the branch `sign-in-and-account-screen`.

Two cold reviews read D2, one lens each. Their reports are not kept in the repository; the findings are as the coordinator relayed them on 2026-12-01.

| # | Review | Finding | What was done |
| --- | --- | --- | --- |
| 1 | Concurrency | No serious finding. Low: a sign-out that races a sign-in from another tab can clear the new session's cookie, when its answer comes last | Not changed. Stated in the module documentation of `src/sign_in.rs`: the server cannot tell which answer the browser handles last, and the session ends after 12 hours without use |
| 2 | Concurrency | Low: the limit of 10 recorded refusals is ordered by the passkey's lock but counted per account, which holds only while an account has one passkey | Not changed: true in phase 2. Stated in the module documentation, and open for the step that first gives an account a second passkey ([[refusals-counted-once-an-account-has-two-passkeys]]) |
| 3 | External boundaries | No bypass, no leak, no crafted 500. Medium: a steady flood of `POST /api/v1/sign-in/options`, about 14 to 200 requests a second, pushed real people's options out of the server's memory store of 4096, so nobody could sign in while it lasted; the shipped Caddy front has no rate limit | Q decided the signed cookie, of four options ([[sign-in-options-in-a-signed-cookie]]). Built in `8f4f9a5`. Whether the front should limit requests is open ([[request-limit-at-the-front]]) |

### Joined with step F3

The coordinating session joined the two branches (`f7b9104`, `e6238c5`, `369fdac`). Git merged them without a conflict. The gate then found two faults, both fixed in `369fdac`:

- A helper of the sign-in's tests, which claims an install, was over the gate's limit for a stack frame. It is split.
- Public documentation linked to the private function `every_proof`. The links are plain text now.

One choice was made at the joining. The builder of D2 had changed the sentence of `claimed_by_you` to tell the person to sign in, as the plan's note at D2 asked. The app's sign-in screen is step F4 and is not built, so the coordinator restored the sentence that promises no sign-in, with its test. F4 changes it ([[account-screen-choices]], choice 42).

## Deviations from the plan

- **No limit on wrong tries that refuses a sign-in.** The plan's step names "a limit on wrong tries". The build bounds what a visitor can make the server hold, do and write, and records at most 10 refusals for one account in 24 hours. Proposed ([[sign-in-choices]], choices 36 to 40).
- **The options' state is in a signed cookie**, by Q's decision of 2026-12-01. The plan's note at D2 said to use `passkey::Ceremonies` with a key of its own; the first build did, and the review's finding changed it.
- **A new sign-in ends the browser's earlier session.** Not in the plan.
- **The emergency rule's refusal is built here**, before step D3: `recovery_code_required`, with its flagged event. The plan put the rule in D3. D3 builds the recovery code and extends `every_proof`.
- **One code for every failure of the passkey**, and five new codes in all.
- **The sentence of `claimed_by_you` is unchanged.** The plan's note at D2 said to change it with this step; it waits for F4.
- **No migration**, and a new function of the audit module, `count_on_within`.
- **Whether the pool logs SQL at `debug`** was a note at D2. This step did not decide it; nothing changed.

## Follow-ups

- Q reviews [[sign-in-choices]] before the phase ends.
- New open questions from this step: [[request-limit-at-the-front]] and [[refusals-counted-once-an-account-has-two-passkeys]].
- The plan holds notes for D3, D4, F4 and G1 that this step shapes.
- Done: the four placeholders are filled; "Verification" holds the gates' results. Checked on 2026-12-02 by the sweep ([[phase-2-leftovers]]). The line read, until then: "The coordinator fills the four placeholders above."
- Owed: a run on an x86-64 machine ([[install-proven-on-x86-64]]).
