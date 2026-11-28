---
title: "Does a passkey request made through NSH's page host count as the person's own action?"
type: question
project: observatory
status: open
priority: P1
owner:
created: 2026-11-28
updated: 2026-11-28
sources:
  - https://nsh.dev/llms.txt
  - https://www.w3.org/TR/webauthn-3/
related:
  - "[[install-and-claim]]"
  - "[[install-and-claim-technical-choices]]"
tags:
  - nsh
  - passkeys
  - sign-in
---

## Question

In the browser, an NSH app cannot call the browser's passkey functions from its own code: NSH's documented globals do not include `navigator`. The documented route is a page "host" script, named under `web.host` in `nsh.json`, which the app calls with `host.call(name, args)`.

Browsers may ask that a passkey request comes straight from a person's click. Does a request that travels from an NSH button through `host.call` to `navigator.credentials` still count as that click, in Chrome, Safari and Firefox? NSH's documentation does not say.

## Why it matters

Step 2 of setup has a "Create a passkey" button inside the app. If a browser refuses the request, the button cannot work there. This blocks step F3 of [[install-and-claim]].

Step A2 of that plan answers it with a throwaway page and one try in each browser. The fallback is known: step 2 opens a small page served by the server, which makes the request from its own button and returns to the app. The same page is what the macOS app will open in phase 3.

Two more details from the documentation to check in the same trial: a `host.call` times out after 30 seconds unless `{ timeout: 0 }` is passed, and its arguments must be JSON, so the passkey data needs converting on both sides.

## Answer

