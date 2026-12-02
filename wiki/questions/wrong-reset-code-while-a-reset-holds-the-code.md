---
title: "What does a caller with a wrong reset code hear while a reset holds the code's row longer than the lock wait?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-12-02
updated: 2026-12-02
sources:
  - crates/observatory-server/src/reset.rs
  - crates/observatory-server/tests/database/reset.rs
related:
  - "[[phase-2-open-points]]"
  - "[[phase-2-leftovers]]"
  - "[[reset-choices]]"
  - "[[reset-code-cancelled-after-30-wrong-tries]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[observatory-server]]"
tags:
  - reset
  - concurrency
  - phase-2
---

## Question

A caller types a wrong reset code while a reset with the right code is under way. The reset holds the lock of the code's row. When it holds it for longer than the lock wait (`LOCK_WAIT`), the wrong try cannot be counted in time, and the caller gets `passkey_busy`. What should that caller get?

## Why it matters

Found by the sweep of 2026-12-02 ([[phase-2-leftovers]]), by reading the code; no test was run for it.

**What the code does.** A wrong code is counted in a transaction of its own (`count_a_wrong_try` in `crates/observatory-server/src/reset.rs`). Its `UPDATE reset_code` waits for the row's lock. A reset takes that lock first (`FOR UPDATE`, step 1 of the reset) and can then wait up to `LOCK_WAIT` itself, for a passkey's row that a sign-in holds. When the count waits longer than `LOCK_WAIT`, PostgreSQL answers 55P03, and `From<DbError> for ResetError` turns every such failure into `Refusal::Busy`, which the API answers as `passkey_busy`.

**What the module's own documentation says.** "That a reset is under way (rows 7 and 10) is told only to a caller whose code passed row 6: a caller without the code gets the answer of rows 1 to 5 that its own text deserves, whatever the server is doing." So here the code and its documentation disagree: a caller without the code learns that something holds the code's row.

**Why the sweep did not fix it.** Each fix changes an answer of the API, and two recorded choices pull apart. [[reset-choices]], choice 20, says that every code that is checked and wrong is counted and recorded. The documentation above says that such a caller gets `reset_code_wrong`. While the row is held, the server cannot do both in time.

| Option | What the caller gets | What it costs |
| --- | --- | --- |
| A. Answer `reset_code_wrong`, and do not count the try | The answer its text deserves. Nothing tells that a reset runs | A wrong try goes uncounted and unrecorded while a reset holds the row, against choice 20. The window is at most one lock wait, and each try still costs its turn in the queue |
| B. Wait longer for the count than a reset can hold the row | `reset_code_wrong`, counted, or `reset_code_expired` once the reset has used the code | The request takes up to two lock waits. The limit of a request (30 seconds) must cover it |
| C. Keep `passkey_busy`, and change the documentation | As today | A caller without the code can tell that a reset is under way. It already can tell that a code is open ([[reset-code-cancelled-after-30-wrong-tries]]) |

Claude's recommendation: B, because it keeps both recorded choices; A if the longer wait is not wanted. Whichever is chosen needs a database test that holds the code's row past the lock wait, as `hold_every_row_of` does in `tests/database/reset.rs`.

## Answer

Open. Q decides.
