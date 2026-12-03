# Wiki Index

> Catalog of every wiki page. Add a line here whenever a page is created.

**Last Updated**: 2026-12-03
**Total Pages**: 184

## Plans (5)

- [[checklist-records-and-sample-unit|Phase 5: checklist, records check and sample unit]] — The setup checklist with the suggested first process, the records check with a small Desk for its questions, the sample unit and the optional mail server, in 26 lettered steps (31 with step 10, which Q places) after a step P0 for Q; about 48.5 days, 62 to 66 with step 10; written on 2026-12-03, not yet accepted by Q, nothing built · draft
- [[interviews|Phase 4: interviews]] — The interview engine, reading answers and documents into facts, confirming them, units, leads and limits, blanking, reopening and the unit home, in 33 lettered steps after a step P0 for Q that holds the five-person test; written on 2026-12-02, not yet accepted by Q, nothing built · draft
- [[keys-and-sign-in|Phase 3: keys and sign-in]] — The vault and the recovery kit, the model provider, single sign-on, local accounts with invites, and the macOS app's sign-in, in 33 lettered steps after a step P0 for Q (34 since 2026-12-03, with SAML moved to a later step); written on 2026-12-02, approved by Q on 2026-12-03 ([[keys-and-sign-in-decisions]]), nothing built · approved
- [[install-and-claim|Phase 2: install and claim]] — One command installs Observatory; the first person claims it with a setup code and a passkey. Built except for steps B4 and B5 since 2026-12-02; its Outcome says what exists and what is not proven · approved
- [[onboarding-flow|Onboarding flow]] — Setup and onboarding: design done, build in five phases; phase 2 built except for two steps, not finished (since 2026-12-02) · in-progress

## Decisions (29)

- [[keys-and-sign-in-decisions|Keys and sign-in: Q's decisions of 2026-12-03]] — Sixteen decisions: the HTTP client inside the licence list, the OpenBao image shipped, HashiCorp Vault by hand, the rules cover shipped images, OpenID Connect without `openidconnect` and without SAML, the route out, the bundled vault and its seal, the session on the person, the match from single sign-on, `observatory single-sign-on off`, the kit once per kit, the phase 3 plan approved, CI kept off, phase 2's B5 deferred · accepted
- [[browser-test-choices|The browser test of the installed product: choices made in step G1]] — 38 choices in six groups (35 in five until 2026-12-02), for Q to review before phase 2 ends · proposed
- [[what-comes-after-choices|The vault's page, the desktop notice and the page's icon: choices made in step F5]] — 30 choices in five groups, for Q to review before phase 2 ends · proposed
- [[emergency-rule-and-reset-decisions|The emergency rule and the reset: Q's decisions of 2026-12-01]] — Refused emergency sign-ins are recorded up to 10 for one account in 24 hours; a reset keeps the unused recovery codes; a design hook exception for a snapshot of the prototype · accepted
- [[emergency-rule-choices|The emergency rule and recovery codes: choices made in step D3]] — 40 choices in five groups; one row is Q's own decision and one the coordinating session's, the rest for Q to review before phase 2 ends · proposed
- [[reset-choices|The reset of the first org admin: choices made in step D4]] — 47 choices in six groups; one row is Q's own decision and one the coordinating session's, the rest for Q to review before phase 2 ends · proposed
- [[sign-in-screen-choices|The sign-in screen, the reset's screen and the sign-out: choices made in step F4]] — 53 choices in six groups, for Q to review before phase 2 ends · proposed
- [[sign-in-options-in-a-signed-cookie|A sign-in's options live in a signed cookie, not in the server's memory]] — Q's decision of 2026-12-01, of four options: a flood of requests for options takes nobody's options away · accepted
- [[sign-in-choices|Sign in and out: choices made in step D2]] — 52 choices in seven groups; three rows are Q's own decision, the rest for Q to review before phase 2 ends · proposed
- [[account-screen-choices|Step 2 of setup, the first account's screen: choices made in step F3]] — 46 choices in five groups, for Q to review before phase 2 ends · proposed
- [[first-account-decisions|The first account: Q's decisions of 2026-11-30]] — A lost race leaves a flagged event; synced passkeys are taken; a lost answer gets `claimed_by_you` · accepted
- [[first-account-choices|The first account with a passkey: choices made in step D1]] — 56 choices in seven groups; four rows are Q's own decisions, the rest for Q to review before phase 2 ends · proposed
- [[setup-code-screen-choices|Step 1 of setup, the setup code screen: choices made in step F2]] — 32 choices in five groups, for Q to review before phase 2 ends · proposed
- [[images-and-start-choices|The images and the start of the install: choices made in step B3]] — 53 choices in seven groups: the build, the licence file, serving the web app, the probes, the images, the start, `status` and the install test · proposed
- [[setup-state-choices|Where setup stands, and sessions: choices made in step E1]] — 39 choices in five groups; the company's name is Q's own decision, the rest for Q to review before step D · proposed
- [[claim-choices|Setup codes and the claim: choices made in steps C1 and C2]] — 50 choices in six groups; one is Q's own decision, the rest for Q to review before step D · proposed
- [[host-tool-choices|Host tool: choices made in steps B1 and B2]] — 49 choices in six groups: the checks, the certificate, the files, the containers, the start · proposed
- [[app-shell-choices|App shell: choices made in step F1]] — 37 choices in six groups; the fonts are Q's own decision, the rest for Q to review before step D · proposed
- [[setup-code-wrong-try-limit|Setup code: no limit of wrong tries per 15 minutes]] — Q drops the 15-minute limit, which let one person lock the claim; the cancel after 30 wrong tries stays · accepted
- [[open-font-licence-for-fonts|Fonts may use the SIL Open Font License]] — For font files only; the app bundles DM Sans and DM Mono · accepted
- [[audit-log-choices|Audit log: choices made in step A5]] — 40 choices in five groups; four are Q's own decisions, the rest for Q to review with the database's before step D · proposed
- [[database-choices|Database and the gate: choices made in step A4]] — 60 choices in seven groups, for Q to review before step D; A5 changed or completed six · proposed
- [[server-skeleton-choices|Server skeleton: choices for settings, errors, logs and stopping]] — Ten choices made while building step A3; accepted by Q on 2026-11-29 with two corrections · accepted
- [[ci-paused-on-github|CI on GitHub is paused until Q turns it on again]] — Actions is off for the repository since 2026-11-28; the local gate is the check; three commands turn it on, and since 2026-12-01 a third workflow, the install test, then starts by itself · accepted
- [[dependency-licences-and-advisories|Dependencies: Q's decisions of 2026-11-28 on zlib, licence texts and security advisories]] — The zlib licence joins the list, the image build generates the licence texts, a separate CI job checks advisories · accepted
- [[install-and-claim-decisions|Install and claim: Q's decisions of 2026-11-28]] — https, lost passkey, desktop timing, the gate's database, MPL-2.0, vault timing · accepted
- [[install-and-claim-technical-choices|Install and claim: technical choices]] — Fifteen choices for phase 2, accepted by Q · accepted
- [[five-additions-accepted|Five additions accepted on 2026-11-27]] — The five additions to the spec, with their evidence and Q's seven decisions · accepted
- [[setup-and-onboarding-decisions|Setup and onboarding: decisions of 2026-11-28]] — 20 decisions and 8 follow-ups by Q, plus 12 points awaiting Q's review · accepted

## Work (23)

- [[phase-2-leftovers|The leftovers of phase 2: every known issue sorted, and five fixed]] — A sweep on 2026-12-02 of every known issue, follow-up and open question of phase 2, sorted into four kinds: 5 fixed with tests, 15 not provable on this machine, 64 choices that are Q's, 49 no fault after all · done
- [[the-record|The record of phase 2]] — Step G2 of phase 2: the install guide, six component pages checked against the code with 28 corrections, the plan's Outcome, the spec's changes as a proposal, and the page of what waits for Q; no code changed · done
- [[passkey-trial-through-nsh|The passkey trial through NSH's page host script]] — Step A2 of phase 2: a passkey is made and used through the page host script in Chrome and Safari; Firefox not tried. Written on 2026-12-02 from the question page · done
- [[browser-test-of-the-install|The browser test of the installed product]] — Step G1 of phase 2: a real Chromium goes through the claim, the first account, the sign-in, a second claim and a reset of an installed trial, and no code, token, challenge or credential id of the run is in anything the install wrote; proven locally, not in CI · done
- [[what-comes-after|What comes after step 2: the vault's page, the desktop notice and the page's icon]] — Step F5 of phase 2: the finished page of a signed-in person, the notice of the macOS app, an icon of the project's own, and a fix for an email field that ended the page in a browser · done
- [[emergency-rule|The emergency rule: recovery codes, and the second proof of the emergency account]] — Step D3 of phase 2: the module `recovery`, both proofs in one sign-in, no tries counted, one flagged event per attempt up to Q's cap · done
- [[reset-of-the-first-org-admin|The reset of the first org admin: a one-time code and a new passkey]] — Step D4 of phase 2: migration 6, two routes, `observatory reset-admin` in a container that logs nowhere, rename then reset · done
- [[sign-in-screen|The app's sign-in: the passkey, the recovery code, the reset code and the sign-out]] — Step F4 of phase 2: the sign-in's screen, the reset in its place, who is signed in, and `passkey.get`, the fourth page host function · done
- [[sign-in-and-out|Sign in with a passkey and out again, and who is signed in]] — Step D2 of phase 2: four routes, the options' state in a signed cookie, one code for every failure of the passkey, the bounds in place of a limit on wrong tries, three audit actions · done
- [[account-screen|Step 2 of setup: the first account's screen]] — Step F3 of phase 2: the form, the page host script that makes the passkey, the options held before the press, and six stuck states fixed · done
- [[first-account-with-a-passkey|The first account, made with a passkey]] — Step D1 of phase 2: the two routes of step 2, the passkey checks, the claim's transaction, `install.claimed` and `install.claim_lost`
- [[setup-code-screen|Step 1 of setup: the setup code screen]] — Step F2 of phase 2: the form, `TextField`, the wording rules, and one reading of a typed code shared with the server
- [[images-and-start|The images, the web app and the start of the install]] — Step B3 of phase 2: the server image, the static host tools, the licence file, serving the web app, and `observatory install` starts Observatory and prints the first setup code · done
- [[setup-state|Where setup stands, and the session module]] — Step E1 of phase 2: `GET /api/v1/setup`, the modules `session` and `cookie`, migration 5, and the app's landing on the server's answer · done
- [[setup-codes-and-claim|Setup codes and the claim routes]] — Steps C1 and C2 of phase 2: setup codes, the claim ticket, the admin commands, two routes of the API, and `/readyz` with the database · done
- [[host-tool|The host tool: checks, questions and the install's files]] — Steps B1 and B2 of phase 2: the program `observatory` checks a server and writes an install's files; the start is B3 · done
- [[app-shell|The app's shell: theme, wording, client, generated types and landing]] — Step F1 of phase 2: `app/` is no longer the starter; it lands on the screen that setup's state names · done
- [[audit-log|Audit log]] — Step A5 of phase 2: no role can change or remove an audit event, one function records each event, and the details hold no free text · done
- [[database-and-the-gate|Database and the gate]] — Step A4 of phase 2: twelve tables, two roles, the database's own rules, and a throwaway PostgreSQL 19 for the gate's tests · done
- [[server-skeleton|Server skeleton]] — Step A3 of phase 2: the server starts, answers two health addresses, shapes its errors and logs, and stops cleanly · done
- [[security-advisories-ci-job|Security advisories: a daily CI job]] — CI compares the dependencies with the known security problems in Rust crates, on dependency changes and once a day · done
- [[licence-check-in-the-gate|Licence check in the gate]] — Step A1 of phase 2: `deny.toml`, the generated third-party notices, and a self-test of 52 tests · done
- [[unified-app-five-ideas-and-desk|Unified app: the five ideas' screens and the redesigned Desk]] — Screens 15, 16, 17, 3b and 3c added to the unified app, and its Desk replaced · done

## Docs (8)

- [[interview-question-sets-draft|Interview question sets: a first draft for the five-person test]] — Eight company questions and nine unit questions, each with why it is asked, its facts, follow-ups, offered answers and whether a document can answer it, and the test's protocol; written by Claude, not accepted · draft
- [[phase-2-open-points|Phase 2: what waits for Q]] — The page Q reads first: steps B4 and B5, sixteen pages of proposed choices, the open questions ranked by what they block, and what is not proven · current
- [[install-guide|Install guide]] — How to install Observatory on a server and create the first account: what is needed, the files, every option of `observatory install`, steps 1 and 2 in the browser, sign-in, the reset, the host name, the logs, a local trial, and what is not proven yet · current
- [[spec-changes-after-phase-2|Spec changes after phase 2]] — Pointer to the proposal in `docs/proposals/` that lists where the build differs from the spec; proposed, for Q · current
- [[design-sources|Design sources: spec and prototype copies]] — Where the spec and prototype copies live and how fresh they are · current
- [[functional-spec|Functional spec]] — Pointer to the spec, and its open-question register · current
- [[intent-first-release|Intent: Observatory first release]] — Pointer to the first-release intent (accepted on 2026-11-28; was draft) · current
- [[product-facts|Product facts (PRODUCT.md)]] — Pointer to PRODUCT.md, the confirmed product facts · current

## Components (6)

- [[deploy|deploy: the build of the images, the host tools and the licence texts]] — The build file's stages and pins, what `deploy/build.sh` writes, how to install from it, the service `reset` of the container file, the licence file and its limits, the install test, the browser test of the installed product, the install test in a Linux container and its workflow (the last three were added to this line on 2026-12-02); checked against the code later that day · active
- [[observatory-cli|observatory-cli: the host tool]] — Commands, checks, the certificate, the files and the five containers it writes, the start step by step, `status`, `setup-code` and `reset-admin` (was "`status` and `setup-code`" in this line until 2026-12-01); checked against the code on 2026-12-02, with the templates and the twelve stored files by name · active
- [[app|app: the NSH front end]] — Structure, theme and fonts, wording, the client, generated types, the server's setup state and the landings, step 1's and step 2's forms, the sign-in, the reset and the sign-out, the vault's page, the desktop notice, the page's icon, the length of a line, the contrast test, the page host script for passkeys, capabilities, and known gaps (the five items from the vault's page on were added to this line on 2026-12-01); checked against the code on 2026-12-02, with every file of `app/` named · active
- [[observatory-server|observatory-server: the server]] — Command line with the admin commands and the probes, settings file, the API's routes and 31 error codes (was 27 earlier on 2026-12-01, and 13 in this line until that day), where setup stands, the web app, setup codes and the claim ticket, the first account and its passkey, signing in and out, recovery codes, the reset of the first org admin, sessions and cookies, readiness, logs, stopping, the database and audit modules; checked against the code on 2026-12-02 · active
- [[database|The database: tables, rights, rules and roles]] — The thirteen tables (twelve until migration 6 on 2026-12-01), the audit log's rules, the two roles, what the application may do, and the rules the database keeps itself; since 2026-12-02 every column, rule, index and type, checked against the six migrations · active
- [[back-end-gate|The back-end gate: scripts/lint.sh]] — What the gate runs and needs (since 2026-11-29 also the app, the generated types and the host tool's real tools), and how its throwaway PostgreSQL starts and is removed; since 2026-12-01 also the self-test of the browser test, which holds the test's names against `app/wording.ts`; checked against the scripts on 2026-12-02, with each missing tool's sentence and the ten self-test files · active

## Questions (113)

- [[what-the-records-check-compares-against-in-the-first-release|What does the records check compare facts against in the first release, when does it run, and may it name a person?]] · open
- [[the-desk-for-setup-questions-and-its-place-in-the-app|What is the smallest Desk that setup's questions need, where does it sit in the app, and who gets a question when its person is gone?]] · open
- [[mail-server-transports-settings-and-what-is-sent|The optional mail server: SMTP only, with which TLS and sign-in, set where, sending what, and do reminders go by themselves?]] · open
- [[sample-unit-data-isolation-and-model-use|The sample unit: what does it hold while no Desk of runs, receipts or rehearsal exists, is it there by default, is what people do in it audited, and may it call a model?]] · open
- [[first-kind-of-data-connection|If setup's step 10 is built, which kind of system does the first data connection read?]] · open
- [[setup-checklist-and-its-first-list-of-items|Which items does the first release's setup checklist show, how does the org admin reach it, and is a second org admin granted from it?]] · open
- [[how-the-first-process-is-suggested|How does the setup checklist suggest the first process: by rules or by a model, in which order of its three factors, and what do its buttons do?]] · open
- [[fact-states-and-who-confirms-what|What are the states of a fact, and who may confirm which kind of fact?]] · open
- [[which-model-reads-answers-into-facts-and-what-it-is-sent|Which model reads interview answers into facts, what is it sent, and is a local model offered first?]] · open
- [[five-person-test-what-is-measured-and-what-changes-the-plan|The five-person test of the question sets: what reads the answers, what is counted, and which number changes the plan?]] · open
- [[order-of-phases-4-and-5|In which order are phases 4 and 5 built, and which phase builds setup's step 10?]] · open
- [[how-the-unit-interview-finds-its-unit|How does a unit interview find its unit before units exist, and when are steps 8 and 9 done?]] · open
- [[confirmed-limits-and-their-first-list|What are a unit's confirmed limits, what is their first list, and where do defaults come from?]] · open
- [[who-may-be-handed-an-interview|Who may be handed an interview, and who may read an interview's answers?]] · open
- [[blanking-a-passage-and-the-copies-outside-the-database|Blanking a passage: what of the copies already sent to a model provider, in old row versions and in backups, and how is it done from the keyboard?]] · open
- [[unit-home-and-the-first-screens-beyond-setup|Phase 4 needs a unit home and a list of what waits on a person, before the Desk and the navigation exist: what does it build?]] · open
- [[reminders-without-a-mail-server|Until there is a mail server, how does a reminder to answer an interview reach a person?]] · open
- [[what-a-document-is-in-an-interview|What is a document attached to an interview answer: which formats and sizes, where is it kept, is it read by the model, and is it scanned?]] · open
- [[how-long-answers-and-documents-are-kept-and-who-may-delete-them|Interview answers are kept as long as audit records: what does that mean while no audit record can be removed, and who may delete an answer?]] · open
- [[question-sets-fixed-or-editable|Are the interview question sets fixed in the product, editable by the org admin, or both, and are the offered answers fixed or written by the model?]] · open
- [[wrong-reset-code-while-a-reset-holds-the-code|What does a caller with a wrong reset code hear while a reset holds the code's row longer than the lock wait?]] · open
- [[fonts-in-the-app-test-entries|Should the app's test entries load the app's fonts, and how?]] · open
- [[small-choices-left-by-phase-2|Which of the small limits that phase 2 left should be changed?]] · open
- [[licences-of-what-phase-3-adds|What do the licence rules allow for each crate and image that phase 3 would add?]] — answered by Q on 2026-12-03 · answered
- [[server-route-to-the-internet|Which phase gives the server a route to the internet, and how?]] — extended on 2026-12-02 for phase 3, with whose certificates the server trusts; its own line stays below; answered by Q on 2026-12-03 · answered
- [[who-starts-and-looks-after-the-vault|Does Observatory start and look after the bundled vault, or only talk to one, and where is its own access to a vault kept?]] — parts 1 and 2 answered by Q on 2026-12-03; part 3 open · answered
- [[vault-versions-and-how-the-bundled-vault-unlocks|Which vault versions does Observatory support, and how does the bundled vault unlock at a restart?]] — parts 1 and 2 answered by Q on 2026-12-03; part 3 open · answered
- [[single-sign-on-people-accounts-roles-and-sessions|How does a person from single sign-on map to a person, an account and roles, and what are their session's rules?]] — parts 1 to 4 answered by Q on 2026-12-03; parts of 5 and 6 open · answered
- [[recovery-kit-shown-once|How is the recovery kit shown once, and what does "once" mean when the page closes midway?]] — part 1 answered by Q on 2026-12-03; parts 2 to 4 open · open
- [[sign-in-test-and-turning-single-sign-on-on|What is the sign-in test, what must be proven before single_sign_on_works turns on, and what is the way back?]] — part 3 answered by Q on 2026-12-03; parts 1 and 2 open · open
- [[single-sign-on-libraries-and-saml-in-the-first-release|Which libraries do OpenID Connect and SAML use, and is SAML in the first release at all?]] — answered by Q on 2026-12-03 · answered
- [[macos-app-link-scheme-app-id-and-session-hand-over|The macOS app: which link scheme and app id, how is a session handed to it safely, and where is it kept when NSH documents no Keychain?]] · open
- [[how-an-invite-link-reaches-a-person|Without a mail server, how does a one-time invite link reach a person, how long does it live, and where does the mark of a local account show?]] · open
- [[model-provider-keys-the-live-test-and-what-leaves-the-server|The model provider's key: what does the live test send and cost, which model does it name, and what leaves the company's server?]] · open
- [[phase-2-choices-that-phase-3-builds-on|Which of the sixteen proposed choices pages of phase 2 must Q accept before phase 3 builds on them?]] · open
- [[directory-import-source-and-scope|Where does directory import read people and teams from, and what may an import do?]] · open
- [[second-passkey-for-one-account|May an account hold two passkeys, and how does a person with a local account get back in after losing one?]] · open
- [[browser-test-in-the-gate-or-with-the-install-test|Should the browser test of the installed product run in the gate, or stay with the install test?]] · open
- [[logs-lost-at-a-second-install-run|Should an install keep its containers' logs when observatory install --rewrite-files runs again?]] · open
- [[app-tests-in-a-real-browser|Should the gate, or a second slower check, run the app's tests in a real browser?]] · open
- [[reset-code-cancelled-after-30-wrong-tries|Should a reset code be cancelled after 30 wrong tries, when a stranger can use each one up?]] · open
- [[host-name-change-through-the-host-tool|Can observatory install --rewrite-files change an install's host name, so that the rename-then-reset order works through the host tool?]] · open
- [[reset-admin-on-an-install-written-before-the-reset-service|What does observatory reset-admin do on an install whose files were written before the reset service existed?]] · open
- [[reset-options-held-by-two-browsers|What happens when two browsers hold a reset's options for one code, and is the stated limit enough?]] · open
- [[request-limit-at-the-front|Should the https front limit requests per client address?]] · open
- [[refusals-counted-once-an-account-has-two-passkeys|How are refused sign-ins counted once an account has two passkeys?]] · open
- [[install-host-name-after-the-claim|What does a company do that must change its install's host name after the claim?]] · open
- [[first-admin-after-the-claim|Until steps D2 to D4, what can the first admin do after the claim, and must the install say so?]] · open
- [[what-to-report-to-nsh|What do we report to NSH, and who sends it?]] · open
- [[invisible-characters-in-names-and-emails|Which invisible characters may a name or an email hold, and are they normalised?]] · open
- [[licences-of-the-nsh-runtime|Who asks NSH for the licences of what its browser runtime holds, and what does the first release do until then?]] · open
- [[server-image-pinned-by-the-host-tool|Should the host tool pin the server image it was built with, as it pins Caddy and PostgreSQL?]] · open
- [[how-a-server-says-setup-is-finished|How does a later server say that setup is finished?]] · open
- [[reading-the-setup-state-is-no-use-of-the-session|Should reading the setup state count as a use of the session?]] · open
- [[local-trial-cookies-shared-across-ports|Should the local trial warn that other programs on localhost can read and overwrite its cookies?]] · open
- [[install-proven-on-x86-64|When is the install proven on x86-64?]] · open
- [[company-name-before-sign-in|Does a visitor who is not signed in see the company's name?]] · answered
- [[text-spacing-in-nsh|How is WCAG 2.2's text spacing met, when NSH does not re-wrap text whose spacing a person widens?]] · open
- [[claim-tickets-are-never-removed|Are old claim tickets ever removed, and should their number be limited?]] · open
- [[docker-variants-the-install-supports|Does the install support rootless Docker, remapped user ids and the snap package of Docker?]] · open
- [[server-route-to-the-internet|Which phase gives the server a route to the internet, and how?]] — answered by Q on 2026-12-03 · answered
- [[dev-server-for-the-app|Where does a committed helper for running the app against a real server live?]] · open
- [[when-old-audit-events-are-removed|When an audit event's time is up, how is it removed, if no role may delete one?]] · open
- [[removing-a-person-named-in-the-audit-log|Can a person named in the audit log ever be removed or erased?]] · open
- [[a-person-acting-in-no-role|May a person act in no role, and which of their events record no role?]] · open
- [[when-the-audit-chain-is-sealed|When is the audit log's sealed chain built, and how?]] · open
- [[audit-record-where-it-came-from|What is "where it came from" in an audit record, and what does phase 2 record of it?]] · answered
- [[where-the-reset-code-is-stored|Where is the reset code of reset-admin stored, and under which rules?]] · open
- [[where-the-passkey-ceremony-state-lives|Where does a passkey ceremony keep its state between its two requests?]] · open
- [[where-sign-in-wrong-tries-are-counted|What does the sign-in limit on wrong tries count, and where is the count kept?]] · open

- [[firefox-in-the-first-release|Does the first release support Firefox for setup and sign-in?]] · open
- [[github-actions-startup-failure|Why does GitHub refuse to start any workflow run for this repository?]] · answered
- [[zlib-licence-for-foldhash|May dependencies use the zlib licence, which sqlx needs through foldhash?]] · answered
- [[licence-texts-in-what-we-ship|Where do the licence texts of our dependencies go in what we ship?]] · answered
- [[security-advisories-check|Should CI also check dependencies for known security advisories?]] · answered
- [[nsh-passkey-user-activation|Does a passkey request made through NSH's page host count as the person's own action?]] · answered
- [[nsh-cli-on-linux-ci|Does the nsh command run on the Linux runners that CI uses?]] · answered
- [[recovery-kit-and-the-vault-unlock-key|What must the recovery kit hold so that the bundled vault can be recovered?]] · answered
- [[desk-slide-out-f2-in-spec|Does the spec keep the Desk slide-out (F2) now that the Desk works on the page?]] · answered
- [[first-release-test-process|Which process do we use to test the first release ourselves?]] · open
- [[repository-public-date|When does the repository become public?]] · open
- [[spec-q01-process-customer-first-release-serve|Which process and customer does the first release serve?]] · answered
- [[spec-q02-people-sign|How do people sign in?]] · answered
- [[spec-q03-ai-models-selfhosted-install-use|Which AI models does a self-hosted install use, and where do they run?]] · answered
- [[spec-q04-format-skills-plugins|What format are skills and plugins?]] · answered
- [[spec-q05-freetext-rule-editing-applied-once|Is free-text rule editing applied at once with undo, or proposed for acceptance first?]] · open
- [[spec-q06-30-days-past-cases-come|Where do 30 days of past cases come from before Observatory has run anything?]] · open
- [[spec-q07-roles-fixed-set-organisation-define|Are roles a fixed set or can an organisation define its own?]] · open
- [[spec-q08-decides-fields-sensitive-role|Who decides which fields are sensitive for which role?]] · open
- [[spec-q09-slideouts-one-panel-deep-back|Slide-outs one panel deep with a Back link, and destructive confirmations inline?]] · open
- [[spec-q10-voice-input-run-browser-server|Does voice input run in the browser or on the server?]] · open
- [[spec-q11-secrets-vaults-supported|Which secrets vaults are supported?]] · answered
- [[spec-q12-starts-run-first-release|What starts a run in the first release?]] · open
- [[spec-q13-phone-use-part-first-release|Is phone use part of the first release?]] · open
- [[spec-q14-failing-test-case-block-new|Does a failing test case block a new playbook version or only warn?]] · open
- [[spec-q15-technical-trace-contain-telemetry-exported|What does the technical trace contain, and is telemetry exported?]] · open
- [[spec-q16-one-organisation-per-install|One organisation per install?]] · open
- [[spec-q17-org-admin-see-answer-access|Where does the org admin see and answer access requests?]] · open
- [[spec-q18-unit-lead-approve-any-write|Can a unit lead approve any write for their own unit, or do writes that move money always need the org admin?]] · open
- [[spec-q19-person-switches-unit-while-page|When a person switches unit while on a page inside a playbook or a Desk item, where do they land?]] · open
- [[spec-q20-audit-records-system-logs-traces|How long are audit records, system logs and traces kept?]] · open
- [[spec-q21-open-logs|Who can open Logs?]] · open
- [[spec-q22-cases-agree-before-observatory-makes|How many cases must agree before Observatory makes a suggestion?]] · open
- [[spec-q23-accept-suggestion|Who can accept a suggestion?]] · open
- [[spec-q24-shadow-run-before-version-promoted|How long must a shadow run be before a version can be promoted?]] · open
- [[spec-q25-approve-script-came-skill|Who may approve a script that came with a skill?]] · open
- [[spec-q26-watched-repository-has-new-version|When a watched repository has a new version, what happens?]] · open
- [[spec-q27-page-need-own-item-top|Does this page need its own item in the top navigation?]] · answered
- [[spec-q28-search-cover-first-build-names|What does search cover in the first build: names, numbers and titles only, or also the full text of documents, logs and run steps? And should it answer a plain question ('what is stuck over $10,000') with a worked-out list, using an AI model?]] · open
- [[spec-q29-fresh-numbers-analytics|How fresh must the numbers in Analytics be?]] · open
- [[spec-q30-unit-lead-see-ai-cost|Can a unit lead see AI cost and limits for their own unit?]] · open
- [[spec-q31-numbers-have-target-unit-lead|Which numbers can have a target, and can a unit lead set one?]] · open
- [[spec-q32-plainwords-question-read-only-numbers|What may a plain-words question read: only the numbers, or also the contents of runs?]] · open
- [[spec-q33-analytics-sits-organization-menu-also|Analytics sits in the Organization menu. Should it also be in the top navigation of each unit?]] · open

## Meetings (0)

_None yet._

## Schema

- [[SCHEMA]] — the wiki's rules
