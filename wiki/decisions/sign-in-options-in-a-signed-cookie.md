---
title: "A sign-in's options live in a signed cookie, not in the server's memory"
type: decision
project: observatory
status: accepted
decided-date: 2026-12-01
decided-by: Q
supersedes:
created: 2026-12-01
updated: 2026-12-02
sources:
  - crates/observatory-server/src/sign_in.rs
  - crates/observatory-server/src/passkey.rs
  - crates/observatory-server/src/cookie.rs
  - crates/observatory-server/src/http/sign_in.rs
  - crates/observatory-server/tests/database/sign_in.rs
  - Cargo.toml
  - git show 8f4f9a5
  - git show 0aad729
related:
  - "[[install-and-claim]]"
  - "[[sign-in-and-out]]"
  - "[[sign-in-choices]]"
  - "[[account-screen]]"
  - "[[observatory-server]]"
  - "[[where-the-passkey-ceremony-state-lives]]"
  - "[[where-sign-in-wrong-tries-are-counted]]"
  - "[[request-limit-at-the-front]]"
  - "[[setup-code-wrong-try-limit]]"
  - "[[first-account-choices]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[account-screen-choices]]"
  - "[[sign-in-screen]]"
  - "[[sign-in-screen-choices]]"
  - "[[keys-and-sign-in]]"
  - "[[single-sign-on-libraries-and-saml-in-the-first-release]]"
  - "[[single-sign-on-people-accounts-roles-and-sessions]]"
tags:
  - server
  - passkeys
  - sign-in
  - security
  - phase-2
---

## Context

Step D2 of [[install-and-claim]] signs a person in with a passkey ([[sign-in-and-out]]). A sign-in takes two requests: the first gets the options with a challenge, the second sends the browser's answer. The server needs the state of the options again at the second request ([[where-the-passkey-ceremony-state-lives]]).

The first build of D2, on 2026-11-30, kept that state in the server's memory, as step D1 does for a new passkey: at most 4096 states, and when the store was full the oldest gave way (`passkey::Ceremonies::keep_dropping_the_oldest`).

On 2026-12-01 a cold review of D2's external boundaries found no bypass, no leak and no crafted 500. It had one medium finding, as the coordinator relayed it:

- Anyone may ask for options: `POST /api/v1/sign-in/options` needs no ticket and no session.
- A steady flood of such requests, about 14 to 200 a second, pushed real people's options out of the store of 4096.
- So nobody could sign in while the flood lasted.
- The shipped Caddy front has no rate limit.

Step D1's store does not have this fault: only a browser with a claim ticket can ask for D1's options.

Claude put the finding to Q with four options. Q chose the signed cookie.

## Decision

The server keeps no state of a sign-in that has not passed. The state of the options travels in the browser, in a cookie that the server signs.

| Part | What Q decided |
| --- | --- |
| Where | The cookie `__Host-observatory-sign-in` (`observatory-sign-in` on http) |
| What it holds | The state as JSON, with an HMAC-SHA-256 |
| The key | 32 random bytes that the server makes at its first use and never writes anywhere |
| A restart | Makes a new key, so the server refuses every older cookie |
| Used once | Options work once for a passkey that passes. The server remembers the digests of such challenges, at most 65,536, until the options end |
| A refused answer | Uses nothing up |

`webauthn-rs` takes the feature `danger-allow-state-serialisation` for it, which brings no new crate. `passkey::Ceremonies::keep_dropping_the_oldest` is gone.

## Options considered

| Option given to Q | Chosen? | What it costs |
| --- | --- | --- |
| The signed cookie | Chosen | A key in the server's memory; a restart ends every sign-in under way; the state can be read by the browser, which holds the challenge anyway |
| Merge as built, and record the finding | Not chosen | A caller who is not signed in can keep everyone out for as long as they send requests |
| A bigger store, of 65,536 states | Not chosen | The same fault at a higher rate of requests, and more memory that a visitor can fill |
| A rate limit per client address | Not chosen | The shipped front has none, and behind the front the server sees the front's address. Whether the front should limit requests at all is its own question ([[request-limit-at-the-front]]) |

## Consequences

Built on 2026-12-01 in `8f4f9a5` ([[sign-in-and-out]]). The module documentation of `src/sign_in.rs` is the source for what follows.

- **A flood takes nobody's options away.** A request for options costs the server no statement: a challenge from the random source and one HMAC. Nothing is kept. The test `a_flood_of_options_takes_nobody_s_options_away_and_asks_nothing_of_the_database` holds it.
- **The signature guards the challenge.** The state holds the challenge and what the answer must fulfil. A client that could change it could choose its challenge and replay an answer it once saw, or drop the check of the person. So the server reads nothing of a cookie before its signature has passed, and compares the signature in constant time. The state is no secret: the challenge goes to the page in the options anyway.
- **A restart costs a press.** Every cookie signed before the restart is refused with `sign_in_expired`. The page asks for new options and the person presses again. A second server process would not take the first one's cookies; phase 2 runs one process per install.
- **The key is a secret that is in no file.** Choice 11 of [[install-and-claim-technical-choices]] puts secrets in files that only root can read. This key is made in memory and never written, so it needs no file. The cost is the restart above.
- **What the server still remembers** is the challenge's digest of each answer whose passkey passed, 48 bytes each, at most 65,536 (`USED_ROOM`), until its options end. Only a person who holds a passkey of the install can add one. When that memory is full, a sign-in answers `sign_in_busy`.
- **A refused answer uses nothing up.** A caller may try the same options again. It gains nothing: each try is a signature that the stored passkey does not take. Was "used once, also when the first answer failed" until 2026-12-01.
- **Options that end while their answer waits are refused** (`0aad729`). The memory of a used challenge ends with its options, so the server reads the clock once for both: an answer that waited past the end, as for a lock, is `sign_in_expired`.
- **One state a browser.** New options replace the cookie. An answer made for the older options is refused, and the page is sent back for new ones.
- **The feature's name warns of a state that a client may change.** The signature refuses one. The state of a new passkey (step D1) is never written out.
- [[where-the-passkey-ceremony-state-lives]] is answered for the sign-in by this decision. Step D1's options stay in the server's memory, as proposed choice 24 of [[first-account-choices]]. Step D4 is still to decide.
- The details that the builder chose inside this decision, such as the cookie's attributes and the longest value the server reads, are rows of [[sign-in-choices]], proposed.
- A flood of requests is still the front's or the network's to stop, as for every route ([[request-limit-at-the-front]]).
