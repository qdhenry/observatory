# Onboarding flow

2026-11-28. Status: design done, build not started.

- **Intent:** [intent/first-release/intent.md](../intent/first-release/intent.md). This plan answers its first open question and serves its constraints "Open source" and "Self-serve onboarding".
- **Spec:** the section "Setup and onboarding" in [docs/spec/functional-spec.md](../docs/spec/functional-spec.md) (revision 63). Ids below (S18, O-F1, O-Q1) come from it.
- **Decisions and screen sources:** [docs/proposals/onboarding/](../docs/proposals/onboarding/README.md).

## Goal

A new company installs Observatory and its org admin sets it up in under 1 hour, with no outside help, until the first process can start.

## Where it stands

| Part | State |
| --- | --- |
| Decisions | 20 decided by Q on 2026-11-28. 12 smaller points decided by Claude and listed for Q to overrule. |
| Screens | S18, S19 and S20 are in the live prototype, and the unified app opens on setup. |
| Checks | 64 of 64 views pass: every step, light and dark, 1440 and 390 wide. |
| Spec | Written. Its screens, features and records are not merged into the spec's main tables and counts yet. |
| Code | None. `app/` is still the NSH starter. |

## Phase 1: finish the design (about 1 day)

1. Q reviews screens 18 to 20 and the 12 points Claude decided.
2. Q answers O-Q1 to O-Q7. O-Q1 (how the install works) and O-Q2 (which AI providers) block phase 2.
3. Merge S18 to S20, O-F1 to O-F15 and the 11 new records into the spec's main tables, and update Q2 and Q11 there.
4. Add the five additions' screens to the unified app, so setup can end in "Start by watching" there too. Today the app's checklist can only open Describe a process.

Done when: Q has accepted the section, and the spec's counts include onboarding.

## Phase 2: install and claim (blocked by O-Q1)

| Step | Work | Check |
| --- | --- | --- |
| 2.1 | Install command: server, database and the optional OpenBao vault | A clean Linux server reaches the setup screen with one command |
| 2.2 | Setup code: made at install, stored hashed, valid once for 24 hours, replaced by a server command | A used or expired code is refused; a second claim is refused |
| 2.3 | First account with a passkey, marked as the emergency admin account | Each sign-in with it writes a flagged audit event |
| 2.4 | Setup steps saved after each step | Closing the app at any step resumes at that step |

## Phase 3: keys and sign-in

| Step | Work | Check |
| --- | --- | --- |
| 3.1 | Vault adapter for OpenBao and HashiCorp Vault; unlock key on the server; recovery kit shown once | No secret appears in the database or the logs; a locked vault stops all runs and says why |
| 3.2 | Model provider layer with a live test (blocked by O-Q2) | A wrong key fails the test with the provider's reason in plain words |
| 3.3 | OpenID Connect and SAML sign-in, with the two-person test and directory import | Nobody can be invited before the second person signs in |
| 3.4 | Local accounts: passkeys, one-time invite links, end dates, the mark in Admin | An invite link works once; an account past its end date cannot sign in |

## Phase 4: interviews

| Step | Work | Check |
| --- | --- | --- |
| 4.1 | Interview engine: question sets for company and unit, follow-ups, hand-off, reminders | A hand-off keeps the facts already confirmed |
| 4.2 | Reading answers and documents into facts, each with its source | Every fact opens the answer or document it came from |
| 4.3 | Confirm, change and leave out; facts found only in a document are flagged | Nothing becomes a setting without a person's confirmation |
| 4.4 | Units, leads and people from facts and the directory; limit proposals confirmed by the org admin | A unit with no confirmed limits cannot act |
| 4.5 | Blank out a passage, logged; the facts stay | The blanked text cannot be read back by any role |

Measure before building 4.2: run the question sets with 5 people from outside the project and count the facts each person had to change. That number decides how much checking the screen needs.

## Phase 5: checklist, records check and sample unit

| Step | Work | Check |
| --- | --- | --- |
| 5.1 | Setup checklist with the suggested first process | The suggestion names its reasons, and each reason cites a fact |
| 5.2 | Records check: compare facts with connected records, raise Desk questions | A disagreement reaches the person who gave the answer |
| 5.3 | Sample unit: seeded, marked, kept apart, removable | It cannot reach a data connection or go live |
| 5.4 | Optional mail server for invites and reminders | Setup finishes with no mail server |

## Risks

| Risk | Effect | Answer |
| --- | --- | --- |
| The unlock key and the vault sit on the same server | A stolen server opens the vault | Decided trade-off (O16). State it in the install notes, and offer a cloud key service later |
| An interview reads an answer wrongly | A wrong setting looks official | Every fact is confirmed by a person, shows its source, and is checked against records |
| Setup takes longer than 1 hour | Companies give up before the first process | Time each part in the phase 4 test; cut questions before adding screens |
| The first process cannot be watched for 30 days | A long wait after a fast setup | The sample unit shows the Desk and receipts meanwhile; a forced draft can skip the watching period |
| Local accounts widen what must be secured | More sign-in code to get right | Passkeys only, no passwords; answer O-Q6 before building 3.4 |

## Not in this plan

Voice answers, translated screens, several organisations in one install, and running a process beside the existing workflow.
