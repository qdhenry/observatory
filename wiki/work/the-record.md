---
title: "The record of phase 2: the install guide, the checked component pages, the outcome and the open points"
type: work-item
project: observatory
status: done
plan: "[[install-and-claim]]"
owner:
started: 2026-12-02
finished: 2026-12-02
refs:
  - wiki/docs/install-guide.md
  - wiki/docs/phase-2-open-points.md
  - wiki/docs/spec-changes-after-phase-2.md
  - docs/proposals/spec-changes-after-phase-2/README.md
  - wiki/work/passkey-trial-through-nsh.md
  - branch the-record
created: 2026-12-02
updated: 2026-12-02
sources:
  - wiki/plans/install-and-claim.md
  - crates/observatory-server/src/
  - crates/observatory-cli/src/
  - app/
  - deploy/
  - scripts/
related:
  - "[[intent-first-release]]"
  - "[[install-and-claim]]"
  - "[[onboarding-flow]]"
  - "[[install-guide]]"
  - "[[phase-2-open-points]]"
  - "[[spec-changes-after-phase-2]]"
  - "[[passkey-trial-through-nsh]]"
  - "[[observatory-server]]"
  - "[[observatory-cli]]"
  - "[[app]]"
  - "[[database]]"
  - "[[deploy]]"
  - "[[back-end-gate]]"
tags:
  - first-release
  - docs
---

## What was done

Step G2 of [[install-and-claim]], "The record", on 2026-12-02. It changed no code.

- **An install guide**, [[install-guide]]: for the person who installs Observatory and for the first org admin. Written from the code as it is, each part naming what it was checked against, with a section "What is not proven yet".
- **Six component pages checked line by line against the code** and corrected: [[observatory-server]], [[observatory-cli]], [[app]], [[database]], [[deploy]] and [[back-end-gate]]. The corrections are listed below.
- **The plan's Outcome**, and G2 ticked. [[onboarding-flow]] records phase 2 as built except for steps B4 and B5, and is not ticked.
- **The spec's changes as a proposal**, `docs/proposals/spec-changes-after-phase-2/README.md`, with the pointer [[spec-changes-after-phase-2]]. The live spec is not in this repository, so this step could not change it.
- **A page for Q**, [[phase-2-open-points]]: everything that waits for a person.
- **A work item for step A2**, [[passkey-trial-through-nsh]], which had none.
- `CLAUDE.md`, `README.md`, `_index.md` and `_log.md` brought to the end of phase 2.

## Changes

Created: `wiki/docs/install-guide.md`, `wiki/docs/phase-2-open-points.md`, `wiki/docs/spec-changes-after-phase-2.md`, `wiki/work/passkey-trial-through-nsh.md`, `wiki/work/the-record.md`, `docs/proposals/spec-changes-after-phase-2/README.md`.

Changed: `wiki/plans/install-and-claim.md`, `wiki/plans/onboarding-flow.md`, the six component pages, `wiki/docs/intent-first-release.md`, `wiki/docs/functional-spec.md`, `wiki/docs/design-sources.md`, `wiki/_index.md`, `wiki/_log.md`, `CLAUDE.md`, `README.md`, and the `related` lists of the pages that the new pages link. Nothing was committed: the work is on the branch `the-record`, in the working tree.

### Corrections: where a wiki page disagreed with the code

In each case the code is right, the page is corrected, and the old value is kept beside the new as "was … until 2026-12-02".

| Page | It said | The code says |
| --- | --- | --- |
| [[observatory-server]] | `tests/web_app.rs` has 16 tests | 14, and 3 unit tests in `src/http/site.rs` |
| [[observatory-server]] | The module `audit` has `record` "and three that read" | Six functions read (`src/audit.rs`) |
| [[observatory-server]] | Standard output and exit status 1 without the probes | A probe prints one line, and can end with status 1 (`src/cli.rs:58-63`) |
| [[observatory-server]] | `not_signed_in` last in the table of error codes | `ERRORS` has it before the three reset codes (`src/error.rs:234`) |
| [[observatory-cli]] | A claimed install ends with "…and that admin's passkey is the only way in." | "…and observatory reset-admin makes a code for a new passkey if that admin has lost theirs." (`src/start.rs:107`) |
| [[observatory-cli]] | The question about earlier data comes "after the checks" | Between the check of the project and the check of the ports (`src/install.rs:181-185`) |
| [[observatory-cli]] | "Before step 6, Ctrl-C ends the tool at once, with nothing written" | That holds before step 5 only: the watch starts after the files are written (`src/start.rs:506`) |
| [[observatory-cli]] | `tests/binary.rs` has 5 tests | 4 |
| [[observatory-cli]] | 181 tests, 173 of them unit tests | 186 and 179, by a count of the source |
| [[observatory-cli]] | The list of crates without `sha2` | The crate uses `sha2` (`Cargo.toml:31`) |
| [[deploy]] | `test_check_licence_texts.py` has 21 tests | 23 |
| [[app]] | The dark theme's lowest boundary contrast is `input` on `card`, 4.51 | A note's border, `primary` on `background`, 3.94, worked out from `app/theme.json`; it passes the limit of 3 |
| [[app]] | The test entries grant three names of the page host script | Four (`app/testing/nsh.json:13`, `app/config.test.ts:13`) |
| [[app]] | Step 2's status line is "beside the button" | Under the button's row (`app/setup/AccountScreen.tsx:211-225`) |
| [[app]] | A browser without passkeys "is told at once" at step 2 | The flow shows the problem, and a press tells it (`app/setup/accountFlow.ts:487-491`) |
| [[app]] | `LONGEST_RECOVERY_CODE` is the limit of 64 | The flow counts by `LONGEST_TYPED`; `LONGEST_RECOVERY_CODE` sets `maxLength` to 256 (`app/setup/signInFlow.ts:255`, `SignInScreen.tsx:186`) |
| [[app]] | A problem's sentence has "no cap yet" | 560 points (`app/ui/ProblemMessage.tsx:42`) |
| [[app]] | Three tests still fail in a real browser | Fixed in `9ebd973`, as the plan's record of F5 says |
| [[app]] | 507 app tests | 510 in 16 files, by the record of `9ebd973` |
| [[app]] | "One passkey is made at a time" | Made or asked for (`app/web/host.js:221`) |
| [[database]] | A reset code has "one more" check than a setup code | The setup code has the same check (`migrations/0001_install_and_claim.sql:247`) |
| [[database]] | `reset_code_change` refuses a change of account, hash, time or expiry | Also of the id (`migrations/0006_reset_code.sql`) |
| [[database]] | `/readyz` and `admin setup-code` compare the migrations | `admin reset-admin` does too (`src/cli/admin.rs:233-235`) |
| [[database]] | `serve` uses `db::connect` | `db::connect_lazily` (`src/server.rs:166`) |
| [[back-end-gate]] | 22 tests of the licence texts' check | 23 |
| [[back-end-gate]] | 43 tests of the database script | 44 |
| [[back-end-gate]] | Each `cargo` step uses `--locked` | `cargo fmt` does not (`scripts/lint.sh:136`) |
| [[back-end-gate]] | The Compose plugin must be "version 2 or newer" | The gate checks only that it answers (`scripts/lint.sh:35`) |

Corrections in other pages:

| Page | It said | What is true |
| --- | --- | --- |
| [[install-and-claim]], note at G2 of 2026-11-29 | "each step since A1 has its work item" | Step A2 had none; [[passkey-trial-through-nsh]] is written now |
| [[onboarding-flow]], "Code" | The host tool "cannot start them yet", and `app/` has "placeholder screens" | Every step of phase 2 but B4 and B5 is built |
| [[intent-first-release]] | "On 2026-11-28 its status was **draft**" | Q accepted the intent on 2026-11-28 (`intent/first-release/intent.md`, its first line) |
| The plan's step B5, note of 2026-11-29 | Check the files with `sha256sum --check SHA256SUMS` | `deploy/build.sh` prints `sha256sum --check --ignore-missing SHA256SUMS` (its lines 182 to 184); the install guide uses that. The plan's note is left as its history |

### Faults found in the code, not fixed

This step changes no code. Each is also under "Known issues" on its component page, unless marked.

| File and line | Fault |
| --- | --- |
| `crates/observatory-server/src/cli.rs:3-12` | The command list in the comment lacks `admin reset-admin` |
| `crates/observatory-server/settings.example.toml:5` | Names three admin commands; leaves out `reset-admin` and the probes |
| `crates/observatory-server/src/http.rs:464-471` | The doc of `readyz` omits the check of the migrations and of the passkeys' host |
| `crates/observatory-server/src/server.rs:138` | The "Errors" doc of `run` omits `NoRelyingParty` and `OtherRelyingParty` |
| `crates/observatory-server/src/error.rs:264-269` | The doc of `LOCK_NOT_AVAILABLE` does not name the reset |
| `crates/observatory-server/src/db.rs:4-5` | The module doc names `admin setup-code` as the caller of `connect`, and omits `admin reset-admin` |
| `crates/observatory-server/src/audit.rs:226` | Says step C1 added two actions; line 265 gives `claim_ticket.issued` to step C2. Not on a component page |
| `crates/observatory-server/tests/database/rights.rs:32-34` | The comment says sqlx's record of the migrations "has no line"; the list has one at line 36 |
| `crates/observatory-server/migrations/0002_audit_log.sql:227-228` | The comment names the 15-minute count that Q dropped. A migration that has run cannot be edited. Not on a component page |
| `crates/observatory-cli/src/cli.rs:4-8` | The usage in the comment leaves out `--accept-earlier-data` |
| `crates/observatory-cli/src/cli.rs:430-441` | The test of the help does not look for `--images` or `--accept-earlier-data` |
| `crates/observatory-cli/src/lib.rs:13-14` | The comment leaves out the one-off service `reset` |
| `crates/observatory-cli/src/start.rs:4-5`, `src/record.rs:13-14` | The comments name `status` and `setup-code` without `reset-admin` |
| `crates/observatory-cli/src/install.rs:285`, `src/checks.rs:406` | `sudo` in a sentence is decided from the user alone, not also from a folder that root owns, as the start does |
| `app/config.test.ts:81-82`, and the test's name at `:137` | They call 4.51 the dark theme's lowest edge. It is 3.94, and no test pins that pair |
| `app/wording.ts:83`, `:339` | They place `namesRetry` and `PROMPT_LIMIT_MS` in `setup/accountFlow.ts`; both are in `setup/holding.ts` |
| `app/setup/AccountScreen.tsx:20`, `app/wording.ts:329` | "the line beside the button"; the status line is under it |
| `app/api/signIn.ts:46` | Writes 64 as its own number, though its comment says it is `LONGEST_TYPED` |
| `app/setup/screens.tsx:143`, `app/testing/focus.ts:15` | Comments dated "2026-12-02" in a commit of 2026-12-01 22:36 -0800 |
| `scripts/lint.sh:3` | "It needs five things" omits Docker's Compose plugin, which line 35 requires |

## Verification

- Four agents checked the component pages, one or two pages each, by reading the code and each program's `--help`. They ran no test.
- The install guide's commands, options and exit statuses were read from `crates/observatory-cli/src/cli.rs`; the files of a build from `deploy/build.sh`; the screens' words from `app/wording.ts`; the error codes and audit actions from `src/error.rs` and `src/audit.rs`.
- Not run, by this step's brief: the gate, Docker, `deploy/build.sh`, the install test, and any command of the guide. Every result on these pages is one that an earlier step recorded.
- Not checked: whether the live spec has changed since the copy of revision 123; whether CI is still off on GitHub; whether GitHub's billing fault still stands.

## Deviations from the plan

- The spec is not brought in line: a proposal lists the changes, for Q.
- The onboarding plan's phase 2 is not ticked: B4 and B5 are open.
- `PRODUCT.md` is unchanged: no confirmed product fact changed in this step.

## Follow-ups

- Steps B4 and B5, and everything else that waits for Q: [[phase-2-open-points]].
- The faults in the table above: fix them in a change that may touch code.
- `PRODUCT.md`, "Evidence on Hand", says the prototype has 13 screens; `docs/README.md` lists 22 and the unified app. Left as it is, because this step changes `PRODUCT.md` only where a confirmed fact changed.
- Finish the plan's Outcome when B4 and B5 are done.
