# Wiki Activity Log

> Every wiki operation, oldest first. Each entry is appended at the end as a heading section:
> `## YYYY-MM-DD — <operation> — <summary>`, followed by a short body.

## 2026-11-28 — wiki-init — Vault initialized (project profile)

- Created: `_schema/SCHEMA.md`, 7 templates, `_index.md`, `_log.md`
- Seeded: 1 plan (from `plans/onboarding-flow.md`), 2 decisions (from the two proposal records), 4 doc pages that point to the intent, `PRODUCT.md`, `docs/README.md` and the spec, and 35 questions (33 from the spec's register at revision 97, 2 from the first-release intent)
- No component pages: both parts of the system are still scaffolding
- Installed the wiki-first block in `AGENTS.md`; `CLAUDE.md` loads it and now names `wiki/plans/` for plans
- Originals were not changed. `plans/onboarding-flow.md` is now duplicated by the wiki's plan page

## 2026-11-28 — plan — onboarding-flow: phase 1 step 4 updated from the source plan

- `plans/onboarding-flow.md` changed after the wiki copy was taken: the unified app's Desk is now the redesigned screen 5. The plan page carries the new text and keeps the old one as history.
- Checked the two other sources changed at the same time (`docs/proposals/five-ideas/README.md`, `docs/README.md`): the wiki pages do not copy the parts that changed.

## 2026-11-28 — work — Unified app: the five ideas' screens and the redesigned Desk

- Created: `work/unified-app-five-ideas-and-desk.md`, `questions/desk-slide-out-f2-in-spec.md`
- Updated: `plans/onboarding-flow.md` (step 4 links the work page), `_index.md`

## 2026-11-28 — plan — onboarding-flow: the wiki page is now the only copy

- Q decided on 2026-11-28 that the wiki copy stays. `plans/onboarding-flow.md` was removed from the repository; git history keeps it.
- Links to the plan in `docs/README.md`, `docs/proposals/onboarding/README.md`, `intent/first-release/intent.md` and `plans/README.md` now point to the wiki page.

## 2026-11-28 — decision — Q reviewed the open points: F2 dropped, sign-in test changed, intent accepted

- Updated: `questions/desk-slide-out-f2-in-spec.md` (answered: drop F2), `decisions/setup-and-onboarding-decisions.md` (the 12 smaller points are reviewed; the sign-in test now needs only the org admin's own sign-in), `work/unified-app-five-ideas-and-desk.md` (two follow-ups done), `_index.md`
- Outside the wiki: the spec is at revision 117, the prototype at version 1795891044-0b68, and `intent/first-release/intent.md` is `Status: accepted`.

## 2026-11-28 — plan — Phase 2 planned: install and claim

- Created: `plans/install-and-claim.md` (draft), `decisions/install-and-claim-decisions.md` (accepted: Q's six decisions), `decisions/install-and-claim-technical-choices.md` (proposed: fifteen choices), `questions/nsh-passkey-user-activation.md`, `questions/nsh-cli-on-linux-ci.md`, `questions/recovery-kit-and-the-vault-unlock-key.md`
- Updated: `plans/onboarding-flow.md` (phase 2 links the detailed plan; the vault moved from step 2.1 to 3.1; step 3.5 added for the macOS app's sign-in; step 3.3 no longer asks for a second person; the where-it-stands table), `_index.md`, `docs/functional-spec.md` and `docs/design-sources.md` (spec revision 119), and the `related` lists of six pages
- Outside the wiki: the spec gained decisions O18 to O20 and two failure cases (revision 119); `PRODUCT.md` and the licence rule in `CLAUDE.md` record Q's decisions.
- Research behind the plan was done the same day: NSH 0.7.2 documentation, the Web Authentication Level 3 recommendation, Apple's passkey documentation, OpenBao, Caddy and crates.io.

## 2026-11-28 — decision — Q approved the phase 2 plan and answered six open points

- Updated: `plans/install-and-claim.md` (approved), `decisions/install-and-claim-technical-choices.md` (accepted, all fifteen), `questions/recovery-kit-and-the-vault-unlock-key.md` (answered: the kit holds a copy of the unlock key), `decisions/setup-and-onboarding-decisions.md` (three later decisions: company name at step 2, the recovery kit, the priorities of J1 to J15), `plans/onboarding-flow.md` (step 3.1 no longer blocked), `work/unified-app-five-ideas-and-desk.md` (the playbook is Live on all three pages), `_index.md`
- Outside the wiki: the spec is at revision 123 and the prototype at version 1795893426-a03f.

## 2026-11-28 — work — Licence check in the gate (phase 2, step A1)

- Created: `work/licence-check-in-the-gate.md`, `questions/zlib-licence-for-foldhash.md`, `questions/licence-texts-in-what-we-ship.md`, `questions/security-advisories-check.md`
- Updated: `plans/install-and-claim.md` (A1 ticked and linked; notes at A4 and F1 on crates outside the licence list; one risk and three open questions added), `decisions/install-and-claim-technical-choices.md` (the gate also needs Python 3.11 or newer), `decisions/install-and-claim-decisions.md` (decision 5 is enforced), `plans/onboarding-flow.md` (the where-it-stands table), `questions/repository-public-date.md` (related), `_index.md`
- Outside the wiki: `deny.toml`, `THIRD-PARTY-NOTICES.md`, `scripts/check_licences.py` and its self-test are new; `scripts/lint.sh`, the CI workflow, `README.md` and `CLAUDE.md` changed.
- Research behind it was done the same day: cargo-deny 0.22.2 (documentation, source and trial runs), the MPL-2.0 text and Mozilla's questions and answers, and a trial of the licence list against the crates the plan names.

## 2026-11-28 — decision — Q answered three questions on dependencies: zlib, licence texts, security advisories

- Created: `decisions/dependency-licences-and-advisories.md` (accepted)
- Updated: `questions/zlib-licence-for-foldhash.md`, `questions/licence-texts-in-what-we-ship.md` and `questions/security-advisories-check.md` (all answered), `plans/install-and-claim.md` (A4 is not blocked; B3 gains the licence texts; the open questions list), `decisions/install-and-claim-decisions.md`, `decisions/install-and-claim-technical-choices.md`, `work/licence-check-in-the-gate.md`, `_index.md`
- Outside the wiki: `deny.toml`, the rule in `CLAUDE.md` and the self-test of the licence check name the zlib licence.

## 2026-11-28 — work — Security advisories: a daily CI job

- Created: `work/security-advisories-ci-job.md`
- Updated: `work/licence-check-in-the-gate.md` (the install steps moved into a script), `_index.md`
- Outside the wiki: `.github/workflows/advisories.yml` and `scripts/ci-install-cargo-deny.sh` are new; `deny.toml` gained an `[advisories]` table; `.github/workflows/rust.yml`, `README.md` and `CLAUDE.md` changed.

## 2026-11-28 — question — GitHub starts no workflow run for the repository

- Created: `questions/github-actions-startup-failure.md` (open, P1)
- Updated: `work/licence-check-in-the-gate.md` and `work/security-advisories-ci-job.md` (verification after the push: a container run from commit `32b564f` passed; GitHub's own runner is not verified), `plans/install-and-claim.md` (the open questions list), `_index.md`

## 2026-11-28 — question — The CI startup failure is the GitHub account's billing

- Updated: `questions/github-actions-startup-failure.md` (answered: GitHub's message names failed payments or the spending limit; Q clears it), `plans/install-and-claim.md`, `work/licence-check-in-the-gate.md`, `work/security-advisories-ci-job.md`, `_index.md`

## 2026-11-28 — decision — Q paused CI on GitHub

- Created: `decisions/ci-paused-on-github.md` (accepted)
- Updated: `plans/install-and-claim.md` (verification, one risk, the open questions list), `questions/github-actions-startup-failure.md`, `work/licence-check-in-the-gate.md`, `work/security-advisories-ci-job.md`, `decisions/dependency-licences-and-advisories.md`, `_index.md`
- Outside the wiki: Actions is disabled for the repository in GitHub's settings, and both workflows are disabled. The workflow files are unchanged. `CLAUDE.md` and `README.md` say that CI is paused.

## 2026-11-29 — work — Server skeleton (phase 2, step A3)

- Created: `work/server-skeleton.md`, `components/observatory-server.md`, `decisions/server-skeleton-choices.md` (proposed: ten choices, waiting for Q)
- Updated: `plans/install-and-claim.md` (A3 ticked and linked; a note at B2 on the time a container gets to stop), `decisions/install-and-claim-technical-choices.md`, `decisions/ci-paused-on-github.md` (related), `_index.md`
- Outside the wiki: the server crate gained its command line, settings, routes, error type, logs and stop; the workspace gained its first third-party crates; the gate's suppression check became a script with tests; `README.md` and `CLAUDE.md` describe the new commands and conventions.
- Research and testing behind it: a trial program proved the web library under the lint rules; a separate testing agent attacked the server in two rounds and found nine defects, all fixed.

## 2026-11-29 — decision — Q keeps the server skeleton's ten choices proposed

- Updated: `decisions/server-skeleton-choices.md` (still proposed; Q is asked again before step F1), `plans/install-and-claim.md` (a note at F1), `work/server-skeleton.md`, `components/observatory-server.md`, `_index.md`

## 2026-11-29 — question — Passkey trial through NSH: works in Chrome and Safari; Q drops Firefox from the trial

- Updated: `questions/nsh-passkey-user-activation.md` (answered for Chrome and Safari; Firefox not tried, by Q's decision), `plans/install-and-claim.md` (A2 ticked with a note; the risk and the open-question lines), `_index.md`
- Outside the wiki: nothing. The trial was a throwaway NSH app outside the repository, run by Q with Touch ID.

## 2026-11-29 — question — Does the first release support Firefox? Q decides later

- Created: `questions/firefox-in-the-first-release.md`
- Updated: `plans/install-and-claim.md` (related, open questions), `questions/nsh-passkey-user-activation.md`, `_index.md`

## 2026-11-29 — work — Database and the gate (phase 2, step A4)

- Created: `work/database-and-the-gate.md`, `decisions/database-choices.md` (proposed: 60 choices in seven groups; Q reviews them before step D), `components/database.md`, `components/back-end-gate.md`, `questions/audit-record-where-it-came-from.md`, `questions/where-the-reset-code-is-stored.md`, `questions/where-the-passkey-ceremony-state-lives.md`, `questions/where-sign-in-wrong-tries-are-counted.md`
- Updated: `plans/install-and-claim.md` (A4 ticked and linked; notes at A5, B2, B3, C1, C2, D1 to D4 and G1; verification, two new risks and two updated ones, and the open questions), `components/observatory-server.md` (the `db` module, its crates, the environment, known issues), `decisions/install-and-claim-technical-choices.md` (choices 3 and 8 built), `decisions/install-and-claim-decisions.md` (decision 4 built), `decisions/server-skeleton-choices.md` (dated notes on choices 1 and 6, found and not decided), `decisions/ci-paused-on-github.md` (the stand-in container is Linux for arm64 on Q's Mac; x86-64 is owed to the first run on GitHub's runner), `questions/spec-q16-one-organisation-per-install.md` (the schema holds one organisation, the spec's default), `work/server-skeleton.md`, `work/licence-check-in-the-gate.md`, `work/security-advisories-ci-job.md`, `plans/onboarding-flow.md` (the where-it-stands table), `_index.md`
- Q's decisions of 2026-11-29: the test code may drop its own test databases; the step's choices stay proposed until before step D.
- Verification: the full gate passed on Q's Mac and in an `ubuntu:24.04` container on Linux for arm64. x86-64 is not proven: an x86-64 container on the Mac runs under an emulator, where two older tests of step A3 fail for reasons of the emulator.
- Outside the wiki: the server crate gained its first migration, the `db` module and 72 database tests; the gate gained `scripts/with-test-database.sh`, its helper and its self-test; `scripts/gate-in-linux.sh` is new; `scripts/lint.sh`, a test helper in `tests/binary.rs`, the CI workflow's comments, `README.md` and `CLAUDE.md` changed.

## 2026-11-29 — decision — Q accepts the server skeleton's ten choices, with two corrections

- Updated: `decisions/server-skeleton-choices.md` (accepted; choice 1 now says our own code reads no environment variable, choice 6 names step C2 for the database check), `plans/install-and-claim.md` (notes at A3 and F1), `work/server-skeleton.md`, `components/observatory-server.md`, `_index.md`
