---
title: "The five-person test of the question sets: what reads the answers, what is counted, and which number changes the plan?"
type: question
project: observatory
status: open
priority: P1
owner: Q
created: 2026-12-02
updated: 2026-12-02
sources:
  - wiki/plans/onboarding-flow.md
  - docs/spec/functional-spec.md
related:
  - "[[interviews]]"
  - "[[interview-question-sets-draft]]"
  - "[[onboarding-flow]]"
  - "[[which-model-reads-answers-into-facts-and-what-it-is-sent]]"
  - "[[question-sets-fixed-or-editable]]"
tags:
  - interviews
  - research
  - phase-4
---

## Question

The onboarding plan says: "Measure before building 4.2: run the question sets with 5 people from outside the project and count the facts each person had to change. That number decides how much checking the screen needs."

1. What reads the answers in the test, before step 4.2 exists?
2. What do the five people answer about: their own workplace, or a made-up brief?
3. What exactly is counted?
4. Which number changes what, decided before the test?

## Why it matters

The test is the one measurement in the plan before the reading is built. It decides the depth of the confirm panel (D3 of [[interviews]]), and can send the questions back for rewriting before C1 is built. If its rule is set after the counts are seen, any count can be read as a pass.

### 1. What reads the answers

| Option | Cost or risk |
| --- | --- |
| A. The test kit of step M1 sends each answer to a hosted model with the draft instruction | Measures the real thing: questions and model together. The test persons' answers leave Q's machine, so the persons must be told, and say nothing confidential. Costs a little at the provider |
| B. The same, with a model on Q's own machine | Nothing leaves. Measures a local model, which may read worse than a hosted one; tells Q how a self-hosted company would fare |
| C. A person plays the model: the moderator writes the facts by hand | Measures the questions only. Cheap, no data leaves. Says nothing about how much checking a model's reading needs, which is what the number is for |
| D. Build 4.1 and a small 4.2 first, and test in the product | The most real. Builds the very step the test was to come before |

### 2. What they answer about

| Option | Cost or risk |
| --- | --- |
| A. Their own workplace, in general terms, with no confidential detail | Real answers, real difficulty. Risk of a secret said by accident; the protocol's rules handle it |
| B. A made-up brief of a company, the same for all five | Nothing real is said. People invent rather than recall, which reads differently and tests the questions less |
| C. A for the company set, B for the unit set | A mix. Harder to compare |

### 3. What is counted

The protocol in [[interview-question-sets-draft]]: for each person and set, facts proposed (P), kept (K), changed (C), left out (L) and added (M); the changed share (C + L + M) ÷ (P + M); questions not understood; own words used; minutes per set. Five people give a direction, not a statistic: the plan reads the median and each person's number, and names no confidence.

### 4. Which number changes what

Claude's proposal, for Q to change before the test:

| Median changed share | The confirm panel (D3) | Other change |
| --- | --- | --- |
| Under 10% | One list and "That is right", as the prototype | None |
| 10% to 30% | Each fact shows the words it came from beside it, and must be looked at: "That is right" is pressed for each group of facts | The questions with the most changes are reworded |
| Over 30% | Do not build C1 yet | Rewrite the worst questions and the instruction, and run the test again with five new people |

Also: a set that takes any person more than 30 minutes loses questions before screens are added (the onboarding plan's risk). A question that two of five did not understand is rewritten. A question where four of five used their own words gets new offered answers.

### Claude's recommendation

1: A, with the persons told before they start, or B if Q wants nothing to leave even in a test. 2: A. 3: as the protocol. 4: as the table. These are Claude's; Q decides.

### What it blocks

M1, M2 and M3 of [[interviews]], and through M3 the steps A3, C1 and D3.

### The counts

Not run. The counts go here, with no answer, name or amount of a real company.

## Answer

Not answered.
