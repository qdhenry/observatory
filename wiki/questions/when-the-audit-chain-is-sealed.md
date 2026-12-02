---
title: "When is the audit log's sealed chain built, and how?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-11-29
updated: 2026-11-29
sources:
  - docs/spec/functional-spec.md
  - crates/observatory-server/migrations/0002_audit_log.sql
  - crates/observatory-server/src/audit.rs
  - crates/observatory-server/tests/database/audit.rs
related:
  - "[[phase-2-open-points]]"
  - "[[install-and-claim]]"
  - "[[audit-record-where-it-came-from]]"
  - "[[database]]"
  - "[[functional-spec]]"
  - "[[audit-log]]"
  - "[[audit-log-choices]]"
  - "[[when-old-audit-events-are-removed]]"
  - "[[database-choices]]"
  - "[[install-and-claim-technical-choices]]"
tags:
  - database
  - audit
  - spec
---

## Question

The spec asks for "audit records that cannot be changed and are sealed in a checked chain" (feature G8, P1, screen S11). Which phase builds the sealed chain, and in what form: for example each event carrying a hash of the one before it, with a command that checks the chain?

## Why it matters

Step A5 of [[install-and-claim]] makes audit events unchangeable through the application's rights and a trigger. The owner of the database can still turn a trigger off, and a superuser can do anything, and nothing would show it afterwards. A sealed chain is what makes such a change visible.

Q chose on 2026-11-29 to leave the chain out of phase 2 ([[audit-record-where-it-came-from]]). The events that phase 2 writes carry no seal. Whoever builds the chain must decide what happens to them: seal them from the first event on when the chain is added, or mark where the chain starts.

A chain also makes every audit write wait for the one before it. That cost belongs in the decision.

### Found in step A5 on 2026-11-29: what a chain cannot rely on

Step A5 built the audit log ([[audit-log]]). Three facts of its ids bear on a chain:

- **The ids have gaps.** An event takes its id when it is written. A transaction that rolls back has used its id, and no event ever gets it. So a missing id does not show a missing event. The spec's "a changed or missing record shows" cannot come from counting ids.
- **The ids are not in the order of commit.** An event becomes visible when its transaction commits, which can be after a later id is already visible. So a chain cannot link each event to the one with the id before it, at the moment it is written: that one may not be visible yet. The time `at` orders events no better: it is the time the writing transaction began.
- **A reader of a live log needs more than the ids.** `audit::read_after` reads after an id, and is complete only for a reader that reads once every writer has ended. A reader of the tail of a live log, such as the Logs page or a checker of the chain, needs a lock that writers take, or a mark of what is visible, such as `pg_snapshot_xmin(pg_current_snapshot())`. Phase 2 builds neither.

A chain therefore needs its own order, given when an event joins the chain, for example under a lock that every writer takes. That lock is the cost named above.

Removing events once their time is up also meets the chain: [[when-old-audit-events-are-removed]].

## Answer

