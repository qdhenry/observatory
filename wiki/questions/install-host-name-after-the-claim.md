---
title: "What does a company do that must change its install's host name after the claim?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-11-30
updated: 2026-11-30
sources:
  - crates/observatory-server/src/passkey.rs
  - crates/observatory-server/src/server.rs
  - crates/observatory-server/src/cli.rs
  - crates/observatory-server/src/http.rs
  - https://www.w3.org/TR/webauthn-3/
related:
  - "[[install-and-claim]]"
  - "[[first-account-with-a-passkey]]"
  - "[[first-account-choices]]"
  - "[[observatory-server]]"
  - "[[observatory-cli]]"
  - "[[first-admin-after-the-claim]]"
  - "[[where-the-reset-code-is-stored]]"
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

## Answer

