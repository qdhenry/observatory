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
updated: 2026-11-30
sources:
  - app/setup/SetupCodeScreen.tsx
  - app/ui/TextField.tsx
  - app/ui/Sentence.tsx
  - app/api/setup-code-reading.json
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
  - "[[first-admin-after-the-claim]]"
  - "[[setup-code-screen]]"
  - "[[setup-code-screen-choices]]"
  - "[[first-account-with-a-passkey]]"
  - "[[first-account-choices]]"
  - "[[what-to-report-to-nsh]]"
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

Step F1 of [[install-and-claim]] built its shell ([[app-shell]]). Was "the NSH starter counter" until 2026-11-29. Step E1 replaced the app's own proposal of the setup state with the server's generated type ([[setup-state]]). Step F2 built step 1's form, the setup code ([[setup-code-screen]]).

## Responsibilities

- Ask the server where setup stands, and open the matching screen. Step 1, the setup code, is a form since step F2; the other three landing screens are placeholders that steps F3 to F5 fill. Was "The four landing screens are placeholders that steps F2 to F5 fill" until 2026-11-30.
- Take the setup code, and send it as the server reads it (step F2).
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
| `api/claim.ts` | `getStatus` and `claim`, the calls of setup's first step; since step F2 also `prepareCode`, `codeReading` and `LONGEST_TYPED` |
| `api/setup-code-reading.json` | How a typed setup code is read: its characters and 51 cases, which the server's tests and the app's both check. Since 2026-11-30 |
| `api/setupState.ts` | The reader of `GET /api/v1/setup`, the names of the ten steps, and the landing rules. It imports the generated `SetupState` (since step E1; was "The app's proposal for `GET /api/v1/setup`" until 2026-11-29) |
| `api/generated/` | TypeScript types made from the server's Rust types. Never edited by hand |
| `setup/` | `SetupApp` (asking and landing), `SetupShell` (the bar), `Screen`, and the screens |
| `ui/` | Buttons, the status line, moving the focus and announcing, the appearance, the fonts; since step F2 the field (`TextField.tsx`) and the sentence with a command (`Sentence.tsx`) |
| `desktop/DesktopNotice.tsx` | The macOS app's notice |
| `assets/fonts/` | DM Sans and DM Mono, with their licence texts |
| `testing/` | Entries that only tests open, with an `nsh.json` of their own |
| `*.test.ts`, `*.test.tsx` | The app's tests: 179 on the joined branch of steps D1 and F2 on 2026-11-30, by the coordinator's count (was 100 after step E1 on 2026-11-29, and 93 after F1 the same day) |

### Theme and fonts

The tokens are in `theme.json`: a light set and a dark set (background, foreground, card, primary, muted, accent, border, input, ring, heading, subtle, link, success, warning, the danger colours) and the radii. They are the prototype's design system, with the prototype's own contrast fixes: every text pair passes 4.5:1, and borders and the focus ring 3:1. Components use them through Tailwind classes. `PRODUCT.md` calls the prototype's system a starting point; a later identity replaces this one file.

Since step F2 the main button, pressed, takes a token of its own, `primary-pressed`: `#1e40af` in the light set and `#1d4ed8` in the dark, 8.72:1 and 6.70:1 against its white text. Until 2026-11-30 it took `primary` at 80% over the card, which measured 4.44:1 in the light theme, under WCAG 2.2's 4.5:1. `config.test.ts` measures each fill in both themes.

The app starts light. A "Dark theme" toggle in the bar switches, and the device keeps the choice.

| Font | File | Source | Version |
| --- | --- | --- | --- |
| DM Sans, every text | `DMSans-Variable.ttf` (one variable file) | google/fonts, `ofl/dmsans`, at a pinned commit | 4.004 |
| DM Mono, an id | `DMMono-Regular.ttf` | google/fonts, `ofl/dmmono`, at a pinned commit | 1.000 |

Each has its `OFL.txt` beside it (`OFL-DMSans.txt`, `OFL-DMMono.txt`), under Q's decision of 2026-11-29 ([[open-font-licence-for-fonts]]). The theme names a system font after each family. `ui/fonts.ts` lists the exact commits. The gate's licence check reads Rust crates only, so whoever adds a font checks its licence by hand.

### The wording file

`wording.ts` holds every sentence, in English, in plain words, with one word for one thing: "Observatory" is the product, "the server" is where it runs, "this page" is the app in the browser, "id" is the request's id, and "Try again" is the button. Every sentence of a failure names what to do.

`errorSentences` has one sentence for each of the server's 22 error codes (was 13 until 2026-11-30, when step D1 added nine for step 2). Its type requires every code of the generated `ErrorCode`, so a code without a sentence fails `nsh check app`; `wording.test.ts` fails a sentence that does not name its fix. A code the app does not know gets a safe sentence that says to reload the page, with the request's id.

**To add an error code:** one line in the server's `ApiError`, then `python3 -I scripts/check_generated_types.py --write`, then one sentence in `errorSentences`.

**The rules every sentence follows**, which `wording.test.ts` checks (since step F2):

- A failure names its fix, in a sentence that starts with an action word (Press, Reload, Wait, Check, Open, Ask, Note, Search, Sign in, Run, Type).
- One thing has one word: no "Observatory server", "the backend", "reply", "retry" or "identifier".
- Whole, short sentences, without jargon such as "error code" or "request id"; no two failures read the same.
- A label has one to three words; what is said while waiting ends in an ellipsis.
- A sentence about a field names the form's button: "Continue" at step 1, "Create a passkey" (`words.account.send`) at step 2. A problem that trying again can help names "Try again"; one that it cannot does not.
- A command to type stands between backticks, in pairs, and is `observatory` and a subcommand, such as `` `observatory setup-code` ``. `ui/Sentence.tsx` shows it in DM Mono.
- A sentence promises nothing that is not built: `claimed_by_you` promises no sign-in, which step D2 builds.

The nine sentences of step 2's codes (step D1) are written for step F3's form, under these rules ([[first-account-with-a-passkey]]).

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

The server's request and answer types, and its error codes, are made into TypeScript by `ts-rs` 12 and kept in `app/api/generated/`: `Status.ts`, `ClaimRequest.ts`, `ClaimAnswer.ts`, `ErrorBody.ts`, `ErrorDetail.ts`, `ErrorCode.ts`, `SetupState.ts` (since step E1), `AccountOptionsRequest.ts`, `AccountOptions.ts`, `AccountRequest.ts` and `AccountAnswer.ts` (since step D1; the passkey's options and credential are `Record<string, unknown>`), `errorCodes.ts` (the list of every code, which a test writes), and `setupStateRows.ts` (the JSON of the four rows of `GET /api/v1/setup` as the server writes them, which a test writes, since step E1). The app reads the server's JSON through them, so a Rust field that is renamed fails `nsh check app`.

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

### Step 1: the setup code

`setup/SetupCodeScreen.tsx`, since step F2 ([[setup-code-screen]]). Its choices are proposed in [[setup-code-screen-choices]].

**The form.** The heading "Enter your setup code", the line "Step 1 of 10. The install printed it on the server. It works for 24 hours, until the first account is made.", one field labelled "Setup code" with a hint, and one button, "Continue". The field takes what is typed or pasted as it is, shows it in DM Mono, and is not split into boxes. The return key sends too. One try runs at a time: while the server checks, the button reads "Checking…" and is busy, a line says "Checking the setup code…", the field is read-only, and nothing of the last answer stays on screen. The code goes in the body of one request, and nowhere else.

| The answer | Shown | The focus |
| --- | --- | --- |
| Right | The field is emptied; the app asks again where setup stands and opens step 2 | Step 2's heading |
| `setup_code_malformed`, `setup_code_wrong`, `setup_code_expired`; an empty field; more than the server reads; the same wrong code again | The error above the field, which is marked invalid and keeps the text | The field, its text selected |
| `already_claimed` | The field is emptied; the sign-in, with a boxed note that says why the person is there | The sign-in's heading |
| Any other | A problem under the field, which the button carries as its hint | The button |

- **Read once.** A sentence is read by the focus coming to what it describes, or, where the focus is there already, by an announcement. A click on the button leaves the focus in the field in a browser, so a field's error after a click is announced. The last announcement is emptied once it no longer holds.
- **"Try again" only where it can help:** after `busy`, `not_ready`, `internal`, `timeout`, no answer, or an answer that cannot be read. After any other problem the button keeps "Continue".
- **A wrong code is not sent again unchanged.** After `setup_code_wrong`, the same code as the server would read it (`codeReading`) is not sent, and the field says so. Only the server's "wrong" arms this.
- **A U.** A code with the letter U gets a sentence of its own: no code has it.
- **A ticket the browser did not keep.** When the server took the code but the browser then holds no ticket, a problem says to allow cookies and type the code again.
- **No step list.** The prototype's list of steps is not shown, because the server reports no state of a step; each screen's line says "Step N of 10.", from `SETUP_STEPS`.

**The reading of a typed code is defined once**, in `api/setup-code-reading.json`: the alphabet, the most characters (64), the wide forms of ASCII, the white space, the format and default-ignorable characters, the dashes, and 51 cases. The server's tests check `SetupCode::read` against it, and the app's tests check `prepareCode` and `codeReading` against it, every code point, and random texts. `prepareCode` folds the text with NFKC and drops white space and the characters that show no letter; it refuses only an empty text and one longer than 64 characters. The server judges every other form. Since 2026-11-30 (the joining of steps D1 and F2) the server reads at least as widely as the app cleans ([[observatory-server]]).

**The pieces later forms use** (`ui/`):

| Piece | What it is |
| --- | --- |
| `TextField.tsx` | The one field of steps F2 to F4. Above the field: the label, the error when there is one, and the hint. Its name is the label; its description the error, then the hint; an error marks it invalid. The error is told in bold words, and the red border only adds colour. It takes `readonly`, `masked`, `maxLength`, `keyboardType` and `code`, and gives a screen `hasFocus` and `focusAndSelect` |
| `Sentence.tsx` | A sentence of `wording.ts` whose command, between backticks, is shown in DM Mono without them; `plain` gives the sentence without them, for what is read out |
| `Button.tsx` | `PrimaryButton` takes a node reference and a hint; pressed, it takes `primary-pressed` |
| `ProblemMessage.tsx` | An alert unless the screen says otherwise; the request's id stands outside the alert |
| `StatusLine.tsx` | A boxed form, for a note such as the sign-in's |

**What NSH 0.7.2 cannot give a field**, as `TextField.tsx` records: a label tied to its input, as an HTML `<label>` is, so a click on the label does not move the focus; a pressable label, because NSH draws every view that takes presses as `role="button"`; a `name`, an `id` or a "required" state on an input. A form says in words which field may stay empty ([[what-to-report-to-nsh]]).

**What a real install shows now.** A fresh install lands on this form. On 2026-11-30, in a real local install, it took the printed code typed in small letters with a space, and opened step 2, whose screen is still a placeholder (step F3). With the account made through the API ([[first-account-with-a-passkey]]), the page landed on the vault page with the company's name in the bar.

### Accessibility

- Each screen moves the keyboard focus to its heading, which is a stop of Tab only until it loses the focus.
- Loading and the result of "Try again" are said in a live region. "Try again" keeps its screen, its focus and its words, and says it is busy while it tries.
- The company's name, up to 200 characters, wraps in its own column beside the toggle.
- Contrast follows `PRODUCT.md`: every text pair passes 4.5:1, and since step F2 the pressed main button too. Text spacing does not: see Known issues.
- A form (since step F2) moves the focus to where the person acts next: an error of a field to the field, any other problem to the button that tries again. Each sentence is read once. A field reads its error before its hint.
- The field and the button of step 1 are at least 44 points high at 390 and at 1440 points wide; a test holds it.

### Capabilities

The app that ships (`app/nsh.json`) grants no network host and no application right: the browser app talks to its own origin, which needs no grant, and the macOS app's standard menu quits without the right. The test entries in `app/testing/` have an `nsh.json` of their own, which grants `observatory.test` alone, a name that no DNS answers (RFC 6761). `config.test.ts` holds both files to these rules.

### How development reaches a real server

The app's paths are relative to the page, and the claim cookie goes only to the page's own origin. NSH's development page (`nsh run app --target web`) has no proxy. So to run the app against a real server, put one proxy on one origin in front of both: the API's paths to `observatory-server`, every other path to NSH's development server. No helper for this is committed yet: [[dev-server-for-the-app]].

Since step B3 an install gives the packaged app and the API on one origin, so the app can be seen against a real server without a proxy: `observatory install --local --dir <folder>` and a browser at the printed address ([[images-and-start]]). On 2026-11-29 a fresh local install landed on "Enter your setup code" (step 1's placeholder), and after the printed code was sent, on "Create your account" (step 2's placeholder). On 2026-11-30 step 1 was its form, and took the printed code ([[setup-code-screen]]). The packaged app is the last build, not hot reload. Was "Against a real server today the app shows "not found", because `GET /api/v1/setup` comes with step E1" until 2026-11-29.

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
- [[setup-code-screen-choices]]: the 32 choices of step F2: the form, the reading of a typed code, the focus, the words, the field. Proposed, for review before phase 2 ends.
- [[first-account-choices]]: the choices of step D1. The fields go with the options request (choice 32), which shapes step F3's form. Proposed.

## Known issues

- **Text spacing (WCAG 2.2, success criterion 1.4.12) is not met.** NSH lays out text itself and does not re-wrap it when a person widens its spacing, so text is cut off. The app cannot fix it. This is a known gap against `PRODUCT.md`'s commitment to WCAG 2.2 AA: [[text-spacing-in-nsh]].
- Fixed on 2026-11-29 by step E1: `GET /api/v1/setup` exists, and a real install lands on step 1. The known issue read, until 2026-11-29: "`GET /api/v1/setup` does not exist until step E1. Against a real server the app shows its problem screen with "not found"."
- The names of steps 3 to 10 are the app's proposal. The shape of the setup state is the server's since step E1. Was "The shape of the setup state is a proposal, and so are the names of steps 3 to 10" until 2026-11-29.
- No server of phase 2 can say that setup is finished, so a signed-in person sees the vault page, itself a placeholder ([[how-a-server-says-setup-is-finished]]).
- What NSH's browser runtime holds has no licence texts in what ships ([[licences-of-the-nsh-runtime]]).
- Seen in a browser on 2026-11-29, on a real local install: the page asks for `/favicon.ico` and gets 404, and NSH's runtime logs "Unrecognized feature: 'web-share'". No content-policy violation was logged ([[images-and-start]]).
- Development against a real server needs a proxy on one origin, which nobody has committed yet ([[dev-server-for-the-app]]).
- Fixed in part on 2026-11-30 by step F2: step 1 is its form. Step 2, the sign-in and the vault page are still placeholders; steps F3 to F5 build them. The known issue read, until 2026-11-30: "The four landing screens are placeholders. Steps F2 to F5 build their forms."
- NSH 0.7.2 keeps a pointer to a removed input with the text it held, keeps the last announcement in a live region, draws every pressable view as a button, and has no way to tie a label to an input, nor a `name`, `id` or "required" on one. The app works around what it can ([[what-to-report-to-nsh]]).
- What no test reads was checked by hand in Chrome in step F2: the field's `aria-invalid`, the selection of its text, that a click on the button leaves the focus in the field, the button's hint, and what stays in the page's memory. A test named "(headless only)" proves nothing under `--target web`.
- The prototype's list of setup's steps is not shown, until a server reports each step's state ([[setup-code-screen-choices]], choice 27).
- The app id is still `com.example.observatory`. It is set before the app is packaged for release.
- `nsh test app --target web` needs a Chrome, and has not been tried on Linux. The passkey button is unproven in Firefox ([[nsh-passkey-user-activation]]).
- The test entries in `app/testing/` cannot load the fonts of `app/assets/`, because an app may import only files inside its own folder. Their texts use the system font.
