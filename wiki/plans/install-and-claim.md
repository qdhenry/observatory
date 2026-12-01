---
title: "Phase 2: install and claim"
type: plan
project: observatory
status: approved
owner: Q
target-date:
created: 2026-11-28
updated: 2026-12-01
sources:
  - intent/first-release/intent.md
  - docs/spec/functional-spec.md
  - docs/proposals/onboarding/README.md
  - docs/prototype/Setup.dc.html
  - Cargo.toml
  - clippy.toml
  - scripts/lint.sh
  - .github/workflows/rust.yml
  - app/App.tsx
  - crates/observatory-server/src/setup.rs
  - crates/observatory-server/src/http.rs
  - crates/observatory-cli/src/install.rs
  - crates/observatory-cli/templates/compose.yaml
  - app/api/setupState.ts
  - deploy/Dockerfile
  - deploy/build.sh
  - scripts/test-install.sh
  - crates/observatory-cli/src/start.rs
  - crates/observatory-server/src/setup/state.rs
  - crates/observatory-server/src/session.rs
  - crates/observatory-server/src/passkey.rs
  - crates/observatory-server/src/setup/account.rs
  - app/setup/SetupCodeScreen.tsx
  - app/api/setup-code-reading.json
  - crates/observatory-server/src/sign_in.rs
  - crates/observatory-server/src/http/sign_in.rs
  - app/setup/AccountScreen.tsx
  - app/setup/accountFlow.ts
  - app/web/host.js
  - https://nsh.dev/llms.txt
  - https://www.w3.org/TR/webauthn-3/
  - https://developer.apple.com/documentation/authenticationservices/supporting-passkeys
  - https://caddyserver.com/docs/automatic-https
  - https://www.mozilla.org/en-US/MPL/2.0/FAQ/
related:
  - "[[onboarding-flow]]"
  - "[[install-and-claim-decisions]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[setup-code-wrong-try-limit]]"
  - "[[open-font-licence-for-fonts]]"
  - "[[setup-and-onboarding-decisions]]"
  - "[[intent-first-release]]"
  - "[[functional-spec]]"
  - "[[nsh-passkey-user-activation]]"
  - "[[firefox-in-the-first-release]]"
  - "[[nsh-cli-on-linux-ci]]"
  - "[[recovery-kit-and-the-vault-unlock-key]]"
  - "[[repository-public-date]]"
  - "[[licence-check-in-the-gate]]"
  - "[[zlib-licence-for-foldhash]]"
  - "[[licence-texts-in-what-we-ship]]"
  - "[[security-advisories-check]]"
  - "[[dependency-licences-and-advisories]]"
  - "[[security-advisories-ci-job]]"
  - "[[github-actions-startup-failure]]"
  - "[[ci-paused-on-github]]"
  - "[[server-skeleton]]"
  - "[[server-skeleton-choices]]"
  - "[[observatory-server]]"
  - "[[database-and-the-gate]]"
  - "[[database-choices]]"
  - "[[database]]"
  - "[[back-end-gate]]"
  - "[[spec-q16-one-organisation-per-install]]"
  - "[[audit-record-where-it-came-from]]"
  - "[[when-the-audit-chain-is-sealed]]"
  - "[[audit-log]]"
  - "[[audit-log-choices]]"
  - "[[when-old-audit-events-are-removed]]"
  - "[[removing-a-person-named-in-the-audit-log]]"
  - "[[a-person-acting-in-no-role]]"
  - "[[spec-q20-audit-records-system-logs-traces]]"
  - "[[where-the-reset-code-is-stored]]"
  - "[[where-the-passkey-ceremony-state-lives]]"
  - "[[where-sign-in-wrong-tries-are-counted]]"
  - "[[setup-codes-and-claim]]"
  - "[[claim-choices]]"
  - "[[host-tool]]"
  - "[[host-tool-choices]]"
  - "[[app-shell]]"
  - "[[app-shell-choices]]"
  - "[[observatory-cli]]"
  - "[[app]]"
  - "[[company-name-before-sign-in]]"
  - "[[text-spacing-in-nsh]]"
  - "[[docker-variants-the-install-supports]]"
  - "[[server-route-to-the-internet]]"
  - "[[claim-tickets-are-never-removed]]"
  - "[[dev-server-for-the-app]]"
  - "[[images-and-start]]"
  - "[[images-and-start-choices]]"
  - "[[setup-state]]"
  - "[[setup-state-choices]]"
  - "[[deploy]]"
  - "[[licences-of-the-nsh-runtime]]"
  - "[[server-image-pinned-by-the-host-tool]]"
  - "[[how-a-server-says-setup-is-finished]]"
  - "[[reading-the-setup-state-is-no-use-of-the-session]]"
  - "[[local-trial-cookies-shared-across-ports]]"
  - "[[install-proven-on-x86-64]]"
  - "[[first-account-with-a-passkey]]"
  - "[[first-account-choices]]"
  - "[[first-account-decisions]]"
  - "[[setup-code-screen]]"
  - "[[setup-code-screen-choices]]"
  - "[[install-host-name-after-the-claim]]"
  - "[[first-admin-after-the-claim]]"
  - "[[invisible-characters-in-names-and-emails]]"
  - "[[what-to-report-to-nsh]]"
  - "[[sign-in-and-out]]"
  - "[[sign-in-choices]]"
  - "[[sign-in-options-in-a-signed-cookie]]"
  - "[[account-screen]]"
  - "[[account-screen-choices]]"
  - "[[request-limit-at-the-front]]"
  - "[[refusals-counted-once-an-account-has-two-passkeys]]"
tags:
  - onboarding
  - first-release
  - install
  - sign-in
---

## Context

This is the detailed plan for phase 2 of the [[onboarding-flow|onboarding plan]]. It is the first plan that writes product code. When it was written, `crates/observatory-server` printed its name and version, and `app/` was the NSH starter. Since 2026-11-29 the server has setup's first step, `crates/observatory-cli` writes an install's files, and `app/` has its shell (steps A3 to C2 and F1 below). Since 2026-11-30 the server also makes the first account with a passkey, and the app has step 1's form (steps D1 and F2). Since 2026-12-01 the server signs a person in and out and says who is signed in, and the app has step 2's form, so a real install can create the first account in the browser (steps D2 and F3).

- **Intent:** [intent/first-release/intent.md](../../intent/first-release/intent.md), accepted by Q on 2026-11-28. See [[intent-first-release]].
- **Spec:** the section "Setup and onboarding" in [docs/spec/functional-spec.md](../../docs/spec/functional-spec.md): steps 1 and 2 of the flow, screen S18, feature J1 and the passkey part of J5, the records Setup code, Setup step and Local account, and the services "Install and claim" and "Identity". See [[functional-spec]].
- **Design:** screen 18, steps 1 and 2, in `docs/prototype/Setup.dc.html`.
- **Decisions:** Q's six decisions for this phase are in [[install-and-claim-decisions]]. The technical choices this plan rests on are in [[install-and-claim-technical-choices]]; Q accepted them on 2026-11-28. Q approved this plan the same day (it was a draft until then).

Research on 2026-11-28 found four facts that shape the plan:

1. **Passkeys need a trusted https address.** A passkey works only on an https page whose certificate the browser trusts, or on `localhost`. An IP address never works, and accepting a certificate warning does not help in Chrome or Firefox. (W3C Web Authentication Level 3; Chromium and Mozilla sources.)
2. **The macOS app cannot make passkeys for a company's own address.** Apple ties passkeys in an app to domains fixed when the app is built. Apple's advice is to sign in through the browser. (Apple developer documentation and forum answers.)
3. **NSH has no passkey API.** In the browser, app code reaches the browser's passkey functions through a page "host" script. On macOS, NSH can open the browser and receive a link back. NSH documents no Keychain storage. (nsh.dev documentation, version 0.7.2.)
4. **The lint gate is strict.** Clippy's pedantic, nursery and cargo groups fail the gate, every public item needs documentation, and tests run with all features. (`Cargo.toml`, `scripts/lint.sh`.)

## Goal

On a clean Linux server with Docker, one command brings Observatory up at the company's https address. The first person types the setup code, creates the first org admin account with a passkey, and can close the browser at any point and come back to the same place.

The phase is done when the four checks of the onboarding plan pass:

| Check | From the onboarding plan |
| --- | --- |
| 2.1 | A clean Linux server reaches the setup screen with one command |
| 2.2 | A used or expired code is refused; a second claim is refused |
| 2.3 | Each sign-in with the emergency account writes a flagged audit event; the passkey alone is refused once single sign-on works |
| 2.4 | Closing the app at any step resumes at that step |

### Not in this phase

- The vault, its container and the recovery kit: phase 3, step 3.1 (Q's decision).
- The macOS app's sign-in: phase 3 (Q's decision). In phase 2 the desktop app shows one notice that points to the browser.
- Single sign-on, invites and other local accounts: phase 3.
- A public download address and published images: they wait for [[repository-public-date]]. Phase 2 installs from files built in this repository.
- Upgrades and backups. The install's layout must not block them.

## Approach

### What the company runs

```
sudo observatory install
```

The command asks two things: the hostname, and how to get the certificate.

| Certificate | When | What happens |
| --- | --- | --- |
| Automatic | The hostname is public and the server can be reached from the internet on ports 80 and 443 | The https front gets a free public certificate by itself. The install says first that the hostname will appear in public certificate logs |
| The company's own | Any other server | The install asks for a certificate file and a key file. It checks that they match each other and the hostname, and that the certificate has not expired. It warns when browsers may not trust it |
| None, local trial | `observatory install --local` | Observatory runs at `http://localhost` and can be reached from that machine only |

It then starts three containers, waits until they are healthy, and prints the address and the setup code, as the prototype shows.

Built in B3 on 2026-11-29 ([[images-and-start]]): the lines follow the prototype's, but the code's expiry is printed in UTC ("works once, until 2026-11-30 12:00 UTC"), where the prototype shows a local time with no zone ("works once, until Nov 29, 9:00 AM"). Changed on 2026-11-30: the line says "works until the first account is made, and at most until 2026-11-30 12:00 UTC", because a correct code is not used up when it is typed; it said "works once, until 2026-11-30 12:00 UTC" until then ([[first-account-with-a-passkey]]). The first setup code is made with `docker compose exec` in the running server ([[observatory-cli]]).

| Container | Image | Job |
| --- | --- | --- |
| https front | Caddy 2 | Holds the certificate and passes requests to the server |
| server | built here | Serves the web app and the API |
| database | PostgreSQL 19 | Holds all records |

Found in B2 on 2026-11-29 ([[host-tool]]): the container file has four services, not three. A one-off service, `admin`, runs the server's image for `admin prepare` and `admin migrate`, and holds the superuser's and the owner's passwords, which the running server never gets. It runs only when called (`docker compose run --rm admin ...`), so three containers keep running. Was "three containers" until 2026-11-29.

Files live in `/etc/observatory/` (or the folder given with `--dir`): the settings, the generated container file, and a `secrets/` folder that only root can read. No secret is written into the settings, the container file or an environment variable. No file is named `.env`.

### Parts in this repository

| Part | Kind | Holds |
| --- | --- | --- |
| `crates/observatory-server` | library and program, exists | The API, the rules for claiming and signing in, the audit log and the database code. The program gains `serve` and `admin` commands |
| `crates/observatory-cli` | new program, named `observatory` | The host tool: `install`, `setup-code`, `reset-admin`, `status`. It is a static program with no database or passkey code. For work on the database it calls the server program inside its container |
| `app/` | NSH app, exists | The setup shell, steps 1 and 2, sign-in, and the page host script for passkeys |
| `deploy/` | new folder | The one build file that produces the server image and the static host tool. Since B3 also `build.sh`, which writes the files a company copies, and the file of licence texts ([[deploy]]) |
| `e2e/` | new folder | One browser test of the installed product |

### How claiming works

1. The install makes a setup code and stores only its hash. The code is 8 characters without look-alikes, shown as `XXXX-XXXX`, and valid for 24 hours (spec decision O4).
2. The person types the code at step 1. A correct code gives that browser a claim ticket for 30 minutes. The code is **not** used up yet.
3. At step 2 the person gives their name, work email and the company's name, and creates a passkey.
4. In one database transaction the server checks the code again, creates the organisation, the person, the account, the passkey and the org admin role, marks the code used, marks steps 1 and 2 done, and signs the person in.

This order means a closed browser between steps 1 and 2 does not lock the install: the code still works until it expires. Two people racing to claim cannot both win, because step 4 locks the code.

Built in D1 on 2026-11-30 ([[first-account-with-a-passkey]]): step 3 takes two requests. The name, the work email and the company's name go with the first, which answers the options of the passkey, because they are fixed inside the passkey when it is made. The second sends the new passkey and runs step 4. Step 4's transaction also starts the session and records `install.claimed`. When any part fails nothing is written, with one exception that Q decided on 2026-11-30: a claim that loses the race records `install.claim_lost` ([[first-account-decisions]]). Two claims at the same moment end with exactly one account, as a test proves.

A code is cancelled after 30 wrong tries. Was "Wrong codes are limited to 5 in any 15 minutes for the whole install, and a code is cancelled after 30 wrong tries" until 2026-11-29, when Q dropped the limit in a period ([[setup-code-wrong-try-limit]]). Each wrong try is an audit event. After the claim, `observatory setup-code` refuses and names `observatory reset-admin`.

### Sign-in and the emergency rule

- A passkey signs the person in with no typed name. Sessions are kept in the database, so they can be ended at once. A session ends after 12 hours without use and after 7 days at most.
- The account made with the setup code carries an emergency mark. A setting records whether single sign-on works; phase 3 turns it on.
- While that setting is on, the passkey alone is refused: the person must also give a one-time recovery code, and every attempt writes a flagged audit event. Phase 2 builds the storing, checking and using up of recovery codes and proves the rule with tests. Phase 3 hands the codes out in the recovery kit.
- `observatory reset-admin` prints a one-time code, valid 24 hours. With it the first org admin registers a new passkey. The old passkeys and sessions are removed, and the reset is a flagged audit event (Q's decision).

Built in D2 on 2026-12-01 ([[sign-in-and-out]]), with five points that this section did not say or that differ from it:

- A sign-in takes two requests, as making a passkey does. The state between them is not kept on the server: it travels in a cookie that the server signs, by Q's decision of 2026-12-01 ([[sign-in-options-in-a-signed-cookie]]). A restart of the server costs a person who was signing in one more press.
- A new sign-in ends the session whose cookie the browser sends, so a browser never leaves a session behind that no browser knows.
- No limit of wrong tries refuses a sign-in: a passkey cannot be guessed, and such a limit would let a stranger keep the only org admin out. The server bounds what a visitor can make it hold, do and write, and records at most 10 refused sign-ins for one account in any 24 hours. Proposed ([[sign-in-choices]]).
- Every failure of the passkey has one error code, so no answer tells whether a passkey or an account exists.
- The refusal half of the emergency rule exists already. While the setting is on, the emergency account's passkey alone is refused with `recovery_code_required`, and the attempt is a flagged audit event. D3 builds the recovery codes; until then that account cannot sign in while the setting is on, and phase 2 turns the setting on only in tests.

### Resuming

Each step's completion is a fact in the database, not in the browser. On load the app asks the server where setup stands and goes there.

| The server says | The app shows |
| --- | --- |
| Not claimed, no ticket | Step 1 |
| Not claimed, ticket valid | Step 2 |
| Claimed, not signed in | Sign-in |
| Claimed, signed in | The next open step. In phase 2 that is a plain page saying setup continues with the vault. Built in E1 on 2026-11-29: the server answers `next_step: null` when no step it knows is open, which in phase 2 is always so after the claim, and the app shows the vault page ([[setup-state]], [[how-a-server-says-setup-is-finished]]) |

### The app

- The screens follow screen 18 of the prototype. All wording sits in one file so it stays in plain words. The server answers with error codes, and the app owns the sentences.
- The theme tokens are ported from the prototype's design system into `nsh.json`. `PRODUCT.md` says that design system is a starting point only, so the tokens stay in one place where a later identity can replace them.
- The passkey button calls the page host script. Nobody has documented whether the browser still counts that as the person's own action, which passkeys require: [[nsh-passkey-user-activation]]. Step A2 proves it before anything is built on it. If it fails, step 2 opens a small page served by the server that does the same job. Built in F3 on 2026-12-01 ([[account-screen]]): the page host script is `app/web/host.js`, and `app/nsh.json` grants the app three exact names of it. The app fetches the passkey's options before the press, so that the press can call the page at once.
- The request and answer types are generated from the Rust types, and the gate fails when they are out of date.

### How this honours the intent's constraints

| Constraint | In this phase |
| --- | --- |
| Open source | Apache-2.0 code. MPL-2.0 dependencies are allowed with a notice (Q's decision). No step needs a person from Bespoke Agentics. No secret is in the repository |
| Self-serve onboarding | One command. Every failure names its fix in plain words |
| Self-hosted | Everything runs on the company's server. The outside calls are the automatic certificate and its renewal, and Docker's download of the images unless they are loaded from a file; the automatic route's notice names all three before anything is written. Was "The one outside call is the automatic certificate, which the install announces before it makes it" until 2026-11-29 ([[host-tool]]) |
| A person decides | The claim, the account and every reset are audit events with who and when |
| Every run is explainable | The audit log exists from the first table, and the application cannot change or delete its rows |
| Plain words | One wording file. Error codes become sentences in the app |
| Accessibility | WCAG 2.2 AA: labelled fields, errors announced, focus moved to errors, targets of 44 points, light and dark |
| Technology | Rust and NSH |
| Platforms | The browser in this phase. The macOS app follows in phase 3 |

## Steps

Estimates are for one developer and are not measured. The total is about 14 working days. Q's own time is about 2 hours: the passkey trial in Safari, a test server, and reviews.

### A. Foundations (about 2.5 days)

- [x] **A1. Licence check.** Add `deny.toml` that allows MIT, Apache-2.0, BSD, ISC, Unicode and MPL-2.0, a `THIRD-PARTY-NOTICES.md` that names each MPL-2.0 crate and where its source is, and a gate step for both. *Check:* the gate fails on a test crate with a licence outside the list, and fails when an MPL-2.0 crate is missing from the notices.
  - Done on 2026-11-28: [[licence-check-in-the-gate]]. Built differently in three points. MPL-2.0 is allowed one crate at a time and not in the general list, so that no crate can use it without its line in the notices. The notices file is written by a script. The gate also needs Python 3.11 or newer.
- [x] **A2. Passkey trial through NSH.** A throwaway NSH page with one button that creates a passkey through the page host script, against `http://localhost`. Try it in Chrome, Safari and Firefox on a Mac. Record the result in [[nsh-passkey-user-activation]] and choose: in the page, or a page served by the server. *Check:* a passkey is created in all three browsers by the chosen route. Needs Q for Touch ID, about 10 minutes.
  - Tried on 2026-11-29 by Q in Chrome and Safari: a passkey is created and used in both, in the page, and the click still counts ([[nsh-passkey-user-activation]]). The route chosen: in the page. Firefox is not installed on Q's Mac; Q dropped it from this step the same day, so the check was met in two browsers, not three (was "all three browsers" until 2026-11-29). The passkey button is unproven in Firefox.
- [x] **A3. Server skeleton.** `observatory-server serve`: settings from a file, `/healthz` and `/readyz`, structured logs with a request id, one error type that carries a code. *Check:* `cargo run -p observatory-server -- serve --local` answers `/healthz`; a test proves an unknown path returns the error shape.
  - Done on 2026-11-29: [[server-skeleton]]. The part is described in [[observatory-server]]. Its ten design choices are in [[server-skeleton-choices]]. Q kept them proposed at first and accepted them later on 2026-11-29, with two corrections.
- [x] **A4. Database and the gate.** `scripts/lint.sh` starts a throwaway PostgreSQL 19 in Docker for the test step and stops it afterwards. It says "Start Docker, then run the gate again" when Docker is not running. Add the first migration: organisation, person, account, passkey, role grant, setup code, claim ticket, session, recovery code, setup step, setting, audit event. Two database roles: an owner for migrations and an application role. *Check:* every table has a test that writes and reads it; CI passes on the Ubuntu runner.
  - Found in A1 on 2026-11-28: `sqlx` always needs `foldhash`, which is under the zlib licence, outside the list. Q added the zlib licence to the list the same day ([[dependency-licences-and-advisories]]), so this step is not blocked. Give `sqlx` no TLS feature or a `-native-roots` one; rustls with bundled root certificates brings `CDLA-Permissive-2.0`. The five passkey crates and the test passkey crate each need an MPL-2.0 line in `deny.toml`.
  - Done on 2026-11-29: [[database-and-the-gate]]. The tables, rights and roles are described in [[database]], and the gate in [[back-end-gate]]. The step's choices are proposed in [[database-choices]]; Q chose on 2026-11-29 to review them before step D. The schema holds one organisation per install, the spec's default answer to [[spec-q16-one-organisation-per-install]]. Built differently in five points:
    - The database step is a script of its own, `scripts/with-test-database.sh`, which the gate calls. It also runs the tests alone (`./scripts/with-test-database.sh cargo test`); plain `cargo test` now fails the database tests.
    - The gate checks Docker as its first step, not at the test step. It says "Start Docker, then run the gate again." only when Docker cannot reach its daemon; every other fault gets its own sentence.
    - The migration already has three triggers (setup code, session, recovery code). The audit log's trigger is still step A5.
    - The settings file, `serve` and `/readyz` do not know the database yet. That moves to steps C1 and C2.
    - `scripts/gate-in-linux.sh` is new, for the Linux check while CI is paused.
  - The check. Every table has a test that writes and reads it (72 database tests in all). "CI passes on the Ubuntu runner" is met on Linux for arm64 in a container only, and x86-64 is not proven. CI is paused, and on 2026-11-29 the full gate passed in an `ubuntu:24.04` container on Linux for arm64, the processor type of Q's Mac, through `scripts/gate-in-linux.sh`. An x86-64 container on that Mac runs under an emulator, and two older tests of step A3 fail there for reasons of the emulator. The first run on GitHub's x86-64 runner after CI returns is still owed.
- [x] **A5. Audit log.** One function records an event. The application role may only add and read rows, and a trigger refuses changes from any role. *Check:* tests prove an update and a delete of an audit event fail for both roles.
  - Found in A4 on 2026-11-29: the application role already gets "no right" (SQLSTATE 42501) for an update, a delete or a truncate of an audit event, and cannot choose an event's id or time. The trigger is what stops the owner, which owns the table. A row trigger fires on `UPDATE` and `DELETE` but not on `TRUNCATE`, so the step needs a statement trigger for `TRUNCATE` too. Its function sets `search_path = pg_catalog`, as the three of A4 do. The owner can still turn a trigger off, so the owner's password stays with the one command that migrates (B3). The function's arguments wait for [[audit-record-where-it-came-from]].
  - Done on 2026-11-29: [[audit-log]]. The table's rules are described in [[database]], and the module `audit` in [[observatory-server]]. The step's choices are in [[audit-log-choices]]: four are Q's own decisions of 2026-11-29 ([[audit-record-where-it-came-from]]), and the rest are proposed, for review with [[database-choices]] before step D. Built differently in five points:
    - More than one function. `record` writes an event; `read_after`, `count_within` and `table_faults` read.
    - Q's answer added three columns, `acting_as`, `way_in` and `request_id`, and the shape of before and after in the details. The details hold no free text: only flags, whole numbers, ids and words.
    - The index on `audit_event (action, at)` is built here, as `audit_event_action_at`, not in C1.
    - `role_grant.role` takes the new type `person_role`, which `acting_as` shares. Its rule `person_role_known` replaces `role_grant_known_role`.
    - USAGE on every type of the schema is taken from `PUBLIC`, so the list of rights has 54 lines (was 50 until 2026-11-29).
  - Found while the record was written on 2026-11-29, and fixed the same day: the three triggers of A4 (`setup_code_change`, `session_use`, `recovery_code_use`) were not enabled ALWAYS, so a superuser who set `session_replication_role` to `replica` turned them off. A third migration, `0003_triggers_always_on.sql`, not in the plan, enables them ALWAYS. `replica` still turns off the foreign keys, which no migration can change ([[database]]).
  - The check. Met. The application role gets "no right" (SQLSTATE 42501) for an update, a delete and a truncate of an event. The owner, logged in as itself, gets the trigger's refusal (23514, `audit_event_kept_for_good`) for those, and for `MERGE`, `INSERT ... ON CONFLICT DO UPDATE` and `TRUNCATE ... CASCADE`. A superuser is refused too, also with `session_replication_role` set to `replica`. On 2026-11-29 the full gate passed on Q's Mac and, through `scripts/gate-in-linux.sh`, in an `ubuntu:24.04` container on Linux for arm64, with the same counts in both: 104 database tests (30 of them on the audit log), 75 unit tests and 4 doc tests. After migration 3 the builder's run of the gate on Q's Mac gave 107 database tests (was 104), 75 unit tests and 4 doc tests; the final run on both machines is recorded in [[audit-log]]. x86-64 is not proven, as for A4; the first run on GitHub's x86-64 runner after CI returns is still owed.
  - Found in A5 on 2026-11-29, for every later migration:
    - A new column of `audit_event` is of a plain type with a check of its own, added NOT VALID. A column of a domain with a rule would make PostgreSQL rewrite the table under a lock that holds every audit write.
    - A new role takes three statements: add the new rule NOT VALID under another name, drop `person_role_known`, rename the new rule to `person_role_known`. The program's `PersonRole` changes in the same change.
    - A new always-flagged action changes the rule `audit_event_always_flagged_action_is_flagged` and the program's list together.
    - A new table runs `REVOKE USAGE ON TYPE <table> FROM PUBLIC`, and gets its lines in the list of rights. When its rows have a `uuid` id, it also gets a `TargetKind`; a test holds the two lists to each other.
    - A migration that makes a trigger or a rule makes it ALWAYS in the same file (`ALTER TABLE ... ENABLE ALWAYS TRIGGER ...`). The test `every_trigger_and_rule_of_the_schema_fires_always` fails until it does. Added with migration 3 on 2026-11-29.
    - A comment in migration 1 says "Step A5 adds the trigger". It is out of date, and migration 1 cannot be edited.

### B. Install (about 3 days)

- [x] **B1. The host tool.** New crate `observatory-cli`. `install` checks first: Docker and its Compose plugin are present and running, ports 80 and 443 are free, the hostname resolves, the folder can be written. Each failed check says what to do. *Check:* unit tests for each check with a faked system.
  - Done on 2026-11-29: [[host-tool]]. The tool is described in [[observatory-cli]], and its choices are proposed in [[host-tool-choices]]. Built differently in three points:
    - The hostname is checked when it is given, after the checks of the server and not among them: its check needs the answer. Was "checks first: ... the hostname resolves" until 2026-11-29.
    - More checks: root, Docker Engine 28.3.3 or newer, not rootless, no remapped user ids, not the snap package, no account with the server's user id 65532, the owners of the folders on the way, no earlier install, the install's Compose project, and Docker's own list of published ports.
    - `setup-code`, `reset-admin` and `status` exist, and answer "not built yet" with exit status 3 until B3.
  - How it was built: one agent built B1 and B2 while two others built C and F1, each in a git worktree of its own. A second agent reviewed the step and found 9 defects; the worst was one Compose project shared by every install. All are fixed.
  - The check. Met: each check runs against a faked machine. On 2026-11-29 the full gate on the merged branch passed on Q's Mac and, through `scripts/gate-in-linux.sh`, in an `ubuntu:24.04` container on Linux for arm64, with the same counts in both: 138 unit tests of the host tool, 3 of the built program and 2 with the real tools. x86-64 is not proven, as for A4.
- [x] **B2. Files, secrets and certificates.** Write the settings, the container file and the https front's file from templates. Make the database passwords as files only root can read. The three certificate routes of the table above, with the checks on a supplied certificate. *Check:* template output is compared with stored examples; tests cover a certificate that is expired, for another hostname, or does not match its key.
  - Found in A3 on 2026-11-28: the container file must give the server at least 10 seconds to stop (`stop_grace_period`). The server lets open requests finish for 8 seconds, and Docker Desktop killed it after about 3 seconds without that setting.
  - Found in A4 on 2026-11-29: a database password is 32 to 128 characters, each an ASCII letter, a digit, `-`, `.`, `_` or `~` (`db::Password`). Make each in that alphabet, as a file only root can read, and strip the newline at its end when it is read: a newline is refused. Do not set `POSTGRES_DB` in the database's container: the image would make that database for its superuser, and `db::prepare` refuses a database of another owner. Set no `PG*` variable in the server's container: `sqlx` reads them, and `PGHOSTADDR` and `PGOPTIONS` still count ([[database]]).
  - Done on 2026-11-29: [[host-tool]]. Built differently in five points:
    - Four services, not three containers: the one-off `admin` holds the superuser's and the owner's passwords (see "What the company runs").
    - The database passwords belong to the server's user, 65532, with mode 0400, inside `secrets/`, which only root may open. The plan said "files only root can read"; inside the containers the server's user must read its own. Q weighs it as choice 29 of [[host-tool-choices]].
    - Each install has a Compose project of its own, kept in `install.toml`, the record of the install, which is written last.
    - The company's own certificate is read and judged in Rust, without OpenSSL. Beyond the plan's three cases it refuses a key of another kind, no server authentication, SHA-1 or MD5, RSA under 2048 bits, and fewer than 7 days left; and it names the issuing authority, with the warning that every device must trust it.
    - The automatic route's notice names every outside call: the certificate, its renewal, and Docker's download of the images.
  - The check. Met: the files of each route (automatic, the company's own, local) are compared with stored examples in `crates/observatory-cli/tests/golden/`, and tests cover a certificate that is expired, for another hostname, or does not match its key. Beyond the check, the stored files pass `docker compose config`, `caddy fmt` and `caddy validate` in the pinned image, and the server's own reader reads each written settings file. The gate's result is the one recorded at B1.
  - Found by the merge and the Linux run on 2026-11-29, and fixed on the branch: a flaky test of the ports, and a conversion of a file mode that clippy refused on Linux and not on macOS ([[host-tool]]).
- [x] **B3. Images and start.** `deploy/Dockerfile` builds the server image (the program plus the packaged web app, run as a non-root user with a read-only file system) and the static host tool. `install` can load images from a file with `--images`. It starts the containers, waits for `/readyz`, asks the server for the first setup code, and prints the address and the code in the prototype's wording. `status` says what runs and whether the install is claimed. *Check:* on a developer machine, `observatory install --local --dir <folder>` ends with a reachable setup page.
  - Added on 2026-11-28 by Q's decision ([[dependency-licences-and-advisories]]), about half a day: the build writes one file with the licence text of every dependency and puts it in the image and beside the host tool. *Check:* the file in the image names every crate in `Cargo.lock` that is compiled into the server.
  - Found in A4 on 2026-11-29: the database is made by a one-off `admin` command of the server program. It calls `db::prepare` as PostgreSQL's superuser, logged in to the database `postgres`, then `db::migrate` as the owner. Only that command holds the superuser's and the owner's passwords; `serve` gets the application's alone. Each step is safe to run again. `prepare` takes the rights to `postgres` and `template1` from every role, so it runs on the install's own PostgreSQL only.
  - Found in B1, B2, C1, C2 and F1 on 2026-11-29 ([[host-tool]], [[setup-codes-and-claim]], [[app-shell]]):
    - The commands exist: `admin prepare`, `admin migrate` and `admin setup-code` (C1). The host tool's `install::start` is the seam, and documents this order: load the images when `--images` names a file; `docker compose --file <folder>/compose.yaml up --detach --wait`, with `--force-recreate` after `--rewrite-files`, because a rewritten file is a new inode that a running container does not see; `admin prepare`, then `admin migrate`, in the one-off `admin` container (`run --rm admin admin prepare ...`); wait until `/readyz` answers 200; `admin setup-code` in a one-off container of the service `server` (`run --rm --no-deps server admin setup-code --config /etc/observatory/settings.toml`), which prints the code alone; print the address and the code ([[observatory-cli]]). Built otherwise on 2026-11-29: `admin setup-code` runs with `docker compose exec` in the running server, and the database starts alone before `prepare` and `migrate` ([[images-and-start]]).
    - `admin prepare` connects once and does not retry, so the database must be healthy first. `/readyz` answers 200 only after `migrate`, because it needs exactly the program's migrations.
    - The server's image needs a health probe, and the health check must allow more than 5 seconds: `/readyz` waits up to 5 seconds for the database.
    - Keep the passwords and the database together. Today the install refuses volumes of its project that this folder did not make, and a rewrite with `install.toml` present and a password file missing. The start must keep this true, also when it fails half-way and runs again: on a database volume made with other passwords, `admin prepare` cannot log in, and ends with status 1.
    - Serve the web app from the server, at its root, on the API's own origin: the app's paths are relative and its cookie goes to the page's origin ([[app]]). Package it with `nsh package app --target web`, which ran on Linux in F1. Proposed by the builder of F1, not yet decided: `index.html` never cached, every other file cached as immutable, `.wasm` as `application/wasm`, a content policy with `script-src 'self' 'wasm-unsafe-eval'`, and no path under `/api/` ever answered with the page.
    - The file of licence texts must cover the fonts (DM Sans and DM Mono, SIL Open Font License, [[open-font-licence-for-fonts]]) and NSH's runtime, as well as the crates.
    - Fixed on 2026-11-29, before B3: **the local trial answered `wrong_host` at `http://127.0.0.1`.** The front now serves `http://localhost` alone; `http://127.0.0.1`, and `http://[::1]` where the trial is published, send the browser to the same path there, and any other name is still cut off ([[host-tool]], choice 45 of [[host-tool-choices]]). B3 has nothing left to settle here. The note read, until 2026-11-29: "The front serves `http://localhost` and `http://127.0.0.1`, but the settings' `public_address` is `http://localhost`, and the server refuses a request of the API to another address. Serve `localhost` alone, or accept both. Found while the record of B2 was written ([[observatory-cli]])."
    - Also fixed on 2026-11-29: every route now says, in one sentence, that Docker downloads the Caddy and PostgreSQL images from Docker Hub. Until then only the automatic route's notice said it ([[observatory-cli]]).
    - The server has no route to the internet in the container file ([[server-route-to-the-internet]]). Rootless Docker, remapped ids and the snap package are refused ([[docker-variants-the-install-supports]]).
  - Done on 2026-11-29: [[images-and-start]]. The build is described in [[deploy]], the start, `status` and `setup-code` in [[observatory-cli]], and serving the web app and the probes in [[observatory-server]]. The choices are proposed in [[images-and-start-choices]]. Built differently in nine points:
    - The first setup code is made with `docker compose exec` in the running server, not in a one-off container (see the note above). The start runs in two parts: the database alone, then `admin prepare` and `admin migrate` in the one-off `admin` container, then the server and the front.
    - The install asks the server whether it is claimed before it makes a code. A claimed install makes none, says to sign in, and ends with exit status 0.
    - The pinned Caddy and PostgreSQL images run under tags of Observatory's own, each checked against the five ids its pin implies, and every service has `pull_policy: never`. Without `--images` the install downloads them itself, by digest. The server's image is only checked to exist, not pinned ([[server-image-pinned-by-the-host-tool]]).
    - The images file is checked against `SHA256SUMS` beside it. `--accept-earlier-data` is new: a new install says when Docker holds an earlier install's data.
    - Docker Compose 2.20.2 or newer, which reads the server's health check (`start_interval`). Was "version 2 or newer" from B1 until 2026-11-29.
    - The expiry of the code is printed in UTC, from the host tool's clock, where the prototype shows a local time (see "What the company runs").
    - The licence file covers the host tool as well as the server, Rust's standard library and musl too, and says what it does not cover: NSH publishes no licences for what its browser runtime holds ([[licences-of-the-nsh-runtime]]).
    - The F1 builder's proposal for serving the web app is built, with three additions: `manifest.webmanifest` is `no-cache` like the page; `if-none-match` still gives 304; the content policy and the other headers go on every answer of the web app, not on the API's.
    - `status` and `setup-code` work. `reset-admin` still answers "not built yet", with exit status 3, until D4.
  - How it was built: one agent built B3 while another built E1, each in a git worktree of its own. A third reviewed B3 and ran five real local installs; by the coordinator's count it found 4 main defects and 10 smaller ones, the worst that `--images` did not work offline on Docker's older image store, that the licence file claimed to cover everything, and that its check could not fail on missing font texts. All are fixed. A fifth agent joined B3 and E1, found real defects in `deploy/html_to_text.py` and `deploy/merge_images.py`, which had no self-test, and fixed them with self-tests in the gate. The Linux run found two more faults, both fixed: a self-test that missed `rust-toolchain.toml`, and seven tests of the host tool that failed as root.
  - The check. Met. On Q's Mac, on 2026-11-29, a real `observatory install --local` reached the setup page in about 15 seconds. In a browser at 1440 and 390 points wide, light and dark, a fresh install landed on "Enter your setup code" (step 1's placeholder), and after the printed code was sent, on "Create your account" (step 2's placeholder). No content-policy violation; one 404, for `/favicon.ico`; NSH's runtime logged "Unrecognized feature: 'web-share'". The added check of the licence file is met: the build fails when a crate compiled into either program has no entry. On 2026-11-29 the full gate on the joined branch passed on Q's Mac and, through `scripts/gate-in-linux.sh`, in an `ubuntu:24.04` container on Linux for arm64, with the same counts in both: 613 cargo tests, 9 in the step of the generated types, 100 app tests and 215 self-tests of the scripts. Building the image is not part of the gate; `scripts/test-install.sh` does it. x86-64 is not proven: the x86-64 host tool and image were only built and loaded ([[install-proven-on-x86-64]]).
- [ ] **B4. Install test in CI.** A new job on a clean Ubuntu runner builds the files, runs `observatory install --local`, and asserts that `/readyz` answers and the setup page loads. *Check:* this is check 2.1 in its automated form.
  - Found in B3 on 2026-11-29 ([[images-and-start]], [[deploy]]): the test exists, as `scripts/test-install.sh`. Run it on an `ubuntu-24.04` x86-64 runner as a user who is not root and may use Docker, with `buildx` and Docker Compose 2.20.2 or newer (the script checks only that `docker compose version` answers; the install refuses an older plugin). It builds with `deploy/build.sh`, installs from the files with `--images`, checks the page, its scripts and runtime, the first two rows of `GET /api/v1/setup` around a real code, the logs and the licence file, and takes the trial down. While CI is paused, run it by hand on an x86-64 Linux machine ([[install-proven-on-x86-64]]).
- [ ] **B5. Install on a real server.** Once with the automatic certificate and once with a supplied one. *Check:* check 2.1 by hand. Needs from Q: a Linux server with a public hostname, about 30 minutes.
  - Found in B3 on 2026-11-29 ([[deploy]]): `deploy/build.sh --platform linux/<arch>`, with the server's processor type; copy `target/deploy/` to the server; check the files with `sha256sum --check SHA256SUMS` (the install checks the images file alone); then `sudo ./observatory-linux-<arch> install --images observatory-images-<version>-<arch>.tar`. The automatic certificate is untested. A server that copies the files from elsewhere is the case of [[server-image-pinned-by-the-host-tool]].

### C. Claim (about 1 day)

- [x] **C1. Setup codes.** Make, hash, expire and cancel codes. The try limits. `admin setup-code` replaces an unused code and refuses once the install is claimed. *Check:* tests for a wrong, expired, used and cancelled code, the 5-in-15-minutes limit and the 30-try cancel.
  - Changed on 2026-11-29 by Q's decision ([[setup-code-wrong-try-limit]]): the limit of 5 wrong tries in 15 minutes is dropped, because it let one person on the network keep the rightful person out. The cancel after 30 wrong tries stays. The sentence "Wrong codes are limited to 5 in any 15 minutes for the whole install" in the Approach above no longer holds.
  - Found in A4 on 2026-11-29: the database gives each code its time and its 24-hour expiry; the server names no time. At most one code is open, and an expired code stays open until it is replaced, so `admin setup-code` cancels the open code with the reason `replaced` before it adds the next. The 30th wrong try and the cancel with `too_many_wrong_tries` go in one `UPDATE`, or a check refuses it; wrong tries rise by one per statement. The install-wide limit of 5 in any 15 minutes has no column: count it from the audit events. The index on `audit_event (action, at)` exists already: step A5 added it, as `audit_event_action_at` (was "add an index on `audit_event (action, at)` in this step's migration" until 2026-11-29). This step adds `[database]` to the settings file (was step A4 in [[server-skeleton-choices]] until 2026-11-29).
  - Found in A5 on 2026-11-29: follow the order that the module `audit` documents, in one transaction: lock the code (`SELECT ... FOR UPDATE`), count the wrong tries of the last 15 minutes with `audit::count_within`, refuse the try at 5 or more, record the wrong try with `audit::record`, raise `wrong_tries`, commit. The next request then waits for the lock, and its count sees the event; a test proves it. Recorded on the pool after the commit instead, the event would come too late for requests that arrive together, and they could pass the limit. Run it at PostgreSQL's default level, READ COMMITTED, as the test does; the module names no level. The event is `Action::SetupCodeWrongTry` from a visitor through the API, on the target `TargetKind::SetupCode`.
  - Done on 2026-11-29: [[setup-codes-and-claim]]. The server is described in [[observatory-server]], and the choices are proposed in [[claim-choices]]. Built differently in four points:
    - No limit of wrong tries in a period, by Q's decision ([[setup-code-wrong-try-limit]]). The transaction locks the code, checks the hash, records a wrong try and raises `wrong_tries`; it counts nothing with `audit::count_within`. The order of the A5 note above holds without its count.
    - A server checks one try at a time. A try waits at most 10 seconds for its turn and 5 seconds for the code's lock, then answers `busy`, uncounted. Once it has its turn it runs to its end in a task of its own, so a client that leaves cannot take a checked try out of the count.
    - Only a stored hash with exactly the program's parameters (Argon2id, 19,456 KiB, 2 passes, 1 lane) is checked.
    - `admin prepare` and `admin migrate` were built here with `admin setup-code` (see the note at B3).
  - How it was built: one agent built C1 and C2 while two others built B and F1. A second agent reviewed them by attacking a running server. Its worst finding: a try cancelled by the client was checked but never counted. All findings are fixed.
  - The check. Met without the limit in a period, which Q dropped: tests for a wrong, an expired, a used and a cancelled code, and for the 30-try cancel, also with 31 tries at the same moment. On 2026-11-29 the full gate on the merged branch passed on Q's Mac and, through `scripts/gate-in-linux.sh`, in an `ubuntu:24.04` container on Linux for arm64, with the same counts in both: 115 unit tests, 152 database tests, 22 `binary`, 29 `http`, 32 `settings`, 9 `serve`, 1 `panic`, 4 `panic_process` and 4 doc tests. x86-64 is not proven, as for A4.
- [x] **C2. Claim endpoints.** `GET /api/v1/status`, `POST /api/v1/setup/claim`, and the claim ticket. *Check:* tests for each error code; two claims at the same moment end with exactly one account. Together with C1 this is check 2.2.
  - Found in A4 on 2026-11-29: this step gives `serve` its pool (`db::connect`) and makes `/readyz` check the database. Was step A4 in choice 6 of [[server-skeleton-choices]] until 2026-11-29. Every rule has a name, so each error code comes from a name: `organisation_one_per_install` and `setup_code_used_once`, for example, mean the install is claimed. A check of the schema's version from `/readyz` would need a right to read `_sqlx_migrations`, which the application role lacks.
  - Found in A5 on 2026-11-29: `/readyz` can call `audit::table_faults`, which any role may run, and report a change of the audit log's table. The request's id is a header value that `MakeRequestUuid` makes; turn it into a `Uuid` for `audit::Origin::Api`. The rules that migration 2 added break only on a fault of the program, so map their names to `internal`.
  - Done on 2026-11-29: [[setup-codes-and-claim]]. Built differently in five points:
    - A fourth migration, not in the plan, lets the application role read the column `version` of `_sqlx_migrations`. `/readyz` and `admin setup-code` refuse a database whose migrations are not exactly the program's. Was "the application role lacks the right" in the A4 note above until 2026-11-29.
    - `/readyz` also calls `audit::table_faults`, as the A5 note proposed, and is ready only when the audit table is as migrated.
    - The settings gained `[server] public_address` here, not in D1: the cookie's name and `Secure`, and two new checks, need it. A request of the API must name the public address in `Host` (`wrong_host`, 421), and one that may change something must name it in `Origin` when it has one (`wrong_origin`, 403).
    - `serve --local` has no database: `/healthz` answers 200, `/readyz` 503, and every route of the API `not_ready`.
    - A second correct code gives a ticket of its own; the earlier tickets stay valid until they expire, and none is removed ([[claim-tickets-are-never-removed]]).
  - The check. Met in part. A test of every error code goes through the server's one list, `error::ERRORS` (13 codes). "Two claims at the same moment end with exactly one account" needs the account, which step D1 makes; the check is finished in D1. Here the lock it rests on is proven: a test that plays D1's transaction shows that two claims wait on the lock of the code, and only the first finds it. The gate's result is the one recorded at C1.
  - Finished in D1 on 2026-11-30: the check is now met in full. `two_claims_at_the_same_moment_with_two_tickets_of_one_code_make_exactly_one_account` holds the lock of the code until both claims wait for it, and exactly one account is made ([[first-account-with-a-passkey]]). The list of error codes has 22 since D1 (was 13 until 2026-11-30), each tested through `error::ERRORS`.

### D. First account, sign-in and the emergency rule (about 3 days)

- [x] **D1. Create the account with a passkey.** The two passkey endpoints for step 2 and the one transaction described above. *Check:* a test with a software passkey creates the account; when any part fails, nothing is written and the code still works.
  - Found in A4 on 2026-11-29: `passkey.credential` is `jsonb`, so storing the library's passkey needs `sqlx`'s `json` feature or a `::jsonb` cast of text. The account's id is the passkey's user handle, so the server chooses it before the claim writes the account. The MPL-2.0 lines in `deny.toml` for the passkey crates come with this step. Open: [[where-the-passkey-ceremony-state-lives]].
  - Found in A5 on 2026-11-29: record `install.claimed` inside the claim's transaction, with `audit::record(&mut *transaction, ..)`, so the claim and its event are saved together or not at all. A failed transaction takes no more statements, so a claim that fails records its event on the pool after the rollback; the list of actions has no action for a failed claim yet. Decide whether the new person acts as org admin in the claim's event, which the same transaction grants: [[a-person-acting-in-no-role]]. Since A5 `sqlx` has its feature `json`, so `passkey.credential` can be written as JSON.
  - Found in C1 and C2 on 2026-11-29 ([[setup-codes-and-claim]]):
    - Find the claim ticket through the claim cookie (`__Host-observatory-claim` on https, `observatory-claim` on http). In the claim's transaction, lock the code through the ticket first (`setup::ticket::lock_the_code_of`), then write the organisation, the person, the account, the passkey and the role, mark the code used, and record `install.claimed`. Two claims at the same moment then wait on that lock, and the second finds no open code. The check "two claims at the same moment end with exactly one account" of C2 is finished here.
    - A try of the code waits at most 5 seconds for the code's lock. Keep the claim's transaction short, or tries during a claim answer `busy`.
    - The route of the claim limits its body to 1024 bytes, on that route alone. Each passkey route needs a limit of its own: 1 KiB is too small for a passkey's answer.
    - The passkey's origin, and the relying party's id, come from `[server] public_address`. The server already refuses a request of the API whose `Host` or `Origin` is another address.
    - Four rules of the database already map to `already_claimed`, and one to `setup_code_expired`, when a race breaks them (`error::RULES`).
    - Decide whether the claim removes the code's other tickets: [[claim-tickets-are-never-removed]].
  - Found in E1 and B3 on 2026-11-29 ([[setup-state]], [[images-and-start]]):
    - In the claim's transaction, call `session::start` for the new account, and mark every step of `setup::state::Step::ALL` done in `setup_step`. After the commit, send `SessionCookie::set` and clear the claim cookie with `ClaimCookie::clear`. The claimer's browser then gets row 4 of `GET /api/v1/setup`, and the app lands on the vault page.
    - Each MPL-2.0 passkey crate needs its own table in `deploy/about.toml` (`accepted = ["MPL-2.0"]`) as well as its line in `deny.toml`; a self-test holds the two to each other ([[deploy]]). Corrected on 2026-11-30: only a crate that a shipped program compiles gets a table. `webauthn-authenticator-rs`, which only tests use, has its line in `deny.toml` and no table, as `cargo-about` leaves it out and warns about a table for a crate it does not see.
    - Check the web app's content security policy in a browser once NSH's page host script for passkeys is added: `script-src 'self' 'wasm-unsafe-eval'`, `connect-src 'self'` ([[observatory-server]]). Still owed: D1 adds no page host script; F3 does.
  - Done on 2026-11-30: [[first-account-with-a-passkey]]. The server is described in [[observatory-server]], the stored passkey in [[database]], and the licence file in [[deploy]]. The builder's choices are proposed in [[first-account-choices]]; Q decided three points the same day ([[first-account-decisions]]). Built differently in eight points:
    - Two routes. `POST /api/v1/setup/account/options` takes the name, the work email and the company's name with the claim ticket, and answers the options of a passkey; `POST /api/v1/setup/account` takes the new passkey and claims. The fields go with the first request, because they are fixed inside the passkey when it is made.
    - The state between the two requests is in the server's memory: per ticket, used once, at most 600 seconds and 32 states, dropped for other codes and at the commit. While a claim runs, new options get `passkey_busy` ([[where-the-passkey-ceremony-state-lives]]).
    - The account's id is made from the setup code's id, so every try of one code gives the passkey the same user handle.
    - The passkey checks go beyond the library: no `topOrigin`, a credential id of 1 to 1023 bytes, the key's curve fits its algorithm, and `credProps.rk` is not `false`. Synced passkeys are taken (Q's decision).
    - A lost race records the flagged event `install.claim_lost`, the one exception to "nothing is written"; a refused passkey is a warning line of the log (Q's decision).
    - A browser whose answer was lost gets `claimed_by_you`, and no session (Q's decision).
    - `serve` stops at its start, with exit status 2, when no relying party can be made from `public_address`, or when the stored passkeys were made for another host; `/readyz` checks the same, and the settings refuse more host names. So the host cannot change after the claim ([[install-host-name-after-the-claim]]).
    - Nine new error codes; no migration; the passkey library's log lines are turned off.
    - The test crate `webauthn-authenticator-rs` has its exception in `deny.toml` but no table in `deploy/about.toml`, as no program compiles it. The B3 and E1 note above asked a table of each passkey crate; corrected on 2026-11-30 ([[deploy]]).
  - How it was built: one agent built D1 while another built F2, each in a git worktree of its own. Two agents reviewed D1, one on the transaction, races and abuse, one on the passkey checks against section 7.1 of Web Authentication Level 3. By the coordinator's report they found six distinct defects, the worst that new options during a running claim could leave the device with a passkey the server never stored. All are fixed. A further agent joined D1 and F2: git merged them without a conflict, D1's nine sentences were rewritten under F2's wording rules, and the result was proven in a real local install.
  - The check. Met, with Q's one exception. `tests/database/account.rs` creates the account with a software passkey through both routes, and makes each of the claim's nine statements, and its commit, fail in turn: each time nothing is written, and the code then works with the same ticket. The exception: a claim that loses the race records `install.claim_lost` ([[first-account-decisions]]). On the joined branch, by the coordinator's report, the full gate passed on Q's Mac and, through `scripts/gate-in-linux.sh`, in an `ubuntu:24.04` container on Linux for arm64: 665 cargo tests, 13 in the step of the generated types, 179 app tests and 237 self-tests of the scripts. The final gate, after the four small fixes of 2026-11-30, passed on Q's Mac and in the Linux container for arm64: 665 cargo tests, 13 in the step of the generated types, 179 app tests and 239 self-tests of the scripts ([[first-account-with-a-passkey]]). In a real local install, a browser with a virtual authenticator created the first account through the two routes. No passkey of a real device has been sent to them yet. x86-64 is not proven, as for A4.
- [x] **D2. Sign in and out.** Passkey sign-in, `GET /api/v1/me`, sign-out, session expiry, a limit on wrong tries. *Check:* tests for each, including a session that is ended on the server and then refused.
  - Found in A4 on 2026-11-29: a trigger refuses the use of a session that has ended, at its 7-day expiry or after 12 hours without use, and writes the time of each use itself. The query that uses a session must ask for one that has not ended, with the same two conditions as the trigger, so that it changes no row of an ended session; else the trigger fails it. Decide whether the application's pool logs SQL: `sqlx` logs the text of each statement at the level `debug`. Open: [[where-sign-in-wrong-tries-are-counted]], [[where-the-passkey-ceremony-state-lives]].
  - Found in A5 on 2026-11-29: add the sign-in actions to the one list that makes `audit::Action`. A count of wrong sign-in tries can use `audit::count_within` and the index `audit_event_action_at`, as C1 does. Whether a sign-in names a role is open: [[a-person-acting-in-no-role]].
  - Found in C1 on 2026-11-29: the setup code has no limit in a period any more ([[setup-code-wrong-try-limit]]), so sign-in needs a wrong-tries limit of its own. Weigh the review's finding against it: a limit for the whole install lets one person lock everyone out. The module `audit` keeps an example of a limit in a period, with `count_within` and the index `audit_event_action_at`. C1's one turn for checks of a hash, and its rule that a checked try runs to its end, apply to any check of a hash here too.
  - Found in E1 on 2026-11-29 ([[setup-state]]): a sign-in calls `session::start` and sends `SessionCookie::set`; a session starts only after every proof, and is rotated only at a new sign-in. A route that acts for the person calls `session::use_live` on the pool, not inside a longer transaction: a use holds the session's row. A sign-out calls `session::end` and sends `SessionCookie::clear`. Reading the setup state is no use of the session; Q may change that ([[reading-the-setup-state-is-no-use-of-the-session]]). The 12-hour and 7-day limits already live in the database.
  - Found in D1 on 2026-11-30 ([[first-account-with-a-passkey]]):
    - Use `passkey::RelyingParty` and `passkey::Ceremonies`, with a key of its own, not the claim ticket's digest.
    - The library's discoverable sign-in, `start_discoverable_authentication`, sets conditional mediation on its options. A sign-in that a button press starts must clear it.
    - Find the account through the user handle, which is the account's id, and the credential id. Update the stored counter.
    - The stored passkey is `{"form":1,…,"passkey":{…}}`: read `form` first, and refuse a form this program does not know.
    - Map every check, and the database's rules of a credential id, to a refusal: no answer a client crafts may make the server answer `internal`. Log one word per refusal, as D1 does; the library's own lines are turned off.
    - The browser that got `claimed_by_you` signs in here, with the passkey it made. That code's sentence promises no sign-in; change it with this step. Not changed with this step, on 2026-12-01: the app's sign-in screen is F4, so the sentence waits for F4 (see the note there).
  - Done on 2026-12-01: [[sign-in-and-out]]. The server is described in [[observatory-server]], and the new actions in [[database]]. The builder's choices are proposed in [[sign-in-choices]]; Q decided one point the same day ([[sign-in-options-in-a-signed-cookie]]). Built differently in eight points:
    - Four routes: `POST /api/v1/sign-in/options` and `POST /api/v1/sign-out` take the body `{}`; `POST /api/v1/sign-in` takes the browser's answer; `GET /api/v1/me` says who is signed in, and is a use of the session.
    - The state between a sign-in's two requests is in the cookie `__Host-observatory-sign-in`, signed by the server, and never in the server's memory (Q's decision). The D1 note above said to use `passkey::Ceremonies` with a key of its own; the first build did, with a store of 4096 states, and a review found that a flood of requests for options then kept everyone from signing in. `webauthn-rs` takes the features `conditional-ui` and `danger-allow-state-serialisation`; no new crate.
    - No limit on wrong tries refuses a sign-in. The step's "limit on wrong tries" is a bound on what a visitor can make the server hold, do and write: at most 10 recorded refusals for one account in any 24 hours, counted from the audit log with the new `audit::count_on_within` ([[where-sign-in-wrong-tries-are-counted]]).
    - One error code, `sign_in_refused`, for every failure of the passkey. Five new codes in all, 27 in the server's list (was 22 until 2026-12-01).
    - A new sign-in ends the browser's earlier session, in the same transaction.
    - The emergency account is refused with `recovery_code_required` while single sign-on works, with the flagged event `account.emergency_sign_in`, until D3 builds the recovery code. `every_proof` is the one place that decides.
    - Three new actions of the audit log: `account.signed_in`, `account.sign_in_refused` and `account.signed_out`. The person acts in no role in them ([[a-person-acting-in-no-role]]). No migration.
    - The sentence of `claimed_by_you` was not changed, and whether the pool logs SQL at `debug` was not decided.
  - How it was built: one agent built D2 on 2026-11-30 while another built F3, each in a git worktree of its own. Both stopped before committing, with no wiki record. On 2026-12-01 Q asked for both to be finished and merged into main. A coordinating session committed each (`b0a5634`, `bb3798c`) and joined them on the branch `sign-in-and-account-screen`; git merged them without a conflict, and the gate found two faults, both fixed: a test helper over the stack-frame limit, and public doc links to the private function `every_proof`. Two cold reviews read D2. The one on concurrency had no serious finding and two low ones, both now stated in the module documentation of `src/sign_in.rs`: a sign-out that races a sign-in from another tab can clear the new session's cookie, and the count of refusals is ordered by the passkey's lock but counted per account ([[refusals-counted-once-an-account-has-two-passkeys]]). The one on external boundaries found no bypass, no leak and no crafted 500, and the flood above, which Q's decision closed (`8f4f9a5`).
  - The check. Met, with the limit as built. `tests/database/sign_in.rs` has 19 tests, among them the sign-in, `GET /api/v1/me`, the sign-out, a session after 12 hours without use and after its 7 days, the bound of ten recorded refusals, and `a_session_ended_on_the_server_is_refused_at_once`. On 2026-12-01 the full gate passed on Q's Mac on the joined branch before the signed-cookie change (`369fdac`), as the coordinator relayed it: 285 app tests, and cargo tests of 173, 5, 3, 180, 24, 220, 29, 1, 4, 9, 33, 14, 1 and 3. After the signed-cookie change (`8f4f9a5`) the server crate's tests passed (183 unit tests, 24, 220 database tests, and the rest). The full gate passed on Q's Mac on 2026-12-01, on `0aad729`, the last commit of code: 304 app tests, 18 in the step of the generated types, and cargo tests of 173, 5, 3, 183, 24, 220, 29, 1, 4, 9, 33, 14, 1 and 3 per file. The Linux gate: it passed on 2026-12-01 on `0aad729`, in an `ubuntu:24.04` container on Linux for arm64, with the same counts as on the Mac. x86-64 is not proven. The review of the signed-cookie change: one cold review of the change, through the lens of what a client can send, on 2026-12-01. It found no way to forge, change or replay the cookie, no crafted input that gives `internal`, and nothing of the cookie in a log. It found one defect of low severity: in the last milliseconds of the options' life, a second answer that waited for the passkey's lock could pass after the first, because the memory of a used challenge ended with the options. Fixed in `0aad729` with a test: `Sealer::is_spent` reads the clock once for both, and `Sealer::use_once` refuses options that have ended. The fix itself was not reviewed again. A sign-out and a sign-in through the API in a real browser of a local install: done on 2026-12-01, on `0aad729`, in the same browser session as step F3's check, by `fetch` calls from the page: `GET /api/v1/me` answered the first org admin; `POST /api/v1/sign-out` answered 204, and `GET /api/v1/me` then `not_signed_in`; `POST /api/v1/sign-in/options` answered 200, and no cookie was visible to the page's script; `navigator.credentials.get` with the options, read by `PublicKeyCredential.parseRequestOptionsFromJSON`, gave an answer that `POST /api/v1/sign-in` took with 200; the same answer sent again got `sign_in_expired`; `GET /api/v1/me` and `GET /api/v1/setup` (row 4) then answered as signed in. No passkey of a real device was used. No passkey of a real device has been used. x86-64 is not proven, as for A4.
- [ ] **D3. The emergency rule.** Recovery codes: store hashed, check, use once. With the single sign-on setting on, the emergency account needs passkey and code, and each attempt is a flagged audit event. *Check:* this is check 2.3: with the setting on, the passkey alone is refused, a used code is refused, and the audit log holds one flagged event per attempt.
  - Found in A4 on 2026-11-29: a check binds a recovery code's hash to Argon2id, and a trigger keeps a used code used and writes the time of the use.
  - Found in A5 on 2026-11-29: check "one flagged event per attempt" with `audit::read_after` only once the requests have ended; it is complete only then. `Event::new` flags `account.emergency_sign_in` itself, and the database refuses one that is not flagged (`audit_event_always_flagged_action_is_flagged`). A refused attempt records its event on the pool after its transaction rolled back. Decide whether a failed attempt comes from a person or a visitor: an event of a person needs an id that the server knows.
  - Found in E1 on 2026-11-29: start the session only after the passkey and the recovery code both pass. A session after the passkey alone would defeat the rule (`src/session.rs`, [[setup-state]]).
  - Found in D1 on 2026-11-30: the account that the claim makes has the emergency mark and one passkey. The E1 note above holds ([[first-account-with-a-passkey]]).
  - Found in D2 on 2026-12-01 ([[sign-in-and-out]]):
    - `every_proof` in `src/sign_in.rs` is the one place to extend. It decides whether every proof of a sign-in has passed, once the passkey has. Today it refuses the emergency account while `single_sign_on_works` is on; D3 lets a recovery code pass there.
    - The refusal already answers `recovery_code_required` (401) and records the flagged event `account.emergency_sign_in`, from a visitor, on the account, with the id `passkey` and the word `reason` (`recovery_code_needed`), in its own transaction. So D2 proposes that a failed attempt comes from a visitor; D3 decides who a successful one comes from, and its facts.
    - The sentence of `recovery_code_required` in `app/wording.ts` says that this version of the server cannot take a recovery code yet. It changes with this step.
    - The passkey's counter and flag BS are written only once every proof has passed, so a sign-in that waits for its recovery code must not write them.
    - A sign-in's request has no field for a recovery code: `SignInRequest` takes `credential` alone, and refuses any other key. D3 adds the field, or a request of its own.
    - Phase 2 has no way to turn the setting on but the tests.
- [ ] **D4. Reset.** `admin reset-admin` and the endpoints that register a new passkey with its code. *Check:* after a reset the old passkey and sessions no longer work, the new passkey does, and the audit log holds a flagged event.
  - Found in A4 on 2026-11-29: no table holds the reset code, and `setup_code` cannot, because at most one setup code is ever used. This step adds a table in a new migration, with its grants and its lines in the test of the rights: [[where-the-reset-code-is-stored]]. Foreign keys do not cascade, so the reset deletes the account's passkeys and sessions itself; the application role may delete both. Open: [[where-the-passkey-ceremony-state-lives]].
  - Found in A5 on 2026-11-29: `admin reset-admin` is a command, so its event `account.reset` has `audit::Origin::Command`: the server, in no role, with no request id. It is always flagged. The new table for the reset code also takes `REVOKE USAGE ON TYPE <table> FROM PUBLIC` in its migration, and its lines in the list of rights. When its rows have a `uuid` id, it gets a `TargetKind`; a test holds the two lists to each other.
  - Found in E1 and B3 on 2026-11-29: the reset calls `session::end_all_of` in its transaction. The host tool's `reset-admin` answers "not built yet" with exit status 3, and `observatory setup-code` after the claim says this version cannot reset the first org admin yet; both change with this step ([[observatory-cli]]). Since 2026-11-30, `observatory setup-code` and the server's `admin setup-code` say that the first org admin's account exists, that admin's passkey is the only way in, and a reset of that admin comes with a later version; until then they said the admin signs in with the passkey made at the claim.
  - Found in D1 on 2026-11-30 ([[first-account-with-a-passkey]]):
    - Register the new passkey with `RelyingParty::start_registration` and the account's existing id, so its user handle stays the same. Use `passkey::Ceremonies` with a key of its own.
    - The reset is how a lost passkey recovers, and may be how a renamed install does. `serve` refuses to start while a stored passkey names another host than the public address, so decide the order of the rename and the reset ([[install-host-name-after-the-claim]]).
    - Until this step and D2, the first admin has no way back after a lost passkey or a session that ended ([[first-admin-after-the-claim]]).
  - Found in D2 on 2026-12-01 ([[sign-in-and-out]]):
    - A sign-in holds the lock of its passkey's row (`FOR UPDATE`) until its transaction ends, and waits at most 5 seconds for it, then answers `sign_in_busy`. The reset deletes the account's passkeys, so it waits for those locks; a sign-in that waits for the reset more than 5 seconds answers `sign_in_busy`. Claude's reading, which no test holds yet: a sign-in that waited for a reset that committed finds no passkey, and is `sign_in_refused`. Test it in this step, and keep the reset's transaction short.
    - The sealer of the sign-in's options (`sign_in::Sealer`) is not involved in a reset. A cookie of options that was signed before the reset still opens; an answer to it with an old passkey names a passkey that is gone, and is refused as an unknown credential is.
    - Where the state of the new passkey's options waits is still to decide ([[where-the-passkey-ceremony-state-lives]]). Only a person with a reset code can ask for them, as only a browser with a claim ticket can ask for D1's, so the flood that moved the sign-in's state into a cookie does not reach them.
    - A sign-in already ends the browser's earlier session; the reset still ends every session of the account with `session::end_all_of`.

### E. Resuming (about 0.5 day)

- [x] **E1. Setup state.** `GET /api/v1/setup` and the landing rules of the table above. *Check:* this is check 2.4 on the server side: one test per row of the table.
  - Found in C2 and F1 on 2026-11-29 ([[setup-codes-and-claim]], [[app-shell]]):
    - The app already asks for this route, and proposes its answer in `app/api/setupState.ts`: `claimed`, `claim_ticket`, `signed_in`, `organisation_name` and `next_step`, with ten names of steps. Match it, or correct it and the app together. Then the Rust type takes the one derive line, `python3 -I scripts/check_generated_types.py --write` writes its TypeScript, and the app imports it in place of its own ([[app]]).
    - Q decides first whether a visitor who is not signed in gets `organisation_name`: [[company-name-before-sign-in]].
    - Find the browser's ticket with `setup::ticket::find_valid`. Send `cache-control: no-store`, as every route of the API does.
    - Decide whether reading the state counts as a use of the session, which a trigger records and which keeps a session alive for 12 hours.
    - Until this step, a real server answers the app `not_found`, and the app shows its problem screen.
  - Done on 2026-11-29: [[setup-state]]. The server is described in [[observatory-server]], migration 5 in [[database]], and the app in [[app]]. The choices are proposed in [[setup-state-choices]]; Q's decision on the company's name is a fact in it ([[company-name-before-sign-in]]). Built differently in seven points:
    - The app's proposal held: five fields, matched field for field. The app imports the generated `SetupState`, and a Rust test writes the JSON of the four rows into `app/api/generated/setupStateRows.ts`, which the app's tests read.
    - The company's name goes to a signed-in browser only, by Q's decision; the server's statement and the app both enforce it.
    - Reading the state is no use of the session, so it keeps no session alive ([[reading-the-setup-state-is-no-use-of-the-session]]).
    - `next_step` is `null` when no step this server knows is open: in phase 2, always after the claim. The app shows the vault page, and F1's "finished" screen is gone ([[how-a-server-says-setup-is-finished]]). A signed-in answer whose next step is `setup_code` or `account` is shown as a problem.
    - One statement reads every fact, so a claim that commits meanwhile is in the answer wholly or not at all.
    - The modules `session` (`start`, `find_live`, `use_live`, `end`, `end_all_of`, the cookie and its clearing) and `cookie`, shared with the claim ticket, came here. Cookies are read from the bytes of each header, which also fixed the claim ticket's fault since C2: one byte that is not ASCII in any cookie hid it. No route creates a session yet.
    - Migration 5, not in the plan: a use of a session never moves its last use back.
  - How it was built: one agent built E1 while another built B3. A third reviewed E1; its two defects, the cookie byte and an answer that never existed, are fixed. The joining agent added the rows of `GET /api/v1/setup` to `scripts/test-install.sh`.
  - The check. Met: `tests/database/resume.rs` has one test per row of the landing table on the server (`row_1_...` to `row_4_...`), among 21 tests of the route, the session and the cookies. On the E1 branch, by the coordinator's report: 173 database tests, 133 unit tests of the server, 100 app tests. The full gate on the joined branch passed on 2026-11-29, on Q's Mac and in an `ubuntu:24.04` container on Linux for arm64, as recorded at B3. Through the front of a real install the first two rows were seen ([[images-and-start]]). x86-64 is not proven, as for A4.

### F. The app (about 3 days)

- [x] **F1. Shell.** Theme tokens, the wording file, the API client, the generated types and their gate check, and the routing by setup state. *Check:* `nsh check app` passes; `nsh test app` proves each row of the landing table with a faked server.
  - Decided on 2026-11-29 by Q ([[open-font-licence-for-fonts]]): the app bundles the prototype's fonts, DM Sans and DM Mono, under the SIL Open Font License.
  - Before this step starts, ask Q to accept [[server-skeleton-choices]]: from here on the app depends on the shape of an error answer. Done: Q accepted them on 2026-11-29.
  - Found in A1 on 2026-11-28: leave the `format` feature of `ts-rs` off. It brings a crate under `Apache-2.0 WITH LLVM-exception`, outside the list.
  - Done on 2026-11-29: [[app-shell]]. The app is described in [[app]], and the choices are proposed in [[app-shell-choices]]. Built differently in five points:
    - The routing reads `GET /api/v1/setup`, which step E1 builds. Its shape is the app's proposal, in `app/api/setupState.ts`, until E1 matches or corrects it.
    - The tokens are in `app/theme.json`, which `app/nsh.json` names, not inside `nsh.json` itself.
    - The fonts are DM Sans 4.004 and DM Mono 1.000, with their licence texts, by Q's decision ([[open-font-licence-for-fonts]]).
    - The claim calls `getStatus` and `claim` came in at the merge with C1 and C2, ready for F2.
    - The gate also runs `nsh check app` and `nsh test app`, and needs `nsh` at the version `app/nsh.json` names (`=0.7.2`). `nsh` runs on Linux: [[nsh-cli-on-linux-ci]] is answered.
  - How it was built: one agent built F1 while two others built B and C. A second agent reviewed it in a real browser and found 13 defects, three of them failures of accessibility; all are fixed. One gap it found cannot be fixed in the app: NSH does not re-wrap text whose spacing a person widens ([[text-spacing-in-nsh]]).
  - The check. Met. `nsh check app` passes, and `nsh test app` proves each row of the landing table against a faked server. On 2026-11-29 the full gate on the merged branch passed on Q's Mac and, through `scripts/gate-in-linux.sh`, in an `ubuntu:24.04` container on Linux for arm64, with the same counts in both: 93 app tests, and the check of the generated types with its self-test of 25. x86-64 is not proven, as for A4.
- [x] **F2. Step 1, the setup code.** *Check:* tests for the right code, a wrong one, an expired one, too many tries and an install already claimed. Each error is announced and takes the focus.
  - Found in C1, C2 and F1 on 2026-11-29: "too many tries" in the check no longer has an error code of its own, since Q dropped the limit in a period ([[setup-code-wrong-try-limit]]). A code cancelled after 30 wrong tries answers `setup_code_expired`, as an expired code does. Test `busy`, `setup_code_malformed` and `setup_code_wrong` in its place.
  - The sentence for an expired or cancelled code names its fix: an admin makes a new code on the server with `observatory setup-code`. Edit it in `app/wording.ts`; a test holds each sentence to naming its fix.
  - F2 needs step E1 to land on step 1 against a real server, or starts from `GET /api/v1/status`, which exists. `claim` in `app/api/claim.ts` sends the code as typed; the server cleans it.
  - The screen's pieces exist: move the focus with `ui/attention.ts`, say a result in a live region with `StatusLine`, and keep the screen while it retries, as the problem screen does.
  - Found in E1 and B3 on 2026-11-29: the app lands on step 1 against a real install, so the screen can be built and seen there: `deploy/build.sh`, then `observatory install --local --dir <folder> --images ...` ([[deploy]], [[dev-server-for-the-app]]). The image holds the app as built, so each change needs a new build.
  - Done on 2026-11-30: [[setup-code-screen]]. The app is described in [[app]], and the choices are proposed in [[setup-code-screen-choices]]. Built differently in six points:
    - No list of setup's steps: the server reports no state of a step. Each screen's line says "Step N of 10.", from the app's one list.
    - "Try again" only where trying again can help. A problem that is not about the code takes the focus to the button; an error about the code, to the field.
    - A wrong code is not sent again while the server would read it the same.
    - The field is read-only while the server checks, and emptied once the server takes the code.
    - How a typed code is read is defined once, in `app/api/setup-code-reading.json`, which the server's tests and the app's both check. At the joining the server was widened to read as much as the app cleans: the wide forms of ASCII, and white space, format and default-ignorable characters anywhere ([[observatory-server]]).
    - New pieces for F3 and F4: `ui/TextField.tsx`, `ui/Sentence.tsx` (a command between backticks, shown in DM Mono), and the token `primary-pressed`.
  - How it was built: one agent built F2 while another built D1. A third reviewed it in a real browser and, by the coordinator's count, found eight defects, among them that the typed code stayed in the page's memory through NSH and that a problem was read out twice. All are fixed; what NSH itself keeps is in [[what-to-report-to-nsh]].
  - The check. Met with `busy` in place of "too many tries", which Q dropped on 2026-11-29 ([[setup-code-wrong-try-limit]]). `app/setup/SetupCodeScreen.test.tsx` tests the right code, a wrong one, a malformed one, an expired one (which also stands for a code cancelled after 30 wrong tries), `busy`, and an install claimed already. Each error about the code takes the focus to the field, each other problem to the button, and each is read once. On the joined branch, by the coordinator's report, 179 app tests passed in the full gate on Q's Mac and in the Linux container for arm64. The final gate, after the four small fixes of 2026-11-30, passed on both machines with the same counts, as recorded at D1. In a real local install the screen took the printed code typed in small letters with a space. x86-64 is not proven, as for A4.
- [x] **F3. Step 2, your account.** Name, work email, company name, and the passkey by the route chosen in A2. *Check:* tests for success, a cancelled passkey and a browser without passkeys.
  - Found in D1 and F2 on 2026-11-30 ([[first-account-with-a-passkey]], [[setup-code-screen]]):
    - Ask for the options (`POST /api/v1/setup/account/options`) once the three fields pass the app's own checks, and again after each change. Let the button be pressed only while the app holds options for the fields as they are, with more than 300 seconds left of `expires_in_seconds`.
    - In the press handler, with no `await` before it, call the page host script. It runs `navigator.credentials.create` with the options (`PublicKeyCredential.parseCreationOptionsFromJSON` reads them) and returns `credential.toJSON()`. Send that as `{"credential":…}` to `POST /api/v1/setup/account` ([[nsh-passkey-user-activation]]).
    - On 200, ask where setup stands: the browser is signed in, and lands on the vault page.
    - After a code of the passkey (`passkey_expired`, `passkey_refused`, `passkey_not_discoverable`, `passkey_busy`), fetch new options; the button reads "Try again". A code of a field takes the focus to that field; its sentence names "Create a passkey".
    - `claim_ticket_expired` and `setup_code_expired` go back to step 1. `already_claimed` and `claimed_by_you` go to the sign-in.
    - Build the fields from `ui/TextField.tsx`, and follow the wording rules that `app/wording.test.ts` checks.
    - Check the web app's content security policy in a browser with the page host script (the note at D1).
    - Refuse nothing in the fields that the server takes: names take zero-width characters and direction marks ([[invisible-characters-in-names-and-emails]]).
  - Done on 2026-12-01: [[account-screen]]. The app is described in [[app]], and the choices are proposed in [[account-screen-choices]]. Built differently in seven points:
    - The page host script is `app/web/host.js`. `app/nsh.json` names it in `web.host`, and grants the app three exact names of it in `capabilities.host`: `passkey.supported`, `passkey.create` and `passkey.cancel`.
    - The button is never disabled. The note above said to let it be pressed only while the app holds options; a press without options makes no passkey, asks for them, and says so.
    - The app holds options only while more than 300 of their seconds are left, counted on two clocks. Options that come with 300 seconds or fewer send the person back to step 1.
    - A prompt that the person closed is no problem, and a line says so. A browser that never answers is given 330 seconds (`PROMPT_LIMIT_MS`), then the app closes the prompt.
    - What was typed is kept in the page's memory for 15 minutes at most while step 1 comes first again, and never in the page's storage or address.
    - The three fields stand one under the other, where the prototype has two side by side.
    - `claimed_by_you`, and an account made in a browser that did not keep its session, land on the sign-in with a note that promises no sign-in: that screen is F4. The sentence of `busy` now fits every step.
  - How it was built: one agent built F3 on 2026-11-30 while another built D2; the note at D2 has how both were committed and joined on 2026-12-01. A cold review read F3 for stuck states and had six findings, all fixed with tests by a further agent (`8f4f9a5`): a failed "where setup stands" request on the page's return wiped the typed fields and closed the prompt; the first return erased step 1's and the sign-in's notes; "Waiting…" had no exit when the browser never answers; a refused field typed back to the same text showed nothing on the next press; a return during the prompt or the creating could land on a bare sign-in; and three small mismatches of the status line, the busy mark and the button's words.
  - The check. Met: `app/setup/AccountScreen.test.tsx` tests success, a cancelled passkey, and a browser without passkeys, at the press and at once. On 2026-12-01 the full gate passed on Q's Mac on the joined branch before the fixes (`369fdac`), as the coordinator relayed it, with 285 app tests. After the six fixes (`8f4f9a5`) `nsh test app` passed with 304 tests. The full gate passed on Q's Mac on 2026-12-01, on `0aad729`, the last commit of code: 304 app tests, 18 in the step of the generated types, and cargo tests of 173, 5, 3, 183, 24, 220, 29, 1, 4, 9, 33, 14, 1 and 3 per file. The Linux gate: it passed on 2026-12-01 on `0aad729`, in an `ubuntu:24.04` container on Linux for arm64, with the same counts as on the Mac. x86-64 is not proven. The page host script under the content security policy, and a passkey from a virtual authenticator through step 2, in a real browser of a local install: done on 2026-12-01, on `0aad729`, in Chromium driven by Playwright with a virtual authenticator of the browser (CTAP 2, internal, with user verification), against a local install from `deploy/build.sh` at `http://localhost:8085`. Step 1 took the printed code typed in small letters with a space. Step 2 took the three fields, the page host script made the passkey at the press, and the page landed on the vault page, titled with the company's name. The console held no fault of the content security policy; its one error before the API calls was the known 404 of `/favicon.ico`. The server's log did not hold the setup code. No passkey of a real device was used, and Safari and Firefox were not tried. No passkey of a real device has been used. Firefox is not tried. x86-64 is not proven, as for A4.
- [ ] **F4. Sign-in.** The passkey, the recovery code when the server asks for it, and the reset code. *Check:* tests for each path.
  - Found in F2 on 2026-11-30 ([[setup-code-screen]]): step 1 lands an install claimed already on the sign-in with a boxed note that says why; keep it. F3 lands `claimed_by_you` here too. Build the fields from `ui/TextField.tsx`, and follow the wording rules.
  - Found in D2 and F3 on 2026-12-01 ([[sign-in-and-out]], [[account-screen]]):
    - The routes: `POST /api/v1/sign-in/options` with the body `{}` answers `{"options":{…},"expires_in_seconds":600}` and sets the cookie `__Host-observatory-sign-in` (`observatory-sign-in` on http), which the browser sends back by itself. `POST /api/v1/sign-in` takes `{"credential":…}` and answers `{"session_expires_in_seconds":604800}`. `GET /api/v1/me` says who is signed in. `POST /api/v1/sign-out` with the body `{}` answers 204. The generated types are `NoFields`, `SignInOptions`, `SignInRequest`, `SignInAnswer` and `Me`.
    - The five error codes and their sentences, which exist in `app/wording.ts`: `sign_in_expired`, `sign_in_refused` and `sign_in_busy` are problems whose button reads "Try again"; `recovery_code_required` changes with D3; `not_signed_in` leads to the sign-in. The sentence of `sign_in_refused` may not say what failed: the server never tells whether a passkey or an account exists.
    - The page must hold options before the press, from the moment the sign-in screen shows, because the press must call the browser at once. It asks for new ones when fewer than 300 seconds are left, and after `sign_in_expired`. New options replace the cookie, so another tab's page must ask again too.
    - The page host script needs a fourth function, beside the three for creating: one that calls `navigator.credentials.get({ publicKey: PublicKeyCredential.parseRequestOptionsFromJSON(options) })` with no `mediation`, and returns `credential.toJSON()`. Its name joins `capabilities.host` in `app/nsh.json` and the test in `app/config.test.ts`, which today holds the grant to three names.
    - Joining choice of 2026-12-01: the builder of D2 changed the sentence of `claimed_by_you` to tell the person to sign in, as the note at D2 asked. The sign-in screen is this step, so the coordinator restored the sentence that promises no sign-in, with its test. This step changes it to say: sign in with the passkey you just made. `words.screens.signIn.createdNotSignedIn`, the sign-in's note after step 2, changes here too, and the line beside step 2's button may take back the prototype's promise of a sign-in.
    - A sign-out needs a place in the app; no screen has one yet.
    - A sign-out that races a sign-in from another tab can clear the new session's cookie; the page then lands on the sign-in again.
- [ ] **F5. What comes after.** The page that says setup continues with the vault, and the desktop notice that points to the browser. *Check:* screenshots of F2 to F5 at 1440 and 390 points wide, in light and dark, compared with screen 18 of the prototype; text size and contrast checked as for the prototype.
  - Found in E1 on 2026-11-29: the vault page is the landing for a signed-in answer with `next_step: null`, which in phase 2 is every answer after the claim; F1's "finished" screen is gone ([[setup-state]], [[how-a-server-says-setup-is-finished]]). Seen in a real install on 2026-11-29: the page asks for `/favicon.ico`, which answers 404.

### G. End to end, and the record (about 1.5 days)

- [ ] **G1. Browser test of the installed product.** In CI, on the stack that B4 installs: claim, create the account with a virtual passkey, close and reopen at each point, sign out, sign in, try a second claim, and reset. Then search the logs for the code and the session token. *Check:* the test passes, and the logs hold neither value.
  - Found in A4 on 2026-11-29: a test that captures the server's log lines inside the test process must install one global subscriber. A subscriber for one thread misses lines, because `tracing` decides once for each line in the code whether anyone listens, and asks the thread that reaches it first (`tests/database/support.rs`; was `tests/database/setup.rs` until 2026-11-29, when step A5 moved it so that the audit tests share it).
  - Found in A5 on 2026-11-29: an audit event's details cannot hold free text: only flags, whole numbers, ids and words, and the database refuses anything else. A setup code in small letters without its hyphen still has the form of a word, so the search for the code can cover the audit log too.
  - Found in B3 and E1 on 2026-11-29: `scripts/test-install.sh --keep` leaves a stack running for this test, and prints how to take it down; it already searches the containers' logs and the health check results for the code in three forms ([[deploy]]). Search them for the session cookie's value and for its digest too.
  - Found in D1 and F2 on 2026-11-30: create the account with Chrome's virtual authenticator, with resident keys and user verification, as the joining's run did through the DevTools protocol. Step 1's field is the textbox "Setup code", and its button "Continue". Search the logs for the setup code without its hyphen and spaces too, the session cookie's value and its digest, and the claim ticket's token.
  - Found in D2 and F3 on 2026-12-01: step 2 can now be driven through its screen: the textboxes "Your name", "Work email" and "Company name", and the button "Create a passkey". Until F4 the sign-in has no screen, so the test signs out and in through the API, from the page, with the virtual authenticator answering `navigator.credentials.get`. Search the logs for the value of the cookie of a sign-in's options too, and for the challenge inside it.
- [ ] **G2. The record.** Component pages for the server, the host tool and the app; an install guide under `wiki/docs/`; a work item per step; the onboarding plan's phase 2 ticked. Bring the spec in line with what was built: the claim ticket and the try limits are accepted choices that the spec does not describe yet. (The company name at step 2 went into the spec on 2026-11-28.)
  - Found on 2026-11-29: the component pages exist since steps A3, B2 and F1 ([[observatory-server]], [[observatory-cli]], [[app]]), and each step since A1 has its work item. G2 brings them up to date. The spec must also describe the address checks (`wrong_host`, `wrong_origin`), the error code `busy`, and that a second correct code gives a ticket of its own.
  - Found on 2026-11-30: the dated copies of the spec and the prototype in `docs/` say that a setup code "works once". Since 2026-11-30 the install prints "works until the first account is made, and at most until <time> UTC", and the app's step 1 says the code works for 24 hours, until the first account is made. The copies are snapshots and stay as they are; G2 brings the live spec in line with what was built.

### Order

A1 and A2 can start at once and in parallel. A3, A4 and A5 run in that order. B and C need A3; D needs A5 and C. F1 can start after A3, and F2 to F4 follow C2, D1 and D2. E follows D. G comes last.

## Verification

- **CI is paused** since 2026-11-28 by Q's decision ([[ci-paused-on-github]]). Until Q turns it on again, every check below that names CI is run on the developer's machine, in an `ubuntu:24.04` container where it needs Linux. This concerns A4, B4, G1 and check 2.1.
  - Found in A4 on 2026-11-29: on Q's Mac, which has Apple silicon, that container is Linux for arm64. An x86-64 container there runs under an emulator, and two older tests of the server program fail under it for reasons of the emulator. So a local run proves Linux, not x86-64, and each of these checks owes one run on GitHub's x86-64 runner after CI returns ([[database-and-the-gate]], [[ci-paused-on-github]]).
- **The gate:** `./scripts/lint.sh` passes with Docker running. It now also runs the licence check, the database tests and the check that the generated types are current. The licence check has run in the gate since 2026-11-28 ([[licence-check-in-the-gate]]). Since 2026-11-29 the gate checks Docker as its first step, and runs the tests through `scripts/with-test-database.sh` ([[back-end-gate]]). The check of the generated types comes in F1. Done in F1 on 2026-11-29: the check of the generated types is a gate step, and the gate also type-checks and tests the app with `nsh`, and checks for Docker's Compose plugin and the Caddy image, which the host tool's tests use ([[back-end-gate]]). On 2026-11-29 the full gate passed on the merged branch of B1, B2, C1, C2 and F1, on Q's Mac and in the Linux container for arm64. It passed again the same day on the joined branch of B3 and E1, on both: 613 cargo tests, 9 in the step of the generated types, 100 app tests and 215 self-tests of the scripts. Since B3 it also runs the self-tests of the build's scripts, in a new step, "The images file" ([[back-end-gate]]). It builds no image: `scripts/test-install.sh` does. On 2026-11-30 it passed on the joined branch of D1 and F2, on Q's Mac and in the Linux container for arm64, by the coordinator's report: 665 cargo tests, 13 in the step of the generated types, 179 app tests and 237 self-tests of the scripts. Since then `scripts/gate-in-linux.sh` also runs from a git worktree ([[back-end-gate]]). With the four small fixes of the same day in, it passed again on both: 665 cargo tests, 13 in the step of the generated types, 179 app tests and 239 self-tests of the scripts. On 2026-12-01 it passed on Q's Mac on the joined branch of D2 and F3 (`369fdac`), before the signed-cookie change, as the coordinator relayed it: 285 app tests, and cargo tests of 173, 5, 3, 180, 24, 220, 29, 1, 4, 9, 33, 14, 1 and 3. The gate on `8f4f9a5`, on the Mac and on Linux, is recorded at D2 and F3.
- **The app:** `nsh check app` and `nsh test app` pass. Since F1 the gate runs both, and both run on Linux ([[nsh-cli-on-linux-ci]]).
- **Check 2.1:** B4 in CI on every change, and B5 once by hand on a real server. Since B3 the automated form exists, as `scripts/test-install.sh` ([[deploy]]). On 2026-11-29 a real local install on Q's Mac, arm64, reached the setup page; x86-64 is not proven ([[install-proven-on-x86-64]]).
- **Check 2.2:** the tests of C1 and C2. Since 2026-11-29 they prove that a used or expired code is refused, and that a second claim waits on the lock of the code and finds no open code. The second claim that ends with exactly one account is proven in D1, which makes the account. Done in D1 on 2026-11-30: two claims at the same moment, with two tickets of one code, end with exactly one account (`tests/database/account.rs`). Check 2.2 is met on the server; G1 tries a second claim in a browser.
- **Check 2.3:** the tests of D3.
- **Check 2.4:** the tests of E1 and F1, and the close-and-reopen part of G1. Done for E1 on 2026-11-29: one test per row of the table in `tests/database/resume.rs`, and the app's tests read the server's own four rows ([[setup-state]]).
- **Secrets:** G1 finds neither the setup code nor a session token in any log. Since B3, `scripts/test-install.sh` searches the containers' logs and the health check results for the setup code; since E1 a database test searches the log and the audit log for a session token. Since D1 a database test finds no typed value, challenge, credential or token in the log or the audit log, and the passkey library's own lines are never written. Since D2 a database test finds no challenge, credential, signature or token of a sign-in there either.

## Risks and open questions

| Risk | Effect | Answer |
| --- | --- | --- |
| The browser refuses a passkey request made through NSH's page host | Step 2 cannot stay inside the app | A2 found on 2026-11-29 that Chrome and Safari accept it. Firefox is not tried. The fallback is a small page served by the server. [[nsh-passkey-user-activation]] |
| The `nsh` command may not run on Linux | The app cannot be checked or packaged on the usual CI runners | Find out in F1. The fallback is a macOS runner that hands the packaged web app to the image build. [[nsh-cli-on-linux-ci]]. Answered in F1 on 2026-11-29: `nsh` 0.7.2 checks, tests and packages the app in `ubuntu:24.04`, so no macOS runner is needed. `nsh test --target web`, in a browser, was not tried on Linux |
| The passkey library may need OpenSSL to build | A static build of everything would be hard | The host tool holds no passkey code, so only the server image needs it. Answered in D1 on 2026-11-30: it does not. `webauthn-rs` 0.6 checks signatures with the RustCrypto crates, `Cargo.lock` holds no OpenSSL crate, and the server stays one static program ([[deploy]]) |
| Many company servers cannot be reached from the internet | No automatic certificate | The install checks this first and asks for the company's own certificate. Found in B1 on 2026-11-29: the tool cannot tell from inside whether the server can be reached; it refuses a private name, and warns when the hostname's addresses on this server are private. The start finds out |
| A certificate from a company's own authority is trusted only on devices that trust that authority | Passkeys fail on other devices | The install guide says so. Research confidence here is medium: no vendor states it outright |
| This is the first real NSH build, and the prototype was never checked against NSH | Screens may differ from the prototype | F5 compares them at two widths and two themes |
| NSH does not re-wrap text whose spacing a person widens | WCAG 2.2 success criterion 1.4.12 is not met, against `PRODUCT.md`'s commitment to AA | Found in F1 on 2026-11-29. The app cannot fix it. Q decides how to record it, and what to ask of NSH ([[text-spacing-in-nsh]]) |
| The gate needs more tools | A machine without `nsh` at one exact version, or without Docker's Compose plugin, fails the gate | Since 2026-11-29. Each missing tool gets a sentence with the command that installs it ([[back-end-gate]]) |
| Code that talks to the system differs between macOS and Linux | A fault passes the gate on the Mac and fails on Linux | Found at the merge on 2026-11-29: clippy refused a conversion of a file mode on Linux only. Run `./scripts/gate-in-linux.sh` before such a commit ([[host-tool]]) |
| New crates under the strict lint gate | Steps take longer than estimated | The estimates include documentation for every public item; each step ends with the gate |
| The gate now needs Docker | The gate fails on a machine without Docker running | Q's decision. The gate says plainly what to start. Since A4 it checks Docker as its first step, and names the fix for each Docker fault ([[back-end-gate]]) |
| CI is paused | A fault that shows only on GitHub's runner stays hidden, and nothing checks a commit that skipped the local gate | Q's decision ([[ci-paused-on-github]]). The gate runs before every commit. Linux-only checks run in a container. The first runs after CI returns must pass before the first release. Found in A4 on 2026-11-29: on Q's Mac the container is Linux for arm64, so a fault that shows only on x86-64 stays hidden as well |
| A major upgrade of PostgreSQL changes its Unicode tables | The unique index on `lower(email)` can be wrong after the upgrade | Upgrades are not in this phase. The upgrade must run `REINDEX` on that index ([[database]]) |
| The database's own rules stop the application role, not the owner | The owner can change any row, and can turn a trigger off | Only the one-off command that migrates holds the owner's password (note at B3). A5's trigger stops the owner's ordinary changes to the audit log. Done in A5 on 2026-11-29: no role can change or delete an audit event, a superuser included. The owner can still change the table's definition, and nothing shows it afterwards; `audit::table_faults` finds six such changes ([[audit-log]], [[when-the-audit-chain-is-sealed]]) |
| One passkey on one device | A lost device locks out the only admin | `observatory reset-admin`; phase 3 adds the recovery kit and other admins. Since D1, synced passkeys are taken (Q's decision of 2026-11-30, [[first-account-decisions]]), so the one passkey can be on every device of the person's account with its maker. Until D2 and D4 there is no sign-in and no reset ([[first-admin-after-the-claim]]) |
| NSH publishes no licences for what its browser runtime holds | What ships does not carry every notice that the crates in NSH's `.wasm` may ask for | Found in B3 on 2026-11-29. The licence file says so in its first lines. Q decides who asks NSH, and what the first release does until then ([[licences-of-the-nsh-runtime]]) |
| The host tool does not pin the server image | Someone who replaces both the images file and `SHA256SUMS` gets a tampered server installed | Found in B3 on 2026-11-29. Pin it as Caddy and PostgreSQL are, at the cost of one tool per build ([[server-image-pinned-by-the-host-tool]]) |
| The install has run only on arm64 | A fault that shows only on x86-64, the usual server, stays hidden | Found in B3 on 2026-11-29: the x86-64 tool and image were only built and loaded. B4 on an x86-64 runner, or a run by hand ([[install-proven-on-x86-64]]) |
| The local trial's cookies are shared with every server on `localhost` | Another program on the developer's machine can read or overwrite the claim ticket and the session | Found in E1 on 2026-11-29. A known limit of the trial, documented in the code; a warning in the install's words is open ([[local-trial-cookies-shared-across-ports]]) |
| A crate the plan needs has a licence outside the list | The gate fails as soon as the crate is added | A trial in A1 checked the plan's crates. One had no way around, and Q added its licence to the list ([[zlib-licence-for-foldhash]]). Two more are avoided by feature choices, noted at A4 and F1 |
| The install's host name cannot change after the claim | A company that renames its install cannot start it | Found in D1 on 2026-11-30: passkeys are tied to the host, and `serve` refuses another. D4 or a procedure must answer it ([[install-host-name-after-the-claim]]) |
| The state between a passkey's two requests is in the server's memory | A restart loses it, and a second server process would not see it | Found in D1 on 2026-11-30. After a restart the person presses again. Phase 2 runs one server process per install ([[where-the-passkey-ceremony-state-lives]]). Since 2026-12-01 this holds for step D1's options only: a sign-in's state is in a signed cookie, which a restart also ends, as the key is new ([[sign-in-options-in-a-signed-cookie]]) |
| The https front has no rate limit | A flood of requests makes the server work for callers who are not signed in, and delays the rightful person | Found in D2 on 2026-12-01. The one case that kept people out, a flood of requests for a sign-in's options, is closed by Q's decision. The wider question is open ([[request-limit-at-the-front]]) |
| The app has no sign-in screen yet | A person whose session ended cannot get back in through the app | Since D2 the server signs in; F4 builds the screen. Until then step 2 and the sign-in's note promise no sign-in ([[first-admin-after-the-claim]]) |
| NSH keeps a removed input's text, cannot tie a label to an input, and draws every pressable view as a button | A typed secret stays in the page's memory; forms lack some of HTML's accessibility | Found in F2 on 2026-11-30. The app works around what it can. Q decides who reports the rest ([[what-to-report-to-nsh]]) |
| Names and emails take invisible characters, and nothing normalises them | Once invites exist, two emails that look alike can be two people | Found in D1 on 2026-11-30. A choice of rules for a later phase ([[invisible-characters-in-names-and-emails]]) |

Open questions:

- [[nsh-passkey-user-activation]] blocked F3. Answered on 2026-11-29 for Chrome and Safari: the button stays in the page. Firefox is not tried, by Q's decision.
- [[firefox-in-the-first-release]] is open since 2026-11-29: Q decides later whether the first release supports Firefox. It shapes the browsers that F3, F4 and G1 test.
- [[nsh-cli-on-linux-ci]] shaped the CI jobs of F1 and B3. Answered in F1 on 2026-11-29: yes, `nsh` checks, tests and packages the app on Linux.
- [[recovery-kit-and-the-vault-unlock-key]] was found during this research. Q answered it on 2026-11-28: the kit holds a copy of the unlock key. It concerns phase 3, not this phase.
- [[repository-public-date]] decides when the one command can download from a public address.
- [[github-actions-startup-failure]] blocked every check that needs CI (A4, B4, G1) until Q paused CI on 2026-11-28 ([[ci-paused-on-github]]); those checks now run locally. Since the push of step A1 on 2026-11-28, GitHub starts no workflow run for the repository. The reason, found the same day: the GitHub account's billing (a failed payment or a reached spending limit). Q clears it under "Billing & plans".
- [[zlib-licence-for-foldhash]] was found in A1 and blocked A4. Q answered it on 2026-11-28: the zlib licence joins the list.
- [[licence-texts-in-what-we-ship]] was found in A1. Q answered it on 2026-11-28: step B3 generates the file. Built in B3 on 2026-11-29, with its limits ([[deploy]]).
- [[security-advisories-check]] was found in A1. Q answered it on 2026-11-28: a separate CI job, built the same day ([[security-advisories-ci-job]]).
- [[database-choices]] is proposed since 2026-11-29. Q reviews it before step D starts.
- [[spec-q16-one-organisation-per-install]] is open in the spec. Since A4 the schema holds one organisation per install, the spec's default; a "no" changes the tables.
- [[audit-record-where-it-came-from]] was found in A4. It shapes the function of A5. Q answered it on 2026-11-29: the way in and the request's id, a column for the role, and before and after inside the details. A5 built the answer the same day ([[audit-log]]).
- [[when-the-audit-chain-is-sealed]] is open since 2026-11-29: Q left the sealed chain of feature G8 out of phase 2. A5 added what a chain cannot rely on: event ids have gaps and are not in the order of commit.
- [[audit-log-choices]] is proposed since 2026-11-29, apart from Q's four decisions in it. Q reviews it with [[database-choices]] before step D starts.
- [[when-old-audit-events-are-removed]] was found in A5. The spec keeps audit records 7 years by default ([[spec-q20-audit-records-system-logs-traces]]), and no role can delete an event. It blocks nothing in phase 2.
- [[removing-a-person-named-in-the-audit-log]] was found in A5: a person named in any audit event can never be deleted. It concerns phase 3 (end dates of local accounts).
- [[a-person-acting-in-no-role]] was found in A5: the spec does not say whether a person may act in no role; A5 allows it. It shapes the events of D1, D2 and D3. D1 built its answer on 2026-11-30, as a proposal: the new person acts in no role in `install.claimed`. D2 built its answer on 2026-12-01, as a proposal: a person signs in and out in no role, and a refused sign-in comes from a visitor.
- [[where-the-reset-code-is-stored]] was found in A4. It blocks D4.
- [[where-the-passkey-ceremony-state-lives]] was found in A4. It blocks D1, D2 and D4. Answered by D1 on 2026-11-30, as proposed choice 24 of [[first-account-choices]]: in the server's memory, with its limits. It no longer blocks D1; D2 and D4 reuse the answer. Corrected the same day: the question stays open until Q accepts choice 24, as other questions that rest on a proposed choice do; D1 built a proposed answer. Answered for the sign-in by Q on 2026-12-01: a signed cookie ([[sign-in-options-in-a-signed-cookie]]). D1's options stay in memory, as proposed; D4 is still to decide.
- [[where-sign-in-wrong-tries-are-counted]] was found in A4. It blocks D2. D2 built a proposed answer on 2026-12-01, choices 36 to 40 of [[sign-in-choices]]: no count refuses a sign-in, and at most 10 refusals of one account are recorded in 24 hours. It stays open until Q accepts them, and no longer blocks D2.
- [[images-and-start-choices]] and [[setup-state-choices]] are proposed since 2026-11-29, apart from Q's decision on the company's name ([[company-name-before-sign-in]]). Q reviews them with the others below before step D starts.
- [[claim-choices]], [[host-tool-choices]] and [[app-shell-choices]] are proposed since 2026-11-29, apart from Q's two decisions in them ([[setup-code-wrong-try-limit]], [[open-font-licence-for-fonts]]). Q reviews them with [[database-choices]] and [[audit-log-choices]] before step D starts.
- [[company-name-before-sign-in]] was found in F1. Q decides it before E1. Q answered it on 2026-11-29: the name only for a signed-in browser. E1 built it the same day ([[setup-state]]).
- [[text-spacing-in-nsh]] was found in F1: a known gap against WCAG 2.2 AA that the app cannot close. It concerns F5 and the first release.
- [[claim-tickets-are-never-removed]] was found in C2. It concerns D1 and E1. E1 reads tickets and removes none, so it is unchanged and concerns D1. D1 removes none either, on 2026-11-30, and `claimed_by_you` reads the claiming ticket's row; it blocks nothing.
- [[docker-variants-the-install-supports]] was found in B1: rootless Docker, remapped ids and the snap package are refused. It blocks nothing in phase 2.
- [[server-route-to-the-internet]] was found in B2: the server has no route out. It concerns the phase that first calls an AI model.
- [[dev-server-for-the-app]] was found in F1: running the app against a real server needs a proxy on one origin. It concerns F2 to F4. Partly settled by B3 on 2026-11-29: an install gives the app and the API on one origin; only hot reload against a real server still needs a proxy.
- [[licences-of-the-nsh-runtime]] was found in B3: the licence file cannot cover what NSH's browser runtime holds. Q decides who asks NSH, and what the first release does until then.
- [[server-image-pinned-by-the-host-tool]] was found in B3. It concerns B5 and any install from copied files.
- [[install-proven-on-x86-64]] was found in B3. It concerns B4 and B5.
- [[how-a-server-says-setup-is-finished]] was found in E1: `next_step: null` means "no step this server knows is open". It concerns F5 and the phase that builds the last step of setup.
- [[reading-the-setup-state-is-no-use-of-the-session]] was found in E1. Q accepts or changes it before D2. Not settled before D2, which was built on 2026-12-01: `GET /api/v1/me` is a use of the session, and reading the setup state still is none.
- [[local-trial-cookies-shared-across-ports]] was found in E1: a known limit of the local trial. Q decides whether the install's words warn of it.
- [[first-account-choices]] and [[setup-code-screen-choices]] are proposed since 2026-11-30, apart from Q's three decisions of the same day ([[first-account-decisions]]). Q reviews them before phase 2 ends.
- [[install-host-name-after-the-claim]] was found in D1: the install's host name cannot change after the claim. It concerns D4 and the install guide of G2.
- [[first-admin-after-the-claim]] was found in D1: until D2 to D4, the first admin has no sign-in and no reset. It concerns D2, D4, F3 and F4. Since 2026-12-01 the account is made in the app (F3) and the server signs in and out (D2); the app's sign-in screen (F4), the emergency rule (D3) and the reset (D4) are still to come.
- [[invisible-characters-in-names-and-emails]] was found in D1. It concerns the phase that brings invites.
- [[what-to-report-to-nsh]] was found in F2: the gaps of NSH in one list, with [[text-spacing-in-nsh]] and [[licences-of-the-nsh-runtime]]. Q decides who sends it.
- [[sign-in-choices]] and [[account-screen-choices]] are proposed since 2026-12-01, apart from Q's decision of the same day ([[sign-in-options-in-a-signed-cookie]]). Q reviews them before phase 2 ends.
- [[request-limit-at-the-front]] was found in D2: the https front has no rate limit. It concerns the install guide of G2 and the first release.
- [[refusals-counted-once-an-account-has-two-passkeys]] was found in D2: the count of recorded refusals must be ordered by the account once an account can hold two passkeys. It concerns the step that first gives an account a second passkey, in phase 3 at the earliest.

## Outcome
