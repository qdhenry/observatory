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
| Layout | Top navigation, no left sidebar. The bar holds the unit switcher and the unit's own pages (Home, Playbooks, Desk, Receipts, Learning). One Organization menu holds the pages that cover every unit (All activity, Analytics, Logs, Data connections, Skills, plugins and agents, Admin). You chose this grouping on 2026-11-27. Slide-outs, not modals. Light theme by default | Decided 2026-11-26 |
| Dashboards (Unit home and All activity) | Both pages answer "what needs me right now" at first glance: alerts and anything waiting on a person lead. Healthy units, processes, playbooks and recent receipts are one line each and open on click; only what needs attention starts open. On All activity, Pause stays on the process row and Stop sits inside the opened process with its confirmation inline. Tooltips explain terms and numbers (status words, stage names, counts and costs) on hover, keyboard focus and tap. No feature is removed. | Decided by Q on 2026-11-27 (five-question interview); prototype Version 30. |
| Icons, motion and amount of text (every screen) | One icon set with one meaning per icon: navigation items, units, kinds of Desk item, statuses, stages, rule parts (when, if, then, unless), people versus agents versus the system, and the main actions. An icon never stands alone without a label or an accessible name. Motion is used only to show flow and activity: a dot travels along the connector between stages while work is flowing, holds when the process is paused and is absent on drafts; finished paths draw in once; live marks pulse; running steps spin; new feed lines slide in; slide-outs and opened rows ease in. With the reduced-motion setting, travelling and sliding stop and only a gentle fade remains. Text: no label above page titles, one short line under a title at most, long explanations move to tooltips or fold away, and on Learning only the first suggestion starts open. | Asked by Q on 2026-11-27; prototype Version 31. The specific icon choices and wording are proposals for Q to review. |
| Global search (every screen) | One search reaches everything a person may see: Desk items, runs and receipts, playbooks and rules, learning suggestions, people, agents, skills, plugins, data connections, pages and actions. It opens from a magnifier in the top navigation, with Ctrl or Cmd + K, or with the / key when the person is not typing in a field. It is a panel under the navigation, not a dimmed dialog. Matching is forgiving: parts of words, initials ("vi" finds Vendor invoices), spelling mistakes ("halcoyn"), everyday words ("bills" is read as invoices, "supplier" as vendor, "stuck" as waiting) and short questions ("who approves", "bills waiting on dana"). When it reads a word differently or corrects a spelling it says so in one line above the results. Results are grouped by kind, with what needs the person first, and the matching letters are marked. With nothing typed it suggests what is waiting on the person and the most used pages and actions. Keys: Up and Down move and wrap, Enter opens, Tab and Shift + Tab narrow to one group, Esc closes and returns focus to where it was; > limits to actions, @ to people, # to invoices and runs. Choosing a result goes straight to it: a Desk item opens that item, a run opens that run, a result in another unit switches unit first. Actions include adding a process, adding a data connection, granting access, switching unit and switching theme. | Asked by Q on 2026-11-27; prototype Version 32. The index in the prototype is sample data. What search covers in the first build is question Q28. |
| Contrast and legibility (every screen, light and dark) | All text meets a contrast of 4.5 to 1 against its background in both themes, including white text on filled buttons, status labels on tinted rows, small labels on number tiles and placeholder text. Filled buttons use a fixed fill that passes with white text in both themes. No text is smaller than 12px, except uppercase labels at 11.5px. No coloured glow under buttons or around cards; elevation uses neutral shadows only. A bordered box always has space between its edge and its text, and a card does not sit inside another card. | Q asked for the design checker findings to be fixed on 2026-11-27; prototype Version 34. Checked with the design checker on every screen in light and dark. |
| Analytics (screen 14) | One Analytics page serves unit leads and the org admin, scoped by role. The headline is four numbers side by side: work done, handled without a person, how often it was right, and cost per item. Any number breaks down by unit, playbook, rule and stage and opens the list of runs behind it, each linking to its receipt and technical trace. Three sections: operations (volume, speed from arrival to done, bottlenecks), AI cost (by unit, playbook, agent and model, against limits) and quality (accuracy, overrides, corrections, test cases per agent and skill, shadow against live). No timing per person; waiting is shown by role or team. Every number is compared with the previous period, with a target line where the admin set one. People can export, schedule reports, set alerts and ask questions in plain words. Chart rules: every chart has a table view and a tooltip on hover, focus and tap; colour is never the only signal; the three series colours pass a colour-blind safety check in both themes; a day with nothing finished shows as a gap in words, not as zero. | Decided by Q on 2026-11-27 (six-question interview); prototype Version 35. Not yet confirmed by Q: its place in the Organization menu, the 7, 30 and 90 day periods, the 'Worth a look' list of noticed changes, the proposed priorities of G19 to G25, and questions Q29 to Q33. All numbers in the prototype are sample data. |
| Working example | Vendor invoices in Accounts Payable | Illustration only. Decided 2026-11-26: the plan stays generic, with no customer or systems named yet |

**Not in the first build:** standing goals. You asked to keep it on the list as a future item, so it appears in the feature inventory as later work.

## Screens and routes

The prototype has 22 screens, one shared top navigation and 11 slide-out flows. F2, Work a Desk item, was dropped on 2026-11-28: the redesigned Desk answers each decision on the page. Ids here are used for traceability in the rest of the spec.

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
| S14 | Analytics | Organization menu: Analytics. Search | Org admin for every unit. Unit leads for their own unit |
| S15 | What your team already does | S1: Add a process | Unit operators and leads |
| S16 | Business language | Organization menu | Org admin. Unit leads confirm matches for their own unit |
| S17 | Work map | Organization menu | Org admin and people granted All activity |
| S18 | Set up Observatory | The server address, on a fresh install | Org admin |
| S19 | Interviews | S18, or an invite | Org admin, unit leads, anyone handed an interview |
| S20 | Setup checklist | S18 when setup ends, S7, search | Org admin |
| S3b | Playbook: Handover | S3, the pages under the playbook's title | Unit operators and leads |
| S3c | Playbook: How far it acts alone | S3, the pages under the playbook's title. Also from an answered Desk item | Unit leads |

| Id | Slide-out flow | Opens from |
| --- | --- | --- |
| F1 | Edit a rule | S3, any highlighted word in a rule. Also from F3 |
| F3 | Inspect a run | S8 feed, S9 |
| F4 | Add a connection, six steps | S10 |
| F5 | Grant access to All activity | S7 |
| F6 | Inspect a log record, with links to connected records | S11 |
| F7 | Inspect an agent, skill or plugin: contents, where it is used, versions and rollout, history | S13 |
| F8 | Add to the library from Git, an upload or plain words | S13 |
| F9 | Review a commit or a proposal, publish it, send it back or undo it | S13 |
| F10 | Follow a number down to the runs behind it: break it down by unit, playbook, rule and stage, then open a run's receipt or trace | S14, S6, S11 |
| F11 | Ask a question in plain words and get an answer, a small chart, how it was worked out and the runs behind it | S14 |
| F12 | Schedule a report, add an alert, set a target | S14 |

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

### S5 · Desk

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

The screens imply 53 kinds of record. Fields are the ones visible in the prototype; storage details belong in the implementation plan.

| Entity | What it is | Key fields seen | Seen on |
| --- | --- | --- | --- |
| Organisation | The company running Observatory | name, version, hosting | NAV, S7 |
| Unit | A business unit | name, people, autonomy ceiling, limits | NAV, S7, S8, S10 |
| Person | Someone who signs in | name, role title, units, out-of-office, backup | NAV, S5, S7 |
| Role grant | Permission to see All activity | person, units, sensitive context setting, granted by, date | S7, S8 |
| Playbook | A process a unit runs | name, unit, lifecycle stage, version, stages, skills used | S1, S3, S4 |
| Stage | A step a case moves through | name, order, live count | S3, S6, S8 |
| Rule | One When, If, Then, Unless sentence | number, title, clauses, editable values, 30-day count | S3, F1, S5 |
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
| Metric | A number Observatory measures the same way everywhere | name, definition in plain words, unit of measure, which direction is better, what it can be split by (unit, playbook, rule, stage, agent, model), how fresh it is | S14 |
| Target | The level the org admin wants a number to reach | metric, scope (organization or one unit), value, who set it, when | S14 |
| Scheduled report | A summary of a view, sent on a schedule | name, view (scope, period, section), how often, who receives it, on or off, last sent | S14 |
| Alert | A rule that tells someone when a number crosses a line | metric, scope, above or below, value, for how long, who to tell, on or off, last time it fired | S14, S5 |
| Analytics question | A question a person asked in plain words, and the answer given | who asked, question, scope and period, answer, how it was worked out, the runs behind it, whether it was marked wrong | S14, S11 |
| Observed path | One way cases really moved, read from the records | steps in order, count, who or what did each step, time taken, sample cases, rule drafted from it | S15, S17 |
| Business object | A thing the business runs on, such as a vendor, with one meaning in every system | name, meaning, systems that hold it, fields with their source of truth and who they are hidden from, playbooks that use it | S16 |
| Match | Two records in different systems that may be the same thing | the two records, reasons, confidence, state (joined, kept apart, waiting), who decided | S16, S5 |
| Conflict | A field where two systems disagree | object, field, the two values, which system wins, who decided | S16 |
| Imported source | A procedure, a list of limits or an existing automation brought in as rules | name, kind, rules found, where each rule came from in the source, differences from what people do | S3b |
| Stage handover | Who does one stage of a playbook now | stage, step (the old way, watching, Observatory does it, old way retired), what did it before, agreement while watching, date, who moved it | S3b |
| Kind of decision | A rule plus a band of cases, with its own autonomy level | rule, band, level, cases, agreement, spot check results, bad outcomes, whether held by a ceiling, level changes with reasons | S3c, S5 |
| Standing answer | A Desk answer that covers later cases of the same kind | the group it answered, the answer, reach (these, 30 days, from now on), expiry, who gave it, receipts that followed it | S5 |
| Spot check | A finished run a person judges without seeing the result first | run, whether it is a past case shown again, the person's answer, what Observatory did, same or different, correction made | S5, S3c |
| Setup code | The one-time claim on an install | when made, expiry, used by, used at | S18 |
| Setup step | Progress through setup | step, state, who, when | S18, S20 |
| Vault setting | Where secrets are kept | kind (bundled, own), address, unlock mode, recovery kit saved by and when | S18 |
| Model provider | The AI model in use | provider, address, key reference in the vault, last test | S18 |
| Sign-in provider | The company's single sign-on | kind, address, app id, secret reference, directory import on or off, last test | S18 |
| Local account | An account Observatory keeps itself | person, passkeys, invited by, end date, emergency flag | S18, S19, S7 |
| Invite | A one-time way in | person, link state, expiry, sent how | S19, S20 |
| Interview | One set of questions | kind (company, unit), unit, assigned to, asked by, state, reminders, reopened by and when | S19, S20 |
| Interview answer | One answer, kept in full | question, text or the choice picked, attachments, who, when, blanked passages with who and when | S19, S20 |
| Fact | One thing Observatory learned in setup | kind, value, source, state (said in interview, confirmed, measured, in question, replaced), confirmed by | S19, S20 |
| Limit proposal | Limits a lead suggests for a unit | unit, values, proposed by, confirmed or changed by | S19, S18 |

Two more records sit behind several screens. An **intervention** is a pause, resume or stop with who, when and scope (S8, S9). An **audit event** is any logged read, write, grant or change (S7, S8, S10).

## Feature inventory

There are 90 features in 10 domains. Priority is my proposal for you to confirm or change: P0 is needed for one unit to run one process end to end, P1 completes the first release, P2 can follow.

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
| D2 | Work an item with the case, the rule that fired and the evidence together | P0 | S5 |
| D3 | Plugin-supplied cards on the Desk | P2 | S5, S7 |
| **E** | **Explain** |  |  |
| E1 | Receipt for every run in plain language | P0 | S6 |
| E2 | "This was wrong" on a receipt, feeding a rule change and a test | P1 | S6 |
| E3 | Technical trace for a run | P1 | S6, S9 |
| E4 | Unit home with today's numbers | P1 | S1 |
| **F** | **Oversee** |  |  |
| F1 | All activity: live view across units with a feed and alerts | P1 | S8 |
| S5 | Pause, resume and stop a process or a run, each logged | P0 | S8, S9 |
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
| G19 | Analytics page: four headline numbers side by side (work done, handled without a person, how often it was right, cost per item), each compared with the previous period and with a target where one is set. One page scoped by role: a unit lead sees their unit; an org admin sees every unit, compares them and narrows to one. Periods of 7, 30 and 90 days | P1 | S14 |
| G20 | Operations section: work done over time split by whether a person was needed, typical time from arrival to done, where the time goes (the agent working, waiting on a person, waiting on another system), the slowest steps, and waiting time by role or team. No timing per person | P1 | S14 |
| G21 | AI cost section: spend over time, split by unit, playbook, agent and model, cost per item, the busiest day against each unit's daily limit, and the most expensive runs with the reason for each | P1 | S14, S7 |
| G22 | Quality section: how often it was right over time, what counted as not right (overruled, corrected, disputed later), the rules people overrule most with a link to Learning, test cases passing per agent and skill, and shadow against live | P1 | S14, S12, S13 |
| G23 | Every number opens down to the single run: break it down by unit, playbook, rule and stage, list the runs behind it, open each run's receipt and trace, and export the list | P1 | S14, F10 |
| G24 | Targets set by the org admin, scheduled reports, and alerts when a number crosses a line | P2 | S14, F12 |
| G25 | Questions in plain words: an answer, a small chart, how it was worked out and the runs behind it, limited to what the asker's role may see | P2 | S14, F11 |
| **H** | **Later** |  |  |
| H1 | Standing goals | Later | Your note, 2026-11-26 |
| I | The five additions of 2026-11-27 |  |  |
| I1 | Read connected systems and show the paths the work takes | P0 | S15 |
| I2 | Compare the description with the records and ask about each difference | P0 | S15 |
| I3 | Score draft rules on cases they were not written from | P1 | S15 |
| I4 | Business language: things, fields, sources of truth, hidden fields set once | P0 | S16 |
| I5 | Match the same record across systems, with a person confirming uncertain matches | P0 | S16 |
| I6 | Bring in procedures, limits and existing automations as rules that cite their source | P1 | S3b |
| I7 | Hand a stage over one step at a time, with a one-step return | P1 | S3b |
| I8 | Act unless stopped: a hold window a person can stop, under a money ceiling | P0 | S5, S3c |
| I9 | A level per kind of decision, moved up and down by evidence | P0 | S3c |
| I10 | Grouped Desk items, and answers with a chosen reach | P0 | S5 |
| I11 | Spot checks: random, answer hidden, some past cases shown again | P1 | S5 |
| I12 | Review quality, shown per unit | P1 | S3c |
| I13 | Work map, with what to hand over next | P1 | S17 |
| I14 | List of automations Observatory did not build | P2 | S17 |
| J1 | Claim a fresh install with a one-time setup code | P0 | S18 |
| J2 | Vault choice: bundled OpenBao or the company's own, with a recovery kit | P0 | S18 |
| J3 | AI model key and test, with a statement of what leaves the network | P0 | S18 |
| J4 | Single sign-on with a sign-in test, and directory import | P0 | S18 |
| J5 | Local accounts with passkeys and one-time invite links | P0 | S18, S19 |
| J6 | Interview: ask, follow up, offer up to four answers, show what was understood, confirm | P0 | S19 |
| J7 | Attach documents to an answer and flag facts found only there | P1 | S19 |
| J8 | Hand an interview to someone else, with reminders | P0 | S19, S20 |
| J9 | Units, leads and people drafted from the interview and the directory | P0 | S19 |
| J10 | Proposed limits from a unit lead, confirmed by the org admin | P0 | S18 |
| J11 | Facts marked "said in interview" and checked against records | P1 | S20 |
| J12 | Setup checklist with a suggested first process | P0 | S20 |
| J13 | Sample unit, marked and removable | P1 | S20 |
| J14 | Blank out a passage of an answer, logged | P1 | S20 |
| J15 | Mail server, optional, for invites and reminders | P2 | S20 |

Sign-in, units and roles are not a row because every feature depends on them. They are covered under shared services.

## Shared services

Seventeen capabilities appear on two or more screens and need to be built once, underneath the features.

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
| Record reading | Read the history of records in connected systems, read only, and rebuild the paths each case took. Keep nothing per person | S15, S17 |
| Record matching | Match the same thing across systems with a confidence, and send uncertain matches to a person | S16, S5 |
| Sampling | Pick finished runs at random for spot checks, hide the result until the person answers, and mix in past cases with a known answer | S5, S3c |
| Evidence and levels | Keep the evidence for each kind of decision, move its level up or down by the rules people set, and enforce hold windows | S3c, S5, S7 |
| Install and claim | Install the server and, if wanted, the vault, as containers with one command. Make and check setup codes | S18 |
| Vault adapter | Read and write secrets in OpenBao or HashiCorp Vault, and report a locked vault | S18, S10 |
| Identity | OpenID Connect and SAML sign-in, directory import, passkeys, invites, and the emergency account's recovery codes | S18, S19 |
| Interviews | Ask, follow up, read answers and documents, and turn them into facts with sources | S19, S20 |
| Records check | Compare facts with connected records and raise questions on the Desk | S20, S5 |

## Open questions

33 things the prototype does not settle. Later sections add their own questions. The first four blocked the implementation plan and you answered all four on 2026-11-26. The rest have a default I will use unless you change it.

| Id | Question | Blocking | Recommended answer |
| --- | --- | --- | --- |
| Q1 | Which process and customer does the first release serve? | Yes | Decided 2026-11-26: stay generic for now. The plan names no customer systems, and the first connectors are chosen later |
| Q2 | How do people sign in? | Yes | Decided 2026-11-26 and changed 2026-11-28: the customer's own single sign-on, or local accounts with passkeys. The account made with the setup code stays as the emergency admin account |
| Q3 | Which AI models does a self-hosted install use, and where do they run? | Yes | Decided 2026-11-26: the customer's own key for a hosted model at first, behind a layer that lets a local model be swapped in later |
| Q4 | What format are skills and plugins? | Yes | Decided 2026-11-26: open formats, Agent Skills for skills and the Model Context Protocol for plugins, so existing ones can be reused |
| Q5 | Is free-text rule editing applied at once with undo, or proposed for acceptance first? | No | Proposed first when it changes more than the one rule; applied with undo when it does not |
| Q6 | Where do 30 days of past cases come from before Observatory has run anything? | No | Imported from the connected systems when a playbook is first drafted |
| Q7 | Are roles a fixed set or can an organisation define its own? | No | A fixed set of five for the first release |
| Q8 | Who decides which fields are sensitive for which role? | No | Observatory suggests, the org admin confirms per connection |
| Q9 | Slide-outs one panel deep with a Back link, and destructive confirmations inline? | No | Yes to both, as the prototype shows |
| Q10 | Does voice input run in the browser or on the server? | No | On the customer's server, so speech never leaves their network |
| Q11 | Which secrets vaults are supported? | No | Decided 2026-11-28: OpenBao and HashiCorp Vault, behind a layer that allows others. The install can add OpenBao |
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
| Q29 | How fresh must the numbers in Analytics be? | No | Counts, time and cost within 15 minutes. Quality numbers are marked as still settling for 30 days, because disputes and corrections arrive late |
| Q30 | Can a unit lead see AI cost and limits for their own unit? | No | Yes, for their own unit. Only the org admin sees other units and compares them |
| Q31 | Which numbers can have a target, and can a unit lead set one? | No | Handled without a person, how often it was right, and cost per item, set by the org admin for the organization and for each unit. Unit leads see targets and cannot change them |
| Q32 | What may a plain-words question read: only the numbers, or also the contents of runs? | No | The numbers and run summaries the asker's role may see, never hidden values. Every answer shows how it was worked out and the runs behind it, can be marked wrong, and is logged |
| Q33 | Analytics sits in the Organization menu. Should it also be in the top navigation of each unit? | No | Keep it in the Organization menu, where a unit lead sees it limited to their unit. Unit home keeps its own short summary. Say if you want it promoted |

## Five additions accepted on 2026-11-27

You accepted five ideas into the spec on 2026-11-27. Each answers one part of the goal: any existing business, however complicated, with any number of data sources and existing workflows, run by AI with people above the loop. The screens are in the [five proposals canvas](https://claude.ai/artifact/Cf7sDN4P7JrupyggCotDqW). The evidence and sources are in the repository under `docs/proposals/five-ideas/`. Everything in this section is Decided on 2026-11-27 unless marked Shown. The screens, features, records and services below are also listed in the tables earlier in this document.

### New screens

| Id | Screen | Reached from | What it does |
| --- | --- | --- | --- |
| S15 | What your team already does | S1: Add a process | Reads the records in the connected systems, read only. Shows the paths the work really takes, who does each, and how long it takes. Lays the person's description next to what happened and asks about each difference. Scores the draft rules on recent cases they were not written from. Replaces a blank page as the first step of S2. Describing in words stays available. |
| S16 | Business language | Organization menu | One meaning for each thing (vendor, invoice, order) across every system. Proposes which system holds what, matches the same record across systems, and asks a person only about uncertain matches. Each field has one source of truth. Hidden fields are set once per thing. |
| S17 | Work map | Organization menu | Every kind of work found, sized by people's hours and marked by who does it now. A ranked list of what to hand over next. Decisions asked of people per 100 cases, over time. Automations Observatory did not build, each with an owner. |
| S3b | Playbook: Handover | S3, a page of the playbook | Brings in the written procedure, approval limits and existing automations as rules that cite their source. Each stage moves one step at a time: the old way, Observatory watches, Observatory does it, old way retired. A stage can go back in one step. |
| S3c | Playbook: How far it acts alone | S3, a page of the playbook | Each kind of decision has its own level, the evidence behind it, what it takes to move up, and what makes it step down. |
| S5 | Desk, redesigned | Nav: Desk | Cases that are alike are grouped, and one answer covers the group. Shows what is going ahead unless stopped. Holds spot checks. |

### Autonomy

- A fourth level, **Act unless stopped**, sits between Act with approval and Act and report. The action is held for a set time, then goes ahead unless a person stops it.
- It may be used for money, under a ceiling the org admin sets per unit.
- Levels apply per kind of decision (a rule plus a band of cases), not per playbook. The unit's ceiling still applies.
- People set what it takes to move up. A level steps down at once when a receipt is marked wrong, when spot checks disagree, or when the rule, agent or skill changes.

### The Desk

- One answer can cover a group. The person chooses its reach: just these cases, these and any like them for 30 days, or from now on.
- Any approver may give an answer that lasts from now on. It is rehearsed on the last 30 days before it takes effect.
- After Observatory acts alone, people check a random sample without seeing its answer first.
- Some spot checks are past cases shown again, where the right answer is known. People are always told this before they start.
- Observatory measures whether review is real: how long approvals take and how often they change anything. These numbers are shown per unit only. Each person may see their own.

### Watching

- Observatory watches until new paths stop appearing, with 30 days as the floor.
- A user can force rules to be drafted earlier. A forced draft skips only the watching. It still goes through rehearsal and shadow before it acts on real work.
- It reads records, not people. Nothing is counted per person.

### Business language

- Built in Rust as part of Observatory. The design borrows the matching steps and review states of the open-source AWS context-ontology-accelerator, which is not used as a dependency.

### New features

| Id | Feature | Proposed | Source |
| --- | --- | --- | --- |
| I1 | Read connected systems and show the paths the work takes | P0 | S15 |
| I2 | Compare the description with the records and ask about each difference | P0 | S15 |
| I3 | Score draft rules on cases they were not written from | P1 | S15 |
| I4 | Business language: things, fields, sources of truth, hidden fields set once | P0 | S16 |
| I5 | Match the same record across systems, with a person confirming uncertain matches | P0 | S16 |
| I6 | Bring in procedures, limits and existing automations as rules that cite their source | P1 | S3b |
| I7 | Hand a stage over one step at a time, with a one-step return | P1 | S3b |
| I8 | Act unless stopped: a hold window a person can stop | P0 | S5, S3c |
| I9 | A level per kind of decision, moved up and down by evidence | P0 | S3c |
| I10 | Grouped Desk items and answers with a chosen reach | P0 | S5 |
| I11 | Spot checks: random, answer hidden, some past cases shown again | P1 | S5 |
| I12 | Review quality per unit | P1 | S3c |
| I13 | Work map with what to hand over next | P1 | S17 |
| I14 | List of automations Observatory did not build | P2 | S17 |

You confirmed these priorities on 2026-11-27, and moved business language (I4 and I5) to P0.

### New records

Observed path. Business object, field, match and conflict. Imported source. Stage handover. Kind of decision, with its level and evidence. Standing answer, with its reach and expiry. Hold window. Spot check. External automation.

### Still open

| Id | Question | Recommended answer |
| --- | --- | --- |
| Q34 | How long is the hold window for Act unless stopped? | Set per kind of decision by the unit lead, with a floor the org admin sets |
| Q35 | How many cases in a row does a level need to move up? | 150 by default, which means 95% sure it is wrong less than 2% of the time. Changeable per unit |
| Q36 | Which records may Observatory read when watching a unit? | Only connections the unit is already allowed to use, read only, approved as today |

## Setup and onboarding

Decided by Q on 2026-11-28, in a 20-question interview. A new company installs Observatory on its own server, and its org admin sets it up in under an hour with no outside help. This answers open question 1 of the first-release intent, `intent/first-release/intent.md`. The prototype shows it in screens 18 to 20, and the unified app now opens on setup.

### The flow

Setup has ten steps in four parts. The order is forced: secrets need the vault, interviews need the AI model, and inviting people needs sign-in. Progress is saved after every step. Setup ends when the first process can start.

| Step | What happens | Who | Basis |
| --- | --- | --- | --- |
| 1 Setup code | The install prints a one-time code on the server. The first person enters it to claim the install. It works once and expires after 24 hours. In the desktop app the person types the server address first. | The person who installed it | Decided |
| 2 Your account | Name, work email, the company's name and a passkey. This person becomes the first org admin. Once single sign-on works, the account is kept for emergencies only. It then needs its passkey and a code from the recovery kit, and each use is flagged in the audit log. | Org admin | Decided |
| 3 Vault | Use the OpenBao vault that came with the install, or connect the company's own HashiCorp Vault or OpenBao. The bundled vault unlocks itself after a restart. With either choice, a recovery kit is shown once and must be saved before going on. It holds the one-time codes for the emergency account and, for the bundled vault, a copy of the vault's unlock key. In this mode the vault's own recovery keys cannot open it, so without that copy a lost key file would lose every secret. The kit must be kept offline. | Org admin | Decided |
| 4 AI model | Choose Anthropic or an OpenAI-compatible service, paste the company's own key, and test it. A compatible service also needs its address. The key goes straight to the vault. The step lists what is sent to the provider and what never is. | Org admin | Decided |
| 5 Sign-in | Single sign-on (any OpenID Connect or SAML provider) or local accounts with passkeys. Single sign-on is tested with the org admin's own account before anyone is invited. People and teams can come from the directory. | Org admin | Decided |
| 6 Company interview | Observatory asks one question at a time and can follow up. Each question offers up to four answers to pick from and a field for the person's own words. After each answer it shows what it understood, and the person confirms, changes or leaves out each fact. The interview can be handed to someone else. | Org admin or a person they choose | Decided |
| 7 Units and people | The units and their leads, drafted from the interview and the directory. The org admin checks each lead and sends the unit interviews. People outside the directory get a local account with an end date. | Org admin | Decided |
| 8 Unit interview | The same kind of interview, about one unit: its work and hours, who approves what, its systems and written procedure, and proposed limits. When it is sent, the lead's unit home shows what the unit still needs (limits, a connected system, the first process), each marked done or waiting, with a link to the sample unit. | Unit lead | Decided |
| 9 Limits | The org admin confirms or changes the limits a lead proposed. A unit with no confirmed limits cannot act. | Org admin | Decided |
| 10 First system | One data connection, read only, chosen from the systems named in the interviews. It uses the six-step Add a connection flow (F4). | Org admin | Decided |

The org admin's own part takes under 1 hour when sign-in, a vault and one system are ready: 3, 15, 25 and 15 minutes for the four parts. Each unit interview takes its lead about 20 minutes.

### Decisions

All decided by Q on 2026-11-28.

| # | Question | Decision |
| --- | --- | --- |
| O1 | Who sets Observatory up? | The person who installs it becomes the first org admin and can hand any interview to someone else. No new role. |
| O2 | What is an interview? | Observatory asks, follows up, and shows what it understood. A person confirms or corrects it. Technical facts are ordinary forms. |
| O3 | Where does setup end? | When the first process can start. Units not yet interviewed stay on the setup checklist. |
| O4 | How is a fresh install claimed? | A one-time setup code, valid once, for 24 hours. |
| O5 | What may interviews set up? | Units and their work, people and approvals, systems and documents, limits and autonomy, and the company's own words. Each is a draft a person confirms. |
| O6 | What happens to answers once records can be read? | Each fact is a claim marked "said in interview". When records disagree, Observatory asks a person. Measured numbers replace estimates. |
| O7 | How can people answer? | Type, attach documents, import people from the directory. Not by voice. |
| O8 | What size of company? | 20 to 500 people, in 2 to 15 units. |
| O9 | No vault? | The install can add OpenBao on the same server. Secrets still never go into Observatory's database. |
| O10 | No single sign-on? | Local accounts with passkeys are allowed. This changes Q2. |
| O11 | Sample data? | A marked sample unit that never mixes with real records, cannot go live, and is removed in one step. |
| O12 | Time for the org admin's part? | Under 1 hour. |
| O13 | How do people with local accounts get in? | A one-time invite link the org admin sends. Email is optional. The person makes a passkey on first visit. |
| O14 | Can single sign-on and local accounts mix? | Yes. Local accounts are marked in Admin with who invited them and an end date. |
| O15 | What is kept of the answers? | The full answers, each linked to its facts. An org admin can blank out a passage, and the blanking is logged. |
| O16 | How does the bundled vault unlock after a restart? | By itself, with a key kept on the server, plus a recovery kit shown once. The kit holds a copy of that key (decided 2026-11-28). |
| O17 | Which languages? | English screens and questions. Answers in any language. The company's words keep their spelling. |
| O18 | What does an install need for https? | A real hostname and a certificate that browsers trust. Passkeys and single sign-on do not work without them, and an IP address never works. The install gets a free public certificate by itself when the hostname is public and the server can be reached from the internet. Otherwise the company supplies its own certificate and key. One machine can try Observatory at localhost with no certificate. |
| O19 | The first org admin loses their passkey before a second admin or the recovery kit exists. How do they get back in? | A reset command on the server prints a one-time code, valid 24 hours, to register a new passkey for that account. The old passkeys are removed, and the reset is flagged in the audit log. |
| O20 | How does the macOS app sign in? | Through the browser. The app opens the server's sign-in page and takes the result back, because Apple does not let one app create passkeys for an address chosen at run time. This is built in phase 3; phase 2 works in the browser only. |

### Rules

- No secret typed in setup is stored in Observatory's database. The model key, the sign-in secret and connection details all go to the vault.
- Nobody is invited until sign-in works. With single sign-on, that means the org admin has signed in with their own work account.
- Every fact from an interview is a draft until a person confirms it. A fact found only in an attached document is flagged, and the person keeps it or leaves it out.
- Each confirmed fact shows its source: the answer, the document, the directory or the records.
- Only an org admin confirms limits and autonomy. A unit with no confirmed limits cannot act.
- A records check that disagrees with an answer becomes a question on the Desk of the person who gave the answer.
- A lead who has not answered gets a reminder after 3 working days. The org admin can remind at once or answer instead.
- The sample unit never reaches a real system and cannot go live.
- A lost or expired setup code is replaced with a command on the server, so only someone with server access can claim the install.
- Everything set in setup can be changed later on its normal page, and each change is logged.

**When a step fails**

| Case | What the person sees | Way forward |
| --- | --- | --- |
| Wrong or expired setup code | The code does not match | Run the setup-code command on the server for a new one |
| Model test fails | Which check failed, in plain words | Fix the key or provider and test again. Interviews stay closed until it passes |
| Sign-in test fails | The failing check, the fix, and a note to copy for IT | The org admin's own account keeps working meanwhile |
| Bundled vault cannot unlock | Observatory stops and says the vault is locked | Use the recovery kit |
| A unit lead never answers | The interview stays under "Waiting on others" | Remind, hand it to someone else, or answer it. Other units are not blocked |
| No system can be connected yet | Setup cannot finish | Explore the sample unit until a system is ready |
| The first org admin loses their passkey | They cannot sign in | Run the reset command on the server for a one-time code, then register a new passkey |
| The certificate is not trusted, or the address is an IP address | The browser warns before the page loads, and the passkey step says passkeys are not available at this address | Give the install a hostname and a certificate that browsers trust |

### How setup meets the intent's constraints

From: `intent/first-release/intent.md`.

| Constraint | How setup meets it |
| --- | --- |
| Open source | No step needs a person from Bespoke Agentics. The bundled vault is open source. Secrets go to the vault, never to the repository or the database. |
| Self-serve onboarding | Ten steps and two kinds of interview configure units, people, approvals, systems, words and limits. Each failure names its fix. |
| Self-hosted | Everything runs on the company's server. The AI model step states the one exception: what is sent to the hosted model. |
| A person decides | Every fact is confirmed by a person. Only the org admin confirms limits. Each confirmation is logged. |
| Prove it before it runs | Setup ends before any process exists. The first process still goes through watching, rehearsal and approval. Answers are checked against records. |
| Every run is explainable | Each setting links to the answer or document it came from. |
| Plain words | Interviews are plain questions. Technical steps explain each term. |
| Accessibility | Checked at every step in light and dark, at 1440 and 390 wide: contrast, text size, keyboard focus, no sideways scroll. |
| Platforms | Setup works in the browser and in the macOS app. It is desktop first; a unit lead can answer an interview on a phone. Inferred for the phone. |
| No invented facts | Interview numbers are marked "said in interview" until measured. |

### Screens, features, records and services

The main tables above include all of these: screens S18 to S20, features J1 to J15, 11 records and 5 services.

| Id | Screen | Reached from | Who uses it |
| --- | --- | --- | --- |
| S18 | Set up Observatory (steps 1 to 5, 9 and 10) | The server address, on a fresh install | Org admin |
| S19 | Interviews (steps 6 to 8) | S18, or an invite | Org admin, unit leads, anyone handed an interview |
| S20 | Setup checklist | S18 when setup ends, S7 Admin, search | Org admin |

The setup checklist shows the suggested first process, what waits on others, what the interviews said checked against the records, the done steps folded away, the sample unit, and the interview answers. An interview can be reopened from here: Observatory asks what changed and shows each new fact beside the old one, and nothing changes until a person confirms. The old fact stays in history.

| Id | Feature | Proposed | Source |
| --- | --- | --- | --- |
| J1 | Claim a fresh install with a one-time setup code | P0 | S18 |
| J2 | Vault choice: bundled OpenBao with a recovery kit, or the company's own | P0 | S18 |
| J3 | AI model key, test, and a statement of what leaves the network | P0 | S18 |
| J4 | Single sign-on with a sign-in test, and directory import | P0 | S18 |
| J5 | Local accounts with passkeys and one-time invite links | P0 | S18, S19 |
| J6 | Interview: ask, follow up, show what was understood, confirm | P0 | S19 |
| J7 | Attach documents to an answer and flag facts found only there | P1 | S19 |
| J8 | Hand an interview to someone else, with reminders | P0 | S19, S20 |
| J9 | Units, leads and people drafted from the interview and the directory | P0 | S19 |
| J10 | Proposed limits from a unit lead, confirmed by the org admin | P0 | S18 |
| J11 | Facts marked "said in interview" and checked against records | P1 | S20 |
| J12 | Setup checklist with a suggested first process | P0 | S20 |
| J13 | Sample unit, marked and removable | P1 | S20 |
| J14 | Blank out a passage of an answer, logged | P1 | S20 |
| J15 | Mail server, optional, for invites and reminders | P2 | S20 |

Q confirmed these priorities on 2026-11-28.

| Record | What it is | Key fields |
| --- | --- | --- |
| Setup code | The one-time claim on an install | when made, expiry, used by, used at |
| Setup step | Progress through setup | step, state, who, when |
| Vault setting | Where secrets are kept | kind (bundled, own), address, unlock mode, recovery kit saved by and when |
| Model provider | The AI model in use | provider, key reference in the vault, last test |
| Sign-in provider | The company's single sign-on | kind, address, app id, secret reference, directory import on or off, last test |
| Local account | An account Observatory keeps itself | person, passkeys, invited by, end date, emergency flag |
| Invite | A one-time way in | person, link state, expiry, sent how |
| Interview | One set of questions | kind (company, unit), unit, assigned to, asked by, state, reminders |
| Interview answer | One answer, kept in full | question, text, attachments, who, when, blanked passages with who and when |
| Fact | One thing Observatory learned | kind, value, source, state (said in interview, confirmed, measured, in question), confirmed by |
| Limit proposal | Limits a lead suggests for a unit | unit, values, proposed by, confirmed or changed by |

The Unit record gains a sample flag. The Person record gains how they sign in.

| Service | What it must do |
| --- | --- |
| Install and claim | Install the server and, if wanted, the vault. Make and check setup codes |
| Vault adapter | Read and write secrets in OpenBao or HashiCorp Vault, and report a locked vault |
| Identity | OpenID Connect and SAML sign-in, directory import, passkeys, invites |
| Interviews | Ask, follow up, read answers and documents, and turn them into facts with sources |
| Records check | Compare facts with connected records and raise questions |

### Changed and still open

**Changed by these decisions:** The open questions table above shows the new wording for two answers. Q2 becomes "the customer's own single sign-on, or local accounts with passkeys; the account made with the setup code stays as the emergency admin account". Q11 becomes "OpenBao and HashiCorp Vault, with OpenBao offered by the install". Q13 was answered on 2026-11-27: the Desk and receipts work on a phone.

Q answered these on 2026-11-28. One part stays open. Decisions O18 to O20 above were added the same day, while phase 2 was planned.

| Id | Question | Answer |
| --- | --- | --- |
| O-Q1 | How is Observatory installed? | Decided: one command that starts the server, the database and the optional vault as containers, on any Linux server with Docker |
| O-Q2 | Which AI model providers does the first release support? | Decided: Anthropic, and any service that speaks the OpenAI API, behind the layer Q3 describes |
| O-Q3 | What does a unit lead see between their interview and their unit's first process? | Decided: their unit's home, showing what setup still needs for the unit and a link to the sample unit |
| O-Q4 | Can an interview be redone later? | Decided: yes. A new fact replaces an old one only when a person confirms it, and the old one stays in history |
| O-Q5 | How long are interview answers kept? | Decided: as long as audit records (Q20), 7 years unless the org admin changes it |
| O-Q6 | What does the emergency admin account need? | Decided: its passkey and a code from the recovery kit |
| O-Q7 | Which open-source licence, and when does the repository become public? | Decided: Apache 2.0. Still open: the date the repository becomes public |

## What comes next

Once you confirm the feature list and answer Q1 to Q4, four documents follow from this one:

1. **Implementation plan**: front-end wiring in NSH, the Rust services and their interfaces, the data model in full, and the build phased by priority.
2. **Backlog**: epics and user stories with acceptance criteria, each traced to a screen and feature id above.
3. **Gap register**: every open question and decision with its status.
4. **Traceability matrix**: screen to feature to story.

Nothing in the prototype was verified against a real NSH build or a real customer system. Those checks belong to the first phase of the plan.
