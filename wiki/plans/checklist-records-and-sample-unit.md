---
title: "Phase 5: checklist, records check and sample unit"
type: plan
project: observatory
status: draft
owner: Q
target-date:
created: 2026-12-03
updated: 2026-12-03
sources:
  - intent/first-release/intent.md
  - PRODUCT.md
  - docs/spec/functional-spec.md
  - docs/prototype/Checklist.dc.html
  - docs/prototype/Setup.dc.html
  - docs/prototype/Desk.dc.html
  - docs/prototype/App.dc.html
  - docs/proposals/onboarding/README.md
  - docs/proposals/onboarding/src/checklist.body.html
  - docs/proposals/onboarding/src/setup.body.html
  - docs/proposals/onboarding/src/setup.js
  - crates/observatory-server/src/setup/state.rs
  - crates/observatory-server/src/audit.rs
  - crates/observatory-server/migrations/0001_install_and_claim.sql
  - crates/observatory-server/migrations/0002_audit_log.sql
  - crates/observatory-cli/templates/compose.yaml
  - crates/observatory-cli/src/install.rs
  - app/api/setupState.ts
  - app/wording.ts
related:
  - "[[onboarding-flow]]"
  - "[[interviews]]"
  - "[[keys-and-sign-in]]"
  - "[[install-and-claim]]"
  - "[[intent-first-release]]"
  - "[[functional-spec]]"
  - "[[product-facts]]"
  - "[[setup-and-onboarding-decisions]]"
  - "[[phase-2-open-points]]"
  - "[[install-guide]]"
  - "[[interview-question-sets-draft]]"
  - "[[audit-log]]"
  - "[[audit-log-choices]]"
  - "[[observatory-server]]"
  - "[[observatory-cli]]"
  - "[[database]]"
  - "[[app]]"
  - "[[browser-test-of-the-install]]"
  - "[[spec-changes-after-phase-2]]"
  - "[[ci-paused-on-github]]"
  - "[[order-of-phases-4-and-5]]"
  - "[[what-the-records-check-compares-against-in-the-first-release]]"
  - "[[the-desk-for-setup-questions-and-its-place-in-the-app]]"
  - "[[setup-checklist-and-its-first-list-of-items]]"
  - "[[how-the-first-process-is-suggested]]"
  - "[[sample-unit-data-isolation-and-model-use]]"
  - "[[mail-server-transports-settings-and-what-is-sent]]"
  - "[[first-kind-of-data-connection]]"
  - "[[fact-states-and-who-confirms-what]]"
  - "[[how-a-server-says-setup-is-finished]]"
  - "[[reminders-without-a-mail-server]]"
  - "[[unit-home-and-the-first-screens-beyond-setup]]"
  - "[[how-an-invite-link-reaches-a-person]]"
  - "[[directory-import-source-and-scope]]"
  - "[[server-route-to-the-internet]]"
  - "[[who-may-be-handed-an-interview]]"
  - "[[confirmed-limits-and-their-first-list]]"
  - "[[first-release-test-process]]"
  - "[[removing-a-person-named-in-the-audit-log]]"
  - "[[when-old-audit-events-are-removed]]"
  - "[[licences-of-what-phase-3-adds]]"
  - "[[app-tests-in-a-real-browser]]"
  - "[[text-spacing-in-nsh]]"
  - "[[what-to-report-to-nsh]]"
  - "[[firefox-in-the-first-release]]"
  - "[[spec-q12-starts-run-first-release]]"
  - "[[spec-q20-audit-records-system-logs-traces]]"
tags:
  - onboarding
  - first-release
  - setup-checklist
  - records-check
  - sample-unit
  - mail
  - phase-5
---

## Context

This is the detailed plan for phase 5 of the [[onboarding-flow|onboarding plan]]: its steps 5.1 to 5.4. It is a **draft**. No person has accepted it, and nothing in it is built. Claude wrote it on 2026-12-03 from the wiki, the spec's copy, the prototype's copy and the code as they stood on the branch `plan-checklist-records-sample`. It changes no code.

**Read this first, Q.** This plan does not make the choices that are yours. Phase 5 rests on more that does not exist than phases 3 and 4 did. Three of its four steps need something that no phase builds. The records check needs connected records, and no data connection exists or is planned. The records check sends its questions to the Desk, and the Desk does not exist. The sample unit promises a Desk, receipts and a rehearsal, and none of them exists. So the first thing to decide is the shape of the phase. That is step P0.2, and it extends the question that phase 4 raised, [[order-of-phases-4-and-5]]. This plan adds seven question pages. Step P0 below lists, in order, what you must do or bring before anything is built. "Risks and open questions" ranks the questions by how many steps each one blocks.

- **Intent:** [intent/first-release/intent.md](../../intent/first-release/intent.md), accepted by Q on 2026-11-28. See [[intent-first-release]]. The table "How this honours the intent's constraints" below takes each constraint with its reason.
- **Spec:** the section "Setup and onboarding" in [docs/spec/functional-spec.md](../../docs/spec/functional-spec.md) (the copy of revision 123, exported on 2026-11-28): step 10 of the flow; decisions O3, O6, O11, O12 and O13; the rules "A records check that disagrees with an answer becomes a question on the Desk of the person who gave the answer" and "The sample unit never reaches a real system and cannot go live"; the failure case "No system can be connected yet: setup cannot finish; explore the sample unit until a system is ready"; features J11, J12, J13 and J15; the service "Records check"; screen S20; "The Unit record gains a sample flag". Also S5 (Desk), S10 and F4 (data connections), the record "Desk item", and the register's Q1 and Q12. The spec marks the setup parts Decided. The smaller points that Q reviewed on 2026-11-28 ("The first process suggested", "A records check that disagrees", "Email", "A second org admin") are Q's decisions too ([[setup-and-onboarding-decisions]]). Whether the live spec has changed since revision 123 was not checked.
- **Design:** screen 20 (`docs/prototype/Checklist.dc.html`, source `docs/proposals/onboarding/src/checklist.body.html`), step 10 and the "While you wait" box of screen 18 (`Setup.dc.html`), and the Desk (`Desk.dc.html`). Every name, vendor, system, amount and number there is sample data.
- **Phases before it:** phase 2, [[install-and-claim]], is built except for its steps B4 and B5. Phase 3, [[keys-and-sign-in]], is a draft; its step A1 is done and nothing else is built. Phase 4, [[interviews]], is a draft, and nothing of it is built. This plan names each step of phases 3 and 4 that it needs by its letter.

The reading for this plan found eleven facts that shape it:

1. **No data connection and no connected record exists, and no phase plans one.** The code has no connector, no table for a data connection and no plugin. Setup's step 10, "First system", is in no phase ([[order-of-phases-4-and-5]]). The spec's Q1 says "the first connectors are chosen later". So the records check (5.2) has nothing of the spec's kind to compare against. And the spec ties the end of setup to one data connection: "No system can be connected yet: Setup cannot finish."
2. **The only source of records that any plan builds is the directory**, through phase 3's step D5. That step is not planned until Q answers [[directory-import-source-and-scope]]. A directory can back facts about people, teams and leads. It cannot back facts about work, volumes or approvals, which are most of what the prototype's records check shows.
3. **The Desk does not exist, and the spec's Desk item is "a run waiting on a person".** A question from the records check has no run. Phase 4 proposes a short "waiting on you" list in place of the Desk ([[unit-home-and-the-first-screens-beyond-setup]]). Check 5.2, "a disagreement reaches the person who gave the answer", needs one place where that person sees it.
4. **The sample unit promises screens that do not exist.** The checklist says: "A filled-in Accounts Payable with sample vendor invoices: a Desk, receipts and a rehearsal to try." Step 8 says the same under "While you wait". No playbook, run, Desk, receipt or rehearsal exists, and phase 5 builds none of them.
5. **Neither a data connection nor going live exists, so check 5.3 cannot be met by trying.** As phase 3 did for its locked vault and phase 4 for `may_act`, this plan proves what can be proven now. Functions say no for a sample unit. A test of the database schema makes every later table that names a unit say how it treats a sample unit. Q confirms this reading in P0.
6. **The suggestion's two buttons lead to screens that are not built.** "Start by watching what your team does" is screen S15, and "Describe it in words instead" is screen S2. The wording rules in `app/wording.test.ts` forbid a promise of what is not built.
7. **Mail is the first outgoing call that is not HTTP.** Phase 3's module for outgoing calls (its step A2) is an HTTP client. Mail goes out over SMTP, through whatever route out Q chooses ([[server-route-to-the-internet]]). A reminder sent "after 3 working days" with nobody pressing a button needs the server to act by itself. The audit log's rule `audit_event_server_acts_by_command` forbids that until a migration gives the server a new way in.
8. **The prototype puts the mail server in Admin, and the vault is chosen after the install.** The checklist says "Add a mail server in Admin". Admin does not exist. A mail password that the host tool asked for at install could not go into a company's own vault, because that vault is chosen at step 3, in the browser.
9. **The prototype's records check counts per person.** Its sample row "Maya Chen approved 6 bills over $10,000 last month" names one person's acts. The spec's service "Record reading" says "Keep nothing per person", and its rule for watching says "Nothing is counted per person".
10. **S20 is reached from three places, and only one of them exists.** The spec gives "S18 when setup ends, S7 Admin, search". There is no Admin, no search and no navigation in `app/`. The checklist item "Add a second org admin" needs a way to grant `org_admin` to a second person, and no phase builds one.
11. **Phase 5 may be the phase that has to say "setup is finished".** [[how-a-server-says-setup-is-finished]] is waiting for the phase that builds the last step. If step 10 is not in this phase, setup cannot finish in this phase, by the spec's own failure case.

## Goal

After the last step of setup that exists, the org admin lands on the setup checklist. It shows the suggested first process, with each reason citing a confirmed fact. It also shows what waits on others, what the interviews said checked against the records, and the done steps folded away. It links to the interview answers and the reopening that phase 4 builds. It shows the sample unit with "Open" and "Remove", and a line on mail. A disagreement between a fact and the records becomes a question on the Desk of the person who gave the answer. That person answers it, and the fact changes only as their answer says. A marked sample unit can be opened and removed in one step. It cannot act, reach a data connection or go live. An org admin can add a mail server, so that invites and reminders also go by email. Setup finishes, or reaches its last built step, with no mail server.

The phase is done when the four checks of the onboarding plan pass:

| Check | From the onboarding plan | How this plan reads it |
| --- | --- | --- |
| 5.1 | The suggestion names its reasons, and each reason cites a fact | As written. Each reason names a confirmed fact by its id and opens it through phase 4's route to a fact's source (its step C3). No reason is shown without a fact. When the facts are too few to rank, the checklist shows no suggestion and says which facts are missing |
| 5.2 | A disagreement reaches the person who gave the answer | As written, where "reaches" means an open question in that person's own list on the Desk (step B2). It also goes by mail if a mail server is set and Q allows it. "The person who gave the answer" is whoever typed the answer the fact came from, not whoever holds the interview now. What the check compares against is Q's ([[what-the-records-check-compares-against-in-the-first-release]]) |
| 5.3 | It cannot reach a data connection or go live | Read as fact 5 above. Unless Q puts step 10 in this phase, neither a data connection nor going live exists. So the check is met by three functions that say no for a sample unit, by database rules that a sample unit can never become a real one, and by a schema test that fails until each later table that names a unit says how it treats a sample unit. Q confirms this reading in P0. With step 10 in this phase, the check is also met by a real data connection that a sample unit cannot be allowed to use |
| 5.4 | Setup finishes with no mail server | As written, if step 10 is in this phase. If it is not, setup cannot finish in this phase (fact 11). The check is then read as: every step of setup that exists completes with no mail server, and no item of the checklist waits on mail. The browser test proves it with no mail server at all |

### Not in this phase

- Playbooks, runs, going live, watching (S15), describing a process (S2), rehearsal (S4) and receipts (S6). So "Start by watching" and "Describe it in words instead" have no screen to lead to ([[how-the-first-process-is-suggested]]).
- The Desk's items for runs: approvals, grouped items with a reach, holds of "act unless stopped", spot checks, shadow disagreements. Phase 5 builds only the questions that setup raises ([[the-desk-for-setup-questions-and-its-place-in-the-app]]).
- Admin (S7), the top navigation, the unit switcher and global search.
- Business language (S16) and matching records across systems (I5). The records check compares a fact with one source. It does not match records across systems.
- Incoming mail. The mail server of 5.4 sends invites and reminders only. "An email arriving" as the start of a run, the spec's default for [[spec-q12-starts-run-first-release]], is a later phase's.
- Step 10, "First system", and any data connection, unless Q puts them here ([[order-of-phases-4-and-5]]). If Q does, group S below builds them.

## What phases 2, 3 and 4 leave for this phase

Each line is a note, a known issue, a proposed step or an open question from an earlier phase that phase 5 must deal with.

| What they left | Page | Where this plan deals with it |
| --- | --- | --- |
| An audit event holds no free text: only flags, whole numbers, ids and one-word names | [[audit-log]], [[audit-log-choices]] | A2's list of events. A records check records ids and counts, never a fact's value or a record's value. A mail records the person's id and a kind of mail, never an address or a body. A reason typed on the Desk is never in an event |
| The server acts only on a request or a command (`audit_event_server_acts_by_command`) | `migrations/0002_audit_log.sql`, [[reminders-without-a-mail-server]] | The records check runs on an org admin's press. A reminder mail goes out on a press unless Q chooses a schedule, which needs a migration of the audit log's rules ([[mail-server-transports-settings-and-what-is-sent]]) |
| No role can remove an audit event, and a person named in one can never be deleted | [[when-old-audit-events-are-removed]], [[removing-a-person-named-in-the-audit-log]] | E1 and E2: the sample unit's people are names inside sample rows, never `person` rows. Removing the sample unit leaves the events of its seeding and removal, which name only the unit's id |
| `next_step` is `null` after the last step a server knows, and the app shows a page that says what comes later | [[how-a-server-says-setup-is-finished]], phase 4's step A2 | D5. This phase answers the question if step 10 is here. If not, the landing after step 9 becomes the checklist, which says that setup is not finished |
| Steps 8 and 9: done for the first unit or for all | [[how-the-unit-interview-finds-its-unit]] | D1: the checklist's "Waiting on others" lists the units whose interview or limits are open, as O3 says ("Units not yet interviewed stay on the setup checklist") |
| The two states of a fact (whether a person confirmed it, and what backs it) | [[fact-states-and-who-confirms-what]] | C3 and C4 write "measured" or "in question" into what backs a fact. With one field of five values, as the spec has it, a records check would hide whether a person confirmed the fact |
| The list of fact kinds, fixed in phase 4's contract | [[interviews]] step A2, [[interview-question-sets-draft]] | C2 reads `headcount`, `unit`, `lead`, `person`, `volume`, `approval` and `system`; D2 reads `work`, `document`, `system`, `left_out` and `never`. A2 of this plan names any kind it needs that phase 4's list lacks |
| Blanking and reopening are built on a page of their own; the prototype shows both on the checklist | [[interviews]] steps F3 and G2, [[order-of-phases-4-and-5]] | D4 links to that page, or takes it in, as Q decides |
| The "waiting on you" list and "Remind now" | [[interviews]] step B4, [[reminders-without-a-mail-server]] | B2 takes the list in as the Desk's first kinds of item, if Q agrees. F3: "Remind now" also sends a mail once a mail server exists |
| The small unit home and its four rows | [[interviews]] step H2, [[unit-home-and-the-first-screens-beyond-setup]] | E4 adds the sample unit's link. The rows "A connected system" and "The first process" stay "waiting" unless step 10 is here |
| `may_act(unit)`: one function that says whether a unit may act | [[interviews]] step E3 | E3 makes it say no for a sample unit, whatever its limits |
| One role besides `org_admin`: `unit_lead` | [[interviews]] step E1, [[spec-q07-roles-fixed-set-organisation-define]] | D3 grants `org_admin` to a second person, on the same pattern |
| The org admin's guard for routes | [[keys-and-sign-in]] step A4 | Every route of this phase but the Desk's own, which is guarded by "the person this item is for" |
| Outgoing calls: one HTTP client, a route out, a line in the install's notice | [[keys-and-sign-in]] step A2, [[server-route-to-the-internet]] | F2: SMTP is another protocol. It goes through the same route, and its log line names the host only. C1: a source of records outside the server is an outgoing call too |
| The vault, and a locked vault | [[keys-and-sign-in]] steps B1 and B4 | F1: the mail password goes to the vault. A locked vault stops mail, with phase 3's code. C1: a source's credentials go to the vault |
| Invite links copied by hand; "Observatory can email it if a mail server is added" | [[how-an-invite-link-reaches-a-person]], [[keys-and-sign-in]] step E2 | F3: with a mail server, an invite can also be sent by mail. The org admin can still copy the link |
| Directory import is not planned until Q answers | [[directory-import-source-and-scope]], [[keys-and-sign-in]] step D5 | C1: the directory as the first source of records, if D5 is built |
| The list of people with the mark stands in for Admin | [[keys-and-sign-in]] step E5 | F4: the mail settings sit next to that list, if Q puts them in the app. D3: the second org admin is chosen from it |
| The install's notice names each outside call | [[install-guide]] section 4, [[observatory-cli]] | F4 and I3: the mail server is an outside call that an org admin adds after the install. The app says so where it is set, and the install guide lists it |
| The server logs the path of a request only; a route that takes a body sets its own body limit | `CLAUDE.md`, [[observatory-server]] | Every route of this phase. A reason typed on the Desk, a record's values and a mail's body are never logged |
| No process is named for the first release's own test | [[first-release-test-process]] | E2: the sample unit's subject must not be read as that process ([[sample-unit-data-isolation-and-model-use]]) |
| WCAG 2.2's text spacing is not met; NSH cannot tie a label to an input | [[text-spacing-in-nsh]], [[what-to-report-to-nsh]] | Each app step records the gaps as phases 2 to 4 do; I2 tries them by hand |
| Two real faults reached `main` unseen by the headless tests; Firefox was never tried | [[app-tests-in-a-real-browser]], [[firefox-in-the-first-release]] | Every app step runs its tests with `nsh test --target web` too. I1 and I2 test Chromium, and Safari by hand, unless Q's answer adds Firefox |
| The spec does not describe what phases 2 to 4 built | [[spec-changes-after-phase-2]] | I3 adds phase 5's differences to the same kind of proposal |

## Approach

### What changes for the company

| Moment | The person | The server |
| --- | --- | --- |
| After the last step of setup that exists | The org admin lands on the setup checklist. It says either "Observatory is set up. Your first process can start." or "Setup is not finished.", with what is missing | Computes each item of the checklist from what the database holds, when the page asks |
| Checking the records | The org admin presses "Check against the records". The table "What the interviews said, checked against the records" shows each fact with what the records show and a result: matches, asked on the Desk, or not checked yet | Reads each source of records it has, compares each fact of a kind it can check by fixed rules, stores what it found, and changes what backs each fact as Q decides |
| A disagreement | The person who gave the answer sees a question in their list on the Desk: what they said, what the records show, and three answers. With a mail server, and if Q allows, they also get a mail that says a question waits, with no detail | Raises one question for each disagreement. The answer changes the fact only as its words say. A fact that a unit, a lead or a limit came from changes no setting by itself |
| The sample unit | Anyone who may open it sees a unit marked "Sample" on every screen and item. The org admin removes it with one press and an inline confirmation | Seeds it from a file in the repository on an org admin's press, or at the claim, as Q decides. It never counts it among real units, never lets it act, never lets it reach a data connection, and removes it and every row that hangs from it in one transaction |
| Mail | An org admin gives the mail server's details, sends a test mail to their own address, and from then on invites and reminders also go by mail | Keeps the password in the vault, sends over SMTP with TLS, and records each mail as an event with the person's id and the kind of mail |

### Parts in this repository

| Part | What phase 5 adds |
| --- | --- |
| `crates/observatory-server` | Modules `desk` (questions raised to a person, answered, closed), `records` (sources of records, the rules of comparison, a check and its findings), `checklist` (the items and the suggested first process), `sample` (seeding, removal, the refusals) and `mail` (settings, sending). Migrations from 18 on (phase 4 takes 13 to 17). About 15 routes. The rules of comparison and the sample unit's seed as files that the server reads at start |
| `app/` | The setup checklist (S20), a Desk page with setup's questions only, the question's card, the sample unit's mark and its removal, the mail settings, and the second org admin's form |
| `scripts/` | A faked source of records for the tests, and a mail sink that keeps what it receives for the tests to read. The browser test goes on through the checklist |
| `crates/observatory-cli` | A line in `observatory status` that names the outside calls the server makes, the mail server among them, if Q agrees (F4). With step 10 here, nothing more |

### The data model

These are the spec's records, as this plan proposes to store them. Names are the spec's where it has one. Q decides the points marked with a question page.

| Table | Holds | Rules |
| --- | --- | --- |
| `desk_item` | One thing waiting on a person: its kind (one of a fixed list, `records_question` first), whom it is for, why (the ids of the fact and the finding), its state (`open`, `answered`, `closed`), when it was raised, who answered or closed it, when, and the answer (one of a fixed list) | Kinds beyond setup's are added by later phases. An item for a person who cannot sign in any more goes to an org admin, as Q decides ([[the-desk-for-setup-questions-and-its-place-in-the-app]]) |
| `desk_answer_reason` | The words a person typed beside their answer, if any | Kept apart from `desk_item`, so that the reason can be blanked like an answer's passage and is never copied into an event |
| `records_check` | One check: who pressed it, when, which sources were read, how it ended (one word of a fixed list), and counts | Its findings are kept. How long they are kept follows [[spec-q20-audit-records-system-logs-traces]] for audit records unless Q decides otherwise |
| `records_finding` | For one fact: the source, the rule that compared it, what the records show (a structured value: a number, a period, a person's id, a team's id), the result (`matches`, `disagrees`, `cannot_check`) | A finding names no person of the records unless Q allows it (fact 9). It holds no row of the source, only what the rule counted |
| `unit.sample` | The spec's "sample flag" on the Unit record | Set when the unit is made and never changed: a database rule refuses an update of it either way |
| `sample_seed` | Which version of the seed file made the sample unit, who seeded it, when | One sample unit at a time |
| `mail_setting` | The mail server's host, port, kind of TLS, kind of authentication, user name, the password's name in the vault, the sender's address, the last test and its result | One row. No password in the database ([[mail-server-transports-settings-and-what-is-sent]]) |
| `mail_sent` | Each mail: to which person (by id), its kind (`invite`, `reminder`, `test`, and what Q adds), when, and how it ended (one word: `accepted`, `refused`, `unreachable`, `vault_locked`) | Holds no address and no body. "Accepted" means the mail server took it, not that it was read |
| `first_process_choice` | Only if Q wants a choice recorded before a process can start: the kind of work chosen, by whom, when | [[how-the-first-process-is-suggested]] |
| With step 10 only: `data_connection`, `data_connection_unit` | The spec's record "Data connection", in the part step 10 needs | `data_connection_unit` refuses a sample unit by a rule of the database ([[first-kind-of-data-connection]]) |

### Connected records and data connections in this release

The spec uses two words.

- A **data connection** is "a governed link to a data source", with its kind, target, state, the units allowed, the items it exposes and the fields hidden, its access, row limit, write approval, the vault's reference, an owner, its last test and its history (S10, F4).
- A **connected record** is a record that Observatory reads through a data connection: a bill in an accounting system, a ticket in a support system. The records check (5.2) compares facts with connected records. Watching (S15) reads them, and so does the access review (S2).

**Before phase 5, none exists, and no plan builds one.** No table, no connector, no plugin and no route. Phase 3's directory import (its step D5) reads people and teams from the sign-in provider. The spec does not call that a data connection: it is "directory import on or off" on the record "Sign-in provider". And D5 is not planned until Q answers [[directory-import-source-and-scope]].

So, for the first release, the records check can compare facts with one of these:

| Source | What it can check | What it costs |
| --- | --- | --- |
| Nothing yet | No check runs in a real install. The rules and the Desk questions are built and tested against a faked source, and the checklist says "Not checked yet: no records are connected" | Phase 5 is smaller. Check 5.2 is met in tests only, as `may_act` is in phase 4 |
| The directory, through phase 3's D5 | `headcount`, `unit` (a team of that name), `lead` (the team's manager), `person` (a person in a team) | Real in any install with a directory. Says nothing on work, volumes or approvals |
| A first data connection (step 10) | What that kind of system holds: for an accounting system, `volume` and `approval` | Group S below, 13.5 to 17.5 days, and a kind of system that Q names first ([[first-kind-of-data-connection]]) |
| A file the org admin uploads, such as an export | What the file holds | Not a connection. It stretches the spec's words, and the file is company data kept on the server |

What the records check compares against in the first release is Q's to decide, not this plan's ([[what-the-records-check-compares-against-in-the-first-release]]). The steps below are written so that the comparison does not depend on the source. A Rust trait, `RecordSource`, gives counts and lists that a rule asks for. A faked source serves the tests, and each real source is one implementation.

### The records check

1. An org admin presses "Check against the records". The check runs on that request's behalf. It runs in a bounded task with a time limit, and the browser asks again until it is done, as phase 4's reading does. An audit event records who started it.
2. For each confirmed fact of a kind that a rule covers, and of a real unit, the server asks each source for what the rule needs. An example: for `lead`, "the manager of the team named X". For `volume`, "the number of bills in the last 30 days".
3. The rule compares the fact's structured value with what the source gave, with a tolerance written in the rules file. A fact said as "about 250 a month" matches a count within the tolerance. How wide that tolerance is, is Q's. The rules file is in the repository, so any company can read how a fact is judged.
4. The finding is stored. A match changes what backs the fact to "measured" with the source and the time. A disagreement changes it to "in question" and raises one question on the Desk. Either way the fact's confirmation by a person stays, as [[fact-states-and-who-confirms-what]] proposes.
5. A fact that no source can check stays "said in interview" and shows "Not checked yet", with the reason in plain words.

**Who gets the question.** The person who typed the answer the fact came from. For a fact found only in a document: the person who attached it. For a fact an org admin typed at step 7 or 9: that org admin. For a fact from the directory: an org admin. A hand-off does not move a question: the new person did not give that answer. If the person cannot sign in any more, the question goes to an org admin, unless Q decides otherwise.

**What the person answers.** Each question shows what they said (with a link to the answer, through phase 4's C3), what the records show, and when the records were read. It offers three answers:

- "The records are right". The fact is replaced by a measured fact, and the old one stays in history.
- "My answer is right". The fact stays, marked as kept by that person against the records, with an optional reason.
- "Neither. The right value is …". The person gives a new value, which becomes a new confirmed fact said by them.

None of these changes a setting. If a unit, a lead or a limit came from the fact, the setting goes on the org admin's list for step 7 or step 9, as phase 4's reopening does (its step G1). That keeps "a person decides": an access grant or a limit changes only by an org admin's press.

**What never happens.** The check never writes to a source. It sends nothing of the company to a model. It counts nothing per person unless Q allows it. A disagreement is never fixed by Observatory alone.

### The minimal Desk

5.2 needs a place where a person sees a question raised to them, answers it, and sees it closed. The spec's Desk (S5) is much more: it is designed for runs, with approvals, grouped items with a reach, holds and spot checks, and plugin cards. Its record, Desk item, is "a run waiting on a person".

This plan proposes the smallest Desk that meets the check, for Q to change ([[the-desk-for-setup-questions-and-its-place-in-the-app]]):

- One table of items, as in the data model, whose first kind is a question from the records check. Phase 4's "waiting on you" lines (an interview assigned to the person, a reminder) become two more kinds, if Q agrees, so that a person has one list and not two.
- A page "Desk" with the person's open items, newest first, each with what it is and how long it has waited. Opening a question shows its card in place: a slide-out, one panel deep, as the spec decides for every screen. Answered and closed items fold away.
- An org admin sees every open item and can close one, with an inline confirmation and a reason picked from a fixed list.
- No grouping, no reach, no count in a navigation bar (there is none), no live updates.

The spec's Desk keeps its design. The later phase that brings runs adds its kinds of item to the same table and grows the page. That page is the spec's Desk, not a second one. What phase 5 adds to the spec is the line that a Desk item may be a question with no run. That is a change to a record's words, and I3 proposes it.

### The setup checklist and its items

The prototype's checklist has nine parts. Each comes from somewhere. Which of them the first release shows is Q's ([[setup-checklist-and-its-first-list-of-items]]).

| Item | What it shows | Comes from | Built in |
| --- | --- | --- | --- |
| The headline | "Observatory is set up. Your first process can start." or "Setup is not finished.", with "Continue setup" | `setup_step`, decision 3 and O3 | D1, D5 |
| The suggested first process | The kind of work, its unit, up to three reasons each citing a fact, and "Next after it" | Facts `work`, `document`, `system`; data connections; the smaller point "The first process suggested" | D2 |
| Waiting on others | Each unit interview not done, and each unit with no confirmed limits, with who it waits on, "Remind now", and the line "A reminder follows after 3 working days" only where that is true | Phase 4's interviews, assignments and limits (B2, B4, E3) | D1 |
| A second org admin | "Recommended" and a pick of a person | The smaller point "A second org admin"; fact `org_admin`; phase 3's list of people (E5) | D3 |
| Mail | "Email is not set up, so invites and reminders are links on the Desk", and where to add a mail server | 5.4; the smaller point "Email" | D4, F4 |
| What the interviews said, checked against the records | Said, by whom; what the records show; the result | 5.2 | C5 |
| Done steps | Folded away, one line each | `setup_step` | D4 |
| The company interview | "Reopen the interview" | Phase 4's G1 and G2 | D4 links to it |
| The sample unit | What it is, "Open the sample unit", "Remove it" with an inline confirmation | 5.3 | E4 |
| Interview answers | Kept in full, with blanking | Phase 4's F1 and F3 | D4 links to it |

Each item is computed when the page asks, from the database. Nothing of the checklist is stored but what its items already store. An item whose part is not built is not shown. It does not appear as a promise.

**How a person reaches it.** The org admin lands on it after the last step of setup, and on every sign-in after that until Q says otherwise. With no Admin, no search and no navigation, that is the only way in. A lead does not see the checklist. A lead sees their unit home, as O-Q3 says.

### The suggested first process

The smaller point that Q reviewed on 2026-11-28 says: "Ranked by hours, by how written-down the work is, and by whether its data is connected." This plan proposes, for Q to change ([[how-the-first-process-is-suggested]]):

- **What is suggested.** A kind of work in a unit: a confirmed `work` fact. Before playbooks exist, "a process" can only mean that.
- **Which work may be suggested.** Work of a real unit (not the sample), with confirmed limits (phase 4's `may_act` says yes), and not covered by a `left_out` or `never` fact.
- **The ranking, by fixed rules, with no model.** Three factors, each read from facts: hours a week (the `work` fact's estimate); written down (a `document` fact that covers that work); connected (a `system` fact for that work, and a data connection of that system). The order in which the three factors count is Q's.
- **Reasons.** Each reason is one sentence of `app/wording.ts` with the fact's value in it, and the fact's id beside it: "The most time: about N hours a week, said by …". Each opens the fact's source. A factor with no fact gives no reason. A reason that would say "not connected" cites the `system` fact and says what is missing.
- **When there is too little.** With no confirmed `work` fact, there is no suggestion. The checklist says which interview would give one.
- **The buttons.** "Start by watching" and "Describe it in words instead" lead to screens that do not exist (fact 6). This plan proposes no button in this phase, and one line saying that starting a process comes with a later version. Q may instead want a "Choose this one" that records the choice for that later phase.

The rules are code and a file in the repository, so the ranking can be read, tested and explained. Nothing is sent to a model, and the suggestion costs nothing.

### The sample unit

Decision O11: "A marked sample unit that never mixes with real records, cannot go live, and is removed in one step." The rule: "The sample unit never reaches a real system and cannot go live." The spec: "The Unit record gains a sample flag."

**Seeding.** The sample unit's content is a file in the repository, versioned, written in plain words and held to the wording rules. It holds a unit, its sample interview with answers and facts, its sample limits, and a sample question on the Desk, so that a person can see what each of those looks like. Each later phase that builds a screen adds its sample content to the file: Desk items of runs, receipts, a rehearsal. The seed is loaded by one function, in one transaction, on an org admin's press, or at the claim if Q wants it there by default, as the prototype shows it. Seeding is an audit event. What the sample is about (the prototype's Accounts Payable is illustration only) and whether it may ever call a model are Q's ([[sample-unit-data-isolation-and-model-use]]). This plan proposes that it never calls a model: every fact and finding in it is written in the seed.

**Marking.** The word "Sample" is in the unit's name on every screen, beside every item that comes from it, and in the page's title, so that a screen reader says it. It is never shown by colour alone.

**Kept apart.** The flag is set when the unit is made and never changes. The sample unit's people are names inside its rows, never `person` rows, so they cannot sign in, get a mail or an invite, or be named in an audit event. Every list of real things (units at step 7, people, facts for the records check, work for the suggestion, the checklist's counts) leaves the sample unit out. Tests prove it for each route. The records check never reads or compares a sample fact. Acts inside the sample unit change only sample rows. Whether they are recorded in the audit log, which keeps them for years after the unit is removed, is Q's.

**Removal.** One press by an org admin, with the spec's inline confirmation ("Remove the sample unit and all its sample records? Your own units are not touched."). One transaction deletes the unit and every row that hangs from it, and records one event with the counts. A test walks the schema and finds no row that names the removed unit, and finds every real table unchanged.

**What a sample unit cannot do, and how it is proven.** Three functions, one place each:

| Function | Says no for a sample unit | Until a later phase calls it |
| --- | --- | --- |
| `may_act(unit)` | Whatever its limits (phase 4's function, changed in E3) | Phase 4's tests and this phase's |
| `may_reach_connection(unit)` | Always | This phase's tests, and step 10's allowance table if Q puts it here |
| `may_go_live(unit)` | Always | This phase's tests. The phase that brings going live must call it |

And one test of the schema, in the manner of `every_trigger_and_rule_of_the_schema_fires_always`. It lists every table with a column that names a unit. Each must be on one of two lists in the test: tables that may hold rows of the sample unit (and are removed with it), and tables that refuse a sample unit by a rule of the database. A later phase that adds a table naming a unit, such as a data connection's allowed units or a playbook, fails this test until it decides. That turns "cannot reach a data connection or go live" into a rule that later phases cannot forget.

### The optional mail server

Decision O13: "Email is optional." Feature J15, P2: "Mail server, optional, for invites and reminders." The checklist: "Add a mail server in Admin to send them by email." This plan proposes, for Q to change ([[mail-server-transports-settings-and-what-is-sent]]):

- **Where it is set.** In the app, by an org admin, next to phase 3's list of people, which stands in for Admin. The alternative is that the host tool asks at install, or by a command later. But the company's own vault is chosen after the install (fact 8), and the org admin may not be the person with access to the server.
- **What is asked.** The mail server's host and port, the kind of TLS (STARTTLS or TLS from the start; none is refused), the kind of sign-in to the mail server (none, or a user name and password), the user name, the password, and the sender's address.
- **Where the password lives.** In the vault, through phase 3's adapter, under a name that Observatory makes. The database keeps the name, never the value. A locked vault stops mail, and the settings say why.
- **What is sent.** Invites, with the invite link, to the invited person's work email (phase 3's E2). Reminders to answer an interview, with a link to Observatory's address and no token (phase 4's B4 and B3). A test mail to the org admin's own address. Never an answer, a fact, a record, a number or anything from the audit log. Whether a question on the Desk also sends a mail, and whether a mail may name the company, are Q's.
- **When a reminder goes.** On "Remind now", which a person presses. An automatic reminder after 3 working days needs the server to act alone, and the audit log's rules forbid that until a migration changes them (fact 7). That is Q's.
- **The outside call.** Mail adds an outside call: to the company's mail server, which may be inside the network or a hosted service. The install's notice is printed before any mail server exists. So the mail screen states the call before it is saved ("What leaves your network"), `observatory status` lists it if Q agrees (F4), and the install guide's section 4 gains a row.
- **Setup finishes without it.** No step of setup reads the mail settings. The browser test runs setup with no mail server.

### Step 10, "First system"

Step 10 is Decided in the spec: "One data connection, read only, chosen from the systems named in the interviews. It uses the six-step Add a connection flow (F4)." No phase owns it ([[order-of-phases-4-and-5]]). This plan proposes three places for Q to choose from, and leaves the choice to Q:

| Option | What it costs | What it gives |
| --- | --- | --- |
| A. In phase 5, as group S below | 13.5 to 17.5 days more, and a first kind of system that Q names now ([[first-kind-of-data-connection]]) | Setup can finish in this phase. The records check has a real source of work and volumes. Check 5.3 is tested against a real data connection |
| B. A phase of its own, "data connections", after phase 5 | Setup cannot finish until it lands; the checklist says so | Phase 5 keeps its size. F4 and S10 are planned as the feature they are (G3, G4, both P0) |
| C. In phase 4, after step 9 | Phase 4 grows by the same days | Setup's steps end together. Phase 4 is already the largest phase |

Claude's recommendation is on the question page, labelled as Claude's.

### Plain words and accessibility on every screen

- Every sentence is in `app/wording.ts` under its tests: the checklist's, the Desk question's three answers, the sample unit's mark and its removal, the mail screen's. The rules file of the records check and the sample seed hold sentences that a person reads, so they are held to the same rules.
- "Records check" is not one of `PRODUCT.md`'s fixed terms, and neither is "fact". The prototype's screens say "What the interviews said, checked against the records" and never "records check". Q decides whether either word joins the list (P0.6). "Setup checklist", "sample unit", "Desk" and "data connection" are fixed terms already.
- The checklist is a page of sections, each with a heading that a screen reader can jump to. The done steps fold away behind a button that says how many there are. The table "checked against the records" is a real table with headers, and turns into a list at 390 points wide.
- The Desk question's three answers are a group of choices that a screen reader names. The reason field ties its error to the button. When an answer is saved, focus goes to the next open item, or to the line that says none is left.
- The sample unit's mark is a word, never a colour alone.
- The removal's confirmation is inline, as the spec decides for destructive acts. Focus goes to it, and back to "Remove it" on "Keep it".
- Each screen is measured as F5 of phase 2 measured it: no sideways scroll at 390 and 1440 points wide, targets of 44 points, text size, contrast in both themes, focus to the error, and reduced motion. The Desk works on a phone (decision of 2026-11-27, Q13), so its page is tested at 390 wide as a first use, not as a fallback.

### The fixed contract comes first

Phase 5 writes its contract in step A2, before any group starts:

- every new route, with its request and answer types, its body limit and its guard (org admin, the person an item is for, any signed-in person for the sample unit if Q allows);
- every new error code, with its status, and a sentence for each in `app/wording.ts` that names its fix;
- the number and the tables of each migration, from 18 on, after phase 4's last;
- every new audit action and target kind, with the role it acts in and the facts it holds, none of them free text;
- the kinds of Desk item and the list of answers;
- the rules of comparison: each fact kind the check covers, what it asks a source, its tolerance, and the words of its result;
- the shape of the sample seed file;
- how the server says that setup is finished, as Q answers [[how-a-server-says-setup-is-finished]].

A builder who needs to leave the contract says so to the coordinator, who changes it for everyone.

### How this honours the intent's constraints

| Constraint | Its reason, in the intent's words | In this phase |
| --- | --- | --- |
| Open source | No part of setup may depend on a person from Bespoke Agentics, and the repository must never hold a customer's data or secrets | The rules of comparison, the ranking of the first process and the sample seed are files in the repository, so any company can read how it is judged and what the sample holds. The sample's names are plainly invented. The mail password goes to the vault. Any new crate (an SMTP client) passes the licence rules or waits for Q (A1) |
| Self-serve onboarding | An open-source user has no vendor to call | The checklist says what is missing and who it waits on. Each failure names its fix: a check that could not read a source, a mail server that refused, a vault that is locked. The sample unit lets a company look around alone |
| Self-hosted | Data and agent activity must stay in the customer's network | The records check reads sources and sends nothing out. The suggestion uses no model. The sample unit uses no model unless Q says so. The one new outside call, the mail server, is named on the screen before it is saved, and a mail holds no answer, fact or record |
| A person decides | Nothing changes a rule, a skill, a limit or an access grant without a person, and every change is logged | A disagreement is a question to a person. Their answer changes a fact, never a setting. A unit, a lead, a limit or a second org admin changes only by an org admin's press. Each check, answer, grant, seeding, removal and mail is an audit event |
| Prove it before it runs | A wrong rule on live work costs the business money and trust | Facts said in an interview are checked against records before any process uses them. The sample unit cannot act, reach a data connection or go live, and a schema test keeps later phases to it |
| Every run is explainable | A leader will not accept what they cannot explain | No run yet. Each reason of the suggestion cites a fact. Each finding names its source, its rule and when it read the records. Each fact keeps its history |
| Plain words | The primary user is not technical | Every sentence under `wording.test.ts`'s rules, the rules file and the seed too. "Records check" stays off the screens unless Q adds it to the fixed terms |
| Accessibility | WCAG 2.2 AA | As in the section above, with a hand run by keyboard and screen reader (I2) |
| Technology | Rust back end, NSH front end, one design language | As phases 2 to 4 |
| Platforms | Desktop first; on a phone, the Desk and receipts | The Desk page is tested at 390 wide as a first use. The checklist and the mail screen are desktop first and still tested at 390 wide |
| No invented facts | No customers, benchmarks or prices exist | No tolerance, ranking weight or default is invented as a fact: each is Q's. The sample unit's content is marked "Sample" everywhere. The prototype's company, people, systems and numbers are not copied into it unless Q says so |

## Steps

Estimates are for one developer and are not measured. Phase 2 was estimated at about 14 working days and built by agents in worktrees over five calendar days, so take the days below as sizes, not dates.

The total is about **48.5 days** of work as sized here. That is without step 10, and with the directory as a source of records. It is about 62 to 66 days with step 10 in this phase (group S). About 41.5 days without the mail server (J15 is P2), and about 34 without the mail server and the sample unit (J13 is P1).

**Phases 3, 4 and 5 together:** about 58 + 60 + 48.5 = **166.5 days** as each plan sizes them, or about 180 to 184 days with step 10 here. At the low end of the cuts each plan names (phase 3 at 51, phase 4 at 55, phase 5 at 34), about 140 days.

Each step says what it needs from earlier steps, from phases 3 and 4 by their letters in [[keys-and-sign-in]] and [[interviews]], and from Q. A question in bold blocks the step: do not build it on a guess.

### P0. Before building starts (Q)

Everything here is Q's, in this order. Nothing below P0 starts before its line is done, except where a line says so.

- [ ] **P0.1 Accept or change the plans of phases 3 and 4, and let the steps that phase 5 needs land first.** Phase 5 needs phase 3's A2 (outgoing calls), A4 (the org admin's guard), B1 and B4 (the vault and a locked vault), D5 (directory import, if Q keeps it and wants it as a source), E2 and E3 (invites and end dates) and E5 (the list of people). It needs phase 4's A2 (the contract and the fact kinds), B1 to B4 (interviews, hand-off, reminders and the "waiting on you" list), C3 (a fact's source), D1 and D2 (facts and confirming them), E1 and E3 (units, leads, limits and `may_act`), F3 and G2 (the answers' page and the reopening) and H2 (the unit home). Steps A1 and the trial half of F2 can start before them.
- [ ] **P0.2 Decide the shape of the phase: where step 10 goes, and the order of phases 4 and 5.** [[order-of-phases-4-and-5]], extended on 2026-12-03 for this plan. It decides whether group S is built here, whether setup can finish in this phase, and on which pages blanking and reopening sit.
- [ ] **P0.3 Decide what the records check compares against in the first release.** [[what-the-records-check-compares-against-in-the-first-release]]. If the answer is a data connection, also [[first-kind-of-data-connection]].
- [ ] **P0.4 Answer the questions that block the most steps**, in the order of the table in "Risks and open questions": [[the-desk-for-setup-questions-and-its-place-in-the-app]], [[mail-server-transports-settings-and-what-is-sent]], [[sample-unit-data-isolation-and-model-use]], [[setup-checklist-and-its-first-list-of-items]], [[how-the-first-process-is-suggested]]. Phase 4's [[fact-states-and-who-confirms-what]] must be answered too, because the records check writes what backs a fact.
- [ ] **P0.5 Confirm three readings of this plan.** That check 5.3 is met, in this phase, by the three functions and the schema test, since neither a data connection nor going live exists (fact 5), unless step 10 is here. That check 5.4 is met by every built step of setup completing with no mail server, if setup cannot finish in this phase. That "reaches the person" in check 5.2 means an open question in their own list on the Desk.
- [ ] **P0.6 Decide two words.** Whether "records check" joins the fixed terms of `PRODUCT.md`, or stays off the screens as the prototype keeps it. Whether "fact" joins them, which phase 4's P0.5 asks too.
- [ ] **P0.7 Arrange what only Q can bring.** For F2's proof by hand: a mail account at the mail service Q expects most companies to use, with a sending limit, or Q's word that a mail sink alone is enough. For E2: the sample's subject, or Q's word that Claude may write it from invented names only. For I2: one person who uses a screen reader daily, or Q's word that a hand run with VoiceOver by Q is enough. With step 10 here: an account at the first kind of system Q names, with sample data that belongs to no real company.
- [ ] **P0.8 Accept or change this plan.** Its status is `draft`. Only Q sets `approved`.

### A. Foundations (about 2.5 days)

- [ ] **A1. Trial of the SMTP crates and a mail sink against the licence rules.** In a throwaway branch: the SMTP client crates that could send mail over TLS (for example `lettre`), with only the features in use, through the licence check, the advisories check and `cargo-about`; each crate they bring; whether they build for the musl targets of `deploy/Dockerfile`, which phase 3's A1 found has no C compiler for musl. Also a mail sink for the tests: one written in the tests, or an image, with its licence. *Check:* the results are on [[mail-server-transports-settings-and-what-is-sent]] in a table, as phase 3's A1 put its results on [[licences-of-what-phase-3-adds]], with each crate or image that needs Q's word named. *Estimate:* 1 day. *Needs:* nothing earlier. *From Q:* nothing to start; its result goes to Q.
- [ ] **A2. The contract, and where setup ends.** Write the contract of "The fixed contract comes first" as a page under `wiki/components/`. Migration 18: `first_system` in `setup_step_known_step` and `Step::ALL` if step 10 is here, and whatever Q answers to [[how-a-server-says-setup-is-finished]]. *Check:* one test per row of the landing table, with the landing after the last step; the app's tests read the server's own rows; `every_trigger_and_rule_of_the_schema_fires_always` passes; the rules of comparison and the sample seed each have a schema that the server's tests and the app's tests both read. *Estimate:* 1.5 days. *Needs:* phase 4's A2. *From Q:* **[[order-of-phases-4-and-5]]**, **[[how-a-server-says-setup-is-finished]]**, the plan accepted.

### B. The minimal Desk, for 5.2 (about 6 days)

- [ ] **B1. Desk items in the database.** Migration 19: `desk_item` and `desk_answer_reason`, their rights and their rules. An item names a person who exists. Its state moves only from `open` to `answered` or `closed`. An answer is one of the fixed list. *Check:* a test writes and reads each; the list of rights has their lines; the rules refuse a second answer, an answer of an unknown kind, and a state that moves back. *Estimate:* 1.5 days. *Needs:* A2. *From Q:* **[[the-desk-for-setup-questions-and-its-place-in-the-app]]**.
- [ ] **B2. The Desk on the server.** Routes for a person's own open items, one item, answering it and, for an org admin, every open item and closing one. Phase 4's "waiting on you" lines become kinds of item, if Q agrees. Guards: the person an item is for; an org admin. *Check:* a person cannot read or answer another's item; an org admin can close any item, with an event; an item for a person whose account has ended goes to an org admin as Q decides; a typed reason is in no log and no event. *Estimate:* 2 days. *Needs:* B1; phase 3's A4 and E3 (an ended account); phase 4's B4. *From Q:* the same question.
- [ ] **B3. The Desk in the app.** A page "Desk" with the person's open items and the card of a question in a slide-out; reached from the unit home of phase 4's H2 and from the checklist. *Check:* tests for each path and each error; screenshots at 1440 and 390 points wide, light and dark, measured as in F5 of phase 2; the tests pass with `nsh test --target web` too; the three answers are a group that a screen reader names; focus moves as "Plain words and accessibility" says. *Estimate:* 2.5 days. *Needs:* the contract (A2); B2 to run against a real server; phase 4's H2. *From Q:* the same question, and **[[unit-home-and-the-first-screens-beyond-setup]]**.

### C. The records check, step 5.2 (about 11 days)

- [ ] **C1. Sources of records.** The trait `RecordSource`, a faked source for the tests that answers from a file, and the directory as a source if phase 3's D5 is built and Q chose it. A source outside the server is an outgoing call through phase 3's A2, with its credentials in the vault. *Check:* the faked source answers each question a rule asks; the directory source, against phase 3's test provider, counts people and finds a team's manager; a source that cannot be reached, refuses, or answers late gives its own word and stops nothing else; no credential and no row of a source is in a log. *Estimate:* 2.5 days (1.5 without the directory). *Needs:* A2; phase 3's A2 and B1, and D5 for the directory. *From Q:* **[[what-the-records-check-compares-against-in-the-first-release]]**.
- [ ] **C2. The rules of comparison.** One file in the repository: for each fact kind it covers, what it asks a source, how it compares, its tolerance, and the words of each result. A test holds every sentence to the wording rules. *Check:* for each rule, tests with a fact that matches, one at the edge of the tolerance on each side, and one that disagrees; a fact of a kind with no rule gives `cannot_check`; a rule never asks a source for a person's own acts unless Q allows it. *Estimate:* 2 days. *Needs:* A2; phase 4's A2 (fact kinds) and D1. *From Q:* the same question (the tolerances, and whether a person may be named).
- [ ] **C3. Running a check.** Migration 20: `records_check`, `records_finding`. A route for an org admin to start a check, and one to read the last check; the check runs in a bounded task with a time limit; the browser asks again until it is done; what backs each fact changes as [[fact-states-and-who-confirms-what]] decides. *Check:* a check over a walked company interview gives one finding per fact of a covered kind; a sample fact is never read; a second press while a check runs is refused with its own code; the events hold ids and counts only; a restart of the server during a check leaves it ended with one word, not half-written. *Estimate:* 2.5 days. *Needs:* C1, C2; phase 4's D1. *From Q:* **[[fact-states-and-who-confirms-what]]**.
- [ ] **C4. Questions to the person who gave the answer.** Each disagreement raises one Desk item for the person this plan names, or as Q changes it. Its three answers change the fact as "The records check" says, and change no setting. *Check:* this is check 5.2. A test walks a company interview answered by one person and handed to another, checks it against a faked source that disagrees on one fact, and finds the question in the list of the person who typed that answer and in nobody else's. Each of the three answers gives the fact history it should. A fact that a lead came from leaves the lead as it is and puts it on step 7's list. *Estimate:* 2 days. *Needs:* C3, B2; phase 4's B1 (who typed each answer), D2 and G1. *From Q:* the same question, and [[who-may-be-handed-an-interview]].
- [ ] **C5. The records check in the app.** The checklist's section "What the interviews said, checked against the records" with its table, "Check against the records", the check's progress and its end; the question's card on the Desk (B3) shows what was said, what the records show, when they were read, and the source. *Check:* as B3's; the table reads as a table to a screen reader and as a list at 390 wide. *Estimate:* 2 days. *Needs:* the contract; C3 and C4 to run against a real server. *From Q:* P0.6 (the words).

### D. The setup checklist and the first process, step 5.1 (about 9 days)

- [ ] **D1. The checklist on the server.** One route for an org admin that computes each item of the list Q accepts, from the database: the headline, what waits on others, the second org admin, mail, done steps, the sample unit, and the links to phase 4's pages. *Check:* one test per item for its states; the route leaves out an item whose part is not built; it counts no sample row; a lead is refused. *Estimate:* 1.5 days. *Needs:* A2; phase 4's B2, B4 and E3. *From Q:* **[[setup-checklist-and-its-first-list-of-items]]**.
- [ ] **D2. The suggested first process.** The rules of "The suggested first process", in code and a file; the reasons each with a fact's id; "Next after it". *Check:* this is check 5.1. Every reason of every suggestion in the tests names a confirmed fact that exists, and the route of phase 4's C3 opens it. A unit without confirmed limits, the sample unit and work that is left out are never suggested. With no `work` fact, there is no suggestion and the checklist names what is missing. A change of one fact changes the ranking as the rules say. *Estimate:* 2 days. *Needs:* D1; phase 4's C3, D1 and E3; C3 of this plan for "connected". *From Q:* **[[how-the-first-process-is-suggested]]**.
- [ ] **D3. A second org admin.** A route for an org admin to grant `org_admin` to a person who can sign in, with the granter, an inline confirmation in the app and an event in the role `org_admin`. Only if Q keeps the item. *Check:* the grant is refused for a person who cannot sign in, for a sample name, and for a person who already holds it; the new org admin passes phase 3's guard; the event names granter and grantee by id. *Estimate:* 1.5 days. *Needs:* phase 3's A4 and E5; phase 4's E1 (the pattern of a grant by a press). *From Q:* the same question as D1.
- [ ] **D4. The checklist in the app.** Screen S20 as Q accepts it: the headline, the suggestion with its reasons, "Waiting on others" with "Remind now", the second org admin, the mail line, the done steps folded away, the links to the answers' page and the reopening (or those pages taken in, as Q decides), and the sample unit's part from E4. *Check:* as B3's; each reason is a link that opens its fact's source; no button leads to a screen that is not built. *Estimate:* 3 days. *Needs:* the contract; D1 and D2 to run against a real server; phase 4's F3 and G2. *From Q:* the same question, and **[[order-of-phases-4-and-5]]** (where blanking and reopening sit).
- [ ] **D5. Where setup ends, and where the org admin lands.** The server's answer when setup is finished, or when the last built step is done, as Q decides; the app lands the org admin on the checklist then, and on later sign-ins. It replaces phase 4's page after step 9. *Check:* one test per row of the landing table; a newer app on an older server and an older app on a newer server each land on a page that is true, as [[how-a-server-says-setup-is-finished]] asks. *Estimate:* 1 day. *Needs:* A2, D4. *From Q:* the same two questions as A2.

### E. The sample unit, step 5.3 (about 7.5 days)

- [ ] **E1. The sample unit in the database.** Migration 21: `unit.sample`, set at the unit's making and refused as an update; `sample_seed`; one sample unit at a time. The schema test of "What a sample unit cannot do": every table that names a unit is on one of its two lists. *Check:* the rules refuse turning a sample unit real and a real one sample; the schema test fails on a table added in the test that names a unit and is on neither list; the rights' lines. *Estimate:* 2 days. *Needs:* A2; phase 4's E1. *From Q:* **[[sample-unit-data-isolation-and-model-use]]**.
- [ ] **E2. Seeding and removal.** The seed file and its schema; one function that seeds in one transaction; one that removes the unit and everything that hangs from it in one transaction; the routes for an org admin, and seeding at the claim if Q wants it by default; an event for each. *Check:* after a seed, every list route of phases 4 and 5 that lists real things holds no sample id; after a removal, a walk of the schema finds no row naming the unit and every real table unchanged (counts and a digest of each real table, before and after); the seed's sentences pass the wording rules; no sample name is a `person` row. *Estimate:* 2.5 days. *Needs:* E1; phase 4's B1 and D1 (to seed an interview and its facts). *From Q:* the same question, and the sample's subject (P0.7).
- [ ] **E3. What a sample unit cannot do.** `may_act` says no for a sample unit whatever its limits; `may_reach_connection` and `may_go_live` exist and say no; each later phase's plan is told to call them. With step 10 here: `data_connection_unit` refuses a sample unit by a rule of the database. *Check:* this is check 5.3 as P0.5 reads it: a seeded sample unit with confirmed sample limits gets no from all three functions, and with step 10 here the database refuses to allow it a data connection. *Estimate:* 1 day. *Needs:* E1; phase 4's E3. *From Q:* P0.5.
- [ ] **E4. The sample unit in the app.** The mark on every screen and item; "Open the sample unit" from the checklist and from the unit home of phase 4's H2; "Remove it" with its inline confirmation; its sample interview and Desk question shown on the pages phases 4 and 5 built. *Check:* as B3's; a screen reader says "Sample" with the unit's name and on each of its items; the mark passes contrast and is a word. *Estimate:* 2 days. *Needs:* the contract; E2; B3; phase 4's H2. *From Q:* the same question.

### F. The optional mail server, step 5.4 (about 7 days)

- [ ] **F1. Mail settings.** Migration 22: `mail_setting` and `mail_sent`. A route for an org admin to save the settings: the password goes to the vault first, the database keeps its name. *Check:* the password is in the vault and nowhere else; a locked vault answers phase 3's code; the event names who changed the settings and holds no address or password. *Estimate:* 1 day. *Needs:* A2; phase 3's A4, B1 and B4. *From Q:* **[[mail-server-transports-settings-and-what-is-sent]]**.
- [ ] **F2. Sending.** One module that sends a mail over SMTP with TLS through the route out, with a time limit, the password read from the vault for that mail only, and a log line that names the host and nothing else. A test mail to the org admin's own address. *Check:* against the mail sink of A1: a mail arrives with the right sender and recipient; a server that refuses the sign-in, one that offers no TLS, one that cannot be reached and one that answers late each give their own word and code; no password, address or body is in a log; by hand, once, against the account of P0.7, the result recorded in the work item with no address. *Estimate:* 2.5 days. *Needs:* F1, A1; phase 3's A2. *From Q:* the same question; **[[server-route-to-the-internet]]**.
- [ ] **F3. What is sent.** Invites by mail from phase 3's E2, beside the copied link; reminders from phase 4's B4 on "Remind now"; whatever else Q allows. The words of each mail in `app/wording.ts`, or a file the server reads, under the wording rules. *Check:* an invite's mail holds the link once and the token nowhere else; a reminder's mail holds no answer, no fact and no token; each mail is one row of `mail_sent` and one event; with no mail server, nothing is attempted and the copied link still works. *Estimate:* 1.5 days. *Needs:* F2; phase 3's E2; phase 4's B3 and B4. *From Q:* the same question; [[reminders-without-a-mail-server]]; [[how-an-invite-link-reaches-a-person]].
- [ ] **F4. The mail screen.** Where Q decides: next to phase 3's list of people, or as a command of the host tool. The fields, "What leaves your network", "Send a test mail" and its result. If Q agrees, `observatory status` names the outside calls the server makes, the mail server among them. *Check:* as B3's; the screen names the outside call before the settings are saved; every refusal of F2 has a sentence that names its fix; with the line in `status`, a golden test of its output with and without a mail server. *Estimate:* 2 days. *Needs:* the contract; F1 and F2 to run against a real server; phase 3's E5. *From Q:* the same question.

### S. Step 10, "First system", only if Q puts it in this phase (about 13.5 to 17.5 days)

Planned in outline only. The first kind of system decides most of it ([[first-kind-of-data-connection]]), and Q has not named one.

- [ ] **S1. Data connections in the database.** Migration 23: the parts of the spec's record "Data connection" that step 10 needs (kind, target, state, units allowed, items and hidden fields, access fixed at read only, row limit, the vault's reference, owner, last test), and `data_connection_unit` with its rule against a sample unit. *Check:* as B1's, and the schema test of E1 passes with the new table on its list of tables that refuse a sample unit. *Estimate:* 1.5 days. *Needs:* E1. *From Q:* **[[first-kind-of-data-connection]]**.
- [ ] **S2. The first kind of system, read only.** One adapter for the kind Q names, through phase 3's A2, with its credentials in the vault; it can read, and has no code that writes. *Check:* against a faked system in the tests: it reads the items the records check needs; it is refused anything but a read; no credential or row is in a log. *Estimate:* 4 to 8 days, by the kind. *Needs:* S1; phase 3's A2 and B1. *From Q:* the same question; an account at that kind of system (P0.7).
- [ ] **S3. F4's six steps on the server.** Kind; details and sign-in; a live test with step-by-step checks and a failure path with a fix and a note for IT; what agents may see, field by field, with sensitive fields hidden by default; units, rows per read and (fixed off) write approval; a trial read. Saved part way. *Check:* each of the six steps can fail and say why; a sample unit cannot be allowed; nothing is shared by default. *Estimate:* 3 days. *Needs:* S2. *From Q:* nothing new.
- [ ] **S4. Step 10 in the app.** "Systems named in the interviews" from confirmed `system` facts, and F4's six steps. *Check:* as B3's. *Estimate:* 4 days. *Needs:* the contract; S3. *From Q:* nothing new.
- [ ] **S5. The records check through the data connection.** The connection as a source of records for C1. *Check:* C4's test passes with a faked system behind the real adapter. *Estimate:* 1 day. *Needs:* S2, C1. *From Q:* nothing new.

### I. End to end, and the record (about 5.5 days)

- [ ] **I1. The browser test goes on through the checklist.** On the stack that `scripts/test-install.sh` installs, with phase 3's faked providers and phase 4's walked interviews: the org admin lands on the checklist; the suggestion's reasons open their facts; a records check against the faked source (or the directory's test provider) raises a question; the question is answered in the browser of the person who typed the answer; the sample unit is seeded, opened, refused a data connection where one exists, and removed; mail is set against the mail sink, a test mail and a reminder arrive, and setup is also run from the start with no mail server to its last built step; a restart of every container. The search for secrets gains the mail password, every mail's body, a typed reason, and a record of the faked source. *Check:* the test passes on the Mac and in the Linux container; the search proves for each kind of place that it can find a text there, and finds none of these where they must not be. *Estimate:* 3 days. *Needs:* every group. *From Q:* nothing.
- [ ] **I2. Accessibility by hand.** The checklist, the Desk at 390 and 1440 wide, the question's card, the sample unit's mark and removal, and the mail screen, with a keyboard alone and with VoiceOver in Safari, in both themes, with reduced motion; text spacing tried and recorded. *Check:* the work item lists each finding with its WCAG 2.2 criterion and what was fixed; what NSH cannot fix goes to [[what-to-report-to-nsh]]. *Estimate:* 1 day. *Needs:* every app step. *From Q:* P0.7 (who runs it).
- [ ] **I3. The record.** Work items for each step; the component pages; the install guide with mail (its outside call, where the password lives, how to test it) and the sample unit; the spec's differences as a proposal, among them "a Desk item may be a question with no run" and the answers of this phase's questions; `CLAUDE.md`, `README.md` and `PRODUCT.md` where a confirmed fact changed; the onboarding plan's phase 5. *Check:* as G2 of phase 2: every step has a work item that this plan links, and each statement of the guide names what it was checked against. *Estimate:* 1.5 days. *Needs:* every step. *From Q:* the review.

### Order

| Step | Days | Needs | Needs from Q |
| --- | --- | --- | --- |
| P0 | Q's time | — | Everything in it |
| A1 | 1 | — | Its result goes to Q |
| A2 | 1.5 | Phase 4's A2 | Step 10's place; how setup says it is finished; the plan accepted |
| B1 | 1.5 | A2 | The Desk's minimum |
| B2 | 2 | B1, phase 3's A4, E3, phase 4's B4 | The same |
| B3 | 2.5 | A2; B2, phase 4's H2 | The same; the unit home |
| C1 | 2.5 | A2, phase 3's A2, B1 (D5) | What the check compares against |
| C2 | 2 | A2, phase 4's A2, D1 | The same: tolerances; naming a person |
| C3 | 2.5 | C1, C2, phase 4's D1 | Fact states |
| C4 | 2 | C3, B2, phase 4's B1, D2, G1 | The same; who gave the answer |
| C5 | 2 | A2; C3, C4 | The words |
| D1 | 1.5 | A2, phase 4's B2, B4, E3 | The checklist's items |
| D2 | 2 | D1, C3, phase 4's C3, D1, E3 | How the first process is suggested |
| D3 | 1.5 | Phase 3's A4, E5, phase 4's E1 | The checklist's items |
| D4 | 3 | A2; D1, D2, phase 4's F3, G2 | The same; where blanking and reopening sit |
| D5 | 1 | A2, D4 | How setup says it is finished |
| E1 | 2 | A2, phase 4's E1 | The sample unit |
| E2 | 2.5 | E1, phase 4's B1, D1 | The same; its subject |
| E3 | 1 | E1, phase 4's E3 | The reading of check 5.3 |
| E4 | 2 | A2; E2, B3, phase 4's H2 | The sample unit |
| F1 | 1 | A2, phase 3's A4, B1, B4 | The mail server |
| F2 | 2.5 | F1, A1, phase 3's A2 | The same; the route out |
| F3 | 1.5 | F2, phase 3's E2, phase 4's B3, B4 | The same; reminders; invites |
| F4 | 2 | A2; F1, F2, phase 3's E5 | The same |
| S1 | 1.5 | E1 | Step 10 here; the first kind |
| S2 | 4 to 8 | S1, phase 3's A2, B1 | The same; an account at that kind |
| S3 | 3 | S2 | — |
| S4 | 4 | A2; S3 | — |
| S5 | 1 | S2, C1 | — |
| I1 | 3 | all | — |
| I2 | 1 | every app step | Who runs it |
| I3 | 1.5 | all | The review |

The groups add up as follows: A 2.5, B 6, C 11, D 9, E 7.5, F 7, I 5.5, which makes 48.5. S adds 13.5 to 17.5.

**What can run side by side, each in a git worktree of its own.**

- At once, before any answer: A1. It changes no code that ships.
- After phase 4's A2 and Q's answers to P0.2 and P0.3: A2, the contract, by one builder. It must be merged before any group starts.
- After A2, four groups at once: B (B1, then B2), E (E1, then E2 and E3), F (F1, then F2 and F3), and C1 with C2 by a fourth builder. D1 and D3 can start beside them. The app's steps B3, C5, D4, E4 and F4 can each start from the contract against a faked server, as phase 2's F4 did, beside their server steps. With step 10 here, S1 and S2 are a fifth lane after E1.
- They meet at three points, which the coordinator joins: C4 needs B2 (a Desk to raise questions on); D2 needs C3 (whether data is connected); E4 needs B3 (the sample question on the Desk).
- Last, one after the other: D5 (it changes where people land), then I1, I2 and I3.

**Where builders will meet, as in earlier phases.** `error.rs` and `error::ERRORS`, `lib.rs`, `api.rs`, `audit.rs`'s lists of actions and target kinds, `app/wording.ts`, `app/api/generated/`, the rules file, the seed file, `setup_step_known_step`, and the schema test's two lists. The contract of A2 gives each group its lines in each. Migrations are numbered in the contract.

## Verification

- **The gate:** `./scripts/lint.sh` passes on the Mac, and `./scripts/gate-in-linux.sh` in the `ubuntu:24.04` container, before each commit. The gate gains the faked source of records and the mail sink. It never calls a real mail server or a real system. CI stays as Q left it ([[ci-paused-on-github]]).
- **Dependencies:** an SMTP crate passes the licence check with no licence added but by Q. `cargo-deny --locked --workspace check advisories` is run by hand at every step that changes `Cargo.lock`, because CI is off.
- **Check 5.1:** D2's tests over every reason; I1 opens each reason's fact in a browser.
- **Check 5.2:** C4's test with a hand-off; I1 with a second browser.
- **Check 5.3:** E3's tests, E1's schema test and E2's isolation tests, as P0.5 reads the check; with step 10 here, S1's rule too.
- **Check 5.4:** I1 runs setup to its end, or to its last built step, with no mail server; D1's test finds no checklist item that waits on mail.
- **Each screen:** its tests headless and with `nsh test --target web`; screenshots at two widths and in two themes, measured; I2 by hand.
- **What phase 5 will still not prove:** a records check against a real company's records, unless step 10 is here or the directory is a source; a mail through each mail service companies use (F2 tries one by hand); going live, which no phase has built; x86-64 and a real server unless phase 2's B4 and B5 are done.

## Risks and open questions

### The questions, ranked by how many steps each blocks

| # | Question | Blocks | One line |
| --- | --- | --- | --- |
| 1 | [[order-of-phases-4-and-5]] (extended) | P0.2, A2, D4, D5, S1 to S5 | Where step 10 goes; where blanking and reopening sit; whether setup can finish in this phase |
| 2 | [[what-the-records-check-compares-against-in-the-first-release]] | C1, C2, C3, C4, C5, D2, I1 | Nothing yet, the directory, a first data connection, or a file; when a check runs; tolerances; whether a person may be named |
| 3 | [[mail-server-transports-settings-and-what-is-sent]] | A1's result, F1, F2, F3, F4, I1 | SMTP only, which TLS and sign-in, where it is set, what is sent, and whether reminders go by themselves |
| 4 | [[the-desk-for-setup-questions-and-its-place-in-the-app]] | B1, B2, B3, C4, C5, E4 | The smallest Desk, its place in the app, phase 4's list, and who gets an item when its person is gone |
| 5 | [[sample-unit-data-isolation-and-model-use]] | E1, E2, E3, E4, I1 | What it holds while no Desk of runs exists, seeded by default or on a press, its audit, and whether it may call a model |
| 6 | [[first-kind-of-data-connection]] | S1 to S5, and C1's real source | Only if step 10 is here or the check needs a connection: which kind of system comes first |
| 7 | [[setup-checklist-and-its-first-list-of-items]] | D1, D3, D4 | Which items, who reaches the checklist and how, and the second org admin |
| 8 | [[how-the-first-process-is-suggested]] | D2, D4 | Rules or a model, the order of the three factors, and what its buttons do |

Older questions that phase 5 touches: [[fact-states-and-who-confirms-what]] (C3, C4: "measured" and "in question"), [[how-a-server-says-setup-is-finished]] (A2, D5), [[directory-import-source-and-scope]] (C1), [[server-route-to-the-internet]] (C1, F2), [[reminders-without-a-mail-server]] (F3), [[how-an-invite-link-reaches-a-person]] (F3), [[unit-home-and-the-first-screens-beyond-setup]] (B3, E4), [[who-may-be-handed-an-interview]] (C4), [[confirmed-limits-and-their-first-list]] (D2: "with confirmed limits"), [[first-release-test-process]] (E2), [[removing-a-person-named-in-the-audit-log]] and [[when-old-audit-events-are-removed]] (E2), [[spec-q20-audit-records-system-logs-traces]] (C3: how long findings are kept), [[spec-q12-starts-run-first-release]] (mail sends only), [[licences-of-what-phase-3-adds]] (A1 follows its pattern), [[text-spacing-in-nsh]] (every screen).

### Risks

| Risk | Effect | Answer |
| --- | --- | --- |
| No source of records in a real install | The records check never runs outside the tests, and facts stay "said in interview" | Q decides the source (P0.3). The checklist says plainly "Not checked yet: no records are connected" and promises no date |
| The records check compares the wrong things | A right answer is put in question, and a person is asked for nothing | Fixed rules in a file anyone can read; tolerances that Q sets; the person's answer "My answer is right" keeps their fact |
| A check names a person's own acts | People feel counted, against the decided rule of watching | No rule names a person unless Q allows it ([[what-the-records-check-compares-against-in-the-first-release]]) |
| The minimal Desk becomes a second Desk | Two lists of what waits on a person, and a later redesign | One table and one page, which later phases grow; phase 4's list taken in if Q agrees |
| A question reaches a person who has left | It waits for ever | It goes to an org admin, as Q decides; an org admin can close any item |
| The sample unit is mistaken for real data | A company acts on sample numbers | The word "Sample" on every screen and item, and the sample counted in nothing real |
| The sample unit leaks into real lists | A sample person gets a role, or a sample fact is checked | Sample people are never `person` rows; every list route is tested after a seed; the schema test |
| A later phase forgets the sample unit | A sample unit reaches a data connection or goes live | The schema test fails until every table that names a unit decides |
| The sample unit is thin while no Desk of runs exists | People open it and find little | Its file grows with each phase; Q may move 5.3 later ([[sample-unit-data-isolation-and-model-use]]) |
| Mail leaks a link | Whoever reads the mail first can use the invite | The same as a copied link. Q's answer on [[how-an-invite-link-reaches-a-person]] (the person types their work email too) holds for mail as for a copy |
| Mail reaches nobody, and says it did | An org admin thinks a lead was reminded | The screen says "Sent to the mail server", never "delivered" |
| A hosted mail service refuses passwords | Mail cannot be set up with a user name and password | A1 and Q's answer; F2's proof by hand on the service Q names |
| A new outside call that the install's notice never named | The self-hosted promise is weakened | The mail screen names it before saving; `observatory status` and the install guide list it |
| Phase 5 depends on two phases that are not accepted | Its server work cannot start | A1 and the trial do not need them; P0.1 lists which steps must land first |
| The estimates | About 48.5 days, or 62 to 66 with step 10, on top of about 118 for phases 3 and 4 | Mail (F, 7 days, P2) and the sample unit (E, 7.5 days, P1) can move to a later phase without breaking a check but 5.3's and 5.4's |
| This plan was written from copies | The live spec or NSH may have moved | The spec's copy is revision 123 of 2026-11-28. Each step reads the live source before it builds |

### What this plan could not check

- Whether the live spec has changed since revision 123.
- Which SMTP crates exist at which versions, their licences and their advisories. None is in this machine's cargo registry. A1 checks them.
- Which authentication the large hosted mail services accept for SMTP today. Claude recalls, and did not check, that some are moving away from passwords towards OAuth 2.0.
- Whether a mail sink image's licence fits the rules. A1 checks it.
- How well any rule of comparison fits real records. No real records were read.
- Phases 3 and 4, which are not built: their routes, migrations, error codes and fact kinds may differ from what this plan assumes.
- Whether the prototype's unified app marks the sample unit anywhere but in the checklist's sentence. A search of the copy of `App.dc.html` found the sentence "It is marked Sample everywhere" and no mark on the unit's screens.
- No command of the gate, no Docker and no install was run for this plan. It changes no code.

## Outcome
