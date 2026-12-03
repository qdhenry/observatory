---
title: "Blanking a passage: what of the copies already sent to a model provider, in old row versions and in backups, and how is it done from the keyboard?"
type: question
project: observatory
status: open
priority: P1
owner: Q
created: 2026-12-02
updated: 2026-12-02
sources:
  - docs/spec/functional-spec.md
  - docs/proposals/onboarding/src/checklist.body.html
  - docs/proposals/onboarding/src/setup.js
  - crates/observatory-server/migrations/0002_audit_log.sql
  - https://nsh.dev/elements/text-selection.md
related:
  - "[[interviews]]"
  - "[[which-model-reads-answers-into-facts-and-what-it-is-sent]]"
  - "[[how-long-answers-and-documents-are-kept-and-who-may-delete-them]]"
  - "[[what-a-document-is-in-an-interview]]"
  - "[[audit-log]]"
  - "[[audit-log-choices]]"
  - "[[what-to-report-to-nsh]]"
  - "[[order-of-phases-4-and-5]]"
  - "[[install-guide]]"
tags:
  - interviews
  - privacy
  - accessibility
  - phase-4
---

## Question

1. A passage blanked after its answer was read has been sent once to the model provider. What does Observatory do, and what does the screen say?
2. The database keeps old versions of a changed row until they are cleaned, and its write-ahead log and any backup hold the passage. Does "cannot be read back by any role" reach them?
3. A fact drawn from the passage stays, by decision. What if the fact's own words repeat what was blanked?
4. Can a document's passage be blanked, and a whole document?
5. How does a person blank a passage from the keyboard, when NSH's selection starts with a pointer?

## Why it matters

### What is decided

- O15: "The full answers, each linked to its facts. An org admin can blank out a passage, and the blanking is logged." J14 is P1.
- Check 4.5 of the onboarding plan: "The blanked text cannot be read back by any role."
- The prototype: "Blank it out for good? Nobody can read it again, and the blanking is logged. Facts drawn from it stay." And the log line: "Logged: … blanked out a passage of answer 2 in the Accounts Payable interview. The facts drawn from it stay, and still link to the answer." The prototype's example passage told of a colleague's medical leave, so the reason for blanking is personal data said in an answer.

### What the code implies

- An audit event holds no free text (`audit_event_details_have_their_form`), so the event of a blanking holds the answer's id, the blanking's id, and two numbers: where the passage starts and how long it is. It cannot hold the passage, and so the audit log is no copy of it.
- The server logs the path of a request only. An answer's text is never in a log.
- PostgreSQL keeps the old version of a row after an update until a vacuum frees it, and the write-ahead log holds the old text until it is recycled. Phase 2 has no backup of its own ([[install-guide]] says backups are not built); a company that backs up the database's volume holds the passage in each backup.

### 1. The provider's copy

| Option | Cost or risk |
| --- | --- |
| A. Say it plainly: the confirmation says the passage was sent to [provider] for reading on [date], and that Observatory cannot remove it there | True. The org admin knows what blanking does not reach |
| B. Hold a reading until the person confirms the answer is fine to send | Every answer needs a press before reading; slower interviews |
| C. A local model for the interviews ([[which-model-reads-answers-into-facts-and-what-it-is-sent]]) | Nothing to reach outside. Q's choice of model |

### 2. Old rows and backups

| Option | Cost or risk |
| --- | --- |
| A. The server's promise covers what any role can read through Observatory and the application's database role; old row versions, the write-ahead log and backups are named on the install guide as copies a blanking does not reach | True and buildable. A person with the database's owner password or a backup can still find the text for a time |
| B. A blanking also runs a vacuum of the table and asks for a checkpoint | Shortens the time old versions stay. Needs rights the application does not have today; backups still hold it |
| C. Store answers encrypted with a key per answer, kept in the vault; a blanking re-encrypts | Backups of the database alone are then unreadable. Much more to build; the vault's key and the backup together still read old answers |

### 3. A fact that repeats the passage

| Option | Cost or risk |
| --- | --- |
| A. The facts stay as they are, as decided; the confirmation lists the facts drawn from the passage so the org admin can change them | As decided. The org admin may need a second act |
| B. A fact can be blanked too, with its own event, leaving its kind and its source | Covers the case fully. A change to the decision "Facts drawn from it stay" in spirit |

### 4. Documents

A document's text is stored read out of it, and the document's bytes are stored too ([[what-a-document-is-in-an-interview]]). Blanking a passage of the text leaves the bytes. The plan proposes: a passage of a document's text can be blanked, and a document as a whole can be removed by an org admin, which removes its bytes and its text and leaves its facts with their source marked "removed".

### 5. From the keyboard

NSH's documentation, read on 2026-12-02, says a selection starts with a pointer, a double click or a long press; on macOS Shift and the arrows extend it; Ctrl or Cmd and A select everything. It documents no way to place a selection with the keyboard alone. WCAG 2.2's success criterion 2.1.1 asks that every function work from a keyboard.

| Option | Cost or risk |
| --- | --- |
| A. Choose by sentence: each sentence of the answer is an item the keyboard can reach and mark; "Blank out" blanks the marked sentences | Works from the keyboard and with a screen reader. Coarser than a free selection |
| B. Free selection, as the prototype | Finer. Fails 2.1.1 unless NSH allows keyboard selection |
| C. Both | Both needs met. More to build and test |

### Claude's recommendation

1: A, and the plan names the provider and date of each reading. 2: A, with B if A1 shows it is cheap. 3: A. 4: as proposed. 5: C, with A first. These are Claude's; Q decides.

### What it blocks

F1, F3 and I1 of [[interviews]].

## Answer

Not answered.
