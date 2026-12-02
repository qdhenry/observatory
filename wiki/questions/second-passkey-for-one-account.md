---
title: "May an account hold two passkeys, and how does a person with a local account get back in after losing one?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-12-02
updated: 2026-12-02
sources:
  - docs/spec/functional-spec.md
  - crates/observatory-server/src/sign_in.rs
  - crates/observatory-server/src/reset.rs
  - crates/observatory-server/migrations/0001_install_and_claim.sql
related:
  - "[[keys-and-sign-in]]"
  - "[[refusals-counted-once-an-account-has-two-passkeys]]"
  - "[[emergency-rule-and-reset-decisions]]"
  - "[[first-account-decisions]]"
  - "[[first-account-choices]]"
  - "[[sign-in-choices]]"
  - "[[reset-choices]]"
  - "[[reset-options-held-by-two-browsers]]"
  - "[[how-an-invite-link-reaches-a-person]]"
  - "[[install-host-name-after-the-claim]]"
  - "[[phase-2-choices-that-phase-3-builds-on]]"
  - "[[removing-a-person-named-in-the-audit-log]]"
tags:
  - sign-in
  - passkeys
  - phase-3
---

## Question

1. May one account hold more than one passkey?
2. A person with a local account loses their only passkey. `observatory reset-admin` is for the first org admin alone. How do they get back in?

## Why it matters

### What is decided and built

- The spec's record "Local account" says "passkeys", in the plural. The table `passkey` allows many rows for one account. Nothing in the product adds a second one: the claim makes one, and a reset replaces all with one.
- Q decided on 2026-11-30 that synced passkeys are taken ([[first-account-decisions]]). A synced passkey is one passkey on every device of the person's account with its maker, which covers many cases that a second passkey would.
- The audit log records at most 10 refused sign-ins of one account in 24 hours, and at most 10 refused emergency sign-ins. Both counts are of the account, and both are ordered by the lock of the passkey's row. With two passkeys, two refusals at once could both read 9 and record an 11th event, in a log that no role may shorten ([[refusals-counted-once-an-account-has-two-passkeys]]).

### 1. Two passkeys

| Option | Cost or risk |
| --- | --- |
| A. One passkey for an account, kept by a rule of the database | The counts stay right by construction, and the open question closes. A person whose passkey does not sync, such as a hardware key, has no spare. The spec's plural is not met |
| B. More than one, added by a signed-in person from their own page | A spare for a lost device. The sign-in must lock the account's row to order the counts; a page to list and remove passkeys; an event for each. About 1.5 days |
| C. More than one for local accounts, one for the emergency account | The emergency account's second proof is the recovery code, so it needs no spare. Two rules where one would do |

### 2. The way back for a local account

One rule of the database shapes every row below: a person named in the audit log can never be removed ([[removing-a-person-named-in-the-audit-log]]), and one person has one account.

| Option | Cost or risk |
| --- | --- |
| An org admin makes a new invite for the same person; using it replaces the account's passkeys and ends its sessions, as a reset does | Reuses the invite. An org admin can then take over any local account by inviting "them" again and opening the link; it is a logged, flagged act, and an org admin governs access in any case |
| A second passkey, kept as the spare (option B above) | No org admin needed. Useless to the person who never added one |
| Nothing: the org admin ends the account and invites the person as new | By the tables, one person has one account, and a person named in the audit log cannot be removed. So "as new" is not possible for the same person without a rule to reuse the row |

### What the intent implies

"A person decides" and "every change is logged": replacing someone's passkey is a change of who can act as them, so it is an org admin's logged act or the person's own. "Self-serve": a lost phone must not need the server's command line for an ordinary person.

### Claude's recommendation

1A for this phase: one passkey, held by a rule, with synced passkeys as the answer to a second device; revisit when a page for a person's own account exists. 2: a new invite for the same person replaces the passkey, flagged. These are Claude's; Q decides.

### What it blocks

E4. With the answer "one passkey", [[refusals-counted-once-an-account-has-two-passkeys]] can be answered as "never, by a rule of the database".

## Answer

Not answered.
