---
title: "What comes after step 2: the vault's page, the desktop notice and the page's icon"
type: work-item
project: observatory
status: done
plan: "[[install-and-claim]]"
owner: Q
started: 2026-12-01
finished: 2026-12-01
refs:
  - 995065b
  - b8df454
  - app/setup/screens.tsx
  - app/setup/Screen.tsx
  - app/desktop/DesktopNotice.tsx
  - app/nsh.json
  - app/assets/icon.py
  - app/assets/icon.png
  - app/ui/TextField.tsx
  - app/ui/StatusLine.tsx
  - app/wording.ts
  - app/wording.test.ts
  - app/config.test.ts
  - app/App.test.tsx
  - app/setup/SignInScreen.test.tsx
  - app/setup/AccountScreen.test.tsx
created: 2026-12-01
updated: 2026-12-02
sources:
  - app/setup/screens.tsx
  - app/setup/Screen.tsx
  - app/desktop/DesktopNotice.tsx
  - app/nsh.json
  - app/assets/icon.py
  - app/ui/TextField.tsx
  - app/ui/StatusLine.tsx
  - app/wording.ts
  - app/wording.test.ts
  - app/config.test.ts
  - app/App.test.tsx
  - app/setup/SignInScreen.test.tsx
  - git show 995065b
  - git diff main..b8df454
related:
  - "[[phase-2-open-points]]"
  - "[[install-guide]]"
  - "[[install-and-claim]]"
  - "[[what-comes-after-choices]]"
  - "[[app-tests-in-a-real-browser]]"
  - "[[what-to-report-to-nsh]]"
  - "[[sign-in-screen]]"
  - "[[sign-in-screen-choices]]"
  - "[[account-screen]]"
  - "[[setup-code-screen]]"
  - "[[app-shell]]"
  - "[[app-shell-choices]]"
  - "[[setup-state]]"
  - "[[app]]"
  - "[[deploy]]"
  - "[[observatory-server]]"
  - "[[back-end-gate]]"
  - "[[product-facts]]"
  - "[[how-a-server-says-setup-is-finished]]"
  - "[[first-admin-after-the-claim]]"
  - "[[text-spacing-in-nsh]]"
  - "[[firefox-in-the-first-release]]"
  - "[[install-proven-on-x86-64]]"
  - "[[ci-paused-on-github]]"
  - "[[browser-test-of-the-install]]"
  - "[[phase-2-leftovers]]"
  - "[[small-choices-left-by-phase-2]]"
tags:
  - app
  - setup
  - accessibility
  - desktop
  - phase-2
---

## What was done

The page that a signed-in person sees in phase 2 is finished. It says that the first two steps of setup are done, that the vault is not in this version, and how to come back. The macOS app's notice is a screen in setup's shell. The browser app has an icon of its own. This carries out step F5 of the [[install-and-claim|phase 2 plan]]. The app is described in [[app]]. The builder's choices are proposed in [[what-comes-after-choices]].

The step's check looked at every screen of setup in a browser. It found one serious defect and two smaller ones in earlier screens; all three are fixed here.

**The vault's page** (`NextStepScreen` in `app/setup/screens.tsx`). It is what `next_step: null` and `next_step: "vault"` land on, as since step E1 ([[setup-state]]). Until this step it was step F1's placeholder, with "This part is not built yet."

| Part | What was built |
| --- | --- |
| The heading | "The first two steps of setup are done". Was "Next: where Observatory keeps keys and passwords" until 2026-12-01 |
| The line | "Step 3 of 10. The next step, the vault, comes with a later version of Observatory." Was "Step 3 of 10. Setup goes on with the vault." until 2026-12-01 |
| The list, a card of three rows, named "Where setup stands" for a screen reader | "Setup code": "Done. The server accepted your setup code. No code is needed now." "Your account": "Done. Your account is saved, and your device keeps its passkey." "Vault": "Not in this version. The vault is where Observatory keeps keys and passwords." |
| The mark beside each row | A ring with a tick, in the theme's `success`, for a step that is done; a ring with a dash, in `input`, for the vault. It is drawn from views, and hidden from a screen reader: each sentence starts with the same fact in words |
| Under the list | "Nothing is lost, and you can close this page. To come back, open the server's address in your browser and sign in with your passkey." It takes the place of "Saved after every step. You can stop and come back." on this page |
| The last lines | The button "Sign out" and, after it, "Signed in as <name>, <work email>.", as step F4 built them ([[sign-in-screen]]) |

**A step that this page has no screen for.** A newer server can name a step that this page does not know. The page then keeps its heading "Setup goes on", and its card says "This page has no screen for the next step of setup. Reload the page, which loads the version the server has." Was "This part is not built yet." until 2026-12-01. "Saved after every step. You can stop and come back." and the sign-out stay under it.

**The desktop notice** (`app/desktop/DesktopNotice.tsx`). The macOS app cannot sign in in phase 2, so it shows one notice. It is now a screen as setup's are: the shell's bar with the theme toggle, a heading that takes the focus, one line, and a card.

| Part | Words |
| --- | --- |
| The bar | "Observatory", "Setting up Observatory" and the toggle "Dark theme". It names no company: the app asks the server nothing |
| The heading | "Set up Observatory in your browser" |
| The line | "This version of the desktop app cannot sign in yet." |
| The card | "Open the server's address in a web browser, and set up Observatory there." "The install printed the address on the server. If you do not have it, ask whoever runs the server." |

The notice shows no address, because the macOS app does not know the server's in phase 2. Until 2026-12-01 it was two texts in the middle of the window, without the bar: the heading, and "This release of the desktop app cannot sign in yet. Open the server's address in a web browser to set up Observatory."

**The page's icon** (`app/nsh.json`, `app/assets/icon.py`, `app/assets/icon.png`). `app/nsh.json` names `assets/icon.png` as `icon.web`. By the comment in `app/config.test.ts`, `nsh package --target web` resizes it to 32, 180, 192 and 512 pixels and names the first in the page as its icon. So no page asks for `/favicon.ico` any more. That path itself still answers 404. The picture is this project's own drawing: a square with round corners in the light theme's `primary`, and on it a white ring with a white dot. `app/assets/icon.py` draws it, 1024 pixels square, with Python's `zlib` alone, and gives the same bytes on every run. It is a plain mark and not a logo: `PRODUCT.md` records that Observatory has none. Only `web` is set, so the macOS app keeps the system's icon.

**Line length** (`app/ui/StatusLine.tsx`, `app/setup/Screen.tsx`). A boxed note is 560 points wide at most, as wide as a form's card, and starts at the card's left edge. The line under a screen's heading is 720 points wide at most, about 100 characters. The vault's list and the line under it are 560 points wide at most.

**The words** (`app/wording.ts`). The new group `words.after` holds the vault page's sentences. `words.screens.later.noScreen` took the place of `words.screens.notBuilt`. `words.desktop` has two new sentences, `open` and `where`. The file's comments keep each old wording. `app/wording.test.ts` holds the new sentences to four more rules: neither page names a date, says "soon" or "will", or says that something is not built; the vault's page does not say that setup goes on; the desktop notice holds no address; and both pages say "version", never "release".

### Defects found in earlier screens

| # | Defect | How serious | What was done |
| --- | --- | --- | --- |
| 1 | In a real browser, the return key in step 2's first field, and an email that the server refused, each ended the page for good. NSH 0.7.2 draws `<input type="email">` for a field with `keyboardType="email-address"`. A browser throws when such a field is given a selection (`setSelectionRange`), and NSH's page stops on that throw ("RefCell already borrowed"). Both paths move the focus to the email field and set a selection | Serious: the person must reload, and loses what was typed | Fixed in `app/ui/TextField.tsx`: an email field in a browser takes the focus and no selection, and the browser puts the caret at its end. Everywhere else a field still gets its selection |
| 2 | A boxed note ran the width of the page: 1200 points at 1440 wide, 176 characters to a line | Small | Fixed: the cap of 560 points above |
| 3 | An empty status line under a button still got the gap that its parent puts between its children, so a card's lower edge stood 8 to 16 points further off than its upper edge | Small | Fixed in `app/ui/StatusLine.tsx`: while the line is empty it is taken out of its parent's layout |
| 4 | At 390 points wide, the command `observatory reset-admin` wraps at its hyphen | Small | Not fixed |

Defect 1 reached `main` unseen. An existing test of step 2 covered the path, but it fails only under `nsh test --target web`, in a real browser, and the gate runs the tests headless, where no browser throws. [[app-tests-in-a-real-browser]] asks whether the gate, or a second check, should run them in a browser. The gap in NSH is recorded in [[what-to-report-to-nsh]], as gap 9.

## Changes

Built on the branch `agent-a11b8dd6458368696`, in a git worktree, as one commit (`995065b`). The coordinator put it on the branch `what-comes-after` (`b8df454`).

| File | Change |
| --- | --- |
| `setup/screens.tsx` | The vault's page: `StepMark`, `StepRow`, `StepsSoFar`; `NoScreen` for a step without a screen. `NotBuilt` and `SavedNote` are gone |
| `setup/Screen.tsx` | The line under the heading is 720 points wide at most, and has the test id `screen-line` |
| `desktop/DesktopNotice.tsx` | The notice in setup's shell, with a card |
| `nsh.json` | `"icon": {"web": "assets/icon.png"}` |
| `assets/icon.py`, `assets/icon.png` | New. The script that draws the icon, and the icon |
| `ui/TextField.tsx` | An email field in a browser takes no selection |
| `ui/StatusLine.tsx` | An empty line is out of the layout; a boxed note is 560 points wide at most |
| `wording.ts`, `wording.test.ts` | The sentences above, and their tests |
| `config.test.ts` | The contrast of every pair of the theme that setup draws, in both themes; the icon's declaration and size |
| `App.test.tsx` | The desktop notice: its seven texts, its heading, both themes, the focus, and that every text stays inside the window at 390 and 1440 wide |
| `setup/SignInScreen.test.tsx` | At 390 and 1440 wide, light and dark: the vault's page (what it says and in which order, the marks, the widths, where Sign out stands); a step without a screen; a note no wider than the card; and the sign-in's card as far under its button as over it |
| `setup/AccountScreen.test.tsx` | One test waits for "Signed in as …", which comes a moment after the page in a browser |

No file of the server, the host tool or `deploy/` changed.

## Verification

- **The plan's check: screenshots of F2 to F5 at 1440 and 390 points wide, in light and dark; text size and contrast checked. Met, with one part not on record.** The builder took 35 states of setup's screens in a browser, each at both widths and in both themes: 140 shots. It also took the desktop notice from the real macOS app, and the vault's page from a real local install, each at both widths and in both themes, and the sign-in of that install after a sign-out, once. These nine shots were looked at and not measured. The 35 states: loading; the two problem screens; step 1 empty, with a field's error, with a problem and with the note of a person sent back; step 2 empty, ready, with field errors of its own and of the server's, with a problem, and after the return key into the email field; the sign-in plain, with each of its six notes, with a problem, and with the recovery code's field with and without its error; the reset empty, with a wrong code, checked, and with "may be saved"; the vault's page, with a sign-out problem and with long names; a step without a screen; and the focus ring on the toggle, a field, the main button and a quiet button. The measured texts are in DM Sans and DM Mono, so the shots show the app's own fonts, as the note at F5 asked.
- **Who looked.** The builder looked at about half of the shots. The coordinator looked at the vault's page from the real install, in both themes and at both widths, and at the reset's wrong-code state at 390 wide. Nobody looked at every shot.
- **Not on record: the comparison with screen 18 of the prototype.** No result of a shot-by-shot comparison was relayed. The code's comments say which parts of the prototype the vault's rows and marks follow (`docs/prototype/Setup.dc.html`).
- **The measurements, over all 140 shots.** They were read from the pages themselves, not from the pictures.

| Measured | Result |
| --- | --- |
| A page wider than its window | None: every page's scroll width is its window's width |
| Targets (buttons, the toggle) | 456 measured. None is under 44 points in either direction; the smallest are 44 points high |
| Text sizes | 14, 15, 18, 20, 26 and 32 pixels. None is under 12. Of 2376 texts, 990 are 14 pixels and 1032 are 15 |
| Contrast of text as drawn | 26 pairs of colours. The lowest is 5.17, white on `primary` in the dark theme; every pair passes 4.5 |
| The longest line at 1440 wide | 165 characters, 1085 pixels: the sentence of the problem screen for `not_ready`. The caps of 560 and 720 points do not cover a problem's sentence |
| Headings, titles and focus | Each state but the loading screen has one first-level heading, and the page's title is the heading and "· Observatory"; the loading screen has no heading and the title "Observatory". The focus is where the screen's rules put it: the heading, the field with an error, or the button under a problem |

- **What the measuring file lists as findings.** Its header counts 240, and it lists 236. 140 are one text, "Hg", drawn 10000 points left of the page, once on every shot: nothing a person sees. 68 are the browser's console lines for requests that the faked server refused on purpose (401, 403, 409, 410, 422, 500, 502, 503 and an empty answer). 28 are a console warning in the shots where a passkey is made against the faked server's options: `pubKeyCredParams` lacks one of the default algorithms, ES256 and RS256. Whether a real install's options draw that warning was not looked at.
- **The lowest contrast pairs, as drawn.**

| Ratio | Theme | Pair | Limit |
| --- | --- | --- | --- |
| 5.17 | dark | white on `primary` (`#2563eb`), the main button | 4.5 |
| 5.47 | light | white on `#3460dc`, a fill that is no token of the theme's, measured on the button "Try again" | 4.5 |
| 5.97 | dark | white on `#225bd6`, the same button in the dark theme | 4.5 |
| 6.70 | light | white on `primary` (`#1d4ed8`), the main button | 4.5 |
| 8.51 | dark | `subtle` on `card` | 4.5 |
| 4.51 | dark | the `input` border on `card` (from the theme's values, in `config.test.ts`) | 3 |
| 4.55 | light | the `input` border on `background` (the same) | 3 |

- **Contrast is now held by a test.** `app/config.test.ts` works out WCAG's contrast for 13 pairs of text and 8 pairs of a boundary, a focus ring or a mark, in each theme, from the values in `app/theme.json`, and fails a text pair under 4.5 or another under 3. A second test pins the four closest values: 6.70 and 5.17 for white on `primary`, 4.55 and 4.51 for the `input` border.
- **The builder's gate.** The builder ran `./scripts/lint.sh` in its worktree and reported that it passed, with 507 app tests.
- **Step 2's tests in a real browser.** The coordinator ran `nsh test app/setup/AccountScreen.test.tsx --target web` on `main`: 69 of 78 passed, 9 failed. On this branch 75 passed and 3 failed. So the fix of defect 1 repaired six tests and broke none. The three that remain are older faults.
- **Every test file of the app in a real browser, and the three older faults:** done on 2026-12-01, on `9ebd973`. All three were faults of the tests, not of the app. Two (`name_malformed`, `organisation_name_malformed`): the probe of where the focus is typed a letter into a field whose text the app had selected, so the browser replaced the text; one shared probe, `focusIsIn` in `app/testing/focus.ts`, now moves the caret first, and takes the place of three copies. One ("one request at a time"): a route's delay runs on the app's clock headless and in real time in a browser, so the first answer had come before the second change; the test now gives each answer itself. Then every test file of the app ran in Chromium with `nsh test <file> --target web`, and every test passed: App 5, wording 19, config 10, web/host 23, api/setupState 12, api/signIn 8, api/claim 26, api/account 5, api/client 26, accountFlow 25, signInFlow 37, resetFlow 35, SetupApp 36, SetupCodeScreen 62, AccountScreen 78, SignInScreen 103: 510 in all, as the agent that made the fixes reported it. The same commit holds the problem screen and the problem message to 560 points wide, about 80 characters a line; the measuring had found 165 characters a line there at 1440 wide.
- **The full gate on the branch `what-comes-after`:** passed on Q's Mac on 2026-12-01, on `9ebd973`, the last commit of code: 510 app tests, 20 in the step of the generated types, and cargo tests of 179, 4, 3, 204, 24, 250, 30, 1, 4, 9, 33, 14, 1 and 3 per file.
- **The Linux gate** (`./scripts/gate-in-linux.sh`): passed on 2026-12-01 on `9ebd973`, in an `ubuntu:24.04` container on Linux for arm64, with the same counts as on the Mac. x86-64 is not proven.
- **Not verified:** the icon was not looked at in a browser's tab for this record, and the names of the icon files in the packed site were not read. No passkey of a real device has been used. Safari and Firefox are not tried ([[firefox-in-the-first-release]]). x86-64 is not proven ([[install-proven-on-x86-64]]). CI is paused ([[ci-paused-on-github]]). Text spacing is as before: NSH does not re-wrap text whose spacing a person widens ([[text-spacing-in-nsh]]).

### How it was built

After steps D3, D4 and F4 were merged and pushed (`ed19829`), Q asked for F5 to be built, and to be merged and pushed once its gates pass. One agent built it in a git worktree, on the branch `agent-a11b8dd6458368696`, as the commit `995065b`. The coordinating session put it on the branch `what-comes-after` (`b8df454`).

No cold review of this step is on record.

## Deviations from the plan

- **The page does not say that setup continues with the vault.** The plan's step reads "The page that says setup continues with the vault". In this version setup does not continue: no server of phase 2 has step 3. The page says what is done and what waits ([[what-comes-after-choices]], choice 1).
- **An icon.** The plan's step names none. The note at F5 recorded that the page asks for `/favicon.ico`, which answers 404.
- **Fixes to earlier screens**: the email field, the width of a note, and the empty status line. The plan's check found them.
- **A step without a screen says to reload.** Not in the plan.
- **The contrast test.** The plan asked for contrast to be checked; it is now also held by `app/config.test.ts`.
- **The desktop notice shows no address.** The plan says "the desktop notice that points to the browser". It points to the browser, and says where a person finds the address.

## Follow-ups

- Q reviews [[what-comes-after-choices]] before the phase ends.
- New open question: [[app-tests-in-a-real-browser]].
- Done: the three placeholders are filled; "Verification" holds the gates' results. Checked on 2026-12-02 by the sweep ([[phase-2-leftovers]]). The line read, until then: "The coordinator fills the three placeholders above."
- Fixed on 2026-12-02 ([[phase-2-leftovers]]): a command stays on one line ([[app]], "Known issues"). The line read, until then: "Not fixed: at 390 points wide, `observatory reset-admin` wraps at its hyphen."
- Found while this record was written, not fixed, because this record changes no code: a problem's sentence still runs 165 characters to a line at 1440 wide. The caps of this step cover a note and the line under a heading only. Fixed on 2026-12-01 (`9ebd973`): a problem's message is 560 points wide at most ([[app]], "Known issues"); noted here on 2026-12-02.
- `/favicon.ico` itself still answers 404. No page of the app asks for it ([[small-choices-left-by-phase-2]], row 3).
- The macOS app has the system's icon until Observatory has a logo. Then replace `app/assets/icon.png` and remove `app/assets/icon.py`, as the script's own comment says.
- Step G1 must not look for the vault page's old title; the plan's note at G1 says what to assert on. Done in G1 on 2026-12-01 ([[browser-test-of-the-install]]): the test asserts on "Sign out" and on "Signed in as" with the typed name and work email, and on no title or row. It did not take up two other points of that note: it does not press the return key in step 2's first field, and it does not check `/favicon.ico`. Both were added on 2026-12-02 (`3bfa6df`).
- Step G2: `README.md` and the spec's copies. The plan's note at G2 says which. Done on 2026-12-02 by step G2 ([[the-record]]): `README.md` is current, and the spec's changes are a proposal for Q.
- The comparison with screen 18 of the prototype is not on record; see Verification.
- Owed: a run on an x86-64 machine ([[install-proven-on-x86-64]]).
