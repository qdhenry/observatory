# Observatory functional spec

Nov 26, 2026 · @Q

## Status

This is a draft for validation, not yet a commitment. It records what the [Observatory prototype](https://claude.ai/artifact/ED4fXtFieQLomD8L2YheST) shows the product must do, screen by screen, and merges that into features, a data model and a list of open questions.

Every behaviour below is marked one of three ways:

- **Decided**: you said so in the project (date given).
- **Shown**: the prototype shows it and you reviewed the prototype.
- **Inferred**: the prototype implies it but does not settle it. Each inference that matters is an open question in the register near the end.

The implementation plan, backlog and gap register are written after you validate the features and answer the blocking questions. Nothing inferred goes into the plan unvalidated.

## Context

Observatory is a platform for AI-native business operations. A business unit describes a process in plain words, Observatory turns it into rules it can run with AI agents, and every run is logged, explainable and governed by an admin.

| Topic | Position | Basis |
| --- | --- | --- |
| Core pattern | If-this-then-that rules, plus cases that move through several stages | Decided 2026-11-26 |
| Users | Non-technical operators in a business unit, approvers, unit leads, an org admin | Shown |
| Organisation | Screens are organised by business unit, with an admin area across units | Decided |
| Hosting | Self-hosted first | Decided 2026-11-26 |
| Back end | Rust | Decided |
| Front end | NSH, used as it is, with no trial spike first | Decided 2026-11-26 |
| Skills and plugins | Managed by the organisation, allowed per unit | Decided |
| Observability | Logging, telemetry and evals are built in | Decided |
| All activity view | Can pause and stop a run or a whole process. Every intervention is logged. It cannot edit, retry or reroute | Decided 2026-11-26 |
| Access to that view | A role an admin grants to anyone, scoped by unit, with sensitive context hidden by role | Decided 2026-11-26 |
| Layout | Top navigation, no left sidebar. The bar holds the unit switcher and the unit's own pages (Home, Playbooks, Desk, Receipts, Learning). One Organization menu holds the pages that cover every unit (All activity, Logs, Data connections, Skills, plugins and agents, Admin). You chose this grouping on 2026-11-27. Slide-outs, not modals. Light theme by default | Decided 2026-11-26 |
| Dashboards (Unit home and All activity) | Both pages answer "what needs me right now" at first glance: alerts and anything waiting on a person lead. Healthy units, processes, playbooks and recent receipts are one line each and open on click; only what needs attention starts open. On All activity, Pause stays on the process row and Stop sits inside the opened process with its confirmation inline. Tooltips explain terms and numbers (status words, stage names, counts and costs) on hover, keyboard focus and tap. No feature is removed. | Decided by Q on 2026-11-27 (five-question interview); prototype Version 30. |
| Icons, motion and amount of text (every screen) | One icon set with one meaning per icon: navigation items, units, kinds of Desk item, statuses, stages, rule parts (when, if, then, unless), people versus agents versus the system, and the main actions. An icon never stands alone without a label or an accessible name. Motion is used only to show flow and activity: a dot travels along the connector between stages while work is flowing, holds when the process is paused and is absent on drafts; finished paths draw in once; live marks pulse; running steps spin; new feed lines slide in; slide-outs and opened rows ease in. With the reduced-motion setting, travelling and sliding stop and only a gentle fade remains. Text: no label above page titles, one short line under a title at most, long explanations move to tooltips or fold away, and on Learning only the first suggestion starts open. | Asked by Q on 2026-11-27; prototype Version 31. The specific icon choices and wording are proposals for Q to review. |
| Global search (every screen) | One search reaches everything a person may see: Desk items, runs and receipts, playbooks and rules, learning suggestions, people, agents, skills, plugins, data connections, pages and actions. It opens from a magnifier in the top navigation, with Ctrl or Cmd + K, or with the / key when the person is not typing in a field. It is a panel under the navigation, not a dimmed dialog. Matching is forgiving: parts of words, initials ("vi" finds Vendor invoices), spelling mistakes ("halcoyn"), everyday words ("bills" is read as invoices, "supplier" as vendor, "stuck" as waiting) and short questions ("who approves", "bills waiting on dana"). When it reads a word differently or corrects a spelling it says so in one line above the results. Results are grouped by kind, with what needs the person first, and the matching letters are marked. With nothing typed it suggests what is waiting on the person and the most used pages and actions. Keys: Up and Down move and wrap, Enter opens, Tab and Shift + Tab narrow to one group, Esc closes and returns focus to where it was; > limits to actions, @ to people, # to invoices and runs. Choosing a result goes straight to it: a Desk item opens that item, a run opens that run, a result in another unit switches unit first. Actions include adding a process, adding a data connection, granting access, switching unit and switching theme. | Asked by Q on 2026-11-27; prototype Version 32. The index in the prototype is sample data. What search covers in the first build is question Q28. |
| Contrast and legibility (every screen, light and dark) | All text meets a contrast of 4.5 to 1 against its background in both themes, including white text on filled buttons, status labels on tinted rows, small labels on number tiles and placeholder text. Filled buttons use a fixed fill that passes with white text in both themes. No text is smaller than 12px, except uppercase labels at 11.5px. No coloured glow under buttons or around cards; elevation uses neutral shadows only. A bordered box always has space between its edge and its text, and a card does not sit inside another card. | Q asked for the design checker findings to be fixed on 2026-11-27; prototype Version 34. Checked with the design checker on every screen in light and dark. |
| Working example | Vendor invoices in Accounts Payable | Illustration only. Decided 2026-11-26: the plan stays generic, with no customer or systems named yet |

**Not in the first build:** standing goals. You asked to keep it on the list as a future item, so it appears in the feature inventory as later work.

## Screens and routes

The prototype has ten screens, one shared top navigation and five slide-out flows. Ids here are used for traceability in the rest of the spec.

| Id | Screen | Reached from | Who uses it |
| --- | --- | --- | --- |
| NAV | Top navigation | Every screen | Everyone |
| S1 | Unit home | Nav: Home | Unit operators and leads |
| S2 | Describe a process | S1: Add a process | Unit operators |
| S3 | Playbook editor | Nav: Playbooks, S2: approve the access review | Unit operators |
| S4 | Rehearsal results | S3: Rehearse on the last 30 days | Unit operators and leads |
| S5 | Desk | Nav: Desk, S1: Open the Desk | Approvers and operators |
| S6 | Receipt | Nav: Receipts, S1 recent receipts, S9 | Anyone in the unit |
| S7 | Admin | Nav: Admin | Org admin |
| S8 | All activity | Nav: All activity | People granted the role |
| S9 | Process drill-down | S8: Open process | People granted the role |
| S10 | Data connections | Nav: Data connections | Org admin |
| S11 | Logs | Nav: Logs | Org admin, auditors, and unit leads for their own units |
| S12 | Learning | Nav: Learning, S1: suggestions banner, S6: after a correction | Unit operators and leads |
| S13 | Skills, plugins and agents | Organization menu, S7: Manage skills, plugins and agents | Org admin. Unit leads can look and propose |

| Id | Slide-out flow | Opens from |
| --- | --- | --- |
| F1 | Edit a rule | S3, any highlighted word in a rule. Also from F2 and F3 |
| F2 | Work a Desk item | S5, any item |
| F3 | Inspect a run | S8 feed, S9, F2 |
| F4 | Add a connection, six steps | S10 |
| F5 | Grant access to All activity | S7 |
| F6 | Inspect a log record, with links to connected records | S11 |
| F7 | Inspect an agent, skill or plugin: contents, where it is used, versions and rollout, history | S13 |
| F8 | Add to the library from Git, an upload or plain words | S13 |
| F9 | Review a commit or a proposal, publish it, send it back or undo it | S13 |

A slide-out is one panel deep. Opening a second one from inside the first replaces it and shows a Back link. Destructive confirmations appear inline, not in a second panel. Both are shown in the prototype and still need your confirmation (question Q9).

## Screen by screen

Each screen lists what it shows, what a person can do, and what the system must do behind it. All items are Shown unless marked otherwise.

### NAV · Top navigation

- Shows the organisation, a unit switcher, Home, Playbooks, Desk with a count of waiting items, Receipts, All activity with a live marker, Admin, Data connections and the signed-in person with their role.
- The unit switcher changes which unit every unit screen shows. Inferred: a person only sees units they belong to.
- Inferred: All activity, Admin and Data connections appear only for people with the matching role.
- The Desk count updates when an item is answered, without a reload.

### S1 · Unit home

- Shows four numbers for the unit today: waiting on you, runs, share handled without a person, and AI cost.
- Lists the items waiting on a person, the unit's playbooks with their stage (draft, rehearsal, shadow, live), and recent receipts.
- Actions: add a process, open the Desk, open a playbook, open a receipt.

### S2 · Describe a process

- A person types what should happen in plain words, as they would brief a new hire.
- Voice input: "Say it out loud" writes the spoken words into the description. The page states that nothing is kept except the words. You asked for this on 2026-11-26.
- Three ways to teach by example: forward 3 to 5 real emails to a teaching address, upload a tracker spreadsheet, or talk it through.
- "Continue: see what it needs" goes to step 2, the access review below. Only after approval is the playbook drafted. A draft cannot touch real work.
- The system must read the description back as rules, raise a question for each gap instead of guessing, and offer a rehearsal on past cases.

**Step 2: access review.** You asked for this on 2026-11-27. After the description is submitted, and before any playbook is drafted, Observatory shows what the process needs and asks for approval.

- Systems it will reach. One line per system and kind of access, read and write listed separately, each with what it will do there, the words in the description that led to it, and whether the unit is already allowed to use it.
- Skills it will use, with version, status and test results.
- What it will be allowed to do, set against the unit's ceilings: how far it acts alone, money moved per run, emails sent per day, AI spend per day, and the people it will ask.
- The person can leave out anything that is not required to start. Each one left out states what Observatory will do instead, for example send those cases to the Desk for a person.
- The person approves what the unit already allows. Anything beyond that, such as a write that moves money or a system that is not connected yet, goes to the org admin as a request.
- Until the admin answers, the draft and its rehearsal run with read-only access and the playbook cannot go live.
- Both approvals are logged. A later change to the playbook that needs something new raises a new request for only the new items.
- Least access: the agent asks for the narrowest access that does the job, for example named tabs of a sheet with account numbers hidden, or free and busy times for one person's calendar.

### S3 · Playbook editor

- A playbook has a name, a unit, a lifecycle (draft, rehearsal, shadow, live) and a set of stages a case moves through, with a live count per stage.
- Rules read as sentences: When, If, Then, Unless. Each rule shows how often it applied in the last 30 days.
- Every highlighted value in every rule can be changed. Clicking one offers preset choices and a free-text box. A preset changes that one value. Free text makes the agent re-read the whole playbook end to end and show everything else it would change, with keep and undo. You asked for this on 2026-11-26.
- Changing a value shows the effect on past cases straight away, for example how many of 247 invoices would be paid without a person.
- Exceptions can be switched on and off, and Observatory suggests new ones from past cases.
- "Add a rule in your own words" accepts a new rule as free text.
- Questions from Observatory: gaps it found, each with the number of past cases affected and one-click answers. An answer becomes part of a rule.
- Definitions used by the rules, such as "new vendor", are listed and can be shared across a department.
- The skills and plugins the playbook uses are listed.
- Edits stay in the draft until rehearsed and taken live.

### S4 · Rehearsal results

- Replays the draft against every case from the last 30 days. Nothing is sent or paid.
- Shows the outcome split, and how many cases the team handled the same way.
- For each differing case: a would-be receipt, what the team really did, and two answers. "Looks right" saves it as a test case. "This is wrong" asks what should have happened, proposes a rule change with its impact, and replays on acceptance.
- Actions: go back to the rules, or start shadow mode.

### S5 · Desk and F2 · Work a Desk item

- Lists everything waiting on a person in the unit: approvals, questions, shadow disagreements and cases no rule matched. Each shows who it is for and how long it has waited.
- Opening an item shows the case, why the person is being asked, what was checked, the rule that fired with each clause marked, and the evidence.
- Actions: approve, change something, ask a question. From the item a person can open the rule (F1) or the whole run (F3).
- A plugin can supply its own card for an item, as the AP payments plugin does.
- If nobody answers in 3 days the approver is reminded, the unit lead is told and a backup approver is named.
- Every answer is kept as a test case for the playbook.

### S6 · Receipt

- A plain-language record of one finished run: what happened, in order, with times, the rule and skill behind each step, and the stage trail.
- Shows people involved, working time, AI cost, playbook version and autonomy level.
- Actions: "This was wrong", which asks what should have happened and keeps the case as a test, and "View the technical trace".

### S7 · Admin and F5 · Grant access

- Catalog of skills and plugins: version, kind, status (published, in review, connected, signed), test cases passing, and the units allowed to use each.
- Per unit: the most autonomy allowed (suggest only, act with approval, act and report) and ceilings for money moved per run and per day, emails per day and AI spend per day. Unit admins choose inside these ceilings.
- A unit with nothing allowed can be set up from here.
- Who can see All activity: person, units they can see, how sensitive context is treated, and who granted it when. F5 grants the role to a person for chosen units, hidden by role or shown in full. A full grant is flagged in the audit log.
- Shows org totals for the week: runs, share of decisions people overrode, AI spend, limits reached.

### S8 · All activity

- A live view across every unit the viewer was granted: runs in progress, waiting on a person, finished today, needing attention.
- Alerts for things like a unit near its AI spend limit or a rule being overridden unusually often.
- Every process by unit, with its state and stage counts.
- A live feed of events, filterable by unit and pausable.
- Actions: pause, resume or stop a live process, each with an inline confirmation. Every intervention goes into the feed and the log with the person's name and time.
- States the viewer's access and who granted it. Sensitive fields are hidden for the viewer's role.

### S9 · Process drill-down and F3 · Inspect a run

- One process: its runs in flight, today's numbers, and a log of interventions.
- One run: tabs for actions, logs, agents and context. Actions show done, running and next. Context notes what is hidden for the viewer's role.
- Actions: pause or stop the process, pause or stop a single run, read the run as a receipt, open the rule the run follows.
- A paused or stopped state is the same on S8 and S9.

### S10 · Data connections and F4 · Add a connection

- Lists every data connection with its kind, target, state (connected, paused, sign in again, needs setup) and the units allowed.
- One connection: units that may use it, what it exposes item by item with fields hidden, access level (not shared, read only, read and write), safeguards (vault, owner, row limit, write approval, last test), playbooks that use it, and history.
- Actions: test, pause or resume, remove with a warning naming the playbooks that would stop, allow or block a unit, change an item's access.
- F4 adds a connection in six steps: kind; details and sign-in for that kind; a live test with step-by-step checks and a failure path with a fix and a note for IT; what agents may see, field by field with sample rows and sensitive fields hidden by default; units, rows per read and write approval; then a trial read as an agent before adding.
- Setup can be saved part way and continued later. A finished connection is confirmed with next steps.
- Sign-in details go to the organisation's secrets vault, never into Observatory's own database. Nothing is shared by default.

### S11 · Logs

You asked for this page on 2026-11-27. It is one place for the audit trail, the system logs and the trace of every run, across every unit.

- Three kinds of record on three tabs. The audit trail says who did what, to what, and whether it was allowed, for people, agents and the system itself. System logs say how the services behaved: connectors, the model gateway, the rules engine, sign-in, the scheduler and evals. Traces hold one entry per run with every step it took.
- Search and filters work the same on every tab: free-text search, unit (including organisation-wide records), a kind filter that fits the tab (people, agents, blocked; errors, warnings, info; failed or retried, waited on a person), and a time range. A line shows how many records match, with one click to clear.
- System logs can be followed live and paused.
- Any record opens in a slide-out. An audit record shows who, acting as what, the action, the target, where it came from, and what changed as before and after. A log line shows service, level, unit and run. A trace shows time taken, steps, model calls, tokens and AI cost, then every step on a timeline: trigger, model call, read, rule, person, write. Each step opens to show what went in, what came out, and the call made.
- Records link to each other. From an audit record you can open the trace of the run that caused it and the log lines written during it, with a Back link, and from any record with a run you can open that run in All activity.
- Each record can be shown and copied as stored.
- Records cannot be edited or deleted. Audit records are sealed in a chain so a changed or missing record shows, and the page states when the chain was last checked.
- Values hidden for a person's role stay hidden in every record, trace step and export.
- Export gives what is shown as a file, and the export itself is written to the audit trail. Logs and traces can also be sent to the organisation's own monitoring tool in the OpenTelemetry format.
- Retention is stated on the page. The prototype shows 7 years for audit records, 90 days for system logs and 13 months for traces, which are placeholders until you decide (Q20).

### S12 · Learning

You asked on 2026-11-27 for the product to show how it learns from outcomes and from what people do. This page is where that happens, per unit.

- Four kinds of signal feed it: decisions on the Desk (approve, turn down, change, and how cases with no rule were handled), edits people make to a draft before it goes out, receipts marked wrong with the right answer, and what happened afterwards (disputes, credit notes, late fees, bounced emails, reversed payments).
- When Observatory sees a pattern it writes a suggestion. Each one states where it came from, what it noticed in plain words, the counts behind it, the rule or skill as it is now, the suggested wording, what would have happened had it been in place, and how strong the signal is.
- Suggestions go both ways. Some loosen a rule so fewer cases need a person, some tighten one after a bad outcome, some add a rule for cases that had none, and some improve a skill.
- The cases behind a suggestion can be opened in place: the case, what happened, what the team did, and when.
- A person chooses: accept, try it in shadow first (Observatory works out what it would have done and reports after a set number of cases), not now (ask again after more cases), or do not suggest this again.
- Nothing changes without a person. Accepting a rule change makes a new playbook version. A skill change goes to the org admin to publish, and so does anything that raises a money limit or needs new system access.
- Everything accepted is listed with who accepted it and what was measured afterwards, and can be rolled back in one click. A rollback keeps its reason, and the case that caused it becomes a test.
- Corrections become test cases, so the same mistake is caught before a new version goes live.
- Every suggestion, decision and rollback is written to the audit trail.

On the receipt (S6), "This was wrong" now asks what was wrong and what should have happened, then says what the correction does: it is recorded, it becomes a test case, similar recent runs are put on the Desk, and a repeat of the pattern raises a suggestion here. "View the technical trace" opens that run's trace in Logs (S11).

### S13 · Skills, plugins and agents

You asked for this page on 2026-11-27 and answered five questions about it the same day. It is where an org admin adds skills and plugins, manages agents, and sees what depends on each. It opens from Admin (S7).

**What you decided**

- The version-controlled copy lives in a Git store built into Observatory. A customer's own Git can be mirrored to, and is not required.
- A change made inside Observatory is committed straight away, in the name of the person who made it, with full history and no second approver.
- An agent is a named, versioned bundle of instructions, skills, plugins and a model. Playbooks pick an agent.
- A new version reaches playbooks shadow first, then promote. Playbooks stay pinned to their version. A new version must run in shadow on real work and report before an admin can promote it, and it can be moved back.
- Unit leads propose, the org admin publishes.

**What the page shows**

- The Git store: its name, branch, commit count, last commit, and whether it is mirrored to the customer's own Git.
- Five tabs: Agents, Skills, Plugins, Proposals and History. The first three can be filtered by the unit that uses them.
- For each agent, skill and plugin: live version, the playbooks that use it, the units that depend on it, where it came from (Git, upload or written here) and its status.
- Opening one shows what it is made of with pinned versions, its instructions or SKILL.md or manifest, where it is used grouped by unit (directly or through an agent), its versions and rollout state, and its commit history.
- Editing takes the new text and a commit message. An admin's edit is committed as a new version that is saved and not published. A unit lead's edit is committed as a proposal.
- A version moves through committed, published, in shadow, live. The shadow run reports how often it agreed with the live version, and promotion is only offered once the run has finished. The earlier version stays one click away with "Move back to this version". Promoting and moving back are commits too.
- Proposals lists what waits for the org admin: edits from unit leads and new versions seen in a watched repository. The admin sees the diff and the checks, then publishes or sends it back with a note.
- History lists every commit, newest first, with who, when, how and the diff. Any commit can be undone with a new commit, so history is never rewritten.
- Adding has three paths: a Git repository (address, branch or tag, folder, a read-only key), an upload of a folder or zip, or writing it in plain words for Observatory to draft. Each path shows what was found and runs checks for format, secrets, the access it needs, its tests and any scripts. A script must be acknowledged before going on. The last step picks the units allowed to use it, whether to keep watching the repository, and the commit message.
- Nothing here changes a live playbook until a version is published, has run in shadow and is promoted. Every step is in the audit trail (S11).

## Data model

The screens imply 28 kinds of record. Fields are the ones visible in the prototype; storage details belong in the implementation plan.

| Entity | What it is | Key fields seen | Seen on |
| --- | --- | --- | --- |
| Organisation | The company running Observatory | name, version, hosting | NAV, S7 |
| Unit | A business unit | name, people, autonomy ceiling, limits | NAV, S7, S8, S10 |
| Person | Someone who signs in | name, role title, units, out-of-office, backup | NAV, S5, S7 |
| Role grant | Permission to see All activity | person, units, sensitive context setting, granted by, date | S7, S8 |
| Playbook | A process a unit runs | name, unit, lifecycle stage, version, stages, skills used | S1, S3, S4 |
| Stage | A step a case moves through | name, order, live count | S3, S6, S8 |
| Rule | One When, If, Then, Unless sentence | number, title, clauses, editable values, 30-day count | S3, F1, F2 |
| Rule value | One editable slot in a rule | current value, preset choices, free-text override | S3 |
| Exception | An Unless clause | condition, action, on or off, 30-day count, suggested or not | S3, F1 |
| Definition | A shared term such as "new vendor" | name, meaning, scope | S3 |
| Question | A gap Observatory found | text, cases affected, answer, rule it changed | S3 |
| Case | One item of work, such as an invoice | id, vendor, amount, stage, due date | S4, S5, S6, S9 |
| Run | One pass of a playbook over a case | id, playbook version, state, stage, start time, cost | S6, S8, S9 |
| Run step | One action in a run | time, state, title, detail, rule, skill or plugin | S6, S9 |
| Desk item | A run waiting on a person | kind, for whom, age, reasons, checks, evidence, answer | S1, S5 |
| Receipt | The readable record of a finished run | summary, steps, people, time, cost, version, autonomy | S1, S6 |
| Test case | A past case with a known right answer | case, expected outcome, source | S4, S5, S6, S7 |
| Skill | Something Observatory knows how to do | name, version, status, tests passing, units allowed | S3, S7 |
| Plugin | A system it can reach or a UI card | name, kind, version, status, capabilities, units allowed | S3, S5, S7 |
| Data connection | A governed link to a data source | kind, target, state, units, items and hidden fields, access, row limit, write approval, vault, owner, last test, history | S10, F4 |
| Access request | What one playbook asks to reach and do, and who approved it | playbook and version, items (system, read or write, purpose, source phrase, required, included, fallback when left out), skills, limits asked against unit ceilings, state per item (allowed for unit, needs admin, approved, declined, left out), approver, time | S2, S7 |
| Learning suggestion | A change Observatory proposes from a pattern it saw | kind (loosen, tighten, new rule, skill, correction), source signals and counts, cases, current and suggested wording, replay result, signal strength, state (waiting, in shadow, accepted, put aside, turned down, rolled back), who decided, measured result | S12 |
| Correction | A person saying a result was wrong | run, what was wrong, what should have happened, who, test case made, similar runs found | S6, S12 |
| Agent | A named, versioned bundle that playbooks pick | name, instructions, skills and plugins with pinned versions, model, owner, live version, units that depend on it | S13 |
| Library version | One version of an agent, skill or plugin | number, state (committed, proposed, published, in shadow, live, earlier), shadow progress and agreement, commit | S13 |
| Commit | One change in the built-in Git store | hash, message, who, when, how (edited here, imported, uploaded, proposed, promoted, moved back, undone), file, diff | S13, S11 |
| Proposal | A change waiting for the org admin | commit, item, would-be version, who proposed it, where it came from, checks, decision and note | S13 |
| Library source | Where an item came from and whether it is watched | kind (Git, upload, written here), address, branch or tag, folder, access key reference, watch on or off, mirror target | S13 |

Two more records sit behind several screens. An **intervention** is a pause, resume or stop with who, when and scope (S8, S9). An **audit event** is any logged read, write, grant or change (S7, S8, S10).

## Feature inventory

There are 53 features in 8 domains. Priority is my proposal for you to confirm or change: P0 is needed for one unit to run one process end to end, P1 completes the first release, P2 can follow.

| Id | Feature | Proposed | Source |
| --- | --- | --- | --- |
| **A** | **Describe and author a process** |  |  |
| A1 | Describe a process in plain words and get a draft playbook | P0 | S2 |
| A2 | Voice input for the description | P1 | S2 |
| A3 | Teach by example: forwarded emails, uploaded tracker | P2 | S2 |
| A4 | Rules shown as When, If, Then, Unless sentences | P0 | S3 |
| A5 | Change any rule value from preset choices | P0 | S3 |
| A6 | Change any rule value in free text, with the agent re-checking the whole playbook | P0 | S3 |
| A7 | Add a rule in your own words | P1 | S3 |
| A8 | Exceptions: toggle, add, and suggestions from past cases | P1 | S3, F1 |
| A9 | Questions from Observatory for gaps, answered in one click | P0 | S3 |
| A10 | Shared definitions | P1 | S3 |
| A11 | Stages a case moves through, with live counts | P0 | S3, S8 |
| A12 | Access review: after a process is described, the agent lists the systems, permissions and skills it needs and gets approval before anything is drafted. Anything beyond the unit's allowance goes to the org admin | P0 | S2, S7, S10 |
| A13 | Unit switcher: the unit control in the top navigation lists the units a person belongs to and switches between them. Home, Playbooks, Desk and Receipts follow the chosen unit, and the Desk count and the person's role label change with it. All activity, Admin and Data connections cover every unit and do not change. You asked for this on 2026-11-27 | P0 | NAV, S1 |
| A14 | Global search with keyboard control: one search across work, playbooks, people, setup, pages and actions, opened from the navigation, Ctrl or Cmd + K, or the / key. Forgiving matching (part words, initials, spelling, everyday words), grouped results, group filters and prefixes, full keyboard use, and direct opening of the chosen item. Results never include a unit, record or field the person may not see. You asked for this on 2026-11-27 | P0 | NAV, every screen |
| **B** | **Prove it before it runs** |  |  |
| B1 | Rehearsal: replay a draft on the last 30 days, nothing real happens | P0 | S4 |
| B2 | Live impact count while editing a rule | P1 | S3, F1 |
| B3 | Mark a rehearsal case right or wrong, and accept a proposed rule change | P0 | S4 |
| B4 | Test cases kept from every correction and answer, checked on each new version | P1 | S4, S5, S6, S7 |
| B5 | Shadow mode: decide alongside people without acting, and report agreement | P1 | S1, S4, S5 |
| B6 | Lifecycle: draft, rehearsal, shadow, live, with versions | P0 | S3, S6 |
| **C** | **Run** |  |  |
| C1 | Run a live playbook on incoming cases through its stages | P0 | S1, S8 |
| C2 | Autonomy levels: suggest only, act with approval, act and report | P0 | S6, S7 |
| C3 | Limits per unit: money per run and per day, emails per day, AI spend per day | P0 | S7, S8 |
| C4 | Reminders and backup approvers when nobody answers | P1 | S3, S5 |
| **D** | **People in the loop** |  |  |
| D1 | Desk: approvals, questions, shadow disagreements, no-rule cases | P0 | S1, S5 |
| D2 | Work an item with the case, the rule that fired and the evidence together | P0 | F2 |
| D3 | Plugin-supplied cards on the Desk | P2 | S5, S7 |
| **E** | **Explain** |  |  |
| E1 | Receipt for every run in plain language | P0 | S6 |
| E2 | "This was wrong" on a receipt, feeding a rule change and a test | P1 | S6 |
| E3 | Technical trace for a run | P1 | S6, S9 |
| E4 | Unit home with today's numbers | P1 | S1 |
| **F** | **Oversee** |  |  |
| F1 | All activity: live view across units with a feed and alerts | P1 | S8 |
| F2 | Pause, resume and stop a process or a run, each logged | P0 | S8, S9 |
| F3 | Process and run drill-down: actions, logs, agents, context | P1 | S9, F3 |
| F4 | Grant the All activity role by person and unit, with redaction by role | P1 | S7, F5 |
| **G** | **Govern** |  |  |
| G1 | Catalog of skills and plugins with versions, status and tests | P0 | S7 |
| G2 | Allow skills and plugins per unit | P0 | S7 |
| G3 | Data connections: list, test, pause, remove, units, per-item and per-field access | P0 | S10 |
| G4 | Add a connection end to end, with live test and trial read | P0 | F4 |
| G5 | Audit log of every read, write, grant and intervention | P0 | S7, S8, S10 |
| G6 | Logs page: audit trail, system logs and run traces in one place, with search, filters by unit, kind and time, and a detail panel for every record | P0 | S11 |
| G7 | Trace of every run: each step with its timing, model calls, tokens, cost, and what went in and came out, with hidden values removed by role | P0 | S11, S9 |
| G8 | Audit records that cannot be changed and are sealed in a checked chain, export of what is shown, and sending logs and traces to the organisation's monitoring tool | P1 | S11 |
| G9 | Learning from people and outcomes: Observatory turns Desk decisions, edits, corrections and later outcomes into suggestions with the cases behind them | P1 | S12 |
| G10 | Deciding on a suggestion: accept, try in shadow, put aside or turn down, with every accepted change measured afterwards and able to be rolled back | P1 | S12 |
| G11 | Mark a receipt wrong: capture what should have happened, make it a test case, and find similar recent runs | P0 | S6, S12 |
| G12 | Built-in Git store for every agent, skill and plugin: each change is a commit with who, when and a diff, history is never rewritten, optional mirror to the customer's own Git | P0 | S13 |
| G13 | Add a skill, plugin or agent from a Git repository, an upload or plain words, with checks for format, secrets, access, tests and scripts before it is committed | P0 | S13, F8 |
| G14 | Agents as versioned bundles of instructions, skills, plugins and a model, edited in place with a commit message | P0 | S13, F7 |
| G15 | Where it is used: playbooks and units that depend on each agent, skill and plugin, directly or through an agent, with the version each is pinned to | P0 | S13, F7 |
| G16 | Rollout of a new version: publish, shadow run on real work with a report, promote per unit, move back in one step | P0 | S13, F7 |
| G17 | Proposals: unit leads and watched repositories propose, the org admin reviews the diff and checks, then publishes or sends it back | P1 | S13, F9 |
| G18 | Undo any commit with a new commit | P1 | S13, F9 |
| **H** | **Later** |  |  |
| H1 | Standing goals | Later | Your note, 2026-11-26 |

Sign-in, units and roles are not a row because every feature depends on them. They are covered under shared services.

## Shared services

Eight capabilities appear on two or more screens and need to be built once, underneath the features.

| Service | What it must do | Seen on |
| --- | --- | --- |
| Sign-in, units and roles | Identify the person, their units and what they may see: unit member, approver, unit admin, org admin, All activity viewer | Every screen |
| Audit log | Record every read, write, grant, rule change and intervention with who and when. It cannot be edited | S7, S8, S9, S10 |
| Limits and autonomy | Check each action against the unit's ceilings before it happens, and send it to the Desk when a limit is reached | S7, S8 |
| Redaction by role | Hide sensitive fields from a viewer according to their role, on live views and in run context | S7, S8, S9, S10 |
| Secrets | Keep sign-in details in the organisation's vault and never in Observatory's database | S10, F4 |
| Live updates | Push counts, feed events and run states to open screens without a reload | NAV, S8, S9 |
| Replay | Re-run a playbook version against past cases without side effects, for rehearsal, impact counts and test cases | S3, S4, F1 |
| Telemetry and cost | Measure time, AI cost and outcomes per run, unit and day | S1, S6, S7, S8 |

## Open questions

Sixteen things the prototype does not settle. The first four blocked the implementation plan and you answered all four on 2026-11-26. The rest have a default I will use unless you change it.

| Id | Question | Blocking | Recommended answer |
| --- | --- | --- | --- |
| Q1 | Which process and customer does the first release serve? | Yes | Decided 2026-11-26: stay generic for now. The plan names no customer systems, and the first connectors are chosen later |
| Q2 | How do people sign in? | Yes | Decided 2026-11-26: the customer's own single sign-on, with one local admin account for setup |
| Q3 | Which AI models does a self-hosted install use, and where do they run? | Yes | Decided 2026-11-26: the customer's own key for a hosted model at first, behind a layer that lets a local model be swapped in later |
| Q4 | What format are skills and plugins? | Yes | Decided 2026-11-26: open formats, Agent Skills for skills and the Model Context Protocol for plugins, so existing ones can be reused |
| Q5 | Is free-text rule editing applied at once with undo, or proposed for acceptance first? | No | Proposed first when it changes more than the one rule; applied with undo when it does not |
| Q6 | Where do 30 days of past cases come from before Observatory has run anything? | No | Imported from the connected systems when a playbook is first drafted |
| Q7 | Are roles a fixed set or can an organisation define its own? | No | A fixed set of five for the first release |
| Q8 | Who decides which fields are sensitive for which role? | No | Observatory suggests, the org admin confirms per connection |
| Q9 | Slide-outs one panel deep with a Back link, and destructive confirmations inline? | No | Yes to both, as the prototype shows |
| Q10 | Does voice input run in the browser or on the server? | No | On the customer's server, so speech never leaves their network |
| Q11 | Which secrets vaults are supported? | No | HashiCorp Vault first, as shown, behind a layer that allows others |
| Q12 | What starts a run in the first release? | No | An email arriving, a new row or record in a data connection, and a schedule |
| Q13 | Is phone use part of the first release? | No | Desk and receipts work on a phone; authoring and admin are desktop first |
| Q14 | Does a failing test case block a new playbook version or only warn? | No | Block going live; warn in draft and rehearsal |
| Q15 | What does the technical trace contain, and is telemetry exported? | No | Every model call, tool call and decision, exported in the OpenTelemetry format |
| Q16 | One organisation per install? | No | Yes, since it is self-hosted first |
| Q17 | Where does the org admin see and answer access requests? | No | A requests list in Admin, plus an item on the admin's Desk so it is not missed |
| Q18 | Can a unit lead approve any write for their own unit, or do writes that move money always need the org admin? | No | Money and any system not yet connected always go to the org admin; the unit lead approves the rest |
| Q19 | When a person switches unit while on a page inside a playbook or a Desk item, where do they land? | No | The same section of the new unit when it exists there (Desk to Desk), otherwise that unit's home. The last unit used is remembered at next sign-in |
| Q20 | How long are audit records, system logs and traces kept? | No | 7 years for audit records, 90 days for system logs, 13 months for traces, each changeable by the org admin |
| Q21 | Who can open Logs? | No | Org admins and a read-only auditor role see everything; unit leads see their own unit's records; opening a record is itself logged |
| Q22 | How many cases must agree before Observatory makes a suggestion? | No | At least 4 cases decided the same way, or 2 bad outcomes, or 1 correction from a person; the org admin can change the numbers |
| Q23 | Who can accept a suggestion? | No | The unit lead for rule changes inside the unit's limits; the org admin for skills, money limits and access |
| Q24 | How long must a shadow run be before a version can be promoted? | No | 20 real cases or 5 working days, whichever comes first; the org admin can change it per unit |
| Q25 | Who may approve a script that came with a skill? | No | Only the org admin, and it always runs in a sandbox with no network access |
| Q26 | When a watched repository has a new version, what happens? | No | It appears as a proposal and is never applied by itself |
| Q27 | Does this page need its own item in the top navigation? | No | Settled by the simpler navigation of 2026-11-27: it sits in the Organization menu, and Admin still links to it |
| Q28 | What does search cover in the first build: names, numbers and titles only, or also the full text of documents, logs and run steps? And should it answer a plain question ("what is stuck over $10,000") with a worked-out list, using an AI model? | No | First build: names, numbers, amounts, people, pages and actions, matched on the server without an AI model, limited to what the person may see. Full text and worked-out answers come later, behind the same panel |

## What comes next

Once you confirm the feature list and answer Q1 to Q4, four documents follow from this one:

1. **Implementation plan**: front-end wiring in NSH, the Rust services and their interfaces, the data model in full, and the build phased by priority.
2. **Backlog**: epics and user stories with acceptance criteria, each traced to a screen and feature id above.
3. **Gap register**: every open question and decision with its status.
4. **Traceability matrix**: screen to feature to story.

Nothing in the prototype was verified against a real NSH build or a real customer system. Those checks belong to the first phase of the plan.
