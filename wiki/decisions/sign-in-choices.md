---
title: "Sign in and out: choices made in step D2"
type: decision
project: observatory
status: proposed
decided-date:
decided-by:
supersedes:
created: 2026-12-01
updated: 2026-12-02
sources:
  - crates/observatory-server/src/sign_in.rs
  - crates/observatory-server/src/passkey.rs
  - crates/observatory-server/src/http.rs
  - crates/observatory-server/src/http/sign_in.rs
  - crates/observatory-server/src/api.rs
  - crates/observatory-server/src/error.rs
  - crates/observatory-server/src/audit.rs
  - crates/observatory-server/src/cookie.rs
  - crates/observatory-server/src/session.rs
  - crates/observatory-server/tests/database/sign_in.rs
  - Cargo.toml
  - app/wording.ts
  - git log fc64453..0aad729
related:
  - "[[phase-2-open-points]]"
  - "[[install-and-claim]]"
  - "[[sign-in-and-out]]"
  - "[[sign-in-options-in-a-signed-cookie]]"
  - "[[account-screen]]"
  - "[[account-screen-choices]]"
  - "[[observatory-server]]"
  - "[[database]]"
  - "[[first-account-choices]]"
  - "[[first-account-decisions]]"
  - "[[setup-state-choices]]"
  - "[[audit-log-choices]]"
  - "[[setup-code-wrong-try-limit]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[where-sign-in-wrong-tries-are-counted]]"
  - "[[where-the-passkey-ceremony-state-lives]]"
  - "[[a-person-acting-in-no-role]]"
  - "[[request-limit-at-the-front]]"
  - "[[refusals-counted-once-an-account-has-two-passkeys]]"
  - "[[first-admin-after-the-claim]]"
  - "[[reading-the-setup-state-is-no-use-of-the-session]]"
  - "[[emergency-rule]]"
  - "[[emergency-rule-and-reset-decisions]]"
  - "[[emergency-rule-choices]]"
  - "[[reset-choices]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[sign-in-screen]]"
  - "[[sign-in-screen-choices]]"
  - "[[keys-and-sign-in]]"
  - "[[sign-in-test-and-turning-single-sign-on-on]]"
  - "[[single-sign-on-people-accounts-roles-and-sessions]]"
  - "[[second-passkey-for-one-account]]"
  - "[[phase-2-choices-that-phase-3-builds-on]]"
tags:
  - server
  - passkeys
  - sign-in
  - security
  - audit
  - phase-2
---

## Context

Step D2 of [[install-and-claim]] signs a person in with a passkey and out again, and tells a browser who is signed in. Earlier decisions fix the frame:

- The plan's "Sign-in and the emergency rule": a passkey signs the person in with no typed name; sessions are kept in the database; while single sign-on works, the emergency account needs a recovery code too.
- [[setup-state-choices]], proposed: the session, its cookie, and that a session starts only after every proof.
- [[first-account-choices]], proposed: the module `passkey`, the stored form of a passkey, and one log word per refusal.
- **Q's decision of 2026-11-30, accepted** ([[first-account-decisions]]): synced passkeys are taken.
- **Q's decision of 2026-11-29, accepted** ([[setup-code-wrong-try-limit]]): no limit that lets one person keep the rightful person out.
- **Q's decision of 2026-12-01, accepted** ([[sign-in-options-in-a-signed-cookie]]): the state of a sign-in's options lives in a signed cookie. It is a fact here, marked as Q's.

Claude made the other choices below while building the step on 2026-11-30 and 2026-12-01 ([[sign-in-and-out]]). One agent built it; two cold reviews read it, one for concurrency and one for external boundaries; Q's decision was built in `8f4f9a5`. The choices include what the reviews changed. Every row is proposed until Q accepts it, apart from the rows marked as Q's.

### How to review

The choices are in seven groups, one per sitting. Each row names the option not taken and why. Where the code gives no reason, the row says "Claude's reading".

| Sitting | Group | Choices |
| --- | --- | --- |
| 1 | The routes and their bodies | 1 to 7 |
| 2 | The options of a sign-in | 8 to 13 |
| 3 | The state between the two requests | 14 to 21 |
| 4 | The checks of the browser's answer | 22 to 28 |
| 5 | The transaction and the session | 29 to 35 |
| 6 | Wrong tries, the emergency rule and the events | 36 to 45 |
| 7 | Error codes, logs and tests | 46 to 52 |

## Decision

### 1. The routes and their bodies

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 1 | Four routes: `POST /api/v1/sign-in/options`, `POST /api/v1/sign-in`, `GET /api/v1/me` and `POST /api/v1/sign-out` | One request for a sign-in: the browser needs the challenge before it can answer |
| 2 | The requests for options and for a sign-out take the body `{}` (`NoFields`), at most 64 bytes. A field of any name is refused | No body at all: Claude's reading, every `POST` of the API then has one JSON form and one reader |
| 3 | A sign-in's answer is at most 16 KiB, on its own route. Its largest form is under 6 KiB; the rest is room for extension outputs that a browser adds unasked | The 32 KiB of a new passkey: Claude's reading, an assertion is smaller, and the limit should sit near what the route needs |
| 4 | The sign-in and the sign-out take `POST` alone | `GET` for the sign-out: a link or an image on another site's page would sign a person out |
| 5 | A sign-out answers 204 with the session's cookie cleared, also when the browser had no session or one that was gone already | An error for no session: the person who asked to sign out is signed out either way |
| 6 | `GET /api/v1/me` answers the person's name, work email, the company's name and the roles they hold, in the order of the roles' names. It is a use of the session | Reading without a use: this is the route that acts for the person, and a use keeps the session alive 12 more hours ([[reading-the-setup-state-is-no-use-of-the-session]]) |
| 7 | Options are given before the claim too; every answer is then refused | Refuse options before the claim: Claude's reading, that would cost a statement for each request, and since choice 14 a request for options reads nothing from the database |

### 2. The options of a sign-in

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 8 | `allowCredentials` is empty: the browser offers every passkey it holds for the install | A list of credential ids: a sign-in has no typed name, and a visitor would learn the ids |
| 9 | User verification is required | Preferred: the passkey is the only proof of the person, so the device must check them |
| 10 | The browser gives the person 300 seconds (`passkey::TIMEOUT`), and the options work for 600 (`passkey::LIFETIME`), as for step D1. The page holds options from the moment the sign-in screen shows, and asks for new ones when fewer than 300 seconds are left | Options asked at the press: the press must call the browser at once, and a request before it would use the press up |
| 11 | No extension is asked for. The library asks for `uvm`; the module takes it out | Leave `uvm`: no browser supports it, and the server would not read it |
| 12 | No `mediation` is sent. The library's discoverable start sets conditional mediation, for a sign-in offered in a field's autofill; the module clears it. The crate feature `conditional-ui` holds that start, and brings no crate | Conditional mediation: the app signs in from a button press |
| 13 | The answer names the account by the passkey's user handle, which is the account's id. The passkey is found by its credential id and that account together, in one statement | Find by the credential id alone: a user handle that is not its account's must be refused like an unknown credential |

### 3. The state between the two requests

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 14 | **The state lives in a cookie that the server signs, and the server keeps no state of a sign-in that has not passed. Q's decision of 2026-12-01, accepted.** The value is the state as JSON and its HMAC-SHA-256 under 32 random bytes that the server makes at its first use and never writes | The server's memory, as built first; a bigger store; a rate limit per address: [[sign-in-options-in-a-signed-cookie]] |
| 15 | **A restart refuses every older cookie. Q's decision, accepted.** The browser gets `sign_in_expired`, asks for new options, and the person presses again | A key in a file: the decision keeps the key out of every file |
| 16 | **Options work once for a passkey that passes, and a refused answer uses nothing up. Q's decision, accepted.** The server remembers the digest of each such challenge until its options end, at most 65,536 (`USED_ROOM`), 48 bytes each | Used once whatever the answer, as the first build had it: that needs a store that any visitor can fill |
| 17 | When that memory is full, a sign-in answers `sign_in_busy` and writes nothing. Options that ended while their answer waited, as for a lock, are `sign_in_expired`: one reading of the clock decides whether options have ended and whether they were used (`Sealer::is_spent`, since `0aad729`) | Drop the oldest: Claude's reading, an answer that passed could then start a second session |
| 18 | The cookie is `__Host-observatory-sign-in` on https and `observatory-sign-in` on http, `HttpOnly`, `SameSite=Strict`, `Path=/`, with the attributes of the session's cookie. Its `Max-Age` is the state's life | A field in the answer's body that the page sends back: Claude's reading, the page would have to carry it, and the browser sends a cookie by itself |
| 19 | The end of the options is inside the signed value, counted on a clock of the server that never goes back | Trust the cookie's `Max-Age` alone: Claude's reading, a client keeps a cookie as long as it likes |
| 20 | The server reads nothing of a cookie before its signature has passed, compares the signature in constant time, and reads at most 2048 characters (`LONGEST_SEALED`); a value it writes has about 700 | Read first and check after: a client could feed the reader what it likes |
| 21 | New options replace the cookie, so a browser holds one state. An answer for its older options is `sign_in_expired` | Several states a browser: Claude's reading, one screen signs in at a time, and another tab's page asks again |

### 4. The checks of the browser's answer

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 22 | Each step of section 7.2 of Web Authentication Level 3 is mapped, in the documentation of `src/passkey.rs`, to the library or to the module | Trust the library alone: it leaves out the checks of choices 23 and 24 |
| 23 | `RelyingParty::identify` runs before the database is asked anything: the client data is UTF-8 JSON of the type `webauthn.get`, for the options' challenge, with no `crossOrigin: true` and no `topOrigin`, and the user handle is the 16 bytes of an account's id | After the lookup: a refusal there could tell whether a credential or an account exists |
| 24 | A byte order mark at the start of the client data is refused, not stripped | Strip it: no browser writes one |
| 25 | The flag BE must be as stored. The flag BS may change | Refuse a change of BS: synced passkeys are taken (Q's decision of 2026-11-30). Take a change of BE: it may mean a copied or tampered device |
| 26 | When the answer's or the stored signature counter is not 0, the answer's must be greater. A counter that does not rise is refused, and the refusal is flagged | Accept and only record it: the section leaves the choice to the relying party, and a counter that does not rise is a sign of a copied key |
| 27 | The stored counter and flag BS are written in the sign-in's transaction, and only once every proof has passed | Write at once: section 7.2 defers the update when a relying party checks more |
| 28 | The stored passkey's `form` is read first; a form this program does not write is a fault (`internal`), not a refusal | A refusal: Claude's reading, only another program or a changed database writes such a form, and that is no fault of the person's passkey |

### 5. The transaction and the session

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 29 | One transaction at READ COMMITTED: find the passkey and lock its row (`FOR UPDATE`); check that no answer to these options passed already; check the answer; then record a refusal, or sign the person in; commit | A stricter level: the lock of the passkey's row orders every sign-in with one passkey, so the stored counter never goes back. A test of two sign-ins at once holds it |
| 30 | The transaction waits at most 5 seconds for a lock (`LOCK_WAIT`), then answers `sign_in_busy` and writes nothing | Wait without an end: Claude's reading, a held row would hold the request until its 30 seconds are over, as for step D1's claim |
| 31 | Once its transaction has begun, a sign-in runs to its end in a task of its own, also when the browser goes away | End with the request: as for step D1's claim (choice 40 of [[first-account-choices]]) |
| 32 | A sign-in ends the session whose cookie the browser sends, in the same transaction, whoever's it was. The event names it (`ended_session`) | Leave it: the new cookie replaces the old one, so the old session would live for up to 7 days with no browser that knows it, of use only to someone who copied its token |
| 33 | The session's cookie is set, and the options' cookie cleared, after the commit | Before the commit: a rolled-back sign-in would leave a cookie for no session, as for the claim (choice 42 of [[first-account-choices]]) |
| 34 | A session's token is not rotated at a use. `GET /api/v1/me` calls `session::use_live` on the pool, as a statement of its own | Inside a longer transaction: a use holds the session's row ([[setup-state-choices]]) |
| 35 | A sign-out removes the session and records its event in one transaction, and records nothing when it removed none | The event on the pool: the act and its event are saved together or not at all, as the module `audit` asks |

### 6. Wrong tries, the emergency rule and the events

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 36 | No count of wrong tries stands between a person and a sign-in. What is bounded is what a caller who is not signed in can make the server hold, do and write | A limit that refuses an account's sign-ins after some wrong tries: a passkey cannot be guessed, and anyone who learned the account's ids could keep the only org admin out with a few requests, which is what Q dropped the setup code's limit in a period for ([[setup-code-wrong-try-limit]]) |
| 37 | A refused passkey of an account that the server knows records the flagged event `account.sign_in_refused` | A log line only, as for a new passkey: a person must see that someone holds the account's credential id and presents a proof that fails |
| 38 | At most 10 such events are recorded for one account in any 24 hours (`RECORDED_REFUSALS`, `RECORDED_REFUSALS_WITHIN`), counted from the audit log with `audit::count_on_within`. Beyond that a refusal is a log line only | No bound: no role may ever shorten the audit log, so a caller could fill it for good. A count in memory: it would start again at every restart |
| 39 | A refusal that names no account the server knows is never an event | Record it: anyone could write as many as they liked |
| 40 | The count is of the account, and is taken under the lock of the passkey's row | The lock of the account: an account has one passkey in phase 2, so the passkey's lock orders its refusals. The step that first gives an account a second passkey must change this ([[refusals-counted-once-an-account-has-two-passkeys]]) |
| 41 | `account.signed_in` and `account.signed_out` come from the person, through the API, in no role, and are not flagged | Acting as `org_admin`: Claude's reading, a person has done nothing in a role when they sign in or out ([[a-person-acting-in-no-role]]) |
| 42 | `account.sign_in_refused` and `account.emergency_sign_in` come from a visitor, with the account as the target | From the person: nobody was signed in |
| 43 | `every_proof` is the one place that decides whether every proof of a sign-in has passed, once the passkey has | A check in each caller: step D3 adds the recovery code in one place |
| 44 | Until step D3, the emergency account is refused with `recovery_code_required` while the setting `single_sign_on_works` is on, after its passkey passed. The refusal records the flagged event `account.emergency_sign_in`, in its own transaction, and the counter is not written | Sign it in with the passkey alone: the plan's emergency rule forbids it. Leave the rule to D3: a server of this step with the setting on would let the passkey alone in |
| 45 | The events hold ids, one flag and one word: `passkey`, `session`, `ended_session`, `backed_up`, `reason`. None holds a challenge, a credential, a signature, a token or a typed value | — ([[audit-log-choices]]) |

### 7. Error codes, logs and tests

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 46 | Five codes: `sign_in_expired` 410, `sign_in_refused` 403, `sign_in_busy` 503, `recovery_code_required` 401, `not_signed_in` 401. The server's list has 27 | Reuse the codes of step D1's passkey: Claude's reading, their sentences are about making a passkey at setup, and a sign-in's fix differs |
| 47 | One code, `sign_in_refused`, for every failure of the passkey, whatever failed | A code per check: no answer may tell whether a credential, an account or a user handle exists |
| 48 | The one other answer is `sign_in_expired` for an answer to another challenge. It comes from a check of the browser's own state, before the database is asked anything | `sign_in_refused` for it too: a page whose options another tab replaced must be sent back for new ones, as for an expired state |
| 49 | The time of an answer can tell more: a credential that the server knows costs a check of a signature and a few statements more, about a millisecond. Nothing hides it | Even out the time: to use it, a caller must hold a credential id and an account's id, each 16 random bytes or more that the server never shows |
| 50 | A refusal is one log line at `WARN`, `a sign-in was refused`, with the fields `reason` (one word of `SignInRefused`) and `recorded`, and nothing that the browser sent | No line: beyond the bound of choice 38 the line is the only trace |
| 51 | `SignIn`, `StoredPasskey`, `Proven`, the sealer and the request types hide themselves from `Debug` | — |
| 52 | The tests sign in with the software passkey of `webauthn-authenticator-rs`, in memory, through the routes | A browser in each test: as choice 56 of [[first-account-choices]] |

## Options considered

Each row above names the option not taken for that choice. Two options concern the step as a whole:

| Option | Why not |
| --- | --- |
| A sign-in with a typed work email, then the passkey | The plan says a passkey signs the person in with no typed name; a typed name would also tell a visitor which emails have an account |
| Count wrong tries and lock the account | Choice 36: a passkey cannot be guessed, and a lock keeps the rightful person out |

## Rows that Q accepted

On 2026-12-03 Q accepted, as written, rows 36 to 40 (no limit on wrong tries; 10 recorded refusals), 41 and 42 (who an event comes from), 43 and 44 (`every_proof` is the one place that decides), 47 (one error code for every failure) ([[phase-2-choices-that-phase-3-builds-on]]). Q chose to accept the rows that the question page names, so that phase 3's contract (step A3 of [[keys-and-sign-in]]) could be written; Q did not read the other rows, and every other row of this page stays `proposed`. The page's status stays `proposed` because not all its rows are accepted.

## Consequences

- The work is recorded in [[sign-in-and-out]]. The server is described in [[observatory-server]], and the actions in [[database]].
- Q reviews these choices before phase 2 ends, with [[account-screen-choices]] and the proposed choices of the earlier steps.
- If a choice changes, the steps that build on it change first: 43 and 44 affect D3; 29, 30 and 40 affect D4, whose reset takes the same row locks; 1 to 3, 10, 12, 21 and 46 to 48 affect F4, the app's sign-in screen.
- [[where-sign-in-wrong-tries-are-counted]] is answered once Q accepts choices 36 to 40; until then it stays open. [[a-person-acting-in-no-role]] rests on choices 41 and 42 for the sign-in.
- Two open questions come from these choices: [[request-limit-at-the-front]] and [[refusals-counted-once-an-account-has-two-passkeys]].
- Two low findings of the concurrency review are not changed, and are stated in the module documentation of `src/sign_in.rs`: a sign-out that races a sign-in from another tab can clear the new session's cookie (choice 5), and the count of choice 40.
