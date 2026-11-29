---
title: "What does the sign-in limit on wrong tries count, and where is the count kept?"
type: question
project: observatory
status: open
priority: P2
owner:
created: 2026-11-29
updated: 2026-11-29
sources:
  - crates/observatory-server/migrations/0001_install_and_claim.sql
  - wiki/plans/install-and-claim.md
related:
  - "[[install-and-claim]]"
  - "[[database]]"
  - "[[database-choices]]"
  - "[[database-and-the-gate]]"
  - "[[where-the-passkey-ceremony-state-lives]]"
  - "[[audit-log]]"
tags:
  - database
  - sign-in
  - phase-2
---

## Question

Step D2 of [[install-and-claim]] includes "a limit on wrong tries" at sign-in. Three things are open:

1. What counts as a wrong try: a passkey answer that fails its check, a wrong recovery code (D3), a wrong reset code (D4)?
2. What the limit is counted for: the whole install, or one account?
3. Where the count is kept?

## Why it matters

No table counts sign-in tries ([[database]]). The setup code has two limits, and they show the two places a count can live:

- 30 wrong tries per code, counted in the row of the code (`setup_code.wrong_tries`).
- 5 wrong tries in any 15 minutes for the whole install, which has no column. Step C1 counts it from the audit events, with `audit::count_within` and the index `audit_event_action_at`, which step A5 added ([[audit-log]]). Was "Step C1 counts it from the audit events and adds an index on `audit_event (action, at)`" until 2026-11-29.

D2 could count from the audit events the same way, with the same function and index. A count in the server's memory would start again at every restart.

A passkey signs a person in with no typed name, so a failed try may name no account the server knows. A limit per account then needs the account from somewhere else, such as the credential id the browser sent.

D2 and D3 both need the answer. D3's rule already says that every attempt with the emergency account is a flagged audit event.

## Answer

