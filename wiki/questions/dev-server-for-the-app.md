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
related:
  - "[[install-and-claim]]"
  - "[[app]]"
  - "[[app-shell]]"
  - "[[app-shell-choices]]"
  - "[[observatory-server]]"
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
