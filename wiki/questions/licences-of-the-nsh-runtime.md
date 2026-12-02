---
title: "Who asks NSH for the licences of what its browser runtime holds, and what does the first release do until then?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-11-29
updated: 2026-12-02
sources:
  - deploy/Dockerfile
  - scripts/check_licence_texts.py
related:
  - "[[phase-2-open-points]]"
  - "[[install-guide]]"
  - "[[setup-code-screen]]"
  - "[[what-to-report-to-nsh]]"
  - "[[install-and-claim]]"
  - "[[deploy]]"
  - "[[images-and-start]]"
  - "[[images-and-start-choices]]"
  - "[[licence-texts-in-what-we-ship]]"
  - "[[dependency-licences-and-advisories]]"
  - "[[app]]"
  - "[[repository-public-date]]"
  - "[[keys-and-sign-in]]"
  - "[[macos-app-link-scheme-app-id-and-session-hand-over]]"
tags:
  - licence
  - nsh
  - build
  - phase-2
---

## Question

The packaged web app holds NSH's runtime for the browser. NSH publishes the licences of the JavaScript packages in it, but not of the rest:

- `nsh.<digest>.wasm` holds Rust crates compiled into WebAssembly: at least 31, by the count made while the branches of steps B3 and E1 were joined on 2026-11-29. NSH names none of them, nor their licences.
- `nsh-syntaxes.<digest>.bin` and `nsh-math.<digest>.bin` have no stated origin and no stated licence.

So the shipped file of licence texts cannot cover them, and says so in its first lines ([[deploy]]). Who asks NSH's maintainers for the list and the texts? And what does the first release do until they answer?

## Why it matters

The licences of most Rust crates ask that their notice travel with every copy, a compiled one included ([[licence-texts-in-what-we-ship]]). A company that installs Observatory receives these files inside the server image. Until the texts are known, what ships does not pass on everything those licences may ask for. It matters from the first time anyone outside receives a build: step B5 of [[install-and-claim]], and the day the repository becomes public ([[repository-public-date]]).

It blocks nothing in phase 2's build: the file states the gap, and the build's check covers everything else.

| Option for the first release | Effect |
| --- | --- |
| Ship with the gap stated, as now, and ask NSH | No delay. What ships says plainly what it does not cover |
| Hold the first public release until NSH answers | What ships is complete. The date depends on NSH |
| Work out the crates from the `.wasm` ourselves | Possible in part, from names left in the file, but neither complete nor certain; the two `.bin` files would stay unknown |

Claude's recommendation: Q, or someone Q names, asks NSH's maintainers for the list of crates in `nsh.<digest>.wasm` and the origin and licence of the two `.bin` files, ideally as a file in each release as NSH already does for the JavaScript packages. Until the answer, builds for trials ship with the gap stated; the first public release waits for it.

Since 2026-11-30 this gap is one item of the list of what to report to NSH, with the gaps that step F2 met: [[what-to-report-to-nsh]].

Noted on 2026-12-02: step F4 of [[keys-and-sign-in]] packages the macOS app, which holds NSH's native runtime. That is a second thing that ships with code of NSH's whose licences this page asks about.

## Answer
