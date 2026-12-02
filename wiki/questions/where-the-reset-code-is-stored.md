---
title: "Where is the reset code of reset-admin stored, and under which rules?"
type: question
project: observatory
status: open
priority: P2
owner:
created: 2026-11-29
updated: 2026-12-01
sources:
  - crates/observatory-server/migrations/0001_install_and_claim.sql
  - docs/spec/functional-spec.md
  - crates/observatory-server/migrations/0006_reset_code.sql
  - crates/observatory-server/src/reset.rs
  - crates/observatory-server/tests/database/rights.rs
related:
  - "[[phase-2-open-points]]"
  - "[[install-host-name-after-the-claim]]"
  - "[[install-and-claim]]"
  - "[[database]]"
  - "[[database-choices]]"
  - "[[database-and-the-gate]]"
  - "[[install-and-claim-decisions]]"
  - "[[reset-choices]]"
  - "[[reset-code-cancelled-after-30-wrong-tries]]"
  - "[[reset-of-the-first-org-admin]]"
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

Not answered yet by Q. Step D4 built a proposed answer on 2026-12-01 ([[reset-of-the-first-org-admin]]). It is choices 2 to 8 and 17 of [[reset-choices]], **proposed, not yet accepted by Q**. The question is answered once Q accepts those choices; until then it stays `open`, as the other questions that rest on a proposed choice do. It no longer blocks D4.

The proposed answer, against the likely rules listed above:

| Likely rule | What D4 built |
| --- | --- |
| Which table | A new table, `reset_code`, in migration 6 (`0006_reset_code.sql`), with its grants, its lines in the list of rights, USAGE on its row type taken from `PUBLIC`, and the target kind `reset_code` ([[database]]) |
| Stored as an Argon2id hash | Yes (`reset_code_hash_is_argon2id`). The code has a setup code's form, and the same type makes and checks it |
| The database gives its time and its 24 hours | Yes (`reset_code_lasts_at_most_24_hours`) |
| At most one open code; a used or replaced one never changes | Yes: `reset_code_one_open`, for the whole install, and the trigger `reset_code_change`, enabled ALWAYS |
| It names the account it resets | Yes: `account_id`, the first org admin's |
| A limit on wrong tries | Yes, the setup code's: the 30th wrong try cancels the code, and there is no limit in a period. What that costs is its own open question ([[reset-code-cancelled-after-30-wrong-tries]]) |

The application may read a code, add one, and change its wrong tries, its cancel reason and its use. It never removes one.
