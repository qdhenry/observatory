# Observatory wiki schema

## Purpose

This wiki is the source of truth for how Observatory is being built: the plans, the decisions and
their reasons, the work that was done, and the documentation of the system. Observatory is a
self-hosted platform for AI-native business operations, with a Rust back end and an NSH front end.
Agents read the wiki before they work and update it in the same change as the work. The block in
`AGENTS.md` at the repository root says how.

Three kinds of material stay outside the wiki because each has its own home and its own rule. The
wiki points to them and does not copy them:

- `intent/` — one `intent.md` per change. Only Q sets `Status: accepted`. See [[intent-first-release]].
- `docs/spec/` and `docs/prototype/` — dated copies of the spec and the prototype. The live versions
  on claude.ai are the source of truth. See [[design-sources]] and [[functional-spec]].
- `PRODUCT.md` — confirmed product facts for design work. See [[product-facts]].

## Vault layout

- Profile: project
- Grouping folder: none
- Scope key: project
- Page folders: plans/, decisions/, work/, docs/, components/, questions/, meetings/
- Platforms: none
- Default target platform: none
- Org section: none

Every page's `project` value is `observatory`.

## Page types

Each type has a template in `_schema/templates/`. A key's allowed values are the `# a|b|c` comment
on that key in the template. That comment is the only place the values are declared.

| Type | Records | Folder |
|---|---|---|
| plan | Work to be done: goal, approach, steps, verification, and the outcome once closed | `plans/` |
| decision | A choice and its reasons: context, options weighed, consequences | `decisions/` |
| work-item | A piece of implementation that was done: what changed, references, how it was verified, deviations from the plan | `work/` |
| doc | Documentation: architecture, how-to, runbook, reference, onboarding | `docs/` |
| component | One part of the system: purpose, responsibilities, interfaces, dependencies | `components/` |
| question | Something not yet settled, and what it blocks | `questions/` |
| meeting | A meeting's outcomes, decisions and action items | `meetings/` |

## Frontmatter common to every page

`title`, `type`, `project`, `created` (ISO date the page was first written; never changed), `updated`
(ISO date of the last substantive edit), `sources` (the files, commits or URLs the page draws on),
`related` (a list of `[[wiki-links]]`), `tags`. `status` is the lifecycle value where a type has one.
Do not use `date`, `source` or `status-color`.

## How pages relate

- A plan names the intent it serves and the spec section it implements, as the project's rules
  require, and links the decisions it rests on.
- Each work item links the plan step it carries out.
- A decision links the plans it affects. Only Q accepts a decision: a decision an agent writes is
  `proposed` until Q accepts it.
- A question links what it blocks. The spec's open-question register is tracked as question pages
  tagged `spec-register`; when the spec is exported again, update those pages from the new register.
- Links go both ways.

## Lifecycle rules

- A page is updated, not replaced. When a value changes, the old value stays beside it as
  `was X until <date>`.
- A decision that is reversed gets a new page whose `supersedes` names the old page, and the old
  page's status becomes `superseded`.
- A closed plan keeps its steps and gains an Outcome.
- A behaviour the spec marks as Inferred is an open question, not a requirement.
- All names, vendors and numbers taken from the prototype are sample data. Do not record them as facts.

## Naming

Kebab-case file names with `.md`. ISO 8601 dates. One page per subject. Spec register questions are
named `spec-qNN-<subject>`.

## Operations

- Agents keep the wiki current as they work; the `AGENTS.md` block lists what to write and when.
- `/wiki:query '<question>'` answers from the wiki and cites its pages.
- `/wiki:ingest-document '<path>' '<type>'` files a document, email or spec.
- `/wiki:lint` checks the wiki's health. `/wiki:site` builds a browsable copy.

Every operation appends one entry at the end of `_log.md`:

```markdown
## YYYY-MM-DD — <operation> — <one-line summary>

<short prose or bullets: pages created and updated, notes>
```

`<operation>` is the command name without its prefix (`wiki-init`, `ingest-document`, `query`,
`lint`, `wiki-site`) or, for a hand edit, the kind of change (`plan`, `decision`, `work`, `docs`).
Always append at the end. Never prepend, and never use a table.

## Quality standards

- Valid frontmatter on every page, with values from the templates' lists.
- Every page is reachable from `_index.md`.
- No broken `[[wiki-links]]`.
- Every fact on a page is stated in the source the page cites.
- No secret's value appears on any page.
