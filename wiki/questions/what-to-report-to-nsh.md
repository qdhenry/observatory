---
title: "What do we report to NSH, and who sends it?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-11-30
updated: 2026-12-02
sources:
  - app/setup/SetupCodeScreen.tsx
  - app/setup/SetupCodeScreen.test.tsx
  - app/ui/TextField.tsx
  - app/ui/ProblemMessage.tsx
  - https://nsh.dev/llms.txt
  - app/setup/AccountScreen.test.tsx
  - git show 995065b
related:
  - "[[phase-2-open-points]]"
  - "[[install-and-claim]]"
  - "[[setup-code-screen]]"
  - "[[setup-code-screen-choices]]"
  - "[[app]]"
  - "[[text-spacing-in-nsh]]"
  - "[[licences-of-the-nsh-runtime]]"
  - "[[nsh-passkey-user-activation]]"
  - "[[account-screen]]"
  - "[[account-screen-choices]]"
  - "[[sign-in-screen]]"
  - "[[sign-in-screen-choices]]"
  - "[[what-comes-after]]"
  - "[[what-comes-after-choices]]"
  - "[[app-tests-in-a-real-browser]]"
  - "[[keys-and-sign-in]]"
  - "[[macos-app-link-scheme-app-id-and-session-hand-over]]"
  - "[[phase-2-leftovers]]"
  - "[[fonts-in-the-app-test-entries]]"
  - "[[blanking-a-passage-and-the-copies-outside-the-database]]"
  - "[[interviews]]"
  - "[[what-a-document-is-in-an-interview]]"
  - "[[checklist-records-and-sample-unit]]"
tags:
  - app
  - nsh
  - accessibility
  - phase-2
---

## Question

Building the app on NSH 0.7.2 has met gaps that the app can only work around. Who reports them to NSH's maintainers, as one report or several, and when?

## Why it matters

Each gap costs the app a workaround, and some cannot be worked around. Two were recorded before step F2; step F2 met the others ([[setup-code-screen]]). Step F5 met gap 9 on 2026-12-01 ([[what-comes-after]]); until then this sentence ended "step F2 met the others".

| # | Gap | What the app does | Found |
| --- | --- | --- | --- |
| 1 | After a screen goes, NSH keeps a pointer to its removed input, with the text it held (`Player.pressFocus`, `_known`, as the review's heap snapshot showed, by the coordinator's report) | The field is emptied before the screen goes. The pointer itself stays | F2 |
| 2 | NSH keeps the last announced sentence in a live region of the page, where a screen reader reading from the top finds it again | The app empties it once it no longer holds | F2 |
| 3 | Every view that takes presses is drawn on the web with `role="button"`, whatever its `role` | A field's label takes no press, so a click on it does not move the focus to the field | F2 |
| 4 | No way to tie a label to an input, as an HTML `<label>` does | The field's name is its label through the accessibility props | F2 |
| 5 | No `name`, `id` or "required" state on an input | A form says in words which field may stay empty | F2 |
| 6 | The test runner: under `--target web`, a test that needs the stand-in for `announce`, or moving the page to the background, skips and is reported as passed; the test's accessibility tree does not report `aria-invalid`; a headless run does not apply a field's selection | Such tests are named "(headless only)"; the other facts were checked in Chrome | F2 |
| 7 | NSH does not re-wrap text whose spacing a person widens (WCAG 2.2, 1.4.12) | Nothing can be done in the app ([[text-spacing-in-nsh]]) | F1 |
| 8 | NSH publishes no licences for what its browser runtime holds | The shipped licence file says so in its first lines ([[licences-of-the-nsh-runtime]]) | B3 |
| 9 | A field with `keyboardType="email-address"` is drawn on the web as `<input type="email">`. A browser throws when such a field is given a selection (`setSelectionRange`), so `setSelection` on it throws, and NSH's page stops for good on that throw ("RefCell already borrowed"). In step 2, the return key in the first field, and an email that the server refused, each ended the page | Since 2026-12-01 an email field in a browser takes the focus and no selection; the browser puts the caret at its end (`app/ui/TextField.tsx`) | F5 |
| 10 | A part of a text (a `<Text>` inside a `<Text>`) takes no `whitespace-nowrap`, in a headless run and in Chromium alike, and a line may end after a hyphen. So a command such as `observatory reset-admin` was cut after "reset-" on a narrow window. A view inside the text keeps it whole, but NSH's accessibility tree then reads the sentence as "Run ￼ on it." and the command after it | `ui/Sentence.tsx` reads the laid-out lines (`onTextLayout`) and puts a line break before a command that is cut. A command wider than the line still wraps where NSH wraps it ([[phase-2-leftovers]]) | Sweep of 2026-12-02 |
| 11 | An app may import only files inside its own folder, also through a symbolic link. Two apps of one repository, as the app and its test entries, cannot share a font file | The test entries show the system's font ([[fonts-in-the-app-test-entries]]) | F4, tried again on 2026-12-02 |

Gaps 3 to 5 bear on every form of steps F3 and F4. Gap 7 stands against `PRODUCT.md`'s commitment to WCAG 2.2 AA. Gap 8 bears on what the first release ships.

Added on 2026-12-01, with step F5:

- **Gap 9 is two faults in one.** A selection on an email field cannot work in a browser, so NSH could leave it out there. And one throw of the page's own code should not stop the whole page for good.
- **Gap 9 reached `main` unseen**, because the gate runs the tests headless, where no browser throws. An existing test of step 2 failed for it only under `nsh test --target web`. This bears on gap 6: a run in a browser passes some tests that it skips, and a headless run passes some that a browser fails. Whether the gate should run both is its own question: [[app-tests-in-a-real-browser]].

Noted on 2026-12-02: the plan of phase 3, [[keys-and-sign-in]], found two more gaps in NSH's documentation, read that day: no page documents a way to keep a secret in the Keychain, and no page says how an app with `capabilities` may call a host that a person types at run time. Step F1 of that plan tries both on a Mac, and adds what it finds here ([[macos-app-link-scheme-app-id-and-session-hand-over]]).

## Answer

