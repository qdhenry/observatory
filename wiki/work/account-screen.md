---
title: "Step 2 of setup: the first account's screen"
type: work-item
project: observatory
status: done
plan: "[[install-and-claim]]"
owner: Q
started: 2026-11-30
finished: 2026-12-01
refs:
  - bb3798c
  - e6238c5
  - 369fdac
  - 8f4f9a5
  - app/setup/AccountScreen.tsx
  - app/setup/AccountScreen.test.tsx
  - app/setup/accountFlow.ts
  - app/setup/accountFlow.test.ts
  - app/setup/SetupApp.tsx
  - app/setup/SetupCodeScreen.tsx
  - app/setup/SetupCodeScreen.test.tsx
  - app/setup/problems.ts
  - app/setup/screens.tsx
  - app/web/host.js
  - app/web/host.d.ts
  - app/web/host.test.ts
  - app/api/passkeys.ts
  - app/api/account.ts
  - app/api/account.test.ts
  - app/nsh.json
  - app/config.test.ts
  - app/testing/fakePasskeys.js
  - app/testing/fakePasskeys.d.ts
  - app/testing/no-host/NoHostApp.tsx
  - app/testing/no-host/nsh.json
  - app/testing/nsh.json
  - app/testing/origin.ts
  - app/ui/TextField.tsx
  - app/ui/StatusLine.tsx
  - app/wording.ts
  - app/wording.test.ts
created: 2026-12-01
updated: 2026-12-02
sources:
  - app/setup/AccountScreen.tsx
  - app/setup/AccountScreen.test.tsx
  - app/setup/accountFlow.ts
  - app/setup/accountFlow.test.ts
  - app/setup/SetupApp.tsx
  - app/setup/problems.ts
  - app/web/host.js
  - app/web/host.test.ts
  - app/api/passkeys.ts
  - app/api/account.ts
  - app/nsh.json
  - app/testing/fakePasskeys.js
  - app/testing/no-host/NoHostApp.tsx
  - app/wording.ts
  - app/wording.test.ts
  - app/config.test.ts
  - git log fc64453..8f4f9a5
related:
  - "[[passkey-trial-through-nsh]]"
  - "[[install-and-claim]]"
  - "[[account-screen-choices]]"
  - "[[sign-in-and-out]]"
  - "[[sign-in-choices]]"
  - "[[sign-in-options-in-a-signed-cookie]]"
  - "[[app]]"
  - "[[observatory-server]]"
  - "[[back-end-gate]]"
  - "[[setup-code-screen]]"
  - "[[setup-code-screen-choices]]"
  - "[[first-account-with-a-passkey]]"
  - "[[first-account-choices]]"
  - "[[first-account-decisions]]"
  - "[[app-shell]]"
  - "[[nsh-passkey-user-activation]]"
  - "[[what-to-report-to-nsh]]"
  - "[[first-admin-after-the-claim]]"
  - "[[firefox-in-the-first-release]]"
  - "[[invisible-characters-in-names-and-emails]]"
  - "[[install-proven-on-x86-64]]"
  - "[[ci-paused-on-github]]"
  - "[[sign-in-screen]]"
  - "[[sign-in-screen-choices]]"
  - "[[what-comes-after]]"
  - "[[app-tests-in-a-real-browser]]"
  - "[[browser-test-of-the-install]]"
  - "[[phase-2-leftovers]]"
tags:
  - app
  - setup
  - passkeys
  - accessibility
  - phase-2
---

## What was done

Step 2 of setup has its form. A person who typed the setup code now gives their name, their work email and the company's name, presses "Create a passkey", and the browser makes the passkey. The server then creates the first org admin's account and signs the browser in. So a real install can create the first account in the browser. This carries out step F3 of the [[install-and-claim|phase 2 plan]]. The app is described in [[app]]. The builder's design choices are proposed in [[account-screen-choices]].

**The screen** (`app/setup/AccountScreen.tsx`).

| Part | What was built |
| --- | --- |
| The heading and line | "Create your account"; "Step 2 of 10. You become the first org admin. Later this is the emergency account." |
| The fields | "Your name", "Work email" and "Company name", one under the other, built from `TextField`. A line above them says "All three fields are needed." The email's hint: "Your passkey is saved under this address." They take 200, 254 and 200 characters, as the server does |
| The button | "Create a passkey". It is never disabled. The return key moves to the next field, and presses the button from the last |
| Beside the button | "No password: your device keeps the passkey, and your fingerprint, face or PIN unlocks it." While the app works, the line says what it does |
| The note | The prototype's boxed note about the emergency account |
| While the browser makes the passkey | The button reads "Waiting…" and is busy; the fields are read-only; another press does nothing |
| While the server creates the account | The button reads "Creating…" |

**The page host script** (`app/web/host.js`, `app/api/passkeys.ts`). NSH has no passkey API, so the page itself makes the passkey, outside NSH.

| Part | What was built |
| --- | --- |
| The script | One plain JavaScript module that imports nothing. `app/nsh.json` names it in `web.host`, and `nsh package --target web` copies it into the site as it is |
| The grant | `capabilities.host` in `app/nsh.json` grants three exact names: `passkey.supported`, `passkey.create` and `passkey.cancel`. The app can call no other function of the page |
| `passkey.create` | Takes the server's options, and calls `navigator.credentials.create` in the same turn. Answers `{"outcome":"created","credential":…}`, or one of seven other words |
| The eight words | `created`, `cancelled`, `aborted`, `exists`, `unsupported`, `security`, `unsuitable`, `failed` |
| Older browsers | Where `PublicKeyCredential.parseCreationOptionsFromJSON` or `toJSON()` is missing, the script does the same work by hand |
| The app's side | `pagePasskeys` reads each answer into one outcome and never throws. It waits for the person without a time limit of NSH's. Without a page, as in the macOS app, every passkey is `unsupported` |

**The order that keeps the press alive** (`app/setup/accountFlow.ts`). A browser makes a passkey only in answer to the person's own press, and work that waits after the press uses the press up ([[nsh-passkey-user-activation]]). So:

1. The app asks the server for the options before the press: once the three fields pass its light checks, and again after each change, once the typing has rested 400 milliseconds or the person leaves the field.
2. One request for options runs at a time. An answer for fields that have changed since is dropped.
3. The app holds options only while more than 300 of their seconds are left, by the wall clock and the page's monotonic clock.
4. The press calls the page host script first, with nothing awaited before it, and only when the app holds options for exactly the fields as they are.
5. A press without such options makes no passkey: it asks for them and says so, or says what a field needs.
6. The passkey goes to `POST /api/v1/setup/account`. On 200 the app asks the server where setup stands, and lands on the vault page.

**What each answer does.**

| What happened | Shown | The focus |
| --- | --- | --- |
| A press with a field empty, or an email that is not one yet | Each such field's error | The first one |
| The server refused a field (`name_malformed`, `email_malformed`, `organisation_name_malformed`) | Its error, above it; the field keeps its text. Typed back to the refused text, the error shows again and the text is not sent a second time | That field |
| The prompt was closed or ran out of time | The line beside the button: no passkey was made, nothing is lost | Stays |
| The browser gave no answer for 330 seconds (`PROMPT_LIMIT_MS`) | The app closes the prompt, takes the fields back, and the line says so (`words.account.noAnswer`) | Stays |
| The browser said something else (`exists`, `unsupported`, `security`, `unsuitable`, `failed`) | A problem under the fields; "Try again" where it can help | The button |
| A code of the passkey (`passkey_expired`, `passkey_refused`, `passkey_not_discoverable`, `passkey_busy`) | A problem with "Try again"; new options are fetched at once | The button |
| Any other problem of the server or the network | A problem under the fields; "Try again" only under a sentence that says to press it | The button |
| The account was made | The page the server names: the vault page | Its heading |
| The account was made, but the browser is not signed in; or `claimed_by_you` | The sign-in, with the note "Your account was created, but this browser is not signed in. Keep the passkey you just made: it is the account's only way in." | Its heading |
| `already_claimed` | The sign-in, with a note that another page made the first account first | Its heading |
| `claim_ticket_expired`, `setup_code_expired`, or options that come with 300 seconds or fewer | Step 1, with a boxed note that says why, and that what was typed is kept | Its heading |

- **Read once.** As at step 1, a sentence is read by the focus coming to what it describes, or by an announcement where the focus is already. The app tells a sentence only in answer to the person's own act; what it learns while the person types is shown, and told at the next press.
- **A browser without passkeys** is told at once, before anything is typed, and no options are asked for.
- **What was typed is kept for step 1's detour** in the page's memory, for 15 minutes at most (`DRAFT_KEPT_MS` in `SetupApp.tsx`), never in the page's storage or address. It is dropped at once at the sign-in or any later step.
- **The typed fields go nowhere but the body of the request for options**, and the passkey nowhere but the body of the claim.

**When the page comes back** (`app/setup/SetupApp.tsx`). The app asks where setup stands when the page is shown again. Since the review of 2026-12-01 that ask never costs the person their place: when it fails, a screen of setup that stands stays, with what is typed in it; while step 2 has the prompt open or waits for the server, it is not made; and a screen's note stays while its screen stays.

**The words** (`app/wording.ts`). Step 2's own words, the sentences for what the browser said, the notes of step 1 and of the sign-in, and three changed sentences:

| Sentence | Now | Was |
| --- | --- | --- |
| `busy` | "The server is busy with other requests, and did not finish yours. Wait a moment, then press Try again." | "The server is busy checking other setup codes, and did not check yours. Wait a moment, then press Try again.", until step F3, where it named the wrong thing |
| `passkey_expired` | "The server no longer holds this page's passkey request, as after a restart. This page has asked for a new one. Press Try again." | "The server no longer holds this page's passkey request. It was used up, it ran out after 10 minutes, or the server restarted. Press Try again, and this page asks for a new one.", until step F3 |
| `claimed_by_you` | Unchanged: it promises no sign-in | The builder of step D2 changed it to tell the person to sign in; the joining restored it ([[sign-in-and-out]]) |

## Changes

Committed on the branch `sign-in-and-account-screen`: `bb3798c` (the first build, from the branch `agent-a2f29927832c951bb`), the merge `e6238c5`, `369fdac` (the joining with step D2), and `8f4f9a5` (the review's six fixes).

| File | Change |
| --- | --- |
| `app/setup/AccountScreen.tsx`, `AccountScreen.test.tsx` | New. The form, and its 56 tests |
| `app/setup/accountFlow.ts`, `accountFlow.test.ts` | New. What step 2 does, apart from how it looks, and its 25 tests |
| `app/web/host.js`, `host.d.ts`, `host.test.ts` | New. The page host script, its types, and its 15 tests |
| `app/api/passkeys.ts` | New. The app's side of the page host script |
| `app/api/account.ts`, `account.test.ts` | New. `requestOptions`, `createAccount`, `lightCheck`, `trimmed`, `LONGEST`, `NEW_OPTIONS_BEFORE_SECONDS`, and 5 tests |
| `app/setup/SetupApp.tsx` | Step 2's hand-overs; the notes of step 1 and of the sign-in; the kept draft; the ask on the page's return |
| `app/setup/SetupCodeScreen.tsx`, `SetupCodeScreen.test.tsx` | Step 1 takes a boxed note |
| `app/setup/problems.ts`, `screens.tsx` | `describeProblem` moved to a module of its own; step 2's placeholder removed |
| `app/nsh.json`, `app/config.test.ts` | `web.host` and the grant of three names; a test holds the grant to them |
| `app/testing/fakePasskeys.js`, `fakePasskeys.d.ts`, `testing/nsh.json`, `testing/origin.ts` | A stand-in for the page host script, which never touches a real authenticator |
| `app/testing/no-host/NoHostApp.tsx`, `no-host/nsh.json` | A test app that reaches step 2 where passkeys cannot be made |
| `app/ui/TextField.tsx`, `StatusLine.tsx` | `focus()` and `onBlur` for a form of several fields; a note's command in DM Mono |
| `app/wording.ts`, `wording.test.ts` | Step 2's words and their rules |

## Verification

- **The plan's check: tests for success, a cancelled passkey and a browser without passkeys. Met.** In `app/setup/AccountScreen.test.tsx`: "success: the passkey is made with the options the server holds, the account is created, and the vault's page opens with the company's name, its heading focused"; "a cancelled passkey: nothing is lost, the line says so, nothing goes to the server, and a press again makes it with the same options"; and two tests of "a browser without passkeys", at the press and at once.
- **Beyond the check**, the same file tests each row of the table above, the layout at 390 and 1440 points wide in both themes with a 200-character company name, targets of 44 points, a double press, that the press calls the page host script before anything else, and that nothing of the three fields or the passkey stays in the page's storage, an address or its texts. A test whose name begins "(headless only)" needs what only `nsh test app` has.
- **The flow's tests** (`accountFlow.test.ts`) drive it without a screen, with clocks of their own: one request at a time, options near their end by either clock, a refused field typed back, a prompt that never answers, and the screen going mid-prompt.
- **The page host script's tests** (`host.test.ts`) run it against a stand-in browser: base64url both ways for every byte, the options read by hand where the browser has no reader, each answer of the browser as its word, `passkey.cancel`, and the three names.
- **The app's checks refuse nothing the server takes:** `account.test.ts` tries many random fields, and holds the trimming to the server's 25 characters of white space.
- **The tests use no real authenticator.** `app/testing/fakePasskeys.js` stands in for the page host script.
- **The full gate before the review's fixes.** On 2026-12-01 the full gate (`./scripts/lint.sh`) passed on Q's Mac on the joined branch, at commit `369fdac`, as the coordinator relayed it: 285 app tests (was 179 after steps D1 and F2); [[sign-in-and-out]] has the cargo counts.
- **After the review's six fixes**, at commit `8f4f9a5`, as the coordinator relayed it: `nsh test app` passed with 304 tests.
- **The full gate:** passed on Q's Mac on 2026-12-01, on `0aad729`, the last commit of code: 304 app tests, 18 in the step of the generated types, and cargo tests of 173, 5, 3, 183, 24, 220, 29, 1, 4, 9, 33, 14, 1 and 3 per file.
- **The Linux gate** (`./scripts/gate-in-linux.sh`): passed on 2026-12-01 on `0aad729`, in an `ubuntu:24.04` container on Linux for arm64, with the same counts as on the Mac. x86-64 is not proven.
- **In a real browser, on a local install** (the page host script under the content security policy, and a passkey from a virtual authenticator through step 2): done on 2026-12-01, on `0aad729`, in Chromium driven by Playwright with a virtual authenticator of the browser (CTAP 2, internal, with user verification), against a local install from `deploy/build.sh` at `http://localhost:8085`. Step 1 took the printed code typed in small letters with a space. Step 2 took the three fields, the page host script made the passkey at the press, and the page landed on the vault page, titled with the company's name. The console held no fault of the content security policy; its one error before the API calls was the known 404 of `/favicon.ico`. The server's log did not hold the setup code. No passkey of a real device was used, and Safari and Firefox were not tried.
- **Not verified:** no passkey of a real device (Touch ID, a phone, a security key) has been used. Firefox is not tried ([[firefox-in-the-first-release]]). x86-64 is not proven, as for A4 ([[install-proven-on-x86-64]]). CI is paused ([[ci-paused-on-github]]).

### How it was built and reviewed

One agent built F3 on 2026-11-30 in a git worktree of its own (the branch `agent-a2f29927832c951bb`), while another built step D2 ([[sign-in-and-out]]). Both stopped before committing, with no wiki record. On 2026-12-01 Q asked for both to be finished and merged into main. A coordinating session committed each (`b0a5634`, `bb3798c`) and joined them on the branch `sign-in-and-account-screen`; git merged them without a conflict.

A cold review then read F3 for stuck states. Its report is not kept in the repository; the six findings are as the coordinator relayed them on 2026-12-01. A further agent fixed all six, with tests, in `8f4f9a5`.

| # | Finding | Fix |
| --- | --- | --- |
| 1 | A failed "where setup stands" request on the page's return wiped the typed fields and closed the prompt | When the app's own ask fails, a screen of setup that stands stays as it is, with what is typed in it |
| 2 | The first return to the page erased step 1's and the sign-in's notes | A note belongs to its screen, and goes only when the server's answer opens another screen |
| 3 | "Waiting…" had no exit when the browser never answers | A limit of 330 seconds (`PROMPT_LIMIT_MS`): the flow closes the prompt, takes the fields back, and says so (`words.account.noAnswer`) |
| 4 | A refused field typed back to the same text showed nothing on the next press | The field shows its sentence again, and the press tells it; the text is not sent a second time |
| 5 | A return to the page during the prompt or the creating could land on a bare sign-in | No ask is made then, and an answer that comes then is dropped; step 2's own answer says what comes next |
| 6 | Three small mismatches of the status line, the busy mark and the button's words | The button reads "Try again" only under a sentence that says to press it (`namesRetry`); a problem takes the line beside the button away; the button is busy no longer once a press that waited is answered |

The same commit made the sentence of `busy` true for every step (see the table of the words above).

### Joined with step D2

At the joining (`369fdac`), the sentence of `claimed_by_you` and the sign-in's note `words.screens.signIn.createdNotSignedIn` promise no sign-in: the server signs a person in since step D2, but the app's sign-in screen is step F4 and says that it is not built. A test in `app/wording.test.ts` holds step 2's words to promising none. F4 changes both.

## Deviations from the plan

- **The fields stand one under the other.** The prototype has two side by side.
- **The button is never disabled.** The plan's note at F3 said to let the button be pressed only while the app holds options. A press without options makes no passkey, and says why.
- **A closed prompt is no problem**, and the browser's other answers have sentences of their own. The plan's check names only a cancelled passkey and a browser without passkeys.
- **A limit of 330 seconds on the browser's prompt.** Not in the plan.
- **What was typed is kept 15 minutes in the page's memory** while step 1 comes first again. Not in the plan.
- **The behaviour is a module of its own**, `accountFlow.ts`, apart from the screen.
- **The plan's note to check the content security policy in a browser with the page host script** is the browser check above, still to come.
- **`claimed_by_you` lands on a sign-in that is not built.** The plan's note said it goes to the sign-in; the note there says that the account exists and promises no sign-in.

## Follow-ups

- Q reviews [[account-screen-choices]] before the phase ends.
- Step F4 builds the sign-in screen: it changes the sentence of `claimed_by_you` and the note `createdNotSignedIn`, and adds a page host function for `navigator.credentials.get`. The plan's note at F4 has the rest. Done on 2026-12-01 by step F4 ([[sign-in-screen]]); noted here on 2026-12-02.
- Done: the three placeholders are filled; "Verification" holds the gates' results. Checked on 2026-12-02 by the sweep ([[phase-2-leftovers]]). The line read, until then: "The coordinator fills the three placeholders above."
- Owed: a passkey of a real device; a run on an x86-64 machine ([[install-proven-on-x86-64]]).
