---
title: "Licence check in the gate"
type: work-item
project: observatory
status: done
plan: "[[install-and-claim]]"
owner: Q
started: 2026-11-28
finished: 2026-11-28
refs:
  - deny.toml
  - THIRD-PARTY-NOTICES.md
  - scripts/check_licences.py
  - scripts/tests/test_check_licences.py
  - scripts/lint.sh
  - .github/workflows/rust.yml
  - README.md
  - CLAUDE.md
created: 2026-11-28
updated: 2026-12-02
sources:
  - https://embarkstudios.github.io/cargo-deny/checks/licenses/cfg.html
  - https://github.com/EmbarkStudios/cargo-deny/releases/tag/0.22.2
  - https://www.mozilla.org/en-US/MPL/2.0/
  - https://www.mozilla.org/en-US/MPL/2.0/FAQ/
  - https://github.com/actions/runner-images/blob/main/images/ubuntu/Ubuntu2404-Readme.md
related:
  - "[[install-and-claim]]"
  - "[[install-and-claim-decisions]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[zlib-licence-for-foldhash]]"
  - "[[licence-texts-in-what-we-ship]]"
  - "[[security-advisories-check]]"
  - "[[dependency-licences-and-advisories]]"
  - "[[security-advisories-ci-job]]"
  - "[[github-actions-startup-failure]]"
  - "[[ci-paused-on-github]]"
  - "[[database-and-the-gate]]"
  - "[[back-end-gate]]"
  - "[[deploy]]"
  - "[[licences-of-what-phase-3-adds]]"
  - "[[small-choices-left-by-phase-2]]"
tags:
  - licence
  - gate
  - ci
  - phase-2
---

## What was done

The gate now checks the licence of every dependency. This carries out step A1 of the [[install-and-claim|phase 2 plan]], and it enforces decision 5 of [[install-and-claim-decisions]] and choice 15 of [[install-and-claim-technical-choices]].

- **The list.** `deny.toml` allows MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, Unicode-3.0, Unicode-DFS-2016 and, since Q's decision of the same day ([[dependency-licences-and-advisories]]), Zlib. "BSD" and "Unicode" are not licence identifiers, so each is spelled out as the two identifiers in use.
- **MPL-2.0, one crate at a time.** MPL-2.0 is not in the general list. Each MPL-2.0 crate needs one line in `deny.toml` with its exact version. That line is what puts the crate into `THIRD-PARTY-NOTICES.md`, so a crate cannot use MPL-2.0 without its notice.
- **The notices file is generated.** `scripts/check_licences.py` writes `THIRD-PARTY-NOTICES.md` from `deny.toml` and `Cargo.lock`: the crate, its exact version, where the source of that version is, and the project's home. The gate fails when the file on disk differs. Today the file says that no crate is under MPL-2.0.
- **What is checked.** Every workspace member, every feature, every target platform, and the crates that only tests or build scripts use.
- **The gate.** `scripts/lint.sh` has a "Licences" step before Clippy. It needs `cargo-deny` at exactly the version the script pins (0.22.2) and Python 3.11 or newer, and it says what to install when either is missing.
- **CI.** The workflow installs `cargo-deny` from the pinned release file and checks its SHA-256 before use. It reads the version from `scripts/lint.sh`, so the version is pinned in one place. The install steps moved into `scripts/ci-install-cargo-deny.sh` the same day, when a second workflow needed them ([[security-advisories-ci-job]]).
- **The self-test.** `scripts/tests/test_check_licences.py` runs in the gate after the check. It builds small workspaces in a temporary folder, gives each the repository's real `deny.toml`, and proves that the check fails when it should.

To add an MPL-2.0 crate: add `{ crate = "name@1.2.3", allow = ["MPL-2.0"] }` to `exceptions` in `deny.toml`, run `python3 -I scripts/check_licences.py --write-notices`, then run the gate.

## Changes

Not committed when this page was written; the commit that adds this page carries all of them.

| File | Change |
| --- | --- |
| `deny.toml` | New. The licence list and the settings of the check |
| `scripts/check_licences.py` | New. The licence step: checks `deny.toml`, runs `cargo-deny`, writes or checks the notices |
| `THIRD-PARTY-NOTICES.md` | New. Written by the script |
| `scripts/tests/test_check_licences.py` | New. 52 tests |
| `scripts/lint.sh` | The "Licences" step, the version pin, and a fix: the script now ignores `CDPATH` |
| `.github/workflows/rust.yml` | A step that installs `cargo-deny` with a checksum |
| `README.md` | What you need, the commands, and the layout table (which also still said 13 screens and that plans live in `plans/`) |
| `CLAUDE.md` | The gate's steps and needs, and how to add an MPL-2.0 crate |
| `.gitignore` | `__pycache__/` |

## Verification

- **The plan's check.** "The gate fails on a test crate with a licence outside the list, and fails when an MPL-2.0 crate is missing from the notices." Both are tests in the self-test, so the gate proves them on every run: a GPL-3.0 dependency fails as a normal, test-only, build-only and optional dependency, and an MPL-2.0 crate fails until `--write-notices` has named it.
- **The gate.** `./scripts/lint.sh` ends with "The gate passed." on macOS. The self-test runs 52 tests in about 2 seconds.
- **Linux.** In an `ubuntu:24.04` container for x86-64, the workflow's install step verified the checksum and printed `cargo-deny 0.22.2`, and the gate passed. The suite gives the same result with the network switched off.
- **An attack on the check.** A separate testing agent tried to get a forbidden licence, or an MPL-2.0 crate with no notice, through the gate without touching the scripts. It found five defects, each now fixed and covered by a test:
  1. Settings written above the first table of `deny.toml` could hide a crate from the check.
  2. A cargo alias named `deny` could stand in for `cargo-deny`.
  3. A file named `tomllib.py` beside the script could stand in for Python's own module.
  4. A crate whose version differs only after a `+` was left out of the notices.
  5. Two failures printed a Python error trace in place of a sentence.
- **Weakening the check.** The testing agent weakened `deny.toml` and the script in 35 ways in scratch copies. The self-test noticed all 35.
- **The plan's crates, tried against the list.** The crates that phase 2 names were resolved in a scratch package (378 third-party packages) and checked with this list:

  | Result | Crates |
  | --- | --- |
  | Rejected, no way around | `foldhash` 0.2.0 (zlib licence), which `sqlx` always needs. Q then added the zlib licence: [[zlib-licence-for-foldhash]] |
  | Rejected, avoidable | `webpki-roots` (`CDLA-Permissive-2.0`), only when `sqlx` uses rustls with bundled root certificates. `ar_archive_writer` (`Apache-2.0 WITH LLVM-exception`), only with the `format` feature of `ts-rs` |
  | MPL-2.0, will need a line each | `webauthn-rs`, `webauthn-rs-core`, `webauthn-rs-proto`, `webauthn-attestation-ca` (all 0.6.2), `crypto-glue` 0.2.3, and for tests `webauthn-authenticator-rs` 0.6.2 |

- **After the push.** The steps of `rust.yml` were run once more in the container from commit `32b564f`, with the install script in its final place: the checksum matched, and the gate passed.

Not verified: the workflow on GitHub's own runner. The push of `32b564f` started no run at all. GitHub ends every run of this repository with "startup failure", also a re-run of the run that passed for the commit before, so the cause is outside these files. It is the GitHub account's billing: [[github-actions-startup-failure]].

## Deviations from the plan

- **MPL-2.0 is not in the general list.** The plan's step said `deny.toml` "allows MIT, Apache-2.0, BSD, ISC, Unicode and MPL-2.0". MPL-2.0 is allowed one crate at a time, because that is the only way the check can know which crates the notices must name.
- **The notices file is generated, not written by hand.** A file written by a script cannot leave a crate out.
- **The gate needs Python 3.11 or newer.** The accepted choice named only `cargo-deny`. Reading `deny.toml` needs a TOML reader, and Python's standard library has one from 3.11. CI has 3.12. The Python that ships with macOS is 3.9, and the script says so in one sentence.
- **The `cargo-deny` version is exact.** The gate refuses any other version, so a developer's machine and CI run the same check.
- **Tests' dependencies are checked too.** `cargo-deny` skips them by default. The licence rule has no exception for tests.
- **Stricter than asked.** The script accepts only the settings it knows in `deny.toml`, and it refuses a second exceptions file that `cargo-deny` would read without saying so. A line may allow MPL-2.0 only. Any other licence is a change of the rule, which only Q makes.

## Follow-ups

- Q answered the three questions this work raised on 2026-11-28 ([[dependency-licences-and-advisories]]):
  - [[zlib-licence-for-foldhash]]: the zlib licence joins the list, so step A4 is not blocked.
  - [[licence-texts-in-what-we-ship]]: step B3 generates the file with the other licences' texts.
  - [[security-advisories-check]]: a separate CI job, built the same day ([[security-advisories-ci-job]]).
- Step A4: give `sqlx` no TLS feature, or a `-native-roots` one. Step F1: leave the `format` feature of `ts-rs` off. Done for A4 on 2026-11-29: `sqlx` has no TLS feature, and the licence check passes with its 100 packages ([[database-and-the-gate]]).
- CI on GitHub is paused since 2026-11-28 by Q's decision ([[ci-paused-on-github]]). The gate on the developer's machine is the check, and the workflow has still never run on GitHub's own runner.
- Known limit: a line in `deny.toml` for a crate that offers MPL-2.0 beside another allowed licence (for example `MIT OR MPL-2.0`) is accepted, and the notices then name a crate that did not need MPL-2.0. The line is not needed for such a crate, so do not add one.
- Known limit: the check trusts the licence a crate states. A person who can change files in the repository can also change the gate; review is the defence.
- `scripts/tests/.gitignore` repeats the `__pycache__/` entry of the root `.gitignore`. A shell guard on Q's machine refuses to delete a file of that name, so it stays until someone deletes it by hand. Asked of Q since 2026-12-02 ([[small-choices-left-by-phase-2]], row 9).
