---
title: "What are a unit's confirmed limits, what is their first list, and where do defaults come from?"
type: question
project: observatory
status: open
priority: P1
owner: Q
created: 2026-12-02
updated: 2026-12-02
sources:
  - docs/spec/functional-spec.md
  - docs/proposals/onboarding/src/setup.js
related:
  - "[[interviews]]"
  - "[[interview-question-sets-draft]]"
  - "[[fact-states-and-who-confirms-what]]"
  - "[[spec-q18-unit-lead-approve-any-write]]"
  - "[[spec-q30-unit-lead-see-ai-cost]]"
  - "[[keys-and-sign-in]]"
  - "[[checklist-records-and-sample-unit]]"
  - "[[how-the-first-process-is-suggested]]"
tags:
  - limits
  - interviews
  - phase-4
---

## Question

1. Which limits make up "confirmed limits", so that a unit without them "cannot act"?
2. In which currency are money limits, and what if the company uses several?
3. Where do the values come from when the lead proposes none: a default of Observatory, or nothing until the org admin types one?
4. While nothing acts in phase 4, is `may_act(unit)` and its tests enough to meet "A unit with no confirmed limits cannot act"?

## Why it matters

### What is decided and shown

- "Only an org admin confirms limits and autonomy. A unit with no confirmed limits cannot act." (Rules, Decided.)
- S7: "Per unit: the most autonomy allowed (suggest only, act with approval, act and report) and ceilings for money moved per run and per day, emails per day and AI spend per day." Feature C3: "Limits per unit: money per run and per day, emails per day, AI spend per day."
- The five additions: a fourth level, "Act unless stopped", "under a ceiling the org admin sets per unit"; a hold window ([[spec-q18-unit-lead-approve-any-write]] and Q34 are related).
- The prototype's step 9 shows four: "Most it may do alone", "Money per run", "Money per day", and "AI spend per day" with "Observatory's default for a unit this size". Its amounts are sample data.

### 1. The first list

| Limit | In the spec | In the prototype's step 9 |
| --- | --- | --- |
| Most it may do alone (suggest only, act with approval, act unless stopped, act and report) | Yes | Yes |
| Money per run | Yes | Yes |
| Money per day | Yes | Yes |
| Emails per day | Yes | No |
| AI spend per day | Yes | Yes |
| The ceiling for "Act unless stopped" with money | Yes (five additions) | No |

| Option | Cost or risk |
| --- | --- |
| A. All six | As the spec. Step 9 grows; some limits mean little before any process exists |
| B. The prototype's four, and the other two as "not set" that block only what they govern | Short step 9. "Cannot act" then means "cannot act at all" until the four are set, and "cannot send email" until the fifth is |
| C. Only "Most it may do alone"; money and spend are set with the first process | The shortest. A unit could reach a process with no money ceiling |

### 2. Currency

The company set's draft asks for one currency ([[interview-question-sets-draft]], C2). A limit stores an amount and its currency's code. A company that pays in several currencies needs either one currency for limits, or conversion, which needs rates from outside.

### 3. Defaults

The constraint "No invented facts" forbids a number with no source. A default such as "AI spend per day for a unit this size" needs a basis: a price, a size of unit, a typical volume. None exists.

| Option | Cost or risk |
| --- | --- |
| A. No defaults: an empty limit blocks step 9 until the org admin types it | Nothing invented. One more thing to type |
| B. Defaults that Q sets, stated as Q's in the release notes | A shorter step. The numbers need a basis Q is willing to stand behind |
| C. "Suggest only" as the level, with money limits at zero | Safe and true: nothing can move money until a person raises it |

### 4. The reading of "cannot act"

Nothing acts in phase 4: no playbook, no run. The plan proposes one function, `may_act(unit)`, false until the unit has confirmed limits, with tests, and a rule for every later phase that acts to call it. As phase 3 read "a locked vault stops all runs" ([[keys-and-sign-in]], fact 8).

### Claude's recommendation

1: B. 2: one currency for limits, asked in the company set. 3: C for the level and money, A for AI spend. 4: yes, confirmed by Q in P0.7. These are Claude's; Q decides.

### What it blocks

E3, E5 and H1 of [[interviews]]; the unit set's question U8 in [[interview-question-sets-draft]].

## Answer

Not answered.
