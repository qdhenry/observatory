---
title: "Should the host tool pin the server image it was built with, as it pins Caddy and PostgreSQL?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-11-29
updated: 2026-12-02
sources:
  - crates/observatory-cli/src/start.rs
  - crates/observatory-cli/src/templates.rs
  - deploy/build.sh
related:
  - "[[phase-2-open-points]]"
  - "[[install-guide]]"
  - "[[install-and-claim]]"
  - "[[observatory-cli]]"
  - "[[deploy]]"
  - "[[images-and-start]]"
  - "[[images-and-start-choices]]"
  - "[[repository-public-date]]"
  - "[[keys-and-sign-in]]"
tags:
  - install
  - security
  - build
  - phase-2
---

## Question

The host tool pins the Caddy and PostgreSQL images: it checks each against five ids it holds, and refuses any other. It does not pin the server's image: it only checks that Docker has `observatory-server:<version>` (or the image `--server-image` names). The images file is checked against `SHA256SUMS` beside it, but both come from the same folder.

So nothing stops someone who can replace both the images file and `SHA256SUMS` from getting a tampered server image installed. Should the host tool pin the server image it was built with, by digest, as it pins the others?

## Why it matters

The server holds the database's application password and every record. The install's other checks assume that its image is the one that was built and checked. The risk arises wherever the files travel between the build and the server: a shared folder, a download, a copy by someone else. Step B5 of [[install-and-claim]] is the first install from copied files; a public download makes it general ([[repository-public-date]]).

| Option | Effect |
| --- | --- |
| Pin it: the build writes the server image's digest into the host tool | A tampered image is refused, as a wrong Caddy is. Each host tool works with one build of the server only, so the tool and the image must be built and shipped together, and `--server-image` with another image would need a way to say so |
| Sign the files, and the tool checks the signature | Ties the tool to a key, not to one build. Needs a key, its keeping, and a step to sign; more work than this phase planned |
| Keep it as it is | `SHA256SUMS` catches a damaged copy, not a replaced one. The person must trust the place the files came from |

Claude's recommendation: pin it, because the build already makes the tool and the image together (`deploy/build.sh`), and the cost of one tool per build is small while there is no public download. Choice 32 of [[images-and-start-choices]] records the present behaviour.

## Answer
