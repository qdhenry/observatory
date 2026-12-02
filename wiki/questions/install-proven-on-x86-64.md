---
title: "When is the install proven on x86-64?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-11-29
updated: 2026-12-02
sources:
  - scripts/test-install.sh
  - deploy/build.sh
  - scripts/gate-in-linux.sh
  - scripts/browser_test.py
  - scripts/test-install-in-linux.sh
  - .github/workflows/install.yml
related:
  - "[[phase-2-open-points]]"
  - "[[install-guide]]"
  - "[[setup-code-screen]]"
  - "[[first-account-with-a-passkey]]"
  - "[[install-and-claim]]"
  - "[[images-and-start]]"
  - "[[images-and-start-choices]]"
  - "[[deploy]]"
  - "[[observatory-cli]]"
  - "[[ci-paused-on-github]]"
  - "[[database-and-the-gate]]"
  - "[[github-actions-startup-failure]]"
  - "[[sign-in-and-out]]"
  - "[[account-screen]]"
  - "[[emergency-rule]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[sign-in-screen]]"
  - "[[what-comes-after]]"
  - "[[browser-test-of-the-install]]"
  - "[[browser-test-choices]]"
  - "[[browser-test-in-the-gate-or-with-the-install-test]]"
  - "[[back-end-gate]]"
  - "[[keys-and-sign-in]]"
tags:
  - install
  - build
  - ci
  - phase-2
---

## Question

`scripts/test-install.sh` proves an install on the processor type of the machine it runs on. Q's Mac is arm64, so on 2026-11-29 only the arm64 host tool and image were run. The x86-64 host tool and image have been built and loaded, not run. Most company servers, and GitHub's usual runner, are x86-64.

When, and on which machine, is the install first run on x86-64?

## Why it matters

Step B4 of [[install-and-claim]] runs the install test in CI on an `ubuntu-24.04` runner, which is x86-64; CI is paused until Q turns it on ([[ci-paused-on-github]]). An x86-64 container on Q's Mac runs under an emulator, where two older tests of the server fail for reasons of the emulator ([[database-and-the-gate]]), so it is no proof either. Step B5 installs on a real server, which may be x86-64.

| Option | Effect |
| --- | --- |
| Step B4 once CI is on again | The plan's way. Waits for Q, and for the billing fault on GitHub ([[github-actions-startup-failure]]) |
| Run `scripts/test-install.sh` by hand on an x86-64 Linux machine, as a user who is not root and may use Docker, with `buildx` and Compose 2.20.2 or newer | Proves it now. Needs such a machine |
| Step B5 on an x86-64 server | Proves it with the real certificate route too, but late |

**Since step G1, on 2026-12-01** ([[browser-test-of-the-install]]). The install test can also drive the trial in a browser (`--browser-test`). Every run of it so far was on arm64: on Q's Mac, and in an `ubuntu:24.04` container on Linux for arm64 (`scripts/test-install-in-linux.sh`). So the browser test is unproven on x86-64 too. What changed for the options above:

| Option | Since 2026-12-01 |
| --- | --- |
| Step B4 once CI is on again | The job exists: the workflow "Install test" in `.github/workflows/install.yml`, on `ubuntu-24.04`. It has not run. Its first run proves the install and the browser test on x86-64 together ([[ci-paused-on-github]]) |
| By hand on an x86-64 Linux machine | The command is now `scripts/test-install.sh --browser docker`. It needs no Chromium on the machine: it runs the Chromium image that `scripts/browser_test.py` pins, whose list of platforms holds x86-64 and arm64 |

## Answer
