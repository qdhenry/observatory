---
title: "Are old claim tickets ever removed, and should their number be limited?"
type: question
project: observatory
status: open
priority: P3
owner: Q
created: 2026-11-29
updated: 2026-11-29
sources:
  - crates/observatory-server/src/setup/ticket.rs
  - crates/observatory-server/src/api.rs
  - crates/observatory-server/migrations/0001_install_and_claim.sql
related:
  - "[[install-and-claim]]"
  - "[[setup-codes-and-claim]]"
  - "[[claim-choices]]"
  - "[[observatory-server]]"
  - "[[database]]"
  - "[[setup-state]]"
tags:
  - server
  - database
  - setup
  - phase-2
---

## Question

Each correct setup code gives a new claim ticket: a row in `claim_ticket` and an audit event `claim_ticket.issued`. Nothing removes a ticket, also once it has expired or its code is closed. Whoever holds the code can make as many tickets as they like. Is a clean-up needed, or a limit on tickets per code?

## Why it matters

- **Rows.** Expired tickets stay in `claim_ticket` for good. A ticket of a code that was used, replaced or cancelled claims nothing ([[observatory-server]]), so the rows are harmless, but they grow.
- **Audit events.** Each ticket is an audit event, and no audit event can ever be removed ([[database]]). A script that holds the code could write as many as it liked, one check of the hash at a time.
- **Who can do it.** Only someone who has the right code. In a fresh install that is the person setting it up, or whoever read the code from the server.

The choices that made it so are 19 and 21 of [[claim-choices]]: a second correct code gives a ticket of its own, and the earlier tickets stay valid until they expire. Options:

| Option | Cost |
| --- | --- |
| Leave it | Nothing to build. The rows and events grow only while the install is unclaimed |
| Remove the tickets of a code when the code closes, in the claim's transaction (D1) and in `admin setup-code` | One statement in each; the application role would need the right to delete tickets |
| A limit of tickets per code | A count and a new error code |

Steps D1 and E1 of [[install-and-claim]] read tickets, so the answer is best known before them.

## Answer
