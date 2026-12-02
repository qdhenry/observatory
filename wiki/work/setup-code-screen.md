---
title: "Step 1 of setup: the setup code screen"
type: work-item
project: observatory
status: done
plan: "[[install-and-claim]]"
owner: Q
started: 2026-11-30
finished: 2026-11-30
refs:
  - 9839622
  - b381fbe
  - 57f2ec9
  - a502764
  - app/setup/SetupCodeScreen.tsx
  - app/setup/SetupCodeScreen.test.tsx
  - app/setup/SetupApp.tsx
  - app/setup/SetupShell.tsx
  - app/setup/screens.tsx
  - app/ui/TextField.tsx
  - app/ui/Sentence.tsx
  - app/ui/Button.tsx
  - app/ui/ProblemMessage.tsx
  - app/ui/StatusLine.tsx
  - app/ui/attention.ts
  - app/api/claim.ts
  - app/api/claim.test.ts
  - app/api/setup-code-reading.json
  - app/wording.ts
  - app/wording.test.ts
  - app/theme.json
  - app/config.test.ts
  - crates/observatory-server/src/setup/code.rs
  - crates/observatory-server/src/api.rs
  - scripts/gate-in-linux.sh
created: 2026-11-30
updated: 2026-11-30
sources:
  - app/setup/SetupCodeScreen.tsx
  - app/setup/SetupCodeScreen.test.tsx
  - app/setup/SetupApp.tsx
  - app/setup/screens.tsx
  - app/ui/TextField.tsx
  - app/ui/Sentence.tsx
  - app/ui/Button.tsx
  - app/ui/ProblemMessage.tsx
  - app/ui/StatusLine.tsx
  - app/api/claim.ts
  - app/api/setup-code-reading.json
  - app/wording.ts
  - app/wording.test.ts
  - app/theme.json
  - crates/observatory-server/src/setup/code.rs
  - scripts/gate-in-linux.sh
  - git log main..a502764
related:
  - "[[install-and-claim]]"
  - "[[setup-code-screen-choices]]"
  - "[[first-account-with-a-passkey]]"
  - "[[first-account-choices]]"
  - "[[first-account-decisions]]"
  - "[[app]]"
  - "[[observatory-server]]"
  - "[[back-end-gate]]"
  - "[[app-shell]]"
  - "[[app-shell-choices]]"
  - "[[setup-codes-and-claim]]"
  - "[[claim-choices]]"
  - "[[setup-code-wrong-try-limit]]"
  - "[[setup-state]]"
  - "[[what-to-report-to-nsh]]"
  - "[[text-spacing-in-nsh]]"
  - "[[licences-of-the-nsh-runtime]]"
  - "[[install-proven-on-x86-64]]"
  - "[[ci-paused-on-github]]"
  - "[[account-screen]]"
  - "[[sign-in-screen]]"
  - "[[what-comes-after]]"
  - "[[browser-test-of-the-install]]"
tags:
  - app
  - setup
  - accessibility
  - phase-2
---

## What was done

Step 1 of setup has its form. The placeholder of step F1 became the heading, one line, one labelled field and one button, as screen 18 of the prototype lays them out. A person types or pastes the setup code, and a right code opens step 2. This carries out step F2 of the [[install-and-claim|phase 2 plan]]. The app is described in [[app]]. The builder's design choices are proposed in [[setup-code-screen-choices]].

**The screen** (`app/setup/SetupCodeScreen.tsx`).

| Part | What was built |
| --- | --- |
| The heading and line | "Enter your setup code"; "Step 1 of 10. The install printed it on the server. It works for 24 hours, until the first account is made." The step's number comes from the app's one list of ten steps |
| The field | Labelled "Setup code", with a hint of what the code looks like. It takes what a person types or pastes as it is: it formats nothing, forces no capitals and is not split into boxes. It shows the code in DM Mono |
| The button | "Continue". The return key sends too. One try runs at a time |
| While the server checks | The button reads "Checking…" and is busy; a line beside it says "Checking the setup code…"; the field is read-only, so the answer is about what was sent; no earlier error or problem stays on screen |
| No step list | The prototype's list of setup's steps is not shown: the server reports no state of a step, and a list would show eight steps that no server of this phase can do |

**What each answer does.**

| The answer | Shown | The focus |
| --- | --- | --- |
| Right | The field is emptied; the app asks the server again where setup stands and opens step 2 | Step 2's heading |
| `setup_code_malformed`, `setup_code_wrong`, `setup_code_expired`; an empty field; a text longer than the server reads; the same wrong code again | The error, above the field, which is marked invalid; the field keeps what was typed | The field, with its text selected |
| `already_claimed` | The field is emptied; the sign-in, with a boxed note that says why the person is there | The sign-in's heading |
| Any other: `busy`, `not_ready`, `internal`, `timeout`, `wrong_host`, `wrong_origin`, `bad_request`, no answer, an answer that cannot be read, a code the app does not know | A problem under the field; the field keeps the code | The button, which the problem describes |

- **Read once.** A screen reader reads each sentence once: by the focus coming to what the sentence describes, or, where the focus is there already, by an announcement. In a browser a click on the button leaves the focus in the field, so a field's error after a click is announced. The last announcement is emptied when it no longer holds.
- **"Try again" only where it can help.** After a problem the button reads "Try again" for `busy`, `not_ready`, `internal`, `timeout`, no answer and an unreadable answer. For an address, a request or a code that trying again cannot mend, it keeps "Continue".
- **A wrong code is not sent again unchanged.** After `setup_code_wrong`, the same code as the server would read it is not sent, and the field says so; no try is spent. Only the server's "wrong" arms this check.
- **A code with a U** gets a sentence of its own: no code has the letter U, and the server reads it as no other symbol.
- **A ticket the browser did not keep.** The server took the code, but the browser then holds no ticket: a problem says to allow cookies and type the code again.
- **The code goes nowhere but the body of one request**: not into the page's address, its storage or a log.

**What the app sends** (`app/api/claim.ts`). `prepareCode` folds the text with NFKC and drops white space and the characters that show no letter. It refuses only an empty text and one longer than 64 characters once those are dropped. The server judges every other form. `codeReading` gives the code as the server would read it, for the check of a code sent again.

**New pieces for later forms** (`app/ui/`).

| Piece | What it is |
| --- | --- |
| `TextField.tsx` | A labelled field for steps F2 to F4: above it the label, the error when there is one, and the hint. Its name is the label; its description is the error, then the hint; an error marks it invalid. It takes `readonly`, `masked`, `maxLength`, `keyboardType` and `code` |
| `Sentence.tsx` | A sentence of the wording file whose command, between backticks, is shown in DM Mono without the backticks. `plain` gives it without them, for what is read out |
| `Button.tsx` | `PrimaryButton` takes a node reference and a hint. Pressed, it takes the new token `primary-pressed` |
| `ProblemMessage.tsx` | The sentence is an alert unless the screen says otherwise; the request's id stands outside the alert |
| `StatusLine.tsx` | A boxed form, for the sign-in's note |

**The new theme token** (`app/theme.json`). `primary-pressed` is `#1e40af` in the light theme and `#1d4ed8` in the dark. Against the button's white text it measures 8.72:1 and 6.70:1, by the fix commit's message; `app/config.test.ts` measures each fill in both themes.

**The wording** (`app/wording.ts`, `app/wording.test.ts`). The tests hold every sentence a person reads to these rules: each failure names its fix with an action word; one thing has one word; whole, short sentences without jargon; the form's labels short; what it says while it waits ends in an ellipsis; a sentence about the code names "Continue", a problem's names "Try again"; a command to type stands between backticks, in pairs, and is `observatory` and a subcommand.

## Changes

Committed on the branch `integrate-d1-f2`: `9839622` (the first build), `b381fbe` (the review's fixes), the merge `57f2ec9`, and `a502764` (the joining with step D1).

| File | Change |
| --- | --- |
| `app/setup/SetupCodeScreen.tsx`, `SetupCodeScreen.test.tsx` | New. The form, and its tests |
| `app/setup/SetupApp.tsx`, `SetupApp.test.tsx` | Step 1 asks where setup stands after a right code or `already_claimed`, before any other ask; the sign-in's note |
| `app/setup/screens.tsx`, `SetupShell.tsx` | Step 1's placeholder removed; the sign-in takes a note; why no step list is shown |
| `app/ui/TextField.tsx`, `Sentence.tsx` | New |
| `app/ui/Button.tsx`, `ProblemMessage.tsx`, `StatusLine.tsx`, `attention.ts` | As in the table above |
| `app/api/claim.ts`, `claim.test.ts` | `prepareCode`, `codeReading`, `LONGEST_TYPED`, and their tests |
| `app/api/setup-code-reading.json` | New in `a502764`. The reading's characters and 51 cases |
| `app/wording.ts`, `wording.test.ts` | The form's words, truer sentences for the code's answers, step numbers from one list, and the rules |
| `app/theme.json`, `app/config.test.ts` | `primary-pressed` in both themes, and its contrast |
| `crates/observatory-server/src/setup/code.rs` | In `a502764`: the server reads a typed code as widely as the app cleans it |
| `crates/observatory-server/src/api.rs`, `app/api/generated/ClaimRequest.ts` | The doc of `ClaimRequest.code` |
| `scripts/gate-in-linux.sh` | In `a502764`: works from a git worktree |
| `scripts/tests/test_check_generated_types.py` | In `a502764`: a test that asks git what a run changed fails when git fails |

## Verification

- **The plan's check: tests for the right code, a wrong one, an expired one, too many tries and an install already claimed; each error is announced and takes the focus. Met, with `busy` in place of "too many tries".** Q dropped the limit in a period on 2026-11-29, so no answer means "too many tries" ([[setup-code-wrong-try-limit]]); a code cancelled after 30 wrong tries answers `setup_code_expired`, which the test of the expired code covers. `app/setup/SetupCodeScreen.test.tsx` tests the right code, a wrong one, a malformed one, one with a U, an expired one, `busy` and an install claimed already. Each error about the code takes the focus to the field; each other problem takes it to the button; each is read once.
- **Beyond the check**, the same file tests every other answer of the table above, the forms of a code the server takes, the return key, a double press, the field while the server checks, what the field keeps, that the code is in one request's body and nowhere else, and the layout at 390 points wide. A test whose name begins "(headless only)" needs what only `nsh test app` has, and proves nothing under `--target web`.
- **Checked in Chrome by the review**, as the test file records, because no test reads them: the field's `aria-invalid`; the selection of the field's text; that a click on the button leaves the focus in the field; the button's hint; and what stays in the page's memory, which only a heap snapshot shows.
- **The shared reading.** The server's tests check `SetupCode::read` against every case of `app/api/setup-code-reading.json` and every code point against its lists; the app's tests check `prepareCode` and `codeReading` against the same file, every code point, and random texts.
- **Counts:** the first build had 62 new tests, and 162 app tests passed headless and with `--target web`, by its commit message. On the joined branch, as the coordinator relayed it, the full gate passed on Q's Mac and in the Linux container for arm64 with 179 app tests (was 100 after steps B3 and E1); [[first-account-with-a-passkey]] has the other counts.
- **The final gate, after the four small fixes of 2026-11-30**, as the coordinator relayed it: the full gate (`./scripts/lint.sh`) passed on Q's Mac and, through `./scripts/gate-in-linux.sh`, in an `ubuntu:24.04` container on Linux for arm64: 665 cargo tests, 13 in the step of the generated types, 179 app tests and 239 self-tests of the scripts (41 of the suppression check, 52 of the licence check, 23 of the licence texts' check, 20 of `html_to_text.py`, 13 of `merge_images.py`, 16 of `fetch_image.py`, 5 of the shell scripts, 25 of the generated types' check, 44 of the database script). x86-64 is not proven.
- **In a real local install**, on Q's Mac, as the coordinator relayed it: the screen took the printed code typed in small letters with a space, and opened step 2.
- **x86-64 is not proven**, as for A4 ([[install-proven-on-x86-64]]). CI is paused ([[ci-paused-on-github]]).

### How it was built and reviewed

One agent built F2 in a git worktree of its own, while another built step D1 ([[first-account-with-a-passkey]]). A third reviewed F2 in a real browser. Its report is not kept in the repository; the defects are as the coordinator relayed them on 2026-11-30, who counted eight. The builder fixed them in `b381fbe`.

| # | Defect | Fix |
| --- | --- | --- |
| 1 | The field stayed editable while a code was checked, so the answer could be about a code no longer shown | The field is read-only while the server checks |
| 2 | The typed code stayed in the page's memory through NSH after the screen went | The field is emptied once the server takes the code or says the install is claimed, before the screen goes |
| 3 | The check of a code sent again unchanged compared the text | It compares the code as the server would read it (`codeReading`) |
| 4 | A problem was read out twice | A problem is no alert: the button carries it as its hint and takes the focus, or it is announced where the focus is already. The request's id stands outside the alert |
| 5 | Three sentences were untrue | No promise about the tries left; the expired code's sentence covers "none made"; the sign-in's note and `already_claimed` say what to do when the account is not the reader's |
| 6 | The pressed button's fill measured 4.44:1 against its white text in the light theme, under WCAG 2.2's 4.5:1 | The token `primary-pressed` |
| 7 | Tests passed for the wrong reason | Tests describe the keyboard and the pointer paths, and name those that run headless only |

The same commit also: made `prepareCode` drop the default-ignorable code points, with a test of every code point; put the error before the hint in what is read; gave `TextField` `readonly`, `masked`, `maxLength` and `keyboardType`; added the sentence for a U; and set commands apart in DM Mono.

### Joined with step D1

A further agent joined the two branches. Git merged them without a conflict, and the gate passed. In `a502764`:

- **One reading of a typed code.** The server reads a typed setup code at least as widely as the app cleans it: it takes the wide forms of ASCII (U+FF01 to U+FF5E) as ASCII; drops Unicode's white space, format characters and default-ignorable code points wherever they stand, and does not count them towards the 64 characters; and treats the small and vertical dashes as dashes. It does not apply the whole of NFKC, as the app does; the module documentation of `src/setup/code.rs` says why. Both sides test against `app/api/setup-code-reading.json`, and the app's copy of the server's rule is gone.
- D1's nine sentences follow this step's wording rules ([[first-account-with-a-passkey]]).
- `scripts/gate-in-linux.sh` works from a git worktree ([[back-end-gate]]).

End to end, in a real local install in a browser, the screen took the printed code typed in small letters with a space ([[first-account-with-a-passkey]] has the rest of the run).

### The four small fixes of 2026-11-30

Before the final gate, four small faults of the joined branch were fixed in the working tree. [[first-account-with-a-passkey]] has the table. Two touch this step's words:

- The host tool prints that a setup code "works until the first account is made, and at most until <time> UTC" (was "works once, until <time> UTC" until 2026-11-30), as step 1's line says it.
- After the claim, the host tool's and the server's sentences no longer send a person to a sign-in that is not built, as this step's sign-in note does not.

The other two are a table of `deploy/about.toml` for a crate that only tests use, now gone, and the test database script, which ages leftover containers on Docker's clock ([[back-end-gate]]).

## Deviations from the plan

- **`busy` in place of "too many tries"** in the check, as the C1 note in the plan foresaw.
- **No step list.** The prototype shows one; the server reports no state of a step yet.
- **"Try again" only where trying again can help.** The plan did not say; the prototype shows no failure.
- **A wrong code is not sent again unchanged.** Not in the plan.
- **One reading of a typed code, defined in one shared file.** Not in the plan. Until 2026-11-30 the server dropped only spaces, tabs, no-break spaces and dashes; the app now drops more, so the server was widened to match ([[observatory-server]]).
- **The new token `primary-pressed`.** Not in the prototype.

## Follow-ups

- Q reviews [[setup-code-screen-choices]] before the phase ends.
- New open question: [[what-to-report-to-nsh]], which gathers the gaps of NSH this step met with the two recorded before.
- Step F3 builds its fields from `TextField` and follows the same wording rules; the plan's note at F3 has the rest.
- Owed: a run on an x86-64 machine ([[install-proven-on-x86-64]]).
