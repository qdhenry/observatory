---
title: "Should reading the setup state count as a use of the session?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-11-29
updated: 2026-12-01
sources:
  - crates/observatory-server/src/session.rs
  - crates/observatory-server/src/setup/state.rs
related:
  - "[[phase-2-open-points]]"
  - "[[install-and-claim]]"
  - "[[setup-state]]"
  - "[[setup-state-choices]]"
  - "[[observatory-server]]"
  - "[[database]]"
  - "[[app]]"
  - "[[sign-in-and-out]]"
  - "[[sign-in-choices]]"
tags:
  - sessions
  - sign-in
  - phase-2
---

## Question

A session ends after 12 hours without use, and after 7 days at most. Step E1 made reading the setup state (`GET /api/v1/setup`) no use of the session: the route only reads, and the session's last use does not move ([[setup-state]]).

So a person is signed out 12 hours after their last real action, even with the page open. Should Q accept this, or should reading the state keep a session alive?

## Why it matters

The plan left it open at step E1 of [[install-and-claim]], and E1 chose without Q. It is choice 9 of [[setup-state-choices]], proposed. Step D2 builds the routes that do use a session, so the rule should be settled before them. Not settled before them: step D2 was built on 2026-12-01 ([[sign-in-and-out]]). `GET /api/v1/me` is the first route that uses a session, and reading the setup state still is none. The app does not call `GET /api/v1/me` yet, so today nothing a page does by itself keeps a session alive.

The reason in the code: the app asks this route by itself, when its page loads, when its tab is shown again and when the computer wakes. As a use, it would keep a session alive for its full 7 days in a tab that nobody touches.

| Answer | What a person sees |
| --- | --- |
| Accept: reading is no use | Signed out 12 hours after their last real action, page open or not. A tab left open does not keep the browser signed in |
| Change: reading is a use | A tab left open keeps them signed in up to 7 days, without anyone acting. The server would call `use_live`, on the pool |
| Change: a use only when the person acts in the page | Needs the app to tell a person's action from its own asking; nothing in phase 2 does yet |

## Answer
