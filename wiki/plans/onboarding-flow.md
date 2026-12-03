---
title: "Onboarding flow"
type: plan
project: observatory
status: in-progress
owner:
target-date:
created: 2026-11-28
updated: 2026-12-03
sources:
  - plans/onboarding-flow.md (removed on 2026-11-28; this page is now the only copy)
related:
  - "[[keys-and-sign-in-decisions]]"
  - "[[ci-paused-on-github]]"
  - "[[install-and-claim]]"
  - "[[database-and-the-gate]]"
  - "[[audit-log]]"
  - "[[setup-codes-and-claim]]"
  - "[[host-tool]]"
  - "[[app-shell]]"
  - "[[install-and-claim-decisions]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[recovery-kit-and-the-vault-unlock-key]]"
  - "[[unified-app-five-ideas-and-desk]]"
  - "[[setup-and-onboarding-decisions]]"
  - "[[intent-first-release]]"
  - "[[functional-spec]]"
  - "[[repository-public-date]]"
  - "[[how-a-server-says-setup-is-finished]]"
  - "[[the-record]]"
  - "[[install-guide]]"
  - "[[phase-2-open-points]]"
  - "[[spec-changes-after-phase-2]]"
  - "[[emergency-rule-and-reset-decisions]]"
  - "[[setup-code-wrong-try-limit]]"
  - "[[keys-and-sign-in]]"
  - "[[vault-versions-and-how-the-bundled-vault-unlocks]]"
  - "[[directory-import-source-and-scope]]"
  - "[[how-an-invite-link-reaches-a-person]]"
  - "[[five-person-test-what-is-measured-and-what-changes-the-plan]]"
  - "[[interview-question-sets-draft]]"
  - "[[interviews]]"
  - "[[order-of-phases-4-and-5]]"
  - "[[checklist-records-and-sample-unit]]"
tags:
  - onboarding
  - first-release
---
## Context

2026-12-02. Status: design done; phase 2 built except for two of its steps; phases 3 to 5 not started. Was "2026-11-28. Status: design done, build not started." until 2026-12-02.

- **Intent:** [intent/first-release/intent.md](../../intent/first-release/intent.md). This plan answers its first open question and serves its constraints "Open source" and "Self-serve onboarding".
- **Spec:** the section "Setup and onboarding" in [docs/spec/functional-spec.md](../../docs/spec/functional-spec.md) (revision 123). Ids below (S18, J1, O-Q1) come from it.
- **Decisions and screen sources:** [docs/proposals/onboarding/](../../docs/proposals/onboarding/README.md).

### Where it stands

| Part | State |
| --- | --- |
| Decisions | 20 decided by Q on 2026-11-28, then 8 follow-ups, then Q's review of the 12 smaller points, then 6 for phase 2 ([[install-and-claim-decisions]]). Was "12 smaller points decided by Claude and listed for Q to overrule" until Q reviewed them on 2026-11-28. |
| Screens | S18, S19 and S20 are in the live prototype, and the unified app opens on setup. |
| Checks | 68 of 68 views pass: every step, light and dark, 1440 and 390 wide. Was 64 of 64 until the unit home view was added on 2026-11-28. |
| Spec | Written, and merged into the spec's main tables: screens S18 to S20, features J1 to J15, 11 records and 5 services. |
| Code | Phase 2 is built except for steps B4 and B5 of [[install-and-claim]], by 2026-12-02. One command installs Observatory from files that this repository builds; the first person claims the install in a browser with the setup code and a passkey, signs in and out, and resets a lost passkey with a code from the server. The page after step 2 says that the vault comes with a later version. What exists, check by check, is in that plan's Outcome; how to install is in [[install-guide]]; what waits for Q is in [[phase-2-open-points]]. No install has run on a real server, on x86-64 or in CI. Was, until 2026-12-02: "Setup's first step on the server: the setup code, the claim ticket and its routes. The host tool `observatory` checks a server and writes an install's files, but cannot start them yet. `app/` has its shell, with placeholder screens. Phase 2 has a detailed plan, approved by Q on 2026-11-28: [[install-and-claim]]. Steps A1 to A5, B1, B2, C1, C2 and F1 of it are done by 2026-11-29, the last three lines together ([[setup-codes-and-claim]], [[host-tool]], [[app-shell]])." Before that it was "No product feature yet. The server starts, answers two health addresses, and has its first database tables, which only its tests use so far. `app/` is still the NSH starter. ... Steps A1 to A5 of it are done by 2026-11-29, the last [[audit-log]]" until 2026-11-29; was "Steps A1 to A4 of it are done by 2026-11-29, the last [[database-and-the-gate]]" until A5 on 2026-11-29, "No product code yet ... Its first step, the licence check in the gate, was done on 2026-11-28" until 2026-11-29, and "None" before that. |

Decisions: [[setup-and-onboarding-decisions]]. Intent: [[intent-first-release]]. Spec: [[functional-spec]].

## Goal

A new company installs Observatory and its org admin sets it up in under 1 hour, with no outside help, until the first process can start.

### Not in this plan

Voice answers, translated screens, several organisations in one install, and running a process beside the existing workflow.

## Approach

Five phases: finish the design, then build install and claim, keys and sign-in, interviews, and the checklist with the records check and sample unit. The phases and their steps are below, in the source plan's words.

## Steps

### Phase 1: finish the design (about 1 day)

1. Q reviews screens 18 to 20 and the 12 points Claude decided.
   - Half done on 2026-11-28: Q reviewed the 12 points and changed one, the sign-in test ([[setup-and-onboarding-decisions]], commit `51f89d0`). Not on record: Q's review of screens 18 to 20, and Q's acceptance of the section, which is this phase's "done when". Noted on 2026-12-03; until then this step showed no progress.
2. Done on 2026-11-28: Q answered O-Q1 to O-Q7. Only the date the repository becomes public is still open.
3. Done on 2026-11-28: S18 to S20, J1 to J15, the 11 new records and 5 services are in the spec's main tables, and Q2 and Q11 show the new answers.
4. Done on 2026-11-28: the five additions' screens are in the unified app, and its setup checklist ends in "Start by watching". The app's Desk is the redesigned screen 5.
   - Work done: [[unified-app-five-ideas-and-desk]]
   - was "Still to do: the app's Desk is the earlier one, by case" until later on 2026-11-28, per `plans/onboarding-flow.md`

Done when: Q has accepted the section, and the spec's counts include onboarding.

### Phase 2: install and claim

Detailed plan: [[install-and-claim]] (written and approved on 2026-11-28). Q's decisions for it: [[install-and-claim-decisions]].

| Step | Work | Check |
| --- | --- | --- |
| 2.1 | One install command that starts the server, the database and the https front as containers (O-Q1). Was "the server, the database and the optional OpenBao vault" until Q moved the vault to step 3.1 on 2026-11-28 | A clean Linux server reaches the setup screen with one command |
| 2.2 | Setup code: made at install, stored hashed, valid once for 24 hours, replaced by a server command | A used or expired code is refused; a second claim is refused |
| 2.3 | First account with a passkey, marked as the emergency admin account. After single sign-on works, it also needs a code from the recovery kit (O-Q6) | Each sign-in with it writes a flagged audit event; the passkey alone is refused |
| 2.4 | Setup steps saved after each step | Closing the app at any step resumes at that step |

Check 2.2's work reads "valid once" above. As built, a correct code is not used up when it is typed: it works until the first account is made, and at most 24 hours (accepted choice 7 of [[install-and-claim-technical-choices]]); a code is cancelled after 30 wrong tries ([[setup-code-wrong-try-limit]]). Check 2.3 reads "Each sign-in with it writes a flagged audit event" above. Q changed it on 2026-12-01: refused sign-ins of the emergency account are recorded up to 10 for the account in any 24 hours, and each one that passes is always recorded ([[emergency-rule-and-reset-decisions]]).

**Where phase 2 stands on 2026-12-02: built except for B4 and B5. It is not finished.** Work done: [[the-record]], and the work items that [[install-and-claim]] links at each step.

| Check | State on 2026-12-02 |
| --- | --- |
| 2.1 | Met on a developer's machine and in a Linux container, on arm64. Not met in CI (step B4: the workflow exists and has never run, because CI is switched off on GitHub by Q's decision, [[ci-paused-on-github]]) and not on a real server (step B5: it needs a Linux server with a public hostname from Q) |
| 2.2 | Met, in tests and in a real local install |
| 2.3 | Met in tests, as Q changed it. No phase 2 install can turn the rule on; phase 3 hands out the recovery codes |
| 2.4 | Met, in tests and in a real local install |

The spec does not describe everything that phase 2 built. The changes are a proposal for Q: [[spec-changes-after-phase-2]].

### Phase 3: keys and sign-in

Detailed plan: [[keys-and-sign-in]], written on 2026-12-02 and approved by Q on 2026-12-03 ([[keys-and-sign-in-decisions]]). Was "a draft written on 2026-12-02 that Q has not accepted yet" until 2026-12-03. Its step P0 lists what Q still decides before building starts.

| Step | Work | Check |
| --- | --- | --- |
| 3.1 | The optional OpenBao container in the install (moved here from 2.1 on 2026-11-28). Vault adapter for OpenBao and HashiCorp Vault; unlock key on the server; recovery kit shown once. The kit holds a copy of the unlock key ([[recovery-kit-and-the-vault-unlock-key]], answered by Q on 2026-11-28; this step was blocked by that question until then) | No secret appears in the database or the logs; a locked vault stops all runs and says why |
| 3.2 | Model provider layer with two adapters, Anthropic and OpenAI-compatible, and a live test (O-Q2) | A wrong key fails the test with the provider's reason in plain words |
| 3.3 | OpenID Connect sign-in, with a sign-in test and directory import. Was "with the two-person test" until Q changed the test on 2026-11-28. Was "OpenID Connect and SAML sign-in" until 2026-12-03, when Q moved SAML to a later step after a trial of its libraries | Nobody can be invited before the org admin has signed in with their own work account. Was "before the second person signs in" until 2026-11-28 |
| 3.4 | Local accounts: passkeys, one-time invite links, end dates, the mark in Admin | An invite link works once; an account past its end date cannot sign in |
| 3.5 | The macOS app's sign-in: a connect screen for the server address, sign-in handed to the browser and taken back through the app's own link scheme, and the session kept in the Keychain. Added on 2026-11-28 by [[install-and-claim-decisions]] | A person signs in to the macOS app with a passkey made in the browser; the session is not readable in the app's plain storage |

### Phase 4: interviews

Detailed plan: [[interviews]], a draft written on 2026-12-02 that Q has not accepted yet. Its step P0 lists what Q decides and brings before building starts, the five-person test among them; the first draft of the question sets for that test is [[interview-question-sets-draft]].

| Step | Work | Check |
| --- | --- | --- |
| 4.1 | Interview engine: question sets for company and unit, follow-ups, hand-off, reminders | A hand-off keeps the facts already confirmed |
| 4.2 | Reading answers and documents into facts, each with its source | Every fact opens the answer or document it came from |
| 4.3 | Confirm, change and leave out; facts found only in a document are flagged | Nothing becomes a setting without a person's confirmation |
| 4.4 | Units, leads and people from facts and the directory; limit proposals confirmed by the org admin | A unit with no confirmed limits cannot act |
| 4.5 | Blank out a passage, logged; the facts stay | The blanked text cannot be read back by any role |
| 4.6 | Reopen an interview; a new fact replaces an old one only when confirmed, and the old one stays in history (O-Q4). Answers are kept as long as audit records (O-Q5) | A reopened interview changes no setting until a person confirms |
| 4.7 | Unit home shows what setup still needs for the unit, with a link to the sample unit (O-Q3) | A lead whose unit has no confirmed limits sees that as the next thing waiting |

Measure before building 4.2: run the question sets with 5 people from outside the project and count the facts each person had to change. That number decides how much checking the screen needs.

### Phase 5: checklist, records check and sample unit

Detailed plan: [[checklist-records-and-sample-unit]], a draft written on 2026-12-03 that Q has not accepted yet. Its step P0 lists what Q decides and brings before building starts, where step 10 goes among them.

| Step | Work | Check |
| --- | --- | --- |
| 5.1 | Setup checklist with the suggested first process | The suggestion names its reasons, and each reason cites a fact |
| 5.2 | Records check: compare facts with connected records, raise Desk questions | A disagreement reaches the person who gave the answer |
| 5.3 | Sample unit: seeded, marked, kept apart, removable | It cannot reach a data connection or go live |
| 5.4 | Optional mail server for invites and reminders | Setup finishes with no mail server |

## Verification

Each step in phases 2 to 5 carries its own check in the "Check" column above. Phase 1 is done when Q has accepted the section and the spec's counts include onboarding.

## Risks and open questions

| Risk | Effect | Answer |
| --- | --- | --- |
| The unlock key and the vault sit on the same server | A stolen server opens the vault | Decided trade-off (O16). State it in the install notes, and offer a cloud key service later |
| An interview reads an answer wrongly | A wrong setting looks official | Every fact is confirmed by a person, shows its source, and is checked against records |
| Setup takes longer than 1 hour | Companies give up before the first process | Time each part in the phase 4 test; cut questions before adding screens |
| The first process cannot be watched for 30 days | A long wait after a fast setup | The sample unit shows the Desk and receipts meanwhile; a forced draft can skip the watching period |
| Local accounts widen what must be secured | More sign-in code to get right | Passkeys only, no passwords; the emergency account also needs a recovery code |

Open: [[repository-public-date]]. Answered on 2026-11-28: [[recovery-kit-and-the-vault-unlock-key]]. Open from phase 2, for Q: [[phase-2-open-points]].

## Outcome
