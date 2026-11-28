---
title: "Does the nsh command run on the Linux runners that CI uses?"
type: question
project: observatory
status: open
priority: P2
owner:
created: 2026-11-28
updated: 2026-11-28
sources:
  - https://nsh.dev/llms.txt
  - .github/workflows/rust.yml
  - README.md
related:
  - "[[install-and-claim]]"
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

