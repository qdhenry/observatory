---
title: "The macOS app: which link scheme and app id, how is a session handed to it safely, and where is it kept when NSH documents no Keychain?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-12-02
updated: 2026-12-02
sources:
  - app/nsh.json
  - app/App.tsx
  - app/desktop/DesktopNotice.tsx
  - PRODUCT.md
  - crates/observatory-server/src/session.rs
  - crates/observatory-server/src/http.rs
  - https://nsh.dev/docs/project-structure.md
  - https://nsh.dev/docs/sandbox-and-capabilities.md
  - https://nsh.dev/docs/networking.md
  - https://nsh.dev/docs/macos.md
  - https://nsh.dev/modules/nsh.md
  - https://www.rfc-editor.org/rfc/rfc8252
  - https://www.rfc-editor.org/rfc/rfc7636
related:
  - "[[keys-and-sign-in]]"
  - "[[install-and-claim-decisions]]"
  - "[[what-to-report-to-nsh]]"
  - "[[licences-of-the-nsh-runtime]]"
  - "[[licences-of-what-phase-3-adds]]"
  - "[[what-comes-after-choices]]"
  - "[[claim-choices]]"
  - "[[setup-state-choices]]"
  - "[[request-limit-at-the-front]]"
  - "[[repository-public-date]]"
  - "[[app]]"
  - "[[product-facts]]"
tags:
  - macos
  - sign-in
  - security
  - nsh
  - phase-3
---

## Question

1. Which link scheme does the macOS app claim?
2. What is the app's real id? `app/nsh.json` still has `com.example.observatory`.
3. How does the server hand a session to a client that is not the browser, safely?
4. Where does the app keep that session, when NSH documents no Keychain storage?
5. May the app call any host, since the person types the server's address at run time?

## Why it matters

### What is decided

- "The macOS app signs in through the browser and keeps its session in the Keychain" ([[install-and-claim-decisions]], decision 3; spec decision O20). "In the desktop app the person types the server address first" (spec, step 1).
- Step 3.5's check: "A person signs in to the macOS app with a passkey made in the browser; the session is not readable in the app's plain storage."
- The app id is "Not decided" in `PRODUCT.md`.

### What NSH documents

Read on 2026-12-02 at nsh.dev. The pages do not say which version they describe; the app pins `=0.7.2`. Step F1 of the plan tries each point on a Mac before anything is built on it.

| Need | What the pages say |
| --- | --- |
| A link scheme | `"schemes": ["…"]` in `nsh.json`; `nsh package` declares it to macOS; the app gets a link with `UrlScheme.on("open", ({ url }) => …)`. Lowercase letters, digits, `+`, `-`, `.` |
| Opening the browser | `openUrl(url)`, with the capability `openUrl`, which can be limited to named schemes |
| The app id | `id`, in reverse-DNS form; `package` requires it; storage is kept under it |
| Storage | `Storage`: strings by key, in the file `~/Library/Application Support/<app id>/storage.json`. Nothing about encryption |
| The Keychain | No API. The macOS page says only that Keychain items are tied to the app's signature |
| Hosts | `capabilities.network.hosts` lists hosts; `*` means any host. No way to add a host at run time is described. The app's list is empty today |
| Headers | An app may set `Authorization`, `Cookie` and `Origin` on its own requests. Whether the macOS app keeps cookies by itself is not stated |
| Signing | `nsh package … --target macos`; without `--sign` the app runs on the Mac that built it; `--sign "Developer ID Application: …"` readies it for others |
| Universal links | `links` in `nsh.json`, with hosts fixed when the app is built. Not usable for a company's own address, for the same reason passkeys are not |

### What the code implies

- A session's token reaches a browser as a cookie that page scripts cannot read, and the server refuses a changing request whose `Origin` is not the public address (`wrong_origin`). The macOS app is not a page of that origin. Its requests need a rule of their own, and its session must be tellable from a browser's, so that one can be ended without the other and the audit log can say which way in was used.
- A session starts only after every proof, and its cookie is set after the commit (`CLAUDE.md`). The hand-over must not weaken that: the app's session exists only because a signed-in person, in a browser, said yes.
- Reading where setup stands is no use of a session; `GET /api/v1/status` needs none. The connect screen can check an address with it.

### 1. The scheme

| Option | Cost or risk |
| --- | --- |
| `observatory` | Short, and what a person would expect. Any other app can claim the same name; macOS then picks one |
| The app id reversed into a scheme, such as `com.<owner>.observatory` | The form that RFC 8252 advises for a private scheme: a name under a domain the publisher controls is less likely to collide. Waits for the app id |

Neither stops another app from claiming the scheme. The hand-over must be safe when one does.

### 2. The app id

It names the app's data folder, its Keychain items and its signature, and it cannot change later without losing them. It should sit under a domain that the publisher controls. Which domain that is, Bespoke Agentics' or one for the open-source project, is Q's, and Claude has no fact to offer. A step that only runs `nsh run` can use the generated id; step F4 cannot.

### 3. The hand-over

| Option | How | Cost or risk |
| --- | --- | --- |
| A. A one-time code with PKCE, through the scheme (the pattern of RFC 8252 and RFC 7636, as Claude remembers them; neither was read again on 2026-12-02) | The app makes a random secret and sends its digest with the person to the browser. The signed-in person confirms on a page that names the app. The server sends the browser to `scheme://…` with a one-time code. The app trades the code and the secret for a session of its own | An app that steals the link has a code and no secret. The browser's session is never shared. A page, two routes and a table |
| B. The same, back through a port on `127.0.0.1` that the app opens | No scheme to steal. NSH documents raw sockets under a capability; whether an app can listen is not stated |
| C. The person copies a short code from the browser into the app | No scheme, no port. Typing, and a code short enough to type must be guarded against guessing |
| D. The app shows the web app in a web view and shares its cookie | Passkeys do not work in an app's web view for a company's address; this is why decision O20 exists |

What the browser's page must show before a person confirms, so that a link from an attacker ("open Observatory and confirm") cannot quietly hand a session to the attacker's copy of the app, is part of A: the plan proposes a short pair of words shown in both the app and the page, which the person compares.

### 4. Where the session is kept

| Option | Cost or risk |
| --- | --- |
| A. In the Keychain, through a small native part of the app that NSH lets an app add (its `host` functions, or a Rust crate of the app) | Meets the decision and the check. A new kind of code in `app/`: native, with a crate for the Keychain whose licence is to be checked, and outside what NSH documents for TSX apps. F1 finds out whether it can be done at all |
| B. In memory only: the person signs in at each start of the app | Meets "not readable in the app's plain storage", and needs nothing from NSH. Does not meet "kept in the Keychain". One browser round trip at each start |
| C. In `Storage`, the plain file | Fails the check as written |
| D. Wait for NSH to offer secure storage, and ship B until then | Honest. A date that Observatory does not control ([[what-to-report-to-nsh]]) |

### 5. Hosts

The app must call the address a person typed. With `capabilities` present, a host not listed is denied, and the pages describe no way to add one at run time. So either the grant is `"*"`, any host, or the calls go another way. A grant of any host is wider than the empty list of today; the app's own code then is the only thing that limits where it calls.

### Claude's recommendation

1: a scheme made from the app id, once the id exists. 2: Q names the domain. 3A, with the compared words. 4: A if F1 shows it can be done in a day, else D, with B shipped and the gap reported to NSH. 5: `"*"` for the network, with `openUrl` limited to `https` (and `http` for a local trial), held by `app/config.test.ts`. These are Claude's; Q decides, and 4 touches a Decided line.

### What it blocks

F2 (the hand-over's routes), F3 (the app) and F4 (the packaged app, which needs the id). F1 can run before any answer, and its results belong on this page.

## Answer

Not answered.
