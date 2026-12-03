---
title: "The images and the start of the install: choices made in step B3"
type: decision
project: observatory
status: proposed
decided-date:
decided-by:
supersedes:
created: 2026-11-29
updated: 2026-12-02
sources:
  - deploy/Dockerfile
  - deploy/build.sh
  - deploy/about.toml
  - deploy/merge_images.py
  - scripts/check_licence_texts.py
  - scripts/test-install.sh
  - crates/observatory-server/src/http/site.rs
  - crates/observatory-server/src/cli/probe.rs
  - crates/observatory-server/src/settings.rs
  - crates/observatory-cli/src/start.rs
  - crates/observatory-cli/src/running.rs
  - crates/observatory-cli/src/templates.rs
  - crates/observatory-cli/src/checks.rs
  - crates/observatory-cli/templates/compose.yaml
  - git log main..51bb3a2
related:
  - "[[keys-and-sign-in-decisions]]"
  - "[[phase-2-open-points]]"
  - "[[install-and-claim]]"
  - "[[images-and-start]]"
  - "[[deploy]]"
  - "[[observatory-cli]]"
  - "[[observatory-server]]"
  - "[[app]]"
  - "[[host-tool-choices]]"
  - "[[claim-choices]]"
  - "[[app-shell-choices]]"
  - "[[setup-state-choices]]"
  - "[[database-choices]]"
  - "[[audit-log-choices]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[dependency-licences-and-advisories]]"
  - "[[licence-texts-in-what-we-ship]]"
  - "[[licences-of-the-nsh-runtime]]"
  - "[[server-image-pinned-by-the-host-tool]]"
  - "[[install-proven-on-x86-64]]"
  - "[[setup-state]]"
  - "[[reset-choices]]"
  - "[[browser-test-choices]]"
  - "[[repository-public-date]]"
  - "[[first-account-with-a-passkey]]"
  - "[[keys-and-sign-in]]"
  - "[[licences-of-what-phase-3-adds]]"
  - "[[phase-2-choices-that-phase-3-builds-on]]"
tags:
  - install
  - build
  - host-tool
  - server
  - security
  - phase-2
---

## Context

Step B3 of [[install-and-claim]] builds the server image and the static host tool, and the start of the install. Earlier decisions fix the frame:

- Choice 1 of [[install-and-claim-technical-choices]], accepted: two programs, and the host tool holds no database code; it calls the server program in its container. Choice 4: Caddy 2 in front. Choice 11: secrets as files.
- Q's decision 2 of 2026-11-28 ([[dependency-licences-and-advisories]]): the build writes one file with the licence text of every dependency, in the image and beside the host tool.
- [[host-tool-choices]], proposed: the checks, the files and the container file of steps B1 and B2, and the seam of the start.
- The plan's note at B3: the proposal of the builder of F1 for serving the web app ([[app]]).

Claude made the choices below while building the step on 2026-11-29 ([[images-and-start]]). One agent built it, and a second reviewed it on its own with five real local installs; the choices include what the review and the joining with step E1 changed. Every row is proposed until Q accepts it.

### How to review

The choices are in seven groups, one per sitting. Each row names the option not taken and why. Where the code gives no reason, the row says "Claude's reading".

| Sitting | Group | Choices |
| --- | --- | --- |
| 1 | The build | 1 to 8 |
| 2 | The file of licence texts | 9 to 14 |
| 3 | Serving the web app | 15 to 24 |
| 4 | The probes and the health check | 25 to 29 |
| 5 | The images on the company's server | 30 to 36 |
| 6 | The start | 37 to 46 |
| 7 | `status`, `setup-code`, and the install test | 47 to 53 |

### Weigh these most

| # | Why |
| --- | --- |
| 32 | The server's image is checked to exist, not pinned by digest as Caddy and PostgreSQL are. Someone who replaces both the images file and `SHA256SUMS` gets a tampered server installed ([[server-image-pinned-by-the-host-tool]]) |
| 12 | The licence file cannot cover what NSH's browser runtime holds, and says so ([[licences-of-the-nsh-runtime]]) |
| 1 | A base image with no shell. Nobody can open a shell in the server's container to look around |
| 18 | The content policy allows `'wasm-unsafe-eval'`, which NSH's runtime needs |
| 16 | The page is `no-cache` and relies on its etag and its time. A build with fixed file times would serve an old page |
| 40 | The first setup code is made with `exec` in the running server, not in a one-off container |
| 43 | The expiry is printed in UTC, from the host tool's clock, where the prototype shows a local time |
| 44 | A start that fails half-way runs again with `--rewrite-files` |

## Decision

Build the images and the start on the 53 choices below.

### 1. The build

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 1 | The server image is `gcr.io/distroless/static-debian13:nonroot`, pinned by digest: no shell and no package manager, user 65532, the program as the entry point | A Debian or Alpine base: a shell and packages that the server never uses, each a thing to patch. The cost: no shell in the container to look around |
| 2 | Every program is static, built for musl, and the build refuses one that `readelf` shows needs a loader or a library | A program linked against glibc: it would need the base image's libraries, and the host tool must run on any Linux server |
| 3 | One build file makes both programs for both x86-64 and arm64, cross-compiled from the build machine's own processor type with `rust-lld` | One build per processor type under an emulator: Claude's reading, it is slow, and the plan names one build file |
| 4 | Every base image, the Dockerfile's syntax, `nsh`, its web runtime, musl's licence and `cargo-about` are pinned by digest, checksum or exact version. The build checks the Rust version against `rust-toolchain.toml` and the version against the workspace's | Floating tags: two builds of one commit could differ |
| 5 | The sources are fetched once (`cargo fetch --locked`); the programs, the web app and the crates' licences are built with no network (`--network=none`, `--offline`, `--frozen`) | A build that may reach the network: a step could take something unpinned |
| 6 | The web app is packaged in the build by `nsh` 0.7.2 (`nsh package app --target web`), and the build checks that `app/nsh.json` names that version | Package it on the developer's machine and copy it in: the image would hold what that machine had |
| 7 | `.dockerignore` leaves out everything, then lets in only what the build needs, and inside that drops build output, `.env` files, keys and certificates | Leave out a list of known files: a new secret file would reach a layer |
| 8 | `deploy/build.sh` builds for this machine's processor type by default, and for the other with `--platform`. For the other it never loads the server image into this machine's Docker; `merge_images.py` joins the archives. No tag a person uses is moved | Load every build: the local Docker would hold a foreign image under the working tag |

### 2. The file of licence texts

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 9 | One file, `THIRD-PARTY-LICENCES.txt`, in the image at `/usr/share/observatory/` and beside the host tools in `target/deploy/` | A file per crate: the decision asks for one |
| 10 | The crates' texts come from `cargo-about` 0.9.3, for both programs on both musl targets, without build or dev dependencies. Its list of licences is `deny.toml`'s, and a self-test holds the two to each other; an MPL-2.0 crate needs its own entry in `deploy/about.toml` as well as in `deny.toml` | Write the file by hand: it goes stale with each change of a dependency |
| 11 | The build checks the file against `cargo tree` lists of what is compiled, and fails when a crate has no entry or a required text is missing. The check looks for words that only the licence holds, never the file's own headings | Trust `cargo-about`: the review found the check could not fail on missing font texts |
| 12 | Beyond the crates: Rust's standard library's notices, musl's, the two fonts' OFL texts, NSH's licence and NSH's list of the JavaScript packages in its browser runtime. The first lines say what the file does not cover: the Rust crates compiled into `nsh.<digest>.wasm`, the origin and licence of `nsh-syntaxes.<digest>.bin` and `nsh-math.<digest>.bin`, and the base image's files, whose notices the image carries in `/usr/share/doc/` | Claim to cover everything, as the first build did. The review found it did not ([[licences-of-the-nsh-runtime]]) |
| 13 | The notices of Rust's standard library are turned from the toolchain's HTML into text by `deploy/html_to_text.py`, which keeps every word, link address and the indentation of `<pre>` | Ship the HTML: the rest of the file is text |
| 14 | `compiled-crates.txt`, the list the check used, ships beside the tools, outside `SHA256SUMS` | Keep it inside the build: Claude's reading, it shows a reader what the file was checked against |

### 3. Serving the web app

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 15 | The setting `web_app` in `[server]` names the folder, as a whole path. Without it every unknown path is `not_found`. `serve` refuses, with exit status 2, a folder that holds no `index.html` | A fixed folder: a test or a developer could not point it elsewhere |
| 16 | `index.html`, `/` and `manifest.webmanifest` are `no-cache`; every other file is `public, max-age=31536000, immutable`. The page relies on its etag and its time | Cache the page: a new version would not reach browsers. A reproducible build with fixed file times would break the etag, and must not come without a change here |
| 17 | Brotli and gzip copies, chosen by `accept-encoding`, with `vary: accept-encoding` on every 200 and 304. `.wasm` is `application/wasm` | Compress at each request: work at each request |
| 18 | The content security policy: `default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' blob: data:; font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'`. Also `x-content-type-options: nosniff`, `referrer-policy: no-referrer`, `cross-origin-opener-policy: same-origin`, `cross-origin-resource-policy: same-origin` | No `'wasm-unsafe-eval'`: NSH's runtime is WebAssembly and would not start. Step D1 checks the policy again in a browser when NSH's page host script for passkeys comes |
| 19 | These headers go on every answer of the web app, its errors included, and not on the server's own routes | On every answer: Claude's reading, the API answers JSON, which no browser renders as a page |
| 20 | `/api` and every path under it are never a file and answer `not_found`; `/healthz` and `/readyz` stay routes | The page for an unknown path: a mistyped route of the API would get HTML |
| 21 | No fallback to the page: a missing file is `not_found`. No folder is listed, and no path is sent to its trailing slash | A single-page fallback: the app's paths are relative, and it routes by the setup state, not by the path |
| 22 | Files are sent whole: ranges, `if-range`, `if-match` and `if-unmodified-since` are dropped, so no answer is 206, 412 or 416. `if-none-match` and `if-modified-since` still give 304 | Ranges: Claude's reading, no file of the app needs them, and they add answers to test |
| 23 | Only GET and HEAD; anything else is `method_not_allowed` with `allow: GET, HEAD`. A path part over 255 bytes or a path over 1024 bytes is `not_found`. The rules read the path after `%`-decoding; `..` is `not_found` | Read the raw path: `/%61pi/` would escape the rule for `/api` |
| 24 | No `Host` or `Origin` check on the web app's files | The check of the API: Claude's reading, the files are the same for every name, and the API checks every request that reads or changes a fact |

### 4. The probes and the health check

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 25 | Two commands of the server program: `healthcheck` asks `/readyz` and prints `ready`; `status` asks `GET /api/v1/status` and prints `claimed` or `not claimed`. Exit status 0, 1 (not ready or no answer), 2 (settings unusable) | `curl` in the image: the base has none, and a probe in the program needs nothing else |
| 26 | They connect to `listen` on the machine itself (`0.0.0.0` becomes `127.0.0.1`, `[::]` becomes `[::1]`), with `Host` set to `public_address`'s, so the API's check of the address passes | The front's address: Claude's reading, it would test Caddy too |
| 27 | 2 seconds to connect and write, 8 seconds from the request to the last byte, 64 KiB at most, no `transfer-encoding`. They read no password file and write no log line | A limit per read: a slow trickle could hold the probe |
| 28 | The server's health check runs `healthcheck` every 30 seconds, with 10 seconds to answer, 3 retries, 60 seconds to start, and checks every second while it starts (`start_interval: 1s`). The front waits for a healthy server | A shorter timeout: `/readyz` waits up to 5 seconds for the database |
| 29 | Docker Compose 2.20.2 or newer, which reads `start_interval`. Was "version 2 or newer" until 2026-11-29 | Leave out `start_interval`: Claude's reading, the start would wait for the 30-second interval before the first check |

### 5. The images on the company's server

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 30 | The pinned Caddy and PostgreSQL images run under tags of Observatory's own, `observatory-front:2.11.9-alpine` and `observatory-database:19.0-trixie`. The install checks each tag against the five ids its pin implies: the digest of the list of platforms, and the manifest's and the configuration's digests for amd64 and arm64. So it works on both of Docker's image stores | The upstream tags: a person's own `caddy:2.11.9-alpine` could be another image. One digest: the review found `--images` failed offline on Docker's older image store |
| 31 | Every service has `pull_policy: never`. Without `--images`, the install itself downloads each pinned image by digest from Docker Hub, tags it, and checks it again | Let Compose download: it would download by tag, unchecked |
| 32 | The server's image (`observatory-server:<version>`, or `--server-image`) is only checked to exist. It is never downloaded and never pinned by digest | Pin it in the host tool, as the others: each tool would then be tied to one build ([[server-image-pinned-by-the-host-tool]]) |
| 33 | `--images <file>` loads the file that `build.sh` wrote, with `docker load`, before any file is written; a file whose pinned images are not the pinned ones is refused | Load after the files: a wrong file would leave a half-made install |
| 34 | `SHA256SUMS` beside the images file is checked first. A wrong sum stops the install. No `SHA256SUMS`, or no line for the file, is a warning | Refuse without the sums: a person who copied only the images file could not install |
| 35 | Without `--images` the server's image must already be in Docker: "the install does not download it in this phase" | Download it: there is no public place yet ([[repository-public-date]]) |
| 36 | The sentence that every route says about the images, from step B2, is kept as it was | Reword it for `--images`: not done; it now says less than is true (a known issue in [[observatory-cli]]) |

### 6. The start

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 37 | The images are checked or loaded before any file is written; then the files; then the start | Write first: a missing image would leave files behind |
| 38 | Start the database alone and wait until it is healthy, then `admin prepare` and `admin migrate` in the one-off `admin` container (`run --rm --no-deps -T admin ...`), then the server and the front, waiting until the server is healthy | Start everything, then prepare: the server's health check needs a migrated database |
| 39 | Ask the server whether it is claimed (`exec ... observatory-server status`) before making a code. A claimed install makes no code, says to open the address and sign in, and ends with exit status 0. Changed on 2026-11-30: it says that the first org admin's account exists, and that admin's passkey is the only way in, as no sign-in is built before step D2 ([[first-account-with-a-passkey]]) | Make a code anyway: Claude's reading, `admin setup-code` refuses once claimed, so a rerun of a claimed install would fail |
| 40 | The first setup code is made with `docker compose exec -T server ... admin setup-code` in the running server | A one-off container of the service `server`, as the plan's note said: Claude's reading, a second container of the server image, started for one command |
| 41 | A failure's quoted reason comes from the command's standard error only, never its standard output. Output that is not a code of the right form is never shown | Quote everything: the standard output of `admin setup-code` is the code |
| 42 | The end prints "✓ Observatory is running at <address>", then "Open <address> and enter this code:", then the code and "works once, until <time> UTC", as the prototype's lines are. Changed on 2026-11-30: "works until the first account is made, and at most until <time> UTC", because a correct code is not used up when it is typed | — |
| 43 | The expiry is the host tool's clock plus 24 hours, in UTC, to the minute; "24 hours from now" when it cannot be worked out | The prototype's local time with no zone: Claude's reading, the server's local time need not be the reader's. The database's time: `admin setup-code` prints the code alone |
| 44 | A failure in the database, `prepare`, `migrate` or the server's start names a fix and "run the same install command again with `--rewrite-files`", which keeps the passwords and the project and makes every container again. A rerun without it is refused | Undo the half-made install: its passwords and its data would be lost |
| 45 | Ctrl-C and SIGTERM are caught from the start of the database on; each Docker call runs to its end, and the sentence says what step was stopped, that the files and passwords are kept, and how to finish or take the install down. Before that, Ctrl-C ends the tool at once, with nothing written | Catch it from the first line: before the files, nothing needs saying |
| 46 | When Docker holds the volumes of another Observatory install, a new install says so, names the volume and how to list them, and asks; `--accept-earlier-data` agrees without a terminal, and "no" writes nothing | Use the data: it belongs to another folder's passwords |

### 7. `status`, `setup-code`, and the install test

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 47 | `status` reports the database, the server and the front, one line each, then whether the install is claimed. Exit status 1 when a part is down or the claim is unknown | — |
| 48 | `setup-code` checks the database, the server and the claim, then makes a code, prints it as the install does, and says "Any earlier setup code no longer works." After the claim it refuses, and says the first org admin signs in with the passkey, because this version cannot reset that admin yet | Name `observatory reset-admin` after the claim: it is not built yet |
| 49 | Both check the folder first: no record, a record without a container file, or a copy of a record whose install runs from another folder, each named with its fix | — |
| 50 | Every command the tool names starts with `sudo` when root runs the tool or root owns the folder | Never `sudo`: a person would copy a command that fails |
| 51 | A record written by a newer tool is refused with a sentence that names the newer tool | Call it damaged, as before: the person would not know what to do |
| 52 | `scripts/test-install.sh` builds the files, installs a local trial from them as a user who is not root, checks it through the front, checks the image's licence file, and takes the trial down at any moment, also on Ctrl-C; `--keep` leaves it running | A test inside the gate: Claude's reading, it builds the image, which takes minutes and the network |
| 53 | `reset-admin` still answers that it is not built yet, with exit status 3 | — |

## Options considered

Each row above names the option not taken for that choice. Two options concern the step as a whole:

| Option | Why not |
| --- | --- |
| Publish the images to a registry and let Compose download them | There is no public place yet ([[repository-public-date]]), and the intent's constraint is that everything runs on the company's server; an images file installs with no network |
| Build the server image on the company's server | The company would need Rust, `nsh` and the network, and its build could differ from the one that was checked |

## Consequences

- The work is recorded in [[images-and-start]]. The build is described in [[deploy]], the host tool in [[observatory-cli]], and the server in [[observatory-server]].
- Q reviews these choices before step D of [[install-and-claim]] starts, with [[database-choices]], [[audit-log-choices]], [[claim-choices]], [[host-tool-choices]], [[app-shell-choices]] and [[setup-state-choices]].
- If a choice changes, the steps that build on it change first: 1 to 14 affect B4 and B5; 15 to 24 affect F2 to F5 and D1; 30 to 46 affect B4 and B5.
- Three open questions come from these choices: [[licences-of-the-nsh-runtime]], [[server-image-pinned-by-the-host-tool]], [[install-proven-on-x86-64]].
- Choices of [[host-tool-choices]] that this work completes or changes: the seam of the start (the code by `exec`, the start in two parts), the Compose minimum, and the images. Each has a dated note in [[observatory-cli]].
