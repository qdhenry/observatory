---
title: "The first account, made with a passkey"
type: work-item
project: observatory
status: done
plan: "[[install-and-claim]]"
owner: Q
started: 2026-11-30
finished: 2026-11-30
refs:
  - 6bc573e
  - e420cce
  - 57f2ec9
  - a502764
  - crates/observatory-server/src/passkey.rs
  - crates/observatory-server/src/setup/account.rs
  - crates/observatory-server/src/http.rs
  - crates/observatory-server/src/http/setup.rs
  - crates/observatory-server/src/api.rs
  - crates/observatory-server/src/error.rs
  - crates/observatory-server/src/audit.rs
  - crates/observatory-server/src/logging.rs
  - crates/observatory-server/src/settings.rs
  - crates/observatory-server/src/server.rs
  - crates/observatory-server/src/cli.rs
  - crates/observatory-server/tests/database/account.rs
  - Cargo.toml
  - deny.toml
  - deploy/about.toml
  - THIRD-PARTY-NOTICES.md
  - app/wording.ts
  - app/wording.test.ts
  - app/api/generated/AccountOptionsRequest.ts
  - app/api/generated/AccountOptions.ts
  - app/api/generated/AccountRequest.ts
  - app/api/generated/AccountAnswer.ts
created: 2026-11-30
updated: 2026-11-30
sources:
  - crates/observatory-server/src/passkey.rs
  - crates/observatory-server/src/setup/account.rs
  - crates/observatory-server/src/http.rs
  - crates/observatory-server/src/http/setup.rs
  - crates/observatory-server/src/api.rs
  - crates/observatory-server/src/error.rs
  - crates/observatory-server/src/audit.rs
  - crates/observatory-server/src/logging.rs
  - crates/observatory-server/src/settings.rs
  - crates/observatory-server/src/server.rs
  - crates/observatory-server/src/cli.rs
  - crates/observatory-server/tests/database/account.rs
  - Cargo.toml
  - Cargo.lock
  - deny.toml
  - deploy/about.toml
  - THIRD-PARTY-NOTICES.md
  - app/wording.ts
  - app/wording.test.ts
  - git log main..a502764
related:
  - "[[install-and-claim]]"
  - "[[first-account-choices]]"
  - "[[first-account-decisions]]"
  - "[[setup-code-screen]]"
  - "[[setup-code-screen-choices]]"
  - "[[observatory-server]]"
  - "[[database]]"
  - "[[app]]"
  - "[[deploy]]"
  - "[[back-end-gate]]"
  - "[[setup-codes-and-claim]]"
  - "[[claim-choices]]"
  - "[[setup-state]]"
  - "[[setup-state-choices]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[install-and-claim-decisions]]"
  - "[[where-the-passkey-ceremony-state-lives]]"
  - "[[a-person-acting-in-no-role]]"
  - "[[claim-tickets-are-never-removed]]"
  - "[[install-host-name-after-the-claim]]"
  - "[[first-admin-after-the-claim]]"
  - "[[invisible-characters-in-names-and-emails]]"
  - "[[nsh-passkey-user-activation]]"
  - "[[install-proven-on-x86-64]]"
  - "[[ci-paused-on-github]]"
  - "[[sign-in-and-out]]"
  - "[[account-screen]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[images-and-start-choices]]"
  - "[[images-and-start]]"
tags:
  - server
  - setup
  - passkeys
  - sign-in
  - phase-2
---

## What was done

The first org admin's account can now be made through the API. A browser that holds a claim ticket asks for the options of a passkey with three fields, makes the passkey, and sends it. The server checks the passkey and claims the install in one transaction, which also signs the person in. This carries out step D1 of the [[install-and-claim|phase 2 plan]]. The server is described in [[observatory-server]], the stored passkey in [[database]], and the licence file in [[deploy]]. The builder's design choices are proposed in [[first-account-choices]]. Q's three decisions of 2026-11-30 are facts here, not proposals ([[first-account-decisions]]).

Step 2's own screen is step F3, and is still a placeholder. So a person cannot make the account in the app yet: today only the tests and the end-to-end run below have used the two routes.

**The two routes** (`src/http/setup.rs`, `src/api.rs`).

| Route | Body, and its limit | Answer |
| --- | --- | --- |
| `POST /api/v1/setup/account/options` | `{"name":"…","email":"…","organisation_name":"…"}`, at most 8 KiB, and the claim ticket's cookie | 200 `{"options":{…},"expires_in_seconds":…}`. `options` is the `publicKey` member of `navigator.credentials.create`, in the JSON form of Web Authentication Level 3 |
| `POST /api/v1/setup/account` | `{"credential":{…}}`, what `PublicKeyCredential.toJSON()` gives, at most 32 KiB, and the claim ticket's cookie | 200 `{"session_expires_in_seconds":604800}`. The answer sets the session's cookie and clears the claim ticket's |

The three fields go with the first request, not the second. The browser shows the name and the email when a person picks a passkey, and they are fixed inside the passkey when it is made. A field refused after the passkey was made would leave a passkey on the device for an account that never came to be. The claim writes the fields that the state of the options holds.

**The passkey** (`src/passkey.rs`). The library is `webauthn-rs` 0.6.2, with no feature and no OpenSSL.

| Part | What was built |
| --- | --- |
| The relying party | Its id is the host of `[server] public_address`. The one origin it takes is that address, with its scheme and port |
| The options | A discoverable credential and user verification, both required; attestation `none`; ES256, ES384 and RS256, in that order; any device; 300 seconds for the person |
| The checks | Each step of section 7.1 of Web Authentication Level 3, as the module's table maps them. Four are the module's own, as the library lacks them: no `topOrigin`; a credential id of 1 to 1023 bytes; the key's curve fits its algorithm (ES256 on P-256, ES384 on P-384, RS256 on RSA); and a browser that says the passkey is not discoverable (`credProps.rk` is `false`) is refused |
| A refusal | One word of `Refused`, never a fault: no answer a client crafts makes the server answer `internal`. The database's two rules of a credential id stand behind the checks as refusals too |
| Synced passkeys | Taken, by Q's decision of 2026-11-30. The claim's event records the backup flags ([[first-account-decisions]]) |
| The stored form | `{"form":1,"relying_party_id":"…","library":"webauthn-rs 0.6","passkey":{…}}` in `passkey.credential`. No migration was needed ([[database]]) |

**The state between the two requests** (`passkey::Ceremonies`, `setup::account::Ceremonies`). It waits in the server's memory, under the SHA-256 digest of the claim ticket's token, so a browser reaches only its own. It is used once. It waits at most 600 seconds, never past the end of the ticket or of its setup code. At most 32 states wait at once. New options drop the states of every other setup code, and a claim that commits drops every state. While a claim runs, new options, and an answer for which no options wait, get `passkey_busy`. A restart of the server loses the states. This proposes an answer to [[where-the-passkey-ceremony-state-lives]], which stays open until Q accepts it.

**The account's id.** It is made from the setup code's id: the first 16 bytes of the SHA-256 of a fixed text and the code's id, as a UUID of version 8. Every ticket of one code gives the passkey the same user handle. A device keeps one passkey per relying party and user handle, so a second try replaces the first on the device and leaves none for an account that does not exist.

**The claim's transaction** (`src/setup/account.rs`), at READ COMMITTED, waiting at most 5 seconds for a lock:

1. Lock the setup code through the ticket; the ticket must still be valid and its code open.
2. Check that the install is not claimed.
3. Write the organisation, the person, the account with its emergency mark, the passkey, and the grant of `org_admin`.
4. Mark the code used, and both steps of `Step::ALL` done.
5. Start the session.
6. Record `install.claimed`.
7. Commit.

A failure at any step writes nothing, and the code still works with the same ticket. The options are used up all the same. Once its transaction has begun, a claim runs to its end in a task of its own, also when the browser goes away. The session's cookie is set, and the claim ticket's cleared, after the commit.

**The audit events.**

| Event | When | What it holds |
| --- | --- | --- |
| `install.claimed` | Inside the claim's transaction | From the new person, through the API, in no role. Target: the account. Facts: the ids of the setup code, the claim ticket, the organisation, the passkey, the role grant and the session; the word `role` (`org_admin`); the number `algorithm`; the flags `emergency`, `backup_eligible` and `backed_up`. Flagged |
| `install.claim_lost` | On the pool, after the rollback of a claim whose passkey passed and which then found the install claimed | From a visitor, through the API. Target: the claim ticket. Fact: the setup code's id. Flagged. Q's decision of 2026-11-30 |

Every other refusal records no event. A refused passkey is one line of the log, at `WARN`, with the word of its check. The new person acts in no role in `install.claimed`, which answers [[a-person-acting-in-no-role]] for this step.

**A lost answer.** A browser whose claim won but whose answer was lost still holds its claim ticket. Within that ticket's 30 minutes both routes answer it `claimed_by_you`, and give no session again. Every other ticket gets `already_claimed`. Q's decision of 2026-11-30.

**`serve` at its start** (`src/server.rs`, `src/cli.rs`). It stops, with exit status 2, when no relying party can be made from `public_address`, and when the stored passkeys were made for another host. It waits at most 1 second for the database to compare them; `/readyz` compares them too, and is not ready while they differ. The settings now refuse a host name that browsers do not keep as written, such as `xn--a.example`. A port may change; a host may not ([[install-host-name-after-the-claim]]).

**The log** (`src/logging.rs`). No line of the passkey library or its crypto crate is written, at any level: at `debug` and `trace` the library writes the challenge, its state and the browser's whole answer.

**Nine new error codes** (`src/error.rs`): `claim_ticket_expired`, `name_malformed`, `email_malformed`, `organisation_name_malformed`, `passkey_expired`, `passkey_refused`, `passkey_not_discoverable`, `passkey_busy` and `claimed_by_you`. The server's list has 22 codes (was 13 until 2026-11-30). Each has its sentence in `app/wording.ts`. [[observatory-server]] gives each one's status and when it comes.

**Licences.** Five crates under MPL-2.0 are compiled into the server: `webauthn-rs`, `webauthn-rs-core`, `webauthn-rs-proto`, `webauthn-attestation-ca` and `crypto-glue`. A sixth, `webauthn-authenticator-rs`, the software passkey, is used by the tests only. Each has its exception in `deny.toml` with its exact version, and its line in `THIRD-PARTY-NOTICES.md`, which the script wrote. Each of the five that the server compiles has its table in `deploy/about.toml`. The test crate had one too until 2026-11-30, when one of the day's four small fixes removed it: `cargo-about` leaves that crate out, and warns about a table for a crate it does not see. `Cargo.lock` holds no OpenSSL crate.

## Changes

Committed on the branch `integrate-d1-f2`: `6bc573e` (the first build), `e420cce` (the reviews' fixes and Q's three answers), the merge `57f2ec9`, and `a502764` (the joining with step F2).

| File | Change |
| --- | --- |
| `src/passkey.rs` | New. `RelyingParty`, `Registration`, `NewPasskey` and its stored form, `Refused`, `Ceremonies`, `relying_party_ids`, and the table of section 7.1 |
| `src/setup/account.rs` | New. The typed fields, the account's id, the two functions of the routes, the claim's transaction, the events |
| `src/http.rs`, `src/http/setup.rs` | The two routes with their body limits, before the layers, inside the check of the address; `/readyz` compares the passkeys' host; the log line of a refused passkey |
| `src/api.rs` | `AccountOptionsRequest`, `AccountOptions`, `AccountRequest`, `AccountAnswer`, each with the derive line for TypeScript |
| `src/error.rs` | Nine codes; two rules of the credential id in `RULES` |
| `src/audit.rs` | The action `install.claim_lost` |
| `src/logging.rs` | The passkey library's lines turned off |
| `src/settings.rs` | A host that browsers do not keep as written is refused |
| `src/server.rs`, `src/cli.rs` | `serve` stops without a relying party, or when the passkeys' host differs |
| `src/setup.rs`, `src/setup/ticket.rs`, `src/lib.rs` | The modules `account` and `passkey`; shared helpers made visible to the crate |
| `tests/database/account.rs` | New. 27 database tests |
| `tests/database/claim.rs`, `main.rs` | Shared helpers |
| `Cargo.toml`, `crates/observatory-server/Cargo.toml`, `Cargo.lock` | `webauthn-rs`, `webauthn-rs-proto`, and `webauthn-authenticator-rs` for the tests |
| `deny.toml`, `deploy/about.toml`, `THIRD-PARTY-NOTICES.md` | The six MPL-2.0 crates |
| `app/api/generated/` | The four new types, and the new codes |
| `app/wording.ts`, `app/wording.test.ts` | A sentence for each new code, rewritten under step F2's rules in `a502764`, and a test of them |

## Verification

- **The plan's check: a test with a software passkey creates the account; when any part fails, nothing is written and the code still works. Met, with Q's one exception.** `a_software_passkey_creates_the_account_through_the_routes_and_signs_the_person_in` makes the account through both routes. `a_failure_at_each_statement_of_the_claim_writes_nothing_and_the_code_still_works` makes each of the claim's nine statements fail in turn (the organisation, the person, the account, the passkey, the role grant, the code, the steps, the session, the event), and `a_failure_at_the_commit_...` the commit. Each time the answer is `internal`, nothing is claimed, a replay gets `passkey_expired`, and the code then works with the same ticket. The one exception is Q's: a claim that loses the race records `install.claim_lost` ([[first-account-decisions]]).
- **The software passkey** is `webauthn-authenticator-rs` with its feature `softpasskey`, called in memory. It keeps no discoverable credential, so the tests' browser asks it for an ordinary one. The server cannot tell the difference; a real browser's `credProps` is tested on its own.
- **Step C2's check, finished here:** `two_claims_at_the_same_moment_with_two_tickets_of_one_code_make_exactly_one_account`. The test holds the lock of the code until both claims wait for it.
- **Beyond the check**, the 27 tests of `tests/database/account.rs` prove:
  - the options ask for a discoverable passkey on the install's address, for the account of the ticket's code;
  - on https the claim sets the cookies with `Secure` and the `__Host-` prefix;
  - a real browser's `toJSON()`, with members the server does not use, is taken;
  - each field that breaks its rules has its code and keeps no options; white space at the ends is dropped; the server takes a field only when the database's rule does;
  - no valid ticket, or a code replaced, expired or cancelled, gives neither options nor an account;
  - an answer is used once; options belong to one ticket;
  - older options, another origin, another relying party, no check of the person, an algorithm not offered, an unreadable key, a `topOrigin`, a credential id out of bounds and a curve of another algorithm are refused;
  - each route limits its body and checks the address;
  - a claim that waits more than 5 seconds for the code's lock answers `passkey_busy` and writes nothing;
  - while a claim runs, options and answers without options are `passkey_busy`, and `already_claimed` after it;
  - the states of a replaced code keep no room; a claim drops every state, and a ticket that comes later records no lost claim;
  - a lost answer is `claimed_by_you` for the claiming ticket alone, within its 30 minutes;
  - the passkeys keep their host, and a server of another host is refused at its start and is not ready;
  - a caller with a cookie but no ticket costs each route one statement;
  - neither the log nor the audit log holds a typed value, a challenge, a credential or a token.
- **The library's log lines:** a unit test of `src/logging.rs` writes lines of each of its targets at every level, and none is written.
- **Counts on the joined branch, as the coordinator relayed them:** the full gate passed on Q's Mac and, through `./scripts/gate-in-linux.sh`, in an `ubuntu:24.04` container on Linux for arm64: 665 cargo tests, 13 in the step of the generated types, 179 app tests and 237 self-tests of the scripts (was 613, 9, 100 and 215 after steps B3 and E1).
- **The final gate, after the four small fixes of 2026-11-30**, as the coordinator relayed it: the full gate (`./scripts/lint.sh`) passed on Q's Mac and, through `./scripts/gate-in-linux.sh`, in an `ubuntu:24.04` container on Linux for arm64: 665 cargo tests, 13 in the step of the generated types, 179 app tests and 239 self-tests of the scripts (41 of the suppression check, 52 of the licence check, 23 of the licence texts' check, 20 of `html_to_text.py`, 13 of `merge_images.py`, 16 of `fetch_image.py`, 5 of the shell scripts, 25 of the generated types' check, 44 of the database script). x86-64 is not proven.
- **End to end, in a real local install on Q's Mac**, as the coordinator relayed it: after step 1's screen took the printed code, the joining agent drove a browser with a virtual authenticator through the DevTools protocol and called the two routes. The account was made; the page landed on the vault page with the company's name in the bar; `observatory status` said the install is claimed, and `observatory setup-code` refused.
- **Not verified:** no passkey of a real device (Touch ID, a phone, a security key) has been sent to these routes. Step F3 builds the screen that will. x86-64 is not proven, as for A4 ([[install-proven-on-x86-64]]). CI is paused ([[ci-paused-on-github]]).

### How it was built and reviewed

One agent built D1 in a git worktree of its own, while another built step F2 ([[setup-code-screen]]). Two agents reviewed D1 on their own: one on the transaction, races and abuse, one on the passkey checks against section 7.1 of Web Authentication Level 3. Their reports are not kept in the repository; the defects are as the coordinator relayed them on 2026-11-30. The builder fixed them in `e420cce`.

| # | Review | Defect | Fix |
| --- | --- | --- | --- |
| 1 | Transaction | New options during a running claim could leave the device with a passkey the server never stored: a second passkey of the same user handle replaced the first on the device | While a claim runs, new options get `passkey_busy` |
| 2 | Transaction | The states of dead tickets filled the store | New options drop the states of every other setup code; a commit drops every state; a state waits 600 seconds at most |
| 3 | Both | An oversized credential id became `internal` | The module refuses a credential id outside 1 to 1023 bytes; the database's two rules of a credential id map to `passkey_refused` |
| 4 | Passkey | A `public_address` that the relying party refuses let the server start | The settings refuse such a host; `serve` stops with exit status 2 |
| 5 | Passkey | The key's curve was not tied to its algorithm | ES256 on P-256, ES384 on P-384, RS256 on RSA |
| 6 | Passkey | `topOrigin` was not checked | An answer with one is refused as `origin` |

The same commit also:

- made the account's id from the setup code's id (was the claim ticket's id until 2026-11-30), so a new ticket of the same code replaces the passkey on the device too;
- limited a state to 600 seconds (was until the end of the ticket, up to 30 minutes, until 2026-11-30);
- stored each passkey with the mark of its form and its relying party's id, and made `serve` and `/readyz` compare that id with the public address;
- built Q's three answers: `install.claim_lost`, the backup flags in `install.claimed`, and `claimed_by_you` ([[first-account-decisions]]);
- made a caller without a ticket cost each route one statement.

### Joined with step F2

A further agent joined the two branches (`57f2ec9`, `a502764`). Git merged them without a conflict, and the gate passed on the merged tree. What the two steps broke in each other was wording, and one rule held by hand on two sides:

- D1's nine sentences were rewritten under F2's wording rules: a field's code names step 2's button, "Create a passkey"; a passkey's code names "Try again"; `claimed_by_you` promises no sign-in, which step D2 builds. A test in `app/wording.test.ts` holds them to it.
- The server now reads a typed setup code as widely as the app cleans it, and both sides test against `app/api/setup-code-reading.json` ([[setup-code-screen]]).
- `scripts/gate-in-linux.sh` works from a git worktree ([[back-end-gate]]).

### The four small fixes of 2026-11-30

After the joining, four small faults were fixed in the working tree before the final gate. They are as the coordinator relayed them, and as the files read:

| # | Fault | Fix |
| --- | --- | --- |
| 1 | The host tool printed that a setup code "works once". A correct code is not used up when it is typed: it works until step 2 makes the first account, within its 24 hours | It prints "works until the first account is made, and at most until <time> UTC" (`crates/observatory-cli/src/start.rs`). `scripts/test-install.sh` reads the code only from a line in those words, and hides any printed code of the form `XXXX-XXXX`, whatever words follow it |
| 2 | After the claim, the host tool's and the server's sentences sent the person to a sign-in, which step D2 builds | They say that the first org admin's account exists, that admin's passkey is the only way in, and a reset of that admin comes with a later version: `observatory setup-code` (`running.rs`), the end of `observatory install` on a claimed install (`start.rs`, without the reset), and `observatory-server admin setup-code` (`src/cli/admin.rs`, naming `observatory reset-admin`) ([[observatory-cli]]) |
| 3 | `cargo-about` warned about the table of `webauthn-authenticator-rs` in `deploy/about.toml`, a crate that only tests use | The table is gone; `deny.toml` keeps its exception. The self-test of `deploy/about.toml` is split in two: MPL-2.0 is allowed only for crates the policy allows it for, and a table exists for each MPL-2.0 crate that a program compiles and for no other ([[deploy]]) |
| 4 | The self-test of the test database script failed under load: the age of leftover containers was measured on this machine's clock, to the second | `scripts/with-test-database.py` measures the age on Docker's own clock (`docker info`), to the nanosecond, and removes nothing when Docker cannot tell its time. The self-test fakes Docker's clock, so it no longer depends on the machine's load. By the coordinator's report, the builder ran it 25 times under load and in pairs; the old timing tests failed 5 of 5 under the same load ([[back-end-gate]]) |

## Deviations from the plan

- **The three fields go with the options request**, not with the passkey. The plan's Approach did not say which request carries them.
- **The state between the two requests is in memory.** The plan left it open ([[where-the-passkey-ceremony-state-lives]]). Proposed, with its limits: a restart loses it, and a second server process would not see it.
- **The account's id is made from the setup code's id**, so every try of one code gives the same user handle.
- **A lost race records `install.claim_lost`**, the one stated exception to "when any part fails, nothing is written", by Q's decision ([[first-account-decisions]]).
- **A new error code, `claimed_by_you`**, for a browser whose answer was lost, by Q's decision.
- **`serve` refuses to start when the host differs from the passkeys'**, and the settings refuse more host names. Not in the plan. It means the install's host name cannot change after the claim ([[install-host-name-after-the-claim]]).
- **The passkey checks go beyond the library**: `topOrigin`, the credential id's length, the curve, and `credProps.rk`.
- **No migration.** `passkey.credential` holds a JSON form with a version mark; the database's rules already existed.
- **The claim removes no claim ticket.** The tickets of the used code stop being valid, as their code is used. `claimed_by_you` needs the claiming ticket's row ([[claim-tickets-are-never-removed]]).

## Follow-ups

- Q reviews [[first-account-choices]] before the phase ends.
- New open questions from this step: [[install-host-name-after-the-claim]], [[first-admin-after-the-claim]] and [[invisible-characters-in-names-and-emails]].
- The plan holds notes for F3, D2, D3, D4 and G1 that this step shapes.
- Fixed on 2026-11-30: the doc comment of `Action::InstallClaimed` in `src/audit.rs` lists `backup_eligible` and `backed_up` among the event's facts. The follow-up read, until 2026-11-30: "The doc comment of `Action::InstallClaimed` in `src/audit.rs` lists the event's facts without `backup_eligible` and `backed_up`, which the claim records. `src/setup/account.rs` has the full list. A fix for the next change to the server's code."
- Owed: a run on an x86-64 machine ([[install-proven-on-x86-64]]).
