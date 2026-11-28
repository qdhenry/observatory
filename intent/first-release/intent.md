# Intent: Observatory first release

Author: Q (product owner). Drafted by Claude from `PRODUCT.md` and Q's statements on 2026-11-27. Status: accepted. Q accepted it on 2026-11-28.

## Problem

An existing business cannot easily hand its routine work to AI agents.

- Its processes run across many systems and many existing workflows. Turning one process into something an agent can run takes engineers, and the people who know the process are not engineers.
- Leaders will not let agents act on real work that they cannot see, explain or stop.
- The business cannot pause its work to rebuild it. It has to change one process at a time.
- A platform like this normally needs a vendor's consultants to configure it for each business. A company that installs it alone has nobody to do that.

## Proposed outcome

A new company installs Observatory, sets it up for its own business without outside help, and runs one real process end to end with people above the loop:

1. The company goes through a series of initialization steps and interviews. These configure Observatory for that business: its units, its people and roles, its systems, and the words it uses.
2. Observatory watches what a team already does and drafts the rules from it. A unit operator can also describe the process in plain words.
3. Observatory reads the rules back and rehearses them on past cases.
4. A person approves the rules, and the process goes live.
5. People answer what the process asks on the Desk. Each kind of decision has its own level of autonomy, which it earns from evidence.
6. Every run leaves a receipt that a non-technical person can read.
7. A work map shows every kind of work in the business and who does it now.

The longer aim is that any business, however many data sources and workflows it has, can become AI-native this way, one process at a time.

## Affected users and systems

**Users**

- The person who installs Observatory. They become the first org admin and set it up. They can hand each interview to someone else: a business owner for the company interview, the unit lead for a unit interview.
- Unit operator (primary): a non-technical person in a business unit. When a screen serves several users, their needs win.
- Approver, unit lead, org admin and All activity viewer, as `PRODUCT.md` defines them.

**Systems**

- The customer's own servers, where Observatory is installed.
- The customer's single sign-on, or local accounts with passkeys when a company has none.
- A secrets vault: the company's own, or the open-source one the install can add.
- The customer's existing systems, reached through data connections.
- The Observatory back end (Rust) and the app (NSH), shipped as a macOS desktop app and in the browser.
- Phones, for the Desk and receipts only.

## Constraints

Each constraint gives its reason, so that a later decision can honour the reason when the wording does not fit.

- **Open source.** Observatory will ultimately be an open-source project, under the Apache 2.0 licence. So no part of setup may depend on a person from Bespoke Agentics, and the repository must never hold a customer's data or secrets.
- **Self-serve onboarding.** The initialization steps and interviews must be enough to configure Observatory for a business, because an open-source user has no vendor to call.
- **Self-hosted.** Observatory runs on the customer's servers, because data and agent activity must stay in the customer's network.
- **A person decides.** Nothing changes a rule, a skill, a limit or an access grant without a person, and every change is logged. This is what "people above the loop" means in practice.
- **Prove it before it runs.** A draft cannot touch real work. A process is rehearsed on past cases and approved by a person before it goes live, because a wrong rule on live work costs the business money and trust.
- **Every run is explainable.** Each run leaves a plain-language receipt, a technical trace and an audit record, because a leader will not accept what they cannot explain.
- **Plain words.** The product uses the fixed terms in `PRODUCT.md` and no jargon, because the primary user is not technical.
- **Accessibility.** WCAG 2.2 AA.
- **Technology.** Rust back end. NSH front end in TSX. One design language on desktop and in the browser.
- **Platforms.** The desktop app supports macOS only at first release. Other desktop users use the browser. On a phone, the Desk and receipts work; authoring and admin are desktop first.
- **No invented facts.** No customers, benchmarks or prices exist. Every name, vendor and number in the prototype is sample data.
- **In the first release:** four of the five additions accepted on 2026-11-27: business language, watch first then write, autonomy earned per kind of decision, and the work map.
- **Out of scope for the first release:** running a process beside the existing workflow with a staged handover (the fifth addition), and standing goals.

## Open questions

- Answered on 2026-11-28: what the initialization steps and interviews cover, their order and who answers them. See "Setup and onboarding" in the spec and `wiki/plans/onboarding-flow.md`. Q answered the seven follow-up questions (O-Q1 to O-Q7) the same day.
- Which process do we use to test the first release ourselves? No process is named for this. Vendor invoices in Accounts Payable is an illustration only.
- When does the repository become public? The licence is decided: Apache 2.0.
- The spec's register holds the remaining open questions. The spec answers them or carries them forward.
