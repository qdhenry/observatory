---
title: "Which libraries do OpenID Connect and SAML use, and is SAML in the first release at all?"
type: question
project: observatory
status: answered
priority: P1
owner: Q
created: 2026-12-02
updated: 2026-12-03
sources:
  - docs/spec/functional-spec.md
  - docs/proposals/onboarding/src/setup.js
  - Cargo.toml
  - Cargo.lock
  - deploy/Dockerfile
  - crates/observatory-server/src/passkey.rs
related:
  - "[[keys-and-sign-in-decisions]]"
  - "[[keys-and-sign-in]]"
  - "[[licences-of-what-phase-3-adds]]"
  - "[[single-sign-on-people-accounts-roles-and-sessions]]"
  - "[[sign-in-test-and-turning-single-sign-on-on]]"
  - "[[directory-import-source-and-scope]]"
  - "[[sign-in-options-in-a-signed-cookie]]"
  - "[[install-and-claim-decisions]]"
  - "[[spec-q02-people-sign]]"
  - "[[observatory-server]]"
tags:
  - sign-in
  - security
  - dependencies
  - phase-3
---

## Question

1. Which library, if any, does the server use for OpenID Connect?
2. Is SAML in the first release? The spec says "any OpenID Connect or SAML provider" and marks it Decided, so leaving SAML out is a change of the spec that only Q can make.
3. If SAML is in: with which library, or by which other route?

## Why it matters

Single sign-on decides who a person is. A fault in it signs a stranger in as anyone. Phase 2 chose a proven library for passkeys for that reason, at the price of Q's exception for MPL-2.0: "a less proven library, or passkey checks written here, in the part that guards the first admin account" was the option not taken ([[install-and-claim-decisions]], decision 5). The same reasoning applies here, and for SAML it meets a harder fact: Claude knows no pure-Rust SAML library as proven as `webauthn-rs` is for passkeys.

### What the code implies

- The server is one static program in a `distroless/static` image, with no C library beside it (`deploy/Dockerfile`). Phase 2 kept it so on purpose: "`webauthn-rs` 0.6 checks signatures with the RustCrypto crates, `Cargo.lock` holds no OpenSSL crate, and the server stays one static program".
- Every crate root has `#![forbid(unsafe_code)]`. A dependency may use unsafe code; Observatory's own crates may not.
- `passkey.rs` shows the house style for such a module: its documentation maps each check of the standard's section to the code, a failed check is a refusal logged as one word, nothing the browser sent is logged, and no crafted answer becomes `internal`.
- `Cargo.lock` already holds `rsa` 0.10.0, `p256`, `p384`, `ring` 0.17.14, `url` and `x509-parser`. An id token signed with RSA or an elliptic curve can be checked with crates that are there.

### 1. OpenID Connect

Licences marked "from memory" are checked in step A1 of the plan ([[licences-of-what-phase-3-adds]]). Checked on 2026-12-02: `openidconnect` 4.1.0 is MIT, `oauth2` 5.0.0 MIT OR Apache-2.0, `jsonwebtoken` 12.0.0 MIT, `samael` 0.0.22 MIT, as cargo-deny reads them. Two findings bear on this choice. `openidconnect` 4.1.0 pins `rsa` 0.9, whose 0.9.10 carries advisory RUSTSEC-2023-0071, so the advisories check fails with it. `samael` depends on `openssl` even without its feature `xmlsec`, and with it does not build for musl without `libxml2`.

| Option | Cost or risk |
| --- | --- |
| `openidconnect` (MIT, from memory) | The best-known Rust library for it; it does discovery, the code flow, PKCE and the id token's checks. It brings `oauth2` and its own choice of crates for signatures; which, at the versions of today, A1 must read. A larger tree to carry |
| `oauth2` for the code flow, `jsonwebtoken` for the id token (both from memory) | Smaller pieces, each well used. The checks that make OpenID Connect more than OAuth (issuer, audience, nonce, the times) are then written here |
| Written here, on the plan's HTTP client and the signature crates already in `Cargo.lock` | No new tree. Every check is ours to get right and to document, as `passkey.rs` documents WebAuthn's. More code under review in the part that says who a person is |

### 2. Is SAML in the first release?

| Option | For | Against |
| --- | --- | --- |
| A. Both, as the spec says | The spec's promise holds. Some companies' sign-in is SAML only, by their own policy | SAML's answer is signed XML. Its known faults are of a kind that keeps coming back in every language: a second assertion wrapped around the signed one, two readers that see one document differently, comments inside a name, entities that fetch outside files. About 4 days and a review, the largest single step of the phase |
| B. OpenID Connect only in the first release; SAML in a later one | The three providers the prototype names, Microsoft Entra ID, Google Workspace and Okta, each offer OpenID Connect, by Claude's knowledge. One protocol to get right first | A change to a Decided line of the spec. A company whose provider is SAML only uses local accounts until then, or waits |
| C. SAML through a second program beside the server, which turns SAML into OpenID Connect | Observatory's own code reads no XML | One more container to ship, pin, license and keep safe; the fault surface moves, it does not go. Which program, and its licence, is not checked |

### 3. If SAML is in: the library

| Option | Cost or risk |
| --- | --- |
| `samael` (MIT, from memory) with its feature that checks signatures | By Claude's memory that feature binds the C libraries `xmlsec1` and `libxml2`, and through them OpenSSL. The server would stop being one static program, the image would need those libraries, and their licences and advisories come with them. To be checked in A1 |
| A pure-Rust XML signature check | Claude does not know one that is widely used and reviewed. Not checked on 2026-12-02 |
| Written here on `quick-xml` (MIT, read) | The whole of XML signature checking and canonical XML would be Observatory's code. This is the option that phase 2 turned down for passkeys |

### What the intent implies

"Self-serve onboarding" says the steps must be enough for a company with nobody to call; a sign-in that the company's provider cannot do sends it to local accounts, which the spec allows and which works. "Open source" asks that every dependency be under the list. Neither constraint asks for SAML by name. The spec does.

### Claude's recommendation

2B: OpenID Connect only in the first release, recorded as a change to the spec, with SAML planned as its own later step once a library question is settled by a trial. For OpenID Connect: decide between the first two rows after A1 has read their trees; Claude leans to `openidconnect` for the same reason `webauthn-rs` was chosen. These are Claude's. Whether the spec's promise of SAML may slip is Q's alone.

### What it blocks

D2 (the library) and D3 (whether it is built at all). It also sizes the phase: about 4 days and a review.

## Answer

**Answered by Q on 2026-12-03**, with Claude's recommendation for part 2 and the second row of part 1. The decision page is [[keys-and-sign-in-decisions]], decisions 5 and 9. The status was `open` until 2026-12-03. Was "Not answered." until 2026-12-03.

1. **OpenID Connect:** built on `oauth2` for the flow and `jsonwebtoken`, with its feature `rust_crypto` and no C, to check the ID token. The checks of OpenID Connect are written here, reviewed against the OpenID Connect Core specification, and documented check by check as `passkey.rs` documents WebAuthn's. `openidconnect` 4.1.0 is not used: it pins `rsa` 0.9.10, which carries RUSTSEC-2023-0071, and no advisory is ignored. Claude's lean on this page was to `openidconnect`; A1's finding on `rsa` turned the recommendation put to Q to the second row.
2. **Option B.** OpenID Connect only in the first release. SAML becomes its own later step, after a trial of its libraries. This changes a line of the spec marked Decided ("any OpenID Connect or SAML provider"). The change is proposed in `docs/proposals/spec-changes-after-phase-2/README.md`, section "After phase 3's decisions". The plan keeps the SAML step, D3, under "Later", with its estimate.
3. **The SAML library:** not chosen. The later step starts with that trial.
