---
title: "Install and claim: Q's decisions of 2026-11-28"
type: decision
project: observatory
status: accepted
decided-date: 2026-11-28
decided-by: Q
supersedes:
created: 2026-11-28
updated: 2026-12-02
sources:
  - https://www.w3.org/TR/webauthn-3/
  - https://chromium.googlesource.com/chromium/src/+/main/components/webauthn/core/browser/webauthn_security_utils.cc
  - https://developer.apple.com/documentation/authenticationservices/supporting-passkeys
  - https://developer.apple.com/forums/thread/816939
  - https://nsh.dev/llms.txt
  - https://caddyserver.com/docs/automatic-https
  - https://www.mozilla.org/en-US/MPL/2.0/FAQ/
  - https://crates.io/api/v1/crates/webauthn-rs
  - scripts/lint.sh
related:
  - "[[keys-and-sign-in-decisions]]"
  - "[[install-guide]]"
  - "[[first-account-decisions]]"
  - "[[first-account-choices]]"
  - "[[first-account-with-a-passkey]]"
  - "[[install-and-claim]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[onboarding-flow]]"
  - "[[setup-and-onboarding-decisions]]"
  - "[[functional-spec]]"
  - "[[product-facts]]"
  - "[[licence-check-in-the-gate]]"
  - "[[zlib-licence-for-foldhash]]"
  - "[[dependency-licences-and-advisories]]"
  - "[[database-and-the-gate]]"
  - "[[database-choices]]"
  - "[[back-end-gate]]"
  - "[[database]]"
  - "[[where-the-reset-code-is-stored]]"
  - "[[host-tool-choices]]"
  - "[[observatory-cli]]"
  - "[[reset-choices]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[what-comes-after-choices]]"
  - "[[deploy]]"
  - "[[keys-and-sign-in]]"
  - "[[licences-of-what-phase-3-adds]]"
  - "[[who-starts-and-looks-after-the-vault]]"
  - "[[single-sign-on-libraries-and-saml-in-the-first-release]]"
  - "[[sign-in-test-and-turning-single-sign-on-on]]"
  - "[[macos-app-link-scheme-app-id-and-session-hand-over]]"
  - "[[interviews]]"
tags:
  - onboarding
  - install
  - sign-in
  - licence
---

## Context

Planning phase 2 of the [[onboarding-flow|onboarding plan]] met six points that only Q could settle. Q answered them on 2026-11-28 as multiple-choice questions, each with a recommendation. Research the same day supplied the facts behind them:

- A passkey works only on an https page whose certificate the browser trusts, or on `localhost`. An IP address is never accepted. Chrome and Firefox refuse passkeys after a person accepts a certificate warning.
- Apple ties passkeys in a macOS app to domains fixed when the app is built. An app cannot name the domain at run time. Apple's advice is to sign in through the browser.
- NSH 0.7.2 documents no passkey API and no Keychain storage. It can open the browser and receive a link back.
- `webauthn-rs`, version 0.6.2, is licensed MPL-2.0. Used unchanged, MPL-2.0 asks that recipients are told where to get that code's source.
- The gate runs every test, and database tests need a real PostgreSQL.

## Decision

| # | Question | Q's decision |
| --- | --- | --- |
| 1 | How does an install get an https certificate that browsers trust? | Automatic when it can be, the company's own otherwise. The install asks for the hostname. A public hostname on a server that can be reached from the internet gets a free public certificate by itself. Any other server needs the company's own certificate and key files. One machine can try Observatory at `localhost` with no certificate. |
| 2 | The first org admin loses their passkey before a second admin or the recovery kit exists. How do they get back in? | A reset command on the server. It prints a one-time code, valid 24 hours, to register a new passkey for that account. The old passkeys are removed and the reset is flagged in the audit log. |
| 3 | When is the macOS app's sign-in built? | In phase 3. Phase 2 delivers install and claim in the browser only. The macOS app signs in through the browser and keeps its session in the Keychain. |
| 4 | How does the gate get a database for its tests? | The gate starts a PostgreSQL in Docker. Docker must be running wherever the gate runs. |
| 5 | Are MPL-2.0 dependencies accepted? | Yes, with a notice. A third-party notices file names them, and a licence check in the gate allows MIT, Apache-2.0, BSD, ISC, Unicode and MPL-2.0 only. |
| 6 | Does the vault's container start in phase 2? | No. The whole vault, with its container, moves to phase 3. Was "the optional OpenBao vault starts in step 2.1" in the onboarding plan until 2026-11-28. |

## Options considered

| # | Other options | Why not |
| --- | --- | --- |
| 1 | Always the company's own certificate | One more thing to obtain before the one command, for every company |
| 1 | Also a certificate authority built into Observatory | The company's IT would have to install a root certificate on every device |
| 2 | The recovery kit only | Before the kit exists, a lost device would cost the whole setup |
| 3 | Build the desktop sign-in in phase 2 | About 3 to 4 more days on a framework not built against yet |
| 4 | Only CI runs database tests | A commit could pass locally and fail in CI |
| 4 | A second script for database tests | Two commands to remember before a commit |
| 5 | Permissive licences only | A less proven library, or passkey checks written here, in the part that guards the first admin account |
| 6 | Start an empty, locked vault in phase 2 | Its keys and recovery material would sit unused until phase 3 |

## Consequences

- Every install needs a real hostname before step 2. The install guide must say so first. Recorded in the spec as decisions O18 to O20 and in `PRODUCT.md`.
- The automatic certificate is the one call that leaves the company's network during install, and it makes the hostname visible in public certificate logs. The install says this before it makes the call.
- Server access can always recover the first admin account. That matches the rule that server access proves ownership, and it means the server's own access must be guarded as closely as the admin account.
- Until phase 3 the product works in the browser only. The onboarding plan gains a step for the macOS app's sign-in.
- The gate needs Docker running on Q's Mac and in CI.
- A changed MPL-2.0 file would have to be published under MPL-2.0. The plan uses these crates unchanged.
- Decision 5 is enforced by the gate since 2026-11-28: [[licence-check-in-the-gate]]. MPL-2.0 is allowed one crate at a time, and each such crate gets a line in `THIRD-PARTY-NOTICES.md`. The first crate outside the list came up the same day, and Q added the zlib licence to the list: [[dependency-licences-and-advisories]].
- Decision 4 is built since 2026-11-29: [[database-and-the-gate]]. The gate checks Docker as its first step, and runs the tests beside a throwaway PostgreSQL 19 that `scripts/with-test-database.sh` starts in Docker and removes ([[back-end-gate]]). The gate is still one command. But plain `cargo test` no longer runs the database tests; they run alone with `./scripts/with-test-database.sh cargo test`. That is close to the option "a second script for database tests" weighed above, so [[database-choices]] asks Q to weigh it (choice 49).
- The plan that carries these out is [[install-and-claim]].
