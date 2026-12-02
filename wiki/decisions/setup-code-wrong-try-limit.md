---
title: "Setup code: no limit of wrong tries per 15 minutes"
type: decision
project: observatory
status: accepted
decided-date: 2026-11-29
decided-by: Q
supersedes:
created: 2026-11-29
updated: 2026-11-29
sources:
  - wiki/decisions/install-and-claim-technical-choices.md
  - wiki/plans/install-and-claim.md
related:
  - "[[onboarding-flow]]"
  - "[[setup-code-screen-choices]]"
  - "[[setup-code-screen]]"
  - "[[install-and-claim]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[claim-choices]]"
  - "[[database]]"
  - "[[observatory-server]]"
  - "[[setup-codes-and-claim]]"
  - "[[sign-in-and-out]]"
  - "[[sign-in-choices]]"
  - "[[sign-in-options-in-a-signed-cookie]]"
  - "[[request-limit-at-the-front]]"
  - "[[emergency-rule]]"
  - "[[emergency-rule-and-reset-decisions]]"
  - "[[emergency-rule-choices]]"
  - "[[reset-choices]]"
  - "[[reset-code-cancelled-after-30-wrong-tries]]"
  - "[[reset-of-the-first-org-admin]]"
tags:
  - install
  - sign-in
  - security
---

## Context

Choice 7 of [[install-and-claim-technical-choices]] gave the setup code two limits: 5 wrong tries in any 15 minutes for the whole install, and a code cancelled after 30 wrong tries. Step C1 of [[install-and-claim]] built both on 2026-11-29.

An independent review attacked the running server the same day. It confirmed that the 15-minute limit lets one person on the network keep the rightful person out for as long as they like: 5 wrong tries shut the window for everyone, the right code included, and a try sent as each slot frees up holds it shut. Each code was cancelled after about 75 minutes of that.

Guessing was never the risk. A code has 40 bits, and 30 tries per code give odds of about 3 in 100 billion.

## Decision

Drop the limit of 5 wrong tries in 15 minutes. Keep the cancel of a code after 30 wrong tries. This changes choice 7, which read "5 wrong tries in any 15 minutes, cancelled after 30 wrong tries" until 2026-11-29.

## Options considered

| Option | Why not |
| --- | --- |
| Count wrong tries per caller address, under a higher limit for the whole install | Claude's recommendation. It needs trust in an address header from the https front, a place to count, and about half a day. Q chose the simpler rule |
| Keep the limit for the whole install | The lock-out stays until someone shields the server at the network |

## Consequences

- A person on the network can still use up a code with 30 wrong tries. The admin then makes a new one with `observatory setup-code`. The audit event of the 30th wrong try is flagged.
- The server checks one code at a time, so wrong tries cannot use more than one hash's worth of processor and memory at once.
- The error code for too many tries goes away with the limit.
- Step G2 of [[install-and-claim]] brings the spec in line: it must describe the cancel after 30 wrong tries and no other limit.
- Built on 2026-11-29, in commit `9d9cd73` of step C1 ([[setup-codes-and-claim]]): the error code `too_many_tries` and the fact `wrong_tries_lately` are gone, and only the 30th wrong try's event is flagged. Tests show that 29 wrong tries in a row leave the right code working and the 30th cancels it, that 31 wrong tries at the same moment count exactly 30, and that recent wrong tries of the install stop no try of a new code. The rest of the setup code's choices are proposed in [[claim-choices]].
