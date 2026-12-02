---
title: "The passkey trial through NSH's page host script"
type: work-item
project: observatory
status: done
plan: "[[install-and-claim]]"
owner: Q
started: 2026-11-28
finished: 2026-11-29
refs:
  - wiki/questions/nsh-passkey-user-activation.md
created: 2026-12-02
updated: 2026-12-02
sources:
  - wiki/questions/nsh-passkey-user-activation.md
  - wiki/plans/install-and-claim.md
related:
  - "[[the-record]]"
  - "[[install-guide]]"
  - "[[phase-2-open-points]]"
  - "[[install-and-claim]]"
  - "[[nsh-passkey-user-activation]]"
  - "[[firefox-in-the-first-release]]"
  - "[[account-screen]]"
  - "[[sign-in-screen]]"
  - "[[install-and-claim-technical-choices]]"
tags:
  - nsh
  - passkeys
  - first-release
---

## What was done

Step A2 of [[install-and-claim]]: a trial of a passkey made through NSH's page host script. This page was written on 2026-12-02, in step G2, because step A2 had no work item until then. Its record was kept in the question [[nsh-passkey-user-activation]] alone, and this page adds no fact that the question does not hold.

Q ran the trial on 2026-11-29, on a Mac with Touch ID, in Chrome 158 and Safari 27.0. The trial was a throwaway NSH app (NSH 0.7.2) at `http://localhost:8790`. Its page host script made the passkey request with `navigator.credentials`, and reported whether the browser still counted the person's click when the request reached the page.

The result: in both browsers the click still counts, a passkey is created, and a sign-in with no typed name works. The route chosen: the passkey button stays in the page (choice 14 of [[install-and-claim-technical-choices]]). The fallback, a small page served by the server, is not needed for Chrome and Safari.

## Changes

- No file of the repository: the trial app was a throwaway and is not kept.
- The result is in [[nsh-passkey-user-activation]], answered on 2026-11-29.
- Step F3 built on it on 2026-12-01: `app/web/host.js` is the page host script, and step 2's press calls it with nothing awaited before it ([[account-screen]]). Step F4 added the sign-in's function ([[sign-in-screen]]).

## Verification

Q's own run, recorded in the table of [[nsh-passkey-user-activation]]. An automated Chrome with a software passkey gave the same result before Q's run. This trial is the only time a passkey of a real device (Touch ID) was made through NSH's page host script. It was made in the trial page, not against the product's routes.

## Deviations from the plan

- The step's check asked for all three browsers. Firefox is not installed on Q's Mac, and Q dropped it from this step on 2026-11-29. The check was met in two browsers, not three.
- Safari's rule after the click has expired, with the window in front, was not tried. It matters only if a screen cannot call the page at once from the press. Listed in [[phase-2-open-points]], part 5, since 2026-12-02.

## Follow-ups

- [[firefox-in-the-first-release]]: whether the first release supports Firefox. Nothing is known about the passkey button there.
- No passkey of a real device has been sent to the product itself. See "What is not proven yet" in [[install-guide]].
