---
title: "Should the https front limit requests per client address?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-12-01
updated: 2026-12-02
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
  - "[[keys-and-sign-in]]"
  - "[[how-an-invite-link-reaches-a-person]]"
  - "[[macos-app-link-scheme-app-id-and-session-hand-over]]"
  - "[[interviews]]"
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

It blocks nothing in phase 2. It concerns the install guide of step G2 and the first release. Since 2026-12-02 it blocks step A5 of [[keys-and-sign-in]].

### Added on 2026-12-02, for phase 3

The plan of phase 3, [[keys-and-sign-in]], makes this question pressing: its step A5 waits for the answer. Phase 2's routes that a visitor can reach cost the server a hash or a signature. Phase 3 adds routes that a visitor can reach and that cost more:

| New route, for a caller who is not signed in | What one request makes the server do |
| --- | --- |
| Start a sign-in through the company's sign-in provider | Sign a cookie; nothing more |
| The return from the sign-in provider | One or two outgoing calls to the provider, to trade the code and to fetch its keys. A visitor can so make the server call out |
| Open an invite's link, and ask for a passkey's options with it | A lookup by a token's digest; for a valid token, a state kept in the server's memory |
| The macOS app trades its one-time code for a session | A lookup by a digest |

What the options cost, as far as this page's reading goes:

| Option | Cost or risk |
| --- | --- |
| A limit in the front, per client address | By Claude's memory, the standard Caddy image has no handler that limits requests; one comes as a separate module, which needs a Caddy that is built with it. The host tool pins the standard image by its digest today, so this would mean building and shipping an image of our own, with the module's licence to check. Not checked against the pinned image, as on 2026-12-01 |
| A limit in the server, per client address | The front must pass the client's address on, and the server must trust that header from the front alone. A whole office behind one address shares one limit, the fault for which Q dropped the setup code's limit ([[setup-code-wrong-try-limit]]) |
| No limit per address; a bound on each costly kind of work, for all callers together | As phase 2 does for the checks of a setup code: one turn at a time, a wait, then `busy`. Nobody is locked out by name; a flood makes the route slow or `busy` for everyone while it lasts |
| Nothing in Observatory; the install guide says that the company's own network or proxy limits requests | No work. A company with no such thing in front has no limit |

Claude's recommendation, for Q to accept or change: the third row for this phase, a bound on the outgoing calls that the return from a sign-in provider can cause, with the fourth row's sentence in the install guide; and a limit per address only once a real install shows the need. A limit per address is the one option here that can keep a rightful person out.

## Answer

