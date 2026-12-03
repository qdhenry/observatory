---
title: "Does the first release support Firefox for setup and sign-in?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-11-29
updated: 2026-12-02
sources:
  - wiki/questions/nsh-passkey-user-activation.md
related:
  - "[[passkey-trial-through-nsh]]"
  - "[[phase-2-open-points]]"
  - "[[install-guide]]"
  - "[[install-and-claim]]"
  - "[[nsh-passkey-user-activation]]"
  - "[[account-screen]]"
  - "[[account-screen-choices]]"
  - "[[sign-in-screen]]"
  - "[[sign-in-screen-choices]]"
  - "[[what-comes-after]]"
  - "[[browser-test-of-the-install]]"
  - "[[keys-and-sign-in]]"
  - "[[interviews]]"
  - "[[checklist-records-and-sample-unit]]"
tags:
  - browsers
  - passkeys
  - first-release
---

## Question

Does the first release support Firefox for setup and sign-in, beside Chrome and Safari?

## Why it matters

The passkey trial of step A2 of [[install-and-claim]] proved the "Create a passkey" button in Chrome and Safari only. Q dropped Firefox from that trial on 2026-11-29 ([[nsh-passkey-user-activation]]), so nothing is known about the button in Firefox.

Q chose on 2026-11-29 to decide this later. Until then:

- Steps F3 and F4 are built and tested for Chrome and Safari. Nothing blocks Firefox on purpose.
- The browser test of step G1 does not have to cover Firefox.
- If the answer is yes, the trial must be repeated in Firefox before the release, and the fallback page served by the server is the answer if Firefox refuses the request.

Noted on 2026-12-02: the plan of phase 3, [[keys-and-sign-in]], tests its screens in Chromium, as phase 2 did. A "yes" here adds Firefox to the steps B7, C3, D6, E5 and G1 of that plan, and to the return from a sign-in provider.

## Answer

