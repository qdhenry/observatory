---
title: "Fonts may use the SIL Open Font License"
type: decision
project: observatory
status: accepted
decided-date: 2026-11-29
decided-by: Q
supersedes:
created: 2026-11-29
updated: 2026-12-02
sources:
  - CLAUDE.md
  - PRODUCT.md
  - docs/prototype/Setup.dc.html
related:
  - "[[install-and-claim]]"
  - "[[dependency-licences-and-advisories]]"
  - "[[licence-texts-in-what-we-ship]]"
  - "[[app]]"
  - "[[app-shell]]"
  - "[[app-shell-choices]]"
  - "[[images-and-start]]"
  - "[[deploy]]"
  - "[[fonts-in-the-app-test-entries]]"
tags:
  - licences
  - app
  - design
---

## Context

The prototype's typefaces are DM Sans and DM Mono. Both are under the SIL Open Font License 1.1, which was not on the list of licences a dependency may use. Step F1 of [[install-and-claim]] therefore built the app shell with the system's own fonts, and asked.

## Decision

Font files may use the SIL Open Font License 1.1. The allowance is for font files only, not for code. The app bundles DM Sans and DM Mono, and the licence text ships beside them.

## Options considered

| Option | Why not |
| --- | --- |
| Keep the system's fonts until a later identity chooses a typeface | Claude's recommendation, because `PRODUCT.md` calls the prototype's design system a starting point only. Q chose to look like the prototype now |

## Consequences

- `CLAUDE.md` names the allowance in its licence rule.
- The gate's licence check reads Rust crates only, so it does not see font files. Whoever adds a font checks its licence by hand and puts the licence text beside the files.
- The file of licence texts that step B3 puts in the image must cover the fonts ([[licence-texts-in-what-we-ship]]).
- Built in step F1 on 2026-11-29 ([[app-shell]]): DM Sans 4.004 and DM Mono 1.000 from Google's fonts repository, at pinned commits, with their `OFL.txt` files beside them in `app/assets/fonts/` ([[app]]).
- A later identity can still replace the typefaces; the theme keeps them in one place.
