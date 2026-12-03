---
title: "How does a unit interview find its unit before units exist, and when are steps 8 and 9 done?"
type: question
project: observatory
status: open
priority: P1
owner: Q
created: 2026-12-02
updated: 2026-12-02
sources:
  - docs/spec/functional-spec.md
  - docs/proposals/onboarding/src/setup.js
  - crates/observatory-server/src/setup/state.rs
related:
  - "[[interviews]]"
  - "[[interview-question-sets-draft]]"
  - "[[fact-states-and-who-confirms-what]]"
  - "[[directory-import-source-and-scope]]"
  - "[[how-a-server-says-setup-is-finished]]"
  - "[[spec-q07-roles-fixed-set-organisation-define]]"
tags:
  - interviews
  - units
  - phase-4
---

## Question

1. Where does the unit that a unit interview is about come from, when no unit exists after the claim?
2. What happens when the lead's answers show that the unit is wrong: two units in one, a different name, or a team that is not theirs?
3. Setup's steps 8 (unit interview) and 9 (limits) are done when? For the first unit, or for every unit?
4. Can a unit be added later with no company interview, and get its own interview?

## Why it matters

### What is decided

- Step 7: "The units and their leads, drafted from the interview and the directory. The org admin checks each lead and sends the unit interviews."
- O3: "Setup ends when the first process can start. Units not yet interviewed stay on the setup checklist."
- "A unit lead never answers: The interview stays under 'Waiting on others' … Other units are not blocked."
- The spec's record "Interview": kind (company, unit), unit, assigned to.

### What the code implies

`setup_step` records each step done once, for the whole install (`src/setup/state.rs`, `setup_step_known_step`). A unit interview is one per unit. So "step 8 is done" must mean something about units in general.

### 1. Where the unit comes from

The plan's answer follows the order of the steps. The company interview yields facts of kind `unit`. At step 7 the org admin confirms each unit with its lead. Only that press makes the unit, and the unit interview for it. So a unit interview never exists before its unit. The directory's teams (if phase 3's import brings teams) and units the org admin adds by hand join the same list at step 7. Without a directory and without units in the company interview, the org admin adds units by hand at step 7.

### 2. A unit that turns out wrong

| Option | Cost or risk |
| --- | --- |
| A. The lead can say so in a fact of kind `unit` ("this is really two teams"); the org admin sees it on step 7's list and decides | A person who may grant access decides, as for every unit. The lead's interview goes on for the part that stays theirs |
| B. The lead can rename or split their own unit | Faster. A unit and its members are access; a lead changing them breaks "only the org admin" |
| C. The org admin cancels the interview and sends a new one | Simple. Answers so far stay, tied to a unit that changed |

### 3. When steps 8 and 9 are done

| Option | Cost or risk |
| --- | --- |
| A. Step 8 is done when the first unit's interview is done; step 9 when that unit's limits are confirmed | Matches O3: one unit is enough for the first process. Other units stay on the checklist |
| B. When every unit's interview is done | Setup waits on the slowest lead, which the spec avoids |
| C. Steps 8 and 9 are not install steps; the checklist tracks them per unit | Closer to the truth. Changes the meaning of the ten steps |

### 4. A unit added later

"Everything set in setup can be changed later on its normal page." Units are kept in Admin (S7), which does not exist yet. Phase 4 would offer a new unit and its interview from step 7's page only.

### Claude's recommendation

1: as the plan. 2: A. 3: A. 4: from step 7's page in this phase; Admin later. These are Claude's; Q decides.

### What it blocks

A2 (when steps 8 and 9 count as done), E1 and E2 of [[interviews]].

## Answer

Not answered.
