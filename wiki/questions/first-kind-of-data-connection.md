---
title: "If setup's step 10 is built, which kind of system does the first data connection read?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-12-03
updated: 2026-12-03
sources:
  - docs/spec/functional-spec.md
  - docs/proposals/onboarding/src/setup.js
  - wiki/docs/interview-question-sets-draft.md
related:
  - "[[checklist-records-and-sample-unit]]"
  - "[[order-of-phases-4-and-5]]"
  - "[[what-the-records-check-compares-against-in-the-first-release]]"
  - "[[sample-unit-data-isolation-and-model-use]]"
  - "[[server-route-to-the-internet]]"
  - "[[first-release-test-process]]"
  - "[[spec-q01-process-customer-first-release-serve]]"
  - "[[spec-q04-format-skills-plugins]]"
  - "[[interview-question-sets-draft]]"
tags:
  - data-connections
  - setup
  - phase-5
---

## Question

Setup's step 10, "First system", is Decided: "One data connection, read only, chosen from the systems named in the interviews. It uses the six-step Add a connection flow (F4)." No connector exists, and the register's Q1 says "the first connectors are chosen later".

If Q puts step 10 in phase 5, or in a phase of its own ([[order-of-phases-4-and-5]]), which kind of system does the first data connection read?

## Why it matters

### What is decided

- Q1, decided on 2026-11-26: "Stay generic for now. The plan names no customer systems, and the first connectors are chosen later" ([[spec-q01-process-customer-first-release-serve]]).
- Q4, decided on 2026-11-26: "Open formats, Agent Skills for skills and the Model Context Protocol for plugins, so existing ones can be reused" ([[spec-q04-format-skills-plugins]]). The spec calls a plugin "a system it can reach or a UI card".
- F4's six steps: kind; details and sign-in; a live test with checks, a fix and a note for IT; what agents may see, field by field, with sensitive fields hidden by default; units, rows per read and write approval; a trial read. "Sign-in details go to the organisation's secrets vault … Nothing is shared by default."
- G3 and G4 are P0.

### What the kind decides

- How much step S2 of [[checklist-records-and-sample-unit]] costs: the plan sizes it at 4 to 8 days.
- Which facts the records check can test ([[what-the-records-check-compares-against-in-the-first-release]]).
- Which outside call the server makes, and over which route ([[server-route-to-the-internet]]).
- Which test double the gate needs, and what Q must bring for a proof by hand: an account at that kind of system with data that belongs to no real company.

| Option | What it can check | Cost or risk |
| --- | --- | --- |
| A. A read-only SQL database (PostgreSQL first), which many companies' own systems sit on | Counts and lists of whatever tables the org admin names | One adapter covers many systems. The org admin must name tables and fields, which a non-technical person cannot. Reads straight from a system's database, past its own rules |
| B. A Model Context Protocol server, the decided format for plugins | Whatever its tools expose | Reuses existing servers, as Q4 wants. What a tool returns is free in shape, so the records check needs rules per server. A third party's code decides what is read |
| C. One named accounting or business system's own interface | `volume` and `approval` for that system | The closest to the prototype's example. Names a vendor, against Q1's "stay generic", and helps only the companies that use it |
| D. A spreadsheet or export file, read again on each check | What the file holds | Simple and universal. Not a live connection, and the file is company data kept on the server |
| E. The mailbox where work arrives | `volume` and `arrival` | Most work arrives by email. Reading a mailbox touches people's mail, which the rule "Nothing is counted per person" bears on |

The prototype's systems (an accounting system, a support system, an orders database, a mailbox) are sample data.

### Claude's recommendation

No kind is recommended before Q names the process the first release is tested with ([[first-release-test-process]]): the first connection should read the system that process lives in. If a kind must be chosen first, B, because it follows a decision Q already made (Q4) and names no vendor. This is Claude's; Q decides.

### What it blocks

S1 to S5 of [[checklist-records-and-sample-unit]], if step 10 is in phase 5, and C1's real source if the records check needs a connection.

## Answer

Not answered.
