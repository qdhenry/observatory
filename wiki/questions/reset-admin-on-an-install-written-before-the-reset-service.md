---
title: "What does observatory reset-admin do on an install whose files were written before the reset service existed?"
type: question
project: observatory
status: open
priority: P3
owner: Q
created: 2026-12-01
updated: 2026-12-02
sources:
  - crates/observatory-cli/templates/compose.yaml
  - crates/observatory-cli/src/start.rs
  - crates/observatory-cli/src/running.rs
  - crates/observatory-cli/src/record.rs
  - crates/observatory-server/migrations/0006_reset_code.sql
related:
  - "[[phase-2-open-points]]"
  - "[[install-guide]]"
  - "[[install-and-claim]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[reset-choices]]"
  - "[[host-name-change-through-the-host-tool]]"
  - "[[observatory-cli]]"
  - "[[deploy]]"
  - "[[database]]"
  - "[[browser-test-of-the-install]]"
  - "[[logs-lost-at-a-second-install-run]]"
  - "[[keys-and-sign-in]]"
  - "[[who-starts-and-looks-after-the-vault]]"
tags:
  - install
  - host-tool
  - upgrades
  - phase-2
---

## Question

Since step D4, `observatory reset-admin` makes the reset code in a one-off container of the service `reset`, which the container file names since 2026-12-01 ([[reset-of-the-first-org-admin]]; choice 41 of [[reset-choices]], proposed). An install whose `compose.yaml` was written before that has no such service. Its database has no table `reset_code` either, until migration 6 has run.

What does `reset-admin` do there, what does it say, and what is the way to make it work?

## Why it matters

No release has gone out, so the only installs of this kind are trials on developers' machines. But the same gap opens at every later version that adds a service or a migration: upgrades are not in phase 2, and the plan says only that the install's layout must not block them.

What the code says on 2026-12-01, by Claude's reading; none of it was run:

| Part | What happens on an older install |
| --- | --- |
| The command | `docker compose run --rm --no-deps -T reset admin reset-admin …` fails, because the file has no service `reset`. The host tool says "No reset code was made (…); fix that, then run … reset-admin again.", with Docker's reason in the brackets |
| The sentence | It names no fix. A person cannot tell from it that the files are older than the tool |
| The way that should work | `observatory install --rewrite-files`, with the same answers and the new tool and images: it writes every file again and keeps the passwords and the project, runs `admin migrate`, which adds migration 6, and makes every container again. Then `reset-admin` |
| The record | `install.toml` holds the version of the tool that wrote the files, and a file version. The file version did not change with the new service, so the tool cannot tell an older container file from a current one by the record |

| Option | Cost |
| --- | --- |
| Leave it, and say in the install guide that `--rewrite-files` comes first after a new version of the tool | A person who skips the guide gets Docker's reason and no fix |
| The host tool checks that the container file names the service before it runs the command, and says to run the install again with `--rewrite-files` | A small check and one sentence, with its test |
| Raise the record's file version when the container file gains a service, and let every command name the fix for an older record | A rule for every later change of the files; it is the start of an upgrade path, which belongs to the phase that builds upgrades |

It blocks nothing in phase 2. It concerns the install guide of step G2 and the phase that builds upgrades.

**Since step G1, on 2026-12-01** ([[browser-test-of-the-install]]). `observatory install --rewrite-files` has now run on a claimed install: the browser test runs it a second time, as for an upgrade, and it passes there. That install's files were written by the same version of the tool, so the case of this question, files older than the tool, is still not run. The run showed one more cost of the way that should work: it makes every container anew, and their earlier logs are gone ([[logs-lost-at-a-second-install-run]]).

## Answer

