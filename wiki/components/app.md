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
updated: 2026-12-02
sources:
  - app/setup/SignInScreen.tsx
  - app/setup/signInFlow.ts
  - app/setup/ResetScreen.tsx
  - app/setup/resetFlow.ts
  - app/setup/SignedIn.tsx
  - app/setup/holding.ts
  - app/api/signIn.ts
  - app/setup/AccountScreen.tsx
  - app/setup/accountFlow.ts
  - app/setup/problems.ts
  - app/web/host.js
  - app/api/passkeys.ts
  - app/api/account.ts
  - app/testing/fakePasskeys.js
  - app/testing/no-host/nsh.json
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
  - app/desktop/DesktopNotice.tsx
  - app/assets/icon.py
  - app/ui/StatusLine.tsx
  - app/setup/Screen.tsx
  - app/setup/SetupShell.tsx
  - app/ui/Button.tsx
  - app/ui/ProblemMessage.tsx
  - app/wording.test.ts
  - app/web/host.d.ts
  - app/testing/focus.ts
  - app/testing/headless.ts
  - git show 9ebd973
related:
  - "[[the-record]]"
  - "[[phase-2-open-points]]"
  - "[[install-guide]]"
  - "[[account-screen]]"
  - "[[account-screen-choices]]"
  - "[[sign-in-and-out]]"
  - "[[sign-in-choices]]"
  - "[[sign-in-options-in-a-signed-cookie]]"
  - "[[firefox-in-the-first-release]]"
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
  - "[[emergency-rule]]"
  - "[[emergency-rule-and-reset-decisions]]"
  - "[[emergency-rule-choices]]"
  - "[[reset-choices]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[reset-options-held-by-two-browsers]]"
  - "[[sign-in-screen]]"
  - "[[sign-in-screen-choices]]"
  - "[[what-comes-after]]"
  - "[[what-comes-after-choices]]"
  - "[[app-tests-in-a-real-browser]]"
  - "[[browser-test-of-the-install]]"
  - "[[browser-test-choices]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[invisible-characters-in-names-and-emails]]"
  - "[[keys-and-sign-in]]"
  - "[[macos-app-link-scheme-app-id-and-session-hand-over]]"
  - "[[phase-2-leftovers]]"
  - "[[fonts-in-the-app-test-entries]]"
  - "[[small-choices-left-by-phase-2]]"
  - "[[interviews]]"
  - "[[unit-home-and-the-first-screens-beyond-setup]]"
  - "[[checklist-records-and-sample-unit]]"
  - "[[the-desk-for-setup-questions-and-its-place-in-the-app]]"
tags:
  - app
  - nsh
  - front-end
  - phase-2
---

## Purpose

The app is what a person sees: setup, sign-in, and later every screen of Observatory. It is one NSH app, written in TSX, that runs in the browser and as a macOS app (`PRODUCT.md`, [[product-facts]]). In an install the server serves the browser app at its root, on the API's own address, since step B3 ([[images-and-start]], [[observatory-server]]). Was "the server will serve the browser app on the API's own address (step B3)" until 2026-11-29.

Step F1 of [[install-and-claim]] built its shell ([[app-shell]]). Was "the NSH starter counter" until 2026-11-29. Step E1 replaced the app's own proposal of the setup state with the server's generated type ([[setup-state]]). Step F2 built step 1's form, the setup code ([[setup-code-screen]]). Step F3 built step 2's form, the first account, and the page host script that makes its passkey ([[account-screen]]). Step F4 built the sign-in, with the recovery code and the reset code, and the sign-out ([[sign-in-screen]]). Step F5 built the vault's page, which a signed-in person sees in phase 2, the desktop notice as a screen, and the page's icon ([[what-comes-after]]).

On 2026-12-02, step G2 checked this page line by line against the code in `app/` at `9ebd973`, the last commit that changed `app/`. Each correction keeps the old value beside it. What the check could not check is the last bullet of Known issues.

## Responsibilities

- Ask the server where setup stands, and open the matching screen. Step 1, the setup code, is a form since step F2, and step 2, the account, since step F3; the sign-in is a screen since step F4, and the page of a signed-in person, the vault's page, is finished since step F5. Was "and the next step is a placeholder that step F5 fills" until step F5, on 2026-12-01. Was "the sign-in and the next step are placeholders that steps F4 and F5 fill" until step F4, on 2026-12-01. Was "the other three landing screens are placeholders that steps F3 to F5 fill" until 2026-12-01. Was "The four landing screens are placeholders that steps F2 to F5 fill" until 2026-11-30.
- Take the setup code, and send it as the server reads it (step F2).
- Take the person's name, work email and the company's name, make a passkey through the page host script, and send it, which creates the first account (step F3).
- Sign a person in with the passkey, and with a recovery code when the server asks for one; make a new passkey with a reset code; say who is signed in, and sign the person out (step F4).
- Hold every sentence a person reads, and turn the server's error codes into sentences.
- Call the server through one client, whose every request ends in one of six outcomes.
- Carry the theme, light and dark, and the two fonts.
- In the macOS app, show one notice that points to the browser (phase 2). Since step F5 it is a screen in setup's shell.
- Name the browser page's icon (since step F5).

It deliberately does not:

- Take a sentence from the server. The server sends codes ([[observatory-server]]).
- Reach any host but the origin that served the page.
- Reach the page it runs in, but for the four passkey functions that `nsh.json` grants by name (three since step F3; four since step F4, with `passkey.get`).

## Interfaces

### Structure of `app/`

| Path | Holds |
| --- | --- |
| `App.tsx` | The entry. In a browser it opens setup; the macOS app shows the desktop notice |
| `nsh.json` | The app's configuration: `nsh` pinned at `=0.7.2`, light by default, the theme file, and no network host. Since step F3 also `web.host`, which names the page host script, and `capabilities.host`, which grants three names of it; four since step F4. Since step F5 also `icon.web`, the browser app's icon. The id is still `com.example.observatory` |
| `theme.json` | The design tokens, light and dark |
| `wording.ts` | Every sentence a person reads |
| `api/client.ts` | The one module that calls the server |
| `api/claim.ts` | `getStatus` and `claim`, the calls of setup's first step; since step F2 also `prepareCode`, `codeReading` and `LONGEST_TYPED` |
| `api/account.ts` | `requestOptions` and `createAccount`, the calls of setup's second step; `lightCheck`, `trimmed`, `LONGEST` and `NEW_OPTIONS_BEFORE_SECONDS`. Since step F3 |
| `api/passkeys.ts` | The app's side of the page host script: `pagePasskeys`, the three names, and the eight outcomes. Since step F3. Since step F4: four names, with `get`, and nine outcomes, with `signed` |
| `api/signIn.ts` | The calls of the sign-in, the sign-out and the reset: `requestSignInOptions`, `signIn`, `getMe`, `signOut`, `requestResetOptions` and `resetPasskey`; `LONGEST_RECOVERY_CODE`. Since step F4 |
| `web/host.js`, `web/host.d.ts` | The page host script: the part that runs in the page itself, outside NSH, and makes passkeys; and its types. Since step F3. Since step F4 it also asks a passkey for its answer to a sign-in |
| `api/setup-code-reading.json` | How a typed setup code is read: its characters and 51 cases, which the server's tests and the app's both check. Since 2026-11-30 |
| `api/setupState.ts` | The reader of `GET /api/v1/setup`, the names of the ten steps, and the landing rules. It imports the generated `SetupState` (since step E1; was "The app's proposal for `GET /api/v1/setup`" until 2026-11-29) |
| `api/generated/` | TypeScript types made from the server's Rust types. Never edited by hand |
| `setup/` | `SetupApp` (asking and landing), `SetupShell` (the bar), `Screen` (a screen's heading and line, and `Card`), and the screens: `SetupCodeScreen.tsx` (step 1's form, since step F2) and `screens.tsx` (the loading screen, the problem screen, and the page of a signed-in person). Since step F3: `AccountScreen.tsx` (step 2's form), `accountFlow.ts` (what step 2 does, apart from how it looks) and `problems.ts` (the sentence for a problem of a request). Since step F4: `SignInScreen.tsx` and `signInFlow.ts` (the sign-in), `ResetScreen.tsx` and `resetFlow.ts` (the reset), `SignedIn.tsx` (who is signed in, and the sign-out), `holding.ts` (what the three flows that use a passkey share), and `shownAgain.ts` (the signal that the page is shown again) |
| `ui/` | Buttons (`Button.tsx`), the status line (`StatusLine.tsx`), a problem's message (`ProblemMessage.tsx`), moving the focus and announcing (`attention.ts`), the appearance (`appearance.ts`), the fonts (`fonts.ts`); since step F2 the field (`TextField.tsx`) and the sentence with a command (`Sentence.tsx`) |
| `desktop/DesktopNotice.tsx` | The macOS app's notice. Since step F5 a screen in setup's shell |
| `assets/fonts/` | DM Sans and DM Mono, with their licence texts |
| `assets/icon.png`, `assets/icon.py` | The browser app's icon, 1024 pixels square, and the script that draws it. Since step F5 |
| `testing/` | Entries that only tests open, with an `nsh.json` of their own: `WebApp.tsx` (setup with the tests' origin), `ClientProbe.tsx` (one request through the client, its outcome shown as JSON) and `ScreenProbe.tsx` (where the focus goes when a screen appears). Helpers: `origin.ts` (the tests' origin and the addresses of the routes), `headless.ts` (for a test that holds headless only) and `focus.ts` (`focusIsIn`, the one probe of where the focus is, since `9ebd973`). Since step F3: `fakePasskeys.js` with its types `fakePasskeys.d.ts`, a stand-in for the page host script that never touches a real authenticator, and `no-host/` (`NoHostApp.tsx` and an `nsh.json`), a test app that reaches step 2 where passkeys cannot be made |
| `tsconfig.json`, `.gitignore` | The type check's settings, which extend the file that `nsh` writes into `.nsh/`; git leaves out `.nsh/` and `target/`. Added to this table on 2026-12-02 |
| `*.test.ts`, `*.test.tsx` | The app's tests, in 16 files: `App.test.tsx`, `config.test.ts`, `wording.test.ts`, `web/host.test.ts`, five in `api/` (`account`, `claim`, `client`, `setupState`, `signIn`) and seven in `setup/` (`SetupApp`, `SetupCodeScreen`, `AccountScreen`, `SignInScreen`, `accountFlow`, `signInFlow`, `resetFlow`). 515 tests in 17 files on 2026-12-02, with the five of `ui/Sentence.test.tsx` ([[phase-2-leftovers]]); was 510 tests on `9ebd973` on 2026-12-01, by the report of the agent that ran each file under `--target web` ([[app-tests-in-a-real-browser]]). The check of 2026-12-02 did not run them, and the files alone do not give the number: 409 tests are written out, and loops make the others. Was 507 after step F5 on 2026-12-01 (`995065b`), by the builder's report of the gate in its worktree. Was 480 after the fixes of step F4 (`de82dd5`). Was 456 on the joined branch of steps D3, D4 and F4 on 2026-12-01 (`a7f3fbc`), in the gate on Q's Mac. Was 304 after steps D2 and F3 and the review's fixes on 2026-12-01 (`8f4f9a5`), by the coordinator's count; 285 on the joined branch before the fixes (`369fdac`). Was 179 on the joined branch of steps D1 and F2 on 2026-11-30, by the coordinator's count (was 100 after step E1 on 2026-11-29, and 93 after F1 the same day) |

### Theme and fonts

The tokens are in `theme.json`: a light set and a dark set (background, foreground, card, primary, muted, accent, border, input, ring, heading, subtle, link, success, warning, the danger colours) and the radii. The file also holds the tokens `card-foreground`, `popover`, `popover-foreground`, `secondary`, `secondary-foreground`, `muted-foreground`, `accent-foreground`, `destructive`, `primary-foreground` and `primary-pressed`. The radii are 6 pixels (`radius`), 14 for a card (`radius-card`) and 10 for a note (`radius-note`). They are the prototype's design system, with the prototype's own contrast fixes: every text pair passes 4.5:1, and borders and the focus ring 3:1. Components use them through Tailwind classes. `PRODUCT.md` calls the prototype's system a starting point; a later identity replaces this one file.

Since step F2 the main button, pressed, takes a token of its own, `primary-pressed`: `#1e40af` in the light set and `#1d4ed8` in the dark, 8.72:1 and 6.70:1 against its white text. Until 2026-11-30 it took `primary` at 80% over the card, which measured 4.44:1 in the light theme, under WCAG 2.2's 4.5:1. `config.test.ts` measures each fill in both themes: at rest (`primary`), hovered (`primary` at 90% over the card) and pressed.

Since step F5, `config.test.ts` holds the contrast of every pair of the theme that a screen of setup draws, in both themes, worked out from the values in `theme.json` by WCAG's formula. Until 2026-12-01 only the main button's fills were measured by a test, and the other pairs were checked by hand.

| Kind | Pairs | Limit |
| --- | --- | --- |
| Text on what is behind it | 13: `foreground` on `background`, `card`, `accent` and `muted`; `heading` on `background`, `card` and `accent`; `subtle` on `background` and `card`; `danger-foreground` on `danger-surface` and `card`; `primary-foreground` on `primary` and `primary-pressed` | 4.5:1 |
| A control's boundary, a focus ring, or a mark | 8: `input` on `card` and `background`; `danger-border` on `card` and `danger-surface`; `ring` on `background` and `card`; `success` on `card`; `primary` on `background` | 3:1 |

The lowest text pair is the main button's white on `primary`: 6.70 in the light theme and 5.17 in the dark. The lowest boundary in the light theme is a field's border, `input`, 4.55 on `background`. In the dark theme it is a boxed note's border, `primary` on `background`, 3.94, which passes 3:1; a field's border, `input` on `card`, is 4.51 there. Was "The lowest boundary is a field's border, `input`: 4.55 on `background` in the light theme and 4.51 on `card` in the dark" until 2026-12-02, when the check of step G2 worked all 8 boundary pairs out from `theme.json`. A second test pins four values (6.70, 5.17, 4.55 and 4.51), so that a change of them is seen. It does not pin 3.94, and its comment still calls 4.51 the lowest boundary of the dark theme. Since a later change of 2026-12-02 that test finds the lowest text pair and the lowest boundary of each theme itself, pins each pair with its ratio (3.94 among them), holds each above its limit, and pins 4.51 as a field's border on the card; its comment says the same.

The app starts light. A "Dark theme" toggle in the bar switches, and the device keeps the choice.

| Font | File | Source | Version |
| --- | --- | --- | --- |
| DM Sans, every text | `DMSans-Variable.ttf` (one variable file) | google/fonts, `ofl/dmsans`, at a pinned commit | 4.004 |
| DM Mono, an id | `DMMono-Regular.ttf` | google/fonts, `ofl/dmmono`, at a pinned commit | 1.000 |

Each has its `OFL.txt` beside it (`OFL-DMSans.txt`, `OFL-DMMono.txt`), under Q's decision of 2026-11-29 ([[open-font-licence-for-fonts]]). The theme names a system font after each family. `ui/fonts.ts` lists the exact commits. The gate's licence check reads Rust crates only, so whoever adds a font checks its licence by hand.

### The wording file

`wording.ts` holds every sentence, in English, in plain words, with one word for one thing: "Observatory" is the product, "the server" is where it runs, "this page" is the app in the browser, "id" is the request's id, and "Try again" is the button. Every sentence of a failure names what to do.

`errorSentences` has one sentence for each of the server's 31 error codes (was 27 earlier on 2026-12-01, before steps D3 and D4 added four for the recovery code and the reset; was 22 until 2026-12-01, when step D2 added five for the sign-in; was 13 until 2026-11-30, when step D1 added nine for step 2). Its type requires every code of the generated `ErrorCode`, so a code without a sentence fails `nsh check app`; `wording.test.ts` fails a sentence that does not name its fix. A code the app does not know gets a safe sentence that says to reload the page, with the request's id.

**To add an error code:** one line in the server's `ApiError`, then `python3 -I scripts/check_generated_types.py --write`, then one sentence in `errorSentences`.

**The rules every sentence follows**, which `wording.test.ts` checks (since step F2):

- A failure names its fix, in a sentence that starts with an action word (Press, Reload, Wait, Check, Open, Ask, Note, Search, Sign in, Run, Type).
- One thing has one word: no "Observatory server", "the backend", "reply", "retry" or "identifier". The test also refuses "the system" and "reference", and the word "Observatory" in any sentence of a failure: a failure is the server's or this page's (added to this list on 2026-12-02).
- Whole, short sentences, without jargon such as "error code" or "request id"; no two failures read the same. "Short" is 20 words at most to a sentence. The other words the test refuses are "api", "http", "endpoint", "status code", "json", "exception", "null", "undefined", "stack" and "payload". The server's `timeout` and an answer that never came read the same on purpose.
- A label has one to three words, the first with a capital and the others without; what is said while waiting ends in an ellipsis.
- A sentence about a field names the form's button: "Continue" at step 1, "Create a passkey" (`words.account.send`) at step 2, and since step F4 "Sign in" (`words.signIn.send`) at the sign-in and "Check the code" (`words.reset.check`) at the reset. A problem that trying again can help names "Try again"; one that it cannot does not.
- A command to type stands between backticks, in pairs, and is `observatory` and a subcommand, such as `` `observatory setup-code` ``. `ui/Sentence.tsx` shows it in DM Mono, on one line (since 2026-12-02).
- A sentence promises nothing that is not built. Since step F4 built the sign-in, `claimed_by_you` says to sign in with the passkey just made. Until 2026-12-01 this rule read: `claimed_by_you` promises no sign-in. The server signs a person in since step D2, but the app's sign-in screen is step F4; F4 changes the sentence. Was "`claimed_by_you` promises no sign-in, which step D2 builds" until 2026-12-01. Step 2's own words promise none either, and a test holds them to it.
- The sentences of the sign-in (step D2) name "Try again" where trying again can help, and never say whether a passkey exists.

The nine sentences of step 2's codes (step D1) are written for step F3's form, under these rules ([[first-account-with-a-passkey]]).

Changed with step F3 on 2026-12-01 ([[account-screen]]):

- `busy` reads "The server is busy with other requests, and did not finish yours. Wait a moment, then press Try again." It read "The server is busy checking other setup codes, and did not check yours. Wait a moment, then press Try again." until then; any step that waits for the same lock can answer it.
- `passkey_expired` reads "The server no longer holds this page's passkey request, as after a restart. This page has asked for a new one. Press Try again." It listed three causes until then; step 2 never uses a request with fewer than 5 minutes left, so the server lost it.
- A button reads "Try again" only under a sentence that says to press Try again (`namesRetry` in `setup/accountFlow.ts`), so the wording file decides both.

The five sentences of the sign-in's codes (step D2) are written for step F4's screen ([[sign-in-and-out]]).

Changed with step F4 on 2026-12-01 ([[sign-in-screen]]); the file's comments keep each old wording:

- `claimed_by_you` reads "Your account was created, but this page did not get the server's answer, so you are not signed in. Reload the page, then sign in with the passkey you just made." It ended "Keep the passkey you just made: the account has no other. Reload the page to see where setup stands." until then.
- `recovery_code_required` reads "While single sign-on works, this account needs a code from its recovery kit as well as the passkey. Type one of the codes, then press Sign in." It ended "This version of the server cannot take one yet. Ask whoever runs the server to update it." until then.
- Four new sentences, for `recovery_code_wrong`, `reset_code_malformed`, `reset_code_wrong` and `reset_code_expired`. Each is a field's error. The first three name their form's button; `reset_code_expired` names the command that makes a new code, `observatory reset-admin`. None says Try again.
- The sign-in's note after step 2 says "Sign in with the passkey you just made", and the line beside step 2's button says "signs you in", as the prototype does. Both promised no sign-in until then.
- `namesRetry` is in `setup/holding.ts` since then; the bullet above names its old place. The comments of `wording.ts` name `setup/holding.ts` for it and for `PROMPT_LIMIT_MS` since 2026-12-02, and call the status line "the line under the button".

Changed with step F5 on 2026-12-01 ([[what-comes-after]]); the file's comments keep each old wording:

- The vault page's title reads "The first two steps of setup are done", and its line "Step 3 of 10. The next step, the vault, comes with a later version of Observatory." They read "Next: where Observatory keeps keys and passwords" and "Step 3 of 10. Setup goes on with the vault." until then: setup does not go on in this version.
- A new group, `words.after`, holds the rest of the vault's page: the list's name, the three steps with their sentences, and how to come back.
- `words.screens.later.noScreen` reads "This page has no screen for the next step of setup. Reload the page, which loads the version the server has." It took the place of `words.screens.notBuilt`, "This part is not built yet."
- The desktop notice's line reads "This version of the desktop app cannot sign in yet.", and it has two new sentences, `open` and `where`. Until then the line read "This release of the desktop app cannot sign in yet. Open the server's address in a web browser to set up Observatory." "Version" is the one word, as on the vault's page.
- Four more rules, which `wording.test.ts` checks for these sentences: none names a date, says "soon" or "will", or says that something is not built; the vault's page does not say that setup goes on; the desktop notice holds no address; neither page says "release".

**The browser test presses by these words** (since step G1, 2026-12-01, [[browser-test-of-the-install]]). The browser test of the installed product finds each field and button by its role and its name in the accessibility tree. It looks for five textboxes ("Setup code", "Your name", "Work email", "Company name", "Reset code") and seven buttons ("Continue", "Create a passkey", "Sign out", "Sign in", "I have a reset code", "Check the code", "Try again"), and for the text that starts "Signed in as". Since 2026-12-02 it also waits for the heading "Create your account" (`screens.account.title`), which must still be there after the return key at step 2. `scripts/browser_test.py` lists each name with its key of `words`, such as `account.send` and `reset.create` for "Create a passkey". The gate's self-test `scripts/tests/test_browser_test.py` reads those keys in this file, so a renamed field or button fails the gate until the test is changed with it ([[back-end-gate]]). The self-test reads the object `words` by its lines, as the formatter lays them out: one key to a line, two spaces deeper for each level.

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

It reads at most 64 KiB of a body. A reader that throws counts as a wrong shape. The client has two calls, `get` and `post`. Each asks for JSON (`accept: application/json`), and `post` sends its body as JSON. The server stops a request after 30 seconds and answers `timeout`, so the client's 35 seconds let that answer arrive. The request id of an `error` is the body's, or the `x-request-id` header's when the body's is empty. In the browser the origin is the page's own, so paths stay relative and cookies go with every request (`credentials: "same-origin"`). Headless tests give the origin `http://observatory.test`.

### Generated types

The server's request and answer types, and its error codes, are made into TypeScript by `ts-rs` 12 and kept in `app/api/generated/`: `Status.ts`, `ClaimRequest.ts`, `ClaimAnswer.ts`, `ErrorBody.ts`, `ErrorDetail.ts`, `ErrorCode.ts`, `SetupState.ts` (since step E1), `AccountOptionsRequest.ts`, `AccountOptions.ts`, `AccountRequest.ts` and `AccountAnswer.ts` (since step D1; the passkey's options and credential are `Record<string, unknown>`), `NoFields.ts`, `SignInOptions.ts`, `SignInRequest.ts`, `SignInAnswer.ts` and `Me.ts` (since step D2; step F4's screens read them since 2026-12-01, and `SignInRequest` has the optional `recovery_code` since step D3), `ResetOptionsRequest.ts` and `ResetRequest.ts` (since step D4), `errorCodes.ts` (the list of every code, which a test writes), and `setupStateRows.ts` (the JSON of the four rows of `GET /api/v1/setup` as the server writes them, which a test writes, since step E1). The app reads the server's JSON through them, so a Rust field that is renamed fails `nsh check app`.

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
| Signed in, `next_step` is `vault` | The vault's page: "The first two steps of setup are done", "Step 3 of 10. The next step, the vault, comes with a later version of Observatory." Was "Next: where Observatory keeps keys and passwords", "Step 3 of 10. Setup goes on with the vault." until step F5, on 2026-12-01 |
| Signed in, `next_step` is `null` | The same vault page (`STEP_AFTER_THE_SERVERS`). In phase 2 this is what a signed-in person sees, because no server of phase 2 can say that setup is finished ([[how-a-server-says-setup-is-finished]]) |
| Signed in, `next_step` names another step, known or not | The next-step page with "Setup goes on". Since step F5 its card says that this page has no screen for the step, and to reload the page |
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
- **A U.** A code with the letter U gets a sentence of its own, once the server answers `setup_code_malformed` for it: no code has it.
- **A ticket the browser did not keep.** When the server took the code but the browser then holds no ticket, a problem says to allow cookies and type the code again.
- **No step list.** The prototype's list of steps is not shown, because the server reports no state of a step; each screen's line says "Step N of 10.", from `SETUP_STEPS`.

**The reading of a typed code is defined once**, in `api/setup-code-reading.json`: the alphabet, the most characters (64), the wide forms of ASCII, the white space, the format and default-ignorable characters, the dashes, and 51 cases. The server's tests check `SetupCode::read` against it, and the app's tests check `prepareCode` and `codeReading` against it, every code point, and random texts. `prepareCode` folds the text with NFKC and drops white space and the characters that show no letter; it refuses only an empty text and one longer than 64 characters. The server judges every other form. Since 2026-11-30 (the joining of steps D1 and F2) the server reads at least as widely as the app cleans ([[observatory-server]]).

**The pieces later forms use** (`ui/`):

| Piece | What it is |
| --- | --- |
| `TextField.tsx` | The one field of steps F2 to F4. Above the field: the label, the error when there is one, and the hint. Its name is the label; its description the error, then the hint; an error marks it invalid. The error is told in bold words, and the red border only adds colour. It takes `readonly`, `masked`, `maxLength`, `keyboardType` and `code`, and gives a screen `hasFocus` and `focusAndSelect`. It also takes `long`, and gives a screen `focus`, which puts the caret at the text's end and selects nothing (added to this row on 2026-12-02). A field is at least 44 points high. A field with `code` is in DM Mono, at least 52 points high and 300 points wide at most; with `long` too, as the recovery code's, 340 points. Since step F5 an email field in a browser takes the focus and no selection (see "The email field" below) |
| `Sentence.tsx` | A sentence of `wording.ts` whose command, between backticks, is shown in DM Mono without them; `plain` gives the sentence without them, for what is read out. Since 2026-12-02 a command stays on one line: when the laid-out lines hold a command on none of them whole, a line break takes the place of the space before it (`cutCommands`, `partsWithBreaks`). The break holds for the sentence and the window width it was found for. The test entry `testing/SentenceProbe.tsx` shows every sentence with a command and its laid-out lines, for `ui/Sentence.test.tsx` |
| `Button.tsx` | `PrimaryButton` takes a node reference and a hint; pressed, it takes `primary-pressed`. `SecondaryButton` is any other action, and `ToggleButton` the theme toggle. Each is at least 44 points high and wide, and shows a ring when it has the keyboard focus. A busy button still takes presses and keeps the focus; its screen ignores a press meanwhile |
| `ProblemMessage.tsx` | An alert unless the screen says otherwise; the request's id stands outside the alert. Since 2026-12-01 it is 560 points wide at most, wherever it is drawn |
| `StatusLine.tsx` | A boxed form, for a note such as the sign-in's. Since step F5 a boxed note is 560 points wide at most, and an empty line is out of its parent's layout |

**What NSH 0.7.2 cannot give a field**, as `TextField.tsx` records: a label tied to its input, as an HTML `<label>` is, so a click on the label does not move the focus; a pressable label, because NSH draws every view that takes presses as `role="button"`; a `name`, an `id` or a "required" state on an input. A form says in words which field may stay empty ([[what-to-report-to-nsh]]).

**The email field.** Since step F5 (2026-12-01), a field with `keyboardType="email-address"` in a browser takes the focus and no selection: `focusAndSelect` and `focus` of `TextField` leave the selection out there, and the browser puts the caret at the field's end. Why: NSH 0.7.2 draws `<input type="email">` for such a field, a browser throws when an email field is given a selection (`setSelectionRange`), and NSH's page stops for good on that throw ("RefCell already borrowed"). Until then the return key in step 2's first field, and an email that the server refused, each ended the page in a real browser. In the macOS app, and in every other field, a field gets its selection as before. A headless test cannot see the fault; `nsh test --target web` can ([[app-tests-in-a-real-browser]], [[what-to-report-to-nsh]], gap 9).

**What a real install shows now.** A fresh install lands on this form. On 2026-11-30, in a real local install, it took the printed code typed in small letters with a space, and opened step 2, whose screen is still a placeholder (step F3). With the account made through the API ([[first-account-with-a-passkey]]), the page landed on the vault page with the company's name in the bar.

Since steps F3 to F5 no screen is a placeholder, so the paragraph above is history. By the record of step G1 ([[browser-test-of-the-install]]), a real Chrome (version 158) went through a real local install on Q's Mac, at `45b342e` and again at `3bfa6df`: step 1, step 2 with a passkey of the browser's virtual authenticator, the page with "Sign out" and "Signed in as", the sign-out, the sign-in and the reset. The check of step G2 did not run an install.

### Step 2: the first account

`setup/AccountScreen.tsx` and `setup/accountFlow.ts`, since step F3 ([[account-screen]]). Its choices are proposed in [[account-screen-choices]].

**The form.** The heading "Create your account", the line "Step 2 of 10. You become the first org admin. Later this is the emergency account.", the line "All three fields are needed.", three fields one under the other ("Your name", "Work email" with the hint "Your passkey is saved under this address.", "Company name"), one button, "Create a passkey", a line beside it, and the prototype's boxed note about the emergency account. The fields take 200, 254 and 200 characters, as the server does. The return key moves to the next field, and presses the button from the last. The button is never disabled. The fields ask the browser's autofill for a name, an email and an organisation, and the email field asks for the email keyboard. The line beside the button is `words.account.passkeyNote`. What the form says as it works (`words.account.preparing`, `ready`, `makingPasskey`, `creatingAccount`, `cancelled`, `noAnswer`) is a status line under the button and that line.

**The order that keeps the press alive.** A browser makes a passkey only in answer to the person's own press, and work that waits after the press uses the press up ([[nsh-passkey-user-activation]]).

| Rule | Value |
| --- | --- |
| When the options are asked for | Before the press: once the three fields pass the app's light checks, and again after each change, once the typing has rested 400 milliseconds (`SETTLE_MS`) or the person leaves the field |
| One request at a time | From the moment a request goes out, the app holds no options until its answer comes. An answer for fields that have changed since is dropped |
| How long options are held | While more than 300 of their seconds are left (`NEW_OPTIONS_BEFORE_SECONDS`), by the wall clock and the page's monotonic clock, whichever has run further |
| Options that come with 300 seconds or fewer | Not used: step 1 again, with a note |
| The press | Calls the page host script first, with nothing awaited before it, and only with options for exactly the fields as they are. Without them it makes no passkey: it asks for them and says so, or says what a field needs |
| While the browser makes the passkey, and the server creates the account | Nothing is fetched; the fields are read-only; the button reads "Waiting…", then "Creating…"; another press does nothing |
| The browser's prompt | The page waits for it without a time limit of NSH's. The flow waits 330 seconds (`PROMPT_LIMIT_MS`), then closes the prompt and takes the fields back |
| After the server's answer to the claim | The options are used up, whatever it said: new ones are fetched at once |

**The light check** (`lightCheck` in `api/account.ts`) refuses only what the server would refuse for sure: an empty name or company, and an email without a character, an `@` after it, and a dot after that. The ends are trimmed of the 25 characters that Unicode calls white space, as the server trims them. The server judges the rest; names take zero-width characters and direction marks ([[invisible-characters-in-names-and-emails]]).

| What happened | Shown | The focus |
| --- | --- | --- |
| A press with a field empty or not yet an email | Each such field's error | The first one |
| The server refused a field | Its error, above it. Typed back to the refused text, the error shows again, and the text is not sent a second time | That field |
| The prompt was closed or ran out of time | The status line under the button (`words.account.cancelled`). Was "The line beside the button" until 2026-12-02: `AccountScreen.tsx` draws the status line under the row that holds the button | Stays |
| The browser gave no answer for 330 seconds | The status line under the button (`words.account.noAnswer`). Was "The line beside the button" until 2026-12-02 | Stays |
| The browser said `exists`, `unsupported`, `security`, `unsuitable` or `failed` | A problem under the fields | The button |
| A code of the passkey | A problem with "Try again"; new options at once | The button |
| Any other problem | A problem under the fields; "Try again" only under a sentence that says to press it | The button |
| The account was made | The page the server names: the vault page | Its heading |
| The account was made but the browser is not signed in, or `claimed_by_you` | The sign-in, with the note `words.screens.signIn.createdNotSignedIn` | Its heading |
| `already_claimed` | The sign-in, with the note `words.screens.signIn.claimedFirst` | Its heading |
| `claim_ticket_expired`, `setup_code_expired`, options that end too soon | Step 1, with a boxed note | Its heading |

The app tells a sentence (moves the focus, or announces where the focus is already) only in answer to the person's own act. What it learns while the person types is shown, and told at the next press. A browser without passkeys is shown the problem at once, before anything is typed, and a press tells it; the flow then asks the server for nothing. Was "A browser without passkeys is told at once, before anything is typed" until 2026-12-02: the flow shows the problem then, and moves no focus (`accountFlow.ts`).

**Answers that do not fit together.** When the account was made, or the server said the install is claimed, and the server still sends this browser to step 2, the form shows the sentence of `claimed_by_you` or `already_claimed` as a problem, and the button takes the focus (`stuck` in `accountFlow.ts`).

**What was typed.** It goes to the server in the body of the request for options, and nowhere else. When step 1 must come first again, or the problem screen takes step 2's place, `SetupApp` keeps the three fields in the page's memory for 15 minutes at most (`DRAFT_KEPT_MS`), never in the page's storage or address, and step 1's note says so. It drops them at once at the sign-in or any later step.

**When the page comes back** (`setup/SetupApp.tsx`). The app asks where setup stands when the page is shown again. That ask is the app's own, so it never costs the person their place: when it fails, a screen of setup that stands stays as it is; while step 2 has the prompt open or waits for the server, it is not made, and an answer that comes then is dropped; a screen's note stays while its screen stays, also over a problem screen.

### The sign-in

`setup/SignInScreen.tsx` and `setup/signInFlow.ts`, since step F4 ([[sign-in-screen]]). Its choices are proposed in [[sign-in-screen-choices]]. The server's side is in [[observatory-server]], under "Signing in and out".

**The screen.** The heading "Sign in to go on with setup", the line "Setup is saved on the server. Sign in with your passkey to go on where you stopped.", a boxed note when how the person came here needs saying, one button, "Sign in", with the line "Your browser asks for the passkey you made for this install." beside it, and under the card "Is the passkey lost? Run `observatory reset-admin` on the server for a reset code." with the button "I have a reset code". Screen 18 of the prototype has no sign-in of its own, so the screen follows its steps 1 and 2. The button is never disabled.

| Rule | Value |
| --- | --- |
| A browser without passkeys | The flow first asks the page whether this browser can use passkeys. One that cannot says so at once, and asks the server for nothing |
| When the options are asked for | From the moment the screen shows; one request at a time. From the moment a request goes out, none are held until its answer comes: new options replace the browser's cookie |
| How long options are held | While more than 300 of their seconds are left, on two clocks; new ones are fetched before that (`holding.ts`) |
| Options that come with 300 seconds or fewer | The server never gives such. The answer counts as one that cannot be read, and nothing asks again by itself (added on 2026-12-02) |
| The press | Calls the page host script first, with nothing awaited before it, and only with fresh options. Without them it asks no passkey: it asks for options and says so |
| While the browser asks for the passkey, and the server signs the person in | Nothing is fetched; the field is read-only; the button reads "Waiting…", then "Signing in…"; another press does nothing, and the reset cannot be opened (added on 2026-12-02) |
| A prompt that the person closed | Sent nothing: the options held are used again |
| The browser's prompt | 330 seconds (`PROMPT_LIMIT_MS`), then the flow closes it |
| After every answer of the server | New options at once: a passkey that passed used them up |
| Another tab that asked for options | Replaced this page's cookie. This page's sign-in then answers `sign_in_expired`, and the page asks again |

**The recovery code.** The field "Recovery code" is shown once the server answers `recovery_code_required`, with that sentence as its error. Its hint: "It has 16 letters and digits, such as ABCD-1234-EFGH-5678, and works once. Your browser asks for the passkey again when you press Sign in." The next press sends a new answer of the passkey together with the code, as typed; the server cleans it. The flow refuses only what the server would refuse for sure, counted as the server counts it (`prepareCode` of `api/claim.ts`): a field with nothing left once white space and unseen characters are dropped, and one with more than 64 characters left. The 64 here is `LONGEST_TYPED` of `api/claim.ts`, which `prepareCode` counts by. `LONGEST_RECOVERY_CODE` of `api/signIn.ts` is 64 too, and the screen uses it only for the field's `maxLength`, four times 64: the field takes 256 typed characters, so that spaces and hyphens fit. Was "one with more than 64 characters left (`LONGEST_RECOVERY_CODE`)" until 2026-12-02. The field is 340 points wide at most, for the 19 characters of a code as shown. The flow remembers every code that the server refused, by what the server reads from it (`codeReading`), for as long as the screen stands; a text that reads as one of them shows its error again at the press, and neither the passkey nor the server is asked: each try of a code is another prompt of the browser and a flagged event of the audit log. The code and the refused readings are kept in the page's memory only, and let go once the person is signed in or the screen goes. In an install the field never shows in phase 2, because nothing turns the rule on.

| What happened | Shown | The focus |
| --- | --- | --- |
| The server asks for a recovery code, or refuses one | The field, with its error | The field |
| A press with the field empty, or too long | The field's error | The field |
| The prompt was closed, ran out of time, or the browser gave no answer | The line under the button | Stays |
| Any other problem: of the server, the network, the browser, the passkey | A problem above the button; "Try again" only under a sentence that says to press it. The newest thing shown decides, so two sentences never name two buttons: a problem of options that the flow fetched by itself waits while an error of the field stands, and a problem that answers the person's own press takes the error's place | The button |
| The server signed the person in, and then says this browser is not signed in | A problem: the browser did not keep the sign-in (`words.signIn.notKept`) | The button |
| Signed in | The page the server names | Its heading |
| "I have a reset code", and back | The reset, or the sign-in | Its heading |

**The notes of the sign-in**, each a boxed line that stays until another screen opens: an install claimed already (`claimedAlready`, `claimedFirst`), an account made without a session (`createdNotSignedIn`), a session that ended (the sentence of `not_signed_in`), a sign-out ("You are signed out."), and a reset just done (`resetDone`).

### The reset

`setup/ResetScreen.tsx` and `setup/resetFlow.ts`, since step F4. The sign-in opens it in its own place when the person presses "I have a reset code". The server's side is in [[observatory-server]], under "The reset of the first org admin".

**The screen.** The heading "Create a new passkey with a reset code", the line "Use this when the first org admin's passkey is lost. The new passkey takes the place of the old one.", the line "Run `observatory reset-admin` on the server for a reset code. The code works once, within 24 hours.", one field, "Reset code", one button, and under the card "Back to sign-in".

| Rule | Value |
| --- | --- |
| The one button | It reads "Check the code", and "Create a passkey" exactly while the flow holds options, checked less than 5 minutes ago, for the code as the field holds it |
| The first press | Sends the code (`POST /api/v1/reset/options`); the server's answer brings the options of the new passkey |
| The second press | Calls the page host script in the same turn, then sends the code again with the new passkey (`POST /api/v1/reset`) |
| The code | Read like a setup code: `prepareCode` and `codeReading` of `api/claim.ts`. The flow refuses only an empty field and a text longer than the server reads |
| A refused code | The server's three answers about the code are the field's error. A refused code typed back is not sent again while it reads the same: each wrong try counts toward the 30 that cancel the code |
| A change of the field | To another reading: the options held are dropped |
| A checked code goes stale | When 300 seconds of the options are left, the flow drops them; the button reads "Check the code" again, and the line says why. The flow does not check again by itself |
| Options that come with 300 seconds or fewer | The code ends too soon: the field says to run `observatory reset-admin` for a new code |
| After a problem that is not about the code | The flow checks the code again at once, without a word, so that the next press can make the passkey |
| The page is shown again (`setup/shownAgain.ts`) | The options held are dropped, and the flow checks the code again by itself before the button may make a passkey. The button reads "Check the code" until that check passes, and a press meanwhile waits for it. A code that the check finds used is the field's error. A prompt that is open then is left open; closed without a passkey, it leads to the same check. Why: two tabs can each hold options for one code, and the server cannot take back options that it answered ([[reset-options-held-by-two-browsers]]) |
| A reset got no answer that the page could read, and the code no longer works since | The server may have saved the new passkey. A problem says so (`words.reset.maybeSaved`), and the focus goes to "Back to sign-in": the person tries the new passkey first, and runs `observatory reset-admin` again only if that fails |
| While it works | The field is read-only, the button is busy, another press does nothing, and the way back is closed. The button reads "Checking…", "Waiting…", then "Saving…" |
| A problem that trying again can help | The button reads "Try again" under a sentence that says to press it, as on the other forms |
| A browser without passkeys | The problem is shown at once, and a press sends no code |
| The browser said `exists`, `unsupported`, `security`, `unsuitable` or `failed` | A problem with step 2's sentence for it (`words.account.passkey`) |
| Done | Nobody is signed in. The sign-in opens again, with the note `words.screens.signIn.resetDone` |

The code goes to the server in the bodies of its two requests, and nowhere else: not to the page's address, its storage or a log.

### The vault's page

`NextStepScreen` in `setup/screens.tsx`, since step F5 ([[what-comes-after]]). Its choices are proposed in [[what-comes-after-choices]]. It is the page of a signed-in person in phase 2: the finished page of the phase, and no longer a placeholder. Until 2026-12-01 it was step F1's placeholder, with "This part is not built yet."

| Part | What it shows |
| --- | --- |
| The heading | "The first two steps of setup are done" |
| The line | "Step 3 of 10. The next step, the vault, comes with a later version of Observatory." |
| The list | A card of three rows, an ordered list named "Where setup stands" for a screen reader. "Setup code": "Done. The server accepted your setup code. No code is needed now." "Your account": "Done. Your account is saved, and your device keeps its passkey." "Vault": "Not in this version. The vault is where Observatory keeps keys and passwords." |
| The mark beside a row | A ring with a tick in `success` for a step that is done; a ring with a dash in `input` for one that waits. Drawn from views, because a test entry cannot import an image of `assets/`. Hidden from a screen reader: each sentence starts with the same fact in words |
| Under the list | "Nothing is lost, and you can close this page. To come back, open the server's address in your browser and sign in with your passkey." |
| The last lines | "Sign out" and "Signed in as …", the next section |

- The list and the line under it are 560 points wide at most.
- Nothing on the page names a date, or promises what is not built; a test holds the sentences to it.
- **A step that this page has no screen for** (a newer server names it) keeps the heading "Setup goes on". Its card says "This page has no screen for the next step of setup. Reload the page, which loads the version the server has.", with "Saved after every step. You can stop and come back." under it, and the same last lines.
- The page's words change again when a later phase builds the vault. A test of the installed product should assert only on "Sign out" and "Signed in as".

### Who is signed in, and the sign-out

`setup/SignedIn.tsx`, since step F4: the last lines of the page that a signed-in person sees, which in phase 2 is the vault page. It shows the button "Sign out" and, after it, "Signed in as <name>, <work email>.": after the button, so that the button does not move under a press when the answer comes.

- The page asks `GET /api/v1/me` once, as it appears. It is a use of the session.
- An answer of `not_signed_in` means the session ended: the app asks where setup stands, and lands on the sign-in, whose note says why. Any other failure of that request shows nothing.
- "Sign out" ends the session (`POST /api/v1/sign-out`). The app then asks where setup stands, and lands on the sign-in with the note "You are signed out." One sign-out runs at a time. A session that ended meanwhile counts as signed out.
- A problem is shown above the button, which takes the focus and reads "Try again" where the sentence says to press it.
- When the server ended the session and then says that this browser is signed in still, the problem reads "The server still takes this browser as signed in. Press Try again." (`words.signedIn.still`; added on 2026-12-02).
- While it signs out, the button reads "Signing out…". The lines are 560 points wide at most, under a rule of the same width.

### What the passkey flows share

`setup/holding.ts`, since step F4. Step 2's flow, the sign-in's and the reset's hold the server's options before the press by the same rules.

| Item | What it is |
| --- | --- |
| `isFresh`, `remainingMs`, `freshForMs` | Whether more than the 300 seconds of the browser's prompt are left of what came with `expires_in_seconds`, counted on the wall clock and the page's monotonic clock, whichever has run further |
| `PROMPT_LIMIT_MS`, `promptLimit` | 330 seconds for the browser's answer to a passkey, then the form closes the prompt. A prompt that ran out this way gives the form `SILENT` |
| `pageClock` | The page's two clocks, `Date.now()` and `performance.now()`; a test gives its own |
| `namesRetry` | Whether a sentence says to press Try again. A form's button reads "Try again" under such a sentence and under no other |

The 300 seconds are `NEW_OPTIONS_BEFORE_SECONDS` of `api/account.ts`. `accountFlow.ts` still passes on `namesRetry` and `PROMPT_LIMIT_MS` under its own name, and holds `SETTLE_MS`, the 400 milliseconds of step 2.

`setup/shownAgain.ts` is beside it: `onShownAgain` calls a function when the page is shown again after it was hidden, and after the computer woke from sleep. The app asks where setup stands on it, and the reset checks its code again.

### The page host script

`web/host.js` and `api/passkeys.ts`, since step F3; since step F4 with a fourth name, `passkey.get`, for the sign-in. NSH has no passkey API, so the page itself makes the passkey and asks it for its answer, outside NSH. **The app reaches the page only through the exact names that `capabilities.host` grants, and calls it in the same turn as the press.**

| Name | Takes | Answers |
| --- | --- | --- |
| `passkey.supported` | Nothing | `{"supported":true}` when this browser can make passkeys here: a secure context, with `PublicKeyCredential` and `navigator.credentials.create` |
| `passkey.create` | `{"options":…}`, what `POST /api/v1/setup/account/options` answers as `options`, and since step F4 also what `POST /api/v1/reset/options` answers | `{"outcome":"created","credential":…}`, with what `PublicKeyCredential.toJSON()` gives; or another outcome |
| `passkey.get` | `{"options":…}`, what `POST /api/v1/sign-in/options` answers as `options`. Since step F4 | `{"outcome":"signed","credential":…}`, the browser's answer as `toJSON()` gives it, which `POST /api/v1/sign-in` takes; or another outcome. It passes no `mediation` |
| `passkey.cancel` | Nothing | `{"cancelled":true}` when a passkey was being made or, since step F4, asked for |

| The browser | `outcome` |
| --- | --- |
| Made the passkey (`passkey.create`) | `created` |
| Gave the passkey's answer (`passkey.get`, since step F4) | `signed` |
| `NotAllowedError`: the person closed the prompt, or it timed out | `cancelled` |
| `AbortError`: `passkey.cancel` stopped it | `aborted` |
| `InvalidStateError`: the device holds a passkey it was told to leave out | `exists` |
| No `PublicKeyCredential`, no `navigator.credentials.create` (for `passkey.get`: no `navigator.credentials.get`), or not a secure context | `unsupported` |
| `SecurityError`: the page's address does not fit the passkey's | `security` |
| `NotSupportedError`, `ConstraintError`: the device cannot keep such a passkey | `unsuitable` |
| Anything else, options it cannot read, or an answer it cannot write as JSON | `failed` |

- `app/nsh.json` names the script in `web.host`. `nsh package --target web` copies it into the site as it is, as `host.<digest>.js`, and the page runs `createHost` before the app starts. So the file is plain JavaScript and imports nothing. It is one more script of the site, so the server's content security policy, `script-src 'self' 'wasm-unsafe-eval'`, applies to it ([[observatory-server]]); the check of it in a real browser is recorded in [[account-screen]].
- Each call travels as JSON both ways, and every byte of a passkey as base64url text.
- `passkey.create` calls `navigator.credentials.create` in the same turn as it is called; reading the options is done in that turn.
- A browser without `PublicKeyCredential.parseCreationOptionsFromJSON` or `toJSON()` (Chrome before 129, Safari before 18, some password managers' passkeys) gets the same work done by hand.
- One passkey is made or asked for at a time: a new request stops the one under way, and `passkey.cancel` stops either. Was "One passkey is made at a time" until 2026-12-02.
- `passkey.supported` asks only whether a passkey can be made (`canMakePasskeys`). The sign-in asks the same function before it fetches options; `passkey.get` checks `navigator.credentials.get` itself (`canGetPasskeys`) when it is called.
- The script's entry is `createHost`, whose `call` throws for a name that is not one of the four. `passkeyFunctions` holds the four functions; the other exports (`toBase64url`, `fromBase64url`, `creationOptions`, `requestOptions`, `credentialJSON`, `assertionJSON`, `outcomeOf`, `OUTCOMES`) are there for `web/host.test.ts`, and `web/host.d.ts` types them.
- The app's side waits for `passkey.create` and `passkey.get` without a time limit (`timeout: 0`); the flows keep the limit of 330 seconds.
- Nothing of the options or the passkey is logged, or kept once the call answers.
- The app's side never throws: a refusal of NSH's is an outcome. Without a page, as in the macOS app, every passkey is `unsupported`.
- Built in step F4 on 2026-12-01: `passkey.get` calls `navigator.credentials.get` with no `mediation`, and its name is in the grant. One function of the script serves both calls. A browser without `PublicKeyCredential.parseRequestOptionsFromJSON` gets the options read by hand. The note read, until then: "For the sign-in, step F4 adds a function that calls `navigator.credentials.get` with no `mediation`, and its name to the grant."

### The desktop notice

`desktop/DesktopNotice.tsx`. The macOS app cannot sign in in phase 2 (Apple ties an app's passkeys to addresses fixed when the app is built), so it shows one notice and asks the server nothing. Since step F5 the notice is a screen as setup's are ([[what-comes-after]]): the shell's bar, which reads "Setting up Observatory" and has the theme toggle; the heading "Set up Observatory in your browser", which takes the focus; the line "This version of the desktop app cannot sign in yet."; and a card with "Open the server's address in a web browser, and set up Observatory there." and "The install printed the address on the server. If you do not have it, ask whoever runs the server."

**The notice names no address**, because the macOS app does not know the server's in phase 2. Until 2026-12-01 it was the heading and one line in the middle of the window, without the bar.

### The page's icon

Since step F5. `nsh.json` names `assets/icon.png` as `icon.web`. By the comment in `config.test.ts`, `nsh package --target web` resizes it to 32, 180, 192 and 512 pixels and names the first in the page as its icon, so no page asks for `/favicon.ico` any more. That path itself still answers 404 ([[observatory-server]]).

- The picture is this project's own drawing: a square with round corners in the light theme's `primary`, with a white ring and a white dot. It is a plain mark, not a logo; `PRODUCT.md` records that Observatory has none.
- `python3 -I app/assets/icon.py` draws it again, with `zlib` alone, and gives the same bytes on every run. It reads `primary` from `theme.json`, so run it after that token changes.
- Only `web` is set. The macOS app keeps the system's icon until Observatory has a logo. Then replace the PNG and remove the script.
- The test entries name no icon. `config.test.ts` holds the declaration, and the PNG's size of 1024 pixels square.

### The length of a line

Since step F5, so that a line stays readable on a wide window:

| What | Widest | Where |
| --- | --- | --- |
| A form's card, the vault's list and the line under it, the desktop notice's card | 560 points | The screens |
| A problem's message, and the problem screen's card | 560 points. Until 2026-12-01 the problem screen's card ran the width of the page: 165 characters to a line at 1440 wide | `ui/ProblemMessage.tsx`, `setup/screens.tsx` |
| A boxed note | 560 points, starting at the card's left edge. Until 2026-12-01 it ran the width of the page: 1200 points at 1440 wide, 176 characters to a line | `ui/StatusLine.tsx` |
| The line under a screen's heading | 720 points, about 100 characters | `setup/Screen.tsx` |
| The bar's content and the page's column | 1280 points. The bar is at least 64 points high; the product's name and the company's stand side by side from 768 points wide | `setup/SetupShell.tsx` |
| A field for a code | 300 points; 340 for the recovery code | `ui/TextField.tsx` |

A comment in `setup/screens.tsx` dates the problem screen's cap "2026-12-02"; the commit, `9ebd973`, is of 2026-12-01 at 22:36 Pacific time, which is 2026-12-02 by UTC. Since a later change of 2026-12-02 the comment says 2026-12-01, the commit's own date, as do the two other comments of that commit (`testing/focus.ts`, `setup/AccountScreen.test.tsx`).

An empty status line is taken out of its parent's layout while it is empty, so that it gets no gap. Until 2026-12-01 an empty line under a button made a card's lower edge stand 8 to 16 points further off than its upper edge. A problem's sentence is capped since `9ebd973`: 560 points, about 80 characters to a line, on the problem screen and wherever a `ProblemMessage` is drawn. Was "A problem's sentence has no cap yet: see Known issues" until 2026-12-02.

### Accessibility

- Each screen moves the keyboard focus to its heading, which is a stop of Tab only until it loses the focus.
- Loading and the result of "Try again" are said in a live region. "Try again" keeps its screen, its focus and its words, and says it is busy while it tries.
- The company's name, up to 200 characters, wraps in its own column beside the toggle.
- Contrast follows `PRODUCT.md`: every text pair passes 4.5:1, and since step F2 the pressed main button too. Text spacing does not: see Known issues.
- A form (since step F2) moves the focus to where the person acts next: an error of a field to the field, any other problem to the button that tries again. Each sentence is read once. A field reads its error before its hint.
- The field and the button of step 1 are at least 44 points high at 390 and at 1440 points wide; a test holds it. Since step F3 the same holds for step 2's three fields and its button.
- Step 2's button is never disabled, so a keyboard always reaches it, and a press always says what it does (since step F3).
- A form of several fields says in words that all are needed, as NSH has no "required" state (since step F3).
- The sign-in's and the reset's buttons are never disabled either, and each has the problem it answers as its hint, so that the focus coming to the button reads the problem too (since step F4).
- Since step F5 a test holds the contrast of every pair that setup draws, in both themes (see "Theme and fonts").
- Measured in a browser in step F5, on 140 shots of 35 states, at 1440 and 390 points wide, light and dark: no page wider than its window, no target under 44 points, no text under 14 pixels, and no text pair under 5.17:1 ([[what-comes-after]]).
- The vault page's marks tell nothing that the words do not: each row's sentence starts with "Done." or "Not in this version." (since step F5).
- The desktop notice has the theme toggle and a heading that takes the focus (since step F5).

### Capabilities

The app that ships (`app/nsh.json`) grants no network host and no application right: the browser app talks to its own origin, which needs no grant, and the macOS app's standard menu quits without the right. Since step F3 it grants the page host three names, and no other: `"host": ["passkey.supported", "passkey.create", "passkey.cancel"]`, with `"web": {"host": "./web/host.js"}`. Since step F4 it grants four: `"host": ["passkey.supported", "passkey.create", "passkey.get", "passkey.cancel"]`, and `config.test.ts` holds the app that ships to the four. Was "grants no network host and no application right" alone until 2026-12-01. The test entries in `app/testing/` have an `nsh.json` of their own, which grants `observatory.test` alone, a name that no DNS answers (RFC 6761), and since step F3 the same three names, with `fakePasskeys.js` as the page host; `app/testing/no-host/` names no page host. Since step F4 both test entries grant the same four names as the app that ships; `no-host/` grants them too, and names no page host. `config.test.ts` holds the files to these rules: the app that ships reaches no host but the page's own, and may call only the page's four passkey functions. Was "the same three names" and "the page's three passkey functions" until 2026-12-02; the code has four since step F4. The test also holds the test entries to the app's `appearance`, `nsh` version and theme file, and the `nsh` version to one exact version (`=0.7.2`).

### How development reaches a real server

The app's paths are relative to the page, and the claim cookie goes only to the page's own origin. NSH's development page (`nsh run app --target web`) has no proxy. So to run the app against a real server, put one proxy on one origin in front of both: the API's paths to `observatory-server`, every other path to NSH's development server. No helper for this is committed yet: [[dev-server-for-the-app]].

Since step B3 an install gives the packaged app and the API on one origin, so the app can be seen against a real server without a proxy: `observatory install --local --dir <folder>` and a browser at the printed address ([[images-and-start]]). On 2026-11-29 a fresh local install landed on "Enter your setup code" (step 1's placeholder), and after the printed code was sent, on "Create your account" (step 2's placeholder). On 2026-11-30 step 1 was its form, and took the printed code ([[setup-code-screen]]). The packaged app is the last build, not hot reload. Was "Against a real server today the app shows "not found", because `GET /api/v1/setup` comes with step E1" until 2026-11-29.

### Commands

| Command | What it does |
| --- | --- |
| `nsh check app` | The type check. The gate runs it |
| `nsh test app` | The tests, headless: no browser and no window. The gate runs it |
| `nsh test app --target web` | The tests in a real browser. It needs a Chrome. The gate does not run it; it has found faults that the headless run passes ([[app-tests-in-a-real-browser]]) |
| `nsh test <file> --target web` | One test file in a real browser, such as `nsh test app/setup/AccountScreen.test.tsx --target web`. On 2026-12-01 each of the 16 files was run this way in Chromium, and every test passed, by the report in [[app-tests-in-a-real-browser]]. A test that holds headless only is reported as passed there, with a line that says it was skipped (`testing/headless.ts`) |
| `nsh run app` | A macOS window, with hot reload. It shows the desktop notice |
| `nsh run app --target web` | The browser app |
| `python3 -I app/assets/icon.py` | Draws `app/assets/icon.png` again. Since step F5 |

`nsh` must be the version `app/nsh.json` names, `0.7.2`. The gate reads that version from `app/nsh.json` and stops with the install command when it finds another (`scripts/lint.sh`). On a Mac: `brew install longbridge/tap/nsh`. On Linux: `curl -fsSL https://nsh.dev/install.sh | NSH_VERSION=v0.7.2 sh`. The first `nsh check` on a machine downloads TypeScript 7, about 9 MB, from the npm registry.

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
- [[account-screen-choices]]: the 46 choices of step F3: the page host script, the options held before the press, the press and its answers, leaving and coming back, the form and the words. Proposed, for review before phase 2 ends.
- [[sign-in-choices]] and [[sign-in-options-in-a-signed-cookie]]: the server's sign-in, which step F4's screen calls.
- [[sign-in-screen-choices]]: the 53 choices of step F4: the fourth page host function, the sign-in's options and press, the recovery code, the reset in the sign-in's place, who is signed in and the sign-out, and the shared rules. Proposed, for review before phase 2 ends.
- [[emergency-rule-choices]] and [[reset-choices]]: the server's side of the recovery code and the reset, which the screens follow. Proposed. [[emergency-rule-and-reset-decisions]]: Q's decisions of 2026-12-01.
- [[what-comes-after-choices]]: the 30 choices of step F5: the vault's page, the length of a line, the desktop notice, the page's icon, and the email field with the tests. Proposed, for review before phase 2 ends.

## Known issues

- **Text spacing (WCAG 2.2, success criterion 1.4.12) is not met.** NSH lays out text itself and does not re-wrap it when a person widens its spacing, so text is cut off. The app cannot fix it. This is a known gap against `PRODUCT.md`'s commitment to WCAG 2.2 AA: [[text-spacing-in-nsh]].
- Fixed on 2026-11-29 by step E1: `GET /api/v1/setup` exists, and a real install lands on step 1. The known issue read, until 2026-11-29: "`GET /api/v1/setup` does not exist until step E1. Against a real server the app shows its problem screen with "not found"."
- The names of steps 3 to 10 are the app's proposal. The shape of the setup state is the server's since step E1. Was "The shape of the setup state is a proposal, and so are the names of steps 3 to 10" until 2026-11-29.
- No server of phase 2 can say that setup is finished, so a signed-in person sees the vault's page ([[how-a-server-says-setup-is-finished]]). Since step F5 the page says that two steps are done and that the vault comes with a later version. Was "the vault page, itself a placeholder" until 2026-12-01.
- What NSH's browser runtime holds has no licence texts in what ships ([[licences-of-the-nsh-runtime]]).
- Seen in a browser on 2026-11-29, on a real local install: the page asks for `/favicon.ico` and gets 404, and NSH's runtime logs "Unrecognized feature: 'web-share'". No content-policy violation was logged ([[images-and-start]]). Fixed in part on 2026-12-01 by step F5: the page names an icon of its own, so no page asks for `/favicon.ico`. The path itself still answers 404.
- Development against a real server needs a proxy on one origin, which nobody has committed yet ([[dev-server-for-the-app]]).
- Fixed on 2026-12-01 by step F5: the vault's page is built, and no landing screen is a placeholder ([[what-comes-after]]). The next bullet keeps what this read until then.
- Fixed in part on 2026-12-01 by step F4: the sign-in is its screen, with the reset and the sign-out ([[sign-in-screen]]). The vault page is still a placeholder; step F5 builds it. Earlier that day this read: Fixed in part on 2026-12-01 by step F3: step 2 is its form. The sign-in and the vault page are still placeholders; steps F4 and F5 build them. So a person whose session ended cannot sign in through the app yet, though the server signs in since step D2 ([[first-admin-after-the-claim]]). Until 2026-12-01 this read: "Fixed in part on 2026-11-30 by step F2: step 1 is its form. Step 2, the sign-in and the vault page are still placeholders; steps F3 to F5 build them." The known issue read, until 2026-11-30: "The four landing screens are placeholders. Steps F2 to F5 build their forms."
- NSH 0.7.2 keeps a pointer to a removed input with the text it held, keeps the last announcement in a live region, draws every pressable view as a button, and has no way to tie a label to an input, nor a `name`, `id` or "required" on one. The app works around what it can ([[what-to-report-to-nsh]]).
- What no test reads was checked by hand in Chrome in step F2: the field's `aria-invalid`, the selection of its text, that a click on the button leaves the focus in the field, the button's hint, and what stays in the page's memory. A test named "(headless only)" proves nothing under `--target web`.
- The prototype's list of setup's steps is not shown, until a server reports each step's state ([[setup-code-screen-choices]], choice 27).
- No passkey of a real device has been made through step 2's screen yet: the tests use a stand-in for the page host script. Firefox is not tried ([[firefox-in-the-first-release]]). Since step G1 the browser test of the install makes passkeys through the real page host script, with a virtual authenticator of Chrome ([[browser-test-of-the-install]]). That is still no real device.
- Fixed on 2026-12-01 by step F4: the page host script has `passkey.get`. The known issue read, until then: "The page host script has no function for a sign-in yet; step F4 adds it."
- Fixed on 2026-12-01 by step F4: the vault page has "Sign out". The known issue read, until then: "The app has no place to sign out yet, though the server has the route since step D2."
- The recovery code's field cannot be reached in an install: nothing in phase 2 turns the emergency rule on. It has run against a faked server only.
- Two pages can each hold a reset's options for one code. The reset's screen checks its code again when the page is shown again; two devices, or two tabs, that make their passkeys at the same moment remain a stated limit, recovered by `observatory reset-admin` ([[reset-options-held-by-two-browsers]]).
- Fixed on 2026-12-01, after a review of step F4 (in `de82dd5`): a reset that the server saved, whose answer the page lost, did not say to try the sign-in; a field's error and a problem could name two buttons; and a refused recovery code was sent again when only its spacing or case changed ([[sign-in-screen]]).
- No passkey of a real device has been used with the sign-in or the reset, and Safari and Firefox are not tried with them.
- Fixed on 2026-12-01 by step F5: in a real browser, the return key in step 2's first field, and an email that the server refused, each ended the page for good. An email field in a browser now takes no selection (see "The email field").
- The gate runs the app's tests headless only. The fault above passed it. Under `nsh test app/setup/AccountScreen.test.tsx --target web`, three tests of step 2 still fail on 2026-12-01, for older faults ([[what-comes-after]], [[app-tests-in-a-real-browser]]). Fixed later on 2026-12-01 (`9ebd973`): the three were faults of the tests, not of the app, and every file then passed in Chromium, by the report in [[app-tests-in-a-real-browser]]. The gate still runs the tests headless only.
- Fixed on 2026-12-02 ([[phase-2-leftovers]]): a command stays on one line. `ui/Sentence.tsx` reads the sentence's laid-out lines, and when a command is whole on none of them it puts a line break in the place of the space before it, so the command starts a line; the command's own characters never change, so it is copied as it is typed. `app/ui/Sentence.test.tsx` proves it in a browser from 320 to 1440 points wide, for every sentence of `wording.ts` that names a command. What is left: a command wider than a whole line still wraps where NSH wraps it, at a space or after a hyphen (no command of `wording.ts` is that long; the longest has 23 characters); and a headless run reports each text as one line, so the rule shows only under `--target web`. NSH 0.7.2 takes no `whitespace-nowrap` on a part of a text ([[what-to-report-to-nsh]], gap 10). The known issue read, until then: "At 390 points wide, the command `observatory reset-admin` wraps at its hyphen. Found in step F5; not fixed."
- A problem's sentence has no cap on its width: at 1440 wide the sentence of `not_ready` runs 165 characters to a line. Found while step F5 was recorded; not fixed. Fixed on 2026-12-01 (`9ebd973`): the problem screen's card and every problem message are 560 points wide at most (`setup/screens.tsx`, `ui/ProblemMessage.tsx`). This bullet read "not fixed" until 2026-12-02.
- The macOS app has the system's icon, and `/favicon.ico` answers 404; the browser page names its own icon since step F5.
- The app id is still `com.example.observatory`. It is set before the app is packaged for release.
- Under `nsh test --target web` a route that a test delays sometimes never answers until the page gets an input. Found on 2026-12-02: one test of step 1 stopped at "Checking…" after a change that did nothing to its screen, and passes with a shorter delay (200 ms, was 400). Nobody knows the rule ([[app-tests-in-a-real-browser]], the note of 2026-12-02).
- `nsh test app --target web` needs a Chrome, and has not been tried on Linux. The passkey button is unproven in Firefox ([[nsh-passkey-user-activation]]).
- The test entries in `app/testing/` cannot load the fonts of `app/assets/`, because an app may import only files inside its own folder. Their texts use the system font. Tried again on 2026-12-02: NSH 0.7.2 refuses the import, also through a symbolic link, so the only way is a second copy of the font files, which is Q's choice ([[fonts-in-the-app-test-entries]]).
- In the dark theme a boxed note's border, `primary` on `background`, is 3.94:1. It passes 3:1 and is the lowest boundary there; no test pins it (see "Theme and fonts"). Found on 2026-12-02. Fixed later that day: `config.test.ts` pins the pair and its ratio ([[the-record]]).
- **What the check of 2026-12-02 (step G2) could not check.** It read the code and ran nothing: no `nsh`, no gate, no install. So these stand on earlier reports: the number of tests (510) and that they pass, headless and in Chromium; what a real install shows; the 140 shots of step F5; that `nsh package --target web` copies the page host script and resizes the icon as the comments say. It did not open the font files, so the versions 4.004 and 1.000 are as `ui/fonts.ts` states them. It did not check the server's side of any number here (30 minutes, 24 hours, 30 wrong tries, 10 minutes, 12 hours, 7 days) against the server's code. It worked out the contrast values in "Theme and fonts" again from `theme.json`, and counted the 31 error codes, the 51 cases and the 64 characters in the files.
