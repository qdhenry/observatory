---
title: "Should the app's test entries load the app's fonts, and how?"
type: question
project: observatory
status: open
priority: P3
owner: Q
created: 2026-12-02
updated: 2026-12-02
sources:
  - app/testing/WebApp.tsx
  - app/testing/nsh.json
  - app/ui/fonts.ts
  - app/assets/fonts/
related:
  - "[[phase-2-open-points]]"
  - "[[phase-2-leftovers]]"
  - "[[app]]"
  - "[[what-to-report-to-nsh]]"
  - "[[open-font-licence-for-fonts]]"
  - "[[app-tests-in-a-real-browser]]"
  - "[[sign-in-screen]]"
tags:
  - app
  - tests
  - fonts
  - phase-2
---

## Question

The test entries in `app/testing/` show their texts in the system's font, not in DM Sans and DM Mono. Should they load the app's fonts, and by which way?

## Why it matters

Most of the app's tests open `app/testing/WebApp.tsx`, not `app/App.tsx`. Under `nsh test --target web` a text is then measured and drawn in the system's font, so a test of a layout there does not see the widths that a person sees, and a screenshot of a test entry shows a code field in the wrong font ([[sign-in-screen]], "Follow-ups"). A headless run reports the family that the theme names, whatever is loaded, so the headless tests do not notice.

**Tried on 2026-12-02, in the sweep ([[phase-2-leftovers]]).** `app/testing/` is an app of its own, because it has its own `nsh.json` (the stand-in for the page host script). NSH 0.7.2 refuses a file that an app imports from outside its folder:

- `import "../ui/fonts"` in `WebApp.tsx`: the build fails with "`../assets/fonts/DMMono-Regular.ttf` is outside the app's directory … the files an app imports ship with it, so move it inside".
- A symbolic link `app/testing/fonts` to `../assets/fonts`: the same refusal; NSH follows the link.

So the app cannot fix this without a second copy of the font files. Both tries were undone.

| Option | What it takes |
| --- | --- |
| A. Copy the two font files and their two licence texts into `app/testing/` | Two binary files twice in the repository, each with its licence text beside it, as Q's rule for fonts asks ([[open-font-licence-for-fonts]]). Nothing but a person's check holds the copies equal to the originals: a test cannot read a file's bytes |
| B. Ask NSH for a way to share files between two apps of one repository | A line in [[what-to-report-to-nsh]] (added on 2026-12-02 as gap 11). Nothing changes until NSH answers |
| C. Leave it, as a recorded limit | Screenshots are taken from the packaged app, as step F5 did. A layout test under `--target web` measures the system's font |

The sweep did not choose A by itself: it puts font files in a second place, and a font's licence is checked by hand, by Q's rule.

## Answer

Open. Q decides.
