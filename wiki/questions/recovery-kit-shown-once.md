---
title: "How is the recovery kit shown once, and what does \"once\" mean when the page closes midway?"
type: question
project: observatory
status: open
priority: P1
owner: Q
created: 2026-12-02
updated: 2026-12-03
sources:
  - docs/spec/functional-spec.md
  - docs/proposals/onboarding/src/setup.js
  - crates/observatory-server/src/recovery.rs
  - crates/observatory-server/src/reset.rs
  - wiki/decisions/emergency-rule-and-reset-decisions.md
related:
  - "[[keys-and-sign-in-decisions]]"
  - "[[keys-and-sign-in]]"
  - "[[recovery-kit-and-the-vault-unlock-key]]"
  - "[[emergency-rule-and-reset-decisions]]"
  - "[[emergency-rule-choices]]"
  - "[[emergency-rule]]"
  - "[[reset-choices]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[sign-in-test-and-turning-single-sign-on-on]]"
  - "[[who-starts-and-looks-after-the-vault]]"
  - "[[vault-versions-and-how-the-bundled-vault-unlocks]]"
  - "[[setup-and-onboarding-decisions]]"
  - "[[phase-2-choices-that-phase-3-builds-on]]"
tags:
  - recovery
  - vault
  - sign-in
  - security
  - phase-3
---

## Question

Step 3 of setup shows a recovery kit once, and the org admin must save it before going on. Four things are not said anywhere:

1. What "once" means when the page closes, the browser crashes or the network fails before the person has saved it.
2. In what form the kit is given: on the page, as a file to download, or both.
3. How the copy of the bundled vault's unlock key gets into the kit.
4. What a reset of the first org admin does to the recovery codes, now that a new kit can be handed out.

## Why it matters

### What is decided

- The kit holds the one-time codes for the emergency account and, for the bundled vault, a copy of the unlock key. It is shown once, must be saved before going on, and must be kept offline (spec, step 3; [[recovery-kit-and-the-vault-unlock-key]]).
- The spec's record "Vault setting" keeps "recovery kit saved by and when".
- The prototype shows a button "Download the recovery kit", a file name ending in `.pdf`, and a box to tick: "I saved the recovery kit somewhere off this server". The file name is sample data.
- A reset keeps the unused codes, because phase 2 cannot hand out a new kit; "phase 3 decides again once it can" ([[emergency-rule-and-reset-decisions]], decision 2).

### What the code implies

- `recovery::make_set` makes ten codes, stores only their hashes, ends every unused code of the account, and gives the ten back. Nothing can read a code back afterwards. So the server cannot show the same kit a second time: it can only make a new one, which ends the first.
- `make_set` records no event. The caller does.
- The server's container does not get the vault's unlock key today, and the plan would rather it never did ([[vault-versions-and-how-the-bundled-vault-unlocks]]).
- An audit event's details hold no free text, and the server logs a request's path only. So no part of the kit can reach a log or the audit log through them.

### 1. What "once" means

| Option | What a person meets | Cost or risk |
| --- | --- | --- |
| A. Once per kit: until the box is ticked, opening step 3 again makes a new kit and ends the one before | A person who lost the page gets a fresh kit. After the tick, no kit is shown again in setup | Follows from the code as it is. Each new kit is an audit event. A person who saved the first kit and then reloads holds a dead kit unless the page says so clearly |
| B. Once, strictly: the first answer is the only one; after it the way to a kit is a deliberate "Make a new recovery kit" | Closest to the word | A crashed browser at the wrong moment leaves a person with no kit and a button that sounds alarming, in the middle of setup |
| C. The server keeps the kit until the tick, sealed, and shows the same one again | Reloading is harmless | The codes exist in readable form on the server for a time. That is what hashing them was to prevent |

After setup, whether an org admin can make a new kit from a page of the product, and what proof that asks, belongs here too. The plan needs it for the way back in [[sign-in-test-and-turning-single-sign-on-on]].

### 2. The form

| Option | Cost or risk |
| --- | --- |
| Text on the page, with "Copy" and the browser's print | Nothing new to build or to license. A screen reader reads it. Printing is the person's own doing |
| A text file to download, made in the page from the answer | Easy to keep. A file in the downloads folder is easy to forget on a shared computer |
| A PDF, as the prototype's file name suggests | A PDF writer is a new dependency, in the server or in the app, with its licence to check |

The product must meet WCAG 2.2 AA, so the kit cannot be a picture or a download alone.

### 3. The copy of the unlock key

| Option | Cost or risk |
| --- | --- |
| The host tool prints it: `observatory install` (or a command of its own) shows the key once on the server's terminal, and step 3 shows the codes and tells the person to add the key they wrote down | The server's process never holds the key. The kit is in two parts from two places, and a person can save one and not the other. Differs from the prototype, where one kit holds both |
| The server reads the key file and puts it in the kit | One kit, as the prototype shows. The server's container gets a secret that opens every other secret, for the sake of one screen |
| A one-off container hands it to the server for one request | One kit, and the key is not in the running server for good. More parts, and it still crosses the server and the browser |

### 4. A reset and the codes

| Option | Cost or risk |
| --- | --- |
| Keep Q's decision of 2026-12-01: a reset keeps the unused codes | Whoever holds a copy of the old kit keeps codes that work. A code alone signs nobody in |
| A reset ends the codes, and the person makes a new kit after signing in with the new passkey | While single sign-on works, the emergency account needs a code to sign in at all. So the reset would have to hand out the new kit itself, or the person is locked out: the very case decision 2 avoided |
| A reset ends the codes and shows a new kit in the same act, on the reset's screen | Closes the old kit. The reset's screen then shows secrets to someone who proved only the reset code; that is server access, which already proves ownership by Q's rule |

### Claude's recommendation

1A, with a sentence on the page that a reload makes the earlier kit useless. 2: text on the page with copy and print, and a text file; no PDF. 3: Claude has no firm recommendation; it leans to the host tool printing the key, because the reason for a vault is that the server's process holds no master secret, and says that this splits the kit. 4: keep decision 2 until a page exists where a signed-in org admin can make a new kit. These are Claude's; Q decides each.

### What it blocks

B6 (the kit on the server), B7 (its screen) and D4 (the setting must not turn on before the kit is saved).

## Answer

**Answered by Q on 2026-12-03 in part: part 1 only.** The decision page is [[keys-and-sign-in-decisions]], decision 13. The status stays `open`, because parts 2 to 4 still block steps B6 and B7 of [[keys-and-sign-in]]. Was "Not answered." until 2026-12-03.

1. **Option A, once per kit.** Until the person ticks "I have saved it", opening step 3 again makes a new kit and ends the one before. Each new kit is an audit event. The page says that a reload makes the earlier kit useless.

**Still open, not put to Q:**

- Part 2: the kit's form. Blocks B7.
- Part 3: who prints the copy of the bundled vault's unlock key. Blocks B6 and B7 for the bundled vault. Decision 8 narrows it: the key is never given to the server's container ([[vault-versions-and-how-the-bundled-vault-unlocks]]). So the second row of part 3, where the server reads the key file, is ruled out, and the third row, where a one-off container hands the key to the server for one request, goes against that answer's reason. That leaves the host tool printing the key, which splits the kit in two, unless Q finds another way.
- Part 4: what a reset does to the codes now. Decision 2 of [[emergency-rule-and-reset-decisions]] holds until Q decides again: a reset keeps the unused codes. Q's decision 12 does not change it: `observatory reset-admin` leaves the setting `single_sign_on_works` alone.
- Whether an org admin can make a new kit after setup, from a page of the product, and with which proof.
