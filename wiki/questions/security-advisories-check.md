---
title: "Should CI also check dependencies for known security advisories?"
type: question
project: observatory
status: answered
priority: P2
owner: Q
created: 2026-11-28
updated: 2026-11-28
sources:
  - https://embarkstudios.github.io/cargo-deny/checks/advisories/index.html
  - https://rustsec.org/
  - deny.toml
  - scripts/lint.sh
  - .github/workflows/rust.yml
related:
  - "[[install-and-claim]]"
  - "[[licence-check-in-the-gate]]"
  - "[[security-advisories-ci-job]]"
  - "[[dependency-licences-and-advisories]]"
tags:
  - security
  - dependencies
  - ci
---

## Question

Step A1 put `cargo-deny` into the gate for licences ([[licence-check-in-the-gate]]). The same tool can compare `Cargo.lock` with the RustSec list of known security problems in crates. Should that check run, and where?

## Why it matters

[[install-and-claim|Phase 2]] adds about 330 third-party crates, among them the ones that guard the first admin account: the passkey library, the password hash and the session code. Today nothing tells us when one of them gets a published security problem.

The check differs from the others in the gate in two ways. It needs the network, because it downloads the list. And its result can change overnight without any change to the repository, when a new problem is published.

| Option | Effect |
| --- | --- |
| A separate CI job: on every change to `Cargo.lock`, and once a day on `main` | A new problem shows up within a day. The gate on a developer's machine stays offline and gives the same result every time. About one hour of work |
| Inside the gate | Every commit is checked. The gate then needs the network, and an unrelated commit can fail on a problem published that morning |
| No check for now | No work. A known problem in a dependency goes unnoticed until someone reads about it |

Claude recommends the first option.

## Answer

Q decided on 2026-11-28: a separate CI job, on every change to `Cargo.lock` and once a day on `main`. It is decision 3 of [[dependency-licences-and-advisories]].

Built the same day: [[security-advisories-ci-job]].

