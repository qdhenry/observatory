---
title: "When is the install proven on x86-64?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-11-29
updated: 2026-11-29
sources:
  - scripts/test-install.sh
  - deploy/build.sh
  - scripts/gate-in-linux.sh
related:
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

## Answer
