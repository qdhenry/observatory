---
title: "The app's shell: theme, wording, client, generated types and landing"
type: work-item
project: observatory
status: done
plan: "[[install-and-claim]]"
owner: Q
started: 2026-11-29
finished: 2026-11-29
refs:
  - a7a77d1
  - 0f6d6f4
  - 02859c2
  - e14c633
  - app/
  - crates/observatory-server/src/api.rs
  - crates/observatory-server/src/error.rs
  - crates/observatory-server/src/lib.rs
  - scripts/check_generated_types.py
  - scripts/tests/test_check_generated_types.py
  - scripts/lint.sh
  - scripts/gate-in-linux.sh
  - .github/workflows/rust.yml
  - Cargo.toml
created: 2026-11-29
updated: 2026-11-29
sources:
  - app/App.tsx
  - app/nsh.json
  - app/testing/nsh.json
  - app/theme.json
  - app/wording.ts
  - app/api/client.ts
  - app/api/claim.ts
  - app/api/setupState.ts
  - app/setup/SetupApp.tsx
  - app/setup/screens.tsx
  - app/ui/fonts.ts
  - app/config.test.ts
  - scripts/check_generated_types.py
  - scripts/lint.sh
  - git log f996dc2..e14c633
related:
  - "[[setup-code-screen]]"
  - "[[install-and-claim]]"
  - "[[app-shell-choices]]"
  - "[[app]]"
  - "[[observatory-server]]"
  - "[[back-end-gate]]"
  - "[[open-font-licence-for-fonts]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[server-skeleton-choices]]"
  - "[[nsh-cli-on-linux-ci]]"
  - "[[setup-codes-and-claim]]"
  - "[[host-tool]]"
  - "[[company-name-before-sign-in]]"
  - "[[text-spacing-in-nsh]]"
  - "[[dev-server-for-the-app]]"
  - "[[product-facts]]"
  - "[[ci-paused-on-github]]"
  - "[[onboarding-flow]]"
  - "[[images-and-start]]"
  - "[[setup-state]]"
  - "[[account-screen]]"
  - "[[sign-in-screen]]"
  - "[[what-comes-after]]"
tags:
  - app
  - nsh
  - accessibility
  - phase-2
---

## What was done

`app/` is no longer the NSH starter. On load, the browser app asks the server where setup stands and opens the matching screen. The four landing screens are placeholders that steps F2 to F5 fill. This carries out step F1 of the [[install-and-claim|phase 2 plan]]. The app is described in [[app]]. The design choices are proposed in [[app-shell-choices]], apart from Q's decision on fonts ([[open-font-licence-for-fonts]]).

| Part | What was built |
| --- | --- |
| Theme | `app/theme.json`: the design tokens, light and dark, ported from the prototype's design system with the prototype's own contrast fixes. Every text pair passes 4.5:1; borders and the focus ring 3:1 |
| Fonts | DM Sans 4.004 (one variable file) and DM Mono 1.000, from Google's fonts repository, with their `OFL.txt` files beside them in `app/assets/fonts/` |
| Wording | `app/wording.ts` holds every sentence a person reads, with one sentence for each of the server's 13 error codes. A code without a sentence fails `nsh check app` |
| The client | `app/api/client.ts`, the one module that calls the server. A request never throws: it ends as `ok`, `error`, `unreadable`, `unreachable`, `timeout` or `cancelled`. It waits 35 seconds and reads at most 64 KiB of a body. Paths stay relative to the page |
| Generated types | `app/api/generated/` holds TypeScript types made from the server's Rust types by `ts-rs`. Only the server's tests derive them. The gate fails when they differ |
| The claim calls | `app/api/claim.ts`: `getStatus` (`GET /api/v1/status`) and `claim` (`POST /api/v1/setup/claim`, the code sent as typed) |
| The setup state | `app/api/setupState.ts`: the app's proposal for `GET /api/v1/setup`, which step E1 builds, and the landing rules |
| Screens | Step 1, step 2, sign-in, the next step, and "setup is done"; a loading screen and a problem screen with "Try again" |
| The bar | The company's name, when the server gives it, and a "Dark theme" toggle that the device remembers |
| The macOS app | One notice that points to the browser |
| Asking again | The page asks again when it is shown again, comes back from the browser's back and forward cache, or the computer wakes |

## Changes

Committed on the branch `integrate-b-c-f1`: `a7a77d1` (the first build), `0f6d6f4` (the review's fixes), `02859c2` (C1 and C2 merged in: the claim calls and the new codes' sentences), and the merge `e14c633`.

| Path | Change |
| --- | --- |
| `app/App.tsx`, `app/App.test.tsx` | The starter replaced: the browser opens setup, the macOS app the notice |
| `app/nsh.json` | `nsh` pinned at `=0.7.2`, the theme named, and no network host granted |
| `app/theme.json` | New. The tokens |
| `app/assets/fonts/` | New. Two fonts and their two licence texts |
| `app/wording.ts`, `app/wording.test.ts` | New. Every sentence, and the tests that hold them to plain words |
| `app/api/client.ts`, `client.test.tsx` | New. The client and each outcome |
| `app/api/claim.ts`, `claim.test.ts` | New. The two calls of setup's first step |
| `app/api/setupState.ts`, `setupState.test.ts` | New. The proposed state and the landing rules |
| `app/api/generated/` | New. Seven generated files |
| `app/setup/` | New. `SetupApp`, `SetupShell`, `Screen`, `screens`, and their tests |
| `app/ui/` | New. Buttons, the status line, focus and announcements, the appearance, the fonts |
| `app/desktop/DesktopNotice.tsx` | New. The notice of the macOS app |
| `app/testing/` | New. Entries that only tests open, with an `nsh.json` of their own |
| `app/config.test.ts` | New. Holds the two `nsh.json` files and the fonts to their rules |
| `crates/observatory-server/src/api.rs`, `error.rs`, `lib.rs` | The derive line on each type of the API; `error::ERRORS`; the module `typescript` |
| `scripts/check_generated_types.py`, `scripts/tests/test_check_generated_types.py` | New. The check of the generated types, and its self-test |
| `scripts/lint.sh` | Three new steps: the generated types, `nsh check app`, `nsh test app` |
| `scripts/gate-in-linux.sh`, `.github/workflows/rust.yml` | Install `nsh` at the version `app/nsh.json` names. CI is paused, so the workflow's change has not run |
| `Cargo.toml` | `ts-rs` 12.0.1 with `serde-compat`, its `format` feature off |

## Verification

- **The plan's check: `nsh check app` passes; `nsh test app` proves each row of the landing table with a faked server. Met.** `setup/SetupApp.test.tsx` opens the app against a faked server for each row: not claimed and no ticket gives step 1; a ticket gives step 2; claimed and not signed in gives sign-in; signed in gives the next open step, or "setup is done" when none is left.
- **Each outcome of the client** has a test, with a faked network: the error body, a body that breaks off, comes too slowly or is too large, a reader that throws, an empty success, a timeout and a cancel.
- **The full gate on the merged branch passed on 2026-11-29**, on Q's Mac (`./scripts/lint.sh`) and, through `./scripts/gate-in-linux.sh`, in an `ubuntu:24.04` container on Linux for arm64. Both gave 93 app tests with `nsh test app` (was 47 at the first build), `nsh check app` passing, and the check of the generated types passing with its self-test of 25. The same run passed the server's tests ([[setup-codes-and-claim]]) and the host tool's ([[host-tool]]).
- **`nsh` on Linux.** `a7a77d1` records `nsh check` and `nsh test` passing in `ubuntu:24.04` for arm64 and for x86-64. The builder also packaged the app with `nsh package app --target web` there. The x86-64 run was under an emulator on Q's Mac. `nsh test app --target web` needs a Chrome, and was not tried on Linux. This answers [[nsh-cli-on-linux-ci]].
- **A fault that the Linux run found.** The self-test of the types check asks git what a test run changed, and the Linux container had no `git`. `scripts/gate-in-linux.sh` now installs it, and marks `/work` as a safe folder for git, because the folder belongs to the Mac's user and not to root. Fixed on the branch `integrate-b-c-f1`; not committed when this page was written. The same merge added the gate's step for Docker's Compose plugin and the Caddy image ([[back-end-gate]], [[host-tool]]).
- **Against a real server** the app shows its problem screen with "not found": `GET /api/v1/setup` does not exist until step E1.
- **x86-64 of the whole gate is not proven**, as recorded for A4 in [[database-and-the-gate]]. CI is paused ([[ci-paused-on-github]]).

### How it was built and reviewed

One agent built F1 in a git worktree of its own, while two others built steps B and C ([[host-tool]], [[setup-codes-and-claim]]). A second agent then reviewed it on its own, in a real browser, at 1440 and 390 wide, light and dark. It found 13 defects; three were failures of accessibility. The builder fixed each in `0f6d6f4`, most with a test that fails without the fix.

| Defect | Fix |
| --- | --- |
| A long company name ran under the theme toggle at 390 wide | The name, up to 200 characters, wraps in its own column, and the toggle keeps its width beside it |
| "Try again" dropped the keyboard focus, and the problem screen's words | "Try again" keeps the screen, its focus and its words. The button says it is trying and is busy |
| Waiting was never announced to a screen reader | A line under the button, a live region, says what came of a retry. Loading is said the same way |
| The focus did not move with the screen | Each screen moves the focus to its heading, which is a stop of Tab only until it loses the focus. Tests follow the focus through Tab and Enter |
| The client read a body of any size, and lost the status and request id when a body broke off or came too slowly | At most 64 KiB, and the status and the request id are kept. A reader that throws is `unreadable`. An empty success is taken. The error body is read through the generated types |
| A step the app has no words for, and a finished setup, had no screen of their own | Read, and each has its screen |
| Whether visitors see the company's name was decided silently | Marked as a question for Q ([[company-name-before-sign-in]]) |
| Failure sentences did not all name their fix, or used two words for one thing | Each names its fix, with one word for one thing |
| The check of the types wrote into the repository's folder, and `Health.ts` was generated for no use | It writes into a new folder per run; plain `cargo test` writes under the build's target folder. `Health.ts` is dropped |
| The gate did not run the app's checks | It runs `nsh check` and `nsh test`, after checking that `nsh` is the one version `app/nsh.json` names. The Linux gate and the paused CI workflow install it |
| The shipped app granted a network host and an application right | It grants neither. Only the test entries, with an `nsh.json` of their own, reach `observatory.test` |
| The page did not ask again after the tab was hidden or the computer slept | It asks again then |
| The request's id ran on with the sentence | It stands on a line of its own |

The fonts came in the same commit, under Q's decision of 2026-11-29 ([[open-font-licence-for-fonts]]). Until then the app used the system's fonts.

**Found by the review and not fixable in the app: text spacing.** With the spacing of WCAG 2.2 success criterion 1.4.12 applied, NSH does not re-wrap its text, and text is cut off. [[text-spacing-in-nsh]] records it.

## Deviations from the plan

- **The setup state is a proposal.** `GET /api/v1/setup` is step E1; F1 wrote the shape it expects in `app/api/setupState.ts`, marked as a proposal. E1 matches it or corrects it.
- **The theme tokens are in `app/theme.json`**, which the key `theme` of `app/nsh.json` names, not inside `nsh.json` itself as the plan said. They are still in one place, where a later identity can replace them.
- **The claim calls were added here**, at the merge with C1 and C2. Step F2 builds their screen.
- **A "Dark theme" toggle, and a desktop notice.** The plan gave the notice to F5; F1 makes sure the macOS app opens on it and not on setup. F5 still owns its screenshots.
- **The gate also needs `nsh`**, at the version that `app/nsh.json` names.

## Follow-ups

- Q reviews [[app-shell-choices]] before step D.
- New open questions: [[company-name-before-sign-in]] (before E1), [[text-spacing-in-nsh]], [[dev-server-for-the-app]].
- **Working against a real server.** NSH's development page has no proxy, and the app's paths are relative to the page. So development needs a proxy on one origin in front of both the server and NSH's development server ([[dev-server-for-the-app]]).
- Step E1 builds `GET /api/v1/setup`; until then a real server answers `not_found` to the app. Done on 2026-11-29 by step E1 ([[setup-state]]); noted here on 2026-12-02.
- Owed: the first run on GitHub's x86-64 runner after CI returns ([[ci-paused-on-github]]).
