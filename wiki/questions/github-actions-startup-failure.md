---
title: "Why does GitHub refuse to start any workflow run for this repository?"
type: question
project: observatory
status: open
priority: P1
owner: Q
created: 2026-11-28
updated: 2026-11-28
sources:
  - https://github.com/qdhenry/observatory/actions/runs/46198551220
  - https://github.com/qdhenry/observatory/actions/runs/46198672958
  - https://github.com/qdhenry/observatory/actions/runs/46180447252
  - .github/workflows/rust.yml
  - .github/workflows/advisories.yml
related:
  - "[[install-and-claim]]"
  - "[[licence-check-in-the-gate]]"
  - "[[security-advisories-ci-job]]"
tags:
  - ci
  - github
---

## Question

Since 2026-11-28, 22:49 UTC, every workflow run in the repository ends at once with "startup failure" and no job. What does GitHub give as the reason, and what clears it?

What was seen:

| Run | Result |
| --- | --- |
| The push of commit `32b564f` | One run with no name and the path "BuildFailed". Neither workflow started |
| "Security advisories", started by hand three times | Startup failure each time |
| A re-run of the run that passed for the commit before, `6ddf136`, with that commit's own workflow file | Startup failure. That run passed at 19:18 UTC the same day |

GitHub's interface for programs gives no reason: the runs have no job, no log and no annotation. The run's page in the browser shows the reason, and only a signed-in person can open it.

## Why it matters

No CI run can prove anything until this is cleared. Step A4 of [[install-and-claim]] has "CI passes on the Ubuntu runner" as its check, and steps B4 and G1 run in CI.

The cause is very likely outside the workflow files:

- The re-run of an older commit fails the same way, with a workflow file that passed three and a half hours earlier.
- Both files pass `actionlint` and hold only plain characters. The pinned checkout commit is the real `v7.0.1`.
- GitHub's status page reported no incident.
- The repository's settings allow Actions and all actions.

That leaves the account: used-up included minutes for private repositories, a spending limit, a failed payment, or a restriction on the account. Reading the billing figures needs a permission the command-line sign-in on Q's Mac does not have.

Until it is cleared, the Linux proof is a container: the steps of both workflows were run on `ubuntu:24.04` for x86-64 from commit `32b564f`, and both passed ([[licence-check-in-the-gate]], [[security-advisories-ci-job]]).

A side effect of the diagnosis: the re-run changed the recorded result of the run for `6ddf136` from success to startup failure. The commit itself passed.

## Answer

