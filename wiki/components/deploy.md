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
owner: Q
created: 2026-11-29
updated: 2026-12-01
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
related:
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
tags:
  - build
  - install
  - licence
  - phase-2
---

## Purpose

`deploy/` builds what a company installs: the server image, the host tool `observatory` for Linux on x86-64 and arm64, and the one file of licence texts that goes with both. `scripts/test-install.sh` proves that an install from those files works.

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

The image has no health check and no read-only setting of its own: the container file that the host tool writes gives both ([[observatory-cli]]). The Caddy and PostgreSQL images are not built here; their pins are in `crates/observatory-cli/src/templates.rs`.

`.dockerignore` leaves out everything, then lets in only `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `LICENSE`, `crates/`, `app/`, `deploy/about.toml`, `deploy/about.hbs`, `deploy/html_to_text.py` and `scripts/check_licence_texts.py`. Inside those it drops `target`, `.nsh`, `node_modules`, `__pycache__`, `.DS_Store`, `.env` files, `*.pem` and `*.key`.

### The pins

| Pin | Where |
| --- | --- |
| Rust 1.99.1 and its image | `deploy/Dockerfile`, checked against `rust-toolchain.toml` |
| `nsh` 0.7.2 and its web runtime | `deploy/Dockerfile` (two `ARG NSH_VERSION` lines, two URLs and checksums for `nsh`, one for the runtime), checked against `app/nsh.json` |
| `cargo-about` 0.9.3 | `deploy/Dockerfile` |
| musl's licence, v1.2.5 | `deploy/Dockerfile` |
| The distroless base and the Python image | `deploy/Dockerfile`, by digest |
| Caddy 2.11.9 and PostgreSQL 19.0 | `crates/observatory-cli/src/templates.rs`, each with five ids; `build.sh` reads them from there |

### What `deploy/build.sh` writes

```text
deploy/build.sh [--platform linux/amd64|linux/arm64]
```

It needs Docker running, `buildx`, `python3` and the network. Without `--platform` it builds for Docker's own processor type. It writes `target/deploy/`:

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
- the sections for Rust's standard library, musl, the fonts and NSH each hold words that only their licences hold, never the file's own headings (the fonts need "PERMISSION & CONDITIONS" twice, NSH needs the Apache licence's "TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION" and `base64-js`);
- each of the two OFL texts, NSH's licence, musl's licence, NSH's package list and the standard library's text is in the file whole.

The script runs `cargo tree` itself, in the repository, when no list is given (was "from the caller's folder" until 2026-11-29: the Linux gate found that the self-test then missed `rust-toolchain.toml`). It needs Python 3.11 or newer, and exits 0 or 1.

**`deploy/about.toml`** lists the licences `cargo-about` accepts: MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, Unicode-3.0, Unicode-DFS-2016 and Zlib, exactly the allow list of `deny.toml`. A self-test holds the two to each other. **A new MPL-2.0 crate that a shipped program compiles needs its own table in `deploy/about.toml`** (`[<name>]` with `accepted = ["MPL-2.0"]`), as well as its exception line in `deny.toml` ([[licence-check-in-the-gate]]). A crate that only tests use gets the exception and no table. Since step D1 `deny.toml` has an exception for each of the six MPL-2.0 crates of the passkey library, and `deploy/about.toml` a table for each of the five that the server compiles; `THIRD-PARTY-NOTICES.md` names all six with the address of each one's exact source. Was "Neither file has one yet" until 2026-11-30. Since 2026-11-30 a crate that only tests use gets no table: `cargo-about` leaves it out, and warns about a table for a crate it does not see. Since 2026-11-30 the self-test holds the tables in two tests: `cargo-about` allows MPL-2.0 only for crates that `deny.toml` allows it for, and a table exists for each MPL-2.0 crate that a program compiles (the same `cargo tree` lists that the build checks the licence texts against) and for no other. Was one test, "`cargo-about` allows MPL-2.0 for exactly the crates that the policy allows it for", and the rule "A new MPL-2.0 crate needs its own table", for every such crate, until 2026-11-30.

### The install test

```text
scripts/test-install.sh [--skip-build] [--keep] [--keep-volumes] [--port <PORT>]
```

It is check 2.1 of the plan in its automated form, which step B4 runs. It runs as a user who is not root, who may use Docker, with curl, Python 3.11 or newer, the Compose plugin and `buildx`. It needs cargo only off Linux. Since 2026-11-29 it checks the Compose plugin by the install's own rule: it reads the oldest version from `OLDEST_COMPOSE` in `crates/observatory-cli/src/checks.rs` (now 2.20.2), reads `docker compose version --short` as the install does, and stops with "Docker Compose … is too old for the install, which needs version … or newer" before it builds. It was, until 2026-11-29: "the Compose plugin and `buildx`; the install itself needs Compose 2.20.2 or newer", and the script checked only that `docker compose version` answered.

1. Runs `deploy/build.sh`, unless `--skip-build`.
2. Installs a local trial from the files: on Linux with `target/deploy/observatory-linux-<arch>`, elsewhere with a host tool built by cargo; `install --local --port --dir --images --accept-earlier-data`. It hides the setup code in what it prints, and checks the two printed lines. Since 2026-11-30 it reads the code only from the line "    XXXX-XXXX    works until the first account is made, and at most until … UTC", and hides any printed code of that form whatever words follow it; it matched "works once, until …" until then.
3. Through the front: `/readyz` is ready; `/` is the page with its content policy and `no-cache`; every script and style sheet the page names, and `nsh.*.wasm` asked for with brotli, answer with their types and the year-long cache; `GET /api/v1/status` is `{"claimed":false}`; `GET /api/v1/setup` is the first row exactly. It loads the files; it does not run them.
4. Sends the printed code to `POST /api/v1/setup/claim` with an `Origin` and a cookie jar; `GET /api/v1/setup` then gives the second row with the ticket's cookie, and the first without it.
5. Runs `observatory status`.
6. Checks that no log of the containers and no health check result holds the code, in three forms. Since step D4 a real install can print a second secret, the reset code. The install test does not run `observatory reset-admin` yet, so it does not search for one; step G1 does, and must search Docker's log files for the one-off containers too.
7. Checks the image's licence file with `scripts/check_licence_texts.py`.

On its end, on an error, and on Ctrl-C or SIGTERM, it takes the trial down with `docker compose ... down --remove-orphans --volumes` and removes the folder. `--keep` leaves the trial running and prints how to take it down; `--keep-volumes` keeps the volumes.

### Self-tests in the gate

| Self-test | Tests | What it proves |
| --- | --- | --- |
| `scripts/tests/test_check_licence_texts.py` | 21 | The check fails on a crate without its licence, and on a file without the fonts or NSH; `deploy/about.toml` keeps the list of `deny.toml` |
| `scripts/tests/test_html_to_text.py` | 20 | Text, lists, links and entities come through, and no character of the page is lost, also of the pinned toolchain's own page (that test skips when the machine lacks the page) |
| `scripts/tests/test_merge_images.py` | 13 | With small made-up archives: every image and tag is in the join; a tag that two archives give, or a broken archive, is refused with one sentence and leaves no file |
| `scripts/tests/test_fetch_image.py` | 16 | Against a fake registry on the machine: the platform's manifest is written as `docker save` writes it, under the tag, and `merge_images.py` joins it; the token never reaches the address a layer is sent on to; a list, a manifest, a configuration or a layer with other bytes, a layer cut short, a list without the platform, a pin of one manifest, a bad reference and a registry that cannot be reached are refused with one sentence, and leave no file. New on 2026-11-29 |
| `scripts/tests/test_deploy_scripts.py` | 5 | `--help` of `build.sh` and of `test-install.sh` is the whole comment at their top; the install test takes Compose as new as `OLDEST_COMPOSE` and refuses an older one, a missing plugin and a version it cannot read (skipped as root). New on 2026-11-29 |

The gate runs the first two under "Licences" and the other three in the step "The images file" (was "the third", until 2026-11-29) ([[back-end-gate]]). `scripts/check_licence_texts.py`'s self-test has 22 tests since 2026-11-29 (was 21): its `--help` names every part that the check requires. It has 23 since 2026-11-30 (was 22): the test of `deploy/about.toml`'s tables is split in two (see above).

## Depends on

- Docker with `buildx`, and the network, for `build.sh`.
- `nsh` 0.7.2 and the app ([[app]]); the two programs ([[observatory-server]], [[observatory-cli]]).
- `cargo-about` 0.9.3; the pinned images above.

## Key decisions

- [[dependency-licences-and-advisories]]: Q's decision 2 of 2026-11-28, the licence texts generated by the build ([[licence-texts-in-what-we-ship]]).
- [[open-font-licence-for-fonts]]: the fonts under the SIL Open Font License.
- [[images-and-start-choices]]: the choices of step B3. Proposed; Q reviews them before step D.
- [[first-account-choices]]: choices 1 and 55 of step D1, the passkey library and its MPL-2.0 crates. Proposed. MPL-2.0 itself is Q's decision 5 of [[install-and-claim-decisions]].

## Known issues

- The licence file cannot cover what NSH's browser runtime holds, because NSH publishes no licences for it ([[licences-of-the-nsh-runtime]]).
- The install test (`scripts/test-install.sh`) does not run `observatory reset-admin`. That the reset code reaches no log is held by a test of the host tool's container file, and by what the builder of the fix observed on Docker 29.7.2; no script checks it against a real install yet. Found on 2026-12-01.
- An install whose files were written before step D4 has no service `reset` ([[reset-admin-on-an-install-written-before-the-reset-service]]).
- The host tool pins Caddy and PostgreSQL, but not the server image it was built with. Someone who replaces both the images file and `SHA256SUMS` gets a tampered server image installed ([[server-image-pinned-by-the-host-tool]]).
- Only the arm64 build has been run, on Q's Mac. The x86-64 host tool and image have been built and loaded, not run ([[install-proven-on-x86-64]]).
- The page's cache relies on each file's etag and time. A reproducible build with fixed file times would break it (`src/http/site.rs`, [[observatory-server]]).
- Since step F5 (2026-12-01) `app/nsh.json` names an icon for the browser app, so the site that the `web-app` stage packs holds icon files too: by the comment in `app/config.test.ts`, `nsh package --target web` resizes `app/assets/icon.png` to 32, 180, 192 and 512 pixels. The icon is this project's own drawing, so the file of licence texts needs no entry for it. The files' names in the packed site were not read when this was written ([[what-comes-after]]).
- Fixed on 2026-11-29: `--help` of `build.sh` and of `test-install.sh` prints the whole comment; the Dockerfile's comment on bumping NSH lists every place that changes (the three URLs and checksums of `nsh-amd64`, `nsh-arm64` and `nsh-web`, both `ARG NSH_VERSION` lines, `app/nsh.json` and `app/testing/nsh.json`, the version that `scripts/lint.sh` and `README.md` name, while `scripts/lint.sh`, `scripts/gate-in-linux.sh` and `.github/workflows/rust.yml` follow `app/nsh.json`), and so does its sentence when `app/nsh.json` names another version; `check_licence_texts.py --help` names Rust's standard library and musl, with a test. The known issue read, until 2026-11-29: "Text that is out of date, found on 2026-11-29 and not fixed, because the record changes no code: `--help` of `build.sh` stops at "The script writes:" before its list, and `test-install.sh`'s at "The steps:"; the Dockerfile's comment on bumping NSH names two URLs and two checksums, but the runtime's URL and checksum and both `ARG NSH_VERSION` lines change too; `check_licence_texts.py --help` leaves out Rust's standard library and musl."
- Fixed on 2026-11-29: on Docker's older store of images, a build for the other processor type moved the local tags `observatory-front:…` and `observatory-database:…`, and the pinned names, to that type's images. The build now downloads that type's pinned images without the local Docker (`deploy/fetch_image.py`, above). Found on 2026-11-29 by reading `build.sh`; it had not been recorded as an issue.
- Fixed on 2026-11-29: `test-install.sh` checked only that `docker compose version` answered, while the install needs 2.20.2 or newer; and `SHA256SUMS` left out `compiled-crates.txt`, and `build.sh` said nothing of how to check the files. Both are described above, with their old wording.
