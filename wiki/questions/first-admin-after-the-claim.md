---
title: "Until steps D2 to D4, what can the first admin do after the claim, and must the install say so?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-11-30
updated: 2026-11-30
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
| Make the account in the app | Not possible: step 2's screen is a placeholder. Only the API makes it | F3 |
| Use the browser that claimed | Signed in: its session lasts 12 hours without use and 7 days at most. The app shows the vault page with the company's name in the bar | — |
| Sign in again, in another browser or after the session ends | Not possible: there is no sign-in route, and the sign-in screen says it is not built. On a trial install, the way back is to take it down with its data and install again | D2, F4 |
| Sign out | Not possible | D2 |
| Pass the emergency rule's second proof | Not needed: single sign-on is off until phase 3 | D3 |
| Recover a lost passkey | Not possible: `observatory reset-admin` answers that it is not built yet, with exit status 3, and `observatory setup-code` refuses after the claim | D4 |
| Add a second passkey or a second admin | Not possible | Phase 3 |
| Keep the passkey on more than one device | Possible with a synced passkey, which Q's decision allows ([[first-account-decisions]]) | — |
| Change the install's host name | Not possible: `serve` refuses to start ([[install-host-name-after-the-claim]]) | Open |

So a trial claimed today is a dead end once its session ends. That is acceptable for a trial on a developer's machine; it would not be for a company's real install.

## Answer

