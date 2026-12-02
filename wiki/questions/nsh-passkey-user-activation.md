---
title: "Does a passkey request made through NSH's page host count as the person's own action?"
type: question
project: observatory
status: answered
priority: P1
owner:
created: 2026-11-28
updated: 2026-12-01
sources:
  - https://nsh.dev/llms.txt
  - https://www.w3.org/TR/webauthn-3/
related:
  - "[[passkey-trial-through-nsh]]"
  - "[[install-guide]]"
  - "[[first-account-with-a-passkey]]"
  - "[[what-to-report-to-nsh]]"
  - "[[install-and-claim]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[firefox-in-the-first-release]]"
  - "[[app]]"
  - "[[account-screen]]"
  - "[[account-screen-choices]]"
  - "[[sign-in-screen]]"
  - "[[sign-in-screen-choices]]"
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

**Yes in Chrome and Safari. Firefox is not tried: Q dropped it from the trial on 2026-11-29, and with that the question is answered.** Until 2026-11-29 the question stayed open for Firefox. Q ran the trial of step A2 on 2026-11-29, on a Mac with Touch ID.

The trial was a throwaway NSH app (NSH 0.7.2) at `http://localhost:8790`, with `web.host` naming a page host script and `capabilities.host` granting its names. Each button called `host.call(name, args, { timeout: 0 })`. The script made the passkey request with `navigator.credentials` and also reported `navigator.userActivation.isActive`, which is what the browser thinks of the click at the moment the request reaches the page.

| Try | Chrome 158 | Safari 27.0 |
| --- | --- | --- |
| The click still counts when the request reaches the page | Yes | Yes |
| Create a passkey (Touch ID) | Created | Created |
| Sign in with no typed name | Signed in | Signed in |
| Create 6 seconds after the click, when the click no longer counts | Created. Chrome does not ask for a click | Refused, but with "The document is not focused": Q was in the other browser window by then. This try says nothing about Safari's click rule |

What this settles for step F3:

- The "Create a passkey" button can stay inside the app in Chrome and Safari. The fallback page is not needed for them.
- `http://localhost` counts as a safe address in both browsers, so the local trial install (`observatory install --local`) can make passkeys.
- The app must call the page at once from the press handler. Work that waits first (for example asking the server for the challenge after the click) uses up the click in browsers that require one. Ask the server for the challenge before the button can be pressed, or check this again in Safari with a server round trip in between.
- The two details hold: `{ timeout: 0 }` let a request wait 14 seconds at the Touch ID prompt without a timeout, and the passkey data travelled as base64url text in JSON both ways.

Not tried:

- **Firefox.** It is not installed on Q's Mac, and Q dropped it from step A2 on 2026-11-29. Nothing is known about the passkey button in Firefox. Q's decision covers the trial only; whether the first release supports Firefox is not decided here: [[firefox-in-the-first-release]].
- **Safari's rule after the click has expired**, with the window in front. It matters only if step F3 cannot call the page at once.

An automated Chrome with a software passkey gave the same result as Q's Chrome before Q's run.

Built on this answer on 2026-12-01, in step F3 ([[account-screen]]): `app/web/host.js` is the page host script, `app/nsh.json` grants its three names, and step 2's press calls it with nothing awaited before it. The app fetches the passkey's options before the press for that reason. The check of the built screen in a real browser is recorded in [[account-screen]].
