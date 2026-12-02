---
title: "Step 1 of setup, the setup code screen: choices made in step F2"
type: decision
project: observatory
status: proposed
decided-date:
decided-by:
supersedes:
created: 2026-11-30
updated: 2026-12-02
sources:
  - app/setup/SetupCodeScreen.tsx
  - app/setup/SetupCodeScreen.test.tsx
  - app/setup/SetupApp.tsx
  - app/setup/screens.tsx
  - app/ui/TextField.tsx
  - app/ui/Sentence.tsx
  - app/ui/Button.tsx
  - app/ui/ProblemMessage.tsx
  - app/api/claim.ts
  - app/api/setup-code-reading.json
  - app/wording.ts
  - app/wording.test.ts
  - app/theme.json
  - crates/observatory-server/src/setup/code.rs
  - git log main..a502764
related:
  - "[[phase-2-open-points]]"
  - "[[first-account-with-a-passkey]]"
  - "[[install-and-claim]]"
  - "[[setup-code-screen]]"
  - "[[first-account-choices]]"
  - "[[app]]"
  - "[[observatory-server]]"
  - "[[app-shell-choices]]"
  - "[[claim-choices]]"
  - "[[setup-state-choices]]"
  - "[[setup-code-wrong-try-limit]]"
  - "[[what-to-report-to-nsh]]"
  - "[[text-spacing-in-nsh]]"
  - "[[account-screen]]"
  - "[[account-screen-choices]]"
  - "[[sign-in-screen-choices]]"
  - "[[what-comes-after-choices]]"
  - "[[keys-and-sign-in]]"
  - "[[phase-2-choices-that-phase-3-builds-on]]"
tags:
  - app
  - setup
  - accessibility
  - phase-2
---

## Context

Step F2 of [[install-and-claim]] builds step 1 of setup: the form where a person types the setup code. Earlier decisions fix the frame:

- [[app-shell-choices]], proposed: the shell, the wording file, the client, the theme tokens, and the landing by where setup stands.
- [[claim-choices]], proposed: the server reads a typed code leniently, and a correct code gives a claim ticket for 30 minutes.
- **Q's decision of 2026-11-29, accepted:** no limit of wrong tries in a period; a code is cancelled after 30 wrong tries ([[setup-code-wrong-try-limit]]).
- `PRODUCT.md`: WCAG 2.2 AA, plain words, targets of 44 points, light and dark.

Claude made the choices below while building the step on 2026-11-30 ([[setup-code-screen]]). One agent built it, and a second reviewed it in a real browser; the choices include what the review changed and what the joining with step D1 changed. Every row is proposed until Q accepts it.

### How to review

The choices are in five groups, one per sitting. Each row names the option not taken and why. Where the code gives no reason, the row says "Claude's reading".

| Sitting | Group | Choices |
| --- | --- | --- |
| 1 | The form | 1 to 8 |
| 2 | What the app sends, and how a typed code is read | 9 to 13 |
| 3 | Focus and what a screen reader hears | 14 to 20 |
| 4 | The words | 21 to 27 |
| 5 | The pieces for later forms, and the tests | 28 to 32 |

### Weigh these most

| # | Why |
| --- | --- |
| 10, 11 | One reading of a typed code, in one shared file, made the server read more than before: wide ASCII, white space, format and default-ignorable characters anywhere. A change of the server's behaviour since step C1 |
| 7 | The field lets go of the code before the screen goes. NSH still keeps a pointer to the removed input, which the app cannot clear ([[what-to-report-to-nsh]]) |
| 12 | A wrong code is not sent again while the server would read it the same. It saves tries, and it blocks nothing the server did not judge |
| 18 | "Try again" only where trying again can help |
| 27 | No list of setup's steps, against the prototype, until a server reports each step's state |
| 29, 30 | What NSH cannot give a field: a label tied to its input, a name, an id, "required" ([[what-to-report-to-nsh]]) |

## Decision

Build step 1 on the 32 choices below.

### 1. The form

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 1 | One plain field, labelled "Setup code", with a hint of what the code looks like. It takes what is typed or pasted as it is: it formats nothing while the person types, forces no capitals, and is not split into boxes | A box per character, or a mask that adds the hyphen: Claude's reading, they get in the way of a paste and of a screen reader, and the server reads the code leniently anyway |
| 2 | The field shows the code in DM Mono, larger and spaced; it asks the keyboard for capitals, with no autocomplete and no autocorrect, and its return key reads "Go" | Force capitals in the text: the server takes small letters, and a changed text is not what the person typed |
| 3 | One button, "Continue"; the return key sends too. One try runs at a time, and a second press sends nothing | — |
| 4 | While the server checks, the field is read-only | An editable field: the review found that the answer could then be about a code that was no longer shown |
| 5 | While the server checks, the button reads "Checking…" and is busy, and a line beside it says "Checking the setup code…" | — |
| 6 | No error or problem of the last answer stays on screen while the next is checked | Keep it until the answer: it would speak of a try that is no longer the one under way |
| 7 | The field is emptied once the server takes the code or says the install is claimed, before the screen goes | Leave it to the screen's end: the review found the typed code still in the page's memory through NSH |
| 8 | The code goes to the server in the body of one request, and nowhere else: not into the page's address, its storage or a log | — |

### 2. What the app sends, and how a typed code is read

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 9 | `prepareCode` folds the text with NFKC and drops white space and the characters that show no letter. It refuses only an empty text, and one longer than 64 characters once those are dropped. The server judges every other form | Check the code's form in the app: the app could refuse a text that the server would take |
| 10 | The server reads a typed code at least as widely as the app cleans it. One file, `app/api/setup-code-reading.json`, holds the reading's characters and 51 cases, and the server's tests and the app's tests both check against it | A copy of the server's rule in the app's tests, as the first build had: the joining found the two sides could drift, and the app dropped characters that the server refused |
| 11 | The server takes the wide forms of ASCII (U+FF01 to U+FF5E) as ASCII, and does not apply the whole of NFKC | NFKC on the server: it needs Unicode's tables, and folds characters that are not the same letter in another width, such as circled letters, mathematical digits and ligatures; `™` becomes two symbols |
| 12 | After `setup_code_wrong`, the same code as the server would read it is not sent again; the field says so, and no try is spent. Only the server's "wrong" arms this check | Compare the text: the review found that the same code, typed another way, was sent again and spent a try. Arm it on any error: a code the server did not judge would be blocked |
| 13 | A code with a U gets a sentence of its own: no code has the letter U, and the server reads it as no other symbol | The general sentence of a malformed code: the person would not see what is wrong |

### 3. Focus and what a screen reader hears

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 14 | An error about the code stands above the field, which it marks invalid, and takes the focus to the field with its text selected. The field reads the error before its hint | The error below the field: it can be hidden behind a phone's keyboard or an autofill list. The hint first: the error matters most |
| 15 | Any other problem stands under the field, and takes the focus to the button, whose hint is the problem. It is no alert | An alert: the review found it was read twice, once as an alert and once by the focus move |
| 16 | Where the focus is already, the sentence is announced instead, so each sentence is read once. In a browser a click on the button leaves the focus in the field, so a field's error after a click is announced | Always announce: the focus move reads it too |
| 17 | The last announcement is emptied once it no longer holds, as when the next screen opens | Leave it: NSH keeps it in a live region of the page, where a screen reader reading from the top finds it again ([[what-to-report-to-nsh]]) |
| 18 | After a problem the button reads "Try again" for `busy`, `not_ready`, `internal`, `timeout`, no answer and an unreadable answer; for any other it keeps "Continue" | "Try again" for every problem: it cannot help a page at the wrong address, or a request the server cannot use |
| 19 | In `ProblemMessage` the request's id stands outside the alert, here and on the problem screen | Inside: each answer has its own id, so the same sentence would be read again on every retry |
| 20 | `already_claimed` lands on the sign-in, with a boxed note that says why the person is there; the note goes at the next landing | The code's sentence on step 1: the screen would claim an install that is claimed |

### 4. The words

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 21 | A command to type stands between backticks in `app/wording.ts`. `Sentence` shows it in DM Mono without them; `plain` gives the sentence without them for what is read out | Markup or parts of a sentence: every sentence stays one string in the one wording file |
| 22 | `app/wording.test.ts` holds every sentence to rules: each failure names its fix with an action word; one thing has one word; whole, short sentences without jargon; short labels; what is said while waiting ends in an ellipsis; a sentence about the code names "Continue", a problem's "Try again"; a command is `observatory` and a subcommand, between backticks in pairs | Rules in a style guide alone: a sentence could break them unseen |
| 23 | No sentence promises how many tries are left | A count: the review found the promise untrue, as the server says nothing of the tries left |
| 24 | The sentence of `setup_code_expired` also covers "none made" and a code cancelled after 30 wrong tries, and names `observatory setup-code` | "The code has expired": the review found it untrue for the other two |
| 25 | `already_claimed` and the sign-in's note say what to do when the account is not the reader's, or its passkey is lost | Say only "sign in": the review found it left out the person whose account it is not |
| 26 | Step 1's line says the code works for 24 hours, until the first account is made | "Works once": untrue for a person sent back to step 1, whose code still works |
| 27 | Each screen's line says where it stands, "Step 1 of 10.", from the app's one list of ten steps. The prototype's list of steps is not shown | The list: the server reports no state of a step, so it would show eight steps no server of this phase can do, and could mark step 1 done only by guessing |

### 5. The pieces for later forms, and the tests

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 28 | `TextField` is the one field of steps F2 to F4: the label, the error when there is one, and the hint above the field; its name is the label, its description the error and then the hint; an error marks it invalid. The error is told in bold words; the red border only adds colour | A field per screen: each form would mend the same faults again |
| 29 | A click on the label does not move the focus to the field | A label that takes the press: NSH 0.7.2 cannot tie a label to an input, and draws every view that takes presses as a button on the web ([[what-to-report-to-nsh]]) |
| 30 | A field has no `name`, `id` or "required" state; a form says in words which field may stay empty | — NSH has none of them ([[what-to-report-to-nsh]]) |
| 31 | The pressed main button takes the token `primary-pressed`: `#1e40af` light, `#1d4ed8` dark, 8.72:1 and 6.70:1 against its white text. `app/config.test.ts` measures each fill in both themes | `primary` at 80% over the card: the review measured 4.44:1 in the light theme, under the 4.5:1 of WCAG 2.2 (1.4.3) |
| 32 | A test that needs what only `nsh test app` has is named "(headless only)". The facts no test can read are listed in the test file and were checked in Chrome | Tests that pass under `--target web` without proving anything: the review found tests that passed for the wrong reason |

## Options considered

Each row above names the option not taken for that choice. One option concerns the step as a whole:

| Option | Why not |
| --- | --- |
| Build the form from NSH's own input alone, without a shared field | Steps F3 and F4 need the same label, error, hint and focus rules; `TextField` keeps them in one place |

## Consequences

- The work is recorded in [[setup-code-screen]], and the app is described in [[app]]. The server's wider reading of a typed code is described in [[observatory-server]].
- Q reviews these choices before phase 2 ends, with [[first-account-choices]].
- If a choice changes, the steps that build on it change first: 14 to 22 and 28 to 30 affect F3 and F4, whose forms use the same pieces; 27 affects F5.
- The gaps of NSH that choices 7, 17, 29 and 30 work around are gathered in [[what-to-report-to-nsh]].
