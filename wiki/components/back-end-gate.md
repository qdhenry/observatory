---
title: "The back-end gate: scripts/lint.sh"
type: component
project: observatory
status: active
paths:
  - scripts/lint.sh
  - scripts/with-test-database.sh
  - scripts/with-test-database.py
  - scripts/check_suppressions.py
  - scripts/check_licences.py
  - scripts/check_generated_types.py
  - scripts/check_licence_texts.py
  - scripts/ci-install-cargo-deny.sh
  - scripts/tests/
  - scripts/gate-in-linux.sh
  - deny.toml
  - .github/workflows/rust.yml
  - .github/workflows/advisories.yml
  - .github/workflows/install.yml
  - scripts/tests/test_browser_test.py
owner: Q
created: 2026-11-29
updated: 2026-12-03
sources:
  - scripts/tests/test_check_licence_texts.py
  - scripts/tests/test_html_to_text.py
  - scripts/tests/test_merge_images.py
  - scripts/tests/test_fetch_image.py
  - scripts/tests/test_deploy_scripts.py
  - scripts/test-install.sh
  - scripts/lint.sh
  - scripts/with-test-database.sh
  - scripts/with-test-database.py
  - scripts/tests/test_with_test_database.py
  - scripts/check_generated_types.py
  - scripts/tests/test_check_generated_types.py
  - scripts/gate-in-linux.sh
  - .github/workflows/rust.yml
  - crates/observatory-cli/src/templates.rs
  - crates/observatory-cli/tests/real_tools.rs
  - app/nsh.json
  - README.md
  - CLAUDE.md
  - scripts/tests/test_browser_test.py
  - scripts/browser_test.py
  - scripts/check_suppressions.py
  - scripts/check_licences.py
  - scripts/check_licence_texts.py
  - scripts/ci-install-cargo-deny.sh
  - scripts/tests/test_check_suppressions.py
  - scripts/tests/test_check_licences.py
  - deny.toml
  - rust-toolchain.toml
  - .github/workflows/advisories.yml
  - .github/workflows/install.yml
related:
  - "[[the-record]]"
  - "[[phase-2-open-points]]"
  - "[[first-account-with-a-passkey]]"
  - "[[setup-code-screen]]"
  - "[[images-and-start]]"
  - "[[setup-state]]"
  - "[[deploy]]"
  - "[[database]]"
  - "[[database-and-the-gate]]"
  - "[[database-choices]]"
  - "[[observatory-server]]"
  - "[[licence-check-in-the-gate]]"
  - "[[server-skeleton]]"
  - "[[install-and-claim-decisions]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[ci-paused-on-github]]"
  - "[[install-and-claim]]"
  - "[[app]]"
  - "[[app-shell]]"
  - "[[observatory-cli]]"
  - "[[host-tool]]"
  - "[[setup-codes-and-claim]]"
  - "[[nsh-cli-on-linux-ci]]"
  - "[[sign-in-and-out]]"
  - "[[account-screen]]"
  - "[[emergency-rule]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[sign-in-screen]]"
  - "[[what-comes-after]]"
  - "[[app-tests-in-a-real-browser]]"
  - "[[browser-test-of-the-install]]"
  - "[[browser-test-choices]]"
  - "[[browser-test-in-the-gate-or-with-the-install-test]]"
  - "[[app-shell-choices]]"
  - "[[install-proven-on-x86-64]]"
  - "[[keys-and-sign-in]]"
  - "[[licences-of-what-phase-3-adds]]"
  - "[[phase-2-leftovers]]"
  - "[[small-choices-left-by-phase-2]]"
tags:
  - gate
  - ci
  - database
  - phase-2
---

## Purpose

`scripts/lint.sh` is the check that must pass before every commit. Since 2026-11-29 it checks the app and the host tool as well as the server. CI runs the same file when CI is on; it is paused since 2026-11-28 ([[ci-paused-on-github]]). This page says what the gate runs, in which order, what it needs, and how its database step works.

**Checked on 2026-12-02** (step G2 of [[install-and-claim]]). This page was read line by line against `scripts/lint.sh`, the database script and its helper, `scripts/gate-in-linux.sh`, the four check scripts, the files of `scripts/tests/`, `deny.toml` and the three workflows. The gate did not run for that check, and neither did Docker. So each count of tests that this page gives for 2026-12-02 is a count of the `def test_` lines in a file, and each recorded result of a run stays as its record gives it. The sizes of the downloads (about 170 MB, about 9 MB) were not measured again.

The gate gained its licence step in step A1 ([[licence-check-in-the-gate]]), its suppression script in A3 ([[server-skeleton]]), and its database step in A4 ([[database-and-the-gate]]). On 2026-11-29 it gained four steps: the check of Docker's Compose plugin and the Caddy image, for the host tool's tests (steps B1 and B2, [[host-tool]]), and the check of the generated types, the app's type check and the app's tests (step F1, [[app-shell]]). So it checks the app too, not only the back end; the script's own header now says "The gate" (was "The back-end gate" until 2026-11-29). Step B3 added two self-tests to the licence step and a new step, "The images file", for the scripts that build what ships ([[images-and-start]], [[deploy]]). Step G1 added one self-test to "The images file" on 2026-12-01, for the browser test of the installed product ([[browser-test-of-the-install]]).

## Responsibilities

The steps, in the order the gate runs them. The first that fails ends the gate. The last line is "The gate passed." Fourteen steps since step B3 on 2026-11-29; was thirteen earlier that day, and nine before.

| # | Step | What runs |
| --- | --- | --- |
| 1 | Docker is running | `scripts/with-test-database.sh --gate --check`: Docker answers; the PostgreSQL image is downloaded the first time; stopped test databases that killed runs left behind are removed |
| 2 | Docker has what the tests of the host tool need | `docker compose version` answers, else "The gate needs Docker's Compose plugin; install it (the package docker-compose-plugin, or docker-compose-v2 on Ubuntu), then run the gate again." Then the Caddy image that `crates/observatory-cli/src/templates.rs` pins is downloaded, in the open, when it is missing. New on 2026-11-29 |
| 3 | Every crate root forbids unsafe code | Each `lib.rs`, `main.rs` and `src/bin/*.rs` has `#![forbid(unsafe_code)]` |
| 4 | Every crate inherits the workspace lints | Each crate's manifest has `[lints] workspace = true` |
| 5 | No suppression without a reason, and no `#[allow]` | Checks first that `python3` is on the `PATH`. Then `scripts/check_suppressions.py crates`, then its self-test (41 tests) |
| 6 | Licences | `cargo-deny` at exactly 0.22.2, `scripts/check_licences.py`, then its self-test (52 tests). Since step B3 also the self-tests of the build's licence file: `scripts/tests/test_check_licence_texts.py` (23 tests: the file has 23 on 2026-12-02, and the count has been 23 since the fix of 2026-11-30 that is recorded below; this row said 22 until 2026-12-02; 22 since a later change of 2026-11-29, was 21; one checks that `--help` names every part the check requires: the check fails on a crate without its licence and on a file without the fonts or NSH, and `deploy/about.toml` keeps the licence list of `deny.toml`) and `scripts/tests/test_html_to_text.py` (20 tests: text, lists, links and entities come through, and no character of the page is lost) |
| 7 | The images file | `scripts/tests/test_merge_images.py` (13 tests): with small made-up archives, every image and tag of each is in the join, and a tag that two archives give, or a broken archive, is refused with one sentence and leaves no file. New on 2026-11-29 (step B3). Since a later change of 2026-11-29 also `scripts/tests/test_fetch_image.py` (16 tests: against a fake registry on the machine, the download of a pinned image for the other processor type is written as `docker save` writes it, and bytes that do not give their digest or size are refused) and `scripts/tests/test_deploy_scripts.py` (5 tests: the help of `deploy/build.sh` and `scripts/test-install.sh` is whole, and the install test takes Docker Compose by `OLDEST_COMPOSE`) ([[deploy]]). Since step G1 (2026-12-01) `test_deploy_scripts.py` has 7 tests (was 5), and the step also runs `scripts/tests/test_browser_test.py` (62 tests since 2026-12-02, was 58), the self-test of the browser test: without Docker and without a browser, it proves that the search finds each form of a secret and never prints one, that the test says "Install Chromium" when it finds no browser, that it speaks the DevTools protocol on two pipes, that each name of a field or a button it looks for is the text under its key in `app/wording.ts`, and that no script hands a code to a program as an argument ([[browser-test-of-the-install]]) |
| 8 | Clippy | All targets and all features, warnings as errors |
| 9 | Format | `cargo fmt --all -- --check` |
| 10 | Docs | `cargo doc` for the workspace, without the dependencies' pages (`--no-deps`), with private items and all features, warnings as errors |
| 11 | Generated types are current | `scripts/check_generated_types.py`, then its self-test (25 tests). It fails when `app/api/generated/` differs from what the Rust types give, and names the command that puts it right. New on 2026-11-29 |
| 12 | The app type-checks | Checks that `nsh --version` is the one version `app/nsh.json` names, else says how to install it; then `nsh check app`. New on 2026-11-29 |
| 13 | The app's tests pass | `nsh test app`, headless: no browser and no window, so it runs on Linux too. New on 2026-11-29 |
| 14 | Tests | The self-test of the database script, called with `--gate` (44 tests: the file has 44 on 2026-12-02, and the count has been 44 since the fix of 2026-11-30 that is recorded below; this row said 43 until 2026-12-02), then `scripts/with-test-database.sh --gate cargo test --locked --workspace --all-features`. Since 2026-11-29 this also runs the host tool's tests, two of which hand its stored files to the real Docker Compose and Caddy |

Clippy, the docs and the tests use `--locked`, so each fails when `Cargo.lock` is out of date; so does the `cargo test` inside the check of the generated types. `cargo fmt` reads no dependency and takes no `--locked`. Was "Each `cargo` step uses `--locked`" until 2026-12-02. The Python scripts run with `python3 -I`, which keeps Python to its own standard library. The gate calls the licence program as `cargo-deny`, never as `cargo deny`, so that an alias of cargo cannot stand in for it.

The gate does not check security advisories, because that needs the network: `cargo-deny --locked --workspace check advisories` runs by hand while CI is paused. The check that the generated TypeScript types are current is step 11 since step B3 (was step 10 from step F1, and "comes in step F1" before, until 2026-11-29). Since step E1 it also keeps `app/api/generated/setupStateRows.ts` current, the JSON of the four rows of `GET /api/v1/setup` ([[setup-state]]).

**What the gate does not build.** The gate builds no image and runs no install: `deploy/Dockerfile` takes minutes and the network. It runs only the self-tests of the build's scripts, and the licence file is checked inside the build itself. `scripts/test-install.sh` builds the files with `deploy/build.sh`, installs a local trial from them, and checks it; step B4 runs it ([[deploy]]). Since step G1 (2026-12-01) the install test can also drive the trial in a real browser (`scripts/test-install.sh --browser-test`). The gate does not run that either; whether it should is open ([[browser-test-in-the-gate-or-with-the-install-test]]).

**Why the Compose plugin and the Caddy image come early.** The host tool's tests in `crates/observatory-cli/tests/real_tools.rs` read each stored container file with `docker compose config`, and each stored Caddyfile with `caddy fmt` and `caddy validate` in the pinned image. The early step fails with a sentence where the test would fail deep in its output, and it downloads the image in the open, not hidden inside a test. It reads the pin from the host tool's source, the one place that holds it.

**The gate's result on 2026-11-29**, on the branch `integrate-b-c-f1`, on Q's Mac and in the Linux container for arm64, with the same counts on both: the server 115 unit, 22 `binary`, 152 `database`, 29 `http`, 1 `panic`, 4 `panic_process`, 9 `serve` and 32 `settings` tests and 4 doc tests; the host tool 138 unit tests, 3 of the built program and 2 with the real tools; the app 93 tests; the generated-types check and its self-test of 25.

**The gate's result after steps B3 and E1, on 2026-11-29**, on the branch `integrate-b3-e1`, on Q's Mac and, through `./scripts/gate-in-linux.sh`, in the `ubuntu:24.04` container on Linux for arm64, with the same counts on both: 613 cargo tests, 9 in the step of the generated types, 100 app tests and 215 self-tests of the scripts (41 of the suppression check, 52 of the licence check, 21 of the licence texts' check, 20 of `html_to_text.py`, 13 of `merge_images.py`, 25 of the generated types' check, 43 of the database script). x86-64 is not proven ([[images-and-start]], [[setup-state]]).

**The gate's result after the fixes of 2026-11-29** (the texts found out of date while steps B3 and E1 were recorded, and the build for another processor type), on the branch `integrate-b3-e1`, on Q's Mac only: 614 cargo tests, 9 in the step of the generated types, 100 app tests and 237 self-tests of the scripts (41 of the suppression check, 52 of the licence check, 22 of the licence texts' check, 20 of `html_to_text.py`, 13 of `merge_images.py`, 16 of `fetch_image.py`, 5 of the shell scripts, 25 of the generated types' check, 43 of the database script). `./scripts/gate-in-linux.sh` has not been run on this change ([[observatory-cli]], [[deploy]], [[observatory-server]]).

**The gate's result after steps D1 and F2, on 2026-11-30**, on the branch `integrate-d1-f2`, on Q's Mac and, through `./scripts/gate-in-linux.sh`, in the `ubuntu:24.04` container on Linux for arm64, as the coordinator relayed it: 665 cargo tests, 13 in the step of the generated types, 179 app tests and 237 self-tests of the scripts. The cargo tests include 27 new database tests of the first account (`tests/database/account.rs`), and the step of the generated types has 13 (was 9). The run after the four small fixes of the same day is recorded in [[first-account-with-a-passkey]]. x86-64 is not proven ([[install-proven-on-x86-64]]).

**The gate's result after the four small fixes, on 2026-11-30**, on the branch `integrate-d1-f2`, on Q's Mac and, through `./scripts/gate-in-linux.sh`, in the `ubuntu:24.04` container on Linux for arm64, as the coordinator relayed it: 665 cargo tests, 13 in the step of the generated types, 179 app tests and 239 self-tests of the scripts (41 of the suppression check, 52 of the licence check, 23 of the licence texts' check, 20 of `html_to_text.py`, 13 of `merge_images.py`, 16 of `fetch_image.py`, 5 of the shell scripts, 25 of the generated types' check, 44 of the database script). The licence texts' check has one test more, as its test of `deploy/about.toml` is split in two ([[deploy]]); the database script one more, for a Docker that cannot tell its time. By the coordinator's report, the builder ran the database script's self-test 25 times under load and in pairs; the old timing tests failed 5 of 5 under the same load. x86-64 is not proven.

**The gate's result after steps D2 and F3, on 2026-12-01**, on the branch `sign-in-and-account-screen` at commit `369fdac`, before the signed-cookie change, on Q's Mac, as the coordinator relayed it: 285 app tests, and cargo tests of 173, 5, 3, 180, 24, 220, 29, 1, 4, 9, 33, 14, 1 and 3. The counts of the generated types' step and of the scripts' self-tests were not relayed. The gate on the later commit `8f4f9a5`, on the Mac and on Linux, is recorded in [[sign-in-and-out]] and [[account-screen]].

**The gate's result after steps D3, D4 and F4, on 2026-12-01**, on the branch `emergency-reset-and-sign-in` at commit `a7f3fbc`, on Q's Mac, as the coordinator relayed it: 456 app tests, 20 in the step of the generated types (was 18), and cargo tests of 179, 4, 3, 204, 24, 247, 30, 1, 4, 9, 33, 14, 1 and 3 per file. The count of the scripts' self-tests was not relayed. **The Linux run on that commit failed** (`./scripts/gate-in-linux.sh`, in the `ubuntu:24.04` container on Linux for arm64): one self-test of `scripts/with-test-database.sh`, `test_ctrl_backslash_which_reaches_the_script_and_the_command`, failed because the script did not end within 30 seconds. The machine was busy with two reviewers at the time. Everything before that self-test passed. It is run again after the fixes; the result of that run is recorded in [[emergency-rule]], [[reset-of-the-first-org-admin]] and [[sign-in-screen]].

**The gate after step G1, on 2026-12-01.** Fourteen steps, as before; step 7 runs one self-test more. By the builder's report, `./scripts/lint.sh` and `./scripts/gate-in-linux.sh` passed on its branch at `7095c6f`. Of the gate's counts, this record has only the 58 tests of the new self-test. The results on the joined branch `browser-test-of-the-install` are recorded in [[browser-test-of-the-install]]. On 2026-12-02 the full gate passed on `3bfa6df`, the last commit of code, on Q's Mac and, through `./scripts/gate-in-linux.sh`, in an `ubuntu:24.04` container on Linux for arm64, with the same counts on both: 510 app tests, 20 in the step of the generated types, the scripts' self-tests of 41, 52, 23, 20, 13, 16, 7, 62, 25 and 44 per file (303 in all), and cargo tests of 179, 4, 3, 204, 24, 250, 30, 1, 4, 9, 33, 14, 1 and 3 per file. x86-64 is not proven.

**A rename in `app/wording.ts` can now fail step 7.** The browser test presses five textboxes and seven buttons by their names, and since 2026-12-02 waits for one heading, "Create your account". Its self-test reads each name's key of `words` in `app/wording.ts` and fails when the text under the key is no longer the name, or when no screen under `app/setup/` uses the key. Change `TEXTBOXES`, `BUTTONS` and `HEADINGS` in `scripts/browser_test.py` in the same change as the wording.

## Interfaces

### Commands

| Command | What it does |
| --- | --- |
| `./scripts/lint.sh` | The whole gate |
| `./scripts/with-test-database.sh cargo test` | The tests alone, beside a throwaway PostgreSQL 19. Plain `cargo test` has no database, and every database test fails with a sentence that names this script |
| `./scripts/with-test-database.sh --check` | Checks that Docker answers, removes old stopped test databases, and downloads the image when it is missing |
| `--gate` before either | Changes only the sentences, so that they say to run the gate again |
| `./scripts/gate-in-linux.sh` | Runs the steps of the CI workflow in an `ubuntu:24.04` container of this machine's processor type. It is the Linux check while CI is paused. It keeps the toolchain and the Linux build in the Docker volume `observatory-linux-gate`, so a later run is quick; remove the volume to start from nothing. On a processor type other than x86-64 it builds the pinned `cargo-deny` with cargo, because the workflow's install script has a ready-made build for x86-64 only. Since 2026-11-29 it also installs the packages `docker-compose-v2` (for gate step 2) and `git` (the self-test of the types check asks git what a test run changed), marks `/work` as a safe folder for git, and installs `nsh` at the version `app/nsh.json` names, once, into the volume, with `curl -fsSL https://nsh.dev/install.sh \| NSH_VERSION=v<version> sh`, whose script checks the download against its release's checksum. The packages it installs are `ca-certificates`, `curl`, `gcc`, `git`, `libc6-dev`, `python3`, `docker.io` and `docker-compose-v2`. The image `ubuntu:24.04` is named by its tag, with no digest |

### What the command gets

| Variable | Value |
| --- | --- |
| `OBSERVATORY_TEST_DATABASE_URL` | `postgres://postgres:<password>@<host>:<port>/postgres`: the superuser of the throwaway server, in its database `postgres` |
| `OBSERVATORY_TEST_DATABASE_CONTAINER` | The container's name, for a look with `docker exec` |

### Exit status of the database script

| Status | Meaning |
| --- | --- |
| The command's own | The command ran |
| 125 | The script itself failed: Docker, the server, a missing `python3` or helper, a wrong call |
| 126 | The command cannot be run |
| 127 | There is no such command. The script says so before a server starts |
| The signal's own | The script was stopped by SIGINT, SIGTERM, SIGHUP or SIGQUIT, and ends by that signal |

### What it says when Docker fails

| Fault | Sentence |
| --- | --- |
| Docker cannot reach its daemon | "Start Docker, then run the gate again." |
| Docker refuses the user, on a machine | Give the user access to Docker (on Linux, the group `docker`), then run the gate again |
| Docker refuses the user, inside a container | The socket belongs to root, so run the gate again as root |
| No `docker` command on the `PATH` | Install Docker, start it, then run the gate again |
| The image does not download | Check the network connection, then run the gate again |
| The `docker` command names no server version | "The docker command names no server version, so no Docker server answers it; start Docker, then run the gate again." |
| Anything else | Quotes the first line of Docker's own message that is not a warning: "Docker says "...", so fix that, then run the gate again." With no such line: "The docker command fails without saying why, so check Docker, then run the gate again." |

Outside the gate, "the gate" reads "the command".

### What it says when a tool is missing

Each sentence as the script prints it, with `--gate`. The first six are the gate's own (`scripts/lint.sh`); the last four are the database script's.

| Missing | Step | Sentence |
| --- | --- | --- |
| Docker's Compose plugin | 2 | "The gate needs Docker's Compose plugin; install it (the package docker-compose-plugin, or docker-compose-v2 on Ubuntu), then run the gate again." |
| The line that pins the Caddy image | 2 | "The gate found no Caddy image in crates/observatory-cli/src/templates.rs; put the pin back on a line of its own." |
| The Caddy image, and no network | 2 | "Docker could not download <image>; check the network, then run the gate again." |
| `python3` | 5 | "The gate needs Python 3.11 or newer, and there is no python3 on the PATH." A Python older than 3.11 gets a sentence from each check script itself, which names the script and the version found |
| `cargo-deny`, or another version of it | 6 | "The gate needs cargo-deny 0.22.2 and found <what it found, or "no cargo-deny">." and, on the next line, "Install it with: cargo install --locked cargo-deny@0.22.2" |
| `nsh`, or another version of it | 12 | "The gate needs nsh 0.7.2, which app/nsh.json asks for, and found <what it found, or "no nsh">. Install it with: curl -fsSL https://nsh.dev/install.sh \| NSH_VERSION=v0.7.2 sh". When `app/nsh.json` names no version: "The gate cannot tell which nsh to use: app/nsh.json must name one version, as "nsh": "=0.7.2"." |
| The `docker` command | 1 and 14 | "There is no docker command on the PATH, so install Docker, start it, then run the gate again." |
| `python3`, for the database script | 1 and 14 | "There is no python3 on the PATH, and this script needs it, so install Python 3, then run the gate again." |
| The helper `with-test-database.py` | 1 and 14 | "There is no <path>, and this script needs it, so restore it from the repository, then run the gate again." |
| The command to run | 14 | "There is no command named <name>, so there is nothing to run." (status 127, before a server starts) |

A crate root without `#![forbid(unsafe_code)]` (step 3) and a manifest without `[lints] workspace = true` (step 4) are each named in a list under one line that says what they lack.

### How the server runs

- The image is `postgres:19.0-trixie`, pinned by the digest of its list for all platforms, in one line of `scripts/with-test-database.sh` (`POSTGRES_IMAGE`). The host tool pins the same tag and digest for an install (`crates/observatory-cli/src/templates.rs`). The first download is about 170 MB.
- The data is in memory. No volume is made.
- The port is open to 127.0.0.1 only, and Docker chooses it. Each container has a random name, `observatory-test-database-` and twelve random hex digits, and the label `observatory.test-database=true`, so runs at the same time do not collide.
- The password is new on every run. The script hands it to the container through a pipe into a file in memory, and removes the file once PostgreSQL answers. It is never printed, never on a command line, never in Docker's stored settings and never on a disk. Every connection over the network needs it.
- The server counts as ready when it listens on all addresses. Then the script tries 127.0.0.1 and the published port, then the container's own address and port 5432, and takes the first where PostgreSQL answers. The second serves a gate that runs inside a container.
- PostgreSQL has 60 seconds to start and to answer (`START_SECONDS`). After that the script prints the container's log, removes the container and ends with status 125. Each Docker call of the start is cut off at that limit too.

### How it cleans up

- When the command ends or fails, the script removes the server, and ends with the command's own status. It tries the removal up to 100 times, each Docker call cut off after 30 seconds, and says "Docker did not remove the container <name>, so remove it with: docker rm --force --volumes <name>" when the container is still there.
- On Ctrl-C, Ctrl-\, SIGTERM and SIGHUP, it signals the command and every process below it, waits at most 10 seconds, kills what is left, removes the server, and ends by the same signal. It ignores further signals meanwhile, so a second Ctrl-C cannot cut the removal short. The 10 seconds are `STOP_SECONDS`. When the command had to be killed, it says "The command did not end within 10 seconds of the signal, so scripts/with-test-database.sh killed it and what it started." It leaves no core file after SIGQUIT.
- When the script dies without a chance to clean up, as on SIGKILL, the container's input ends and PostgreSQL stops. The stopped container stays until a later run removes it, once it is older than two minutes (`LEFTOVER_SECONDS`, twice the start's limit). A later run removes it without `--force`, so Docker refuses one that runs again, and never touches a running one. Since 2026-11-30 the age is measured on Docker's own clock (`docker info`), to the nanosecond, not on this machine's: on a Mac, Docker runs in a virtual machine whose clock can be behind or ahead. When Docker cannot tell its time, the run removes nothing and says why. Was "measured on this machine's clock, to the second" until 2026-11-30, which made the self-test fail under load. By hand, while no run is going on: `docker rm --force --volumes $(docker ps --all --quiet --filter label=observatory.test-database=true)`.

### Inside a container

Give the container Docker's socket (`--volume /var/run/docker.sock:/var/run/docker.sock`) and the `docker.io` package, start it on Docker's default network (no `--network`), and run the gate in it as root, because the socket belongs to root there. `scripts/gate-in-linux.sh` does all of this.

**From a git worktree** (since 2026-11-30, `a502764`). In a worktree, `.git` is a file that names a folder inside the main checkout's `.git`, which the container would not see, so git failed there with status 128. The script now gives the container git's folders of the worktree, read-only, at the same paths as on the machine, and marks each as a safe folder for git, once, in the volume's settings. It checks git once before the toolchain, so a fault of git shows there and not as a test that cannot see what changed. In the main checkout nothing is added. The self-test of the generated types' check that asks git what a run changed now fails when git fails, instead of reading empty output.

## Depends on

| Need | Why |
| --- | --- |
| rustup | `rust-toolchain.toml` pins the compiler, clippy and rustfmt: channel 1.99.1 on 2026-12-02 |
| `cargo-deny` 0.22.2, on the `PATH` | The licence step. Any other version fails. `CARGO_DENY_VERSION` in `scripts/lint.sh` is the one place that pins it; `scripts/ci-install-cargo-deny.sh` holds the checksum of that version's build for Linux on x86-64, and `README.md` the install command. Change the three together |
| Python 3.11 or newer, as `python3` | The suppression check, the licence check, the self-tests, and the helper of the database script |
| Docker, running | The database tests. On a Mac, Docker Desktop |
| Docker's Compose plugin | The host tool's tests read its container files with `docker compose config`. Since 2026-11-29. The gate checks only that `docker compose version` answers, and no version number (was "version 2 or newer" until 2026-12-02; the install test, not the gate, asks for 2.20.2 or newer) |
| `nsh` at exactly the version `app/nsh.json` names, now 0.7.2, on the `PATH` | The app's type check and tests. On a Mac, `brew install longbridge/tap/nsh`; on Linux, `curl -fsSL https://nsh.dev/install.sh \| NSH_VERSION=v0.7.2 sh`. Since 2026-11-29 |
| bash 3.2 or newer | macOS has 3.2 |
| The Caddy image `caddy:2.11.9-alpine`, pinned by its digest in `crates/observatory-cli/src/templates.rs` | The host tool's tests check each stored Caddyfile in it. Step 2 downloads it once |

**What a first run downloads.** On a machine where the gate has never run, it needs the network once: the PostgreSQL image (about 170 MB), the Caddy image that the host tool pins, and TypeScript 7 (about 9 MB), which the first `nsh check` takes from the npm registry into `nsh`'s cache. In the Linux container the first run also downloads the toolchain, the Ubuntu packages and `nsh`, into the volume `observatory-linux-gate`.

The CI workflow `.github/workflows/rust.yml` installs `cargo-deny` and `nsh` (since 2026-11-29), and runs the gate. GitHub's runner has Docker running, so the database step needs no step of its own there. CI is paused, so the workflow's new step has not run.

### The licence rules the gate checks

`deny.toml` holds them, and step 6 checks them through `scripts/check_licences.py`: it reads `deny.toml` and refuses what would let a crate through unchecked, runs `cargo-deny check licenses`, asks `cargo metadata` where the source of each MPL-2.0 crate is, and compares `THIRD-PARTY-NOTICES.md` with what that gives.

- The licences any crate may use: `MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Unicode-3.0`, `Unicode-DFS-2016` and `Zlib`.
- MPL-2.0 is allowed one crate at a time, by an exception with the crate's exact version. Six exceptions on 2026-12-02: `crypto-glue@0.2.3`, and `webauthn-attestation-ca`, `webauthn-rs`, `webauthn-rs-core`, `webauthn-rs-proto` and `webauthn-authenticator-rs`, each at 0.6.2. The last is used by the server's tests alone.
- The check covers every feature and the crates that only tests use. An exception that no crate needs is a fault.
- The `[advisories]` table is not the gate's: see "Responsibilities".

### The self-tests

All ten files of `scripts/tests/` run in the gate. The counts are the `def test_` lines of each file on 2026-12-02, 305 since the sweep of 2026-12-02 added two to the database script's ([[phase-2-leftovers]]); was 303 in all, which is the sum that the run of 2026-12-02 recorded above. 307 since 2026-12-03, when the fix of the hang after Ctrl-C and Ctrl-\ added two to the database script's (see "Known issues").

| File | Tests | Step | Tests the script |
| --- | --- | --- | --- |
| `test_check_suppressions.py` | 41 | 5 | `scripts/check_suppressions.py` |
| `test_check_licences.py` | 52 | 6 | `scripts/check_licences.py` |
| `test_check_licence_texts.py` | 23 | 6 | `scripts/check_licence_texts.py`, which the image's build runs |
| `test_html_to_text.py` | 20 | 6 | `deploy/html_to_text.py` |
| `test_merge_images.py` | 13 | 7 | `deploy/merge_images.py` |
| `test_fetch_image.py` | 16 | 7 | `deploy/fetch_image.py` |
| `test_deploy_scripts.py` | 7 | 7 | `deploy/build.sh` and `scripts/test-install.sh` |
| `test_browser_test.py` | 62 | 7 | `scripts/browser_test.py` |
| `test_check_generated_types.py` | 25 | 11 | `scripts/check_generated_types.py` |
| `test_with_test_database.py` | 48 (was 44 on 2026-12-02, then 46 after the sweep, until 2026-12-03) | 14 | `scripts/with-test-database.sh` |

### The workflows

`.github/workflows/` holds three files. None runs: Q had CI switched off on GitHub on 2026-11-28 ([[ci-paused-on-github]]). The files say what each does once Q turns CI on again. Whether the switch on GitHub is still off was not checked from here.

| File | Is set to start on | Does |
| --- | --- | --- |
| `rust.yml`, "Rust gate" | A push to `main`, a pull request | On `ubuntu-24.04`, at most 15 minutes: installs the pinned toolchain, `cargo-deny` through `scripts/ci-install-cargo-deny.sh`, and `nsh` at the version of `app/nsh.json`; then `./scripts/lint.sh` |
| `advisories.yml`, "Security advisories" | A push to `main` or a pull request that changes `Cargo.lock`, `deny.toml`, `scripts/ci-install-cargo-deny.sh`, `scripts/lint.sh` or the workflow; every day at 06:23 UTC; by hand | `cargo-deny --locked --workspace check advisories`. Not part of the gate. While CI is off, run that command by hand when dependencies change |
| `install.yml`, "Install test" | A push to `main`, a pull request; by hand | `./scripts/test-install.sh --browser docker`, at most 60 minutes. Not part of the gate. While CI is off, `scripts/test-install-in-linux.sh` runs the same command in an `ubuntu:24.04` container ([[deploy]], [[browser-test-of-the-install]]) |

Each workflow takes `actions/checkout` at one pinned commit, without keeping its credentials, and may only read the repository.

## Key decisions

- [[install-and-claim-decisions]]: decision 4, the gate starts a PostgreSQL in Docker; decision 5, the licence check.
- [[install-and-claim-technical-choices]]: choice 15, `cargo-deny` in the gate.
- [[database-choices]]: group 7, the database script. Proposed.
- [[ci-paused-on-github]]: the gate on the developer's machine is the check while CI is paused.
- [[app-shell-choices]]: the generated types and their check (choices 17 to 21), and `nsh` pinned to one version (choice 36). Proposed.

## Known issues

- ([[small-choices-left-by-phase-2]], row 8.) Three kinds of Docker call have no time limit: the first `docker version`, the image's look-up and download, and the removal of old stopped containers. A Docker that stops answering there holds the gate.
- A run killed by SIGKILL leaves a stopped container for at least two minutes, by Docker's clock (since 2026-11-30).
- The self-test's Ctrl-C tests (`test_ctrl_c_which_reaches_the_script_and_the_command` and `test_sigint_to_the_script_alone` in `scripts/tests/test_with_test_database.py`) fail when the run is started as a background job without job control, by the coordinator's report. Claude's reading of why: a shell without job control starts a background job with SIGINT ignored, and the script and its command inherit that. Run the self-tests in the foreground, or through the gate. Found on 2026-11-30. Fixed on 2026-12-02 ([[phase-2-leftovers]]): the self-test takes SIGINT and SIGQUIT again when it was started with them ignored (`take_signals_as_a_terminal_starts_a_command`), so the script and its command get the system's default for both, as from a terminal. Two tests without Docker hold it, in the class `StartedAsABackgroundJob`: one proves that an ignored signal is handed on, the other that a program started after the self-test's file is loaded takes both signals.
- **A signal self-test failed once under load.** On 2026-12-01, in the Linux container, `test_ctrl_backslash_which_reaches_the_script_and_the_command` (`scripts/tests/test_with_test_database.py`) failed: the script did not end within the test's 30 seconds after Ctrl-\. Two reviewing agents were using the machine at the time, and the same commit had passed the gate on the Mac. After a signal the script signals its command, waits at most 10 seconds, kills what is left and removes the server. Claude's reading, not proven: on a busy machine those steps, and Docker's calls among them, took longer than the test allows. Whether the failure comes back on a quiet machine is recorded with the rerun. If it does, it is a defect of the script or of the test's limit, and is fixed before the next step.
  **Reproduced and fixed on 2026-12-03: a defect of the script, not of the load.** It came back on a quiet machine, in the same test and in its twin for Ctrl-C (`test_ctrl_c_which_reaches_the_script_and_the_command`), only in the Linux container. Before the fix the class `Signals` failed in 1 of 30 runs there, and in 0 of 30 on the Mac. The cause: the trap (`on_signal` in `scripts/with-test-database.sh`) waited for the command with bash's `wait` after the helper's `stop`. Ctrl-C and Ctrl-\ reach the command too, which dies at the moment the trap starts, and bash 5 (Ubuntu 24.04 has 5.2; macOS has 3.2) can lose that exit in the `wait` that the signal broke off. The second `wait` then waits for any child. The only one left is the `docker run` that feeds the server, which never ends while the script holds its input. So the script hung for ever, ignoring further signals, until the test killed it. The evidence: a copy of the script traced with `set -x` and timestamps hung in 12 of 96 group signals in the container, each time at that `wait`, with bash in the kernel's `do_wait`, the command gone and the feeder alive. The same pattern without Docker hung in 99 of 100 Ctrl-\ and 96 of 100 Ctrl-C in bash 5.2, in 0 of 600 in the Mac's bash 3.2, and in 0 of 200 without the `wait`. The fix: the trap no longer calls `wait`, because the helper's `stop` already returns only once the command and all it started have ended. The test's limit of 30 seconds was not raised. Two tests in `Signals` hold the fix: `test_a_signal_to_the_group_never_holds_the_script_after_the_command_died_of_it`, 400 group signals on a copy of the script whose server is a stand-in (it failed in 5 of 5 runs against the old script, 12 hangs in 2,000 signals), and `test_the_trap_does_not_wait_for_the_command_with_the_shells_wait`, which reads the trap. After the fix the class `Signals` passed in 30 of 30 runs in the container, each with the new test's 400 group signals, and the whole file passed there and on the Mac (48 tests). The old script passed 30 of 30 runs on the Mac, whose bash does not lose the exit.
- The database script needs `python3` beside bash.
- **A database test failed once under load, and is fixed.** On 2026-12-02, in the Linux container, `claim::thirty_one_wrong_tries_at_the_same_moment_count_30_and_the_31st_finds_the_code_cancelled` (`crates/observatory-server/tests/database/claim.rs`) failed: 19 of the 31 tries were counted and 12 were refused as busy ("left: (19, 0) right: (30, 1)"). The database tests took 121 seconds there, against 70 on Q's Mac, so the 31 turns took longer than the 10 seconds a try waits for its turn (`QUEUE_WAIT`), and the server rightly refused the last ones without counting them. The server was right and the test assumed a fast machine. The test now sends each busy try again, with the others of its round, for at most ten rounds, and still proves that exactly 30 are counted, that the 30th cancels the code and that the 31st finds it cancelled. The change that ran the gate touched only comments of the server ([[the-record]]).
- **The Linux gate's container sometimes cannot resolve a name.** On 2026-12-02 seven runs of `./scripts/gate-in-linux.sh` ended before any step of the gate: twice "curl: (6) Could not resolve host: sh.rustup.rs" (exit 6) and five times "Could not resolve 'ports.ubuntu.com'" from `apt-get` (exit 100). The same names resolved on the Mac and in a fresh `ubuntu:24.04` container between the runs (40 of 40 lookups). Two runs got through: one failed on the database test above, and the last passed, with 762 cargo tests, 510 app tests and 303 self-tests of the scripts. Not fixed: the cause is in Docker's name service on this machine, not in the script.
- The header of `scripts/lint.sh` says the gate "needs five things": rustup, cargo-deny, Python, Docker and nsh. It leaves out Docker's Compose plugin, which step 2 of the same file requires. The table under "Depends on" is the whole list. Found on 2026-12-02, not fixed in that change. Fixed later that day: the header says six things and names the plugin ([[the-record]]).
- Inside a container, the script finds the server only when that container is on Docker's default network.
- The gate in its present form has never run on GitHub's own runner; CI is paused. The run in an `ubuntu:24.04` container stands in for it.
- **The Linux check catches what the Mac cannot.** On 2026-11-29 clippy passed on the Mac and failed in the Linux container, in the host tool's helper `mode` (`crates/observatory-cli/src/layout.rs`): the system's number for a file mode is 16 bits on macOS and 32 on Linux, so a conversion was needed on one and useless on the other. The helper now sets the nine permission bits one by one ([[host-tool]]). Run `./scripts/gate-in-linux.sh` before a commit that touches code which talks to the system.
- The same day the merge showed a flaky test of the host tool, which expected a port to read as free the moment its listener closed while another test took it. It now tries up to eight ports ([[host-tool]]).
- The gate needs more than a Rust toolchain now: Docker with its Compose plugin, the Caddy image, and `nsh` at one exact version. A machine without `nsh` fails at step 12 with the command that installs it (was step 11 until step B3 added a step on 2026-11-29).
- **The Linux run found two faults of step B3 on 2026-11-29**, both fixed on the branch ([[images-and-start]]):
  - `scripts/check_licence_texts.py` ran `cargo tree` from the caller's folder. Its self-test calls it from a temporary folder, where `rust-toolchain.toml` does not apply, so on a machine without a default toolchain, as in the container, cargo refused. It now runs cargo in the repository.
  - Seven tests of the host tool failed when root ran them, as the container does: the tool puts `sudo` before the commands it names when root owns the install's folder, and it read the owner from the real file system, where every test folder was root's. The trait `System` now has `root_owns`, which the fake answers from the test's pretended user. The program's behaviour is unchanged.
  Both are faults that only a run as root, or without a default toolchain, shows. Run `./scripts/gate-in-linux.sh` before a commit that touches code which reads the system or runs a tool.
- `nsh test app --target web`, in a browser, is not part of the gate. It needs a Chrome, and has not been tried on Linux. Found in step F5 on 2026-12-01: two real faults of step 2's screen passed the headless run and failed only in a browser. Whether the gate, or a second check, should run the tests there is open ([[app-tests-in-a-real-browser]], [[what-comes-after]]).
- The browser test of the installed product is not part of the gate either: it needs the built image and a browser. The gate runs its self-test only, which does not start the product. While CI is paused, nothing runs the test itself unless a person runs `scripts/test-install.sh --browser-test` ([[browser-test-in-the-gate-or-with-the-install-test]]). Since 2026-12-01.
- On Q's Mac that container is Linux for arm64, not x86-64 like GitHub's runner. An x86-64 container there runs under an emulator, and two tests of the server program in `tests/binary.rs` fail under it for reasons of the emulator. So x86-64 is proven only by the first run on GitHub's runner after CI returns (found on 2026-11-29, [[database-and-the-gate]]).
