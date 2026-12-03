---
title: "Can a person named in the audit log ever be removed or erased?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-11-29
updated: 2026-12-02
sources:
  - crates/observatory-server/migrations/0001_install_and_claim.sql
  - crates/observatory-server/migrations/0002_audit_log.sql
  - docs/spec/functional-spec.md
related:
  - "[[phase-2-open-points]]"
  - "[[install-and-claim]]"
  - "[[audit-log]]"
  - "[[audit-log-choices]]"
  - "[[database]]"
  - "[[audit-record-where-it-came-from]]"
  - "[[when-old-audit-events-are-removed]]"
  - "[[functional-spec]]"
  - "[[keys-and-sign-in]]"
  - "[[single-sign-on-people-accounts-roles-and-sessions]]"
  - "[[directory-import-source-and-scope]]"
  - "[[how-an-invite-link-reaches-a-person]]"
  - "[[second-passkey-for-one-account]]"
  - "[[how-long-answers-and-documents-are-kept-and-who-may-delete-them]]"
  - "[[interviews]]"
  - "[[checklist-records-and-sample-unit]]"
  - "[[sample-unit-data-isolation-and-model-use]]"
tags:
  - database
  - audit
  - people
  - phase-2
---

## Question

A person who is named in any audit event can never be deleted. Is that what Observatory wants? If not, how is a person removed or erased: for example when they leave, when a local account reaches its end date, or when they ask for their personal data to be erased?

## Why it matters

Since step A5 of [[install-and-claim]] ([[audit-log]]), two rules meet:

- An audit event points at its person through the foreign key `audit_event_person_exists`, which does not cascade. The database refuses to delete a person that an event names.
- No role can change an event, so the event cannot let go of its person either.

The application role cannot delete a person in any case: it has no right to. The owner has the right, but the foreign key refuses it, short of a change of the table's definition. So a person who has done anything that the audit log records, such as the first org admin who claimed the install, stays in the table `person` for good, with their name and work email.

The spec gives no rule for removing a person. Its record "Local account" has an "end date" (phase 3), and its audit log "cannot be edited or deleted". See [[functional-spec]]. Q chose on 2026-11-29 not to record a caller's network address, because it "would be personal data kept for as long as the audit log" ([[audit-record-where-it-came-from]]). A person's name and email are personal data kept the same way.

Ways an answer could go, each with a cost:

- Keep every person named in the log, and mark one who has left as ended.
- Erase a person's name and email in `person`, and keep the row and its id, so the events still point at it. The events then show an id without a name.
- Remove the events first, which meets [[when-old-audit-events-are-removed]].

Phase 2 removes no person. Phase 3 brings invites and end dates, and needs the answer then.

Noted on 2026-12-02: the plan of phase 3, [[keys-and-sign-in]], ends an account at its end date and removes no person (step E3). So it builds the first way of the list above, "keep every person named in the log, and mark one who has left as ended", as a proposal, and leaves this question to Q. [[second-passkey-for-one-account]] meets the same rule: a person cannot be invited "as new".

## Answer
