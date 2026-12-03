---
title: "Which vault versions does Observatory support, and how does the bundled vault unlock at a restart?"
type: question
project: observatory
status: answered
priority: P1
owner: Q
created: 2026-12-02
updated: 2026-12-03
sources:
  - docs/spec/functional-spec.md
  - https://openbao.org/docs/configuration/seal/static/
  - https://openbao.org/docs/concepts/seal/
  - crates/observatory-cli/templates/compose.yaml
  - crates/observatory-cli/src/secrets.rs
  - wiki/questions/recovery-kit-and-the-vault-unlock-key.md
related:
  - "[[keys-and-sign-in-decisions]]"
  - "[[keys-and-sign-in]]"
  - "[[recovery-kit-and-the-vault-unlock-key]]"
  - "[[setup-and-onboarding-decisions]]"
  - "[[who-starts-and-looks-after-the-vault]]"
  - "[[recovery-kit-shown-once]]"
  - "[[licences-of-what-phase-3-adds]]"
  - "[[host-tool-choices]]"
  - "[[observatory-cli]]"
  - "[[spec-q11-secrets-vaults-supported]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[onboarding-flow]]"
tags:
  - vault
  - install
  - security
  - phase-3
---

## Question

Three things, each to be answered so that step B of [[keys-and-sign-in]] can be built:

1. Which versions of OpenBao and of HashiCorp Vault does the first release say it works with, and which does it test?
2. The bundled vault "unlocks itself after a restart, with a key kept on the server" (decision O16). By which mechanism, and where exactly is that key: a file that only root reads, as the database passwords are?
3. What happens at a restart, step by step, and what does a person do when the vault stays locked?

## Why it matters

### What is decided already

- OpenBao and HashiCorp Vault are supported, behind a layer that allows others; the install can add OpenBao ([[spec-q11-secrets-vaults-supported]]).
- The bundled vault unlocks by itself with a key kept on the server. The recovery kit holds a copy of that key, because in this mode the vault's own recovery keys cannot open it ([[recovery-kit-and-the-vault-unlock-key]], answered by Q on 2026-11-28).
- The risk that the key and the vault sit on one server is a decided trade-off, to be stated in the install notes ([[onboarding-flow]], Risks).
- Secrets on the server are files that only root can read, handed to containers as Docker secrets; nothing secret in the settings, the container file or an environment variable (accepted choice 11 of [[install-and-claim-technical-choices]]).

### What the code implies

- The host tool makes each database password as a file in `secrets/`, a folder that only root may open; the file itself belongs to the server's user, 65532, with mode 0400, because that user must read it inside the container. Q has not yet accepted that choice ([[host-tool-choices]], choice 29). The unlock key would be read by the vault's user inside the vault's container, so the same pattern fits, with the vault image's user as the file's owner.
- Only the vault's container needs the unlock key. The server's container must not get it, unless [[recovery-kit-shown-once]] decides that the server shows the copy.
- `observatory install` refuses a rewrite when `install.toml` is there and a password file is missing, so that passwords and data stay together. The unlock key and the vault's volume need the same care: a new key beside an old volume loses every secret.

### The mechanism

The older question page cites OpenBao's "static" seal: the vault reads its unlock key from a file and unseals itself. Two points from that documentation, as that page quotes them: the recovery keys cannot unseal the vault in this mode, and a lost key means the data cannot be recovered, "even from backups".

| Option | What it is | Cost or risk |
| --- | --- | --- |
| A. OpenBao's static seal, the key in a file in `secrets/` | The vault unseals itself at every start | The mechanism that Q's decision was written around. It exists only from a certain OpenBao version on; Claude believes 2.4, from memory, not checked. The bundled vault must be pinned at or after it. HashiCorp Vault has no such seal, by Claude's memory, which matters only for the company's own vault, and that one unlocks by the company's own means |
| B. The usual split keys, and the install unseals the vault at each start with a key it kept | A helper unseals after every restart | Works on older versions. A second moving part that must run before the server is of use, and the key still sits on the server |
| C. A second small vault that unlocks the first ("transit") | No file with the key of the real vault | Two vaults to run, and the second one's key is on the server instead. More parts for the same trust |
| D. The company's cloud key service | No key on the server | Q set it aside as the default in O16. Not for the first release |

### Versions

| Option | Cost or risk |
| --- | --- |
| One pinned OpenBao for the bundled vault, by digest; "works with" states the OpenBao and HashiCorp Vault versions that the tests ran, and nothing more | Honest and small. A company on an older vault is told that it is not tested |
| A range of versions, each tested | A matrix of images in the tests; each HashiCorp Vault version in it raises [[licences-of-what-phase-3-adds]] again |
| "Any version that speaks the key-value API, version 2" | Promises what nobody tested |

Which present versions those are was not checked for this page.

### At a restart

With option A, by Claude's reading of the plan: Docker starts the vault's container; the vault reads the key file and unseals; its health check turns healthy; the server, which starts without waiting for the vault, finds it ready at the next call. If the key file is missing or wrong, the vault stays sealed, the server answers every route that needs a secret with the "locked" code, and `observatory status` says that the vault is locked and names the recovery kit. The way back with the kit is then: put the kit's copy of the key back as the file, and start the vault again. Which command does that, a new one of the host tool or steps in the install guide, is part of this question.

Whether the server should refuse to start, or start and say "locked", is also here. The plan proposes "start and say locked", because the sign-in and the page that explains the lock need the server.

### Claude's recommendation

Option A, with the key file made by the host tool in `secrets/`, readable inside the vault's container only, and never given to the server's container. One pinned OpenBao version for the bundled vault; state as supported exactly what was tested. A command of the host tool that puts a kit's key back, so that the person does not copy a key into a root-only folder by hand. These are Claude's; Q decides.

### What it blocks

B1 (which versions the tests run), B2, B3 (the bundled vault in the install) and B4 (a locked vault).

## Answer

**Answered by Q on 2026-12-03, parts 1 and 2.** The decision page is [[keys-and-sign-in-decisions]], decisions 3 and 8. The status was `open` until 2026-12-03. Was "Not answered." until 2026-12-03.

1. **Versions:** one OpenBao version for the bundled vault, pinned by digest. Only what was tested is called supported. HashiCorp Vault is tested once by hand at the version a person runs, and never in the gate or CI.
2. **Mechanism: option A**, OpenBao's static seal. The key is a file in `secrets/`, readable only inside the vault's container, and never given to the server's container.

Which OpenBao version first has the static seal is not checked: "2.4" above is from memory. Step B1 of [[keys-and-sign-in]] checks it first, and the pinned version must be at or after it. A1 read 2.7.3 as the present version on 2026-12-02.

**Still open, not put to Q:** part 3. Which command puts a kit's copy of the key back (a command of the host tool, as Claude recommended, or steps in the install guide), and whether the server refuses to start with a locked vault or starts and says "locked", as the plan proposes. Step B4 and the install guide of G2 need it.
