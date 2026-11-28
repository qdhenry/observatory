---
title: "Unified app: the five ideas' screens and the redesigned Desk"
type: work-item
project: observatory
status: done
plan: "[[onboarding-flow]]"
owner: Q
started: 2026-11-28
finished: 2026-11-28
refs:
  - docs/proposals/five-ideas/tools/add_to_app.py
  - docs/prototype/App.dc.html
  - docs/prototype/canvas.json
  - https://claude.ai/artifact/ED4fXtFieQLomD8L2YheST
created: 2026-11-28
updated: 2026-11-28
sources:
  - docs/proposals/five-ideas/README.md
  - docs/README.md
related:
  - "[[onboarding-flow]]"
  - "[[five-additions-accepted]]"
  - "[[design-sources]]"
  - "[[desk-slide-out-f2-in-spec]]"
tags:
  - prototype
  - unified-app
  - desk
---

## What was done

The unified app in the prototype now holds every screen. This carries out phase 1, step 4 of the [[onboarding-flow|onboarding plan]].

- Screens 15 (What your team already does), 16 (Business language), 17 (Work map), 3b (Handover) and 3c (How far it acts alone) were added to the app.
- The app's Desk was replaced by the redesigned screen 5, which groups cases into decisions and answers them on the page.
- "Add a process" on Unit home opens screen 15. Playbooks has three pages: Rules, Handover, How far it acts alone. The Organization menu has Work map and Business language. Search finds all five screens.
- The setup checklist's first-process button now reads "Start by watching what your team does" and opens screen 15.

## Changes

- New tool: `docs/proposals/five-ideas/tools/add_to_app.py`. It converts each artboard source in `docs/proposals/five-ideas/src/` for the app, so each screen still has one source. It turns the screen's class into a `Sub` class, prefixes its values, and turns links between artboards into buttons that change the app's screen.
- `docs/prototype/App.dc.html`: 18 edits and 16 icon rules, written by the tool.
- `docs/prototype/canvas.json`: the two review notes say what changed.
- `docs/README.md`, `docs/proposals/five-ideas/README.md`: updated.
- Live prototype version 1795889971-19a8 (was the version when this work finished; see Follow-ups for the later one).
- The tool ran on the app as committed in `7d5da99`, after `docs/proposals/onboarding/tools/build_onboarding.py`. It stops if the app already has these screens.

## Verification

Run in a browser against a local copy of the built prototype, on 2026-11-28.

- Every path into the five screens works with no console error: Add a process, the Organization menu, the three playbook pages, the setup checklist, search, and switching unit from a playbook page.
- The five screens pass the checks for text size, contrast and sideways overflow at 1440 wide in light and 390 wide in dark: 10 of 10 views.
- The Desk passes the same checks for each of its five decisions in light and dark at 1440 and 390 wide: 20 of 20 views.
- Paying the group of 9 invoices and approving the Halcyon payment each lower the Desk count in the navigation: 4, then 3, then 2.
- Inspecting a run from All activity still opens its slide-out.
- Not verified: the published artifact was not opened after the last publish. The published files are the same files that were tested.

## Deviations from the plan

- The plan's step named only the five screens. The Desk was replaced as well, at Q's request on 2026-11-28.
- The app's Desk slide-out ("Work a Desk item", F2) was removed with the old Desk, because the redesigned Desk works each decision on the page.
- The search entry for the single Brightline invoice now points to the group of 9 invoices that contains it.

## Follow-ups

- Done later on 2026-11-28: the spec dropped F2 ([[desk-slide-out-f2-in-spec]]).
- Done later on 2026-11-28, at Q's request: Unit home lists the Desk's four decisions on screen 1 and in the app, and in the app its list and count follow what the Desk still has open. Checked in a browser: paying the group of 9 takes Unit home from "4 waiting on you" to 3. Live prototype version 1795891044-0b68.
- Done later on 2026-11-28, by Q's decision: the playbook is Live on all three of its pages, in the app and on screen 3. The Rules page showed it as Draft until then. Checked in a browser at 1440 and 390 wide, light and dark. Live prototype version 1795893426-a03f.
