---
title: "Where does a passkey ceremony keep its state between its two requests?"
type: question
project: observatory
status: open
priority: P2
owner:
created: 2026-11-29
updated: 2026-11-29
sources:
  - crates/observatory-server/migrations/0001_install_and_claim.sql
  - https://docs.rs/webauthn-rs/0.6.2/webauthn_rs/
related:
  - "[[install-and-claim]]"
  - "[[database]]"
  - "[[database-choices]]"
  - "[[database-and-the-gate]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[where-sign-in-wrong-tries-are-counted]]"
tags:
  - database
  - passkeys
  - sign-in
  - phase-2
---

## Question

Making a passkey, or signing in with one, takes two requests. In the first, the server sends the browser a challenge. In the second, the browser sends the answer, and the server checks it against what it sent. The passkey library, `webauthn-rs`, hands the server a state at the first request that it needs again at the second.

Where is that state kept between the two requests: in a table of the database, in the server's memory, or in the browser in a form the server can trust?

## Why it matters

Three steps of [[install-and-claim]] need the answer: D1 (the passkey of step 2), D2 (sign-in) and D4 (a new passkey after a reset). The first migration has no table for it ([[database]]).

For D1 the state also carries the account's id: it is the passkey's user handle, and the server chooses it before the claim writes the account.

Each place has a cost:

| Place | Cost |
| --- | --- |
| A table | A new migration, with its grants and its lines in the test of the rights. An expiry from the database's clock, and the browser's token stored as its digest, as the claim ticket and the session are |
| The server's memory | Lost when the server restarts, and wrong as soon as more than one server process runs |
| The browser, signed or sealed by the server | A key on the server, which is a secret: choice 11 of [[install-and-claim-technical-choices]] puts secrets in files only root can read |

## Answer

