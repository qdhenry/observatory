---
title: "Where does a passkey ceremony keep its state between its two requests?"
type: question
project: observatory
status: open
priority: P2
owner:
created: 2026-11-29
updated: 2026-11-30
sources:
  - crates/observatory-server/migrations/0001_install_and_claim.sql
  - https://docs.rs/webauthn-rs/0.6.2/webauthn_rs/
  - crates/observatory-server/src/passkey.rs
  - crates/observatory-server/src/setup/account.rs
related:
  - "[[install-and-claim]]"
  - "[[database]]"
  - "[[database-choices]]"
  - "[[database-and-the-gate]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[where-sign-in-wrong-tries-are-counted]]"
  - "[[first-account-with-a-passkey]]"
  - "[[first-account-choices]]"
tags:
  - database
  - passkeys
  - sign-in
  - phase-2
---

## Question

Making a passkey, or signing in with one, takes two requests. In the first, the server sends the browser a challenge. In the second, the browser sends the answer, and the server checks it against what it sent. The passkey library, `webauthn-rs`, hands the server a state at the first request that it needs again at the second.

Where is that state kept between the two requests: in a table of the database, in the server's memory, or in the browser in a form the server can trust?

## Why it matters

Three steps of [[install-and-claim]] need the answer: D1 (the passkey of step 2), D2 (sign-in) and D4 (a new passkey after a reset). The first migration has no table for it ([[database]]).

For D1 the state also carries the account's id: it is the passkey's user handle, and the server chooses it before the claim writes the account.

Each place has a cost:

| Place | Cost |
| --- | --- |
| A table | A new migration, with its grants and its lines in the test of the rights. An expiry from the database's clock, and the browser's token stored as its digest, as the claim ticket and the session are |
| The server's memory | Lost when the server restarts, and wrong as soon as more than one server process runs |
| The browser, signed or sealed by the server | A key on the server, which is a secret: choice 11 of [[install-and-claim-technical-choices]] puts secrets in files only root can read |

## Answer

Not answered yet. Step D1 built a proposed answer on 2026-11-30 ([[first-account-with-a-passkey]]): in the server's memory. It is choice 24 of [[first-account-choices]], **proposed, not yet accepted by Q**. The question is answered once Q accepts that choice; if Q changes it, the steps that use it change first. The status was `answered` for part of 2026-11-30, and is `open` again, as for the other questions that rest on a proposed choice.

How it works (`passkey::Ceremonies` in `src/passkey.rs`, and `setup::account::Ceremonies`):

- A state is kept under the SHA-256 digest of the token that the browser holds; for D1, the claim ticket's. A browser reaches only its own state, and a token holds one state: new options replace the earlier ones.
- A state is used once: the answer takes it out before anything is checked.
- A state waits at most until the moment its caller gives; D1 gives 600 seconds, never past the end of the ticket or its setup code. An expired state is never given back.
- At most 32 states wait at once for D1; one more for another key is refused (`passkey_busy`).
- D1 drops the states of every other setup code when it keeps one, and every state when a claim commits.
- The state's account id is made from the setup code's id, so the cost of a lost state is only that the browser asks for new options and the person presses again.

Its limits:

| Limit | What it means |
| --- | --- |
| A restart of the server loses every state | A person between the two requests gets `passkey_expired`, and presses again |
| A second server process would not see the states of the first | Observatory runs one server process per install. Running two, for load or for an upgrade without a pause, needs a table or a shared store first |
| The memory has a bound, not a fairness rule | 32 browsers with tickets of the open code can fill it; a 33rd gets `passkey_busy` until a state ends |

For D2 and D4: `passkey::Ceremonies` is generic over its state, and can be used with a key of their own (the plan's notes at D2 and D4).
