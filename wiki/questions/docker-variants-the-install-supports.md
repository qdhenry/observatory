---
title: "Does the install support rootless Docker, remapped user ids and the snap package of Docker?"
type: question
project: observatory
status: open
priority: P3
owner: Q
created: 2026-11-29
updated: 2026-12-02
sources:
  - crates/observatory-cli/src/checks.rs
  - crates/observatory-cli/src/layout.rs
related:
  - "[[phase-2-open-points]]"
  - "[[install-guide]]"
  - "[[install-and-claim]]"
  - "[[observatory-cli]]"
  - "[[host-tool]]"
  - "[[host-tool-choices]]"
  - "[[browser-test-of-the-install]]"
  - "[[browser-test-choices]]"
tags:
  - install
  - host-tool
  - docker
  - phase-2
---

## Question

The host tool refuses three ways of running Docker today. Should a later version support any of them, and which first?

| Refused | Its sentence says why |
| --- | --- |
| Rootless Docker | "the containers would see the install's password files under other user ids and could not read them; the install does not support rootless Docker yet" |
| Remapped user ids (`userns-remap`) | The same reason: "the install does not support remapped ids yet" |
| The snap package of Docker | "which is confined and cannot mount the install's files from most folders"; it says to install Docker Engine from Docker's own packages |

## Why it matters

Each is a way some companies run Docker on purpose, for safety or by their distribution's default. An install on such a server stops at the first check, with a sentence that names the fix: run Docker Engine as root, without remapped ids, from Docker's packages ([[observatory-cli]]).

The reason for the first two lies in how the passwords are handed over: each password file belongs to the server's user, 65532, with mode 0400, and the containers see each file with its owner ([[host-tool-choices]], choice 29). Under rootless Docker or remapped ids, the user 65532 inside a container is another user on the server, and cannot read the file. Claude's reading: supporting them means writing the files for the mapped id, which the tool would have to learn from Docker and the system.

The snap package is confined, and cannot mount the install's files from most folders, so the containers would not get their files.

Nothing in phase 2 of [[install-and-claim]] needs them. Step B5 tries one real server, which Q provides.

**Since step G1, on 2026-12-01** ([[browser-test-of-the-install]]). The browser test of the installed product needs a Docker with root rights for a reason of its own: its helper container mounts Docker's own containers folder, to copy the files of the one-off containers. By the code, the test stops under a Docker without root rights with a sentence that names that folder; this was not tried. It is a limit of the test, not of the install.

## Answer
