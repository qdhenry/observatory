---
title: "The first account: Q's decisions of 2026-11-30"
type: decision
project: observatory
status: accepted
decided-date: 2026-11-30
decided-by: Q
supersedes:
created: 2026-11-30
updated: 2026-12-02
sources:
  - crates/observatory-server/src/setup/account.rs
  - crates/observatory-server/src/passkey.rs
  - crates/observatory-server/src/audit.rs
  - crates/observatory-server/src/error.rs
  - crates/observatory-server/tests/database/account.rs
  - app/wording.ts
  - https://www.w3.org/TR/webauthn-3/
  - git show e420cce
related:
  - "[[install-guide]]"
  - "[[setup-code-screen]]"
  - "[[install-and-claim]]"
  - "[[first-account-with-a-passkey]]"
  - "[[first-account-choices]]"
  - "[[observatory-server]]"
  - "[[database]]"
  - "[[audit-log-choices]]"
  - "[[install-and-claim-decisions]]"
  - "[[first-admin-after-the-claim]]"
  - "[[sign-in-and-out]]"
  - "[[account-screen]]"
  - "[[sign-in-choices]]"
  - "[[account-screen-choices]]"
  - "[[sign-in-screen-choices]]"
  - "[[keys-and-sign-in]]"
  - "[[second-passkey-for-one-account]]"
tags:
  - server
  - passkeys
  - audit
  - sign-in
  - phase-2
---

## Context

Building step D1 of [[install-and-claim]] on 2026-11-30 met three points that only Q could settle. Claude put each to Q as a multiple-choice question with a recommendation, and Q chose the recommended option each time. The builder built all three the same day, in `e420cce` ([[first-account-with-a-passkey]]).

- **A failed claim.** The plan's check of D1 says: "when any part fails, nothing is written and the code still works". A claim can fail in two ways that a person may want to see afterwards: it loses the race to another claim, or the browser's passkey fails a check.
- **Synced passkeys.** Web Authentication Level 3 (section 7.1, steps 18 and 19) lets a relying party judge the backup flags of a new passkey. The passkeys of Apple's devices, and of most password managers, are backed up and sync.
- **A lost answer.** The browser whose claim won may not get the answer, as when its network drops. It still holds its claim ticket, because the answer would have cleared its cookie. Without a rule it would be told `already_claimed`, as a stranger is.

## Decision

| # | Question | Q's decision |
| --- | --- | --- |
| 1 | What does a failed attempt at the claim leave behind? | A lost race leaves a flagged audit event, `install.claim_lost`. A refused passkey leaves only a warning line in the server's log, with the one word of its check. It is the one stated exception to the plan's "when any part fails, nothing is written" |
| 2 | Are synced (backed-up) passkeys accepted for the first admin? | Yes. The claim's event `install.claimed` records the flags `backup_eligible` and `backed_up` |
| 3 | What does a browser whose answer to the claim was lost get? | A code of its own, `claimed_by_you`, with its own sentence, and no session on a replay |

## Options considered

| # | Options given to Q | Chosen? |
| --- | --- | --- |
| 1 | A lost race only (recommended) | Chosen |
| 1 | Both a lost race and a refused passkey | Not chosen |
| 1 | Neither: a failed claim writes nothing at all | Not chosen |
| 2 | Allow synced passkeys (recommended) | Chosen |
| 2 | Device-bound passkeys only | Not chosen: it would turn away most Macs and iPhones |
| 3 | Its own code and sentence (recommended) | Chosen |
| 3 | Leave it `already_claimed` | Not chosen |

## Consequences

- **Decision 1.** `install.claim_lost` is recorded on the pool after the rollback, only by a claim whose passkey passed its checks and whose transaction then found the install claimed. It comes from a visitor through the API; its target is the claim ticket, and its one fact the setup code's id; it is flagged. A browser with a stale cookie hours later has no state of options, is refused `already_claimed` before any transaction, and records nothing. A refused passkey's line is at the level `WARN`, and holds nothing the browser sent ([[observatory-server]]). The database is unchanged: the action is a new name in the program's list, and is flagged by the claim, not by a rule ([[database]]).
- **Decision 2.** `src/passkey.rs` takes the flags BE and BS as they come. A stored form of the library without them is refused rather than stored half understood. A synced passkey can be copied to every device of the person's account with its maker, which is how most people will keep the first admin's passkey ([[first-admin-after-the-claim]]).
- **Decision 3.** `claimed_by_you` (409) answers both routes of step 2 for the ticket that `install.claimed` names, within that ticket's own 30 minutes. Every other ticket gets `already_claimed`. No session is given again: the person signs in with the passkey they made, once step D2 builds the sign-in. Its sentence says the account was created, that the page is not signed in, to keep the passkey, and to reload the page. It reads the claiming ticket's row, so the claim must not remove that ticket ([[claim-tickets-are-never-removed]]).
- The three are marked as Q's in [[first-account-choices]] (choices 20, 23, 46 and 47).
