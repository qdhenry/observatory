---
title: "Should the gate, or a second slower check, run the app's tests in a real browser?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-12-01
updated: 2026-12-02
sources:
  - scripts/lint.sh
  - app/ui/TextField.tsx
  - app/setup/AccountScreen.test.tsx
  - git show 995065b
related:
  - "[[phase-2-open-points]]"
  - "[[install-and-claim]]"
  - "[[what-comes-after]]"
  - "[[what-comes-after-choices]]"
  - "[[what-to-report-to-nsh]]"
  - "[[back-end-gate]]"
  - "[[app]]"
  - "[[nsh-cli-on-linux-ci]]"
  - "[[account-screen]]"
  - "[[ci-paused-on-github]]"
  - "[[browser-test-of-the-install]]"
  - "[[browser-test-choices]]"
  - "[[browser-test-in-the-gate-or-with-the-install-test]]"
  - "[[keys-and-sign-in]]"
  - "[[fonts-in-the-app-test-entries]]"
  - "[[phase-2-leftovers]]"
  - "[[interviews]]"
  - "[[checklist-records-and-sample-unit]]"
tags:
  - app
  - nsh
  - testing
  - gate
  - phase-2
---

## Question

The gate runs the app's tests headless (`nsh test app`): no browser and no window. The same tests can run in a real browser, with `nsh test app --target web`. Should the gate run them there too, or should a second, slower check do it, and when?

## Why it matters

Two real faults reached `main` unseen by the headless run. Step F5 of [[install-and-claim]] found them on 2026-12-01 ([[what-comes-after]]):

| Fault | Why the headless run passed |
| --- | --- |
| The return key in step 2's first field ended the page for good | NSH 0.7.2 draws `<input type="email">`, and only a browser throws when such a field is given a selection. An existing test covered the path |
| An email that the server refused ended the page for good | The same throw, on the path that takes the focus to the refused field |

On 2026-12-01 the coordinator ran `nsh test app/setup/AccountScreen.test.tsx --target web`. On `main`, 69 of 78 tests passed and 9 failed. On the branch with the fix, 75 passed and 3 failed. The three that remain are older faults.

What a run in a browser cannot do is recorded as gap 6 of [[what-to-report-to-nsh]]: a test that needs the stand-in for `announce`, or that moves the page to the background, skips there and is reported as passed. So the browser run adds to the headless run, and does not replace it.

| Option | Cost |
| --- | --- |
| The gate runs both | The gate needs a Chrome on every machine that runs it, and takes longer. `nsh test app --target web` has not been tried on Linux ([[nsh-cli-on-linux-ci]]), so `scripts/gate-in-linux.sh` may not be able to run it |
| A second check, run before a commit that touches `app/` | Nothing enforces it. It needs its own script, so that the command and the Chrome it needs are written down |
| A second check in CI only | CI is paused ([[ci-paused-on-github]]) |
| Leave it to the browser test of step G1 | G1 drives the paths of the installed product, not every state a test covers. It would not have pressed the return key in step 2's first field |

It blocks nothing in phase 2. It bears on every later form, and on what the first release can claim was tested.

Every test file of the app in a real browser, and the three older faults: done on 2026-12-01, on `9ebd973`. All three were faults of the tests, not of the app. Two (`name_malformed`, `organisation_name_malformed`): the probe of where the focus is typed a letter into a field whose text the app had selected, so the browser replaced the text; one shared probe, `focusIsIn` in `app/testing/focus.ts`, now moves the caret first, and takes the place of three copies. One ("one request at a time"): a route's delay runs on the app's clock headless and in real time in a browser, so the first answer had come before the second change; the test now gives each answer itself. Then every test file of the app ran in Chromium with `nsh test <file> --target web`, and every test passed: App 5, wording 19, config 10, web/host 23, api/setupState 12, api/signIn 8, api/claim 26, api/account 5, api/client 26, accountFlow 25, signInFlow 37, resetFlow 35, SetupApp 36, SetupCodeScreen 62, AccountScreen 78, SignInScreen 103: 510 in all, as the agent that made the fixes reported it. The same commit holds the problem screen and the problem message to 560 points wide, about 80 characters a line; the measuring had found 165 characters a line there at 1440 wide.

**Since step G1, on 2026-12-01** ([[browser-test-of-the-install]]). The browser test of the installed product exists. As the last row of the table says, it drives the paths of the installed product and not every state: it does not press the return key in step 2's first field, though the plan's note at G1 asked for one press. So this question stands. The gate does not run that test either; a sister question asks where it should run ([[browser-test-in-the-gate-or-with-the-install-test]]). One of its options, a second gate before a merge, would give both browser runs one home.

**Since 2026-12-02** (`3bfa6df`). The browser test now presses the return key in step 2's first two fields, and requires the focus in the next field, the heading still there, and the next field taking typing. Run against a trial of the app from before step F5, that check failed, as it should. So the fault of step F5 would now be caught by the install test with the browser test. The test still drives paths and not every state, and the gate does not run it, so this question stays open.

**Found on 2026-12-02, by the sweep of the leftovers ([[phase-2-leftovers]]).** Under `nsh test --target web`, a route that the test delays sometimes never answers until the page gets an input. The test "no problem or error of the last answer stays on screen while the server checks the next try" (`app/setup/SetupCodeScreen.test.tsx`) delayed an answer by 400 ms, and stopped at "Checking…" after `app/ui/Sentence.tsx` changed. The page was not stopped: both requests had been sent, and a press on the theme's button let the answer through. Whether the test passed followed the file's text, not what the file does: the old code with the new comment and two unused functions passed, and code that does exactly what the old code did failed, each two times out of two. With a delay of 200 ms the test passes. A note in the same file already said that a route delayed by more than about a second never answers there. So a delayed route in a browser run is not reliable, and nobody knows the rule. This is a fault of the test runner or of the stand-in for the server, as far as the sweep could tell; it did not run the installed product in a browser that day, where a real server answers. It is one more reason why a browser run of the tests needs an owner.

## Answer

