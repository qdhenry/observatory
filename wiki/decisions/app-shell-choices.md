---
title: "App shell: choices made in step F1"
type: decision
project: observatory
status: proposed
decided-date:
decided-by:
supersedes:
created: 2026-11-29
updated: 2026-12-02
sources:
  - app/nsh.json
  - app/testing/nsh.json
  - app/theme.json
  - app/wording.ts
  - app/api/client.ts
  - app/api/setupState.ts
  - app/setup/SetupApp.tsx
  - app/ui/appearance.ts
  - app/ui/fonts.ts
  - app/testing/origin.ts
  - crates/observatory-server/src/lib.rs
  - scripts/check_generated_types.py
  - scripts/lint.sh
  - git log f996dc2..e14c633
related:
  - "[[phase-2-open-points]]"
  - "[[setup-code-screen-choices]]"
  - "[[setup-code-screen]]"
  - "[[install-and-claim]]"
  - "[[app-shell]]"
  - "[[app]]"
  - "[[open-font-licence-for-fonts]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[server-skeleton-choices]]"
  - "[[claim-choices]]"
  - "[[company-name-before-sign-in]]"
  - "[[text-spacing-in-nsh]]"
  - "[[dev-server-for-the-app]]"
  - "[[product-facts]]"
  - "[[back-end-gate]]"
  - "[[setup-state]]"
  - "[[images-and-start-choices]]"
  - "[[setup-state-choices]]"
  - "[[how-a-server-says-setup-is-finished]]"
  - "[[account-screen-choices]]"
  - "[[sign-in-screen-choices]]"
  - "[[what-comes-after]]"
  - "[[what-comes-after-choices]]"
  - "[[keys-and-sign-in]]"
  - "[[phase-2-choices-that-phase-3-builds-on]]"
tags:
  - app
  - nsh
  - accessibility
  - phase-2
---

## Context

Step F1 of [[install-and-claim]] builds the app's shell: the theme, the wording file, the API client, the generated types and their gate check, and the landing by setup state. Earlier decisions fix the frame:

- Accepted choices of [[install-and-claim-technical-choices]]: the server answers with a stable code and the app owns the sentence (9); TypeScript types generated from the Rust types with `ts-rs` 12, and the gate fails when they are out of date (10).
- [[server-skeleton-choices]], accepted: the shape of an error answer.
- `PRODUCT.md` ([[product-facts]]): plain words, WCAG 2.2 AA, light theme by default with a dark theme, and the prototype's design system as a starting point only.
- **Q's decision of 2026-11-29, accepted:** font files may use the SIL Open Font License, and the app bundles DM Sans and DM Mono ([[open-font-licence-for-fonts]]).

Claude made the other choices below while building the step on 2026-11-29 ([[app-shell]]). One agent built it, and a second reviewed it in a real browser; the choices include what the review changed. Every row is proposed until Q accepts it, apart from the one marked as Q's.

### How to review

The choices are in six groups, one per sitting. Each row names the option not taken and why. Where the code gives no reason, the row says "Claude's reading".

| Sitting | Group | Choices |
| --- | --- | --- |
| 1 | Theme and fonts | 1 to 5 |
| 2 | Wording | 6 to 10 |
| 3 | The client | 11 to 16 |
| 4 | Generated types | 17 to 21 |
| 5 | Setup state, landing and accessibility | 22 to 32 |
| 6 | Platforms, capabilities and tools | 33 to 37 |

### Weigh these most

| # | Why |
| --- | --- |
| 22 | The shape of `GET /api/v1/setup` is the app's proposal. Step E1 matches it or corrects it |
| 24 | Whether a visitor who is not signed in sees the company's name: [[company-name-before-sign-in]]. Q decides before E1 |
| 34 | The shipped app grants no network host. It reaches only the origin that served the page |
| 12 | The client waits 35 seconds, 5 more than the server's own limit |
| 2 | The theme is the prototype's, with its contrast fixes. A later identity replaces it in one file |
| 36 | The gate needs `nsh` at exactly the version `app/nsh.json` names |

The step also found a gap that no choice of the app can close: NSH does not re-wrap text when a person widens its spacing, so WCAG 2.2 success criterion 1.4.12 is not met ([[text-spacing-in-nsh]]).

## Decision

Build the app's shell on the 37 choices below.

### 1. Theme and fonts

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 1 | The design tokens live in `app/theme.json`, which the key `theme` of `app/nsh.json` names, in a light and a dark set. Components use the tokens through Tailwind classes, never a colour of their own | Tokens inside `nsh.json`, as the plan said: Claude's reading, a file of its own keeps them in one place that a later identity can replace |
| 2 | The tokens are the prototype's design system, with the prototype's own contrast fixes. Every text pair passes 4.5:1, and borders and the focus ring 3:1 | A new palette: `PRODUCT.md` keeps the prototype's system as the starting point until an identity is chosen |
| 3 | **The fonts are DM Sans 4.004 (one variable file) and DM Mono 1.000, from Google's fonts repository at pinned commits, with their `OFL.txt` files. Q's decision of 2026-11-29, accepted** ([[open-font-licence-for-fonts]]) | The system's fonts until a later identity: Claude's recommendation, which Q turned down |
| 4 | The theme names a system font after each family, so text shows while a font loads or where a file is missing | — |
| 5 | The app starts light. A "Dark theme" toggle switches, and the device keeps the choice. A browser that keeps nothing leaves the app light | Follow the system's setting: `PRODUCT.md` says light by default |

### 2. Wording

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 6 | Every sentence a person reads is in `app/wording.ts`. The server sends codes and never a sentence | Sentences beside each screen: accepted choice 9 and the plan's "one wording file" |
| 7 | `errorSentences` has one sentence per error code, and its type requires every code of the generated `ErrorCode`. A code without a sentence fails `nsh check app`. A test fails a sentence that does not name its fix | A test alone: a type fails sooner, in the editor |
| 8 | A code the app does not know gets a safe sentence that says to reload the page, and the request's id | Show the code: it means nothing to a person |
| 9 | One word for one thing: "Observatory" is the product, "the server" is where it runs, "this page" is the app in the browser, "id" is the request's id, and "Try again" is the button | — |
| 10 | English only (spec decision O17) | — |

### 3. The client

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 11 | One module calls the server. A request never throws: it ends as `ok`, `error`, `unreadable`, `unreachable`, `timeout` or `cancelled`, so each screen shows each case | Exceptions: a screen could forget one |
| 12 | A request waits at most 35 seconds | The server's 30 seconds: Claude's reading, the client must not give up before the server's own `timeout` answer arrives |
| 13 | It reads at most 64 KiB of a body. A body that is larger, breaks off or comes too slowly is `unreadable`, with the status and the request id of the headers that did arrive | No limit: the API's answers are far smaller, and a large body would be a fault |
| 14 | Paths stay relative. In the browser the origin is the page's own, so cookies go with every request (`credentials: "same-origin"`). Headless tests give a full origin | A configured address of the server: it would need a network grant, and the claim cookie would not go with it |
| 15 | The error body is read through the generated types, so a field that the Rust type renames fails `nsh check` | — |
| 16 | A reader that throws counts as a wrong shape, and an empty success is taken | — |

### 4. Generated types

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 17 | `ts-rs` 12.0.1 with `serde-compat`, its `format` feature off, as a dev-dependency of the server only. Only the tests derive the trait, so no program that ships holds it | `format` on: it brings a crate under a licence outside the list |
| 18 | The made files are kept in the repository, in `app/api/generated/` | Make them at build time: the `nsh` command knows nothing of Rust |
| 19 | `scripts/check_generated_types.py` runs the tests that write the types into a new folder per run, compares it byte by byte with `app/api/generated/`, and removes it. `--write` copies the new files over. Plain `cargo test` writes under the build's target folder | Write into the app's folder: a test run would change files that git keeps |
| 20 | A test writes `errorCodes.ts`, the list of every code, so that the app's test can check each has a sentence. A test holds `error::ERRORS` to the variants as `ts-rs` reads them | — |
| 21 | A type joins with one line: `#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = crate::typescript::export_to()))]` | — |

### 5. Setup state, landing and accessibility

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 22 | The app's proposal for `GET /api/v1/setup`: `claimed`, `claim_ticket`, `signed_in` (each true or false), `organisation_name` (text or null) and `next_step` (a step's name or null). Marked as a proposal until step E1 | Wait for E1: the landing could not be tested |
| 23 | Ten steps of setup by name. The first two are the database's (`setup_code`, `account`); the other eight are the app's proposal. A step the app does not know is still read, and gets a screen | Refuse an unknown step: a newer server may have a step this app has no page for |
| 24 | The company's name is in the state, for the bar of the sign-in screen. Whether a visitor who is not signed in may read it is marked as a question for Q ([[company-name-before-sign-in]]) | Decide it in the app: it is a decision about what a stranger may learn |
| 25 | The landing: the claim decides first, then the ticket or the sign-in. A ticket after the claim, or a sign-in before it, counts for nothing | — |
| 26 | The page asks again when it is shown again, when it comes back from the browser's back and forward cache, and when the computer wakes | Ask once at load: a page left open would show a stale step |
| 27 | A screen stays while the app asks again. It is built anew, and takes the focus, only when the answer leads to another screen | Rebuild on every answer: the focus would jump |
| 28 | Each screen moves the keyboard focus to its heading, which is a stop of Tab only until it loses the focus | Leave the focus: a screen reader would not say that the screen changed |
| 29 | Waiting is said in a live region: a line under "Try again" says what came of a retry, and loading is said the same way | A spinner alone: a screen reader says nothing |
| 30 | "Try again" keeps the problem screen, its focus and its words. The button says it is trying and is busy | A fresh screen: the focus and the words were lost, as the review found |
| 31 | The company's name, up to 200 characters, wraps in its own column; the theme toggle keeps its width beside it | One line that is cut: at 390 wide the name ran under the toggle |
| 32 | The request's id stands on a line of its own, in DM Mono | Inside the sentence, as the first build had it: Claude's reading, an id on its own line is easier to read out and to copy |

### 6. Platforms, capabilities and tools

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 33 | In the browser the app opens setup. The macOS app shows one notice that points to the browser | Setup in the macOS app: Apple ties an app's passkeys to addresses fixed at build time (spec decision O20) |
| 34 | The shipped app grants no network host and no application right in `app/nsh.json`. Only the test entries in `app/testing/`, with an `nsh.json` of their own, reach `observatory.test`, a name that no DNS answers (RFC 6761) | A host for the server: the browser app needs none for its own origin. The macOS app's standard menu quits without the application right, tried in a real window |
| 35 | The app id stays `com.example.observatory` | The real id: it is set before the app is packaged for release, as `CLAUDE.md` says |
| 36 | `nsh` is pinned at `=0.7.2` in both `nsh.json` files. The gate checks the version before it runs `nsh`, and says how to install the right one | Any version: a new `nsh` could change the checks under the same code |
| 37 | On Linux, `nsh` is installed with `curl -fsSL https://nsh.dev/install.sh \| NSH_VERSION=v0.7.2 sh`, whose script checks the download against its release's checksum | Homebrew, which the Mac uses: it is not on the Linux container |

## Options considered

Each row above names the option not taken for that choice. One option concerns the step as a whole:

| Option | Why not |
| --- | --- |
| An OpenAPI file and a generator for the types | Turned down in accepted choice 10: more parts for the same result at this size |

## Consequences

- The work is recorded in [[app-shell]], and the app is described in [[app]].
- Q reviews these choices before step D of [[install-and-claim]] starts, with [[claim-choices]] and [[host-tool-choices]]. Choices 22 to 25 must be settled before step E1.
- Accepted choice 10 of [[install-and-claim-technical-choices]] is built. It has a dated note there.
- Step B3 packages the app with `nsh package app --target web` and serves it at the server's root, on the API's origin, which choice 14 requires.
- Open questions this step left: [[company-name-before-sign-in]], [[text-spacing-in-nsh]], [[dev-server-for-the-app]].
