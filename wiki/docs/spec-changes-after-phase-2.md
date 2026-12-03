---
title: "Spec changes after phase 2: pointer to the proposal"
type: doc
project: observatory
category: reference
status: current
owner:
covers:
  - docs/proposals/spec-changes-after-phase-2/README.md
created: 2026-12-02
updated: 2026-12-03
sources:
  - docs/proposals/spec-changes-after-phase-2/README.md
  - docs/spec/functional-spec.md
  - docs/README.md
related:
  - "[[keys-and-sign-in-decisions]]"
  - "[[onboarding-flow]]"
  - "[[the-record]]"
  - "[[functional-spec]]"
  - "[[design-sources]]"
  - "[[install-and-claim]]"
  - "[[phase-2-open-points]]"
  - "[[install-guide]]"
  - "[[keys-and-sign-in]]"
  - "[[interviews]]"
  - "[[checklist-records-and-sample-unit]]"
tags:
  - spec
  - first-release
---

## Purpose

Points to the proposal that lists where phase 2, as built, differs from the functional spec or goes beyond it. It is for Q, who decides what goes into the spec, and for whoever then edits the live spec.

## Content

The maintained file is [docs/proposals/spec-changes-after-phase-2/README.md](../../docs/proposals/spec-changes-after-phase-2/README.md), written on 2026-12-02 in step G2 of [[install-and-claim]]. This page does not copy it. Its status is **proposed**: nothing in it is a requirement until Q accepts it into the spec.

Why a proposal and not an edit: the live spec is on claude.ai, and the file in `docs/spec/` is a dated copy that is refreshed from the live version only ([[design-sources]], [[functional-spec]]). Step G2 of the plan says "Bring the spec in line with what was built". That step could not change the live spec, so it wrote down each change for Q instead.

For each place, the proposal gives the spec's present words, quoted from the copy of revision 123; the proposed words; the wiki page behind them; and whether Q accepted that choice or it is still proposed. It holds eight parts:

1. "The flow": step 1 (the claim ticket; "works until the first account is made, and at most 24 hours"; 30 wrong tries), step 2 (two requests, the passkey rules), and the page after step 2.
2. "Decisions": O4, O18, O19 (the reset) and O20 (the macOS app's notice).
3. "Rules": the address checks, `busy`, and who sees the company's name.
4. Sign-in, sessions and the emergency rule.
5. The audit log: what a record holds, the twelve actions and which are flagged, and what never reaches a log.
6. The intent's constraints: the outside calls of an install, and the platforms.
7. Records and services: four new records, and the containers of an install.
8. The open questions that the spec would have to answer.

Added on 2026-12-03: a section "After phase 3's decisions" at the end of the file. It proposes the changes that Q's decisions of that day make to steps 2, 3 and 5 and to the intent's constraints: SAML leaves the first release, how a person from single sign-on is found, `observatory single-sign-on off`, the company's own vault's access given on the server (which changes the prototype's step 3 form), the kit shown once per kit, and shipped images named with their licences ([[keys-and-sign-in-decisions]]). Nothing of phase 3 is built; those rows change the spec's promise.

What to do with it: Q reads [[phase-2-open-points]] first, reviews the choices pages it lists, and then accepts or rejects each row of the proposal. Accepted rows go into the live spec, the copy is exported again, and `docs/README.md` gets the new date and revision.

Not checked: whether the live spec has changed since revision 123.
