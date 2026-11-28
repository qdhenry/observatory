---
title: "Does the spec keep the Desk slide-out (F2) now that the Desk works on the page?"
type: question
project: observatory
status: answered
priority: P3
owner: Q
created: 2026-11-28
updated: 2026-11-28
sources:
  - docs/spec/functional-spec.md
related:
  - "[[unified-app-five-ideas-and-desk]]"
  - "[[functional-spec]]"
  - "[[five-additions-accepted]]"
tags:
  - spec
  - desk
---

## Question

The spec lists F2, "Work a Desk item", as a slide-out flow opened from the Desk. The redesigned Desk (screen 5) answers each decision on the page and has no slide-out. Should the spec remove F2, or keep it for a case the redesigned Desk does not cover?

## Why it matters

The prototype and the spec disagree. The unified app no longer has the F2 slide-out since [[unified-app-five-ideas-and-desk]]. The spec counts 12 slide-out flows, and its S5 entry is titled "Desk and F2". A build that follows the spec would build a panel the design no longer shows.

## Answer

Q decided on 2026-11-28: drop F2. The spec (revision 117) no longer lists F2. Its flow table has 11 slide-out flows, the S5 heading is "S5 · Desk", and the rows that named F2 now name S5.

