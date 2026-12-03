---
title: "Are the interview question sets fixed in the product, editable by the org admin, or both, and are the offered answers fixed or written by the model?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-12-02
updated: 2026-12-02
sources:
  - docs/spec/functional-spec.md
  - docs/proposals/onboarding/src/setup.js
  - app/api/setup-code-reading.json
  - app/wording.test.ts
related:
  - "[[interviews]]"
  - "[[interview-question-sets-draft]]"
  - "[[five-person-test-what-is-measured-and-what-changes-the-plan]]"
  - "[[fact-states-and-who-confirms-what]]"
tags:
  - interviews
  - phase-4
---

## Question

1. Are the company and unit question sets fixed in the product, editable by the org admin, or a fixed core with questions an org admin adds?
2. Are a question's up to four offered answers fixed in the set, or written by the model for each company?
3. Where do the sets live: a file in the repository, released with the product?

## Why it matters

### What is decided and shown

- "Each question offers up to four answers to pick from, and a field for their own words."
- J6: "Interview: ask, follow up, offer up to four answers, show what was understood, confirm."
- The prototype's offered answers are written per question, as samples; its follow-ups are written too, with the condition that triggers them.
- The spec says nothing on who writes or changes the questions.

### What the plan implies

Later steps read facts of fixed kinds: units and leads at step 7, limits at step 9, systems at step 10, and phase 5's checklist and records check. A question an org admin removes leaves those steps without their facts. A question an org admin adds yields facts of no kind any step reads. And every sentence a person reads is held to `app/wording.test.ts`'s rules; a question an org admin types is not.

### 1. Fixed or editable

| Option | Cost or risk |
| --- | --- |
| A. Fixed in the product, versioned with each release | Every step gets its facts. A company cannot ask what matters to it alone |
| B. Editable by the org admin | Fits each company. A removed question starves a later step; an edited one may not be plain |
| C. A fixed core, and questions an org admin adds, whose answers make facts of a kind "note" that no step reads but people see | Both. More to build: an editor for questions |
| D. A now, C later | The first release stays small |

### 2. Offered answers

| Option | Cost or risk |
| --- | --- |
| A. Fixed in the set: common shapes of answer, as the draft has them | Plain, checked words; the same for every company; nothing sent to a model to write them |
| B. Written by the model for each company, from earlier answers | Closer to the company. A model's sentence shown as the product's; it must be checked against the wording rules at run time; each question costs a reading before it is asked |
| C. Fixed, and the model may add one tailored answer as the fourth | A mix. The fourth is still a model's sentence |

### 3. Where they live

A file in the repository, read by the server at start and by the app's tests, as `app/api/setup-code-reading.json` is shared by both sides today. Each change of a question's words changes the set's version, and an interview records the version it was asked from, so an old answer always shows the question as it was asked.

### Claude's recommendation

1: D. 2: A. 3: as said. These are Claude's; Q decides.

### What it blocks

A3 of [[interviews]].

## Answer

Not answered.
