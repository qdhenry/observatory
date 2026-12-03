---
title: "observatory-cli: the host tool"
type: component
project: observatory
status: active
paths:
  - crates/observatory-cli/
owner: Q
created: 2026-11-29
updated: 2026-12-02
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
  - crates/observatory-cli/src/start.rs
  - crates/observatory-cli/src/running.rs
  - crates/observatory-cli/src/system.rs
  - crates/observatory-cli/src/fake.rs
  - crates/observatory-cli/templates/
  - crates/observatory-cli/tests/golden/
  - crates/observatory-cli/tests/real_tools.rs
  - crates/observatory-cli/tests/binary.rs
  - crates/observatory-cli/Cargo.toml
  - docs/prototype/Setup.dc.html
related:
  - "[[the-record]]"
  - "[[phase-2-open-points]]"
  - "[[install-guide]]"
  - "[[first-account-with-a-passkey]]"
  - "[[first-admin-after-the-claim]]"
  - "[[install-host-name-after-the-claim]]"
  - "[[install-and-claim]]"
  - "[[host-tool]]"
  - "[[host-tool-choices]]"
  - "[[observatory-server]]"
  - "[[database]]"
  - "[[back-end-gate]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[docker-variants-the-install-supports]]"
  - "[[server-route-to-the-internet]]"
  - "[[repository-public-date]]"
  - "[[images-and-start]]"
  - "[[images-and-start-choices]]"
  - "[[deploy]]"
  - "[[setup-state]]"
  - "[[server-image-pinned-by-the-host-tool]]"
  - "[[install-proven-on-x86-64]]"
  - "[[local-trial-cookies-shared-across-ports]]"
  - "[[request-limit-at-the-front]]"
  - "[[host-name-change-through-the-host-tool]]"
  - "[[reset-admin-on-an-install-written-before-the-reset-service]]"
  - "[[reset-choices]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[browser-test-of-the-install]]"
  - "[[logs-lost-at-a-second-install-run]]"
  - "[[install-and-claim-decisions]]"
  - "[[keys-and-sign-in]]"
  - "[[vault-versions-and-how-the-bundled-vault-unlocks]]"
  - "[[who-starts-and-looks-after-the-vault]]"
  - "[[phase-2-leftovers]]"
  - "[[small-choices-left-by-phase-2]]"
  - "[[checklist-records-and-sample-unit]]"
tags:
  - install
  - host-tool
  - rust
  - phase-2
---

## Purpose

The host tool is the program `observatory`, which a company runs on its own Linux server: `sudo observatory install`. It checks the server, asks two things (the hostname, and how to get the https certificate), writes the install's files into `/etc/observatory/`, starts the containers, and prints the address and the first setup code. `observatory status` and `observatory setup-code` look after a running install. Since step D4, `observatory reset-admin` prints a one-time code with which the first org admin makes a new passkey.

Steps B1 and B2 of [[install-and-claim]] built the checks and the files ([[host-tool]]), and step B3 the start, `status` and `setup-code` ([[images-and-start]]). Was "Starting the containers is step B3, not built yet" until 2026-11-29. Step D4 built `reset-admin` ([[reset-of-the-first-org-admin]]). `deploy/build.sh` builds the tool for Linux on x86-64 and arm64 ([[deploy]]).

## Responsibilities

- Check the server before anything is asked or written.
- Ask for the hostname and the way to get the certificate, or take them from options.
- Judge the company's own certificate and key.
- Write the server's settings, the container file, the https front's file, the record of the install, and the three database passwords.
- Load or check the images, start the containers, run the server's admin commands, and print the address and the setup code (since step B3; was "Later (step B3)" until 2026-11-29).
- Say what runs and whether the install is claimed, and make a new setup code.
- Make a reset code for the first org admin, in a container that has no log, and say what the code does (since step D4).

It deliberately does not:

- Hold database or passkey code. For work on the database it calls the server program inside a container: the one-off service `admin` for `admin prepare` and `admin migrate`, and `docker compose exec` in the running server for `admin setup-code` and `status` (accepted choice 1 of [[install-and-claim-technical-choices]]). Since step D4 also the one-off service `reset`, for `admin reset-admin`. Was "the one-off service `admin`, or a one-off container of the service `server`" until 2026-11-29.
- Let Compose download an image. Every service has `pull_policy: never`; the install downloads the pinned images itself, by digest, when no images file gives them.
- Use OpenSSL. The certificate and key are read in Rust.
- Write a secret into the settings, the container file or an environment variable, or a file named `.env`.

## Interfaces

### Commands

```text
observatory install [--dir <FOLDER>] [--hostname <NAME>] [--certificate automatic|own]
                    [--certificate-file <PATH> --key-file <PATH>] [--accept-public-logs]
                    [--server-image <IMAGE>] [--images <FILE>] [--accept-earlier-data] [--rewrite-files]
observatory install --local [--port <PORT>] [--dir <FOLDER>] [--server-image <IMAGE>] [--images <FILE>]
                    [--accept-earlier-data] [--rewrite-files]
observatory setup-code [--dir <FOLDER>]
observatory reset-admin [--dir <FOLDER>]
observatory status [--dir <FOLDER>]
observatory --version
```

| Option | Meaning |
| --- | --- |
| `--dir` | The install's folder. Default `/etc/observatory` |
| `--local` | A trial on this machine: `http://localhost`, no root needed, no hostname or certificate options |
| `--port` | Only with `--local`. Default 80 |
| `--hostname` | The full hostname in DNS. Asked when not given |
| `--certificate automatic\|own` | The way to get the certificate. Asked when not given |
| `--certificate-file`, `--key-file` | Come together, and mean `--certificate own` |
| `--accept-public-logs` | Agrees that the hostname appears in public certificate logs, and means `--certificate automatic` |
| `--server-image` | The server's image. Default `observatory-server:0.1.0`. Must follow Docker's grammar of a reference |
| `--rewrite-files` | Asks the questions again and writes every file again, keeping the install's Compose project and its passwords. Since step B3 it also makes every container again (`--force-recreate`). It is how a start that failed half-way runs again |
| `--images` | A file of images to load into Docker first, as `deploy/build.sh` writes it: the server's, and the pinned Caddy and PostgreSQL images ([[deploy]]). Checked against `SHA256SUMS` beside it. With it the install needs no network for the images. Since step B3 |
| `--accept-earlier-data` | Goes on with a new install although Docker holds the data of an earlier install of Observatory that this folder did not make. Since step B3 |

The commands and options above were checked against `src/cli.rs` and against `--help` of the program and of each command on 2026-12-02, and held. What the command line refuses, each with exit status 2 (added on 2026-12-02):

- `--local` with `--hostname`, `--certificate`, `--certificate-file`, `--key-file` or `--accept-public-logs`; `--port` without `--local`; one of `--certificate-file` and `--key-file` without the other; `--certificate-file` with `--accept-public-logs`. The sentence is clap's, followed by the usage.
- `--port 0`: "--port: choose a port from 1 to 65535."
- `--certificate automatic` with the two files: "--certificate-file and --key-file are for --certificate own; leave them out for the automatic certificate."
- `--certificate own` with `--accept-public-logs`: "--accept-public-logs is for --certificate automatic; leave it out for the company's own certificate."
- A `--server-image` of the wrong form: "--server-image: … is not the name of an image; give a name such as observatory-server:<version>."

Every path that an option gives (`--dir`, `--certificate-file`, `--key-file`, `--images`) is made absolute against the current folder first, so that every sentence and file names the same place.

`status` and `setup-code` need the running install, and work since step B3. `reset-admin` works since step D4, on 2026-12-01: it needs the install's database, and not its server, so that it also works for an install whose server does not start because its host name changed. Until then it was not built, and the page read: `reset-admin` is not built yet (step D4): it says "This version of observatory cannot reset the first org admin yet; that comes with a later version, and until then the first org admin keeps the passkey made at the claim.", with exit status 3. Was "`setup-code`, `reset-admin` and `status` need the running install. Until step B3 each answers in one sentence that it is not built yet, with exit status 3" until 2026-11-29.

| Exit status | Meaning |
| --- | --- |
| 0 | Done. Also after `--help` and `--version` |
| 1 | A check failed, or a fact that an option led to (a hostname without an address, a certificate that is refused, a name for which no automatic certificate exists), or the system failed |
| 2 | The command line is wrong, an option's value has the wrong form, or a question cannot be asked because the input is not a terminal |
| 3 | Gone since step D4, on 2026-12-01: no command returns it. Until then: "The command needs a part that is not built yet: `reset-admin`". Was "the start of the install" until 2026-11-29 |

Every failure is one sentence on standard error, after `error: `, that says what to do. Each passed check writes one line that starts with `✓`. A warning goes on and does not stop the install. Progress goes to standard output; a warning goes to standard error, after `warning: ` (`src/terminal.rs`; added on 2026-12-02).

### The order of `install`

1. The checks, below. The first that fails ends the install.
2. The two questions, or their answers from the options. The tool asks only when its input is a terminal; a wrong typed answer gets its sentence and the question again.
3. The images: checked, loaded or downloaded, before any file is written (see "The start", below).
4. The files, once every answer is in.
5. The start, below. Was "4. The start: not built yet. The install ends with exit status 3 and a sentence that says so." until 2026-11-29.

For a new install, between the check of the project and the check of the ports, the tool also looks for the volumes of another Observatory install in Docker (was "after the checks" until 2026-12-02; `src/install.rs` calls `earlier_data` before `checks::ports`). When it finds one it says so ("Docker holds the data of an earlier install of Observatory that this folder did not make (the project …): its database is still in the volume …_database, …; this install makes a new project beside it, and does not use that data.") and asks "Go on with a new install beside it? Type yes or no: ". "no" writes nothing. Without a terminal it stops with exit status 2 unless `--accept-earlier-data` is given.

More on that question, added on 2026-12-02 from `src/install.rs`: the sentence also names the command that shows the volumes (`{sudo}docker volume ls --filter label=com.docker.compose.project=<project>`). "no" ends the install with exit status 1: "The install stopped, and nothing was written; to use the earlier install's data, put back the folder that made it, whose install.toml names its project, and run the install there with --rewrite-files." With `--accept-earlier-data` the tool says "✓ Agreed with --accept-earlier-data: …" and goes on. The sentence without a terminal is "Docker holds the data of an earlier install of Observatory (the project …), and the install cannot ask whether to make a new one beside it, because its input is not a terminal; give --accept-earlier-data to go on." An install with `--rewrite-files` whose folder has an `install.toml` is not asked: its project is its own.

A folder that already holds an install is refused, unless `--rewrite-files` is given. With `install.toml` present and a password file missing, a rewrite is refused too, because a new password could not open the database.

The details, added on 2026-12-02 from `src/install.rs` and `src/layout.rs`. A folder holds an install when one of `settings.toml`, `compose.yaml`, `Caddyfile` and `install.toml` is there, or `secrets/` or `tls/` holds a file. The refusal is "The folder … already holds an install (… is there); to write its files again and keep its passwords, run the install again with --rewrite-files." With `--rewrite-files` the tool says "✓ The folder holds an earlier install; its files will be written again, and its … kept". When the folder has no `install.toml`, the earlier install never reached the start: a missing password file is made anew, and the install gets a new project. The refusal of a missing password file is "The folder … holds the record of an install (install.toml), but its password file … is missing, and a new password could not open the database that the install may have made; put the file back from a backup, then run the install again."

**The questions**, as the tool asks them (added on 2026-12-02): "What hostname will people open Observatory at? It needs a record in DNS that points at this server." with the prompt "Hostname: "; "How will Observatory get its https certificate?" with the two lines "1  Automatic: …" and "2  The company's own: …" and the prompt "Type 1 or 2: " (`automatic` and `own` are taken too); for the automatic route "Go on with the automatic certificate? Type yes or no: " (`y` and `n` are taken too); for the company's own "Certificate file (the certificate first, then the certificates that issued it): " and "Key file (without a passphrase): ". A question that cannot be asked gives "The install cannot ask for …, because its input is not a terminal; give it with <option>.", with exit status 2. When the input ends: "The install stopped, because no answer came; nothing was written.", with exit status 1.

### The checks

| Check | Passes when | Failure sentence starts with |
| --- | --- | --- |
| Root | The tool runs as root. `--local` needs no root | "The install must run as root" |
| The server's user id | When root installs: no account has the user id 65532, which the server runs as | "The account … on this server has the user id 65532" |
| Docker | `docker info` reaches Docker Engine 28.3.3 or newer, which runs as root, without remapped user ids, and is not the snap package | "Docker is not installed", "Docker is installed but not running", "This user may not use Docker", "Docker … lets other machines …", "Docker on this server runs rootless", "… remaps user ids", "… is the snap package", "Docker did not answer" |
| Compose | `docker compose version` gives version 2.20.2 or newer, which reads the server's `start_interval` (was "version 2 or newer" until 2026-11-29) | "Docker's Compose plugin is missing", "Docker Compose … is too old; install version 2.20.2 or newer (the package docker-compose-plugin), then run the install again." |
| The folder | The folder, or the folder above it where it would be made, can be written. When root installs, root owns every folder on the way and only root may change them | "This user may not write to", "… is on a file system that cannot be written", "… is a file", "The folder … can be changed by other users", "The folder … belongs to another user" |
| The project | Docker holds no container of the install's project that another folder made, and no volume of it that this folder did not make | "Docker already has containers of this install's project", "Docker already holds the volumes" |
| The ports | TCP ports 80 and 443 are free on every address; with `--local`, the chosen port on `127.0.0.1` and `::1`. Both by asking the system and by reading Docker's own list of published ports | "Port 80 is in use by …" |

Docker Desktop passes with a warning: its file sharing does not keep the owners of files, so inside a container any user can read the install's passwords.

The table was checked against `src/checks.rs` on 2026-12-02 and held. Added that day:

- **The order.** Root; the server's user id; Docker; Compose; the folder; an earlier install in the folder; the project; the earlier data; the ports.
- **More sentences of the Docker and Compose checks.** "Docker did not answer within 30 seconds; …" (each plain call of Docker has 30 seconds, `DOCKER_LIMIT` in `src/system.rs`), "Docker could not be run (…); …", "Docker did not answer as expected (…); …", "Docker gave a version that the install cannot read (…); …", "Docker Compose did not answer within … seconds; …", "Docker Compose could not be run (…); …", "Docker Compose did not answer as expected (…); …", "Docker Compose gave a version that the install cannot read (…); …", and "Docker did not list its containers (or its volumes) …; check that `docker info` works, then run the install again."
- **How the versions are read.** Docker's from `docker info --format`, Compose's from `docker compose version --short`. A version is its first three numbers, after a leading `v`, such as `28.3.3-ce` or `26.1.5+dfsg1`.
- **The folder.** A folder on the way that its group or everyone may write is refused, unless it has the sticky bit, as `/tmp` has; the install's folder itself may never be so. This holds for a user who is not root too, for the nearest folder that exists. The tool then makes and removes a file there, `.observatory-write-check-<process id>`, to see that it can write.
- **The ports.** A port that this install's own front publishes counts as free, and the line then ends "(this install's own https front holds them now)". With `--local` the failures read "Port … of this machine is in use by another program; stop that program, or choose another port with --port." and "Port … of this machine is in use by the Docker container …; stop it (docker stop …), or choose another port with --port." The passed line says whether the machine has `::1`.
- **The fixes the sentences name.** Root: "run it again with sudo in front". The user id 65532: "give the account another user id, or remove it". Docker missing: "install Docker Engine (https://docs.docker.com/engine/install/)". Docker stopped: "start it (sudo systemctl start docker on most Linux servers)". No right to use Docker: "run the install with sudo in front, or add the user to the group docker". Docker too old: "update Docker Engine to 28.3.3 or newer". Compose missing or too old: "the package docker-compose-plugin". The folder: "choose another folder with --dir", `chmod go-w`, or "choose a folder that root owns, such as /etc/observatory". The project: "run the install there with --dir …, or remove those containers", or "use the folder that made them, or move this folder's install.toml back". A port of a server: "stop that program (sudo ss -ltnp 'sport = :80' shows which)" or "stop it (docker stop …)".

**The Docker version rule.** Docker Engine 28.3.3 or newer. Before 28.0.0, other machines on the server's network could reach ports published only to the server itself, such as `127.0.0.1:80` (release notes of 28.0.0, moby/moby#49325). In 28.2.0 to 28.3.2 a reload of firewalld opened them again (CVE-2025-54388, GHSA-x4rx-4gw3-53p4). 28.3.3 fixed that.

**What is refused, and why.**

| Refused | Why |
| --- | --- |
| Rootless Docker | The containers would see the password files under other user ids and could not read them |
| Remapped user ids (`userns-remap`) | The same |
| The snap package of Docker | It is confined, and cannot mount the install's files from most folders |
| An account with the user id 65532 | It could read the server's password files |

See [[docker-variants-the-install-supports]].

### The hostname

Checked when it is given. Its form: ASCII letters, digits, hyphens and dots, at least two labels, no scheme, port, path or wildcard, and not an IP address; capitals become small letters, and a dot at the end is dropped. It must resolve to an address.

For the automatic certificate, a name for private networks (`.local`, `.internal`, `.home.arpa`, `.lan`, `.corp`, ...) is refused. When none of its addresses on this server can be reached from the internet, that is a warning: a server's hosts file often gives a private address for its own name. Multicast, reserved and documentation ranges count as not public. Whether the public address leads to this server, and whether ports 80 and 443 are open from outside, the tool cannot tell.

Checked against `src/hostname.rs` on 2026-12-02; it held. Added that day: the whole list of names for private networks is `localhost`, `local`, `internal`, `home.arpa`, `lan`, `corp`, `test`, `example` and `invalid` (`PRIVATE_SUFFIXES`), and the form already refuses `localhost` and any name under it. A hostname has at most 253 characters and a label at most 63. A name without an address gives "The hostname … has no address in DNS; add an A or AAAA record for it that points at this server, then try again."; a passed name gives "✓ … points at …", with at most three addresses. A wrong `--hostname` ends with exit status 2 when its form is wrong, and with 1 when it has no address. A private name with `--certificate automatic` given, or without a terminal, ends with exit status 1; typed at the question, it gets its sentence and the question about the route again.

### The certificate

| Route | What happens |
| --- | --- |
| Automatic | A notice first: the authority (Let's Encrypt or ZeroSSL) is asked over the internet, and again every few weeks to renew; the hostname appears in public certificate logs; and the sentence about the images below (was "Docker downloads the Caddy and PostgreSQL images from Docker Hub unless the server has them already" until 2026-11-29, and "the images" before that). The person agrees, or gives `--accept-public-logs`. Without a terminal and without that option, the install stops with exit status 2 |
| The company's own | The certificate file (PEM, the certificate first, then its chain) and the key file are judged, then written again: the certificates one PEM block each, the key as PKCS #8. After the certificate's line, one line gives the sentence about the images below (since 2026-11-29) |
| Local trial | No certificate. The front serves `http://localhost` alone; `http://127.0.0.1`, and `http://[::1]` where the trial is published, send the browser to the same path there (was "serves `http://localhost` and `http://127.0.0.1` only" until 2026-11-29). After the checks, one line gives the sentence about the images below (since 2026-11-29) |

**What every route says about the images.** Each route says it in one sentence, in the place where it already speaks to the person. The sentence depends on `--images` (since 2026-11-29), because the install downloads the pinned images itself, by digest, before it writes any file, and only without an images file (step 4 of the start, below):

| Route | Where | Without `--images` | With `--images` |
| --- | --- | --- | --- |
| Automatic | At the end of its notice, as a sentence of its own after "… where anyone can read it." | "The install downloads the pinned Caddy and PostgreSQL images from Docker Hub, over the internet, unless this server has them already." | "The install downloads no image: the images file holds every image that it needs." |
| The company's own | A line of its own, after "✓ The certificate covers …" | The same | The same |
| Local trial | A line of its own, after the check of the port and before the images | The same, with "this machine" | The same |

Until 2026-11-29 every route said, with and without `--images`, "Docker downloads the Caddy and PostgreSQL images from Docker Hub, over the internet, unless this server (or machine) has them already.", and the automatic route put it after "This is not the install's only call outside the company's network:". That was inexact: Compose never downloads (`pull_policy: never`), the install does, and with `--images` nothing is downloaded. The sentence names the front's and the database's images only. The server's image is not named: the install never downloads it, and Docker must have it. Until an earlier change of 2026-11-29 only the automatic route said it, as "Docker downloads the images of the containers from Docker Hub unless they are already on this server".

The company's own certificate:

| Refused | Warned |
| --- | --- |
| A file that is not PEM, is damaged, or holds no certificate or no key | Self-signed; no certificate of its issuer in the file; the chain out of order |
| A key with a passphrase, an SSH key, or a key that is not RSA or ECDSA on P-256 or P-384 | No extended key usage (Safari refuses) |
| A key that belongs to no certificate in the file | Valid for more than 825 days (Safari refuses) |
| No subject alternative name covers the hostname (wildcards as browsers read them) | Expires within 30 days |
| An extended key usage without server authentication; RSA under 2048 bits; SHA-1 or MD5 in the chain | A key that belongs to a later certificate: that certificate is put first |
| Expired, not valid yet, or expiring within 7 days | |

Then the tool names the authority at the top of the chain, and warns that every device that opens Observatory must trust it, and that passkeys fail on a device that does not. It checks no signature.

The three routes and both tables were checked against `src/install.rs`, `src/certificate.rs` and `src/cli.rs` on 2026-12-02, and held. Added that day:

- A certificate or key file larger than 1 MiB is refused, and so is a path that does not exist, is a folder, or may not be read. A path that starts with `~` gets "… does not exist; type the full path, without ~ at its start, then try again."
- The certificate's own key must be RSA or ECDSA on P-256 or P-384 too. A name that is only the common name does not count. The signatures refused in the chain are MD2, MD5 and SHA-1 with RSA, ECDSA with SHA-1 and DSA with SHA-1.
- The passed line is "✓ The certificate covers <hostname> until <day>, in <n> days, and the key belongs to it".
- A refused certificate that came from options ends the install with exit status 1. Typed at the question, it gets its sentence after `✗` and the two questions again.
- On the automatic route, "no" to the question ends the install with exit status 1 when `--certificate automatic` was given, and else says "Then choose the company's own certificate." and asks the route again. With `--accept-public-logs` the tool says "✓ Agreed with --accept-public-logs: …" and the notice.

### The files it writes

| Path in the folder | Mode | Owner, when root installs | Holds |
| --- | --- | --- | --- |
| `settings.toml` | 0644 | root | The server's settings: `listen`, `public_address`, `web_app = "/usr/share/observatory/web-app"` (since step B3), `[log]`, `[database]` with `password_file = "/run/secrets/database_app_password"`. No secret |
| `compose.yaml` | 0644 | root | The container file. No secret |
| `Caddyfile` | 0644 | root | The https front's file. No secret |
| `install.toml` | 0644 | root | The record: file version, the tool's version, the Compose project, the address, the certificate route, the server image. Written last |
| `tls/certificate.pem` | 0644 | root | The company's own certificate and its chain, for that route only |
| `secrets/` | 0700 | root | Only root may open it |
| `secrets/database-superuser-password`, `database-owner-password`, `database-app-password` | 0400 | the server's user, 65532 | The three database passwords: 64 characters of `A–Z a–z 0–9 - _`, no line break |
| `secrets/tls-key.pem` | 0400 | root | The company's key, for that route only |

The folder and any missing folder above it are made with mode 0755. When a user other than root runs `install --local`, every file belongs to that user. The folder is opened one step at a time from `/`, without following a link, and every file is written relative to it: into a new file beside it, its mode set before any byte, flushed, then moved into place. A secret is put in place only when nothing is there yet.

The table was checked against `src/layout.rs`, `src/install.rs` and `src/secrets.rs` on 2026-12-02, and held. Added that day:

- **The secrets** are the three password files and `secrets/tls-key.pem`. No other file holds a secret.
- **`tls/`** is made with mode 0755, for the company's own route only.
- **The order of writing:** the passwords, the certificate and key, `settings.toml`, `Caddyfile`, `compose.yaml`, and `install.toml` last. Each plain file gets a line "✓ Wrote …". The passwords get one line: "✓ Made the three database passwords in …, which only root can open" (or "Kept …", or "Kept … and made …"; "only this user" when the user is not root).
- **A kept password** gets mode 0400 and its owner again at each rewrite, in case someone loosened it. A password file that is read again must be a plain file of 32 to 128 characters from `A–Z a–z 0–9 - . _ ~`.
- **A rewrite to another route** removes `tls/certificate.pem` and `secrets/tls-key.pem` of the earlier install, and says "✓ Removed the copies of the company's certificate and key that the earlier install used".
- **A new file's name** while it is written is `.<name>.new-<16 hex digits>`, beside the file.
- **The server's user** is 65532 when root installs. When another user runs `install --local`, the container file names that user's own user id and group id for `server`, `admin` and `reset`.

**The templates** are four files in `crates/observatory-cli/templates/`, compiled into the program: `settings.toml`, `compose.yaml`, `Caddyfile` and `install.toml`. A place `{{name}}` inside a line takes a value; a line that holds only `{{name}}` takes a block of lines, or goes when the block is empty (`src/templates.rs`). Added on 2026-12-02.

**The Compose project.** `observatory-` and 12 random hex digits, made by the first install into a folder and kept in `install.toml`. Its containers, networks and volumes are named after it.

### The containers

| Service | Image | Holds and does |
| --- | --- | --- |
| `front` | `observatory-front:2.11.9-alpine`, the tool's own tag for `caddy:2.11.9-alpine` pinned by digest (was `caddy:2.11.9-alpine` until 2026-11-29) | The https front. Starts once the server is healthy (since step B3). Ports 80 and 443 (with `--local`: the chosen port on `127.0.0.1` and `::1`). Read-only, every capability dropped but `NET_BIND_SERVICE`, `no-new-privileges`. Networks `edge` (the way to the internet, for its certificate) and `inside`. Volumes for its data and its settings |
| `server` | `--server-image`, default `observatory-server:<version>`, built by `deploy/build.sh` ([[deploy]]) | `serve --config /etc/observatory/settings.toml`. User 65532, read-only, every capability dropped, `no-new-privileges`, 15 seconds to stop. The application's password alone. Networks `inside` and `database`, both internal: no route to the internet. Starts once the database is healthy. Since step B3 a health check: `observatory-server healthcheck --config /etc/observatory/settings.toml` every 30 seconds, 10 seconds to answer, 3 retries, 60 seconds to start, every second while it starts (`start_interval: 1s`) |
| `database` | `observatory-database:19.0-trixie`, the tool's own tag for `postgres:19.0-trixie`, pinned by the same digest as the gate's (was `postgres:19.0-trixie` until 2026-11-29) | The superuser's password from a file, host logins by SCRAM-SHA-256, no `POSTGRES_DB` or `POSTGRES_USER`. Network `database` only, no port published. 30 seconds to stop; a health check by `pg_isready` |
| `admin` | The server's image | One-off, under the profile `admin`, never restarted. Holds the three passwords, for `admin prepare` and `admin migrate` only; `admin setup-code` runs in the running server since step B3. Network `database` only |
| `reset` | The server's image | Since step D4. One-off, under the profile `admin`, never restarted, for `admin reset-admin` only. User 65532, read-only, every capability dropped, `no-new-privileges`. Holds the application's password alone. Network `database` only; it starts once the database is healthy. **It logs nowhere**: `logging: driver: none` |

Every service but `reset` logs with Docker's `local` driver, and every service has `pull_policy: never` since step B3: Compose never downloads an image. Was "Every service logs with Docker's `local` driver" until 2026-12-01.

The five services were checked against `templates/compose.yaml` on 2026-12-02, and held. Added that day:

- `front`, `server` and `database` have `restart: unless-stopped`; `admin` and `reset` have `restart: "no"`.
- `admin` has the server's user, a read-only file system, every capability dropped and `no-new-privileges`, as `reset` has, and starts once the database is healthy.
- The database's health check runs `pg_isready --host=127.0.0.1 --username=postgres --dbname=postgres` every 5 seconds, with 5 seconds to answer, 12 retries and 60 seconds to start. Its data is in the volume `database`, at `/var/lib/postgresql`.
- The front's volumes are `front-data` (at `/data`, its certificates and keys) and `front-config` (at `/config`).
- The files reach the containers as Docker configs (`settings`, `caddyfile`, and `tls_certificate` for the company's own route) and Docker secrets (`database_superuser_password`, `database_owner_password`, `database_app_password`, and `tls_key` for the company's own route).
- The network `edge` is a plain network; `inside` and `database` are `internal: true`.
- The user "65532" of `server` and `reset` in the table is the server's user: for a local trial that a user other than root installs, it is that user (see "The files it writes").

**Why `reset` has no log.** Docker writes what a container with a log prints into the container's log file. A one-off container that printed the reset code would leave it there until the container is removed. The setup code avoids this by running with `docker compose exec`, whose output goes to no log; the reset code cannot, because the server need not run for it. So its container has the log driver `none`, and the host tool still reads what the command prints, which Docker hands it as the command runs. Observed on Docker 29.7.2, by the builder of the fix: with `local` the daemon's log file held the printed text; with `none` no log file existed, and `docker compose run -T` still delivered the output. A test holds the container file to it: exactly one service has `driver: none`, and it holds one password.

**The images.** The pins are in `src/templates.rs`: Caddy 2.11.9 and PostgreSQL 19.0, each a reference with its digest, a tag of the tool's own, and five ids: the digest of the list of platforms, and the manifest's and the configuration's digests for amd64 and for arm64. The five cover both of Docker's image stores. The install checks the tool's own tag against them, so an install from an images file needs no network on either store. The server's image is only checked to exist; it is not pinned by digest ([[server-image-pinned-by-the-host-tool]]).

| Route | The front's file |
| --- | --- |
| Every route | No admin interface; HTTP/1.1 and HTTP/2 only (HTTP/3 off); read headers within 10 s, a body within 30 s, idle for 2 minutes. `reverse_proxy server:8080` |
| Automatic | The hostname as the site |
| The company's own | Also `tls /etc/caddy/certificate.pem /run/secrets/tls_key` and no OCSP stapling |
| Local trial | `auto_https off`; the site `http://localhost`, which alone reaches the server; `http://127.0.0.1`, and `http://[::1]` when the trial is published there, answer with a temporary redirect (302) to the same path at `public_address`, with its port; any other name on port 80 is cut off (`abort`). Was "the sites `http://localhost` and `http://127.0.0.1`" until 2026-11-29 |

The local trial's front, for a trial on port 8081 of a machine with `::1` (after the global options):

```text
http://localhost {
	reverse_proxy server:8080
}

# The server answers at localhost alone, and passkeys need a name, not an address.
# So the machine's own addresses send the browser to the same path at localhost.
http://127.0.0.1, http://[::1] {
	redir http://localhost:8081{uri}
}

# Any other name is refused, so that a web page elsewhere cannot reach the trial through a name of its own.
:80 {
	abort
}
```

The stored examples of the four files for each route are in `crates/observatory-cli/tests/golden/`.

By name (added on 2026-12-02): the folders `automatic/`, `own/` and `local/`, each with `Caddyfile`, `compose.yaml`, `install.toml` and `settings.toml`, twelve files in all. The examples are for the hostname `observatory.example.com` and the server image `observatory-server:0.1.0`. The local example is a trial on port 80 of a machine with `::1`, installed by a user with the ids `501:20`; the other two are root's, with `65532:65532`. `tests/fixtures/` holds the certificates and keys that the tests cannot make themselves, and the script that made them, `make-fixtures.sh`: `rsa-2048-key.txt`, `rsa-1024-certificate.txt` with `rsa-1024-key.txt`, and `sha1-certificate.txt` with `sha1-key.txt`. Each key there was made for the tests and protects nothing.

The pins were checked against `src/templates.rs` on 2026-12-02, and held: `caddy:2.11.9-alpine` and `postgres:19.0-trixie`, each with the digest of its list of platforms, under the tags `observatory-front:2.11.9-alpine` and `observatory-database:19.0-trixie`, each with five ids. The digests are in that file and are not copied here. The file's comments say that they were read from Docker Hub on 2026-11-29; this was not checked against Docker Hub on 2026-12-02, because that needs the network and Docker.

### The start

Built in step B3 ([[images-and-start]]), in `src/start.rs`. Every call to Compose has the form `docker compose --project-name <project> --file <folder>/compose.yaml ...`, with the `COMPOSE_*` variables removed. A reason quoted in a failure comes from the command's standard error only. `{sudo}` below is `sudo ` when root runs the tool or root owns the folder (`needs_sudo` in `src/system.rs`, since 2026-12-02; the rule is unchanged).

| # | Step | What happens | Failure sentence | A rerun |
| --- | --- | --- | --- | --- |
| 1 | The sums (with `--images`) | `SHA256SUMS` beside the file is read; "✓ The images file matches its line in SHA256SUMS" | A wrong sum: "The images file … does not match its line in SHA256SUMS beside it, so it is damaged or another file; copy it again from the machine that built it, then run the install again." An unreadable `SHA256SUMS`: "… cannot be read (…); copy it again with the images file, then run the install again." No `SHA256SUMS`, or no line for the file: a warning, "The images file … was not checked: …" | Nothing written; the same command |
| 2 | The load (with `--images`) | "Loading the images from …; this can take a minute." `docker load --input <file>`, at most 20 minutes; "✓ Docker loaded the images from …" | "The images file … does not exist or is not a file; give the file that deploy/build.sh wrote with --images." "Docker could not load the images from … (…); check that the file is the one that deploy/build.sh wrote, then run the install again." | Nothing written; the same command |
| 3 | The server's image | `docker image inspect`; "✓ Docker has the server's image …" | Without `--images`: "Docker has no image …, and the install does not download it in this phase; build it with deploy/build.sh in a copy of the Observatory repository, then run the install again with --images and the file that the script wrote." With it: "The images file … holds no image …; give the file that deploy/build.sh wrote for this version, or name the image in it with --server-image." | Nothing written; the same command |
| 4 | The pinned images, Caddy then PostgreSQL | The tool's own tag is checked against the five ids. Without `--images`, a missing image is downloaded: "Downloading the … image from Docker Hub; this can take some minutes.", `docker pull --quiet <reference@digest>` (at most 30 minutes), `docker tag`, and checked again. "✓ Docker has the … image that this version pins, as …" | With `--images`: "The images file … holds a different (or no) … image … than the one this version pins, so nothing was written; give the file that deploy/build.sh of this version wrote." A failed download: "Docker could not download the … image from Docker Hub (…); check this server's connection to the internet, or bring the images in a file of deploy/build.sh with --images, then run the install again." A wrong image: "Docker's … image is not the one this version pins (…), so nothing was written; remove the image (docker image rm …), then run the install again, which downloads it anew." | Nothing written; the same command |
| 5 | The files | As above. Then Ctrl-C is watched (below) | — | — |
| 6 | The database | "Starting the database, and waiting until it is healthy." `up --detach --wait --wait-timeout 300 [--force-recreate] database` | "The database did not start (…); see why with {sudo}docker compose --file "…" logs database, then run the same install command again with --rewrite-files." | `--rewrite-files` |
| 7 | `admin prepare` | `run --rm --no-deps -T admin admin prepare --config /etc/observatory/settings.toml --superuser-password-file … --owner-password-file …`, at most 5 minutes | "The database could not be prepared (…); fix that, then run the same install command again with --rewrite-files." | `--rewrite-files` |
| 8 | `admin migrate` | The same, with `admin migrate` and the owner's password; "✓ Database is ready" | "The database could not be migrated (…); fix that, then run the same install command again with --rewrite-files." | `--rewrite-files` |
| 9 | The server and the front | "Starting the server and the front, and waiting until the server is ready." `up --detach --wait --wait-timeout 300 --no-deps [--force-recreate] server front`; "✓ Observatory is running at …" | "Observatory did not become ready (…); see why with {sudo}docker compose --file "…" logs server front, then run the same install command again with --rewrite-files." | `--rewrite-files` |
| 10 | Is it claimed? | `exec -T server /usr/local/bin/observatory-server status --config /etc/observatory/settings.toml`, at most 2 minutes. A claimed install ends here with exit status 0: "The install is claimed already, so it needs no setup code: its first org admin's account exists, and observatory reset-admin makes a code for a new passkey if that admin has lost theirs." (`CLAIMED_AT_THE_END` in `src/start.rs`, since step D4.) This row read "…: its first org admin's account exists, and that admin's passkey is the only way in." until 2026-12-02, which was the sentence until step D4, on 2026-12-01. Was "… so it needs no setup code: open … and sign in." until 2026-11-30, which sent the person to a sign-in that step D2 builds | "Observatory runs, but did not say whether it is claimed (…); if it is not, make one with {sudo}observatory setup-code …" | `observatory setup-code` |
| 11 | The first setup code | `exec -T server /usr/local/bin/observatory-server admin setup-code --config /etc/observatory/settings.toml`. Output that is not a code of the form `XXXX-XXXX` is never shown | "Observatory runs, but its first setup code could not be made (…); make one with … setup-code …" | `observatory setup-code` |

The table was checked against `src/start.rs` on 2026-12-02. Row 10 was corrected; the rest held. Added that day, sentences that the table left out: at step 1, "The images file … cannot be read (…); copy it again, then run the install again."; at step 2, "The path … is not text, which Docker needs; move the images file to a path that is, and give that with --images."; at steps 3 and 4, "Docker did not say whether it has the image … (…); check that docker info works, then run the install again."; at step 4, "Docker could not give the … image the tag … (…); check that docker info works, then run the install again." At step 4 the tool downloads only when Docker has neither the tool's own tag with a pinned id nor the pinned reference; when Docker has the reference, the tool only tags it. A quoted reason is the program's own sentence after `error: `, or else its last line on standard error, cut to 400 characters. The first setup code is shown only when it is four symbols, a hyphen and four symbols of `0123456789ABCDEFGHJKMNPQRSTVWXYZ`.

`docker compose --wait` waits up to 300 seconds for each start; the tool gives up after 30 minutes. A rerun without `--rewrite-files` after step 5 is refused, because the folder holds an install. `--rewrite-files` keeps the passwords and the project, and makes every container again.

The end:

```text
✓ Observatory is running at <address>

Open <address> and enter this code:

    XXXX-XXXX    works until the first account is made, and at most until <YYYY-MM-DD HH:MM> UTC
```

The expiry is the tool's own clock plus 24 hours, in UTC, to the minute ("24 hours from now" when it cannot be worked out). The prototype shows a local time with no zone ("works once, until Nov 29, 9:00 AM"); the other lines follow it. Since 2026-11-30 the code's line does not: "works once" is not exact, because a correct code is not used up when it is typed, and works until step 2 makes the first account, within its 24 hours. The line read "    XXXX-XXXX    works once, until <YYYY-MM-DD HH:MM> UTC" until 2026-11-30. `scripts/test-install.sh` reads the code only from a line in the new words, and hides any printed code, whatever words follow it ([[deploy]]).

**Ctrl-C during the start.** From step 6 on, SIGINT and SIGTERM set a flag, which the tool reads after each Docker call ends. It then says "The install was stopped while it started the database (or prepared the database, migrated the database, started the server and the front); its files and passwords are kept, so finish it by running the same install command again with --rewrite-files, or take it down with {sudo}docker compose --file "…" down." At steps 10 and 11 it says that Observatory runs, and to make a code with `observatory setup-code`. Before step 5, Ctrl-C ends the tool at once, with nothing written; during step 5 it ends the tool at once too, and the files written so far stay (was "Before step 6, Ctrl-C ends the tool at once, with nothing written" until 2026-12-02: the watch starts in `start::start`, after `install::write` has written the files). A rerun after a stop during step 5 needs `--rewrite-files`, because the folder then holds files of an install. A SIGTERM sent to the tool alone does not reach Docker's command, so the step runs to its end first.

**Taking an install down.** `{sudo}docker compose --file <folder>/compose.yaml down`; with `--volumes`, its data goes too.

The seam that steps B1 and B2 left read, until 2026-11-29: "`install::start` is not built. Its documentation lists what step B3 must do, in this order:"

1. Load the images when `--images` names a file. Else Docker downloads the front's and the database's from Docker Hub, which every route has said by then.
2. Start the containers with `docker compose --file <folder>/compose.yaml up --detach`, with `--force-recreate` after `--rewrite-files`: a rewritten file is a new inode, and a running container keeps the old one.
3. Wait until the database is healthy (`--wait`): `admin prepare` connects once and does not retry.
4. Run `admin prepare`, then `admin migrate`, in the one-off `admin` container (`docker compose ... run --rm admin admin prepare ...`).
5. Wait until the server's `/readyz` answers 200. A health check of the server needs a probe in its image, and must allow more than 5 seconds.
6. Run `admin setup-code` in a one-off container of the service `server` (`run --rm --no-deps server admin setup-code --config /etc/observatory/settings.toml`). It prints the code alone. Then print the address and the code in the prototype's words.

Built differently on 2026-11-29: the images are checked before the files; the database starts alone before `prepare` and `migrate`, and the server and the front after them; the tool asks whether the install is claimed; and the code is made with `exec` in the running server, not in a one-off container ([[images-and-start]]).

### `status`, `setup-code` and `reset-admin`

The heading read "`status` and `setup-code`" until 2026-12-01. All three read the install's folder first (`--dir`, default `/etc/observatory`), in `src/running.rs`:

| The folder holds | Sentence |
| --- | --- |
| No `install.toml` | "The folder … holds no install (no install.toml); run observatory install first, or name the install's folder with --dir." |
| A record but no `compose.yaml` | "The folder … holds the record of an install but no compose.yaml; run the install command that made it again with --rewrite-files, which writes its files again and keeps its passwords." |
| A copy of a record made in another folder | "The folder … holds a copy of the record of the install …, which runs from the folder …; run the command there, with --dir …." |
| A record of a newer tool | "… was written by a newer version of observatory (its file_version is …, and this version reads 1); look after this install with that version, or a newer one." (`src/record.rs`, since step B3) |

**`status`** prints "Observatory at <address>, from the folder <folder>:", then one line for each part ("✓ The database runs and is healthy", "✓ The server runs and is ready", "✓ The front runs", or "✗ … runs, but is …", "✗ … is not running (…)", "✗ … has no container"), then "✓ The install is claimed" or "The install is not claimed yet: open <address> and enter the setup code that the install printed; {sudo}observatory setup-code … makes a new one." It asks the server with `exec` of `observatory-server status`. Exit status 0 when all three parts run and the server answers; else 1, with "Part of Observatory is not running or not ready; start it with {sudo}docker compose --file "…" up --detach --wait, or see why with {sudo}docker compose --file "…" logs." or "The server runs, but did not say whether the install is claimed (…); see why with … logs server." Added on 2026-12-02: what runs comes from `docker compose ps --all`; a part that runs without a health check, other than the front, reads "✗ … runs, but is without a health check"; and when Docker gives no list, every one of the three commands says "Docker did not list the containers of this install (…); check that docker info works", with ", and run the command with sudo in front" when the install belongs to root. A record that cannot be read gives "… cannot be read as the record of an install (…); put back the file that the install wrote, then run the install again." (`src/record.rs`). `{sudo}observatory …` in these sentences carries `--dir <folder>` when the folder is not `/etc/observatory`.

**`setup-code`** checks the database, the server and the claim, then makes a code with `exec` of `observatory-server admin setup-code`, prints it as the install does, then "Any earlier setup code no longer works." Every failure has exit status 1 and names the command to run again. Once the install is claimed: "The install is claimed already, so it needs no setup code: its first org admin's account exists, that admin's passkey is the only way in, and a reset of that admin comes with a later version of observatory." Was "The install is claimed already, so it takes no new setup code; its first org admin signs in with the passkey made at the claim, because this version of observatory cannot reset that admin yet." until 2026-11-30: no sign-in is built before step D2. Since step D4, on 2026-12-01, it reads: "The install is claimed already, so it needs no setup code: its first org admin's account exists. If that admin has lost the passkey, run {sudo}observatory reset-admin … for a code that makes a new one." The last line of an install that finds the install claimed says the same since then: "…, and observatory reset-admin makes a code for a new passkey if that admin has lost theirs." The failures of `setup-code`, added on 2026-12-02 from `src/running.rs`: "The database is not running or not healthy, so the server cannot make a setup code; start it with … up --detach --wait, then run … setup-code again."; "Observatory's server is not running or not ready, so it cannot make a setup code; …"; "The server did not say whether the install is claimed (…); see why with … logs server, then run … setup-code again."; "The server made no setup code (…); see why with … logs server, then run … setup-code again."

**`reset-admin`** (since step D4, [[reset-of-the-first-org-admin]]; its choices are proposed in [[reset-choices]]).

| Step | What happens | Failure sentence |
| --- | --- | --- |
| The database | It must run and be healthy | "The database is not running or not healthy, so no reset code can be made; start it with {sudo}docker compose --file "…" up --detach --wait, then run … reset-admin again." |
| The server | It need not run. When it runs and says the install is not claimed, the command refuses | "The install is not claimed yet, so it has no first org admin to reset: open <address> and enter the setup code that the install printed; … setup-code makes a new one." |
| The code | `run --rm --no-deps -T reset admin reset-admin --config /etc/observatory/settings.toml`, a one-off container of the service `reset`; at most 5 minutes. The new code cancels the open one. Output that is not a code of the form `XXXX-XXXX` is never shown, and a quoted reason comes from standard error only | "No reset code was made (…); fix that, then run … reset-admin again." |

It then prints:

```text

Open <address>, and enter this code where the sign-in asks for a reset code:

    XXXX-XXXX    works once, and at most until <YYYY-MM-DD HH:MM> UTC

With it the first org admin makes a new passkey. That removes the admin's earlier passkeys and signs the admin out everywhere. Until the code is used, nothing changes.

Any earlier reset code no longer works.
```

When the server does not run, one more line follows: "Observatory's server is not running or not ready; start it with {sudo}docker compose --file "…" up --detach --wait before the code is entered." That is the case of an install whose host name changed: its server refuses to start until a reset code is open ([[observatory-server]], [[install-host-name-after-the-claim]]). The line with the code is wiped from memory once it is written. Every failure has exit status 1.

An install whose files were written before step D4 has no service `reset` in its `compose.yaml`, so the command fails there with Docker's reason; `observatory install --rewrite-files` writes the file again ([[reset-admin-on-an-install-written-before-the-reset-service]]).

### Tests

| Tests | What they prove |
| --- | --- |
| Unit tests (139 on 2026-11-29, was 138 earlier that day; after step B3 the crate has 180 `#[test]` functions in all, by a count of the source, was 145; 181 after the fixes of 2026-11-29, of which 173 unit tests; 186 on 2026-12-02 by the same count, of which 179 unit tests: `install` 32, `certificate` 26, `checks` 25, `start` 19, `templates` 16, `running` 15, `layout` 9, `system` 9, `hostname` 8, `cli` 7, `secrets` 6, `record` 4, `lib` 3. The tests were counted on 2026-12-02, not run; 192 after the sweep of that day, of which 185 unit tests ([[phase-2-leftovers]]); was 189 later that day, of which 182 unit tests, which ran: `checks` 27 and `cli` 8, with the tests of the rule for `sudo` and of the help) | Each check, question and file against a faked machine (`src/fake.rs`); the files against the stored examples; each certificate rule; the written settings read by the server's own reader; the local front's file for each port and with and without `::1`; the sentence about the images on every route, with and without `--images` (since 2026-11-29). Since step B3 also: the start's order, each failure's sentence, a rerun with `--rewrite-files`, the images and `SHA256SUMS`, a claimed install, a real Ctrl-C, `sudo` for a root install, earlier data (`src/start/tests.rs`, 19); `status` and `setup-code` (`src/running/tests.rs`, 10; 15 since step D4, with `reset-admin`); a newer record; the pinned tags and ids, the health check and the paths of the image |
| `tests/binary.rs` (4 on 2026-12-02 by a count of the source; this cell said "5, was 3 until 2026-11-29" until 2026-12-02, and the test of exit status 3 went with step D4) | The built program's command line, exit statuses and output streams; since step B3 also the exit status of `status` and `setup-code` without an install, and that the `COMPOSE_*` variables are removed. Since step D4 `reset-admin` is in that test, and the test of exit status 3 is gone |
| `tests/real_tools.rs` (3, was 2 until 2026-11-29) | Each stored container file passes `docker compose config`, with the profile `admin` off and on; each stored Caddyfile is formatted as `caddy fmt` writes it and passes `caddy validate`, in the pinned image, with no network; the stored local Caddyfile, run by the real Caddy with a stand-in for the server, lets only `localhost` reach the server, sends `127.0.0.1` and `[::1]` to `http://localhost` with the same path, and cuts off any other name |

The real-tools tests need Docker running, its Compose plugin and the Caddy image; the gate checks for all three ([[back-end-gate]]).

The tests that name commands give the same sentences when root runs them, as in the Linux gate's container: since 2026-11-29 the trait `System` has `root_owns`, which the fake answers from the test's pretended user. Seven tests failed as root before ([[images-and-start]]).

The real start is proven by `scripts/test-install.sh` ([[deploy]]), not by the crate's tests.

## Depends on

- Docker Engine 28.3.3 or newer, running as root, with the Compose plugin version 2.20.2 or newer, on the server. Was "version 2 or newer" until 2026-11-29.
- The images: Caddy 2.11.9 and PostgreSQL 19.0, pinned in `src/templates.rs`, and the server's image, which `deploy/build.sh` builds ([[deploy]]). Was "which step B3 builds" until 2026-11-29.
- `signal-hook` 0.4.6, its module `flag` only, for Ctrl-C during the start (since step B3).
- [[observatory-server]]: the settings it writes are the server's, and its admin commands run in the containers. A test reads the written settings with the server's own reader.
- Third-party crates: `clap`, `serde` and `toml`; `p256`, `p384`, `pkcs1`, `pkcs8`, `sec1` and `x509-cert` (the certificate and key); `rustix` (the user that runs the tool, and opening files without following a link); `base64`, `getrandom` and `zeroize`. For the tests only: `rcgen` (with `ring`, not its default) and the server crate. Also `sha2`, which checks an images file against its line in `SHA256SUMS`, since step B3 (added on 2026-12-02; the list left it out, `Cargo.toml` has it).

## Key decisions

- [[install-and-claim-technical-choices]]: two programs (choice 1), Caddy 2 in front (choice 4), secrets as files and Docker secrets (choice 11).
- [[install-and-claim-decisions]]: https always, with three routes to the certificate.
- [[host-tool-choices]]: the 49 choices of steps B1 and B2. Proposed; Q reviews them before step D.
- [[images-and-start-choices]]: the choices of step B3: the images, the start, `status` and `setup-code`. Proposed; Q reviews them before step D.
- [[reset-choices]]: the choices of step D4, among them the one-off container that logs nowhere, what `reset-admin` prints, and the end of exit status 3 (choices 39 to 47). Proposed, for review before phase 2 ends.

## Known issues

- Fixed on 2026-11-29 by step B3: the start, `status` and `setup-code` are built ([[images-and-start]]). The known issue read, until 2026-11-29: "The start is not built: `install` ends after the files, and `setup-code`, `reset-admin` and `status` say "not built yet" (step B3)." `reset-admin` still says it, until step D4. Fixed on 2026-12-01 by step D4: `reset-admin` works ([[reset-of-the-first-org-admin]]).
- An install whose files were written before step D4 has no service `reset`, and `reset-admin` fails there with Docker's reason and no fix ([[reset-admin-on-an-install-written-before-the-reset-service]]).
- Whether `observatory install --rewrite-files` can change an install's host name, so that the rename-then-reset order works through the tool, has not been run ([[host-name-change-through-the-host-tool]]).
- The crate's tests run `reset-admin` against a faked machine. Whether a real install has printed a reset code is recorded in [[reset-of-the-first-org-admin]], with the check in a real browser. Since step G1 (2026-12-01) the browser test runs `reset-admin` against a real local install each time it runs ([[browser-test-of-the-install]]).
- Fixed on 2026-12-01: the crate's documentation (`src/lib.rs`) names the five services. The known issue read, until that day: "the crate's documentation says \"The container file has four services\"; the file has five."
- The server's image is not pinned by digest, as Caddy's and PostgreSQL's are, so someone who replaces both the images file and `SHA256SUMS` gets a tampered server installed ([[server-image-pinned-by-the-host-tool]]).
- On the local trial at `http://localhost`, every other program serving on `localhost` receives Observatory's cookies and can overwrite them, because browsers do not separate cookies by port. The install's words do not say so ([[local-trial-cookies-shared-across-ports]]).
- The start has run on Q's Mac, on Docker Desktop for arm64, and not yet on a Linux server or on x86-64 ([[install-proven-on-x86-64]]).
- Seen in a real local install by the browser test of step G1, on 2026-12-01, on arm64 ([[browser-test-of-the-install]]): a second `install --local --rewrite-files` on a claimed install ends with status 0, says "The install is claimed already" and prints no code, and a signed-in browser stays signed in; `setup-code` on a claimed install ends with status 1, prints no code and names `reset-admin`; `reset-admin` prints the address and one code, and its one-off container has the log driver `none` and no log file.
- A second `install --rewrite-files` makes every container anew (`--force-recreate`), the database's too. Docker keeps a container's log with the container, so the earlier logs of the server, the front and the database are gone. Found in step G1 on 2026-12-01; whether the install should keep them is open ([[logs-lost-at-a-second-install-run]]).
- ([[small-choices-left-by-phase-2]], row 4.) `admin prepare` and `admin migrate` print nothing when all is well. So the log files of their one-off containers are empty: the browser test catches those files before Docker removes them, and finds no byte in them. Found in step G1 on 2026-12-01. A person who looks for what a start did finds nothing there.
- Fixed on 2026-11-29: three texts that were out of date. The first line of `src/install.rs` names the images, the files and the start (was "the seam for the start"), and its step 3 says what the images step does. The sentence about the images (above) says what is true with and without `--images`, on each route, with a test of each. `src/running.rs` says "and run the command with sudo in front" only when the install belongs to root (`Containers::sudo`), in both of its lists of the containers, with a test of each list, for an install that is root's and one that is not. The known issue read, until 2026-11-29: "Text that is out of date, found on 2026-11-29 and not fixed, because the record changes no code: the first line of `src/install.rs` still names "the seam for the start"; the sentence about the images on every route (above) still says that Docker downloads them unless the machine has them, though the install now downloads them itself by digest and, with `--images`, downloads nothing; `src/running.rs` always adds "and run the command with sudo in front when the install was made as root", also for an install that is not root's; the question about earlier data decides on `sudo` from the user alone, where the start also counts a folder that root owns."
- Fixed on 2026-12-02, later that day: one function, `needs_sudo` in `src/system.rs`, decides on `sudo` for every command that a sentence names. A command that also reads a folder's files has `sudo` when root runs the tool or owns that folder; a command of Docker alone has it when root runs the tool. So the check of the project (`src/checks.rs`) now counts the other folder, which a user who is not root cannot read when root owns it. The question about earlier data names `docker volume ls`, which reads no folder: the user alone was the right rule there, and its sentence is unchanged. Three tests hold it, on the faked machine ([[the-record]]). Not changed: root on a server without a `sudo` program still reads `sudo`. Fixed on 2026-12-02 by the sweep ([[phase-2-leftovers]]): `System::has_sudo` says whether a program `sudo` that may be run is in a folder of `PATH`, and root on a machine without one reads no `sudo` in any command that a sentence names (`needs_sudo`), nor in the two hints `systemctl start docker` and `ss -ltnp` (`sudo_for_root_only`). Another user still reads `sudo` for a folder that root owns. Tests: `root_on_a_machine_without_sudo_is_never_told_to_type_sudo` (`src/checks/tests.rs`), `root_on_a_machine_without_sudo_reads_the_starts_commands_without_it` (`src/start/tests.rs`) and `sudo_is_found_only_as_a_file_that_may_be_run_in_a_folder_of_the_path` (`src/system.rs`). What is left: a sentence that tells a user who is not root to "run the install with sudo in front" says so on a machine without `sudo` too; such a person must become root in their own way. The known issue read, until then: The question about earlier data (`src/install.rs`) decides on `sudo` from the user alone, where the start also counts a folder that root owns. Found on 2026-11-29, not fixed: it was not among the faults fixed that day. Still so on 2026-12-02 (`src/install.rs` line 285), and the check of the project does the same (`src/checks.rs` line 406).
- Fixed on 2026-12-02, later that day: the four comments name what they left out, and the test of the help reads every option of every command from clap (`the_help_of_each_command_shows_every_option_it_has_with_a_sentence`): an option without a sentence of help, or one that the help, the usage comment or the test's written list lacks, fails it ([[the-record]]). The known issue read, until then: Comments in the code that are out of date, found on 2026-12-02 while this page was checked, and not fixed, because the record changes no code. The list of commands at the top of `src/cli.rs` (lines 4 to 8) leaves out `--accept-earlier-data`. `src/lib.rs` (lines 13 and 14) says that the tool calls the server program in "the one-off `admin`, or the running server", and leaves out the one-off `reset`. `src/start.rs` (lines 4 and 5) and `src/record.rs` (lines 13 and 14) name the later commands as `status` and `setup-code`, without `reset-admin`. The test of the help in `src/cli.rs` (lines 430 to 441) does not look for `--images` and `--accept-earlier-data`.
- What the check of 2026-12-02 could not prove, because it ran no Docker, no test and no install: that Caddy answers the machine's addresses with status 302 (the test in `tests/real_tools.rs` expects 302; it was read, not run); the pinned digests against Docker Hub; every sentence that names what was "observed" on a real install; and the history notes of this page, which were kept as they stood.
- Fixed on 2026-11-29: **the local trial answered `wrong_host` at `http://127.0.0.1`.** The front now serves `http://localhost` alone, and sends `http://127.0.0.1` and `http://[::1]` there ([[host-tool]]). The known issue read, until 2026-11-29: "The front serves `http://localhost` and `http://127.0.0.1`, but the settings' `public_address` is `http://localhost`, and the server refuses a request of the API whose `Host` names another address ([[observatory-server]]). Only `http://localhost` works. Found on 2026-11-29, while the record was written; step B3 settles it."
- Rootless Docker, remapped user ids and the snap package are refused ([[docker-variants-the-install-supports]]).
- On Docker Desktop any user inside a container can read the passwords. A trial there is a trial.
- The server has no route to the internet ([[server-route-to-the-internet]]).
- Fixed on 2026-11-29: every route now says that Docker downloads the Caddy and PostgreSQL images from Docker Hub. The known issue read, until 2026-11-29: "Only the automatic route's notice says that Docker downloads the images from Docker Hub. The company's own route and the local trial download them too, unless `--images` gives them (step B3)."
- The tool cannot tell whether the hostname's public address leads to this server, or whether ports 80 and 443 are open from outside. The start finds out. The automatic certificate has not been tried (step B5).
- The tool checks no signature of the company's certificate, and cannot know which authorities the company's devices trust.
- Fixed on 2026-11-29: the crate's documentation (`src/lib.rs`) names the four services. The known issue read, until 2026-11-29: "The crate's documentation (`src/lib.rs`) still says "the container file for the three containers"; the file has four services."
- The tool has not run against a real server. Since step B3 it starts the containers on a developer machine: a local install on Q's Mac reached the setup page in about 15 seconds ([[images-and-start]]). Was "The tool has not run against a real server, nor started a container. Steps B3 to B5 do." until 2026-11-29. Steps B4 and B5 remain.
- No public download yet: the install uses files built in this repository ([[repository-public-date]]).
