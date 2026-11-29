---
title: "What is \"where it came from\" in an audit record, and what does phase 2 record of it?"
type: question
project: observatory
status: open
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

