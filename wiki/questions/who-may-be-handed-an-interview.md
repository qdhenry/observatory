---
title: "Who may be handed an interview, and who may read an interview's answers?"
type: question
project: observatory
status: open
priority: P1
owner: Q
created: 2026-12-02
updated: 2026-12-02
sources:
  - docs/spec/functional-spec.md
  - docs/proposals/onboarding/src/setup.body.html
  - docs/proposals/onboarding/src/setup.js
related:
  - "[[interviews]]"
  - "[[how-an-invite-link-reaches-a-person]]"
  - "[[keys-and-sign-in]]"
  - "[[a-person-acting-in-no-role]]"
  - "[[reminders-without-a-mail-server]]"
  - "[[fact-states-and-who-confirms-what]]"
  - "[[company-name-before-sign-in]]"
  - "[[checklist-records-and-sample-unit]]"
  - "[[the-desk-for-setup-questions-and-its-place-in-the-app]]"
tags:
  - interviews
  - access
  - phase-4
---

## Question

1. To whom may an interview be handed: only a person who has an account, any person Observatory knows, or anyone with a link?
2. What does the person handed an interview hold: a role, or only this task?
3. Who may read an interview's answers: the org admin, the person who answered, the lead of the unit, the person who handed it on?

## Why it matters

### What is decided and shown

- O1: "The person who installs it becomes the first org admin and can hand any interview to someone else. No new role."
- The intent: "a business owner for the company interview, the unit lead for a unit interview."
- The prototype: "Who should answer the company interview? They get a sign-in link and an item on their Desk. What you have confirmed so far stays." "Sent to …. You can keep answering until they start. Take it back." Its sample choices are three people of the company.
- "Nobody is invited until sign-in works" (Rules).
- Phase 3's invite: a one-time link, which the org admin copies and sends ([[how-an-invite-link-reaches-a-person]]).

### 1. To whom

| Option | Cost or risk |
| --- | --- |
| A. Only a person with an account (single sign-on or local) | Simple and safe. The org admin must invite the person first, then hand it over: two acts |
| B. Any person: one who has no account gets phase 3's invite, made by the hand-off itself, and lands on the interview after making a passkey or signing in | One act for the org admin, as the prototype shows. An invite made for an interview gives an account, which is access to Observatory; it should be marked so |
| C. A link for one interview, with no account | Fastest for a business owner who will never use Observatory again. A link that leaks lets a stranger answer and read the confirmed facts of the company. Against the reason of "A person decides" for access |

### 2. Role or task

"No new role" (O1). The plan proposes that a hand-off is an assignment row: the person may read and answer that interview while it is assigned to them, and nothing else. Their audit events act in no role, which [[a-person-acting-in-no-role]] allows. Once the interview is done, the assignment stays as history and gives nothing more. A person invited only for an interview would then have an account and no role: what they see after the interview is the small "waiting on you" list, empty.

### 3. Who reads answers

Answers can hold personal facts. The spec says nothing on who reads them, except that an org admin may blank a passage, and the checklist (S20) shows answers to the org admin.

| Reader | Proposal, for Q to change |
| --- | --- |
| Any org admin | All answers |
| The person who answered | Their own answers, also after a hand-off on |
| The person an interview is assigned to now | The whole interview, so that they can go on; this is how "What you have confirmed so far stays" reaches them |
| A unit's lead | Their unit's interview, also if someone else answered |
| Anyone else | No answers; facts only where a later page shows them |

### Claude's recommendation

1: B, with the invite marked "for an interview". 2: a task, not a role. 3: as the table. These are Claude's; Q decides.

### What it blocks

B3 and E2 of [[interviews]].

## Answer

Not answered.
