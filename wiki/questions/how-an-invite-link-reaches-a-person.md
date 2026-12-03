---
title: "Without a mail server, how does a one-time invite link reach a person, how long does it live, and where does the mark of a local account show?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-12-02
updated: 2026-12-03
sources:
  - docs/spec/functional-spec.md
  - docs/proposals/onboarding/src/setup.js
  - docs/prototype/Admin.dc.html
  - crates/observatory-server/migrations/0001_install_and_claim.sql
  - crates/observatory-server/src/setup/ticket.rs
  - crates/observatory-server/src/passkey.rs
related:
  - "[[keys-and-sign-in]]"
  - "[[setup-and-onboarding-decisions]]"
  - "[[second-passkey-for-one-account]]"
  - "[[invisible-characters-in-names-and-emails]]"
  - "[[removing-a-person-named-in-the-audit-log]]"
  - "[[where-the-passkey-ceremony-state-lives]]"
  - "[[where-sign-in-wrong-tries-are-counted]]"
  - "[[request-limit-at-the-front]]"
  - "[[company-name-before-sign-in]]"
  - "[[claim-choices]]"
  - "[[database-choices]]"
  - "[[onboarding-flow]]"
  - "[[interviews]]"
  - "[[reminders-without-a-mail-server]]"
  - "[[who-may-be-handed-an-interview]]"
  - "[[checklist-records-and-sample-unit]]"
  - "[[mail-server-transports-settings-and-what-is-sent]]"
tags:
  - sign-in
  - invites
  - phase-3
---

## Question

Phase 5 brings the optional mail server. Until then, and for every install without one:

1. How does the link get from Observatory to the org admin, and from the org admin to the person?
2. How long does a link work, and can it be made again?
3. What does the invited person see before they are in, and what do they give?
4. An account past its end date: what ends, and who may change the date?
5. "The mark in Admin": no Admin page exists in `app/`. Where does the mark show in this phase?

## Why it matters

### What is decided

- "A one-time invite link that the org admin sends however they like. Observatory can email it if a mail server is added. The person makes a passkey on first visit" (decisions 13 and O13).
- "Local accounts are marked in Admin with who invited them and an end date" (O14). "People outside the directory get a local account with an end date" (step 7).
- The spec's record "Invite": person, link state, expiry, sent how. "Local account": person, passkeys, invited by, end date, emergency flag.
- "Nobody is invited until sign-in works."
- The prototype shows a button that copies a link, and a line "Local account. Invited by … Ends …" with sample names and a sample date.

### What the code implies

- A claim ticket is the pattern for a token that a browser holds: the database keeps its SHA-256 digest, gives it its expiry, and the token is 32 random bytes that cannot be guessed. An invite's token can follow it line for line.
- The claim is the pattern for "works once": lock the row, check it, write everything and mark it used in one transaction, so that two browsers at the same moment end with one account.
- A new passkey's options wait in the server's memory, with room for 32 at the claim ([[where-the-passkey-ceremony-state-lives]]). Twenty invited people in one morning would press against that room; the invite's store needs its own bound.
- The company's name goes to a signed-in browser only, by Q's decision ([[company-name-before-sign-in]]). An invite's page is opened by someone who is not signed in.
- The server logs the path of a request and never its query string. A token in the path would be logged; a token in the query string or the fragment would not. A fragment is never sent to the server at all.
- `account` has no "invited by" and no "end date" yet ([[database-choices]], choice 29).

### 1. How the link travels

| Option | Cost or risk |
| --- | --- |
| The page shows the link once, with "Copy link"; the org admin pastes it into whatever they use | The decided way. The link passes through a channel that Observatory does not control: a chat, an email, a note. Whoever reads it first becomes that person |
| The same, and the invited person must also type their work email, which must match the invite | A link that leaks alone is not enough. The email is not a secret, so it is a small second step, not a second proof |
| The same, and the org admin reads a short code to the person by another way | Two channels. More work for each invite, in a product whose org admin's part must fit in an hour |
| A code to type and no link | Works over the phone. A short code can be guessed unless tries are counted, and counting lets a stranger use an invite up, the fault Q removed from the setup code |

Where the token sits in the link is a builder's choice with one constraint from the code: not in the path.

### 2. Life of a link

| Option | Cost or risk |
| --- | --- |
| 24 hours, as a setup code and a reset code | One number to remember. An invite sent on a Friday is dead on Monday |
| 7 days | Kinder. A leaked link stays dangerous for a week |
| The org admin chooses, up to a bound | One more field on a form that should be short |

An org admin can cancel a link and make a new one for the same person; the new one ends the old, as a new setup code ends the old. Whether a used invite can be "sent again" for a person who lost their passkey is the same as [[second-passkey-for-one-account]] and the way back for a local account, which this phase must have: a person with one passkey and no reset command of their own.

### 3. The invited person's page

By Q's decision on the company's name, a visitor does not see it. A person who opens an invite holds a secret link, which is more than a visitor and less than a signed-in person. Q decides whether the invite's page may say the company's name and the person's own name, so that they know what they are joining, or shows neither until the passkey is made.

### 4. End dates

| Point | What the plan proposes, for Q to change |
| --- | --- |
| What ends | The account cannot sign in after the date, and its sessions stop at their next use. The person and the account stay, marked as ended |
| The moment | The end of that day in UTC, since the server has no time zone of the company yet |
| Who changes it | An org admin, as a logged act, before or after the date |
| Required? | The spec gives outside people "a local account with an end date". Whether every local account must have one, in an install that uses local accounts only for everybody, is not said. The plan proposes: optional, and the emergency account takes none |

### 5. The mark

| Option | Cost or risk |
| --- | --- |
| A small page "People and accounts" in this phase: each person, how they sign in, and for a local account who invited them and the end date | The check of step 3.4 can be met. It is the first screen of the product beyond setup, built before Admin's design is settled in NSH |
| Only in setup's step 5, as a list under the invites | Smaller. After setup there is no place to end an account or cancel an invite until Admin exists |
| Wait for Admin | Step 3.4's "the mark in Admin" is then not met in this phase |

The prototype's `Admin.dc.html` mentions local accounts in one place only, by a search of the copy; its design for this list is thin.

### Claude's recommendation

1: the copied link, and the invited person types their work email. 2: 7 days, cancel and remake. 3: the page shows the person's own name and not the company's, until Q says otherwise. 4: as proposed in the table. 5: the small page. These are Claude's; Q decides.

### What it blocks

E1 (the tables), E2 (the routes) and E5 (the screens).

Noted on 2026-12-02: the draft plan of phase 4, [[interviews]], uses the invite twice: to hand an interview to a person who has no account (its step B3), and to give people outside the directory a local account with an end date at step 7 (its step E2). Whether a hand-off may make an invite is asked in [[who-may-be-handed-an-interview]], and how a reminder reaches a person without mail in [[reminders-without-a-mail-server]].

Noted on 2026-12-03: the draft plan of phase 5, [[checklist-records-and-sample-unit]], lets an org admin add a mail server, so that an invite can also go by mail, beside the copied link (its step F3). A mailed link is as open as a copied one: whoever reads the mail first can use it. So the answer to point 1 here holds for mail too ([[mail-server-transports-settings-and-what-is-sent]]).

## Answer

Not answered.
