---
title: "What happens when two browsers hold a reset's options for one code, and is the stated limit enough?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-12-01
updated: 2026-12-02
sources:
  - crates/observatory-server/src/reset.rs
  - crates/observatory-server/tests/database/reset.rs
  - app/setup/resetFlow.ts
  - app/setup/ResetScreen.tsx
related:
  - "[[phase-2-open-points]]"
  - "[[install-guide]]"
  - "[[install-and-claim]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[reset-choices]]"
  - "[[sign-in-screen]]"
  - "[[sign-in-screen-choices]]"
  - "[[where-the-passkey-ceremony-state-lives]]"
  - "[[observatory-server]]"
  - "[[app]]"
  - "[[first-account-choices]]"
  - "[[second-passkey-for-one-account]]"
tags:
  - passkeys
  - sign-in
  - concurrency
  - phase-2
---

## Question

A reset makes the new passkey for the account's existing id, so the new passkey has the same user handle as the old one. A device keeps one passkey for one user handle at one site: a second passkey made with the same handle takes the place of the first on that device.

So when two browsers each hold a reset's options for one code, and both make a passkey, the server stores one of them, and a device may be left holding the other. Is the limit that was built enough, or must the reset be changed so that this cannot lock the admin out?

## Why it matters

The first org admin is the only admin in phase 2. A device that holds a passkey which the server never stored cannot sign in, and the reset code is used by then.

The server closes the case it can close ([[reset-of-the-first-org-admin]]; choice 25 of [[reset-choices]], proposed): no options are answered once a reset has begun, and options ask again whether the code is open. A review of that fix, on 2026-12-01, found what is left, as the coordinator relayed it:

| Case | What happens | State on 2026-12-01 |
| --- | --- | --- |
| Two pages hold options for one code before either resets, and the person goes from one to the other | The server cannot take back options that it already answered. A press on the page that did not reset still makes a passkey in the browser, with the same user handle, after the other page's reset has stored its own. The server refuses that second passkey, but the device may by then hold it in place of the stored one | In part closed, in `de82dd5`: the reset's screen drops the options it holds and checks its code again when the page is shown again, so a page that comes back to the front after another page's reset finds its code used before a press can make a passkey ([[sign-in-screen]]). A prompt that is open at that moment is left open; closed without a passkey, it leads to the same check |
| Two devices, or two pages that are both in front, at the same moment | Nothing tells one page of the other's reset in time | A stated limit. The way back is `observatory reset-admin` again |

Which passkey a device or a passkey manager keeps, when two are made for one user handle, is the device's own rule. Claude has not tried it on a real device; the tests use a software passkey.

| Option | Cost |
| --- | --- |
| Keep the stated limit: one person, one page, and `reset-admin` again when it goes wrong | A person who is locked out needs the person on the server once more. The install guide must say to use one browser |
| Tell the browser to leave out the account's stored passkeys (`excludeCredentials`), so that a device which holds the stored one refuses to make another | It works against the old passkeys too: a device that still holds the lost passkey's twin could then not make the new one. And the options would name credential ids to whoever holds the code |
| Give the reset's passkey a new user handle, so that no passkey replaces another on a device | The account's id is the user handle today ([[first-account-choices]]). A handle apart from the id changes the stored form of a passkey and how a sign-in finds the account |
| Keep the reset code usable until the new passkey has signed in once | A code that works twice; the reset is no longer one transaction with one end |

It blocks nothing in phase 2. It concerns the install guide of step G2, and the phase that first gives an account a second passkey.

## Answer

