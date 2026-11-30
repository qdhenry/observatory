---
title: "Where is the reset code of reset-admin stored, and under which rules?"
type: question
project: observatory
status: open
priority: P2
owner:
created: 2026-11-29
updated: 2026-11-29
sources:
  - crates/observatory-server/migrations/0001_install_and_claim.sql
  - docs/spec/functional-spec.md
related:
  - "[[install-host-name-after-the-claim]]"
  - "[[install-and-claim]]"
  - "[[database]]"
  - "[[database-choices]]"
  - "[[database-and-the-gate]]"
  - "[[install-and-claim-decisions]]"
tags:
  - database
  - sign-in
  - phase-2
---

## Question

Step D4 of [[install-and-claim]] adds `admin reset-admin`. It prints a one-time code, valid 24 hours, with which the first org admin registers a new passkey (decision 2 of [[install-and-claim-decisions]], spec decision O19). Which table holds that code, and under which rules?

## Why it matters

The first migration has no place for it ([[database]]). The table `setup_code` cannot hold it: its rules allow at most one used setup code ever (`setup_code_used_once`), and the claim uses that one.

So D4 needs a new table in a new migration, with its grants, and with its lines in the test that lists every right of the application role. Step F4, sign-in with the reset code, builds on it.

What is known so far, from the rules the setup code already has. Each is a likely rule, not a decided one:

- The code is stored as an Argon2id hash, never as itself.
- The database gives it its time and its 24-hour expiry.
- At most one reset code is open at a time, and a used or replaced one never changes again.
- It names the account it resets.
- Whether it has a limit on wrong tries, as the setup code has, is open.

## Answer

