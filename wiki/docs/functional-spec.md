---
title: "Functional spec"
type: doc
project: observatory
category: reference
status: current
owner:
covers:
  - docs/spec/functional-spec.md
created: 2026-11-28
updated: 2026-12-02
sources:
  - docs/spec/functional-spec.md
related:
  - "[[spec-changes-after-phase-2]]"
  - "[[install-and-claim]]"
  - "[[install-and-claim-decisions]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[design-sources]]"
  - "[[setup-and-onboarding-decisions]]"
  - "[[five-additions-accepted]]"
  - "[[onboarding-flow]]"
  - "[[audit-record-where-it-came-from]]"
  - "[[when-the-audit-chain-is-sealed]]"
  - "[[when-old-audit-events-are-removed]]"
  - "[[removing-a-person-named-in-the-audit-log]]"
  - "[[a-person-acting-in-no-role]]"
  - "[[keys-and-sign-in]]"
  - "[[fact-states-and-who-confirms-what]]"
  - "[[interview-question-sets-draft]]"
  - "[[interviews]]"
  - "[[checklist-records-and-sample-unit]]"
  - "[[what-the-records-check-compares-against-in-the-first-release]]"
  - "[[the-desk-for-setup-questions-and-its-place-in-the-app]]"
tags:
  - spec
---
## Purpose

Points to the functional spec and tracks its open-question register as wiki pages.

## Content

The copy in this repository is [docs/spec/functional-spec.md](../../docs/spec/functional-spec.md): document revision 123, exported 2026-11-28 (was revision 97 when this page was written; the register's questions did not change in between, except that decisions O18 to O20 were added to the setup section). The live version on claude.ai is the source of truth; see [[design-sources]]. The spec is a draft for validation. Its implementation plan, backlog and gap register are not written yet, and feature work does not start from the spec alone.

The spec marks each behaviour as Decided, Shown or Inferred. Treat Inferred behaviour as an open question, not as a requirement.

Sections:

- Status
- Context
- Screens and routes
- Screen by screen
- Data model
- Feature inventory
- Shared services
- Open questions
- Five additions accepted on 2026-11-27
- Setup and onboarding
- What comes next

### Open-question register

The register has 33 questions. Each has a page here. When the spec is exported again, update these pages from the new register.

**Open, with a recommended default (27):**

- Q5 — [[spec-q05-freetext-rule-editing-applied-once|Is free-text rule editing applied at once with undo, or proposed for acceptance first?]]
- Q6 — [[spec-q06-30-days-past-cases-come|Where do 30 days of past cases come from before Observatory has run anything?]]
- Q7 — [[spec-q07-roles-fixed-set-organisation-define|Are roles a fixed set or can an organisation define its own?]]
- Q8 — [[spec-q08-decides-fields-sensitive-role|Who decides which fields are sensitive for which role?]]
- Q9 — [[spec-q09-slideouts-one-panel-deep-back|Slide-outs one panel deep with a Back link, and destructive confirmations inline?]]
- Q10 — [[spec-q10-voice-input-run-browser-server|Does voice input run in the browser or on the server?]]
- Q12 — [[spec-q12-starts-run-first-release|What starts a run in the first release?]]
- Q13 — [[spec-q13-phone-use-part-first-release|Is phone use part of the first release?]]
- Q14 — [[spec-q14-failing-test-case-block-new|Does a failing test case block a new playbook version or only warn?]]
- Q15 — [[spec-q15-technical-trace-contain-telemetry-exported|What does the technical trace contain, and is telemetry exported?]]
- Q16 — [[spec-q16-one-organisation-per-install|One organisation per install?]]
- Q17 — [[spec-q17-org-admin-see-answer-access|Where does the org admin see and answer access requests?]]
- Q18 — [[spec-q18-unit-lead-approve-any-write|Can a unit lead approve any write for their own unit, or do writes that move money always need the org admin?]]
- Q19 — [[spec-q19-person-switches-unit-while-page|When a person switches unit while on a page inside a playbook or a Desk item, where do they land?]]
- Q20 — [[spec-q20-audit-records-system-logs-traces|How long are audit records, system logs and traces kept?]]
- Q21 — [[spec-q21-open-logs|Who can open Logs?]]
- Q22 — [[spec-q22-cases-agree-before-observatory-makes|How many cases must agree before Observatory makes a suggestion?]]
- Q23 — [[spec-q23-accept-suggestion|Who can accept a suggestion?]]
- Q24 — [[spec-q24-shadow-run-before-version-promoted|How long must a shadow run be before a version can be promoted?]]
- Q25 — [[spec-q25-approve-script-came-skill|Who may approve a script that came with a skill?]]
- Q26 — [[spec-q26-watched-repository-has-new-version|When a watched repository has a new version, what happens?]]
- Q28 — [[spec-q28-search-cover-first-build-names|What does search cover in the first build: names, numbers and titles only, or also the full text of documents, logs and run steps? And should it answer a plain question ("what is stuck over $10,000") with a worked-out list, using an AI model?]]
- Q29 — [[spec-q29-fresh-numbers-analytics|How fresh must the numbers in Analytics be?]]
- Q30 — [[spec-q30-unit-lead-see-ai-cost|Can a unit lead see AI cost and limits for their own unit?]]
- Q31 — [[spec-q31-numbers-have-target-unit-lead|Which numbers can have a target, and can a unit lead set one?]]
- Q32 — [[spec-q32-plainwords-question-read-only-numbers|What may a plain-words question read: only the numbers, or also the contents of runs?]]
- Q33 — [[spec-q33-analytics-sits-organization-menu-also|Analytics sits in the Organization menu. Should it also be in the top navigation of each unit?]]

**Decided or settled (6):**

- Q1 — [[spec-q01-process-customer-first-release-serve|Which process and customer does the first release serve?]]
- Q2 — [[spec-q02-people-sign|How do people sign in?]]
- Q3 — [[spec-q03-ai-models-selfhosted-install-use|Which AI models does a self-hosted install use, and where do they run?]]
- Q4 — [[spec-q04-format-skills-plugins|What format are skills and plugins?]]
- Q11 — [[spec-q11-secrets-vaults-supported|Which secrets vaults are supported?]]
- Q27 — [[spec-q27-page-need-own-item-top|Does this page need its own item in the top navigation?]]

The section "Setup and onboarding" has its own questions, O-Q1 to O-Q7, all answered on 2026-11-28: see [[setup-and-onboarding-decisions]].

### Changes proposed after phase 2

Since 2026-12-02 one proposal lists each place where phase 2, as built, differs from the spec or goes beyond it: [[spec-changes-after-phase-2]]. It is proposed, not accepted. The copy of revision 123 is unchanged, and still says, for example, that a setup code "works once"; what was built is in the proposal and in [[install-guide]].
