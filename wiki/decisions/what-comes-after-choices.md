---
title: "The vault's page, the desktop notice and the page's icon: choices made in step F5"
type: decision
project: observatory
status: proposed
decided-date:
decided-by:
supersedes:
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
  - docs/prototype/Setup.dc.html
  - PRODUCT.md
  - git show 995065b
related:
  - "[[phase-2-open-points]]"
  - "[[install-and-claim]]"
  - "[[what-comes-after]]"
  - "[[app-tests-in-a-real-browser]]"
  - "[[what-to-report-to-nsh]]"
  - "[[sign-in-screen]]"
  - "[[sign-in-screen-choices]]"
  - "[[account-screen-choices]]"
  - "[[setup-code-screen-choices]]"
  - "[[app-shell-choices]]"
  - "[[setup-state-choices]]"
  - "[[install-and-claim-decisions]]"
  - "[[how-a-server-says-setup-is-finished]]"
  - "[[app]]"
  - "[[observatory-server]]"
  - "[[product-facts]]"
  - "[[browser-test-choices]]"
  - "[[keys-and-sign-in]]"
  - "[[macos-app-link-scheme-app-id-and-session-hand-over]]"
  - "[[phase-2-choices-that-phase-3-builds-on]]"
tags:
  - app
  - setup
  - accessibility
  - desktop
  - phase-2
---

## Context

Step F5 of [[install-and-claim]] builds what comes after step 2 of setup: the page of a signed-in person, and the macOS app's notice. Earlier decisions fix the frame:

- [[setup-state-choices]], proposed: a signed-in answer with no open step lands on the vault's page, because no server of phase 2 can say that setup is finished ([[how-a-server-says-setup-is-finished]]).
- [[sign-in-screen-choices]], proposed, choices 38 to 40: the page of a signed-in person ends with "Sign out" and, after it, "Signed in as …".
- [[install-and-claim-decisions]], accepted: the macOS app cannot sign in in phase 2 (Apple ties an app's passkeys to addresses fixed when the app is built), so it points to the browser.
- [[setup-code-screen-choices]] and [[account-screen-choices]], proposed: the wording rules, among them that a sentence promises nothing that is not built.
- `PRODUCT.md`: WCAG 2.2 AA, plain words, targets of 44 points, light and dark, and no logo yet.

Claude made the choices below while building the step on 2026-12-01 ([[what-comes-after]]). One agent built it in a git worktree. Every row is proposed until Q accepts it.

### How to review

The choices are in five groups, one per sitting. Each row names the option not taken and why. Where the code gives no reason, the row says "Claude's reading".

| Sitting | Group | Choices |
| --- | --- | --- |
| 1 | The vault's page | 1 to 10 |
| 2 | The length of a line | 11 to 14 |
| 3 | The desktop notice | 15 to 19 |
| 4 | The page's icon | 20 to 25 |
| 5 | The email field, and the tests | 26 to 30 |

## Decision

### 1. The vault's page

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 1 | **The title says what is done: "The first two steps of setup are done".** The line says what waits: "Step 3 of 10. The next step, the vault, comes with a later version of Observatory." | The old title and line, "Next: where Observatory keeps keys and passwords" and "Setup goes on with the vault.": they said that setup goes on, which is untrue in this version. No server of phase 2 has step 3 |
| 2 | The page lists three steps in a card of their own: the setup code, the account, the vault. It follows the prototype's rows of what is done and what waits ("What your unit still needs" in `docs/prototype/Setup.dc.html`) | The prototype's list of all ten steps: the server reports no state of a step ([[setup-code-screen-choices]], choice 27). These three are the ones this page can speak for |
| 3 | The list is an ordered list on the web (`ol`, `li`), named "Where setup stands" for a screen reader | Plain views: Claude's reading, a screen reader would not say that the rows are a list, nor how many |
| 4 | **Each row's sentence starts with where the step stands, in words:** "Done." or "Not in this version." The mark beside it only adds a picture, and is hidden from a screen reader | A mark with a name of its own: the fact would be read twice. A mark alone: `PRODUCT.md` lets no icon stand without a label, and colour alone tells nothing |
| 5 | **The marks are drawn from views:** a ring with a tick in `success` for a step that is done, a ring with a dash in `input` for one that waits, as the prototype marks them (`circle-check`, and `minus` in its step list) | An image from `app/assets/`: a test entry cannot import assets, because an app may import only files inside its own folder, so no test could open the page |
| 6 | The vault's row says "Not in this version", and what the vault is: "where Observatory keeps keys and passwords" | "Not built yet": the page promises nothing, and a person does not need the project's state |
| 7 | **Nothing on the page names a date or promises what is not built.** `app/wording.test.ts` fails a year, "soon", "shortly", "coming", "will", a week, a month or a quarter in these sentences, and "not built" | A date for the vault: none is decided |
| 8 | Under the list: "Nothing is lost, and you can close this page. To come back, open the server's address in your browser and sign in with your passkey." It takes the place of "Saved after every step. You can stop and come back." on this page | Keep the old line: the person has no next step to stop in, so the line says what they can do now |
| 9 | "Sign out" and "Signed in as …" stay the page's last lines, as step F4 built them | — |
| 10 | **A step that this page has no screen for says to reload:** "This page has no screen for the next step of setup. Reload the page, which loads the version the server has." A server that names such a step is newer than the page | "This part is not built yet.": it is built, on the server that named it; the page is the old one. The sentence names its fix, as every failure's does |

### 2. The length of a line

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 11 | **A boxed note is 560 points wide at most**, as wide as a form's card, and starts at the card's left edge | The page's width: a note ran 1200 points at 1440 wide, 176 characters to a line |
| 12 | **The line under a screen's heading is 720 points wide at most**, about 100 characters | 560 as well: Claude's reading, the code gives no reason for the wider cap. The heading above it is wider than a card |
| 13 | The vault's list and the line under it are 560 points wide at most, the card's width | — |
| 14 | An empty status line is taken out of its parent's layout while it is empty, so that it gets no gap either. It stays in the page, because a screen reader reads a change of a region that is already there | Not drawing it until it has words: a region that appears with its words is not read |

### 3. The desktop notice

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 15 | The notice is a screen as setup's are: the shell's bar with the theme toggle, a heading that takes the focus, one line, and a card | Two texts in the middle of the window, as until this step: the macOS app then had no theme toggle, and looked like no other screen |
| 16 | **The notice names no address.** The macOS app does not know the server's address in phase 2 | An address in the notice: the app has none to show. A field to type one into: Claude's reading, the app could do nothing with it, since it cannot sign in |
| 17 | It says where a person finds the address: "The install printed the address on the server. If you do not have it, ask whoever runs the server." | Leave it out: Claude's reading, "open the server's address" alone is a dead end for a person who was only handed the app |
| 18 | **It says "version", not "release":** "This version of the desktop app cannot sign in yet." | "This release", as until this step: one thing has one word, and the vault's page says "version" |
| 19 | The bar names no company, and the app asks the server nothing | — |

### 4. The page's icon

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 20 | The browser app names an icon in `app/nsh.json` (`icon.web`), so that the page names its icon itself and no browser asks for `/favicon.ico` | A file `favicon.ico` served by the server: Claude's reading, NSH's packaging already makes the sizes and names the icon in the page |
| 21 | **The icon is set for the web only.** The macOS app keeps the system's icon until Observatory has a logo | An icon for macOS too: there it would stand in the Dock as the product's mark, and `PRODUCT.md` records no logo |
| 22 | The icon is a plain mark of this project's own drawing, taken from nowhere: a square with round corners in the light theme's `primary`, with a white ring and a white dot | A borrowed symbol: Claude's reading, it would need a licence, and a font's letter would read as a logo |
| 23 | A script draws it (`app/assets/icon.py`): Python with `zlib` alone, 1024 pixels square, the same bytes on every run. The PNG is committed | A drawing tool's file: Claude's reading, nobody could see how the picture was made, or make it again |
| 24 | The ring and the dot are thick enough to show at 32 pixels | — |
| 25 | The test entries name no icon; `app/config.test.ts` holds the three `nsh.json` files to this | — |

### 5. The email field, and the tests

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 26 | **An email field in a browser takes the focus and no selection.** NSH 0.7.2 draws `<input type="email">` for it, a browser throws when such a field is given a selection, and NSH's page stops for good on that throw. The browser puts the caret at the field's end | A text field with the email keyboard asked for some other way: NSH 0.7.2 offers `keyboardType` alone. Catching the throw in the app: Claude's reading, the page has stopped by then, as the code's comment records it ([[what-to-report-to-nsh]]) |
| 27 | Everywhere else, the macOS app and every other field, a field keeps its selection | — |
| 28 | **The contrast of every pair of the theme that setup draws is held by a test** (`app/config.test.ts`): 13 pairs of text at 4.5:1, and 8 pairs of a boundary, a focus ring or a mark at 3:1, in each theme | The check by hand alone: a later change of a token would pass the gate |
| 29 | A second test pins the four closest values (6.70 and 5.17 for white on `primary`, 4.55 and 4.51 for the `input` border), so that a change of them is seen | — |
| 30 | The layout is tested where it was wrong: a note no wider than the card, and the sign-in's card as far under its button as over it, at 390 and 1440 wide, light and dark | — |

## Options considered

Each row above names the option not taken for that choice. Two options concern the step as a whole:

| Option | Why not |
| --- | --- |
| A page that says setup is finished | It is not: eight steps wait. Step E1 removed the "finished" screen for that reason ([[how-a-server-says-setup-is-finished]]) |
| Leave the placeholder until a later phase builds the vault | The plan gives this page to F5. A real install lands on it after step 2, and "This part is not built yet." tells its person nothing they can do |

## Consequences

- The work is recorded in [[what-comes-after]]. The app is described in [[app]].
- Q reviews these choices before phase 2 ends, with the proposed choices of the earlier steps.
- If a choice changes, what builds on it changes first: choice 1 shapes what step G1 may assert on, which is only "Sign out" and "Signed in as"; choices 20 to 23 are replaced once Observatory has a logo.
- The phase that builds the vault replaces this page's words, and the server then names the step.
- One question comes from the step's check: [[app-tests-in-a-real-browser]].
- `/favicon.ico` itself still answers 404 ([[observatory-server]]).
