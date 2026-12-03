---
title: "Which AI models does a self-hosted install use, and where do they run?"
type: question
project: observatory
status: answered
priority: P1
owner:
created: 2026-11-28
updated: 2026-12-02
sources:
  - docs/spec/functional-spec.md
related:
  - "[[functional-spec]]"
  - "[[server-route-to-the-internet]]"
  - "[[model-provider-keys-the-live-test-and-what-leaves-the-server]]"
  - "[[interviews]]"
  - "[[which-model-reads-answers-into-facts-and-what-it-is-sent]]"
tags:
  - spec-register
  - q3
---
## Question

Which AI models does a self-hosted install use, and where do they run?

## Why it matters

Q3 in the functional spec's open-question register (document revision 97, exported 2026-11-28). The spec marks it as blocking the implementation plan.

## Answer

Decided 2026-11-26: the customer's own key for a hosted model at first, behind a layer that lets a local model be swapped in later

Source: [docs/spec/functional-spec.md](../../docs/spec/functional-spec.md), section "Open questions". See [[functional-spec]].
