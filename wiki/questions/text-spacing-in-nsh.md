---
title: "How is WCAG 2.2's text spacing met, when NSH does not re-wrap text whose spacing a person widens?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-11-29
updated: 2026-12-01
sources:
  - PRODUCT.md
  - app/
  - https://www.w3.org/TR/WCAG22/#text-spacing
related:
  - "[[phase-2-open-points]]"
  - "[[setup-code-screen-choices]]"
  - "[[setup-code-screen]]"
  - "[[what-to-report-to-nsh]]"
  - "[[install-and-claim]]"
  - "[[app]]"
  - "[[app-shell]]"
  - "[[app-shell-choices]]"
  - "[[product-facts]]"
  - "[[what-comes-after]]"
  - "[[interviews]]"
  - "[[checklist-records-and-sample-unit]]"
tags:
  - app
  - nsh
  - accessibility
  - phase-2
---

## Question

`PRODUCT.md` commits Observatory to WCAG 2.2 AA. Success criterion 1.4.12, Text Spacing, asks that no content or function is lost when a person sets line height to 1.5 times the font size, paragraph spacing to 2 times, letter spacing to 0.12 times and word spacing to 0.16 times. NSH lays out text itself, and does not re-wrap it when that spacing is applied, so text is cut off. The app cannot fix this. How does Observatory meet the criterion, or record that it does not?

## Why it matters

It is a known gap against the commitment in `PRODUCT.md` ([[product-facts]]), on every screen the app shows, from the first setup screen on. Steps F2 to F5 of [[install-and-claim]] add forms with more text, and F5's check compares the screens with the prototype.

**The evidence.** The review of step F1 ([[app-shell]]) ran the app in a real browser on 2026-11-29, at 390 wide, on the problem screen, in light. It took two screenshots, `spacing-before-390.png` and `spacing-after-390.png`. They were kept in a scratch folder and will not last; this is what they show:

- **Before:** the bar ("Observatory", "Setting up Observatory", the "Dark theme" button), the heading "This page cannot show where setup stands" on two lines, and a card with the problem's sentence on three lines, the line "Search the server's log for this id:", the id, and the "Try again" button. Every word fits.
- **After** a style sheet that sets the four spacings of 1.4.12 on every element, with `!important`: the letters spread out, but every line breaks where it broke before. So each line runs past its box and is cut at the edge. The heading reads "This page cannot show" and loses "where". The sentence's lines end at "Press Tr", "search the se" and "log for the id below." The id is cut before its last characters. "Dark theme" and "Try again" fill their buttons to the edge. The lines keep their old heights.

**What to report to NSH.** NSH computes line breaks in its own layout, and does not lay text out again when the page's styles change the spacing of letters and words. A user style sheet or a browser extension, which is how people apply 1.4.12, therefore cuts text off. A report should ask for one of: re-wrapping when the computed spacing changes; a documented way for an app to apply a person's spacing to NSH's text; or a statement of which WCAG criteria NSH's web target meets. Attach the two screenshots, made again (the review's script is in `review-f1/spacing.js` of the same scratch folder, and will not last either), and the version, NSH 0.7.2.

Until NSH changes, the options are Q's:

| Option | Cost |
| --- | --- |
| Record it as a known exception in the accessibility statement of the first release | The first release does not fully meet AA |
| Ask NSH for the change, and wait | Unknown timing |
| Offer a setting in the app that widens the spacing through NSH's own styles, so that NSH lays the text out with it | Unproven: nobody has tried whether NSH re-wraps for spacing that its own styles set |

Since 2026-11-30 this gap is one item of the list of what to report to NSH, with the gaps that step F2 met: [[what-to-report-to-nsh]].

Step F5's check, on 2026-12-01, measured the screens at their own spacing, and did not widen it. The gap is as it was ([[what-comes-after]]).

## Answer
