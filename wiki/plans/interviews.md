---
title: "Phase 4: interviews"
type: plan
project: observatory
status: draft
owner: Q
target-date:
created: 2026-12-02
updated: 2026-12-02
sources:
  - intent/first-release/intent.md
  - PRODUCT.md
  - docs/spec/functional-spec.md
  - docs/prototype/Interview.dc.html
  - docs/prototype/Checklist.dc.html
  - docs/prototype/Setup.dc.html
  - docs/proposals/onboarding/README.md
  - docs/proposals/onboarding/src/setup.js
  - docs/proposals/onboarding/src/interview.frag.html
  - docs/proposals/onboarding/src/setup.body.html
  - docs/proposals/onboarding/src/checklist.body.html
  - crates/observatory-server/src/setup/state.rs
  - crates/observatory-server/src/audit.rs
  - crates/observatory-server/src/session.rs
  - crates/observatory-server/src/http.rs
  - crates/observatory-server/migrations/0001_install_and_claim.sql
  - crates/observatory-server/migrations/0002_audit_log.sql
  - app/api/setupState.ts
  - app/wording.ts
  - app/wording.test.ts
  - https://nsh.dev/llms.txt
  - https://nsh.dev/elements/text-selection.md
related:
  - "[[onboarding-flow]]"
  - "[[keys-and-sign-in]]"
  - "[[install-and-claim]]"
  - "[[interview-question-sets-draft]]"
  - "[[intent-first-release]]"
  - "[[functional-spec]]"
  - "[[product-facts]]"
  - "[[setup-and-onboarding-decisions]]"
  - "[[install-and-claim-decisions]]"
  - "[[phase-2-open-points]]"
  - "[[audit-log]]"
  - "[[audit-log-choices]]"
  - "[[observatory-server]]"
  - "[[database]]"
  - "[[app]]"
  - "[[browser-test-of-the-install]]"
  - "[[which-model-reads-answers-into-facts-and-what-it-is-sent]]"
  - "[[what-a-document-is-in-an-interview]]"
  - "[[blanking-a-passage-and-the-copies-outside-the-database]]"
  - "[[how-long-answers-and-documents-are-kept-and-who-may-delete-them]]"
  - "[[reminders-without-a-mail-server]]"
  - "[[who-may-be-handed-an-interview]]"
  - "[[confirmed-limits-and-their-first-list]]"
  - "[[question-sets-fixed-or-editable]]"
  - "[[how-the-unit-interview-finds-its-unit]]"
  - "[[five-person-test-what-is-measured-and-what-changes-the-plan]]"
  - "[[order-of-phases-4-and-5]]"
  - "[[fact-states-and-who-confirms-what]]"
  - "[[unit-home-and-the-first-screens-beyond-setup]]"
  - "[[model-provider-keys-the-live-test-and-what-leaves-the-server]]"
  - "[[server-route-to-the-internet]]"
  - "[[directory-import-source-and-scope]]"
  - "[[how-an-invite-link-reaches-a-person]]"
  - "[[single-sign-on-people-accounts-roles-and-sessions]]"
  - "[[spec-q07-roles-fixed-set-organisation-define]]"
  - "[[spec-q03-ai-models-selfhosted-install-use]]"
  - "[[spec-q08-decides-fields-sensitive-role]]"
  - "[[spec-q20-audit-records-system-logs-traces]]"
  - "[[when-old-audit-events-are-removed]]"
  - "[[removing-a-person-named-in-the-audit-log]]"
  - "[[a-person-acting-in-no-role]]"
  - "[[invisible-characters-in-names-and-emails]]"
  - "[[how-a-server-says-setup-is-finished]]"
  - "[[request-limit-at-the-front]]"
  - "[[text-spacing-in-nsh]]"
  - "[[what-to-report-to-nsh]]"
  - "[[app-tests-in-a-real-browser]]"
  - "[[firefox-in-the-first-release]]"
  - "[[first-release-test-process]]"
  - "[[licences-of-what-phase-3-adds]]"
  - "[[spec-changes-after-phase-2]]"
  - "[[ci-paused-on-github]]"
  - "[[checklist-records-and-sample-unit]]"
  - "[[the-desk-for-setup-questions-and-its-place-in-the-app]]"
  - "[[setup-checklist-and-its-first-list-of-items]]"
  - "[[mail-server-transports-settings-and-what-is-sent]]"
tags:
  - onboarding
  - first-release
  - interviews
  - phase-4
---

## Context

This is the detailed plan for phase 4 of the [[onboarding-flow|onboarding plan]]: its steps 4.1 to 4.7. It is a **draft**. No person has accepted it, and nothing in it is built. Claude wrote it on 2026-12-02, while Q was away, from the wiki, the spec's copy, the prototype's copy and the code as they stood on the branch `plan-interviews`. It changes no code.

**Read this first, Q.** This plan does not choose where a choice is yours. It raises thirteen new question pages and leans on eight older ones. Step P0 below lists, in order, what you must do or bring before anything is built. One item in P0 is work only you can arrange: the test of the question sets with five people from outside the project, which the onboarding plan asks for before step 4.2 is built. A first draft of the question sets for that test is in [[interview-question-sets-draft]]. Claude wrote it; nobody has accepted it. The section "Risks and open questions" ranks the questions by how many steps each blocks.

- **Intent:** [intent/first-release/intent.md](../../intent/first-release/intent.md), accepted by Q on 2026-11-28. See [[intent-first-release]]. The table "How this honours the intent's constraints" below takes each constraint with its reason.
- **Spec:** the section "Setup and onboarding" in [docs/spec/functional-spec.md](../../docs/spec/functional-spec.md) (the copy of revision 123, exported on 2026-11-28): steps 6 to 9 of the flow; decisions O1, O2, O5 to O8, O15 and O17; the rules on facts, sources, limits and reminders; the answers O-Q3, O-Q4 and O-Q5; features J6 to J11 and J14; the records Interview, Interview answer, Fact and Limit proposal; the service "Interviews"; screens S19 and S20. The spec marks all of these Decided, except the line "a unit lead can answer an interview on a phone", which it marks Inferred. See [[functional-spec]]. Whether the live spec has changed since revision 123 was not checked.
- **Design:** screen 19 (`docs/prototype/Interview.dc.html`), steps 6 to 9 of screen 18 (`Setup.dc.html`) and screen 20 (`Checklist.dc.html`). Their sources are in `docs/proposals/onboarding/src/`. Every name, answer, amount and number there is sample data.
- **Decisions it rests on:** [[setup-and-onboarding-decisions]] (decisions 2, 5, 6, 7, 15 and 18; O-Q3, O-Q4, O-Q5; "Interview answers"; the smaller points on reminders, email and a fact found only in a document).
- **Phases before it:** phase 2, [[install-and-claim]], is built except for its steps B4 and B5. Phase 3, [[keys-and-sign-in]], is a draft that Q has not accepted, and nothing of it is built. This plan names each phase 3 step it needs by its letter.

The reading for this plan found ten facts that shape it:

1. **Phase 4 is the first time a company's own words leave its server.** Phase 3 tests a model key with a fixed sentence and sends nothing of the company ([[model-provider-keys-the-live-test-and-what-leaves-the-server]]). Phase 4 sends answers, and maybe documents, to the model provider. Which model, and what exactly goes, is the sharpest question of the phase ([[which-model-reads-answers-into-facts-and-what-it-is-sent]]).
2. **The spec's states of a fact mix two things.** "Said in interview, confirmed, measured, in question, replaced" holds both "has a person confirmed it" and "what backs it". The prototype shows a third state the list lacks: a fact that Observatory read and nobody has confirmed yet. The data model needs the two apart ([[fact-states-and-who-confirms-what]]).
3. **An audit event holds no free text, and is kept for good.** `audit_event_details_have_their_form` in `migrations/0002_audit_log.sql` takes only yes or no, whole numbers, ids and one-word names. So the event of a blanking holds ids and numbers, never the passage; the event of an attached document holds no file name, because a file name is free text. And no role can remove an event ([[when-old-audit-events-are-removed]]).
4. **The Desk, Unit home, Admin and the top navigation do not exist in `app/`.** The app has setup's screens and the sign-in. The spec sends a hand-off as "a sign-in link and an item on their Desk", reminders as "links and Desk items", and a lead to "their unit's home". Phase 4 must build a small part of two of these screens, or say plainly where else a person sees what waits on them ([[unit-home-and-the-first-screens-beyond-setup]], [[reminders-without-a-mail-server]]).
5. **NSH documents no file picker, and no way to place a text selection from the keyboard.** The pages at nsh.dev, read on 2026-12-02, document a multi-line input, and a selection that the app can read through `onSelectionChange`, started with a pointer. They document no way for a person to choose a file. Attaching a document (J7) and blanking a passage by selecting it (J14) both depend on what NSH can do. The pages name no version; the app pins 0.7.2. Step A1 tries both.
6. **Nothing acts in phase 4.** The check of step 4.4 says "A unit with no confirmed limits cannot act". No playbook, run or agent exists yet. As phase 3 did for its locked vault, this plan proves what can be proven now: one function decides whether a unit may act, it says no until limits are confirmed, and the screens say so. Q confirms this reading in P0.
7. **The onboarding plan's phases do not hold all of steps 6 to 10, and split two screens.** Reopening (4.6) and blanking (4.5) are phase 4's, but the prototype shows both on the setup checklist, screen 20, which is phase 5's step 5.1. And step 10 of setup, "First system", one data connection through the six steps of flow F4, is in no phase of the onboarding plan ([[order-of-phases-4-and-5]]).
8. **The database knows one role.** `person_role` in `migrations/0002_audit_log.sql` holds `org_admin`. A unit lead is a role the spec names and the database does not. Phase 4 grants it, so [[spec-q07-roles-fixed-set-organisation-define]] stops being a question that blocks nothing.
9. **People come from somewhere before the unit interviews go out.** Step 7 drafts units and leads "from the interview and the directory". Directory import is phase 3's step D5, which is not planned until Q answers [[directory-import-source-and-scope]]. Without it, people come from the company interview's names and are added by hand.
10. **The measurement before step 4.2 needs something that reads answers before 4.2 exists.** "Count the facts each person had to change" needs proposed facts to change. This plan proposes a throwaway test kit outside the product (step M1), and Q chooses what reads the answers in it ([[five-person-test-what-is-measured-and-what-changes-the-plan]]).

## Goal

After step 5 of setup, the org admin, or a person they choose, answers the company interview in the browser. Observatory asks one plain question at a time, offers up to four answers and a field for the person's own words, reads each answer, and shows what it understood. A person confirms, changes or leaves out each fact. From confirmed facts and the people Observatory knows, the org admin confirms the units and their leads and sends each lead their unit interview. Each lead answers it and proposes limits; the org admin confirms them. Every fact opens the answer or document it came from. An org admin can blank a passage of an answer, and can reopen an interview later. A lead's unit home says what setup still needs for the unit.

The phase is done when the seven checks of the onboarding plan pass:

| Check | From the onboarding plan | How this plan reads it |
| --- | --- | --- |
| 4.1 | A hand-off keeps the facts already confirmed | As written. Also: facts read and not yet confirmed when the hand-off happens stay as drafts for the new person, who confirms or leaves them out |
| 4.2 | Every fact opens the answer or document it came from | As written, for every fact of every state. A fact whose passage was blanked opens the answer with the blanked passage marked |
| 4.3 | Nothing becomes a setting without a person's confirmation | As written. A setting is a unit, a lead, a person's place in a unit, a role grant or a limit. A database rule holds that each is made by a person's act and names the confirmed fact it comes from, where it comes from one |
| 4.4 | A unit with no confirmed limits cannot act | Read as fact 6 above: one function, `may_act`, says no for such a unit, and every later phase that acts must call it. Nothing acts yet. Q confirms this reading in P0 |
| 4.5 | The blanked text cannot be read back by any role | As written for every route, every role of the app and the application's database role. Copies the server does not hold (a model provider's, a backup's) are Q's ([[blanking-a-passage-and-the-copies-outside-the-database]]) |
| 4.6 | A reopened interview changes no setting until a person confirms | As written. A limit still needs the org admin |
| 4.7 | A lead whose unit has no confirmed limits sees that as the next thing waiting | As written, on the small unit home of step H2 |

### Not in this phase

- The setup checklist (S20), the suggested first process, the records check, the sample unit and the mail server: phase 5's steps 5.1 to 5.4. Unless Q moves them ([[order-of-phases-4-and-5]]), this phase builds the answers' list (for blanking) and the reopening on a page of their own, which the checklist later links to.
- Step 10 of setup, "First system", and flow F4. In no phase of the onboarding plan ([[order-of-phases-4-and-5]]).
- The Desk (S5), Admin (S7), the top navigation and the unit switcher. Phase 4 builds a small unit home and a short "waiting on you" list only, if Q agrees ([[unit-home-and-the-first-screens-beyond-setup]]).
- Business language (S16). The company interview gathers words as facts; nothing reads them yet.
- Voice answers (decision 7) and translated screens (decision 18).
- Any playbook, run or agent. So nothing can act, and limits are checked by a function that nothing calls yet but its tests.
- A local AI model built into the install. An OpenAI-compatible model server on the company's own network already works through phase 3's adapter (O-Q2); whether the first release recommends one is part of [[which-model-reads-answers-into-facts-and-what-it-is-sent]].

## What phases 2 and 3 leave for this phase

Each line is a note, a known issue, a proposed step or an open question from phase 2 or phase 3 that phase 4 must deal with.

| What they left | Page | Where this plan deals with it |
| --- | --- | --- |
| An audit event holds no free text: only flags, whole numbers, ids and one-word names | [[audit-log]], [[audit-log-choices]] | A2's list of events. A blanking records ids and two numbers; an attached document records ids and a size, never its name; a fact's event records its kind as a word and its id, never its value |
| No role can remove an audit event, and audit records are kept 7 years by the spec's default | [[when-old-audit-events-are-removed]], [[spec-q20-audit-records-system-logs-traces]] | F2. O-Q5 ties answers to that time ([[how-long-answers-and-documents-are-kept-and-who-may-delete-them]]) |
| A person named in an audit event can never be deleted | [[removing-a-person-named-in-the-audit-log]] | E1. A person drafted from an interview is made only when the org admin confirms them, so a wrong name in an answer makes no person |
| A person may act in no role in an audit event | [[a-person-acting-in-no-role]] | A2 names the role of every new event. A person handed an interview acts in no role: the hand-off gives a task, not a role ([[who-may-be-handed-an-interview]]) |
| Names and emails take invisible characters, and nothing is normalised | [[invisible-characters-in-names-and-emails]] | E1: a name read from an answer becomes a person's name only through the same rules as one typed at step 2 |
| The database knows two steps of setup; phase 3 adds three | `src/setup/state.rs`, `app/api/setupState.ts`, [[keys-and-sign-in]] step A3 | A2: one migration adds `company_interview`, `units_and_people`, `unit_interview` and `limits`. Step 10, `first_system`, is not in this phase, so `next_step` is `null` after step 9 ([[how-a-server-says-setup-is-finished]]) |
| The server logs the path of a request only, never a query string, a header or a body | `CLAUDE.md`, [[observatory-server]] | Every route of this phase. An answer, a document and a model's request and answer are never logged. Phase 3's A2 logs the host of an outgoing call only |
| A route that takes a body sets its own body limit | `CLAUDE.md`, `src/http.rs` | A2: an answer's route takes a few kilobytes; the document's route alone takes megabytes, by Q's answer to [[what-a-document-is-in-an-interview]] |
| The https front limits no client's requests | [[request-limit-at-the-front]] | A2 and C1: each reading costs the company money at its provider, so the contract caps readings per answer and per interview, whatever the front does |
| The page after step 5 says that the interviews come with a later version | [[keys-and-sign-in]], step D6 | B5 replaces that page with step 6 |
| Phase 3's provider layer has "test a key, and later send a request"; the record has no model name | [[keys-and-sign-in]] step C1, [[model-provider-keys-the-live-test-and-what-leaves-the-server]] (point 2) | C1 adds "read an answer" to the trait; the model it names is Q's |
| "Nothing is sent until the first interview starts" in step 4's list of what leaves the network | [[model-provider-keys-the-live-test-and-what-leaves-the-server]] (point 3) | C1 makes the sentence true from the first interview, and B5 says on the interview's own screen what is sent |
| Directory import is not planned until Q answers | [[directory-import-source-and-scope]], [[keys-and-sign-in]] step D5 | E1 works with or without it: names from the interview, the directory if there is one, and people added by hand |
| Invites and end dates (phase 3, group E) | [[how-an-invite-link-reaches-a-person]], [[keys-and-sign-in]] steps E1 to E3 | B3 (handing an interview to a person without an account) and E4 (people outside the directory get a local account with an end date) |
| The list of people with the mark stands in for Admin | [[keys-and-sign-in]] step E5 | E4 builds step 7 next to that list, and adds the unit and the lead to each person |
| A person from single sign-on: how they map, and their roles | [[single-sign-on-people-accounts-roles-and-sessions]] | E1: a lead's role is granted by the org admin's confirmation at step 7, never by an import |
| One role in the database | [[spec-q07-roles-fixed-set-organisation-define]] | E1 adds `unit_lead`, in the three statements that `0002_audit_log.sql` gives, if Q keeps the spec's default |
| A guard for the org admin's routes | [[keys-and-sign-in]] step A4 | A2 adds two more guards: "the person this interview is assigned to" and "the lead of this unit" |
| A locked vault refuses every route that needs a secret | [[keys-and-sign-in]] step B4 | C1: a reading needs the model's key, so it answers phase 3's code while the vault is locked, and the answer stays saved |
| WCAG 2.2's text spacing is not met, and the app cannot fix it | [[text-spacing-in-nsh]] | The interview is the longest text a person reads in setup. Each screen step records the gap as phase 2 did; I2 tries it by hand |
| NSH cannot tie a label to an input, nor give one a name, an id or "required" | `CLAUDE.md` ("Forms"), [[what-to-report-to-nsh]] | B5 and D3: the own-words field and the fact's edit field meet it. A1 adds the file picker and keyboard selection to the list if they are missing |
| Two real faults reached `main` unseen by the headless tests | [[app-tests-in-a-real-browser]] | Every app step runs its tests with `nsh test --target web` too |
| Firefox was never tried | [[firefox-in-the-first-release]] | I1 and I2 test Chromium, and Safari by hand, unless Q's answer adds Firefox |
| The spec does not describe what phase 2 built | [[spec-changes-after-phase-2]] | I3 adds phase 4's differences to the same kind of proposal |
| No process is named for the first release's own test | [[first-release-test-process]] | Not this phase's. The question sets must not assume one: the prototype's vendor invoices are sample data |

## Approach

### What changes for the company

After step 5, setup goes on in the browser:

| Step | The person | The server |
| --- | --- | --- |
| 6 Company interview | The org admin answers, or hands it to someone. One question at a time: pick one of up to four answers or type their own, in any language, and attach a document where the question allows. After each answer, "What I understood" lists the facts; the person confirms, changes or leaves out each one | Keeps each answer in full. Sends the answer, and the text of an attached document, to the model provider, with the question and a fixed instruction. Checks what comes back against the list of fact kinds, and keeps the facts as drafts. Asks a follow-up when the set says so and a fact is missing |
| 7 Units and people | The org admin checks each unit drafted from the interview and the directory, picks its lead, adds people from outside the directory, and sends the unit interviews | Makes each unit, grants each lead their role, and makes each unit's interview, only at the org admin's press. Each is an audit event |
| 8 Unit interview | Each lead answers the same kind of interview about their unit, and ends with the limits they propose. Then they see their unit's home: what setup still needs, each item done or waiting | As in step 6. The proposed limits become a limit proposal. `may_act` says no for the unit |
| 9 Limits | The org admin confirms or changes each limit a lead proposed | Records the confirmed limits with who and when. `may_act` now says yes, though nothing acts yet |

At any time later, an org admin can blank a passage of an answer and reopen an interview.

### Parts in this repository

| Part | What phase 4 adds |
| --- | --- |
| `crates/observatory-server` | Modules `interview` (sets, asking, answers, hand-off, reminders), `reading` (the model's reading into facts, and documents), `fact`, `unit` (units, members, leads, limits, `may_act`). Migrations from 13 on (phase 3 takes 7 to 12). About 20 routes. The question sets as a file the server reads at start |
| `app/` | Step 6 and step 8 (screen S19), step 7, step 9, the answers' page with blanking, the reopening, a small unit home, and the "waiting on you" list |
| `scripts/` | The faked model provider of phase 3 learns to read: it answers a fixed set of facts for each test answer. The browser test goes on through steps 6 to 9 |
| A test kit outside the product | Step M1: the question sets, a script that sends a typed answer to the model Q chooses and prints the facts, and a sheet to count changes. Kept on Q's machine; never in the repository with an answer in it |

### The data model

The spec's records, as this plan proposes to store them. Names are the spec's where it has one. Q decides the points marked with a question page.

| Table | Holds | Rules |
| --- | --- | --- |
| `interview` | Kind (`company` or `unit`), the unit for a unit interview, the version of the question set it was asked from, its state (`not_started`, `in_progress`, `done`), who asked for it, when | One company interview at a time. A unit interview names a unit that exists ([[how-the-unit-interview-finds-its-unit]]) |
| `interview_assignment` | Who answers it now, who handed it to them, when; when it was taken back; when the new person started | The history of hand-offs. Never changed but to close a row. "Who answers now" is the one open row |
| `interview_turn` | Each question asked: its key in the set, whether it is a follow-up and of which turn, when | A follow-up names its turn. The order is the order asked |
| `interview_answer` | One answer: its turn, the offered answer picked (by its key) or the person's own words, who, when, and the documents attached | Kept in full. Its text changes only by a blanking, through one function |
| `answer_blanking` | A passage blanked: the answer or the document, where the passage starts and how long it is, who, when | The passage's characters in the answer are replaced in the same transaction. The row holds no text of the passage |
| `document` | One attached document: the answer, its kind, its size, its digest, where its bytes are, the text read out of it, its pages | [[what-a-document-is-in-an-interview]] decides formats, size and place. Its name is shown to people and never written to a log or an event |
| `reading` | One reading by the model: the answer, the provider and the model, when, how it ended (one word of a fixed list), how many tokens went in and out as the provider counted them | Makes "which model read this" answerable for every fact. It holds no text of the request or of the answer ([[which-model-reads-answers-into-facts-and-what-it-is-sent]]) |
| `fact` | Kind (one of a fixed list), what it is about (a unit, a person, or the company), its value (a short text, and a structured value for the kinds that need one: an amount and a currency, a number of hours, a person), its source, what backs it, whether a person confirmed it, who and when, and the fact that replaced it | A fact is never changed but for its state. A change by a person makes a new fact that replaces the old one, and the old one stays, as O-Q4 asks ([[fact-states-and-who-confirms-what]]) |
| `unit`, `unit_member` | A unit's name and what it does; a person's place in a unit | Made only by the org admin's confirmation at step 7, each naming the confirmed fact it came from, or none when the org admin added it by hand |
| `role_grant` (exists) | Gains `unit_lead` for a unit | Phase 2's table; the domain `person_role` gains a role ([[spec-q07-roles-fixed-set-organisation-define]]) |
| `limit_proposal` | The limits a lead proposed for a unit, each with the fact it came from | Spec record "Limit proposal" |
| `unit_limits` | The confirmed limits of a unit: what [[confirmed-limits-and-their-first-list]] names | Made only by an org admin. A change makes a new row; the old one stays. `may_act(unit)` is true only when the unit has a row |

**A fact's source.** Each fact names exactly one source: a passage of an answer (the answer's id, where the passage starts and its length), a passage of a document (the document, the page, where and how long), a person (an org admin who typed it at step 7 or 9), or the directory (phase 3's import). The source is the link that check 4.2 opens. The model is asked to give, for each fact, the words of the answer it read it from; the server finds those words in the answer and keeps their place, and refuses a fact whose words it cannot find. A fact that a person changed keeps the source of the fact it replaced, and is marked "Corrected by" that person, as the prototype shows.

**Blanking.** An org admin chooses a passage. In one transaction the server replaces each of its characters in the stored answer with one fixed character, records `answer_blanking`, and records an audit event `answer.passage_blanked` with the ids of the answer and the blanking and two numbers, where it starts and how long it is. The facts drawn from it stay, and still open the answer, which shows "Blanked out by … on …" in the passage's place. No route, no role and no database role of the application can read the passage back. What happens to the copies the server does not hold, and to old row versions and backups, is Q's ([[blanking-a-passage-and-the-copies-outside-the-database]]). Why blanking matters is plain in the prototype's own example: a lead wrote that a colleague was on medical leave.

**How long it is kept.** O-Q5: "as long as audit records: 7 years unless the org admin changes it". No route removes an answer, a document or a fact in this phase. What "as long as audit records" means while no audit record can be removed, and who may delete an answer before then, are Q's ([[how-long-answers-and-documents-are-kept-and-who-may-delete-them]]).

### Reading answers and documents into facts

In plain engineering terms, "reading" is this:

1. The person's answer is saved first, in its own transaction, so that nothing is lost if the model is slow or the browser closes.
2. The server builds one request to the model provider: a fixed instruction written in the repository, the question as the person saw it, the person's answer, the text of any document attached to it, and the list of fact kinds the question may yield, each with the shape of its value. It asks for the facts in a fixed JSON shape, each with the words of the answer it came from.
3. Phase 3's provider layer sends it, with the key read from the vault for this call only.
4. The server checks what comes back: each fact is of a kind the question allows, its value has its shape and its limits, and its words are found in the answer or the document. A fact that fails a check is dropped, and the person is told that something could not be read. Nothing the model says is run, followed or shown as a sentence of the product.
5. The facts are stored as drafts. The reading is stored with its model and its counts, and no text.
6. The browser asks again until the reading is done, so a closed browser comes back to "What I understood".

**What goes to the model provider, and what never leaves the server.** Sent: the question, the answer, the text of a document attached to that answer, and the fact kinds. Never sent: keys and passwords, any other answer, the names of people who are not in the answer, the audit log, and anything from a system. Each request carries one answer, so a provider sees no more of the company than the answers themselves. A blanked passage is never sent again, but a passage blanked after its reading has already been sent once. Which model, whether a local model is the default for this step, whether documents go to the model at all, and what the screen says, are Q's ([[which-model-reads-answers-into-facts-and-what-it-is-sent]]).

**What a person sees and corrects.** "What I understood" lists each draft fact in plain words, with its kind. A fact found only in a document carries "Not in your answer. Found in the attached document. Keep it?", and must be kept or left out on its own. Each fact has "Change" and "Leave out". "That is right" confirms the rest. The panel says what the facts become and that each stays marked as said in the interview until the records confirm it. Nothing becomes a setting at this moment: facts become settings only at steps 7 and 9, by the org admin's own press. How much checking the panel needs (one list and one button, or a press per fact, or the answer's words shown beside each fact) is what the five-person test decides (step M3).

**The answers and documents are data, never instructions.** An answer or a document can hold text written to steer the model. The model's output is a list of facts of fixed kinds, checked by the server; it calls no tool and reaches nothing; and every fact waits for a person. So the worst a steered reading can do is propose wrong facts, which a person sees before anything changes.

### Hand-off and reminders without a mail server

The spec: "They get a sign-in link and an item on their Desk. What you have confirmed so far stays." And: "A lead who has not answered gets a reminder after 3 working days. The org admin can remind at once or answer instead." And: "Email is optional. Without it, invites and reminders are links and Desk items." Phase 5 brings the optional mail server (5.4).

Until then a reminder reaches a person only when they open Observatory, or when the org admin tells them by their own means. This plan proposes, for Q to change ([[reminders-without-a-mail-server]]):

- A hand-off gives the person an assignment, not a role. A person with an account sees the interview at the top of a short "waiting on you" list when they sign in. A person without one gets phase 3's invite link, which the org admin copies and sends; it opens on the interview once their passkey is made ([[who-may-be-handed-an-interview]]).
- "Waiting since" is computed when a page asks, not sent by a schedule: the server has no scheduler, and the audit log's rules say that the server acts only by a command (`audit_event_server_acts_by_command`). After 3 working days, the org admin's list shows the interview as waiting too long, with "Copy the link again" and "Remind now". "Remind now" records an audit event and puts a line on the person's own list; the org admin still sends the link.
- "Working days" need the company's days and time zone. The company interview asks for them ([[interview-question-sets-draft]]); until it does, Monday to Friday in UTC.

### Units, leads, people and limits

Step 7 shows a draft list: each unit from a confirmed fact of the company interview, each with the people the directory or the interview names, and a proposed lead. The org admin confirms each unit and picks its lead. Only then does the server make the unit, grant `unit_lead`, and make the unit interview assigned to the lead. A person the interview names who has no account is not made until the org admin confirms them; a person outside the directory gets a local account with an end date through phase 3's invite (E1, E2). How the unit interview finds its unit, and what happens when the lead says the unit is really two, are in [[how-the-unit-interview-finds-its-unit]]. Who may confirm which kind of fact (a lead confirms facts of their unit's work; only the org admin confirms anything that makes a unit, a person, a role grant or a limit) is in [[fact-states-and-who-confirms-what]].

The unit interview ends with the limits the lead proposes, in their own words. The reading turns them into a limit proposal. Step 9 shows each limit with "Proposed by …" or "Observatory's default", and the org admin confirms or changes it. What the confirmed limits are, their first list, their currency and the defaults, are Q's ([[confirmed-limits-and-their-first-list]]). No default amount is invented by this plan: the prototype's amounts are sample data.

### Reopening an interview

O-Q4: "A new fact replaces an old one only when a person confirms it. The old one stays in history." An org admin, or the person who answered, reopens an interview. Observatory asks "What has changed since this interview?", reads the answer as any other, and shows each new fact beside the fact it would replace ("Was: …"), and new facts as new. "That is right" confirms; "Change nothing" leaves all as it was. A fact that a setting came from is replaced, and the setting does not change: a new unit, a new lead or a new limit still goes through step 7's or step 9's press by the org admin.

### Unit home's "what setup still needs"

O-Q3: "their unit's home, showing what setup still needs for the unit and a link to the sample unit". The prototype's four rows: the interview, the limits, a connected system, the first process, each done or waiting, with who it waits on. Phase 4 can fill the first two truly. "A connected system" and "the first process" need phase 5 and later; the rows say "waiting" with who it waits on, and promise no date. The link to the sample unit shows only once phase 5 builds it. Whether this home is a page of its own now, and what else is on it, is in [[unit-home-and-the-first-screens-beyond-setup]].

### Plain words and accessibility on every screen

- Every sentence is in `app/wording.ts` under its tests. The prototype's words are the start: "What I understood", "That is right", "Change", "Leave out", "Not in your answer. Found in the attached document. Keep it?", "Pick an answer", "Or answer in your own words". A question of the set is a sentence a person reads, so the set's file is held to the same rules ([[question-sets-fixed-or-editable]]).
- "Fact" is a word people read in the prototype ("2 facts confirmed"). It is not among `PRODUCT.md`'s fixed terms; "interview" and "setup checklist" are. Q decides whether "fact" joins the list (P0.5).
- The thread is a list a screen reader can walk. When a reading ends, focus goes to "What I understood", as the prototype does; while it runs, a polite live region says "Observatory is reading your answer". Each "Change" and "Leave out" names its fact for a screen reader, as the prototype's `aria-label`s do.
- Blanking must work from the keyboard. NSH's selection starts with a pointer (fact 5), so free selection alone fails WCAG 2.2's success criterion 2.1.1. The plan proposes choosing a passage sentence by sentence, with free selection as a second way where NSH allows it ([[blanking-a-passage-and-the-copies-outside-the-database]]).
- Each screen is measured as F5 of phase 2 measured: no sideways scroll at 390 and 1440 wide, targets of 44 points, text size, contrast in both themes, focus to the error, reduced motion. A lead may answer on a phone, which the spec marks Inferred: the screens are tested at 390 wide either way.

### The fixed contract comes first

Phase 3 writes its contract in step A3. Phase 4 has its own, in step A2, before any group starts:

- every new route, with its request and answer types, its body limit and its guard (org admin, the person assigned, the lead of the unit);
- every new error code, with its status, and a sentence for each in `app/wording.ts` that names its fix;
- the number and the tables of each migration, from 13 on, after phase 3's last;
- every new audit action and target kind, with the role it acts in and the facts it holds, and none of them free text;
- **the list of fact kinds**, with the shape of each value. It is the joint between the question sets (A3), the reading (C), the confirming (D), the units and limits (E), and phase 5's checklist and records check, which will read the same facts;
- the caps on readings: how many readings one answer may have, and one interview.

A builder who needs to leave the contract says so to the coordinator, who changes it for everyone.

### How this honours the intent's constraints

| Constraint | Its reason, in the intent's words | In this phase |
| --- | --- | --- |
| Open source | No part of setup may depend on a person from Bespoke Agentics, and the repository must never hold a customer's data or secrets | The question sets, the instruction to the model and the fact kinds are in the repository, so any company can read what it is asked and what is done with it. The test kit's answers never enter the repository. The tests use invented answers. Any new crate for documents passes the licence rules or waits for Q (A1) |
| Self-serve onboarding | An open-source user has no vendor to call | The interviews are what configures units, people, approvals, systems, words and limits. Each failure, a failed reading among them, names its fix. The five-person test checks that people from outside can answer without help |
| Self-hosted | Data and agent activity must stay in the customer's network | The reason, not only the wording: the answers and documents are stored on the company's server only. What goes to a hosted model is one answer at a time, named on the screen before the first answer is sent. A model server inside the company's network keeps everything inside, and the plan asks Q whether setup should offer it first ([[which-model-reads-answers-into-facts-and-what-it-is-sent]]) |
| A person decides | Nothing changes a rule, a skill, a limit or an access grant without a person, and every change is logged | Every fact waits for a person. Units, leads, role grants and limits are made only by the org admin's press, each an audit event. A reopened interview changes no setting by itself. An import grants nothing |
| Prove it before it runs | A wrong rule on live work costs the business money and trust | Setup ends before any process exists. Facts stay marked as said in the interview until phase 5's records check. A unit cannot act until its limits are confirmed |
| Every run is explainable | A leader will not accept what they cannot explain | No run yet. Each setting opens the fact it came from, each fact the answer or document, and each reading says which model read it and when |
| Plain words | The primary user is not technical | One plain question at a time, with up to four answers to pick. Every sentence under `wording.test.ts`'s rules, the question sets too |
| Accessibility | WCAG 2.2 AA | As the section above: keyboard blanking, focus after reading, live regions, each screen measured, the text-spacing gap recorded, and a hand run with a screen reader (I2) |
| Technology | Rust back end, NSH front end, one design language | As phases 2 and 3 |
| Platforms | Desktop first; on a phone, the Desk and receipts | Setup in the browser. The interview screens are tested at 390 wide, since the spec infers that a lead may answer on a phone |
| No invented facts | No customers, benchmarks or prices exist | No default amount, no model and no price is named here. The prototype's company, people, amounts and hours are sample data, and the draft question sets use none of them |

## Steps

Estimates are for one developer and are not measured. Phase 2 was estimated at about 14 working days and built by agents in worktrees over five calendar days; take the days below as sizes, not dates. The total is about **60 days** of work as sized here; about 62 if the five-person test asks for a check of each fact on its own, and about 55 without documents (J7 is P1). Q's own time is in P0 and in the column "Needs from Q" under "Order".

Each step says what it needs from earlier steps, of phase 3 too by their letters in [[keys-and-sign-in]], and from Q. A question in bold blocks the step: do not build it on a guess.

### P0. Before building starts (Q)

Everything here is Q's, in this order. Nothing below P0 starts before its line is done, except where a line says so.

- [ ] **P0.1 Accept or change phase 3's plan, and let its groups that phase 4 needs land first.** Phase 4 needs phase 3's A2 (outgoing calls), A3 (the contract and the steps of setup), A4 (the org admin's guard), B1 and B4 (the vault and a locked vault), C1 and C2 (the provider layer and the record), D1 (people from single sign-on), D5 (directory import, if Q keeps it), E1 to E3 (invites and end dates) and E5 (the list of people). Steps A1, A3 and M1 of this plan can start before them. See "Order".
- [ ] **P0.2 Decide the order of phases 4 and 5, and where step 10 goes.** [[order-of-phases-4-and-5]]. It decides whether this phase builds the answers' page and the reopening on pages of their own or on the setup checklist, and whether reminders wait for the mail server.
- [ ] **P0.3 Read and change the draft question sets enough to test them.** [[interview-question-sets-draft]]. Q changes any question, offered answer or follow-up. Whether the sets are fixed in the product or editable is [[question-sets-fixed-or-editable]]; it can wait for P0.6, but the test needs a set.
- [ ] **P0.4 Run the five-person test before step 4.2 is built.** This is the onboarding plan's "Measure before building 4.2". In order:
  1. Q answers [[five-person-test-what-is-measured-and-what-changes-the-plan]]: what reads the answers in the test, what the five people answer about, and which number changes the plan.
  2. Claude builds the test kit (step M1).
  3. **Q brings five people from outside the project**: not Bespoke Agentics staff, and not people who have seen the prototype. Best, people who work in a company of 20 to 500 people, some who could set it up and some who lead a team. Q, or a person Q names, runs each session; Claude cannot.
  4. Each person answers the company set and one unit set, about 45 minutes, by the protocol in [[interview-question-sets-draft]]. What is recorded: each answer (typed into the kit and kept on Q's machine), the facts proposed, and for each fact whether the person kept it, changed it or left it out, plus each fact they had to add; the minutes per set; each question they did not understand. What is never recorded: a real company's name, a real person's name, an amount or anything the person calls confidential, and no sound or video.
  5. The count (step M2): for each person, the facts they had to change, leave out or add, against the facts proposed. **That number decides how much checking the confirm screen needs** (step M3), and whether the questions or the reading must change before step C1 is built.
- [ ] **P0.5 Answer the questions that block the most steps**, in the order of the table in "Risks and open questions": [[fact-states-and-who-confirms-what]], [[which-model-reads-answers-into-facts-and-what-it-is-sent]], [[how-the-unit-interview-finds-its-unit]], [[confirmed-limits-and-their-first-list]], [[who-may-be-handed-an-interview]], [[blanking-a-passage-and-the-copies-outside-the-database]], [[unit-home-and-the-first-screens-beyond-setup]], [[spec-q07-roles-fixed-set-organisation-define]]. Also: whether "fact" joins the fixed terms of `PRODUCT.md`.
- [ ] **P0.6 Answer the questions that block one group each.** They can wait until their group starts: [[what-a-document-is-in-an-interview]] (C2), [[reminders-without-a-mail-server]] (B4), [[how-long-answers-and-documents-are-kept-and-who-may-delete-them]] (F2), [[question-sets-fixed-or-editable]] (A3).
- [ ] **P0.7 Confirm three readings of this plan.** That check 4.4's "cannot act" is met, in this phase, by `may_act` and its tests, since nothing acts yet (fact 6). That check 4.5 covers what the server holds, and the copies it does not hold are as Q decides. That reminders reach a person, until a mail server exists, only when they open Observatory or when the org admin tells them.
- [ ] **P0.8 Arrange what only Q can bring.** The five people of P0.4. A key at the model provider Q chooses for the test and for C4, with a spending cap at the provider, since every reading costs money; or a model server Q runs, if the test uses a local model. Two or three sample documents that belong to no real company, for C2's tests and the test kit, or Q's word that Claude may write them. One person who uses a screen reader daily, for I2, or Q's word that a hand run with VoiceOver by Q is enough.
- [ ] **P0.9 Accept or change this plan.** Its status is `draft`. Only Q sets `approved`.

### A. Foundations (about 3.5 days)

- [ ] **A1. Trial of what NSH and the crates can do for this phase.** In a throwaway NSH app: whether a person can choose a file and the app can send its bytes (fact 5); a multi-line input that grows; reading a selection with `onSelectionChange` and whether any keyboard way places one; a live region that a screen reader reads. In a throwaway branch: the crates that would read text out of the document formats Q allows, through the licence check, the advisories check and `cargo-about`. *Check:* the results are on [[what-a-document-is-in-an-interview]] and [[blanking-a-passage-and-the-copies-outside-the-database]]; each gap is on [[what-to-report-to-nsh]]; each crate's licence, as `cargo-deny` reads it, is in a table on the document page. This step does not touch [[licences-of-what-phase-3-adds]]. *Estimate:* 1 day. *Needs:* nothing earlier. *From Q:* nothing to start; its result goes to Q.
- [ ] **A2. The contract, and setup's steps 6 to 9.** Write the contract of "The fixed contract comes first" as a page under `wiki/components/`. Migration 13 adds `company_interview`, `units_and_people`, `unit_interview` and `limits` to `setup_step_known_step`; `Step::ALL` and the app's routing follow. When the step `unit_interview` and the step `limits` count as done (the first unit's, or every unit's) is in the contract, as Q decides on [[how-the-unit-interview-finds-its-unit]]. *Check:* one test per row of the landing table, now with four more steps; the app's tests read the server's own rows; `every_trigger_and_rule_of_the_schema_fires_always` passes; the list of fact kinds is one file that the server's tests and the app's tests both read. *Estimate:* 1.5 days. *Needs:* phase 3's A3. *From Q:* **[[fact-states-and-who-confirms-what]]**, the plan accepted.
- [ ] **A3. The question sets as a file.** The company set and the unit set, as Q changed them after the test, in one versioned file in the repository that the server reads at start and the app's tests read, as `app/api/setup-code-reading.json` is shared today. Each question: its key, its words, its offered answers (at most four), its follow-ups and when each is asked, the fact kinds it may yield, and whether a document may answer it. *Check:* a test holds every question to `wording.test.ts`'s rules; no question offers more than four answers; every fact kind it names is in the contract's list; a change of a question's words changes the set's version. *Estimate:* 1 day. *Needs:* A2; M3. *From Q:* **[[question-sets-fixed-or-editable]]**, the sets accepted.

### M. The measurement before 4.2 (about 1.5 days, and Q's sessions)

- [ ] **M1. The test kit.** Outside the product: the draft sets as a file, a small script that shows one question at a time, takes a typed answer, sends it with the draft instruction to the model Q chose in P0.4, and prints the facts with their source words; a sheet where the moderator marks each fact kept, changed or left out, and each fact the person added. The kit keeps its answers in a folder on Q's machine outside the repository, and the script refuses to run inside the repository's folder. *Check:* a run with invented answers prints facts with their words; the folder of answers is outside the repository; no key is in the kit's files or its output. *Estimate:* 1 day. *Needs:* nothing earlier but P0.3 and P0.4's first answer. *From Q:* the model and its key or server (P0.8).
- [ ] **M2. The five sessions, and the count.** Q runs the sessions (P0.4). Claude counts from the sheets: for each person, facts proposed, kept, changed, left out and added, and the minutes per set. *Check:* the counts are on [[five-person-test-what-is-measured-and-what-changes-the-plan]] with no answer, no name and no amount of a real company. *Estimate:* 0.5 day of counting; the sessions are Q's time, about 5 × 45 minutes and the finding of five people. *Needs:* M1. *From Q:* the five people and the sessions.
- [ ] **M3. The decision the count makes.** Q decides, from the count and the rule Q set in P0.4: the depth of the confirm panel (D3), the questions to cut or reword (A3), and whether the instruction to the model must change before C1. *Check:* the decision is on the question page, with the number that made it; the onboarding plan's note "Measure before building 4.2" links it. *Estimate:* 0 days of building; Q's time. *Needs:* M2. *From Q:* the decision.

### B. The interview engine, step 4.1 (about 12 days)

- [ ] **B1. Interviews in the database.** Migration 14: `interview`, `interview_assignment`, `interview_turn`, `interview_answer`; their rights and their rules: an answer's text changes only through the blanking function; one open assignment for an interview; a follow-up names a turn of its interview. *Check:* a test writes and reads each; the list of rights has their lines; the rules refuse a second open assignment and a change of an answer's text by the application role outside the function. *Estimate:* 2 days. *Needs:* A2. *From Q:* [[fact-states-and-who-confirms-what]] (through the contract).
- [ ] **B2. Asking and answering on the server.** Routes to read an interview where it stands (the thread, the question now, its offered answers), to answer it (an offered answer's key or the person's own words), and to move on after the facts of a turn are confirmed. A follow-up is asked when the set says so and a fact it needs is still missing after the reading. Guards: the person the interview is assigned to; an org admin may read any. *Check:* tests walk a whole set with invented answers against the faked model provider; an answer of another person is refused; an empty answer is refused with a code whose sentence names the button; an answer outlives a closed browser; nothing of an answer is in the log or an audit event. *Estimate:* 2.5 days. *Needs:* B1, phase 3's A4. *From Q:* nothing new.
- [ ] **B3. Hand-off.** Routes for the person who answers now, or an org admin, to hand the interview to another person, and to take it back until that person starts. A person without an account gets an invite made by phase 3's E2, for this purpose. Confirmed facts stay; drafts stay as drafts for the new person. *Check:* this is check 4.1: after a hand-off, every fact confirmed before it is still confirmed, with who confirmed it, and the new person sees them; a person who was handed nothing is refused; the events name who handed it to whom, in no role. *Estimate:* 2 days. *Needs:* B2, phase 3's E1 and E2. *From Q:* **[[who-may-be-handed-an-interview]]**.
- [ ] **B4. Reminders and "waiting on you".** "Waiting since" computed when asked; the 3 working days by the company's days and time zone, or Monday to Friday in UTC until a fact gives them; "Remind now" for an org admin, an audit event and a line on the person's list; a route for a person's own list of interviews waiting on them. *Check:* tests with a clock the test sets: an interview is not late at 2 working days and is at 3, across a weekend; a reminder is one event and one line; the server writes nothing on a schedule. *Estimate:* 1.5 days. *Needs:* B2. *From Q:* **[[reminders-without-a-mail-server]]**.
- [ ] **B5. Steps 6 and 8 in the app: asking and answering.** Screen S19's thread, "Question 3 of 8", the offered answers, the own-words field, "Send", the reading's state, the hand-off panel ("Ask someone else to answer", "Take it back"), and what is sent to the model said once before the first answer. It replaces phase 3's page after step 5. *Check:* tests for each path and each error; screenshots at 1440 and 390 points wide, light and dark, measured as in F5 of phase 2; the tests pass with `nsh test --target web` too; the own-words field takes any script, and a right-to-left answer reads right to left. *Estimate:* 4 days. *Needs:* the contract (A2); B2 and B3 to run against a real server. *From Q:* the words of what is sent ([[which-model-reads-answers-into-facts-and-what-it-is-sent]]).

### C. Reading answers and documents into facts, step 4.2 (about 7.5 days)

Do not start C before M3.

- [ ] **C1. The reading.** The provider trait of phase 3 gains "read an answer", for both adapters; the instruction and the fact kinds as files in the repository; the request of "Reading answers and documents into facts"; the checks of what comes back; drafts stored; the reading's row; the caps; the reading runs after the answer's commit and the browser asks again. The faked provider of phase 3 answers fixed facts for each test answer, and wrong ones for the tests of the checks. *Check:* against the faked provider: a fact of a kind the question does not allow, a value out of its shape, words not in the answer, and a reply that is not the JSON asked for are each dropped and counted; a provider that fails or does not answer in time leaves the answer saved and the reading failed with one word; a locked vault answers phase 3's code; the request carries no other answer and no key in its text; nothing of the request or its reply is in a log or an event. *Estimate:* 3 days. *Needs:* M3, A2, B2, phase 3's C1, C2, B1 and A2. *From Q:* **[[which-model-reads-answers-into-facts-and-what-it-is-sent]]**.
- [ ] **C2. Documents.** One route takes a document for an answer, with its own body limit; the formats, size and place Q decides; its text read out by the crate A1 found, in a bounded task with a time limit; its pages; a fact found only in the document flagged. The app's "Attach a document", if A1 found a way. *Check:* a document of each allowed format gives its text; one too large, of another format, or that the reader cannot open is refused with its own code; a document is in no log and its name in no event; a fact found only there is flagged and cannot be confirmed by "That is right" alone. *Estimate:* 3 days. *Needs:* C1, A1. *From Q:* **[[what-a-document-is-in-an-interview]]**; the sample documents (P0.8).
- [ ] **C3. Sources.** A route that opens a fact's source: the answer or the document page, with the passage marked, and a blanked passage shown as blanked. *Check:* this is check 4.2: for every fact of a walked interview, of each source and each state, the route opens its answer or document, and the marked words are the words the fact came from. *Estimate:* 1 day. *Needs:* C1, D1. *From Q:* nothing.
- [ ] **C4. The real providers, by hand.** One whole company interview with invented answers against each provider Q named, the local model among them if Q chose one. *Check:* the work item records, for each, the facts proposed, the facts a person had to change, the time of each reading, and the tokens the provider counted; no answer of a real company and no key. *Estimate:* 0.5 day. *Needs:* C1, B5. *From Q:* the key or the model server (P0.8), about 30 minutes.

### D. Confirm, change and leave out, step 4.3 (about 6 days; about 8 if the test asks for more checking)

- [ ] **D1. Facts in the database.** Migration 15: `fact`, its sources, its two states and its history; `reading`. A fact is never changed but for its state and the fact that replaced it. *Check:* tests write and read each kind of source; a change makes a new fact and the old one is marked replaced; a confirmed fact cannot go back to draft; the rights' lines. *Estimate:* 2 days. *Needs:* A2, B1. *From Q:* **[[fact-states-and-who-confirms-what]]**.
- [ ] **D2. Confirming on the server.** Routes to confirm a turn's drafts, change one (a new fact, "Corrected by"), leave one out, and keep or leave out a fact found only in a document. Who may confirm which kind, as Q decides. *Check:* this is check 4.3: a test walks every route of this phase and finds that no unit, person, role grant or limit is made by a confirmation of a fact; a fact found only in a document is not confirmed by the general confirm; each confirmation is an event with the fact's id and kind and no value. *Estimate:* 1.5 days. *Needs:* D1, B2. *From Q:* the same question.
- [ ] **D3. The confirm panel in the app.** "What I understood", "Change", "Leave out", the document's flag, "That is right", and the side list "What Observatory has so far", grouped as the prototype groups it. Its depth as M3 decided. *Check:* as B5's; focus goes to the panel when a reading ends and to the next question after confirming; every button names its fact for a screen reader. *Estimate:* 2.5 days; 4.5 if M3 asks for a check of each fact. *Needs:* the contract; D2 to run against a real server. *From Q:* M3.

### E. Units, leads, people and limits, step 4.4 (about 10.5 days)

- [ ] **E1. Units, members and leads.** Migration 16: `unit`, `unit_member`; `person_role` gains `unit_lead`, with a unit, in the three statements the migration of the audit log gives. A route gives step 7's draft list, from confirmed facts, the directory (phase 3's D5) and the people Observatory knows; a route for the org admin to confirm a unit with its lead and members, add one by hand, or leave one out. A name from an answer becomes a person only through the rules for names and emails. *Check:* a unit, a member and a lead are made only by the org admin's press, each an event in the role `org_admin`; a lead's grant names its unit; a name that the rules refuse is shown for the org admin to fix, not stored; a person left out is never made. *Estimate:* 3 days. *Needs:* D2, phase 3's D1 (and D5 if built), E5. *From Q:* **[[spec-q07-roles-fixed-set-organisation-define]]**, **[[how-the-unit-interview-finds-its-unit]]**, [[directory-import-source-and-scope]].
- [ ] **E2. Sending the unit interviews.** The org admin's press makes one interview per confirmed unit, assigned to its lead; a lead without an account gets phase 3's invite; people outside the directory get a local account with an end date through phase 3's E1 and E2. *Check:* sending is refused while a unit has no lead; each interview names its unit and its lead; the events say who sent what. *Estimate:* 1 day. *Needs:* E1, B3. *From Q:* the same.
- [ ] **E3. Limit proposals, confirmed limits and `may_act`.** Migration 17: `limit_proposal`, `unit_limits`. The reading of the unit set's last question gives a proposal; routes for the org admin to confirm or change each limit; `may_act(unit)`. *Check:* this is check 4.4 as P0.7 reads it: `may_act` is false for a unit with no confirmed limits, and true after the org admin confirms; a lead cannot confirm their own unit's limits; a changed limit keeps the old one; the event holds the limits as numbers and words in `before` and `after`. *Estimate:* 2 days. *Needs:* E1, D2. *From Q:* **[[confirmed-limits-and-their-first-list]]**.
- [ ] **E4. Step 7 in the app.** The draft units with their people and the pick of a lead, "Add a local account" for outside people, and "Send the unit interviews", next to phase 3's list of people. *Check:* as B5's; a unit with ten people still fits at 390 wide; the lead's pick is a group a screen reader names. *Estimate:* 2.5 days. *Needs:* the contract; E1 and E2. *From Q:* nothing new.
- [ ] **E5. Step 9 in the app.** Each limit with where it came from ("Proposed by …", "Observatory's default"), "Change", and "Confirm these limits"; the line that units without limits cannot act. *Check:* as B5's; a changed limit says "Changed by … from …". *Estimate:* 2 days. *Needs:* the contract; E3. *From Q:* the same question.

### F. Blanking and keeping, steps 4.5 and O-Q5 (about 5.5 days)

- [ ] **F1. Blanking on the server.** The one function that blanks a passage of an answer or a document, as "The data model" describes; a route for an org admin; the event. Whatever Q decides about old row versions and backups. *Check:* this is check 4.5: after a blanking, no route returns the passage to any role, the application's database role finds it in no table, the facts drawn from it stay and open the answer with the mark, and a search of the logs and the audit log finds it nowhere; a test proves the search can find a planted text in each place. *Estimate:* 2 days. *Needs:* B1, C2, D1. *From Q:* **[[blanking-a-passage-and-the-copies-outside-the-database]]**.
- [ ] **F2. Keeping.** Whatever Q decides for "as long as audit records": a setting of the time, no route that removes, or the removal Q allows. *Check:* depends on the answer; at the least, no route of the application deletes an answer, a document or a fact, and a test holds it. *Estimate:* 1 day. *Needs:* B1, D1. *From Q:* **[[how-long-answers-and-documents-are-kept-and-who-may-delete-them]]**.
- [ ] **F3. The answers' page in the app.** Each interview's answers in full, with "Blank out" by sentence from the keyboard, and by selection where A1 found it works; the inline confirmation "Blank it out for good? Nobody can read it again, and the blanking is logged. Facts drawn from it stay." *Check:* as B5's; a keyboard alone can blank a passage; the confirmation is inline, as the spec decides for destructive acts. *Estimate:* 2.5 days. *Needs:* the contract; F1. *From Q:* P0.2 (on which page it sits).

### G. Reopening, step 4.6 (about 4.5 days)

- [ ] **G1. Reopening on the server.** A route for an org admin, or the person who answered, to reopen an interview; "What has changed since this interview?" as one more turn; new facts beside the facts they would replace; confirming replaces, and the old fact stays as replaced. A replaced fact that a unit, lead or limit came from leaves that setting as it is, and puts it on step 7's or step 9's list for the org admin. *Check:* this is check 4.6: a test reopens an interview, reads an answer that changes a unit's lead and a limit, confirms the new facts, and finds the unit's lead and limits unchanged until the org admin's own press; the old facts stay with "replaced"; the event names who reopened it. *Estimate:* 2.5 days. *Needs:* D2, E1, E3. *From Q:* nothing new.
- [ ] **G2. Reopening in the app.** "Reopen the interview", the question, "Was: …" beside each new fact, "That is right" and "Change nothing". *Check:* as B5's. *Estimate:* 2 days. *Needs:* G1. *From Q:* P0.2 (on which page it sits).

### H. Unit home's "what setup still needs", step 4.7 (about 3.5 days)

- [ ] **H1. What setup still needs, on the server.** A route for a lead's unit (and for an org admin, any unit): the interview, the limits, a connected system, the first process, each done or waiting and who it waits on, and whether a sample unit exists to link to. *Check:* this is check 4.7 on the server: a unit with no confirmed limits has "Limits" waiting on the org admin as its first open item; a lead of another unit is refused. *Estimate:* 1 day. *Needs:* E3. *From Q:* nothing new.
- [ ] **H2. The small unit home in the app.** Where a lead lands after signing in, once their interview is sent: the unit's name, the four rows, the "waiting on you" list of B4, and the sample unit's link when it exists. *Check:* this is check 4.7: in a browser, a lead whose unit has no confirmed limits sees that as the next thing waiting; screenshots as B5's. *Estimate:* 2.5 days. *Needs:* H1, B4. *From Q:* **[[unit-home-and-the-first-screens-beyond-setup]]**.

### I. End to end, and the record (about 5.5 days)

- [ ] **I1. The browser test goes on through steps 6 to 9.** On the stack that `scripts/test-install.sh` installs, with phase 3's faked model provider reading: the company interview with an offered answer, own words and a document; a hand-off to a second browser and a take-back; step 7 with a lead; the unit interview in the lead's browser; step 9; a blanking; a reopening; the lead's unit home; a restart of every container. The search for secrets gains every answer's planted marker, the blanked passage (which may be in the faked provider's own record of what it received, by Q's answer, and nowhere on the server), and the model's key. *Check:* the test passes on the Mac and in the Linux container; the search proves for each kind of place that it can find a text there. *Estimate:* 3 days. *Needs:* every group. *From Q:* nothing.
- [ ] **I2. Accessibility by hand.** The company interview, the confirm panel, step 7, step 9, blanking and the unit home, with a keyboard alone and with VoiceOver in Safari, at 390 and 1440 wide, in both themes, with reduced motion; text spacing tried and recorded. *Check:* the work item lists each finding with its criterion of WCAG 2.2 and what was fixed, and what NSH cannot fix goes to [[what-to-report-to-nsh]]. *Estimate:* 1 day. *Needs:* every app step. *From Q:* P0.8 (who runs it).
- [ ] **I3. The record.** Work items for each step; the component pages; the install guide with what goes to the model and how to choose a local one; the spec's differences as a proposal; `CLAUDE.md`, `README.md` and `PRODUCT.md` where a confirmed fact changed; the onboarding plan's phase 4. *Check:* as G2 of phase 2: every step has a work item that this plan links, and each statement of the guide names what it was checked against. *Estimate:* 1.5 days. *Needs:* every step. *From Q:* the review.

### Order

| Step | Days | Needs | Needs from Q |
| --- | --- | --- | --- |
| P0 | Q's time | — | Everything in it |
| A1 | 1 | — | Its result goes to Q |
| A2 | 1.5 | Phase 3's A3 | Fact states; the plan accepted |
| A3 | 1 | A2, M3 | Fixed or editable sets; the sets accepted |
| M1 | 1 | P0.3, P0.4 (1) | The model for the test |
| M2 | 0.5 | M1 | Five people; the sessions |
| M3 | Q's time | M2 | The decision |
| B1 | 2 | A2 | — |
| B2 | 2.5 | B1, phase 3's A4 | — |
| B3 | 2 | B2, phase 3's E1, E2 | Who may be handed an interview |
| B4 | 1.5 | B2 | Reminders without mail |
| B5 | 4 | A2; B2, B3 | The words of what is sent |
| C1 | 3 | M3, A2, B2, phase 3's A2, B1, C1, C2 | The model and what is sent |
| C2 | 3 | C1, A1 | What a document is; sample documents |
| C3 | 1 | C1, D1 | — |
| C4 | 0.5 | C1, B5 | A key or a model server |
| D1 | 2 | A2, B1 | Fact states |
| D2 | 1.5 | D1, B2 | Who confirms what |
| D3 | 2.5 to 4.5 | A2; D2 | M3's decision |
| E1 | 3 | D2, phase 3's D1, E5 (D5) | Roles; how the unit interview finds its unit |
| E2 | 1 | E1, B3 | — |
| E3 | 2 | E1, D2 | Confirmed limits |
| E4 | 2.5 | A2; E1, E2 | — |
| E5 | 2 | A2; E3 | — |
| F1 | 2 | B1, C2, D1 | Blanking and copies |
| F2 | 1 | B1, D1 | How long answers are kept |
| F3 | 2.5 | A2; F1 | Where the page sits |
| G1 | 2.5 | D2, E1, E3 | — |
| G2 | 2 | G1 | Where the page sits |
| H1 | 1 | E3 | — |
| H2 | 2.5 | H1, B4 | The unit home |
| I1 | 3 | all | — |
| I2 | 1 | every app step | Who runs it |
| I3 | 1.5 | all | The review |

**What can run side by side, each in a git worktree of its own.**

- At once, before any answer: A1 and M1. Neither changes code that ships. M2 and M3 run while phase 3 is built; the test needs no part of the product.
- After phase 3's A3 and Q's answer on fact states: A2, the contract, by one builder. It must be merged before any group starts.
- After A2, four groups at once: B (B1, then B2, then B3 and B4 by two builders), D1 beside B1, E's database parts once D2 lands, and F2. C waits for M3 and for phase 3's group C. The app's steps B5, D3, E4, E5, F3, G2 and H2 can each start from the contract against a faked server, as phase 2's F4 did, beside their server steps.
- They meet at three points, which the coordinator joins: D2 needs B2 (a turn to confirm); E1 needs D2 (confirmed facts) and phase 3's people; F1 needs C2 (documents to blank) and D1.
- Last, one after the other: G (it touches B, D and E), then I1, I2 and I3.

**Where builders will meet, as phases 2 and 3 do.** `error.rs` and `error::ERRORS`, `lib.rs`, `api.rs`, `audit.rs`'s lists of actions and target kinds, `app/wording.ts`, `app/api/generated/`, the fact kinds' file, the question sets' file, and `setup_step_known_step`. The contract of A2 gives each group its lines in each. Migrations are numbered in the contract.

## Verification

- **The gate:** `./scripts/lint.sh` passes on the Mac, and `./scripts/gate-in-linux.sh` in the `ubuntu:24.04` container, before each commit. The faked model provider of phase 3 learns to read; the gate never calls a real provider. CI stays as Q left it ([[ci-paused-on-github]]).
- **Dependencies:** any crate for documents passes the licence check with no licence added but by Q; `cargo-deny --locked --workspace check advisories` is run by hand at every step that changes `Cargo.lock`, because CI is off.
- **Check 4.1:** B3's tests; I1 with a second browser.
- **Check 4.2:** C3's tests over every fact; I1.
- **Check 4.3:** D2's walk of every route; I1.
- **Check 4.4:** E3's tests of `may_act`, as P0.7 reads the check.
- **Check 4.5:** F1's tests and searches; I1's search with the blanked passage.
- **Check 4.6:** G1's tests; I1.
- **Check 4.7:** H1's tests; H2 and I1 in a browser.
- **The measurement:** M2's counts and M3's decision on their question page.
- **The real providers:** C4 by hand.
- **Each screen:** its tests headless and with `nsh test --target web`; screenshots at two widths and in two themes, measured; I2 by hand.
- **What phase 4 will still not prove:** the facts against real records (phase 5's records check), a reminder that reaches a person who does not open Observatory (phase 5's mail server), x86-64 and a real server unless phase 2's B4 and B5 are done, and how well a model reads a real company's answers beyond five test people.

## Risks and open questions

### The questions, ranked by how many steps each blocks

| # | Question | Blocks | One line |
| --- | --- | --- | --- |
| 1 | [[fact-states-and-who-confirms-what]] | A2, and through the contract B1, D1, D2, E1, G1 | The two states of a fact, and who may confirm which kind |
| 2 | [[which-model-reads-answers-into-facts-and-what-it-is-sent]] | M1, C1, C2, C4, B5's words | Which model reads, what it is sent, whether a local model comes first, what is kept of a reading |
| 3 | [[five-person-test-what-is-measured-and-what-changes-the-plan]] | M1, M2, M3, and through M3 A3, C1, D3 | What reads in the test, what the people answer about, what is counted, and which number changes the plan |
| 4 | [[order-of-phases-4-and-5]] | P0.2, F3, G2, H2, B4 | Which phase builds the checklist, the mail server and step 10 |
| 5 | [[how-the-unit-interview-finds-its-unit]] | A2 (when steps 8 and 9 are done), E1, E2 | Units made at step 7 from confirmed facts; a lead who says the unit is wrong; one unit or all before setup goes on |
| 6 | [[confirmed-limits-and-their-first-list]] | E3, E5, H1 | What a confirmed limit is, the first list, the currency and the defaults |
| 7 | [[who-may-be-handed-an-interview]] | B3, E2 | A person with an account, an invite, or a link for one interview; who may read whose answers |
| 8 | [[blanking-a-passage-and-the-copies-outside-the-database]] | F1, F3, I1 | The copies at the provider, in old rows and in backups; keyboard blanking |
| 9 | [[spec-q07-roles-fixed-set-organisation-define]] | E1, and through it E2 to E5, G1 | The unit lead role the database does not know |
| 10 | [[unit-home-and-the-first-screens-beyond-setup]] | H2, B4's list | A small unit home and a "waiting on you" list, or wait for the Desk |
| 11 | [[what-a-document-is-in-an-interview]] | C2, F1 | Formats, size, where it is kept, whether the model reads it |
| 12 | [[reminders-without-a-mail-server]] | B4 | How a reminder reaches a person until phase 5 |
| 13 | [[how-long-answers-and-documents-are-kept-and-who-may-delete-them]] | F2 | What "as long as audit records" means while no audit record is removed |
| 14 | [[question-sets-fixed-or-editable]] | A3 | Fixed in the product, editable by the org admin, or both; fixed or generated offered answers |

Older questions that phase 4 touches: [[directory-import-source-and-scope]] (E1: people before the unit interviews), [[how-an-invite-link-reaches-a-person]] (B3, E2), [[single-sign-on-people-accounts-roles-and-sessions]] (E1), [[model-provider-keys-the-live-test-and-what-leaves-the-server]] (C1: the model's name), [[server-route-to-the-internet]] (C1), [[removing-a-person-named-in-the-audit-log]] (E1), [[a-person-acting-in-no-role]] (B3), [[invisible-characters-in-names-and-emails]] (E1), [[how-a-server-says-setup-is-finished]] (A2), [[when-old-audit-events-are-removed]] and [[spec-q20-audit-records-system-logs-traces]] (F2), [[spec-q08-decides-fields-sensitive-role]] (the unit set's question on what Observatory must never see), [[request-limit-at-the-front]] (C1's caps), [[text-spacing-in-nsh]] (every screen).

### Risks

| Risk | Effect | Answer |
| --- | --- | --- |
| A company's answers go to a hosted model | Data leaves the network, against the reason of the self-hosted constraint | Named on the screen before the first answer; one answer per request; a local model as an option Q may put first ([[which-model-reads-answers-into-facts-and-what-it-is-sent]]) |
| The model reads an answer wrongly | A wrong fact looks official | Every fact waits for a person, shows its words, and stays "said in interview" until phase 5's records check. The test measures how often (M2) |
| An answer or a document steers the model | Wrong or strange facts are proposed | The model's output is checked facts of fixed kinds; it runs nothing; a person confirms each |
| A passage is blanked after it was sent | The provider still holds it | Q decides what the screen says and whether readings of answers that may hold personal data go to a hosted model at all ([[blanking-a-passage-and-the-copies-outside-the-database]]) |
| Readings cost money at the provider | A flood of answers, or a loop of re-reads, runs up the company's bill | Caps per answer and per interview in the contract; the test (C4) records the tokens of one interview |
| The five-person test shows the questions do not work | Phase 4's screens are built on questions people cannot answer | That is the test's purpose: it runs before C1, and M3 can send the sets back to A3 |
| No file picker in NSH | Attaching a document (J7, P1) cannot be built in the app | A1 finds out first; J7 is P1, so the phase can ship without it and Q decides ([[what-a-document-is-in-an-interview]]) |
| Selection only by pointer | Blanking by selection fails WCAG 2.1.1 | Blanking by sentence from the keyboard (F3) |
| A reminder reaches nobody who does not sign in | A lead never answers and setup stalls | The org admin sees who is late and copies the link again; the spec's "Remind, hand it to someone else, or answer it" stays; phase 5's mail server helps ([[reminders-without-a-mail-server]]) |
| A name in an answer becomes the wrong person | A role goes to the wrong person | No person and no role is made from a fact without the org admin's press at step 7 |
| Facts outlive what was said | A fact keeps a blanked passage's meaning in its own words | The facts stay, as decided; the blanking's confirmation says so. Q may decide that a fact can be blanked too ([[blanking-a-passage-and-the-copies-outside-the-database]]) |
| Answers kept 7 years while nothing can remove them | Personal data in answers outlives its use | Blanking is the tool now; removal waits for Q ([[how-long-answers-and-documents-are-kept-and-who-may-delete-them]]) |
| The interview takes longer than the 25 and 20 minutes the spec gives | Setup passes the hour | The test times each set (M2); "cut questions before adding screens", as the onboarding plan's risk table says |
| Phase 3 is a draft and nothing of it is built | Phase 4 cannot start its server work | A1, M1 to M3 and the question sets do not need phase 3; P0.1 says which of its steps come first |
| Seven app screens in one phase | The app's first screens beyond setup are designed in a hurry | The prototype's S19, S18 and S20 are the design; the small unit home is the only new design, and it is small on purpose |
| The estimates | About 60 days, with more unknowns than phase 3 has in its model | Documents (C2), the reopening's screen (G2) and the unit home (H2) can move to phase 5 without breaking a check but 4.6's and 4.7's |
| This plan was written from copies | The live spec or NSH may have moved | The spec's copy is revision 123 of 2026-11-28; NSH's pages name no version. Each step reads the live source before it builds |

### What this plan could not check

- Whether the live spec has changed since revision 123.
- Which version of NSH the pages at nsh.dev describe, and whether NSH 0.7.2 has a file picker or a keyboard way to select text. A1 tries them.
- Which crates read text out of PDF or Word files, their licences and their advisories. A1 checks them.
- How well any model reads answers into facts. Nothing was sent to a model for this plan. M2 and C4 measure it.
- What any provider charges for a reading. The plan names no price and no model.
- Phase 3's steps, which are not built: their routes, migrations and error codes may differ from what this plan assumes.
- No command of the gate, no Docker and no install was run for this plan. It changes no code.

## Outcome
