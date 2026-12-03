---
title: "Interview answers are kept as long as audit records: what does that mean while no audit record can be removed, and who may delete an answer?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-12-02
updated: 2026-12-02
sources:
  - docs/spec/functional-spec.md
  - wiki/decisions/setup-and-onboarding-decisions.md
  - crates/observatory-server/migrations/0002_audit_log.sql
related:
  - "[[interviews]]"
  - "[[when-old-audit-events-are-removed]]"
  - "[[spec-q20-audit-records-system-logs-traces]]"
  - "[[removing-a-person-named-in-the-audit-log]]"
  - "[[blanking-a-passage-and-the-copies-outside-the-database]]"
  - "[[what-a-document-is-in-an-interview]]"
  - "[[audit-record-where-it-came-from]]"
tags:
  - interviews
  - retention
  - privacy
  - phase-4
---

## Question

O-Q5: "Interview answers are kept as long as audit records: 7 years unless the org admin changes it."

1. Counted from when: the answer, the interview's end, or the last time a fact drawn from it was used?
2. No role can remove an audit event today. Until that is answered, are answers kept for good too?
3. May anyone delete an answer or a document before its time: the org admin, the person who answered?
4. What happens to the facts and settings drawn from an answer that is removed?

## Why it matters

### What is decided and what is open

- O-Q5 above, and O15: "The full answers, each linked to its facts." Blanking (J14) is the only way decided to make text unreadable.
- Q20 is open: "7 years for audit records, 90 days for system logs, 13 months for traces, each changeable by the org admin" is the spec's default, not a decision ([[spec-q20-audit-records-system-logs-traces]]).
- Since step A5 of phase 2, no role can delete an audit event, and how old events are removed is open ([[when-old-audit-events-are-removed]]).

### What the constraints imply

"Every run is explainable" wants each setting to open its source for as long as the setting matters. Personal data in an answer kept for years pulls the other way. Q chose on 2026-11-29 not to record a caller's network address because it "would be personal data kept for as long as the audit log" ([[audit-record-where-it-came-from]]); answers hold more personal data than an address.

### 1. and 2. The time

| Option | Cost or risk |
| --- | --- |
| A. No removal in the first release; answers are kept like audit events, for good, until [[when-old-audit-events-are-removed]] is answered for both | Simple, and nothing breaks a source link. Personal data stays; blanking is the only remedy |
| B. A removal by age, run by a command on the server: answers older than the setting, counted from the interview's end, are removed, and facts keep their source marked "removed by age" | Meets "7 years". Needs a command, and the audit log's rule for the server acting by command already allows it |
| C. Counted from the last time a fact drawn from the answer was replaced | Keeps sources for living settings. Harder to explain |

### 3. Early deletion

| Option | Cost or risk |
| --- | --- |
| A. Nobody; blanking only | As decided. A person who regrets a whole answer asks an org admin to blank it, sentence by sentence |
| B. An org admin may remove a whole answer or document; the facts stay with the source marked "removed" | Closer to what a person asking for their data to be erased would expect. Breaks the source link of check 4.2 for those facts, as an accepted exception |

### 4. Facts and settings

Under every option the plan proposes that facts and settings stay, and that their source says what happened, as the prototype says after a blanking: "The facts drawn from it stay, and still link to the answer."

### Claude's recommendation

1 and 2: A for the first release, with the install guide saying so; B once old audit events can be removed. 3: B. 4: as proposed. These are Claude's; Q decides.

### What it blocks

F2 of [[interviews]].

## Answer

Not answered.
