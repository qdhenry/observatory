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
related:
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

