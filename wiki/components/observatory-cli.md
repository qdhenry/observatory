---
title: "observatory-cli: the host tool"
type: component
project: observatory
status: active
paths:
  - crates/observatory-cli/
owner: Q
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
  - crates/observatory-cli/Cargo.toml
related:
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
tags:
  - install
  - host-tool
  - rust
  - phase-2
---

## Purpose

The host tool is the program `observatory`, which a company runs on its own Linux server: `sudo observatory install`. It checks the server, asks two things (the hostname, and how to get the https certificate), and writes the install's files into `/etc/observatory/`. Later it starts and looks after the containers.

Steps B1 and B2 of [[install-and-claim]] built it ([[host-tool]]). Starting the containers is step B3, not built yet.

## Responsibilities

- Check the server before anything is asked or written.
- Ask for the hostname and the way to get the certificate, or take them from options.
- Judge the company's own certificate and key.
- Write the server's settings, the container file, the https front's file, the record of the install, and the three database passwords.
- Later (step B3): load the images, start the containers, run the server's admin commands, and print the address and the setup code.

It deliberately does not:

- Hold database or passkey code. For work on the database it calls the server program inside a container: the one-off service `admin`, or a one-off container of the service `server` (accepted choice 1 of [[install-and-claim-technical-choices]]).
- Use OpenSSL. The certificate and key are read in Rust.
- Write a secret into the settings, the container file or an environment variable, or a file named `.env`.

## Interfaces

### Commands

```text
observatory install [--dir <FOLDER>] [--hostname <NAME>] [--certificate automatic|own]
                    [--certificate-file <PATH> --key-file <PATH>] [--accept-public-logs]
                    [--server-image <IMAGE>] [--rewrite-files]
observatory install --local [--port <PORT>] [--dir <FOLDER>] [--server-image <IMAGE>] [--rewrite-files]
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
| `--rewrite-files` | Asks the questions again and writes every file again, keeping the install's Compose project and its passwords |

`setup-code`, `reset-admin` and `status` need the running install. Until step B3 each answers in one sentence that it is not built yet, with exit status 3.

| Exit status | Meaning |
| --- | --- |
| 0 | Done. Also after `--help` and `--version` |
| 1 | A check failed, or a fact that an option led to (a hostname without an address, a certificate that is refused, a name for which no automatic certificate exists), or the system failed |
| 2 | The command line is wrong, an option's value has the wrong form, or a question cannot be asked because the input is not a terminal |
| 3 | The command needs a part that is not built yet: the start of the install |

Every failure is one sentence on standard error, after `error: `, that says what to do. Each passed check writes one line that starts with `✓`. A warning goes on and does not stop the install.

### The order of `install`

1. The checks, below. The first that fails ends the install.
2. The two questions, or their answers from the options. The tool asks only when its input is a terminal; a wrong typed answer gets its sentence and the question again.
3. The files, once every answer is in.
4. The start: not built yet. The install ends with exit status 3 and a sentence that says so.

A folder that already holds an install is refused, unless `--rewrite-files` is given. With `install.toml` present and a password file missing, a rewrite is refused too, because a new password could not open the database.

### The checks

| Check | Passes when | Failure sentence starts with |
| --- | --- | --- |
| Root | The tool runs as root. `--local` needs no root | "The install must run as root" |
| The server's user id | When root installs: no account has the user id 65532, which the server runs as | "The account … on this server has the user id 65532" |
| Docker | `docker info` reaches Docker Engine 28.3.3 or newer, which runs as root, without remapped user ids, and is not the snap package | "Docker is not installed", "Docker is installed but not running", "This user may not use Docker", "Docker … lets other machines …", "Docker on this server runs rootless", "… remaps user ids", "… is the snap package", "Docker did not answer" |
| Compose | `docker compose version` gives version 2 or newer | "Docker's Compose plugin is missing", "Docker Compose … is too old" |
| The folder | The folder, or the folder above it where it would be made, can be written. When root installs, root owns every folder on the way and only root may change them | "This user may not write to", "… is on a file system that cannot be written", "… is a file", "The folder … can be changed by other users", "The folder … belongs to another user" |
| The project | Docker holds no container of the install's project that another folder made, and no volume of it that this folder did not make | "Docker already has containers of this install's project", "Docker already holds the volumes" |
| The ports | TCP ports 80 and 443 are free on every address; with `--local`, the chosen port on `127.0.0.1` and `::1`. Both by asking the system and by reading Docker's own list of published ports | "Port 80 is in use by …" |

Docker Desktop passes with a warning: its file sharing does not keep the owners of files, so inside a container any user can read the install's passwords.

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

### The certificate

| Route | What happens |
| --- | --- |
| Automatic | A notice first: the authority (Let's Encrypt or ZeroSSL) is asked over the internet, and again every few weeks to renew; the hostname appears in public certificate logs; and Docker downloads the Caddy and PostgreSQL images from Docker Hub unless the server has them already (was "the images", until 2026-11-29). The person agrees, or gives `--accept-public-logs`. Without a terminal and without that option, the install stops with exit status 2 |
| The company's own | The certificate file (PEM, the certificate first, then its chain) and the key file are judged, then written again: the certificates one PEM block each, the key as PKCS #8. After the certificate's line, one line says that Docker downloads the Caddy and PostgreSQL images from Docker Hub (since 2026-11-29) |
| Local trial | No certificate. The front serves `http://localhost` alone; `http://127.0.0.1`, and `http://[::1]` where the trial is published, send the browser to the same path there (was "serves `http://localhost` and `http://127.0.0.1` only" until 2026-11-29). After the checks, one line says that Docker downloads the Caddy and PostgreSQL images from Docker Hub (since 2026-11-29) |

**What every route says about the images.** Each route says it in one sentence, in the place where it already speaks to the person:

| Route | Where | The sentence |
| --- | --- | --- |
| Automatic | At the end of its notice, after "This is not the install's only call outside the company's network:" | "Docker downloads the Caddy and PostgreSQL images from Docker Hub, over the internet, unless this server has them already." |
| The company's own | A line of its own, after "✓ The certificate covers …" | The same |
| Local trial | A line of its own, after the check of the port and before the files | The same, with "this machine" |

The sentence names the front's and the database's images only. The server's image is not named: its default is built by this repository, and `--server-image` may name one from anywhere. Until 2026-11-29 only the automatic route said it, as "Docker downloads the images of the containers from Docker Hub unless they are already on this server".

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

### The files it writes

| Path in the folder | Mode | Owner, when root installs | Holds |
| --- | --- | --- | --- |
| `settings.toml` | 0644 | root | The server's settings: `listen`, `public_address`, `[log]`, `[database]` with `password_file = "/run/secrets/database_app_password"`. No secret |
| `compose.yaml` | 0644 | root | The container file. No secret |
| `Caddyfile` | 0644 | root | The https front's file. No secret |
| `install.toml` | 0644 | root | The record: file version, the tool's version, the Compose project, the address, the certificate route, the server image. Written last |
| `tls/certificate.pem` | 0644 | root | The company's own certificate and its chain, for that route only |
| `secrets/` | 0700 | root | Only root may open it |
| `secrets/database-superuser-password`, `database-owner-password`, `database-app-password` | 0400 | the server's user, 65532 | The three database passwords: 64 characters of `A–Z a–z 0–9 - _`, no line break |
| `secrets/tls-key.pem` | 0400 | root | The company's key, for that route only |

The folder and any missing folder above it are made with mode 0755. When a user other than root runs `install --local`, every file belongs to that user. The folder is opened one step at a time from `/`, without following a link, and every file is written relative to it: into a new file beside it, its mode set before any byte, flushed, then moved into place. A secret is put in place only when nothing is there yet.

**The Compose project.** `observatory-` and 12 random hex digits, made by the first install into a folder and kept in `install.toml`. Its containers, networks and volumes are named after it.

### The containers

| Service | Image | Holds and does |
| --- | --- | --- |
| `front` | `caddy:2.11.9-alpine`, pinned by digest | The https front. Ports 80 and 443 (with `--local`: the chosen port on `127.0.0.1` and `::1`). Read-only, every capability dropped but `NET_BIND_SERVICE`, `no-new-privileges`. Networks `edge` (the way to the internet, for its certificate) and `inside`. Volumes for its data and its settings |
| `server` | `--server-image`, default `observatory-server:0.1.0` | `serve --config /etc/observatory/settings.toml`. User 65532, read-only, every capability dropped, `no-new-privileges`, 15 seconds to stop. The application's password alone. Networks `inside` and `database`, both internal: no route to the internet. Starts once the database is healthy |
| `database` | `postgres:19.0-trixie`, pinned by the same digest as the gate's | The superuser's password from a file, host logins by SCRAM-SHA-256, no `POSTGRES_DB` or `POSTGRES_USER`. Network `database` only, no port published. 30 seconds to stop; a health check by `pg_isready` |
| `admin` | The server's image | One-off, under the profile `admin`, never restarted. Holds the three passwords, for `admin prepare` and `admin migrate`. Network `database` only |

Every service logs with Docker's `local` driver.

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

### The seam for step B3

`install::start` is not built. Its documentation lists what step B3 must do, in this order:

1. Load the images when `--images` names a file. Else Docker downloads the front's and the database's from Docker Hub, which every route has said by then.
2. Start the containers with `docker compose --file <folder>/compose.yaml up --detach`, with `--force-recreate` after `--rewrite-files`: a rewritten file is a new inode, and a running container keeps the old one.
3. Wait until the database is healthy (`--wait`): `admin prepare` connects once and does not retry.
4. Run `admin prepare`, then `admin migrate`, in the one-off `admin` container (`docker compose ... run --rm admin admin prepare ...`).
5. Wait until the server's `/readyz` answers 200. A health check of the server needs a probe in its image, and must allow more than 5 seconds.
6. Run `admin setup-code` in a one-off container of the service `server` (`run --rm --no-deps server admin setup-code --config /etc/observatory/settings.toml`). It prints the code alone. Then print the address and the code in the prototype's words.

### Tests

| Tests | What they prove |
| --- | --- |
| Unit tests (139 on 2026-11-29, was 138 earlier that day) | Each check, question and file against a faked machine (`src/fake.rs`); the files against the stored examples; each certificate rule; the written settings read by the server's own reader; the local front's file for each port and with and without `::1`; the sentence about the images on every route |
| `tests/binary.rs` (3) | The built program's command line, exit statuses and output streams |
| `tests/real_tools.rs` (3, was 2 until 2026-11-29) | Each stored container file passes `docker compose config`, with the profile `admin` off and on; each stored Caddyfile is formatted as `caddy fmt` writes it and passes `caddy validate`, in the pinned image, with no network; the stored local Caddyfile, run by the real Caddy with a stand-in for the server, lets only `localhost` reach the server, sends `127.0.0.1` and `[::1]` to `http://localhost` with the same path, and cuts off any other name |

The real-tools tests need Docker running, its Compose plugin and the Caddy image; the gate checks for all three ([[back-end-gate]]).

## Depends on

- Docker Engine 28.3.3 or newer, running as root, with the Compose plugin version 2 or newer, on the server.
- The images: Caddy 2.11.9 and PostgreSQL 19.0, pinned in `src/templates.rs`, and the server's image, which step B3 builds.
- [[observatory-server]]: the settings it writes are the server's, and its admin commands run in the containers. A test reads the written settings with the server's own reader.
- Third-party crates: `clap`, `serde` and `toml`; `p256`, `p384`, `pkcs1`, `pkcs8`, `sec1` and `x509-cert` (the certificate and key); `rustix` (the user that runs the tool, and opening files without following a link); `base64`, `getrandom` and `zeroize`. For the tests only: `rcgen` (with `ring`, not its default) and the server crate.

## Key decisions

- [[install-and-claim-technical-choices]]: two programs (choice 1), Caddy 2 in front (choice 4), secrets as files and Docker secrets (choice 11).
- [[install-and-claim-decisions]]: https always, with three routes to the certificate.
- [[host-tool-choices]]: the 49 choices of steps B1 and B2. Proposed; Q reviews them before step D.

## Known issues

- The start is not built: `install` ends after the files, and `setup-code`, `reset-admin` and `status` say "not built yet" (step B3).
- Fixed on 2026-11-29: **the local trial answered `wrong_host` at `http://127.0.0.1`.** The front now serves `http://localhost` alone, and sends `http://127.0.0.1` and `http://[::1]` there ([[host-tool]]). The known issue read, until 2026-11-29: "The front serves `http://localhost` and `http://127.0.0.1`, but the settings' `public_address` is `http://localhost`, and the server refuses a request of the API whose `Host` names another address ([[observatory-server]]). Only `http://localhost` works. Found on 2026-11-29, while the record was written; step B3 settles it."
- Rootless Docker, remapped user ids and the snap package are refused ([[docker-variants-the-install-supports]]).
- On Docker Desktop any user inside a container can read the passwords. A trial there is a trial.
- The server has no route to the internet ([[server-route-to-the-internet]]).
- Fixed on 2026-11-29: every route now says that Docker downloads the Caddy and PostgreSQL images from Docker Hub. The known issue read, until 2026-11-29: "Only the automatic route's notice says that Docker downloads the images from Docker Hub. The company's own route and the local trial download them too, unless `--images` gives them (step B3)."
- The tool cannot tell whether the hostname's public address leads to this server, or whether ports 80 and 443 are open from outside. The start finds out.
- The tool checks no signature of the company's certificate, and cannot know which authorities the company's devices trust.
- Fixed on 2026-11-29: the crate's documentation (`src/lib.rs`) names the four services. The known issue read, until 2026-11-29: "The crate's documentation (`src/lib.rs`) still says "the container file for the three containers"; the file has four services."
- The tool has not run against a real server, nor started a container. Steps B3 to B5 do.
- No public download yet: the install uses files built in this repository ([[repository-public-date]]).
