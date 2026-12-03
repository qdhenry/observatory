---
title: "Does Observatory start and look after the bundled vault, or only talk to one, and where is its own access to a vault kept?"
type: question
project: observatory
status: answered
priority: P1
owner: Q
created: 2026-12-02
updated: 2026-12-03
sources:
  - docs/spec/functional-spec.md
  - docs/prototype/Setup.dc.html
  - docs/proposals/onboarding/src/setup.js
  - crates/observatory-cli/templates/compose.yaml
  - crates/observatory-cli/templates/settings.toml
  - crates/observatory-cli/src/install.rs
related:
  - "[[keys-and-sign-in-decisions]]"
  - "[[keys-and-sign-in]]"
  - "[[vault-versions-and-how-the-bundled-vault-unlocks]]"
  - "[[recovery-kit-shown-once]]"
  - "[[licences-of-what-phase-3-adds]]"
  - "[[setup-and-onboarding-decisions]]"
  - "[[install-and-claim-decisions]]"
  - "[[observatory-cli]]"
  - "[[observatory-server]]"
  - "[[host-tool-choices]]"
  - "[[reset-admin-on-an-install-written-before-the-reset-service]]"
  - "[[logs-lost-at-a-second-install-run]]"
  - "[[model-provider-keys-the-live-test-and-what-leaves-the-server]]"
tags:
  - vault
  - install
  - architecture
  - phase-3
---

## Question

1. For the bundled vault: who starts it, makes it ready for its first use, upgrades it and backs it up? Observatory's host tool, or the company with Observatory only talking to it?
2. For either vault: Observatory needs its own access to the vault, a token in the prototype's form. That access is a secret, and it cannot be kept in the vault. Where is it kept?
3. Is the bundled vault asked for at install, and can an install add it later?

## Why it matters

### What is decided

- "One command that starts the server, the database and the optional vault as containers" (O-Q1). The service "Install and claim" must "install the server and, if wanted, the vault".
- Step 3 offers "the OpenBao vault that came with the install" or the company's own HashiCorp Vault or OpenBao "at an address you give". The prototype's form for the company's own has two fields: "Vault address" and "Access token for Observatory". The prototype's install prints "Vault is running (OpenBao). It unlocks itself after a restart."
- "No secret typed in setup is stored in Observatory's database."

So the install starts the bundled vault: that much is decided. What is not decided is everything after the start.

### What the code implies

- The server's container has a read-only file system. It gets one secret, the application's database password, as a file that the host tool wrote before the container started. It cannot write a file that outlives it.
- The settings file holds no secret, and `observatory install --rewrite-files` writes it again.
- The host tool already runs one-off containers for work that needs more rights than the running server has (`admin`, `reset`). Making a new vault ready is work of that kind.
- An install written by phase 2 has no vault service. A second `observatory install --rewrite-files` makes every container anew ([[logs-lost-at-a-second-install-run]]).

### 1. Who looks after the bundled vault

| Option | What it means | Cost or risk |
| --- | --- | --- |
| A. The host tool starts it and makes it ready; Observatory does the least afterwards | `observatory install` starts the container, makes the vault ready once, turns on the one store that Observatory uses, and makes Observatory's access with rights to that store alone. Upgrades and backups are the company's, with a page of the install guide | The smallest promise that still gives "came with the install, found and ready". The vault's first, all-powerful access must be thrown away or kept by someone: it is part of this decision |
| B. Observatory manages it for good | The host tool also upgrades it, rotates Observatory's access, and backs it up | "Self-serve" at its fullest. Much more to build and to get right, in the part that holds every secret |
| C. Observatory only talks to one | The install can start the container; the company makes it ready and gives Observatory an address and an access, as for its own vault | The least to build. It breaks the prototype's "Found and ready", and it asks a person who chose the bundled vault because they have none to learn how to run one. That works against the intent's self-serve constraint, whose reason is that an open-source user has nobody to call |

### 2. Where Observatory's access to a vault is kept

| Option | Cost or risk |
| --- | --- |
| A file in `secrets/`, written by the host tool, handed to the server as a Docker secret | Fits the accepted rule for secrets. For the bundled vault the install writes it. For the company's own vault the person must give the access on the server (`observatory vault …`), not in the browser, which differs from the prototype's form |
| A small volume that the server may write, for this one file | The browser's form works as the prototype shows. The server gains a writable place, which it does not have today, and a secret that is not under `secrets/` |
| In the database, sealed with a key that is a file in `secrets/` | The form works. It is a secret in the database, sealed: against the wording of the spec's rule, and Q would have to say whether it honours the reason |
| A short-lived access that the vault renews, made from a role and a secret id | Better practice for the company's own vault. The first secret still has to be kept somewhere, so it does not remove the question |

### 3. When the bundled vault is added

| Option | Cost or risk |
| --- | --- |
| The install asks, and a later run can add it (`observatory install --rewrite-files --with-vault`, or a command of its own) | A company that said no can change its mind. A run that adds a service makes containers anew today |
| The install always starts it | No question at install. A company with its own vault runs a second, unused one, with a key and a kit |
| The install asks once, and never later | Simple. An install written by phase 2, and a company that changes its mind, must install again |

### Claude's recommendation

1A: the host tool starts the bundled vault and makes it ready, and Observatory's access is narrow. 2: a file in `secrets/` for the bundled vault; for the company's own vault, Claude leans to the same, given on the server, because it keeps one rule for every secret, and says plainly that this changes the prototype's step 3. 3: the install asks, and a later run can add it. These are Claude's; each is Q's to decide, and 2 changes a screen that the spec marks Decided.

### What it blocks

B1 (what kind of access the adapter proves), B3 (the install), B5 (step 3's form) and B6 (who can read the unlock key for the kit).

## Answer

**Answered by Q on 2026-12-03, parts 1 and 2.** The decision page is [[keys-and-sign-in-decisions]], decision 7. The status was `open` until 2026-12-03. Was "Not answered." until 2026-12-03.

1. **Option A.** `observatory install` starts the bundled vault, makes it ready once, turns on the one store that Observatory uses, and gives Observatory narrow access to that store. Upgrades and backups are the company's, with a page of the install guide.
2. **A file in `secrets/`**, for either vault. For the bundled vault the install writes it. For the company's own vault the access is also given on the server, as a file, not in the browser. This was Claude's lean on this page, and Q's choice of "access kept as a file in `secrets/`" covers it. **It changes the prototype's form at step 3**, which asks for "Access token for Observatory" in the browser. The exact command is the plan's: step B5 of [[keys-and-sign-in]] names it. The change is proposed for the spec in `docs/proposals/spec-changes-after-phase-2/README.md`, section "After phase 3's decisions".

**Still open, not put to Q:**

- Part 3: whether a later run of the install can add the bundled vault. The install asks at first, as the spec says ("if wanted"). An install written by phase 2 has no vault service, so this decides what its org admin does at step 3.
- What becomes of the vault's first, all-powerful access, once the install has made the vault ready. Option A above names it as part of the decision, and the answer did not say. Step B3 proposes it, for Q's review.
