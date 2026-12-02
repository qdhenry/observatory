---
title: "What do we report to NSH, and who sends it?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-11-30
updated: 2026-11-30
sources:
  - app/setup/SetupCodeScreen.tsx
  - app/setup/SetupCodeScreen.test.tsx
  - app/ui/TextField.tsx
  - app/ui/ProblemMessage.tsx
  - https://nsh.dev/llms.txt
related:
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
tags:
  - app
  - nsh
  - accessibility
  - phase-2
---

## Question

Building the app on NSH 0.7.2 has met gaps that the app can only work around. Who reports them to NSH's maintainers, as one report or several, and when?

## Why it matters

Each gap costs the app a workaround, and some cannot be worked around. Two were recorded before step F2; step F2 met the others ([[setup-code-screen]]).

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

Gaps 3 to 5 bear on every form of steps F3 and F4. Gap 7 stands against `PRODUCT.md`'s commitment to WCAG 2.2 AA. Gap 8 bears on what the first release ships.

## Answer

