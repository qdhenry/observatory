---
title: "May a person act in no role, and which of their events record no role?"
type: question
project: observatory
status: open
priority: P3
owner: Q
created: 2026-11-29
updated: 2026-11-29
sources:
  - docs/spec/functional-spec.md
  - crates/observatory-server/migrations/0002_audit_log.sql
  - crates/observatory-server/src/audit.rs
related:
  - "[[install-and-claim]]"
  - "[[audit-log]]"
  - "[[audit-log-choices]]"
  - "[[audit-record-where-it-came-from]]"
  - "[[spec-q07-roles-fixed-set-organisation-define]]"
  - "[[database]]"
  - "[[functional-spec]]"
tags:
  - audit
  - roles
  - phase-2
---

## Question

The spec says an audit record shows who, "acting as what". May a person act in no role? If so, in which of their acts: a sign-in, a sign-out, the claim of the install before the role is granted?

## Why it matters

Q decided on 2026-11-29 that an audit event has a column for the role the person acted in ([[audit-record-where-it-came-from]]). The spec does not say whether that role may be empty for a person ([[functional-spec]], screen S11).

Step A5 of [[install-and-claim]] allows it ([[audit-log]], choice 6 of [[audit-log-choices]]): `acting_as` is empty when a person acted in no role, as at a sign-in. Only a person may act in a role; a visitor and the server never do. Nothing checks that a person holds the role they act in.

Later steps choose the role of each event they write:

- D1, the claim: the one transaction makes the person and grants them `org_admin`. Does the event `install.claimed` say the person acted as org admin, or in no role?
- D2 and D3, sign-in: does a sign-in name a role, before the person has done anything in one?

If the answer is that a person always acts in a role, a new rule can require it for new events, added NOT VALID so that the events already written are left alone. The roles themselves are [[spec-q07-roles-fixed-set-organisation-define]].

## Answer
