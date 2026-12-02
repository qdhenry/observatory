---
title: "One organisation per install?"
type: question
project: observatory
status: open
priority:
owner:
created: 2026-11-28
updated: 2026-12-02
sources:
  - docs/spec/functional-spec.md
  - crates/observatory-server/migrations/0001_install_and_claim.sql
related:
  - "[[phase-2-open-points]]"
  - "[[functional-spec]]"
  - "[[install-and-claim]]"
  - "[[database]]"
  - "[[database-choices]]"
  - "[[database-and-the-gate]]"
  - "[[keys-and-sign-in]]"
  - "[[single-sign-on-people-accounts-roles-and-sessions]]"
tags:
  - spec-register
  - q16
---
## Question

One organisation per install?

## Why it matters

Q16 in the functional spec's open-question register (document revision 97, exported 2026-11-28). The spec marks it as not blocking the implementation plan.

## Recommended answer in the spec

Yes, since it is self-hosted first

The spec says this default is used unless Q changes it. It is not recorded as decided.

## Built on the default

Found in step A4 of [[install-and-claim]] on 2026-11-29 ([[database-and-the-gate]]): the first migration holds one organisation per install, the spec's default. A unique index on a constant, `organisation_one_per_install`, refuses a second organisation, and only the table `person` has a column for the organisation ([[database]]). The choice is number 18 of [[database-choices]], which Q reviews before step D. If the answer to Q16 is "no", the tables change.

## Answer


Source: [docs/spec/functional-spec.md](../../docs/spec/functional-spec.md), section "Open questions". See [[functional-spec]].
