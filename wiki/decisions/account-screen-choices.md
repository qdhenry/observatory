---
title: "Step 2 of setup, the first account's screen: choices made in step F3"
type: decision
project: observatory
status: proposed
decided-date:
decided-by:
supersedes:
created: 2026-12-01
updated: 2026-12-02
sources:
  - app/setup/AccountScreen.tsx
  - app/setup/accountFlow.ts
  - app/setup/SetupApp.tsx
  - app/setup/problems.ts
  - app/setup/screens.tsx
  - app/web/host.js
  - app/api/passkeys.ts
  - app/api/account.ts
  - app/nsh.json
  - app/testing/fakePasskeys.js
  - app/testing/no-host/NoHostApp.tsx
  - app/ui/TextField.tsx
  - app/ui/StatusLine.tsx
  - app/wording.ts
  - app/wording.test.ts
  - app/config.test.ts
  - git log fc64453..8f4f9a5
related:
  - "[[phase-2-open-points]]"
  - "[[install-and-claim]]"
  - "[[account-screen]]"
  - "[[sign-in-and-out]]"
  - "[[sign-in-choices]]"
  - "[[sign-in-options-in-a-signed-cookie]]"
  - "[[app]]"
  - "[[observatory-server]]"
  - "[[setup-code-screen-choices]]"
  - "[[first-account-choices]]"
  - "[[first-account-decisions]]"
  - "[[app-shell-choices]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[nsh-passkey-user-activation]]"
  - "[[what-to-report-to-nsh]]"
  - "[[first-admin-after-the-claim]]"
  - "[[firefox-in-the-first-release]]"
  - "[[sign-in-screen]]"
  - "[[sign-in-screen-choices]]"
  - "[[what-comes-after-choices]]"
  - "[[keys-and-sign-in]]"
  - "[[phase-2-choices-that-phase-3-builds-on]]"
tags:
  - app
  - setup
  - passkeys
  - accessibility
  - phase-2
---

## Context

Step F3 of [[install-and-claim]] builds step 2 of setup: the form where the first person gives their name, their work email and the company's name, and makes a passkey. Earlier decisions fix the frame:

- Accepted choice 14 of [[install-and-claim-technical-choices]]: the passkey is made through NSH's page host script. Q's trial of 2026-11-29 found that a call from an NSH button still counts as the person's own press in Chrome and Safari, when the app calls at once from the press ([[nsh-passkey-user-activation]]).
- [[first-account-choices]], proposed: the two routes of step 2, and that the three fields go with the request for options (choice 32).
- [[setup-code-screen-choices]], proposed: `TextField`, the focus rules, "Try again" only where it can help, and the wording rules.
- **Q's decision of 2026-11-30, accepted** ([[first-account-decisions]]): a browser whose answer was lost gets `claimed_by_you`, and no session.
- `PRODUCT.md`: WCAG 2.2 AA, plain words, targets of 44 points, light and dark.

Claude made the choices below while building the step on 2026-11-30 and 2026-12-01 ([[account-screen]]). One agent built it; a cold review read it for stuck states; a further agent fixed its six findings with tests. The choices include what the review changed and what the joining with step D2 changed. Every row is proposed until Q accepts it.

### How to review

The choices are in five groups, one per sitting. Each row names the option not taken and why. Where the code gives no reason, the row says "Claude's reading".

| Sitting | Group | Choices |
| --- | --- | --- |
| 1 | The page host script | 1 to 9 |
| 2 | The options, held before the press | 10 to 18 |
| 3 | The press and its answers | 19 to 28 |
| 4 | Leaving step 2, and coming back to the page | 29 to 37 |
| 5 | The form, the words and the tests | 38 to 46 |

## Decision

### 1. The page host script

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 1 | The page's part is one module, `app/web/host.js`, which `app/nsh.json` names in `web.host`. It is plain JavaScript and imports nothing | TypeScript, or imports: `nsh package --target web` copies the file into the site as it is |
| 2 | The app may call three functions of the page, by their exact names, which `capabilities.host` grants: `passkey.supported`, `passkey.create`, `passkey.cancel`. `app/config.test.ts` holds the grant to these three | A wider grant: Claude's reading, the app reaches the page for passkeys alone, and a name that is not granted cannot be called |
| 3 | Each call travels as JSON both ways, and every byte of a passkey as base64url text | — NSH's `host.call` carries JSON |
| 4 | `passkey.create` calls `navigator.credentials.create` in the same turn as it is called, with nothing awaited before it: reading the options is done in that turn | Anything that waits first: the browser makes a passkey only while the person's press still counts |
| 5 | The page answers one of eight words: `created`, `cancelled`, `aborted`, `exists`, `unsupported`, `security`, `unsuitable`, `failed`. The app has one sentence or one act for each | The browser's error names: Claude's reading, one stable word for each case, so that a screen shows each and none is forgotten |
| 6 | A browser without `PublicKeyCredential.parseCreationOptionsFromJSON` or `toJSON()` (Chrome before 129, Safari before 18, some password managers' passkeys) gets the same work done by hand | Refuse such a browser: Claude's reading, the passkey itself works there |
| 7 | One passkey is made at a time: a new request stops the one under way, and `passkey.cancel` stops it, as when the screen goes away | Several at once: Claude's reading, the screen makes one account |
| 8 | Nothing of the options or the passkey is logged, or kept once the call answers | — |
| 9 | The app's side (`app/api/passkeys.ts`) never throws: a refusal of NSH's is an outcome too. It waits for the person without a time limit of NSH's (`timeout: 0`). Where there is no page, as in the macOS app, every passkey is `unsupported` | NSH's default time limit: the options give the browser's prompt 300 seconds, and the person may take them. The flow has a limit of its own (choice 22) |

### 2. The options, held before the press

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 10 | The app asks for the options before the press: once the three fields pass its own light checks, and again after each change | At the press: a request that waits after the press uses the press up |
| 11 | After a change it asks once the typing has rested for 400 milliseconds (`SETTLE_MS`), or at once when the person leaves the field | Each keystroke: a request per letter. Only at the press: choice 10 |
| 12 | One request for options runs at a time. From the moment one goes out, the app holds no options until its answer comes; a change meanwhile waits for that answer | Requests side by side: the server keeps one set of options per claim ticket, so the app could hold options that a later request replaced |
| 13 | An answer for fields that have changed since is dropped | Use it: the passkey would be made for a name that is no longer typed |
| 14 | Options are held while more than 300 of their seconds are left (`NEW_OPTIONS_BEFORE_SECONDS`), counted on the wall clock and the page's monotonic clock, whichever has run further | One clock: one stops while a computer sleeps, the other can jump |
| 15 | Options that come with 300 seconds or fewer are not used: the person goes back to step 1, with a note | Use them: they could run out while the person is in the prompt, and leave a passkey on the device for an account that is never made |
| 16 | While the browser makes the passkey and the server creates the account, nothing is fetched, and the fields are read-only | Editable fields: the answer would be about fields no longer shown |
| 17 | After the server's answer to the claim, the options are used up, whatever it said: new ones are fetched at once | Keep them: the server takes the options out before it checks a passkey |
| 18 | The app's light check refuses only what the server would refuse for sure: an empty name or company, and an email without a character, an `@` after it, and a dot after that. It drops the 25 characters that Unicode calls white space at the ends, as the server does, not JavaScript's `trim` | The server's whole rules in the app: the app must never refuse a text the server takes. `trim`: it drops U+FEFF, which the server keeps, and keeps U+0085, which the server drops |

### 3. The press and its answers

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 19 | The button is never disabled. A press makes the passkey, or says what a field needs, or says that the passkey is being got ready and then that it can be made | A disabled button until options come: a keyboard could not reach it, and it would not say why |
| 20 | A press without options for the fields as they are makes no passkey: it asks for them and says so | Wait for the options inside the press: the press would be used up |
| 21 | A prompt that the person closed, or that ran out of time, is not a problem: a line beside the button says that no passkey was made and nothing is lost, and the focus stays | A problem with "Try again": the person chose so |
| 22 | The flow waits 330 seconds for the browser's answer (`PROMPT_LIMIT_MS`), 30 past the 300 that the options give the prompt. Then it closes the prompt, takes the fields back and says so (`words.account.noAnswer`). Since the review of 2026-12-01 | No limit, as built first: a browser that never answers left the button at "Waiting…" for good |
| 23 | An error of a field takes the focus to the field; any other problem to the button, which carries it as its hint. A press with several fields empty shows each error and takes the focus to the first | As step 1 ([[setup-code-screen-choices]]) |
| 24 | A field that the server refused keeps its sentence with the refused text. Typed back to that text, the field shows the sentence again and a press tells it; the text is not sent a second time. Since the review | Send it again: the server would refuse it the same. Show nothing, as built first: the press then did nothing that the person could see |
| 25 | The button reads "Try again" only under a problem whose sentence says to press Try again (`namesRetry`), so `app/wording.ts` decides both | A flag beside each sentence: the button and the sentence could disagree, as the review found |
| 26 | The app tells a sentence (moves the focus, or announces where the focus is already) only in answer to the person's own act: a press, the browser's prompt, the server's answer to the claim. What it learns while the person types is shown where it belongs and told at the next press | Announce at once: Claude's reading, a screen reader would speak over the typing |
| 27 | After a code of the passkey (`passkey_expired`, `passkey_refused`, `passkey_not_discoverable`, `passkey_busy`) the app fetches new options, and the button reads "Try again" | As the plan's note at F3 asked |
| 28 | The sentence of `busy` reads "The server is busy with other requests, and did not finish yours. Wait a moment, then press Try again." Was "The server is busy checking other setup codes, and did not check yours. …" until step F3 | The old sentence: at step 2 it named the wrong thing |

### 4. Leaving step 2, and coming back to the page

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 29 | Once the account is made, the app asks the server where setup stands and goes there: the vault page for a signed-in browser | Land by the app's own guess: Claude's reading, the server's answer is the truth, as at step 1 |
| 30 | When the account is made but the browser is not signed in (the browser did not keep the session, or the server answered `claimed_by_you`), the app lands on the sign-in with the note "Your account was created, but this browser is not signed in. Keep the passkey you just made: it is the account's only way in." | A promise of a sign-in: the app's sign-in screen is step F4 |
| 31 | `already_claimed` lands on the sign-in with a note that another page made the first account first | The bare sign-in: the person would not know why their account was not made |
| 32 | `claim_ticket_expired`, `setup_code_expired`, and options that end too soon go back to step 1, opened by the app itself, with a boxed note that says why | Ask the server first: Claude's reading, the server's answer to step 2 has already said that the ticket or its code is gone |
| 33 | The app keeps what was typed at step 2 in the page's memory, for 15 minutes at most (`DRAFT_KEPT_MS`), and fills it in again when step 2 opens. Step 1's note says so. The time counts on both clocks | Keep nothing: the person would type three fields again after typing the code. Keep it longer: a company's name and a work email should not wait in a browser that someone else may use next |
| 34 | What was typed is never in the page's storage or address, and is dropped at once at the sign-in or any later step. The fields are emptied before the screen goes | The page's storage: Claude's reading, it outlives the page's memory |
| 35 | An ask for where setup stands that the app makes because the page is shown again never costs the person their place. When it fails, a screen of setup that stands stays, with what is typed in it. Since the review | The problem screen, as built first: a moment without the server wiped the typed fields and closed the prompt |
| 36 | While step 2 has the browser's prompt open, or waits for the server to create the account, no such ask is made, and an answer that comes then is dropped. Since the review | Follow the answer: the screen's going would close the prompt and end the claim's request, and could land on a bare sign-in |
| 37 | A note belongs to its screen: step 1's says why the person is there again, the sign-in's how they came to it. It stays while that screen stays, also over a problem screen, and goes when the server's answer opens another screen. Since the review | Clear the notes at every ask, as built first: the first return to the page erased them |

### 5. The form, the words and the tests

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 38 | The three fields stand one under the other, as wide as step 1's field | The prototype's two fields side by side: the company's name came into the spec on 2026-11-28, and an error stands above its field |
| 39 | A line above the fields says "All three fields are needed." | A "required" state on each field: NSH has none ([[what-to-report-to-nsh]]) |
| 40 | Each field tells the device what it holds: `name`, `email` and `organization` for autofill, the email keyboard for the email, capitals for words in the names. The return key moves to the next field, and sends from the last | — Claude's reading: what a browser and a phone do with a form of HTML |
| 41 | The line beside the button is the prototype's, without its promise of a sign-in: "No password: your device keeps the passkey, and your fingerprint, face or PIN unlocks it." The boxed note about the emergency account stays | The prototype's line whole: the app's sign-in is step F4 |
| 42 | `claimed_by_you` and the sign-in's note promise no sign-in. The builder of step D2 had changed the sentence to tell the person to sign in, as the plan's note at D2 asked; the joining of 2026-12-01 restored it, with its test | D2's sentence: the server signs a person in, but the app's sign-in screen says that it is not built. Step F4 changes both sentences |
| 43 | `passkey_expired` reads "The server no longer holds this page's passkey request, as after a restart. This page has asked for a new one. Press Try again." | The sentence of step D1, with "it ran out after 10 minutes": the app never uses a request with fewer than 5 minutes left, so the server lost it |
| 44 | The behaviour is in `setup/accountFlow.ts`, apart from how it looks; `AccountScreen.tsx` draws it and moves the focus where it says | One file: `accountFlow.test.ts` drives the flow without a screen, with clocks of its own |
| 45 | The tests never touch a real authenticator. `app/testing/fakePasskeys.js` answers the three names with the same words; a second test app, `app/testing/no-host/`, reaches step 2 where passkeys cannot be made | A virtual authenticator in the gate: Claude's reading, the gate would need a browser, and the browser test of the installed product is step G1 |
| 46 | `app/setup/problems.ts` holds the sentence for a problem of a request, apart from the screens | In `screens.tsx`, as before: the flow uses it without drawing anything |

## Options considered

Each row above names the option not taken for that choice. Two options concern the step as a whole:

| Option | Why not |
| --- | --- |
| A small page served by the server that makes the passkey, outside the app | The plan's fallback, for the case that a press through NSH's page host did not count. Step A2 found that it counts in Chrome and Safari ([[nsh-passkey-user-activation]]) |
| Ask for the options at the press, then make the passkey | The press would be used up while the request runs (choice 10) |

## Consequences

- The work is recorded in [[account-screen]], and the app is described in [[app]].
- Q reviews these choices before phase 2 ends, with [[sign-in-choices]] and the proposed choices of the earlier steps.
- If a choice changes, the steps that build on it change first: 1 to 9 affect F4, which needs a page host function for `navigator.credentials.get` beside the three for creating; 30, 41 and 42 change with F4; 45 affects G1.
- The gap of NSH that choice 39 works around is gathered with the others in [[what-to-report-to-nsh]].
- The passkey button is still unproven in Firefox ([[firefox-in-the-first-release]]).
