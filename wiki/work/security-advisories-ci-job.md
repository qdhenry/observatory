---
title: "Security advisories: a daily CI job"
type: work-item
project: observatory
status: done
plan: "[[install-and-claim]]"
owner: Q
started: 2026-11-28
finished: 2026-11-28
refs:
  - .github/workflows/advisories.yml
  - scripts/ci-install-cargo-deny.sh
  - .github/workflows/rust.yml
  - deny.toml
  - README.md
  - CLAUDE.md
created: 2026-11-28
updated: 2026-11-29
sources:
  - https://embarkstudios.github.io/cargo-deny/checks/advisories/cfg.html
  - https://rustsec.org/
  - https://github.com/rustsec/advisory-db
related:
  - "[[install-and-claim]]"
  - "[[dependency-licences-and-advisories]]"
  - "[[security-advisories-check]]"
  - "[[licence-check-in-the-gate]]"
  - "[[github-actions-startup-failure]]"
  - "[[ci-paused-on-github]]"
  - "[[database-and-the-gate]]"
tags:
  - security
  - dependencies
  - ci
---

## What was done

CI now compares every dependency with the public list of known security problems in Rust crates. This carries out decision 3 of [[dependency-licences-and-advisories]], which answered [[security-advisories-check]]. It is not a step of the [[install-and-claim|phase 2 plan]]; it came out of step A1 ([[licence-check-in-the-gate]]).

- **When it runs.** On a push to `main` or a pull request that changes `Cargo.lock`, `deny.toml`, the install script, `scripts/lint.sh` or the workflow itself. Once a day at 06:23 UTC on `main`. By hand from the Actions page.
- **Not in the gate.** The check downloads the list, and its answer changes on the day a new problem is published. The gate stays offline and gives the same result every time.
- **The rules,** in the `[advisories]` table of `deny.toml`:

  | Case | Result |
  | --- | --- |
  | A known vulnerability, anywhere among the dependencies | Fails |
  | An unsound crate, anywhere | Fails |
  | A version its author withdrew from crates.io | Fails |
  | An unmaintained crate | Fails only when one of our own crates depends on it directly |
  | An ignored advisory | None today. An entry needs a reason and Q's agreement, and it fails again once a fixed version can be reached |

- **One install script.** `scripts/ci-install-cargo-deny.sh` installs `cargo-deny` on a runner for both workflows and holds the checksum. The steps were inside `rust.yml` until this change.

By hand: `cargo-deny --locked --workspace check advisories`.

## Changes

Committed together with [[licence-check-in-the-gate]].

| File | Change |
| --- | --- |
| `.github/workflows/advisories.yml` | New. The job |
| `scripts/ci-install-cargo-deny.sh` | New. Installs the pinned `cargo-deny` and checks its SHA-256 |
| `.github/workflows/rust.yml` | Its install step calls the script |
| `deny.toml` | The `[advisories]` table |
| `README.md`, `CLAUDE.md` | The command, and the rule for ignoring an advisory |

## Verification

- The check passes on the repository: "advisories ok". The workspace has no third-party dependency yet.
- With the repository's own `deny.toml`, scratch packages failed as they should:

  | Scratch dependency | Result |
  | --- | --- |
  | `regex` 1.5.4 | Fails as a vulnerability, RUSTSEC-2022-0013 |
  | `atty`, through `colored` | Fails as unsound, RUSTSEC-2021-0145 |
  | `libc` 0.2.165 | Fails as withdrawn |
  | `instant`, direct | Fails as unmaintained, RUSTSEC-2024-0384 |
  | `instant`, through `parking_lot` | Passes, as the rule intends |

- Both workflow files parse. The install script's download, checksum and unpacking were run on a Mac with its platform check lifted in a scratch copy. The real script refuses a Mac in one sentence.
- The licence check's self-test (52 tests) and the gate still pass with the new table.

- After the push, the steps of both workflows were run in an `ubuntu:24.04` container for x86-64 from commit `32b564f`. The install script verified the checksum and printed `cargo-deny 0.22.2`, the gate passed, and the advisories check downloaded the list (1,566 advisories) and printed "advisories ok". With one character of the checksum changed the script stopped before unpacking, and on arm64 it refused in one sentence.

Not verified: the two workflows on GitHub's runner, the daily schedule and the path filters. GitHub ends every run of this repository with "startup failure" since the push, also when the job is started by hand. The cause is the GitHub account's billing: [[github-actions-startup-failure]].

## Deviations from the plan

None. The work has no plan step; Q's decision defines it.

## Follow-ups

- The job does not run while CI is paused (Q's decision of 2026-11-28, [[ci-paused-on-github]]). Until CI is back, run `cargo-deny --locked --workspace check advisories` by hand when dependencies change.
- A failed daily run means a dependency needs an update, even when nobody changed the repository. GitHub sends the failure to the person who last changed the schedule.
- When phase 2 adds its crates (steps A3 and A4), the first runs may fail on advisories that already exist for them. Each is fixed by an update, or ignored with a reason and Q's agreement. For step A4's crates, the check run by hand on 2026-11-29 gave "advisories ok" ([[database-and-the-gate]]).
