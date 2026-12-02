---
title: "Which secrets vaults are supported?"
type: question
project: observatory
status: answered
priority:
owner:
created: 2026-11-28
updated: 2026-12-02
sources:
  - docs/spec/functional-spec.md
related:
  - "[[recovery-kit-and-the-vault-unlock-key]]"
  - "[[functional-spec]]"
  - "[[vault-versions-and-how-the-bundled-vault-unlocks]]"
tags:
  - spec-register
  - q11
---
## Question

Which secrets vaults are supported?

## Why it matters

Q11 in the functional spec's open-question register (document revision 97, exported 2026-11-28). The spec marks it as not blocking the implementation plan.

## Answer

Decided 2026-11-28: OpenBao and HashiCorp Vault, behind a layer that allows others. The install can add OpenBao

Source: [docs/spec/functional-spec.md](../../docs/spec/functional-spec.md), section "Open questions". See [[functional-spec]].
