---
title: "What is \"where it came from\" in an audit record, and what does phase 2 record of it?"
type: question
project: observatory
status: answered
priority: P2
owner: Q
created: 2026-11-29
updated: 2026-11-29
sources:
  - docs/spec/functional-spec.md
  - crates/observatory-server/migrations/0001_install_and_claim.sql
related:
  - "[[install-and-claim]]"
  - "[[database]]"
  - "[[database-choices]]"
  - "[[database-and-the-gate]]"
  - "[[functional-spec]]"
  - "[[when-the-audit-chain-is-sealed]]"
  - "[[audit-log]]"
  - "[[audit-log-choices]]"
  - "[[a-person-acting-in-no-role]]"
  - "[[removing-a-person-named-in-the-audit-log]]"
  - "[[observatory-server]]"
  - "[[how-long-answers-and-documents-are-kept-and-who-may-delete-them]]"
tags:
  - database
  - audit
  - spec
  - phase-2
---

## Question

The spec says of the Logs page (S11): "An audit record shows who, acting as what, the action, the target, where it came from, and what changed as before and after."

What does "where it came from" mean? It could be the run, playbook or rule that caused the event; the device or network address of the person; the way in, such as the app, the API or a command on the server; or something else. And which of these parts does phase 2 record?

## Why it matters

The first migration's table `audit_event` ([[database]]) has columns for who (`actor`, which is `person`, `visitor` or `server`, and `person_id`), the action, the target (`target_kind`, `target_id`) and an object of `details`. It has none for "acting as what", "where it came from" or "what changed as before and after". It has no sealed chain either, which the spec asks for as G8 (P1).

Step A5 of [[install-and-claim]] writes the one function that records an event, and its arguments follow from the answer. A later migration can add a column, but the events written before it lack the value.

The spec's own words are in [docs/spec/functional-spec.md](../../docs/spec/functional-spec.md), section S11. See [[functional-spec]].

## Answer


Q answered on 2026-11-29, before step A5 started.

| Part of the spec's sentence | Q's answer for phase 2 |
| --- | --- |
| Where it came from | The way in and the request's id. The way in is the API or a command on the server. The request's id links the event to the server's log lines. The caller's network address is not recorded: it would be personal data kept for as long as the audit log. |
| Acting as what | A column for the role the person acted in. |
| What changed as before and after | Kept inside the event's details, under fixed names. No column of its own. |
| Sealed in a checked chain (G8) | Not in phase 2. See [[when-the-audit-chain-is-sealed]]. |

Step A5 of [[install-and-claim]] builds the first three. What "where it came from" means beyond phase 2, for example the run, playbook or rule that caused an event, is for the phase that builds runs and the Logs page.

Step A5 built the answer on 2026-11-29 ([[audit-log]]): the columns `way_in`, `request_id` and `acting_as`, and the keys `before` and `after` in the details. Q's four answers are recorded as decided choices 1 to 4 of [[audit-log-choices]]. Building it raised one more question: the spec does not say whether a person may act in no role ([[a-person-acting-in-no-role]]).
