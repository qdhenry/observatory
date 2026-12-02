---
title: "Where does a passkey ceremony keep its state between its two requests?"
type: question
project: observatory
status: open
priority: P2
owner:
created: 2026-11-29
updated: 2026-12-02
sources:
  - crates/observatory-server/migrations/0001_install_and_claim.sql
  - https://docs.rs/webauthn-rs/0.6.2/webauthn_rs/
  - crates/observatory-server/src/passkey.rs
  - crates/observatory-server/src/setup/account.rs
  - crates/observatory-server/src/sign_in.rs
  - crates/observatory-server/src/reset.rs
related:
  - "[[phase-2-open-points]]"
  - "[[install-and-claim]]"
  - "[[database]]"
  - "[[database-choices]]"
  - "[[database-and-the-gate]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[where-sign-in-wrong-tries-are-counted]]"
  - "[[first-account-with-a-passkey]]"
  - "[[first-account-choices]]"
  - "[[sign-in-options-in-a-signed-cookie]]"
  - "[[sign-in-and-out]]"
  - "[[sign-in-choices]]"
  - "[[reset-choices]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[reset-options-held-by-two-browsers]]"
  - "[[keys-and-sign-in]]"
  - "[[how-an-invite-link-reaches-a-person]]"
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

Noted on 2026-12-02: the plan of phase 3, [[keys-and-sign-in]], has a fourth user of the answer: an invited person makes a passkey (step E2). Many invited people may do so in one hour, so the room of 32 states that step D1 gives the claim is too small for it; the step proposes its own room and key. The state of a sign-in through the company's sign-in provider is planned as a signed cookie, after [[sign-in-options-in-a-signed-cookie]].

## Answer

Answered in part. The status stays `open`, because two of the three steps still rest on no accepted answer.

| Step | Where the state is kept | Standing |
| --- | --- | --- |
| D2, the sign-in | In the browser, in a cookie that the server signs | **Answered by Q on 2026-12-01** ([[sign-in-options-in-a-signed-cookie]]) |
| D1, the passkey of step 2 | In the server's memory | Proposed: choice 24 of [[first-account-choices]], not yet accepted by Q |
| D4, the new passkey after a reset | In the server's memory, since 2026-12-01 | Proposed: choices 22 to 24 of [[reset-choices]], not yet accepted by Q. Was "Not decided. Open" until 2026-12-01 |

**The sign-in (step D2), since 2026-12-01.** The server keeps no state of a sign-in that has not passed. The state travels in the cookie `__Host-observatory-sign-in` (`observatory-sign-in` on http), as JSON with an HMAC-SHA-256 under 32 random bytes that the server makes at its first use and never writes. A restart makes new bytes, so older cookies are refused, and a second server process would not take the first one's. Options work once for a passkey that passes: the server remembers the digests of such challenges, at most 65,536, until the options end. The first build of D2 kept the state in memory, at most 4096 states, the oldest giving way; a review found that a flood of requests for options then kept everyone from signing in, and Q chose the cookie of four options ([[sign-in-and-out]]). Of the three places in the table above, this is the third, with its cost met another way: the key is a secret, but it is in no file, because it lives only as long as the server's process.

Step D1's options stay in the server's memory. The flood does not reach them: only a browser with a claim ticket can ask for them.

**Step D1.** Step D1 built a proposed answer on 2026-11-30 ([[first-account-with-a-passkey]]): in the server's memory. It is choice 24 of [[first-account-choices]], **proposed, not yet accepted by Q**. The question is answered once Q accepts that choice; if Q changes it, the steps that use it change first. The status was `answered` for part of 2026-11-30, and is `open` again, as for the other questions that rest on a proposed choice.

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

For D4: `passkey::Ceremonies` is generic over its state, and can be used with a key of its own (the plan's note at D4). Was "For D2 and D4" until 2026-12-01: D2 does not use it. `Ceremonies::keep_dropping_the_oldest`, which D2's first build added, is gone since 2026-12-01.

**Step D4, since 2026-12-01** ([[reset-of-the-first-org-admin]]). The state of a reset's options waits in the server's memory, in `passkey::Ceremonies`, as step D1's does. It is choices 22 to 24 of [[reset-choices]], **proposed, not yet accepted by Q**.

- Its key is made from the open reset code's id, not from a token of the browser: a reset has no cookie. One code holds one state, and new options replace the earlier ones.
- At most one state waits (`reset::ROOM`), because one code is open at a time.
- Only the holder of a correct code can ask for options, so the flood that moved the sign-in's state into a cookie does not reach it.
- A state is used once, waits at most 600 seconds and never past the end of the code, and a restart loses it.
- Beside the state, the server's memory holds the count of resets under way, which keeps options from being answered once a reset has begun. A second server process would see neither. One more limit follows from it: options that two browsers already hold cannot be taken back ([[reset-options-held-by-two-browsers]]).

The question stays `open` until Q accepts choice 24 of [[first-account-choices]] and choices 22 to 24 of [[reset-choices]].
