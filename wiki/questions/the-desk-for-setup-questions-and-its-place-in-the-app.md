---
title: "What is the smallest Desk that setup's questions need, where does it sit in the app, and who gets a question when its person is gone?"
type: question
project: observatory
status: open
priority: P1
owner: Q
created: 2026-12-03
updated: 2026-12-03
sources:
  - docs/spec/functional-spec.md
  - docs/prototype/Desk.dc.html
  - docs/proposals/onboarding/src/checklist.body.html
  - app/App.tsx
related:
  - "[[checklist-records-and-sample-unit]]"
  - "[[unit-home-and-the-first-screens-beyond-setup]]"
  - "[[reminders-without-a-mail-server]]"
  - "[[what-the-records-check-compares-against-in-the-first-release]]"
  - "[[who-may-be-handed-an-interview]]"
  - "[[fact-states-and-who-confirms-what]]"
  - "[[interviews]]"
  - "[[functional-spec]]"
  - "[[app]]"
  - "[[sample-unit-data-isolation-and-model-use]]"
  - "[[order-of-phases-4-and-5]]"
tags:
  - desk
  - app
  - phase-5
---

## Question

The rule: "A records check that disagrees with an answer becomes a question on the Desk of the person who gave the answer." The Desk (S5) does not exist in `app/`.

1. What is the smallest Desk that meets step 5.2: questions raised to a person, answered, closed? Or does the question go somewhere else?
2. Is it one list with phase 4's "waiting on you" list, or a second place?
3. What may a person answer, and what does each answer do to the fact?
4. Who gets a question when the person who gave the answer cannot sign in any more?

## Why it matters

### What is decided

- S5: "Lists everything waiting on a person in the unit: approvals, questions, shadow disagreements and cases no rule matched." The redesigned Desk groups alike cases, answers with a reach, holds "act unless stopped" and spot checks.
- The record "Desk item": "A run waiting on a person", with kind, for whom, age, reasons, checks, evidence, answer.
- The smaller point that Q reviewed: "A records check that disagrees becomes a question on the Desk of the person who gave the answer. They know why they said it."
- The checklist's sample row: "Asked you on the Desk." The checklist: "invites and reminders are links on the Desk."
- On a phone, the Desk and receipts work (Q13, decided on 2026-11-27).

### What exists and what is proposed

- No Desk, no navigation and no unit switcher in `app/`. A question from the records check has no run, so it is not a Desk item by the spec's own words.
- Phase 4 proposes a short "waiting on you" list on the page a person lands on: interviews assigned to them and reminders ([[unit-home-and-the-first-screens-beyond-setup]], [[reminders-without-a-mail-server]]). Q has not answered.

### 1. The smallest Desk

| Option | Cost or risk |
| --- | --- |
| A. One table of items, whose first kind is a records question; a page "Desk" with the person's open items and the question's card in a slide-out; an org admin sees and can close every open item. No grouping, no reach, no count in a bar | Meets check 5.2. It is the seed of S5, grown by the phase that brings runs. About 6 days. A Desk item may then be a question with no run, which changes a record's words in the spec |
| B. Questions only on the setup checklist | Smaller. Only an org admin sees the checklist, so a lead who gave the answer is never reached, and check 5.2 fails |
| C. Questions on the lead's unit home and the org admin's checklist, with no Desk page | No new page. Two places for one kind of thing, and a phone user has no page made for them |
| D. Wait for the full Desk of a later phase | The records check raises nothing until then |

### 2. One list or two

| Option | Cost or risk |
| --- | --- |
| Phase 4's "waiting on you" lines become kinds of Desk item: an interview assigned, a reminder | One list for a person. Phase 4's B4 then writes rows of the Desk's table, so the Desk's table must exist before phase 4's B4, or B4 is changed in phase 5 |
| Two lists: phase 4's list for interviews, the Desk for questions | Each phase finishes alone. A person has two places to look |

### 3. The answers

| Answer | What it does |
| --- | --- |
| "The records are right" | The fact is replaced by a measured fact, and the old one stays in history |
| "My answer is right" | The fact stays, marked as kept by that person against the records, with an optional reason |
| "Neither. The right value is …" | A new confirmed fact, said by that person |

None changes a setting by itself. A fact that a unit, a lead or a limit came from goes on the org admin's list for step 7 or 9. A typed reason is company text: it is kept apart from the item, never written to a log or an audit event, and Q decides whether it can be blanked like an answer's passage.

### 4. When the person is gone

"The person who gave the answer" is whoever typed it, not whoever holds the interview after a hand-off ([[who-may-be-handed-an-interview]]). That person's account may have ended (phase 3's end dates) or they may have left.

| Option | Cost or risk |
| --- | --- |
| To an org admin | Nothing waits for ever. The org admin may not know why it was said |
| To the lead of the fact's unit, else an org admin | Closer to the work. A lead may then answer for a person of another rank |
| It waits, and an org admin can close it | No guess. Setup's list of what waits grows |

### Claude's recommendation

1: A. 2: one list, with phase 4's lines as kinds of item if phase 4 has not been built yet, and two lists joined in phase 5 if it has. 3: as the table, with the reason blankable. 4: to an org admin. These are Claude's; Q decides. Point 1 changes the words of a Decided record in the spec.

### What it blocks

B1, B2, B3, C4, C5 and E4 of [[checklist-records-and-sample-unit]].

## Answer

Not answered.
