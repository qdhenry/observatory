---
title: "Where setup stands, and the session module"
type: work-item
project: observatory
status: done
plan: "[[install-and-claim]]"
owner: Q
started: 2026-11-29
finished: 2026-11-29
refs:
  - 099cbaa
  - bde6bf8
  - 65b9a9e
  - 51bb3a2
  - crates/observatory-server/src/setup/state.rs
  - crates/observatory-server/src/session.rs
  - crates/observatory-server/src/cookie.rs
  - crates/observatory-server/src/setup/ticket.rs
  - crates/observatory-server/src/setup.rs
  - crates/observatory-server/src/api.rs
  - crates/observatory-server/src/http.rs
  - crates/observatory-server/src/http/setup.rs
  - crates/observatory-server/src/db.rs
  - crates/observatory-server/src/lib.rs
  - crates/observatory-server/migrations/0005_session_use_moves_forward.sql
  - crates/observatory-server/tests/database/resume.rs
  - crates/observatory-server/tests/database/claim.rs
  - crates/observatory-server/tests/database/rights.rs
  - app/api/setupState.ts
  - app/api/generated/SetupState.ts
  - app/api/generated/setupStateRows.ts
  - app/setup/SetupApp.tsx
  - app/setup/screens.tsx
  - app/wording.ts
  - scripts/test-install.sh
created: 2026-11-29
updated: 2026-11-29
sources:
  - crates/observatory-server/src/setup/state.rs
  - crates/observatory-server/src/session.rs
  - crates/observatory-server/src/cookie.rs
  - crates/observatory-server/src/setup/ticket.rs
  - crates/observatory-server/src/api.rs
  - crates/observatory-server/src/http/setup.rs
  - crates/observatory-server/migrations/0005_session_use_moves_forward.sql
  - crates/observatory-server/tests/database/resume.rs
  - app/api/setupState.ts
  - app/api/generated/SetupState.ts
  - app/api/generated/setupStateRows.ts
  - app/setup/SetupApp.tsx
  - app/wording.ts
  - scripts/test-install.sh
  - git log main..51bb3a2
related:
  - "[[setup-code-screen]]"
  - "[[first-account-with-a-passkey]]"
  - "[[install-and-claim]]"
  - "[[setup-state-choices]]"
  - "[[observatory-server]]"
  - "[[database]]"
  - "[[app]]"
  - "[[company-name-before-sign-in]]"
  - "[[images-and-start]]"
  - "[[images-and-start-choices]]"
  - "[[setup-codes-and-claim]]"
  - "[[claim-choices]]"
  - "[[app-shell]]"
  - "[[app-shell-choices]]"
  - "[[claim-tickets-are-never-removed]]"
  - "[[how-a-server-says-setup-is-finished]]"
  - "[[reading-the-setup-state-is-no-use-of-the-session]]"
  - "[[local-trial-cookies-shared-across-ports]]"
  - "[[back-end-gate]]"
  - "[[ci-paused-on-github]]"
  - "[[sign-in-and-out]]"
  - "[[emergency-rule]]"
  - "[[what-comes-after]]"
tags:
  - server
  - app
  - setup
  - sessions
  - phase-2
---

## What was done

A browser can ask the server where setup stands, and the app lands on the screen the answer names. The server also gained a module that starts, reads, uses and ends sessions, which steps D1 to D4 will call. This carries out step E1 of the [[install-and-claim|phase 2 plan]]. The server is described in [[observatory-server]], migration 5 in [[database]], and the app in [[app]]. The design choices are proposed in [[setup-state-choices]]. Q's decision of 2026-11-29 that a visitor who is not signed in does not see the company's name is a fact here, not a proposal ([[company-name-before-sign-in]]).

**The route `GET /api/v1/setup`** (`src/setup/state.rs`, `src/http/setup.rs`, `src/api.rs`).

| Part | What was built |
| --- | --- |
| The answer | Five fields: `claimed`, `claim_ticket`, `signed_in`, `organisation_name`, `next_step`. The app's proposal of F1 matched it field for field |
| The four rows | Not claimed, no ticket; not claimed, a valid ticket; claimed, not signed in; claimed, signed in. A Rust test writes their JSON into `app/api/generated/setupStateRows.ts`, which the gate keeps current, and the app's tests read each row back |
| One moment's truth | One SQL statement reads `setup_code`, `organisation`, `claim_ticket`, `session` and `setup_step`. A claim that commits while it runs is in the answer wholly or not at all |
| The company's name | Only for a signed-in browser, by Q's decision. The statement itself gives `null` to every other browser, and the app shows the name only when the answer says signed in |
| `next_step` | For a signed-in browser, the first step of `Step::ALL` (`setup_code`, `account`) that `setup_step` does not mark done; `null` when none is open, and for every browser that is not signed in |
| What it reads | The claim ticket's cookie and the session's cookie. A missing cookie matches no row |
| What it changes | Nothing. Reading the state is not a use of the session, so it does not keep a session alive |
| Headers | `cache-control: no-store`. No cookie is set. The request must name the public address in `Host`, as every route of the API does |
| Error codes | None new |

**The module `session`** (`src/session.rs`). A session's token is 32 random bytes, sent as 43 characters of URL-safe base64; the table keeps only its SHA-256 digest. The cookie is `__Host-observatory-session` on https and `observatory-session` on http, with `Max-Age` (604,800 seconds when the session starts, not written again at a use), `Path=/`, `HttpOnly`, `SameSite=Strict`, and `Secure` on https only. The functions are `start`, `find_live`, `use_live`, `end`, `end_all_of`, and `SessionCookie::set` and `clear`. No route creates a session yet: the route of the setup state only reads the cookie.

**The module `cookie`** (`src/cookie.rs`). The claim ticket and the session share one form of token and one set of cookie attributes; only the names differ. Cookies are read from the bytes of each `cookie` header, so a byte that is not ASCII in another site's cookie hides neither of the server's cookies.

**Migration 5** (`migrations/0005_session_use_moves_forward.sql`). A use of a session writes the later of `last_used_at` and `now()`, so a transaction that began earlier never moves the last use back. It grants nothing, and the list of rights stays at 55 lines.

**The app** (`app/api/setupState.ts`, `app/setup/`, `app/wording.ts`). It imports the generated `SetupState`. A signed-in browser with no open step lands on the vault page, because no server of phase 2 can say that setup is finished. A signed-in answer whose next step is `setup_code` or `account`, which cannot happen, shows a problem with the request's id and "Try again". The "finished" screen and its words are gone.

## Changes

Committed on the branch `integrate-b3-e1`: `099cbaa` (the first build), `bde6bf8` (the review's fixes), the merge `65b9a9e`, and `51bb3a2` (the joining with step B3).

| File | Change |
| --- | --- |
| `src/setup/state.rs` | New. `Step`, `Step::ALL`, the one statement `STATE`, and `of_a_browser` |
| `src/session.rs` | New. The token, `SessionCookie`, `start`, `find_live`, `use_live`, `end`, `end_all_of`; a table of which step calls what |
| `src/cookie.rs` | New, private. The shared `Secret`, `set`, `clear` and `find`; the limits of the local trial |
| `src/setup/ticket.rs` | The token wraps `cookie::Secret`; `token_in` uses `cookie::find`; new `ClaimCookie::clear` for D1; the condition of a valid ticket is a macro that the state's statement shares; no equality on the token |
| `src/setup.rs` | The condition "claimed" is a macro that the state's statement shares |
| `src/api.rs` | The type `SetupState` with its derive line for TypeScript, the constructors of the four rows, and the test that writes `setupStateRows.ts` |
| `src/http.rs`, `src/http/setup.rs` | The route, before the layers, inside the check of the address |
| `src/db.rs`, `src/lib.rs` | Five migrations; the modules `session` and `cookie` |
| `migrations/0005_session_use_moves_forward.sql` | New. Replaces the function of the trigger `session_use` in place |
| `tests/database/resume.rs` | New. 21 database tests |
| `tests/database/claim.rs`, `audit.rs`, `setup.rs`, `rights.rs`, `main.rs` | Shared helpers; digests compared in place of tokens; the versions the application reads are `[1, 2, 3, 4, 5]` |
| `app/api/setupState.ts`, `setupState.test.ts` | The generated type; `CLAIM_STEPS`, `STEP_AFTER_THE_SERVERS`, `organisationFor`; tests of the four rows |
| `app/api/generated/SetupState.ts`, `setupStateRows.ts` | New, generated |
| `app/setup/SetupApp.tsx`, `SetupApp.test.tsx`, `SetupShell.tsx`, `screens.tsx` | The vault page for no open step, the problem for impossible first steps, the name only when signed in; the "finished" screen removed |
| `app/wording.ts`, `wording.test.ts` | `problems.firstStepsMissing` added; `screens.finished` removed |
| `scripts/test-install.sh` | In `51bb3a2`: asserts the first row on a fresh install, and, after the printed code is sent, the second row to the browser that holds the ticket's cookie and the first row to another |

## Verification

- **The plan's check: one test per row of the landing table on the server. Met.** `tests/database/resume.rs` has one test for each row: `row_1_before_the_claim_a_browser_without_a_ticket_lands_on_step_1`, `row_2_before_the_claim_a_browser_with_a_valid_ticket_lands_on_step_2`, `row_3_after_the_claim_a_browser_that_is_not_signed_in_lands_on_the_sign_in`, `row_4_a_signed_in_browser_lands_on_the_next_open_step_and_gets_the_company_s_name`. Each checks the JSON, `cache-control: no-store` and that no cookie is set.
- **Beyond the check**, the same file proves:
  - The next step is the first of the database's steps that is not done.
  - A ticket that expired, or whose code expired, was replaced, cancelled or used, is no ticket.
  - A session past its 7 days, idle for 12 hours, or deleted, is no sign-in; the server's condition ends a session exactly where the trigger does, to the microsecond.
  - Reading the state is no use of the session, and `use_live` is.
  - A malformed or foreign cookie is neither a ticket nor a session; on https only the cookies with the `__Host-` prefix count; a byte that is not ASCII in another cookie, in UTF-8 or Latin-1, before or after, hides neither.
  - Neither a visitor nor a browser with only a claim ticket gets the company's name.
  - A claim that commits while the state is read is in the answer wholly or not at all.
  - A use never moves the last use back (migration 5), and a use holds the session's row until its transaction ends.
  - A sign-out ends one session, and a reset every session of the account.
  - Neither the log nor the audit log holds a session token.
- **The app** proves each of the server's four rows, read from `setupStateRows.ts`, lands on its screen; the bar names no company for a signed-out answer that carries a name; `next_step: null` lands on the vault page; `setup_code` or `account` shows the problem.
- **Counts on the E1 branch, as the coordinator relayed them:** 173 database tests, 133 unit tests of the server, 100 app tests (was 152, 115 and 93 after steps C and F1).
- **The full gate on the joined branch passed on 2026-11-29**, on Q's Mac (`./scripts/lint.sh`) and, through `./scripts/gate-in-linux.sh`, in an `ubuntu:24.04` container on Linux for arm64, with the same counts on both: 613 cargo tests, 9 in the step of the generated types, 100 app tests and 215 self-tests of the scripts. Git merged steps E1 and B3 without a conflict, and the gate passed on the merged tree unchanged on the Mac. The Linux run found two faults of step B3's code, not of E1's, both fixed on the branch ([[images-and-start]]).
- **In a real install and a browser**, on the joined branch (with step B3, [[images-and-start]]): a fresh local install landed on "Enter your setup code", and after the printed code was sent, on "Create your account". `scripts/test-install.sh` asserts the same rows through the front.
- **x86-64 is not proven**, as for A4. CI is paused ([[ci-paused-on-github]]).

### How it was built and reviewed

One agent built E1 in a git worktree of its own, while another built step B3 ([[images-and-start]]). A third agent reviewed E1 on its own. The review's report is not kept in the repository; its two defects are as the coordinator relayed them on 2026-11-29. The builder fixed them in `bde6bf8`:

| # | Defect | Fix |
| --- | --- | --- |
| 1 | One byte that is not ASCII in any cookie of the browser hid both of the server's cookies: the header was read as text, which fails on such a byte. The claim ticket had the same fault since step C2 | Cookies are read from the bytes of each header; a value is used only if it is ASCII. Fixed for both cookies |
| 2 | The route read its facts one after another, so a claim that committed between two reads gave an answer that was never true | One statement reads every fact |

The same commit also:

- added migration 5, so that a use never moves a session's last use back;
- added `end`, `end_all_of` and the clearing cookie for both cookies;
- documented which step calls what, that a use holds the session's row, and the limits of the local trial;
- removed equality from the secret types (`cookie::Secret`, `session::Token`, `setup::ticket::Token`);
- made the app show the impossible first steps of a signed-in answer as a problem, and read the four rows that the Rust test writes.

### Joined with step B3

A fifth agent joined the two branches and proved the result end to end ([[images-and-start]]). For E1 it added to `scripts/test-install.sh` the assertions of the first and second rows around a real code sent to `POST /api/v1/setup/claim`.

## Deviations from the plan

- **Migration 5.** Not in the plan. The review's work found that the trigger of migration 1 could move a session's last use back.
- **The module `session` came here, ahead of step D.** The plan's E1 asked only for the route. The route needs to know whether a browser is signed in, so `find_live` came with it; `start`, `use_live`, `end` and `end_all_of` came with it so that one module holds the rule that the trigger keeps. No route calls them yet.
- **The module `cookie`, shared by the claim ticket and the session.** Not in the plan. It fixed the claim ticket's fault of step C2 too.
- **Reading the state is no use of the session.** The plan left it open. Recorded as a proposed choice, and as a question for Q ([[reading-the-setup-state-is-no-use-of-the-session]]).
- **`next_step` is `null` when no step this server knows is open.** The plan's table said "the next open step"; in phase 2 none is open after the claim. The app shows the vault page, and the "finished" screen of F1 is gone ([[how-a-server-says-setup-is-finished]]).
- **The company's name only for a signed-in browser**, by Q's decision of 2026-11-29 ([[company-name-before-sign-in]]).
- **A problem for impossible first steps.** Not in the plan's table.
- **The rows as a generated file.** Not in the plan. The app's tests read the server's own JSON.

## Follow-ups

- Q reviews [[setup-state-choices]] before step D.
- New open questions from this step: [[how-a-server-says-setup-is-finished]], [[reading-the-setup-state-is-no-use-of-the-session]], [[local-trial-cookies-shared-across-ports]].
- The plan holds notes for D1, D2, D3, D4, F5 and G1 that this step shapes.
- Owed: the first run on GitHub's x86-64 runner after CI returns ([[ci-paused-on-github]]).
- [[claim-tickets-are-never-removed]] is unchanged: the route reads tickets and removes none.
