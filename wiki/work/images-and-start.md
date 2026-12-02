---
title: "The images, the web app and the start of the install"
type: work-item
project: observatory
status: done
plan: "[[install-and-claim]]"
owner: Q
started: 2026-11-29
finished: 2026-11-29
refs:
  - 3b0cf1d
  - 5740310
  - 246b0e4
  - 8d773f7
  - 51bb3a2
  - deploy/Dockerfile
  - deploy/build.sh
  - deploy/about.toml
  - deploy/about.hbs
  - deploy/html_to_text.py
  - deploy/merge_images.py
  - .dockerignore
  - scripts/check_licence_texts.py
  - scripts/test-install.sh
  - scripts/lint.sh
  - scripts/tests/test_check_licence_texts.py
  - scripts/tests/test_html_to_text.py
  - scripts/tests/test_merge_images.py
  - crates/observatory-server/src/http/site.rs
  - crates/observatory-server/src/cli/probe.rs
  - crates/observatory-server/src/settings.rs
  - crates/observatory-server/tests/web_app.rs
  - crates/observatory-cli/src/start.rs
  - crates/observatory-cli/src/running.rs
  - crates/observatory-cli/src/record.rs
  - crates/observatory-cli/src/install.rs
  - crates/observatory-cli/src/templates.rs
  - crates/observatory-cli/src/checks.rs
  - crates/observatory-cli/src/cli.rs
  - crates/observatory-cli/src/system.rs
  - crates/observatory-cli/templates/compose.yaml
  - Cargo.toml
created: 2026-11-29
updated: 2026-11-29
sources:
  - deploy/Dockerfile
  - deploy/build.sh
  - deploy/about.toml
  - deploy/merge_images.py
  - deploy/html_to_text.py
  - scripts/check_licence_texts.py
  - scripts/test-install.sh
  - scripts/lint.sh
  - crates/observatory-server/src/http/site.rs
  - crates/observatory-server/src/cli/probe.rs
  - crates/observatory-server/tests/web_app.rs
  - crates/observatory-cli/src/start.rs
  - crates/observatory-cli/src/running.rs
  - crates/observatory-cli/src/templates.rs
  - crates/observatory-cli/templates/compose.yaml
  - docs/prototype/Setup.dc.html
  - git log main..51bb3a2
related:
  - "[[install-and-claim]]"
  - "[[images-and-start-choices]]"
  - "[[deploy]]"
  - "[[observatory-cli]]"
  - "[[observatory-server]]"
  - "[[app]]"
  - "[[back-end-gate]]"
  - "[[database]]"
  - "[[setup-state]]"
  - "[[setup-state-choices]]"
  - "[[host-tool]]"
  - "[[host-tool-choices]]"
  - "[[app-shell]]"
  - "[[licence-texts-in-what-we-ship]]"
  - "[[dependency-licences-and-advisories]]"
  - "[[open-font-licence-for-fonts]]"
  - "[[dev-server-for-the-app]]"
  - "[[licences-of-the-nsh-runtime]]"
  - "[[server-image-pinned-by-the-host-tool]]"
  - "[[install-proven-on-x86-64]]"
  - "[[local-trial-cookies-shared-across-ports]]"
  - "[[server-route-to-the-internet]]"
  - "[[ci-paused-on-github]]"
  - "[[host-name-change-through-the-host-tool]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[browser-test-of-the-install]]"
  - "[[first-account-with-a-passkey]]"
tags:
  - install
  - build
  - host-tool
  - server
  - licence
  - phase-2
---

## What was done

The repository now builds the server image and the host tool, and `observatory install` starts the containers and prints the address and the first setup code. This carries out step B3 of the [[install-and-claim|phase 2 plan]], with its added part, the file of licence texts. The build is described in [[deploy]], the host tool in [[observatory-cli]], and the server's new parts in [[observatory-server]]. The design choices are proposed in [[images-and-start-choices]].

| Part | What was built |
| --- | --- |
| The server image | `deploy/Dockerfile` builds it on `gcr.io/distroless/static-debian13:nonroot`, pinned by digest: no shell, user 65532. It holds the static server program, the web app that `nsh` 0.7.2 packages with no network, the file of licence texts and `LICENSE`. The container file runs it read-only |
| The host tools | The same build makes `observatory` as a static program for Linux on x86-64 and on arm64, with musl, and refuses a program that is not static |
| The file of licence texts | `THIRD-PARTY-LICENCES.txt`: the crates of both programs through `cargo-about`, checked against `cargo tree` lists of what is compiled; the notices of Rust's standard library; musl's; the two fonts' OFL texts; NSH's licence and its list of the JavaScript packages of its browser runtime. Its first lines say what it does not cover ([[licences-of-the-nsh-runtime]]) |
| `deploy/build.sh` | Writes `target/deploy/`: the two tools, the licence file, `LICENSE`, `compiled-crates.txt`, an images file for the processor type, and `SHA256SUMS` |
| Serving the web app | The setting `web_app`. The page `no-cache`, other files immutable for a year, compressed copies with `Vary`, `.wasm` as `application/wasm`, a content security policy and four other headers on every answer of the web app, `/api` never a file, unknown paths `not_found`, files always sent whole |
| Two probes | `observatory-server healthcheck` asks `/readyz`, and `status` asks `GET /api/v1/status`, of the running server at the address of its settings. The container file's health check uses the first |
| The start | Check `SHA256SUMS` and load the images when `--images` names a file; check the server's image; check or download the pinned Caddy and PostgreSQL images under tags of Observatory's own; start the database; `admin prepare`; `admin migrate`; start the server and the front and wait until the server is healthy; ask whether the install is claimed; make the first setup code with `docker compose exec` in the running server; print the address and the code with its expiry in UTC |
| `status`, `setup-code` | Work against a running install. `reset-admin` still answers that it is not built yet, with exit status 3 |
| The install test | `scripts/test-install.sh` builds the files, installs a local trial from them, checks it through the front, and takes it down |

## Changes

Committed on the branch `integrate-b3-e1`: `3b0cf1d` (the first build), `5740310` (Docker Compose 2.20.2), `246b0e4` (the review's fixes), the merge `8d773f7`, and `51bb3a2` (the joining with step E1).

| File | Change |
| --- | --- |
| `deploy/Dockerfile` | New. Fourteen stages; every base image, download and tool pinned ([[deploy]]) |
| `deploy/build.sh` | New. Builds for this machine's processor type, or for another with `--platform` |
| `deploy/about.toml`, `deploy/about.hbs` | New. `cargo-about`'s list of licences, which a self-test holds to `deny.toml`, and its template |
| `deploy/html_to_text.py` | New. Turns the notices of Rust's standard library from HTML into text |
| `deploy/merge_images.py` | New. Joins the server's archive and the pinned images' into one images file, for a build of another processor type |
| `.dockerignore` | New. Leaves out everything but what the build needs |
| `scripts/check_licence_texts.py` | New. Checks the licence file against the compiled crates and the required texts |
| `scripts/test-install.sh` | New. The install test that step B4 runs |
| `scripts/lint.sh` | Two self-tests under "Licences" and a new step, "The images file" |
| `scripts/tests/test_check_licence_texts.py`, `test_html_to_text.py`, `test_merge_images.py` | New self-tests: 21, 20 and 13 |
| Server: `src/http/site.rs`, `src/http.rs` | New. The web app as the router's fallback |
| Server: `src/cli.rs`, `src/cli/probe.rs` | New commands `healthcheck` and `status`; `serve` refuses a `web_app` folder without `index.html` |
| Server: `src/settings.rs`, `settings.example.toml`, `src/server.rs` | The setting `web_app` |
| Server: `tests/web_app.rs`, `tests/binary.rs`, `tests/settings.rs` | 16 tests of serving the web app; the probes and the setting |
| Host tool: `src/start.rs`, `src/running.rs` | New. The start, Ctrl-C during it, `status` and `setup-code` |
| Host tool: `src/install.rs`, `src/cli.rs`, `src/record.rs`, `src/checks.rs`, `src/system.rs`, `src/fake.rs`, `src/lib.rs` | `--images`, `--accept-earlier-data`; a newer record names the newer tool; Compose 2.20.2; the system's new calls and their fake |
| Host tool: `src/templates.rs`, `templates/compose.yaml`, `templates/settings.toml`, `tests/golden/` | Tags of Observatory's own with the pinned ids, `pull_policy: never`, the server's health check, the front waits for a healthy server, `web_app` |
| `Cargo.toml` | `tower-http` gains its feature `fs`; new: `signal-hook` 0.4.6, with no feature, for Ctrl-C in the host tool |

## Verification

- **The plan's check: on a developer machine, `observatory install --local --dir <folder>` ends with a reachable setup page. Met.** On Q's Mac a real local install reached the setup page in about 15 seconds. In a browser at 1440 and 390 points wide, in light and dark, a fresh install landed on "Enter your setup code", step 1's placeholder, and after the printed code was sent, on "Create your account", step 2's placeholder ([[setup-state]]). No content-policy violation was logged. The page asked for `/favicon.ico`, which answers 404, and NSH's runtime logged "Unrecognized feature: 'web-share'".
- **The added check: the licence file names every crate compiled into the server. Met, and for the host tool too.** The build lists the crates of both programs for both processor types with `cargo tree`, and `scripts/check_licence_texts.py` fails the build when one has no entry. It also fails when a required licence text is missing: it looks for words that only the licence holds, never the file's own headings.
- **`scripts/test-install.sh`** asserts through the front: `/readyz` is ready; the page answers with its content policy and `no-cache`; every script and style sheet the page names, and the runtime's `.wasm`, load with their types and the year-long cache; `GET /api/v1/status` and the first two rows of `GET /api/v1/setup`; the claim of the printed code; `observatory status`; no log and no health check result holds the code; and the image's licence file passes the check. It loads the files and reads their headers; it does not run the page's scripts.
- **Offline.** By the coordinator's report, the reviewer ran five real local installs, and the fixed `--images` installed with no network on both of Docker's image stores. The host tool's own tests use a faked machine, and prove the order and the sentences, not the network.
- **The full gate on the joined branch passed on 2026-11-29**, on Q's Mac (`./scripts/lint.sh`) and, through `./scripts/gate-in-linux.sh`, in an `ubuntu:24.04` container on Linux for arm64, with the same counts on both: 613 cargo tests, 9 in the step of the generated types, 100 app tests and 215 self-tests of the scripts. Building the image is not part of the gate; `scripts/test-install.sh` does it ([[back-end-gate]]).
- **x86-64 is not proven.** The x86-64 host tool and image were only built and loaded, not run ([[install-proven-on-x86-64]]). CI is paused ([[ci-paused-on-github]]).

### How it was built and reviewed

One agent built B3 in a git worktree of its own, while another built step E1 ([[setup-state]]). A third agent reviewed B3 on its own and ran five real local installs. The review's report is not kept in the repository. By the coordinator's count it found 4 main defects and 10 smaller ones; the coordinator named three of the main ones. The builder fixed them all in `246b0e4`:

| # | Defect | Fix |
| --- | --- | --- |
| 1 | `--images` did not work offline on Docker's older image store | The pinned Caddy and PostgreSQL images run under tags of Observatory's own, which the install checks against all five ids that each pin implies. Compose never downloads; the install does, by the pinned digest. `build.sh` moves no tag a person uses |
| 2 | The licence file claimed to cover everything, and did not | It holds Rust's standard library and musl too, and its first lines say what it does not cover |
| 3 | The licence check could not fail on missing font texts | It looks for licence text, not headings |

The same commit also:

- checks an images file against `SHA256SUMS` beside it;
- serves long names, ranges and conditions, escaped paths and `Vary` on a 304 as they should be; the probe's time limit covers the whole answer;
- makes `status` and `setup-code` check the folder, name a fix the person can use, say what is true after the claim, and put `sudo` before the commands of a root install; a newer record names the newer tool; a new install says when Docker holds an earlier install's data; Ctrl-C during the start says how to finish;
- lets `scripts/test-install.sh` take the trial down at any moment, need cargo only off Linux, and check that the page's scripts and runtime load.

`5740310`, before the review: the host tool asked for Compose version 2 or newer, but the server's health check sets `start_interval`, which Compose reads from 2.20.2 on. An older plugin would pass the check and then refuse the container file.

### Joined with step E1

Git merged B3 and E1 without a conflict, and the gate passed on the merged tree as it was. A fifth agent then found and fixed, in `51bb3a2`, real defects in two scripts of the build that had no self-test:

| Script | Defect | Fix |
| --- | --- | --- |
| `deploy/html_to_text.py` | The shipped licence file ran words together ("License:Apache-2.0", "Version 2.0or the MITlicense"), dropped the text after the last tag and the address of every link, and lost the indentation of `<pre>` | Kept; a missing file is one sentence. 20 self-tests |
| `deploy/merge_images.py` | Did not refuse a tag that two archives give, two different files of one name, or a broken archive | Each refused with one sentence, leaving no file. 13 self-tests |

It also added the rows of `GET /api/v1/setup` to `scripts/test-install.sh` ([[setup-state]]), and put the row of `.wasm` back inside its table in `src/http/site.rs`.

### Faults found by the Linux run

The run in the `ubuntu:24.04` container found two faults, both fixed on the branch on 2026-11-29:

| Fault | Fix |
| --- | --- |
| `scripts/check_licence_texts.py` ran `cargo tree` from the caller's folder. Its self-test calls it from a temporary folder, where `rust-toolchain.toml` does not apply, so on a machine without a default toolchain, as in the container, cargo refused | The script runs cargo in the repository |
| Seven tests of the host tool failed when root ran them, as the container does. The tool puts `sudo` before the commands it names when the install belongs to root, and it read the folder's owner from the real file system, so every test folder was root's | `src/system.rs` has `root_owns` on the trait `System`. The real system reads the folder; the fake in `src/fake.rs` answers from the test's pretended user. The program's behaviour is unchanged |

## Deviations from the plan

- **The setup code is made with `docker compose exec` in the running server**, not in a one-off container of the service `server` (`run --rm --no-deps server ...`), as the plan's note at B3 and the seam in `install::start` said.
- **The start runs in two parts**: the database first, then `admin prepare` and `admin migrate`, then the server and the front. The seam said to start every container, then prepare. The server's health check needs a migrated database.
- **The install asks the server whether it is claimed** before it makes a code. A claimed install makes no code, says so, and ends with exit status 0. Not in the plan.
- **The expiry is printed in UTC**, as the tool's own clock plus 24 hours: "works once, until 2026-11-30 12:00 UTC". The prototype shows a local time with no zone ("works once, until Nov 29, 9:00 AM"). The other lines follow the prototype's words. Changed on 2026-11-30: the line says "works until the first account is made, and at most until 2026-11-30 12:00 UTC", because a correct code is not used up when it is typed ([[first-account-with-a-passkey]]).
- **The pinned images run under tags of Observatory's own**, checked against five ids each, and Compose never downloads (`pull_policy: never`). Not in the plan.
- **`SHA256SUMS`** beside the images file, checked by the install. Not in the plan. It does not stop a person who replaces both files ([[server-image-pinned-by-the-host-tool]]).
- **Docker Compose 2.20.2 or newer**, was "version 2 or newer" until 2026-11-29.
- **`--accept-earlier-data`**, and a question when Docker holds an earlier install's data. Not in the plan.
- **The licence file covers the host tool too**, Rust's standard library and musl, and says what it cannot cover. NSH publishes no licences for its browser runtime ([[licences-of-the-nsh-runtime]]).
- **The content policy and the other headers go on every answer of the web app**, its errors included, and not on the server's own routes; a test checks that `/healthz` carries none. The proposal of F1 in the plan's note at B3 is built otherwise as written, with `manifest.webmanifest` kept `no-cache` like the page.
- **`status` asks the server with `exec`** of `observatory-server status` in the running server, and reports each container. `reset-admin` waits for step D4.

## Follow-ups

- Q reviews [[images-and-start-choices]] before step D.
- New open questions from this step: [[licences-of-the-nsh-runtime]], [[server-image-pinned-by-the-host-tool]], [[install-proven-on-x86-64]].
- Step B4 runs `scripts/test-install.sh` on an x86-64 runner; step B5 installs from these files on a real server. The plan holds notes for B4, B5, D1 and G1.
- Since step G1 (2026-12-01): the install test has a step 8, the browser test (`--browser-test`), and no longer puts the setup code on a command line. Step B4's workflow file exists, `.github/workflows/install.yml`, and has not run ([[browser-test-of-the-install]]).
- Text in the code that is out of date, found while this record was written and not fixed, because this work changes no code: the first line of `install.rs` still names "the seam for the start"; the sentence about the images on every route still says that Docker downloads them unless the machine has them, though the install downloads them itself by digest and, with `--images`, downloads nothing; `running.rs` always adds "run the command with sudo in front when the install was made as root"; the help of `build.sh` and of `test-install.sh` stops before its list; the comment of the probe's `ANSWER_LIMIT` says "each part of the answer"; the Dockerfile's comment on bumping NSH names two of its four places. Recorded in [[observatory-cli]] and [[deploy]]. Fixed later on 2026-11-29, as those pages say.
- Owed: the first run on GitHub's x86-64 runner after CI returns ([[ci-paused-on-github]]).
