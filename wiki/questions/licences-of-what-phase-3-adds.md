---
title: "What do the licence rules allow for each crate and image that phase 3 would add?"
type: question
project: observatory
status: open
priority: P1
owner: Q
created: 2026-12-02
updated: 2026-12-02
sources:
  - CLAUDE.md
  - deny.toml
  - deploy/about.toml
  - Cargo.toml
  - Cargo.lock
  - wiki/decisions/dependency-licences-and-advisories.md
  - wiki/decisions/install-and-claim-decisions.md
  - ~/.cargo/registry (the `license` line of each crate named as "read" below)
related:
  - "[[keys-and-sign-in]]"
  - "[[dependency-licences-and-advisories]]"
  - "[[install-and-claim-decisions]]"
  - "[[licence-check-in-the-gate]]"
  - "[[licence-texts-in-what-we-ship]]"
  - "[[deploy]]"
  - "[[back-end-gate]]"
  - "[[server-route-to-the-internet]]"
  - "[[single-sign-on-libraries-and-saml-in-the-first-release]]"
  - "[[vault-versions-and-how-the-bundled-vault-unlocks]]"
  - "[[who-starts-and-looks-after-the-vault]]"
  - "[[macos-app-link-scheme-app-id-and-session-hand-over]]"
  - "[[directory-import-source-and-scope]]"
  - "[[images-and-start-choices]]"
  - "[[model-provider-keys-the-live-test-and-what-leaves-the-server]]"
  - "[[phase-2-choices-that-phase-3-builds-on]]"
tags:
  - licence
  - dependencies
  - vault
  - phase-3
---

## Question

Phase 3 ([[keys-and-sign-in]]) needs new crates and at least one new image. For each: is it inside the licence rules as they stand, does it need Q's exception line, or is it outside the list, which only Q may widen? And three things that the rules do not say yet: may Observatory ship the OpenBao image, may a test run the HashiCorp Vault image, and do the rules cover images at all?

## Why it matters

### The rules as they stand

From `CLAUDE.md`, `deny.toml` and Q's decisions ([[dependency-licences-and-advisories]], [[install-and-claim-decisions]]):

- A crate may be under MIT, Apache-2.0, BSD, ISC, Unicode or zlib.
- MPL-2.0 is allowed one crate at a time: one exception line in `deny.toml` with the crate's exact version, a line in `THIRD-PARTY-NOTICES.md` that names the crate and where its source is, and a table in `deploy/about.toml` when a shipped program compiles it. Q accepted MPL-2.0 on that condition.
- The SIL Open Font License is allowed for font files only.
- Nobody but Q adds a licence. An advisory is not ignored without a reason and Q's agreement.
- The gate checks crates. It does not check images or fonts.

### What the rules already imply

| Thing | What the rules imply | Standing |
| --- | --- | --- |
| **Talking to HashiCorp Vault** over its HTTP API | Nothing. A program that calls a service takes none of the service's code, so no licence of the list is touched. The spec decided that HashiCorp Vault is supported (Q11) | Inside the rules. No decision needed |
| **Shipping HashiCorp Vault** in the images file | Not allowed. Its licence, the Business Source License, is not in the list and is not an open-source licence. Stated from memory: HashiCorp changed from MPL-2.0 to the Business Source License in 2023; not checked on 2026-12-02 | The plan never ships it. The company brings its own |
| **Running HashiCorp Vault in a test** | The rules do not say. A test that starts its image makes each developer's machine, and CI, download and run it. That is use, not shipping. Whether the Business Source License's terms allow this use for Observatory is a reading of that licence that Claude has not made and should not make for Q | **Q decides** |
| **Talking to OpenBao** | Nothing, as for HashiCorp Vault | Inside the rules |
| **Shipping the OpenBao image** in the images file | OpenBao is under MPL-2.0 (the spec calls it "the open-source vault"; the licence is stated from memory and not checked). Q's acceptance of MPL-2.0 was given for crates, with a notice that says where the source is. An image is not a crate, and the gate does not see it. The reason behind Q's condition, that whoever receives the build is told where to get that code's source, applies to an image in the same way | **Q decides** whether the acceptance extends to this image, with the same notice |
| **A client crate for the vault** | Any crate under a licence of the list is inside the rules. The plan can also use no client crate (see below) | Inside the rules once A1 has read the licences |

The images file that `deploy/build.sh` writes already holds the Caddy and PostgreSQL images. The licence file says in its first lines that it does not cover the base image's files ([[images-and-start-choices]], choice 12). The wiki holds no decision by Q on the licences of those two images. So "do the rules cover images" is open for what phase 2 ships too.

### Candidate crates

"Read" means the `license` line was read from the crate's own `Cargo.toml` in this machine's cargo registry on 2026-12-02. "From memory" means it was not checked. Step A1 of the plan checks every row with `cargo-deny`, with the features in use, and records each crate that a candidate brings.

| Need | Candidate | Licence | In the list? |
| --- | --- | --- | --- |
| HTTP client | `reqwest` 0.13.5 | MIT OR Apache-2.0 (read) | Yes |
| HTTP client | `hyper-rustls` 0.27.10 on `hyper`, which `axum` brings already | Apache-2.0 OR ISC OR MIT (read) | Yes |
| HTTP client | `ureq` 3.5.2, which blocks its thread | MIT OR Apache-2.0 (read) | Yes |
| TLS | `rustls` 0.23.46 | Apache-2.0 OR ISC OR MIT (read) | Yes |
| TLS | `rustls-webpki` 0.103.17 | ISC (read) | Yes |
| TLS, the arithmetic | `ring` 0.17.14, already in `Cargo.lock` for the tests | Apache-2.0 AND ISC (read) | Yes |
| TLS, the arithmetic | `aws-lc-rs` 1.19.0 with `aws-lc-sys` 0.47.0 | ISC AND (Apache-2.0 OR ISC), and for `aws-lc-sys` a longer expression whose every part can be met by Apache-2.0, ISC, MIT or BSD-3-Clause (read; one part reads "Apache-2.0 OR ISC OR MIT-0") | By the expression as read, yes. But a comment in `Cargo.toml` says that `rcgen`'s default, `aws_lc_rs`, "would bring a licence outside the list", which was true of the version read then. The two readings differ, so A1 settles it with `cargo-deny`. It is also C code that the static build would have to compile |
| Trusted certificates | `webpki-roots` 1.0.12, a list built into the program | CDLA-Permissive-2.0 (read) | **No.** The plan of phase 2 noted the same at step A4 |
| Trusted certificates | `rustls-native-certs` 0.8.5, which reads the certificates of the system | Apache-2.0 OR ISC OR MIT (read) | Yes |
| Trusted certificates | `rustls-platform-verifier` 0.7.1 | MIT OR Apache-2.0 (read) | Yes |
| OpenID Connect | `openidconnect` | MIT (from memory) | To check |
| OpenID Connect | `oauth2` | MIT OR Apache-2.0 (from memory) | To check |
| Signed tokens | `jsonwebtoken` | MIT (from memory) | To check |
| RSA signatures | `rsa` 0.10.0, already in `Cargo.lock` | MIT OR Apache-2.0 (read) | Yes. Earlier versions carried an open security advisory; whether 0.10.0 does is for the advisories check of A1 |
| SAML | `samael` | MIT (from memory). Its signature check uses the C libraries `xmlsec1` and `libxml2` through a feature | To check, and see [[single-sign-on-libraries-and-saml-in-the-first-release]] |
| XML | `quick-xml` 0.42.0 | MIT (read) | Yes |
| Vault client | `vaultrs` | MIT (from memory) | To check |
| Directory | `ldap3` | MIT OR Apache-2.0 (from memory) | To check, and only if [[directory-import-source-and-scope]] chooses LDAP |
| Keychain on macOS | `security-framework` | MIT OR Apache-2.0 (from memory) | To check, and only if [[macos-app-link-scheme-app-id-and-session-hand-over]] needs it |

Images that would ship or that a test would run:

| Image | Use | Licence | Needs |
| --- | --- | --- | --- |
| OpenBao | Ships in the images file, when the install adds the vault | MPL-2.0 (from memory) for OpenBao itself; its base image's files have their own | Q's word, and a notice |
| HashiCorp Vault | A test only, if at all | Business Source License (from memory) | Q's word |
| A test sign-in provider, such as Dex or Keycloak | A test only | Apache-2.0 for both (from memory) | To check in A1 |
| Chromium, PostgreSQL, Caddy | As today | — | Nothing new |

### Options for what is Q's

| Decision | Option | Cost or risk |
| --- | --- | --- |
| The OpenBao image | Ship it, with a notice that names it, its version and where its source is, in `THIRD-PARTY-NOTICES.md` and the licence file | Keeps Q's condition for MPL-2.0. The notice must be kept current with the pinned digest |
| | Do not ship it: the install downloads it, by digest, from its publisher | Nothing under MPL-2.0 is in what Observatory hands out. An install without the network cannot add the vault |
| HashiCorp Vault in tests | Run its image in the gate | Every gate run downloads and runs it. Q must be content with its licence for that use |
| | Run it in a check outside the gate, by hand | The gate stays inside the list. Support is proven when someone runs the check |
| | Never run it; test OpenBao only | "Works with HashiCorp Vault" rests on the two speaking the same API, which they did when OpenBao forked and may not for ever |
| The vault client | No client crate: the adapter calls the handful of addresses it needs through the plan's one HTTP client | More code here, under the strict lint gate. No new dependency tree |
| | `vaultrs` | Less code. Brings its own HTTP client choice and its own tree, to be read in A1 |
| Images and the rules | Extend the rule to images: each shipped image is named in the notices with its licence and source | One more list to keep, by hand: the gate cannot check it |
| | Leave images outside the rules | As today |

### Claude's recommendation

These are Claude's, for Q to accept or change:

1. Extend Q's MPL-2.0 condition to the OpenBao image as it stands: ship it, pinned, with a notice. The reason behind the condition is met in the same way as for a crate.
2. Keep HashiCorp Vault out of the gate, and prove it with a check that a person runs, recorded in the work item. This asks nothing of Q about the Business Source License beyond "a developer may run it once".
3. No vault client crate. The adapter needs few addresses, and the plan needs an HTTP client in any case.
4. For TLS: `rustls` with `ring`, and the system's certificates through `rustls-native-certs`, so that `webpki-roots` does not come in and the build compiles no C code for `aws-lc-sys`. `ring` is in `Cargo.lock` already. The server's image is `gcr.io/distroless/static-debian13`, which carries a certificate bundle by Claude's memory of that image; A1 checks it.
5. Name each shipped image in the notices.

### What it blocks

Step A1's result goes to Q. A2 (the HTTP client) cannot be merged before Q has seen it. B2 waits for the word on HashiCorp Vault in tests, and B3 for the word on shipping the OpenBao image. Every step that makes an outgoing call rests on A2.

## Answer

Not answered.
