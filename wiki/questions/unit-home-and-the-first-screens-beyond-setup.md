---
title: "Phase 4 needs a unit home and a list of what waits on a person, before the Desk and the navigation exist: what does it build?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-12-02
updated: 2026-12-03
sources:
  - docs/spec/functional-spec.md
  - docs/prototype/Main.dc.html
  - docs/proposals/onboarding/src/setup.js
  - app/App.tsx
related:
  - "[[interviews]]"
  - "[[reminders-without-a-mail-server]]"
  - "[[order-of-phases-4-and-5]]"
  - "[[keys-and-sign-in]]"
  - "[[app]]"
  - "[[checklist-records-and-sample-unit]]"
  - "[[the-desk-for-setup-questions-and-its-place-in-the-app]]"
  - "[[setup-checklist-and-its-first-list-of-items]]"
  - "[[sample-unit-data-isolation-and-model-use]]"
tags:
  - app
  - unit-home
  - phase-4
---

## Question

O-Q3 gives a lead "their unit's home, showing what setup still needs for the unit and a link to the sample unit". The spec sends a hand-off as "an item on their Desk", and reminders as "links and Desk items". None of Unit home (S1), the Desk (S5), the top navigation or the unit switcher exists in `app/`.

1. Does phase 4 build a small unit home that shows only what setup still needs, or the start of S1?
2. Where does a person see an interview handed to them, or a reminder, before the Desk exists?
3. Does phase 4 bring the top navigation, or does each new page stand alone as setup's pages do?

## Why it matters

### What exists

`app/` has setup's screens, the sign-in, the reset and the page after the last built step. Phase 3's plan adds a small list of people with the mark of a local account, "the seed of Admin, not Admin" ([[keys-and-sign-in]], E5). Phase 4 is the first phase where a person other than the org admin signs in to do something: a lead, or a person handed an interview.

### 1. The unit home

| Option | Cost or risk |
| --- | --- |
| A. A small page: the unit's name, the prototype's four rows (the interview, limits, a connected system, the first process, each done or waiting and on whom), and the sample unit's link when it exists | Meets O-Q3 and check 4.7. Must later become S1, whose four numbers and lists need runs |
| B. Build S1's frame with empty sections | Closer to the final screen. Empty sections promise what is not built, which the wording rules forbid |

### 2. What waits on a person

| Option | Cost or risk |
| --- | --- |
| A. A short "waiting on you" list on the page a person lands on after sign-in: interviews assigned to them, reminders | Works now. A second list that the Desk later replaces |
| B. Build the Desk's frame now, with interviews as its first kind of item | One place from the start. The Desk's design (grouped items, reach, spot checks) is large and decided for runs, not setup |
| C. Nothing in the app; the org admin tells people by their own means | Least to build. A person who signs in sees nothing waiting |

### 3. Navigation

| Option | Cost or risk |
| --- | --- |
| A. No navigation yet; the lead lands on their unit home, the org admin on setup | Matches the prototype, which hides the navigation while setup runs |
| B. The top navigation with Home only | One more piece before its design is checked in NSH |

### Claude's recommendation

1: A. 2: A. 3: A. These are Claude's; Q decides.

### What it blocks

H2 and the list of B4 in [[interviews]].

Noted on 2026-12-03: the draft plan of phase 5, [[checklist-records-and-sample-unit]], needs a place where a person answers a question from the records check. It proposes a small Desk page whose items may take in this page's "waiting on you" list, so that a person has one list ([[the-desk-for-setup-questions-and-its-place-in-the-app]]). It also adds the sample unit's link to the unit home (its step E4).

## Answer

Not answered.
