---
title: "Does a visitor who is not signed in see the company's name?"
type: question
project: observatory
status: answered
priority: P2
owner: Q
created: 2026-11-29
updated: 2026-12-02
sources:
  - app/api/setupState.ts
  - app/setup/SetupShell.tsx
  - docs/prototype/Setup.dc.html
  - crates/observatory-server/src/setup/state.rs
related:
  - "[[install-guide]]"
  - "[[install-and-claim]]"
  - "[[app]]"
  - "[[app-shell]]"
  - "[[app-shell-choices]]"
  - "[[claim-choices]]"
  - "[[observatory-server]]"
  - "[[setup-state]]"
  - "[[setup-state-choices]]"
  - "[[keys-and-sign-in]]"
  - "[[how-an-invite-link-reaches-a-person]]"
  - "[[who-may-be-handed-an-interview]]"
  - "[[mail-server-transports-settings-and-what-is-sent]]"
tags:
  - app
  - privacy
  - setup
  - phase-2
---

## Question

Once step 2 of setup has saved the company's name, may the server give it to a browser that is not signed in? Or does such a browser get `null` until it signs in?

## Why it matters

The app's proposal for `GET /api/v1/setup` holds `organisation_name` ([[app]], `app/api/setupState.ts`). The bar of the sign-in screen shows it, as the prototype does. But the sign-in screen is the one a stranger sees: anyone who can open the install's address would read the company's name there.

Step E1 of [[install-and-claim]] builds the route, and must know the answer. Q decides before E1 starts.

| Answer | What E1 builds | What a stranger sees |
| --- | --- | --- |
| Yes | The name for every browser once step 2 is done | The company's name on the sign-in screen |
| No | `null` until the browser is signed in | "Setting up Observatory" on the sign-in screen, as before step 2 |

The app's type stays the same either way: `organisation_name` is text or `null` (choice 24 of [[app-shell-choices]]). `GET /api/v1/status` gives only whether the install is claimed, which anyone may know ([[claim-choices]], choice 26).

The address of an install usually names the company already, and the https front's certificate names the hostname. With the automatic certificate the hostname is in public certificate logs.

## Answer

Q answered on 2026-11-29, before step E1 started: no. A visitor who is not signed in does not see the company's name, and neither does a browser that holds only a claim ticket. The answer of `GET /api/v1/setup` gives the name to a signed-in browser only. Until then the header reads without it, and the sign-in page does not show it. This differs from the prototype, which shows the name from step 1.

Built in step E1 on 2026-11-29 ([[setup-state]]). The one statement of `GET /api/v1/setup` gives `organisation_name` only when the browser is signed in (`CASE WHEN signed_in`), and `null` to every other browser, also once the name is saved. The app shows the name only when the answer says claimed and signed in, so a fault of one side alone does not show it to a stranger. Tests on both sides prove it. Choice 6 of [[setup-state-choices]] records it as Q's decision.
