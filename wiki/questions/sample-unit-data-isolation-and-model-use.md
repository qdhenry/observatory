---
title: "The sample unit: what does it hold while no Desk of runs, receipts or rehearsal exists, is it there by default, is what people do in it audited, and may it call a model?"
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
  - docs/proposals/onboarding/src/setup.body.html
  - docs/proposals/onboarding/src/setup.js
  - docs/prototype/App.dc.html
  - crates/observatory-server/migrations/0002_audit_log.sql
related:
  - "[[checklist-records-and-sample-unit]]"
  - "[[first-release-test-process]]"
  - "[[removing-a-person-named-in-the-audit-log]]"
  - "[[when-old-audit-events-are-removed]]"
  - "[[which-model-reads-answers-into-facts-and-what-it-is-sent]]"
  - "[[unit-home-and-the-first-screens-beyond-setup]]"
  - "[[the-desk-for-setup-questions-and-its-place-in-the-app]]"
  - "[[first-kind-of-data-connection]]"
  - "[[setup-and-onboarding-decisions]]"
tags:
  - sample-unit
  - data-model
  - phase-5
---

## Question

Step 5.3: "Sample unit: seeded, marked, kept apart, removable." Its check: "It cannot reach a data connection or go live."

1. What does the sample unit hold in the first release, when the screens it is meant to show (a Desk of runs, receipts, a rehearsal) do not exist?
2. Is it there from the claim, as the prototype shows, or added by an org admin's press? Can it be added again after it is removed?
3. What is it about? The prototype's vendor invoices in Accounts Payable are illustration only.
4. Are acts inside the sample unit written to the audit log, which keeps them for years after the unit is removed?
5. May anything in the sample unit call a model provider?
6. Is phase 5 the right time for it at all?

## Why it matters

### What is decided

- O11: "A marked sample unit that never mixes with real records, cannot go live, and is removed in one step."
- Rule: "The sample unit never reaches a real system and cannot go live." "The Unit record gains a sample flag."
- O-Q3: a lead's unit home has "a link to the sample unit". The failure case "No system can be connected yet": "Explore the sample unit until a system is ready."
- The checklist: "A filled-in Accounts Payable with sample vendor invoices: a Desk, receipts and a rehearsal to try. It is marked Sample everywhere, it never mixes with your records, and it cannot go live." Step 8, "While you wait": "The sample unit shows a Desk, receipts and a rehearsal with sample vendor invoices."
- The onboarding plan's risk table: "The first process cannot be watched for 30 days: the sample unit shows the Desk and receipts meanwhile."
- J13 is P1.

### What exists

No playbook, run, Desk, receipt or rehearsal exists, and phase 5 builds none of them. What exists by the end of phase 5, if phases 3 and 4 are built: a unit, its interview and facts, its limits, a small unit home, and the Desk's setup questions. The prototype's unified app opens the sample from the checklist on its ordinary unit screens. A search of the copy found the sentence "It is marked Sample everywhere" and no mark on those screens.

### 1. What it holds now

| Option | Cost or risk |
| --- | --- |
| A. What exists: a sample unit with its answered interview and facts, its limits, and a sample question on the Desk. A file in the repository that each later phase adds to | Honest and useful for setup: it shows what an interview gives. Thin: not the Desk, receipts and rehearsal the words promise, so the checklist's words must change |
| B. Build the frame (mark, isolation, removal, refusals) and seed nothing until the Desk of runs exists | The safety rules are in place before the data. Nothing to open, so no link to show |
| C. Move 5.3 to the phase that builds the Desk of runs and receipts | The sample unit arrives with what it is for. Check 5.3 waits, and the failure case "explore the sample unit" has nothing to point to |

### 2. By default or on a press

| Option | Cost or risk |
| --- | --- |
| Seeded at the claim, as the prototype shows ("Remove it") | A company sees it at once. The seeding is an act of the claim's transaction, by the person who claims |
| Seeded on an org admin's press, from the checklist | A choice, and nothing the company did not ask for. One more press |
| Either, and it can be added again after removal | Lets a company look again. Each seeding and removal is an event kept for years |

### 3. What it is about

Its subject must not be read as the process the first release is tested with, which is still open ([[first-release-test-process]]). Its names must be plainly invented, such as names at `example.com`, so that nobody mistakes them for real people or vendors. The intent's "No invented facts" allows sample data only when it is marked.

### 4. The audit log

Acts in the sample unit change only sample rows, which are removed in one step. The audit log keeps every event for years and holds no free text. A person named in an event can never be deleted ([[removing-a-person-named-in-the-audit-log]]), so the plan keeps the sample's people as names inside sample rows, never as `person` rows.

| Option | Cost or risk |
| --- | --- |
| Record the seeding and the removal only | The log keeps what changed the install. Acts on sample rows leave no trace |
| Record every act, with a mark that it was in the sample unit | Everything is logged, as the intent's words say. Years of events about rows that no longer exist |

### 5. A model

| Option | Cost or risk |
| --- | --- |
| Never: every fact, finding and answer of the sample is written in the seed file | Free, the same everywhere, and nothing leaves the network. A person cannot try an interview of their own in it |
| With the company's model key, for a person who tries an interview in the sample | Lets a person feel the real thing. Costs the company money, and sends what the person types, which may be real, to the provider ([[which-model-reads-answers-into-facts-and-what-it-is-sent]]) |

### What the code implies

- The audit rule `audit_event_server_acts_by_command`: seeding inside the claim's request is an act of the person who claims. Seeding by the server alone, with no request, would have to be a command on the server.
- A schema test can make every later table that names a unit say how it treats a sample unit, so that "cannot reach a data connection or go live" holds in phases that do not exist yet. The plan proposes it.

### Claude's recommendation

1: A, with the checklist's words changed to what the sample holds. 2: seeded on an org admin's press, and allowed again after removal. 3: a subject Q names, with names at `example.com`. 4: the seeding and the removal only. 5: never. 6: in phase 5, because the isolation rules are cheapest before other tables name units. These are Claude's; Q decides.

### What it blocks

E1 to E4 and I1 of [[checklist-records-and-sample-unit]].

## Answer

Not answered.
