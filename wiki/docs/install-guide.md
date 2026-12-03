---
title: "Install guide: install Observatory and create the first account"
type: doc
project: observatory
category: how-to
status: current
owner:
covers:
  - crates/observatory-cli/src/
  - crates/observatory-cli/templates/
  - deploy/build.sh
  - scripts/test-install.sh
  - app/wording.ts
created: 2026-12-02
updated: 2026-12-02
sources:
  - crates/observatory-cli/src/cli.rs
  - crates/observatory-cli/src/install.rs
  - crates/observatory-cli/src/record.rs
  - crates/observatory-cli/templates/compose.yaml
  - deploy/build.sh
  - scripts/test-install.sh
  - app/wording.ts
  - crates/observatory-server/src/error.rs
  - crates/observatory-server/src/audit.rs
related:
  - "[[onboarding-flow]]"
  - "[[the-record]]"
  - "[[passkey-trial-through-nsh]]"
  - "[[spec-changes-after-phase-2]]"
  - "[[claim-choices]]"
  - "[[company-name-before-sign-in]]"
  - "[[database]]"
  - "[[emergency-rule-and-reset-decisions]]"
  - "[[first-account-choices]]"
  - "[[first-account-decisions]]"
  - "[[install-and-claim-decisions]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[licences-of-the-nsh-runtime]]"
  - "[[nsh-passkey-user-activation]]"
  - "[[server-route-to-the-internet]]"
  - "[[what-comes-after]]"
  - "[[install-and-claim]]"
  - "[[observatory-cli]]"
  - "[[observatory-server]]"
  - "[[app]]"
  - "[[deploy]]"
  - "[[phase-2-open-points]]"
  - "[[install-host-name-after-the-claim]]"
  - "[[host-name-change-through-the-host-tool]]"
  - "[[logs-lost-at-a-second-install-run]]"
  - "[[reset-admin-on-an-install-written-before-the-reset-service]]"
  - "[[reset-options-held-by-two-browsers]]"
  - "[[reset-code-cancelled-after-30-wrong-tries]]"
  - "[[request-limit-at-the-front]]"
  - "[[install-proven-on-x86-64]]"
  - "[[docker-variants-the-install-supports]]"
  - "[[server-image-pinned-by-the-host-tool]]"
  - "[[local-trial-cookies-shared-across-ports]]"
  - "[[firefox-in-the-first-release]]"
  - "[[repository-public-date]]"
  - "[[browser-test-of-the-install]]"
  - "[[emergency-rule]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[ci-paused-on-github]]"
  - "[[keys-and-sign-in]]"
  - "[[sign-in-test-and-turning-single-sign-on-on]]"
  - "[[blanking-a-passage-and-the-copies-outside-the-database]]"
  - "[[checklist-records-and-sample-unit]]"
  - "[[mail-server-transports-settings-and-what-is-sent]]"
tags:
  - install
  - how-to
  - first-release
---

## Purpose

This page is for two people. The first installs Observatory on a company's Linux server. The second is the first org admin, who claims the install in a browser. Often they are the same person. After reading it you can install Observatory, create the first account, come back later, and get back in when the passkey is lost.

The page describes the code as it is on 2026-12-02, at the end of phase 2 ([[install-and-claim]]). Each part names the page or file it was checked against. Read "What is not proven yet" at the end before you install on a real server: no install has run on one.

## Content

### 1. What you need

| You need | Detail | Checked against |
| --- | --- | --- |
| A Linux server | x86-64 or arm64. The install runs as root | [[observatory-cli]], "The checks" |
| Docker Engine 28.3.3 or newer | Running as root. Rootless Docker, remapped user ids and the snap package of Docker are refused ([[docker-variants-the-install-supports]]) | [[observatory-cli]], "The Docker version rule" |
| Docker's Compose plugin 2.20.2 or newer | The package `docker-compose-plugin` | [[observatory-cli]], "The checks" |
| No account with the user id 65532 | The server runs as that user in its container | [[observatory-cli]], "The checks" |
| Ports 80 and 443 free | On every address of the server | [[observatory-cli]], "The checks" |
| A hostname | A full name in DNS, such as `observatory.example.com`, that resolves to the server. An IP address is refused: passkeys need a name | [[observatory-cli]], "The hostname" |
| A certificate route | One of three, below | [[install-and-claim-decisions]], decision 1 |
| The files | The host tool and the images file, below | [[deploy]] |
| A browser with passkeys | Proven with Chromium. See "What is not proven yet" for Safari and Firefox | [[browser-test-of-the-install]] |

The three certificate routes:

| Route | When | What you give |
| --- | --- | --- |
| Automatic | The hostname is public, and the internet can reach the server on ports 80 and 443 | Your agreement that the hostname appears in public certificate logs |
| The company's own | Any other server | A certificate file and a key file, both in PEM. The certificate comes first in its file, then the certificates that issued it. The key has no passphrase |
| None, local trial | You try Observatory on one machine | Nothing. See part 16 |

A certificate from the company's own authority is trusted only on devices that trust that authority. Passkeys fail on a device that does not. The install says so when it names the authority.

### 2. Get the files

Phase 2 has no published download. A company builds the files from a copy of this repository, or receives them from someone who did ([[repository-public-date]]).

To build them, on a machine with Docker, its `buildx` plugin, Python 3.9 or newer and the network:

```text
deploy/build.sh --platform linux/amd64
```

Use `linux/arm64` for an arm64 server. Without `--platform` the script builds for the machine it runs on. It writes these files into `target/deploy/` (`deploy/build.sh`, its first lines):

| File | What it is |
| --- | --- |
| `observatory-linux-x86_64`, `observatory-linux-arm64` | The host tool, the program `observatory`, as a static program |
| `observatory-images-<version>-<arch>.tar` | The images file: the server's image, and the pinned Caddy and PostgreSQL images. `<arch>` is `x86_64` or `arm64` |
| `THIRD-PARTY-LICENCES.txt`, `LICENSE` | The licence texts. The first lines of the first file say what it cannot cover ([[licences-of-the-nsh-runtime]]) |
| `compiled-crates.txt` | The list that the licence texts were checked against |
| `SHA256SUMS` | The checksums of every file above |

Copy the folder to the server. Check the copy in its folder:

```text
sha256sum --check --ignore-missing SHA256SUMS
```

- **It worked when** every line ends in `OK`.
- **When it did not:** copy the files again from the machine that built them.

The install itself checks only the images file against `SHA256SUMS`. It does not pin the server's image, so someone who replaces both the images file and `SHA256SUMS` gets another server installed ([[server-image-pinned-by-the-host-tool]]). Carry the files over a way you trust.

### 3. Install

On the server, in the folder with the files:

```text
sudo ./observatory-linux-x86_64 install --images observatory-images-0.1.0-x86_64.tar
```

The tool calls itself `observatory` in every sentence it prints, such as "run observatory setup-code". Nothing puts it on the `PATH`. So run it under the name of the file you copied, as above, or put a copy of it on root's `PATH` under the name `observatory`. The commands below use the short name.

The install runs in this order ([[observatory-cli]], "The order of `install`"):

1. It checks the server. Each passed check prints one line that starts with `✓`. The first check that fails ends the install, and nothing is written.
2. It asks for the hostname and for the certificate route, unless options give them.
3. It checks and loads the images.
4. It writes the install's files.
5. It starts the database, prepares it, starts the server and the https front, and prints the address and the first setup code.

**Every option** (`crates/observatory-cli/src/cli.rs`; `observatory install --help` prints the same list):

| Option | What it does |
| --- | --- |
| `--dir <FOLDER>` | The folder of the install's files. Default `/etc/observatory` |
| `--hostname <NAME>` | The hostname people open Observatory at. Asked when not given |
| `--certificate automatic` or `--certificate own` | The certificate route. Asked when not given |
| `--certificate-file <PATH>`, `--key-file <PATH>` | The company's own certificate and key. They come together, and mean `--certificate own` |
| `--accept-public-logs` | You agree that the hostname appears in public certificate logs. It means `--certificate automatic` |
| `--images <FILE>` | The images file to load into Docker first. With it the install downloads no image |
| `--server-image <IMAGE>` | The server's image. Default `observatory-server` with the tool's version as its tag |
| `--rewrite-files` | Write the files of an earlier install in the folder again, from new answers. Its database passwords are kept. See part 12 |
| `--accept-earlier-data` | Go on with a new install although Docker holds the data of an earlier install that this folder did not make |
| `--local` | A trial on this machine only, at `http://localhost`, without a certificate. It takes no hostname or certificate option. See part 16 |
| `--port <PORT>` | Only with `--local`: the port to serve on. Default 80 |

The tool asks a question only when its input is a terminal. In a script, give every answer as an option; else the install stops with exit status 2.

**Exit status:** 0 when done; 1 when a check or the system failed; 2 when the command line is wrong or a question cannot be asked. Every failure is one sentence after `error: ` that says what to do.

**The checks, and each failure's fix** ([[observatory-cli]], "The checks"; the sentences are in `crates/observatory-cli/src/checks.rs`):

| The install says, at its start | Fix |
| --- | --- |
| "The install must run as root" | Run it with `sudo` |
| "The account … on this server has the user id 65532" | Give that account another user id, or use another server |
| "Docker is not installed", "Docker is installed but not running", "This user may not use Docker" | Install or start Docker; run the install as root |
| "Docker … lets other machines …" | Docker is older than 28.3.3. Install 28.3.3 or newer |
| "Docker on this server runs rootless", "… remaps user ids", "… is the snap package" | Use Docker Engine as root, from Docker's own packages |
| "Docker's Compose plugin is missing", "Docker Compose … is too old" | Install the package `docker-compose-plugin`, version 2.20.2 or newer |
| "This user may not write to …", "The folder … can be changed by other users", "The folder … belongs to another user" | Give `--dir` a folder that root owns and that only root may change |
| "Docker already has containers of this install's project", "Docker already holds the volumes" | Another folder made that install. Run the install from that folder with `--rewrite-files`, or take that install down first |
| "Port 80 is in use by …" (or 443) | Stop the program that uses the port |
| "The folder … already holds an install (… is there)" | Run the install again with `--rewrite-files` to keep that install, or name another folder |

Later failures name their own fix in the same way. A hostname without an address, a private name for the automatic route, and a certificate that is refused each end with status 1. The company's own certificate is refused when it is expired or expires within 7 days, does not cover the hostname, does not match its key, has a key with a passphrase, uses RSA under 2048 bits, or uses SHA-1 or MD5 ([[observatory-cli]], "The certificate").

A failure after the files are written says to "run the same install command again with --rewrite-files". Do that: the passwords and the data are kept.

Ctrl-C before the files are written ends the install with nothing written. After that, the install finishes the Docker step it is in, then says how to finish or take down.

**What the install writes, and where** ([[observatory-cli]], "The files it writes"):

| Path in `/etc/observatory/` | Secret? | Holds |
| --- | --- | --- |
| `settings.toml` | No | The server's settings |
| `compose.yaml` | No | The container file, with five services |
| `Caddyfile` | No | The https front's file |
| `install.toml` | No | The record of the install: its project in Docker, its address, its certificate route. Written last |
| `tls/certificate.pem` | No | The company's own certificate, on that route only |
| `secrets/` | **Yes** | Only root may open the folder |
| `secrets/database-superuser-password`, `database-owner-password`, `database-app-password` | **Yes** | The three database passwords |
| `secrets/tls-key.pem` | **Yes** | The company's key, on that route only |

No secret is in the settings, the container file or an environment variable, and no file is named `.env`. Back up the folder `secrets/` as you back up any password. Without the password files the database cannot be opened, and a rewrite is refused.

The data is in Docker volumes of the install's project, not in the folder. Backups and upgrades are not built in phase 2 ([[install-and-claim]], "Not in this phase").

Three containers keep running: the https front (Caddy), the server and the database (PostgreSQL 19). Two more services, `admin` and `reset`, run one command each and end.

### 4. The outside calls an install makes

Everything runs on the company's server. An install makes these calls outside the company's network, and no other ([[install-and-claim]], "How this honours the intent's constraints"; [[observatory-cli]], "The certificate"):

| Call | When |
| --- | --- |
| The certificate authority (Let's Encrypt or ZeroSSL) | On the automatic route only: at the start, and again every few weeks to renew. The hostname then appears in public certificate logs. The install says this first and asks you to agree |
| Docker Hub, for the pinned Caddy and PostgreSQL images | Only without `--images`, and only when the server does not have them. With `--images` the install downloads no image |

The server's container has no route to the internet ([[server-route-to-the-internet]]).

### 5. The address and the first setup code

**It worked when** the install ends like this:

```text
✓ Observatory is running at <address>

Open <address> and enter this code:

    XXXX-XXXX    works until the first account is made, and at most until <YYYY-MM-DD HH:MM> UTC
```

The setup code has 8 letters and digits. It claims the install: whoever types it first, and then makes the account, becomes the first org admin. Give it only to that person. Only a hash of it is stored; nothing can print it again.

- **Lost or expired code:** run `sudo observatory setup-code` on the server (part 9). The earlier code then no longer works.
- **30 wrong tries cancel a code.** Make a new one the same way.
- **"Observatory did not become ready (…)":** see why with `sudo docker compose --file "/etc/observatory/compose.yaml" logs server front`, fix it, then run the same install command again with `--rewrite-files`.

### 6. Step 1 in the browser: the setup code

The first org admin opens the address. The page is titled "Enter your setup code".

1. Type the code into the field "Setup code". Small letters, spaces and the hyphen are fine.
2. Press "Continue".

- **It worked when** the page changes to "Create your account".
- **A wrong code** shows its sentence at the field. Check the typing and press "Continue" again.
- **An expired or cancelled code** shows a sentence that names the fix: run `observatory setup-code` on the server.
- **"The server is busy…"**: wait a moment, then press "Try again".

A correct code is not used up yet. It gives this browser 30 minutes to finish step 2. If the browser is closed in between, open the address again and type the code again; it works until the first account is made, within its 24 hours ([[observatory-server]]; [[claim-choices]], choices 18 to 21).

### 7. Step 2 in the browser: your account and the passkey

1. Type "Your name", "Work email" and "Company name". All three are needed.
2. Press "Create a passkey". The browser asks for your fingerprint, face or PIN, and the device keeps the passkey. There is no password.

- **It worked when** the page says "The first two steps of setup are done". The install is now claimed, and you are signed in.
- **You closed the browser's prompt:** nothing is lost. Press "Create a passkey" again.
- **"This browser could not make the passkey…"**: press "Try again"; if it happens again, use another browser or device.
- **The page goes back to step 1:** the 30 minutes ran out. Type the setup code again. What you typed at step 2 stays on the page for 15 minutes.

The passkey may be a synced one, which your phone or computer copies to your other devices (Q's decision of 2026-11-30, [[first-account-decisions]]). It must be one that the device can find without a typed name, and the device must check you, not only a touch ([[first-account-choices]], choices 8 and 9).

The page after step 2 says where setup stands: the setup code and the account are done, and the vault is "Not in this version". Phase 2 ends here. The page's last lines are:

- **"Sign out"**, a button. It ends your session on the server.
- **"Signed in as <name>, <work email>."**, which says whose session this browser holds.

On a real install the macOS app cannot do these steps yet. It shows one notice, "Set up Observatory in your browser", and names no address ([[what-comes-after]]).

### 8. Coming back later, and signing in

Open the address. Nothing is lost when you close the page.

- While your session lasts, you land on the same page, signed in. A session ends after 12 hours without use, and after 7 days at most ([[install-and-claim-technical-choices]], choice 6).
- After that the page is "Sign in to go on with setup". Press "Sign in", and give the passkey when the browser asks.

- **It worked when** the page of a signed-in person shows, with "Signed in as …".
- **"You are not signed in: the prompt was closed or ran out of time."** Press "Sign in" again.
- **"The server could not sign you in with that passkey…"**: the sentence does not say what failed, on purpose: no answer tells a stranger whether an account or a passkey exists. Press "Try again" and choose the passkey you made for this install. If the passkey is lost, see part 10.

A visitor who is not signed in does not see the company's name (Q's decision of 2026-11-29, [[company-name-before-sign-in]]).

### 9. `observatory status` and `observatory setup-code`

Both take `--dir <FOLDER>` when the install is not in `/etc/observatory` ([[observatory-cli]], "`status`, `setup-code` and `reset-admin`").

```text
sudo observatory status
```

It prints one line for the database, the server and the front, then whether the install is claimed.

- **It worked when** each of the three lines starts with `✓`, and the exit status is 0.
- **"Part of Observatory is not running or not ready"** (exit status 1): start it with `sudo docker compose --file "/etc/observatory/compose.yaml" up --detach --wait`, or see why with `… logs`.

```text
sudo observatory setup-code
```

It prints a new setup code, as the install does, and "Any earlier setup code no longer works."

- **On a claimed install** it prints no code, ends with exit status 1, and names `observatory reset-admin`. A claimed install takes no setup code again.

### 10. A lost passkey: `observatory reset-admin` and the reset in the browser

On the server:

```text
sudo observatory reset-admin
```

It needs the database to run, and not the server. **It worked when** it prints:

```text
Open <address>, and enter this code where the sign-in asks for a reset code:

    XXXX-XXXX    works once, and at most until <YYYY-MM-DD HH:MM> UTC
```

The code is printed once, by a container that has no log ([[reset-of-the-first-org-admin]]). Until it is used, nothing changes. A new reset code cancels the earlier one.

In the browser, **in one browser and one page only** ([[reset-options-held-by-two-browsers]]):

1. Open the address. On the sign-in, press "I have a reset code".
2. Type the code into "Reset code". Press "Check the code".
3. The button now reads "Create a passkey". Press it, and make the new passkey.
4. The sign-in opens again, with a note that the new passkey is the account's only way in. Press "Sign in" and use the new passkey.

A reset signs nobody in by itself: you sign in with the new passkey afterwards.

| A reset removes | A reset keeps |
| --- | --- |
| Every earlier passkey of the first org admin | The account, the person, the org admin role and the company's name |
| Every session of that account: the admin is signed out everywhere | Every record in the database, and the audit log |
| The reset code: it works once | The account's unused recovery codes (Q's decision of 2026-12-01, [[emergency-rule-and-reset-decisions]]). A phase 2 install has none |

The audit log holds two flagged events of `account.reset`: one when the code is made, one when it is used. Each wrong try of a code is an event too.

- **A wrong code** shows its sentence at the field. **30 wrong tries cancel the code.** Anyone who can reach the address can send wrong tries, so a stranger can use a code up ([[reset-code-cancelled-after-30-wrong-tries]]). When your code is cancelled by tries that are not yours, run `sudo observatory reset-admin` again and use the new code at once. If it keeps happening, close the address to strangers first, for example in the network's firewall.
- **"The install is not claimed yet…"**: there is no admin to reset. Use the setup code.
- **"No reset code was made (…)"** with Docker's reason that it knows no service `reset`: the install's files are older than the tool. Run the install command again with `--rewrite-files`, then `reset-admin` ([[reset-admin-on-an-install-written-before-the-reset-service]]). Nobody has run this case.
- **Two pages both made a passkey:** the server stored one, and a device may hold the other, which cannot sign in. Run `sudo observatory reset-admin` again.

### 11. The emergency rule and recovery codes, as they are in phase 2

The account made at step 2 is the emergency account. The rule: once single sign-on works, that account needs its passkey and a one-time recovery code to sign in, and its sign-ins are flagged in the audit log.

In phase 2 the rule is built and tested on the server and in the app, and **no phase 2 install ever asks for a recovery code** ([[emergency-rule]]):

- Nothing in an install can turn on the setting that says single sign-on works. Phase 3 does.
- Nothing in an install hands out recovery codes. Phase 3 hands them out in the recovery kit.
- So in phase 2 the passkey alone signs the first org admin in.

What phase 3 will hand out, as built: a set of ten codes, each of 16 symbols, shown `XXXX-XXXX-XXXX-XXXX`, each used once. When the server asks for a code, the sign-in shows the field "Recovery code", and the person uses the passkey a second time with the code.

### 12. Running the install again: `--rewrite-files`

```text
sudo ./observatory-linux-x86_64 install --rewrite-files --images observatory-images-0.1.0-x86_64.tar
```

Use it to finish a start that failed half-way, or to write the files again with a newer tool. It asks the questions again, or takes the options again. It keeps the install's project and its database passwords, and so the data ([[observatory-cli]], "The start").

- **It makes every container anew**, the database's too. The accounts, the sessions and the audit log are in the database's volume and stay. A signed-in browser stays signed in ([[browser-test-of-the-install]]).
- **The containers' earlier logs are gone**, because Docker keeps a container's log with the container ([[logs-lost-at-a-second-install-run]]). Copy them first:

```text
sudo docker compose --file /etc/observatory/compose.yaml logs > observatory-logs-before-rewrite.txt
```

- **On a claimed install** it ends with exit status 0, says "The install is claimed already", and prints no setup code.

### 13. Changing the host name

A passkey works only for the host it was made for. The server refuses to start when its public address names another host than its stored passkeys, and says so in its log. A port may change; the host may not, except by this one order: **rename first, then reset** ([[install-host-name-after-the-claim]]).

1. Copy the logs (part 12).
2. Run the install again with `--rewrite-files` and the new `--hostname`. With the company's own certificate, give a certificate for the new name.
3. Expect this run to end with "Observatory did not become ready (…)": the server refuses the new host while the old passkeys stand.
4. Run `sudo observatory reset-admin`. It needs the database only.
5. Start the server: `sudo docker compose --file /etc/observatory/compose.yaml up --detach --wait`. It starts now, because a reset code is open.
6. At the new address, press "I have a reset code" and make the new passkey (part 10).

If the code ends unused, the server is not ready again, and refuses at its next start. Make a new code.

**What is proven:** the server's part only, by two database tests (steps 4 to 6 above, from the server's side). **What is not:** steps 2 and 3 through the host tool. Nobody has run them. By a reading of the code on 2026-12-02, a rewrite keeps only the earlier record's project and writes the new address into the files (`crates/observatory-cli/src/install.rs`, `earlier_install`; `src/record.rs`); no run confirms it ([[host-name-change-through-the-host-tool]]). A reset before the rename makes a passkey for the old host, which does not help.

### 14. Where the logs are, and what never reaches them

```text
sudo docker compose --file /etc/observatory/compose.yaml logs server
```

Use `front` or `database` for the other containers. Docker keeps these logs with its `local` driver. The audit log is not a file: it is a table in the database, and no role can change or delete its rows ([[database]]).

The server logs the path of a request only: never a query string, a header or a body. When the app shows a problem with an id, search the server's log for that id.

What never reaches a log, as built and as the browser test searches for on every run ([[browser-test-of-the-install]]): a setup code, a reset code, a claim ticket, a session token or its digest, the state of a sign-in's options, a passkey's challenge and a credential id. The test finds none of them in any container's log, in Docker's own files of any container, in a health check result, in a file of the install's folder outside `secrets/`, or in a row of the audit log. A database test holds the same for recovery codes ([[emergency-rule]]).

Where a secret may be: the passwords in the folder `secrets/`, and digests of tokens and hashes of codes in the database.

The https front has no limit of requests per client address ([[request-limit-at-the-front]]). A flood of requests delays the rightful person and does not let a stranger in. Limit who can reach the address in the network when that matters.

### 15. Taking an install down

```text
sudo docker compose --file /etc/observatory/compose.yaml down
```

This stops and removes the containers and keeps the data. With `--volumes` at its end the data goes too, for good. Then remove the folder if the install is not coming back. Keep `secrets/` for as long as you keep the data.

### 16. Trying it on your own machine

A trial needs no root, no hostname and no certificate. From a copy of this repository, with Docker running ([[deploy]]):

```text
deploy/build.sh
cargo run -p observatory-cli -- install --local --dir <folder> --images target/deploy/observatory-images-<version>-<arch>.tar
```

Open the printed address, `http://localhost`, and enter the printed code. `--port <PORT>` chooses another port than 80. `status`, `setup-code` and `reset-admin` take the same `--dir <folder>`. Take the trial down with `docker compose --file <folder>/compose.yaml down --volumes`, then remove the folder.

Three limits of a trial:

- It answers at `http://localhost` only. `http://127.0.0.1` sends the browser there.
- On Docker Desktop any user inside a container can read the passwords. The install warns of it.
- Every other program serving on `localhost` receives the trial's cookies ([[local-trial-cookies-shared-across-ports]]).

**The proof of an install** is one command:

```text
scripts/test-install.sh --browser-test
```

Run it as a user who is not root and may use Docker. It builds the files, installs a local trial from them, and drives a real Chromium through the claim, the first account, a sign-out and a sign-in, a second claim and a reset. Then it searches what the install wrote for every code and token of the run, and takes the trial down. It needs a Chrome or Chromium on the machine; `--browser docker` uses a pinned Chromium image instead, on Linux. `scripts/test-install-in-linux.sh` runs the same in an `ubuntu:24.04` container ([[browser-test-of-the-install]]).

### What is not proven yet

| Not proven | What is known | Tracked in |
| --- | --- | --- |
| x86-64 | The x86-64 host tool and image were built and loaded, never run. Every run so far was on arm64 | [[install-proven-on-x86-64]] |
| A real server with a public hostname | No install has run on one. The automatic certificate and the company's own certificate route have run in tests of the files only. Part 3's start, on a real server, is step B5 of the plan | [[install-and-claim]], step B5 |
| A passkey of a real device | Every passkey sent to the product so far came from a software or virtual authenticator. Q made a passkey with Touch ID in a trial page of 2026-11-29, not against the product | [[nsh-passkey-user-activation]] |
| Safari and Firefox | The product was driven in Chromium only. Safari passed the trial page of 2026-11-29. Firefox was never tried | [[firefox-in-the-first-release]] |
| CI | CI is switched off on GitHub by Q's decision. The workflow of the install test exists and has never run | [[ci-paused-on-github]], [[install-and-claim]], step B4 |
| The host name change through the host tool | Part 13, steps 2 and 3 | [[host-name-change-through-the-host-tool]] |
| `reset-admin` on files older than the tool | Part 10 | [[reset-admin-on-an-install-written-before-the-reset-service]] |
| The emergency rule in a real install | It runs in tests only | [[emergency-rule]] |

How this page was checked: every quoted sentence of the host tool was found in `crates/observatory-cli/src/` by a search on 2026-12-02, and every quoted word of a screen in `app/wording.ts`. No command of this page was run for it: step G2 ran no Docker, no build and no install ([[the-record]]). So each "It worked when" is what the code prints, or what an earlier step saw in a local trial on arm64, and not something seen on a real server. Everything a person must decide is in [[phase-2-open-points]].
