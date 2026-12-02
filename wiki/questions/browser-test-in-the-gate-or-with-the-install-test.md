---
title: "Should the browser test of the installed product run in the gate, or stay with the install test?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-12-02
updated: 2026-12-02
sources:
  - scripts/lint.sh
  - scripts/test-install.sh
  - scripts/browser_test.py
  - scripts/tests/test_browser_test.py
  - scripts/test-install-in-linux.sh
  - .github/workflows/install.yml
related:
  - "[[phase-2-open-points]]"
  - "[[install-and-claim]]"
  - "[[browser-test-of-the-install]]"
  - "[[browser-test-choices]]"
  - "[[app-tests-in-a-real-browser]]"
  - "[[back-end-gate]]"
  - "[[deploy]]"
  - "[[ci-paused-on-github]]"
  - "[[install-proven-on-x86-64]]"
tags:
  - testing
  - gate
  - install
  - ci
  - phase-2
---

## Question

The browser test of the installed product runs only when a person runs `scripts/test-install.sh --browser-test`. The gate, `./scripts/lint.sh`, does not run it. Should the gate run it, or should it stay with the install test, and when must the install test then be run?

## Why it matters

Step G1 of [[install-and-claim]] built the test on 2026-12-01 ([[browser-test-of-the-install]]; choice 32 of [[browser-test-choices]], proposed). It is the one check that drives the real product, built and installed, through a real browser, and the one check that searches a real install for secrets. The plan put it in CI, on every change. CI is paused ([[ci-paused-on-github]]), so today nothing runs it unless a person does.

What stands in for it in the gate: the test's self-test, 62 tests since 2026-12-02 (was 58). It holds the names of the fields and buttons against `app/wording.ts`, so a rename fails the gate. It does not start the product. A change that breaks the claim, the sign-in or the reset in a real install, or that writes a secret into a log, passes the gate when the unit tests and the database tests miss it.

What the test costs: the install test builds the server image, which takes minutes and the network, and the browser test needs a Chrome or Chromium on the machine, or the pinned image with Docker for Linux. The gate builds no image today ([[back-end-gate]]). The workflow's job has a limit of 60 minutes; how long a run takes on Q's Mac is not on record.

| Option | Cost |
| --- | --- |
| Leave it with the install test, and run `scripts/test-install.sh --browser-test` by hand before a merge that touches the server's routes, the host tool, the container file or the app's setup screens | Nothing enforces it. The rule needs a line in `CLAUDE.md` |
| The gate runs it | Every commit waits for an image build, and the gate needs a browser and the network. `scripts/gate-in-linux.sh` runs the gate as root, and the install test refuses root |
| A second gate before a merge: one script that runs `./scripts/lint.sh`, then the install test with the browser test | One more command to know. It also gives the app's tests in a real browser a home ([[app-tests-in-a-real-browser]]) |
| CI only, once Q turns CI on | The plan's way. Until then nothing runs it. The first run on GitHub's runner is also the first on x86-64 ([[install-proven-on-x86-64]]) |

It blocks nothing in phase 2. It bears on what the first release can claim was tested.

## Answer

