---
title: "The optional mail server: SMTP only, with which TLS and sign-in, set where, sending what, and do reminders go by themselves?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-12-03
updated: 2026-12-03
sources:
  - docs/spec/functional-spec.md
  - docs/proposals/onboarding/src/checklist.body.html
  - docs/proposals/onboarding/src/setup.body.html
  - crates/observatory-server/migrations/0002_audit_log.sql
  - crates/observatory-cli/templates/compose.yaml
  - wiki/docs/install-guide.md
related:
  - "[[checklist-records-and-sample-unit]]"
  - "[[reminders-without-a-mail-server]]"
  - "[[how-an-invite-link-reaches-a-person]]"
  - "[[server-route-to-the-internet]]"
  - "[[licences-of-what-phase-3-adds]]"
  - "[[company-name-before-sign-in]]"
  - "[[spec-q12-starts-run-first-release]]"
  - "[[install-guide]]"
  - "[[keys-and-sign-in]]"
  - "[[interviews]]"
tags:
  - mail
  - install
  - phase-5
---

## Question

Step 5.4: "Optional mail server for invites and reminders." Its check: "Setup finishes with no mail server."

1. Which way of sending: SMTP only, or also a mail service's HTTP interface?
2. Which TLS, and which sign-in to the mail server: none, a user name and password, OAuth 2.0?
3. Where is it set: in the app by an org admin, or by the host tool at install or by a later command? And so where does its password live?
4. What is sent: invites and reminders only, or also a notice of a question on the Desk, and a mail at a hand-off? May a mail name the company?
5. Does a reminder go by itself after 3 working days, or only when a person presses "Remind now"?

## Why it matters

### What is decided

- O13: "A one-time invite link the org admin sends. Email is optional." Decision 13: "Observatory can email it if a mail server is added."
- The smaller point "Email": "Optional. Without it, invites and reminders are links and Desk items. Setup needs no mail server."
- The checklist: "Email is not set up, so invites and reminders are links on the Desk. Add a mail server in Admin to send them by email." Step 5's note: "If you add a mail server later in Admin, Observatory can send the links for you."
- Rule: "No secret typed in setup is stored in Observatory's database. The model key, the sign-in secret and connection details all go to the vault."
- Rule: "A lead who has not answered gets a reminder after 3 working days. The org admin can remind at once or answer instead."
- J15 is P2.

### What the code implies

- The server makes no outgoing call today. Phase 3's step A2 adds an HTTP client and a route out ([[server-route-to-the-internet]]). SMTP is another protocol: it needs its own crate and goes through the same route. If Q chose a proxy that lets named hosts through, it must pass SMTP too.
- The audit rule `audit_event_server_acts_by_command` says that the server acts only on a request or a command. A reminder sent at the third working day with nobody pressing needs a new way in for the server, in a migration, and a scheduler that survives restarts ([[reminders-without-a-mail-server]]).
- The install's notice is printed by the host tool before the install starts. It names the outside calls that the install makes ([[install-guide]], section 4). A mail server that an org admin adds later is not in that notice.
- An audit event holds no free text: a mail's event holds the person's id and a kind, never an address or a body.
- The company's own vault is chosen at step 3, in the browser, after the install. So a password that the host tool asks for at install could not go into it.
- No SMTP crate is in this machine's cargo registry, so no licence was checked ([[licences-of-what-phase-3-adds]] is the pattern for the trial, step A1).

### 1 and 2. Way of sending, TLS and sign-in

| Option | Cost or risk |
| --- | --- |
| SMTP with STARTTLS or TLS from the start; sign-in none or a user name and password; a server without TLS refused | Works with a company's own relay and with most mail services. Claude recalls, and did not check, that some large hosted services are moving SMTP away from passwords towards OAuth 2.0 |
| The same, plus OAuth 2.0 for the large hosted services | Works where passwords are refused. A sign-in flow per service, its tokens kept in the vault and refreshed |
| A mail service's own HTTP interface | One vendor's interface each. Another outside call, of another shape |
| SMTP without TLS allowed, for a relay on the company's own network | Some relays have none. A password and every invite link cross the network in the clear |

### 3. Where it is set

| Option | Cost or risk |
| --- | --- |
| A. In the app, by an org admin, next to phase 3's list of people; the password to the vault | Matches "Add a mail server in Admin" and the vault rule. The org admin may set it without access to the server. The install's notice does not name it, so the mail screen must |
| B. The host tool asks at install, or `observatory mail` later; the password as a file in `secrets/` beside the database's | Whoever runs the server decides. The password is outside the vault, against the rule's reason (one place for secrets), and the host tool's notice can name the call |
| C. The host tool writes host, port and sender into the settings file; the app takes the password into the vault | Each part where its person is. Two places to change one setting |

### 4. What is sent

| Mail | To | Holds | Never holds |
| --- | --- | --- | --- |
| An invite (phase 3's E2) | The invited person's work email | Their name, who invited them, the link, when it ends | Any answer, fact or record |
| A reminder to answer an interview (phase 4's B4) | The person it is assigned to | Which interview, who reminded them, a link to Observatory's address without a token | The interview's answers |
| A test mail | The org admin who pressed it | That it is a test | Anything of the company |
| Optional: a question waits on the Desk | The person it is for | That a question waits | The fact, the records, any number |
| Optional: a hand-off to a person with an account | That person | Which interview | The answers so far |

Whether a mail may name the company: Q decided that a visitor's browser does not see the company's name ([[company-name-before-sign-in]]). A mail goes to a work email that Observatory already knows, which is less open than a page, and a mail with no company's name looks like a phishing mail.

The mail server sends only. It reads no inbox. "An email arriving" as the start of a run, the register's default for [[spec-q12-starts-run-first-release]], is a later phase's.

### 5. Reminders by themselves

| Option | Cost or risk |
| --- | --- |
| Only on "Remind now", which an org admin presses; the org admin's list shows who is late | Fits the audit log's rules as they are. The decided "reminder after 3 working days" is then a line that shows who is late, not a mail |
| A mail at the third working day, sent by the server alone | Matches the decided rule. A migration of the audit log's rules, a scheduler, and the company's working days and time zone |

### Claude's recommendation

1 and 2: SMTP with TLS required, sign-in none or a user name and password, OAuth 2.0 later if F2's proof by hand finds it needed. 3: A. 4: invites, reminders and the test mail; no mail for Desk questions or hand-offs yet; a mail may name the company. 5: on "Remind now" only, in this phase. These are Claude's; Q decides.

### What it blocks

A1's result, F1 to F4 and I1 of [[checklist-records-and-sample-unit]].

## Answer

Not answered.
