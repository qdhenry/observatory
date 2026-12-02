# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

Q confirmed on 2026-11-27 that Observatory ships as a desktop app and in the browser from day one, with one design language across both. Both are built from the same NSH app in `app/`. It does not adapt its design language per operating system.

## Users

**Primary user: the unit operator.** Confirmed by Q on 2026-11-27. A non-technical person in a business unit, such as Accounts Payable. They describe a process in plain words, edit the playbook that results, rehearse it, and work the Desk. They are not a developer and do not think in flows, nodes or code.

Secondary users, as the spec lists them:

- **Approver:** answers approvals and questions on the Desk.
- **Unit lead:** watches the unit's numbers, accepts learning suggestions, proposes changes to skills and agents.
- **Org admin:** governs access, limits, data connections, skills, plugins, agents and logs across every unit.
- **All activity viewer:** anyone an admin grants the role to, scoped by unit, with sensitive context hidden by role.

When a screen serves more than one of these, the unit operator's needs win.

## Product Purpose

Observatory is a self-hosted platform for AI-native business operations. A business unit describes a process in plain words. Observatory turns it into rules that AI agents run. Every run is logged, explainable and governed by an admin.

Success for the first release means one unit can run one process end to end: describe it, rehearse it on past cases, take it live, answer what it asks on the Desk, and read a receipt for every run.

## Positioning

Q confirmed these three claims on 2026-11-27, ranked in this order:

1. **Plain words in, governed rules out.** A non-technical person describes a process as they would brief a new hire. Observatory reads it back as When, If, Then, Unless sentences, rehearses them on past cases, and only then lets them run.
2. **Every run is explainable.** Each run leaves a plain-language receipt, a technical trace and an audit record. An admin governs what agents may reach and do.
3. **Self-hosted.** Observatory runs on the customer's own servers, so data and agent activity stay in their network.

## Operating Context

- Screens are organised by business unit. One Organization menu holds the pages that cover every unit: All activity, Logs, Data connections, Skills, plugins and agents, and Admin.
- A playbook moves through four lifecycle stages: draft, rehearsal, shadow, live. A draft cannot touch real work.
- People work in three places most: the playbook editor (authoring), the Desk (answering what waits on a person), and receipts (reading what happened).
- Unit home and All activity both answer "what needs me right now" first. Healthy things are one line each. Only what needs attention starts open.
- Customers install Observatory on their own servers. People sign in with the customer's own single sign-on, or with a local account and a passkey.
- The working example in the spec and prototype is vendor invoices in Accounts Payable. It is illustration only. No customer or customer system is named yet.

## Capabilities and Constraints

The functional spec in `docs/spec/functional-spec.md` is the detailed record, with every screen, feature, record and open question. It is a draft for validation. It marks each behaviour as Decided, Shown or Inferred. Treat Inferred behaviour as an open question, not as a requirement.

**Decided constraints that shape every surface:**

- Top navigation, no left sidebar. Slide-outs, not modals. A slide-out is one panel deep.
- Light theme by default, with a dark theme.
- Destructive confirmations appear inline.
- Global search opens as a panel under the navigation, with full keyboard control.
- An icon never stands alone without a label or an accessible name. Each icon has one meaning.
- Motion shows flow and activity only. With the reduced-motion setting, only a gentle fade remains.
- At most one short line under a page title. Long explanations move to tooltips or fold away.
- All activity can pause and stop a run or a process. It cannot edit, retry or reroute.
- Nothing changes a rule, skill or limit without a person. Every change is logged.

**Technical constraints:**

- The back end is Rust. The front end is NSH (https://nsh.dev), written in TSX and styled with Tailwind classes and theme tokens. Text must sit inside a `<Text>` element.
- Nothing in the prototype has been checked against a real NSH build.

**Terminology.** Use these words and no synonyms: unit, playbook, rule, stage, case, run, Desk, receipt, rehearsal, shadow, skill, plugin, agent, data connection, All activity, Learning, setup, interview, setup checklist, sample unit.

**Decided by Q on 2026-11-27 for the first release:**

- Observatory will ultimately be an open-source project. A new company onboards through a series of initialization steps and interviews that configure Observatory for its business.
- On a phone, the Desk and receipts work. Authoring and admin are desktop first. This answers spec question Q13.
- The desktop app supports macOS only. Other desktop users use the browser.
- Of the five additions accepted on 2026-11-27, four are in the first release: business language, watch first then write, autonomy earned per kind of decision, and the work map. Running beside the existing workflow is not.
- The intent for the first release is in `intent/first-release/intent.md`.

**Decided by Q on 2026-11-28 for setup and onboarding** (details in `docs/proposals/onboarding/README.md`):

- The person who installs Observatory becomes the first org admin and sets it up. They can hand any interview to someone else. There is no separate setup role.
- Setup has ten steps and ends when the first process can start. The org admin's own part takes under 1 hour.
- An interview asks one plain question at a time. It shows what it understood, and a person confirms it. People type, attach documents or import people from the directory. There is no voice input in setup.
- Interview answers are claims. They are marked "said in interview" until the records confirm them.
- Interview answers are kept in full and linked to the facts drawn from them. An org admin can blank out a passage.
- A company with no vault can use the open-source vault the install adds. A company with no single sign-on can use local accounts with passkeys. The two ways to sign in can mix.
- A marked sample unit lets a company look around before it connects real systems.
- The licence is Apache 2.0.
- Observatory installs with one command that starts containers. The first release supports Anthropic and any service that speaks the OpenAI API.
- An interview can be redone later. Its answers are kept as long as audit records.
- The emergency admin account needs its passkey and a code from the recovery kit.
- The recovery kit also holds a copy of the bundled vault's unlock key, because nothing else can open that vault if the server's key file is lost. It must be kept offline.
- An install needs a real hostname and a certificate that browsers trust, because passkeys and single sign-on do not work without them. It gets a free public certificate by itself when it can. Otherwise the company supplies its own. One machine can try Observatory at localhost.
- If the first org admin loses their passkey, a command on the server gives a one-time code to register a new one.
- The first org admin may use a synced passkey, one that the phone or computer backs up and copies to the person's other devices. The audit log records whether it is. Q decided this on 2026-11-30.
- The macOS app signs in through the browser. Until that is built, Observatory works in the browser only.
- Setup fits companies of 20 to 500 people in 2 to 15 units. Screens are in English; answers can be in any language.

**Not decided:**

- When the repository becomes public.
- The remaining open questions in the spec's register.
- The app id. `app/nsh.json` still has the generated id `com.example.observatory`.

**Not in the first build:** standing goals.

## Brand Commitments

- The product name is **Observatory**. It is a Bespoke Agentics product.
- The voice is plain language for non-technical readers: short sentences, everyday words, no jargon. The product says what it did and why. It raises a question for each gap and does not guess.
- The Bespoke Agentics design system in `docs/prototype/ds/` is a **starting point only**. Q confirmed this on 2026-11-27. The prototype borrowed it for speed. Observatory may get its own visual identity, so that design system is evidence and not a commitment.

## Evidence on Hand

- Functional spec: `docs/spec/functional-spec.md` (live version linked in `docs/README.md`).
- Claude Design prototype, 22 screens and the unified app: `docs/prototype/`. Was "13 screens" until 2026-12-02: the folder holds 22 screen files, which `docs/README.md` lists, beside the unified app and the navigation component.
- Design system tokens the prototype uses: `docs/prototype/ds/`.
- Proposal material: `docs/proposals/five-ideas/`.

Absences that future work must not fabricate:

- No customers, testimonials, case studies, benchmarks, pricing or press exist.
- Every name, vendor and number in the prototype is sample data.
- No logo or other brand asset for Observatory is in the repository. Since 2026-12-01 the browser app has a page icon, `app/assets/icon.png`: a plain mark of the project's own drawing, a white ring and dot on the theme's primary colour. It is not a logo, and the macOS app keeps the system's icon until there is one.
- The app in `app/` has its setup shell (the theme, the wording) and four forms: step 1, where a person types the setup code; step 2, where the first person gives their name, work email and the company's name and makes a passkey; the sign-in, with a field for a recovery code when the server asks for one; and the reset, where a person types a reset code and makes a new passkey. A signed-in person can sign out. The page after step 2 is finished for this version: it says that the first two steps of setup are done, that the vault comes with a later version, and how to come back. The macOS app shows one notice, which points to the browser and names no address. The later steps of setup, from the vault on, are not built. Was "The screens after step 2 are placeholders whose forms are not built" until 2026-12-01, the last change of that day. Was "and two forms: step 1, where a person types the setup code, and step 2, where the first person gives their name, work email and the company's name and makes a passkey. The sign-in and the screens after it are placeholders whose forms are not built" until 2026-12-01, later that day. Was "and one form: step 1, where a person types the setup code. The other screens of setup, step 2's account and passkey among them, are placeholders whose forms are not built" until 2026-12-01. Was "has only its setup shell: the theme, the wording, and placeholder screens for setup's steps, whose forms are not built" until 2026-11-30, and "still the NSH starter counter. No Observatory screen is built" until 2026-11-29.

## Product Principles

1. **Plain words first.** If a unit operator would not say it to a new hire, the product does not say it to them.
2. **Prove it before it runs.** Nothing acts on real work until it has been rehearsed on past cases and a person has approved it.
3. **Show what needs a person.** Lead with what is waiting on someone. Keep healthy things quiet.
4. **Explain every action.** Each run can be read as a receipt, traced step by step and found in the audit trail.
5. **A person decides.** Observatory suggests and asks. It never changes a rule, a limit or an access grant by itself.

## Accessibility & Inclusion

Observatory must meet **WCAG 2.2 AA**. Q confirmed this on 2026-11-27. The spec already decides these points inside that standard:

- All text has a contrast of at least 4.5 to 1 against its background, in the light and dark themes.
- No text is smaller than 12px, except uppercase labels at 11.5px.
- Search, slide-outs and tooltips work fully from the keyboard. Tooltips open on hover, keyboard focus and tap.
- The reduced-motion setting stops travelling and sliding motion.
- No icon appears without a label or an accessible name.
