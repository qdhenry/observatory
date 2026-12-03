---
title: "What do the licence rules allow for each crate and image that phase 3 would add?"
type: question
project: observatory
status: answered
priority: P1
owner: Q
created: 2026-12-02
updated: 2026-12-03
sources:
  - CLAUDE.md
  - deny.toml
  - deploy/about.toml
  - Cargo.toml
  - Cargo.lock
  - wiki/decisions/dependency-licences-and-advisories.md
  - wiki/decisions/install-and-claim-decisions.md
  - ~/.cargo/registry (the `license` line of each crate named as "read" below)
  - "Step A1's trial, 2026-12-02: cargo-deny 0.22.2 (`check licenses`, `check advisories`, `list`) and cargo-about 0.9.3 on a throwaway crate, reverted; musl builds in rust:1.99.1-slim-trixie@sha256:f6c4a35d21dbb3c89d7a8d056c193e94fc09037f2b58dd858b09c39a47dd02d7"
  - openbao/openbao@sha256:ba4b133eb9586630024e71a617e66f37f29cc3534cdd46a6233e098ceded8dc9 (2.7.3; labels and /licenses/mozilla.txt)
  - hashicorp/vault@sha256:dfa48c2fa2b0099ccb47681ec5c4804bf5aec9d6879ecfee07ad4b92a5427ad6 (2.2.2; /usr/share/doc/vault/LICENSE.txt)
  - ghcr.io/dexidp/dex@sha256:65b72ca0f4b0bf6d4ada84ec21da8851782563404ac7b8f926923d27ceced9ab (v2.46.1; labels)
  - quay.io/keycloak/keycloak@sha256:7e66a96e4739239070aeaf72e4c5decf0f7f682cfc725b9f7ea2b336eaba38b3 (26.8.2; labels and /opt/keycloak/LICENSE.txt)
  - gcr.io/distroless/static-debian13:nonroot@sha256:8ce6dd87e9823c5b48dcfb2c8604714ccb351ce59607327bcc4957448da279b5 (the server's base; its ca-certificates files)
  - https://github.com/openbao/openbao, https://github.com/hashicorp/vault, https://github.com/dexidp/dex, https://github.com/keycloak/keycloak (each repository's LICENSE, through the GitHub API)
related:
  - "[[keys-and-sign-in-decisions]]"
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
  - "[[checklist-records-and-sample-unit]]"
  - "[[mail-server-transports-settings-and-what-is-sent]]"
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
| **Shipping HashiCorp Vault** in the images file | Not allowed. Its licence, the Business Source License, is not in the list and is not an open-source licence. Read on 2026-12-02 in the image of version 2.2.2 (`/usr/share/doc/vault/LICENSE.txt`): Business Source License 1.1, licensor International Business Machines Corporation (IBM), "Licensed Work: Vault Version 1.15.0 or later", change date four years after each version's publication, change licence MPL 2.0. Was: "Stated from memory: HashiCorp changed from MPL-2.0 to the Business Source License in 2023; not checked on 2026-12-02" | The plan never ships it. The company brings its own |
| **Running HashiCorp Vault in a test** | The rules do not say. A test that starts its image makes each developer's machine, and CI, download and run it. That is use, not shipping. Whether the Business Source License's terms allow this use for Observatory is a reading of that licence that Claude has not made and should not make for Q | **Q decides** |
| **Talking to OpenBao** | Nothing, as for HashiCorp Vault | Inside the rules |
| **Shipping the OpenBao image** in the images file | OpenBao is under MPL-2.0: read on 2026-12-02 in the image of version 2.7.3 (label `org.opencontainers.image.licenses=MPL-2.0`, and `/licenses/mozilla.txt`, the MPL 2.0 text) and in its repository's LICENSE (was: "the spec calls it 'the open-source vault'; the licence is stated from memory and not checked"). Q's acceptance of MPL-2.0 was given for crates, with a notice that says where the source is. An image is not a crate, and the gate does not see it. The reason behind Q's condition, that whoever receives the build is told where to get that code's source, applies to an image in the same way | **Q decides** whether the acceptance extends to this image, with the same notice |
| **A client crate for the vault** | Any crate under a licence of the list is inside the rules. The plan can also use no client crate (see below) | Inside the rules once A1 has read the licences |

The images file that `deploy/build.sh` writes already holds the Caddy and PostgreSQL images. The licence file says in its first lines that it does not cover the base image's files ([[images-and-start-choices]], choice 12). The wiki holds no decision by Q on the licences of those two images. So "do the rules cover images" is open for what phase 2 ships too.

### Candidate crates

"Read" means the `license` line was read from the crate's own `Cargo.toml` in this machine's cargo registry on 2026-12-02. "From memory" means it was not checked. Step A1 of the plan checks every row with `cargo-deny`, with the features in use, and records each crate that a candidate brings. Done on 2026-12-02: each cell that said "from memory" or "to check" now says what cargo-deny read, with the old cell kept as "was …". The column "In the list?" judges the crate's own licence; what each candidate brings, and the verdict with it, is in the findings under "Answer".

| Need | Candidate | Licence | In the list? |
| --- | --- | --- | --- |
| HTTP client | `reqwest` 0.13.5 | MIT OR Apache-2.0 (read) | Yes for itself. A1, 2026-12-02: each of its rustls features brings `rustls-platform-verifier` and through it `webpki-root-certs` (CDLA-Permissive-2.0), which the licence check rejects |
| HTTP client | `hyper-rustls` 0.27.10 on `hyper`, which `axum` brings already | Apache-2.0 OR ISC OR MIT (read) | Yes |
| HTTP client | `ureq` 3.5.2, which blocks its thread | MIT OR Apache-2.0 (read) | Yes for itself. A1, 2026-12-02: its default brings `webpki-roots` and its feature `platform-verifier` brings `webpki-root-certs`, both rejected; with `rustls-no-provider` and `json` only, beside `rustls-native-certs`, the licence check passes |
| TLS | `rustls` 0.23.46 | Apache-2.0 OR ISC OR MIT (read) | Yes |
| TLS | `rustls-webpki` 0.103.17 | ISC (read) | Yes |
| TLS, the arithmetic | `ring` 0.17.14, already in `Cargo.lock` for the tests | Apache-2.0 AND ISC (read) | Yes |
| TLS, the arithmetic | `aws-lc-rs` 1.19.0 with `aws-lc-sys` 0.47.0 | ISC AND (Apache-2.0 OR ISC), and for `aws-lc-sys` a longer expression whose every part can be met by Apache-2.0, ISC, MIT or BSD-3-Clause (read; one part reads "Apache-2.0 OR ISC OR MIT-0") | Yes: settled by A1 on 2026-12-02. `cargo-deny check licenses` and `cargo about` both pass `aws-lc-rs` 1.19.0 and `aws-lc-sys` 0.47.0. The comment in `Cargo.toml` on `rcgen` describes an older `aws-lc-sys`. It is C code: it does not build for either musl target in the pinned Rust image, which has no C compiler for musl. Was: "By the expression as read, yes. But a comment in `Cargo.toml` says … A1 settles it with `cargo-deny`" |
| Trusted certificates | `webpki-roots` 1.0.12, a list built into the program | CDLA-Permissive-2.0 (read) | **No.** The plan of phase 2 noted the same at step A4 |
| Trusted certificates | `rustls-native-certs` 0.8.5, which reads the certificates of the system | Apache-2.0 OR ISC OR MIT (read) | Yes |
| Trusted certificates | `rustls-platform-verifier` 0.7.1 | MIT OR Apache-2.0 (read) | Yes for itself. A1, 2026-12-02: on `wasm32` targets it depends on `webpki-root-certs` (CDLA-Permissive-2.0). Linux and macOS never compile that crate, but cargo-deny checks every target, and `scripts/check_licences.py` refuses a `targets` key in `deny.toml`, so the licence check rejects it |
| OpenID Connect | `openidconnect` 4.1.0 | MIT (cargo-deny, 2026-12-02; was "MIT (from memory)") | Yes, but it pins `rsa` 0.9, which carries advisory RUSTSEC-2023-0071 (was "To check") |
| OpenID Connect | `oauth2` 5.0.0 | MIT OR Apache-2.0 (cargo-deny, 2026-12-02; was "MIT OR Apache-2.0 (from memory)") | Yes (was "To check") |
| Signed tokens | `jsonwebtoken` 12.0.0 | MIT (cargo-deny, 2026-12-02; was "MIT (from memory)") | Yes (was "To check") |
| RSA signatures | `rsa` 0.10.0, already in `Cargo.lock` | MIT OR Apache-2.0 (read) | Yes. Earlier versions carried an open security advisory; whether 0.10.0 does is for the advisories check of A1. A1, 2026-12-02: 0.10.0 has none; 0.9.10, which `openidconnect` brings, has RUSTSEC-2023-0071 |
| SAML | `samael` 0.0.22 | MIT (cargo-deny, 2026-12-02; was "MIT (from memory)"). Its signature check uses the C libraries `xmlsec1` and `libxml2` through the feature `xmlsec`; it also depends on `openssl` with or without that feature | Yes for every crate it brings (was "To check"). It does not build for musl here ("Could not find libxml2"), and see [[single-sign-on-libraries-and-saml-in-the-first-release]] |
| XML | `quick-xml` 0.42.0 | MIT (read) | Yes |
| Vault client | `vaultrs` 0.8.0 | MIT (cargo-deny, 2026-12-02; was "MIT (from memory)") | Yes for itself; no with any rustls feature, which brings `reqwest` 0.13 and through it `webpki-root-certs` (was "To check") |
| Directory | `ldap3` 0.12.1 | MIT OR Apache-2.0 (cargo-deny, 2026-12-02, from the old form "MIT/Apache-2.0"; was "MIT OR Apache-2.0 (from memory)") | Yes (was "To check"), and only if [[directory-import-source-and-scope]] chooses LDAP |
| Keychain on macOS | `security-framework` 3.7.0 | MIT OR Apache-2.0 (cargo-deny, 2026-12-02; was "MIT OR Apache-2.0 (from memory)") | Yes (was "To check"), and only if [[macos-app-link-scheme-app-id-and-session-hand-over]] needs it |

Images that would ship or that a test would run:

| Image | Use | Licence | Needs |
| --- | --- | --- | --- |
| OpenBao | Ships in the images file, when the install adds the vault | MPL-2.0 for OpenBao itself: read on 2026-12-02 in 2.7.3 (label and `/licenses/mozilla.txt`) and in the repository's LICENSE (was "MPL-2.0 (from memory)"); its base image's files have their own, not read | Q's word, and a notice |
| HashiCorp Vault | A test only, if at all | Business Source License 1.1, licensor IBM: read on 2026-12-02 in 2.2.2 (`/usr/share/doc/vault/LICENSE.txt`); the image has no licence label, and GitHub reports the repository's LICENSE as "NOASSERTION" (was "Business Source License (from memory)") | Q's word |
| A test sign-in provider, such as Dex or Keycloak | A test only | Apache-2.0 for both: Dex v2.46.1 by its label and its repository's LICENSE (the image holds no licence file); Keycloak 26.8.2 by its label and `/opt/keycloak/LICENSE.txt`. Read on 2026-12-02 (was "Apache-2.0 for both (from memory)") | Inside the list (was "To check in A1"). Whether the rules cover a test image at all is Q's |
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
4. For TLS: `rustls` with `ring`, and the system's certificates through `rustls-native-certs`, so that `webpki-roots` does not come in and the build compiles no C code for `aws-lc-sys`. `ring` is in `Cargo.lock` already. The server's image is `gcr.io/distroless/static-debian13`, which carries a certificate bundle by Claude's memory of that image; A1 checks it. A1, 2026-12-02: it does, `/etc/ssl/certs/ca-certificates.crt` from Debian's `ca-certificates` 20250419+deb13u1, whose copyright file puts `mozilla/certdata.txt` under MPL-2.0 and `debian/*` under GPL-2+. A1 also found that `ring` does not build for either musl target in the pinned Rust image, which has no C compiler for musl, so this choice needs a change to `deploy/Dockerfile` (see the findings under "Answer").
5. Name each shipped image in the notices.

### What it blocks

Step A1's result goes to Q. A2 (the HTTP client) cannot be merged before Q has seen it. B2 waits for the word on HashiCorp Vault in tests, and B3 for the word on shipping the OpenBao image. Every step that makes an outgoing call rests on A2.

## Answer

**Answered by Q on 2026-12-03.** The decision page is [[keys-and-sign-in-decisions]], decisions 1 to 5. Q chose Claude's recommendation each time. The status was `open` until 2026-12-03.

| Point | Q's answer |
| --- | --- |
| HTTP client and certificates | `hyper-rustls` with `rustls`, `ring` and `rustls-native-certs`. No `webpki-roots`, no `webpki-root-certs`, no CDLA-Permissive-2.0, no OpenSSL. The C compiler for musl that `ring` needs goes into the build image in step A2 (decision 1) |
| The vault client | No client crate: the adapter calls the vault's few addresses itself (decision 1) |
| The OpenBao image | Q's acceptance of MPL-2.0 extends to it. It ships pinned by digest, named with its version and where its source is in `THIRD-PARTY-NOTICES.md` and the shipped licence file (decision 2) |
| The HashiCorp Vault image | Never in the gate or CI. A person runs the adapter's tests against it once by hand, recorded in the work item (decision 3) |
| Images and the rules | The rules cover shipped images, those in the images file: each fits the list or carries a named exception and a notice, checked by hand and recorded per image. Images that only tests run, such as Dex or Keycloak, are not covered. The images that phase 2 already ships need that record: step A6 of [[keys-and-sign-in]] (decision 4) |
| `openidconnect` and RUSTSEC-2023-0071 | Not used. OpenID Connect is built on `oauth2` and `jsonwebtoken` with `rust_crypto`, its checks written here. No advisory is ignored (decision 5) |
| `samael` and its C libraries | Not needed in the first release: SAML moves to a later step ([[single-sign-on-libraries-and-saml-in-the-first-release]], decision 9) |

Was, until 2026-12-03: "Not answered. The question is Q's." What follows is what step A1 of [[keys-and-sign-in]] found on 2026-12-02. It decides nothing.

### What needs Q's word

1. **`webpki-roots` 1.0.12 and `webpki-root-certs` 1.0.12, both CDLA-Permissive-2.0.** Outside the list. They come in with `webpki-roots` itself, with `reqwest` 0.13.5 under any of its rustls features, with `rustls-platform-verifier` 0.7.1, with `ureq` 3.5.2 under its default or its `platform-verifier` feature, with `vaultrs` 0.8.0 under any rustls feature, and with the default features of `oauth2` 5.0.0 and `openidconnect` 4.1.0. Routes that stay inside the list without Q: `hyper-rustls` with `rustls`, `ring` and `rustls-native-certs`; `ureq` with `rustls-no-provider` only; or any native-tls route, which brings OpenSSL.
2. **`openidconnect` 4.1.0.** Its licence passes. It requires `rsa` `^0.9.2`, and `rsa` 0.9.10 carries RUSTSEC-2023-0071 (the Marvin attack, a timing leak of a private key). The fix is in `rsa` 0.10, which `openidconnect` 4.1.0 cannot use, so the advisories check fails. Passing it needs an `ignore` line, which needs Q's agreement, or another route for OpenID Connect.
3. **The OpenBao image, 2.7.3: MPL-2.0.** Q's acceptance of MPL-2.0 is for crates, one exception line each. Whether it covers an image is Q's.
4. **The HashiCorp Vault image, 2.2.2: Business Source License 1.1, licensor IBM.** Outside the list. Whether a test may run it is Q's.
5. **Images in general.** Dex v2.46.1 and Keycloak 26.8.2 are Apache-2.0, inside the list, if the rules cover test images at all. The server image that phase 2 already ships holds a certificate bundle made from Mozilla's data under MPL-2.0. Whether the rules cover images is still Q's.
6. **`samael` 0.0.22.** Every crate it brings passes, but it needs the C libraries `libxml2` and `xmlsec1`, and OpenSSL through `openssl` and `openssl-sys`, even without its feature `xmlsec`. The gate does not see C libraries. This belongs with [[single-sign-on-libraries-and-saml-in-the-first-release]].

Not Q's, but found on the way:

- **`main` fails the advisories check today**, without any candidate. `Cargo.lock` holds `sha2` 0.11.2 and `pin-project-lite` 0.2.18, and both have been yanked from crates.io. `cargo update -p sha2@0.11.2 -p pin-project-lite` moves them to 0.11.3 and 0.2.19 (a dry run in a copy of `main`). A1 changes no lock, so this is not fixed here. It is a lock change for the next commit that may touch `Cargo.lock`, followed by the gate.
- **`ring` and `aws-lc-sys` do not build for either musl target in `deploy/Dockerfile` as it stands.** Both compile C, and the pinned Rust image has no C compiler for musl ("failed to find tool `aarch64-linux-musl-gcc`"). So step A2 needs a change to the build, whichever TLS arithmetic is chosen. With `clang` and `llvm` added in a throwaway container, both built for `aarch64` (this Mac's processor). Neither built for `x86_64`, for want of that processor's C headers.

### What was found, one row per candidate and image

The licence is the crate's `license` line, as cargo-deny 0.22.2 read it. "New crates" counts the crates that the candidate's tree brings and that `main`'s `Cargo.lock` does not hold. The trial put every candidate in one crate, so features unify. `jobserver` (from `aws-lc-sys`) and `libm` show under candidates that would not bring them alone. Builds are `cargo build --locked --release --target <musl target> -p <candidate>` in the pinned Rust image of `deploy/Dockerfile` (`rust:1.99.1-slim-trixie@sha256:f6c4a35d…`), with `rust-lld` as the linker, as the stage `programs` sets it.

| Candidate or image | Features tried, and why | Licence as read | New crates | Advisories | Builds for both musl targets? | Verdict |
| --- | --- | --- | --- | --- | --- | --- |
| `reqwest` 0.13.5 | `rustls-no-provider`, `json`, `form`: one client with rustls and our own choice of arithmetic; JSON for the vault and the providers, forms for a token request | MIT OR Apache-2.0 | 33, among them `rustls-platform-verifier`, `webpki-root-certs`, `hyper-rustls`, `tokio-rustls`, `tower-http` 0.6.11 | None | No: `ring` needs a musl C compiler | **Outside the list: Q's decision** (`webpki-root-certs`) |
| `hyper-rustls` 0.27.10 | `http1`, `tls12`, `ring`, `native-tokio` (the system's certificates): the plan's one client on the `hyper` that `axum` brings | Apache-2.0 OR ISC OR MIT | 14, among them `rustls`, `rustls-webpki`, `rustls-native-certs`, `tokio-rustls`, `openssl-probe` | None | No: `ring` | Inside the rules |
| `ureq` 3.5.2 | `rustls-no-provider`, `platform-verifier`, `json` | MIT OR Apache-2.0 | 26, among them `rustls-platform-verifier`, `webpki-root-certs` | None | No: `ring` | **Outside the list: Q's decision** as tried. With `rustls-no-provider` and `json` only, beside `rustls-native-certs`, the licence check passes |
| `rustls` 0.23.47 (the page named 0.23.46; cargo took the newest 0.23) | `ring`, `std`, `tls12` | Apache-2.0 OR ISC OR MIT | 3 | None | No: `ring` | Inside the rules |
| `rustls-webpki` 0.103.17 | `ring`, `std` | ISC | 2 | None | No: `ring` | Inside the rules |
| `ring` 0.17.14, already in `Cargo.lock` (tests only) | `alloc` | Apache-2.0 AND ISC | 0 of its own | None | No: "failed to find tool `x86_64-linux-musl-gcc`" (and `aarch64-…`) | Inside the rules |
| `aws-lc-rs` 1.19.0 with `aws-lc-sys` 0.47.0 | `aws-lc-sys`, `alloc`: the other arithmetic, for comparison | ISC AND (Apache-2.0 OR ISC); `aws-lc-sys`: ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0) | 6: `aws-lc-sys`, `cmake`, `dunce`, `fs_extra`, `jobserver` | None | No: the same missing C compiler | Inside the rules (cargo-deny and cargo-about both pass it) |
| `webpki-roots` 1.0.12 | None | CDLA-Permissive-2.0 | 1 (itself) | None | Yes (no C) | **Outside the list: Q's decision** |
| `rustls-native-certs` 0.8.5 | None | Apache-2.0 OR ISC OR MIT | 6, among them `openssl-probe` (which only finds the certificate files), `security-framework` and `schannel` for other systems | None | Yes | Inside the rules |
| `rustls-platform-verifier` 0.7.1 | None | MIT OR Apache-2.0 | 23, among them `jni` and its crates for Android, and `webpki-root-certs` for `wasm32` | None | No: `ring` | **Outside the list: Q's decision** (`webpki-root-certs`, on a target we never build, which the check still counts) |
| `openidconnect` 4.1.0 | None: no HTTP client of its own, so it calls through the plan's one client | MIT | 34, among them `rsa` 0.9.10, `oauth2`, `ed25519-dalek` 3.0.0, `curve25519-dalek` 5.1.0 (BSD-3-Clause), older RustCrypto crates (`sha2` 0.10, `digest` 0.10, `pkcs8` 0.10) | **RUSTSEC-2023-0071** in `rsa` 0.9.10, which it pins | Yes | Inside the rules for its licence. **The advisory needs Q's agreement** to be ignored, or another route |
| `oauth2` 5.0.0 | None, for the same reason | MIT OR Apache-2.0 | 13, among them `rand` 0.8, `sha2` 0.10 | None | Yes | Inside the rules |
| `jsonwebtoken` 12.0.0 | `rust_crypto`: signatures by the RustCrypto crates, as `webauthn-rs` does, no C | MIT | 8, among them `ed25519-dalek`, `curve25519-dalek` | None | Yes | Inside the rules |
| `rsa` 0.10.0, already in `Cargo.lock` | `std` | MIT OR Apache-2.0 | 0 of its own | None | Yes | Inside the rules |
| `samael` 0.0.22 | `xmlsec`: its signature check, as the question asks | MIT | 43, among them `libxml` 0.3.3, `openssl` 0.10.82 (Apache-2.0), `openssl-sys` 0.9.118, `bindgen`, `clang-sys`, `quick-xml` 0.41.0 | None | No: "Could not find libxml2". The C libraries were not installed, as A1 was told | Inside the rules for its crates. The C libraries are outside what the gate checks: Q's, with the SAML question |
| `quick-xml` 0.42.0 | None | MIT | 1 (itself) | None | Yes | Inside the rules |
| `vaultrs` 0.8.0 | `rustls-no-provider` | MIT | 51, among them `reqwest` 0.13.5, `rustify`, `derive_builder`, `rustls-platform-verifier`, `webpki-root-certs` | None | No: `ring` | **Outside the list: Q's decision** (`webpki-root-certs`, through `reqwest`) |
| `ldap3` 0.12.1 | `tls-rustls-ring` | MIT OR Apache-2.0 (written "MIT/Apache-2.0") | 13, among them `lber`, `rustls`, `rustls-native-certs` | None | No: `ring` | Inside the rules |
| `security-framework` 3.7.0 | None; macOS only | MIT OR Apache-2.0 | 3 | None | Not a Linux crate; it builds on this Mac | Inside the rules |
| OpenBao 2.7.3, `openbao/openbao@sha256:ba4b133eb9586630024e71a617e66f37f29cc3534cdd46a6233e098ceded8dc9` (the list for every platform; also `latest` on 2026-12-02) | Ships with the install's vault | MPL-2.0: label `org.opencontainers.image.licenses`, the file `/licenses/mozilla.txt` (MPL 2.0, headed "Copyright (c) 2015 HashiCorp, Inc."), and the repository's LICENSE. Source `https://github.com/openbao/openbao`, revision `0439ef5812538733afb277b4445a54706edc1db7` | — | — | — | **Needs Q's exception line (MPL-2.0)**, for an image, which the rules do not cover yet |
| HashiCorp Vault 2.2.2, `hashicorp/vault@sha256:dfa48c2fa2b0099ccb47681ec5c4804bf5aec9d6879ecfee07ad4b92a5427ad6` (the list; also `latest` on 2026-12-02) | A test only, if at all | Business Source License 1.1 (`/usr/share/doc/vault/LICENSE.txt`, SHA-256 `45f5550c…7da64`): licensor IBM; Licensed Work "Vault Version 1.15.0 or later"; change date four years after a version is published; change licence MPL 2.0. No licence label | — | — | — | **Outside the list: Q's decision** |
| Dex v2.46.1, `ghcr.io/dexidp/dex@sha256:65b72ca0f4b0bf6d4ada84ec21da8851782563404ac7b8f926923d27ceced9ab` (the list). `latest` was a build of `master`, `…@sha256:ac1aaa0d…`, so the release was pinned instead | A test sign-in provider | Apache-2.0: label and the repository's LICENSE. The image holds no licence file | — | — | — | Inside the rules, if they cover test images |
| Keycloak 26.8.2, `quay.io/keycloak/keycloak@sha256:7e66a96e4739239070aeaf72e4c5decf0f7f682cfc725b9f7ea2b336eaba38b3` (the list; also `latest`) | A test sign-in provider | Apache-2.0: label and `/opt/keycloak/LICENSE.txt`. Its base is Red Hat's UBI 9 (label `cpe`), whose files were not read | — | — | — | Inside the rules, if they cover test images |
| The server's base, `gcr.io/distroless/static-debian13:nonroot@sha256:8ce6dd87…` (already shipped) | Its certificates, for `rustls-native-certs` | `/etc/ssl/certs/ca-certificates.crt` from Debian `ca-certificates` 20250419+deb13u1. Its copyright file: `mozilla/certdata.txt` MPL-2.0, `debian/*` GPL-2+. The image holds the bundle and the copyright file, not the package's scripts | — | — | — | Already shipped; outside the gate. Part of "do the rules cover images": Q's |

### What each other backend would bring

Each in a throwaway project of its own, checked against the list of `deny.toml` without its exceptions (no webauthn crate was in these projects).

| Crate and features | Licence check | What it brings that the rustls and `ring` set does not |
| --- | --- | --- |
| `reqwest` with `rustls` (its default arithmetic) | Fails: `webpki-root-certs` | `aws-lc-rs`, `aws-lc-sys`, `cmake`: C code to compile |
| `reqwest` with `native-tls` | Passes | `native-tls`, `hyper-tls`, `tokio-native-tls`, `openssl` 0.10.82, `openssl-sys` 0.9.118: links the system's OpenSSL, so not one static program without more work |
| `reqwest` with its defaults | Fails: `webpki-root-certs` | As with `rustls`, and `h2`, `encoding_rs` |
| `hyper-rustls` with its defaults | Passes | `aws-lc-rs`, `aws-lc-sys`, `cmake` |
| `hyper-rustls` with `webpki-roots` | Fails: `webpki-roots` | — |
| `ureq` with its defaults | Fails: `webpki-roots` | — |
| `ureq` with `native-tls` | Fails: `webpki-root-certs` (through `native-tls-webpki-roots`) | OpenSSL as above |
| `rustls` with its defaults | Passes | `aws-lc-rs`, `aws-lc-sys`, `cmake`, `jobserver` |
| `oauth2` with its defaults (`reqwest`, `rustls-tls`) | Fails: `webpki-roots` | A second HTTP client, `reqwest` 0.12.28 |
| `oauth2` with `reqwest` and `native-tls` | Passes | `reqwest` 0.12.28 and OpenSSL |
| `oauth2` with `ureq` | Fails: `webpki-roots` 0.26.11 and 1.0.12 | `ureq` |
| `openidconnect` with its defaults | Fails: `webpki-roots`; advisory RUSTSEC-2023-0071 | `reqwest` 0.12.28 |
| `jsonwebtoken` with `aws_lc_rs` | Passes | `aws-lc-rs`, `aws-lc-sys`, `cmake` |
| `vaultrs` with its defaults (`rustls`) | Fails: `webpki-root-certs` | `aws-lc-rs`, `aws-lc-sys` |
| `vaultrs` with `native-tls` | Passes | OpenSSL |
| `ldap3` with its defaults (`tls-native`) | Passes | OpenSSL |
| `ldap3` with `tls-rustls-aws-lc-rs` | Passes | `aws-lc-rs`, `aws-lc-sys` |
| `samael` without `xmlsec` | Passes | Still `openssl` and `openssl-sys`: `samael` depends on them in any case |

The advisories check on each of these projects found only RUSTSEC-2023-0071, in `openidconnect` with its defaults.

### The exact output of the checks

`cargo-deny --locked --workspace --manifest-path Cargo.toml --config deny.toml check licenses` (as `scripts/check_licences.py` runs it), with every candidate in the trial crate. Exit 4:

```
error[rejected]: failed to satisfy license requirements
   ┌─ /Users/q/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/webpki-root-certs-1.0.12/Cargo.toml:26:12
   │
26 │ license = "CDLA-Permissive-2.0"
   │            ━━━━━━━━━━━━━━━━━━━
   │            │
   │            rejected: license is not explicitly allowed
   │
   ├ CDLA-Permissive-2.0 - Community Data License Agreement Permissive 2.0:
   ├   - No additional metadata available for license
   ├ webpki-root-certs v1.0.12
     └── rustls-platform-verifier v0.7.1
         ├── licence-trial v0.1.0
         ├── reqwest v0.13.5
         │   ├── licence-trial v0.1.0 (*)
         │   ├── rustify v0.7.0
         │   │   └── vaultrs v0.8.0
         │   │       └── licence-trial v0.1.0 (*)
         │   └── vaultrs v0.8.0 (*)
         └── ureq v3.5.2
             └── licence-trial v0.1.0 (*)

error[rejected]: failed to satisfy license requirements
   ┌─ /Users/q/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/webpki-roots-1.0.12/Cargo.toml:26:12
   │
26 │ license = "CDLA-Permissive-2.0"
   │            ━━━━━━━━━━━━━━━━━━━
   │            │
   │            rejected: license is not explicitly allowed
   │
   ├ CDLA-Permissive-2.0 - Community Data License Agreement Permissive 2.0:
   ├   - No additional metadata available for license
   ├ webpki-roots v1.0.12
     └── licence-trial v0.1.0

licenses FAILED
exit=4
```

`cargo-deny --locked --workspace --manifest-path Cargo.toml --config deny.toml check advisories`, with every candidate. It fetched the advisory database at the first try. Exit 1. The inverse trees of the two yanked crates, about 430 lines, are left out here; the run on a copy of `main` without the trial gave the same two errors:

```
error[vulnerability]: Marvin Attack: potential key recovery through timing sidechannels
    ┌─ /Users/q/Documents/Projects/BespokeAgentics-Observatory.agent-a0d69e35ef658d66f/Cargo.lock:275:1
    │
275 │ rsa 0.9.10 registry+https://github.com/rust-lang/crates.io-index
    │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ security vulnerability detected
    │
    ├ ID: RUSTSEC-2023-0071
    ├ Advisory: https://rustsec.org/advisories/RUSTSEC-2023-0071
    ├ ### Impact
      Due to a non-constant-time implementation, information about the private key is leaked through timing information which is observable over the network. An attacker may be able to use that information to recover the key.
      
      ### Patches
      The `rsa` v0.10 series includes a migration to `crypto-bigint` and constant-time mitigations recommended in `draft-irtf-cfrg-rsa-guidance`. Upgrading to this release should resolve all known constant-time issues.
      
      ### References
      This vulnerability was discovered as part of the "[Marvin Attack]", which revealed several implementations of RSA including OpenSSL had not properly mitigated timing sidechannel attacks.
      
      [Marvin Attack]: https://people.redhat.com/~hkario/marvin/
    ├ Announcement: https://github.com/RustCrypto/RSA/issues/626
    ├ 1 dependent has version requirements that preclude updating:
    ├ openidconnect = 4.1.0
    ├   - rsa = '^0.9.2'
    ├ rsa v0.9.10
      └── openidconnect v4.1.0
          └── licence-trial v0.1.0

error[yanked]: detected yanked crate (try `cargo update -p pin-project-lite`)
    ┌─ /Users/q/Documents/Projects/BespokeAgentics-Observatory.agent-a0d69e35ef658d66f/Cargo.lock:238:1
    │
238 │ pin-project-lite 0.2.18 registry+https://github.com/rust-lang/crates.io-index
    │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ yanked version
    │
    ├ pin-project-lite v0.2.18
      … (inverse tree left out)
error[yanked]: detected yanked crate (try `cargo update -p sha2`)
    ┌─ /Users/q/Documents/Projects/BespokeAgentics-Observatory.agent-a0d69e35ef658d66f/Cargo.lock:316:1
    │
316 │ sha2 0.11.2 registry+https://github.com/rust-lang/crates.io-index
    │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ yanked version
    │
    ├ sha2 v0.11.2
      … (inverse tree left out)
advisories FAILED
exit=1
```

`cargo about generate --frozen --fail --workspace --config deploy/about.toml --output-file /out/crates.txt deploy/about.hbs` (cargo-about 0.9.3, as the stage `crate-licences` runs it) with every candidate. Exit 1:

```
error: failed to satisfy license requirements
   ┌─ /usr/local/cargo/registry/src/index.crates.io-1949cf8c6b5b557f/webpki-roots-1.0.12/Cargo.toml:26:12
   │
26 │ license = "CDLA-Permissive-2.0"
   │            -------------------

2026-12-03T04:06:44.401470168Z [ERROR] encountered 1 errors resolving licenses, unable to generate output
exit=1
```

Run again with `webpki-roots` taken out of the trial crate: exit 0, no warning, 7,515 lines of licence texts, among them those of `aws-lc-sys`, `ring`, `openssl`, `libxml` and `samael`. `webpki-root-certs` is not in it, because `deploy/about.toml` names the two musl targets only.

`cargo-deny check bans` was not run: the gate does not run it, and `deny.toml` has no `[bans]` table.

### Every crate the trial brought

Every crate of the trial that `main`'s `Cargo.lock` did not hold, with every candidate in one crate. "Brought by" names the candidates whose tree holds it; "a candidate" means the row is a candidate itself.

| Crate | Version | Licence (as cargo-deny reads it) | Brought by | Inside the list? |
| --- | --- | --- | --- | --- |
| `adler2` | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | `samael` | Yes |
| `aho-corasick` | 1.1.5 | Unlicense OR MIT | `samael`, `vaultrs` | Yes |
| `anyhow` | 1.0.105 | MIT OR Apache-2.0 | `vaultrs` | Yes |
| `aws-lc-rs` | 1.19.0 | ISC AND (Apache-2.0 OR ISC) | a candidate | Yes |
| `aws-lc-sys` | 0.47.0 | ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0) | `aws-lc-rs` | Yes |
| `bindgen` | 0.72.1 | BSD-3-Clause | `samael` | Yes |
| `block-buffer` | 0.10.4 | MIT OR Apache-2.0 | `oauth2`, `openidconnect` | Yes |
| `cexpr` | 0.6.0 | Apache-2.0/MIT | `samael` | Yes |
| `clang-sys` | 1.9.1 | Apache-2.0 | `samael` | Yes |
| `cmake` | 0.1.58 | MIT OR Apache-2.0 | `aws-lc-rs` | Yes |
| `combine` | 4.6.9 | MIT | `reqwest`, `rustls-platform-verifier`, `ureq`, `vaultrs` | Yes |
| `const-oid` | 0.9.6 | Apache-2.0 OR MIT | `oauth2`, `openidconnect` | Yes |
| `core-foundation` | 0.10.1 | MIT OR Apache-2.0 | `hyper-rustls`, `ldap3`, `reqwest`, `rustls-native-certs`, `rustls-platform-verifier`, `security-framework`, `ureq`, `vaultrs` | Yes |
| `cpufeatures` | 0.2.17 | MIT OR Apache-2.0 | `oauth2`, `openidconnect` | Yes |
| `crc32fast` | 1.5.6 | MIT OR Apache-2.0 | `samael` | Yes |
| `crypto-common` | 0.1.7 | MIT OR Apache-2.0 | `oauth2`, `openidconnect` | Yes |
| `curve25519-dalek` | 5.1.0 | BSD-3-Clause | `jsonwebtoken`, `openidconnect` | Yes |
| `curve25519-dalek-derive` | 0.1.1 | MIT/Apache-2.0 | `jsonwebtoken`, `openidconnect` | Yes |
| `darling` | 0.20.11 | MIT | `samael`, `vaultrs` | Yes |
| `darling_core` | 0.20.11 | MIT | `samael`, `vaultrs` | Yes |
| `darling_macro` | 0.20.11 | MIT | `samael`, `vaultrs` | Yes |
| `der` | 0.7.10 | Apache-2.0 OR MIT | `openidconnect` | Yes |
| `derive_builder` | 0.20.2 | MIT OR Apache-2.0 | `samael`, `vaultrs` | Yes |
| `derive_builder_core` | 0.20.2 | MIT OR Apache-2.0 | `samael`, `vaultrs` | Yes |
| `derive_builder_macro` | 0.20.2 | MIT OR Apache-2.0 | `samael`, `vaultrs` | Yes |
| `digest` | 0.10.7 | MIT OR Apache-2.0 | `oauth2`, `openidconnect` | Yes |
| `dunce` | 1.0.5 | CC0-1.0 OR MIT-0 OR Apache-2.0 | `aws-lc-rs` | Yes |
| `ed25519` | 3.0.0 | Apache-2.0 OR MIT | `jsonwebtoken`, `openidconnect` | Yes |
| `ed25519-dalek` | 3.0.0 | BSD-3-Clause | `jsonwebtoken`, `openidconnect` | Yes |
| `flate2` | 1.1.11 | MIT OR Apache-2.0 | `samael` | Yes |
| `fnv` | 1.0.7 | Apache-2.0 / MIT | `samael`, `vaultrs` | Yes |
| `foreign-types` | 0.3.2 | MIT/Apache-2.0 | `samael` | Yes |
| `foreign-types-shared` | 0.1.1 | MIT/Apache-2.0 | `samael` | Yes |
| `fs_extra` | 1.3.0 | MIT | `aws-lc-rs` | Yes |
| `generic-array` | 0.14.7 | MIT | `oauth2`, `openidconnect` | Yes |
| `getrandom` | 0.3.4 | MIT OR Apache-2.0 | `samael` | Yes |
| `glob` | 0.3.4 | MIT OR Apache-2.0 | `samael` | Yes |
| `hmac` | 0.12.1 | MIT OR Apache-2.0 | `openidconnect` | Yes |
| `hyper-rustls` | 0.27.10 | Apache-2.0 OR ISC OR MIT | a candidate; also `reqwest`, `vaultrs` | Yes |
| `ipnet` | 2.12.3 | MIT OR Apache-2.0 | `hyper-rustls`, `reqwest`, `vaultrs` | Yes |
| `itertools` | 0.13.0 | MIT OR Apache-2.0 | `samael` | Yes |
| `itertools` | 0.14.0 | MIT OR Apache-2.0 | `openidconnect` | Yes |
| `jni` | 0.22.4 | MIT OR Apache-2.0 | `reqwest`, `rustls-platform-verifier`, `ureq`, `vaultrs` | Yes |
| `jni-macros` | 0.22.4 | MIT OR Apache-2.0 | `reqwest`, `rustls-platform-verifier`, `ureq`, `vaultrs` | Yes |
| `jni-sys` | 0.4.1 | MIT OR Apache-2.0 | `reqwest`, `rustls-platform-verifier`, `ureq`, `vaultrs` | Yes |
| `jni-sys-macros` | 0.4.1 | MIT OR Apache-2.0 | `reqwest`, `rustls-platform-verifier`, `ureq`, `vaultrs` | Yes |
| `jobserver` | 0.1.35 | MIT OR Apache-2.0 | `aws-lc-rs`, `hyper-rustls`, `ldap3`, `oauth2`, `openidconnect`, `reqwest`, `ring`, `rustls`, `rustls-platform-verifier`, `rustls-webpki`, `samael`, `ureq`, `vaultrs` | Yes |
| `jsonwebtoken` | 12.0.0 | MIT | a candidate | Yes |
| `lber` | 0.5.1 | MIT | `ldap3` | Yes |
| `ldap3` | 0.12.1 | MIT/Apache-2.0 | a candidate | Yes |
| `libloading` | 0.8.9 | ISC | `samael` | Yes |
| `libm` | 0.2.16 | MIT | `jsonwebtoken`, `ldap3`, `oauth2`, `openidconnect`, `rsa`, `samael` | Yes |
| `libxml` | 0.3.3 | MIT | `samael` | Yes |
| `miniz_oxide` | 0.9.1 | MIT OR Zlib OR Apache-2.0 | `samael` | Yes |
| `num-bigint-dig` | 0.8.6 | MIT/Apache-2.0 | `openidconnect` | Yes |
| `num-iter` | 0.1.46 | MIT OR Apache-2.0 | `openidconnect` | Yes |
| `oauth2` | 5.0.0 | MIT OR Apache-2.0 | a candidate; also `openidconnect` | Yes |
| `openidconnect` | 4.1.0 | MIT | a candidate | Yes |
| `openssl` | 0.10.82 | Apache-2.0 | `samael` | Yes |
| `openssl-macros` | 0.1.1 | MIT/Apache-2.0 | `samael` | Yes |
| `openssl-probe` | 0.1.6 | MIT/Apache-2.0 | `samael` | Yes |
| `openssl-probe` | 0.2.2 | MIT OR Apache-2.0 | `hyper-rustls`, `ldap3`, `reqwest`, `rustls-native-certs`, `rustls-platform-verifier`, `ureq`, `vaultrs` | Yes |
| `openssl-sys` | 0.9.118 | MIT | `samael` | Yes |
| `ordered-float` | 2.10.1 | MIT | `openidconnect` | Yes |
| `pem-rfc7468` | 0.7.0 | Apache-2.0 OR MIT | `openidconnect` | Yes |
| `pkcs1` | 0.7.5 | Apache-2.0 OR MIT | `openidconnect` | Yes |
| `pkcs8` | 0.10.2 | Apache-2.0 OR MIT | `openidconnect` | Yes |
| `prettyplease` | 0.2.37 | MIT OR Apache-2.0 | `samael` | Yes |
| `quick-xml` | 0.41.0 | MIT | `samael` | Yes |
| `quick-xml` | 0.42.0 | MIT | a candidate | Yes |
| `r-efi` | 5.3.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | `samael` | Yes |
| `rand` | 0.8.8 | MIT OR Apache-2.0 | `oauth2`, `openidconnect` | Yes |
| `rand` | 0.9.5 | MIT OR Apache-2.0 | `samael` | Yes |
| `rand_chacha` | 0.3.1 | MIT OR Apache-2.0 | `oauth2`, `openidconnect` | Yes |
| `rand_chacha` | 0.9.0 | MIT OR Apache-2.0 | `samael` | Yes |
| `rand_core` | 0.6.4 | MIT OR Apache-2.0 | `oauth2`, `openidconnect` | Yes |
| `rand_core` | 0.9.5 | MIT OR Apache-2.0 | `samael` | Yes |
| `regex` | 1.13.2 | MIT OR Apache-2.0 | `samael`, `vaultrs` | Yes |
| `regex-automata` | 0.4.19 | MIT OR Apache-2.0 | `samael`, `vaultrs` | Yes |
| `regex-syntax` | 0.8.12 | MIT OR Apache-2.0 | `samael`, `vaultrs` | Yes |
| `reqwest` | 0.13.5 | MIT OR Apache-2.0 | a candidate; also `vaultrs` | Yes |
| `rsa` | 0.9.10 | MIT OR Apache-2.0 | `openidconnect` | Yes |
| `rustc-hash` | 2.1.3 | Apache-2.0 OR MIT | `samael` | Yes |
| `rustc_version` | 0.4.1 | MIT OR Apache-2.0 | `jsonwebtoken`, `openidconnect`, `reqwest`, `rustls-platform-verifier`, `ureq`, `vaultrs` | Yes |
| `rustify` | 0.7.0 | MIT | `vaultrs` | Yes |
| `rustify_derive` | 0.5.5 | MIT | `vaultrs` | Yes |
| `rustls` | 0.23.47 | Apache-2.0 OR ISC OR MIT | a candidate; also `hyper-rustls`, `ldap3`, `reqwest`, `rustls-platform-verifier`, `ureq`, `vaultrs` | Yes |
| `rustls-native-certs` | 0.8.5 | Apache-2.0 OR ISC OR MIT | a candidate; also `hyper-rustls`, `ldap3`, `reqwest`, `rustls-platform-verifier`, `ureq`, `vaultrs` | Yes |
| `rustls-platform-verifier` | 0.7.1 | MIT OR Apache-2.0 | a candidate; also `reqwest`, `ureq`, `vaultrs` | Yes |
| `rustls-platform-verifier-android` | 0.2.0 | MIT OR Apache-2.0 | `reqwest`, `rustls-platform-verifier`, `ureq`, `vaultrs` | Yes |
| `rustls-webpki` | 0.103.17 | ISC | a candidate; also `hyper-rustls`, `ldap3`, `reqwest`, `rustls`, `rustls-platform-verifier`, `ureq`, `vaultrs` | Yes |
| `ryu` | 1.0.23 | Apache-2.0 OR BSL-1.0 | `reqwest`, `vaultrs` | Yes |
| `samael` | 0.0.22 | MIT | a candidate | Yes |
| `same-file` | 1.0.6 | Unlicense/MIT | `reqwest`, `rustls-platform-verifier`, `ureq`, `vaultrs` | Yes |
| `schannel` | 0.1.30 | MIT | `hyper-rustls`, `ldap3`, `reqwest`, `rustls-native-certs`, `rustls-platform-verifier`, `ureq`, `vaultrs` | Yes |
| `security-framework` | 3.7.0 | MIT OR Apache-2.0 | a candidate; also `hyper-rustls`, `ldap3`, `reqwest`, `rustls-native-certs`, `rustls-platform-verifier`, `ureq`, `vaultrs` | Yes |
| `security-framework-sys` | 2.17.0 | MIT OR Apache-2.0 | `hyper-rustls`, `ldap3`, `reqwest`, `rustls-native-certs`, `rustls-platform-verifier`, `security-framework`, `ureq`, `vaultrs` | Yes |
| `semver` | 1.0.28 | MIT OR Apache-2.0 | `jsonwebtoken`, `openidconnect`, `reqwest`, `rustls-platform-verifier`, `ureq`, `vaultrs` | Yes |
| `serde-value` | 0.7.0 | MIT | `openidconnect` | Yes |
| `serde_plain` | 1.0.2 | MIT/Apache-2.0 | `openidconnect` | Yes |
| `serde_urlencoded` | 0.7.1 | MIT/Apache-2.0 | `reqwest`, `vaultrs` | Yes |
| `sha2` | 0.10.9 | MIT OR Apache-2.0 | `oauth2`, `openidconnect` | Yes |
| `shlex` | 1.3.0 | MIT OR Apache-2.0 | `samael` | Yes |
| `signature` | 2.2.0 | Apache-2.0 OR MIT | `openidconnect` | Yes |
| `simd-adler32` | 0.3.10 | MIT | `samael` | Yes |
| `simd_cesu8` | 1.2.0 | Apache-2.0 OR MIT | `reqwest`, `rustls-platform-verifier`, `ureq`, `vaultrs` | Yes |
| `simdutf8` | 0.1.5 | MIT OR Apache-2.0 | `reqwest`, `rustls-platform-verifier`, `ureq`, `vaultrs` | Yes |
| `spki` | 0.7.3 | Apache-2.0 OR MIT | `openidconnect` | Yes |
| `syn` | 1.0.109 | MIT OR Apache-2.0 | `vaultrs` | Yes |
| `synstructure` | 0.12.6 | MIT | `vaultrs` | Yes |
| `tokio-rustls` | 0.26.6 | MIT OR Apache-2.0 | `hyper-rustls`, `ldap3`, `reqwest`, `vaultrs` | Yes |
| `tower-http` | 0.6.11 | MIT | `reqwest`, `vaultrs` | Yes |
| `try-lock` | 0.2.5 | MIT | `hyper-rustls`, `reqwest`, `vaultrs` | Yes |
| `unicode-xid` | 0.2.6 | MIT OR Apache-2.0 | `vaultrs` | Yes |
| `ureq` | 3.5.2 | MIT OR Apache-2.0 | a candidate | Yes |
| `ureq-proto` | 0.7.1 | MIT OR Apache-2.0 | `ureq` | Yes |
| `utf8-zero` | 0.8.1 | MIT OR Apache-2.0 | `ureq` | Yes |
| `vaultrs` | 0.8.0 | MIT | a candidate | Yes |
| `walkdir` | 2.5.1 | Unlicense/MIT | `reqwest`, `rustls-platform-verifier`, `ureq`, `vaultrs` | Yes |
| `want` | 0.3.2 | MIT | `hyper-rustls`, `reqwest`, `vaultrs` | Yes |
| `wasip2` | 1.0.4+wasi-0.2.12 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | `samael` | Yes |
| `wasm-bindgen-futures` | 0.4.80 | MIT OR Apache-2.0 | `reqwest`, `vaultrs` | Yes |
| `webpki-root-certs` | 1.0.12 | CDLA-Permissive-2.0 | `reqwest`, `rustls-platform-verifier`, `ureq`, `vaultrs` | **No** |
| `webpki-roots` | 1.0.12 | CDLA-Permissive-2.0 | a candidate | **No** |
| `wit-bindgen` | 0.57.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | `samael` | Yes |

### What A1 could not check

- **Builds with a C compiler in the image.** Not tried beyond the throwaway container above. Which compiler and which C headers the image would need for `x86_64` is step A2's build work. The `aarch64` build compiled against the image's glibc headers for a musl target, and whether that is right for a static program was not checked.
- **`samael` with `libxml2` and `xmlsec1`.** Not built, because the libraries were not installed, as A1 was told. Their licences, and OpenSSL's, were not read from any source.
- **The OpenSSL routes** (each `native-tls` row): licences read, not built.
- **The files of each image's base** (OpenBao's, Dex's, and Keycloak's UBI 9): not read. Only each project's own licence was read.
- **What the Business Source License allows Observatory.** Not read for Q. The terms are quoted only as the file states them.
- **Images for `amd64`.** Each digest above is the image's list for every platform. The labels and files were read from the `arm64` image that `docker pull` gave this Mac.

### How the trial ran

A throwaway crate `crates/licence-trial` (`[lints] workspace = true`, `#![forbid(unsafe_code)]`) used every candidate, declared in `[workspace.dependencies]` with `default-features = false`. Nothing of it was committed: the crate, the dependency lines and the change to `Cargo.lock` were reverted before this page was committed, and `deny.toml`, `deploy/about.toml` and `THIRD-PARTY-NOTICES.md` were not touched. No vault was run as a server; each image was only pulled, inspected, and read with `cat`, `ls`, `find` or `docker cp`.
