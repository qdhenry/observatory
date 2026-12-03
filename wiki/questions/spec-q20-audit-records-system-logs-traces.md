---
title: "How long are audit records, system logs and traces kept?"
type: question
project: observatory
status: open
priority:
owner:
created: 2026-11-28
updated: 2026-11-29
sources:
  - docs/spec/functional-spec.md
related:
  - "[[phase-2-open-points]]"
  - "[[functional-spec]]"
  - "[[when-old-audit-events-are-removed]]"
  - "[[audit-log]]"
  - "[[install-and-claim]]"
  - "[[logs-lost-at-a-second-install-run]]"
  - "[[how-long-answers-and-documents-are-kept-and-who-may-delete-them]]"
  - "[[interviews]]"
  - "[[checklist-records-and-sample-unit]]"
tags:
  - spec-register
  - q20
---
## Question

How long are audit records, system logs and traces kept?

## Why it matters

Q20 in the functional spec's open-question register (document revision 97, exported 2026-11-28). The spec marks it as not blocking the implementation plan.

Found in step A5 on 2026-11-29: since then no role can delete an audit event ([[audit-log]]). Removing events once their time is up needs a way past that rule: [[when-old-audit-events-are-removed]].

## Recommended answer in the spec

7 years for audit records, 90 days for system logs, 13 months for traces, each changeable by the org admin

The spec says this default is used unless Q changes it. It is not recorded as decided.

## Answer


Source: [docs/spec/functional-spec.md](../../docs/spec/functional-spec.md), section "Open questions". See [[functional-spec]].
