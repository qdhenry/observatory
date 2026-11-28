# Five proposals for Observatory

2026-11-27. Status: **accepted**. Q accepted all five ideas on 2026-11-27. They are in the live spec under "Five additions accepted on 2026-11-27" (revision 45). No implementation plan exists yet.

Reviewed against spec revision 37 and the live prototype, version 1795824716-eb84 (14 screens).

- Screens: https://claude.ai/artifact/Cf7sDN4P7JrupyggCotDqW (a Design canvas, private to Q)
- Copy of the screens: `project/`. Sources: `src/`. Tools: `tools/`. Measured results: `evidence/`.

## The gap

The spec describes one unit turning one process into a playbook, with a person approving each case on the Desk. The goal is larger: any existing business, however complicated, with any number of data sources and existing workflows, run by AI with people above the loop. Each idea answers one part of that sentence.

| # | Idea | Part of the goal | Gap in the spec | Screen |
|---|---|---|---|---|
| 1 | Watch first, then write | "no matter how complicated" | Describe a process (S2) starts from a blank page | `Xray` |
| 2 | One business language | "how many data sources" | Connections (S10) are governed one at a time; nothing joins them | `Language` |
| 3 | Run beside what you have | "what existing workflows" | The spec assumes each process starts fresh | `Handover` |
| 4 | Earn autonomy per kind of decision | "humans above the loop" | The Desk (S5) is one approval per case; autonomy is one ceiling per unit | `Desk`, `Autonomy` |
| 5 | Work map | "convert their company" | No view of all the work, or of what to hand over next | `WorkMap` |

## Evidence from a real business

Measured on the BPI Challenge 2019 log: purchase orders and invoices at a multinational, 251,734 order items, 1,595,923 events, one year. Script: `tools/analyze_bpi2019.py`. Results: `evidence/bpi2019-results.json`. The script's totals match the figures the dataset's publisher states (607 people, 20 batch users).

| Finding | Number | Supports |
|---|---|---|
| Distinct paths an order item took | 11,973 | Idea 1 |
| Share of items on the 5 commonest paths | 45% | Idea 1 |
| Paths needed to cover 95% of items | 1,426 (74 if order and repeats are ignored) | Idea 1 |
| After watching 30 days, later items on a path already seen | 91% (90 days: 92%) | Idea 1, and the spec's 30-day window |
| Steps done by batch jobs today | 10% of all steps; 99% of items are still touched by a person | Idea 3 |
| Items that left the commonest path | 57%, in 849 kinds; 17 kinds cover 80% | Idea 4 |
| Kinds seen in the first 30 days, as a share of later variations | 94%, about 180 later items per kind | Idea 4 (one answer per kind) |
| Variation by value | 46% in the lowest quarter, 69% in the highest | Idea 4 (levels per kind, not per process) |
| Invoiced items a person had to unblock | 26%, waiting 6 days at the middle | Idea 4 |

Limits. This is one company and one process with about 20,000 items a month. A unit with 250 items a month will see far fewer paths in 30 days. A "kind" here means "which extra steps happened", which only approximates "why a person was asked". The log has no approve-or-reject data, so it says nothing about rubber-stamping; that part rests on the research below.

## The five ideas

### 1. Watch first, then write

Observatory reads the records in the connected systems, read only, and shows the unit the paths its work really takes, who does each one, and how long it takes. The person's description stays, and is laid next to what happened. Each difference becomes a question with one-click answers. Draft rules are scored on recent cases they were not written from.

- It reads records, not people. Nothing is counted per person.
- Watching needs read access, approved as today. The access review (A12) still runs before a playbook is drafted.
- New next to what ships: scoring draft rules on held-out cases, and questions raised by the gap between words and records. Products that discover work from documents or screen recordings exist (UiPath Cartographer, Mimica, Skan).

### 2. One business language

When a connection is added, Observatory proposes which things it holds (vendor, invoice, order), matches the same vendor across systems, and asks a person only about uncertain matches. Each field has one source of truth. Hidden fields, access and definitions are set once per thing and apply in every system.

- Answers a question the Desk already contains: "have we worked with Halcyon before under another name?"
- Each step exists elsewhere (Microsoft Fabric IQ, Palantir, Tamr). One flow for operational records was not found.
- **Build or buy.** `aws/context-ontology-accelerator` was read at v0.3.11. Verdict: borrow from it, do not depend on it. It runs only on AWS with Bedrock, it never reads rows so it cannot match records, and it has no source-of-truth model. Worth copying: its matching steps (exact name, similarity recall, model rerank, then tiers where "ambiguous" goes to a person), its review states, and its re-scan diff against the last approved state.

### 3. Run beside what you have

Bring in what exists: the written procedure, the approval limits, the workflow already in the ERP. Each becomes rules that cite their source. Where the procedure, the old automation and people's behaviour disagree, Observatory asks. Each stage then moves one step at a time: the old way, Observatory watches, Observatory does it with the old way ready, old way retired. A stage can go back in one step.

- Automations Observatory did not build are listed on the Work map, with an owner.
- Staged takeover with a one-step return was not found in shipping products. Shadow modes and agent registries are common.

### 4. Earn autonomy, one kind of decision at a time

Three changes that depend on each other.

**A level between "act with approval" and "act and report".** The standard scale of automation (Parasuraman, Sheridan and Wickens, 2000) has ten levels. Level 5 is "executes that suggestion if the human approves". Level 7 is "executes automatically, then necessarily informs the human". The spec has both. It skips level 6: "allows the human a restricted time to veto before automatic execution". The proposal adds it as **Act unless stopped**.

**Levels per kind of decision, moved by evidence.** Each kind of decision (a rule plus a band of cases) sits at its own level. People set what it takes to move up, and it steps down at once on a bad outcome. "150 in a row with no miss" means 95% sure it is wrong less than 2% of the time. Quality control has moved inspection levels this way since MIL-STD-105: tighten after 2 of 5 lots fail, relax after 10 pass.

**A Desk of decisions, not cases.** Cases that are alike are grouped. One answer covers the group, and the person chooses its reach: just these, these and any like them for 30 days, or from now on. After Observatory acts alone, people check a random sample without seeing its answer first.

**Measure whether the review is real.** A person left only to monitor cannot stay effective "for more than about half an hour" (Bainbridge, 1983). The EU AI Act, Article 14(4)(b), asks overseers to stay aware of "automation bias". So the unit sees how long approvals take and how often they change anything. Approvals that are fast and always yes stop counting as evidence. Some spot checks are past cases shown again, as airport screening does.

- Novelty: time-outs that auto-approve are common (ServiceNow, Zapier). Evidence-based levels ship for document reading (Hyperscience) but were not found for agent decisions. Known-answer checks and review-quality measures are common in data labelling and were not found for agent approvals.

### 5. Work map

One organisation page. Every kind of work found, sized by people's hours, marked by who does it now, with a ranked list of what to hand over next and one number over time: decisions asked of people per 100 cases.

- Ranked lists of automation ideas are common (UiPath Automation Hub). A map of found and live work by measured autonomy was not found.

## What would change in the spec, if accepted

| Kind | Addition |
|---|---|
| Screens | S14 What your team already does (replaces S2 step 1 as the default). S15 Business language. S16 Work map. Playbook gains two pages: Handover, How far it acts alone. S5 Desk is redesigned. |
| Autonomy levels | Add "Act unless stopped" between "Act with approval" and "Act and report". Levels apply per kind of decision. The unit ceiling stays. |
| Records | Observed path. Business object, field, match, conflict. Imported source. Stage handover. Kind of decision, with level and evidence. Standing answer (scope, expiry). Hold window. Spot check. External automation. |
| Services | Record reading for discovery. Record matching. Sampling. Evidence and level changes. |

## Decisions

Decided by Q on 2026-11-27.

| # | Question | Decision |
|---|---|---|
| 1 | Which ideas go into the spec? | All five. |
| 2 | Is "Act unless stopped" allowed for money? | Yes, under a ceiling the org admin sets per unit. |
| 3 | Who may give an answer that lasts "from now on"? | Any approver. This differs from the recommendation (the unit lead) and from Q23, where the unit lead accepts rule changes. |
| 4 | May review quality be shown per person? | No. Per unit only. Each person may see their own. |
| 5 | Are people told that some spot checks are past cases? | Yes, always, before they start. |
| 6 | How long does Observatory watch before it drafts? | Until new paths stop appearing, with 30 days as the floor. A user can force the drafting of rules earlier and make them active. |
| 7 | Business language: build or borrow? | Build in Rust. Borrow the AWS project's matching steps and review states. |

Two follow-ups, also decided by Q on 2026-11-27:

- A forced draft skips only the watching period. It still goes through rehearsal and shadow before it acts on real work.
- A Desk answer that lasts "from now on" is rehearsed on the last 30 days before it takes effect, whoever gave it.

## Rebuild and check

```
python3 docs/proposals/five-ideas/tools/build_boards.py docs/prototype docs/proposals/five-ideas/src docs/proposals/five-ideas/project
```

On 2026-11-27 these screens were added to the live prototype, so `docs/prototype/` now already contains them and the edits. The build command above is kept as a record: it needs the prototype as it was before that date (git history has it). The build copies the existing screens from `docs/prototype/` and applies the edits listed in `src/patches.json`. It stops if an edit no longer matches, so it is safe to run after the live prototype changes.

`tools/add_to_app.py` adds screens 15, 16, 17, 3b and 3c to the unified app from the same sources. It also replaces the app's Desk with the redesigned screen 5 and removes the Desk slide-out, makes Unit home list the Desk's decisions, and shows the playbook as Live on all three of its pages (Q's decisions of 2026-11-28). It ran on 2026-11-28, after the onboarding build, on the app as committed in `7d5da99`.

To view locally, save the Design type's `artifact-type/dc-runtime.js` as `project/support.js` (ignored by git) and serve `project/`. `tools/check_boards.js` then checks every proposed screen in light and dark, at 1440 and 390 wide: console errors, text size, contrast and overflow. Result on 2026-11-27: 24 of 24 pass.

## Sources

- Parasuraman, Sheridan and Wickens (2000), IEEE Trans. SMC Part A 30(3), 286-297, Table I.
- Bainbridge (1983), "Ironies of Automation", Automatica 19(6), 775-779.
- Regulation (EU) 2024/1689, Article 14(4)(b).
- MIL-STD-105E (1989), sections 4.7 and 4.8; ISO 2859-1.
- Hofer and Schwaninger (2005), on threat image projection in X-ray screening.
- van Dongen, Boudewijn (2019): BPI Challenge 2019. Version 1. 4TU.ResearchData. https://doi.org/10.4121/uuid:d06aff4b-79f0-45e6-8ec8-e19730c248f1 (CC BY 4.0).
- Not used: other 4TU logs whose terms exclude commercial use.
