---
title: "How does a later server say that setup is finished?"
type: question
project: observatory
status: open
priority: P3
owner: Q
created: 2026-11-29
updated: 2026-12-03
sources:
  - crates/observatory-server/src/setup/state.rs
  - crates/observatory-server/src/api.rs
  - app/api/setupState.ts
  - app/setup/screens.tsx
related:
  - "[[phase-2-open-points]]"
  - "[[install-and-claim]]"
  - "[[onboarding-flow]]"
  - "[[setup-state]]"
  - "[[setup-state-choices]]"
  - "[[observatory-server]]"
  - "[[app]]"
  - "[[app-shell-choices]]"
  - "[[what-comes-after]]"
  - "[[what-comes-after-choices]]"
  - "[[keys-and-sign-in]]"
  - "[[how-the-unit-interview-finds-its-unit]]"
  - "[[interviews]]"
  - "[[order-of-phases-4-and-5]]"
  - "[[checklist-records-and-sample-unit]]"
  - "[[setup-checklist-and-its-first-list-of-items]]"
tags:
  - setup
  - api
  - app
  - phase-2
---

## Question

`GET /api/v1/setup` answers `next_step: null` when no step that this server knows is open. A server of phase 2 knows two steps, `setup_code` and `account`, so after the claim it always answers `null`, and the app shows the vault page: setup goes on with the vault ([[setup-state]]). The app's "finished" screen was removed for that reason.

So `null` today means "no step this server knows is open", not "setup is finished". When a later phase has every step of setup, how does its server say that setup is finished, so that the app can open Observatory itself?

## Why it matters

Step F5 of [[install-and-claim]] builds the vault page that `null` lands on. Built on 2026-12-01 ([[what-comes-after]]): the page no longer says that setup goes on with the vault. It says that the first two steps are done, and that the vault comes with a later version. The question stays open for the phase that builds the last step. The phase that builds the last step of setup ([[onboarding-flow]]) needs a way to say "done" that an older app does not misread, and that a newer app can tell from a server that simply does not know the later steps.

| Option | Effect |
| --- | --- |
| A new field, such as `finished: true` | Clear. An older app leaves out the field it does not know and keeps showing the vault page |
| A step name that means the end, such as `next_step: "done"` | No new field. An older app reads an unknown step and shows "Setup goes on" |
| `null` means finished once the server knows every step | No change to the shape. A server of phase 2 and a finished server of a later phase would give the same answer, and the app could not tell them apart |

Choices 8 and 36 of [[setup-state-choices]] record the present behaviour.

Noted on 2026-12-02: the plan of phase 3, [[keys-and-sign-in]], adds `vault`, `ai_model` and `sign_in` to the steps that the server knows (step A3). After step 5, `next_step` is `null` again, and the app shows a page that says the interviews come with a later version. So the question stays as it is, for the phase that builds the last step.

Noted on 2026-12-02: the draft plan of phase 4, [[interviews]], adds `company_interview`, `units_and_people`, `unit_interview` and `limits` to the steps the server knows (its step A2). Step 10, `first_system`, is in no phase of the onboarding plan yet ([[order-of-phases-4-and-5]]), so after step 9 `next_step` is `null` again, and the app would show a page that says the first system comes with a later version. When steps 8 and 9 count as done, for the first unit or for all, is asked in [[how-the-unit-interview-finds-its-unit]]. The question stays as it is, for the phase that builds the last step.

Noted on 2026-12-03: the draft plan of phase 5, [[checklist-records-and-sample-unit]], needs the answer in its steps A2 and D5. If Q puts step 10 in phase 5, phase 5 is the phase that builds the last step, and its server must say "finished". If not, phase 5 lands the org admin on the setup checklist after step 9, and the checklist says that setup is not finished ([[order-of-phases-4-and-5]], point 4 added that day).

## Answer
