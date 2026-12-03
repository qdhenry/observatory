---
title: "Which items does the first release's setup checklist show, how does the org admin reach it, and is a second org admin granted from it?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-12-03
updated: 2026-12-03
sources:
  - docs/spec/functional-spec.md
  - docs/prototype/Checklist.dc.html
  - docs/proposals/onboarding/src/checklist.body.html
  - docs/proposals/onboarding/src/setup.js
  - app/api/setupState.ts
related:
  - "[[checklist-records-and-sample-unit]]"
  - "[[order-of-phases-4-and-5]]"
  - "[[how-the-first-process-is-suggested]]"
  - "[[how-a-server-says-setup-is-finished]]"
  - "[[unit-home-and-the-first-screens-beyond-setup]]"
  - "[[sign-in-test-and-turning-single-sign-on-on]]"
  - "[[setup-and-onboarding-decisions]]"
  - "[[interviews]]"
  - "[[keys-and-sign-in]]"
tags:
  - setup-checklist
  - app
  - phase-5
---

## Question

1. Which of the prototype's nine parts of the setup checklist (S20) are in the first release?
2. How does the org admin reach the checklist, when Admin, search and the navigation do not exist?
3. Is "Add a second org admin" built in phase 5, and from which people?
4. While setup cannot finish (no first system), what does the checklist say?

## Why it matters

### What is decided

- S20: "The setup checklist shows the suggested first process, what waits on others, what the interviews said checked against the records, the done steps folded away, the sample unit, and the interview answers. An interview can be reopened from here." Reached from "S18 when setup ends, S7 Admin, search". Used by the org admin.
- O3: "Setup ends when the first process can start. Units not yet interviewed stay on the setup checklist."
- The smaller point "A second org admin": "Recommended on the checklist, not required. One admin is a single point of failure, but a small company may have only one."
- J12, P0: "Setup checklist with a suggested first process".

### The prototype's parts

| Part | Comes from | Built in |
| --- | --- | --- |
| Headline: "Observatory is set up. Your first process can start." or "Setup is not finished." | Setup's steps | Phase 5, D1 and D5 |
| The suggested first process with its reasons | Facts and data connections | Phase 5, D2 ([[how-the-first-process-is-suggested]]) |
| Waiting on others, with "Remind now" | Phase 4's interviews and limits | Phase 4's B4; shown by phase 5's D1 |
| Add a second org admin | A grant of `org_admin` | No phase. Phase 5's D3 if Q keeps it |
| The mail line | Step 5.4 | Phase 5, F4 |
| What the interviews said, checked against the records | Step 5.2 | Phase 5, C5 |
| Done steps, folded away | Setup's steps | Phase 5, D4 |
| Reopen the company interview | Phase 4's G1 and G2 | Phase 4; linked or taken in ([[order-of-phases-4-and-5]]) |
| The sample unit | Step 5.3 | Phase 5, E4 |
| Interview answers, with blanking | Phase 4's F1 and F3 | Phase 4; linked or taken in |

The wording rules forbid a promise of what is not built, so a part whose feature does not exist is left out rather than shown empty.

### 2. How it is reached

`app/` has no Admin, no search and no navigation. The org admin lands on the page that the server's next step names.

| Option | Cost or risk |
| --- | --- |
| The org admin lands on the checklist after the last step of setup, and on every sign-in after it | The only way in that needs nothing more. Once processes exist, a later phase must move the landing |
| Lands on it until setup is finished, then on a unit home with a link to it | Closer to the spec. Needs a unit home for the org admin, which phase 4 builds for leads only |
| A link to it in a small bar on every page | Close to S7's "Admin links to the checklist". A navigation before its design is checked in NSH |

### 3. A second org admin

The claim grants `org_admin` once, with no granter. No phase builds a way for an org admin to grant it to someone else. The company interview's draft question C8 asks for a second org admin as a fact (`org_admin`). It is an access grant, so the intent's "A person decides" asks for an org admin's press and an audit event. And [[sign-in-test-and-turning-single-sign-on-on]] notes that a second org admin lessens the risk of a broken single sign-on.

| Option | Cost or risk |
| --- | --- |
| Build it in phase 5: pick a person who can sign in, confirm inline, grant | About 1.5 days. The first grant of an access right other than a unit lead's. Removing an org admin is not built |
| Leave the item out until Admin exists | Smaller. The single point of failure stays, and the decided recommendation has nowhere to show |
| Show the recommendation with no button, and say how to do it by a command on the server | No screen. A command for a grant goes against "a person decides in the app" |

### 4. While setup cannot finish

If step 10 is not built in phase 5, setup cannot finish, by the spec's failure case "No system can be connected yet". The checklist then shows "Setup is not finished", says that connecting a first system comes with a later version, and points to the sample unit, as the failure case says.

### Claude's recommendation

1: every part whose feature is built by the end of phase 5, and none other. 2: lands on it after setup and on every sign-in, until a later phase moves it. 3: build it in phase 5. 4: as described. These are Claude's; Q decides.

### What it blocks

D1, D3 and D4 of [[checklist-records-and-sample-unit]].

## Answer

Not answered.
