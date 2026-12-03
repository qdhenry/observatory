---
title: "Keys and sign-in: Q's decisions of 2026-12-03"
type: decision
project: observatory
status: accepted
decided-date: 2026-12-03
decided-by: Q
supersedes:
created: 2026-12-03
updated: 2026-12-03
sources:
  - wiki/plans/keys-and-sign-in.md
  - wiki/questions/licences-of-what-phase-3-adds.md
  - wiki/questions/server-route-to-the-internet.md
  - wiki/questions/who-starts-and-looks-after-the-vault.md
  - wiki/questions/vault-versions-and-how-the-bundled-vault-unlocks.md
  - wiki/questions/single-sign-on-libraries-and-saml-in-the-first-release.md
  - wiki/questions/single-sign-on-people-accounts-roles-and-sessions.md
  - wiki/questions/sign-in-test-and-turning-single-sign-on-on.md
  - wiki/questions/recovery-kit-shown-once.md
  - "Q's answers of 2026-12-03, given in the session through multiple-choice prompts that named the options and Claude's recommendation"
related:
  - "[[keys-and-sign-in]]"
  - "[[install-and-claim]]"
  - "[[onboarding-flow]]"
  - "[[licences-of-what-phase-3-adds]]"
  - "[[server-route-to-the-internet]]"
  - "[[who-starts-and-looks-after-the-vault]]"
  - "[[vault-versions-and-how-the-bundled-vault-unlocks]]"
  - "[[single-sign-on-libraries-and-saml-in-the-first-release]]"
  - "[[single-sign-on-people-accounts-roles-and-sessions]]"
  - "[[sign-in-test-and-turning-single-sign-on-on]]"
  - "[[recovery-kit-shown-once]]"
  - "[[dependency-licences-and-advisories]]"
  - "[[install-and-claim-decisions]]"
  - "[[emergency-rule-and-reset-decisions]]"
  - "[[ci-paused-on-github]]"
  - "[[phase-2-open-points]]"
  - "[[spec-changes-after-phase-2]]"
  - "[[images-and-start-choices]]"
tags:
  - phase-3
  - licence
  - vault
  - sign-in
  - security
---

## Context

The draft plan of phase 3, [[keys-and-sign-in]], could not be built before Q answered eight questions in its step P0.4. On 2026-12-03 Claude put each question to Q as a multiple-choice prompt. Each prompt named the options from the question page and Claude's recommendation. Q chose the recommendation every time, except where a row below says otherwise. Q also approved the plan, kept CI off when asked again, and deferred step B5 of phase 2.

Where a question page had parts that were not put to Q, this page says so, and the question page keeps those parts open.

## Decision

| # | What Q decided | Question page |
| --- | --- | --- |
| 1 | **The HTTP client stays inside the licence list.** `hyper-rustls` with `rustls`, `ring` and `rustls-native-certs`, which reads the system's certificates. No `webpki-roots` or `webpki-root-certs`, so no CDLA-Permissive-2.0, and no OpenSSL. No vault client crate: the vault adapter calls the vault's few addresses itself. The build change that `ring` needs for the musl targets, a C compiler for musl in the build image, is part of step A2 | [[licences-of-what-phase-3-adds]], [[server-route-to-the-internet]] |
| 2 | **The OpenBao image ships.** Q's acceptance of MPL-2.0 extends to it. It is pinned by its digest, and `THIRD-PARTY-NOTICES.md` and the shipped licence file name it with its version and where its source is | [[licences-of-what-phase-3-adds]] |
| 3 | **HashiCorp Vault never runs in the gate or in CI.** A person runs the vault adapter's tests against it once by hand, and the work item records the result. Talking to it over HTTP was always inside the rules | [[licences-of-what-phase-3-adds]] |
| 4 | **The licence rules cover shipped images.** An image that ships, in the images file, must fit the list or carry a named exception and a notice, as a crate does. A person checks it by hand and records it for each image. Images that only tests run are not covered. This asks for a record of the images that phase 2 already ships: Caddy, PostgreSQL, and the server's base image, `distroless/static`, with Debian's certificate bundle, whose `mozilla/certdata.txt` is under MPL-2.0 | [[licences-of-what-phase-3-adds]] |
| 5 | **OpenID Connect is built on `oauth2` and `jsonwebtoken`.** `oauth2` runs the flow; `jsonwebtoken`, with its feature `rust_crypto` and no C, checks the ID token. The checks of OpenID Connect are written here and reviewed against the OpenID Connect Core specification. The crate `openidconnect` 4.1.0 is not used, because it pins `rsa` 0.9.10, which carries RUSTSEC-2023-0071. No advisory is ignored | [[single-sign-on-libraries-and-saml-in-the-first-release]], [[licences-of-what-phase-3-adds]] |
| 6 | **The route out, and whose certificates the server trusts.** For this phase the server joins a network with a way out, and its one client calls only the hosts saved in setup. The install guide says plainly that the program keeps that limit, not the network. The container file is laid out so that a proxy can be added later. The server trusts the public authorities that its image carries, and a file of the company's own authorities that `observatory install` takes, as it takes the company's certificate today. Each new outside call is a line of the install's notice | [[server-route-to-the-internet]] |
| 7 | **The host tool starts the bundled vault and makes it ready (option A).** `observatory install` starts it, makes it ready once, turns on the one store that Observatory uses, and gives Observatory narrow access, kept as a file in `secrets/`. Upgrades and backups are the company's, with a page of the install guide. For the company's own vault, the access is also given on the server, as a file. This changes the prototype's form at step 3, which asks for the access in the browser. The plan chooses the exact command | [[who-starts-and-looks-after-the-vault]] |
| 8 | **The bundled vault unlocks with OpenBao's static seal.** Its key is a file in `secrets/` that only the vault's container can read. The server's container never gets it. One OpenBao version is pinned, and only what was tested is called supported. Which OpenBao version first has the static seal is not checked yet: step B1 checks it first | [[vault-versions-and-how-the-bundled-vault-unlocks]] |
| 9 | **OpenID Connect only in the first release.** SAML becomes its own later step, after a trial of its libraries. This changes a line of the spec that is marked Decided; the change is proposed in `docs/proposals/spec-changes-after-phase-2/README.md`, section "After phase 3's decisions" | [[single-sign-on-libraries-and-saml-in-the-first-release]] |
| 10 | **A session hangs from the person (option B).** How the person signed in is a column of the session. `session`, its rules, its trigger, `session::start`, `end_all_of`, the reset and their tests change in one migration. This is settled before any migration of the phase is written, and the plan's contract step, A3, says so first | [[single-sign-on-people-accounts-roles-and-sessions]] |
| 11 | **How a person from single sign-on is matched.** At the first sign-in, by email, and only when the provider marks the email as verified. From then on, by the provider's own id for the person: the issuer and the subject. Only a person who already exists may sign in: imported, or added by an org admin. No role ever comes from the provider's groups; a person in Observatory grants roles | [[single-sign-on-people-accounts-roles-and-sessions]] |
| 12 | **The way back when single sign-on is broken and the kit is lost (option C).** A separate command on the server, `observatory single-sign-on off`, turns the setting off and is a flagged audit event. `observatory reset-admin` does not change the setting | [[sign-in-test-and-turning-single-sign-on-on]] |
| 13 | **What "shown once" means for the recovery kit (option A).** Until the person ticks "I have saved it", opening step 3 again makes a new kit and ends the one before. Each new kit is an audit event. The page says that a reload makes the earlier kit useless | [[recovery-kit-shown-once]] |
| 14 | **The plan of phase 3 is approved**, brought in line with decisions 1 to 13 and 16. Its status is `approved` from 2026-12-03; it was `draft` until then | [[keys-and-sign-in]] |
| 15 | **CI stays off.** Q was asked again whether to turn CI on, and chose to keep it off | [[ci-paused-on-github]] |
| 16 | **Step B5 of phase 2 is deferred.** Q said to skip the install on a real Linux server with a public hostname for now. It is deferred, not done: its box stays unticked. Until it is done, what phase 3 meant to prove on that server is proven on a local install only | [[install-and-claim]], [[phase-2-open-points]] |

The same day, the draft plans of phases 4 and 5, [[interviews]] and [[checklist-records-and-sample-unit]], were merged into `main`. That is not a decision of this page: their status stays `draft`, and the log records it.

### Parts of the question pages that were not put to Q

| Question page | Part left open | What it still blocks |
| --- | --- | --- |
| [[who-starts-and-looks-after-the-vault]] | 3: whether a later run of the install can add the bundled vault. Also: what becomes of the vault's first, all-powerful access after the install has made it ready | B3's way to add the vault later; B3 proposes what becomes of the first access, for Q's review |
| [[vault-versions-and-how-the-bundled-vault-unlocks]] | 3: the command that puts a kit's copy of the key back, and whether the server refuses to start or starts and says "locked" | B4, with the plan's P0.6, and the install guide in G2 |
| [[single-sign-on-people-accounts-roles-and-sessions]] | 5: whether an org admin can end a person's sessions at once. 6: what happens when the org admin's work email at the provider is not the email they typed at step 2 | D4 (part 6) and E5 (part 5) |
| [[sign-in-test-and-turning-single-sign-on-on]] | 1: what the sign-in test must prove. 2: who turns the setting on, and whether an org admin who is signed in may also turn it off | D4 and D6 |
| [[recovery-kit-shown-once]] | 2: the kit's form. 3: who prints the copy of the unlock key. 4: what a reset does to the codes now; decision 2 of [[emergency-rule-and-reset-decisions]] holds until then. And whether an org admin can make a new kit after setup | B6 (part 3) and B7 (parts 2 and 3) |

## Options considered

Each row names the options that the prompt gave Q, from the question page. The first option listed is the one chosen.

| # | Chosen | Not chosen |
| --- | --- | --- |
| 1 | `hyper-rustls`, `rustls`, `ring`, `rustls-native-certs`; no vault client crate | Allow CDLA-Permissive-2.0 for `webpki-roots` and `webpki-root-certs`, which `reqwest`, `rustls-platform-verifier`, `vaultrs` and the defaults of `ureq` and `oauth2` bring; a native-tls route, which links OpenSSL; `vaultrs` as the vault client |
| 2 | Ship the OpenBao image, pinned, with a notice | Do not ship it: the install downloads it from its publisher by digest, so an install without the network cannot add the vault |
| 3 | By hand, once, outside the gate, recorded in the work item | Run its image in the gate; never run it and test OpenBao only |
| 4 | The rules cover shipped images, each named with its licence and source | Leave images outside the rules, as before |
| 5 | `oauth2` and `jsonwebtoken`, the OpenID Connect checks written here | `openidconnect`, which needs an `ignore` line for RUSTSEC-2023-0071; every part written here on the HTTP client and the signature crates in `Cargo.lock` |
| 6 | A network with a way out, the limit kept by the server's client, the container file ready for a proxy; the public authorities and a file of the company's own | A proxy container that lets named hosts through, now; the public authorities only; an authority uploaded by an org admin in setup |
| 7 | A: the host tool starts the vault and makes it ready; access as a file in `secrets/` | B: Observatory manages the vault for good; C: Observatory only talks to one. For the access: a small volume the server may write; in the database, sealed; a short-lived access made from a role |
| 8 | A: the static seal, the key in `secrets/`; one pinned version | B: split keys, unsealed by a helper at each start; C: a second vault that unlocks the first; D: the company's cloud key service. For versions: a tested range; "any version that speaks the key-value API" |
| 9 | B: OpenID Connect only, SAML later | A: both, as the spec says; C: SAML through a second program beside the server |
| 10 | B: the session on the person | A: an `account` row of a kind for every way in; C: a table of identities, and a session that points at an account or an identity |
| 11 | By verified email at first, then by issuer and subject; only an existing person; no role from the provider | By the provider's id alone; by email at every sign-in; anyone the provider lets in becomes a person; roles from the provider's groups |
| 12 | C: `observatory single-sign-on off`, a flagged event | A: `observatory reset-admin` also turns the setting off; B: `observatory reset-admin` hands out a new kit; D: no way back but the kit |
| 13 | A: once per kit, a new kit until the tick | B: once, strictly, then a deliberate "Make a new recovery kit"; C: the server keeps the kit sealed until the tick |
| 14 | Approve the plan | The other options of the prompt are not on record here |
| 15 | Keep CI off | Turn CI on again ([[ci-paused-on-github]] has the commands) |
| 16 | Skip B5 for now | The other options are not on record here |

## Consequences

- [[keys-and-sign-in]] is approved and changed: A2 has the client, the build change and the file of the company's authorities; A3 starts with the session on the person, migration 7; a new step A6 records the images that phase 2 ships; B1 to B7 follow decisions 7, 8 and 13; group D has no SAML, which moves to a section "Later" with its estimate; a new step D7 builds `observatory single-sign-on off`. The plan's "Risks and open questions" marks each answered question and ranks the open ones again.
- `CLAUDE.md` gains four rules: the licence rules cover shipped images; no `webpki-roots`; OpenID Connect without the `openidconnect` crate; and from phase 3 on, a session hangs from a person.
- [[dependency-licences-and-advisories]] notes that the rules now cover shipped images, and that phase 2's images need their record.
- The spec loses SAML from the first release, as a proposal for the live spec: `docs/proposals/spec-changes-after-phase-2/README.md`, section "After phase 3's decisions". The same section proposes the other differences that these decisions make to the spec and the prototype.
- The rule for images makes phase 2's shipped images need a record now. Their base files were never read ([[images-and-start-choices]], choice 12). If one holds a licence outside the list, only Q can name an exception for it, or the image must change. Step A6 finds out.
- Decision 8 means the server's container never holds the vault's unlock key. So the server cannot put the key's copy into the kit by itself, and part 3 of [[recovery-kit-shown-once]] is narrower than its page shows. Q still decides it.
- Decision 16: what the plan wanted from B5's server (B3's restart of a real machine with the bundled vault; D2's and F4's real hostname with a trusted certificate) is proven on a local install only until B5 is done. [[install-and-claim]] and [[phase-2-open-points]] record B5 as deferred.

## Added on 2026-12-03, after the page was written

- **The phase 2 rows that phase 3 builds on** ([[phase-2-choices-that-phase-3-builds-on]]): Q accepted, as written, the rows that page names on its seven first pages. Offered: accept those rows; accept all sixteen pages; review the seven pages first; build and review later. Every other row of phase 2 stays `proposed`.
