---
title: "What does the sign-in limit on wrong tries count, and where is the count kept?"
type: question
project: observatory
status: open
priority: P2
owner:
created: 2026-11-29
updated: 2026-12-01
sources:
  - crates/observatory-server/migrations/0001_install_and_claim.sql
  - wiki/plans/install-and-claim.md
  - crates/observatory-server/src/sign_in.rs
  - crates/observatory-server/src/audit.rs
related:
  - "[[install-and-claim]]"
  - "[[database]]"
  - "[[database-choices]]"
  - "[[database-and-the-gate]]"
  - "[[where-the-passkey-ceremony-state-lives]]"
  - "[[audit-log]]"
  - "[[sign-in-and-out]]"
  - "[[sign-in-choices]]"
  - "[[setup-code-wrong-try-limit]]"
  - "[[refusals-counted-once-an-account-has-two-passkeys]]"
  - "[[request-limit-at-the-front]]"
  - "[[sign-in-options-in-a-signed-cookie]]"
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

Not answered yet. Step D2 built a proposed answer on 2026-12-01 ([[sign-in-and-out]]). It is choices 36 to 40 of [[sign-in-choices]], **proposed, not yet accepted by Q**. The question is answered once Q accepts those choices; until then it stays `open`, as the other questions that rest on a proposed choice do.

The proposed answer, part by part:

| Part of the question | What D2 built |
| --- | --- |
| 1. What counts as a wrong try | A passkey's answer that fails a check of section 7.2 of Web Authentication, for a passkey of an account that the server knows. A refusal that names no known account counts nowhere. A wrong recovery code (D3) and a wrong reset code (D4) are those steps' to decide |
| 2. What the limit is counted for | One account. And it limits nothing a person does: **no count refuses a sign-in.** It bounds what is written: at most 10 events `account.sign_in_refused` for one account in any 24 hours. Beyond that a refusal is a log line only |
| 3. Where the count is kept | Nowhere of its own. It is counted from the audit log, with the new `audit::count_on_within` and the index `audit_event_action_at`, inside the transaction that holds the lock of the passkey's row |

Why no count stands between a person and a sign-in, as the module documentation of `src/sign_in.rs` gives it: a passkey cannot be guessed, since a wrong try is a signature that the stored key does not take. A limit that refused an account's sign-ins after some wrong tries would let anyone who learned its credential id and account id keep the only org admin out, which is what Q dropped the setup code's limit in a period for ([[setup-code-wrong-try-limit]]). So D2 bounds what a caller who is not signed in can make the server hold, do and write, and leaves a flood of requests to the front ([[request-limit-at-the-front]]).

One point is open beyond phase 2: the count is of the account but ordered by the passkey's lock, which holds only while an account has one passkey ([[refusals-counted-once-an-account-has-two-passkeys]]).
