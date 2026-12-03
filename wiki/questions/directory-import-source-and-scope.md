---
title: "Where does directory import read people and teams from, and what may an import do?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-12-02
updated: 2026-12-03
sources:
  - docs/spec/functional-spec.md
  - docs/proposals/onboarding/src/setup.js
  - crates/observatory-server/migrations/0001_install_and_claim.sql
  - crates/observatory-cli/templates/compose.yaml
related:
  - "[[keys-and-sign-in]]"
  - "[[single-sign-on-people-accounts-roles-and-sessions]]"
  - "[[single-sign-on-libraries-and-saml-in-the-first-release]]"
  - "[[server-route-to-the-internet]]"
  - "[[licences-of-what-phase-3-adds]]"
  - "[[invisible-characters-in-names-and-emails]]"
  - "[[removing-a-person-named-in-the-audit-log]]"
  - "[[setup-and-onboarding-decisions]]"
  - "[[onboarding-flow]]"
  - "[[install-and-claim]]"
  - "[[how-the-unit-interview-finds-its-unit]]"
  - "[[interviews]]"
  - "[[checklist-records-and-sample-unit]]"
  - "[[what-the-records-check-compares-against-in-the-first-release]]"
tags:
  - sign-in
  - directory
  - phase-3
---

## Question

The spec says, as Decided: "People and teams can come from the directory" (step 5), and the sign-in provider's record has "directory import on or off". It names no source and no scope.

1. From what does Observatory read the directory?
2. What comes in: people only, or teams too, and which fields?
3. Is it one import or a standing one, and what happens to a person who is gone from the directory?
4. What may an import change by itself?

## Why it matters

Step D5 of [[keys-and-sign-in]] cannot be planned in detail without the answer; the plan sizes it at 3 days for one source as a guess. Phase 4 builds on it: "Units, leads and people drafted from the interview and the directory" (feature J9, step 4.4 of [[onboarding-flow]]).

### What is known

- The prototype has one switch in step 5, "Bring in people and teams from the directory", and later the line "182 people in 9 teams came from Microsoft Entra ID". The numbers and the vendor are sample data.
- When no directory is connected, the prototype says: "add people from a staff list or one by one".
- OpenID Connect and SAML say who a person is when that person signs in. Neither lists the people of a company. So an import needs a second way to the directory.
- The server has no route to the internet ([[server-route-to-the-internet]]), and many installs cannot be reached from it either ([[install-and-claim]], Risks).

### 1. The source

| Option | What it needs | Cost or risk |
| --- | --- | --- |
| A. The provider's own directory API, one adapter per vendor | A route out to each vendor, and a consent in the vendor's admin pages for an app that may read every user and group | Matches the prototype's line. Three adapters for the three vendors the prototype names, each with its own API, its own rights and its own changes over time. A wide read right at the company's directory |
| B. SCIM: the provider pushes people and groups to Observatory | An address of Observatory that the provider can reach, and a token | One standard for many providers. The provider must reach the server, which a server inside a company's network often does not allow. Not every plan of every provider includes it, by Claude's knowledge |
| C. LDAP, read from the company's own directory server | A route to that server inside the network, and an account that may read | Nothing leaves the network. Fits companies with their own directory; not those whose directory lives at a cloud provider. A new crate (`ldap3`, licence to check) |
| D. A file: the org admin uploads a staff list | Nothing outside | Always works, and is what the prototype offers without a directory. It is not "from the directory" as the spec says it |
| E. No import: people appear when they first sign in, or are added one by one | Nothing | Least to build. Phase 4 then has no people to draft units from before they have signed in |

### 2. and 3. The scope

| Point | Options |
| --- | --- |
| What comes in | Name and work email only; or also the team and the manager, which phase 4 would use for units and leads |
| How often | Once, when the org admin presses; or on a schedule; or pushed (B) |
| A person gone from the directory | Nothing happens; or the person is marked; or their sessions end. No person can be deleted once the audit log names them ([[removing-a-person-named-in-the-audit-log]]) |
| How many | Setup must fit 20 to 500 people (decision O8) |

### 4. What an import may change

The intent's constraint: nothing changes an access grant without a person, and every change is logged. So, by its reason, an import may add people as people who hold no role, and may not grant, change or take away a role or a unit by itself. Whether a person who was imported may sign in before someone has confirmed them is part of [[single-sign-on-people-accounts-roles-and-sessions]], point 2.

The self-hosted constraint bears on the source: A sends requests to a vendor outside the network and brings personal data in; B opens the server to the vendor; C and D keep everything inside.

### Claude's recommendation

For the first release: D, the uploaded staff list, built so that a second source can be added behind the same step, and one of A to C chosen by what the first real company uses. Claude says plainly that this is less than the spec's sentence, and that choosing it is a change to a Decided line. If the spec's sentence must hold as written in the first release, then A for one vendor first, named by Q. One import at a time, by a person's press; names, emails and teams; an import grants nothing. These are Claude's; Q decides.

### What it blocks

D5 only. It can wait until group D starts. It also decides whether [[licences-of-what-phase-3-adds]] must look at `ldap3`.

Noted on 2026-12-02: the draft plan of phase 4, [[interviews]], drafts step 7's units and people from confirmed facts of the company interview, the directory if there is one, and people the org admin adds by hand (its step E1). So it works with any answer here, option E included. Teams and managers from the directory would let step 7 propose units and leads before the company interview names them ([[how-the-unit-interview-finds-its-unit]]).

Noted on 2026-12-03: the draft plan of phase 5, [[checklist-records-and-sample-unit]], proposes the directory as the first source of records for the records check, if D5 is built (its step C1). It can back facts about people, teams and leads, not work or volumes. With option D, an uploaded staff list, the check compares the interview with a list the org admin gave, not with a live system ([[what-the-records-check-compares-against-in-the-first-release]]).

## Answer

Not answered.
