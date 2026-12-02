---
title: "Are old claim tickets ever removed, and should their number be limited?"
type: question
project: observatory
status: open
priority: P3
owner: Q
created: 2026-11-29
updated: 2026-12-02
sources:
  - crates/observatory-server/src/setup/account.rs
  - crates/observatory-server/src/setup/ticket.rs
  - crates/observatory-server/src/api.rs
  - crates/observatory-server/migrations/0001_install_and_claim.sql
related:
  - "[[phase-2-open-points]]"
  - "[[first-account-with-a-passkey]]"
  - "[[first-account-choices]]"
  - "[[first-account-decisions]]"
  - "[[install-and-claim]]"
  - "[[setup-codes-and-claim]]"
  - "[[claim-choices]]"
  - "[[observatory-server]]"
  - "[[database]]"
  - "[[setup-state]]"
  - "[[small-choices-left-by-phase-2]]"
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

Built in D1 on 2026-11-30 ([[first-account-with-a-passkey]]): the claim removes no ticket, as choice 43 of [[first-account-choices]] proposes. The tickets of the used code stop being valid, because their code is used. Two things now rest on the rows staying:

- `claimed_by_you`, Q's decision of 2026-11-30 ([[first-account-decisions]]), finds the claiming ticket's row through the browser's cookie, within that ticket's 30 minutes. Removing the code's tickets in the claim's transaction would turn it into `claim_ticket_expired`.
- Each ticket of the open code may hold one state of passkey options in the server's memory, at most 32 for every ticket together. New options drop the states of every other code, and a claim drops every state, so the tickets of a closed code keep no memory.

So the second option above would now also need a rule for the claiming ticket: keep it until its 30 minutes end.

## Answer
