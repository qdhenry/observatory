---
title: "How are refused sign-ins counted once an account has two passkeys?"
type: question
project: observatory
status: open
priority: P3
owner:
created: 2026-12-01
updated: 2026-12-02
sources:
  - crates/observatory-server/src/sign_in.rs
  - crates/observatory-server/src/audit.rs
  - crates/observatory-server/tests/database/sign_in.rs
related:
  - "[[phase-2-open-points]]"
  - "[[install-and-claim]]"
  - "[[sign-in-and-out]]"
  - "[[sign-in-choices]]"
  - "[[where-sign-in-wrong-tries-are-counted]]"
  - "[[observatory-server]]"
  - "[[database]]"
  - "[[audit-log]]"
  - "[[emergency-rule]]"
  - "[[emergency-rule-and-reset-decisions]]"
  - "[[emergency-rule-choices]]"
  - "[[keys-and-sign-in]]"
  - "[[second-passkey-for-one-account]]"
tags:
  - sign-in
  - audit
  - passkeys
  - phase-2
---

## Question

The audit log records at most 10 refused sign-ins of one account in any 24 hours. The count is of the account, but the lock that orders the count is of the passkey's row. Which lock orders the count once an account can hold a second passkey?

## Why it matters

Step D2 of [[install-and-claim]] counts the events `account.sign_in_refused` of an account with `audit::count_on_within`, inside the transaction that holds the lock of the passkey's row ([[sign-in-and-out]], choice 40 of [[sign-in-choices]]). The lock makes two refusals of one passkey take their turns, so no two read the same count.

In phase 2 an account has one passkey, so the passkey's lock orders every refusal of the account. With two passkeys, two refusals at once, one for each passkey, hold different locks. Both could read 9 and both record, and the log would hold an 11th event. The module documentation of `src/sign_in.rs` says so, and says what must change: the step that first gives an account a second passkey must order the count by the account.

A cold review of D2's concurrency found this on 2026-12-01, as a low finding, as the coordinator relayed it. Nothing is wrong today. The cost of the fault, if it is left, is a few events more than 10 in the audit log, which no role may ever shorten.

Which step that is, is not planned yet. A reset (step D4) replaces the account's passkeys and adds none beside them. A second passkey for one account comes with phase 3 at the earliest. Whoever plans that step takes this note with it.

### Added on 2026-12-02, for phase 3

The plan of phase 3 names the step: E4 of [[keys-and-sign-in]]. Whether an account may hold a second passkey at all is asked in [[second-passkey-for-one-account]]. If Q answers "one passkey, kept by a rule of the database", this question is answered with it: no account ever has two, so the passkey's lock orders every refusal of the account for good. If Q allows a second passkey, E4 moves both counts under a lock of the account's row, and its check is 20 refusals at the same moment, ten for each passkey, that record exactly 10 events.

## Answer

Not answered. Added on 2026-12-01, by step D3 ([[emergency-rule]]): a second count now rests on the same order. The cap of 10 recorded refused emergency sign-ins of one account in any 24 hours, which Q decided ([[emergency-rule-and-reset-decisions]]), is counted under the lock of the passkey's row, as the count of refused passkeys is. So the step that first gives an account a second passkey must order both counts by the account. Step D4's reset does not change this: it replaces the account's passkeys with one.
