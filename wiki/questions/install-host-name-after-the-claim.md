---
title: "What does a company do that must change its install's host name after the claim?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-11-30
updated: 2026-12-02
sources:
  - crates/observatory-server/src/passkey.rs
  - crates/observatory-server/src/server.rs
  - crates/observatory-server/src/cli.rs
  - crates/observatory-server/src/http.rs
  - https://www.w3.org/TR/webauthn-3/
  - crates/observatory-server/src/reset.rs
  - crates/observatory-server/tests/database/reset.rs
related:
  - "[[phase-2-open-points]]"
  - "[[install-guide]]"
  - "[[install-and-claim]]"
  - "[[first-account-with-a-passkey]]"
  - "[[first-account-choices]]"
  - "[[observatory-server]]"
  - "[[observatory-cli]]"
  - "[[first-admin-after-the-claim]]"
  - "[[where-the-reset-code-is-stored]]"
  - "[[host-name-change-through-the-host-tool]]"
  - "[[reset-choices]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[keys-and-sign-in]]"
  - "[[second-passkey-for-one-account]]"
tags:
  - passkeys
  - install
  - phase-2
---

## Question

A passkey works only for the relying party it was made for, and the install's relying party is the host of `[server] public_address`. Since step D1, `serve` stores that host with each passkey, and refuses to start when the public address names another host. What does a company do that must rename its install after the claim: a new domain, a merger, a mistake at install time?

## Why it matters

Since 2026-11-30 ([[first-account-with-a-passkey]], choice 4 of [[first-account-choices]]):

- `serve` stops at its start with exit status 2, and says: "The install's passkeys were made for <old host>, and the public address is <new address>; a passkey works for its own host alone, so set public_address in the settings file … to an address with the host <old host>. A port may change."
- `/readyz` is not ready while the hosts differ, for a server that started before its database answered.
- A port may change; the host may not.

So today a renamed install does not start, and its only way back is the old host name. Without the check, it would start and sign nobody in. Step D4 builds `reset-admin`, the one tool that can give the first admin a new passkey, and the install guide of step G2 must say what a company may change.

| Option | Cost |
| --- | --- |
| A procedure with `reset-admin` (step D4): change the address, run `reset-admin`, register a new passkey at the new host. `serve` would have to start while the old passkeys exist, or the reset would remove them first | Every person's passkeys are lost, not only the first admin's, once there are more people (phase 3). D4's design must allow it |
| Keep the old host as the relying party's id, and serve the new host as a related origin (Web Authentication Level 3 lets a relying party name other origins in a file at `/.well-known/webauthn`) | The old host must stay served for good. Whether `webauthn-rs` 0.6 supports it is not checked |
| No rename: a renamed install is a new install | The company's records would have to move by hand |

Noted on 2026-12-02: phase 3 is planned, as a draft: [[keys-and-sign-in]]. Its step E2 gives other people passkeys, so the cost named above becomes real: after a rename, only the first org admin gets a new passkey. The plan does not solve it. It asks Q, in its step P0.6, whether it is enough for that phase that the install guide says so.

## Answer

Not answered yet by Q. Step D4 built a proposed answer on 2026-12-01 ([[reset-of-the-first-org-admin]]): the first option of the table above, a procedure with `reset-admin`. It is choices 37 and 38 of [[reset-choices]], **proposed, not yet accepted by Q**. The question stays `open`.

**What holds since 2026-12-01.** The sentence "the install's host cannot change after the claim" no longer holds as it stood. It changed to: the host may change by one order only.

1. Change the public address to the new host.
2. Run `observatory reset-admin`. It needs the database, and not a running server.
3. Start the server. It starts, because `serve` and `/readyz` leave out the passkeys of an account that has an open reset code which has not expired (`passkey::relying_party_ids`).
4. At the new address, make a new passkey with the code. The reset removes the old passkeys.

A reset before the rename would make a passkey for the old host. When the code ends unused, `/readyz` is not ready again, and `serve` refuses at its next start, until a new code is made. Without an open reset code, `serve` still refuses another host, and its sentence now also names `observatory reset-admin`.

**What is proven, and what is not.** Two database tests hold the server's part: `an_install_whose_host_name_changed_starts_with_an_open_reset_code_and_the_reset_gives_it_a_passkey_of_the_new_host` and `a_reset_code_that_ended_unused_no_longer_lets_another_host_start`. Nobody has driven the order through the host tool, which writes the settings ([[host-name-change-through-the-host-tool]]).

**What is still open in this question.** The cost named in the table stands: only the first org admin gets a new passkey. Once other people have passkeys (phase 3), theirs still name the old host. The related-origin option and "no rename" were not tried.
