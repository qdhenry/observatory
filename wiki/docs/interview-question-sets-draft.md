---
title: "Interview question sets: a first draft for the five-person test"
type: doc
project: observatory
category: reference
status: draft
owner: Q
covers:
  - wiki/plans/interviews.md
created: 2026-12-02
updated: 2026-12-02
sources:
  - docs/spec/functional-spec.md
  - docs/proposals/onboarding/src/setup.js
  - docs/proposals/onboarding/src/setup.body.html
  - docs/proposals/onboarding/src/checklist.body.html
  - docs/prototype/Interview.dc.html
  - wiki/decisions/setup-and-onboarding-decisions.md
related:
  - "[[interviews]]"
  - "[[onboarding-flow]]"
  - "[[setup-and-onboarding-decisions]]"
  - "[[functional-spec]]"
  - "[[five-person-test-what-is-measured-and-what-changes-the-plan]]"
  - "[[question-sets-fixed-or-editable]]"
  - "[[fact-states-and-who-confirms-what]]"
  - "[[confirmed-limits-and-their-first-list]]"
  - "[[how-the-unit-interview-finds-its-unit]]"
  - "[[what-a-document-is-in-an-interview]]"
  - "[[reminders-without-a-mail-server]]"
  - "[[spec-q08-decides-fields-sensitive-role]]"
  - "[[spec-q12-starts-run-first-release]]"
  - "[[checklist-records-and-sample-unit]]"
  - "[[what-the-records-check-compares-against-in-the-first-release]]"
  - "[[how-the-first-process-is-suggested]]"
  - "[[first-kind-of-data-connection]]"
tags:
  - interviews
  - phase-4
  - draft
---

## Purpose

**This is a draft for testing. Claude wrote it on 2026-12-02. Nobody has accepted it.** It is the first version of the company and the unit question sets, written so that Q can run the five-person test that the onboarding plan asks for before step 4.2 is built ([[interviews]], step P0.4). Q changes any question, offered answer or follow-up before the test. After the test, the sets are rewritten from what it found, and only then become the file of step A3.

It was built from the spec's section "Setup and onboarding" (steps 6 to 8, decisions O2, O5 to O8 and O17, the rules on facts and reminders), the prototype's two scripts in `docs/proposals/onboarding/src/setup.js`, and what later steps and phases need from each answer. The prototype's company, people, systems, amounts and hours are sample data. None of them is used here.

## Content

### The rules the sets follow

- One plain question at a time (decision 2). Each question offers **at most four answers** to pick from and a field for the person's own words (the decision "Interview answers", J6). An offered answer is a common shape of answer, not a guess about this company.
- Screens and questions are in English; a person may answer in any language, and the company's own words keep their spelling (decision 18, O17).
- A technical fact is an ordinary form, not an interview question (decision 2, O2). Two questions below (currency, time zone) may be better as a short form; each says so.
- Each question says why it is asked, in words a person could read on the screen if Q wants a "Why we ask" line.
- No question asks for a secret, a password, an account number or a person's health. The unit set's question on what Observatory must never see asks for kinds of data, not the data.
- The company set is answered in about 20 minutes and the unit set in about 20 (the spec gives 25 minutes of the org admin's time for steps 6 and 7, and 20 minutes for each lead). The test times both.

### What the answers feed

| Fed | Step or phase | From questions |
| --- | --- | --- |
| Units | Step 7 (phase 4, E1) | C3, C4, U1 |
| Leads | Step 7 | C4 |
| People and their place in a unit | Step 7, step 8 | C4, U3, U4 |
| Approvals and backups | Later: the Desk, reminders and backup approvers (feature C4) | C5, U3, U4 |
| Limits | Step 9 (phase 4, E3) | C5, U8, U9 |
| Systems, for step 10 and data connections | Step 10; phase 5's records check | C6, U5 |
| Documents | The checklist's "how written-down the work is" | C6, U6 |
| Words | Business language (S16), later | C7 |
| Out of scope | Step 7 (a unit or kind of work that stays out) | C3, C8 |
| The setup checklist's suggested first process | Phase 5, step 5.1: "ranked by hours, by how written-down the work is, and by whether its data is connected" | U1, U2, U6, U5 |
| The records check | Phase 5, step 5.2: what the records can confirm or put in question | C1 (people), C5, U2, U3 |
| Reminders' working days | Phase 4, B4 | C2 |
| Limits' currency | Step 9 | C2 |

### Fact kinds this draft uses

The plan's contract (step A2) fixes the final list. This draft uses these, so that the test kit can print them:

| Kind | Says | Value |
| --- | --- | --- |
| `company` | What the company does | A short text |
| `headcount` | About how many people work there | A number, marked as an estimate |
| `place` | Where people work, and the working days and time zone | Text; working days; a time zone |
| `currency` | The currency most money moves in | A currency's code |
| `unit` | A team whose work repeats | Name; what it does |
| `left_out` | A team or a kind of work that Observatory stays away from | Text; the reason the person gave |
| `lead` | Who leads a unit | A person; a unit |
| `person` | Who does what in a unit | A person; their work |
| `approval` | Who approves what, up to which amount | A person or a role; an amount and a currency, or none |
| `backup` | Who covers for whom | Two people; until when, if said |
| `system` | A system the company or the unit works in | Name; what it is used for; units |
| `document` | A written procedure or policy | The document; what it covers |
| `word` | A word of the company and what it means | The word as written; its meaning |
| `work` | A kind of work a unit does | Name; hours a week, estimated |
| `volume` | How many items of a kind of work come in | A number; a period |
| `arrival` | Where a kind of work arrives | An inbox, a system, paper, a call |
| `needs_a_person` | A decision that needs a person today, and why | Text |
| `proposed_limit` | A limit the lead proposes | Which limit; a value |
| `never` | Something Observatory must never do or see in this unit | Text |
| `org_admin` | A person to be a second org admin | A person |

Every fact is shown to the person before it is kept, and stays marked "said in interview" until records confirm it.

### The company set (step 6)

Answered by the org admin, or a person they hand it to. Eight questions.

**C1. What does your company do, and about how many people work there?**

- *Why:* so that Observatory talks about the company in its own terms, and knows whether setup fits it (20 to 500 people, decision 8).
- *Facts:* `company`; `headcount`.
- *Follow-up:* if no number is given: "About how many people is that: fewer than 50, 50 to 200, 200 to 500, or more?"
- *Offered answers:* none for the whole question; the follow-up offers the four ranges "Fewer than 50", "50 to 200", "200 to 500", "More than 500".
- *A document instead:* no.

**C2. Where do your people work, which days are working days, and which currency do you pay most bills in?**

- *Why:* reminders count working days, and limits are amounts of money.
- *Facts:* `place` (working days, time zone); `currency`.
- *Follow-up:* if offices are in several time zones: "Which time zone should reminders follow?"
- *Offered answers:* "One office, Monday to Friday", "Several offices, Monday to Friday", "Most people work from home", "Our working days are different". The currency is a field.
- *A document instead:* no.
- *Note:* by decision O2 this may be a form, not a question. The test can tell whether people find it odd inside an interview.

**C3. Which teams do work that repeats every day or every week? Name each team and what it does.**

- *Why:* each team becomes a unit, which gets its own interview, people and limits.
- *Facts:* one `unit` for each team; `left_out` for a team the person says is done outside or should stay out.
- *Follow-up:* for each team with no word on what it does: "What does [team] do, in a few words?"
- *Offered answers:* "I will name them", "They are the teams in our directory", "Only one team for now", "I am not sure; ask someone else" (which opens the hand-off).
- *A document instead:* yes: an organisation chart or a list of teams.

**C4. Who leads each of these teams?**

- *Why:* each lead answers their unit's interview and proposes its limits.
- *Facts:* one `lead` for each unit.
- *Follow-up:* for a lead Observatory cannot find among the people it knows: "What is [name]'s work email?"
- *Offered answers:* "The managers in our directory", "I lead all of them", "I will name each lead", "Some teams have no lead".
- *A document instead:* yes: an organisation chart. The directory answers it when it is connected.

**C5. Who approves spending, and up to what amount?**

- *Why:* limits and approvals start from the rules the company already has. A unit's limits are only proposed here; the org admin confirms them at step 9.
- *Facts:* `approval`, one for each person or role and amount.
- *Follow-up:* when an answer names a role and no person ("the CEO"): "Who is [role]? Observatory needs a name, so it knows whom to ask."
- *Offered answers:* "Managers approve up to an amount, and a director above it", "Every payment needs two people, whatever the amount", "We have no written limits yet", "Ask someone else" (hand-off).
- *A document instead:* yes: an approval or spending policy. A fact found only there is flagged "Not in your answer. Keep it?"

**C6. Which systems does the company use for money, customers, orders and email? You can attach a list instead of typing.**

- *Why:* setup ends with one system connected, read only (step 10); the records check compares answers with these systems.
- *Facts:* one `system` for each, with what it is used for.
- *Follow-up:* for a system named with no use: "What is [system] used for?"
- *Offered answers:* "One accounting system and email", "Several systems; I will name them", "Mostly spreadsheets and email", "I am not sure; ask someone else".
- *A document instead:* yes: a list of systems, or a policy that names them.

**C7. Which words does your company use that a new hire might not know?**

- *Why:* Observatory uses the company's own words on its screens and in its rules.
- *Facts:* `word`, the word as written and its meaning.
- *Follow-up:* none.
- *Offered answers:* "None worth noting", "Some; I will list them", "Each team has its own words; ask the leads".
- *A document instead:* yes: a glossary.

**C8. Is there any team or kind of work Observatory should stay away from, and who besides you should be an org admin?**

- *Why:* some work, such as payroll or people's records, may stay out; and one org admin alone is a single point of failure (the checklist recommends a second).
- *Facts:* `left_out`; `org_admin`.
- *Follow-up:* for a second org admin with no email Observatory knows: their work email.
- *Offered answers:* "Nothing stays out, and nobody else for now", "Payroll and people's records stay out", "I will name what stays out", "I will name a second org admin".
- *A document instead:* no.
- *Note:* two questions in one, so that the set stays at eight. The test can show whether to split it.

### The unit set (step 8)

Answered by each unit's lead, or a person they hand it to. Nine questions. "[unit]" is the unit's name as the org admin confirmed it at step 7.

**U1. What work does [unit] do each week, and about how many hours does each kind take?**

- *Why:* the work with the most hours is a candidate for the first process.
- *Facts:* `work`, one for each kind, with hours a week.
- *Follow-up:* for a kind with no hours: "About how many hours a week does [work] take the team?"
- *Offered answers:* "One kind of work takes most of our time", "Several kinds, about equal", "It changes a lot from week to week", "I will list them".
- *A document instead:* no.
- *Note:* the answer may show that the unit is really two. Then the lead can say so, and the org admin decides at step 7 ([[how-the-unit-interview-finds-its-unit]]).

**U2. For the largest of these, about how many items come in each week or each month?**

- *Why:* a count that the records can later confirm or put in question.
- *Facts:* `volume`.
- *Follow-up:* none.
- *Offered answers:* "Fewer than 50 a month", "50 to 500 a month", "More than 500 a month", "I do not know".
- *A document instead:* no.

**U3. Who in your team does what, and who approves?**

- *Why:* people become members of the unit; approvers are who the Desk will ask.
- *Facts:* `person`, one for each; `approval`.
- *Follow-up:* for an approval with no amount: "Up to what amount does [person] approve?"
- *Offered answers:* "I do it all myself, and my manager approves", "A few people share the work, and I approve", "Each person approves their own work", "I will name each person".
- *A document instead:* yes: a list of roles or a procedure.

**U4. Who covers for whom when someone is away?**

- *Why:* backup approvers, so that work does not wait on one person.
- *Facts:* `backup`.
- *Follow-up:* none.
- *Offered answers:* "I cover for everyone", "We cover for each other", "Nobody; work waits", "I will name who covers whom".
- *A document instead:* no.
- *Note:* answers here can hold personal facts (a person's leave and its reason). The screen should ask for who covers whom and until when, not why. That is the case the prototype's blanking example shows.

**U5. Which systems does your team work in, and where does the work arrive: an inbox, a system, paper or calls?**

- *Why:* which system to connect first for this unit, and what will start a run later ([[spec-q12-starts-run-first-release]]).
- *Facts:* `system`; `arrival`.
- *Follow-up:* for an inbox: "Is it a shared inbox the whole team reads?"
- *Offered answers:* "One system, and email", "Several systems; I will name them", "Spreadsheets and email", "Mostly paper and calls".
- *A document instead:* yes.

**U6. Is your procedure written down anywhere? Attach it if you can.**

- *Why:* written-down work is easier to hand over; the procedure becomes the start of rules later (feature I6).
- *Facts:* `document`, with what it covers; facts found only in it are flagged.
- *Follow-up:* none.
- *Offered answers:* "Yes; I will attach it", "Yes, but it is out of date", "Partly", "No, it is in people's heads".
- *A document instead:* this question is the document's place.

**U7. Which decisions in this work need a person today, and why?**

- *Why:* these are the decisions that will reach the Desk first, and the reason says what evidence a person looks at.
- *Facts:* `needs_a_person`.
- *Follow-up:* none.
- *Offered answers:* "Anything over an amount", "Anything new or unusual", "Almost every item", "I will describe them".
- *A document instead:* yes: the procedure.

**U8. How far should Observatory act on its own at first? Say it in your own words. The org admin confirms the limits.**

- *Why:* the unit's proposed limits. A unit with no confirmed limits cannot act.
- *Facts:* `proposed_limit`: the most it may do alone, money for one item, money a day, and any other limit on the first list ([[confirmed-limits-and-their-first-list]]).
- *Follow-up:* for a limit not named: "And at most how much in one day?"
- *Offered answers*, the four levels of autonomy in plain words: "Only suggest; a person does every action", "Ask a person before each action", "Act unless a person stops it in time", "Act, and tell us afterwards". The amounts are typed.
- *A document instead:* yes: an approval policy.

**U9. Is there anything Observatory must never do, or never see, in your team's work?**

- *Why:* what is hidden from agents, and what is never done, whatever the limits ([[spec-q08-decides-fields-sensitive-role]]).
- *Facts:* `never`.
- *Follow-up:* none.
- *Offered answers:* "Nothing beyond the limits", "Never see bank account numbers", "Never contact customers or suppliers", "I will describe it".
- *A document instead:* no.
- *Note:* asks for kinds of data, never the data itself.

### The protocol for the five-person test

**Who.** Five people from outside the project: not Bespoke Agentics staff, not people who have seen the prototype, and not engineers if Q can help it, since the primary user is not technical. Best: people who work in companies of 20 to 500 people, two or three who could set Observatory up (an operations or finance person, an office manager) and two or three who lead a team. Q brings them. Q, or a person Q names, runs each session. Claude cannot.

**How long.** About 45 minutes each: the company set (about 20), one unit set about the person's own team (about 20), and 5 minutes of questions afterwards. Sessions are one at a time, in person or on a video call without recording.

**What they answer about.** Q decides ([[five-person-test-what-is-measured-and-what-changes-the-plan]]): their own workplace in general terms, or a short made-up brief. Either way, before they start, the moderator says: "Please do not tell us anything confidential: no real amounts, no customers' or colleagues' names, nothing about anyone's health. Round numbers and made-up names are fine."

**How it runs.**

1. The moderator shares the test kit's screen (step M1 of the plan): one question at a time, with its offered answers.
2. The person picks an offered answer or types their own. The moderator does not explain the question; if the person is stuck, the moderator notes it and moves on.
3. The kit sends the answer to the model Q chose, and prints the facts it read, each with the words it read it from.
4. The person says, for each fact, whether it is right as it stands, needs changing, or should be left out; and what is missing. The moderator marks the sheet.
5. After both sets: "Which question was hardest? Which offered answer did you want and not see? Was anything you were asked too private?"

**What is recorded.** On Q's machine only, outside the repository: each typed answer; each fact the kit printed; for each fact one mark (kept, changed, left out); each fact the person had to add; the minutes each set took; each question the person did not understand, by its number; each question where they used their own words rather than an offered answer; and their three answers at the end, in the moderator's words.

**What is never recorded.** A real company's name, a real person's name, an email, an amount, a system's address, or anything the person calls confidential; and no sound, video or screen recording. If a person says something of that kind, the moderator leaves it out of the sheet, and deletes it from the kit's answer file at the end of the session. The answer files are deleted once the count (step M2) is written. Nothing of a session goes into the repository or the wiki but the counts.

**How the count of changed facts is made.** For each person and each set:

| Count | What it is |
| --- | --- |
| P | Facts the kit proposed |
| K | Facts kept as they stood |
| C | Facts the person changed |
| L | Facts the person left out |
| M | Facts the person had to add, because the reading missed them |
| Changed share | (C + L + M) ÷ (P + M) |

Each person's numbers are written down, and the median of the five. Also counted: questions not understood, questions answered in own words, and minutes per set. The question page [[five-person-test-what-is-measured-and-what-changes-the-plan]] holds the counts, and the rule that turns them into a decision.

**What the count decides.** How much checking the confirm screen needs: one list with "That is right", or a press for each fact, or the answer's words shown beside each fact. And whether a question, an offered answer or the model's instruction must change before step C1 of [[interviews]] is built. The numbers that decide are Q's to set before the test, on the question page.
