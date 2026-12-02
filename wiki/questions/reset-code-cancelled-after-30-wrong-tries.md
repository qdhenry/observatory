---
title: "Should a reset code be cancelled after 30 wrong tries, when a stranger can use each one up?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-12-01
updated: 2026-12-02
sources:
  - crates/observatory-server/src/reset.rs
  - crates/observatory-server/migrations/0006_reset_code.sql
  - crates/observatory-server/tests/database/reset.rs
related:
  - "[[phase-2-open-points]]"
  - "[[install-guide]]"
  - "[[install-and-claim]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[reset-choices]]"
  - "[[setup-code-wrong-try-limit]]"
  - "[[request-limit-at-the-front]]"
  - "[[observatory-server]]"
  - "[[database]]"
  - "[[where-sign-in-wrong-tries-are-counted]]"
  - "[[where-the-reset-code-is-stored]]"
  - "[[wrong-reset-code-while-a-reset-holds-the-code]]"
tags:
  - sign-in
  - security
  - phase-2
---

## Question

Since step D4, the 30th wrong try of a reset code cancels the code, and there is no limit of tries in a period ([[reset-of-the-first-org-admin]]; choices 17 to 19 of [[reset-choices]], proposed). The builder followed Q's decision for the setup code ([[setup-code-wrong-try-limit]]).

A cold review of 2026-12-01 found what that costs for the reset:

- A stranger can use up each new reset code with 30 requests. The routes need no ticket and no session.
- A stranger can see when a code is open. "No open code" answers `reset_code_expired`, and a wrong code while one is open answers `reset_code_wrong`. So a stranger who asks now and then learns the moment a code is made.

Should the cancel after 30 wrong tries stay for a reset code? And should the two answers stay different?

## Why it matters

The reset is the one way back for a first org admin whose passkey is lost, and the one way to give a renamed install a passkey for its new host. A stranger who can reach the install's address can keep that way closed for as long as they send requests: each time the person on the server makes a code, 30 requests cancel it. Each wrong try is an audit event, and the 30th is flagged, so the attack is seen; it is not stopped.

For the setup code, the same cost was accepted: an install is claimed once, by someone who is at the server and can make a new code at once. A reset differs in two ways. The person who types the code may be far from the person who runs the command. And the install is in use, so its address is known to more people.

| Option | Cost |
| --- | --- |
| Keep it as built: cancel at 30, two answers | The cost above. A person on the server makes a new code and passes it on faster than the stranger sends 30 requests, or closes the address to strangers first |
| No cancel at all | A code has 40 bits. The server checks one code at a time, some tens a second, so a stranger gets about two million tries in the code's 24 hours: about one chance in 500,000 for each code that is made, for the account that owns the install |
| A longer reset code, and no cancel | A code that no number of tries in 24 hours can find needs no cancel. It is longer to read out and type, and no longer has a setup code's form, which the app's field and the shared reading file rest on |
| One answer for "no open code" and "wrong code" | A stranger no longer learns when a code is open. A person who types a code that ended is told to check their typing, and never to make a new code |
| A limit at the https front, per client address | It bounds every route. It is its own question: [[request-limit-at-the-front]] |

Until Q decides, the build stays as it is, and the install guide of step G2 should say what a person on the server does when a code is cancelled by someone else's tries.

## Answer

