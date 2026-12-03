---
title: "When an audit event's time is up, how is it removed, if no role may delete one?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-11-29
updated: 2026-12-02
sources:
  - docs/spec/functional-spec.md
  - crates/observatory-server/migrations/0002_audit_log.sql
  - crates/observatory-server/tests/database/audit.rs
related:
  - "[[phase-2-open-points]]"
  - "[[spec-q20-audit-records-system-logs-traces]]"
  - "[[install-and-claim]]"
  - "[[audit-log]]"
  - "[[audit-log-choices]]"
  - "[[database]]"
  - "[[when-the-audit-chain-is-sealed]]"
  - "[[removing-a-person-named-in-the-audit-log]]"
  - "[[functional-spec]]"
  - "[[how-long-answers-and-documents-are-kept-and-who-may-delete-them]]"
  - "[[interviews]]"
  - "[[checklist-records-and-sample-unit]]"
  - "[[sample-unit-data-isolation-and-model-use]]"
tags:
  - database
  - audit
  - phase-2
---

## Question

The spec keeps audit records for a limited time: 7 years by default, changeable by the org admin ([[spec-q20-audit-records-system-logs-traces]], open). Since step A5, no role can delete an audit event. How are events removed once their time is up, and who may do it?

## Why it matters

Two lines of the spec's Logs page (S11) pull against each other: "Records cannot be edited or deleted", and "Retention is stated on the page", with 7 years for audit records as a placeholder until Q decides (Q20). See [[functional-spec]].

Step A5 of [[install-and-claim]] made every event permanent ([[audit-log]]):

- The application role has no right to delete an event.
- Three triggers, enabled ALWAYS, refuse a `DELETE`, a `MERGE` that deletes and a `TRUNCATE` from every role: the owner and a superuser too, also with `session_replication_role` set to `replica`.

So deleting old events needs a way past the triggers. Each way has a cost:

- The owner turns a trigger off for the delete. That is the very change that the rule cannot stop and that nothing shows afterwards, and the owner's password stays with the one command that migrates.
- A new migration changes the function of the triggers so that it lets an old enough event go. `audit::table_faults` compares that function's body with a copy in the program, so the copy changes in the same change.
- The table is split into parts by time, and an old part is dropped whole. Dropping a part is a change of the table's definition, which no trigger stops, and `table_faults` finds a child table today.

A sealed chain ([[when-the-audit-chain-is-sealed]]) must then tell an event removed on time from one removed by someone who should not. A person named in an old event is a related case: [[removing-a-person-named-in-the-audit-log]].

Nothing in phase 2 removes events, and no install holds events for years yet. The answer is needed before the first release keeps events for real.

Noted on 2026-12-02: decision O-Q5 keeps interview answers "as long as audit records". So the answer here also decides how long answers and documents are kept. [[how-long-answers-and-documents-are-kept-and-who-may-delete-them]] asks it for the draft plan of phase 4 ([[interviews]], step F2).

## Answer
