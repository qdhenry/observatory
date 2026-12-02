---
title: "Are roles a fixed set or can an organisation define its own?"
type: question
project: observatory
status: open
priority:
owner:
created: 2026-11-28
updated: 2026-12-02
sources:
  - docs/spec/functional-spec.md
  - crates/observatory-server/migrations/0002_audit_log.sql
related:
  - "[[functional-spec]]"
  - "[[audit-log]]"
  - "[[audit-log-choices]]"
  - "[[a-person-acting-in-no-role]]"
  - "[[keys-and-sign-in]]"
  - "[[single-sign-on-people-accounts-roles-and-sessions]]"
tags:
  - spec-register
  - q7
---
## Question

Are roles a fixed set or can an organisation define its own?

## Why it matters

Q7 in the functional spec's open-question register (document revision 97, exported 2026-11-28). The spec marks it as not blocking the implementation plan.

Found in step A5 on 2026-11-29: the database keeps the roles as one fixed list, the type `person_role`, which a role grant and an audit event share. Phase 2 knows one role, `org_admin`. A role that any audit event names can never be removed or renamed, because the event keeps it for good ([[audit-log]], choice 25 of [[audit-log-choices]]). An answer that lets an organisation define its own roles changes that type.

## Recommended answer in the spec

A fixed set of five for the first release

The spec says this default is used unless Q changes it. It is not recorded as decided.

## Answer


Source: [docs/spec/functional-spec.md](../../docs/spec/functional-spec.md), section "Open questions". See [[functional-spec]].
