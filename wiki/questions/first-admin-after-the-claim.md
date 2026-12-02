---
title: "Until steps D2 to D4, what can the first admin do after the claim, and must the install say so?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-11-30
updated: 2026-12-01
sources:
  - crates/observatory-server/src/setup/account.rs
  - crates/observatory-server/src/session.rs
  - crates/observatory-server/src/http.rs
  - app/setup/screens.tsx
  - app/wording.ts
  - crates/observatory-server/src/reset.rs
  - crates/observatory-server/src/recovery.rs
  - app/setup/SignInScreen.tsx
  - app/setup/ResetScreen.tsx
  - app/setup/SignedIn.tsx
related:
  - "[[phase-2-open-points]]"
  - "[[first-account-choices]]"
  - "[[install-and-claim]]"
  - "[[first-account-with-a-passkey]]"
  - "[[first-account-decisions]]"
  - "[[install-host-name-after-the-claim]]"
  - "[[observatory-server]]"
  - "[[observatory-cli]]"
  - "[[app]]"
  - "[[sign-in-and-out]]"
  - "[[account-screen]]"
  - "[[sign-in-choices]]"
  - "[[account-screen-choices]]"
  - "[[emergency-rule]]"
  - "[[reset-choices]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[sign-in-screen]]"
  - "[[sign-in-screen-choices]]"
  - "[[what-comes-after]]"
tags:
  - sign-in
  - passkeys
  - setup
  - phase-2
---

## Question

Since step D1, a claim makes the first org admin with one passkey and signs that browser in. Steps D2 to D4, which build sign-in, the emergency rule and the reset, do not exist yet. Must the install, the app or the guide warn of what a person cannot do after the claim until they do? Or is it enough that no release goes out before step D4?

## Why it matters

What a person can and cannot do after the claim, on 2026-11-30, and which step closes each gap:

| After the claim | Today | Closed by |
| --- | --- | --- |
| Make the account in the app | Possible since 2026-12-01: step 2's screen is built ([[account-screen]]). Was "Not possible: step 2's screen is a placeholder. Only the API makes it" until then | F3, done |
| Use the browser that claimed | Signed in: its session lasts 12 hours without use and 7 days at most. The app shows the vault page with the company's name in the bar | — |
| Sign in again, in another browser or after the session ends | Through the API only, since 2026-12-01: the server signs a person in ([[sign-in-and-out]]), but the app's sign-in screen still says it is not built. Was "Not possible: there is no sign-in route" until then. On a trial install, the way back for a person is still to take it down with its data and install again | D2, done; F4 |
| Sign out | Through the API only, since 2026-12-01 (`POST /api/v1/sign-out`); the app has no button for it yet. Was "Not possible" until then | D2, done; a later step of the app |
| Pass the emergency rule's second proof | Not needed: single sign-on is off until phase 3. Since 2026-12-01 a server whose setting is on refuses the emergency account with `recovery_code_required`, as it can take no recovery code yet | D3 |
| Recover a lost passkey | Not possible: `observatory reset-admin` answers that it is not built yet, with exit status 3, and `observatory setup-code` refuses after the claim | D4 |
| Add a second passkey or a second admin | Not possible | Phase 3 |
| Keep the passkey on more than one device | Possible with a synced passkey, which Q's decision allows ([[first-account-decisions]]) | — |
| Change the install's host name | Not possible: `serve` refuses to start ([[install-host-name-after-the-claim]]) | Open |

So a trial claimed today is a dead end once its session ends. That is acceptable for a trial on a developer's machine; it would not be for a company's real install.

Updated on 2026-12-01, after steps D2 and F3: the table's rows say what changed. For a person in the app, a claimed trial is still a dead end once its session ends, until step F4 builds the sign-in screen. Step 2's screen and the sign-in's note say that the account exists and that its passkey is the only way in, and promise no sign-in. The emergency rule (D3) and the reset (D4) are not built.

## Answer

Not answered by Q, and overtaken by the build: on 2026-12-01 steps D3, D4 and F4 closed the gaps that the question asks about ([[emergency-rule]], [[reset-of-the-first-org-admin]], [[sign-in-screen]]). The status stays `open` until Q says whether anything must still be said to a person, and until the checks in a real browser are recorded.

What a person can do after the claim, since 2026-12-01. Each row was different until then; the table above keeps the earlier state.

| After the claim | Since 2026-12-01 |
| --- | --- |
| Sign in again, in another browser or after the session ends | In the app: the sign-in screen is built. Was "through the API only" |
| Sign out | In the app: "Sign out" on the page of a signed-in person. Was "through the API only" |
| Pass the emergency rule's second proof | Built: the passkey and a recovery code, sent together. In an install the rule never runs yet, because phase 2 cannot turn single sign-on on or hand out codes; phase 3 does. Was "the emergency account is refused" |
| Recover a lost passkey | `observatory reset-admin` prints a code, and the sign-in's "I have a reset code" makes a new passkey with it. Was "not possible" |
| Change the install's host name | By one order: rename, then reset ([[install-host-name-after-the-claim]]). Proven on the server only. Was "not possible" |
| Add a second passkey or a second admin | Still not possible. Phase 3 |

So a claimed trial is no longer a dead end once its session ends. What is left to say to a person is small: the reset's screen and the host tool both say what a reset code does and how long it works. No passkey of a real device has been used with any of it.

Updated on 2026-12-01, after step F5 ([[what-comes-after]]): the page that the first admin sees after the claim is no longer a placeholder. It says that the first two steps are done, that the vault is not in this version, that nothing is lost, and how to come back: open the server's address and sign in with the passkey.
