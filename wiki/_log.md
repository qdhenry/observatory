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

## 2026-11-29 — question — Q answers what an audit record holds in phase 2; the sealed chain waits

- Created: `questions/when-the-audit-chain-is-sealed.md`
- Updated: `questions/audit-record-where-it-came-from.md` (answered), `plans/install-and-claim.md` (related, open questions), `_index.md`

## 2026-11-29 — work — Audit log (phase 2, step A5)

- Created: `work/audit-log.md`, `decisions/audit-log-choices.md` (proposed: 40 choices in five groups; four are Q's own decisions of 2026-11-29 and decided), `questions/when-old-audit-events-are-removed.md`, `questions/removing-a-person-named-in-the-audit-log.md`, `questions/a-person-acting-in-no-role.md`
- Updated: `plans/install-and-claim.md` (A5 ticked and linked; the C1 note no longer says C1 adds the index; notes at C1, C2, D1 to D4 and G1, and one for every later migration; the G1 note names `tests/database/support.rs`; one risk; related; the open questions), `components/database.md` (the audit log after migration 2: columns, rules, triggers, function, index, the type `person_role`; the rights list of 54 lines and the rights of types; what the rule cannot stop; lines that A5 made out of date kept beside their new values), `components/observatory-server.md` (the module `audit`; details hold no free text), `decisions/database-choices.md` (dated rows under choices 4, 5, 15, 17, 28 and 40), `decisions/install-and-claim-technical-choices.md` (choice 8 completed), `questions/when-the-audit-chain-is-sealed.md` (event ids have gaps and are not in the order of commit; a live reader needs a lock or a mark of what is visible), `questions/audit-record-where-it-came-from.md`, `questions/where-sign-in-wrong-tries-are-counted.md` (the index exists), `questions/spec-q20-audit-records-system-logs-traces.md`, `questions/spec-q07-roles-fixed-set-organisation-define.md`, `work/database-and-the-gate.md`, `plans/onboarding-flow.md` (the where-it-stands table), `decisions/ci-paused-on-github.md` (A5's gate ran in the container too; x86-64 owed), `docs/functional-spec.md` and `decisions/setup-and-onboarding-decisions.md` (related links only, so that links go both ways), `_index.md`
- Verification: the full gate passed on 2026-11-29 on Q's Mac and in an `ubuntu:24.04` container on Linux for arm64, with the same counts: 104 database tests (30 on the audit log), 75 unit tests, 4 doc tests. x86-64 is not proven, as for A4.
- Review: a second agent reviewed the step on its own and ran the plan's check itself. It found nine defects and several points to weigh; all were fixed or decided, each fix with a test that fails without it. Two points could not be done as asked: a `Name` made only at build time, and must-not-compile examples pinned to error codes.
- Outside the wiki: the server crate gained `migrations/0002_audit_log.sql`, the module `audit` and 30 database tests; the tests of the rights cover types; `sqlx` gained its feature `json` (`Cargo.lock` unchanged).

## 2026-11-29 — work — Audit log (step A5): migration 3 makes every trigger fire ALWAYS; the review's nine defects recorded

- Updated: `work/audit-log.md` (the defect found while the record was written and its fix; the review's nine defects and where each decided point is; the builder's gate run on the Mac after the fix; a marked place for the final run on both machines), `components/database.md` (migration 3; every trigger and rule fires ALWAYS, and a later migration makes its own ALWAYS in the same file; what `replica` still turns off, and who may set it; the known issue kept beside its fix), `components/observatory-server.md` (the third migration), `plans/install-and-claim.md` (A5 note and check; the note for later migrations), `decisions/audit-log-choices.md` (choice 17 fixed, and its row under "Weigh these most"; choices 27, 29 and 36 name the rights of types, the five rules for what the types never write, and the time on `Recorded`), `decisions/database-choices.md` (a dated row under choice 15: fixed), `work/database-and-the-gate.md`
- Verification: the builder's run of the gate on Q's Mac after the fix gave 107 database tests (was 104), 75 unit tests and 4 doc tests. The final run on both machines is still to come.
- Outside the wiki: `migrations/0003_triggers_always_on.sql` and `tests/database/triggers.rs` (3 tests) are new; `src/db.rs` lists three migrations; `tests/database/setup.rs`, `audit.rs`, `rights.rs` and `main.rs` changed.

## 2026-11-29 — decision — Q drops the 15-minute limit on wrong setup codes, and allows the Open Font License for fonts

- Created: `decisions/setup-code-wrong-try-limit.md`, `decisions/open-font-licence-for-fonts.md`
- Updated: `decisions/install-and-claim-technical-choices.md` (choice 7), `plans/install-and-claim.md` (notes at C1 and F1, related), `decisions/dependency-licences-and-advisories.md` (related), `_index.md`
- Outside the wiki: `CLAUDE.md` names the allowance for fonts in its licence rule.

## 2026-11-29 — work — Setup codes and the claim routes (phase 2, steps C1 and C2)

- Created: `work/setup-codes-and-claim.md`, `decisions/claim-choices.md` (proposed: 50 choices in six groups; one is Q's own decision of 2026-11-29, [[setup-code-wrong-try-limit]]), `questions/claim-tickets-are-never-removed.md`
- Updated: `plans/install-and-claim.md` (C1 and C2 ticked and linked; the Approach's limit of 5 in 15 minutes kept as a dated old value; the C2 check finished in D1; notes at D1, D2, E1 and F2), `components/observatory-server.md` (the admin commands and exit statuses; `public_address` and `[database]`; the routes with their JSON; the 13 error codes; the claim cookie; `/readyz`; the `Host` and `Origin` checks; two log lines; `serve --local` without a database; the environment variables now read; known issues, old values kept), `components/database.md` (migration 4; the list of rights has 55 lines, was 54; the server uses the database; the actions written; the rules that become error codes), `decisions/server-skeleton-choices.md` (dated notes: the public address came in C2; `serve --local` answers 503 at `/readyz`; seven new codes), `decisions/setup-code-wrong-try-limit.md` (built), `decisions/install-and-claim-technical-choices.md` (choices 7 and 9 built), `_index.md`
- Verification: on 2026-11-29 the full gate passed on the merged branch `integrate-b-c-f1`, on Q's Mac and in an `ubuntu:24.04` container on Linux for arm64, with the same counts: 115 unit, 152 database, 22 `binary`, 29 `http`, 32 `settings`, 9 `serve`, 1 `panic`, 4 `panic_process` and 4 doc tests of the server. x86-64 is not proven.
- Review: a second agent attacked a running server. Its worst finding, a try that the client cancelled was checked but never counted, is fixed with the rest in `be48192`. The review's report is not in the repository; its count and numbers are as the coordinator relayed them.

## 2026-11-29 — work — The host tool (phase 2, steps B1 and B2)

- Created: `work/host-tool.md`, `decisions/host-tool-choices.md` (proposed: 49 choices in six groups), `components/observatory-cli.md`, `questions/docker-variants-the-install-supports.md`, `questions/server-route-to-the-internet.md`
- Updated: `plans/install-and-claim.md` (B1 and B2 ticked and linked; "three containers" kept beside "four services"; the outside calls of the install; the hostname checked when it is given; notes at B3: the order of the start, the guard on the passwords, the server's health probe, serving the web app, the licence texts, and the local trial's `127.0.0.1`), `decisions/install-and-claim-technical-choices.md` (choices 1, 4 and 11 built; choice 11's passwords belong to the server's user), `components/database.md` (the install's database container), `questions/spec-q03-ai-models-selfhosted-install-use.md` (related only), `_index.md`
- Found while this record was written: the local trial's front serves `http://127.0.0.1`, where the server answers `wrong_host`, because `public_address` is `http://localhost`. Recorded at B3 and in [[observatory-cli]]; not fixed, because this work changes no code.
- Verification: the same gate run: 138 unit tests of the host tool, 3 of the built program, 2 with the real tools. The merge and the Linux run found a flaky test of the ports and a conversion of a file mode that clippy refused on Linux only; both fixed on the branch, not committed when this was written.

## 2026-11-29 — work — The app's shell (phase 2, step F1)

- Created: `work/app-shell.md`, `decisions/app-shell-choices.md` (proposed: 37 choices in six groups; the fonts are Q's own decision, [[open-font-licence-for-fonts]]), `components/app.md`, `questions/company-name-before-sign-in.md`, `questions/text-spacing-in-nsh.md`, `questions/dev-server-for-the-app.md`
- Updated: `plans/install-and-claim.md` (F1 ticked and linked; verification; three new risks and two answered; the open questions), `questions/nsh-cli-on-linux-ci.md` (answered: yes), `components/back-end-gate.md` (thirteen steps, was nine; what the gate needs and what a first run downloads; the Linux script's additions; the gate's result), `decisions/install-and-claim-technical-choices.md` (choice 10 built), `decisions/open-font-licence-for-fonts.md` (built), `questions/licence-texts-in-what-we-ship.md` (the file must cover the fonts and NSH's runtime), `decisions/ci-paused-on-github.md` (the run in the container; new crates owe a check of advisories by hand), `plans/onboarding-flow.md` (the where-it-stands table), `_index.md`
- Verification: the same gate run: 93 app tests with `nsh test app`, `nsh check app`, and the check of the generated types with its self-test of 25.
- Review: a second agent, in a real browser, found 13 defects, three of them failures of accessibility; all fixed in `0f6d6f4`. The gap of text spacing cannot be fixed in the app: [[text-spacing-in-nsh]], whose evidence describes two screenshots that will not last.

## 2026-11-29 — docs — Links both ways, and the repository's own pages

- Updated with related links only, so that links go both ways: `work/audit-log.md`, `work/database-and-the-gate.md`, `decisions/audit-log-choices.md`, `decisions/database-choices.md`, `decisions/dependency-licences-and-advisories.md`, `decisions/install-and-claim-decisions.md`, `questions/nsh-passkey-user-activation.md`, `questions/repository-public-date.md`, `docs/product-facts.md`. Some of these gaps were older than this work.
- Outside the wiki: `CLAUDE.md` (the state of the repository; the layout with `crates/observatory-cli`, the app's files and the new scripts; the gate's new needs and `./scripts/gate-in-linux.sh`; how to regenerate the types; `serve --local` without a database; conventions for a new error code, a new API type and a migration's trigger or rule), `README.md` (the same, in its own form), `PRODUCT.md` (the line that said `app/` is the starter, with its old value kept).

## 2026-11-29 — work — Three faults of the host tool fixed: the local trial's `127.0.0.1`, the download of the images on every route, and stale comments

- Updated: `components/observatory-cli.md` (the local trial's front serves `localhost` alone and sends `127.0.0.1` and `[::1]` there, with the file's text; what every route says about the images; the tests, 139 unit and 3 with the real tools; three known issues marked fixed, each with its old wording), `decisions/host-tool-choices.md` (choice 45 and its row under "Weigh these most", old wording kept; a dated note on choice 20), `plans/install-and-claim.md` (the note at B3 marked fixed, old wording kept; a note that every route names the download), `work/host-tool.md` (a new section, "Faults found while this record was written", with the three fixes and how they were verified; the deviation on outside calls and the follow-up, old wording kept; refs)
- Verification: the full gate passed on Q's Mac. A real Caddy container on `127.0.0.1:18081` and `[::1]:18081` ran the file that `observatory install --local --port 18081` wrote: `localhost` reached a stand-in for the server, the two addresses got 302 to `http://localhost:18081` with the same path, other names got no answer. The container was removed.
- Outside the wiki: `crates/observatory-cli/src/templates.rs`, `src/install.rs`, `src/install/tests.rs`, `src/lib.rs`, `tests/real_tools.rs`, `tests/golden/local/Caddyfile`; in the server's crate, comments in `src/db.rs`, `src/settings.rs` (and the name of one test), `tests/binary.rs` and `tests/database/program.rs`.

## 2026-11-29 — question — Q: a visitor who is not signed in does not see the company's name

- Updated: `questions/company-name-before-sign-in.md` (answered), `_index.md`
- Outside the wiki: nothing yet. Step E1 builds the answer of `GET /api/v1/setup` to this rule.

## 2026-11-29 — work — Where setup stands, and the session module (phase 2, step E1)

- Created: `work/setup-state.md`, `decisions/setup-state-choices.md` (proposed: 39 choices in five groups; the company's name is Q's own decision of 2026-11-29, [[company-name-before-sign-in]]), `questions/how-a-server-says-setup-is-finished.md`, `questions/reading-the-setup-state-is-no-use-of-the-session.md`, `questions/local-trial-cookies-shared-across-ports.md`
- Updated: `plans/install-and-claim.md` (E1 ticked and linked; the Resuming table's last row; notes at D1, D2, D3, D4, F5 and G1; verification of check 2.4 and of secrets; a risk; the open questions), `components/observatory-server.md` (the route `GET /api/v1/setup` with the JSON of its four rows; the modules `session` and `cookie`; the claim ticket's shared cookie; known issues, old values kept), `components/database.md` (migration 5; the trigger `session_use` writes the later time; the list of rights unchanged at 55 lines), `components/app.md` (the generated setup state replaces the proposal; the name only when signed in; the landings, with the vault page for no open step and a problem for impossible first steps; the "finished" screen gone; what a real install shows), `questions/company-name-before-sign-in.md` (built), `_index.md`
- Verification: one test per row of the landing table on the server, in `tests/database/resume.rs` (21 tests). On the E1 branch, by the coordinator's report: 173 database, 133 server unit and 100 app tests. The gate's result on the joined branch is in the B3 entry below.
- Review: a second agent found two defects, both fixed in `bde6bf8`: one byte that is not ASCII in any cookie hid both of the server's cookies (the claim ticket since C2), and a claim that committed between the route's reads gave an answer that never existed. The review's report is not in the repository; its findings are as the coordinator relayed them.

## 2026-11-29 — work — The images, the web app and the start of the install (phase 2, step B3)

- Created: `work/images-and-start.md`, `decisions/images-and-start-choices.md` (proposed: 53 choices in seven groups), `components/deploy.md`, `questions/licences-of-the-nsh-runtime.md`, `questions/server-image-pinned-by-the-host-tool.md`, `questions/install-proven-on-x86-64.md`
- Updated: `plans/install-and-claim.md` (B3 ticked and linked; the note on the one-off container corrected with a dated note; the expiry in UTC in "What the company runs"; the `deploy/` row of the parts; notes at B4, B5, D1 and F2; verification of the gate and check 2.1; three risks; the open questions), `components/observatory-cli.md` (the start step by step, with each failure sentence and what a rerun does; `--images`, `--accept-earlier-data`, Ctrl-C; `status` and `setup-code`; `reset-admin` still not built; the images under tags of Observatory's own with five ids each and `pull_policy: never`; the server's health check; Compose 2.20.2, was 2; known issues, old values kept), `components/observatory-server.md` (the setting `web_app` and every rule of serving the web app with its header values; the commands `healthcheck` and `status`), `components/back-end-gate.md` (fourteen steps, was thirteen: two self-tests under "Licences" and the step "The images file"; building the image is not part of the gate; the gate's result; the two faults of the Linux run), `components/database.md` (the install starts the database), `components/app.md` (the server serves the app; what the licence file covers), `questions/licence-texts-in-what-we-ship.md` (built, with its limits), `questions/dev-server-for-the-app.md` (partly settled: an install gives the app on its own origin; hot reload still needs a proxy), `_index.md`
- Verification: on 2026-11-29 the full gate passed on the joined branch `integrate-b3-e1`, on Q's Mac and in an `ubuntu:24.04` container on Linux for arm64, with the same counts: 613 cargo tests, 9 in the step of the generated types, 100 app tests, 215 self-tests of the scripts. A real local install on Q's Mac reached the setup page in about 15 seconds; in a browser at 1440 and 390 points, light and dark, it landed on step 1, and after the printed code on step 2. x86-64 is not proven.
- Review: a second agent ran five real local installs and found, by the coordinator's count, 4 main defects and 10 smaller ones, all fixed in `246b0e4`. The joining agent fixed defects in `deploy/html_to_text.py` and `deploy/merge_images.py` and gave both self-tests (`51bb3a2`). The Linux run found two more faults, fixed on the branch: `scripts/check_licence_texts.py` ran cargo outside the repository, and seven tests of the host tool failed as root.
- Found while this record was written, not fixed, because this work changes no code: text in the code that is out of date (the first line of `install.rs`, the sentence about the images on every route, a `sudo` hint in `running.rs`, the help of `build.sh` and `test-install.sh`, a comment in `probe.rs` and one in the Dockerfile). Listed in [[images-and-start]], [[observatory-cli]] and [[deploy]].

## 2026-11-29 — docs — Links both ways for steps B3 and E1, and the repository's own pages

- Updated with related links only, so that the eleven new pages' links go both ways: `work/host-tool.md`, `work/app-shell.md`, `work/setup-codes-and-claim.md`, `work/database-and-the-gate.md`, `work/licence-check-in-the-gate.md`, `decisions/host-tool-choices.md`, `decisions/claim-choices.md`, `decisions/app-shell-choices.md`, `decisions/database-choices.md`, `decisions/audit-log-choices.md`, `decisions/install-and-claim-technical-choices.md`, `decisions/dependency-licences-and-advisories.md`, `decisions/open-font-licence-for-fonts.md`, `decisions/ci-paused-on-github.md`, `plans/onboarding-flow.md`, `questions/claim-tickets-are-never-removed.md`, `questions/server-route-to-the-internet.md`, `questions/repository-public-date.md`, `questions/github-actions-startup-failure.md`. A duplicate link in `components/observatory-server.md` removed.
- Outside the wiki: `CLAUDE.md` (the state of the repository; `deploy/` and the new scripts in the layout; commands to build, to try an install and take it down, and the install test; conventions: a new MPL-2.0 crate needs `deploy/about.toml` too, one-line field docs on exported types, the rules of sessions, migrations that replace a trigger), `README.md` (the same, in its own form).

## 2026-11-29 — docs — Fixed the faults found while steps B3 and E1 were recorded

- Updated `components/observatory-cli.md`: the sentence about the images now depends on `--images` ("The install downloads the pinned Caddy and PostgreSQL images from Docker Hub, over the internet, unless this server has them already." or "The install downloads no image: the images file holds every image that it needs."), with the old sentence kept; the known issue of three out-of-date texts is marked fixed, with its old wording; the question about earlier data and `sudo` stays open; the count of tests.
- Updated `components/deploy.md`: a build for another processor type downloads the pinned images with the new `deploy/fetch_image.py`, without the local Docker, because on Docker's older store of images a pull of the other type moved the local tags; the proof on Q's Mac; `compiled-crates.txt` in `SHA256SUMS`; the closing words of `build.sh` on `sha256sum --check --ignore-missing SHA256SUMS`; the whole `--help` of both scripts; the install test's Compose check by `OLDEST_COMPOSE`; two new self-tests; the known issues marked fixed, with their old wording.
- Updated `components/observatory-server.md`: the comment of `ANSWER_LIMIT` is fixed, with the old known issue kept; the 161-character line of `tests/database/rights.rs` is wrapped by hand.
- Updated `components/back-end-gate.md`: the two new self-tests in the step "The images file", the 22 tests of the licence texts' check, and the gate's result after the fixes (614 cargo tests, 237 self-tests of the scripts, 100 app tests).
- Updated `work/images-and-start.md`: its line of out-of-date texts says they were fixed later that day.
- Outside the wiki: `CLAUDE.md` names `fetch_image.py` among the helper scripts of `deploy/`.

## 2026-11-30 — work — The first account, made with a passkey (phase 2, step D1)

- Created: `work/first-account-with-a-passkey.md`, `decisions/first-account-choices.md` (proposed: 56 choices in seven groups; four rows are Q's own decisions), `decisions/first-account-decisions.md` (accepted: Q's three decisions of 2026-11-30 on a failed claim, synced passkeys and a lost answer), `questions/install-host-name-after-the-claim.md`, `questions/first-admin-after-the-claim.md`, `questions/invisible-characters-in-names-and-emails.md`
- Updated: `plans/install-and-claim.md` (D1 ticked and linked; C2's check met in full; a dated note on step 2's two requests in "How claiming works"; notes at D2, D3, D4, F3, F4 and G1; the OpenSSL risk answered, four new risks; verification of the gate, check 2.2 and secrets; the open questions), `components/observatory-server.md` (the two routes with their JSON, body limits and order of checks; nine error codes; the state between the requests and its rules; the claim's transaction, cookies and events; `serve` and `/readyz` compare the passkeys' host; the library's log lines off; known issues, old values kept), `components/database.md` (no migration; the stored passkey with its version mark and relying party; the account's id from the setup code's id; the rights unchanged at 55 lines; the two actions), `components/deploy.md` (the five MPL-2.0 crates in the licence file; no OpenSSL), `questions/where-the-passkey-ceremony-state-lives.md` (answered by the build, as proposed choice 24), `questions/a-person-acting-in-no-role.md` (D1's answer, proposed), `questions/claim-tickets-are-never-removed.md` (the claim removes none; `claimed_by_you` reads the ticket), `_index.md`
- Verification: as the coordinator relayed it, the full gate passed on the joined branch on Q's Mac and in the Linux container for arm64: 665 cargo tests, 13 in the step of the generated types, 179 app tests, 237 self-tests of the scripts. The final gate after the four small fixes of the same day is left as a marked placeholder in the two work pages and at the plan's two ticked steps, for the coordinator to fill.
- Review: two agents found six distinct defects, all fixed in `e420cce`. Their reports are not in the repository; the findings are as the coordinator relayed them.
- Found while this record was written, not fixed, because this work changes no code: the doc comment of `Action::InstallClaimed` in `src/audit.rs` leaves out the facts `backup_eligible` and `backed_up`.

## 2026-11-30 — work — Step 1 of setup, the setup code screen (phase 2, step F2)

- Created: `work/setup-code-screen.md`, `decisions/setup-code-screen-choices.md` (proposed: 32 choices in five groups), `questions/what-to-report-to-nsh.md` (eight gaps of NSH in one list)
- Updated: `plans/install-and-claim.md` (F2 ticked and linked, with `busy` in place of "too many tries"), `components/app.md` (step 1's screen: the field, each answer, the focus, "Try again" only where it helps, the shared reading, `TextField` and what NSH cannot give it, the token `primary-pressed`, the wording rules, what a real install shows; known issues, old values kept), `components/observatory-server.md` (how a typed setup code is read since the joining), `components/back-end-gate.md` (the gate's result after D1 and F2; `gate-in-linux.sh` from a worktree), `questions/text-spacing-in-nsh.md` and `questions/licences-of-the-nsh-runtime.md` (now items of the NSH list), `_index.md`
- Review: a third agent reviewed F2 in a real browser and found, by the coordinator's count, eight defects, all fixed in `b381fbe`. The joining (`a502764`) defined the reading of a typed code once, in `app/api/setup-code-reading.json`, and widened the server's reading to match the app's.

## 2026-11-30 — docs — Links both ways for steps D1 and F2, and the repository's own pages

- Updated with related links only, so that the nine new pages' links go both ways: `components/observatory-cli.md`, `work/app-shell.md`, `work/setup-codes-and-claim.md`, `work/setup-state.md`, `decisions/app-shell-choices.md`, `decisions/audit-log-choices.md`, `decisions/claim-choices.md`, `decisions/database-choices.md`, `decisions/install-and-claim-decisions.md`, `decisions/install-and-claim-technical-choices.md`, `decisions/setup-code-wrong-try-limit.md`, `decisions/setup-state-choices.md`, `decisions/ci-paused-on-github.md`, `questions/install-proven-on-x86-64.md`, `questions/nsh-passkey-user-activation.md`, `questions/where-the-reset-code-is-stored.md`, and the new pages among themselves.
- Outside the wiki: `CLAUDE.md` (the state of the repository: D1 and F2 exist, the first account through the API, step 2's screen still a placeholder; conventions for passkeys, the reading of a setup code, the wording rules and forms), `README.md` (the same, in its own form), `PRODUCT.md` (the absence of forms corrected, with the old value kept; Q's decision that the first org admin may use a synced passkey).

## 2026-11-30 — work — The final gate of steps D1 and F2, and the four small fixes

- Filled the four marked placeholders of the final gate, in `work/first-account-with-a-passkey.md`, `work/setup-code-screen.md` and at D1 and F2 of `plans/install-and-claim.md`: with the four small fixes in, the full gate passed on Q's Mac and in an `ubuntu:24.04` container on Linux for arm64, with 665 cargo tests, 13 in the step of the generated types, 179 app tests and 239 self-tests of the scripts (41, 52, 23, 20, 13, 16, 5, 25, 44 per file), as the coordinator relayed it. x86-64 is not proven.
- Recorded the four fixes, old wording kept beside the new: the host tool prints "works until the first account is made, and at most until <time> UTC" (was "works once, until <time> UTC"), and `scripts/test-install.sh` hides any printed code; after the claim, the host tool's and the server's sentences no longer send a person to a sign-in that is not built; `deploy/about.toml` has a table only for an MPL-2.0 crate that a shipped program compiles, and its self-test is split in two; the test database script ages leftover containers on Docker's clock, to the nanosecond, and removes nothing when Docker cannot tell its time.
- Updated: `work/first-account-with-a-passkey.md` and `work/setup-code-screen.md` (a section on the four fixes), `plans/install-and-claim.md` ("What the company runs", the note on `deploy/about.toml` at D1, the note at D4, a note at G2 that the copies of the spec and the prototype in `docs/` still say "works once" and stay as snapshots, the gate in Verification), `components/observatory-cli.md`, `components/deploy.md`, `components/back-end-gate.md` (Docker's clock; the gate's result; a known issue: the self-test's Ctrl-C tests fail in a background job without job control), `components/observatory-server.md` (the sentence of `admin setup-code`; the doc comment of `Action::InstallClaimed` fixed on 2026-11-30), `work/images-and-start.md`, `decisions/images-and-start-choices.md` (choices 39 and 42), `decisions/first-account-choices.md`.
- `questions/where-the-passkey-ceremony-state-lives.md` is `open` again, as other questions that rest on a proposed choice are: it is answered once Q accepts choice 24 of [[first-account-choices]]. Its index line and the plan's open questions follow.
- Outside the wiki: `CLAUDE.md`'s licence rule says that `deploy/about.toml` holds a table only for an MPL-2.0 crate that a shipped program compiles, and that the self-test checks both halves.

## 2026-12-01 — decision — A sign-in's options live in a signed cookie (Q's decision)

- Created: `decisions/sign-in-options-in-a-signed-cookie.md` (accepted by Q on 2026-12-01, with the four options that Q was given: the signed cookie, merge as built and record, a bigger store of 65,536, a rate limit per client address).
- Updated: `questions/where-the-passkey-ceremony-state-lives.md` (answered for the sign-in by this decision; step D1's options stay in the server's memory, as proposed choice 24; step D4 is still to decide; the status stays `open`).
- The finding behind it is as the coordinator relayed it: a flood of requests for a sign-in's options emptied the server's memory store of 4096, so nobody could sign in while it lasted. The review's report is not in the repository.

## 2026-12-01 — work — Sign in with a passkey and out again (phase 2, step D2)

- Created: `work/sign-in-and-out.md`, `decisions/sign-in-choices.md` (proposed: 52 choices in seven groups; rows 14 to 16 are Q's own decision), `questions/request-limit-at-the-front.md`, `questions/refusals-counted-once-an-account-has-two-passkeys.md`
- Updated: `plans/install-and-claim.md` (D2 ticked and linked; a dated note in "Sign-in and the emergency rule" on the five points where the build differs; notes at D3, D4, F4 and G1; three risks; the gate in Verification; the open questions), `components/observatory-server.md` (the four routes with their JSON and body limits; five error codes, 27 in all; a new section "Signing in and out" with the signed cookie, the order of a sign-in, the checks, the bounds and the events; the sessions' and the cookies' callers; the log line of a refused sign-in; `audit::count_on_within`; the two features of `webauthn-rs`; known issues, old values kept), `components/database.md` (no migration; what a sign-in reads and writes; four actions written since D2; the index's new use), `components/back-end-gate.md` (the gate's result at `369fdac`), `questions/where-sign-in-wrong-tries-are-counted.md` (D2's proposed answer; open until Q accepts choices 36 to 40), `questions/a-person-acting-in-no-role.md` (D2's answer, proposed), `questions/first-admin-after-the-claim.md` (what a person can do since D2 and F3), `questions/reading-the-setup-state-is-no-use-of-the-session.md` (not settled before D2; `GET /api/v1/me` is a use), `_index.md`
- Verification, as the coordinator relayed it and no more: the full gate passed on Q's Mac at `369fdac`, before the signed-cookie change, with 285 app tests and cargo tests of 173, 5, 3, 180, 24, 220, 29, 1, 4, 9, 33, 14, 1 and 3; at `8f4f9a5` the server crate's tests passed (183 unit tests, 24, 220 database tests, and the rest). Four marked placeholders, in double angle brackets, wait for the coordinator in `work/sign-in-and-out.md` and at D2 of the plan: the final gate, the Linux gate, the review of the signed-cookie change, and the check in a real browser.
- Reviews: two cold reviews of D2, on concurrency and on external boundaries. Their reports are not in the repository; the findings are as the coordinator relayed them.
- Found while this record was written: a further commit, `0aad729`, landed on the branch ("Refuse a sign-in whose options ended while it waited, and bring the generated type's comment up to date"). The pages describe the code with it in. No result of a run on it was relayed.
- Corrected, where the wiki and the code disagreed: `components/observatory-server.md` said that steps D2 and D4 can use `passkey::Ceremonies`, and D2 does not; its sessions table said that a sign-in calls `start` alone, and it also ends the browser's earlier session; `components/database.md` listed `account.emergency_sign_in` among the actions that later steps write, and D2 writes it for a refused emergency sign-in.
- Not decided in D2, though the plan's note asked: whether the pool logs SQL at `debug`. Recorded as still open in both component pages.

## 2026-12-01 — work — Step 2 of setup, the first account's screen (phase 2, step F3)

- Created: `work/account-screen.md`, `decisions/account-screen-choices.md` (proposed: 46 choices in five groups)
- Updated: `plans/install-and-claim.md` (F3 ticked and linked; a dated note in "The app" on the page host script; the joining choice on `claimed_by_you` recorded at F4), `components/app.md` (step 2's form: the order that keeps the press alive, each answer and the focus, what is kept of what was typed, the page's return; a new section on the page host script, its three names and eight outcomes; the grant in `app/nsh.json`; 27 sentences of error codes; the changed sentences of `busy` and `passkey_expired`, old wording kept; the generated types of the sign-in; known issues, old values kept), `questions/nsh-passkey-user-activation.md` (built on its answer), `_index.md`
- Verification, as the coordinator relayed it and no more: 285 app tests in the full gate at `369fdac`; `nsh test app` passed with 304 tests at `8f4f9a5`. Three marked placeholders, in double angle brackets, wait for the coordinator in `work/account-screen.md` and at F3 of the plan: the final gate, the Linux gate, and the check in a real browser.
- Review: one cold review of F3 for stuck states, with six findings, all fixed with tests by a further agent in `8f4f9a5`. Its report is not in the repository; the findings are as the coordinator relayed them.

## 2026-12-01 — docs — Links both ways for steps D2 and F3, and the repository's own pages

- Updated with related links only, so that the seven new pages' links go both ways: `components/observatory-cli.md`, `decisions/app-shell-choices.md`, `decisions/audit-log-choices.md`, `decisions/ci-paused-on-github.md`, `decisions/first-account-choices.md`, `decisions/first-account-decisions.md`, `decisions/install-and-claim-technical-choices.md`, `decisions/setup-code-screen-choices.md`, `decisions/setup-code-wrong-try-limit.md`, `decisions/setup-state-choices.md`, `questions/firefox-in-the-first-release.md`, `questions/install-proven-on-x86-64.md`, `questions/invisible-characters-in-names-and-emails.md`, `questions/what-to-report-to-nsh.md`, `work/app-shell.md`, `work/audit-log.md`, `work/first-account-with-a-passkey.md`, `work/setup-code-screen.md`, `work/setup-state.md`, and the new pages among themselves.
- Outside the wiki: `CLAUDE.md` (the state of the repository: D2 and F3 exist, the server signs in and out and answers `GET /api/v1/me`, step 2's screen is built, the app's sign-in screen is still a placeholder; the new files in the layout; two conventions, on the sign-in and on the page host script), `README.md` (the same, in its own form), `PRODUCT.md` (the app has two forms, with the old value kept).

## 2026-12-01 — work — The final gate, the review of the signed cookie and the browser check of steps D2 and F3

- Filled the marked placeholders in `work/sign-in-and-out.md`, `work/account-screen.md` and at D2 and F3 of `plans/install-and-claim.md`. On `0aad729`, the last commit of code, the full gate passed on Q's Mac and, through `scripts/gate-in-linux.sh`, in an `ubuntu:24.04` container on Linux for arm64, with the same counts: 304 app tests, 18 in the step of the generated types, and cargo tests of 173, 5, 3, 183, 24, 220, 29, 1, 4, 9, 33, 14, 1 and 3 per file. x86-64 is not proven.
- The review of the signed-cookie change found no way to forge, change or replay the cookie, and one defect of low severity at the end of the options' life, fixed in `0aad729` with a test. The fix was not reviewed again.
- In Chromium with a virtual authenticator, against a local install, step 2 made the first account through the page host script with no fault of the content security policy; then, through `fetch` from the page, the person signed out, signed in with the passkey, and a replay of the answer was refused. No passkey of a real device was used; Safari and Firefox were not tried.

## 2026-12-01 — decision — The emergency rule and the reset: Q's decisions of 2026-12-01

- Created: `decisions/emergency-rule-and-reset-decisions.md` (accepted by Q on 2026-12-01). Decision 1, of three options: refused emergency sign-ins are recorded up to 10 for one account in any 24 hours, the 10th saying that later ones are not recorded, and every one that passes is always recorded. Decision 2, of two options: a reset keeps the account's unused recovery codes. Decision 3: the design hook's rule `cramped-padding` is ignored for `docs/prototype/Live.dc.html`, a dated snapshot (`072b137`).
- Updated: `plans/install-and-claim.md` (check 2.3 reads "up to the cap of refused ones", with the old wording kept beside it).
- The findings behind decisions 1 and 2 are as the coordinator relayed them. The reviews' reports are not in the repository.

## 2026-12-01 — work — The emergency rule: recovery codes and the second proof (phase 2, step D3)

- Created: `work/emergency-rule.md`, `decisions/emergency-rule-choices.md` (proposed: 40 choices in five groups; choice 30 is Q's own decision, and choice 20 the coordinating session's, from the API contract)
- Updated: `plans/install-and-claim.md` (D3 ticked and linked; the nine points where "Sign-in and the emergency rule" differs from the build, old wording kept; a found-note for phase 3 under "Not in this phase": it calls `recovery::make_set`, records the event itself, and is the first way to turn `single_sign_on_works` on; check 2.3 in Verification; a risk; the open questions), `components/observatory-server.md` (the sign-in's table has eleven rows; the emergency rule as built; a new section "Recovery codes"; `recovery_code_wrong`, 31 error codes; `audit::count_by_a_visitor_on_within` and `recorded_in_request_within`; the log line of a sign-in refused for its code; known issues, old values kept), `components/database.md` (no migration; how a code is found by its salt; the events of an emergency sign-in), `questions/where-sign-in-wrong-tries-are-counted.md` (no wrong recovery code is counted; Q's cap), `questions/a-person-acting-in-no-role.md` (D3's answer, proposed), `questions/refusals-counted-once-an-account-has-two-passkeys.md` (a second count rests on the same lock), `_index.md`
- Verification, as the coordinator relayed it and no more: the builder ran `./scripts/lint.sh` in its worktree and reported that it passed. On the joined branch at `a7f3fbc` the full gate passed on Q's Mac: 456 app tests, 20 in the step of the generated types, and cargo tests of 179, 4, 3, 204, 24, 247, 30, 1, 4, 9, 33, 14, 1 and 3 per file. The Linux gate at `a7f3fbc` failed in one self-test of the test database script, on a busy machine. Three marked placeholders wait for the coordinator in the work page and at D3 of the plan: `see the entry below`, `see the entry below` and `see the entry below`.
- Reviews: one cold review of D3, on external boundaries, and a review of the fixes. Their reports are not in the repository; the findings are as the coordinator relayed them. The fixes are in `c22cacb` and `de82dd5`.
- The rule has run in tests only: nothing in phase 2 turns the setting on or makes a set of codes.

## 2026-12-01 — work — The reset of the first org admin (phase 2, step D4)

- Created: `work/reset-of-the-first-org-admin.md`, `decisions/reset-choices.md` (proposed: 47 choices in six groups; choice 34 is Q's own decision, and choice 13 the coordinating session's), `questions/reset-code-cancelled-after-30-wrong-tries.md`, `questions/host-name-change-through-the-host-tool.md`, `questions/reset-admin-on-an-install-written-before-the-reset-service.md`, `questions/reset-options-held-by-two-browsers.md`
- Updated: `plans/install-and-claim.md` (D4 ticked and linked; five services in "What the company runs", was four; four risks; the open questions), `components/observatory-server.md` (the command `admin reset-admin`; the two routes with their bodies and limits; three error codes; a new section "The reset of the first org admin" with the order of a request, the limit, the state, the transaction, the events and a renamed install; what `serve` and `/readyz` leave out of the check of the host; sessions; logs; known issues, old values kept), `components/observatory-cli.md` (`reset-admin` works: what it needs, runs and prints; the service `reset` and why it has no log; exit status 3 is gone; the sentences after the claim, old wording kept), `components/database.md` (migration 6, the table `reset_code`, its rights, times, rule of one, trigger and checks; 61 lines of rights, was 55; seven triggers, was six; the actions `account.reset` and `reset_code.wrong_try`), `components/deploy.md` (the service `reset` of the container file; the install test does not run `reset-admin`), `questions/where-the-reset-code-is-stored.md` (D4's proposed answer), `questions/where-the-passkey-ceremony-state-lives.md` (D4's proposed answer: the server's memory, keyed by the code's id), `questions/install-host-name-after-the-claim.md` (rename, then reset; proven on the server only), `questions/first-admin-after-the-claim.md` (what a person can do since D3, D4 and F4), `_index.md`
- Verification, as the coordinator relayed it and no more: the builder ran both gates in its worktree and reported that they passed; the gate at `a7f3fbc` as in the entry above. The observation of Docker's log driver on Docker 29.7.2 is the fix builder's. Three marked placeholders wait for the coordinator in the work page and at D4 of the plan.
- Reviews: two cold reviews of D4, on external boundaries and on concurrency, and a review of the fixes. Their reports are not in the repository. One finding is kept as a proposed choice and put to Q: a stranger can use up each reset code with 30 requests, and can see when a code is open.
- Corrected, where the wiki and the code disagreed: `components/observatory-server.md` and `CLAUDE.md` said that the install's host cannot change after the claim; since D4 it can, by one order. `components/observatory-cli.md` said that every service logs with the driver `local`; `reset` has none.
- Found while this record was written, not fixed, because this work changes no code: the crate documentation of the host tool (`crates/observatory-cli/src/lib.rs`) still says that the container file has four services.

## 2026-12-01 — work — The app's sign-in, the reset's screen and the sign-out (phase 2, step F4)

- Created: `work/sign-in-screen.md`, `decisions/sign-in-screen-choices.md` (proposed: 53 choices in six groups)
- Updated: `plans/install-and-claim.md` (F4 ticked and linked; the page host script's four names in "The app"; found-notes at F5, on "Signed in as …", Sign out and the fonts of the test entries, and at G1, on the paths to drive and the logs to search; the risk of no sign-in screen closed), `components/app.md` (new sections on the sign-in, the reset, who is signed in and the sign-out, and what the passkey flows share; the page host script's fourth name and ninth outcome; the grant of four names; 31 sentences of error codes; the changed sentences, old wording kept; 456 tests; known issues, old values kept), `questions/first-admin-after-the-claim.md`, `_index.md`
- Verification, as the coordinator relayed it and no more: the builder ran `./scripts/lint.sh` and reported that it passed, with 457 app tests, and took screenshots in Chromium against a faked server at 1440 and 390 wide, light and dark; the gate at `a7f3fbc` as above, with 456 app tests. Three marked placeholders wait for the coordinator in the work page and at F4 of the plan.
- Review: one cold review of F4 for stuck states, with no stuck screen and four defects, all fixed in `de82dd5`; the two-tab case of a reset is narrowed, and two devices at the same moment remain a stated limit. Its report is not in the repository.
- The fixes of `de82dd5` landed while this record was written. The pages describe the code with them in. No result of a run on that commit was relayed.

## 2026-12-01 — docs — Links both ways for steps D3, D4 and F4, the gate's page, and the repository's own pages

- Updated with related links only, so that the eleven new pages' links go both ways: 43 pages, among them the plan, the six component pages, the earlier work and choices pages that the new pages build on, and the questions that they answer or move; and the new pages among themselves.
- Updated: `components/back-end-gate.md` (the gate's result at `a7f3fbc`; a known issue: the self-test `test_ctrl_backslash_which_reaches_the_script_and_the_command` failed once in the Linux container, on a busy machine).
- Outside the wiki: `CLAUDE.md` (the state of the repository: D3, D4 and F4 exist, `reset-admin` works, the app's sign-in is built, and B4, B5, F5, G1 and G2 remain; the new files and migration 6 in the layout; the command for `reset-admin`; the conventions for the sign-in, recovery codes, the reset, the page host script's four names, and the one order by which the host may change), `README.md` (the same, in its own form), `PRODUCT.md` (the app has four forms and a sign-out, with the old value kept).

## 2026-12-01 — work — The final gates and the browser check of steps D3, D4 and F4

- Filled the marked placeholders in `work/emergency-rule.md`, `work/reset-of-the-first-org-admin.md`, `work/sign-in-screen.md` and at D3, D4 and F4 of `plans/install-and-claim.md`. On `de82dd5` the full gate passed on Q's Mac, and through `scripts/gate-in-linux.sh` in an `ubuntu:24.04` container on Linux for arm64: 480 app tests, 20 in the step of the generated types, and cargo tests of 179, 4, 3, 204, 24, 250, 30, 1, 4, 9, 33, 14, 1 and 3 per file. The Linux run before it, on `a7f3fbc` with the machine busy, failed in one signal self-test of the test database script; it did not come back. x86-64 is not proven.
- In Chromium with a virtual authenticator, against a local install: the first account through steps 1 and 2, a sign-out and a sign-in through the screens, and a reset with `observatory reset-admin` through the reset screen, then a sign-in with the new passkey. The logs held neither the setup code nor the reset code. The recovery code cannot be asked for in a real install in phase 2. No passkey of a real device was used; Safari and Firefox were not tried.
- Fixed after the record was written: the host tool's crate documentation (`crates/observatory-cli/src/lib.rs`) names five services, not four. `components/observatory-cli.md` says so.

## 2026-12-01 — work — What comes after step 2: the vault's page, the desktop notice and the page's icon (phase 2, step F5)

- Created: `work/what-comes-after.md`, `decisions/what-comes-after-choices.md` (proposed: 30 choices in five groups), `questions/app-tests-in-a-real-browser.md` (open: two real faults reached `main` unseen by the headless run of the app's tests).
- Updated: `plans/install-and-claim.md` (F5 ticked and linked, with what differs from the plan, how it was built and the check; found-notes at G1, on the vault page's new title and rows and on asserting only on "Sign out" and "Signed in as", and at G2, on `README.md` and the spec; the risk of screens that differ from the prototype; two new lines among the open questions), `components/app.md` (new sections on the vault's page, the desktop notice, the page's icon and the length of a line; the email field's rule; the contrast test with its pairs and its four closest values; the changed sentences, old wording kept; 507 tests by the builder's report; known issues, old values kept), `questions/what-to-report-to-nsh.md` (gap 9: an email field that is given a selection in a browser stops NSH's page for good), `_index.md`.
- Verification, as the coordinator relayed it and as the builder's measuring file says, and no more: 35 states at 1440 and 390 wide, light and dark, 140 shots; no page wider than its window, none of 456 targets under 44 points, texts of 14 to 32 pixels, the lowest text contrast 5.17. The builder ran `./scripts/lint.sh` in its worktree and reported that it passed, with 507 app tests. `nsh test app/setup/AccountScreen.test.tsx --target web`, by the coordinator: 69 of 78 passed on `main`, 75 on this branch. Three marked placeholders wait for the coordinator, `see the entry below`, `see the entry below` and `see the entry below`, in the work page and at F5 of the plan; the question page holds `see the entry below` too.
- Not on record, and said so in the pages: the result of a shot-by-shot comparison with screen 18 of the prototype; a cold review of the step.
- Found while this record was written, not fixed, because this record changes no code: at 1440 wide a problem's sentence runs 165 characters to a line, by the builder's own measuring file. The caps of this step cover a note and the line under a heading only. The measuring file's header counts 240 findings and lists 236; none is a fault of a screen.

## 2026-12-01 — docs — Links both ways for step F5, the pages it touches, and the repository's own pages

- Updated with a short dated note and links: `components/observatory-server.md` and `components/deploy.md` (the page names its own icon; `/favicon.ico` still answers 404; the packed site holds icon files), `components/back-end-gate.md` (the headless run passed two faults that a browser shows), `questions/how-a-server-says-setup-is-finished.md`, `questions/first-admin-after-the-claim.md`, `questions/text-spacing-in-nsh.md`.
- Updated with related links only, so that the three new pages' links go both ways: 16 pages, among them the work and choices pages of steps E1 and F1 to F4, `docs/product-facts.md`, and the questions and decisions that the new pages name.
- Outside the wiki: `CLAUDE.md` (the state of the repository: F5 exists, the vault's page is the finished page of phase 2, and B4, B5, G1 and G2 remain; `app/assets/` and `app/desktop/` in the layout; the convention for an email field in a browser; the command that runs the app's tests in a browser), `README.md` (the same, in its own form, old wording kept), `PRODUCT.md` (the page after step 2 and the desktop notice, with the old value kept; the icon, which is a plain mark and no logo).

## 2026-12-01 — work — The app's tests in a real browser, and the final gates of step F5

- Filled the marked placeholders in `work/what-comes-after.md`, `questions/app-tests-in-a-real-browser.md` and at F5 of `plans/install-and-claim.md`. The three tests that still failed in Chromium were faults of the tests: a probe of the focus that typed over selected text, and a test that leaned on the headless clock. Every test file of the app now passes in Chromium, 510 tests in all, and headless.
- A problem's sentence is held to 560 points wide on the problem screen and wherever a problem message is drawn; three tests hold it at 390, 1440 and 2560 points wide.
- On `9ebd973` the full gate passed on Q's Mac and, through `scripts/gate-in-linux.sh`, in an `ubuntu:24.04` container on Linux for arm64: 510 app tests, 20 in the step of the generated types, and cargo tests of 179, 4, 3, 204, 24, 250, 30, 1, 4, 9, 33, 14, 1 and 3 per file. x86-64 is not proven.
- Not on record: a comparison of the shots with screen 18 of the prototype by the coordinator. The builder was asked for it and reported its fixes, not a result; the coordinator looked at the vault page from a real install at both widths in both themes, and at one state of the reset at 390.

## 2026-12-02 — work — The browser test of the installed product (phase 2, step G1)

- Created: `work/browser-test-of-the-install.md`, `decisions/browser-test-choices.md` (proposed: 35 choices in five groups), `questions/logs-lost-at-a-second-install-run.md` (open: a second `observatory install --rewrite-files` makes every container anew, and their earlier logs are gone), `questions/browser-test-in-the-gate-or-with-the-install-test.md` (open: nothing runs the browser test unless a person runs the install test with it).
- Updated: `plans/install-and-claim.md` (G1 ticked and linked, with what differs from the plan, how it was built and the check; a note at B4 that its workflow file exists and has not run, so B4 stays unticked; three notes at G2, for the install guide, the spec and the repository's own pages; checks 2.1, 2.2, 2.4 and the secrets in Verification; two risks; three new lines among the open questions), `decisions/ci-paused-on-github.md` (a third workflow, "Install test", exists, has never run, starts with the first push to `main` once CI is on, and may take up to 60 minutes), `questions/install-proven-on-x86-64.md` (the browser test has run on arm64 only; the job for B4 exists; the command for a run by hand), `components/deploy.md` (the install test's new options and step 8, the code on no command line, the browser test, the Linux script, the workflow, the self-tests, known issues), `components/back-end-gate.md` (step 7 runs the browser test's self-test, 58 tests; a rename in `app/wording.ts` can fail it), `_index.md`.
- Verification, as the builder reported it on its branch at `7095c6f`, and no more: the self-test, 58 tests; the browser test on Q's Mac with Chrome 158, 38 checks, 32 values in 220 forms in none of 54 places; the workflow's command in an `ubuntu:24.04` container on Linux for arm64, with the same counts; `./scripts/lint.sh` and `./scripts/gate-in-linux.sh`. Three marked placeholders wait for the coordinator, for the install test with the browser test on the joined branch, the full gate and the Linux gate, each once in the work page and once at G1 of the plan.
- The work is dated 2026-12-01, as the builder's two commits are. The joining commit `45b342e` and this record are of 2026-12-02.
- Not on record, and said so in the pages: a run on GitHub's runner, a run on x86-64, a browser other than Chromium, and a passkey of a real device.
- Found while this record was written, not fixed, because this record changes no code: the browser test keeps its readings of the health check results by the name of their moment, and its four sign-ins share one name, so the readings after the first three are replaced before the search; and the test does not press the return key in step 2's first field or check `/favicon.ico`, which the plan's note of step F5 at G1 asked for. Fixed on 2026-12-02 (`3bfa6df`); see the entry "The final results of step G1" below.

## 2026-12-02 — docs — Links both ways for step G1, the pages it touches, and the repository's own pages

- Updated with a short dated note and links: `components/observatory-cli.md` (what the browser test saw of `install --rewrite-files`, `setup-code` and `reset-admin` in a real local install; the logs that a second run removes; `admin prepare` and `admin migrate` print nothing), `components/app.md` (the browser test presses by the words of `app/wording.ts`), `questions/app-tests-in-a-real-browser.md`, `questions/reset-admin-on-an-install-written-before-the-reset-service.md`, `questions/docker-variants-the-install-supports.md`, `work/what-comes-after.md`, `work/images-and-start.md`.
- Updated with related links only, so that the four new pages' links go both ways: 12 pages, `components/observatory-server.md`, `decisions/images-and-start-choices.md`, `decisions/reset-choices.md`, `decisions/sign-in-screen-choices.md`, `decisions/what-comes-after-choices.md`, `questions/firefox-in-the-first-release.md`, `questions/spec-q20-audit-records-system-logs-traces.md`, `work/account-screen.md`, `work/audit-log.md`, `work/reset-of-the-first-org-admin.md`, `work/setup-code-screen.md`, `work/sign-in-screen.md`.
- Nine related links that were missing before this step, found by a check of the changed pages, are added in both directions: `components/app.md` with `install-and-claim-technical-choices` and `invisible-characters-in-names-and-emails`, `components/back-end-gate.md` with `app-shell-choices` and `install-proven-on-x86-64`, `components/deploy.md` and `components/observatory-cli.md` with `install-and-claim-decisions`, `decisions/images-and-start-choices.md` with `repository-public-date` and `first-account-with-a-passkey`, and `work/images-and-start.md` with `first-account-with-a-passkey`.
- Outside the wiki: `CLAUDE.md` (the state of the repository: G1 exists, proven locally and not in CI, and B4, B5 and G2 remain; the browser test's places in the layout; what `--browser-test` and `--browser` need; the third workflow in the note on CI; two conventions: a field's or a button's words are also the names that the browser test presses, and a code or a token is never an argument of a command in a script), `README.md` (the same, in its own form, old wording kept).

## 2026-12-02 — work — The final results of step G1, and the three gaps of the browser test fixed

- Filled the marked placeholders in `work/browser-test-of-the-install.md` and at G1 of `plans/install-and-claim.md`. On the joined branch, on Q's Mac with Chrome 158, the install test with the browser test passed at `45b342e` (38 checks; none of 32 values, in 220 forms, in any of 54 places) and with the three fixes of `3bfa6df`, as the builder reported its run before the commit (41 checks; 22 readings of the health check results; none of 32 values, in 220 forms, in any of 62 places; none of 247 requests on 9 pages answered 404). The full gate passed on `3bfa6df` on Q's Mac and, through `scripts/gate-in-linux.sh`, in an `ubuntu:24.04` container on Linux for arm64: 510 app tests, 20 in the step of the generated types, the scripts' self-tests of 41, 52, 23, 20, 13, 16, 7, 62, 25 and 44 per file, and cargo tests of 179, 4, 3, 204, 24, 250, 30, 1, 4, 9, 33, 14, 1 and 3 per file. x86-64 is not proven.
- The three gaps that the record found are fixed in `3bfa6df`, and every place that said "not fixed" now says so, with the old wording kept: each reading of the health check results has a running number; the test presses the return key in "Your name" and in "Work email"; and it requires the page's declared icon, no request for `/favicon.ico`, and no request answered 404. The two new checks failed against a trial of the app from before step F5, which proves that they can fail.
- Updated: `work/browser-test-of-the-install.md` (41 checks, 62 self-tests, the three added checks, the results), `plans/install-and-claim.md` (G1's notes and check; the line on [[app-tests-in-a-real-browser]]), `decisions/browser-test-choices.md` (choices 36 to 38, a sixth group), `components/deploy.md`, `components/back-end-gate.md` (the gate's result on `3bfa6df`; `HEADINGS`), `components/app.md`, `questions/app-tests-in-a-real-browser.md`, `questions/browser-test-in-the-gate-or-with-the-install-test.md`, `work/what-comes-after.md`, `_index.md`. Outside the wiki: `CLAUDE.md` (the heading among the names that the browser test holds).
- Not on record: a run of `scripts/test-install-in-linux.sh` after the three fixes. Its last run was the builder's at `7095c6f` (passed, 38 checks).

## 2026-12-02 — work — The browser test in the Linux container after the three fixes

- `scripts/test-install-in-linux.sh` ran on `3bfa6df` in an `ubuntu:24.04` container on arm64, the build included, with the pinned Chromium 159.0.8154.34: the install test and the browser test passed. None of 32 values, in 220 forms, was in any of 62 places, and no request of the run's 9 pages answered 404 but the test's own for its marker. `work/browser-test-of-the-install.md` and G1 of `plans/install-and-claim.md` say so in place of "not run again". x86-64 is not proven.

## 2026-12-02 — docs — Six component pages checked line by line against the code (phase 2, step G2)

- Four agents read the code and each program's `--help`, and ran no test. Where a page and the code disagreed, the code is right; each old value is kept as "was … until 2026-12-02". 28 corrections:
- `components/observatory-server.md` (4): `tests/web_app.rs` has 14 tests, not 16, and `src/http/site.rs` 3 more; the module `audit` has six functions that read, not three; a probe prints one line on standard output and can end with status 1; `not_signed_in` stands before the three reset codes in `ERRORS`. Checked and held: every route, body limit and cookie, the 31 error codes and statuses, the 7 names of `RULES`, the 12 audit actions and the 2 always flagged, sessions, the claim ticket, the signed cookie, the passkey state, recovery codes, the reset, readiness, the web app's headers, the six migrations. Added: the settings' checks, the fields of every log line, stopping, four probe sentences.
- `components/observatory-cli.md` (6): a claimed install's last line names `observatory reset-admin`, not "that admin's passkey is the only way in" (`src/start.rs:107`); the question about earlier data comes between the checks of the project and the ports, not after the checks; Ctrl-C ends the tool with nothing written before step 5, not step 6; `tests/binary.rs` has 4 tests, not 5; the crate has 186 tests, 179 of them unit tests, not 181 and 173; the list of crates lacked `sha2`. Added: the templates and the twelve stored files by name, the questions' words, more failure sentences.
- `components/deploy.md` (1): `test_check_licence_texts.py` has 23 tests, not 21. Added: stage details, three pins, the install test's options, how a browser is found.
- `components/app.md` (9): the dark theme's lowest boundary contrast is a note's border, `primary` on `background`, 3.94, not `input` on `card`, 4.51; the test entries grant four names, not three; step 2's status line is under the button's row, not beside the button; a browser without passkeys is told at the press, not at once; the limit of 64 for a recovery code comes from `LONGEST_TYPED`, and `LONGEST_RECOVERY_CODE` sets `maxLength` to 256; a problem's sentence is capped at 560 points; the three tests that failed in a real browser are fixed since `9ebd973`; 510 app tests in 16 files, not 507; the page host script makes or asks for one passkey at a time. Added: every file of `app/` named, the wording rules in full, `nsh test <file> --target web`.
- `components/database.md` (4): a setup code has the check `…_used_or_cancelled` too; `reset_code_change` also refuses a change of the id; `admin reset-admin` compares the migrations as well; `serve` uses `db::connect_lazily`. Added: every column, rule, index and type. Checked and held: thirteen tables, 61 lines of rights, seven triggers each enabled ALWAYS.
- `components/back-end-gate.md` (4): 23 tests of the licence texts' check, not 22; 44 of the database script, not 43; `cargo fmt` has no `--locked`; the gate checks only that the Compose plugin answers. Added: each missing tool's sentence, the ten self-test files, the three workflows, worded as switched off.
- Faults found in the code and not fixed, because the step changes no code: `work/the-record.md` lists each with its file and line.

## 2026-12-02 — work — A work item for step A2, the passkey trial through NSH

- Created: `work/passkey-trial-through-nsh.md`, from `questions/nsh-passkey-user-activation.md`. Step A2 had no work item; the plan's note at G2 of 2026-11-29 said every step had one. The page adds no fact that the question does not hold.
- Updated: `plans/install-and-claim.md` (A2 links it).

## 2026-12-02 — docs — The install guide

- Created: `docs/install-guide.md` (how-to): what is needed, getting the files, `observatory install` with every option, check and failure's fix, the files and which are secrets, the outside calls, the address and the first setup code, steps 1 and 2 in the browser, coming back and signing in, `status`, `setup-code`, `reset-admin` and the reset with what it removes and keeps, the emergency rule as it is in phase 2, `--rewrite-files`, changing the host name, the logs, taking an install down, a local trial, `scripts/test-install.sh --browser-test` as the proof, and "What is not proven yet".
- Written from `crates/observatory-cli/src/cli.rs`, `deploy/build.sh`, `app/wording.ts` and the checked component pages. No command of it was run. The steps of the host name change through the host tool are a reading of the code.
- One disagreement found: the plan's note at B5 says `sha256sum --check SHA256SUMS`; `deploy/build.sh` prints it with `--ignore-missing`, and the guide follows the script.

## 2026-12-02 — docs — The spec's changes after phase 2, as a proposal

- Created: `docs/proposals/spec-changes-after-phase-2/README.md` (outside the wiki; status proposed) and its pointer `docs/spec-changes-after-phase-2.md`. Section by section of the spec: the present words from the copy of revision 123, the proposed words, the wiki page behind each, and whether Q accepted that choice or it is proposed. The live spec and the copy in `docs/spec/` are unchanged.
- Updated: `docs/functional-spec.md` and `docs/design-sources.md` point to it.
- Not checked: whether the live spec has changed since revision 123.

## 2026-12-02 — docs — Phase 2: what waits for Q

- Created: `docs/phase-2-open-points.md`: steps B4 and B5 with what each needs from Q, the sixteen decision pages with the status `proposed` (722 rows by the index's counts), the open questions of phase 2 ranked by what they block, and what is not proven.

## 2026-12-02 — plan — Phase 2: step G2 ticked, the Outcome written, and the onboarding plan brought up to date

- `plans/install-and-claim.md`: G2 ticked with its Done note; the Outcome filled as of 2026-12-02 (what exists, checks 2.1 to 2.4 and each step's own check, what differs from the plan and why, what is left, what is not proven). The plan is not closed: B4 and B5 are open. Its status is unchanged.
- `plans/onboarding-flow.md`: phase 2 recorded as built except for B4 and B5, and not ticked; the line on the code no longer says that the host tool cannot start an install or that `app/` has placeholder screens; a note on how checks 2.2 and 2.3 read as built.

## 2026-12-02 — work — The record (phase 2, step G2)

- Created: `work/the-record.md`: what the step did, every correction, and every fault found in the code with its file and line.

## 2026-12-02 — docs — Links both ways for step G2, three corrections, and the repository's own pages

- 119 `related` lines added, so that each page that a new page links also links back.
- `docs/intent-first-release.md`: said that the intent's status was draft on 2026-11-28; Q accepted it that day, as the intent's first line says.
- `_index.md`: five new pages, 142 in all (was 137); the lines of the two plans and the six components.
- Outside the wiki: `CLAUDE.md` ("State of the repository": every step but B4 and B5 is done; where the install guide, the open points and the proposal are) and `README.md` (the same, and a row for `docs/proposals/`). `PRODUCT.md` is unchanged: no confirmed fact changed. Its line "13 screens" in "Evidence on Hand" is out of date against `docs/README.md` (22 screens and the unified app), and was left for a change that Q confirms.

## 2026-12-02 — work — The faults that the record found in the code: 19 fixed, one left

- `work/the-record.md`: the section "Faults found in the code, not fixed" is now "Faults found in the code: 19 fixed on 2026-12-02, one not", with one line for each on what was done; the rule for `sudo` in a sentence of the host tool, and its tests; two follow-ups marked done. Not fixed: the comment of migration 2, which cannot be edited.
- Code: the host tool decides on `sudo` in one function, `needs_sudo`, and the check of the project counts the other folder's owner; the test of the help reads every option from clap; the contrast test pins the lowest pair of each theme (3.94 in the dark one); each comment that was behind the code says what the code does.
- `components/observatory-server.md`, `observatory-cli.md`, `app.md`, `back-end-gate.md`, `database.md`: each known issue of 2026-12-02 that is fixed says so, with its old words kept; the host tool's count of tests is 189 (was 186).
- Outside the wiki: `docs/README.md` lists the proposal `docs/proposals/spec-changes-after-phase-2/`; `PRODUCT.md` says 22 screens (was 13).
- `components/back-end-gate.md`, "Known issues": a database test that failed once under load in the Linux container, with its fix (the test sends a busy try again), and the container's name resolution faults of that day.

## 2026-12-02 — plan — Phase 3, keys and sign-in: a draft plan and the questions it raises

- Created: `plans/keys-and-sign-in.md`, status `draft`. It covers steps 3.1 to 3.5 of the onboarding plan in 33 lettered steps (A1 to G2) after a step P0 that is Q's, with a check, an estimate, what each step needs from earlier steps and what it needs from Q; a section "What phase 2 leaves for this phase"; what can run side by side; and what it could not check. Nothing is built, and no code changed.
- Created, thirteen questions, each with its options, what the code and the intent imply, a recommendation marked as Claude's, and the steps it blocks: `licences-of-what-phase-3-adds`, `vault-versions-and-how-the-bundled-vault-unlocks`, `who-starts-and-looks-after-the-vault`, `recovery-kit-shown-once`, `single-sign-on-libraries-and-saml-in-the-first-release`, `sign-in-test-and-turning-single-sign-on-on`, `single-sign-on-people-accounts-roles-and-sessions`, `directory-import-source-and-scope`, `how-an-invite-link-reaches-a-person`, `second-passkey-for-one-account`, `model-provider-keys-the-live-test-and-what-leaves-the-server`, `macos-app-link-scheme-app-id-and-session-hand-over`, `phase-2-choices-that-phase-3-builds-on`.
- Extended, each with a dated section before its Answer: `questions/request-limit-at-the-front.md` (the routes that phase 3 opens to a visitor, and four options), `questions/server-route-to-the-internet.md` (the four kinds of host, three ways out, and whose certificates the server trusts; priority P1, was P3), `questions/refusals-counted-once-an-account-has-two-passkeys.md`.
- Noted, one dated paragraph each: nine older questions that phase 3 touches, the answered `recovery-kit-and-the-vault-unlock-key`, and `docs/phase-2-open-points.md` (a part 7).
- `plans/onboarding-flow.md`: one line under phase 3 that names the new plan. `plans/install-and-claim.md`: one line under its note for phase 3.
- `_index.md`: fourteen new pages, 156 in all (was 142). `server-route-to-the-internet` has a second line among the new questions, so the questions' count of 90 is of pages, not of lines.
- Links both ways: each page that a new page names links back, through its `related` list.
- Found against the brief: the server knows two steps of setup, not ten (the ten names are in `app/api/setupState.ts`); the first admin's account carries the emergency mark since the claim, so only the setting turns on in phase 3; no run exists for a locked vault to stop; `app/` has no Admin page; NSH's documentation, read that day, has a link scheme and no Keychain.
- Not checked: the licences of six candidate crates that are not in this machine's cargo registry, and of the OpenBao and HashiCorp Vault images; the vaults' present versions; whether the pinned Caddy can limit requests; which version the pages at nsh.dev describe; whether the live spec changed since revision 123. No gate, no Docker and no install was run.

## 2026-12-02 — work — The leftovers of phase 2: every known issue sorted, five fixed

- Created: `work/phase-2-leftovers.md`: every known issue, follow-up and open question of phase 2 in one of four kinds (5 fixed with tests, 15 not provable on this machine, 64 choices that are Q's, 49 no fault after all), each with its source page.
- Code, each with its test: a command stays on one line in a sentence of the app (`app/ui/Sentence.tsx`); root on a machine without a program `sudo` is not told to type `sudo` (`crates/observatory-cli/src/system.rs`, `checks.rs`); a sign-in whose task ends without an answer after the emergency account's passkey passed records its attempt (`crates/observatory-server/src/sign_in.rs`); a date as the value of `listen` is called "date or time" (`src/settings.rs`); the database script's self-test takes Ctrl-C when it runs as a background job (`scripts/tests/test_with_test_database.py`).
- Created, three questions with their options: `wrong-reset-code-while-a-reset-holds-the-code`, `fonts-in-the-app-test-entries`, `small-choices-left-by-phase-2` (ten rows).
- `docs/phase-2-open-points.md`: three lines in part 4, six in part 5, a correction in part 6 (19 of the 20 faults in comments were fixed), and a part 8.
- `components/app.md`, `observatory-cli.md`, `observatory-server.md`, `back-end-gate.md`, `database.md`, `deploy.md`: each fixed issue says so, with its old words kept; each issue that is now asked of Q links its question; `deploy.md` no longer says that the Linux install test was last run before the fixes of `3bfa6df`.
- `questions/what-to-report-to-nsh.md`: gaps 10 (no `whitespace-nowrap` on a part of a text) and 11 (two apps cannot share a font file).
- Stale follow-ups marked done, old words kept: the placeholders of six work pages, and nine lines in `what-comes-after`, `reset-of-the-first-org-admin`, `app-shell`, `host-tool`, `account-screen`, `sign-in-screen`, `server-skeleton` and `the-record`.
- `_index.md`: four new pages, 160 in all (was 156). Links both ways through the `related` lists.
- Outside the wiki: `CLAUDE.md`, "Wording": a command stays on one line, and which test proves it.
- `questions/app-tests-in-a-real-browser.md`, a note: under `nsh test --target web` a delayed route sometimes never answers until the page gets an input; one test of step 1 now delays by 200 ms (was 400).
- Not fixed, and why: the wrong reset code under a held lock, and the fonts of the test entries, each need a choice that is Q's.

## 2026-12-02 — work — The record, the phase 3 plan and the sweep merged into main

- On Q's word, `main` was fast-forwarded to `c43b57f` and pushed: the record of phase 2 (`cd0f053`, `38af497`), the draft plan for phase 3 (`7cf94aa`, `edf46ab`) and the sweep of phase 2's known issues (`c43b57f`). The three branches are deleted. Before the merge, on `c43b57f`, the full gate passed on Q's Mac and in an `ubuntu:24.04` container on arm64 (769 cargo tests, 515 app tests, 305 script self-tests), the app's tests passed in Chromium (515), and `scripts/test-install.sh --browser-test` passed on the Mac (none of 32 values in any of 62 places; no request answered 404 but the test's own).
- `plans/keys-and-sign-in.md`: P0.1 is ticked, the old wording kept. The plan's status stays `draft`: merging it accepts nothing.

## 2026-12-02 — work — Step A1 of phase 3: the trial of the candidate crates and images against the licence rules

- `questions/licences-of-what-phase-3-adds.md`: the findings under "Answer", for Q; the status stays open. One row per candidate crate and image, with the features tried, the licence as cargo-deny 0.22.2 read it, the crates it brings, its advisories, the two musl builds and a verdict; what each other backend brings; the exact output of the licence check, the advisories check and cargo-about 0.9.3; every one of the 125 crates the trial brought; what could not be checked. Each "from memory" and "to check" cell now says what was read, the old cell kept as "was …". Images pinned by digest: OpenBao 2.7.3 (MPL-2.0), HashiCorp Vault 2.2.2 (Business Source License 1.1), Dex v2.46.1 and Keycloak 26.8.2 (Apache-2.0), and the server's base, whose certificate bundle comes from Mozilla's data under MPL-2.0.
- Needs Q's word: `webpki-roots` and `webpki-root-certs` (CDLA-Permissive-2.0), RUSTSEC-2023-0071 through `openidconnect` 4.1.0, the OpenBao image, the HashiCorp Vault image, whether the rules cover images, and `samael`'s C libraries.
- Found on the way, not fixed here because A1 changes no lock: `main` fails `cargo-deny check advisories` today, because `sha2` 0.11.2 and `pin-project-lite` 0.2.18 have been yanked; `cargo update -p sha2@0.11.2 -p pin-project-lite` moves them to 0.11.3 and 0.2.19. Also for step A2: `ring` and `aws-lc-sys` need a C compiler for musl, which the pinned Rust image of `deploy/Dockerfile` lacks.
- `plans/keys-and-sign-in.md`: A1 ticked with its note; the two "from memory" items of "Risks and open questions" say what A1 read.
- `questions/single-sign-on-libraries-and-saml-in-the-first-release.md`: the licences A1 read, and its two findings on `openidconnect` and `samael`.
- The trial crate, its dependency lines and its change to `Cargo.lock` were reverted; `deny.toml`, `deploy/about.toml` and `THIRD-PARTY-NOTICES.md` were not touched.

## 2026-12-03 — work — The database script no longer hangs after Ctrl-C or Ctrl-\ under bash 5

- Fault: `test_ctrl_backslash_which_reaches_the_script_and_the_command`, and its twin for Ctrl-C, failed now and then in the Linux container only. The script did not end within 30 seconds after a signal to its whole process group. Before the fix the class `Signals` failed in 1 of 30 runs in the container, and in 0 of 30 on the Mac.
- Cause: the trap of `scripts/with-test-database.sh` (`on_signal`) called bash's `wait` for the command. The signal kills the command as the trap starts, and bash 5.2 can lose that exit in the `wait` that the signal broke off. The second `wait` then blocks on the docker command that feeds the server, which never ends. A traced copy of the script hung at that `wait` in 12 of 96 group signals. The same pattern without Docker hung in 99 of 100 runs under bash 5.2, and in 0 of 600 under the Mac's bash 3.2.
- Fix: the trap no longer calls `wait`; the helper's `stop` already waits for the command and all it started. Two tests were added in `scripts/tests/test_with_test_database.py`: 400 group signals on a copy of the script without a server, and a check that the trap does not call `wait`. After the fix the class `Signals` passed in 30 of 30 runs in the container, and `./scripts/lint.sh` and `./scripts/gate-in-linux.sh` passed from the worktree `yanked-crates` (not committed).
- `components/back-end-gate.md`: the known issue keeps its first wording, and the cause, the evidence and the fix were added below it; the count of the file's tests is now 48.

## 2026-12-03 — docs — Phase 1's first step, half on record

- `plans/onboarding-flow.md`: step 1 of phase 1 now says that Q reviewed the 12 smaller points on 2026-11-28 (commit `51f89d0`, [[setup-and-onboarding-decisions]]), and that Q's review of screens 18 to 20 and Q's acceptance of the section are not on record. The step stays open; phase 1 is not done.

## 2026-12-02 — plan — Phase 4, interviews: a draft plan, a first draft of the question sets, and the questions they raise

- Created: `plans/interviews.md`, status `draft`. It covers steps 4.1 to 4.7 of the onboarding plan in 33 lettered steps (A1 to I3, with a group M for the measurement before 4.2) after a step P0 that is Q's, with a check, an estimate, what each step needs from earlier steps (phase 3's by their letters) and what it needs from Q; the data model; what reading answers into facts means and what goes to a model provider; hand-off and reminders without a mail server; a section "What phases 2 and 3 leave for this phase"; what can run side by side; about 60 days. Nothing is built, and no code changed.
- Created: `docs/interview-question-sets-draft.md`, status `draft`: eight company questions and nine unit questions, each with why it is asked, its facts, follow-ups, up to four offered answers and whether a document can answer it; the fact kinds it uses; and the protocol of the five-person test. Written by Claude; nobody has accepted it.
- Created, thirteen questions, each with its options, what the intent and the code imply, a recommendation marked as Claude's, and the steps it blocks: `fact-states-and-who-confirms-what`, `which-model-reads-answers-into-facts-and-what-it-is-sent`, `five-person-test-what-is-measured-and-what-changes-the-plan`, `order-of-phases-4-and-5`, `how-the-unit-interview-finds-its-unit`, `confirmed-limits-and-their-first-list`, `who-may-be-handed-an-interview`, `blanking-a-passage-and-the-copies-outside-the-database`, `unit-home-and-the-first-screens-beyond-setup`, `reminders-without-a-mail-server`, `what-a-document-is-in-an-interview`, `how-long-answers-and-documents-are-kept-and-who-may-delete-them`, `question-sets-fixed-or-editable`. No earlier page asked any of them; the six older pages they touch most got a note instead.
- Noted, one dated paragraph each: `spec-q07-roles-fixed-set-organisation-define`, `model-provider-keys-the-live-test-and-what-leaves-the-server`, `how-a-server-says-setup-is-finished`, `when-old-audit-events-are-removed` (its `updated` was 2026-11-29), `directory-import-source-and-scope`, `how-an-invite-link-reaches-a-person`.
- `plans/onboarding-flow.md`: one line under phase 4 that names the new plan and the draft sets.
- Links both ways: each existing page that a new page names gained the new page in its `related` list, 45 pages in all; `plans/keys-and-sign-in.md` only in its `related` list. `questions/licences-of-what-phase-3-adds.md` is not touched and not linked, because another agent works on it.
- `_index.md`: fifteen new pages, 175 in all (was 160).
- Found against the brief or the plans: the spec's states of a fact mix whether a person confirmed it with what backs it, and lack the state "draft" that the prototype shows; the Desk, Unit home, Admin and the top navigation do not exist in `app/`, while the spec sends hand-offs and reminders to the Desk; setup's step 10, "First system", is in no phase of the onboarding plan; blanking and reopening are phase 4's while the prototype shows both on the checklist, which is phase 5's; NSH's documentation, read that day, has no file picker and no way to place a text selection from the keyboard.
- Not checked: the live spec since revision 123; which NSH version the pages at nsh.dev describe; the licences of crates that read PDF or Word text; how well any model reads answers; any provider's price. No gate, no Docker and no install was run; nothing was sent to a model.
