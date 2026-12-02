---
title: "Should the https front limit requests per client address?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-12-01
updated: 2026-12-01
sources:
  - crates/observatory-server/src/sign_in.rs
  - crates/observatory-server/src/http.rs
  - crates/observatory-cli/templates/
related:
  - "[[phase-2-open-points]]"
  - "[[install-guide]]"
  - "[[install-and-claim]]"
  - "[[sign-in-and-out]]"
  - "[[sign-in-choices]]"
  - "[[sign-in-options-in-a-signed-cookie]]"
  - "[[observatory-server]]"
  - "[[observatory-cli]]"
  - "[[setup-code-wrong-try-limit]]"
  - "[[reset-code-cancelled-after-30-wrong-tries]]"
tags:
  - security
  - install
  - sign-in
  - phase-2
---

## Question

The install's https front, Caddy, passes every request on to the server. It has no rate limit. Should the front limit how many requests one client address may send in a period, and if so, on which routes and at what rate?

## Why it matters

A cold review of step D2's external boundaries, on 2026-12-01, found that a steady flood of `POST /api/v1/sign-in/options`, about 14 to 200 requests a second, kept everyone from signing in, as the coordinator relayed it ([[sign-in-and-out]]). Q was given four options and chose the signed cookie, so that a flood takes nobody's options away ([[sign-in-options-in-a-signed-cookie]]). A rate limit per client address was one of the options not chosen.

That decision closed the one finding. It did not settle the wider point:

- The module documentation of `src/sign_in.rs` says that a flood of requests is the front's or the network's to stop, as for every route.
- The server still does work for a caller who is not signed in: a request for options costs a challenge and one HMAC; a try of the setup code waits in one queue, so a flood delays the rightful person's try ([[observatory-server]], Known issues).
- A limit can itself keep the rightful person out, as when a whole office shares one address. Q dropped the setup code's limit in a period for that kind of reason ([[setup-code-wrong-try-limit]]).
- Behind the front the server sees the front's address, not the client's, so a limit per address belongs in the front, or needs the front to pass the address on.
- Whether the Caddy image that the host tool pins can limit requests as it is, is not checked.

It blocks nothing in phase 2. It concerns the install guide of step G2 and the first release.

## Answer

