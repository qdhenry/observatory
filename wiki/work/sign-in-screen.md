---
title: "The app's sign-in: the passkey, the recovery code, the reset code and the sign-out"
type: work-item
project: observatory
status: done
plan: "[[install-and-claim]]"
owner: Q
started: 2026-12-01
finished: 2026-12-01
refs:
  - 9998bfd
  - a7f3fbc
  - de82dd5
  - app/setup/shownAgain.ts
  - app/setup/SignInScreen.tsx
  - app/setup/SignInScreen.test.tsx
  - app/setup/signInFlow.ts
  - app/setup/signInFlow.test.ts
  - app/setup/ResetScreen.tsx
  - app/setup/resetFlow.ts
  - app/setup/resetFlow.test.ts
  - app/setup/SignedIn.tsx
  - app/setup/holding.ts
  - app/setup/accountFlow.ts
  - app/setup/SetupApp.tsx
  - app/setup/screens.tsx
  - app/api/signIn.ts
  - app/api/signIn.test.ts
  - app/api/passkeys.ts
  - app/web/host.js
  - app/web/host.d.ts
  - app/web/host.test.ts
  - app/nsh.json
  - app/config.test.ts
  - app/testing/fakePasskeys.js
  - app/testing/origin.ts
  - app/ui/TextField.tsx
  - app/ui/Button.tsx
  - app/wording.ts
  - app/wording.test.ts
created: 2026-12-01
updated: 2026-12-02
sources:
  - app/setup/SignInScreen.tsx
  - app/setup/signInFlow.ts
  - app/setup/ResetScreen.tsx
  - app/setup/resetFlow.ts
  - app/setup/SignedIn.tsx
  - app/setup/holding.ts
  - app/setup/SetupApp.tsx
  - app/api/signIn.ts
  - app/api/passkeys.ts
  - app/web/host.js
  - app/nsh.json
  - app/config.test.ts
  - app/wording.ts
  - git log main..de82dd5
related:
  - "[[passkey-trial-through-nsh]]"
  - "[[install-and-claim]]"
  - "[[sign-in-screen-choices]]"
  - "[[emergency-rule]]"
  - "[[emergency-rule-choices]]"
  - "[[emergency-rule-and-reset-decisions]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[reset-choices]]"
  - "[[sign-in-and-out]]"
  - "[[sign-in-choices]]"
  - "[[sign-in-options-in-a-signed-cookie]]"
  - "[[account-screen]]"
  - "[[account-screen-choices]]"
  - "[[setup-code-screen]]"
  - "[[app-shell]]"
  - "[[app]]"
  - "[[observatory-server]]"
  - "[[back-end-gate]]"
  - "[[nsh-passkey-user-activation]]"
  - "[[what-to-report-to-nsh]]"
  - "[[first-admin-after-the-claim]]"
  - "[[firefox-in-the-first-release]]"
  - "[[reset-options-held-by-two-browsers]]"
  - "[[install-proven-on-x86-64]]"
  - "[[ci-paused-on-github]]"
  - "[[what-comes-after]]"
  - "[[what-comes-after-choices]]"
  - "[[browser-test-of-the-install]]"
  - "[[phase-2-leftovers]]"
  - "[[fonts-in-the-app-test-entries]]"
tags:
  - app
  - sign-in
  - passkeys
  - accessibility
  - phase-2
---

## What was done

The app has its sign-in. A person whose session ended presses "Sign in", the browser asks for the passkey, and the page lands where setup stands. When the server asks for a recovery code, the screen shows a field for it. A person whose passkey is lost opens the reset from the same screen, types the code that `observatory reset-admin` printed, and makes a new passkey. The page of a signed-in person says who is signed in, and has "Sign out". This carries out step F4 of the [[install-and-claim|phase 2 plan]]. The app is described in [[app]]. The builder's design choices are proposed in [[sign-in-screen-choices]].

The screens call the server's routes of step D2 ([[sign-in-and-out]]), step D3 ([[emergency-rule]]) and step D4 ([[reset-of-the-first-org-admin]]).

**The sign-in** (`app/setup/SignInScreen.tsx`, `app/setup/signInFlow.ts`).

| Part | What was built |
| --- | --- |
| The heading and line | "Sign in to go on with setup"; "Setup is saved on the server. Sign in with your passkey to go on where you stopped." |
| The note | A boxed line, when how the person came here needs saying: an install claimed already, an account made without a session, a session that ended, a sign-out, or a reset just done |
| The button | "Sign in". It is never disabled. Beside it: "Your browser asks for the passkey you made for this install." |
| Under the card | "Is the passkey lost? Run `observatory reset-admin` on the server for a reset code.", and the button "I have a reset code" |
| While the browser asks for the passkey | The button reads "Waiting…" and is busy; another press does nothing; the reset cannot be opened |
| While the server signs the person in | The button reads "Signing in…" |

**The order that keeps the press alive**, as at step 2 ([[account-screen]]):

1. The flow asks the page whether this browser can use passkeys. One that cannot says so at once, and asks the server for nothing.
2. It fetches the sign-in's options from the moment the screen shows, one request at a time.
3. It holds options only while more than 300 of their seconds are left, on two clocks, and fetches new ones before that.
4. The press calls the page host script first, with nothing awaited before it, and only with fresh options in hand.
5. A press without such options asks no passkey: it asks for options and says so.
6. The passkey's answer goes to `POST /api/v1/sign-in`. On 200 the app asks the server where setup stands, and lands there.
7. After every answer of the server, new options are fetched at once.

**The recovery code.** While single sign-on works, the server answers the passkey alone with `recovery_code_required`. The screen then shows one field, "Recovery code", with that sentence as its error, and the hint "It has 16 letters and digits, such as ABCD-1234-EFGH-5678, and works once. Your browser asks for the passkey again when you press Sign in." The next press sends a new answer of the passkey together with the code, as typed. The flow refuses only what the server would refuse for sure, counted as the server counts it: a field with nothing left once white space and unseen characters are dropped, and one with more than 64 characters left. `recovery_code_wrong` is the field's error. The flow remembers every code that the server refused, by what the server reads from it, whatever its case, spaces and hyphens. A text that reads as one of them shows its error again at the press, and neither the passkey nor the server is asked, because each try of a code is another prompt of the browser and a flagged event of the audit log. The code and the refused readings are kept in the page's memory only. In the first build the flow compared the text as typed; the review found it.

**What each answer does at the sign-in.**

| What happened | Shown | The focus |
| --- | --- | --- |
| The server asks for a recovery code, or refuses one | The field, with its error | The field |
| A press with the field empty, or too long | The field's error; nothing is sent | The field |
| The prompt was closed or ran out of time | The line under the button: "You are not signed in: …" | Stays |
| The browser gave no answer for 330 seconds | The app closes the prompt; the line says so | Stays |
| This browser cannot use passkeys, or refuses one at this address | A problem above the button | The button |
| `sign_in_expired`, `sign_in_refused`, `sign_in_busy`, or any other problem of the server or the network | A problem above the button; "Try again" only under a sentence that says to press it; new options at once | The button |
| The server signed the person in, and then says this browser is not signed in | "The server signed you in, but this browser did not keep the sign-in. Check that this browser allows cookies for this address, then press Sign in." | The button |
| Signed in | The page the server names: in phase 2, the vault page | Its heading |

**The reset** (`app/setup/ResetScreen.tsx`, `app/setup/resetFlow.ts`). "I have a reset code" opens it in the sign-in's place.

| Part | What was built |
| --- | --- |
| The heading and line | "Create a new passkey with a reset code"; "Use this when the first org admin's passkey is lost. The new passkey takes the place of the old one." |
| Above the field | "Run `observatory reset-admin` on the server for a reset code. The code works once, within 24 hours." |
| The field | "Reset code", with the hint "Small letters, spaces and the hyphen are fine." It is read like a setup code |
| The one button | "Check the code" sends the code. Once the server took it, the button reads "Create a passkey", and that press makes the new passkey. It reads so exactly while the flow holds options, checked less than 5 minutes ago, for the code as the field holds it |
| Under the card | "Back to sign-in" |
| After the reset | Nobody is signed in. The sign-in opens again, with the note "Your new passkey is saved. It is now the account's only way in: the old passkey no longer works. Sign in with the new passkey." |

| What happened at the reset | Shown | The focus |
| --- | --- | --- |
| A press with the field empty | The field's error | The field |
| `reset_code_malformed`, `reset_code_wrong`, `reset_code_expired` | The field's error. A refused code typed back is not sent again while it reads the same | The field |
| The server took the code | "The reset code is right. Press Create a passkey to make the new passkey." | Stays |
| The check is more than 5 minutes old | The button reads "Check the code" again, and the line says why | Stays |
| The page is shown again while a checked code is held | The options are dropped, and the flow checks the code again by itself. The button reads "Check the code" until that check passes. A code that the check finds used is the field's error | Stays |
| A reset got no answer that the page could read, and the code no longer works since | A problem above the button: "The new passkey may be saved, although this page got no answer that says so. Press Back to sign-in, and sign in with the new passkey. If that does not work, run `observatory reset-admin` on the server for a new code." | The way back to the sign-in |
| The code ends in less than 5 minutes | The field says to run `observatory reset-admin` for a new code | The field |
| The prompt was closed, ran out of time, or the browser gave no answer | The line under the button | Stays |
| A code of the passkey, or any other problem | A problem above the button; the flow checks the code again at once, without a word, so that the next press can make the passkey | The button |
| The new passkey is saved | The sign-in, with its note | Its heading |

**Who is signed in, and the sign-out** (`app/setup/SignedIn.tsx`). The vault page, which a signed-in person sees in phase 2, now ends with the button "Sign out" and, after it, "Signed in as <name>, <work email>." The page asks `GET /api/v1/me` once, as it appears. An answer of `not_signed_in` means the session ended: the app asks where setup stands and lands on the sign-in, whose note says why. Any other failure of that request shows nothing. "Sign out" ends the session, and the app lands on the sign-in with the note "You are signed out."

**The page host script** (`app/web/host.js`, `app/api/passkeys.ts`). A fourth function, `passkey.get`, calls `navigator.credentials.get` with the server's options and no `mediation`, in the same turn as it is called, and answers `{"outcome":"signed","credential":…}`. `app/nsh.json` grants four exact names now: `passkey.supported`, `passkey.create`, `passkey.get` and `passkey.cancel`. One function of the script serves both making a passkey and asking one for its answer. A browser without `parseRequestOptionsFromJSON` or a working `toJSON()` gets the same work done by hand.

**The shared rules** (`app/setup/holding.ts`, new). The three flows that use a passkey share how long held options may still be used, the limit of the browser's prompt, and whether a sentence names the Try again button. Step 2's flow had them; they moved here.

**The app does not take a screen away mid-act** (`app/setup/SetupApp.tsx`). While the sign-in or the reset has the browser's prompt open or a request of the person's runs, the app's own ask of where setup stands, as when the page is shown again, is not made.

**The calls** (`app/api/signIn.ts`, new): `requestSignInOptions`, `signIn`, `getMe`, `signOut`, `requestResetOptions` and `resetPasskey`, each read through the generated types.

**The words** (`app/wording.ts`). Sentences for the sign-in, the reset and the sign-out, under the rules that `app/wording.test.ts` checks. Changed with this step, old wording kept in the file's comments:

| Sentence | Now | Until 2026-12-01 |
| --- | --- | --- |
| `claimed_by_you` | "… Reload the page, then sign in with the passkey you just made." | "… Keep the passkey you just made: the account has no other. Reload the page to see where setup stands." |
| The sign-in's note after step 2 | "… Sign in with the passkey you just made: it is the account's only way in." | "… Keep the passkey you just made: it is the account's only way in." |
| The line beside step 2's button | "No password: your device keeps the passkey, and your fingerprint, face or PIN signs you in." | "… unlocks it." |
| `recovery_code_required` | "While single sign-on works, this account needs a code from its recovery kit as well as the passkey. Type one of the codes, then press Sign in." | "… This version of the server cannot take one yet. Ask whoever runs the server to update it." |

`errorSentences` has one sentence for each of the server's 31 codes (was 27).

## Changes

Built on the branch `agent-ab328a6c739be96fb` (`9998bfd`), joined with steps D3 and D4 on `emergency-reset-and-sign-in` (`a7f3fbc`), and fixed after the review (`de82dd5`).

| File | Change |
| --- | --- |
| `setup/SignInScreen.tsx`, `setup/signInFlow.ts` | New. The sign-in's screen, and what it does apart from how it looks |
| `setup/ResetScreen.tsx`, `setup/resetFlow.ts` | New. The reset's screen and flow |
| `setup/SignedIn.tsx` | New. Who is signed in, and the sign-out |
| `setup/holding.ts` | New. The rules of held options, the prompt's limit, `namesRetry` |
| `setup/shownAgain.ts` | New, in `de82dd5`. The signal that the page is shown again, which the app and the reset both act on; it was a function of `SetupApp.tsx` |
| `setup/accountFlow.ts` | Uses `holding.ts`; its own copies are gone |
| `setup/SetupApp.tsx`, `setup/screens.tsx` | The sign-in in place of its placeholder; `onBusy`; the notes for a session that ended and for a sign-out; the vault page holds `SignedIn` |
| `api/signIn.ts` | New. The six calls and their readers |
| `api/passkeys.ts`, `web/host.js`, `web/host.d.ts` | `passkey.get`, the outcome `signed`, `AssertionOutcome` |
| `nsh.json`, `testing/nsh.json`, `testing/no-host/nsh.json`, `config.test.ts` | The grant of four names, and its test |
| `testing/fakePasskeys.js`, `testing/origin.ts` | The stand-in answers `passkey.get`; the addresses of the new routes |
| `ui/TextField.tsx`, `ui/Button.tsx` | A wider code field (`long`); the button's hint |
| `wording.ts`, `wording.test.ts` | The new sentences and their tests |
| The tests | `setup/SignInScreen.test.tsx` (59 tests), `setup/signInFlow.test.ts` (31), `setup/resetFlow.test.ts` (24), `api/signIn.test.ts` (8), and more in `web/host.test.ts` and `wording.test.ts`, by a count of the source at `a7f3fbc`. `de82dd5` added tests to each of the first three, for the four fixes |

## Verification

- **The plan's check: tests for each path. Met.** `setup/SignInScreen.test.tsx`, `setup/signInFlow.test.ts` and `setup/resetFlow.test.ts` drive the passkey, the recovery code when the server asks for it, the reset code, and the sign-out, against a faked server and a stand-in for the page host script.
- **The builder's gate.** The builder ran `./scripts/lint.sh` in its worktree and reported that it passed, with 457 app tests. It also took screenshots in Chromium against a faked server, at 1440 and 390 points wide, in light and dark.
- **The full gate on the joined branch, at `a7f3fbc`,** passed on Q's Mac on 2026-12-01: 456 app tests, 20 in the step of the generated types, and cargo tests of 179, 4, 3, 204, 24, 247, 30, 1, 4, 9, 33, 14, 1 and 3 per file. The builder's count was 457; the joining removed the builder's temporary table of sentences with its test.
- **The Linux gate at `a7f3fbc`** failed in one self-test of `scripts/with-test-database.sh`, `test_ctrl_backslash_which_reaches_the_script_and_the_command`: the script did not end within 30 seconds. The machine was busy with two reviewers at the time. Everything before that self-test passed. It is run again after the fixes ([[back-end-gate]]).
- **The full gate after the fixes:** passed on Q's Mac on `de82dd5`, the last commit that changes what runs, as the agent that made the last fixes reported it: 480 app tests, 250 database tests and 204 unit tests of the server, none failed. One line of the host tool's crate documentation changed after it (five services, not four); the format check, the doc build and clippy of that crate passed with it.
- **The Linux gate after the fixes** (`./scripts/gate-in-linux.sh`): passed on `de82dd5`, in an `ubuntu:24.04` container on Linux for arm64, with the machine quiet: 480 app tests, 20 in the step of the generated types, and cargo tests of 179, 4, 3, 204, 24, 250, 30, 1, 4, 9, 33, 14, 1 and 3 per file. The run before it, on `a7f3fbc` with two reviewers at work, failed in one self-test of `scripts/with-test-database.sh` (`test_ctrl_backslash_which_reaches_the_script_and_the_command`: the script did not end within 30 seconds); that failure did not come back. x86-64 is not proven.
- **In a real browser, on a local install** (sign out, sign in, and a reset with `observatory reset-admin`, through the screens): done on `de82dd5`, in Chromium driven by Playwright with a virtual authenticator of the browser (CTAP 2, internal, with user verification), against a local install from `deploy/build.sh` at `http://localhost:8086`. Step 1 and step 2 made the first account. The vault page showed "Signed in as Ada Byron, ada@northwind.example." and Sign out. Sign out led to the sign-in with the note "You are signed out."; Sign in asked the browser for the passkey and landed on the vault page again. "I have a reset code" opened the reset in the sign-in's place; a wrong code showed its sentence at the field; the right code turned the button to "Create a passkey"; the press made the passkey, and the sign-in came back with the note that the new passkey is the account's only way in; Sign in with it landed on the vault page. The console held no fault of the content security policy. The recovery code's field was not seen in a real install: phase 2 cannot turn single sign-on on, so the server never asks for a code there. No passkey of a real device was used; Safari and Firefox were not tried.
- **The fixes of `de82dd5`** came after the gate at `a7f3fbc`; the gate after the fixes, above, is their run on record.
- **Not verified:** until the browser check above, the screens have run against a faked server only; the builder wrote four request shapes by hand, which the joining replaced with the generated types. No passkey of a real device has been used. Safari and Firefox are not tried ([[firefox-in-the-first-release]]). The recovery code's field cannot be reached in an install, because phase 2 cannot turn the setting on. x86-64 is not proven ([[install-proven-on-x86-64]]). CI is paused ([[ci-paused-on-github]]).

### How it was built and reviewed

How the three steps were built in parallel is recorded in [[emergency-rule]]. F4 was built on the branch `agent-ab328a6c739be96fb`, against a faked server, from the API contract that the coordinating session fixed first: the builder wrote the four request shapes of steps D3 and D4 by hand, and kept the sentences of their four new error codes in a temporary table, both marked for the joining. A network outage stopped the F4 builder and three reviewers once. All were resumed with their context, and lost nothing.

One cold review read F4 for stuck states, and the review of the server's fixes had one finding for the reset's screen. Their reports are not kept in the repository; the findings are as the coordinator relayed them on 2026-12-01. The fixes are in `de82dd5`.

| # | Finding | What was done |
| --- | --- | --- |
| 1 | No screen can get stuck | — |
| 2 | Two tabs, or two browsers, can each hold a reset's options for one code. The server cannot take back options that it already answered, so the second can still make a passkey after the first one's reset, which the device keeps in place of the stored one | Narrowed: when the page is shown again, the reset drops the options it holds and checks the code again by itself before its button may make a passkey (`setup/shownAgain.ts`, `resetFlow.shownAgain`). Two devices, or two tabs, that make their passkeys at the same moment remain a stated limit, recovered by `observatory reset-admin` ([[reset-options-held-by-two-browsers]]) |
| 3 | A reset that the server saved, whose answer the page lost, ends on a sentence that says to run `observatory reset-admin` again, and never says to try the sign-in | Fixed. The flow remembers a reset whose answer never came, ran out of time or could not be read. When the next check of that code says that it no longer works, the screen says that the new passkey may be saved (`words.reset.maybeSaved`), and takes the focus to "Back to sign-in". It is not the field's error, which would send a person who holds a working passkey to the server for a new code |
| 4 | A field's error and a problem can stand together and name two buttons | Fixed in the sign-in's flow: the newest thing shown decides. A problem of options that the flow fetched by itself waits while an error of the field stands, and the button goes on reading "Sign in"; a problem that answers the person's own press takes the error's place |
| 5 | A refused recovery code is sent again when only its spacing or case changed | Fixed: the flow remembers each refused code by what the server reads from it (`codeReading` of `api/claim.ts`), for as long as the screen stands |

### Joined with steps D3 and D4

The coordinating session joined F4 with the two server steps in `a7f3fbc`. The conflict was in `app/wording.ts`.

- F4's sentences were kept for the four new error codes (`recovery_code_wrong`, `reset_code_malformed`, `reset_code_wrong`, `reset_code_expired`) and for `recovery_code_required`, in place of the sentences that D3 and D4 had written: F4's name the forms' buttons, as the wording rules ask.
- The temporary table `sentencesForCodesToCome` and its test were removed: the codes are in the generated `ErrorCode` now, so the type of `errorSentences` asks for each.
- The generated types `SignInRequest`, `ResetOptionsRequest`, `ResetRequest` and `AccountOptions` were put in place of the hand-written shapes in `app/api/signIn.ts`.

## Deviations from the plan

- **A sign-out, and who is signed in.** The plan's step names the passkey, the recovery code and the reset code. The plan's note at F4 said that a sign-out needs a place in the app; it is on the vault page.
- **The reset is a screen in the sign-in's place**, not a landing of its own.
- **The reset takes two presses on one button.** The plan did not say.
- **A reset signs nobody in**, so the person signs in after it. This follows the API contract ([[reset-choices]], choice 13).
- **The page host script has four names.** The plan's note asked for the fourth.
- **`holding.ts`** is new, and step 2's flow now uses it. Not in the plan.
- **The four sentences that waited for a sign-in are changed**, as the plan's notes at D2 and F4 asked.

## Follow-ups

- Q reviews [[sign-in-screen-choices]] before the phase ends.
- Step F5 builds the vault page, which now holds "Signed in as …" and Sign out. Its screenshots must show them. The test entries in `app/testing/` do not load DM Mono, so a screenshot of a test entry shows a code field in the system's font; take F5's screenshots from the packaged app. Step F5 did so on 2026-12-01 ([[what-comes-after]]). Whether the test entries should load the fonts is asked of Q since 2026-12-02 ([[fonts-in-the-app-test-entries]]).
- Step G1 can drive the sign-in, the sign-out and a reset through the screens. The plan holds the paths.
- New open question: [[reset-options-held-by-two-browsers]].
- Done: the three placeholders are filled; "Verification" holds the gates' results. Checked on 2026-12-02 by the sweep ([[phase-2-leftovers]]). The line read, until then: "The coordinator fills the three placeholders above."
- Owed: a run on an x86-64 machine ([[install-proven-on-x86-64]]).
