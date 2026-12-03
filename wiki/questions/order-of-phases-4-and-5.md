---
title: "In which order are phases 4 and 5 built, and which phase builds setup's step 10?"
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
  - docs/proposals/onboarding/src/checklist.body.html
related:
  - "[[interviews]]"
  - "[[onboarding-flow]]"
  - "[[reminders-without-a-mail-server]]"
  - "[[unit-home-and-the-first-screens-beyond-setup]]"
  - "[[how-a-server-says-setup-is-finished]]"
  - "[[blanking-a-passage-and-the-copies-outside-the-database]]"
tags:
  - onboarding
  - planning
  - phase-4
  - phase-5
---

## Question

1. Phase 4 builds blanking (4.5) and reopening (4.6). The prototype shows both on the setup checklist, screen 20, which is phase 5's step 5.1. Where are they built?
2. Reminders without mail are weak ([[reminders-without-a-mail-server]]). Should phase 5's optional mail server (5.4) come before or with phase 4's reminders?
3. Setup's step 10, "First system" (one data connection through flow F4), is in no phase of the onboarding plan. Which phase builds it?

## Why it matters

### What the plans and the spec say

- The onboarding plan: phase 4 is interviews (4.1 to 4.7); phase 5 is the checklist, the records check, the sample unit and the mail server (5.1 to 5.4).
- The spec: "Setup ends when the first process can start", which needs "one unit with its people and one data connection". Step 10 uses "the six-step Add a connection flow (F4)". The records check (5.2) compares facts "with connected records". The sample unit (5.3) is linked from the lead's unit home (O-Q3, step 4.7).
- The checklist (S20) shows "What the interviews said, checked against the records", "Reopen the interview", and "Interview answers … Select a passage to blank it out".

### 1. Blanking and reopening

| Option | Cost or risk |
| --- | --- |
| A. Phase 4 builds an "Interview answers" page with blanking and reopening; phase 5's checklist links to it | Each phase finishes its own checks. Two places later, unless the checklist takes the page in |
| B. Move the checklist's skeleton (5.1 without the suggested process) into phase 4 | One place from the start, as the prototype shows. Phase 4 grows by about 3 days |
| C. Move 4.5 and 4.6 into phase 5 | Phase 4 is smaller. Answers would wait a whole phase with no way to blank a passage, while answers can already hold personal facts |

### 2. The mail server

| Option | Cost or risk |
| --- | --- |
| A. As planned: mail in phase 5 | Phase 4's reminders reach only people who open Observatory or whom the org admin tells |
| B. Bring 5.4 into phase 4 | Reminders reach people. A mail server's settings, secrets (to the vault) and an outgoing route, in a phase already large |

### 3. Step 10

| Option | Cost or risk |
| --- | --- |
| A. Phase 5, with the records check that needs it | The records check and step 10 share the connection. Phase 5 grows: F4's six steps are a feature of their own (G3, G4) |
| B. A phase 6, "data connections", before the records check | Clearer sizes. Setup cannot finish until it lands |
| C. Phase 4, after step 9 | Setup's steps end together. Phase 4 grows by much more than this plan sizes |

Until one is chosen, `next_step` is `null` after step 9, and the app shows a page that says the first system comes with a later version, as phase 2 and phase 3 do for their last pages ([[how-a-server-says-setup-is-finished]]).

### Claude's recommendation

1: A. 2: A, and say on the reminders' screen what reaches people. 3: A, with the plan of phase 5 sized again. These are Claude's; Q decides.

### What it blocks

P0.2 of [[interviews]]; F3, G2 and H2 (where the pages sit); B4 (reminders).

## Answer

Not answered.
