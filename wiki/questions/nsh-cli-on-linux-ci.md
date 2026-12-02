---
title: "Does the nsh command run on the Linux runners that CI uses?"
type: question
project: observatory
status: answered
priority: P2
owner:
created: 2026-11-28
updated: 2026-11-29
sources:
  - https://nsh.dev/llms.txt
  - .github/workflows/rust.yml
  - README.md
  - scripts/lint.sh
  - scripts/gate-in-linux.sh
  - app/nsh.json
  - git show a7a77d1
related:
  - "[[install-and-claim]]"
  - "[[app-shell]]"
  - "[[app]]"
  - "[[back-end-gate]]"
  - "[[app-tests-in-a-real-browser]]"
tags:
  - nsh
  - ci
---

## Question

This repository installs `nsh` on a Mac with Homebrew (`brew install longbridge/tap/nsh`), and CI runs on `ubuntu-24.04`. Is there a supported `nsh` for Linux that can run `nsh check`, `nsh test --target web` and `nsh package --target web` on that runner?

The research of 2026-11-28 did not look for this, so it is not known either way.

## Why it matters

The server image holds the packaged web app, and the app's tests should run on every change. Both need `nsh` in CI. It shapes steps F1 and B3 of [[install-and-claim]].

If `nsh` runs on Linux, the build file packages the app itself. If it does not, a macOS runner checks, tests and packages the app, and hands the packaged files to the Linux job that builds the image.

## Answer


**Yes, for checking, testing and packaging.** Found in step F1 on 2026-11-29 ([[app-shell]]).

- `nsh` 0.7.2 installs on Linux with `curl -fsSL https://nsh.dev/install.sh | NSH_VERSION=v0.7.2 sh`. The script checks the download against the checksum of its release.
- In an `ubuntu:24.04` container, `nsh check app` and `nsh test app` passed for arm64 and for x86-64 (commit `a7a77d1`). The x86-64 run was under an emulator on Q's Mac. The builder also packaged the app with `nsh package app --target web` there.
- On 2026-11-29 the whole gate, with `nsh check app` and `nsh test app` (93 tests), passed in the Linux container for arm64 through `./scripts/gate-in-linux.sh` ([[back-end-gate]]).
- The first `nsh check` on a machine downloads TypeScript 7, about 9 MB, from the npm registry.
- Not tried: `nsh test app --target web`, which runs the tests in a browser and needs a Chrome.

So the fallback of a macOS runner is not needed. The gate installs nothing itself, but checks that `nsh` is the version `app/nsh.json` names. `scripts/gate-in-linux.sh` and the CI workflow install it; CI is paused, so the workflow's step has not run on GitHub's runner. Step B3 can package the app in the Linux build of the image.
