---
title: "The host tool: checks, questions and the install's files"
type: work-item
project: observatory
status: done
plan: "[[install-and-claim]]"
owner: Q
started: 2026-11-29
finished: 2026-11-29
refs:
  - 8352443
  - 015c845
  - 4c0274c
  - e14c633
  - crates/observatory-cli/
  - Cargo.toml
  - scripts/lint.sh
  - scripts/gate-in-linux.sh
  - crates/observatory-server/src/db.rs
  - crates/observatory-server/src/settings.rs
  - crates/observatory-server/tests/binary.rs
  - crates/observatory-server/tests/database/program.rs
created: 2026-11-29
updated: 2026-11-29
sources:
  - crates/observatory-cli/src/lib.rs
  - crates/observatory-cli/src/cli.rs
  - crates/observatory-cli/src/install.rs
  - crates/observatory-cli/src/checks.rs
  - crates/observatory-cli/src/hostname.rs
  - crates/observatory-cli/src/certificate.rs
  - crates/observatory-cli/src/secrets.rs
  - crates/observatory-cli/src/layout.rs
  - crates/observatory-cli/src/record.rs
  - crates/observatory-cli/src/templates.rs
  - crates/observatory-cli/templates/
  - crates/observatory-cli/tests/golden/
  - crates/observatory-cli/tests/real_tools.rs
  - crates/observatory-cli/tests/binary.rs
  - Cargo.toml
  - git log f996dc2..e14c633
related:
  - "[[install-and-claim]]"
  - "[[host-tool-choices]]"
  - "[[observatory-cli]]"
  - "[[observatory-server]]"
  - "[[back-end-gate]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[setup-codes-and-claim]]"
  - "[[app-shell]]"
  - "[[docker-variants-the-install-supports]]"
  - "[[server-route-to-the-internet]]"
  - "[[ci-paused-on-github]]"
  - "[[onboarding-flow]]"
  - "[[images-and-start]]"
  - "[[host-name-change-through-the-host-tool]]"
  - "[[reset-of-the-first-org-admin]]"
tags:
  - install
  - host-tool
  - rust
  - phase-2
---

## What was done

The new crate `crates/observatory-cli` builds the host tool, the program `observatory`. Its command `install` checks the server, asks for the hostname and the way to get the certificate, and writes the install's files. Starting the containers is step B3. This carries out steps B1 and B2 of the [[install-and-claim|phase 2 plan]]. The tool is described in [[observatory-cli]]. The design choices are proposed in [[host-tool-choices]].

**Step B1: the checks.** Before anything is asked or written:

| Check | Passes when |
| --- | --- |
| Root | The tool runs as root. `--local` needs no root |
| The server's user id | When root installs, no account on the server has the user id 65532, which the server runs as |
| Docker | `docker info` reaches Docker Engine 28.3.3 or newer, which runs as root, does not remap user ids, and is not the snap package. Docker Desktop passes with a warning |
| Compose | `docker compose version` gives version 2 or newer |
| The folder | It can be written. When root installs, root owns every folder from `/` down, and no other user may change one |
| An earlier install | The folder holds no install, unless `--rewrite-files` is given |
| The project | Docker holds no container of this install's Compose project that another folder made, and no volume of it that this folder did not make |
| The ports | 80 and 443 are free on every address; with `--local`, the chosen port on `127.0.0.1` and `::1`. Both by asking the system and by reading Docker's own list of published ports |

Each check that passes writes one line that starts with `✓`. The first that fails ends the install with one sentence and exit status 1.

**The questions.** The hostname is checked when it is given: its form, that it resolves, and for the automatic certificate that it is not a private name such as `.lan` or `.internal`. A private address for it on this server is a warning only. The way to get the certificate is automatic, the company's own, or none with `--local`.

**Step B2: the files.** Written only after every answer is in, each first into a new file beside it and then moved into place.

| File | Mode | Holds |
| --- | --- | --- |
| `settings.toml` | 0644 | The server's settings, with the server's real keys: `public_address` and `[database]` |
| `compose.yaml` | 0644 | Four services: `front`, `server`, `database`, and the one-off `admin` |
| `Caddyfile` | 0644 | The https front's file |
| `install.toml` | 0644 | The record of the install, with its own Compose project. Written last |
| `secrets/` | 0700, root | The folder only root may open |
| `secrets/database-superuser-password`, `-owner-`, `-app-` | 0400, user 65532 | The three database passwords, 64 characters each |
| `tls/certificate.pem`, `secrets/tls-key.pem` | 0644, 0400 | The company's own certificate and key, for that route only |

**The company's own certificate** is read and judged in Rust, without OpenSSL. The key must belong to a certificate in the file. The certificate must name the hostname. It is refused when it has expired, is not valid yet or expires within 7 days, when it is not for server authentication, when a certificate of the chain is signed with SHA-1 or MD5, or when its RSA key has fewer than 2048 bits. A warning names the authority that issued it, and says that every device must trust it and that passkeys fail where it does not.

**The automatic certificate** first shows a notice: the hostname will appear in public certificate logs, the front calls the authority over the internet and again to renew, and Docker downloads the images from Docker Hub. The person must agree, or give `--accept-public-logs`. Since 2026-11-29 the other two routes also say that Docker downloads the images, and the sentence names them: Caddy and PostgreSQL (see "Faults found while this record was written").

**The start.** `install` ends after the files with a sentence and exit status 3. `setup-code`, `reset-admin` and `status` answer "not built yet" with exit status 3. The function `install::start` lists what step B3 must do there, in order.

## Changes

Committed on the branch `integrate-b-c-f1`: `8352443` (the first build), `015c845` (the review's fixes and hardening), `4c0274c` (the settings written from the server's real keys, after C1 and C2 were merged in), and the merge `e14c633`.

| File | Change |
| --- | --- |
| `crates/observatory-cli/Cargo.toml`, `src/main.rs`, `src/lib.rs` | New crate. The program `observatory` |
| `src/cli.rs` | The command line, the exit statuses and each failure's sentence |
| `src/install.rs` | The order of the install, the questions, the files, and the seam `start` for step B3 |
| `src/checks.rs` | The checks of the server |
| `src/hostname.rs` | The hostname: its form, its address, and whether a public certificate can name it |
| `src/certificate.rs` | The company's own certificate and key |
| `src/secrets.rs` | The database passwords |
| `src/layout.rs` | The files of an install folder, their modes, and how each is written without following a link |
| `src/record.rs` | `install.toml` and the Compose project of each install |
| `src/templates.rs`, `templates/` | The four texts and the image pins |
| `src/system.rs`, `src/terminal.rs`, `src/fake.rs` | What the tool asks of the machine and says to the person, behind traits that the tests fake |
| `tests/golden/automatic`, `own`, `local` | The stored examples of the four files for each route |
| `tests/real_tools.rs` | New. Hands the stored examples to `docker compose config`, `caddy fmt` and `caddy validate` |
| `tests/binary.rs` | New. The built program's command line and exit statuses |
| `tests/fixtures/` | Certificates and keys that the tests cannot make with `rcgen`: RSA 1024, SHA-1 |
| `Cargo.toml` | New: `p256`, `p384`, `pkcs1`, `pkcs8`, `sec1`, `x509-cert`, `rustix`; `rcgen` for the tests only |
| `scripts/lint.sh`, `scripts/gate-in-linux.sh` | The gate's new early step, and the Compose plugin in the Linux container (see [[back-end-gate]]) |

## Verification

- **The plan's check for B1: unit tests for each check with a faked system. Met.** Every check runs against `fake.rs`, which plays the machine and Docker.
- **The plan's check for B2: template output is compared with stored examples; tests cover a certificate that is expired, for another hostname, or does not match its key. Met.** The files of each route are compared with `tests/golden/`. The certificate tests cover each refusal and each warning above.
- **More than the plan's check.** `tests/real_tools.rs` reads each stored container file with `docker compose config`, with the profile `admin` off and on, and each stored Caddyfile with `caddy fmt` and `caddy validate` in the pinned Caddy image, with no network. A test of the server's crate reads each written `settings.toml` with the server's own reader.
- **The full gate on the merged branch passed on 2026-11-29**, on Q's Mac (`./scripts/lint.sh`) and, through `./scripts/gate-in-linux.sh`, in an `ubuntu:24.04` container on Linux for arm64. Both gave the host tool 138 unit tests, 3 tests of the built program and 2 with the real tools. The same run passed the server's tests ([[setup-codes-and-claim]]) and the app's ([[app-shell]]).
- **x86-64 is not proven**, as recorded for A4 in [[database-and-the-gate]]. CI is paused ([[ci-paused-on-github]]).
- **Not tried on a real server.** No file was handed to a running Docker; step B3 starts the containers, and B5 tries a real server.

### Faults found by the merge and the Linux run

Two faults showed only once the lines were merged, or only on Linux. Both are fixed on the branch `integrate-b-c-f1`. Neither was committed when this page was written.

1. **A flaky test** (`src/system.rs`, `a_port_that_a_program_listens_on_is_taken_and_a_closed_one_is_free`). It expected a port to read as free the moment its listener closed, and another test took that port in the same instant. It now tries up to eight ports, and one must read as free.
2. **Clippy failed on Linux and passed on the Mac** (`src/layout.rs`, the helper `mode`). The system's number for a file mode is 16 bits on macOS and 32 on Linux, so a conversion was needed on one and useless on the other. The helper now sets the nine permission bits one by one. No agent could see this on the Mac; it is what the Linux check is for.

### Faults found while this record was written

Three faults were found while this page and [[observatory-cli]] were written. All three were fixed on 2026-11-29 on the branch `integrate-b-c-f1`, and were not committed when this section was written.

1. **The local trial answered `wrong_host` at `http://127.0.0.1`.** The front served `http://localhost` and `http://127.0.0.1`. The settings' `public_address` is `http://localhost`, with the port when it is not 80, and the server refuses a request of the API whose `Host` names another address. So a person who opened `http://127.0.0.1` got a page whose every request failed, and passkeys need a name anyway. Now the front serves `http://localhost` alone. `http://127.0.0.1`, and `http://[::1]` where the trial is published, answer with a temporary redirect (302) to the same path at `public_address`. Any other name is still cut off. Files: `src/templates.rs` (`caddyfile`), `tests/golden/local/Caddyfile`. Choice 45 of [[host-tool-choices]] has the new wording beside the old.
2. **Only the automatic route said that Docker downloads images from Docker Hub.** The company's own route and the local trial downloaded them without a word. Now every route says it in one sentence, where it already speaks: the automatic route at the end of its notice, the company's own in a line after the certificate's, and the local trial in a line after the check of its port. The sentence names the Caddy and PostgreSQL images: "the images of the containers" also took in the server's image, which does not come from Docker Hub. Files: `src/install.rs` (`download_notice`), `src/install/tests.rs`.
3. **Stale comments.** `src/lib.rs` said "the container file for the three containers"; it now names the four services. In the server's crate, the documentation of `Password::from_file` said that a folder, a named pipe and a socket are refused before they are opened, and that the files of an install end in a line break. The code opens the path first and checks the opened file, and the host tool writes no line break. The search for other sentences that these facts made false found four, all fixed: the module documentation and `PASSWORD_FILE_BYTES` in `src/db.rs`, the comment of the named-pipe test in `tests/binary.rs`, the comment and the name of the socket test in `src/settings.rs` (now `a_socket_is_refused_with_a_sentence_of_its_own`), and the comment on the password files in `tests/database/program.rs`.

How the fixes were verified:

- A unit test of the local front's file, for port 80 and 8081 and with and without `::1`, and a test that each route says the sentence once, at its place. Both fail without the fixes.
- A new test in `tests/real_tools.rs` runs the stored local Caddyfile in the pinned Caddy image, with no network and a stand-in for the server. `localhost` reaches the stand-in; `127.0.0.1` and `[::1]` get 302 to `http://localhost/claim?step=1`; another name gets no answer. Run against the old file, it fails: `127.0.0.1` reached the stand-in, and `[::1]` was cut off.
- By hand: the real `observatory install --local --port 18081` wrote the files into a scratch folder, and a Caddy container published on `127.0.0.1:18081` and `[::1]:18081` ran its Caddyfile, with a stand-in for the server. `http://localhost:18081` reached the stand-in over IPv4 and IPv6; `http://127.0.0.1:18081/claim?step=1` and `http://[::1]:18081/claim?step=1` got 302 to `http://localhost:18081/claim?step=1`; the names `rebound.example`, `localhost.` and `127.0.0.2`, and a request without a `Host`, got no answer (curl exit 52). The stand-in saw only `Host: localhost:18081`, which is the host and port of `public_address`. The container was stopped and removed.
- The stored examples were written again; only `local/Caddyfile` changed. They still pass `caddy fmt` and `caddy validate`.
- The full gate (`./scripts/lint.sh`) passed on Q's Mac on 2026-11-29, after a first run failed at the documentation step on a public link to a private function, which was fixed. The host tool had 139 unit tests (was 138), 3 of the built program and 3 with the real tools (was 2). The server's counts were unchanged: 115 unit, 152 database, 22 `binary`, 29 `http`, 32 `settings`, 9 `serve`, 1 `panic`, 4 `panic_process` and 4 doc tests; the app's 93 tests passed too. The gate in the Linux container was not run for these fixes, which change comments, a template's text and tests only.

### How it was built and reviewed

One agent built B1 and B2 in a git worktree of its own, while two others built steps C and F1 ([[setup-codes-and-claim]], [[app-shell]]). A second agent then reviewed it on its own. The review's report is not kept in the repository; as the coordinator recorded it on 2026-11-29, it found 9 defects. The two worst:

- **Every install shared one Compose project.** A second install on the same machine, or a new install after the folder was deleted, would have taken over the first one's containers and database.
- **Root could be led through a folder another user owned**, and so write the install's secrets where that user could swap them.

The builder fixed the findings and hardened the install in `015c845`:

| Change | What it does |
| --- | --- |
| A Compose project for each install | Kept in `install.toml`. The install refuses containers of that project made from another folder, and volumes of it that this folder did not make |
| The folder | When root installs, root must own the folder and every folder above it, and none may be writable by others. Every file is written relative to the folder, opened once, step by step, without following a link |
| Private addresses | A private address on this server is a warning for the automatic certificate. A private name is still refused. Multicast, reserved and documentation ranges are not public |
| The front | No OCSP stapling for the company's own certificate, no admin interface, read-only, with `NET_BIND_SERVICE` only. The server sits on internal networks only |
| The local trial | Serves `localhost` and `127.0.0.1` only, is published on `127.0.0.1` and `::1`, and its port is checked on both |
| The certificate | A key of a later certificate puts that certificate first. No server authentication, SHA-1 or MD5, and RSA under 2048 bits are refused. The issuing authority is named |
| Docker | Before 28.3.3, rootless, remapped user ids and the snap package are refused; Docker Desktop is warned about. The port check reads Docker's own list every time. An account with the user id 65532 is refused |
| `--server-image` | Follows Docker's grammar of a reference, and is quoted in the files |
| A rewrite | With `install.toml` present and a password file missing, it is refused |
| Memory | Passwords and key bytes are wiped (`zeroize`) |
| Sentences | Each failure is one sentence; the exit statuses and their documentation agree |
| The real tools | New tests read the stored examples with `docker compose config`, `caddy fmt` and `caddy validate` |

## Deviations from the plan

- **Four services, not three containers.** The one-off `admin` service holds the superuser's and the owner's passwords, which the running server never gets. It runs only when called, under the profile `admin`.
- **The hostname is checked when it is given**, after the checks of the server, not among them. Its check needs the answer, and with the automatic certificate it also asks whether a public authority would name it.
- **More checks than the plan's list:** Docker's version, rootless, remapped ids, the snap package, the server's user id, the folder's owners, the install's project, and Docker's own list of ports.
- **The passwords belong to the server's user, 65532**, with mode 0400, inside a folder only root may open. The plan said "files only root can read": inside the containers the server's user must read its own.
- **The tool installs with the settings of C2.** `4c0274c` writes `public_address` and `[database]`, which C1 and C2 made required.
- **The outside calls.** The plan said the automatic certificate is the one outside call. Docker also downloads the images, and the certificate is renewed. The automatic route's notice says so. Every other route says, in one sentence of its own, that Docker downloads the images (was "The other routes show no notice" until 2026-11-29).
- **The start is not built.** As the plan orders: B3.

## Follow-ups

- Q reviews [[host-tool-choices]] before step D.
- Step B3 builds the start, in the order that `install::start` documents. The plan's note at B3 lists it. Done on 2026-11-29 by step B3 ([[images-and-start]]); noted here on 2026-12-02.
- Done on 2026-11-29: **the local trial answered `wrong_host` at `http://127.0.0.1`**, and is fixed (see "Faults found while this record was written"). The follow-up read, until 2026-11-29: "Found while this record was written. The front serves `http://localhost` and `http://127.0.0.1`, but the server's `public_address` is `http://localhost`, and the server refuses a request of the API whose `Host` names another address. So only `http://localhost` works. Step B3 decides: serve `localhost` alone, or accept both. Recorded in [[observatory-cli]] and the plan's note at B3."
- New open questions: [[docker-variants-the-install-supports]] and [[server-route-to-the-internet]].
- Owed: the first run on GitHub's x86-64 runner after CI returns ([[ci-paused-on-github]]).
