---
title: "May a person act in no role, and which of their events record no role?"
type: question
project: observatory
status: open
priority: P3
owner: Q
created: 2026-11-29
updated: 2026-12-02
sources:
  - docs/spec/functional-spec.md
  - crates/observatory-server/migrations/0002_audit_log.sql
  - crates/observatory-server/src/audit.rs
  - crates/observatory-server/src/setup/account.rs
  - crates/observatory-server/src/sign_in.rs
  - crates/observatory-server/src/reset.rs
related:
  - "[[phase-2-open-points]]"
  - "[[install-and-claim]]"
  - "[[audit-log]]"
  - "[[audit-log-choices]]"
  - "[[audit-record-where-it-came-from]]"
  - "[[spec-q07-roles-fixed-set-organisation-define]]"
  - "[[database]]"
  - "[[functional-spec]]"
  - "[[first-account-with-a-passkey]]"
  - "[[first-account-choices]]"
  - "[[first-account-decisions]]"
  - "[[sign-in-and-out]]"
  - "[[sign-in-choices]]"
  - "[[emergency-rule]]"
  - "[[emergency-rule-choices]]"
  - "[[reset-choices]]"
  - "[[keys-and-sign-in]]"
  - "[[single-sign-on-people-accounts-roles-and-sessions]]"
  - "[[fact-states-and-who-confirms-what]]"
  - "[[interviews]]"
  - "[[who-may-be-handed-an-interview]]"
tags:
  - audit
  - roles
  - phase-2
---

## Question

The spec says an audit record shows who, "acting as what". May a person act in no role? If so, in which of their acts: a sign-in, a sign-out, the claim of the install before the role is granted?

## Why it matters

Q decided on 2026-11-29 that an audit event has a column for the role the person acted in ([[audit-record-where-it-came-from]]). The spec does not say whether that role may be empty for a person ([[functional-spec]], screen S11).

Step A5 of [[install-and-claim]] allows it ([[audit-log]], choice 6 of [[audit-log-choices]]): `acting_as` is empty when a person acted in no role, as at a sign-in. Only a person may act in a role; a visitor and the server never do. Nothing checks that a person holds the role they act in.

Later steps choose the role of each event they write:

- D1, the claim: the one transaction makes the person and grants them `org_admin`. Does the event `install.claimed` say the person acted as org admin, or in no role?
  - Built in D1 on 2026-11-30, as a proposed choice: in no role. The person acted by the proof of the setup code, and the role is what the act gave them; the event's fact `role` names it (`org_admin`). Choice 44 of [[first-account-choices]], [[first-account-with-a-passkey]].
  - The event of a lost race, `install.claim_lost` (Q's decision of 2026-11-30, [[first-account-decisions]]), comes from a visitor, who never acts in a role.
- D2 and D3, sign-in: does a sign-in name a role, before the person has done anything in one?
  - Built in D2 on 2026-12-01, as a proposed choice: in no role. `account.signed_in` and `account.signed_out` come from the person, through the API, in no role. Choice 41 of [[sign-in-choices]], [[sign-in-and-out]].
  - A refused sign-in (`account.sign_in_refused`), and the emergency account's passkey that passed without its second proof (`account.emergency_sign_in`), come from a visitor, who never acts in a role: nobody was signed in. Choice 42. This also proposes an answer to the D3 note of the plan, whether a failed attempt comes from a person or a visitor.

If the answer is that a person always acts in a role, a new rule can require it for new events, added NOT VALID so that the events already written are left alone. The roles themselves are [[spec-q07-roles-fixed-set-organisation-define]].

Noted on 2026-12-02: the plan of phase 3, [[keys-and-sign-in]], adds events in which a signed-in org admin changes something: the vault, the model provider, the sign-in provider, the setting `single_sign_on_works`, an invite, an end date, a new recovery kit. It proposes that the org admin acts as org admin in each, and that a person who signs in through single sign-on does so in no role, as a passkey's sign-in does. Q's word on this question covers them too.

## Answer

Not answered. The builds propose, and Q has accepted none of it yet: for D1 (2026-11-30), the claim's event records the new person in no role; for D2 (2026-12-01), a sign-in and a sign-out record the person in no role, and a refused sign-in comes from a visitor (see above). For D3 (2026-12-01), a sign-in with a recovery code that passes records the person in no role, and a refused attempt comes from a visitor ([[emergency-rule-choices]], choices 32 and 33). For D4 (2026-12-01), no person acts at all: the code is made by the server, by a command, and whoever uses it is a visitor, because they proved only the code ([[reset-choices]], choice 36). The question stays open for Q's word on D1, D2, D3 and D4. Was "The question stays open for D3's successful emergency sign-in, and for Q's word on D1 and D2" until 2026-12-01, when D3 was built. Was "For D1 only … The question stays open for D2 and D3, and for Q's word on D1" until 2026-12-01.
