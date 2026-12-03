---
title: "Until there is a mail server, how does a reminder to answer an interview reach a person?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-12-02
updated: 2026-12-03
sources:
  - docs/spec/functional-spec.md
  - wiki/decisions/setup-and-onboarding-decisions.md
  - crates/observatory-server/migrations/0002_audit_log.sql
related:
  - "[[interviews]]"
  - "[[how-an-invite-link-reaches-a-person]]"
  - "[[who-may-be-handed-an-interview]]"
  - "[[unit-home-and-the-first-screens-beyond-setup]]"
  - "[[order-of-phases-4-and-5]]"
  - "[[interview-question-sets-draft]]"
  - "[[checklist-records-and-sample-unit]]"
  - "[[the-desk-for-setup-questions-and-its-place-in-the-app]]"
  - "[[mail-server-transports-settings-and-what-is-sent]]"
tags:
  - interviews
  - reminders
  - phase-4
---

## Question

1. Without a mail server, how does a reminder reach a lead who has not answered?
2. Who or what decides that 3 working days have passed, when the server has no scheduler and no time zone of the company?
3. What does "Remind now" do?

## Why it matters

### What is decided

- "A lead who has not answered gets a reminder after 3 working days. The org admin can remind at once or answer instead." (Rules, Decided; first a smaller point that Q reviewed.)
- "Email: Optional. Without it, invites and reminders are links and Desk items." The checklist: "Email is not set up, so invites and reminders are links on the Desk."
- "A unit lead never answers: The interview stays under 'Waiting on others'. Remind, hand it to someone else, or answer it. Other units are not blocked."
- Phase 5 brings the optional mail server (5.4).

### What the code implies

- The server acts only when a request or a command comes. The audit log's rule `audit_event_server_acts_by_command` says so, and its comment names the change a schedule would need: a new way in, in a migration.
- The server has no time zone of the company. Phase 3's plan proposes ends of days in UTC for end dates.
- There is no Desk (S5) in `app/`.

### 1. How it reaches a person

A reminder that only shows inside Observatory reaches nobody who does not open it. That is the gap.

| Option | Cost or risk |
| --- | --- |
| A. In the app only: a line on the lead's own "waiting on you" list, and on the org admin's list of who is late, with "Copy the link again" so the org admin sends it by their own means | Works with no mail. The reminder reaches the lead through the org admin, as invite links do |
| B. A, and the mail server moves into phase 4 | Reminders reach people. Phase 4 grows, with a mail server's settings, secret and route out ([[order-of-phases-4-and-5]]) |
| C. Nothing until phase 5 | Setup can stall on one lead with nothing to show it |

### 2. Counting 3 working days

| Option | Cost or risk |
| --- | --- |
| A. Computed when a page asks: "waiting since" and the company's working days give "late" or not | No scheduler, no new way in for the audit log. Nothing happens at the third day; it shows when someone looks |
| B. A schedule in the server that writes a reminder at the third day | A real reminder event. Needs the audit log's rule changed, and a scheduler that survives restarts |

The working days and time zone come from the company interview ([[interview-question-sets-draft]], question C2) or a form; until then Monday to Friday in UTC.

### 3. "Remind now"

The plan proposes: an org admin's press records an audit event `interview.reminded` (ids only), puts a line on the person's list, and offers the link to copy. Once a mail server exists, the same press sends the mail.

### Claude's recommendation

1: A. 2: A. 3: as proposed. These are Claude's; Q decides.

### What it blocks

B4 of [[interviews]].

Noted on 2026-12-03: the draft plan of phase 5, [[checklist-records-and-sample-unit]], adds the mail server (its group F). With one, "Remind now" also sends a mail. A mail sent by itself at the third working day still needs the audit log's rules changed, so the plan leaves it to Q ([[mail-server-transports-settings-and-what-is-sent]], point 5). Phase 4's lines on a person's list may become the first kinds of item on a small Desk ([[the-desk-for-setup-questions-and-its-place-in-the-app]]). Without a mail server, everything on this page stays as it is.

## Answer

Not answered.
