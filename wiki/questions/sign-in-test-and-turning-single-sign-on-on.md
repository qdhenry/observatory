---
title: "What is the sign-in test, what must be proven before single_sign_on_works turns on, and what is the way back?"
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
  - crates/observatory-server/src/sign_in.rs
  - crates/observatory-server/src/reset.rs
  - crates/observatory-server/src/recovery.rs
  - crates/observatory-server/migrations/0001_install_and_claim.sql
  - wiki/decisions/setup-and-onboarding-decisions.md
related:
  - "[[keys-and-sign-in-decisions]]"
  - "[[keys-and-sign-in]]"
  - "[[setup-and-onboarding-decisions]]"
  - "[[emergency-rule-and-reset-decisions]]"
  - "[[emergency-rule]]"
  - "[[emergency-rule-choices]]"
  - "[[sign-in-choices]]"
  - "[[reset-choices]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[recovery-kit-shown-once]]"
  - "[[single-sign-on-people-accounts-roles-and-sessions]]"
  - "[[single-sign-on-libraries-and-saml-in-the-first-release]]"
  - "[[install-guide]]"
  - "[[install-and-claim-decisions]]"
  - "[[phase-2-choices-that-phase-3-builds-on]]"
  - "[[setup-checklist-and-its-first-list-of-items]]"
tags:
  - sign-in
  - security
  - recovery
  - phase-3
---

## Question

Turning the setting `single_sign_on_works` on makes the first org admin's passkey alone useless: from then on that account needs its passkey and a code from the recovery kit.

1. What exactly is the sign-in test, and what must it prove before the setting turns on?
2. Who or what turns the setting on, and can it be turned off again?
3. If single sign-on then breaks and the kit is lost, what is the way back?

## Why it matters

### What is decided

- "The org admin's own sign-in is enough before anyone is invited." Q changed this on 2026-11-28 from "a second person must sign in first", so that setup stays short ([[setup-and-onboarding-decisions]]).
- "Nobody is invited until sign-in works. With single sign-on, that means the org admin has signed in with their own work account."
- When the test fails, the person sees "the failing check, the fix, and a note to copy for IT", and "the org admin's own account keeps working meanwhile".
- Once single sign-on works, the account made with the setup code "is kept for emergencies only", needs its passkey and a code from the kit, and each use is flagged.
- Server access proves ownership: `observatory reset-admin` can always give the first org admin a new passkey ([[install-and-claim-decisions]], decision 2 and its consequence).

### What the code implies

- `every_proof` in `src/sign_in.rs` asks a recovery code of the account with the emergency mark while the setting is on. Nothing else reads the setting.
- The application role may update `setting.single_sign_on_works`, and the audit log has the action `setting.changed`. No route changes it yet.
- A reset gives a new passkey and starts no session ([[reset-choices]], choice 13, proposed). It keeps the unused codes and makes none. So after a reset, with the setting on and the kit lost, the first org admin has a passkey and still cannot sign in.
- That is the hole. Today nothing in an install reaches it, because nothing turns the setting on. Phase 3 opens it.

### 1. The test

The prototype's test is one press, "Sign in with …", and a line "Signed in as … Single sign-on works." What the server must have seen before it believes that:

| Proof | Why |
| --- | --- |
| A full sign-in through the provider, to its end, in the org admin's browser while the org admin is signed in with the passkey | A provider that only answers its discovery address proves nothing about a sign-in |
| The identity that came back belongs to the org admin: the same person, by the match that [[single-sign-on-people-accounts-roles-and-sessions]] decides | Otherwise any account at the provider passes the test, and "their own work account" is not checked |
| The recovery kit is saved | Without it the next sign-in of the emergency account is impossible |
| That identity can then reach an org admin's rights | If the org admin's work account signs in as a person with no role, turning the setting on leaves the install with no org admin who can sign in without the kit |

The last row is the one that the spec does not state. It is the difference between "single sign-on works" and "an org admin can get in through single sign-on".

### 2. Who turns it on, and off

| Option | Cost or risk |
| --- | --- |
| The server, at once, when the test passes | As the prototype shows: one press. The person meets the emergency rule at their next passkey sign-in without having been asked |
| The person, by a second deliberate press after the test passed, on a screen that says what changes | One more press, and a person who decides, which is the intent's constraint for anything that changes access |
| Off again: an org admin who is signed in may turn it off | A way back while someone can still sign in. It also turns the emergency rule off for an attacker who took over an org admin's work account |
| Off again: only a command on the server | Server access proves ownership. Slower, and needs the person who has the server |

### 3. The way back when single sign-on is broken and the kit is lost

| Option | Cost or risk |
| --- | --- |
| A. `observatory reset-admin` also turns the setting off | One command gets the owner back in with a new passkey alone. It also means that server access removes the second proof; but server access already proves ownership by Q's decision |
| B. `observatory reset-admin` hands out a new kit with the new passkey | The rule stays on. The reset's screen shows a kit to whoever holds the reset code ([[recovery-kit-shown-once]], part 4) |
| C. A separate command, such as `observatory single-sign-on off`, flagged in the audit log | The two acts stay apart: a lost passkey does not weaken the rule, and a broken provider does not cost the passkey |
| D. No way back but the kit | The rule is as strong as it reads. A lost kit and a broken provider lock the owner out of an install on their own server, which a self-hosted, open-source product cannot answer with "call us" |

A second org admin lessens the risk and does not remove it: every other org admin signs in through the same provider, unless they hold a local account.

### Claude's recommendation

1: all four proofs. 2: a deliberate press by the person, and off only by a command on the server. 3: C, a command of its own that is a flagged event, because it keeps Q's two earlier decisions as they are and gives the owner of the server a way that does not depend on a paper. D fails the intent's self-serve reason. These are Claude's; Q decides.

### What it blocks

D4 (the test and the setting) and D6 (its screen). The install guide of G2 must hold the way back.

## Answer

**Answered by Q on 2026-12-03 in part: part 3 only.** The decision page is [[keys-and-sign-in-decisions]], decision 12. The status stays `open`, because parts 1 and 2 still block steps D4 and D6 of [[keys-and-sign-in]]. Was "Not answered." until 2026-12-03.

3. **Option C.** A separate command on the server, `observatory single-sign-on off`, turns the setting off. It is a flagged audit event. `observatory reset-admin` does not change the setting. Step D7 of [[keys-and-sign-in]] builds the command.

**Still open, not put to Q:**

- Part 1: what the test must prove before the setting turns on. Its fourth proof, that the work identity reaches an org admin's rights, now rests on the match that Q chose ([[single-sign-on-people-accounts-roles-and-sessions]]): it holds when the org admin's work email matches and is verified, and part 6 of that page is open for the other case.
- Part 2: whether the server turns the setting on when the test passes, or the person does with a second press; and whether a signed-in org admin may also turn it off in the browser. The command of part 3 gives a way off on the server, whatever part 2 says.
