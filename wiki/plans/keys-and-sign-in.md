---
title: "Phase 3: keys and sign-in"
type: plan
project: observatory
status: draft
owner: Q
target-date:
created: 2026-12-02
updated: 2026-12-02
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
related:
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

This is the detailed plan for phase 3 of the [[onboarding-flow|onboarding plan]]: its steps 3.1 to 3.5. It is a **draft**. No person has accepted it, and nothing in it is built. It was written on 2026-12-02 by Claude, while Q was away, from the wiki, the spec's copy, the prototype's copy and the code as they stood on the branch `plan-keys-and-sign-in`.

**Read this first, Q.** This plan does not choose where a choice is yours. It has fifteen question pages: thirteen new ones, and two older ones that phase 3 makes pressing ([[request-limit-at-the-front]] and [[server-route-to-the-internet]]). Step P0 below lists what you must do before anything is built, in order. The section "Risks and open questions" ranks the questions by how many steps each blocks.

- **Intent:** [intent/first-release/intent.md](../../intent/first-release/intent.md), accepted by Q on 2026-11-28. See [[intent-first-release]]. The table "How this honours the intent's constraints" below takes each constraint with its reason.
- **Spec:** the section "Setup and onboarding" in [docs/spec/functional-spec.md](../../docs/spec/functional-spec.md) (the copy of revision 123, exported on 2026-11-28): steps 3, 4 and 5 of the flow; decisions O9, O10, O13, O14, O16 and O20; the rules "No secret typed in setup is stored in Observatory's database" and "Nobody is invited until sign-in works"; features J2, J3, J4 and J5; the records Vault setting, Model provider, Sign-in provider, Local account and Invite; the services "Vault adapter" and "Identity". The spec marks all of these Decided. See [[functional-spec]]. Whether the live spec has changed since revision 123 was not checked.
- **Design:** screen 18, steps 3 to 5, in `docs/prototype/Setup.dc.html`, and the outside person's local account in step 7. Every name, vendor and number there is sample data.
- **Decisions it rests on:** [[setup-and-onboarding-decisions]] (the vault, the kit, the two ways to sign in, invites), [[install-and-claim-decisions]] (the vault and the macOS app's sign-in moved to this phase; MPL-2.0 with a notice), [[emergency-rule-and-reset-decisions]], [[sign-in-options-in-a-signed-cookie]], [[first-account-decisions]] and [[dependency-licences-and-advisories]].
- **Phase 2:** [[install-and-claim]] is built except for its steps B4 and B5. What waits for Q from it is in [[phase-2-open-points]].

The reading for this plan found eight facts that shape it:

1. **The server makes no outgoing call today, and cannot.** Its crate has no HTTP client and no TLS code (`Cargo.toml`), and in the container file it sits on two internal networks with no way out (`crates/observatory-cli/templates/compose.yaml`). The vault, the model provider and the sign-in provider are all outgoing calls. So phase 3 starts with a client and a route ([[server-route-to-the-internet]]).
2. **The database knows two steps of setup, not ten.** The rule `setup_step_known_step` and `Step::ALL` in `src/setup/state.rs` hold `setup_code` and `account`. The ten names are in the app only (`app/api/setupState.ts`). Phase 3 adds `vault`, `ai_model` and `sign_in` in a migration.
3. **A session belongs to an account, and an account is a local account.** `session.account_id` points at `account`, which the first migration calls the spec's record "Local account", with one account for a person and one emergency account for the install. A person who signs in through single sign-on has no passkey and, by the spec's words, no local account. Where their session hangs is open ([[single-sign-on-people-accounts-roles-and-sessions]]).
4. **The first admin's account carries the emergency mark already.** The claim sets `account.emergency`. So the account does not "become" the emergency account in phase 3: the setting `single_sign_on_works` turns on, and from that moment the rule of step D3 of phase 2 runs in a real install for the first time.
5. **The vault's own key cannot be in the vault.** The spec says that no secret typed in setup is stored in the database. But Observatory's own access to the vault, a token in the prototype, is a secret that must be somewhere before the vault can be read. The server's container has a read-only file system and gets its secrets as files that the host tool wrote ([[who-starts-and-looks-after-the-vault]]).
6. **NSH documents a link scheme and no Keychain.** The documentation at nsh.dev, read on 2026-12-02, has `schemes` in `nsh.json`, `UrlScheme.on("open", …)` and `openUrl`. Its `Storage` is a plain file, `~/Library/Application Support/<app id>/storage.json`, and no page documents the Keychain. So the onboarding plan's check for step 3.5, "the session is not readable in the app's plain storage", cannot be met with `Storage` ([[macos-app-link-scheme-app-id-and-session-hand-over]]). The pages do not say which version of NSH they describe; the app pins 0.7.2.
7. **The cookie rules of phase 2 do not fit a return from a sign-in provider.** The sign-in's cookie is `SameSite=Strict`, and the server refuses a changing request whose `Origin` is another address (`wrong_origin`). A browser that comes back from a sign-in provider arrives from another site: it sends no `Strict` cookie, and a SAML answer is a POST with the provider's `Origin`. Steps D2 and D3 below need a cookie and a route with rules of their own.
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
| The server has no route to the internet. "It concerns the phase that first calls an AI model" | [[server-route-to-the-internet]] | A2 |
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
| Steps B4 and B5 are open; x86-64, a real server and CI are not proven | [[install-proven-on-x86-64]], [[ci-paused-on-github]] | P0. The server of B5 is also the place to prove the bundled vault after a real restart (B3) |
| The app id is still `com.example.observatory` | `PRODUCT.md` ("Not decided"), [[phase-2-open-points]] (part 6) | F4, [[macos-app-link-scheme-app-id-and-session-hand-over]] |

## Approach

### What changes for the company

`observatory install` gains one question: whether to add the vault. With it, the install starts one more container that keeps running, OpenBao, and writes the vault's unlock key as a file in `secrets/`. Whether Observatory starts and looks after that vault, or only talks to it, is Q's ([[who-starts-and-looks-after-the-vault]]); the steps below are written for either answer and say where they differ.

In the browser, setup goes on after step 2:

| Step | The person | The server |
| --- | --- | --- |
| 3 Vault | Chooses the vault that came with the install, or gives the address of the company's own and Observatory's access to it. Sees three checks pass. Saves the recovery kit and ticks that it is saved | Reaches the vault, proves its access, writes and reads back a test secret. Makes the kit: ten recovery codes and, for the bundled vault, a copy of the unlock key |
| 4 AI model | Chooses Anthropic or an OpenAI-compatible service, gives the key, and for a compatible service its address. Reads what leaves the network. Presses "Test the model" | Writes the key to the vault and nowhere else. Calls the provider once. Says which check failed |
| 5 Sign-in | Chooses single sign-on, local accounts, or both. For single sign-on: gives the provider's details, gives the provider Observatory's return address, and signs in once with their own work account | Checks the provider's answer. Once the org admin's own sign-in has passed, turns `single_sign_on_works` on. From then on the first admin's passkey alone is refused |

The three checks of the vault and of the model are the prototype's: "Reached …", "The token was accepted" or "The key was accepted", and a last proof (a test secret written and read back; the model answered).

### Parts in this repository

| Part | What phase 3 adds |
| --- | --- |
| `crates/observatory-server` | Modules for outgoing calls, the vault, the model providers, single sign-on, invites and the desktop hand-over. Six migrations, 7 to 12. A guard for routes that only an org admin may call. About 25 routes of the API (was 11) |
| `crates/observatory-cli` | The vault's service and files in the install, `status` with the vault's state, and whatever command [[who-starts-and-looks-after-the-vault]] gives the host tool |
| `app/` | Steps 3, 4 and 5; the sign-in screen's second way in; the invite's screen; the list of people with the mark; the macOS app's connect screen and hand-over |
| `deploy/` | The OpenBao image in the images file, pinned by its digest, with its notice |
| `scripts/` | A throwaway vault, a faked model provider and a test sign-in provider for the tests, beside the throwaway PostgreSQL; the browser test goes on through steps 3 to 5 |

### The fixed contract comes first

Phase 2 built D3, D4 and F4 side by side after one session fixed the API contract, and they still met in `error.rs`, `lib.rs`, `app/wording.ts` and the generated types. Phase 3 has five groups that can run side by side, so step A3 writes the contract before any of them starts:

- every new route, with its request and answer types and its body limit;
- every new error code, with its status;
- the number and the tables of each migration: 7 the steps of setup (A3), 8 the vault (B5), 9 the model provider (C2), 10 identities and the sign-in provider (D1), 11 invites and end dates (E1), 12 the desktop hand-over (F2);
- every new action and target of the audit log;
- the names of the new services, networks and secret files of the container file.

A builder who needs to leave the contract says so to the coordinator, who changes it for everyone.

### Outgoing calls (group A)

One module makes every outgoing call. It has one client, with a time limit for each call, a limit on the size of an answer, no following of redirects unless the caller asks, and a log line that names the host and never the path, a header or a body. A test holds that no key, token or code that a call carries reaches the log.

Three things about it are Q's: which crates it uses ([[licences-of-what-phase-3-adds]]), whose certificates it trusts, and how the server gets a route out ([[server-route-to-the-internet]]). The second matters to a company with its own certificate authority: its vault and its sign-in provider answer with certificates that no public list holds.

### The vault (group B)

The vault adapter is one Rust trait with what Observatory needs: read a secret, write one, remove one, and say how the vault is (ready, locked, cannot be reached, access refused). One implementation speaks the HTTP API that OpenBao and HashiCorp Vault share. The spec's "layer that allows others" is the trait.

A secret is kept under a name that Observatory makes, and the database keeps the name, never the value: the spec's "key reference in the vault". A test searches the database, the logs and the audit log for each secret after every test that writes one, as phase 2's tests do for codes and tokens.

A locked vault is a state, not a crash. The server starts, `/readyz` stays about the database, and each route that needs a secret answers one new error code. `GET /api/v1/setup` and `observatory status` say that the vault is locked. For the bundled vault the way forward is the recovery kit, and the install guide says how; which commands that takes depends on [[vault-versions-and-how-the-bundled-vault-unlocks]].

The recovery kit is made in step 3 for either kind of vault, as the spec says: it always holds the ten recovery codes, and for the bundled vault a copy of the unlock key ([[recovery-kit-and-the-vault-unlock-key]], answered by Q). What "shown once" means, where the copy of the unlock key comes from, and what a reset does to the codes from now on are Q's ([[recovery-kit-shown-once]]).

### The model provider (group C)

A second trait: test a key, and later send a request. Two implementations, Anthropic's API and the OpenAI API with an address that the person gives. The key goes from the request straight to the vault; the server keeps it in memory only for the call, and wipes it (`zeroize`, as for codes).

The live test is one call to the provider from the company's server. What it sends, what it costs the company and which model it names are Q's ([[model-provider-keys-the-live-test-and-what-leaves-the-server]]). The gate's tests never call a real provider: they call a small server that the tests start, which answers as each provider does, with the right key and with each kind of refusal. One step, C4, tries the real providers by hand.

### Single sign-on (group D)

OpenID Connect is built first, as the authorization code flow with PKCE. The state between the redirect and the return travels in a cookie that the server signs, as a sign-in's options do ([[sign-in-options-in-a-signed-cookie]]), with `SameSite=Lax`, because the return is a navigation from another site (fact 7). The provider's secret goes to the vault.

SAML is a group of its own steps, built only if Q keeps it in the first release ([[single-sign-on-libraries-and-saml-in-the-first-release]]).

A session starts only after every proof, as `CLAUDE.md` says for every sign-in. For a person from single sign-on the proof is the provider's checked answer, matched to a person. How that match is made, what account the session hangs from, which roles the person gets and how long their session lasts are Q's ([[single-sign-on-people-accounts-roles-and-sessions]]).

Turning `single_sign_on_works` on is the phase's sharpest moment. From then on the first org admin needs the passkey and a code from the kit, and every use is flagged. This plan orders the steps so that the setting cannot turn on before the kit is saved (B6 before D4). What must be proven before it turns on, who may turn it off again, and what the way back is when single sign-on breaks and the kit is lost, are Q's ([[sign-in-test-and-turning-single-sign-on-on]]).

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
| Open source | No part of setup may depend on a person from Bespoke Agentics, and the repository must never hold a customer's data or secrets | The bundled vault is OpenBao, under MPL-2.0. HashiCorp Vault is never shipped, only spoken to. Every new crate is under a licence of the list, or waits for Q's word ([[licences-of-what-phase-3-adds]]). The tests use keys and secrets that the tests make; step C4's real keys are Q's and never enter the repository |
| Self-serve onboarding | An open-source user has no vendor to call | Each of the three steps has a test that names the failing check and its fix. The sign-in step gives a note to copy for IT, as the prototype shows. The locked vault names the recovery kit |
| Self-hosted | Data and agent activity must stay in the customer's network | The vault runs on the company's server or is the company's own. The new outside calls are named before they are made: the model provider (step 4 lists what is sent and what never is), the company's sign-in provider, and the directory if Q chooses a source outside the network. The reason, not the wording, asks one more thing: the server gets a route to named hosts only, not to the whole internet, if Q agrees ([[server-route-to-the-internet]]). The live test sends no company data ([[model-provider-keys-the-live-test-and-what-leaves-the-server]]) |
| A person decides | Nothing changes a rule, a skill, a limit or an access grant without a person, and every change is logged | An org admin chooses the vault, the model and the way to sign in; each is an audit event with who and when. Turning single sign-on on, an invite, an end date and a new kit are events. Directory import grants nothing by itself: who gets which role stays a person's decision in phase 4 |
| Prove it before it runs | A wrong rule on live work costs the business money and trust | Each step ends with a live test before setup goes on: the vault, the model, the org admin's own sign-in. Nothing in this phase touches work |
| Every run is explainable | A leader will not accept what they cannot explain | No run yet. The audit log gains the events above; a flagged event marks each emergency sign-in, and now happens in real installs |
| Plain words | The primary user is not technical | Every sentence is in `app/wording.ts` under its tests. "Vault", "passkey", "single sign-on" and "recovery kit" are each explained once on their screen, as the prototype does. An error code becomes a sentence that names its fix |
| Accessibility | WCAG 2.2 AA | Each screen's step measures what F5 of phase 2 measured: no sideways scroll, targets of 44 points, text size, contrast in both themes, focus to the error. The recovery kit must be readable by a screen reader and must not depend on a download alone |
| Technology | Rust back end, NSH front end, one design language | As phase 2. The macOS app is the same NSH app |
| Platforms | The desktop app supports macOS only at first release; other desktop users use the browser | Group F. Every step of setup works in the browser; the macOS app signs in through it |
| No invented facts | No customers, benchmarks or prices exist | The plan names no provider's price and no model. The prototype's "182 people", "1.4 seconds" and "Microsoft Entra ID" are sample data and appear nowhere in the product |

## Steps

Estimates are for one developer and are not measured. Phase 2 was estimated at about 14 working days; its steps were then built by agents in worktrees over five calendar days, with reviews, so take the days below as sizes, not dates. The total is about 58 days of work with SAML and directory import as sized here, about 54 without SAML, and about 51 without both. Q's own time is in P0 and in the column "Needs from Q" of the table under "Order".

Each step says what it needs from earlier steps and from Q. A question in bold blocks the step: do not build it on a guess.

### P0. Before building starts (Q)

Everything here is Q's, in this order. Nothing below P0 starts before its line is done, except where a line says so.

- [x] **P0.1 Merge the record of phase 2.** Done on 2026-12-02: Q had the record (`cd0f053`, `38af497`), this plan (`7cf94aa`, `edf46ab`) and the sweep of phase 2's known issues (`c43b57f`, [[phase-2-leftovers]]) merged into `main` and pushed. Merging this plan does not accept it: its status stays `draft`. Was, until then: "The branch `the-record` is two commits ahead of `main` … Neither branch is merged or pushed." See [[the-record]].
- [ ] **P0.2 Decide whether B4 and B5 of phase 2 come first.** B4 needs CI turned on ([[ci-paused-on-github]]); B5 needs a Linux server with a public hostname. Phase 3 can start without either. But B3 below wants a real restart of a real server, and steps D2 and F4 want a real hostname with a trusted certificate; the server of B5 serves all three. See [[phase-2-open-points]], part 1.
- [ ] **P0.3 Accept the choices of phase 2 that phase 3 builds on.** Seven pages first, then four: [[phase-2-choices-that-phase-3-builds-on]] names the pages and the rows. A row that Q changes now costs a change to code that exists; changed after phase 3, it costs phase 3's code too.
- [ ] **P0.4 Answer the questions that block the most steps**, in the order of the table in "Risks and open questions": [[licences-of-what-phase-3-adds]], [[server-route-to-the-internet]], [[who-starts-and-looks-after-the-vault]], [[vault-versions-and-how-the-bundled-vault-unlocks]], [[single-sign-on-people-accounts-roles-and-sessions]], [[recovery-kit-shown-once]], [[sign-in-test-and-turning-single-sign-on-on]], [[single-sign-on-libraries-and-saml-in-the-first-release]].
- [ ] **P0.5 Answer the questions that block one group each.** They can wait until their group starts: [[model-provider-keys-the-live-test-and-what-leaves-the-server]] (C), [[directory-import-source-and-scope]] (D5), [[how-an-invite-link-reaches-a-person]] and [[second-passkey-for-one-account]] (E), [[macos-app-link-scheme-app-id-and-session-hand-over]] (F), [[request-limit-at-the-front]] (A5).
- [ ] **P0.6 Confirm three readings of this plan.** That check 3.1's "stops all runs" is met, in this phase, by refusing every route that needs a secret (fact 8). That a small list of people with the mark stands in for Admin (E5). That a rename of the install's host, once other people have passkeys, costs each of them their passkey, and the install guide says so ([[install-host-name-after-the-claim]]).
- [ ] **P0.7 Arrange what only Q can bring.** A key at Anthropic and a key at one OpenAI-compatible service, for C4. An account at one sign-in provider that Q's own work account can sign in to, for D4's proof by hand. Whether a HashiCorp Vault may be run for B2 ([[licences-of-what-phase-3-adds]]). The app id, and an Apple Developer account if F4 is to sign the app for other Macs.
- [ ] **P0.8 Accept or change this plan.** Its status is `draft`. Only Q sets `approved`.

### A. Foundations (about 4.5 days)

- [x] **A1. Trial of the new crates and images against the licence rules.** In a throwaway branch, add each candidate crate of [[licences-of-what-phase-3-adds]] with the features the plan needs, and run the licence check, the advisories check and `cargo-about`. Record each crate's licence as `cargo-deny` reads it, every crate it brings, and every advisory. Record the licence of each image that would ship or that a test would run. *Check:* the question page holds a table of what was found, and names each crate and image that needs Q's word. *Estimate:* 0.5 day. *Needs:* nothing earlier. *From Q:* nothing to start; its result goes to Q. Done on 2026-12-02: the findings are under "Answer" in [[licences-of-what-phase-3-adds]], whose status stays open, and nothing of the trial was merged. Six things need Q's word: `webpki-roots` and `webpki-root-certs` (CDLA-Permissive-2.0, brought by `reqwest` 0.13 under any rustls feature, `rustls-platform-verifier`, `vaultrs`, and the defaults of `ureq`, `oauth2` and `openidconnect`); advisory RUSTSEC-2023-0071 in `rsa` 0.9.10, which `openidconnect` 4.1.0 pins; the OpenBao image (MPL-2.0); the HashiCorp Vault image (Business Source License 1.1); whether the rules cover images; and `samael`'s C libraries. `hyper-rustls` with `rustls`, `ring` and `rustls-native-certs` is inside the rules. Two findings for later steps: `ring` and `aws-lc-sys` do not build for the musl targets in `deploy/Dockerfile` as it stands, which has no C compiler for musl (A2); and `main` fails the advisories check today, because `sha2` 0.11.2 and `pin-project-lite` 0.2.18 have been yanked (`cargo update -p sha2@0.11.2 -p pin-project-lite`, not applied in A1, which changes no lock).
- [ ] **A2. Outgoing calls.** The module and its one client, as "Outgoing calls" above describes; the route out in the container file, with its golden files; a line in the install's notice for each new outside call. *Check:* a test calls a server that the test starts, over https with a certificate that the test made; a call to a host that is not allowed fails with one error; a test finds no header or body of a call in the log; in a local install the server reaches an allowed host and no other. *Estimate:* 1.5 days. *Needs:* A1. *From Q:* **[[licences-of-what-phase-3-adds]]**, **[[server-route-to-the-internet]]**.
- [ ] **A3. The contract, and setup's next three steps.** Write the contract of "The fixed contract comes first" as a page under `wiki/components/`. Migration 7 adds `vault`, `ai_model` and `sign_in` to `setup_step_known_step`; `Step::ALL` and the app's routing follow, so a signed-in browser after the claim gets `next_step: "vault"`. *Check:* one test per row of the landing table, now with the three steps; the app's tests read the server's own rows; the test `every_trigger_and_rule_of_the_schema_fires_always` passes. *Estimate:* 1 day. *Needs:* P0.3. *From Q:* the plan accepted.
- [ ] **A4. A guard for the org admin's routes.** One way for a route to say "a signed-in org admin only": it calls `session::use_live` on the pool, reads the person's role grant, and refuses with `not_signed_in` or a new code. Phase 2 has no such route. *Check:* tests for no session, an ended session, a signed-in person without the role, and an org admin; no route of groups B to F reads a session any other way. *Estimate:* 0.5 day. *Needs:* A3. *From Q:* nothing.
- [ ] **A5. The request limit at the front.** Whatever Q answers: a limit in the front, a limit in the server, or a written decision to have none with the reasons in the install guide. *Check:* depends on the answer; with a limit, a test of the install sends more than the limit and is refused, and a second address is not. *Estimate:* 1 day, less with no limit. *Needs:* A2. *From Q:* **[[request-limit-at-the-front]]**.

### B. The vault, step 3.1 (about 13 days)

- [ ] **B1. The vault adapter.** The trait and its implementation for the shared HTTP API; the four states of a vault; `scripts/` gains a throwaway OpenBao for the tests, started and removed as the throwaway PostgreSQL is. *Check:* tests write, read and remove a secret; a locked vault, a vault that cannot be reached and a refused token each give their own state; after each test no secret is in the database, the log or the audit log. *Estimate:* 2 days. *Needs:* A2. *From Q:* **[[vault-versions-and-how-the-bundled-vault-unlocks]]** (which versions the tests run), **[[who-starts-and-looks-after-the-vault]]** (what Observatory's access is).
- [ ] **B2. The same tests against HashiCorp Vault.** *Check:* B1's tests pass against HashiCorp Vault at the versions Q names, by the route Q allows: in the gate, in a check outside the gate, or by hand with the result recorded. *Estimate:* 0.5 day. *Needs:* B1. *From Q:* **[[licences-of-what-phase-3-adds]]** (whether a test may run that image at all).
- [ ] **B3. The bundled vault in the install.** The install's question; the service in the container file, on an internal network that only the server shares, with its volume, its health check and `stop_grace_period`; the pinned image in the images file with its notice; the unlock key as a file in `secrets/`; the vault made ready for Observatory. *Check:* golden files for each certificate route with and without the vault; in a local install the vault is ready after `observatory install`; after `docker compose restart` it is ready again with no person's help; the unlock key and Observatory's access are in no log, no container's environment and no file outside `secrets/`. Once on the server of B5, the same after a restart of the machine. *Estimate:* 3 days. *Needs:* B1. *From Q:* **[[who-starts-and-looks-after-the-vault]]**, **[[vault-versions-and-how-the-bundled-vault-unlocks]]**, **[[licences-of-what-phase-3-adds]]** (shipping the image).
- [ ] **B4. A locked vault.** The error code, the state in `GET /api/v1/setup` and `observatory status`, and the sentence that names the recovery kit. *Check:* this is check 3.1's second half as P0.6 reads it: with the vault sealed in a test, every route that needs a secret answers the code, the server stays up, and the state says "locked"; unsealed again, the same routes work with no restart of the server. *Estimate:* 1 day. *Needs:* B1, A3. *From Q:* P0.6.
- [ ] **B5. Step 3 on the server.** Migration 8: the spec's record "Vault setting" (kind, address, unlock mode, recovery kit saved by and when). Routes to choose the vault and to test it with the prototype's three checks. For the company's own vault, Observatory's access is kept where Q decides. *Check:* tests for each of the three checks failing in turn, each with its own code; a wrong address cannot make the server call a host that is not allowed; the step is marked done only after the kit is saved (B6). *Estimate:* 2 days. *Needs:* B1, A3, A4. *From Q:* **[[who-starts-and-looks-after-the-vault]]**.
- [ ] **B6. The recovery kit.** One route makes the kit: `recovery::make_set` for the first org admin's account, the event of a new kit in the same transaction, and the copy of the unlock key for the bundled vault. A second route records that it is saved. The reset's rule for the codes, as Q now decides it. *Check:* the ten codes of a kit each sign the emergency account in once while the setting is on (driven with the setting turned on by the test, until D4); a second kit ends the first one's codes; the kit's contents are in no log and no audit event; the cases of "once" behave as Q decided, each with a test. *Estimate:* 2 days. *Needs:* B5. *From Q:* **[[recovery-kit-shown-once]]**.
- [ ] **B7. Step 3 in the app.** The choice, the form for the company's own vault, the three checks as they pass, the kit and the tick. It replaces the page after step 2. *Check:* tests for each path and each error; screenshots at 1440 and 390 points wide, light and dark, measured as in F5 of phase 2; the tests also pass with `nsh test --target web`. *Estimate:* 2.5 days. *Needs:* the contract (A3); B5 and B6 to run against a real server. *From Q:* **[[recovery-kit-shown-once]]**.

### C. The model provider, step 3.2 (about 5 days)

- [ ] **C1. The provider layer and two adapters.** The trait, Anthropic's API and the OpenAI API with a given address; each refusal of a provider mapped to one of a fixed list of reasons; a faked provider for the tests. *Check:* against the faked provider: a right key passes; a wrong key, a key without credit, an address that answers something else, a time-out and a model that does not exist each give their own reason; no key is in a log. *Estimate:* 2 days. *Needs:* A2. *From Q:* **[[model-provider-keys-the-live-test-and-what-leaves-the-server]]**.
- [ ] **C2. Step 4 on the server.** Migration 9: the spec's record "Model provider" (provider, address, key reference in the vault, last test). One route saves and tests. The key goes to the vault first; the database gets its name. *Check:* this is check 3.2: a wrong key fails the test, and the answer's code is the provider's reason; a locked vault answers B4's code; the key is in the vault and nowhere else; the event names the provider and never the key. *Estimate:* 1 day. *Needs:* C1, B1, A3, A4. C1 and C2 can be built against an in-memory vault until B1 lands. *From Q:* the same question.
- [ ] **C3. Step 4 in the app.** The two providers, the address for a compatible service, the key's field, "What leaves your network", the three checks. *Check:* as B7's; and a sentence for each reason of C1 that names its fix. *Estimate:* 1.5 days. *Needs:* the contract. *From Q:* the words of "What leaves your network" ([[model-provider-keys-the-live-test-and-what-leaves-the-server]]).
- [ ] **C4. The real providers, by hand.** In a local install with the route out: a right and a wrong key at Anthropic, and at one OpenAI-compatible service. *Check:* the four results are recorded in the work item, with what each provider answered in words of the fixed list, and no key. *Estimate:* 0.5 day. *Needs:* C2, C3. *From Q:* the two keys (P0.7), about 20 minutes.

### D. Single sign-on, step 3.3 (about 16.5 days; about 9.5 without SAML and directory import)

- [ ] **D1. People from single sign-on in the database.** Migration 10: the spec's record "Sign-in provider" (kind, address, app id, secret reference, directory import on or off, last test), and how a person's identity at the provider is tied to a person. `session` as Q's answer needs it. The spec's "The Person record gains how they sign in". *Check:* a test writes and reads each table; the list of rights has their lines; a person from single sign-on can hold a session, and the rules of a session (12 hours, 7 days, or what Q decides) hold for it. *Estimate:* 1.5 days. *Needs:* A3. *From Q:* **[[single-sign-on-people-accounts-roles-and-sessions]]**, [[invisible-characters-in-names-and-emails]] (how two emails are compared).
- [ ] **D2. OpenID Connect sign-in.** Routes to save the provider's details (the secret to the vault), to start a sign-in and to take the return. The state in a signed cookie with `SameSite=Lax`; the checks of the id token; the return's query string never logged. A test provider in a container for the tests. *Check:* a test signs a person in through the test provider; a return with a wrong state, a replayed code, a token for another client, an expired token and a token signed by another key are each refused with one code and one log word; no crafted return gives `internal`; the code and the tokens are in no log. *Estimate:* 3 days. *Needs:* D1, A2, B1. *From Q:* **[[single-sign-on-libraries-and-saml-in-the-first-release]]**, **[[single-sign-on-people-accounts-roles-and-sessions]]**.
- [ ] **D3. SAML sign-in.** Only if Q keeps SAML in the first release. The provider's data, the request, and the answer's route with rules of its own for `Origin`; the signature and the conditions of an answer. A cold review of this step alone, by someone who attacks it. *Check:* a test signs a person in through the test provider; an unsigned answer, an answer with a second assertion wrapped around the signed one, an answer for another audience, an expired one and a replayed one are each refused; the XML reader resolves no outside entity. *Estimate:* 4 days and the review. *Needs:* D1, D2. *From Q:* **[[single-sign-on-libraries-and-saml-in-the-first-release]]**.
- [ ] **D4. The sign-in test, and turning single sign-on on.** The org admin's own sign-in through the provider is the test. When it passes, and the kit is saved, the server turns `single_sign_on_works` on and records `setting.changed`. The failing check, the fix and the note for IT when it does not pass. Whatever way back Q decides. *Check:* this is check 3.3's first half: the setting cannot turn on before a sign-in of the org admin's own identity has passed, nor before the kit is saved; after it, in a browser, the first admin's passkey alone is refused, the passkey and a code of the kit sign in, and the audit log holds a flagged event for each. This is the first run of the emergency rule in a real install. *Estimate:* 2 days. *Needs:* D2, B6. *From Q:* **[[sign-in-test-and-turning-single-sign-on-on]]**; the provider account of P0.7 for one proof by hand.
- [ ] **D5. Directory import.** Not planned in detail: the source and the scope are Q's. *Check:* to be written with the answer. At the least: people come in as people who cannot sign in until a person lets them; an import grants no role; a second import makes no second person. *Estimate:* 3 days as a size for one source; more for each further source. *Needs:* D1, D2. *From Q:* **[[directory-import-source-and-scope]]**.
- [ ] **D6. Step 5 in the app, and the sign-in screen's second way in.** The choice of single sign-on, local accounts or both; the provider's form with the return address to copy; "Test sign-in" and its failed case; the sign-in screen gains "Sign in with your work account" beside the passkey. The page after step 5. *Check:* as B7's; and the sign-in screen never tells a visitor the company's name ([[company-name-before-sign-in]]) or which provider an install uses beyond what the button must say, as Q decides. *Estimate:* 3 days. *Needs:* the contract; D2 and D4 to run against a real server. *From Q:* **[[sign-in-test-and-turning-single-sign-on-on]]**.

### E. Local accounts, step 3.4 (about 8 days)

- [ ] **E1. Invites and end dates in the database.** Migration 11: the spec's record "Invite" (person, link state, expiry, sent how); `account` gains "invited by" and "end date" (the fields that [[database-choices]], choice 29, left for this phase). The rules for names and emails, as Q decides them. *Check:* a test writes and reads each; the rights' lines; an invite is used once by the database's own rule, as a setup code is. *Estimate:* 1 day. *Needs:* A3. *From Q:* **[[how-an-invite-link-reaches-a-person]]**, [[invisible-characters-in-names-and-emails]].
- [ ] **E2. Invites on the server.** Routes for an org admin to make, list and cancel an invite, and for the invited person to open the link and make a passkey with `passkey::RelyingParty`. Making the passkey and using the invite up are one transaction. Refused until sign-in works. *Check:* this is check 3.4's first half and 3.3's second: a link works once, also with two browsers at the same moment; an expired or cancelled link is refused; no invite can be made before step 5 allows it; the token is in no log and no audit event; the events name who invited whom. *Estimate:* 2.5 days. *Needs:* E1, A4. *From Q:* **[[how-an-invite-link-reaches-a-person]]**.
- [ ] **E3. End dates.** A sign-in of an account past its end date is refused; its sessions are refused at their next use; an org admin can set, change and remove the date. The emergency account takes no end date. *Check:* this is check 3.4's second half: an account past its end date cannot sign in, and a session started before the date stops working after it; the refusal's code tells the person to ask their org admin. *Estimate:* 1 day. *Needs:* E1, E2. *From Q:* nothing new; [[removing-a-person-named-in-the-audit-log]] stays open.
- [ ] **E4. A second passkey, if Q allows one.** The way to add it, and the two counts ordered by the account's row. If Q allows none: a rule of the database that an account holds one passkey, so that the counts stay right by construction. *Check:* with two passkeys, 20 refusals at the same moment, ten for each, record exactly 10 events; or the database refuses a second passkey. *Estimate:* 0.5 day for the rule, 1.5 days for the second passkey with its screen. *Needs:* E2. *From Q:* **[[second-passkey-for-one-account]]**.
- [ ] **E5. The app: the invite's screen and the list of people.** The screen an invited person lands on (their name, the company's name only after they are in, "Create a passkey"); the org admin's list of people and accounts, with the mark of a local account, who invited them and the end date; making an invite and copying its link. *Check:* as B7's; an invited person without a device for passkeys is told what to use; the link's token is never in the page's address after the page has read it. *Estimate:* 3 days. *Needs:* the contract; E2 and E3 to run against a real server. *From Q:* P0.6 (the list stands in for Admin).

### F. The macOS app, step 3.5 (about 7 days)

- [ ] **F1. Trial on macOS.** A throwaway NSH app that claims a link scheme, opens the browser, takes a link back, calls a host that was typed at run time, and stores a value. Record what works in `nsh run` and what needs a packaged app; where `Storage` writes; whether any documented way reaches the Keychain. *Check:* the results are on the question page, and [[what-to-report-to-nsh]] has each gap. *Estimate:* 0.5 day. *Needs:* nothing earlier. *From Q:* nothing; it runs on the Mac that builds.
- [ ] **F2. The hand-over on the server.** Migration 12. A page of the web app that a signed-in person lands on from the macOS app and confirms; a one-time code bound to the app's digest; a route that trades the code and the secret for a session of the app's own. How the app's requests pass the checks of `Host` and `Origin`, and how its session is told from a browser's. *Check:* the code works once and for 60 seconds or what the contract says; without the right secret it is refused; a signed-out browser gets no code; the app's session ends by itself as a browser's does, and a sign-out in the app ends it on the server; no code or token is in a log. *Estimate:* 2.5 days. *Needs:* A3, A4. *From Q:* **[[macos-app-link-scheme-app-id-and-session-hand-over]]**.
- [ ] **F3. The connect screen and the app's sign-in.** The server address, checked with `GET /api/v1/status`; "Sign in" opens the browser; the link back; the session kept where Q decides; the app then shows what the browser shows. It replaces the desktop notice. *Check:* tests for a wrong address, a server that is not Observatory, a link with a wrong state, a cancelled sign-in; the app's `capabilities` grant no more hosts and no more schemes than it needs, held by `app/config.test.ts`. *Estimate:* 3 days. *Needs:* F1, F2. *From Q:* the same question.
- [ ] **F4. A packaged app, proven by hand.** `nsh package app --target macos`, with the real app id. *Check:* this is check 3.5: Q signs in to the packaged macOS app with a passkey made in the browser, on an install with a real hostname; after it, a search of the app's storage file and its folder finds no session token. *Estimate:* 1 day. *Needs:* F3, an install with a trusted certificate. *From Q:* the app id, the Mac and a real passkey, about 20 minutes; an Apple Developer identity only if the app must run on another Mac.

### G. End to end, and the record (about 4.5 days)

- [ ] **G1. The browser test goes on through steps 3 to 5.** On the stack that `scripts/test-install.sh` installs, with the bundled vault, the faked model provider and the test sign-in provider as containers beside it: step 3 with the kit, step 4, step 5 with the org admin's own sign-in, then the emergency sign-in with a code of the kit, an invite opened in a second browser, an ended account, and a restart of every container. The search for secrets gains the vault's unlock key, Observatory's access to the vault, the model's key, the provider's secret, every recovery code, every invite's token and every hand-over code. *Check:* the test passes, on the Mac and in the Linux container; the search proves for each new kind of place, the vault's logs among them, that it can find a text there, and finds none of the secrets. *Estimate:* 3 days. *Needs:* every group. *From Q:* nothing.
- [ ] **G2. The record.** Work items for each step; the component pages; the install guide with the vault, the kit, the locked vault, the way back when single sign-on breaks, and the rename's cost; the spec's differences as a proposal; `CLAUDE.md`, `README.md` and `PRODUCT.md` where a confirmed fact changed; the onboarding plan's phase 3. *Check:* as G2 of phase 2: every step has a work item that this plan links, and each statement of the guide names what it was checked against. *Estimate:* 1.5 days. *Needs:* every step. *From Q:* the review.

### Order

| Step | Days | Needs | Needs from Q |
| --- | --- | --- | --- |
| P0 | Q's time | — | Everything in it |
| A1 | 0.5 | — | Its result goes to Q |
| A2 | 1.5 | A1 | Licences; the route out |
| A3 | 1 | P0.3 | The plan accepted |
| A4 | 0.5 | A3 | — |
| A5 | 1 | A2 | The request limit |
| B1 | 2 | A2 | Vault versions; who looks after the vault |
| B2 | 0.5 | B1 | Whether a test may run HashiCorp Vault |
| B3 | 3 | B1 | Who looks after the vault; the unlock; shipping the image |
| B4 | 1 | B1, A3 | The reading of check 3.1 |
| B5 | 2 | B1, A3, A4 | Where Observatory's access to the company's own vault is kept |
| B6 | 2 | B5 | What "shown once" means |
| B7 | 2.5 | A3; B5, B6 | The same |
| C1 | 2 | A2 | What the live test sends |
| C2 | 1 | C1, B1, A3, A4 | — |
| C3 | 1.5 | A3 | The words of what leaves the network |
| C4 | 0.5 | C2, C3 | Two keys |
| D1 | 1.5 | A3 | How a person from single sign-on maps |
| D2 | 3 | D1, A2, B1 | The library |
| D3 | 4 | D1, D2 | Whether SAML is in |
| D4 | 2 | D2, B6 | The test and the way back; a provider account |
| D5 | 3 | D1, D2 | The source and the scope |
| D6 | 3 | A3; D2, D4 | — |
| E1 | 1 | A3 | Invites; the rules for emails |
| E2 | 2.5 | E1, A4 | — |
| E3 | 1 | E1, E2 | — |
| E4 | 0.5 to 1.5 | E2 | Whether an account may hold two passkeys |
| E5 | 3 | A3; E2, E3 | The list stands in for Admin |
| F1 | 0.5 | — | — |
| F2 | 2.5 | A3, A4 | The hand-over, the scheme |
| F3 | 3 | F1, F2 | Where the session is kept |
| F4 | 1 | F3 | The app id; a Mac and a passkey |
| G1 | 3 | all | — |
| G2 | 1.5 | all | The review |

**What can run side by side, each in a git worktree of its own.**

- At once, before any answer: A1 and F1. Neither changes code that ships.
- After A1 and Q's answers: A2 and A3, by two builders. A3 is the contract, and must be merged before any group starts. A4 follows A3.
- After A2, A3 and A4, five groups at once: B (B1, then B3 and B5 by two builders, then B4 and B6), C (against an in-memory vault until B1 is merged), D1 and D2, E1 to E3, and F2. The app's steps B7, C3, D6, E5 and F3 can each start from the contract against a faked server, as F4 of phase 2 did, beside their server steps.
- They meet at three points, which the coordinator joins: D4 needs B6 (no kit, no emergency rule); C2 and D2 need B1 (the vault); E2's refusal "until sign-in works" reads what D4 writes.
- Last, one after the other: A5 where it touches the container file after B3, then G1, then G2.

**Where builders will meet, as phase 2's did.** `error.rs` and `error::ERRORS`, `lib.rs`, `api.rs`, `audit.rs`'s lists, `app/wording.ts`, `app/api/generated/`, the container file's template with its twelve stored examples, and `deny.toml`. The contract of A3 gives each group its lines in each. Migrations are numbered in the contract, so no two builders take one number.

## Verification

- **The gate:** `./scripts/lint.sh` passes on the Mac, and `./scripts/gate-in-linux.sh` in the `ubuntu:24.04` container, before each commit. It gains the throwaway vault, the faked model provider and the test sign-in provider. Each is an image that the gate pins by its digest, as it pins PostgreSQL. CI stays as Q left it ([[ci-paused-on-github]]).
- **Dependencies:** the licence check passes with no licence added to the list by anyone but Q. `cargo-deny --locked --workspace check advisories` is run by hand at every step that changes `Cargo.lock`, because CI is off.
- **Check 3.1:** B1's and G1's searches for secrets; B4's tests of a locked vault; B3's restart.
- **Check 3.2:** C2's tests against the faked provider; C4 by hand against the real ones.
- **Check 3.3:** D4's and E2's tests; G1 in a browser.
- **Check 3.4:** E2's and E3's tests; G1 with a second browser.
- **Check 3.5:** F2's tests; F4 by hand, with Q's passkey.
- **The emergency rule in a real install:** D4 and G1. It has run in tests only until now.
- **Each screen:** its tests headless and with `nsh test --target web`; screenshots at two widths and in two themes, measured.
- **What phase 3 will still not prove** unless P0.2 brings a server: x86-64, a public hostname with the automatic certificate, and a restart of a real machine with the bundled vault.

## Risks and open questions

### The questions, ranked by how many steps each blocks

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
| Turning `single_sign_on_works` on makes the first admin's passkey alone useless | If single sign-on then breaks and the kit is lost, nobody who is an org admin can sign in | The plan forbids the setting before the kit is saved. The way back is Q's to choose; today's only one is `observatory reset-admin`, which gives a new passkey and no new codes ([[sign-in-test-and-turning-single-sign-on-on]]) |
| The unlock key and the vault sit on the same server | A stolen server opens the vault | The decided trade-off of O16; the onboarding plan says to state it in the install notes. G2 does |
| The recovery kit holds the unlock key | Whoever has the kit and a backup can open the vault | Decided by Q ([[recovery-kit-and-the-vault-unlock-key]]). The screen says to keep it offline. How the copy reaches the screen is open ([[recovery-kit-shown-once]]) |
| A lost unlock key and a lost kit | Every secret in the bundled vault is lost, "even from backups", by OpenBao's documentation as the older question page quotes it | The screen and the install guide say so before the person ticks the box |
| The server gains a route to the internet | A fault in the server can reach more | A route to named hosts only, if Q agrees ([[server-route-to-the-internet]]) |
| The server follows an address that a person typed | A vault address, a model service's address or a sign-in provider's address could point the server at a host inside the company's network that it should not call | A2's client calls only hosts that the route allows, follows no redirect, and limits the answer's size. The typing person is an org admin, which bounds the risk and does not remove it |
| SAML's attack surface | A fault in reading a signed XML answer signs a stranger in as anyone | Q decides whether SAML is in ([[single-sign-on-libraries-and-saml-in-the-first-release]]). If it is, D3 gets a review of its own |
| A person from single sign-on is matched to the wrong person | One person gets another's roles | The match is Q's ([[single-sign-on-people-accounts-roles-and-sessions]]). A match by email alone trusts the provider to have checked the email |
| A new crate has a licence outside the list, or an open advisory | The gate fails, or Q must decide | A1 finds it before anything is built on the crate. `Cargo.lock` already holds `rsa` 0.10.0 and `ring` 0.17.14, each for something that exists today |
| The gate needs three more images | A slower gate, and more to download on a machine's first run | Each is pinned and small; the gate says what it downloads, as it does for Caddy |
| HashiCorp Vault's licence | A test that runs its image makes every developer's machine download and run software under the Business Source License | Q decides ([[licences-of-what-phase-3-adds]]). Without it, "works with HashiCorp Vault" is proven by hand only |
| NSH documents no Keychain | Check 3.5's second half cannot be met with what NSH documents | F1 finds out what is possible; Q decides ([[macos-app-link-scheme-app-id-and-session-hand-over]]) |
| Another app on the Mac claims the same link scheme | It receives the link meant for Observatory | The hand-over's code is useless without the secret that only the real app holds |
| The macOS app's allowed hosts are fixed in `nsh.json` | The app cannot call a server whose address the person types, unless the grant is `*` | F1 tries it. A grant of every host is wider than the app has today; it is part of Q's question |
| An install written by phase 2 has no vault service | Its org admin lands on step 3 with no bundled vault to choose | The step offers the company's own vault, and says how to add the bundled one, by the answer to [[who-starts-and-looks-after-the-vault]] |
| A rename of the install's host after other people have passkeys | By Claude's reading of `passkey::relying_party_ids`, the server would not start at the new address | Not solved here (P0.6). [[install-host-name-after-the-claim]] |
| The estimates | About 58 days is four times phase 2's estimate, with more unknowns | Each group can be cut: SAML (D3), directory import (D5), the second passkey (E4) and the packaged app (F4) are the four that Q can move to a later phase without breaking a check, except that 3.3 names SAML and directory import in its work |
| Five groups in parallel | More joining faults than phase 2 had with three | The contract of A3, and one coordinator who owns it |
| This plan was written from copies | The live spec or NSH may have moved | The spec's copy is revision 123 of 2026-11-28; the NSH pages name no version. Each step reads the live source before it builds |

### What this plan could not check

- The licence of each crate that is not in this machine's cargo registry: `openidconnect`, `oauth2`, `jsonwebtoken`, `samael`, `vaultrs`, `ldap3`. Step A1 checks them. Checked on 2026-12-02 by A1: each is read in [[licences-of-what-phase-3-adds]].
- The licence and the present versions of the OpenBao and HashiCorp Vault images, and which versions have which way of unlocking. They are stated from memory on the question pages, and marked so. The licences and the present versions were read on 2026-12-02 by A1 (OpenBao 2.7.3, MPL-2.0; HashiCorp Vault 2.2.2, Business Source License 1.1); which versions have which way of unlocking is still from memory ([[vault-versions-and-how-the-bundled-vault-unlocks]]).
- Whether the Caddy image that the host tool pins can limit requests as it is ([[request-limit-at-the-front]] said the same on 2026-12-01).
- Which version of NSH the pages at nsh.dev describe, and whether the macOS app's `fetch` keeps cookies.
- What each provider's API asks and costs today. The plan names no price and no model.
- Whether the live spec has changed since revision 123.
- No command of the gate, no Docker and no install was run for this plan. It changes no code.

## Outcome
