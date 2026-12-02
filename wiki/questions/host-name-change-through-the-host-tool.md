---
title: "Can observatory install --rewrite-files change an install's host name, so that the rename-then-reset order works through the host tool?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-12-01
updated: 2026-12-02
sources:
  - crates/observatory-server/src/reset.rs
  - crates/observatory-server/src/passkey.rs
  - crates/observatory-server/src/server.rs
  - crates/observatory-server/tests/database/reset.rs
  - crates/observatory-cli/src/install.rs
  - crates/observatory-cli/src/start.rs
  - crates/observatory-cli/src/running.rs
related:
  - "[[phase-2-open-points]]"
  - "[[install-guide]]"
  - "[[install-and-claim]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[reset-choices]]"
  - "[[install-host-name-after-the-claim]]"
  - "[[reset-admin-on-an-install-written-before-the-reset-service]]"
  - "[[observatory-cli]]"
  - "[[observatory-server]]"
  - "[[host-tool]]"
  - "[[images-and-start]]"
  - "[[keys-and-sign-in]]"
tags:
  - install
  - host-tool
  - passkeys
  - phase-2
---

## Question

Step D4 built a way to give a renamed install a passkey for its new host: change the address first, then reset ([[reset-of-the-first-org-admin]]; choices 37 and 38 of [[reset-choices]], proposed). It is proven on the server alone, in the database test `an_install_whose_host_name_changed_starts_with_an_open_reset_code_and_the_reset_gives_it_a_passkey_of_the_new_host`.

A company does not edit the server's settings by hand: the host tool writes them. Can `observatory install --rewrite-files`, with the new hostname, change an install's host name? And does the whole order then work through the host tool, from the rename to the new passkey?

## Why it matters

Nobody has run it. The install guide of step G2 must give a company steps that work, and today the steps are Claude's reading of the code, not a result.

What the code says, step by step, on 2026-12-01:

| Step | What the code does | Known? |
| --- | --- | --- |
| 1. `observatory install --rewrite-files --hostname <new name>` | It asks the questions again and writes every file again, with the install's project and passwords kept. The settings then name the new address, and the https front's file the new host. With the company's own certificate, the certificate must be one for the new name | Not run with a new hostname. Whether a check refuses a hostname that differs from the one in `install.toml` is not checked |
| 2. The start that the same command runs | The database starts, `admin prepare` and `admin migrate` run, and then the server and the front start. The server refuses to start: its passkeys name the old host, and no reset code is open. So the command ends with "Observatory did not become ready (…)", which says to see the server's logs and to run the same command again with `--rewrite-files` | Claude's reading. The sentence does not name `reset-admin`; the server's own sentence, in its log, does |
| 3. `observatory reset-admin` | It needs the database, which runs, and not the server. It makes a code in the one-off container `reset`, prints it, and ends with the command that starts the server | The host tool's test `reset_admin_needs_the_database_and_not_the_server` holds it against a faked machine |
| 4. `docker compose --file <folder>/compose.yaml up --detach --wait` | The server starts: an open reset code is there, so the old passkeys are left out of its check | The server's part is in the database test above |
| 5. In the browser, at the new address: "I have a reset code" | The reset makes a passkey for the new host, and removes the old ones | In the database test above |
| 6. If the code ends unused | `/readyz` is not ready again, and the server refuses at its next start, until a new code is made | The test `a_reset_code_that_ended_unused_no_longer_lets_another_host_start` |

Two more points are open with it:

- **The record of the install.** `install.toml` holds the address. Whether a rewrite with a new hostname updates it, and whether `status` and `reset-admin` then print the new address, is not checked.
- **Only the first org admin gets a new passkey.** Only the passkeys of the account with the open reset code are left out of the server's check. Once other people have passkeys (phase 3), theirs still name the old host, so by Claude's reading of `passkey::relying_party_ids` the server would not start at the new address at all. [[install-host-name-after-the-claim]] holds that part.

It blocks nothing in phase 2. It should be run once before the install guide is written: on a local trial the host is always `localhost`, so the run needs an install with a host name.

## Answer

