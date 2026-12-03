---
title: "The emergency rule and the reset: Q's decisions of 2026-12-01"
type: decision
project: observatory
status: accepted
decided-date: 2026-12-01
decided-by: Q
supersedes:
created: 2026-12-01
updated: 2026-12-02
sources:
  - crates/observatory-server/src/sign_in.rs
  - crates/observatory-server/src/recovery.rs
  - crates/observatory-server/src/reset.rs
  - crates/observatory-server/src/audit.rs
  - crates/observatory-server/tests/database/sign_in.rs
  - crates/observatory-server/tests/database/reset.rs
  - git show c22cacb
  - git show 072b137
related:
  - "[[keys-and-sign-in-decisions]]"
  - "[[onboarding-flow]]"
  - "[[install-guide]]"
  - "[[install-and-claim]]"
  - "[[emergency-rule]]"
  - "[[emergency-rule-choices]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[reset-choices]]"
  - "[[sign-in-screen]]"
  - "[[sign-in-choices]]"
  - "[[sign-in-and-out]]"
  - "[[observatory-server]]"
  - "[[database]]"
  - "[[audit-log-choices]]"
  - "[[setup-code-wrong-try-limit]]"
  - "[[where-sign-in-wrong-tries-are-counted]]"
  - "[[recovery-kit-and-the-vault-unlock-key]]"
  - "[[design-sources]]"
  - "[[app]]"
  - "[[refusals-counted-once-an-account-has-two-passkeys]]"
  - "[[sign-in-screen-choices]]"
  - "[[keys-and-sign-in]]"
  - "[[recovery-kit-shown-once]]"
  - "[[sign-in-test-and-turning-single-sign-on-on]]"
  - "[[second-passkey-for-one-account]]"
tags:
  - server
  - sign-in
  - security
  - audit
  - phase-2
---

## Context

Steps D3 and D4 of [[install-and-claim]] built the emergency rule and the reset of the first org admin on 2026-12-01 ([[emergency-rule]], [[reset-of-the-first-org-admin]]). Two cold reviews of them, each through the lens of what a client can send, raised two points that only Q could settle. Claude put each to Q with its options, and Q decided both the same day. A third decision of that day concerns the design hook and a snapshot of the prototype.

**The first point.** The plan's emergency rule says that every attempt to sign in with the emergency account, while single sign-on works, writes a flagged audit event. The review of D3 found what that costs: a caller who holds the emergency account's passkey can send wrong recovery codes without an end, and each one writes an event into a log that no role may ever shorten.

**The second point.** A reset removes the account's passkeys and sessions. Whether it also ends the account's unused recovery codes was not said anywhere. The first build of D4 left them alone without a decision.

## Decision

| # | What Q decided | Built |
| --- | --- | --- |
| 1 | **Refused emergency sign-ins are recorded up to 10 for one account in any 24 hours.** The 10th says that later ones are not recorded. Every emergency sign-in that passes is always recorded | `RECORDED_EMERGENCY_REFUSALS` and `RECORDED_REFUSALS_WITHIN` in `src/sign_in.rs`; the flag `later_refusals_not_recorded` on the last event recorded; `audit::count_by_a_visitor_on_within` counts them. In `c22cacb` |
| 2 | **A reset keeps the account's unused recovery codes.** A code that was unused before the reset still works after it, beside the new passkey | `reset::finish` writes nothing to `recovery_code`; the test `a_recovery_code_made_before_a_reset_still_signs_the_emergency_account_in_after_it_with_the_new_passkey` holds it. In `c22cacb` |
| 3 | **The design hook's rule `cramped-padding` is ignored for `docs/prototype/Live.dc.html`.** The file is a dated snapshot of the prototype, and is not edited by hand | `.impeccable/config.json`, in `072b137` |

Decision 1 changes the plan's check 2.3. It read "Each sign-in with the emergency account writes a flagged audit event" and, at step D3, "the audit log holds one flagged event per attempt". It now reads: one flagged event per attempt, up to the cap of refused ones. The plan keeps the old wording beside the new.

The cap bounds what is written, not what is tried. The 11th wrong code is checked as the first was, and the right code signs in. Beyond the cap a refused attempt is one log line (`a sign-in was refused`, with `recorded` false).

## Options considered

**Decision 1: how many refused emergency sign-ins the audit log takes.**

| Option given to Q | Chosen? | What it costs |
| --- | --- | --- |
| Up to 10 refused ones for one account in any 24 hours, the 10th saying that later ones are not recorded; every one that passes always recorded | Chosen | After the 10th, the audit log is silent about more refused attempts of that day. The 10th event says so, and the server's log has a line for each |
| Record every attempt, as the rule was written | Not chosen | A holder of the passkey can fill, for good, a log that no role may shorten |
| A cap of 100 | Not chosen | The same silence, later, and ten times as many rows that say the same |

The number 10 and the period are those of a refused passkey, which step D2 proposed ([[sign-in-choices]], choice 38). A sign-in that passes is never capped: each one uses up one of ten recovery codes, so there can be few.

**Decision 2: what a reset does to the recovery codes.**

| Option given to Q | Chosen? | What it costs |
| --- | --- | --- |
| A reset keeps the account's unused recovery codes | Chosen | Someone who holds a copy of the kit keeps codes that still work. A code alone signs nobody in: it is the second proof, after the passkey, and the reset has just replaced the passkey |
| A reset ends them | Not chosen | Phase 2 cannot hand out a new kit. So after a reset the emergency account could not sign in at all while single sign-on works, which is the one time the account exists for |

## Consequences

- The work is recorded in [[emergency-rule]] and [[reset-of-the-first-org-admin]]. The builders' own choices around these decisions are proposed in [[emergency-rule-choices]] and [[reset-choices]]; rows that state one of these decisions are marked as Q's.
- **Check 2.3 of [[install-and-claim]] is changed**, as above. The test `refused_emergency_sign_ins_are_recorded_ten_a_day_the_tenth_says_so_and_one_that_passes_is_always_recorded` holds the new wording.
- **A reader of the audit log must know the flag.** An event `account.emergency_sign_in` with `later_refusals_not_recorded` means that more refused attempts may have followed in that period, and the server's log has them. The screen that shows the audit log, in a later phase, must say so in plain words.
- The cap is counted as step D2's is: from the audit log, under the lock of the passkey's row, for one account. It is right while an account has one passkey ([[refusals-counted-once-an-account-has-two-passkeys]]).
- **Phase 3 decides again for the kit.** When phase 3 hands out the recovery kit, a reset could end the old codes and hand out a new kit in the same act. Decision 2 holds until then, and its reason, that no new kit can be handed out, ends there ([[recovery-kit-and-the-vault-unlock-key]]).
- A new set of codes still ends the old set (`recovery::make_set`, choice 9 of [[emergency-rule-choices]]). Only a reset leaves the codes alone.
- Decision 3 touches no product code. The copies in `docs/prototype/` stay snapshots that are refreshed from the live versions ([[design-sources]]).
