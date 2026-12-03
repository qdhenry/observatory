---
title: "Host tool: choices made in steps B1 and B2"
type: decision
project: observatory
status: proposed
decided-date:
decided-by:
supersedes:
created: 2026-11-29
updated: 2026-12-02
sources:
  - crates/observatory-cli/src/cli.rs
  - crates/observatory-cli/src/install.rs
  - crates/observatory-cli/src/checks.rs
  - crates/observatory-cli/src/hostname.rs
  - crates/observatory-cli/src/certificate.rs
  - crates/observatory-cli/src/secrets.rs
  - crates/observatory-cli/src/layout.rs
  - crates/observatory-cli/src/record.rs
  - crates/observatory-cli/src/templates.rs
  - crates/observatory-cli/templates/compose.yaml
  - crates/observatory-cli/templates/Caddyfile
  - git log f996dc2..e14c633
related:
  - "[[phase-2-open-points]]"
  - "[[install-and-claim]]"
  - "[[host-tool]]"
  - "[[observatory-cli]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[install-and-claim-decisions]]"
  - "[[claim-choices]]"
  - "[[docker-variants-the-install-supports]]"
  - "[[server-route-to-the-internet]]"
  - "[[database]]"
  - "[[images-and-start]]"
  - "[[images-and-start-choices]]"
  - "[[setup-state-choices]]"
  - "[[reset-choices]]"
  - "[[keys-and-sign-in]]"
  - "[[vault-versions-and-how-the-bundled-vault-unlocks]]"
  - "[[who-starts-and-looks-after-the-vault]]"
  - "[[phase-2-choices-that-phase-3-builds-on]]"
tags:
  - install
  - host-tool
  - security
  - phase-2
---

## Context

Steps B1 and B2 of [[install-and-claim]] build the host tool `observatory`: its checks, its two questions, and the install's files. Earlier decisions fix the frame:

- Accepted choices of [[install-and-claim-technical-choices]]: two programs, the host tool with no database or passkey code (1); Caddy 2 in front of the server (4); secrets as files handed to the containers as Docker secrets, nothing secret in the settings, the container file or an environment variable, and no file named `.env` (11).
- Q's decision 1 of [[install-and-claim-decisions]]: https always, with three routes to the certificate.
- Notes in the plan from steps A3 and A4: the server needs at least 10 seconds to stop; no `POSTGRES_DB` and no `PG*` variable in the containers; a password of 32 to 128 characters of a fixed alphabet.

Claude made the choices below while building the two steps on 2026-11-29 ([[host-tool]]). One agent built them, and a second reviewed them; the choices include what the review changed. Every row is proposed until Q accepts it.

### How to review

The choices are in six groups, one per sitting. Each row names the option not taken and why. Where the code gives no reason, the row says "Claude's reading".

| Sitting | Group | Choices |
| --- | --- | --- |
| 1 | The tool and its command line | 1 to 6 |
| 2 | The checks | 7 to 16 |
| 3 | The hostname and the certificate | 17 to 26 |
| 4 | The files and the secrets | 27 to 35 |
| 5 | The containers | 36 to 46 |
| 6 | The start, for step B3 | 47 to 49 |

### Weigh these most

| # | Why |
| --- | --- |
| 9 | Docker Engine before 28.3.3 is refused. A company whose server has an older Docker must update it first |
| 10 | Rootless Docker, remapped user ids and the snap package are refused: [[docker-variants-the-install-supports]] |
| 11 | Docker Desktop passes with a warning, though any user in a container can read the passwords there |
| 29 | The database passwords belong to the server's user, 65532, not to root. This changes the letter of accepted choice 11, not its reason |
| 41 | The server has no route to the internet. Later features that call AI models need one: [[server-route-to-the-internet]] |
| 19 | For the automatic certificate, a private address of the hostname on this server is a warning, not a refusal |
| 24 | The tool checks no signature of the company's certificate, and cannot know whether devices trust its authority |
| 33 | Each install has a Compose project of its own. This closed the review's worst finding |
| 45 | The local trial's front serves `http://localhost` alone, and sends `http://127.0.0.1` and `http://[::1]` there, because the server answers only at `public_address` and passkeys need a name. Was "The local trial's front serves `http://127.0.0.1` too, where the server answers `wrong_host`. Step B3 corrects one or the other" until 2026-11-29 |

## Decision

Build the host tool on the 49 choices below.

### 1. The tool and its command line

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 1 | A crate of its own, `crates/observatory-cli`, whose program is `observatory`. It holds no database or passkey code. For work on the database it will call the server program inside a container | One program: accepted choice 1 |
| 2 | `install` with `--local`, `--dir` (default `/etc/observatory`), `--hostname`, `--certificate automatic\|own`, `--certificate-file` and `--key-file` (together, meaning `own`), `--accept-public-logs` (meaning `automatic`), `--server-image`, `--rewrite-files`, and `--port` (only with `--local`, default 80) | — |
| 3 | `setup-code`, `reset-admin` and `status` exist now, and answer in one sentence that they are not built yet, with exit status 3 | Leave them out until B3: Claude's reading, the command line and its statuses are fixed once |
| 4 | Exit statuses: 0 done; 1 a failed check, a fact an option led to, or a fault of the system; 2 a wrong command line, an option of the wrong form, or a question that cannot be asked; 3 a part not built yet | — |
| 5 | Every failure is one sentence on standard error, after `error: `, that says what to do | — |
| 6 | The tool asks only when its input is a terminal. A wrong typed answer gets its sentence and the question again. Nothing is written before every answer is in | Ask without a terminal: a script would hang |

### 2. The checks

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 7 | The checks run before any question, in this order: root (not for `--local`), the server's user id, Docker, Compose, the folder, an earlier install, the install's project, the ports. The first that fails ends the install with exit status 1 | Report every failure at once: Claude's reading, a later check often depends on an earlier one, such as the ports on Docker |
| 8 | When root installs, no account on the server may have the user id 65532, which the server runs as | Allow it: that account could read the server's password files |
| 9 | Docker Engine 28.3.3 or newer. Before 28.0.0, other machines on the network could reach ports published only to the server itself (Docker's release notes of 28.0.0, moby/moby#49325). In 28.2.0 to 28.3.2 a reload of firewalld opened them again (CVE-2025-54388, GHSA-x4rx-4gw3-53p4) | An older Docker: a trial publishes on `127.0.0.1` and `::1` only, and the database must never be reached from outside |
| 10 | Refused: rootless Docker and remapped user ids, because the containers would see the password files under other user ids and could not read them; the snap package, which is confined and cannot mount the install's files from most folders | Support them now: each needs its own handling of owners or folders. [[docker-variants-the-install-supports]] |
| 11 | Docker Desktop passes with a warning: its file sharing does not keep owners, so any user in a container can read the passwords. It is for a trial | Refuse it: a developer tries `install --local` on a Mac |
| 12 | Compose version 2 or newer, as `docker compose` | The old `docker-compose` program: it is no longer maintained (Claude's reading) |
| 13 | The folder, or the folder above it where it would be made, can be written. When root installs, root must own every folder from `/` down, and none may be writable by others | Check only the folder: the review showed that root could be led through a folder another user owned |
| 14 | A folder that holds an install is refused, unless `--rewrite-files` is given. A rewrite keeps the install's project and its database passwords. With `install.toml` present and a password file missing, it is refused | Write over an install: a working install could be replaced by accident. Make a new password then: it could not open the existing database |
| 15 | Docker may hold no container of this install's project made from another folder, and no volume of it unless this folder's `install.toml` names the project | — |
| 16 | Ports 80 and 443 must be free on every address; with `--local`, the chosen port on `127.0.0.1` and `::1`. Both by asking the system and by reading Docker's own list of published ports, every time | Ask the system only: a port that Docker publishes may not show as taken there |

### 3. The hostname and the certificate

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 17 | The hostname is a full name in DNS: ASCII letters, digits, hyphens and dots, at least two labels, no scheme, port, path or wildcard, and not an IP address. Capitals become small letters; a dot at the end is dropped | An IP address: passkeys never work on one (spec decision O18) |
| 18 | The hostname is checked when it is given, after the checks of the server: its form, and that it resolves | Check it among the checks, as the plan said: its check needs the answer |
| 19 | For the automatic certificate, a name for private networks (`.local`, `.internal`, `.home.arpa`, `.lan`, `.corp`, ...) is refused. When none of its addresses on this server can be reached from the internet, that is a warning only | Refuse a private address: the server's own hosts file often gives one for its own name, and a company's DNS may answer otherwise than public DNS. Whether the public address leads here, the tool cannot tell without a call outside |
| 20 | The automatic route first shows a notice: the authority (Let's Encrypt or ZeroSSL) is asked over the internet, again every few weeks to renew; the hostname appears in public certificate logs; and Docker downloads the images from Docker Hub. The person must agree, or give `--accept-public-logs`. Without a terminal and without that option, the install stops. Since 2026-11-29 the notice names the Caddy and PostgreSQL images, and the other two routes say the same sentence about them, each in a line of its own ([[observatory-cli]]) | Say nothing of the logs: the hostname becomes public |
| 21 | The company's own certificate and key are read and judged in Rust (`p256`, `p384`, `pkcs1`, `pkcs8`, `sec1`, `x509-cert`), without OpenSSL | Call `openssl`: one more program the server must have, and its output to parse |
| 22 | Refused: a file that is not PEM, damaged or empty; a key with a passphrase, an SSH key, or a key that is not RSA or ECDSA on P-256 or P-384; a key that belongs to no certificate in the file; a certificate that does not name the hostname among its alternative names; an extended key usage without server authentication; RSA under 2048 bits; SHA-1 or MD5 in the chain; expired, not yet valid, or expiring within 7 days | Accept and let the browser refuse: the person would learn it only at the first visit |
| 23 | Warned: self-signed, no issuer in the file, the chain out of order, no extended key usage, valid for more than 825 days (Safari refuses those), or expiring within 30 days | Refuse them: some companies' devices trust such certificates |
| 24 | The tool names the authority at the top of the chain, and says that every device must trust it and that passkeys fail where it does not. It checks no signature, and judges the chain's order by its names | Check signatures: the tool knows no device's list of trusted authorities, so it could not judge trust anyway |
| 25 | When the key belongs to a later certificate in the file, that certificate goes first in the install's copy, with a warning | Refuse: the files are right, only in another order |
| 26 | The install writes the certificates again, one PEM block each, and the key as PKCS #8, whatever form it came in. So a key inside the certificate file never lands where others can read it. Its bytes are wiped from memory | Copy the files as given: a certificate file can hold a key |

### 4. The files and the secrets

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 27 | The files: `settings.toml`, `compose.yaml`, `Caddyfile`, `install.toml` (0644, root); `tls/certificate.pem` (0644) for the own route; `secrets/` (0700, root); in it the three database passwords (0400) and, for the own route, `tls-key.pem` (0400, root) | — |
| 28 | Three passwords, one per role: PostgreSQL's superuser, the owner, the application. Each is 64 characters from `A–Z a–z 0–9 - _`, one random byte per character, 384 bits. The file holds the password and no line break | Fewer characters: these are within the server's rule of 32 to 128 characters, and 64 divides 256, so each character is equally likely |
| 29 | The passwords belong to the server's user, 65532, with mode 0400, inside `secrets/`, which only root may open. Inside the containers, which see each file with its owner and mode, that user can read them | Owned by root, as accepted choice 11 says ("files that only root can read"): the server runs as 65532 and must read its own. Outside the containers only root can still reach them |
| 30 | The folder is opened one step at a time from `/`, without following a link, and each file is written relative to it. A file goes into a new file beside it, with its mode set before any byte, is flushed, and moved into place in one step | Write by path: a folder on the way could be swapped while the install writes |
| 31 | A secret is put in place only when nothing is there yet | Replace it: a secret replaced by accident locks the database |
| 32 | `install.toml` is written last. Its presence means every other file was written, and that a database may exist that was made with the folder's passwords | — |
| 33 | Each install has its own Compose project, `observatory-` and 12 random hex digits, kept in `install.toml`. Its containers, networks and volumes are named after it | One fixed project name, as the first build had: a second install, or a new install after the folder was deleted, would have taken over the first one's containers and database |
| 34 | The settings use the server's real keys: `public_address` and `[database]`. A test reads each written file with the server's own reader | — |
| 35 | Passwords and the bytes of the key are wiped from memory (`zeroize`). No type that holds them shows them in its `Debug` form | — |

### 5. The containers

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 36 | Four services: `front`, `server`, `database`, and `admin`, a one-off service under the profile `admin` that holds the superuser's and the owner's passwords | Three containers, as the plan said, with the admin commands in the server's container: the running server would hold every password |
| 37 | The front is `caddy:2.11.9-alpine`, pinned by digest. The database is `postgres:19.0-trixie`, pinned by the same digest as the gate's tests | A tag alone: it can change under the same name |
| 38 | The front: read-only, every capability dropped but `NET_BIND_SERVICE`, `no-new-privileges`. Its admin interface is off, so a new file takes effect when it starts again | Caddy's defaults: an admin interface and a writable file system the front does not need |
| 39 | The front speaks HTTP/1.1 and HTTP/2 only, so it needs the TCP ports only. It sets the timeouts that the server leaves to it: 10 s for the headers, 30 s for the body, 2 minutes idle | HTTP/3: one more port, over UDP |
| 40 | For the company's own certificate, the front staples no OCSP answer | Stapling: Claude's reading, it would call the company's authority from the front, which may not be reachable |
| 41 | The server runs as 65532, read-only, with every capability dropped, and gets the application's password alone. It sits on two internal networks, one to the front and one to the database, so it has no route to the internet | A route out: nothing in phase 2 needs one. [[server-route-to-the-internet]] |
| 42 | The server has 15 seconds to stop | 10 seconds, the plan's minimum: Claude's reading, a margin over the server's 8 seconds |
| 43 | The database is on its internal network only, and publishes no port. Its superuser's password comes from a file (`POSTGRES_PASSWORD_FILE`), and host logins need SCRAM-SHA-256. No `POSTGRES_DB` and no `POSTGRES_USER`. It has 30 seconds to stop, and a health check by `pg_isready` | — |
| 44 | Every container logs with Docker's `local` driver | — |
| 45 | The local trial serves `http://localhost` alone, and is published on `127.0.0.1` and `::1`. Its settings' `public_address` is `http://localhost`, with the port when it is not 80. `http://127.0.0.1`, and `http://[::1]` where the trial is published, answer with a temporary redirect (302) to the same path at `public_address`; any other name is cut off. Changed on 2026-11-29, after the fault found while this record was written ([[host-tool]]). Was, until 2026-11-29: "The local trial serves `http://localhost` and `http://127.0.0.1` only, and is published on `127.0.0.1` and `::1`. Its settings' `public_address` is `http://localhost`. **Found while this record was written:** the server refuses a request of the API whose `Host` is `127.0.0.1` (`wrong_host`), so only `localhost` works" | Serve every name on the port: a page of another site could reach the trial through a name of its own. Serve `127.0.0.1` too, and let the server accept both: a passkey cannot be made at an address, and the server would need two public addresses. A permanent redirect (301 or 308): Claude's reading, the browser keeps it, and would still send the address there after the trial has gone |
| 46 | `--server-image` must follow Docker's grammar of a reference, and is quoted in the files. Its default is `observatory-server:0.1.0` | Take any text: it is written into the container file |

### 6. The start, for step B3

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 47 | `install` ends after the files with a sentence and exit status 3. The function `install::start` documents what B3 must do, in order | — |
| 48 | B3's order: load the images when `--images` is given; `docker compose up --detach --wait` (with `--force-recreate` after `--rewrite-files`, because a file rewritten is a new inode); `admin prepare`, then `admin migrate`, in the one-off `admin` container; wait for `/readyz`; `admin setup-code` in a one-off container of the service `server` (`run --rm --no-deps server`); print the address and the code | `admin setup-code` in the `admin` container: it needs the application's password alone |
| 49 | A health check of the server needs a probe in its image, and must allow more than 5 seconds | — |

## Options considered

Each row above names the option not taken for that choice. One option concerns the steps as a whole:

| Option | Why not |
| --- | --- |
| A shell script in place of a program | Accepted choice 1 names a program. A script could not judge a certificate without OpenSSL, nor open folders without following links |

## Rows that Q accepted

On 2026-12-03 Q accepted, as written, rows 29 (the password files belong to the server's user), 41 (the server has no route out, which phase 3 changes by Q's decision 6 of [[keys-and-sign-in-decisions]]). The rows on the container file that the question page names without numbers are not covered; they stay proposed ([[phase-2-choices-that-phase-3-builds-on]]). Q chose to accept the rows that the question page names, so that phase 3's contract (step A3 of [[keys-and-sign-in]]) could be written; Q did not read the other rows, and every other row of this page stays `proposed`. The page's status stays `proposed` because not all its rows are accepted.

## Consequences

- The work is recorded in [[host-tool]], and the tool is described in [[observatory-cli]].
- Q reviews these choices before step D of [[install-and-claim]] starts, with [[claim-choices]] and [[app-shell-choices]].
- Accepted choices that this work changes or completes: choice 1 (built; the static build is B3), 4 (Caddy 2.11.9, hardened), 11 (the passwords belong to the server's user; choice 29). Each has a dated note in [[install-and-claim-technical-choices]].
- If a choice changes, step B3 changes first. Choices 36 to 46 also shape B4, B5 and G1.
- Open questions this work left: [[docker-variants-the-install-supports]], [[server-route-to-the-internet]].
