---
title: "Should the local trial warn that other programs on localhost can read and overwrite its cookies?"
type: question
project: observatory
status: open
priority: P3
owner: Q
created: 2026-11-29
updated: 2026-12-02
sources:
  - crates/observatory-server/src/cookie.rs
  - crates/observatory-server/src/session.rs
related:
  - "[[phase-2-open-points]]"
  - "[[install-guide]]"
  - "[[install-and-claim]]"
  - "[[setup-state]]"
  - "[[setup-state-choices]]"
  - "[[observatory-server]]"
  - "[[observatory-cli]]"
  - "[[images-and-start]]"
  - "[[keys-and-sign-in]]"
tags:
  - install
  - security
  - sessions
  - phase-2
---

## Question

The local trial (`observatory install --local`) runs on `http://localhost`. Browsers do not separate cookies by port. So every other program that the same browser opens on `localhost`, at any port, receives Observatory's claim ticket and session cookies, and can overwrite them: on http the cookies cannot have the `__Host-` prefix or `Secure`. The server's module `cookie` documents this as a known limit of the trial ([[observatory-server]]). Neither limit holds on https, which every other install uses.

It is a known limit of the trial. Is a warning in the install's words wanted?

## Why it matters

A developer often runs other servers on `localhost`. Any of them, or a page it serves, could take the claim ticket and claim the trial, or later take a session. The trial is for one machine, and its data is a trial's, so the harm is small; but the person is not told.

| Option | Effect |
| --- | --- |
| A line in the install's words for the local trial | The person knows. One more sentence at the end of a trial's install |
| Say it in the install guide only (step G2) | Fewer words at the install; those who skip the guide do not learn it |
| Leave it in the code's documentation only | As now |

Choice 31 of [[setup-state-choices]] records the present behaviour.

## Answer
