---
title: "Install and claim: technical choices"
type: decision
project: observatory
status: accepted
decided-date: 2026-11-28
decided-by: Q
supersedes:
created: 2026-11-28
updated: 2026-12-02
sources:
  - Cargo.toml
  - scripts/lint.sh
  - docs/spec/functional-spec.md
  - docs/prototype/Setup.dc.html
  - https://nsh.dev/llms.txt
  - https://crates.io/api/v1/crates/axum
  - https://crates.io/api/v1/crates/sqlx
  - https://crates.io/api/v1/crates/webauthn-rs
  - https://crates.io/api/v1/crates/ts-rs
  - https://caddyserver.com/docs/automatic-https
  - https://www.postgresql.org/support/versioning/
related:
  - "[[passkey-trial-through-nsh]]"
  - "[[install-guide]]"
  - "[[first-account-choices]]"
  - "[[first-account-with-a-passkey]]"
  - "[[install-and-claim]]"
  - "[[setup-code-wrong-try-limit]]"
  - "[[nsh-passkey-user-activation]]"
  - "[[install-and-claim-decisions]]"
  - "[[onboarding-flow]]"
  - "[[functional-spec]]"
  - "[[licence-check-in-the-gate]]"
  - "[[zlib-licence-for-foldhash]]"
  - "[[dependency-licences-and-advisories]]"
  - "[[server-skeleton-choices]]"
  - "[[observatory-server]]"
  - "[[database-and-the-gate]]"
  - "[[database-choices]]"
  - "[[database]]"
  - "[[back-end-gate]]"
  - "[[where-the-passkey-ceremony-state-lives]]"
  - "[[audit-log]]"
  - "[[audit-log-choices]]"
  - "[[when-the-audit-chain-is-sealed]]"
  - "[[host-tool]]"
  - "[[setup-codes-and-claim]]"
  - "[[app-shell]]"
  - "[[host-tool-choices]]"
  - "[[claim-choices]]"
  - "[[app-shell-choices]]"
  - "[[observatory-cli]]"
  - "[[app]]"
  - "[[images-and-start-choices]]"
  - "[[setup-state-choices]]"
  - "[[sign-in-choices]]"
  - "[[account-screen-choices]]"
  - "[[sign-in-options-in-a-signed-cookie]]"
  - "[[sign-in-screen-choices]]"
  - "[[keys-and-sign-in]]"
  - "[[vault-versions-and-how-the-bundled-vault-unlocks]]"
tags:
  - install
  - sign-in
  - architecture
---

## Context

[[install-and-claim|Phase 2]] is the first plan that writes product code, so it has to choose the first libraries and shapes. Claude proposed the choices below, and Q accepted all fifteen on 2026-11-28. Q answered choice 12, where the company's name is asked, as its own question. Versions and licences were read from crates.io and the projects' own sites on 2026-11-28.

## Decision

Build phase 2 on these fifteen choices.

| # | Subject | Choice |
| --- | --- | --- |
| 1 | Programs | Two. `observatory` is the host tool: static, with no database or passkey code. `observatory-server` runs in its container and also carries the `admin` commands that touch the database. The host tool calls it there. |
| 2 | Web server | `axum` 0.8 on `tokio` (both MIT). |
| 3 | Database | PostgreSQL 19 through `sqlx` 0.9 (MIT or Apache-2.0). Queries are checked by tests against a real database in the gate. |
| 4 | https | Caddy 2 (Apache-2.0) as a container in front of the server. |
| 5 | Passkeys | `webauthn-rs` 0.6 (MPL-2.0, accepted by Q in [[install-and-claim-decisions]]). Tests use its software passkey. |
| 6 | Sessions | Kept in the database and sent as a cookie. A session ends after 12 hours without use and after 7 days at most. |
| 7 | Setup code | 8 characters without look-alikes, stored as an Argon2id hash. Cancelled after 30 wrong tries. Was "5 wrong tries in any 15 minutes, cancelled after 30 wrong tries" until 2026-11-29, when Q dropped the 15-minute limit ([[setup-code-wrong-try-limit]]). It is used up when the account is created, not when it is typed. A correct code gives a 30-minute claim ticket. |
| 8 | Audit log | The application's database role may only add and read audit events. A trigger refuses changes from every role. |
| 9 | Errors | The server answers with a stable code. The app owns the sentence shown to the person. |
| 10 | Shared types | TypeScript types are generated from the Rust types with `ts-rs` 12 (MIT). The gate fails when they are out of date. |
| 11 | Secrets on the server | Files that only root can read, handed to the containers as Docker secrets. Nothing secret in the settings, the container file or an environment variable, and no file named `.env`. |
| 12 | Company name | Asked at step 2, beside the person's name. Until then the header reads "Setting up Observatory". |
| 13 | Build | One build file makes the server image and the static host tool. The install can load images from a file. |
| 14 | Passkey in the browser | Through NSH's page host script. If the browser refuses that, a small page served by the server. Step A2 of the plan decides. |
| 15 | Licence check | `cargo-deny` in the gate, with a third-party notices file. |

## Options considered

| # | Other option | Why the choice was preferred |
| --- | --- | --- |
| 1 | One program for both jobs | The passkey library may need OpenSSL to build. A host tool without it stays a small static file that runs on any Linux server. |
| 2 | `actix-web` | `axum` runs on `tokio`, which `sqlx` also uses. Either would work. |
| 3 | SQLite | Decision O-Q1 names a database container. Audit records are kept for 7 years by default (spec Q20), and many runs will write at once. |
| 3 | Queries checked when the code is compiled | That needs another tool and a cache file in the repository. The gate already runs a real database, so tests catch a wrong query in the same run. |
| 4 | https inside the server | Fewer containers, but certificate renewal would become code maintained here. |
| 5 | Another passkey library, or checks written here | Less proven, in the part that guards the first admin account. |
| 6 | Signed tokens with no stored session | They cannot be ended at once, which a reset needs. |
| 7 | Use the code up when it is typed | A browser closed between steps 1 and 2 would lock the install until someone made a new code on the server. |
| 7 | 12 digits with NSH's one-time-code field | Easier to type, but the prototype and the spec show letters and digits. Worth asking Q if typing proves hard. |
| 8 | Guard the audit log in application code only | The spec says the audit log cannot be edited. A database rule holds even when application code is wrong. |
| 10 | An OpenAPI file and a generator | More parts for the same result at this size. |
| 12 | Ask at install | A command-line prompt is a worse place to type a company's name than a form. The prototype shows the name from step 1, so this choice changes one header line. |
| 13 | Separate build scripts per part | One file gives the same result on a Mac and in CI, with no cross-build tools on the host. |

## Consequences

- The repository gains one crate (`observatory-cli`), a `deploy/` folder and an `e2e/` folder.
- The gate gains three steps: the licence check, a PostgreSQL in Docker for tests, and the generated-types check. It needs `cargo-deny` installed once. Since step A1 (2026-11-28, [[licence-check-in-the-gate]]) the licence check also needs Python 3.11 or newer, and `cargo-deny` at exactly the version the gate pins.
- Choice 3 meets the licence list at one point: `sqlx` needs a crate under the zlib licence. Q allowed it on 2026-11-28: [[dependency-licences-and-advisories]].
- Choice 12 went into the spec on 2026-11-28 (revision 123): step 2 asks for the company's name. Choices 6 and 7 are not described in the spec yet; step G2 of the plan adds them.
- Choices 2 and 9 were built in step A3 on 2026-11-29. The details they left open are in [[server-skeleton-choices]], and the part is described in [[observatory-server]].
- Choices 3 and 8 were built in step A4 on 2026-11-29: [[database-and-the-gate]]. Choice 3: PostgreSQL 19 through `sqlx` 0.9.1, with every query checked by tests against a real database in the gate. Choice 8 in part: the application role may only add and read audit events, and cannot choose their id or time; the trigger that refuses changes from every role is step A5. The details they left open are proposed in [[database-choices]], and the parts are described in [[database]] and [[back-end-gate]]. Since A4 the gate also needs Docker, running.
- Choice 8 was completed in step A5 on 2026-11-29: [[audit-log]]. Three triggers refuse every change of an audit event, from every role, the owner and a superuser included. The owner can still change the table's definition; that is the sealed chain of feature G8, which Q left out of phase 2 ([[when-the-audit-chain-is-sealed]]). The details A5 left open are in [[audit-log-choices]].
- Built or changed on 2026-11-29 in steps B1, B2, C1, C2 and F1 ([[host-tool]], [[setup-codes-and-claim]], [[app-shell]]). The details these steps left open are proposed in [[host-tool-choices]], [[claim-choices]] and [[app-shell-choices]].
  - Choice 1, built in part. The crate `observatory-cli` builds the host tool `observatory`, with no database or passkey code. The server program carries `admin prepare`, `admin migrate` and `admin setup-code`, and the host tool will run them in the containers (step B3). The static build of the host tool is step B3. The container file has a one-off service `admin` for the two commands that need the superuser's and the owner's passwords.
  - Choice 4, built: Caddy 2.11.9, pinned by digest, with no admin interface, HTTP/3 off, read-only, and the time limits that the server leaves to it.
  - Choice 7, built as Q changed it: a code cancelled after 30 wrong tries, and no limit in a period ([[setup-code-wrong-try-limit]]). The 8 characters are Crockford's Base32. The code is not used up when it is typed; step D1 uses it. A correct code gives a ticket for 30 minutes, and a second correct code gives a ticket of its own.
  - Choice 9, built further: 13 error codes, 7 of them new. The app's wording file holds one sentence per code, and a code without one fails the app's type check.
  - Choice 10, built: `ts-rs` 12.0.1, used by the server's tests only; the gate's step "Generated types are current" fails when the app's copy differs.
  - Choice 11, built with one change of form. The secrets are files handed to the containers as Docker secrets, and nothing secret is in the settings, the container file or an environment variable. But the three database passwords belong to the server's user, 65532, with mode 0400, inside `secrets/`, which only root may open: inside the containers the server's user must read them. Outside the containers only root can reach them. On Docker Desktop any user in a container can read them. Q weighs this as choice 29 of [[host-tool-choices]]; the choice above is unchanged until Q decides.
- The first consequence above: the crate `observatory-cli` exists since 2026-11-29; `deploy/` and `e2e/` come with steps B3 and G1. The gate's three steps of the second consequence all exist since step F1. The gate also needs Docker's Compose plugin and `nsh` at one exact version since 2026-11-29 ([[back-end-gate]]).
- If a choice is changed later, the plan step that uses it changes before that step starts: 1 and 13 affect B, 3 and 8 affect A4 and A5, 5 to 7 affect C and D, 9, 10 and 14 affect F.
