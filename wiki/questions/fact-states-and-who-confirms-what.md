---
title: "What are the states of a fact, and who may confirm which kind of fact?"
type: question
project: observatory
status: open
priority: P1
owner: Q
created: 2026-12-02
updated: 2026-12-03
sources:
  - docs/spec/functional-spec.md
  - docs/proposals/onboarding/src/setup.js
  - docs/proposals/onboarding/src/interview.frag.html
  - crates/observatory-server/migrations/0002_audit_log.sql
related:
  - "[[interviews]]"
  - "[[interview-question-sets-draft]]"
  - "[[setup-and-onboarding-decisions]]"
  - "[[functional-spec]]"
  - "[[spec-q07-roles-fixed-set-organisation-define]]"
  - "[[a-person-acting-in-no-role]]"
  - "[[who-may-be-handed-an-interview]]"
  - "[[confirmed-limits-and-their-first-list]]"
  - "[[how-the-unit-interview-finds-its-unit]]"
  - "[[question-sets-fixed-or-editable]]"
  - "[[checklist-records-and-sample-unit]]"
  - "[[what-the-records-check-compares-against-in-the-first-release]]"
  - "[[the-desk-for-setup-questions-and-its-place-in-the-app]]"
tags:
  - interviews
  - data-model
  - phase-4
---

## Question

1. The spec's record "Fact" has one field "state" with five values: said in interview, confirmed, measured, in question, replaced. Is that one field, or two?
2. Who may confirm which kind of fact: the person who answered, the lead of the unit, or only the org admin?
3. What may a confirmed fact set by itself, if anything?

## Why it matters

### What is decided

- "Every fact from an interview is a draft until a person confirms it. A fact found only in an attached document is flagged, and the person keeps it or leaves it out." (Rules, Decided.)
- "Each fact is a claim marked 'said in interview'. When records disagree, Observatory asks a person. Measured numbers replace the estimates." (O6.)
- "Only an org admin confirms limits and autonomy." "Each is a draft a person confirms." (O5.)
- O-Q4: "A new fact replaces an old one only when a person confirms it. The old one stays in history."
- The prototype: after "That is right", a fact shows "Said in interview by …, answer 3", or "Corrected by …" when the person changed it, or "From [the document]".

### 1. The states

The five values answer two different questions. "Confirmed" says a person agreed. "Said in interview", "measured" and "in question" say what backs the fact. A fact can be both confirmed by a person and still only said in interview: that is the normal state after step 6, and the prototype's line "Each fact is marked as said in the interview until the records confirm it" says so. And the prototype has a state the list lacks: read by the model, waiting for a person.

| Option | Cost or risk |
| --- | --- |
| A. One field, five values, as the spec has it | No way to say "confirmed by a person and not yet measured". Either confirmation hides what backs it, or the other way round |
| B. Two fields. **Confirmation:** draft, confirmed, left out. **Backing:** said in interview, from a document, from the directory, typed by a person, measured, in question. Plus "replaced by" a newer fact | Says both truths. One more field on a Decided record: a change to the spec's words, which the records check of phase 5 also reads |
| C. Five values plus "draft" and "left out" | Still mixes the two; "confirmed" and "measured" would have to be ordered somehow |

### 2. Who confirms which kind

The spec says "a person confirms" for facts in general and "only an org admin" for limits. The prototype has the answerer confirm everything they said, and the org admin confirm units, leads and limits at steps 7 and 9.

| Kind | Who confirms it as a fact | Who turns it into a setting |
| --- | --- | --- |
| Company, words, systems, work, volume, approvals as the company has them | The person answering | No setting in phase 4 |
| A unit, a lead, a person's place in a unit, a second org admin | The person answering, as a claim | Only the org admin, at step 7: it makes a unit, a role grant or a membership, which are access grants |
| A proposed limit | The lead, as a proposal | Only the org admin, at step 9 |
| A fact replaced at a reopening | The person who reopened it | The same as its kind |

The intent's constraint "A person decides. Nothing changes a rule, a skill, a limit or an access grant without a person, and every change is logged" bears on the right column. Its reason is control by a person who may grant access; a person handed the company interview may not be one. So a confirmed fact sets nothing by itself, and an org admin's press makes each setting.

### 3. What a confirmed fact may set

| Option | Cost or risk |
| --- | --- |
| Nothing by itself: every setting needs the org admin's press at step 7 or 9 | The safest. The org admin sees every unit, lead and limit before it exists |
| Facts of the org admin's own answers set things at once | Shorter for a small company. A setting made at a moment the org admin did not mean as a decision |

### What the code implies

- An audit event holds no free text. So an event of a confirmation names the fact's id and its kind as a word, never its value. A fact's value lives in the `fact` table only.
- `person_role` knows `org_admin` alone. A lead's confirmation of their own unit's facts acts in which role? In none, if they act as "the person this interview is assigned to", which [[a-person-acting-in-no-role]] allows; as `unit_lead` once that role exists.

### Claude's recommendation

1: B, two fields and "replaced by". 2: as the table. 3: nothing by itself. These are Claude's; Q decides. Point 1 changes a Decided record's words in the spec.

### What it blocks

Step A2 (the contract and its list of fact kinds), and through it B1, D1, D2, E1 and G1 of [[interviews]].

Noted on 2026-12-03: the draft plan of phase 5, [[checklist-records-and-sample-unit]], writes "measured" or "in question" into what backs a fact when the records check matches or disagrees (its steps C3 and C4). With option A here, one field of five values, a fact marked "measured" no longer shows that a person confirmed it. So C3 and C4 wait for this answer too.

## Answer

Not answered.
