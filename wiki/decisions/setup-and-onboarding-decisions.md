---
title: "Setup and onboarding: decisions of 2026-11-28"
type: decision
project: observatory
status: accepted
decided-date: 2026-11-28
decided-by: Q
supersedes:
created: 2026-11-28
updated: 2026-12-02
sources:
  - docs/proposals/onboarding/README.md
related:
  - "[[install-and-claim-decisions]]"
  - "[[install-and-claim]]"
  - "[[recovery-kit-and-the-vault-unlock-key]]"
  - "[[onboarding-flow]]"
  - "[[intent-first-release]]"
  - "[[functional-spec]]"
  - "[[five-additions-accepted]]"
  - "[[repository-public-date]]"
  - "[[keys-and-sign-in]]"
  - "[[vault-versions-and-how-the-bundled-vault-unlocks]]"
  - "[[who-starts-and-looks-after-the-vault]]"
  - "[[recovery-kit-shown-once]]"
  - "[[sign-in-test-and-turning-single-sign-on-on]]"
  - "[[directory-import-source-and-scope]]"
  - "[[how-an-invite-link-reaches-a-person]]"
  - "[[model-provider-keys-the-live-test-and-what-leaves-the-server]]"
  - "[[fact-states-and-who-confirms-what]]"
  - "[[interview-question-sets-draft]]"
  - "[[interviews]]"
  - "[[checklist-records-and-sample-unit]]"
  - "[[what-the-records-check-compares-against-in-the-first-release]]"
  - "[[setup-checklist-and-its-first-list-of-items]]"
  - "[[how-the-first-process-is-suggested]]"
  - "[[sample-unit-data-isolation-and-model-use]]"
tags:
  - onboarding
  - first-release
---
## Context

2026-11-28. Status: **decided**. Q answered 20 questions in an interview on 2026-11-28. The decisions are in the live spec under "Setup and onboarding". The plan is [[onboarding-flow]] (was `plans/onboarding-flow.md` until 2026-11-28).

From: [intent/first-release/intent.md](../../intent/first-release/intent.md), open question 1: what the initialization steps and interviews cover, in what order, and who answers them.

### The flow

A new company installs Observatory on its own server. The org admin then sets it up in one sitting of under an hour, and hands each unit's interview to that unit's lead.

| Part | Steps | Time | Who |
| --- | --- | --- | --- |
| Claim it | 1 Setup code, 2 Your account | 3 min | The person who installed it. They become the first org admin. |
| Keys and sign-in | 3 Vault, 4 AI model, 5 Sign-in | 15 min | Org admin |
| Interviews | 6 Company interview, 7 Units and people, 8 Unit interview | 25 min of the org admin's time, 20 min of each lead's | Org admin, or someone they choose; each unit lead |
| Limits and a first system | 9 Limits, 10 First system | 15 min | Org admin |

The order is forced by what each step needs. Secrets need the vault, so the vault comes before the AI model's key. Interviews need the AI model. Inviting people needs sign-in to work.

Setup ends when the first process can start. The setup checklist then suggests which process to take first, and keeps what still waits on others.

## Decision

Decided by Q on 2026-11-28.

| # | Question | Decision |
| --- | --- | --- |
| 1 | Who sets Observatory up? | The person who installs it becomes the first org admin. They can hand any interview to someone else. No new role. |
| 2 | What is an interview? | Observatory asks one plain question at a time and can follow up. After each answer it shows what it understood, and the person confirms or corrects it. Technical facts are ordinary forms. |
| 3 | Where does setup end? | When the first process can start: sign-in, the AI model, the vault, one unit with its people and one data connection work, and Observatory suggests which process to take first. Units not yet interviewed stay on the checklist. |
| 4 | How does the first person prove they own the install? | A one-time setup code that the install prints. It works once and expires after 24 hours. |
| 5 | What may the interviews set up? | Units and their work, people and approvals, systems and documents, and limits and autonomy, besides the company's own words. Each is a draft a person confirms. Only the org admin confirms limits. |
| 6 | What happens to answers once records can be read? | Each fact is a claim marked "said in interview". When records disagree, Observatory asks a person. Measured numbers replace the estimates. |
| 7 | How can people answer? | Type, attach documents, and import people from the directory. Not by voice. |
| 8 | What size of company must setup fit? | 20 to 500 people, in 2 to 15 units. |
| 9 | What if the company has no vault? | The install can add OpenBao, the open-source fork of HashiCorp Vault, on the same server. Secrets still never go into Observatory's database. |
| 10 | What if the company has no single sign-on? | Local accounts with passkeys are allowed too. This changes spec Q2. |
| 11 | Can a company look around with sample data first? | Yes: a marked sample unit that never mixes with real records and is removed in one step. |
| 12 | How long may the org admin's part take? | Under 1 hour, when sign-in, a vault and one system are ready. |
| 13 | How do people with local accounts get in? | A one-time invite link that the org admin sends however they like. Observatory can email it if a mail server is added. The person makes a passkey on first visit. |
| 14 | Can single sign-on and local accounts mix? | Yes. Local accounts are marked in Admin with who invited them and an end date. |
| 15 | What is kept of the answers? | The full answers, each linked to the facts drawn from it. An org admin can blank out a passage; the blanking is logged. |
| 16 | How do the screens appear in the prototype? | Three playable artboards, and setup in the unified app as the first thing it shows. |
| 17 | How does the bundled vault unlock after a restart? | By itself, with a key kept on the server. Setup shows a recovery kit once, and the org admin must save it before going on. |
| 18 | Which languages? | English screens and questions. People may answer in any language, and the company's words keep their spelling. |
| 19 | Add this to the live spec? | Yes, as a new section. |
| 20 | Is the interview complete? | Yes. |

### Follow-up decisions

Decided by Q on 2026-11-28, after the screens were built.

| Id | Question | Decision |
| --- | --- | --- |
| O-Q1 | How is Observatory installed? | One command that starts the server, the database and the optional vault as containers. |
| O-Q2 | Which AI model providers? | Anthropic, and any service that speaks the OpenAI API. |
| O-Q3 | What does a unit lead see before their unit's first process? | Their unit's home, with what setup still needs and a link to the sample unit. |
| O-Q4 | Can an interview be redone? | Yes. A new fact replaces an old one only when a person confirms it. The old one stays in history. |
| O-Q5 | How long are answers kept? | As long as audit records: 7 years unless the org admin changes it. |
| O-Q6 | What does the emergency admin account need? | Its passkey and a code from the recovery kit. |
| O-Q7 | Which licence, and when public? | Apache 2.0. The date the repository becomes public is still open. |
| Interview answers | How does a person answer? | Each question offers up to four answers to pick from, and a field for their own words. |
| Company name | Where does Observatory ask for the company's name? | At step 2, beside the person's name. Until then the header reads "Setting up Observatory". |
| Recovery kit | What must the kit hold so the bundled vault can be recovered? | A copy of the vault's unlock key, with the emergency sign-in codes. In this mode the vault's own recovery keys cannot open it. The kit must be kept offline. |
| Priorities | Are the priorities of features J1 to J15 confirmed? | Yes, as proposed: ten at P0, four at P1 and the mail server at P2. |

The prototype shows all of these. O-Q3 is the last view of step 8, O-Q4 is "Reopen the interview" on the setup checklist, and O-Q6 is in the account and vault steps.

### Smaller points, proposed by Claude and reviewed by Q

Q reviewed these points on 2026-11-28. Q changed one: the sign-in test. The rest stand as written and are now Q's decisions. Three were already settled by Q's other answers (the emergency account, email, and the order of steps, which each step's needs force).

These twelve points are not Q's decisions. The plan [[onboarding-flow]] lists Q's review of them as phase 1, step 1, still to do.

| Point | Choice | Reason |
| --- | --- | --- |
| Order of steps | Code, account, vault, AI model, sign-in, interviews, limits, first system | Each step needs the one before it. |
| The account made with the setup code | Kept as the emergency admin account once single sign-on works. Each use is flagged in the audit log. | Spec Q2 already has one local admin account for setup; this says what happens to it afterwards. |
| Sign-in test | The org admin's own sign-in is enough before anyone is invited. Was "a second person must sign in first" until Q changed it on 2026-11-28. | Q's decision: setup stays short, and a sign-in fault shows when the first invited person cannot get in. |
| A lost or expired setup code | `observatory setup-code` on the server prints a new one. | Only someone with server access can claim the install. |
| Reminders | A lead who has not answered gets a reminder after 3 working days. The org admin can remind at once. | Setup must not stall on one unit. |
| A second org admin | Recommended on the checklist, not required. | One admin is a single point of failure, but a small company may have only one. |
| What leaves the network | The AI model step lists what is sent to the provider and what never is. | The positioning promises data stays in the customer's network; a hosted model is the exception, so it is stated. |
| A fact found only in a document | Flagged "Not in your answer. Keep it?" | The person confirms what Observatory read, not only what they said. |
| A records check that disagrees | Becomes a question on the Desk of the person who gave the answer. | They know why they said it. |
| The first process suggested | Ranked by hours, by how written-down the work is, and by whether its data is connected. | The same factors as the work map's ranking. |
| Email | Optional. Without it, invites and reminders are links and Desk items. | Setup needs no mail server. |
| The prototype's own "Sample unit" note | Renamed "Not filled in for this prototype". | "Sample unit" now means the product's sample unit. |

## Options considered

The source records the decisions, not the alternatives weighed for each.

## Consequences

- The decisions are in the live spec under "Setup and onboarding"; see [[functional-spec]].
- Decision 10 changes spec question Q2 (how people sign in); decision 9 settles spec question Q11 (which vaults).
- The build is planned in [[onboarding-flow]].
- Still open from O-Q7: [[repository-public-date]].

### Screens

| Screen | File | Starts at | Try this |
| --- | --- | --- | --- |
| 18 · Set up Observatory | `Setup.dc.html` | The setup code | Use the sample code, then follow Continue. Every test runs by itself. The sign-in step has a failed example. |
| 19 · Interviews | `Interview.dc.html` | The company interview | Pick one of up to four answers or type your own, change or leave out a fact, attach the sample document, hand the interview to someone else, then send the unit interviews. |
| 20 · Setup checklist | `Checklist.dc.html` | Setup done | Reopen the company interview, remind a lead, add a second org admin, blank out a passage of an answer, remove the sample unit. |
| The unified app | `App.dc.html` | Setup | Setup comes first. "Skip setup in this prototype" goes straight to the app. Admin links to the checklist. |

All names, answers and numbers are sample data.

How to rebuild and check the screens: see "Rebuild and check" in [the source record](../../docs/proposals/onboarding/README.md).
