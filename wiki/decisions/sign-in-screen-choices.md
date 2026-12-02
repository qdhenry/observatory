---
title: "The sign-in screen, the reset's screen and the sign-out: choices made in step F4"
type: decision
project: observatory
status: proposed
decided-date:
decided-by:
supersedes:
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
  - app/setup/screens.tsx
  - app/api/signIn.ts
  - app/api/passkeys.ts
  - app/web/host.js
  - app/nsh.json
  - app/config.test.ts
  - app/ui/TextField.tsx
  - app/wording.ts
  - app/wording.test.ts
  - docs/prototype/Setup.dc.html
  - git show 9998bfd
  - git show a7f3fbc
  - git show de82dd5
  - app/setup/shownAgain.ts
related:
  - "[[phase-2-open-points]]"
  - "[[install-and-claim]]"
  - "[[sign-in-screen]]"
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
  - "[[setup-code-screen-choices]]"
  - "[[app-shell-choices]]"
  - "[[first-account-decisions]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[app]]"
  - "[[observatory-server]]"
  - "[[nsh-passkey-user-activation]]"
  - "[[what-to-report-to-nsh]]"
  - "[[first-admin-after-the-claim]]"
  - "[[firefox-in-the-first-release]]"
  - "[[reset-options-held-by-two-browsers]]"
  - "[[first-account-choices]]"
  - "[[what-comes-after]]"
  - "[[what-comes-after-choices]]"
  - "[[browser-test-choices]]"
  - "[[keys-and-sign-in]]"
  - "[[phase-2-choices-that-phase-3-builds-on]]"
tags:
  - app
  - sign-in
  - passkeys
  - accessibility
  - phase-2
---

## Context

Step F4 of [[install-and-claim]] builds the app's sign-in: the passkey, the recovery code when the server asks for one, the reset code, and the sign-out. Earlier decisions fix the frame:

- Accepted choice 14 of [[install-and-claim-technical-choices]]: a passkey is reached through NSH's page host script, and the app must call it at once from the person's press ([[nsh-passkey-user-activation]]).
- **Q's decision of 2026-12-01, accepted** ([[sign-in-options-in-a-signed-cookie]]): a sign-in's options carry their state in a cookie that the server signs; new options replace it.
- [[sign-in-choices]], proposed: the four routes of the sign-in and their five error codes.
- [[emergency-rule-choices]] and [[reset-choices]], proposed: the recovery code goes with the passkey's answer, and the person uses the passkey a second time after `recovery_code_required`; a reset takes two requests with the code in each, and starts no session.
- [[account-screen-choices]] and [[setup-code-screen-choices]], proposed: the options held before the press, `TextField`, the focus rules, "Try again" only where it can help, and the wording rules.
- `PRODUCT.md`: WCAG 2.2 AA, plain words, targets of 44 points, light and dark.

Claude made the choices below while building the step on 2026-12-01 ([[sign-in-screen]]). One agent built it against a faked server, while two others built steps D3 and D4; the coordinating session joined the three; a cold review then read the screens for stuck states. The choices include what the joining changed. The fixes for the review's findings are in `de82dd5`; the rows they touch say what changed. Every row is proposed until Q accepts it.

### How to review

The choices are in six groups, one per sitting. Each row names the option not taken and why. Where the code gives no reason, the row says "Claude's reading".

| Sitting | Group | Choices |
| --- | --- | --- |
| 1 | The page host script | 1 to 6 |
| 2 | The sign-in: the options and the press | 7 to 16 |
| 3 | The recovery code | 17 to 23 |
| 4 | The reset, in the sign-in's place | 24 to 37 |
| 5 | Who is signed in, and the sign-out | 38 to 44 |
| 6 | The shared rules, the words and the joining | 45 to 53 |

## Decision

### 1. The page host script

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 1 | **`passkey.get` is the fourth page host function.** `capabilities.host` in `app/nsh.json` grants four exact names: `passkey.supported`, `passkey.create`, `passkey.get` and `passkey.cancel`. `config.test.ts` holds the grant to them | A prefix, `passkey.`: the app could then reach any name the page might answer |
| 2 | `passkey.get` calls `navigator.credentials.get` with the server's options and no `mediation`, in the same turn as it is called, and answers `{"outcome":"signed","credential":…}` | Conditional mediation, in a field's autofill: the app signs in from a button press ([[sign-in-choices]], choice 12) |
| 3 | One function in the script serves both calls: whether this page can make the request, how the options are read, which call of the browser it is, the word of its success, and how its answer is written. `signed` is the ninth outcome word | Two copies: the turn that must not wait, the stop and the outcome words are the same for both |
| 4 | A browser without `PublicKeyCredential.parseRequestOptionsFromJSON` or a working `toJSON()` gets the same work done by hand: the challenge and the ids of `allowCredentials` from base64url, and the answer written with its user handle | Refuse such a browser: Chrome before 129, Safari before 18 and some password managers' passkeys lack them, as at step 2 |
| 5 | One passkey is made or asked for at a time. A new request stops the one under way, and `passkey.cancel` stops either | — |
| 6 | The app's side reads `exists` and `unsuitable` as possible words of a sign-in too, though a browser gives neither for one. A sign-in has no sentence of its own for a device that cannot keep a passkey: both read as `failed` | Types that forbid them: Claude's reading, the page's answer is data from outside the app, and is read, not trusted |

### 2. The sign-in: the options and the press

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 7 | The screen has its heading and line, a note when how the person came here needs saying, one button, "Sign in", with a line beside it, and under the card the way in for a person whose passkey is lost. Screen 18 of the prototype has no sign-in of its own, so the screen follows its steps 1 and 2: the same card, button, notes and words | A design of its own: the prototype is the only design source, and a second look for one screen would be Claude's invention |
| 8 | The options are fetched before the press, from the moment the screen shows, so that the press can call the browser at once | At the press: work that waits after the press uses the press up ([[account-screen-choices]]) |
| 9 | **A browser without passkeys asks the server for no options.** The flow first asks the page whether this browser can use passkeys; one that cannot says so at once, before any press | Ask anyway: each request for options replaces the browser's cookie and costs the server a challenge, for a sign-in that cannot happen |
| 10 | One request for options runs at a time, and from the moment it goes out the flow holds none until its answer comes: new options replace the browser's cookie | Keep the old ones meanwhile: the server no longer takes an answer for them |
| 11 | Options are held while more than 300 of their seconds are left, on two clocks, and new ones are fetched before that. Options that come with 300 seconds or fewer count as an answer that cannot be read: the server never gives such | Step 2's "back to step 1": a sign-in has no earlier step to go back to |
| 12 | The button is never disabled. A press without fresh options asks no passkey: it asks for options now and says so ("Getting the sign-in ready…", then "The sign-in is ready now. Press Sign in.") | Use the passkey once the options come: a press that waited is no longer the person's in the browser's eyes |
| 13 | A prompt that the person closed sent nothing, so the options held are used again; a line says that nobody is signed in. A browser that gives no answer for 330 seconds has its prompt closed by the app | A problem for a closed prompt: the person chose so |
| 14 | After every answer of the server to a sign-in, new options are fetched at once: a passkey that passed used them up, also when the server then asks for a recovery code or refuses it, and `sign_in_expired` says the server no longer takes them | Wait for the next press: that press could then not use the passkey |
| 15 | Another tab that asked for options replaced this page's cookie. This page's sign-in then answers `sign_in_expired`, and the page asks again; the person presses once more | Tell the tabs of each other: Claude's reading, one more press costs less than a channel between tabs |
| 16 | When the server signed the person in and then says that this browser is not signed in, the form says that the browser did not keep the sign-in, and to check that it allows cookies for the address (`words.signIn.notKept`) | A button that stays busy: the browser refused the session's cookie, and nothing more will come |

### 3. The recovery code

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 17 | The field for a recovery code is not shown until the server answers `recovery_code_required`. From then on it stays | Always shown: most sign-ins need no code, and phase 2 never turns the rule on. A caller also learns nothing of the rule before a passkey passed ([[emergency-rule-choices]], choice 19) |
| 18 | The server's sentence is the field's error, and names the form's button, "Sign in". The field takes the focus | A problem under the form: the fix is in the field |
| 19 | The next press sends a new answer of the passkey together with the code, so the browser asks for the passkey a second time. The field's hint says so | Send the code alone: the coordinating session's choice in the API contract ([[emergency-rule-choices]], choice 20) |
| 20 | The code goes to the server as typed; the server cleans it. The flow refuses only what it can be sure of, counted as the server counts it (`prepareCode` of `api/claim.ts`, since the review's fix): a field with nothing left once white space and unseen characters are dropped, and one with more than 64 characters left. Then nothing is sent, and no passkey is asked for. The first build counted the typed characters, spaces and all | Refuse a code that is not 16 symbols: Claude's reading, the server's one answer for every code that does not pass must stay the only judge of a code's form |
| 21 | **A refused code typed back is not sent again.** The field shows the error again at the press, and neither the passkey nor the server is asked: each try of a code is another prompt of the browser and a flagged event of the audit log. The flow remembers every refused code by what the server reads from it (`codeReading`), for as long as the screen stands, so case, spaces and hyphens do not make it another code. In the first build this compared the last refused text as typed; the review found it | Send it again: the person would use the passkey for an answer they already have, and the audit log would take one more event |
| 22 | The field is wider than a setup code's, for the 19 characters of `XXXX-XXXX-XXXX-XXXX` (`long` of `TextField`: 340 points, 18-point DM Mono) | The setup code's width: the code would not fit on one line |
| 23 | The code is kept in the page's memory only, and let go once the person is signed in or the screen goes | — |

### 4. The reset, in the sign-in's place

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 24 | **The reset opens in the sign-in's place**, from the button "I have a reset code" under the card, beside the line "Is the passkey lost? Run `observatory reset-admin` on the server for a reset code." "Back to sign-in" leads back | A landing of its own from the server's setup state: the server does not know which visitor holds a reset code, and tells a stranger nothing of one ([[reset-choices]], choice 15). An address of its own: the app has no routes by address yet |
| 25 | **One button, whose words say which of the two presses it is.** It reads "Check the code", and then "Create a passkey" exactly while the flow holds options, checked less than 5 minutes ago, for the code as the field holds it. So the button's words always agree with the line under it | Two buttons: one of them would do nothing at any moment, and the forms keep every button pressable, so that a keyboard always reaches it and a press always says what it does |
| 26 | Two presses, and no way to do it in one: the first sends the code, and the server's answer brings the options; the second calls the page host script at once | Make the passkey when the options come: that is no press of the person's |
| 27 | **A checked reset code goes stale after 5 minutes.** The options work for 600 seconds and the browser's prompt needs 300 of them, so the flow drops them when 300 are left. The button reads "Check the code" again, and the line says why | Check the code again by itself: a person may leave the page open, and each check is a request with the code in it |
| 28 | Options that come with 300 seconds or fewer mean that the code ends too soon for the browser's prompt. The field says to run `observatory reset-admin` for a new code | Use them: they could run out while the person is in the prompt |
| 29 | The code is read like a setup code: `prepareCode` changes only what a person cannot see, and `codeReading` says whether two texts are one code to the server. The flow refuses only an empty field and a text longer than the server reads | A reading of its own: a reset code has a setup code's form ([[reset-choices]], choice 1) |
| 30 | The server's three answers about the code are the field's error. **A refused code typed back is not sent again while it reads the same**: each wrong try counts toward the 30 that cancel the code | Send it again: a person who pressed twice would spend two of the 30 tries on one mistake |
| 31 | A change of the field to another reading drops the options held. A change that reads the same keeps them | — |
| 32 | The server's answer to the reset uses the options up. After a problem that is not about the code, the flow checks the code again at once, without a word, so that the next press can make the passkey | Wait for a press of "Check the code": the person already proved the code, and the sentence of `passkey_expired` says that this page has asked for a new request |
| 33 | Once the server saved the new passkey, nobody is signed in. The sign-in opens again, with the note "Your new passkey is saved. It is now the account's only way in: the old passkey no longer works. Sign in with the new passkey." | Land on the next step: a reset starts no session ([[reset-choices]], choice 13) |
| 34 | A reset whose answer never reached the page may be saved all the same: the server runs a reset to its end whatever becomes of the request. The flow remembers such a reset for its code. When the next check of that code says that it no longer works, the screen says that the new passkey may be saved, to sign in with it first, and only if that fails to run `observatory reset-admin` again. The sentence names the way back to the sign-in, and the focus goes there. Added after the review: the first build ended on `reset_code_expired` | The field's error, as for any code that no longer works: it would send a person who holds a working passkey to the server for a new code |
| 35 | **When the page is shown again, the reset checks its code again by itself** before its button may make a passkey: it drops the options it holds, and the button reads "Check the code" until the check passes. A prompt that is open then is left open; closed without a passkey, it leads to the same check. Added after the review of the server's fixes: two tabs can each hold options for one code, and the server cannot take back options that it answered ([[reset-options-held-by-two-browsers]]). The signal is the one on which the app asks where setup stands (`setup/shownAgain.ts`) | Check before every press: a press must call the browser at once, so a check cannot stand between the press and the passkey. Two devices, or two tabs, that make their passkeys at the same moment are not covered |
| 36 | While the server checks the code, the browser makes the passkey and the server saves it, the field is read-only, the button is busy, another press does nothing, and the way back is closed | Let the person leave: the going of the screen closes the prompt and ends the request, and a reset that half-ran is the worst place to be |
| 37 | The code goes to the server in the bodies of its two requests, and nowhere else: not to the page's address, its storage or a log. The field is emptied once the reset is done, and when the screen goes | — |

### 5. Who is signed in, and the sign-out

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 38 | The sign-out has its place on the page of a signed-in person: in phase 2, the vault page. It is a part of its own (`SignedIn.tsx`), which a later page can take | In the bar: Claude's reading, the code gives no reason. The bar holds the company's name and the theme toggle; the phase that builds the shell after setup decides the lasting place |
| 39 | The page asks the server who is signed in (`GET /api/v1/me`) once, as it appears, and shows "Signed in as <name>, <work email>." | From the setup state: it carries the company's name alone |
| 40 | **"Signed in as …" stands after the Sign out button**, so that the button does not move under a press when the answer comes | Before it: the line appears a moment after the button, and would push the button down |
| 41 | **A failed `GET /api/v1/me` shows nothing.** The line is no act of the person's, and the button works without it. The one answer that matters, `not_signed_in`, means the session ended: the app asks where setup stands, and lands on the sign-in, whose note says why | A problem with "Try again": the person asked for nothing, and a problem would send them after a fault that costs them nothing |
| 42 | "Sign out" ends the session, and the app then asks where setup stands and lands on the sign-in, with the note "You are signed out." One sign-out runs at a time | Go to the sign-in without asking: the server's answer is what says the session is gone |
| 43 | A session that ended meanwhile (`not_signed_in` for the sign-out) counts as signed out | An error: the person who asked to sign out is signed out |
| 44 | When the server ended the session and then says that this browser is signed in still, the page says so, with "Try again" (`words.signedIn.still`) | Stay silent: the answers do not fit together, and the person must not think they are signed out |

### 6. The shared rules, the words and the joining

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 45 | **The rules of held options are in one module, `setup/holding.ts`**, which the three flows share: how long options may still be used, counted on two clocks; the limit of the browser's prompt, 330 seconds; and whether a sentence names the Try again button | A copy in each flow: step 2 had them; the sign-in and the reset would have made three |
| 46 | A flow tells a sentence (moves the focus, or announces where the focus is already) only in answer to the person's own act. A problem of the options that it fetched by itself is shown, and told at the next press | Announce at once: a screen reader would speak while the person reads something else |
| 47 | A button reads "Try again" only under a problem whose sentence says to press Try again (`namesRetry`). A field's error names the form's button, so it takes the place of a problem shown before it. The newest thing shown decides. A problem of options that the flow fetched by itself waits while an error of the field stands; a problem that answers the person's own press takes the error's place. Added after the review, which found a state where a field's error and a problem stood together and named two buttons | Both at once: the person would not know which button the page means |
| 48 | While a prompt of the browser is open or a request of the person's runs, the screen tells the app (`onBusy`), and the app's own ask of where setup stands, as when the page is shown again, does not take the screen away | Ask anyway: the going of the screen closes the prompt ([[account-screen-choices]]) |
| 49 | A note belongs to its screen: how the person came to the sign-in (an install claimed already, an account made without a session, a session that ended, a sign-out), or, after a reset, that the new passkey is the account's only way in. It stays until another screen opens | A note that goes after a time: a screen reader may not have reached it |
| 50 | The sentences that waited for this step are changed, old wording kept in the file's comments: `claimed_by_you` and the sign-in's note after step 2 say to sign in with the passkey just made; step 2's line beside its button takes back the prototype's promise, "signs you in" | Leave them: they promised no sign-in because none was built |
| 51 | At the joining, this step's sentences were kept for the four new error codes and for `recovery_code_required`, in place of the sentences that steps D3 and D4 had written: they name the forms' buttons, "Sign in" and "Check the code". The builder's temporary table of sentences for codes to come, and its test, are gone | D3's and D4's sentences: they were written before the forms existed |
| 52 | At the joining, the generated types `SignInRequest`, `ResetOptionsRequest`, `ResetRequest` and `AccountOptions` took the place of the four request shapes that the builder had written by hand against the contract | Keep the hand-written shapes: a Rust field that is renamed must fail `nsh check app` |
| 53 | The tests drive the flows without a screen, and the screens against a faked server and a stand-in for the page host script, which answers `passkey.get` too | A browser in each test: as choice 56 of [[first-account-choices]] |

## Options considered

Each row above names the option not taken for that choice. Two options concern the step as a whole:

| Option | Why not |
| --- | --- |
| A sign-in with a typed work email first | The server's sign-in has no typed name ([[sign-in-choices]]) |
| The reset on a page that the server serves, outside the app | Every sentence a person reads is in the app's one wording file, and the page host script is the app's |

## Consequences

- The work is recorded in [[sign-in-screen]]. The app is described in [[app]].
- Q reviews these choices before phase 2 ends, with [[emergency-rule-choices]], [[reset-choices]] and the proposed choices of the earlier steps.
- If a choice changes, what builds on it changes first: 38 to 40 shape step F5, whose vault page now holds "Signed in as …" and Sign out; 24 to 35 shape the paths that step G1 drives.
- One question comes from these choices and the server's: [[reset-options-held-by-two-browsers]].
- [[first-admin-after-the-claim]]: a person whose session ended can sign in through the app, and a person whose passkey is lost has the reset.
- No passkey of a real device has been used with these screens, and Firefox is not tried ([[firefox-in-the-first-release]]).
