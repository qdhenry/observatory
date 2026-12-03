---
title: "How does the setup checklist suggest the first process: by rules or by a model, in which order of its three factors, and what do its buttons do?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-12-03
updated: 2026-12-03
sources:
  - docs/spec/functional-spec.md
  - docs/proposals/onboarding/src/checklist.body.html
  - wiki/decisions/setup-and-onboarding-decisions.md
  - wiki/docs/interview-question-sets-draft.md
  - app/wording.test.ts
related:
  - "[[checklist-records-and-sample-unit]]"
  - "[[setup-checklist-and-its-first-list-of-items]]"
  - "[[what-the-records-check-compares-against-in-the-first-release]]"
  - "[[which-model-reads-answers-into-facts-and-what-it-is-sent]]"
  - "[[confirmed-limits-and-their-first-list]]"
  - "[[interview-question-sets-draft]]"
  - "[[setup-and-onboarding-decisions]]"
  - "[[first-release-test-process]]"
tags:
  - setup-checklist
  - first-process
  - phase-5
---

## Question

Step 5.1: "Setup checklist with the suggested first process." Its check: "The suggestion names its reasons, and each reason cites a fact."

1. Is the first process ranked by fixed rules, or by a model? If by a model, what is it sent?
2. In which order do the three decided factors count: hours, how written-down the work is, and whether its data is connected?
3. Which work may never be suggested?
4. What do the suggestion's buttons do, when watching (S15) and describing a process (S2) are not built?

## Why it matters

### What is decided

- The smaller point that Q reviewed on 2026-11-28: "The first process suggested: ranked by hours, by how written-down the work is, and by whether its data is connected. The same factors as the work map's ranking."
- Decision 3: setup ends when "Observatory suggests which process to take first".
- The prototype shows the kind of work and its unit, three reasons ("The most time: about N hours a week, said by …"; "Its data is connected: …, read only"; "The approval policy and the procedure already cover most decisions"), "Next after it", and two buttons: "Start by watching what your team does" and "Describe it in words instead". Its names and numbers are sample data.

### What exists

Before playbooks exist, "a process" can only be a kind of work that a unit does: a confirmed `work` fact of phase 4 ([[interview-question-sets-draft]], questions U1, U2, U5 and U6). The factor "connected" needs a data connection, and none exists unless step 10 is built ([[what-the-records-check-compares-against-in-the-first-release]]). Until one is, the factor is false for every kind of work, and the ranking rests on the other two.

### 1. Rules or a model

| Option | Cost or risk |
| --- | --- |
| A. Fixed rules in code and a file in the repository | Each reason is a fact by construction. Testable, explainable and free. Cannot weigh things the facts do not say |
| B. A model ranks the work and writes the reasons; the server keeps only reasons that name a fact by its id | Can weigh free text. Sends facts of every unit's work to the provider, costs money, and gives a different answer on another day. Each reason must still be checked against the facts |
| C. Rules rank; a model only words the reasons | Plainer sentences. Still sends facts out, for wording that `app/wording.ts` can give |

The intent's "Every run is explainable" and "Self-hosted" bear on this by their reasons. A ranking that a leader cannot follow, or that sends the company's work list out of the network, weakens both.

### 2. The order of the factors

| Option | Effect |
| --- | --- |
| Hours first, the other two to break ties | The work with the most time comes first, even if its data cannot be read, so watching cannot start on it |
| Connected first, then hours, then written-down | The first process is one Observatory can watch. With nothing connected, the same as hours first |
| A score with weights | Every factor counts at once. Weights are numbers nobody has measured, and are harder to explain in one line |

### 3. What is never suggested

The plan proposes: the sample unit's work; work of a unit with no confirmed limits, since it cannot act ([[confirmed-limits-and-their-first-list]]); and work that a `left_out` or `never` fact covers. Q may add more, such as work that handles people's records.

### 4. The buttons

The wording rules in `app/wording.test.ts` forbid a promise of what is not built.

| Option | Cost or risk |
| --- | --- |
| No button; one line saying that starting a process comes with a later version | True. The suggestion is advice only until then |
| "Choose this one", which records the choice for the phase that brings watching | That phase starts from the company's choice. One more record, and a choice made before its consequences can be shown |
| The prototype's two buttons, leading to pages that say they come later | Shows the path. Two pages that exist only to say that something does not |

### Claude's recommendation

1: A. 2: connected first, then hours, then written-down. 3: as proposed. 4: no button. These are Claude's; Q decides.

### What it blocks

D2 and D4 of [[checklist-records-and-sample-unit]].

## Answer

Not answered.
