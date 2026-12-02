---
title: "CI on GitHub is paused until Q turns it on again"
type: decision
project: observatory
status: accepted
decided-date: 2026-11-28
decided-by: Q
supersedes:
created: 2026-11-28
updated: 2026-11-29
sources:
  - https://github.com/qdhenry/observatory/actions/runs/46198672958
  - https://docs.github.com/en/actions/how-tos/manage-workflow-runs/disable-and-enable-workflows
  - https://docs.github.com/en/rest/actions/permissions
  - .github/workflows/rust.yml
  - .github/workflows/advisories.yml
  - scripts/lint.sh
  - scripts/gate-in-linux.sh
related:
  - "[[setup-code-screen]]"
  - "[[first-account-with-a-passkey]]"
  - "[[database-and-the-gate]]"
  - "[[audit-log]]"
  - "[[back-end-gate]]"
  - "[[install-and-claim]]"
  - "[[github-actions-startup-failure]]"
  - "[[licence-check-in-the-gate]]"
  - "[[security-advisories-ci-job]]"
  - "[[dependency-licences-and-advisories]]"
  - "[[server-skeleton]]"
  - "[[host-tool]]"
  - "[[setup-codes-and-claim]]"
  - "[[app-shell]]"
  - "[[images-and-start]]"
  - "[[setup-state]]"
  - "[[install-proven-on-x86-64]]"
  - "[[sign-in-and-out]]"
  - "[[account-screen]]"
  - "[[emergency-rule]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[sign-in-screen]]"
  - "[[what-comes-after]]"
  - "[[app-tests-in-a-real-browser]]"
tags:
  - ci
  - github
  - gate
---

## Context

After step A1 was pushed on 2026-11-28, GitHub started no workflow run for the repository. Its message names the account's billing: a failed payment or a reached spending limit ([[github-actions-startup-failure]]). Every push then produced a failed run that proved nothing.

Q's words on 2026-11-28: "Disable the CI in github until I say to re-enable later so we are not blocked by this. I'm concerned with development locally, and test passing locally. I dont need the CI to run on the remote until we are ready".

## Decision

CI on GitHub is off until Q says to turn it on again. Until then the check is the gate on the developer's own machine: `./scripts/lint.sh` must pass before a commit, as before.

It is off in GitHub's settings at two levels. The workflow files in the repository are unchanged.

| Level | State since 2026-11-28 | To turn it on again |
| --- | --- | --- |
| Actions for the whole repository | Disabled | `gh api -X PUT repos/qdhenry/observatory/actions/permissions -F enabled=true -f allowed_actions=all` |
| The workflow "Rust gate" | Disabled | `gh workflow enable rust.yml` |
| The workflow "Security advisories" | Disabled | `gh workflow enable advisories.yml` |

Run the first command first. Nobody turns CI on again without Q's word.

## Options considered

| Option | Why not |
| --- | --- |
| Clear the billing now and keep CI running | Q's choice is to work locally for now. The billing is Q's to clear, when CI is wanted again |
| Leave CI on and ignore the failed runs | Every push fails and sends a notice, and a failed mark says nothing about the commit |
| Disable only the two workflows | A workflow file added later would run, and fail, as soon as it is pushed. The repository-wide switch covers it |
| Remove the workflow files | They are finished and proven in a container. Removing them would lose that until someone restores them |

## Consequences

- No run starts on a push, on the daily schedule or by hand. A manual start is refused with "Cannot trigger a 'workflow_dispatch' on a disabled workflow".
- Plan steps whose check names CI are checked on the developer's machine until CI is back. For [[install-and-claim]] these are A4 ("CI passes on the Ubuntu runner"), B4 and G1. The stand-in for the Ubuntu runner is an `ubuntu:24.04` container. Since 2026-11-29 `scripts/gate-in-linux.sh` runs the workflow's steps in it ([[back-end-gate]]), on the machine's own processor type. On Q's Mac, which has Apple silicon, that is Linux for arm64. Was "an `ubuntu:24.04` container for x86-64, as used for step A1" until 2026-11-29; the runs of step A1 in such a container passed.
- Found in step A4 on 2026-11-29 ([[database-and-the-gate]]): an x86-64 container on Q's Mac runs under an emulator, and two older tests of the server program fail there for reasons of the emulator (open files the emulator needs, and reads it cuts short). So the stand-in proves Linux, not x86-64.
- Step A5 on 2026-11-29 ([[audit-log]]): its check names no CI, but the full gate ran in the same container too, on Linux for arm64, and passed. Its x86-64 run is owed as well, at the first run on GitHub's runner. A fault that shows only on x86-64 stays hidden until CI returns, and the first run on GitHub's x86-64 runner after that is owed for A4 and every later step.
- Steps B1, B2, C1, C2 and F1 on 2026-11-29 ([[host-tool]], [[setup-codes-and-claim]], [[app-shell]]): the full gate on their merged branch passed on Q's Mac and in the same container, on Linux for arm64. The container caught a fault the Mac could not: clippy refused a conversion of a file mode on Linux only. Its x86-64 run is owed as well. The CI workflow gained a step that installs `nsh`; it has not run.
- The security advisories check no longer runs once a day. Steps B1, B2, C1, C2 and F1 added crates on 2026-11-29 (`argon2`, `libc`, `zeroize`, `p256`, `p384`, `pkcs1`, `pkcs8`, `sec1`, `x509-cert`, `rustix`, and `rcgen` and `ts-rs` for the tests), and no record says the check ran by hand for them. Run `cargo-deny --locked --workspace check advisories` by hand when dependencies change.
- The two workflows have still never run on GitHub's own runner. When CI comes back, the first passing runs close that gap for [[licence-check-in-the-gate]] and [[security-advisories-ci-job]].
- Before CI is turned on, the account's billing must be cleared, or every run fails as before.
- Two runs of "Security advisories" stand as "queued" (46215171882 and 46215181887). They were started while this was being set up, hold no job, and GitHub refuses to cancel them. They may start when CI is turned on again; that is harmless.
