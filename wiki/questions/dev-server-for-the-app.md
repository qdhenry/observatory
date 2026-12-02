---
title: "Where does a committed helper for running the app against a real server live?"
type: question
project: observatory
status: open
priority: P3
owner: Q
created: 2026-11-29
updated: 2026-11-29
sources:
  - app/api/client.ts
  - app/App.tsx
  - README.md
  - crates/observatory-server/src/http/site.rs
  - scripts/test-install.sh
related:
  - "[[phase-2-open-points]]"
  - "[[install-and-claim]]"
  - "[[app]]"
  - "[[app-shell]]"
  - "[[app-shell-choices]]"
  - "[[observatory-server]]"
  - "[[images-and-start]]"
  - "[[deploy]]"
  - "[[observatory-cli]]"
tags:
  - app
  - nsh
  - tooling
  - phase-2
---

## Question

To run the app against a real server while developing, both must sit behind one origin. Should a helper for this be committed, and where? The proposal: `scripts/dev-server.sh`, with a Caddyfile under `scripts/dev/`. Not built.

## Why it matters

The app's paths are relative to the page, and the claim ticket's cookie goes only to the page's own origin (choice 14 of [[app-shell-choices]]). NSH's development page (`nsh run app --target web`) has no proxy. So the app, served by NSH, cannot reach `observatory-server` on another port, and a cookie the server sets would not come back ([[app]]).

In an install this does not arise: the server will serve the app at its root, on the API's origin (step B3). During development, one proxy in front of both is needed: the API's paths to the server, every other path to NSH's development server. Steps F2 to F4 of [[install-and-claim]] test their forms against a faked server; trying them against a real one needs this.

The server checks `Host` and `Origin` against its `public_address` ([[observatory-server]]), so the proxy's address must be the address in the server's settings, such as `http://localhost:<port>`.

## Answer

Partly settled by step B3 on 2026-11-29 ([[images-and-start]]): the server now serves the packaged app at its root, on the API's own origin, so an install gives both on one origin with no proxy. `observatory install --local --dir <folder> --images target/deploy/observatory-images-<version>-<arch>.tar`, after `deploy/build.sh`, shows the app against a real server ([[deploy]], [[observatory-cli]]). On 2026-11-29 a fresh local install landed on step 1, and after the printed code on step 2. That meets the need of steps F2 to F4 to see their screens against a real server.

What it does not give: hot reload. The image holds the app as it was when it was built, so each change needs `deploy/build.sh` and `install --rewrite-files` again, which takes minutes. A proxy in front of `nsh run app --target web` and `observatory-server` is still the only way to work on the app against a real server with hot reload. Whether to commit one stays open for Q; nothing in phase 2 needs it now.
