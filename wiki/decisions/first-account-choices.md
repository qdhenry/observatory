---
title: "The first account with a passkey: choices made in step D1"
type: decision
project: observatory
status: proposed
decided-date:
decided-by:
supersedes:
created: 2026-11-30
updated: 2026-12-02
sources:
  - crates/observatory-server/src/passkey.rs
  - crates/observatory-server/src/setup/account.rs
  - crates/observatory-server/src/http.rs
  - crates/observatory-server/src/http/setup.rs
  - crates/observatory-server/src/api.rs
  - crates/observatory-server/src/error.rs
  - crates/observatory-server/src/logging.rs
  - crates/observatory-server/src/settings.rs
  - crates/observatory-server/src/server.rs
  - crates/observatory-server/src/cli.rs
  - crates/observatory-server/tests/database/account.rs
  - Cargo.toml
  - deny.toml
  - deploy/about.toml
  - git log main..a502764
related:
  - "[[phase-2-open-points]]"
  - "[[install-guide]]"
  - "[[setup-code-screen]]"
  - "[[install-and-claim]]"
  - "[[first-account-with-a-passkey]]"
  - "[[first-account-decisions]]"
  - "[[setup-code-screen-choices]]"
  - "[[observatory-server]]"
  - "[[database]]"
  - "[[deploy]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[install-and-claim-decisions]]"
  - "[[claim-choices]]"
  - "[[setup-state-choices]]"
  - "[[audit-log-choices]]"
  - "[[database-choices]]"
  - "[[where-the-passkey-ceremony-state-lives]]"
  - "[[a-person-acting-in-no-role]]"
  - "[[claim-tickets-are-never-removed]]"
  - "[[install-host-name-after-the-claim]]"
  - "[[first-admin-after-the-claim]]"
  - "[[invisible-characters-in-names-and-emails]]"
  - "[[sign-in-and-out]]"
  - "[[account-screen]]"
  - "[[sign-in-choices]]"
  - "[[account-screen-choices]]"
  - "[[sign-in-options-in-a-signed-cookie]]"
  - "[[reset-choices]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[reset-options-held-by-two-browsers]]"
  - "[[sign-in-screen-choices]]"
  - "[[keys-and-sign-in]]"
  - "[[second-passkey-for-one-account]]"
  - "[[phase-2-choices-that-phase-3-builds-on]]"
tags:
  - server
  - passkeys
  - sign-in
  - security
  - phase-2
---

## Context

Step D1 of [[install-and-claim]] makes the first org admin's account with a passkey, in the one transaction that claims the install. Earlier decisions fix the frame:

- The plan's Approach: in one transaction the server checks the code again, creates the organisation, the person, the account, the passkey and the org admin role, marks the code used, marks steps 1 and 2 done, and signs the person in.
- Accepted choice 5 of [[install-and-claim-technical-choices]]: the passkey library is `webauthn-rs`. Q's decision 5 of [[install-and-claim-decisions]]: MPL-2.0 crates are allowed with a notice.
- [[claim-choices]] and [[setup-state-choices]], proposed: the claim ticket, the session, and their cookies. Choices 20 and 24 of [[setup-state-choices]] say how D1 starts a session and when its cookie goes.
- **Q's three decisions of 2026-11-30, accepted** ([[first-account-decisions]]): a lost race records `install.claim_lost`, and a refused passkey only a log line; synced passkeys are taken, and the claim's event records the backup flags; a browser whose answer was lost gets `claimed_by_you` and no session. They are facts here, marked as Q's.

Claude made the other choices below while building the step on 2026-11-30 ([[first-account-with-a-passkey]]). One agent built it; two others reviewed it on their own, one on the transaction, races and abuse, one on the passkey checks against section 7.1 of Web Authentication Level 3. The choices include what the reviews changed. Every row is proposed until Q accepts it, apart from the rows marked as Q's.

### How to review

The choices are in seven groups, one per sitting. Each row names the option not taken and why. Where the code gives no reason, the row says "Claude's reading".

| Sitting | Group | Choices |
| --- | --- | --- |
| 1 | The library, the relying party, and the start of `serve` | 1 to 7 |
| 2 | The options of a new passkey | 8 to 14 |
| 3 | The checks of the browser's answer | 15 to 23 |
| 4 | The state between the two requests | 24 to 31 |
| 5 | The typed fields and the account's id | 32 to 38 |
| 6 | The claim's transaction and its events | 39 to 48 |
| 7 | Error codes, logs and licences | 49 to 56 |

### Weigh these most

| # | Why |
| --- | --- |
| 24 | The state between the two requests is in the server's memory. A restart loses it, and a second server process would not see it ([[where-the-passkey-ceremony-state-lives]]) |
| 4 | `serve` refuses to start when the public address's host differs from the passkeys'. The install's host name cannot change after the claim ([[install-host-name-after-the-claim]]) |
| 32 | The three fields go with the options request. Step F3 must ask for options before the press, and the press must call the browser at once |
| 30 | While a claim runs, new options are `passkey_busy`. It closed the review's worst finding: a device could keep a passkey the server never stored |
| 37 | The account's id is made from the setup code's id, so every try of one code gives the passkey the same user handle |
| 33, 36 | Names take zero-width and direction marks, and nothing is normalised to NFC ([[invisible-characters-in-names-and-emails]]) |
| 44 | The new person acts in no role in the claim's event ([[a-person-acting-in-no-role]]) |
| 43 | The claim removes no claim ticket ([[claim-tickets-are-never-removed]]) |

## Decision

Build the first account on the 56 choices below.

### 1. The library, the relying party, and the start of `serve`

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 1 | `webauthn-rs` 0.6.2 with no feature, and `webauthn-rs-proto` at the same version for the shapes it does not re-export. Version 0.6 checks signatures with the RustCrypto crates and needs no OpenSSL, so the server stays one static program | The feature `attestation`: it serves only attested registrations, which are not used (choice 10) |
| 2 | The relying party's id is the host of `public_address`, and the one origin it takes is that address with its scheme and port. A page of a subdomain or of another port is refused | A parent domain as the id, or more origins: Claude's reading, the install has one address, and more would widen where a passkey can be made |
| 3 | The relying party's name, which a browser may show, is "Observatory" | The company's name: Claude's reading, it is typed in the same request and checked against nothing yet |
| 4 | The id of the relying party is stored with each passkey. `serve` stops at its start, and `/readyz` is not ready, when a stored passkey was made for another host. A port may change | Start anyway: a passkey works for its own host alone, so a server at another host could sign nobody in, and nobody would learn it before a sign-in. Its cost: the host name cannot change after the claim ([[install-host-name-after-the-claim]]) |
| 5 | The settings refuse a host name that browsers do not keep as written, such as a label `xn--` that is no valid Punycode. Every address they take has a relying party, and `serve` stops if one has none all the same | Let `serve` start: the passkey review found that such an address started a server that could make no passkey |
| 6 | `serve` waits at most 1 second for the database at its start to compare the hosts; a database that does not answer by then is compared by `/readyz` | Wait for the database: Claude's reading, `serve` may start before its database answers, and `/readyz` holds the same rule |
| 7 | Both refusals of `serve` end with exit status 2, as a settings file that cannot be used | Status 1, a failure: the fix is in the settings file, which the sentence names |

### 2. The options of a new passkey

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 8 | A discoverable credential is required (`residentKey` `required`), in place of the library's default | The library's default, a credential that is not discoverable: sign-in has no typed name, so the browser must find the passkey by itself |
| 9 | User verification is required | `preferred`: the passkey is the only proof of the first org admin, so the device must check the person, not only that someone touched it |
| 10 | Attestation `none` | Ask for the maker's statement: Observatory keeps no list of trusted makers, so it would be checked against nothing; synced passkeys carry none; and some browsers then ask the person for leave |
| 11 | ES256, ES384 and RS256, in that order | Ed25519: the library does not offer it |
| 12 | Any device: this one, a phone nearby, or a security key that keeps a discoverable credential | This device only: Claude's reading, a person without a platform passkey would be shut out of the first account |
| 13 | 300 seconds for the person, the library's default, which Web Authentication Level 3 recommends | — |
| 14 | The user name the browser shows is the work email; the display name is the person's name. Neither comes back, and the server checks neither in the answer | The name as the user name: Claude's reading, the email tells two people of one name apart |

### 3. The checks of the browser's answer

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 15 | Each step of section 7.1 is mapped in a table in `src/passkey.rs`, to the library or to the module. Each failure is one word of `Refused`, never a fault: no answer a client crafts makes the server answer `internal` | Map the library's errors to `internal`: a crafted answer would look like a fault of the server |
| 16 | An answer whose client data names a `topOrigin` is refused as `origin` (step 11): the server's pages are never framed | Rely on the library: it does not check it. The passkey review found the gap |
| 17 | A credential id has 1 to 1023 bytes (step 25) | The library's 0 to 4096: both reviews found that a longer id broke the database's rule and answered `internal` |
| 18 | The key's curve must fit its algorithm: ES256 on P-256, ES384 on P-384, RS256 on RSA | The library's check of the algorithm alone: the passkey review found that a key named ES256 on P-384 would pass, and could never sign in |
| 19 | A browser that says the passkey is not discoverable (`credProps.rk` is `false`) is refused with `passkey_not_discoverable`. A browser that says nothing passes | Require `credProps`: a browser that cannot make a discoverable credential fails the request itself |
| 20 | **Synced passkeys are taken. Q's decision of 2026-11-30, accepted** ([[first-account-decisions]]). The flags BE and BS go into the claim's event | Device-bound passkeys only: most Macs and iPhones would be turned away |
| 21 | A passkey whose stored form lacks the two backup flags is refused (`other`), not stored half understood | Store it: a library of another version could be misread |
| 22 | The database's rules of a credential id, its length and its uniqueness, stand behind the checks, and map to `passkey_refused` (`malformed`, `taken`) | Leave them `internal`: see choice 15 |
| 23 | A refused passkey writes one line of the log, at `WARN`, with the word of its check, and nothing the browser sent. **It records no audit event: Q's decision of 2026-11-30, accepted** | An event per refusal: Q chose the lost race alone ([[first-account-decisions]]) |

### 4. The state between the two requests

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 24 | The state waits in the server's memory (`passkey::Ceremonies`). It is lost when the server stops, and a second server process would not see it | A table: a migration, its rights and its expiry for a state of minutes. The browser, sealed by the server: a key on the server, which is a secret ([[where-the-passkey-ceremony-state-lives]]) |
| 25 | A state is kept under the SHA-256 digest of the claim ticket's token. A ticket holds one state; new options replace the earlier ones | An id of its own sent to the browser: Claude's reading, the ticket is already the browser's proof, and a browser reaches only its own state |
| 26 | A state is used once: the answer takes it out before anything is checked, so a second answer finds nothing, also when the first failed | Keep it until a claim succeeds: one set of options could be tried many times |
| 27 | A state waits 600 seconds at most, twice the browser's 300, and never past the end of the ticket or of its code. The answer says how long, in `expires_in_seconds` | Until the ticket ends, up to 30 minutes, as the first build had: a challenge would outlive its prompt by much |
| 28 | At most 32 states wait at once; one more for another ticket is `passkey_busy` | No bound: the memory they take would have none |
| 29 | New options drop the states of every other setup code, since only one is open; a claim that commits drops every state | Keep them until they expire: the transaction review found that the states of dead tickets filled the store, and they hold what other people typed |
| 30 | While a claim runs, new options, and an answer for which no options wait, are `passkey_busy` | Allow them: the transaction review found that new options during a claim made a second passkey of the same user handle, which the device kept in place of the one the claim stored |
| 31 | A browser asks for new options when fewer than 300 seconds are left (the module's rule for step F3) | Ask once: the person may take longer than the options last |

### 5. The typed fields and the account's id

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 32 | The name, the work email and the company's name go with the options request. The second request takes no typed field; the claim writes what the state holds | The fields with the passkey: they are fixed inside the passkey, so a field refused after it was made would leave a passkey on the device for an account that never came to be |
| 33 | A name and a company's name are a `plain_name`, as the database's domain is: 1 to 200 characters without white space at the ends, and none a control character, a line or paragraph separator, or a character that turns the direction of text. Zero-width joiners and direction marks pass | Refuse every invisible character: Claude's reading, names in several scripts need joiners. Open ([[invisible-characters-in-names-and-emails]]) |
| 34 | A work email has at most 254 characters, exactly one `@` with text on both sides, no white space and none of those characters, as the rule `person_email_has_its_form` asks; and also a dot after the `@`, and no part that starts or ends with a dot or has two in a row | The database's rule alone: its comment says the server checks more. The full grammar of RFC 5322: Claude's reading, it takes forms no work email has |
| 35 | Each field has its own error code, checked in the order name, email, company | One code for the form: the person could not tell which field to mend |
| 36 | Nothing is normalised: the fields are stored as typed, without white space at the ends | NFC: Claude's reading, the database's rules do not ask for it. It matters for the uniqueness of emails once invites exist ([[invisible-characters-in-names-and-emails]]) |
| 37 | The account's id is the first 16 bytes of the SHA-256 of a fixed text and the setup code's id, as a UUID of version 8. Every ticket of one code gives the passkey the same user handle | The ticket's id, as the first build had: a second ticket of the same code would leave a second passkey on the device. A random id per set of options: the same |
| 38 | The body of the options request is at most 8 KiB, and of a passkey at most 32 KiB, each on its own route | One limit: 1 KiB, the claim's, is too small for a passkey, and 32 KiB is far more than three fields need |

### 6. The claim's transaction and its events

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 39 | One transaction at READ COMMITTED, in the plan's order, that waits at most 5 seconds for a lock. A claim that waits longer is `passkey_busy` and writes nothing | A stricter level: Claude's reading, the lock of the code orders the claims, and the test of two claims at once proves it |
| 40 | Once its transaction has begun, a claim runs to its end in a task of its own, also when the browser goes away | End with the request: the code asks that a claim commits or rolls back as a whole, and that what follows it (dropping the states, recording a lost race) runs too. Step C1's checked try follows the same rule ([[claim-choices]]) |
| 41 | The passkey is checked before the transaction, so a refused passkey takes no lock | Check it inside: Claude's reading, a bad answer would hold the code's lock, and tries of the code would wait |
| 42 | Both steps of `Step::ALL` are marked done and the session started in the transaction; the session's cookie is set, and the claim ticket's cleared, after the commit | The cookies before the commit: a rolled-back claim would leave the browser a cookie for no session |
| 43 | The claim removes no claim ticket. The tickets of the used code stop being valid, as their code is used | Remove the code's tickets: `claimed_by_you` (choice 47) reads the claiming ticket's row ([[claim-tickets-are-never-removed]]) |
| 44 | `install.claimed` comes from the new person, through the API, in no role. Its target is the account; its facts are the ids of the code, the ticket, the organisation, the passkey, the grant and the session, the word `role` (`org_admin`), the number `algorithm`, and the flags `emergency`, `backup_eligible` and `backed_up` | Acting as `org_admin`: the person acted by the proof of the setup code, and the role is what the act gave them ([[a-person-acting-in-no-role]]) |
| 45 | `install.claimed` and `install.claim_lost` are flagged by the claim, not marked always flagged in the database | Always flagged: Claude's reading, that needs a migration to change the database's rule, and each action has one place that records it |
| 46 | **A lost race records `install.claim_lost`. Q's decision of 2026-11-30, accepted.** Only a claim whose passkey passed and whose transaction then found the install claimed; on the pool after the rollback; from a visitor; its target the ticket, its fact the code's id | Both races and refused passkeys, or neither: [[first-account-decisions]] |
| 47 | **A browser whose answer was lost gets `claimed_by_you`, and no session. Q's decision of 2026-11-30, accepted.** It is the ticket that `install.claimed` names, within its own 30 minutes; every other ticket gets `already_claimed` | Leave it `already_claimed`: [[first-account-decisions]] |
| 48 | A request without the cookie of a claim ticket is refused before anything is read but its body; one with a cookie but no ticket costs one statement | Read the database first: a caller without a ticket could make the server work for nothing |

### 7. Error codes, logs and licences

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 49 | Nine codes, with the statuses of the codes they resemble: `claim_ticket_expired` 403; `name_malformed`, `email_malformed`, `organisation_name_malformed` 422; `passkey_expired` 410; `passkey_refused` 403; `passkey_not_discoverable` 422; `passkey_busy` 503; `claimed_by_you` 409 | — |
| 50 | One code, `passkey_refused`, for every failed check; the check's word goes to the log only | A code per check: Claude's reading, the person does the same for each (try again, or another device), and the sentence names it |
| 51 | `passkey_not_discoverable` is a code of its own | Fold it into `passkey_refused`: its fix differs, a device that can keep the passkey |
| 52 | `claim_ticket_expired` covers a missing, an unknown and an expired ticket alike | Tell them apart: the fix is the same, typing the setup code again |
| 53 | No line of the passkey library or its crypto crate is written, at any level (the targets that start with `webauthn` and `crypto_glue`) | The global level alone: at `debug` and `trace` the library writes the challenge, its state and the browser's whole answer, and its warnings quote parts of an answer |
| 54 | The typed fields, the state, the new passkey and the request types hide themselves from `Debug` | — |
| 55 | Five MPL-2.0 crates are compiled into the server, and a sixth, the software passkey, is used by the tests only. Each has its exception with its exact version in `deny.toml` and its line in `THIRD-PARTY-NOTICES.md`; each of the five that the server compiles has its table in `deploy/about.toml`. The test crate's table was removed on 2026-11-30, as `cargo-about` warned about it | — (Q's decision 5 of [[install-and-claim-decisions]], and the rule of the project's `CLAUDE.md`) |
| 56 | The tests create the account with `webauthn-authenticator-rs` and its feature `softpasskey`, in memory, through the routes | A browser in each test: Claude's reading, the gate would need a browser, and the browser test of the installed product is step G1 |

## Options considered

Each row above names the option not taken for that choice. Two options concern the step as a whole:

| Option | Why not |
| --- | --- |
| Write the checks of Web Authentication here | Q's decision 5 of [[install-and-claim-decisions]] chose a proven library for the part that guards the first admin account |
| One request for step 2: the fields and the passkey together | The passkey must exist before the request, and a field refused after it was made would leave it on the device (choice 32) |

## Rows that Q accepted

On 2026-12-03 Q accepted, as written, rows 4 (the host is fixed at the claim), 8, 9 and 12 (the passkey rules), 24 (a new passkey's options wait in memory), 33, 34 and 36 (what a name and an email may hold) ([[phase-2-choices-that-phase-3-builds-on]]). Q chose to accept the rows that the question page names, so that phase 3's contract (step A3 of [[keys-and-sign-in]]) could be written; Q did not read the other rows, and every other row of this page stays `proposed`. The page's status stays `proposed` because not all its rows are accepted.

## Consequences

- The work is recorded in [[first-account-with-a-passkey]]. The server is described in [[observatory-server]], the stored passkey in [[database]], and the licence file in [[deploy]].
- Q reviews these choices before phase 2 ends, with [[setup-code-screen-choices]] and the proposed choices of the earlier steps.
- If a choice changes, the steps that build on it change first: 24 to 31 affect D2 and D4, which reuse `passkey::Ceremonies`; 32 and 31 affect F3; 4 affects D4 and the install guide of G2; 43 to 47 affect D2.
- Three open questions come from these choices: [[install-host-name-after-the-claim]], [[first-admin-after-the-claim]] and [[invisible-characters-in-names-and-emails]]. [[where-the-passkey-ceremony-state-lives]] is answered once Q accepts choice 24; until then it stays open.
