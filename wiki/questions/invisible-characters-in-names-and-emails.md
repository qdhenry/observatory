---
title: "Which invisible characters may a name or an email hold, and are they normalised?"
type: question
project: observatory
status: open
priority: P3
owner: Q
created: 2026-11-30
updated: 2026-12-02
sources:
  - crates/observatory-server/src/setup/account.rs
  - crates/observatory-server/migrations/0001_install_and_claim.sql
  - app/wording.ts
related:
  - "[[phase-2-open-points]]"
  - "[[install-and-claim]]"
  - "[[first-account-with-a-passkey]]"
  - "[[first-account-choices]]"
  - "[[database]]"
  - "[[observatory-server]]"
  - "[[account-screen]]"
  - "[[app]]"
  - "[[keys-and-sign-in]]"
  - "[[single-sign-on-people-accounts-roles-and-sessions]]"
  - "[[directory-import-source-and-scope]]"
  - "[[how-an-invite-link-reaches-a-person]]"
  - "[[interviews]]"
tags:
  - database
  - setup
  - security
---

## Question

Step 2 of setup takes the person's name, the work email and the company's name. Which characters that show nothing may they hold, and should the server normalise them, to NFC or further, before it stores and compares them? A choice of rules is wanted before the phase that brings invites and more local accounts.

## Why it matters

Since step D1 ([[first-account-with-a-passkey]], choices 33, 34 and 36 of [[first-account-choices]]) the server reads the three fields as the database's rules do:

- A name and a company's name refuse control characters, the line and paragraph separators, and the characters that embed, override or isolate the direction of text (U+202A to U+202E, U+2066 to U+2069). They take the zero-width space, the zero-width joiner and non-joiner, the left-to-right and right-to-left marks, the soft hyphen and the byte order mark. A test keeps "Zoë" followed by a zero-width joiner and "Ng" as typed.
- An email refuses white space and the same characters, but not the zero-width characters, which Unicode does not count as white space.
- Nothing is normalised. Two emails that look the same, one written with a composed "é" and one with "e" and a combining accent, or one with a zero-width space, are stored as two emails. The database's unique index is on `lower(email)` ([[database]]).

By the same rules a name made only of zero-width spaces passes: it has 1 to 200 characters, and none of them is white space or refused.

One person makes one account today, so nothing collides yet. Once invites exist, an email that looks like another's could make a second account for the same address, or confuse who an invite went to. The app's sentence for a refused name already says that pasted text can hide characters.

Changing the rules means a migration of the domain `plain_name` and the rule `person_email_has_its_form`, and the server's checks with them.

| Option | Cost |
| --- | --- |
| Keep the rules, and normalise to NFC before storing | Composed and decomposed forms become one; zero-width characters stay |
| Refuse format characters (the category Cf) in an email; keep the joiners in names, which some scripts need | Some invisible characters stay in names |
| Compare emails by a folded form (NFKC and case folding), and store them as typed | A second column or index; a rule to keep in step with Unicode's versions |
| Leave it as it is | The collisions above, once invites exist |

Noted on 2026-12-02: the phase that brings invites is planned, as a draft: [[keys-and-sign-in]]. Its steps D1 and E1 compare emails, for a person who signs in through the company's sign-in provider and for an invite ([[single-sign-on-people-accounts-roles-and-sessions]], [[how-an-invite-link-reaches-a-person]]). An answer before those steps saves a second migration of the same rules.

## Answer

