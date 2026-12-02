---
title: "Should an install keep its containers' logs when observatory install --rewrite-files runs again?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-12-02
updated: 2026-12-02
sources:
  - scripts/browser_test.py
  - crates/observatory-cli/templates/compose.yaml
  - crates/observatory-cli/src/start.rs
related:
  - "[[phase-2-open-points]]"
  - "[[install-guide]]"
  - "[[install-and-claim]]"
  - "[[browser-test-of-the-install]]"
  - "[[browser-test-choices]]"
  - "[[observatory-cli]]"
  - "[[deploy]]"
  - "[[reset-admin-on-an-install-written-before-the-reset-service]]"
  - "[[spec-q20-audit-records-system-logs-traces]]"
  - "[[keys-and-sign-in]]"
  - "[[who-starts-and-looks-after-the-vault]]"
tags:
  - install
  - logs
  - upgrade
  - phase-2
---

## Question

A second run of `observatory install --rewrite-files` makes every container anew, the database's too. The logs that Docker kept of the earlier containers are gone with them. Should the install keep those logs, and if so, how?

## Why it matters

Found in step G1 of [[install-and-claim]] on 2026-12-01 ([[browser-test-of-the-install]]). The browser test runs the install a second time, as for an upgrade, and had to search the logs before that run: after it, the logs of the claim, the sign-ins and the reset no longer exist.

What the code says:

| Part | Fact |
| --- | --- |
| The logs | Every service but `reset` logs with Docker's `local` driver (`crates/observatory-cli/templates/compose.yaml`). Docker keeps such a log with the container, and removes it with the container |
| The second run | After `--rewrite-files` the host tool starts the containers with `--force-recreate`, so that each written file reaches its container ([[observatory-cli]]) |
| What survives | The database's volume, and so the accounts, the sessions and the audit log. The test proves that a signed-in browser is still signed in after the second run |
| What is lost | The log lines of the server, the front and the database from before the run |

`--rewrite-files` is the way to finish a start that failed half-way, and the way that an install gets new files after a new version of the tool ([[reset-admin-on-an-install-written-before-the-reset-service]]). So the moment a person most wants the earlier log lines, to see why a start failed or what happened before an upgrade, is the moment the command removes them. The audit log is not touched: it is in the database.

The spec's question on how long system logs are kept is open ([[spec-q20-audit-records-system-logs-traces]]). An answer there that names a time for system logs cannot be met by logs that a rerun removes.

| Option | Cost |
| --- | --- |
| Leave it, and say so in the install guide of step G2: copy the logs with `docker compose logs` before a second run | A person who skips the guide loses the lines |
| The host tool saves the containers' logs into the install's folder before it makes the containers anew | Files that grow, with a rule for how many to keep. The server logs a request's path only, so the files hold no secret by the rules of today; the browser test would have to search them too |
| The containers log to a place that outlives them, such as the machine's journal or a volume | A change to the container file and to what an install needs of the machine. It belongs with the phase that builds upgrades and log handling |
| Make anew only the containers whose files changed | The host tool would have to know which did. A container that keeps an old file is the fault that `--force-recreate` was added against |

It blocks nothing in phase 2. It concerns the install guide of step G2, and the phase that builds upgrades.

## Answer

