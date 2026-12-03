---
title: "Phase 3: keys and sign-in"
type: plan
project: observatory
status: approved
owner: Q
target-date:
created: 2026-12-02
updated: 2026-12-03
sources:
  - intent/first-release/intent.md
  - docs/spec/functional-spec.md
  - docs/prototype/Setup.dc.html
  - docs/proposals/onboarding/src/setup.js
  - PRODUCT.md
  - Cargo.toml
  - Cargo.lock
  - deny.toml
  - deploy/about.toml
  - deploy/Dockerfile
  - crates/observatory-server/src/sign_in.rs
  - crates/observatory-server/src/recovery.rs
  - crates/observatory-server/src/reset.rs
  - crates/observatory-server/src/session.rs
  - crates/observatory-server/src/passkey.rs
  - crates/observatory-server/src/audit.rs
  - crates/observatory-server/src/setup/state.rs
  - crates/observatory-server/src/api.rs
  - crates/observatory-server/migrations/0001_install_and_claim.sql
  - crates/observatory-cli/templates/compose.yaml
  - crates/observatory-cli/templates/Caddyfile
  - crates/observatory-cli/templates/settings.toml
  - app/nsh.json
  - app/App.tsx
  - app/api/setupState.ts
  - app/desktop/DesktopNotice.tsx
  - https://nsh.dev/llms.txt
  - https://nsh.dev/docs/networking.md
  - https://nsh.dev/docs/sandbox-and-capabilities.md
  - https://nsh.dev/docs/macos.md
  - https://nsh.dev/docs/project-structure.md
  - https://nsh.dev/modules/nsh.md
  - https://openbao.org/docs/configuration/seal/static/
  - wiki/decisions/keys-and-sign-in-decisions.md
related:
  - "[[keys-and-sign-in-decisions]]"
  - "[[onboarding-flow]]"
  - "[[install-and-claim]]"
  - "[[phase-2-open-points]]"
  - "[[install-guide]]"
  - "[[intent-first-release]]"
  - "[[functional-spec]]"
  - "[[product-facts]]"
  - "[[spec-changes-after-phase-2]]"
  - "[[install-and-claim-decisions]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[setup-and-onboarding-decisions]]"
  - "[[emergency-rule-and-reset-decisions]]"
  - "[[sign-in-options-in-a-signed-cookie]]"
  - "[[dependency-licences-and-advisories]]"
  - "[[first-account-decisions]]"
  - "[[ci-paused-on-github]]"
  - "[[sign-in-choices]]"
  - "[[emergency-rule-choices]]"
  - "[[reset-choices]]"
  - "[[first-account-choices]]"
  - "[[setup-state-choices]]"
  - "[[database-choices]]"
  - "[[audit-log-choices]]"
  - "[[host-tool-choices]]"
  - "[[images-and-start-choices]]"
  - "[[claim-choices]]"
  - "[[app-shell-choices]]"
  - "[[account-screen-choices]]"
  - "[[sign-in-screen-choices]]"
  - "[[what-comes-after-choices]]"
  - "[[setup-code-screen-choices]]"
  - "[[browser-test-choices]]"
  - "[[observatory-server]]"
  - "[[observatory-cli]]"
  - "[[app]]"
  - "[[database]]"
  - "[[deploy]]"
  - "[[back-end-gate]]"
  - "[[emergency-rule]]"
  - "[[sign-in-and-out]]"
  - "[[the-record]]"
  - "[[vault-versions-and-how-the-bundled-vault-unlocks]]"
  - "[[who-starts-and-looks-after-the-vault]]"
  - "[[licences-of-what-phase-3-adds]]"
  - "[[recovery-kit-shown-once]]"
  - "[[single-sign-on-libraries-and-saml-in-the-first-release]]"
  - "[[sign-in-test-and-turning-single-sign-on-on]]"
  - "[[directory-import-source-and-scope]]"
  - "[[single-sign-on-people-accounts-roles-and-sessions]]"
  - "[[how-an-invite-link-reaches-a-person]]"
  - "[[second-passkey-for-one-account]]"
  - "[[model-provider-keys-the-live-test-and-what-leaves-the-server]]"
  - "[[macos-app-link-scheme-app-id-and-session-hand-over]]"
  - "[[phase-2-choices-that-phase-3-builds-on]]"
  - "[[request-limit-at-the-front]]"
  - "[[server-route-to-the-internet]]"
  - "[[refusals-counted-once-an-account-has-two-passkeys]]"
  - "[[recovery-kit-and-the-vault-unlock-key]]"
  - "[[where-the-passkey-ceremony-state-lives]]"
  - "[[a-person-acting-in-no-role]]"
  - "[[firefox-in-the-first-release]]"
  - "[[removing-a-person-named-in-the-audit-log]]"
  - "[[invisible-characters-in-names-and-emails]]"
  - "[[how-a-server-says-setup-is-finished]]"
  - "[[install-host-name-after-the-claim]]"
  - "[[host-name-change-through-the-host-tool]]"
  - "[[spec-q07-roles-fixed-set-organisation-define]]"
  - "[[spec-q16-one-organisation-per-install]]"
  - "[[licences-of-the-nsh-runtime]]"
  - "[[what-to-report-to-nsh]]"
  - "[[server-image-pinned-by-the-host-tool]]"
  - "[[install-proven-on-x86-64]]"
  - "[[logs-lost-at-a-second-install-run]]"
  - "[[reset-admin-on-an-install-written-before-the-reset-service]]"
  - "[[local-trial-cookies-shared-across-ports]]"
  - "[[where-sign-in-wrong-tries-are-counted]]"
  - "[[app-tests-in-a-real-browser]]"
  - "[[repository-public-date]]"
  - "[[company-name-before-sign-in]]"
  - "[[confirmed-limits-and-their-first-list]]"
  - "[[interviews]]"
  - "[[unit-home-and-the-first-screens-beyond-setup]]"
  - "[[what-a-document-is-in-an-interview]]"
  - "[[which-model-reads-answers-into-facts-and-what-it-is-sent]]"
  - "[[who-may-be-handed-an-interview]]"
  - "[[checklist-records-and-sample-unit]]"
  - "[[setup-checklist-and-its-first-list-of-items]]"
  - "[[mail-server-transports-settings-and-what-is-sent]]"
tags:
  - onboarding
  - first-release
  - vault
  - sign-in
  - phase-3
---

## Context

This is the detailed plan for phase 3 of the [[onboarding-flow|onboarding plan]]: its steps 3.1 to 3.5. **Q approved it on 2026-12-03**, after answering the questions of step P0.4 the same day ([[keys-and-sign-in-decisions]]). Nothing in it is built. It was written on 2026-12-02 by Claude, while Q was away, from the wiki, the spec's copy, the prototype's copy and the code as they stood on the branch `plan-keys-and-sign-in`, and brought in line with Q's answers on 2026-12-03 on the branch `approve-keys-and-sign-in`.

Was draft until 2026-12-03. Until then this paragraph read: "It is a **draft**. No person has accepted it, and nothing in it is built."

**What changed on 2026-12-03.** Q answered the eight questions of P0.4, kept CI off, and deferred step B5 of phase 2 ([[keys-and-sign-in-decisions]]). So: A2 has its client, the build change for `ring` and the file of the company's own authorities; A3 starts with a session that hangs from the person; a new step A6 records the images that phase 2 already ships; B1 to B7 follow the vault's answers and the kit's "once"; group D builds OpenID Connect without SAML, and SAML moves to "Later" with its estimate; a new step D7 builds `observatory single-sign-on off`. Where a step leaned on B5's server, it is proven on a local install only until B5 is done. Each change keeps the old words beside the new.

**Read this first, Q** (written on 2026-12-02; the answered questions are marked in "Risks and open questions"). This plan does not choose where a choice is yours. It has fifteen question pages: thirteen new ones, and two older ones that phase 3 makes pressing ([[request-limit-at-the-front]] and [[server-route-to-the-internet]]). Step P0 below lists what you must do before anything is built, in order. The section "Risks and open questions" ranks the questions by how many steps each blocks.

- **Intent:** [intent/first-release/intent.md](../../intent/first-release/intent.md), accepted by Q on 2026-11-28. See [[intent-first-release]]. The table "How this honours the intent's constraints" below takes each constraint with its reason.
- **Spec:** the section "Setup and onboarding" in [docs/spec/functional-spec.md](../../docs/spec/functional-spec.md) (the copy of revision 123, exported on 2026-11-28): steps 3, 4 and 5 of the flow; decisions O9, O10, O13, O14, O16 and O20; the rules "No secret typed in setup is stored in Observatory's database" and "Nobody is invited until sign-in works"; features J2, J3, J4 and J5; the records Vault setting, Model provider, Sign-in provider, Local account and Invite; the services "Vault adapter" and "Identity". The spec marks all of these Decided. See [[functional-spec]]. Whether the live spec has changed since revision 123 was not checked.
- **Design:** screen 18, steps 3 to 5, in `docs/prototype/Setup.dc.html`, and the outside person's local account in step 7. Every name, vendor and number there is sample data.
- **Decisions it rests on:** [[setup-and-onboarding-decisions]] (the vault, the kit, the two ways to sign in, invites), [[install-and-claim-decisions]] (the vault and the macOS app's sign-in moved to this phase; MPL-2.0 with a notice), [[emergency-rule-and-reset-decisions]], [[sign-in-options-in-a-signed-cookie]], [[first-account-decisions]] and [[dependency-licences-and-advisories]].
- **Phase 2:** [[install-and-claim]] is built except for its steps B4 and B5. What waits for Q from it is in [[phase-2-open-points]].

The reading for this plan found eight facts that shape it:

1. **The server makes no outgoing call today, and cannot.** Its crate has no HTTP client and no TLS code (`Cargo.toml`), and in the container file it sits on two internal networks with no way out (`crates/observatory-cli/templates/compose.yaml`). The vault, the model provider and the sign-in provider are all outgoing calls. So phase 3 starts with a client and a route ([[server-route-to-the-internet]]).
2. **The database knows two steps of setup, not ten.** The rule `setup_step_known_step` and `Step::ALL` in `src/setup/state.rs` hold `setup_code` and `account`. The ten names are in the app only (`app/api/setupState.ts`). Phase 3 adds `vault`, `ai_model` and `sign_in` in a migration.
3. **A session belongs to an account, and an account is a local account.** `session.account_id` points at `account`, which the first migration calls the spec's record "Local account", with one account for a person and one emergency account for the install. A person who signs in through single sign-on has no passkey and, by the spec's words, no local account. Where their session hangs is open ([[single-sign-on-people-accounts-roles-and-sessions]]). Answered on 2026-12-03: from phase 3 on, a session hangs from the person, and how they signed in is a column of the session. Migration 7 changes it, before any other migration of the phase (A3; [[keys-and-sign-in-decisions]], decision 10).
4. **The first admin's account carries the emergency mark already.** The claim sets `account.emergency`. So the account does not "become" the emergency account in phase 3: the setting `single_sign_on_works` turns on, and from that moment the rule of step D3 of phase 2 runs in a real install for the first time.
5. **The vault's own key cannot be in the vault.** The spec says that no secret typed in setup is stored in the database. But Observatory's own access to the vault, a token in the prototype, is a secret that must be somewhere before the vault can be read. The server's container has a read-only file system and gets its secrets as files that the host tool wrote ([[who-starts-and-looks-after-the-vault]]).
6. **NSH documents a link scheme and no Keychain.** The documentation at nsh.dev, read on 2026-12-02, has `schemes` in `nsh.json`, `UrlScheme.on("open", …)` and `openUrl`. Its `Storage` is a plain file, `~/Library/Application Support/<app id>/storage.json`, and no page documents the Keychain. So the onboarding plan's check for step 3.5, "the session is not readable in the app's plain storage", cannot be met with `Storage` ([[macos-app-link-scheme-app-id-and-session-hand-over]]). The pages do not say which version of NSH they describe; the app pins 0.7.2.
7. **The cookie rules of phase 2 do not fit a return from a sign-in provider.** The sign-in's cookie is `SameSite=Strict`, and the server refuses a changing request whose `Origin` is another address (`wrong_origin`). A browser that comes back from a sign-in provider arrives from another site: it sends no `Strict` cookie, and a SAML answer is a POST with the provider's `Origin`. Steps D2 and D3 below need a cookie and a route with rules of their own. Since 2026-12-03 SAML is a later step, so in this phase only D2's return needs them.
8. **Nothing in phase 3 runs a process.** The onboarding plan's check for step 3.1 says that a locked vault "stops all runs and says why". Runs come in a later phase. This plan proves what can be proven now: every route that needs a secret refuses with one error code, and the server says why.

## Goal

After the claim, the first org admin goes on through steps 3, 4 and 5 of setup in the browser: chooses the vault and saves the recovery kit, gives the AI model's key and sees it tested, and sets up how people sign in, single sign-on or local accounts or both. People then get in by their work account or by an invite link and a passkey. The macOS app signs in through the browser.

The phase is done when the five checks of the onboarding plan pass:

| Check | From the onboarding plan | How this plan reads it |
| --- | --- | --- |
| 3.1 | No secret appears in the database or the logs; a locked vault stops all runs and says why | As written for the first half. For the second: every route that needs a secret answers one error code while the vault is locked, and `GET /api/v1/setup` and `observatory status` say that the vault is locked. No run exists to stop yet (fact 8 above). Q confirms this reading in P0 |
| 3.2 | A wrong key fails the test with the provider's reason in plain words | As written. The provider's own text is never shown raw or logged: the server maps the provider's answer to an error code, and the app owns the sentence |
| 3.3 | Nobody can be invited before the org admin has signed in with their own work account | As written, for an install that uses single sign-on. An install with local accounts only has no work account to sign in with; the spec lets it invite once step 5 is done |
| 3.4 | An invite link works once; an account past its end date cannot sign in | As written |
| 3.5 | A person signs in to the macOS app with a passkey made in the browser; the session is not readable in the app's plain storage | As written. The second half depends on [[macos-app-link-scheme-app-id-and-session-hand-over]] |

### Not in this phase

- The interviews, units, limits and the first system: phases 4 and 5. After step 5 the app shows a page that says so, as phase 2's page after step 2 does.
- The Admin page (screen S7). Step 3.4 asks for "the mark in Admin", and no Admin page exists in `app/`. This plan builds one small list of people and accounts with the mark, and says in E5 that it is the seed of Admin, not Admin ([[how-an-invite-link-reaches-a-person]]).
- A mail server: phase 5, step 5.4. Invites are links that the org admin sends.
- Roles beyond the org admin. The database knows one role. Which roles an invited person gets is phase 4's (units and people); [[spec-q07-roles-fixed-set-organisation-define]] is open.
- A local AI model, and any call that sends a company's data to a model. Phase 3 stores the key and tests it. The first real use is the interviews of phase 4.
- SAML sign-in. Added on 2026-12-03: Q moved it to a later step, after a trial of its libraries ([[keys-and-sign-in-decisions]], decision 9). Its step D3 is kept under "Later".
- A cloud key service to unlock the vault. Q set it aside as the default in decision O16; the onboarding plan offers it "later".
- Upgrades of an install. The layout must not block them. One case cannot wait: an install written by phase 2 has no vault service ([[who-starts-and-looks-after-the-vault]]).
- A signed and notarised macOS app for download. Step F4 proves a packaged app on one Mac. A public download waits for [[repository-public-date]] and the app id.

## What phase 2 leaves for this phase

Each line is a note, a known issue or an open question from phase 2 that phase 3 must deal with.

| What phase 2 left | Page | Where this plan deals with it |
| --- | --- | --- |
| Phase 3 calls `recovery::make_set` to hand out the kit. It makes ten codes and ends the unused ones. It records no event and writes no log line, so phase 3 records the event itself, in the same transaction | [[install-and-claim]] ("Not in this phase"), [[emergency-rule]], [[emergency-rule-choices]] (choices 7 to 10) | B6 |
| Phase 3 is the first way to turn `single_sign_on_works` on. The application role may already update that column, and the action `setting.changed` is in the audit log's list | [[install-and-claim]], [[database]] | D4, [[sign-in-test-and-turning-single-sign-on-on]] |
| The emergency rule has run in tests only. "Phase 3 hands out the codes and turns the setting on; its plan must drive the rule through a browser" | [[install-and-claim]] (Risks) | D4 and G1 |
| A reset keeps the account's unused recovery codes, because phase 2 cannot hand out a new kit. "Phase 3 decides again once it can" | [[emergency-rule-and-reset-decisions]] (decision 2) | [[recovery-kit-shown-once]]; built in B6 |
| The count of recorded refusals, and the cap of refused emergency sign-ins, are ordered by the passkey's row. The step that first gives an account a second passkey must order both by the account | [[refusals-counted-once-an-account-has-two-passkeys]] | E4, [[second-passkey-for-one-account]] |
| A person named in the audit log can never be deleted. "Phase 3 brings invites and end dates, and needs the answer then" | [[removing-a-person-named-in-the-audit-log]] | E3. This plan ends an account and removes no person; the question stays Q's |
| Names and emails take invisible characters, and nothing is normalised. "A choice of rules is wanted before the phase that brings invites" | [[invisible-characters-in-names-and-emails]] | E1. It also decides how a person from single sign-on is matched by email (D1) |
| The server has no route to the internet. "It concerns the phase that first calls an AI model" | [[server-route-to-the-internet]] | A2, as Q answered on 2026-12-03 |
| The https front limits no client's requests | [[request-limit-at-the-front]] | A5. Phase 3 adds routes that a visitor can reach: the return from the sign-in provider, the invite link, the desktop hand-over |
| `next_step: null` means "no step this server knows is open", and the app then shows the vault's page | [[how-a-server-says-setup-is-finished]], [[setup-state-choices]] (choices 8, 36) | A3. After phase 3 the server names `vault`, `ai_model` and `sign_in`; `null` then lands on a page for the interviews. The question stays open for phase 5 |
| The page after step 2 says that the vault "comes with a later version"; `STEP_AFTER_THE_SERVERS` is `vault` | [[what-comes-after-choices]], [[app]] | B7 replaces the page; D6 writes the page after step 5 |
| The macOS app shows one notice that names no address | [[what-comes-after-choices]] (choices 15 to 19), [[app]] | F3 replaces it with the connect screen |
| The install's host name can change by one order, rename then reset, and then only the first org admin gets a new passkey. "Once other people have passkeys (phase 3), theirs still name the old host", and by Claude's reading the server would not start | [[install-host-name-after-the-claim]], [[host-name-change-through-the-host-tool]] | E2 makes more passkeys. Not solved in this plan; the install guide must say that a rename then costs every local account its passkey. Q decides in P0 whether that is enough for this phase |
| A new passkey's options wait in the server's memory, with room for 32 at the claim and 1 at a reset | [[where-the-passkey-ceremony-state-lives]], [[first-account-choices]] (choice 24) | E2: many invited people may make a passkey at the same hour. The step chooses the room and its key, as proposals |
| A person may act in no role in an audit event | [[a-person-acting-in-no-role]] | Every new event of phase 3 names its role or none. An org admin who changes a setting acts as org admin |
| An audit event's details hold no free text | [[audit-log-choices]] | C2 and D4: a provider's reason is one word of a fixed list in the event |
| The server logs the path of a request only | `CLAUDE.md`, [[observatory-server]] | D2: the return from a sign-in provider carries its code in the query string. D3: a SAML answer is in the body. Neither is logged |
| Firefox was never tried | [[firefox-in-the-first-release]] | D6, E5 and G1 test Chromium, as phase 2 does. Q's answer may add browsers |
| No passkey of a real device has been used against the product | [[phase-2-open-points]] (part 5) | F4 needs one: Q signs in to the macOS app with a passkey made in the browser |
| The licence file cannot cover what NSH's browser runtime holds | [[licences-of-the-nsh-runtime]] | F4: a packaged macOS app ships NSH's native runtime too. The same gap, in a second thing that ships |
| NSH's gaps in one list | [[what-to-report-to-nsh]] | F1 adds what the macOS trial finds, such as the Keychain |
| The host tool does not pin the server's image | [[server-image-pinned-by-the-host-tool]] | B3 pins the OpenBao image as Caddy and PostgreSQL are pinned. The server's image stays as it is |
| A second `observatory install --rewrite-files` makes every container anew; an install written before step D4 has no service `reset` | [[logs-lost-at-a-second-install-run]], [[reset-admin-on-an-install-written-before-the-reset-service]] | B3 adds services to the container file. An install written by phase 2 lacks them |
| The local trial runs at `http://localhost`, and its cookies are shared with every server on `localhost` | [[local-trial-cookies-shared-across-ports]] | D2 and G1: the trial is where single sign-on is tested against a test provider |
| No limit of wrong tries refuses a sign-in | [[where-sign-in-wrong-tries-are-counted]], [[sign-in-choices]] (choices 36 to 40) | E2: an invite's token is long and random, so the plan proposes no count for it, as for a session's token |
| Two real faults reached `main` unseen by the headless tests of the app | [[app-tests-in-a-real-browser]] | B7, C3, D6, E5: each screen's step runs its tests with `nsh test --target web` as well |
| One organisation per install, as a proposed choice | [[spec-q16-one-organisation-per-install]], [[database-choices]] (choice 18) | D1: one sign-in provider per install follows from it |
| The spec does not describe what phase 2 built | [[spec-changes-after-phase-2]] | G2 adds phase 3's differences to the same kind of proposal |
| Steps B4 and B5 are open; x86-64, a real server and CI are not proven | [[install-proven-on-x86-64]], [[ci-paused-on-github]] | P0. The server of B5 is also the place to prove the bundled vault after a real restart (B3). Settled on 2026-12-03: Q kept CI off, so B4 waits, and deferred B5; phase 3 starts without either, and what it meant to prove on B5's server is proven on a local install only until B5 is done ([[keys-and-sign-in-decisions]], decisions 15 and 16) |
| The app id is still `com.example.observatory` | `PRODUCT.md` ("Not decided"), [[phase-2-open-points]] (part 6) | F4, [[macos-app-link-scheme-app-id-and-session-hand-over]] |

## Approach

### What changes for the company

`observatory install` gains one question: whether to add the vault. With it, the install starts one more container that keeps running, OpenBao, and writes the vault's unlock key as a file in `secrets/`. Whether Observatory starts and looks after that vault, or only talks to it, is Q's ([[who-starts-and-looks-after-the-vault]]); the steps below are written for either answer and say where they differ. Answered on 2026-12-03 (option A): the install starts the vault, makes it ready once, turns on the one store that Observatory uses, and writes Observatory's narrow access as a file in `secrets/`. Upgrades and backups are the company's, with a page of the install guide. The unlock key is readable inside the vault's container only. `observatory install` also takes a file of the company's own certificate authorities, and gains the command `observatory single-sign-on off`, and a command that gives Observatory its access to the company's own vault (B5).

In the browser, setup goes on after step 2:

| Step | The person | The server |
| --- | --- | --- |
| 3 Vault | Chooses the vault that came with the install, or the company's own, whose address and access were given on the server (was "gives the address of the company's own and Observatory's access to it" until 2026-12-03). Sees three checks pass. Saves the recovery kit and ticks that it is saved; until the tick, opening the step again makes a new kit and ends the one before | Reaches the vault, proves its access, writes and reads back a test secret. Makes the kit: ten recovery codes and, for the bundled vault, a copy of the unlock key, by the way Q decides ([[recovery-kit-shown-once]], part 3) |
| 4 AI model | Chooses Anthropic or an OpenAI-compatible service, gives the key, and for a compatible service its address. Reads what leaves the network. Presses "Test the model" | Writes the key to the vault and nowhere else. Calls the provider once. Says which check failed |
| 5 Sign-in | Chooses single sign-on (OpenID Connect; SAML is a later step since 2026-12-03), local accounts, or both. For single sign-on: gives the provider's details, gives the provider Observatory's return address, and signs in once with their own work account | Checks the provider's answer. Once the org admin's own sign-in has passed, turns `single_sign_on_works` on. From then on the first admin's passkey alone is refused |

The three checks of the vault and of the model are the prototype's: "Reached …", "The token was accepted" or "The key was accepted", and a last proof (a test secret written and read back; the model answered).

### Parts in this repository

| Part | What phase 3 adds |
| --- | --- |
| `crates/observatory-server` | Modules for outgoing calls, the vault, the model providers, single sign-on, invites and the desktop hand-over. Seven migrations, 7 to 13 (was six, 7 to 12, until 2026-12-03, before the session moved to the person). A guard for routes that only an org admin may call. About 25 routes of the API (was 11) |
| `crates/observatory-cli` | The vault's service and files in the install, `status` with the vault's state, the file of the company's own certificate authorities, the command that gives Observatory its access to the company's own vault (B5), and `observatory single-sign-on off` (D7). Was "and whatever command [[who-starts-and-looks-after-the-vault]] gives the host tool" until 2026-12-03 |
| `app/` | Steps 3, 4 and 5; the sign-in screen's second way in; the invite's screen; the list of people with the mark; the macOS app's connect screen and hand-over |
| `deploy/` | The OpenBao image in the images file, pinned by its digest, with its notice. A C compiler for musl in the build image, for `ring` (A2). A record of every shipped image's licence (A6) |
| `scripts/` | A throwaway vault, a faked model provider and a test sign-in provider for the tests, beside the throwaway PostgreSQL; the browser test goes on through steps 3 to 5 |

### The fixed contract comes first

Phase 2 built D3, D4 and F4 side by side after one session fixed the API contract, and they still met in `error.rs`, `lib.rs`, `app/wording.ts` and the generated types. Phase 3 has five groups that can run side by side, so step A3 writes the contract before any of them starts:

- first, Q's decision of 2026-12-03 that a session hangs from the person, and how they signed in is a column of the session ([[keys-and-sign-in-decisions]], decision 10). Every later line of the contract is written on it;
- every new route, with its request and answer types and its body limit;
- every new error code, with its status;
- the number and the tables of each migration: 7 the session on the person (A3), 8 the steps of setup (A3), 9 the vault (B5), 10 the model provider (C2), 11 identities and the sign-in provider (D1), 12 invites and end dates (E1), 13 the desktop hand-over (F2). Was, until 2026-12-03: "7 the steps of setup (A3), 8 the vault (B5), 9 the model provider (C2), 10 identities and the sign-in provider (D1), 11 invites and end dates (E1), 12 the desktop hand-over (F2)";
- every new action and target of the audit log;
- the names of the new services, networks and secret files of the container file.

A builder who needs to leave the contract says so to the coordinator, who changes it for everyone.

### Outgoing calls (group A)

One module makes every outgoing call. It has one client, with a time limit for each call, a limit on the size of an answer, no following of redirects unless the caller asks, and a log line that names the host and never the path, a header or a body. A test holds that no key, token or code that a call carries reaches the log.

Three things about it are Q's: which crates it uses ([[licences-of-what-phase-3-adds]]), whose certificates it trusts, and how the server gets a route out ([[server-route-to-the-internet]]). The second matters to a company with its own certificate authority: its vault and its sign-in provider answer with certificates that no public list holds.

Q answered all three on 2026-12-03 ([[keys-and-sign-in-decisions]], decisions 1 and 6):

- **Crates:** `hyper-rustls` on the `hyper` that `axum` brings, with `rustls`, `ring` and `rustls-native-certs`. No `webpki-roots`, no `webpki-root-certs`, no OpenSSL. `ring` compiles C, and the build image has no C compiler for musl, so A2 adds one; A1 built `ring` for `aarch64` with `clang` and `llvm` in a throwaway container, and not for `x86_64`, for want of that processor's C headers.
- **Certificates:** the public authorities that the server's image carries (Debian's bundle in `distroless/static`), and a file of the company's own authorities that `observatory install` takes, as it takes the company's certificate for the front.
- **The route:** the server joins a network with a way out, and the one client calls only the hosts saved in setup. The install guide says that the program keeps this limit, not the network. The container file is laid out so that a proxy can be added later. Each new outside call is a line of the install's notice.

### The vault (group B)

The vault adapter is one Rust trait with what Observatory needs: read a secret, write one, remove one, and say how the vault is (ready, locked, cannot be reached, access refused). One implementation speaks the HTTP API that OpenBao and HashiCorp Vault share. The spec's "layer that allows others" is the trait. It uses no vault client crate: it calls the vault's few addresses through the one client of group A (decision 1).

What Q decided on 2026-12-03 ([[keys-and-sign-in-decisions]], decisions 2, 3, 7, 8 and 13):

- The host tool starts the bundled vault and makes it ready; Observatory's access to either vault is a file in `secrets/`, handed to the server as a Docker secret. For the company's own vault the access is given on the server, not in the browser, which changes the prototype's step 3.
- The bundled vault unlocks with OpenBao's static seal; its key is a file in `secrets/` that only the vault's container reads. The server's container never gets it.
- One OpenBao version, pinned by digest, ships with its notice. Only what was tested is called supported. HashiCorp Vault is tested once by hand, never in the gate or CI.
- The kit is "once per kit": until the tick, opening step 3 again makes a new kit and ends the one before.

A secret is kept under a name that Observatory makes, and the database keeps the name, never the value: the spec's "key reference in the vault". A test searches the database, the logs and the audit log for each secret after every test that writes one, as phase 2's tests do for codes and tokens.

A locked vault is a state, not a crash. The server starts, `/readyz` stays about the database, and each route that needs a secret answers one new error code. `GET /api/v1/setup` and `observatory status` say that the vault is locked. For the bundled vault the way forward is the recovery kit, and the install guide says how; which commands that takes depends on [[vault-versions-and-how-the-bundled-vault-unlocks]].

The recovery kit is made in step 3 for either kind of vault, as the spec says: it always holds the ten recovery codes, and for the bundled vault a copy of the unlock key ([[recovery-kit-and-the-vault-unlock-key]], answered by Q). What "shown once" means, where the copy of the unlock key comes from, and what a reset does to the codes from now on are Q's ([[recovery-kit-shown-once]]). "Once" was answered on 2026-12-03, as above. Where the copy of the unlock key comes from, the kit's form, and what a reset does to the codes are still open; decision 2 of [[emergency-rule-and-reset-decisions]] holds meanwhile. Because the server's container never gets the key, the server cannot put its copy into the kit by itself.

### The model provider (group C)

A second trait: test a key, and later send a request. Two implementations, Anthropic's API and the OpenAI API with an address that the person gives. The key goes from the request straight to the vault; the server keeps it in memory only for the call, and wipes it (`zeroize`, as for codes).

The live test is one call to the provider from the company's server. What it sends, what it costs the company and which model it names are Q's ([[model-provider-keys-the-live-test-and-what-leaves-the-server]]). The gate's tests never call a real provider: they call a small server that the tests start, which answers as each provider does, with the right key and with each kind of refusal. One step, C4, tries the real providers by hand.

### Single sign-on (group D)

OpenID Connect is built first, as the authorization code flow with PKCE. The state between the redirect and the return travels in a cookie that the server signs, as a sign-in's options do ([[sign-in-options-in-a-signed-cookie]]), with `SameSite=Lax`, because the return is a navigation from another site (fact 7). The provider's secret goes to the vault.

Since 2026-12-03 it is built on `oauth2` for the flow, without its default features, so that it calls through the one client of group A, and on `jsonwebtoken` with its feature `rust_crypto` to check the ID token. The checks that make OpenID Connect more than OAuth (issuer, audience, nonce, the times, the signing key) are written here, reviewed against the OpenID Connect Core specification, and documented check by check in the module, as `passkey.rs` documents WebAuthn's. The crate `openidconnect` is not used: 4.1.0 pins `rsa` 0.9.10, which carries RUSTSEC-2023-0071, and no advisory is ignored ([[keys-and-sign-in-decisions]], decision 5).

SAML is a group of its own steps, built only if Q keeps it in the first release ([[single-sign-on-libraries-and-saml-in-the-first-release]]). Q did not keep it, on 2026-12-03: OpenID Connect only in the first release, and SAML a later step after a trial of its libraries (decision 9). Its step, D3, is kept under "Later" below with its estimate.

A session starts only after every proof, as `CLAUDE.md` says for every sign-in. For a person from single sign-on the proof is the provider's checked answer, matched to a person. How that match is made, what account the session hangs from, which roles the person gets and how long their session lasts are Q's ([[single-sign-on-people-accounts-roles-and-sessions]]). Q answered on 2026-12-03 (decisions 10 and 11): the session hangs from the person; the first sign-in matches by email, only when the provider marks it verified, and later ones by the issuer and the subject; only a person who exists may sign in; no role comes from the provider's groups. The session's rules are the passkey's, because every session is in one table under one trigger. Whether an org admin can end a person's sessions at once, and what happens when the first org admin's work email is not the one they typed at step 2, are still open.

Turning `single_sign_on_works` on is the phase's sharpest moment. From then on the first org admin needs the passkey and a code from the kit, and every use is flagged. This plan orders the steps so that the setting cannot turn on before the kit is saved (B6 before D4). What must be proven before it turns on, who may turn it off again, and what the way back is when single sign-on breaks and the kit is lost, are Q's ([[sign-in-test-and-turning-single-sign-on-on]]). The way back was answered on 2026-12-03 (decision 12): a command on the server, `observatory single-sign-on off`, a flagged audit event, built in D7; `observatory reset-admin` does not change the setting. What the test must prove, and who turns the setting on, are still open.

Directory import is the least defined part of the phase: the spec says "People and teams can come from the directory" and names no source ([[directory-import-source-and-scope]]). Step D5 is not planned in detail until Q answers.

### Local accounts (group E)

An invite is a row with the digest of a random token, as a claim ticket and a session are, an expiry and a state. The link holds the token. The person who opens it gives nothing but a passkey: the org admin typed their name and work email when the invite was made. Making the passkey and using the invite up are one transaction, as the claim is, so a link works once also when two browsers open it at the same moment.

An account has an end date or none. A sign-in after the end date is refused in `every_proof`'s neighbourhood, the one place that decides, and a session of an ended account is refused at its next use. An ended account is kept, with its person ([[removing-a-person-named-in-the-audit-log]]).

Invites are refused until sign-in works: with single sign-on, until the org admin's own sign-in has passed (check 3.3); with local accounts only, until step 5 is done.

### The macOS app (group F)

The app cannot make or use a passkey for a company's address (decision O20). So it asks for the server's address, opens the browser there, and the person signs in as in any browser. The server then hands the app a session of its own through the app's link scheme. The hand-over follows the pattern of RFC 8252 with PKCE: the app makes a secret, sends its digest with the person to the browser, gets back a one-time code in the link, and trades the code and the secret for a session. Another app that takes the link has the code and not the secret.

F1 is a trial before anything is built on NSH's macOS side, as A2 of phase 2 was for passkeys: the link scheme, opening the browser, a host that the person types at run time (the app's `capabilities.network.hosts` is an empty list today), and where a secret can be kept. The scheme's name, the app id, and what to do while NSH has no Keychain are Q's ([[macos-app-link-scheme-app-id-and-session-hand-over]]).

### How this honours the intent's constraints

| Constraint | Its reason, in the intent's words | In this phase |
| --- | --- | --- |
| Open source | No part of setup may depend on a person from Bespoke Agentics, and the repository must never hold a customer's data or secrets | The bundled vault is OpenBao, under MPL-2.0. HashiCorp Vault is never shipped, only spoken to. Every new crate is under a licence of the list, or waits for Q's word ([[licences-of-what-phase-3-adds]]). The tests use keys and secrets that the tests make; step C4's real keys are Q's and never enter the repository. Since 2026-12-03: every new crate is inside the list with no new licence and no ignored advisory; the OpenBao image ships with a notice under Q's MPL-2.0 acceptance; HashiCorp Vault runs once by hand, never in the gate; and every shipped image has a record of its licence (A6) |
| Self-serve onboarding | An open-source user has no vendor to call | Each of the three steps has a test that names the failing check and its fix. The sign-in step gives a note to copy for IT, as the prototype shows. The locked vault names the recovery kit |
| Self-hosted | Data and agent activity must stay in the customer's network | The vault runs on the company's server or is the company's own. The new outside calls are named before they are made: the model provider (step 4 lists what is sent and what never is), the company's sign-in provider, and the directory if Q chooses a source outside the network. The reason, not the wording, asks one more thing: the server gets a route to named hosts only, not to the whole internet, if Q agrees ([[server-route-to-the-internet]]). The live test sends no company data ([[model-provider-keys-the-live-test-and-what-leaves-the-server]]). Q's answer of 2026-12-03: for this phase the server's own client keeps the limit to the saved hosts, the install guide says so plainly, and the container file is ready for a proxy; each new outside call is a line of the install's notice |
| A person decides | Nothing changes a rule, a skill, a limit or an access grant without a person, and every change is logged | An org admin chooses the vault, the model and the way to sign in; each is an audit event with who and when. Turning single sign-on on, an invite, an end date and a new kit are events. Directory import grants nothing by itself: who gets which role stays a person's decision in phase 4 |
| Prove it before it runs | A wrong rule on live work costs the business money and trust | Each step ends with a live test before setup goes on: the vault, the model, the org admin's own sign-in. Nothing in this phase touches work |
| Every run is explainable | A leader will not accept what they cannot explain | No run yet. The audit log gains the events above; a flagged event marks each emergency sign-in, and now happens in real installs |
| Plain words | The primary user is not technical | Every sentence is in `app/wording.ts` under its tests. "Vault", "passkey", "single sign-on" and "recovery kit" are each explained once on their screen, as the prototype does. An error code becomes a sentence that names its fix |
| Accessibility | WCAG 2.2 AA | Each screen's step measures what F5 of phase 2 measured: no sideways scroll, targets of 44 points, text size, contrast in both themes, focus to the error. The recovery kit must be readable by a screen reader and must not depend on a download alone |
| Technology | Rust back end, NSH front end, one design language | As phase 2. The macOS app is the same NSH app |
| Platforms | The desktop app supports macOS only at first release; other desktop users use the browser | Group F. Every step of setup works in the browser; the macOS app signs in through it |
| No invented facts | No customers, benchmarks or prices exist | The plan names no provider's price and no model. The prototype's "182 people", "1.4 seconds" and "Microsoft Entra ID" are sample data and appear nowhere in the product |

## Steps

Estimates are for one developer and are not measured. Phase 2 was estimated at about 14 working days; its steps were then built by agents in worktrees over five calendar days, with reviews, so take the days below as sizes, not dates. The total is about 60 days of work with directory import as sized here, and about 57 without it. SAML is no longer in the total: it is a later step of about 4 days and a review (see "Later"). Was, until 2026-12-03: "about 58 days of work with SAML and directory import as sized here, about 54 without SAML, and about 51 without both". The answers of 2026-12-03 added about 6 days (the build change and the authorities' file in A2, the session on the person in A3, the record of images in A6, the command for the company's own vault in B5, the OpenID Connect checks written here in D2, the command of D7) and took 4.5 away (SAML in D3, and the session work that leaves D1). These sizes are Claude's, as the first ones were. Q's own time is in P0 and in the column "Needs from Q" of the table under "Order".

Each step says what it needs from earlier steps and from Q. A question in bold blocks the step: do not build it on a guess.

### P0. Before building starts (Q)

Everything here is Q's, in this order. Nothing below P0 starts before its line is done, except where a line says so.

- [x] **P0.1 Merge the record of phase 2.** Done on 2026-12-02: Q had the record (`cd0f053`, `38af497`), this plan (`7cf94aa`, `edf46ab`) and the sweep of phase 2's known issues (`c43b57f`, [[phase-2-leftovers]]) merged into `main` and pushed. Merging this plan does not accept it: its status stays `draft`. Was, until then: "The branch `the-record` is two commits ahead of `main` … Neither branch is merged or pushed." See [[the-record]].
- [x] **P0.2 Decide whether B4 and B5 of phase 2 come first.** B4 needs CI turned on ([[ci-paused-on-github]]); B5 needs a Linux server with a public hostname. Phase 3 can start without either. But B3 below wants a real restart of a real server, and steps D2 and F4 want a real hostname with a trusted certificate; the server of B5 serves all three. See [[phase-2-open-points]], part 1. Done on 2026-12-03: neither comes first. Q kept CI off, so B4 waits, and deferred B5 ([[keys-and-sign-in-decisions]], decisions 15 and 16). Until B5 is done, B3's restart, D2's hostname and F4's hostname are proven on a local install only; each step says so.
- [x] **P0.3 Accept the choices of phase 2 that phase 3 builds on.** Done on 2026-12-03 for the rows that [[phase-2-choices-that-phase-3-builds-on]] names on its seven first pages: Q accepted them as written. The four pattern pages and the five light pages are not accepted; their rows stay `proposed`. A3 is no longer blocked by this line. The text as it was: Seven pages first, then four: [[phase-2-choices-that-phase-3-builds-on]] names the pages and the rows. A row that Q changes now costs a change to code that exists; changed after phase 3, it costs phase 3's code too. Not settled by the answers of 2026-12-03. It still blocks A3, and through A3 every group.
- [x] **P0.4 Answer the questions that block the most steps**, in the order of the table in "Risks and open questions": [[licences-of-what-phase-3-adds]], [[server-route-to-the-internet]], [[who-starts-and-looks-after-the-vault]], [[vault-versions-and-how-the-bundled-vault-unlocks]], [[single-sign-on-people-accounts-roles-and-sessions]], [[recovery-kit-shown-once]], [[sign-in-test-and-turning-single-sign-on-on]], [[single-sign-on-libraries-and-saml-in-the-first-release]]. Done on 2026-12-03 for every part that Q was asked ([[keys-and-sign-in-decisions]], decisions 1 to 13). Three pages are answered whole: the licences, the route out and the libraries. Parts that were not put to Q stay open on their pages, and "Risks and open questions" ranks them again: [[recovery-kit-shown-once]] parts 2 to 4, [[sign-in-test-and-turning-single-sign-on-on]] parts 1 and 2, [[single-sign-on-people-accounts-roles-and-sessions]] parts 5 and 6 in part, [[who-starts-and-looks-after-the-vault]] part 3, [[vault-versions-and-how-the-bundled-vault-unlocks]] part 3.
- [ ] **P0.5 Answer the questions that block one group each.** They can wait until their group starts: [[model-provider-keys-the-live-test-and-what-leaves-the-server]] (C), [[directory-import-source-and-scope]] (D5), [[how-an-invite-link-reaches-a-person]] and [[second-passkey-for-one-account]] (E), [[macos-app-link-scheme-app-id-and-session-hand-over]] (F), [[request-limit-at-the-front]] (A5).
- [ ] **P0.6 Confirm three readings of this plan.** That check 3.1's "stops all runs" is met, in this phase, by refusing every route that needs a secret (fact 8). That a small list of people with the mark stands in for Admin (E5). That a rename of the install's host, once other people have passkeys, costs each of them their passkey, and the install guide says so ([[install-host-name-after-the-claim]]).
- [ ] **P0.7 Arrange what only Q can bring.** A key at Anthropic and a key at one OpenAI-compatible service, for C4. An account at one sign-in provider that Q's own work account can sign in to, for D4's proof by hand. Whether a HashiCorp Vault may be run for B2 ([[licences-of-what-phase-3-adds]]): answered on 2026-12-03, once by hand, never in the gate or CI. The app id, and an Apple Developer account if F4 is to sign the app for other Macs.
- [x] **P0.8 Accept or change this plan.** Its status is `draft`. Only Q sets `approved`. Done on 2026-12-03: Q approved it, and its status is `approved` (was `draft` until 2026-12-03). Approved by Q, 2026-12-03 ([[keys-and-sign-in-decisions]], decision 14).

### A. Foundations (about 7.5 days; was about 4.5 until 2026-12-03)

- [x] **A1. Trial of the new crates and images against the licence rules.** In a throwaway branch, add each candidate crate of [[licences-of-what-phase-3-adds]] with the features the plan needs, and run the licence check, the advisories check and `cargo-about`. Record each crate's licence as `cargo-deny` reads it, every crate it brings, and every advisory. Record the licence of each image that would ship or that a test would run. *Check:* the question page holds a table of what was found, and names each crate and image that needs Q's word. *Estimate:* 0.5 day. *Needs:* nothing earlier. *From Q:* nothing to start; its result goes to Q. Done on 2026-12-02: the findings are under "Answer" in [[licences-of-what-phase-3-adds]], whose status stays open, and nothing of the trial was merged. Six things need Q's word: `webpki-roots` and `webpki-root-certs` (CDLA-Permissive-2.0, brought by `reqwest` 0.13 under any rustls feature, `rustls-platform-verifier`, `vaultrs`, and the defaults of `ureq`, `oauth2` and `openidconnect`); advisory RUSTSEC-2023-0071 in `rsa` 0.9.10, which `openidconnect` 4.1.0 pins; the OpenBao image (MPL-2.0); the HashiCorp Vault image (Business Source License 1.1); whether the rules cover images; and `samael`'s C libraries. `hyper-rustls` with `rustls`, `ring` and `rustls-native-certs` is inside the rules. Two findings for later steps: `ring` and `aws-lc-sys` do not build for the musl targets in `deploy/Dockerfile` as it stands, which has no C compiler for musl (A2); and `main` fails the advisories check today, because `sha2` 0.11.2 and `pin-project-lite` 0.2.18 have been yanked (`cargo update -p sha2@0.11.2 -p pin-project-lite`, not applied in A1, which changes no lock).
- [ ] **A2. Outgoing calls.** The module and its one client, as "Outgoing calls" above describes; the route out in the container file, with its golden files; a line in the install's notice for each new outside call. *Check:* a test calls a server that the test starts, over https with a certificate that the test made; a call to a host that is not allowed fails with one error; a test finds no header or body of a call in the log; in a local install the server reaches an allowed host and no other. *Estimate:* 1.5 days. *Needs:* A1. *From Q:* **[[licences-of-what-phase-3-adds]]**, **[[server-route-to-the-internet]]**.
  - Rewritten on 2026-12-03 from Q's answers ([[keys-and-sign-in-decisions]], decisions 1 and 6); the text above is kept as it was. **The client:** `hyper-rustls` with `rustls`, `ring` and `rustls-native-certs`, each in `[workspace.dependencies]` with `default-features = false` and only the features A1 tried (`http1`, `tls12`, `ring`, `native-tokio`). No `webpki-roots`, no `webpki-root-certs`, no OpenSSL; `deny.toml` gains no licence and no `ignore`. **The build change:** `deploy/Dockerfile` gains a C compiler for musl and the C headers that `ring` needs, for `aarch64` and `x86_64`; the image's build and `scripts/check_licence_texts.py` pass for both targets. **The route:** the server joins a network with a way out; the one client refuses every host that setup did not save; the container file is laid out so that a proxy can be added; the install guide says that the program keeps the limit. **Authorities:** the server trusts the bundle of its image and a file of the company's own authorities, which `observatory install` takes as it takes the company's certificate, and hands to the server as a file. **The notice:** one line for each new outside call. *Check:* as above, and: a test server whose certificate an authority of the company's file signed is reached with the file and refused without it; the server image builds for both processor types; the advisories check, run by hand, passes. Until B5 of phase 2 is done, "in a local install" is the only install this check runs on. *Estimate:* 2.5 days (was 1.5 until 2026-12-03: 0.5 for the build change, 0.5 for the authorities' file). *Needs:* A1. *From Q:* nothing more; answered on 2026-12-03.
- [ ] **A3. The contract, and setup's next three steps.** Write the contract of "The fixed contract comes first" as a page under `wiki/components/`. Migration 7 adds `vault`, `ai_model` and `sign_in` to `setup_step_known_step`; `Step::ALL` and the app's routing follow, so a signed-in browser after the claim gets `next_step: "vault"`. *Check:* one test per row of the landing table, now with the three steps; the app's tests read the server's own rows; the test `every_trigger_and_rule_of_the_schema_fires_always` passes. *Estimate:* 1 day. *Needs:* P0.3. *From Q:* the plan accepted.
  - Rewritten on 2026-12-03 from Q's decision 10; the text above is kept as it was. **The contract says first** that a session hangs from the person, and that how they signed in (passkey, passkey and recovery code, single sign-on, the macOS app's hand-over) is a column of the session. Every later line of the contract is written on that. **Migration 7, the session on the person**, comes before any other migration of the phase: `session.account_id` gives way to the person, with the column for how they signed in; the rules of a session, its trigger, `session::start`, `session::end_all_of`, the reset (`reset::finish`, which ends the account's sessions) and every test of them change in that one migration. A passkey and a recovery code still belong to the account. **Migration 8** adds `vault`, `ai_model` and `sign_in` to `setup_step_known_step` (was migration 7 until 2026-12-03). *Check:* as above, and: every test of sessions, sign-in, the emergency rule and the reset passes on the new table; a session's 12 hours and 7 days hold whatever way the person signed in; a reset ends that person's sessions; the list of rights in `tests/database/rights.rs` has the changed lines; the migration enables its trigger `ALWAYS`. *Estimate:* 2.5 days (was 1 until 2026-12-03: 1.5 for the session on the person). *Needs:* P0.3. *From Q:* the plan accepted (done on 2026-12-03); still **[[phase-2-choices-that-phase-3-builds-on]]** (P0.3).
- [ ] **A4. A guard for the org admin's routes.** One way for a route to say "a signed-in org admin only": it calls `session::use_live` on the pool, reads the person's role grant, and refuses with `not_signed_in` or a new code. Phase 2 has no such route. *Check:* tests for no session, an ended session, a signed-in person without the role, and an org admin; no route of groups B to F reads a session any other way. *Estimate:* 0.5 day. *Needs:* A3. *From Q:* nothing.
- [ ] **A5. The request limit at the front.** Whatever Q answers: a limit in the front, a limit in the server, or a written decision to have none with the reasons in the install guide. *Check:* depends on the answer; with a limit, a test of the install sends more than the limit and is refused, and a second address is not. *Estimate:* 1 day, less with no limit. *Needs:* A2. *From Q:* **[[request-limit-at-the-front]]**.
- [ ] **A6. A record of the images that phase 2 already ships.** Added on 2026-12-03, as a follow-up of Q's decision 4 ([[keys-and-sign-in-decisions]]): the licence rules cover every image in the images file. For each image that phase 2 ships, Caddy, PostgreSQL and the server's base `gcr.io/distroless/static-debian13`, read by hand the licence of the project and of the files of its base, at the pinned digest, and record it per image: inside the list, or a named exception with its notice. The server's base carries Debian's certificate bundle, whose `mozilla/certdata.txt` is under MPL-2.0: it gets its notice, as Q's MPL-2.0 acceptance asks. The record says where it lives (a section of `THIRD-PARTY-NOTICES.md`, or a page that it names) and is kept current with each pinned digest; the gate cannot check it. Note on [[dependency-licences-and-advisories]] done the same day. *Check:* each shipped image, OpenBao's once B3 pins it among them, has a row with its digest, its licences as read, where each was read, and its verdict; each licence outside the list is put to Q, by a question page, before anything else is built on that image. *Estimate:* 0.5 day. *Needs:* nothing earlier. *From Q:* nothing to start. The base files of these images were never read ([[images-and-start-choices]], choice 12), and an Alpine or Debian base may hold licences outside the list, such as the GPL; if so, only Q can name an exception, or the image must change.

### B. The vault, step 3.1 (about 14 days; was about 13 until 2026-12-03)

Q's answers of 2026-12-03 ([[keys-and-sign-in-decisions]], decisions 2, 3, 7, 8 and 13) change B1, B2, B3, B5, B6 and B7. Each changed step keeps its first text and gains a dated line below it.

- [ ] **B1. The vault adapter.** The trait and its implementation for the shared HTTP API; the four states of a vault; `scripts/` gains a throwaway OpenBao for the tests, started and removed as the throwaway PostgreSQL is. *Check:* tests write, read and remove a secret; a locked vault, a vault that cannot be reached and a refused token each give their own state; after each test no secret is in the database, the log or the audit log. *Estimate:* 2 days. *Needs:* A2. *From Q:* **[[vault-versions-and-how-the-bundled-vault-unlocks]]** (which versions the tests run), **[[who-starts-and-looks-after-the-vault]]** (what Observatory's access is).
  - 2026-12-03: **First**, check which OpenBao version first has the static seal, in OpenBao's own documentation and release notes, and record it on [[vault-versions-and-how-the-bundled-vault-unlocks]]; the one pinned version must be at or after it. The adapter uses no vault client crate: it calls the vault's few addresses through A2's client. Observatory's access is narrow, to the one store, read from a file as the server reads its database password. The throwaway OpenBao of the tests runs the one pinned version, with the static seal, as the install will; it is pinned by digest, and as a test image it is outside the licence rules. *From Q:* nothing more; answered.
- [ ] **B2. The same tests against HashiCorp Vault.** *Check:* B1's tests pass against HashiCorp Vault at the versions Q names, by the route Q allows: in the gate, in a check outside the gate, or by hand with the result recorded. *Estimate:* 0.5 day. *Needs:* B1. *From Q:* **[[licences-of-what-phase-3-adds]]** (whether a test may run that image at all).
  - 2026-12-03: **By hand, once**, never in the gate or CI (decision 3). A person runs B1's tests against one HashiCorp Vault version, pinned by digest, and the work item records the version, the digest, the result and the date. Only that version is called supported. Nothing in the repository starts that image. *From Q:* nothing more; answered.
- [ ] **B3. The bundled vault in the install.** The install's question; the service in the container file, on an internal network that only the server shares, with its volume, its health check and `stop_grace_period`; the pinned image in the images file with its notice; the unlock key as a file in `secrets/`; the vault made ready for Observatory. *Check:* golden files for each certificate route with and without the vault; in a local install the vault is ready after `observatory install`; after `docker compose restart` it is ready again with no person's help; the unlock key and Observatory's access are in no log, no container's environment and no file outside `secrets/`. Once on the server of B5, the same after a restart of the machine. *Estimate:* 3 days. *Needs:* B1. *From Q:* **[[who-starts-and-looks-after-the-vault]]**, **[[vault-versions-and-how-the-bundled-vault-unlocks]]**, **[[licences-of-what-phase-3-adds]]** (shipping the image).
  - 2026-12-03 (decisions 2, 7, 8 and 16): `observatory install` starts the vault, makes it ready once, turns on the one store that Observatory uses, and writes Observatory's narrow access to that store as a file in `secrets/`. The vault unseals itself with OpenBao's static seal; its key is a file in `secrets/` that only the vault's container reads, and the server's container is never given it. The image is the one pinned OpenBao version, by digest, named with its version and where its source is in `THIRD-PARTY-NOTICES.md` and the shipped licence file, and recorded with A6's images. The install guide gains a page on the vault's upgrades and backups, which are the company's (G2). B3 also proposes, for Q's review, what becomes of the vault's first, all-powerful access once the install has made the vault ready. **The restart of a real machine is proven on a local install only until B5 of phase 2 is done**: Q deferred B5 on 2026-12-03. *From Q:* nothing more to start. Still open: whether a later run can add the vault to an install that has none (part 3 of [[who-starts-and-looks-after-the-vault]]); until then B3 builds the install's question and not the later addition.
- [ ] **B4. A locked vault.** The error code, the state in `GET /api/v1/setup` and `observatory status`, and the sentence that names the recovery kit. *Check:* this is check 3.1's second half as P0.6 reads it: with the vault sealed in a test, every route that needs a secret answers the code, the server stays up, and the state says "locked"; unsealed again, the same routes work with no restart of the server. *Estimate:* 1 day. *Needs:* B1, A3. *From Q:* P0.6.
  - 2026-12-03: also **[[vault-versions-and-how-the-bundled-vault-unlocks]]**, part 3, which Q was not asked: whether the server starts and says "locked", as this step assumes, and which command puts a kit's copy of the key back. The sentence that names the recovery kit says what that answer gives.
- [ ] **B5. Step 3 on the server.** Migration 9 (was 8 until 2026-12-03): the spec's record "Vault setting" (kind, address, unlock mode, recovery kit saved by and when). Routes to choose the vault and to test it with the prototype's three checks. For the company's own vault, Observatory's access is kept where Q decides. *Check:* tests for each of the three checks failing in turn, each with its own code; a wrong address cannot make the server call a host that is not allowed; the step is marked done only after the kit is saved (B6). *Estimate:* 2 days. *Needs:* B1, A3, A4. *From Q:* **[[who-starts-and-looks-after-the-vault]]**.
  - 2026-12-03 (decision 7): Observatory's access to the company's own vault is given **on the server, as a file in `secrets/`**, not in the browser. This changes the prototype's step 3, whose form asks for "Access token for Observatory". The plan's command: `observatory vault connect --address <address>`, which reads the access from standard input, so that it is in no shell history and no process list, writes it as a file in `secrets/` beside the database passwords, writes the address into the settings, and starts the server's container again so that it gets the file. Step 3 in the browser then offers the company's own vault only when that file is there, shows the address it holds, and runs the three checks; without the file it names the command. The vault's own access never passes through the browser or the database. *Check:* as above, and: the command's tests, with the golden files of the settings; the access is in no log, no container's environment and no file outside `secrets/`. *Estimate:* 3 days (was 2 until 2026-12-03: 1 for the command). *From Q:* nothing more; answered.
- [ ] **B6. The recovery kit.** One route makes the kit: `recovery::make_set` for the first org admin's account, the event of a new kit in the same transaction, and the copy of the unlock key for the bundled vault. A second route records that it is saved. The reset's rule for the codes, as Q now decides it. *Check:* the ten codes of a kit each sign the emergency account in once while the setting is on (driven with the setting turned on by the test, until D4); a second kit ends the first one's codes; the kit's contents are in no log and no audit event; the cases of "once" behave as Q decided, each with a test. *Estimate:* 2 days. *Needs:* B5. *From Q:* **[[recovery-kit-shown-once]]**.
  - 2026-12-03 (decision 13): **once per kit.** Until the person ticks "I have saved it", each opening of step 3 makes a new kit, which ends the codes of the one before; each new kit is an audit event in the same transaction. After the tick, setup shows no kit again. A reset keeps the unused codes, by decision 2 of [[emergency-rule-and-reset-decisions]], until Q decides part 4 of [[recovery-kit-shown-once]]. *Check:* as above, and: a second opening before the tick ends the first kit's codes and records a second event; an opening after the tick makes no kit. *From Q:* still **[[recovery-kit-shown-once]]**, part 3: who prints the copy of the unlock key. The server's container never gets the key (decision 8), so the server cannot read it for the kit. The codes can be built before that answer; the bundled vault's copy cannot.
- [ ] **B7. Step 3 in the app.** The choice, the form for the company's own vault, the three checks as they pass, the kit and the tick. It replaces the page after step 2. *Check:* tests for each path and each error; screenshots at 1440 and 390 points wide, light and dark, measured as in F5 of phase 2; the tests also pass with `nsh test --target web`. *Estimate:* 2.5 days. *Needs:* the contract (A3); B5 and B6 to run against a real server. *From Q:* **[[recovery-kit-shown-once]]**.
  - 2026-12-03: the form for the company's own vault has no field for the access; it names `observatory vault connect` when the server holds no access (B5). The kit's page says, before the tick, that opening the page again makes the kit on screen useless (decision 13). *From Q:* still **[[recovery-kit-shown-once]]**, parts 2 and 3: the kit's form, and the unlock key's copy.

### C. The model provider, step 3.2 (about 5 days)

- [ ] **C1. The provider layer and two adapters.** The trait, Anthropic's API and the OpenAI API with a given address; each refusal of a provider mapped to one of a fixed list of reasons; a faked provider for the tests. *Check:* against the faked provider: a right key passes; a wrong key, a key without credit, an address that answers something else, a time-out and a model that does not exist each give their own reason; no key is in a log. *Estimate:* 2 days. *Needs:* A2. *From Q:* **[[model-provider-keys-the-live-test-and-what-leaves-the-server]]**.
- [ ] **C2. Step 4 on the server.** Migration 10 (was 9 until 2026-12-03): the spec's record "Model provider" (provider, address, key reference in the vault, last test). One route saves and tests. The key goes to the vault first; the database gets its name. *Check:* this is check 3.2: a wrong key fails the test, and the answer's code is the provider's reason; a locked vault answers B4's code; the key is in the vault and nowhere else; the event names the provider and never the key. *Estimate:* 1 day. *Needs:* C1, B1, A3, A4. C1 and C2 can be built against an in-memory vault until B1 lands. *From Q:* the same question.
- [ ] **C3. Step 4 in the app.** The two providers, the address for a compatible service, the key's field, "What leaves your network", the three checks. *Check:* as B7's; and a sentence for each reason of C1 that names its fix. *Estimate:* 1.5 days. *Needs:* the contract. *From Q:* the words of "What leaves your network" ([[model-provider-keys-the-live-test-and-what-leaves-the-server]]).
- [ ] **C4. The real providers, by hand.** In a local install with the route out: a right and a wrong key at Anthropic, and at one OpenAI-compatible service. *Check:* the four results are recorded in the work item, with what each provider answered in words of the fixed list, and no key. *Estimate:* 0.5 day. *Needs:* C2, C3. *From Q:* the two keys (P0.7), about 20 minutes.

### D. Single sign-on, step 3.3 (about 14 days; about 11 without directory import)

Was "about 16.5 days; about 9.5 without SAML and directory import" until 2026-12-03. Since then group D builds OpenID Connect only; SAML's step, D3, is under "Later" ([[keys-and-sign-in-decisions]], decision 9), and a new step, D7, builds the way back.

- [ ] **D1. People from single sign-on in the database.** Migration 11 (was 10 until 2026-12-03): the spec's record "Sign-in provider" (kind, address, app id, secret reference, directory import on or off, last test), and how a person's identity at the provider is tied to a person. `session` as Q's answer needs it. The spec's "The Person record gains how they sign in". *Check:* a test writes and reads each table; the list of rights has their lines; a person from single sign-on can hold a session, and the rules of a session (12 hours, 7 days, or what Q decides) hold for it. *Estimate:* 1.5 days. *Needs:* A3. *From Q:* **[[single-sign-on-people-accounts-roles-and-sessions]]**, [[invisible-characters-in-names-and-emails]] (how two emails are compared).
  - 2026-12-03 (decisions 10 and 11): `session` already hangs from the person, since A3's migration 7; D1 does not touch it. Migration 11 (was 10 until 2026-12-03) holds the sign-in provider and a table that ties a person to the provider's issuer and subject, one row for each person, unique on the pair. The rule of the match is in one function: at the first sign-in, a person whose email equals the provider's, only when the provider marks the email as verified, and then the tie is written; at every later sign-in, the tie alone. No row of `person` is ever made by a sign-in, and no role grant comes from the provider. *Check:* as above, and: an unverified email finds nobody; a verified email of a person who does not exist finds nobody; after the tie, a changed email at the provider still finds the person; a second person cannot take a tie that exists. *Estimate:* 1 day (was 1.5 until 2026-12-03; the session's change moved to A3). *From Q:* nothing more; answered. [[invisible-characters-in-names-and-emails]] still decides how two emails are compared; until it is answered, the comparison is `lower(email)`, as the table's uniqueness is.
- [ ] **D2. OpenID Connect sign-in.** Routes to save the provider's details (the secret to the vault), to start a sign-in and to take the return. The state in a signed cookie with `SameSite=Lax`; the checks of the id token; the return's query string never logged. A test provider in a container for the tests. *Check:* a test signs a person in through the test provider; a return with a wrong state, a replayed code, a token for another client, an expired token and a token signed by another key are each refused with one code and one log word; no crafted return gives `internal`; the code and the tokens are in no log. *Estimate:* 3 days. *Needs:* D1, A2, B1. *From Q:* **[[single-sign-on-libraries-and-saml-in-the-first-release]]**, **[[single-sign-on-people-accounts-roles-and-sessions]]**.
  - 2026-12-03 (decisions 5, 11 and 16): built on `oauth2`, without its default features, for the flow, and `jsonwebtoken` with `rust_crypto` for the ID token; not on `openidconnect`. The checks of OpenID Connect Core that make the ID token trusted (issuer, audience and authorized party, nonce, issued-at and expiry, the signing algorithm and key from the provider's published keys) are written here. The module's documentation maps each check to its section of OpenID Connect Core, as `passkey.rs` does for WebAuthn. A review against that specification, by someone who did not write it, comes before D2 is merged. The advisories check, run by hand, passes with no `ignore`. A passed sign-in matches the person by D1's rule and starts a session on that person, with "single sign-on" as how they signed in. The test sign-in provider is an image that tests run only, so the licence rules do not cover it. **A real hostname with a trusted certificate is proven on a local install only until B5 of phase 2 is done**; the trial at `http://localhost` is where the test provider runs. *Check:* as above, and: a token with `alg` none, with a key the provider did not publish, with a wrong `azp`, and with a nonce of another sign-in are each refused. *Estimate:* 4 days and the review (was 3 until 2026-12-03: 1 for the checks written here). *From Q:* nothing more; answered.
- [ ] ~~**D3. SAML sign-in.**~~ Only if Q keeps SAML in the first release. The provider's data, the request, and the answer's route with rules of its own for `Origin`; the signature and the conditions of an answer. A cold review of this step alone, by someone who attacks it. *Check:* a test signs a person in through the test provider; an unsigned answer, an answer with a second assertion wrapped around the signed one, an answer for another audience, an expired one and a replayed one are each refused; the XML reader resolves no outside entity. *Estimate:* 4 days and the review. *Needs:* D1, D2. *From Q:* **[[single-sign-on-libraries-and-saml-in-the-first-release]]**.
  - ~~In this phase~~ **Moved to "Later" on 2026-12-03**: Q kept SAML out of the first release (decision 9). It is not built in phase 3, and its 4 days are not in the totals. See "Later" below.
- [ ] **D4. The sign-in test, and turning single sign-on on.** The org admin's own sign-in through the provider is the test. When it passes, and the kit is saved, the server turns `single_sign_on_works` on and records `setting.changed`. The failing check, the fix and the note for IT when it does not pass. Whatever way back Q decides. *Check:* this is check 3.3's first half: the setting cannot turn on before a sign-in of the org admin's own identity has passed, nor before the kit is saved; after it, in a browser, the first admin's passkey alone is refused, the passkey and a code of the kit sign in, and the audit log holds a flagged event for each. This is the first run of the emergency rule in a real install. *Estimate:* 2 days. *Needs:* D2, B6. *From Q:* **[[sign-in-test-and-turning-single-sign-on-on]]**; the provider account of P0.7 for one proof by hand.
  - 2026-12-03: the way back is decided (decision 12) and is its own step, D7. The org admin's sign-in passes the test when D1's match finds the org admin themselves, which needs their work email at the provider to be the one they typed at step 2, verified by the provider. *From Q:* still **[[sign-in-test-and-turning-single-sign-on-on]]**, parts 1 and 2 (what the test proves; who turns the setting on), and **[[single-sign-on-people-accounts-roles-and-sessions]]**, part 6 (what happens when the org admin's work email differs).
- [ ] **D5. Directory import.** Not planned in detail: the source and the scope are Q's. *Check:* to be written with the answer. At the least: people come in as people who cannot sign in until a person lets them; an import grants no role; a second import makes no second person. *Estimate:* 3 days as a size for one source; more for each further source. *Needs:* D1, D2. *From Q:* **[[directory-import-source-and-scope]]**.
- [ ] **D6. Step 5 in the app, and the sign-in screen's second way in.** The choice of single sign-on, local accounts or both; the provider's form with the return address to copy; "Test sign-in" and its failed case; the sign-in screen gains "Sign in with your work account" beside the passkey. The page after step 5. *Check:* as B7's; and the sign-in screen never tells a visitor the company's name ([[company-name-before-sign-in]]) or which provider an install uses beyond what the button must say, as Q decides. *Estimate:* 3 days. *Needs:* the contract; D2 and D4 to run against a real server. *From Q:* **[[sign-in-test-and-turning-single-sign-on-on]]**.
  - 2026-12-03: single sign-on is OpenID Connect only; the screen offers no SAML. *From Q:* still **[[sign-in-test-and-turning-single-sign-on-on]]**, part 2 (one press, or a second deliberate press).
- [ ] **D7. The way back: `observatory single-sign-on off`.** Added on 2026-12-03, from Q's decision 12. A command of the host tool, run on the server, which runs a one-off container of the server's admin command, as `observatory reset-admin` does, and turns `single_sign_on_works` off. It records a flagged audit event, `setting.changed` with the setting and its new value, acting by command. It prints what changed: the first org admin's passkey alone signs in again. `observatory reset-admin` does not change the setting, and D7 does not touch the passkeys or the codes. *Check:* with the setting on, the command turns it off, and the next sign-in of the emergency account with its passkey alone passes; the audit log holds one flagged event for the command; a second run with the setting off changes nothing and says so; a reset leaves the setting as it was; the golden files of the host tool's help. *Estimate:* 1 day. *Needs:* D4. *From Q:* nothing. Whether the audit log's rule `audit_event_server_acts_by_command` takes this action as it is, or needs a migration, is for the contract (A3).

### E. Local accounts, step 3.4 (about 8 days)

- [ ] **E1. Invites and end dates in the database.** Migration 12 (was 11 until 2026-12-03): the spec's record "Invite" (person, link state, expiry, sent how); `account` gains "invited by" and "end date" (the fields that [[database-choices]], choice 29, left for this phase). The rules for names and emails, as Q decides them. *Check:* a test writes and reads each; the rights' lines; an invite is used once by the database's own rule, as a setup code is. *Estimate:* 1 day. *Needs:* A3. *From Q:* **[[how-an-invite-link-reaches-a-person]]**, [[invisible-characters-in-names-and-emails]].
- [ ] **E2. Invites on the server.** Routes for an org admin to make, list and cancel an invite, and for the invited person to open the link and make a passkey with `passkey::RelyingParty`. Making the passkey and using the invite up are one transaction. Refused until sign-in works. *Check:* this is check 3.4's first half and 3.3's second: a link works once, also with two browsers at the same moment; an expired or cancelled link is refused; no invite can be made before step 5 allows it; the token is in no log and no audit event; the events name who invited whom. *Estimate:* 2.5 days. *Needs:* E1, A4. *From Q:* **[[how-an-invite-link-reaches-a-person]]**.
- [ ] **E3. End dates.** A sign-in of an account past its end date is refused; its sessions are refused at their next use; an org admin can set, change and remove the date. The emergency account takes no end date. *Check:* this is check 3.4's second half: an account past its end date cannot sign in, and a session started before the date stops working after it; the refusal's code tells the person to ask their org admin. *Estimate:* 1 day. *Needs:* E1, E2. *From Q:* nothing new; [[removing-a-person-named-in-the-audit-log]] stays open.
- [ ] **E4. A second passkey, if Q allows one.** The way to add it, and the two counts ordered by the account's row. If Q allows none: a rule of the database that an account holds one passkey, so that the counts stay right by construction. *Check:* with two passkeys, 20 refusals at the same moment, ten for each, record exactly 10 events; or the database refuses a second passkey. *Estimate:* 0.5 day for the rule, 1.5 days for the second passkey with its screen. *Needs:* E2. *From Q:* **[[second-passkey-for-one-account]]**.
- [ ] **E5. The app: the invite's screen and the list of people.** The screen an invited person lands on (their name, the company's name only after they are in, "Create a passkey"); the org admin's list of people and accounts, with the mark of a local account, who invited them and the end date; making an invite and copying its link. *Check:* as B7's; an invited person without a device for passkeys is told what to use; the link's token is never in the page's address after the page has read it. *Estimate:* 3 days. *Needs:* the contract; E2 and E3 to run against a real server. *From Q:* P0.6 (the list stands in for Admin).

### F. The macOS app, step 3.5 (about 7 days)

- [ ] **F1. Trial on macOS.** A throwaway NSH app that claims a link scheme, opens the browser, takes a link back, calls a host that was typed at run time, and stores a value. Record what works in `nsh run` and what needs a packaged app; where `Storage` writes; whether any documented way reaches the Keychain. *Check:* the results are on the question page, and [[what-to-report-to-nsh]] has each gap. *Estimate:* 0.5 day. *Needs:* nothing earlier. *From Q:* nothing; it runs on the Mac that builds.
- [ ] **F2. The hand-over on the server.** Migration 13 (was 12 until 2026-12-03). A page of the web app that a signed-in person lands on from the macOS app and confirms; a one-time code bound to the app's digest; a route that trades the code and the secret for a session of the app's own. How the app's requests pass the checks of `Host` and `Origin`, and how its session is told from a browser's. *Check:* the code works once and for 60 seconds or what the contract says; without the right secret it is refused; a signed-out browser gets no code; the app's session ends by itself as a browser's does, and a sign-out in the app ends it on the server; no code or token is in a log. *Estimate:* 2.5 days. *Needs:* A3, A4. *From Q:* **[[macos-app-link-scheme-app-id-and-session-hand-over]]**.
- [ ] **F3. The connect screen and the app's sign-in.** The server address, checked with `GET /api/v1/status`; "Sign in" opens the browser; the link back; the session kept where Q decides; the app then shows what the browser shows. It replaces the desktop notice. *Check:* tests for a wrong address, a server that is not Observatory, a link with a wrong state, a cancelled sign-in; the app's `capabilities` grant no more hosts and no more schemes than it needs, held by `app/config.test.ts`. *Estimate:* 3 days. *Needs:* F1, F2. *From Q:* the same question.
- [ ] **F4. A packaged app, proven by hand.** `nsh package app --target macos`, with the real app id. *Check:* this is check 3.5: Q signs in to the packaged macOS app with a passkey made in the browser, on an install with a real hostname; after it, a search of the app's storage file and its folder finds no session token. *Estimate:* 1 day. *Needs:* F3, an install with a trusted certificate. *From Q:* the app id, the Mac and a real passkey, about 20 minutes; an Apple Developer identity only if the app must run on another Mac.
  - 2026-12-03: Q deferred B5 of phase 2 (decision 16), so no install with a public hostname and a trusted certificate exists. **Check 3.5 is proven on a local install only until B5 is done**: the trial on Q's Mac, at the address it serves. Once B5's server exists, F4 runs again there.

### G. End to end, and the record (about 4.5 days)

- [ ] **G1. The browser test goes on through steps 3 to 5.** On the stack that `scripts/test-install.sh` installs, with the bundled vault, the faked model provider and the test sign-in provider as containers beside it: step 3 with the kit, step 4, step 5 with the org admin's own sign-in, then the emergency sign-in with a code of the kit, an invite opened in a second browser, an ended account, and a restart of every container. The search for secrets gains the vault's unlock key, Observatory's access to the vault, the model's key, the provider's secret, every recovery code, every invite's token and every hand-over code. *Check:* the test passes, on the Mac and in the Linux container; the search proves for each new kind of place, the vault's logs among them, that it can find a text there, and finds none of the secrets. *Estimate:* 3 days. *Needs:* every group. *From Q:* nothing.
  - 2026-12-03: no SAML. The test also opens step 3 a second time before the tick and finds the first kit's codes refused (decision 13); runs `observatory single-sign-on off` and signs the first org admin in with the passkey alone (D7); and finds the access to the company's own vault, given by `observatory vault connect`, in no place the search covers. The restart is of the containers on the machine that runs the test: a restart of a real server waits for B5 of phase 2.
- [ ] **G2. The record.** Work items for each step; the component pages; the install guide with the vault, the kit, the locked vault, the way back when single sign-on breaks, and the rename's cost; the spec's differences as a proposal; `CLAUDE.md`, `README.md` and `PRODUCT.md` where a confirmed fact changed; the onboarding plan's phase 3. *Check:* as G2 of phase 2: every step has a work item that this plan links, and each statement of the guide names what it was checked against. *Estimate:* 1.5 days. *Needs:* every step. *From Q:* the review.
  - 2026-12-03: the install guide also gains the bundled vault's upgrades and backups, which are the company's (decision 7); the file of the company's own authorities and the route out, with the plain sentence that the server's program keeps the limit to the saved hosts (decision 6); `observatory vault connect` (B5); and `observatory single-sign-on off` as the way back (D7). The spec's differences go into `docs/proposals/spec-changes-after-phase-2/README.md`, whose section "After phase 3's decisions" was started on 2026-12-03.

### Later: not in phase 3

Kept here with their estimates, so that the work is not lost. They are not in the totals above.

- [ ] ~~**D3. SAML sign-in.**~~ Moved here on 2026-12-03 (decision 9). It becomes its own later step, which starts with a trial of SAML's libraries: [[single-sign-on-libraries-and-saml-in-the-first-release]] found no proven pure-Rust library, and `samael` needs `libxml2`, `xmlsec1` and OpenSSL. The step's text stays in group D above. *Estimate:* 4 days and a review, after the trial.

### Order

Recomputed on 2026-12-03 from Q's answers. A cell that changed keeps its old value as "was …". **Bold** in the last column is a question that still blocks the step.

| Step | Days | Needs | Needs from Q |
| --- | --- | --- | --- |
| P0 | Q's time | — | What is left in it: P0.3, P0.5, P0.6, P0.7 |
| A1 | 0.5 | — | Done on 2026-12-02; Q answered on 2026-12-03 |
| A2 | 2.5 (was 1.5) | A1 | — (was "Licences; the route out", answered 2026-12-03) |
| A3 | 2.5 (was 1) | P0.3 | Done 2026-12-03: the named rows of [[phase-2-choices-that-phase-3-builds-on]] accepted (P0.3), and the plan accepted. Was blocked by P0.3 until then |
| A4 | 0.5 | A3 | — |
| A5 | 1 | A2 | **[[request-limit-at-the-front]]** |
| A6 (new) | 0.5 | — | — to start; a licence outside the list goes to Q |
| B1 | 2 | A2 | — (was "Vault versions; who looks after the vault", answered) |
| B2 | 0.5 | B1 | — (was "Whether a test may run HashiCorp Vault", answered: by hand once) |
| B3 | 3 | B1 | — to build the install's question (was "Who looks after the vault; the unlock; shipping the image", answered). Adding the vault later: **[[who-starts-and-looks-after-the-vault]]**, part 3 |
| B4 | 1 | B1, A3 | **P0.6** (the reading of check 3.1); **[[vault-versions-and-how-the-bundled-vault-unlocks]]**, part 3 |
| B5 | 3 (was 2) | B1, A3, A4 | — (was "Where Observatory's access to the company's own vault is kept", answered) |
| B6 | 2 | B5 | **[[recovery-kit-shown-once]]**, part 3, for the bundled vault's key (was "What 'shown once' means", answered) |
| B7 | 2.5 | A3; B5, B6 | **[[recovery-kit-shown-once]]**, parts 2 and 3 |
| C1 | 2 | A2 | **[[model-provider-keys-the-live-test-and-what-leaves-the-server]]** |
| C2 | 1 | C1, B1, A3, A4 | The same question, through C1 |
| C3 | 1.5 | A3 | The same question: the words of what leaves the network |
| C4 | 0.5 | C2, C3 | Two keys (P0.7) |
| D1 | 1 (was 1.5) | A3 | — (was "How a person from single sign-on maps", answered) |
| D2 | 4 (was 3) | D1, A2, B1 | — (was "The library", answered) |
| ~~D3~~ | ~~4~~ moved to "Later" | ~~D1, D2~~ | Answered: SAML is not in the first release |
| D4 | 2 | D2, B6 | **[[sign-in-test-and-turning-single-sign-on-on]]**, parts 1 and 2; **[[single-sign-on-people-accounts-roles-and-sessions]]**, part 6; a provider account (P0.7). The way back: answered |
| D5 | 3 | D1, D2 | **[[directory-import-source-and-scope]]** |
| D6 | 3 | A3; D2, D4 | **[[sign-in-test-and-turning-single-sign-on-on]]**, part 2 (was "—") |
| D7 (new) | 1 | D4 | — |
| E1 | 1 | A3 | **[[how-an-invite-link-reaches-a-person]]**; the rules for emails |
| E2 | 2.5 | E1, A4 | The same question |
| E3 | 1 | E1, E2 | — |
| E4 | 0.5 to 1.5 | E2 | **[[second-passkey-for-one-account]]** |
| E5 | 3 | A3; E2, E3 | **P0.6** (the list stands in for Admin); [[single-sign-on-people-accounts-roles-and-sessions]], part 5 (ending a person's sessions from the list) |
| F1 | 0.5 | — | — |
| F2 | 2.5 | A3, A4 | **[[macos-app-link-scheme-app-id-and-session-hand-over]]** |
| F3 | 3 | F1, F2 | The same question: where the session is kept |
| F4 | 1 | F3 | The app id; a Mac and a passkey. A real hostname waits for B5 of phase 2 |
| G1 | 3 | all | — |
| G2 | 1.5 | all | The review |

| Group | Days | Was, until 2026-12-03 |
| --- | --- | --- |
| A | 7.5 | 4.5 |
| B | 14 | 13 |
| C | 5 | 5 |
| D | 14, or 11 without D5 | 16.5, or 9.5 without SAML and D5 |
| E | 8 to 9 | 8 |
| F | 7 | 7 |
| G | 4.5 | 4.5 |
| **Total** | **about 60** (60 to 61 with E4's second passkey), **about 57 without directory import** | About 58 with SAML and directory import; 54 without SAML; 51 without both |
| Later | D3, SAML: 4 and a review, after a trial | — |

**Unblocked on 2026-12-03 by Q's answers**, once the steps they need are built: A2, A6, B1, B2, B3 (except adding the vault later), B5, D1, D2 and D7. F1 was never blocked. A3, and through it A4 and every group's server steps, still waits on P0.3.

**What can run side by side, each in a git worktree of its own.**

- At once, before any answer: A1 and F1. Neither changes code that ships. A1 is done.
- After A1 and Q's answers: A2 and A3, by two builders. A3 is the contract, and must be merged before any group starts. A4 follows A3. Since 2026-12-03 A2 can start; A3 waits on P0.3 alone. A6 can start at once: it changes no code that ships.
- After A2, A3 and A4, five groups at once: B (B1, then B3 and B5 by two builders, then B4 and B6), C (against an in-memory vault until B1 is merged), D1 and D2, E1 to E3, and F2. The app's steps B7, C3, D6, E5 and F3 can each start from the contract against a faked server, as F4 of phase 2 did, beside their server steps.
- They meet at three points, which the coordinator joins: D4 needs B6 (no kit, no emergency rule); C2 and D2 need B1 (the vault); E2's refusal "until sign-in works" reads what D4 writes. D7 follows D4. Every group meets migration 7, the session on the person, which A3 merges first.
- Last, one after the other: A5 where it touches the container file after B3, then G1, then G2.

**Where builders will meet, as phase 2's did.** `error.rs` and `error::ERRORS`, `lib.rs`, `api.rs`, `audit.rs`'s lists, `app/wording.ts`, `app/api/generated/`, the container file's template with its twelve stored examples, `deny.toml`, and, since 2026-12-03, `THIRD-PARTY-NOTICES.md` and the record of images (A6, B3). The contract of A3 gives each group its lines in each. Migrations are numbered in the contract, so no two builders take one number.

## Verification

- **The gate:** `./scripts/lint.sh` passes on the Mac, and `./scripts/gate-in-linux.sh` in the `ubuntu:24.04` container, before each commit. It gains the throwaway vault, the faked model provider and the test sign-in provider. Each is an image that the gate pins by its digest, as it pins PostgreSQL. CI stays as Q left it ([[ci-paused-on-github]]). On 2026-12-03 Q chose again to keep CI off. Images that only tests run are outside the licence rules (decision 4); HashiCorp Vault is never one of them (decision 3).
- **Dependencies:** the licence check passes with no licence added to the list by anyone but Q. `cargo-deny --locked --workspace check advisories` is run by hand at every step that changes `Cargo.lock`, because CI is off. Since 2026-12-03: no `webpki-roots` or `webpki-root-certs` in `Cargo.lock`, no `openidconnect`, and no `ignore` line in `deny.toml`. Each shipped image has its row in A6's record, checked by hand.
- **Check 3.1:** B1's and G1's searches for secrets; B4's tests of a locked vault; B3's restart. Since 2026-12-03 B3's restart is of a local install only, until B5 of phase 2 is done.
- **Check 3.2:** C2's tests against the faked provider; C4 by hand against the real ones.
- **Check 3.3:** D4's and E2's tests; G1 in a browser.
- **Check 3.4:** E2's and E3's tests; G1 with a second browser.
- **Check 3.5:** F2's tests; F4 by hand, with Q's passkey. Since 2026-12-03 on a local install only, until B5 of phase 2 is done.
- **The emergency rule in a real install:** D4 and G1. It has run in tests only until now.
- **Each screen:** its tests headless and with `nsh test --target web`; screenshots at two widths and in two themes, measured.
- **What phase 3 will still not prove** unless P0.2 brings a server: x86-64, a public hostname with the automatic certificate, and a restart of a real machine with the bundled vault. Settled on 2026-12-03: P0.2 brings none, because Q deferred B5 of phase 2 and kept CI off. So phase 3 proves these on a local install only, and says so in each step and in the install guide. A2's build makes the server for x86-64, and nothing runs it there.

## Risks and open questions

### The questions, ranked by how many steps each blocks

Ranked again on 2026-12-03, after Q's answers ([[keys-and-sign-in-decisions]]). The table of 2026-12-02 is kept below the new one.

**Still open, ranked by what each still blocks:**

| # | Question | Still blocks | One line |
| --- | --- | --- | --- |
| 1 | [[phase-2-choices-that-phase-3-builds-on]] (P0.3) | A3, and through the contract A4 and every group's server steps | Which of the sixteen proposed pages of phase 2 to accept first |
| 2 | [[recovery-kit-shown-once]], parts 2 to 4 | B6 (the bundled vault's key), B7, and through B6 D4 and D7 | The kit's form, who prints the unlock key's copy now that the server never holds it, and what a reset does to the codes. Part 1 is answered |
| 3 | [[sign-in-test-and-turning-single-sign-on-on]], parts 1 and 2 | D4, D6, and through D4 D7 and E2's refusal "until sign-in works" | What the test proves, and who turns the setting on. Part 3 is answered |
| 4 | [[macos-app-link-scheme-app-id-and-session-hand-over]] | F2, F3, F4 | The scheme, the app id, the hand-over, and the Keychain that NSH does not document |
| 5 | [[how-an-invite-link-reaches-a-person]] | E1, E2, E5, and through E2 E3 | How a link reaches a person without a mail server, how long it lives, and where the mark shows |
| 6 | [[model-provider-keys-the-live-test-and-what-leaves-the-server]] | C1, C2, C3, and through them C4 | What the live test sends and costs, which model it names, and the words of what leaves the network |
| 7 | [[single-sign-on-people-accounts-roles-and-sessions]], parts 5 and 6 in part | D4 (part 6), E5 (part 5) | What happens when the org admin's work email differs from the one typed at step 2; whether an org admin can end a person's sessions. Parts 1 to 4 are answered |
| 8 | [[vault-versions-and-how-the-bundled-vault-unlocks]], part 3 | B4, and the install guide of G2 | The command that puts the kit's key back, and whether the server starts and says "locked". Parts 1 and 2 are answered |
| 9 | [[who-starts-and-looks-after-the-vault]], part 3 | B3's way to add the vault to an install that has none | Whether a later run of the install can add the vault. Parts 1 and 2 are answered |
| 10 | [[directory-import-source-and-scope]] | D5 | Where people and teams come from, and what an import may do |
| 11 | [[second-passkey-for-one-account]] | E4 | Whether an account may hold two passkeys; it decides how the refusals are counted ([[refusals-counted-once-an-account-has-two-passkeys]]) |
| 12 | [[request-limit-at-the-front]] | A5 | Whether the front limits requests, now that a visitor reaches more routes |

P0.6, three readings of this plan, is not a question page and still blocks B4 and E5.

**Answered by Q on 2026-12-03:**

| Question | Answer | Decision |
| --- | --- | --- |
| [[licences-of-what-phase-3-adds]] | `hyper-rustls`, `rustls`, `ring`, `rustls-native-certs`; no vault client crate; the OpenBao image ships with a notice; HashiCorp Vault by hand only; the rules cover shipped images | [[keys-and-sign-in-decisions]], decisions 1 to 4 |
| [[server-route-to-the-internet]] | A network with a way out, the limit kept by the server's client, the container file ready for a proxy; the image's authorities and a file of the company's own | [[keys-and-sign-in-decisions]], decisions 1 and 6 |
| [[who-starts-and-looks-after-the-vault]], parts 1 and 2 | Option A; the access is a file in `secrets/`, given on the server also for the company's own vault | [[keys-and-sign-in-decisions]], decision 7 |
| [[vault-versions-and-how-the-bundled-vault-unlocks]], parts 1 and 2 | The static seal, the key readable in the vault's container only; one pinned version | [[keys-and-sign-in-decisions]], decisions 3 and 8 |
| [[single-sign-on-people-accounts-roles-and-sessions]], parts 1 to 4 | Verified email at first, then issuer and subject; only an existing person; the session on the person; no role from the provider | [[keys-and-sign-in-decisions]], decisions 10 and 11 |
| [[recovery-kit-shown-once]], part 1 | Once per kit, a new kit until the tick | [[keys-and-sign-in-decisions]], decision 13 |
| [[sign-in-test-and-turning-single-sign-on-on]], part 3 | `observatory single-sign-on off`, a flagged event | [[keys-and-sign-in-decisions]], decision 12 |
| [[single-sign-on-libraries-and-saml-in-the-first-release]] | `oauth2` and `jsonwebtoken`; OpenID Connect only, SAML later | [[keys-and-sign-in-decisions]], decisions 5 and 9 |

**The table as it stood on 2026-12-02:**

| # | Question | Blocks | One line |
| --- | --- | --- | --- |
| 1 | [[licences-of-what-phase-3-adds]] | A1's result, A2, B2, B3, and through A2 every step that makes an outgoing call | What the licence rules allow for each new crate and image; only Q widens the list |
| 2 | [[server-route-to-the-internet]] | A2, and through it B1, C1, C4, D2, D5 | How the server reaches the vault, the model and the sign-in provider, and whose certificates it trusts |
| 3 | [[who-starts-and-looks-after-the-vault]] | B1, B3, B5, B6 | Whether Observatory starts and manages OpenBao or only talks to one, and where its own access to a vault is kept |
| 4 | [[vault-versions-and-how-the-bundled-vault-unlocks]] | B1, B2, B3, B4 | Which versions, which way of unlocking, and what happens at a restart |
| 5 | [[single-sign-on-people-accounts-roles-and-sessions]] | D1, D2, D3, D4, D5 | How a person from single sign-on becomes a person with a session, and under which rules |
| 6 | [[recovery-kit-shown-once]] | B6, B7, D4 | What "once" means, where the unlock key's copy comes from, and what a reset does to the codes now |
| 7 | [[sign-in-test-and-turning-single-sign-on-on]] | D4, D6 | What proves single sign-on, and the way back when it breaks and the kit is lost |
| 8 | [[single-sign-on-libraries-and-saml-in-the-first-release]] | D2, D3 | Which libraries, and whether SAML is in the first release at all |
| 9 | [[macos-app-link-scheme-app-id-and-session-hand-over]] | F2, F3, F4 | The scheme, the app id, the hand-over, and the Keychain that NSH does not document |
| 10 | [[how-an-invite-link-reaches-a-person]] | E1, E2, E5 | How a link reaches a person without a mail server, how long it lives, and where the mark shows |
| 11 | [[model-provider-keys-the-live-test-and-what-leaves-the-server]] | C1, C3 | What the live test sends and costs, which model it names, and the words of what leaves the network |
| 12 | [[phase-2-choices-that-phase-3-builds-on]] | A3, and what each row touches | Which of the sixteen proposed pages to accept first |
| 13 | [[directory-import-source-and-scope]] | D5 | Where people and teams come from, and what an import may do |
| 14 | [[second-passkey-for-one-account]] | E4 | Whether an account may hold two passkeys; it decides how the refusals are counted ([[refusals-counted-once-an-account-has-two-passkeys]]) |
| 15 | [[request-limit-at-the-front]] | A5 | Whether the front limits requests, now that a visitor reaches more routes |

Older questions that phase 3 touches and does not block on: [[invisible-characters-in-names-and-emails]] (D1, E1: an answer before invites exist saves a migration), [[removing-a-person-named-in-the-audit-log]] (E3), [[a-person-acting-in-no-role]] (every new event), [[firefox-in-the-first-release]] (which browsers the screens are tested in), [[how-a-server-says-setup-is-finished]] (A3), [[install-host-name-after-the-claim]] (P0.6), [[where-the-passkey-ceremony-state-lives]] (E2), [[spec-q07-roles-fixed-set-organisation-define]] and [[spec-q16-one-organisation-per-install]] (D1), [[licences-of-the-nsh-runtime]] (F4).

### Risks

| Risk | Effect | Answer |
| --- | --- | --- |
| Turning `single_sign_on_works` on makes the first admin's passkey alone useless | If single sign-on then breaks and the kit is lost, nobody who is an org admin can sign in | The plan forbids the setting before the kit is saved. The way back is Q's to choose; today's only one is `observatory reset-admin`, which gives a new passkey and no new codes ([[sign-in-test-and-turning-single-sign-on-on]]). Answered on 2026-12-03: `observatory single-sign-on off`, a flagged event, built in D7 ([[keys-and-sign-in-decisions]], decision 12) |
| The unlock key and the vault sit on the same server | A stolen server opens the vault | The decided trade-off of O16; the onboarding plan says to state it in the install notes. G2 does |
| The recovery kit holds the unlock key | Whoever has the kit and a backup can open the vault | Decided by Q ([[recovery-kit-and-the-vault-unlock-key]]). The screen says to keep it offline. How the copy reaches the screen is open ([[recovery-kit-shown-once]]). Still open on 2026-12-03, and narrower: the server's container never holds the key (decision 8), so the copy cannot come from the server alone, and the kit may come in two parts |
| A lost unlock key and a lost kit | Every secret in the bundled vault is lost, "even from backups", by OpenBao's documentation as the older question page quotes it | The screen and the install guide say so before the person ticks the box |
| The server gains a route to the internet | A fault in the server can reach more | A route to named hosts only, if Q agrees ([[server-route-to-the-internet]]). Answered on 2026-12-03: for this phase the server's own client keeps the limit, not the network; a fault that makes the server call a typed address is stopped, a server that runs an attacker's code is not. The install guide says so, and the container file is ready for a proxy ([[keys-and-sign-in-decisions]], decision 6) |
| The server follows an address that a person typed | A vault address, a model service's address or a sign-in provider's address could point the server at a host inside the company's network that it should not call | A2's client calls only hosts that the route allows, follows no redirect, and limits the answer's size. The typing person is an org admin, which bounds the risk and does not remove it |
| SAML's attack surface | A fault in reading a signed XML answer signs a stranger in as anyone | Q decides whether SAML is in ([[single-sign-on-libraries-and-saml-in-the-first-release]]). If it is, D3 gets a review of its own. Answered on 2026-12-03: SAML is not in the first release; the later step gets the review ([[keys-and-sign-in-decisions]], decision 9) |
| A person from single sign-on is matched to the wrong person | One person gets another's roles | The match is Q's ([[single-sign-on-people-accounts-roles-and-sessions]]). A match by email alone trusts the provider to have checked the email. Answered on 2026-12-03: by email only when the provider marks it verified, and by the issuer and the subject from then on; only an existing person; no role from the provider ([[keys-and-sign-in-decisions]], decision 11) |
| A new crate has a licence outside the list, or an open advisory | The gate fails, or Q must decide | A1 finds it before anything is built on the crate. `Cargo.lock` already holds `rsa` 0.10.0 and `ring` 0.17.14, each for something that exists today. Answered on 2026-12-03: every crate chosen is inside the list, and no advisory is ignored ([[keys-and-sign-in-decisions]], decisions 1 and 5) |
| The gate needs three more images | A slower gate, and more to download on a machine's first run | Each is pinned and small; the gate says what it downloads, as it does for Caddy |
| HashiCorp Vault's licence | A test that runs its image makes every developer's machine download and run software under the Business Source License | Q decides ([[licences-of-what-phase-3-adds]]). Without it, "works with HashiCorp Vault" is proven by hand only. Answered on 2026-12-03: by hand only, once, recorded in B2's work item ([[keys-and-sign-in-decisions]], decision 3) |
| NSH documents no Keychain | Check 3.5's second half cannot be met with what NSH documents | F1 finds out what is possible; Q decides ([[macos-app-link-scheme-app-id-and-session-hand-over]]) |
| Another app on the Mac claims the same link scheme | It receives the link meant for Observatory | The hand-over's code is useless without the secret that only the real app holds |
| The macOS app's allowed hosts are fixed in `nsh.json` | The app cannot call a server whose address the person types, unless the grant is `*` | F1 tries it. A grant of every host is wider than the app has today; it is part of Q's question |
| An install written by phase 2 has no vault service | Its org admin lands on step 3 with no bundled vault to choose | The step offers the company's own vault, and says how to add the bundled one, by the answer to [[who-starts-and-looks-after-the-vault]]. Still open on 2026-12-03: part 3 of that page, whether a later run can add it |
| A rename of the install's host after other people have passkeys | By Claude's reading of `passkey::relying_party_ids`, the server would not start at the new address | Not solved here (P0.6). [[install-host-name-after-the-claim]] |
| The estimates | About 58 days is four times phase 2's estimate, with more unknowns. About 60 since 2026-12-03 | Each group can be cut: SAML (D3), directory import (D5), the second passkey (E4) and the packaged app (F4) are the four that Q can move to a later phase without breaking a check, except that 3.3 names SAML and directory import in its work. On 2026-12-03 Q moved SAML; the onboarding plan's step 3.3 now names OpenID Connect only |
| The images that phase 2 already ships hold a licence outside the list | Added on 2026-12-03. Since Q's decision 4 the rules cover shipped images, and the base files of Caddy's and PostgreSQL's images were never read ([[images-and-start-choices]], choice 12). An Alpine or Debian base may hold licences such as the GPL | A6 reads them and records each; a licence outside the list goes to Q, who alone can name an exception, or the image changes. Not checked yet |
| `ring` does not build for musl on x86-64 | Added on 2026-12-03. A1 built it for `aarch64` only, with `clang` and `llvm` in a throwaway container; `x86_64` lacked its C headers. The server image could not be built for x86-64 | A2 makes the build work for both; nothing runs the x86-64 image until B4 or B5 of phase 2 |
| The session moves from the account to the person | Added on 2026-12-03. One migration changes the table that every signed-in browser uses, and the emergency rule's and the reset's code | A3 does it first, before any other migration, with every test of sessions, sign-in, the emergency rule and the reset |
| OpenID Connect's checks are written here | Added on 2026-12-03. A missed check signs a stranger in as anyone | Each check is mapped to OpenID Connect Core in the module's documentation, and reviewed against it before D2 is merged |
| Phase 3 is proven on a local install only | Added on 2026-12-03. Q deferred B5 of phase 2: no restart of a real machine with the bundled vault, no public hostname with a trusted certificate for single sign-on and the macOS app | B3, D2 and F4 say so; they run again on B5's server once it exists |
| Five groups in parallel | More joining faults than phase 2 had with three | The contract of A3, and one coordinator who owns it |
| This plan was written from copies | The live spec or NSH may have moved | The spec's copy is revision 123 of 2026-11-28; the NSH pages name no version. Each step reads the live source before it builds |

### What this plan could not check

- The licence of each crate that is not in this machine's cargo registry: `openidconnect`, `oauth2`, `jsonwebtoken`, `samael`, `vaultrs`, `ldap3`. Step A1 checks them. Checked on 2026-12-02 by A1: each is read in [[licences-of-what-phase-3-adds]].
- The licence and the present versions of the OpenBao and HashiCorp Vault images, and which versions have which way of unlocking. They are stated from memory on the question pages, and marked so. The licences and the present versions were read on 2026-12-02 by A1 (OpenBao 2.7.3, MPL-2.0; HashiCorp Vault 2.2.2, Business Source License 1.1); which versions have which way of unlocking is still from memory ([[vault-versions-and-how-the-bundled-vault-unlocks]]). Step B1 checks first which OpenBao version first has the static seal (2026-12-03).
- Whether the Caddy image that the host tool pins can limit requests as it is ([[request-limit-at-the-front]] said the same on 2026-12-01).
- Which version of NSH the pages at nsh.dev describe, and whether the macOS app's `fetch` keeps cookies.
- What each provider's API asks and costs today. The plan names no price and no model.
- Whether the live spec has changed since revision 123.
- No command of the gate, no Docker and no install was run for this plan. It changes no code.

## Outcome
