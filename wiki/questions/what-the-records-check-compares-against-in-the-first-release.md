---
title: "What does the records check compare facts against in the first release, when does it run, and may it name a person?"
type: question
project: observatory
status: open
priority: P1
owner: Q
created: 2026-12-03
updated: 2026-12-03
sources:
  - docs/spec/functional-spec.md
  - docs/proposals/onboarding/src/setup.js
  - docs/proposals/onboarding/src/checklist.body.html
  - wiki/docs/interview-question-sets-draft.md
  - crates/observatory-server/migrations/0002_audit_log.sql
related:
  - "[[checklist-records-and-sample-unit]]"
  - "[[first-kind-of-data-connection]]"
  - "[[order-of-phases-4-and-5]]"
  - "[[directory-import-source-and-scope]]"
  - "[[fact-states-and-who-confirms-what]]"
  - "[[the-desk-for-setup-questions-and-its-place-in-the-app]]"
  - "[[interview-question-sets-draft]]"
  - "[[server-route-to-the-internet]]"
  - "[[setup-and-onboarding-decisions]]"
  - "[[functional-spec]]"
  - "[[how-the-first-process-is-suggested]]"
tags:
  - records-check
  - data-connections
  - phase-5
---

## Question

Step 5.2 of the onboarding plan: "Records check: compare facts with connected records, raise Desk questions." Its check: "A disagreement reaches the person who gave the answer."

1. In the first release, what does the records check compare facts against: nothing yet, the directory, a first data connection, or a file the org admin uploads?
2. When does a check run: on an org admin's press, when a source is added, or on a schedule?
3. How far apart may a fact and the records be before they disagree? For example, "about 250 a month" said in an interview against 247 counted.
4. May a finding name one person's own acts, such as "this person approved 6 bills over the limit"?

## Why it matters

### What is decided

- O6: "Each fact is a claim marked 'said in interview'. When records disagree, Observatory asks a person. Measured numbers replace the estimates."
- Rule: "A records check that disagrees with an answer becomes a question on the Desk of the person who gave the answer." Rule: "Each confirmed fact shows its source: the answer, the document, the directory or the records."
- Service "Records check": "Compare facts with connected records and raise questions on the Desk."
- Service "Record reading": "Read the history of records in connected systems, read only … Keep nothing per person." Watching: "It reads records, not people. Nothing is counted per person."
- Step 10, Decided: "One data connection, read only, chosen from the systems named in the interviews." Failure case: "No system can be connected yet: Setup cannot finish. Explore the sample unit until a system is ready."
- Q1 of the register: "The plan names no customer systems, and the first connectors are chosen later."

### What exists

No data connection, no connected record and no connector exists in the code. No phase plans one: step 10 is in no phase ([[order-of-phases-4-and-5]]). The only source of records that any plan builds is phase 3's directory import (step D5 of [[keys-and-sign-in]]), and that is not planned until Q answers [[directory-import-source-and-scope]].

The prototype's three sample rows show what a check needs to read: a count of bills in 30 days (a `volume` fact), the approvals above an amount (an `approval` fact), and hours of work that only watching can measure (a `work` fact). Only the first two can be checked against records, and only with an accounting system connected. The draft question sets map the records check to the facts of C1 (people), C5, U2 and U3 ([[interview-question-sets-draft]]).

### 1. What it compares against

| Option | What it can check | Cost or risk |
| --- | --- | --- |
| A. Nothing yet. The rules and the Desk questions are built and tested against a faked source | Nothing in a real install. Every fact shows "Not checked yet: no records are connected" | Phase 5 is about 1 day smaller. Check 5.2 is met in tests only. J11 is P1, so that may be acceptable |
| B. The directory, through phase 3's D5 | `headcount`, `unit` (a team of that name), `lead` (the team's manager), `person` (who is in a team) | A real check in any install with a directory. It says nothing about work, volumes or approvals. It needs D5 built, and the directory to hold teams and managers. Claude's recommendation on [[directory-import-source-and-scope]] is an uploaded staff list for the first release: then this source is a file that the org admin gave, which checks the interview against the org admin's own list, not against a live system |
| C. A first data connection (step 10, group S of the plan) | What that kind of system holds: for an accounting system, `volume` and `approval` | 13.5 to 17.5 days more, and a first kind of system ([[first-kind-of-data-connection]]). Setup can then finish in this phase |
| D. A file the org admin uploads, such as an export from a system | What the file holds | Not a connection, so it stretches the spec's words. The file is company data kept on the server, with its own questions of keeping and blanking |

### 2. When it runs

| Option | Cost or risk |
| --- | --- |
| On an org admin's press ("Check against the records"), and once when a source is added, which is also a press | Fits the audit log's rule that the server acts only on a request or a command. Nothing is checked again until someone presses |
| On a schedule, such as every night | Findings stay fresh. Needs a scheduler and a migration of the rule `audit_event_server_acts_by_command`, and a source is read with nobody watching |

### 3. How far apart

A fact is often said as an estimate ("about", "most weeks"). A rule compares the fact's structured value with the records within a tolerance.

| Option | Cost or risk |
| --- | --- |
| One tolerance for every number, such as a fifth either way | Simple to read and to explain. Too loose for small numbers and too tight for large ones |
| A tolerance per fact kind, written in the rules file in the repository | Each kind is judged as it should be. More for Q to set, and each one is a number that nobody has measured |
| No tolerance: show both and let the person judge, raising a question only when they differ at all | Nothing to set. Almost every estimate becomes a question, which is noise on the Desk |

### 4. Naming a person

The prototype's row "NetSuite shows Maya Chen approved 6 bills over $10,000 last month" (sample data) counts one person's acts. A check of "unit leads approve up to $10,000" needs that kind of count. The decided rule of watching says "Nothing is counted per person", and the reason given is that it reads records, not people.

| Option | Cost or risk |
| --- | --- |
| Never: a finding says "6 bills over $10,000 were approved by one person" or "by people in the unit", without a name | Keeps the rule's reason. The person asked may not know whom it means |
| Only to the person whose acts they are, and to an org admin | The person who said it can check it. A count of one person's acts is still kept |
| As the prototype shows | The clearest. Against the reason of the rule of watching |

### What the code implies

- An audit event holds no free text. So the event of a check holds ids and counts, never a fact's value or a record's value.
- A source outside the server is an outgoing call through phase 3's step A2, with its credentials in the vault ([[server-route-to-the-internet]]).
- What a finding does to a fact depends on [[fact-states-and-who-confirms-what]]: with one field of five values, a fact marked "measured" no longer shows that a person confirmed it.

### Claude's recommendation

1: B where a directory exists, and A otherwise, with the source behind one trait so that step 10's connection plugs in later. C only if Q puts step 10 in phase 5. 2: on a press. 3: a tolerance per fact kind, in the rules file, set by Q. 4: never by name. These are Claude's; Q decides.

### What it blocks

C1 to C5, D2 and I1 of [[checklist-records-and-sample-unit]].

## Answer

Not answered.
