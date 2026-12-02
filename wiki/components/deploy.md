---
title: "deploy: the build of the images, the host tools and the licence texts"
type: component
project: observatory
status: active
paths:
  - deploy/
  - .dockerignore
  - scripts/check_licence_texts.py
  - scripts/test-install.sh
  - scripts/browser_test.py
  - scripts/test-install-in-linux.sh
  - .github/workflows/install.yml
owner: Q
created: 2026-11-29
updated: 2026-12-02
sources:
  - deploy/Dockerfile
  - deploy/build.sh
  - deploy/about.toml
  - deny.toml
  - THIRD-PARTY-NOTICES.md
  - Cargo.lock
  - deploy/about.hbs
  - deploy/html_to_text.py
  - deploy/merge_images.py
  - deploy/fetch_image.py
  - .dockerignore
  - scripts/check_licence_texts.py
  - scripts/test-install.sh
  - scripts/lint.sh
  - scripts/tests/test_check_licence_texts.py
  - scripts/tests/test_html_to_text.py
  - scripts/tests/test_merge_images.py
  - scripts/tests/test_fetch_image.py
  - scripts/tests/test_deploy_scripts.py
  - crates/observatory-cli/src/checks.rs
  - crates/observatory-cli/src/templates.rs
  - scripts/browser_test.py
  - scripts/tests/test_browser_test.py
  - scripts/test-install-in-linux.sh
  - .github/workflows/install.yml
related:
  - "[[the-record]]"
  - "[[install-guide]]"
  - "[[first-account-with-a-passkey]]"
  - "[[first-account-choices]]"
  - "[[install-and-claim]]"
  - "[[images-and-start]]"
  - "[[images-and-start-choices]]"
  - "[[observatory-cli]]"
  - "[[observatory-server]]"
  - "[[app]]"
  - "[[back-end-gate]]"
  - "[[licence-texts-in-what-we-ship]]"
  - "[[dependency-licences-and-advisories]]"
  - "[[licence-check-in-the-gate]]"
  - "[[open-font-licence-for-fonts]]"
  - "[[licences-of-the-nsh-runtime]]"
  - "[[server-image-pinned-by-the-host-tool]]"
  - "[[install-proven-on-x86-64]]"
  - "[[repository-public-date]]"
  - "[[reset-admin-on-an-install-written-before-the-reset-service]]"
  - "[[reset-choices]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[what-comes-after]]"
  - "[[browser-test-of-the-install]]"
  - "[[browser-test-choices]]"
  - "[[logs-lost-at-a-second-install-run]]"
  - "[[browser-test-in-the-gate-or-with-the-install-test]]"
  - "[[ci-paused-on-github]]"
  - "[[install-and-claim-decisions]]"
  - "[[keys-and-sign-in]]"
  - "[[licences-of-what-phase-3-adds]]"
  - "[[phase-2-leftovers]]"
  - "[[small-choices-left-by-phase-2]]"
tags:
  - build
  - install
  - licence
  - phase-2
---

## Purpose

`deploy/` builds what a company installs: the server image, the host tool `observatory` for Linux on x86-64 and arm64, and the one file of licence texts that goes with both. `scripts/test-install.sh` proves that an install from those files works. Since step G1 (2026-12-01) the install test can also drive the installed trial in a real browser, with `scripts/browser_test.py` ([[browser-test-of-the-install]]).

Step B3 of [[install-and-claim]] built it ([[images-and-start]]). Its choices are proposed in [[images-and-start-choices]].

## Responsibilities

- Build both programs as static programs, from pinned sources, with no network once the sources are fetched. Since step D1 the server holds the passkey library `webauthn-rs` 0.6, which checks signatures with the RustCrypto crates and needs no OpenSSL, so the server is still one static program; `Cargo.lock` holds no OpenSSL crate ([[first-account-with-a-passkey]]).
- Package the web app with `nsh` and put it in the server image.
- Write the file of licence texts and check it against what was compiled.
- Write the files a person copies to a server, with their checksums.

It deliberately does not:

- Run in the gate. Building the image takes minutes and the network; `scripts/test-install.sh` builds it ([[back-end-gate]]).
- Publish anything. There is no public download yet ([[repository-public-date]]).

## Interfaces

### The build file's stages

`deploy/Dockerfile` has fourteen stages. Its syntax line is pinned by digest. The build's `VERSION` must be the workspace's version, or the build stops.

| Stage | Base | What it does |
| --- | --- | --- |
| `toolchain` | `rust:1.99.1-slim-trixie`, pinned by digest, on the build machine's processor type | Checks that `rustc` is the version of `rust-toolchain.toml`; adds the targets `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl` |
| `sources` | `toolchain` | `cargo fetch --locked`, then the crates' sources |
| `programs` | `sources` | With no network: `cargo build --locked --offline --release` of both programs for both targets, linked with `rust-lld`. `readelf` refuses a program that needs a loader or a library |
| `nsh-amd64`, `nsh-arm64`, `nsh` | scratch | `nsh` 0.7.2 for the build machine, downloaded with a checksum |
| `nsh-web` | scratch | NSH's web runtime 0.7.2, with a checksum |
| `musl-licence` | scratch | musl's `COPYRIGHT` at v1.2.5, with a checksum |
| `web-app` | `toolchain` | Checks `app/nsh.json` and `nsh --version`; with no network, `nsh package app --target web`; checks that `index.html` is there |
| `cargo-about` | `toolchain` | `cargo install --locked cargo-about@0.9.3` |
| `crate-licences` | `sources` | With no network: `cargo about generate` with `deploy/about.toml` and `deploy/about.hbs`, failing on any crate it cannot place; `cargo tree` of normal edges for both programs on both targets, into `compiled-crates.txt` |
| `licence-texts` | `python:3.13-slim-trixie`, pinned by digest | Joins `THIRD-PARTY-LICENCES.txt`, then checks it with `scripts/check_licence_texts.py` |
| `tools` | scratch | `observatory-linux-x86_64`, `observatory-linux-arm64`, `THIRD-PARTY-LICENCES.txt`, `LICENSE`, `compiled-crates.txt` |
| `server` (the default) | `gcr.io/distroless/static-debian13:nonroot`, pinned by digest | `/usr/local/bin/observatory-server` as the entry point; the web app in `/usr/share/observatory/web-app/`; the licence file and `LICENSE` in `/usr/share/observatory/`; user `65532:65532` |

The stages and their bases were checked against `deploy/Dockerfile` on 2026-12-02, and held. Added that day:

- The syntax line is `docker/dockerfile:1.20`, with its digest. Each digest is in the file and is not copied here.
- `sources` first fetches the crates from the manifests and `Cargo.lock` alone, with empty sources in place, so that a change of the sources does not repeat the download. A new crate of the workspace adds its `Cargo.toml` to that stage's `COPY` and its name to its loop.
- `programs` keeps the compiled crates in a build cache, `observatory-deploy-target`.
- `nsh` is `nsh-${BUILDARCH}`. The three downloads come from `github.com/longbridge/nsh/releases/download/v0.7.2/`: `nsh-linux-x86_64.tar.gz`, `nsh-linux-arm64.tar.gz` and `nsh-web.tar.gz`.
- `web-app` stops when `app/nsh.json` does not name `=0.7.2`, or when the downloaded `nsh` says another version. It writes the site to `/out/Observatory/`.
- `cargo-about` is installed with `--features cli`, into `/opt/cargo-about`. No file of it reaches the image or the host tool.
- `crate-licences` runs `cargo about generate --frozen --fail --workspace`.
- `licence-texts` stops when the packed site holds no `browser.*/LICENSES.txt`.
- `server` sets five labels: the title, the description, the version, the licence `Apache-2.0` and the source, `https://github.com/qdhenry/observatory`.
- By hand, the two builds are `docker build --file deploy/Dockerfile --build-arg VERSION=<version> --tag observatory-server:<version> .` and the same with `--target tools --output type=local,dest=target/deploy`.

The image has no health check and no read-only setting of its own: the container file that the host tool writes gives both ([[observatory-cli]]). The Caddy and PostgreSQL images are not built here; their pins are in `crates/observatory-cli/src/templates.rs`.

`.dockerignore` leaves out everything, then lets in only `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `LICENSE`, `crates/`, `app/`, `deploy/about.toml`, `deploy/about.hbs`, `deploy/html_to_text.py` and `scripts/check_licence_texts.py`. Inside those it drops `target`, `.nsh`, `node_modules`, `__pycache__`, `.DS_Store`, `.env` files, `*.pem` and `*.key`. Checked against `.dockerignore` on 2026-12-02; it held. `deploy/merge_images.py` and `deploy/fetch_image.py` are not let in: `build.sh` runs them on the machine, outside the build.

### The pins

| Pin | Where |
| --- | --- |
| Rust 1.99.1 and its image | `deploy/Dockerfile`, checked against `rust-toolchain.toml` |
| `nsh` 0.7.2 and its web runtime | `deploy/Dockerfile` (two `ARG NSH_VERSION` lines, two URLs and checksums for `nsh`, one for the runtime), checked against `app/nsh.json` |
| `cargo-about` 0.9.3 | `deploy/Dockerfile` |
| musl's licence, v1.2.5 | `deploy/Dockerfile` |
| The distroless base and the Python image | `deploy/Dockerfile`, by digest |
| Caddy 2.11.9 and PostgreSQL 19.0 | `crates/observatory-cli/src/templates.rs`, each with five ids; `build.sh` reads them from there |
| The build file's syntax, `docker/dockerfile:1.20` | `deploy/Dockerfile`, line 1, by digest (row added on 2026-12-02) |
| The Chromium of the browser test, `chromedp/headless-shell:159.0.8154.34` | `BROWSER_IMAGE` in `scripts/browser_test.py`, by digest (row added on 2026-12-02) |
| The checkout action of the workflow | `.github/workflows/install.yml`, by its commit; the file's comment says that it is v7.0.1, which was not checked (row added on 2026-12-02) |

The pins were checked against the files on 2026-12-02, and held. `build.sh` reads `FRONT_IMAGE` and `DATABASE_IMAGE` and the `local` tags of `FRONT` and `DATABASE` from `templates.rs`, and stops with a sentence when it cannot read one.

### What `deploy/build.sh` writes

```text
deploy/build.sh [--platform linux/amd64|linux/arm64]
```

It needs Docker running, `buildx`, `python3` and the network. Without `--platform` it builds for Docker's own processor type. Added on 2026-12-02 from `deploy/build.sh`: `python3` is Python 3.9 or newer, by the script's own words; `--platform=<value>` is taken as well as `--platform <value>`; `-h` and `--help` print the comment at the top; any other option, and any other platform, stops with one sentence and exit status 1. The script checks Docker, `buildx` and `python3` before it builds, and reads the version from `[workspace.package]` in `Cargo.toml`. It writes the checksums with `sha256sum`, or with `shasum -a 256` where that is missing. It writes `target/deploy/`:

| File | Holds |
| --- | --- |
| `observatory-linux-x86_64`, `observatory-linux-arm64` | The host tool, static |
| `THIRD-PARTY-LICENCES.txt` | The licence texts |
| `LICENSE` | Observatory's own licence, Apache 2.0 |
| `compiled-crates.txt` | The list of compiled crates that the licence file was checked against. In `SHA256SUMS` since 2026-11-29 (was "Not in `SHA256SUMS`" until 2026-11-29): it is an input of the licence check, which `scripts/check_licence_texts.py --crates` runs again against it |
| `observatory-images-<version>-<arch>.tar` | `observatory-server:<version>`, and the pinned Caddy and PostgreSQL images under `observatory-front:` and `observatory-database:` tags. `<arch>` is `x86_64` or `arm64` |
| `SHA256SUMS` | The two tools, the licence file, `LICENSE`, `compiled-crates.txt` (since 2026-11-29), and every images file in the folder, also of earlier builds |

For this machine's processor type it builds with `--load`, so `observatory-server:<version>` is in the local Docker; the local Docker downloads the pinned images by digest and tags them, and `docker save` writes the images file. For the other type, `buildx` writes the server image to an archive and never loads it; `deploy/fetch_image.py` downloads each pinned image of that type from Docker Hub by its digests, without the local Docker, into an archive under its tag of Observatory's own; `deploy/merge_images.py` joins the three archives (was, until 2026-11-29: "`docker save --platform` writes the pinned images; `deploy/merge_images.py` joins the two archives", after a `docker pull --platform` and a `docker tag` in the local Docker). The merge keeps each blob once, checks each digest, and refuses, with one sentence and no file left behind, an unreadable archive, a missing file, a wrong digest, two different files of one name, or a tag that two archives give. No name in the local Docker moves in a build for the other type.

**Why the other type never goes through the local Docker.** Docker's older store of images keeps one platform under a name. There, `docker pull --platform <other> caddy@sha256:<list>` puts the other type's image under the pinned name, and `docker tag` then moves `observatory-front:…` to it. Its id, the other type's configuration digest, is one of the five ids that the host tool accepts, so a later install on that machine would run it. The containerd store, which Docker Desktop uses, keeps the list under the name and only adds the other type's layers, so there the names did not move. `fetch_image.py` checks the list against the pinned digest, takes the one manifest of the platform, checks the manifest, the configuration and each layer against their digests and sizes, and writes them as `docker save` writes an image. It sends the registry's token to the registry only. On 2026-11-29, `deploy/build.sh --platform linux/amd64` on Q's arm64 Mac left the ids of `observatory-front`, `observatory-database`, `observatory-server`, the pinned names and Docker's whole list of images, containers and volumes as they were; the images file holds the amd64 manifests and configurations that `templates.rs` pins. A copy for arm64, loaded under a tag of its own, got the id of the pinned arm64 manifest.

### How a person builds and installs

On a developer machine, for a trial there:

```text
deploy/build.sh
observatory install --local --dir <folder> --images target/deploy/observatory-images-<version>-<arch>.tar
```

For a Linux server (the steps that `build.sh` prints at its end, and that step B5 will follow):

1. `deploy/build.sh --platform linux/<arch>`, with the server's processor type.
2. Copy `target/deploy/` to the server.
3. `sudo ./observatory-linux-<arch> install --images observatory-images-<version>-<arch>.tar`. The install checks the images file against `SHA256SUMS` beside it.

The install checks only the images file. Since 2026-11-29 `build.sh` ends by saying how to check every file that was copied: `sha256sum --check --ignore-missing SHA256SUMS` in their folder, before the install. `--ignore-missing` skips the lines of files that were not copied, such as the images file of the other processor type. It was, until 2026-11-29: "`build.sh` does not say to check the others; `sha256sum --check SHA256SUMS` in the copied folder checks the tool and the licence file too."

`--help` of `build.sh` and of `scripts/test-install.sh` prints the whole comment at the top of the script (since 2026-11-29; until then each stopped before its list, at "The script writes:" and at "The steps:").

To take a local trial down: `docker compose --file <folder>/compose.yaml down`, with `--volumes` to remove its data, and `sudo` in front when root made it ([[observatory-cli]]).

The files, `SHA256SUMS` and the two ways of building were checked against `deploy/build.sh` on 2026-12-02, and held. For this machine's type the script ends with "and loaded the image … into this machine's Docker." and "To try Observatory on this machine: observatory install --local --images target/deploy/<images file>". For the other type the server image is written with `docker buildx build --output type=docker,dest=<file>,name=observatory-server:<version>`. Both tools are built in every run, whatever `--platform` says.

### The service `reset` of the container file

Since step D4, on 2026-12-01, the container file that the host tool writes for an install has five services (was four): the https front, the server, the database, the one-off `admin`, and a second one-off, `reset` ([[reset-of-the-first-org-admin]], [[observatory-cli]]). The build did not change for it: `reset` runs the server's image, which holds `admin reset-admin` since that step.

| Part | Value |
| --- | --- |
| What it runs | `observatory-server admin reset-admin`, which prints the reset code of the first org admin, when `observatory reset-admin` calls it. Nothing else starts it: it is under the profile `admin`, and `restart` is `"no"` |
| Its image | The server's, with `pull_policy: never`, as every service has |
| What it holds | The settings, and the application's password alone. The one-off `admin` holds all three passwords |
| Its rights | The server's user, a read-only file system, every capability dropped, `no-new-privileges`, the network `database` only |
| Its log | None: `logging: driver: none`. Docker writes what a container with a log prints into the container's log file, and the reset code must reach no log. Every other service logs with the driver `local` |

To try a reset on a local trial: `cargo run -p observatory-cli -- reset-admin --dir <folder>`, then open the printed address, press "I have a reset code" at the sign-in, and enter the printed code. A trial whose files were written before step D4 has no service `reset`; write its files again with `--rewrite-files` first ([[reset-admin-on-an-install-written-before-the-reset-service]]).

### The file of licence texts

`THIRD-PARTY-LICENCES.txt` is in the image at `/usr/share/observatory/` and beside the tools. In order, it holds:

1. A title, `Third-party licences of Observatory <version>`, a list of what the file covers, and what it does not.
2. The crates compiled into either program, for either processor type, through `cargo-about`, grouped by licence. Since step D1 they include five crates under MPL-2.0, all in the server: `webauthn-rs`, `webauthn-rs-core`, `webauthn-rs-proto`, `webauthn-attestation-ca` and `crypto-glue`, each at its pinned version. The software passkey of the tests, `webauthn-authenticator-rs`, is in no program, so not in the file.
3. The notices of Rust's standard library, from the pinned toolchain's `COPYRIGHT-library.html`, turned into text by `deploy/html_to_text.py`.
4. musl's `COPYRIGHT`.
5. The SIL Open Font License texts of DM Sans and DM Mono ([[open-font-licence-for-fonts]]).
6. NSH's `LICENSE-APACHE`, and NSH's own list of the JavaScript packages in its browser runtime (`browser.<digest>/LICENSES.txt`).

**What it does not cover**, as its first lines say:

> It does not cover what NSH 0.7.2 does not publish: the Rust crates compiled into NSH's runtime for the browser (nsh.<digest>.wasm), and the origin and the licence of nsh-syntaxes.<digest>.bin and nsh-math.<digest>.bin, which the web app holds. NSH names neither. Nor does it cover the files of the server image's base, gcr.io/distroless/static-debian13, whose notices the image carries in /usr/share/doc/.

`nsh.<digest>.wasm` holds at least 31 Rust crates by the coordinator's count ([[licences-of-the-nsh-runtime]]).

**How it is checked.** The build fails unless `scripts/check_licence_texts.py` passes on the file:

- every third-party crate in `compiled-crates.txt` has an entry;
- the sections for Rust's standard library, musl, the fonts and NSH each hold words that only their licences hold, never the file's own headings (the fonts need "PERMISSION & CONDITIONS" twice, NSH needs the Apache licence's "TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION" and `base64-js`; added on 2026-12-02 from `REQUIRED` in the script: the standard library needs "Copyright notices for The Rust Standard Library", and musl "musl as a whole is licensed under the following standard MIT license");
- each of the two OFL texts, NSH's licence, musl's licence, NSH's package list and the standard library's text is in the file whole.

The script runs `cargo tree` itself, in the repository, when no list is given (was "from the caller's folder" until 2026-11-29: the Linux gate found that the self-test then missed `rust-toolchain.toml`). It needs Python 3.11 or newer, and exits 0 or 1. Its command line is `python3 -I scripts/check_licence_texts.py --texts FILE [--crates LIST] [--whole FILE ...]` (added on 2026-12-02). The file of licence texts, its six parts in their order and its stated limits were checked against the stage `licence-texts` of `deploy/Dockerfile` on 2026-12-02, and held; a built file was not read that day, because nothing was built. The file's headings are `== Rust crates ==`, `== Rust standard library ==`, `== musl ==`, `== Fonts ==` and `== NSH ==`, and it names musl 1.2.5, DM Sans 4.004 and DM Mono 1.000.

**`deploy/about.toml`** lists the licences `cargo-about` accepts: MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, Unicode-3.0, Unicode-DFS-2016 and Zlib, exactly the allow list of `deny.toml`. A self-test holds the two to each other. **A new MPL-2.0 crate that a shipped program compiles needs its own table in `deploy/about.toml`** (`[<name>]` with `accepted = ["MPL-2.0"]`), as well as its exception line in `deny.toml` ([[licence-check-in-the-gate]]). A crate that only tests use gets the exception and no table. Since step D1 `deny.toml` has an exception for each of the six MPL-2.0 crates of the passkey library, and `deploy/about.toml` a table for each of the five that the server compiles; `THIRD-PARTY-NOTICES.md` names all six with the address of each one's exact source. Was "Neither file has one yet" until 2026-11-30. Since 2026-11-30 a crate that only tests use gets no table: `cargo-about` leaves it out, and warns about a table for a crate it does not see. Since 2026-11-30 the self-test holds the tables in two tests: `cargo-about` allows MPL-2.0 only for crates that `deny.toml` allows it for, and a table exists for each MPL-2.0 crate that a program compiles (the same `cargo tree` lists that the build checks the licence texts against) and for no other. Was one test, "`cargo-about` allows MPL-2.0 for exactly the crates that the policy allows it for", and the rule "A new MPL-2.0 crate needs its own table", for every such crate, until 2026-11-30.

### The install test

```text
scripts/test-install.sh [--skip-build] [--keep] [--keep-volumes] [--port <PORT>]
                        [--browser-test] [--browser auto|docker|<PATH>]
```

The second line is new since step G1 (2026-12-01); until then the script had the first four options only.

It is check 2.1 of the plan in its automated form, which step B4 runs. It runs as a user who is not root, who may use Docker, with curl, Python 3.11 or newer, the Compose plugin and `buildx`. It needs cargo only off Linux. Since 2026-11-29 it checks the Compose plugin by the install's own rule: it reads the oldest version from `OLDEST_COMPOSE` in `crates/observatory-cli/src/checks.rs` (now 2.20.2), reads `docker compose version --short` as the install does, and stops with "Docker Compose … is too old for the install, which needs version … or newer" before it builds. It was, until 2026-11-29: "the Compose plugin and `buildx`; the install itself needs Compose 2.20.2 or newer", and the script checked only that `docker compose version` answered. Since step G1 (2026-12-01), with `--browser-test` or `--browser` it also needs a browser, and checks for one before it builds: a Chrome or Chromium on the machine, or `--browser docker`. With none it stops with a sentence that says to install Chromium, to name a browser with `--browser <path>` or `OBSERVATORY_BROWSER`, or to pass `--browser docker`.

The options (added on 2026-12-02 from the script): `--skip-build` uses what `deploy/build.sh` wrote before; `--keep` leaves the trial running; `--keep-volumes` takes the containers down and leaves the three volumes; `--port` is the trial's port, and without it the script takes a free one; `--browser-test` also runs step 8; `--browser` names the browser and means `--browser-test`. The script refuses root, and an option that it does not know. The trial's folder is a new one under `TMPDIR`, `observatory-install-test.XXXXXX`.

1. Runs `deploy/build.sh`, unless `--skip-build`.
2. Installs a local trial from the files: on Linux with `target/deploy/observatory-linux-<arch>`, elsewhere with a host tool built by cargo; `install --local --port --dir --images --accept-earlier-data`. It hides the setup code in what it prints, and checks the two printed lines. Since 2026-11-30 it reads the code only from the line "    XXXX-XXXX    works until the first account is made, and at most until … UTC", and hides any printed code of that form whatever words follow it; it matched "works once, until …" until then.
3. Through the front: `/readyz` is ready; `/` is the page with its content policy and `no-cache`; every script and style sheet the page names, and `nsh.*.wasm` asked for with brotli, answer with their types and the year-long cache; `GET /api/v1/status` is `{"claimed":false}`; `GET /api/v1/setup` is the first row exactly. It loads the files; it does not run them.
4. Sends the printed code to `POST /api/v1/setup/claim` with an `Origin` and a cookie jar; `GET /api/v1/setup` then gives the second row with the ticket's cookie, and the first without it. Since 2026-12-01 the code goes to curl on its standard input (`--data-binary @-`); until then it stood on curl's command line, where every user of the machine could read it.
5. Runs `observatory status`.
6. Checks that no log of the containers and no health check result holds the code, in three forms. Since step D4 a real install can print a second secret, the reset code. The install test does not run `observatory reset-admin` yet, so it does not search for one; step G1 does, and must search Docker's log files for the one-off containers too. Since 2026-12-01 the shell itself compares, where `grep` got the code on its command line until then. Since step G1 the browser test of step 8 runs `observatory reset-admin` and searches for the reset code, also in Docker's log files of the one-off containers; without `--browser-test` nothing does.
7. Checks the image's licence file with `scripts/check_licence_texts.py`. Added on 2026-12-02: it copies the file out of `observatory-server:<version>`, and checks it against `target/deploy/compiled-crates.txt` and, whole, the two OFL texts of `app/assets/fonts/`.
8. With `--browser-test`, since step G1 (2026-12-01): runs `scripts/browser_test.py` against the trial, with the host tool, the images file and the chosen browser. The setup code goes to it on standard input. See "The browser test" below. The browser test claims the trial, so with `--keep` the trial that is left is claimed.

On its end, on an error, and on Ctrl-C or SIGTERM, it takes the trial down with `docker compose ... down --remove-orphans --volumes` and removes the folder. `--keep` leaves the trial running and prints how to take it down; `--keep-volumes` keeps the volumes. The take-down is step 9 in the script's own list since step G1 (was step 8). With the browser test it first stops the test's two helper containers, `<project>-browser-test` and `<project>-browser-test-logs`, when the test was stopped before it removed them.

The steps and the flags were checked against `scripts/test-install.sh` on 2026-12-02, and held. Added that day: in step 2 the two printed lines are "✓ Observatory is running at <address>" and "Open <address> and enter this code:"; in step 3 the scripts must be `text/javascript`, the style sheets `text/css` and the runtime `application/wasm`, each with `public, max-age=31536000, immutable`, and the page's policy must hold `script-src 'self' 'wasm-unsafe-eval'`; in step 4 the claim must answer `{"ticket_expires_in_seconds":1800}`; in step 6 the three forms are the code as printed, without its hyphen, and in small letters, and the health check results are the server's. The take-down finds the trial's project in its `install.toml`, or else by the label that Compose gives its containers. Ctrl-C ends the script with status 130 and SIGTERM with 143. The script ends with "The install test passed."

### The browser test

Since step G1 (2026-12-01, [[browser-test-of-the-install]]). Its choices are proposed in [[browser-test-choices]].

```text
python3 -I scripts/browser_test.py --dir <FOLDER> --tool <OBSERVATORY> [--browser auto|docker|<PATH>]
                                   [--images <FILE>] [--setup-code-on-stdin]
python3 -I scripts/browser_test.py --check-browser [--browser auto|docker|<PATH>]
```

It drives a real Chromium through every screen of a running install that is not claimed, and then searches everything the install wrote for the secrets that the run saw. It is one Python script with the standard library alone, and speaks the DevTools protocol through the browser's two pipes, so it opens no port. It finds each field and button in the accessibility tree, by its role and its name.

| Part | What it does |
| --- | --- |
| The paths | Step 1 with the setup code; step 2 with a virtual passkey; sign out and sign in; a second claim from a second browser, and `observatory setup-code`, which must refuse; a third browser's session from before the reset; a reset with `observatory reset-admin`; then the old session and the old passkey, which must both be refused. The page is closed and opened again after step 1, after step 2, after the sign-out, after the reset code is checked and after the reset |
| The values | The setup code and the reset code; the claim ticket's and every session's cookie, with its bytes and its SHA-256 digest; every cookie of a sign-in's options; every challenge; every credential id |
| The places | The containers' logs; Docker's own files of each container, also of the one-off containers `reset` and `admin`; the health check results; the files of the install's folder but for `secrets/`; the rows of the audit log |
| The proof of the search | A planted marker in the server's log and in the log file of a one-off container; a text that must be there in the health check results, in `install.toml` and in the audit log. A place that cannot be read fails the test |
| The second run | With `--images` it runs `observatory install --rewrite-files` again, as for an upgrade, and searches a second time |

The paths, the values, the places, the proof and the second run were checked against the comment at the top of `scripts/browser_test.py` and its options on 2026-12-02, and held. Added that day: without `--setup-code-on-stdin` the test makes a new setup code itself, with `observatory setup-code`; the run must have seen exactly one setup code, one reset code, one claim ticket, four sessions and two credential ids; the test reads the health check results right after each moment that a secret passed, because Docker keeps only the last five results of a container; it needs Python 3.11 or newer; `--check-browser` only says whether the test has a browser. The number of checks below was not counted on 2026-12-02: that needs a run, and the source has 35 places that print a check, some of them in loops.

A full run prints 41 checks since 2026-12-02 (was 38): the page's declared icon and no request for `/favicon.ico` at the first load, the return key from "Your name" to "Work email" and on to "Company name" at step 2, and no request of the run answered 404. [[browser-test-of-the-install]] lists them one by one, with the forms of each value and the proof for each place.

| `--browser` | The browser |
| --- | --- |
| `auto`, the default | The program that `OBSERVATORY_BROWSER` names, or else a Chrome or Chromium of the machine |
| `docker` | The image `chromedp/headless-shell:159.0.8154.34`, pinned by its digest in `BROWSER_IMAGE` of the script, in a container on the machine's network that logs nowhere. It needs Docker for Linux. Docker downloads it once |
| A path | That Chrome or Chromium |

It needs Docker with root rights: a helper container reads Docker's own containers folder, read-only, to copy the files of the one-off containers before Docker removes them.

The two helper containers, added on 2026-12-02 from the script. `<project>-browser-test` is the browser of `--browser docker`: user `1000:1000`, every capability dropped, `no-new-privileges`, a read-only file system but for `/tmp`, the log driver `none`, and Chromium's own sandbox off, because a container lacks the rights for it. `<project>-browser-test-logs` is the helper that reads Docker's files: it runs the install's own database image as root with the one capability `DAC_READ_SEARCH`, on no network, with a read-only file system. On a Mac, `auto` looks first for Google Chrome and Chromium in `/Applications` and `~/Applications`; then, on every machine, for `chromium`, `chromium-browser`, `google-chrome`, `google-chrome-stable` and `chrome` on the `PATH`.

### The install test in a Linux container, and the workflow

Since step G1 (2026-12-01).

- `scripts/test-install-in-linux.sh [options of the install test]` runs `scripts/test-install.sh --browser docker` in an `ubuntu:24.04` container of the machine's own processor type. It is the Linux check of steps B4 and G1 while CI is paused, as `scripts/gate-in-linux.sh` is for the gate ([[ci-paused-on-github]]). The container gets Docker's socket with the `docker` command and its `buildx` and Compose plugins, the machine's network, the repository at the same path as on the machine with a `TMPDIR` inside it (`target/install-test`), and a user who is not root, has the machine's user id and is in the group that owns the socket. The same path is needed because Docker mounts the trial's files by their path on the machine.
- `.github/workflows/install.yml` is the workflow "Install test": one job on `ubuntu-24.04` that checks the repository out and runs `./scripts/test-install.sh --browser docker`, on a push to `main`, on a pull request and by hand, with a limit of 60 minutes. It is step B4's job and carries step G1. It has never run.

Both were checked against the two files on 2026-12-02, and held. Added that day: the Linux container installs `ca-certificates`, `curl`, `python3`, `docker.io`, `docker-buildx` and `docker-compose-v2`, and when root runs the script the test's user gets the id 1000; the workflow may only read the repository (`permissions: contents: read`), a new run on the same branch cancels the one before it, and its checkout keeps no credentials.

### Self-tests in the gate

| Self-test | Tests | What it proves |
| --- | --- | --- |
| `scripts/tests/test_check_licence_texts.py` | 23 on 2026-12-02 by a count of the source; this cell said 21 until 2026-12-02, and the text below the table gives the steps from 21 to 23 | The check fails on a crate without its licence, and on a file without the fonts or NSH; `deploy/about.toml` keeps the list of `deny.toml` |
| `scripts/tests/test_html_to_text.py` | 20 | Text, lists, links and entities come through, and no character of the page is lost, also of the pinned toolchain's own page (that test skips when the machine lacks the page) |
| `scripts/tests/test_merge_images.py` | 13 | With small made-up archives: every image and tag is in the join; a tag that two archives give, or a broken archive, is refused with one sentence and leaves no file |
| `scripts/tests/test_fetch_image.py` | 16 | Against a fake registry on the machine: the platform's manifest is written as `docker save` writes it, under the tag, and `merge_images.py` joins it; the token never reaches the address a layer is sent on to; a list, a manifest, a configuration or a layer with other bytes, a layer cut short, a list without the platform, a pin of one manifest, a bad reference and a registry that cannot be reached are refused with one sentence, and leave no file. New on 2026-11-29 |
| `scripts/tests/test_deploy_scripts.py` | 5 | `--help` of `build.sh` and of `test-install.sh` is the whole comment at their top; the install test takes Compose as new as `OLDEST_COMPOSE` and refuses an older one, a missing plugin and a version it cannot read (skipped as root). New on 2026-11-29. Since step G1 (2026-12-01) it has 7 tests: a browser that is no file is refused before anything is built or installed, and the sentence for an unknown option names `--browser-test` and `--browser`; both skip as root |
| `scripts/tests/test_browser_test.py` | 62 since 2026-12-02, was 58 | Without Docker and without a browser: the forms of each secret; the search finds a value and never prints it; how a browser is found, and the sentence with "Install Chromium"; the DevTools protocol on two pipes against a made-up browser; how a page waits for its requests; each name of a field or a button that the test looks for is the text under its key in `app/wording.ts`; no script hands a code to a program as an argument; a place that cannot be read fails. New on 2026-12-01 (step G1) |

The gate runs the first two under "Licences" and the other three in the step "The images file" (was "the third", until 2026-11-29) ([[back-end-gate]]). `scripts/check_licence_texts.py`'s self-test has 22 tests since 2026-11-29 (was 21): its `--help` names every part that the check requires. It has 23 since 2026-11-30 (was 22): the test of `deploy/about.toml`'s tables is split in two (see above). Since step G1 (2026-12-01) that step also runs `scripts/tests/test_browser_test.py`, so it runs four of the six. The numbers of tests were counted in the source on 2026-12-02: 23, 20, 13, 16, 7 and 62. The self-tests were not run that day.

## Depends on

- Docker with `buildx`, and the network, for `build.sh`. Also Python 3.9 or newer for `build.sh` and its three helper scripts, and Python 3.11 or newer for `scripts/check_licence_texts.py`, the install test and the browser test (added on 2026-12-02).
- `nsh` 0.7.2 and the app ([[app]]); the two programs ([[observatory-server]], [[observatory-cli]]).
- `cargo-about` 0.9.3; the pinned images above.

## Key decisions

- [[dependency-licences-and-advisories]]: Q's decision 2 of 2026-11-28, the licence texts generated by the build ([[licence-texts-in-what-we-ship]]).
- [[open-font-licence-for-fonts]]: the fonts under the SIL Open Font License.
- [[images-and-start-choices]]: the choices of step B3. Proposed; Q reviews them before step D.
- [[first-account-choices]]: choices 1 and 55 of step D1, the passkey library and its MPL-2.0 crates. Proposed. MPL-2.0 itself is Q's decision 5 of [[install-and-claim-decisions]].

## Known issues

- The licence file cannot cover what NSH's browser runtime holds, because NSH publishes no licences for it ([[licences-of-the-nsh-runtime]]).
- The install test (`scripts/test-install.sh`) does not run `observatory reset-admin`. That the reset code reaches no log is held by a test of the host tool's container file, and by what the builder of the fix observed on Docker 29.7.2; no script checks it against a real install yet. Found on 2026-12-01. Since step G1 (2026-12-01) the install test does, with `--browser-test`: the browser test runs `observatory reset-admin` against the trial, proves that the one-off container `reset` had the log driver `none` and no log file, and searches for the reset code everywhere else. Without `--browser-test` this issue stands as written.
- An install whose files were written before step D4 has no service `reset` ([[reset-admin-on-an-install-written-before-the-reset-service]]).
- The host tool pins Caddy and PostgreSQL, but not the server image it was built with. Someone who replaces both the images file and `SHA256SUMS` gets a tampered server image installed ([[server-image-pinned-by-the-host-tool]]).
- Only the arm64 build has been run, on Q's Mac. The x86-64 host tool and image have been built and loaded, not run ([[install-proven-on-x86-64]]). Since step G1 the browser test has run on arm64 only as well, on the Mac and in a Linux container.
- The workflow `.github/workflows/install.yml` has never run: CI is paused ([[ci-paused-on-github]]). Nothing runs the browser test unless a person runs the install test with it ([[browser-test-in-the-gate-or-with-the-install-test]]).
- A second `observatory install --rewrite-files` makes every container anew, and their earlier logs are gone. The browser test searches before that run for this reason ([[logs-lost-at-a-second-install-run]]).
- Fixed on 2026-12-02 (`3bfa6df`): each reading of the health check results has a running number, the test presses the return key in step 2's first two fields, and it checks the page's declared icon and that no request answers 404. The known issue read, until then: "Found while step G1 was recorded on 2026-12-02, not fixed: the browser test keeps its readings of the health check results by the name of their moment, and its four sign-ins share one name. So the readings after the first three sign-ins are replaced before the search. And the test does not press the return key in step 2's first field or check `/favicon.ico`, which the plan's note asked for ([[browser-test-of-the-install]])."
- Done on 2026-12-02: the run of `scripts/test-install-in-linux.sh` on `3bfa6df` passed ([[browser-test-of-the-install]], "Follow-ups" and "Verification"). This line read, until the sweep of 2026-12-02 corrected it ([[phase-2-leftovers]]): "`scripts/test-install-in-linux.sh` was last run at `7095c6f`, before the fixes of `3bfa6df`. On the Mac the install test with the browser test passed with them."
- The Chromium image that the browser test pins is raised by hand. Nothing checks its age ([[small-choices-left-by-phase-2]], row 5).
- What the check of this page on 2026-12-02 could not prove, because it ran no Docker, no build, no install test and no self-test: what a real `target/deploy/` holds; the built file of licence texts; the number of checks that the browser test prints; every sentence here that tells what a run did or observed; and that the workflow's checkout commit is v7.0.1. Those sentences stand as they were written. No fault was found in `deploy/`, the scripts or the workflow, or in their comments.
- The page's cache relies on each file's etag and time. A reproducible build with fixed file times would break it (`src/http/site.rs`, [[observatory-server]]).
- Since step F5 (2026-12-01) `app/nsh.json` names an icon for the browser app, so the site that the `web-app` stage packs holds icon files too: by the comment in `app/config.test.ts`, `nsh package --target web` resizes `app/assets/icon.png` to 32, 180, 192 and 512 pixels. The icon is this project's own drawing, so the file of licence texts needs no entry for it. The files' names in the packed site were not read when this was written ([[what-comes-after]]).
- Fixed on 2026-11-29: `--help` of `build.sh` and of `test-install.sh` prints the whole comment; the Dockerfile's comment on bumping NSH lists every place that changes (the three URLs and checksums of `nsh-amd64`, `nsh-arm64` and `nsh-web`, both `ARG NSH_VERSION` lines, `app/nsh.json` and `app/testing/nsh.json`, the version that `scripts/lint.sh` and `README.md` name, while `scripts/lint.sh`, `scripts/gate-in-linux.sh` and `.github/workflows/rust.yml` follow `app/nsh.json`), and so does its sentence when `app/nsh.json` names another version; `check_licence_texts.py --help` names Rust's standard library and musl, with a test. The known issue read, until 2026-11-29: "Text that is out of date, found on 2026-11-29 and not fixed, because the record changes no code: `--help` of `build.sh` stops at "The script writes:" before its list, and `test-install.sh`'s at "The steps:"; the Dockerfile's comment on bumping NSH names two URLs and two checksums, but the runtime's URL and checksum and both `ARG NSH_VERSION` lines change too; `check_licence_texts.py --help` leaves out Rust's standard library and musl."
- Fixed on 2026-11-29: on Docker's older store of images, a build for the other processor type moved the local tags `observatory-front:…` and `observatory-database:…`, and the pinned names, to that type's images. The build now downloads that type's pinned images without the local Docker (`deploy/fetch_image.py`, above). Found on 2026-11-29 by reading `build.sh`; it had not been recorded as an issue.
- Fixed on 2026-11-29: `test-install.sh` checked only that `docker compose version` answered, while the install needs 2.20.2 or newer; and `SHA256SUMS` left out `compiled-crates.txt`, and `build.sh` said nothing of how to check the files. Both are described above, with their old wording.
