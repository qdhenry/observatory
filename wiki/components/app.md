---
title: "app: the NSH front end"
type: component
project: observatory
status: active
paths:
  - app/
  - scripts/check_generated_types.py
owner: Q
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
  - app/api/setupState.test.ts
  - app/api/generated/SetupState.ts
  - app/api/generated/setupStateRows.ts
  - crates/observatory-server/src/api.rs
  - app/setup/SetupApp.tsx
  - app/setup/SetupApp.test.tsx
  - app/setup/screens.tsx
  - app/ui/fonts.ts
  - app/ui/appearance.ts
  - app/testing/origin.ts
  - app/config.test.ts
  - scripts/check_generated_types.py
  - crates/observatory-server/src/lib.rs
related:
  - "[[install-and-claim]]"
  - "[[app-shell]]"
  - "[[app-shell-choices]]"
  - "[[observatory-server]]"
  - "[[back-end-gate]]"
  - "[[open-font-licence-for-fonts]]"
  - "[[product-facts]]"
  - "[[company-name-before-sign-in]]"
  - "[[text-spacing-in-nsh]]"
  - "[[dev-server-for-the-app]]"
  - "[[nsh-cli-on-linux-ci]]"
  - "[[nsh-passkey-user-activation]]"
  - "[[licence-texts-in-what-we-ship]]"
  - "[[setup-state]]"
  - "[[setup-state-choices]]"
  - "[[images-and-start]]"
  - "[[deploy]]"
  - "[[how-a-server-says-setup-is-finished]]"
  - "[[licences-of-the-nsh-runtime]]"
  - "[[images-and-start-choices]]"
  - "[[reading-the-setup-state-is-no-use-of-the-session]]"
tags:
  - app
  - nsh
  - front-end
  - phase-2
---

## Purpose

The app is what a person sees: setup, sign-in, and later every screen of Observatory. It is one NSH app, written in TSX, that runs in the browser and as a macOS app (`PRODUCT.md`, [[product-facts]]). In an install the server serves the browser app at its root, on the API's own address, since step B3 ([[images-and-start]], [[observatory-server]]). Was "the server will serve the browser app on the API's own address (step B3)" until 2026-11-29.

Step F1 of [[install-and-claim]] built its shell ([[app-shell]]). Was "the NSH starter counter" until 2026-11-29. Step E1 replaced the app's own proposal of the setup state with the server's generated type ([[setup-state]]).

## Responsibilities

- Ask the server where setup stands, and open the matching screen. The four landing screens are placeholders that steps F2 to F5 fill.
- Hold every sentence a person reads, and turn the server's error codes into sentences.
- Call the server through one client, whose every request ends in one of six outcomes.
- Carry the theme, light and dark, and the two fonts.
- In the macOS app, show one notice that points to the browser (phase 2).

It deliberately does not:

- Take a sentence from the server. The server sends codes ([[observatory-server]]).
- Reach any host but the origin that served the page.

## Interfaces

### Structure of `app/`

| Path | Holds |
| --- | --- |
| `App.tsx` | The entry. In a browser it opens setup; the macOS app shows the desktop notice |
| `nsh.json` | The app's configuration: `nsh` pinned at `=0.7.2`, light by default, the theme file, and no network host. The id is still `com.example.observatory` |
| `theme.json` | The design tokens, light and dark |
| `wording.ts` | Every sentence a person reads |
| `api/client.ts` | The one module that calls the server |
| `api/claim.ts` | `getStatus` and `claim`, the calls of setup's first step |
| `api/setupState.ts` | The reader of `GET /api/v1/setup`, the names of the ten steps, and the landing rules. It imports the generated `SetupState` (since step E1; was "The app's proposal for `GET /api/v1/setup`" until 2026-11-29) |
| `api/generated/` | TypeScript types made from the server's Rust types. Never edited by hand |
| `setup/` | `SetupApp` (asking and landing), `SetupShell` (the bar), `Screen`, and the screens |
| `ui/` | Buttons, the status line, moving the focus and announcing, the appearance, the fonts |
| `desktop/DesktopNotice.tsx` | The macOS app's notice |
| `assets/fonts/` | DM Sans and DM Mono, with their licence texts |
| `testing/` | Entries that only tests open, with an `nsh.json` of their own |
| `*.test.ts`, `*.test.tsx` | The app's tests: 100 after step E1 on 2026-11-29 (was 93 after F1 the same day) |

### Theme and fonts

The tokens are in `theme.json`: a light set and a dark set (background, foreground, card, primary, muted, accent, border, input, ring, heading, subtle, link, success, warning, the danger colours) and the radii. They are the prototype's design system, with the prototype's own contrast fixes: every text pair passes 4.5:1, and borders and the focus ring 3:1. Components use them through Tailwind classes. `PRODUCT.md` calls the prototype's system a starting point; a later identity replaces this one file.

The app starts light. A "Dark theme" toggle in the bar switches, and the device keeps the choice.

| Font | File | Source | Version |
| --- | --- | --- | --- |
| DM Sans, every text | `DMSans-Variable.ttf` (one variable file) | google/fonts, `ofl/dmsans`, at a pinned commit | 4.004 |
| DM Mono, an id | `DMMono-Regular.ttf` | google/fonts, `ofl/dmmono`, at a pinned commit | 1.000 |

Each has its `OFL.txt` beside it (`OFL-DMSans.txt`, `OFL-DMMono.txt`), under Q's decision of 2026-11-29 ([[open-font-licence-for-fonts]]). The theme names a system font after each family. `ui/fonts.ts` lists the exact commits. The gate's licence check reads Rust crates only, so whoever adds a font checks its licence by hand.

### The wording file

`wording.ts` holds every sentence, in English, in plain words, with one word for one thing: "Observatory" is the product, "the server" is where it runs, "this page" is the app in the browser, "id" is the request's id, and "Try again" is the button. Every sentence of a failure names what to do.

`errorSentences` has one sentence for each of the server's 13 error codes. Its type requires every code of the generated `ErrorCode`, so a code without a sentence fails `nsh check app`; `wording.test.ts` fails a sentence that does not name its fix. A code the app does not know gets a safe sentence that says to reload the page, with the request's id.

**To add an error code:** one line in the server's `ApiError`, then `python3 -I scripts/check_generated_types.py --write`, then one sentence in `errorSentences`.

### The client

`createClient` makes the one client. A request never throws: it gives an outcome.

| Outcome | When |
| --- | --- |
| `ok` | A 2xx answer whose body the reader takes |
| `error` | An answer with the server's error body: its code and its request id |
| `unreadable` | Any other answer, or one whose body breaks off, comes too slowly or is too large; with the status and the request id of the headers that did arrive |
| `unreachable` | No answer at all: no network, the server is down, the request refused |
| `timeout` | No answer within 35 seconds |
| `cancelled` | The caller gave up, as a screen that went away. Nothing is shown |

It reads at most 64 KiB of a body. A reader that throws counts as a wrong shape. In the browser the origin is the page's own, so paths stay relative and cookies go with every request (`credentials: "same-origin"`). Headless tests give the origin `http://observatory.test`.

### Generated types

The server's request and answer types, and its error codes, are made into TypeScript by `ts-rs` 12 and kept in `app/api/generated/`: `Status.ts`, `ClaimRequest.ts`, `ClaimAnswer.ts`, `ErrorBody.ts`, `ErrorDetail.ts`, `ErrorCode.ts`, `SetupState.ts` (since step E1), `errorCodes.ts` (the list of every code, which a test writes), and `setupStateRows.ts` (the JSON of the four rows of `GET /api/v1/setup` as the server writes them, which a test writes, since step E1). The app reads the server's JSON through them, so a Rust field that is renamed fails `nsh check app`.

`ts-rs` is a dev-dependency of the server, and only its tests derive the types, so no program that ships holds it. A type takes part with one line:

```rust
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = crate::typescript::export_to()))]
```

| Command | What it does |
| --- | --- |
| `python3 -I scripts/check_generated_types.py` | Runs the tests that write the types into a new folder of its own, compares it byte by byte with `app/api/generated/`, and removes it. Fails with the difference and the command that puts it right. The gate runs it |
| `python3 -I scripts/check_generated_types.py --write` | Copies the new files into `app/api/generated/` |

A plain `cargo test` writes the types under the build's target folder, `typescript/`, and changes no file that git keeps.

### The setup state

Since step E1 the server answers `GET /api/v1/setup` ([[setup-state]], [[observatory-server]]), and the app imports its generated type, `SetupState`, from `api/generated/SetupState.ts`. The reader takes the fields through `Fields<SetupState>`, so a renamed Rust field fails `nsh check app`, and it leaves out a field a newer server adds. The heading read "The setup state: a proposal" until 2026-11-29, when the shape was the app's own proposal in `api/setupState.ts`; E1 matched it field for field.

| Field | Meaning (from the server's type) |
| --- | --- |
| `claimed` | Whether the install is claimed, as `GET /api/v1/status` says. Once `true`, never `false` again. Was "Whether the first org admin's account exists" until 2026-11-29 |
| `claim_ticket` | Whether this browser holds a valid claim ticket. Always `false` once the install is claimed |
| `signed_in` | Whether this browser is signed in: its session has not ended. Always `false` before the claim |
| `organisation_name` | The company's name, for a browser that is signed in; `null` for every other browser, also once the name is saved. Q's decision of 2026-11-29 ([[company-name-before-sign-in]]). Was "The company's name once step 2 saved it, else `null`. Whether a visitor who is not signed in gets it is open" until 2026-11-29 |
| `next_step` | Signed in: the first step this server has that is not done; `null` when none is open, and for every browser that is not signed in. Was "the first step not done, or `null` when every step is done" until 2026-11-29 |

The four rows, as the server writes them (the test of the rows uses a sample company name, shown here as a placeholder):

| Row | JSON |
| --- | --- |
| Not claimed, no ticket | `{"claimed":false,"claim_ticket":false,"signed_in":false,"organisation_name":null,"next_step":null}` |
| Not claimed, a valid ticket | `{"claimed":false,"claim_ticket":true,"signed_in":false,"organisation_name":null,"next_step":null}` |
| Claimed, not signed in | `{"claimed":true,"claim_ticket":false,"signed_in":false,"organisation_name":null,"next_step":null}` |
| Claimed, signed in, in phase 2 | `{"claimed":true,"claim_ticket":false,"signed_in":true,"organisation_name":"<the company's name>","next_step":null}` |

A Rust test writes them into `api/generated/setupStateRows.ts`, and the app's tests read each row back and land it on its screen. The generated type names no steps. The ten names stay in the app, in `SETUP_STEPS`: `setup_code` and `account` (the database's), then `vault`, `ai_model`, `sign_in`, `company_interview`, `units_and_people`, `unit_interview`, `limits`, `first_system`. The names of steps 3 to 10 are still the app's proposal. A step the app does not know is still read.

| The server says | The app shows |
| --- | --- |
| Not claimed, no ticket | Step 1, the setup code |
| Not claimed, ticket | Step 2, the account |
| Claimed, not signed in | Sign-in |
| Signed in, `next_step` is `vault` | The vault page: "Next: where Observatory keeps keys and passwords", "Step 3 of 10. Setup goes on with the vault." |
| Signed in, `next_step` is `null` | The same vault page (`STEP_AFTER_THE_SERVERS`). In phase 2 this is what a signed-in person sees, because no server of phase 2 can say that setup is finished ([[how-a-server-says-setup-is-finished]]) |
| Signed in, `next_step` names another step, known or not | The next-step page with "Setup goes on" |
| Signed in, `next_step` is `setup_code` or `account` | A problem, not a screen: "This page cannot show where setup stands", with the sentence "The server says you are signed in, but has no record that steps 1 and 2 of setup are done. Setup cannot go on from here. Ask whoever runs the server to search its log for the id below. Then press Try again.", the request's id and "Try again" |

Was, until 2026-11-29: "Claimed, signed in | The next open step; with none left, "setup is done"". Step E1 removed the "finished" screen and its words ("Setup is finished", "Every step of setup is done."). A ticket after the claim, or a sign-in before it, counts for nothing.

**The company's name.** The app shows it only when the answer says `claimed` and `signed_in` (`organisationFor`), and ignores `organisation_name` otherwise; the bar then reads "Setting up Observatory". The server sends no name to a browser that is not signed in either, so a fault of one side alone does not show the name to a stranger.

While it asks, the app shows a loading screen. When it cannot learn the state, it shows a problem screen with the sentence, the request's id on a line of its own, and "Try again". It asks again when the page is shown again, comes back from the browser's back and forward cache, or the computer wakes.

### Accessibility

- Each screen moves the keyboard focus to its heading, which is a stop of Tab only until it loses the focus.
- Loading and the result of "Try again" are said in a live region. "Try again" keeps its screen, its focus and its words, and says it is busy while it tries.
- The company's name, up to 200 characters, wraps in its own column beside the toggle.
- Contrast follows `PRODUCT.md`: every text pair passes 4.5:1. Text spacing does not: see Known issues.

### Capabilities

The app that ships (`app/nsh.json`) grants no network host and no application right: the browser app talks to its own origin, which needs no grant, and the macOS app's standard menu quits without the right. The test entries in `app/testing/` have an `nsh.json` of their own, which grants `observatory.test` alone, a name that no DNS answers (RFC 6761). `config.test.ts` holds both files to these rules.

### How development reaches a real server

The app's paths are relative to the page, and the claim cookie goes only to the page's own origin. NSH's development page (`nsh run app --target web`) has no proxy. So to run the app against a real server, put one proxy on one origin in front of both: the API's paths to `observatory-server`, every other path to NSH's development server. No helper for this is committed yet: [[dev-server-for-the-app]].

Since step B3 an install gives the packaged app and the API on one origin, so the app can be seen against a real server without a proxy: `observatory install --local --dir <folder>` and a browser at the printed address ([[images-and-start]]). On 2026-11-29 a fresh local install landed on "Enter your setup code" (step 1's placeholder), and after the printed code was sent, on "Create your account" (step 2's placeholder). The packaged app is the last build, not hot reload. Was "Against a real server today the app shows "not found", because `GET /api/v1/setup` comes with step E1" until 2026-11-29.

### Commands

| Command | What it does |
| --- | --- |
| `nsh check app` | The type check. The gate runs it |
| `nsh test app` | The tests, headless: no browser and no window. The gate runs it |
| `nsh run app` | A macOS window, with hot reload. It shows the desktop notice |
| `nsh run app --target web` | The browser app |

`nsh` must be the version `app/nsh.json` names, `0.7.2`. On a Mac: `brew install longbridge/tap/nsh`. On Linux: `curl -fsSL https://nsh.dev/install.sh | NSH_VERSION=v0.7.2 sh`. The first `nsh check` on a machine downloads TypeScript 7, about 9 MB, from the npm registry.

## Depends on

- NSH 0.7.2, the framework and the `nsh` command ([[nsh-cli-on-linux-ci]]).
- [[observatory-server]]: its API and its error codes, through the generated types. In an install the server serves the packaged app, which the server image's build makes with `nsh` 0.7.2 ([[deploy]]). Was "the server will serve the app (step B3)" until 2026-11-29.
- The fonts' licence, the SIL Open Font License 1.1 ([[open-font-licence-for-fonts]]). Since step B3 the shipped file of licence texts holds both fonts' OFL texts and NSH's own licence. It does not cover what NSH's browser runtime holds, because NSH publishes no licences for it ([[licences-of-the-nsh-runtime]], [[licence-texts-in-what-we-ship]], [[deploy]]). Was "The file of licence texts that step B3 makes must cover the fonts and NSH's runtime" until 2026-11-29.

## Key decisions

- [[install-and-claim-technical-choices]]: the server sends codes and the app owns the sentences (choice 9); types made by `ts-rs` and checked by the gate (choice 10); the passkey through NSH's page host script (choice 14).
- [[open-font-licence-for-fonts]]: Q's decision of 2026-11-29 on the fonts.
- [[app-shell-choices]]: the 37 choices of step F1. Proposed; Q reviews them before step D.
- [[company-name-before-sign-in]]: Q's decision of 2026-11-29: the name only for a signed-in browser.
- [[setup-state-choices]]: the choices of step E1, among them the vault page for no open step and the problem for impossible first steps. Proposed; Q reviews them before step D.

## Known issues

- **Text spacing (WCAG 2.2, success criterion 1.4.12) is not met.** NSH lays out text itself and does not re-wrap it when a person widens its spacing, so text is cut off. The app cannot fix it. This is a known gap against `PRODUCT.md`'s commitment to WCAG 2.2 AA: [[text-spacing-in-nsh]].
- Fixed on 2026-11-29 by step E1: `GET /api/v1/setup` exists, and a real install lands on step 1. The known issue read, until 2026-11-29: "`GET /api/v1/setup` does not exist until step E1. Against a real server the app shows its problem screen with "not found"."
- The names of steps 3 to 10 are the app's proposal. The shape of the setup state is the server's since step E1. Was "The shape of the setup state is a proposal, and so are the names of steps 3 to 10" until 2026-11-29.
- No server of phase 2 can say that setup is finished, so a signed-in person sees the vault page, itself a placeholder ([[how-a-server-says-setup-is-finished]]).
- What NSH's browser runtime holds has no licence texts in what ships ([[licences-of-the-nsh-runtime]]).
- Seen in a browser on 2026-11-29, on a real local install: the page asks for `/favicon.ico` and gets 404, and NSH's runtime logs "Unrecognized feature: 'web-share'". No content-policy violation was logged ([[images-and-start]]).
- Development against a real server needs a proxy on one origin, which nobody has committed yet ([[dev-server-for-the-app]]).
- The four landing screens are placeholders. Steps F2 to F5 build their forms.
- The app id is still `com.example.observatory`. It is set before the app is packaged for release.
- `nsh test app --target web` needs a Chrome, and has not been tried on Linux. The passkey button is unproven in Firefox ([[nsh-passkey-user-activation]]).
- The test entries in `app/testing/` cannot load the fonts of `app/assets/`, because an app may import only files inside its own folder. Their texts use the system font.
