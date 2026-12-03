---
title: "How does a person from single sign-on map to a person, an account and roles, and what are their session's rules?"
type: question
project: observatory
status: answered
priority: P1
owner: Q
created: 2026-12-02
updated: 2026-12-03
sources:
  - docs/spec/functional-spec.md
  - crates/observatory-server/migrations/0001_install_and_claim.sql
  - crates/observatory-server/src/session.rs
  - crates/observatory-server/src/sign_in.rs
  - crates/observatory-server/src/audit.rs
  - CLAUDE.md
related:
  - "[[keys-and-sign-in-decisions]]"
  - "[[keys-and-sign-in]]"
  - "[[sign-in-test-and-turning-single-sign-on-on]]"
  - "[[single-sign-on-libraries-and-saml-in-the-first-release]]"
  - "[[directory-import-source-and-scope]]"
  - "[[invisible-characters-in-names-and-emails]]"
  - "[[a-person-acting-in-no-role]]"
  - "[[spec-q07-roles-fixed-set-organisation-define]]"
  - "[[spec-q16-one-organisation-per-install]]"
  - "[[removing-a-person-named-in-the-audit-log]]"
  - "[[database]]"
  - "[[database-choices]]"
  - "[[setup-state-choices]]"
  - "[[sign-in-choices]]"
  - "[[sign-in-options-in-a-signed-cookie]]"
  - "[[interviews]]"
tags:
  - sign-in
  - database
  - roles
  - phase-3
---

## Question

When a person signs in through the company's sign-in provider:

1. Which person in Observatory are they, and by what are they matched?
2. May a person be made at their first sign-in, or must a person exist first?
3. What does their session hang from, when the tables tie a session to an account and an account is a local account?
4. Which roles do they get?
5. Do their sessions follow the rules of a passkey's session: 12 hours without use, 7 days at most?
6. What is the first org admin, who then has a passkey account and a work account?

## Why it matters

### What the code holds today

- `person` has a name and a work email, unique by `lower(email)`. Nothing is normalised ([[invisible-characters-in-names-and-emails]]).
- `account` is, in the migration's own words, "an account that Observatory keeps itself, for one person (spec record 'Local account')". One account for a person (`account_one_per_person`); one emergency account for the install (`account_one_emergency`).
- `session.account_id` points at `account`. `session::start` takes an account. A passkey, a recovery code and a session all hang from the account.
- `role_grant` knows one role, `org_admin`, and one grant with no granter, the claim's.
- `CLAUDE.md`: a session starts only after every proof, is rotated only at a new sign-in, and its cookie is set after the commit.
- The spec: "The Person record gains how they sign in."

### 1. The match

| Option | Cost or risk |
| --- | --- |
| By the provider's own id for the person (the pair of issuer and subject), stored at the first sign-in | The id never changes when an email does. The first sign-in still needs another way to find the person |
| By email alone, at every sign-in | Simple. It trusts the provider to have checked the email, and to never give one person another's email. A provider where a person can set their own email then lets them become anyone |
| By email at the first sign-in, only when the provider says the email is checked, and by the provider's id from then on | The usual middle. It needs a rule for comparing emails, which is open, and a decision for a provider that does not say whether an email is checked |

### 2. A person at first sign-in

| Option | Cost or risk |
| --- | --- |
| Anyone the provider lets in becomes a person, with no role | No list to keep. Everyone in the company's directory can open Observatory; what they see with no role is nothing yet, and must stay nothing |
| Only a person who exists already may sign in: imported from the directory, or added by an org admin | A person decides who is in, as the intent asks for access. Someone must add people before they can sign in, which is what directory import and phase 4's "units and people" do |

### 3. What the session hangs from

| Option | Cost or risk |
| --- | --- |
| A. Every person who signs in has a row in `account`, of a kind: `local` or `single_sign_on`. Passkeys and recovery codes belong to local ones only | The smallest change: `session` and `session::start` stay. The table then means "a way in", not the spec's "Local account", and the first org admin would need two accounts for one person, against `account_one_per_person` |
| B. A session hangs from the person; how they signed in is a column of the session | Closest to the spec's words. `session`, its rules, its trigger, `session::start` and `end_all_of`, the reset and every test of them change. A migration that touches the table every signed-in browser uses |
| C. A new table for identities from the provider, and `session` points at either an account or an identity | Both kinds are explicit. Two columns of which one is set, and every reader of a session learns both |

### 4. Roles

The database knows `org_admin` alone. The spec's service names unit member, approver, unit admin, org admin and All activity viewer, and [[spec-q07-roles-fixed-set-organisation-define]] is open with "a fixed set of five" as its default. Phase 4 grants roles when units and people are confirmed.

| Option | Cost or risk |
| --- | --- |
| A person from single sign-on has no role until a person grants one in Observatory | "A person decides" holds. Phase 3 then needs exactly one grant: the first org admin's work identity must be an org admin, or the sign-in test proves too little ([[sign-in-test-and-turning-single-sign-on-on]]) |
| Roles come from the provider's groups | Less work for the org admin. An access grant then changes without a person in Observatory deciding and without an event here, against the intent's constraint as it reads |

### 5. Session rules

| Option | Cost or risk |
| --- | --- |
| The same 12 hours and 7 days, kept by the same trigger | One rule. A person removed at the provider keeps their Observatory session for up to 7 days |
| Shorter for single sign-on, or checked again with the provider now and then | A removed person is out sooner. More calls to the provider, and a rule per kind of session |
| An org admin can end a person's sessions at once | `session::end_all_of` exists. It needs a place in the list of people (step E5 of the plan) |

The provider's own sign-out, where a sign-out at the provider ends Observatory's session, is not asked for by the spec and is not in the plan.

### 6. The first org admin

The spec says that once single sign-on works the claim's account "is kept for emergencies only". So the person who claimed the install has two ways in: the emergency account, with passkey and code, and their work account. By the code, that person is one row in `person` with the claim's role grant. If their work email at the provider is the email they typed at step 2, a match by email finds them and they are an org admin through single sign-on at once. If it is not, the match fails, and the plan must say what happens: a second person, or a step where the signed-in org admin ties the work identity to themselves during the test. The test is the natural place: they are signed in with the passkey when they press "Test sign-in".

### What the intent implies

"A person decides: nothing changes … an access grant without a person, and every change is logged." That speaks against roles from the provider's groups and against letting in anyone the provider lets in, unless a person has said so once, on a screen, as a logged choice.

### Claude's recommendation

1: by email at first, only when the provider marks it checked, then by the provider's id. 2: only a person who exists. 3: Claude leans to B, the session on the person, because it is what the spec's words describe and it removes the two-accounts problem of the first org admin; it is also the largest change, and A is the cheap one. 4: no role from the provider. 5: the same rules, and an org admin can end a person's sessions. 6: the sign-in test ties the work identity to the signed-in org admin. These are Claude's; Q decides each, and 3 should be settled before any migration of the phase is written.

### What it blocks

D1 (the tables), D2 and D3 (what a passed sign-in does), D4 (whose sign-in passes the test) and D5 (what an import makes).

## Answer

**Answered by Q on 2026-12-03, parts 1 to 4.** The decision page is [[keys-and-sign-in-decisions]], decisions 10 and 11. The status was `open` until 2026-12-03. Was "Not answered." until 2026-12-03.

1. **The match:** at the first sign-in, by email, only when the provider marks the email as verified; from then on, by the provider's own id (the issuer and the subject).
2. **A person at first sign-in:** only a person who already exists may sign in, imported or added by an org admin.
3. **The session: option B.** A session belongs to a person; how they signed in is a column of the session. `session`, its rules, its trigger, `session::start`, `end_all_of`, the reset and their tests change in one migration. It is settled before any migration of phase 3 is written: step A3 of [[keys-and-sign-in]] says so first, and the migration is the phase's first.
4. **Roles:** no role ever comes from the provider's groups. A person in Observatory grants roles.

Parts 5 and 6 were Claude's recommendation and were not put to Q. What follows from Q's answer:

- **Part 5, the same rules: follows.** With every session on the person, in one table under one trigger, a session from single sign-on ends after 12 hours without use and after 7 days, as a passkey's does.
- **Part 5, an org admin can end a person's sessions at once: still open.** The answer does not cover it. Step E5's list of people is where it would go.
- **Part 6, the first org admin: still open in part.** When their work email at the provider is the email they typed at step 2, and the provider marks it verified, the match of part 1 finds them, and they are an org admin through single sign-on. When it is not, the answer gives no way: "only a person who exists" refuses the sign-in. Claude's recommendation, that the sign-in test ties the work identity to the signed-in org admin, is a second way to match, beside "by email only when verified", and Q has not chosen it. Step D4 needs the answer.
