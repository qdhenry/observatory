---
title: "Why does GitHub refuse to start any workflow run for this repository?"
type: question
project: observatory
status: answered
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
  - "[[phase-2-open-points]]"
  - "[[install-and-claim]]"
  - "[[licence-check-in-the-gate]]"
  - "[[security-advisories-ci-job]]"
  - "[[ci-paused-on-github]]"
  - "[[install-proven-on-x86-64]]"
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

Found on 2026-11-28 on the run's page, read in Q's signed-in browser. GitHub's own words, in the "Annotations" box of the run that was started by hand:

> The job was not started because recent account payments have failed or your spending limit needs to be increased. Please check the 'Billing & plans' section in your settings.

So the cause is the billing of the GitHub account that owns the repository, and not the workflow files. Either a payment failed, or the spending limit for Actions is reached.

Only Q can clear it, under "Billing & plans" in the account's settings. CI stays blocked until then. After that, start "Security advisories" by hand and re-run "Rust gate"; the first passing runs are the proof on GitHub's own runner that [[licence-check-in-the-gate]] and [[security-advisories-ci-job]] still lack.

Q then decided, the same day, to pause CI on GitHub and work with the local gate until CI is wanted again: [[ci-paused-on-github]]. The billing still has to be cleared before CI is turned on.

The run for the push itself shows no message. Its page says only "BuildFailed" and "The workflow file could not be found", because GitHub made no run for either workflow.

