# Spec changes after phase 2

2026-12-02. Status: **proposed**. Nothing here is a requirement until Q accepts it into the spec. The section "After phase 3's decisions", at the end, was added on 2026-12-03.

From: step G2 of [wiki/plans/install-and-claim.md](../../../wiki/plans/install-and-claim.md), "Bring the spec in line with what was built". The intent is [intent/first-release/intent.md](../../../intent/first-release/intent.md).

## What this is

Phase 2 (install and claim) is built except for two steps. In many places what was built differs from the spec, or goes beyond it. This page lists each place, section by section of the spec, with:

- the spec's present words, quoted from the dated copy `docs/spec/functional-spec.md` (document revision 123, exported 2026-11-28);
- the proposed words;
- the wiki page that records the decision or the choice behind it;
- whether Q has **accepted** that choice, or it is still **proposed**.

The live spec is on claude.ai ([docs/README.md](../../README.md) has the link). This proposal changes neither the live spec nor the copy. When Q accepts a row, the change is made in the live spec, and the copy is exported again.

A row marked **proposed** rests on a choice that an agent made while building. Accepting the row into the spec also accepts that choice. Q can reject a row and ask for the build to change instead.

The live spec may have changed since revision 123. Nobody compared it with the copy for this page.

## How to read "Basis"

| Basis | Meaning |
| --- | --- |
| Accepted | Q decided it, on the date given. The wiki page has status `accepted`, or the row names Q's own decision inside a page |
| Proposed | An agent chose it while building. The wiki page has status `proposed` |
| Open | A question page holds it, and nobody has answered |

## 1. "Setup and onboarding", "The flow"

### Step 1, Setup code

Spec now: "The install prints a one-time code on the server. The first person enters it to claim the install. It works once and expires after 24 hours. In the desktop app the person types the server address first."

Proposed: "The install prints a setup code on the server. The first person enters it at step 1. A correct code gives that browser a claim ticket for 30 minutes, and is not used up yet. The code is used up when step 2 makes the first account. So it works until the first account is made, and at most 24 hours. A second correct entry of the code, in the same or another browser, gives a ticket of its own. A code is cancelled after 30 wrong tries; there is no limit of tries in a period. In phase 2 the desktop app shows a notice that points to the browser."

| Part | Wiki page | Basis |
| --- | --- | --- |
| The code is used up when the account is created, not when it is typed | `wiki/decisions/install-and-claim-technical-choices.md`, choice 7 | Accepted, 2026-11-28 |
| The claim ticket: 30 minutes, a cookie, only its digest stored | `wiki/decisions/claim-choices.md`, choices 18 to 20 | Proposed |
| A second correct code gives a ticket of its own; earlier tickets stay valid; none is removed | `wiki/decisions/claim-choices.md`, choice 21; `wiki/questions/claim-tickets-are-never-removed.md` | Proposed; the question is open |
| Cancelled after 30 wrong tries, no limit in a period | `wiki/decisions/setup-code-wrong-try-limit.md` | Accepted, 2026-11-29 |
| The words the install prints: "works until the first account is made, and at most until <time> UTC" | `wiki/work/first-account-with-a-passkey.md`; `wiki/components/observatory-cli.md`, "The start" | Proposed (the words follow accepted choice 7) |
| The desktop app's notice | `wiki/decisions/install-and-claim-decisions.md`, decision 3 | Accepted, 2026-11-28 |

### Step 2, Your account

Spec now: "Name, work email, the company's name and a passkey. This person becomes the first org admin. Once single sign-on works, the account is kept for emergencies only. It then needs its passkey and a code from the recovery kit, and each use is flagged in the audit log."

Proposed: "Name, work email, the company's name and a passkey. The step takes two requests: the three fields go first and the server answers the options of a passkey; then the browser sends the new passkey, and one transaction makes the organisation, the person, the account, the passkey and the org admin role, uses up the setup code, and signs the person in. The passkey must be one that the device finds without a typed name (a discoverable credential), and the device must verify the person. A synced passkey is taken. This person becomes the first org admin. Once single sign-on works, the account is kept for emergencies only. It then needs its passkey and a code from the recovery kit. Each sign-in with it that passes is flagged in the audit log. Refused ones are flagged too, up to 10 for the account in any 24 hours."

| Part | Wiki page | Basis |
| --- | --- | --- |
| Two requests, one transaction | `wiki/decisions/first-account-choices.md`; `wiki/work/first-account-with-a-passkey.md` | Proposed |
| A discoverable credential is required | `wiki/decisions/first-account-choices.md`, choice 8 | Proposed |
| User verification is required | `wiki/decisions/first-account-choices.md`, choice 9 | Proposed |
| Synced passkeys are taken; the audit event records whether it is one | `wiki/decisions/first-account-decisions.md`, decision 2 | Accepted, 2026-11-30 |
| A claim that loses the race leaves the flagged event `install.claim_lost` | `wiki/decisions/first-account-decisions.md`, decision 1 | Accepted, 2026-11-30 |
| A browser whose answer was lost gets its own answer (`claimed_by_you`) and no session | `wiki/decisions/first-account-decisions.md`, decision 3 | Accepted, 2026-11-30 |
| Refused emergency sign-ins are recorded up to 10 in 24 hours; each one that passes is always recorded | `wiki/decisions/emergency-rule-and-reset-decisions.md`, decision 1 | Accepted, 2026-12-01 |

### After step 2 (the spec has no words for this)

Spec now: step 3 follows step 2. The spec does not say what a version shows that has steps 1 and 2 only.

Proposed, as a note under the flow: "A version that does not have the vault yet ends setup after step 2 with a page titled 'The first two steps of setup are done'. It lists the setup code and the account as done and the vault as 'Not in this version', says that nothing is lost and how to come back, and holds 'Sign out' and 'Signed in as <name>, <work email>.' It names no date and promises nothing that is not built."

| Part | Wiki page | Basis |
| --- | --- | --- |
| The page's title, rows and words | `wiki/decisions/what-comes-after-choices.md`, choices 1 to 9 | Proposed |
| "Sign out" and "Signed in as" | `wiki/decisions/sign-in-screen-choices.md` | Proposed |
| `next_step: null` means "no step this server knows is open" | `wiki/decisions/setup-state-choices.md`; `wiki/questions/how-a-server-says-setup-is-finished.md` | Proposed; the question is open |

## 2. "Setup and onboarding", "Decisions"

### O4

Spec now: "A one-time setup code, valid once, for 24 hours."

Proposed: "A setup code, valid until the first account is made and at most 24 hours. Typing it gives a claim ticket; making the account uses it up. Cancelled after 30 wrong tries."

Basis: as for step 1 above.

### O18

Spec now: "…The install gets a free public certificate by itself when the hostname is public and the server can be reached from the internet. Otherwise the company supplies its own certificate and key. One machine can try Observatory at localhost with no certificate."

Proposed addition: "The install says first that the hostname will appear in public certificate logs, and asks the person to agree. It checks the company's own certificate before it writes anything: it refuses one that is expired or expires within 7 days, does not cover the hostname, does not match its key, or uses a weak key or signature. The install's host name is fixed at the claim, because a passkey works for its host alone; see O19 for the one way to change it."

| Part | Wiki page | Basis |
| --- | --- | --- |
| The notice and the agreement | `wiki/decisions/host-tool-choices.md` | Proposed |
| The checks of a supplied certificate | `wiki/decisions/host-tool-choices.md`; `wiki/components/observatory-cli.md`, "The certificate" | Proposed |
| The host name is fixed at the claim | `wiki/decisions/first-account-choices.md`, choice 4; `wiki/questions/install-host-name-after-the-claim.md` | Proposed; the question is open |

### O19

Spec now: "A reset command on the server prints a one-time code, valid 24 hours, to register a new passkey for that account. The old passkeys are removed, and the reset is flagged in the audit log."

Proposed: "A reset command on the server prints a one-time code, valid 24 hours. With it the first org admin registers a new passkey in the browser. The old passkeys are removed and every session of the account is ended. The reset signs nobody in: the person then signs in with the new passkey, so the emergency rule still holds. The account's unused recovery codes are kept. The audit log holds two flagged events of the reset: when the code is made, and when it is used. Each wrong try of the code is an event, and the 30th cancels the code. An install's host name can change by one order only: change the address, then reset."

| Part | Wiki page | Basis |
| --- | --- | --- |
| The command, the code, 24 hours, old passkeys removed, flagged | `wiki/decisions/install-and-claim-decisions.md`, decision 2 | Accepted, 2026-11-28 |
| Every session of the account ends | `wiki/decisions/reset-choices.md`; the plan's approach, "The old passkeys and sessions are removed" | Accepted with the plan, 2026-11-28 |
| A reset starts no session | `wiki/decisions/reset-choices.md`, choice 13 | Proposed (the coordinating session's choice) |
| The unused recovery codes are kept | `wiki/decisions/emergency-rule-and-reset-decisions.md`, decision 2 | Accepted, 2026-12-01. Phase 3 decides again once it can hand out a new kit |
| Two events of `account.reset`, both flagged | `wiki/decisions/reset-choices.md`, choice 35 | Proposed |
| Whoever uses the code is recorded as a visitor | `wiki/decisions/reset-choices.md`, choice 36 | Proposed |
| The 30th wrong try cancels the code; no limit in a period | `wiki/decisions/reset-choices.md`, choices 17 to 19; `wiki/questions/reset-code-cancelled-after-30-wrong-tries.md` | Proposed; the question is open |
| The code is printed by a container that has no log | `wiki/decisions/reset-choices.md`, choice 41 | Proposed |
| Rename, then reset | `wiki/decisions/reset-choices.md`, choices 37 and 38; `wiki/questions/install-host-name-after-the-claim.md` | Proposed; the question is open. Proven on the server only |

### O20

Spec now: "Through the browser. … This is built in phase 3; phase 2 works in the browser only."

Proposed addition: "In phase 2 the macOS app shows one notice, 'Set up Observatory in your browser'. It names no address, because the app does not know the server's; it says where a person finds it."

| Part | Wiki page | Basis |
| --- | --- | --- |
| Phase 2 in the browser only | `wiki/decisions/install-and-claim-decisions.md`, decision 3 | Accepted, 2026-11-28 |
| The notice's words, and that it names no address | `wiki/decisions/what-comes-after-choices.md`, choices 15 to 19 | Proposed |

## 3. "Setup and onboarding", "Rules" and "When a step fails"

### The rule on a lost setup code

Spec now: "A lost or expired setup code is replaced with a command on the server, so only someone with server access can claim the install."

Proposed: the same, with: "The new code cancels the earlier one. Once the install is claimed, the command refuses and names the reset command."

Basis: `wiki/decisions/claim-choices.md`, choice 44 (proposed); `wiki/components/observatory-cli.md`, "`status`, `setup-code` and `reset-admin`".

### "Wrong or expired setup code"

Spec now: "The code does not match" / "Run the setup-code command on the server for a new one".

Proposed: three cases. "A wrong code: the code does not match; check the typing. An expired code, or one cancelled after 30 wrong tries: run the setup-code command on the server for a new one. An install that is claimed already: sign in." The app owns the sentences; the server answers a code for each case.

Basis: `wiki/decisions/setup-code-screen-choices.md` (proposed); `wiki/decisions/install-and-claim-technical-choices.md`, choice 9 (accepted).

### A new rule: the address checks, and a busy server

Spec now: nothing.

Proposed, as a rule: "The server answers a request of its API only at its own public address. A request whose host is another name is refused (`wrong_host`). A request that may change something and comes from a page of another address is refused (`wrong_origin`). When the server cannot finish a request in time because other requests hold what it needs, it says so (`busy`), and the person can try again; such a try of a code is not counted as wrong."

| Part | Wiki page | Basis |
| --- | --- | --- |
| `wrong_host` | `wiki/decisions/claim-choices.md`, choice 27 | Proposed |
| `wrong_origin` | `wiki/decisions/claim-choices.md`, choice 28 | Proposed |
| `busy`, uncounted | `wiki/decisions/claim-choices.md`, choices 11 to 13 | Proposed |
| The https front limits no client's requests | `wiki/questions/request-limit-at-the-front.md` | Open |

### A new rule: who sees the company's name

Spec now: nothing. The prototype shows the name from step 1.

Proposed: "A visitor who is not signed in does not see the company's name, and neither does a browser that holds only a claim ticket."

Basis: `wiki/questions/company-name-before-sign-in.md`. Accepted, Q's answer of 2026-11-29.

## 4. "Shared services": sign-in, sessions and the emergency rule

The spec's rows read: "Sign-in, units and roles | Identify the person, their units and what they may see…" and "Identity | OpenID Connect and SAML sign-in, directory import, passkeys, invites, and the emergency account's recovery codes". The spec says no more about sessions or about how a passkey signs a person in.

### Sessions

Proposed: "A session is kept on the server, so it can be ended at once. It ends after 12 hours without use, and after 7 days at most. A new sign-in ends the browser's earlier session. Reading where setup stands is not a use of the session."

| Part | Wiki page | Basis |
| --- | --- | --- |
| Kept in the database; 12 hours without use; 7 days | `wiki/decisions/install-and-claim-technical-choices.md`, choice 6 | Accepted, 2026-11-28 |
| A new sign-in ends the earlier session | `wiki/decisions/sign-in-choices.md` | Proposed |
| Reading the setup state is no use | `wiki/decisions/setup-state-choices.md`, choice 9; `wiki/questions/reading-the-setup-state-is-no-use-of-the-session.md` | Proposed; the question is open |

### Signing in with a passkey

Proposed: "A passkey signs a person in with no typed name. A sign-in takes two requests. The state between them travels in a cookie that the server signs; the server keeps no state of a sign-in that has not passed. Every failure of the passkey has one answer, so that no answer tells whether a passkey or an account exists."

| Part | Wiki page | Basis |
| --- | --- | --- |
| The options' state in a signed cookie | `wiki/decisions/sign-in-options-in-a-signed-cookie.md` | Accepted, 2026-12-01 |
| One error code, `sign_in_refused`, for every failure of the passkey | `wiki/decisions/sign-in-choices.md`, choice 47 | Proposed |

### No limit on wrong sign-in tries

Proposed: "No count of wrong tries refuses a sign-in: a passkey cannot be guessed, and such a limit would let a stranger keep the only org admin out. A refused sign-in of a known account is a flagged audit event. At most 10 of them are recorded for one account in any 24 hours; beyond that a refusal is a line in the server's log."

| Part | Wiki page | Basis |
| --- | --- | --- |
| No limit refuses a sign-in | `wiki/decisions/sign-in-choices.md`, choice 36; `wiki/questions/where-sign-in-wrong-tries-are-counted.md` | Proposed; the question is open |
| 10 recorded ordinary refusals in 24 hours | `wiki/decisions/sign-in-choices.md`, choices 37 and 38 | Proposed |
| 10 recorded refused emergency sign-ins in 24 hours, the 10th saying that later ones are not recorded | `wiki/decisions/emergency-rule-and-reset-decisions.md`, decision 1 | Accepted, 2026-12-01 |
| How the count is ordered once an account has two passkeys | `wiki/questions/refusals-counted-once-an-account-has-two-passkeys.md` | Open |

### The emergency rule (also O-Q6 and question Q2)

Spec now (O-Q6): "Decided: its passkey and a code from the recovery kit".

Proposed: the same, with: "A recovery code has 16 symbols, shown `XXXX-XXXX-XXXX-XXXX`. A set has ten codes, and a new set ends the old one. Each code works once. The passkey and the code go to the server together: when the server asks for a code, the person uses the passkey a second time with the code. No wrong codes are counted, because only a holder of the passkey can have a code checked. In phase 2 the rule is built and tested and never runs in an install: phase 3 hands the codes out and turns the rule on."

| Part | Wiki page | Basis |
| --- | --- | --- |
| The passkey and a code from the recovery kit | The spec's O-Q6; `wiki/decisions/setup-and-onboarding-decisions.md` | Accepted, 2026-11-28 |
| 16 symbols, ten a set, used once, a new set ends the old | `wiki/decisions/emergency-rule-choices.md` | Proposed |
| The passkey is used a second time after the server asks for a code | `wiki/decisions/emergency-rule-choices.md`, choice 20 | Proposed (the coordinating session's choice) |
| No count of wrong codes | `wiki/decisions/emergency-rule-choices.md` | Proposed |
| The cap on recorded refusals | `wiki/decisions/emergency-rule-and-reset-decisions.md`, decision 1 | Accepted, 2026-12-01 |

## 5. "S11 · Logs" and feature G8: the audit log

### What an audit record holds

Spec now: "An audit record shows who, acting as what, the action, the target, where it came from, and what changed as before and after."

Proposed addition: "'Where it came from' is the way in (the API or a command on the server) and the request's id. A person may act in no role. The details hold no free text: only flags, whole numbers, ids and words."

| Part | Wiki page | Basis |
| --- | --- | --- |
| The way in, the request's id, a column for the role, before and after inside the details | `wiki/questions/audit-record-where-it-came-from.md` | Accepted, Q's answer of 2026-11-29 |
| No free text in the details | `wiki/decisions/audit-log-choices.md` | Proposed |
| A person may act in no role | `wiki/questions/a-person-acting-in-no-role.md` | Open; built as a proposal |

### The actions of phase 2, and which are flagged

Spec now: nothing names an action. Proposed, as a table in the spec:

| Action | When | Flagged |
| --- | --- | --- |
| `setup_code.made` | A command made a setup code | No |
| `setup_code.wrong_try` | A wrong setup code was typed | The 30th, which cancels the code |
| `claim_ticket.issued` | A correct setup code gave a ticket | No |
| `install.claimed` | The first account was made | Yes |
| `install.claim_lost` | A claim lost the race | Yes |
| `account.signed_in` | A person signed in | No |
| `account.sign_in_refused` | A passkey of a known account was refused | Yes; at most 10 recorded in 24 hours |
| `account.signed_out` | A person signed out | No |
| `account.emergency_sign_in` | The emergency account signed in, or was refused, while single sign-on works | Always; refused ones at most 10 recorded in 24 hours |
| `account.reset` | A reset code was made; and again when it was used | Always |
| `reset_code.wrong_try` | A wrong reset code was typed | The 30th, which cancels the code |
| `setting.changed` | A setting changed. No phase 2 code records it | No |

The list is `Action` in `crates/observatory-server/src/audit.rs`. The "Flagged" column is from `wiki/components/observatory-server.md`.

Basis: `wiki/decisions/audit-log-choices.md`, `claim-choices.md`, `first-account-choices.md`, `sign-in-choices.md`, `emergency-rule-choices.md`, `reset-choices.md`: all proposed, except the rows that name Q's decisions above (`install.claim_lost`, the cap on emergency refusals).

### "Records cannot be edited or deleted. Audit records are sealed in a chain…"

Spec now: "Records cannot be edited or deleted. Audit records are sealed in a chain so a changed or missing record shows, and the page states when the chain was last checked."

Proposed: keep the sentence, and add: "No role of the database can change or delete an audit record, the owner and a superuser included. The sealed chain is not built in phase 2."

| Part | Wiki page | Basis |
| --- | --- | --- |
| No role can change or delete an event | `wiki/decisions/install-and-claim-technical-choices.md`, choice 8; `wiki/work/audit-log.md` | Accepted, 2026-11-28 |
| The chain waits | `wiki/questions/when-the-audit-chain-is-sealed.md` | Open; Q left the chain out of phase 2 on 2026-11-29 |

### A new rule: what never reaches a log

Spec now: "No secret typed in setup is stored in Observatory's database." Nothing about logs.

Proposed, as a rule: "A setup code, a reset code, a recovery code, a claim ticket, a session token or its digest, the state of a sign-in's options, a passkey's challenge and a credential id never appear in a container's log, in a file that Docker keeps of a container, in a health check result, in a file of the install's folder outside `secrets/`, or in a row of the audit log. The server logs the path of a request only: never a query string, a header or a body. The reset code is printed once, by a container that has no log. A secret may be in two places only: the passwords in the install's folder `secrets/`, and hashes of codes and digests of tokens in the database."

Basis: `wiki/decisions/browser-test-choices.md` and `wiki/work/browser-test-of-the-install.md` (proposed; the browser test holds it on every run, for every value but recovery codes, which a database test holds); `wiki/decisions/server-skeleton-choices.md` for the path-only rule (accepted, 2026-11-29).

## 6. "How setup meets the intent's constraints"

### Self-hosted

Spec now: "Everything runs on the company's server. The AI model step states the one exception: what is sent to the hosted model."

Proposed: "Everything runs on the company's server. An install makes two kinds of outside call, and names them before anything is written: the automatic certificate and its renewal, and Docker's download of the pinned images unless they are loaded from a file. The AI model step states the third exception: what is sent to the hosted model."

Basis: `wiki/decisions/host-tool-choices.md` (proposed); `wiki/work/host-tool.md`.

### Platforms

Spec now: "Setup works in the browser and in the macOS app."

Proposed: "Setup works in the browser. The macOS app signs in through the browser from phase 3 on; until then it shows a notice that points to the browser."

Basis: `wiki/decisions/install-and-claim-decisions.md`, decision 3. Accepted, 2026-11-28. The spec's O20 already says so; this row was not changed with it.

## 7. "Screens, features, records and services", and "Data model"

### J1

Spec now: "Claim a fresh install with a one-time setup code".

Proposed: "Claim a fresh install with a setup code and the first account". Basis: as for step 1.

### The record "Setup code"

Spec now: "The one-time claim on an install | when made, expiry, used by, used at".

Proposed key fields: "when made, expiry, wrong tries, cancelled at and why (replaced, too many wrong tries), used by, used at. Only a hash of the code is stored."

Basis: `wiki/decisions/database-choices.md`, `wiki/decisions/claim-choices.md` (proposed); `wiki/components/database.md`.

### The record "Local account"

Spec now: "person, passkeys, invited by, end date, emergency flag".

Proposed: no change to the fields. Add four records that phase 2 built:

| Record | What it is | Key fields | Wiki page | Basis |
| --- | --- | --- | --- | --- |
| Claim ticket | A browser's right to do step 2, after a correct setup code | the setup code, a digest of its token, expiry (30 minutes) | `wiki/decisions/claim-choices.md`, choices 18 to 25 | Proposed |
| Session | A signed-in browser | the account, a digest of its token, started, last use, ended | `wiki/decisions/setup-state-choices.md`; technical choice 6 | Choice 6 accepted; the rest proposed |
| Recovery code | One of the emergency account's one-time codes | the account, a hash, used at | `wiki/decisions/emergency-rule-choices.md` | Proposed |
| Reset code | The one-time code of the reset command | the account, a hash, expiry, wrong tries, cancelled, used | `wiki/decisions/reset-choices.md`, choices 2 to 8; `wiki/questions/where-the-reset-code-is-stored.md` | Proposed; the question is open |

### The services "Install and claim" and "Identity", and O-Q1

Spec now (O-Q1): "Decided: one command that starts the server, the database and the optional vault as containers, on any Linux server with Docker".

Proposed: "One command that starts the https front, the server and the database as containers, on a Linux server with Docker Engine 28.3.3 or newer and its Compose plugin 2.20.2 or newer. The optional vault's container comes with phase 3. Rootless Docker, remapped user ids and the snap package of Docker are not supported."

| Part | Wiki page | Basis |
| --- | --- | --- |
| The https front as a container; the vault moved to phase 3 | `wiki/decisions/install-and-claim-decisions.md`, decisions 1 and 6; technical choice 4 | Accepted, 2026-11-28 |
| The Docker and Compose versions | `wiki/decisions/host-tool-choices.md`; `wiki/decisions/images-and-start-choices.md` | Proposed |
| The Docker variants that are refused | `wiki/questions/docker-variants-the-install-supports.md` | Open |

Spec now ("Install and claim"): "Install the server and, if wanted, the vault, as containers with one command. Make and check setup codes".

Proposed: "Install the https front, the server, the database and, if wanted, the vault, as containers with one command. Make and check setup codes and claim tickets. Say what runs. Make a reset code for the first org admin."

Basis: `wiki/components/observatory-cli.md`; the choices pages above.

## 8. Open questions that the spec would have to answer

Each is a page under `wiki/questions/`, status `open` on 2026-12-02. The spec says nothing on them today, or leaves them to a default.

| Question | Wiki page | What phase 2 built meanwhile |
| --- | --- | --- |
| One organisation per install? (spec Q16) | `spec-q16-one-organisation-per-install.md` | One, the spec's default. A "no" changes the tables |
| How long are audit records and system logs kept? (spec Q20) | `spec-q20-audit-records-system-logs-traces.md`, `when-old-audit-events-are-removed.md`, `logs-lost-at-a-second-install-run.md` | No role can delete an audit event. A second install run removes the containers' earlier logs |
| When is the audit log's sealed chain built? | `when-the-audit-chain-is-sealed.md` | Not built |
| Can a person named in the audit log be removed? | `removing-a-person-named-in-the-audit-log.md` | No: the database refuses it |
| May a person act in no role? | `a-person-acting-in-no-role.md` | Yes, in every phase 2 event |
| Does the first release support Firefox? | `firefox-in-the-first-release.md` | Never tried |
| What does a company do that must change its host name? | `install-host-name-after-the-claim.md`, `host-name-change-through-the-host-tool.md` | Rename, then reset; proven on the server only |
| Should a reset code be cancelled after 30 wrong tries? | `reset-code-cancelled-after-30-wrong-tries.md` | Yes, as for a setup code |
| What when two browsers hold a reset's options? | `reset-options-held-by-two-browsers.md` | A stated limit; the way back is the reset command again |
| Should the https front limit requests? | `request-limit-at-the-front.md` | No limit |
| Does reading the setup state keep a session alive? | `reading-the-setup-state-is-no-use-of-the-session.md` | No |
| Are old claim tickets removed? | `claim-tickets-are-never-removed.md` | Never |
| How does a server say that setup is finished? | `how-a-server-says-setup-is-finished.md` | `next_step: null` |
| Which invisible characters may a name or an email hold? | `invisible-characters-in-names-and-emails.md` | They are taken as typed |
| How is WCAG 2.2's text spacing met in NSH? | `text-spacing-in-nsh.md` | Not met; the app cannot fix it |
| Which Docker variants does the install support? | `docker-variants-the-install-supports.md` | Three are refused |
| Which phase gives the server a route to the internet? | `server-route-to-the-internet.md` | The server has none |
| Where does the passkey state between two requests live? | `where-the-passkey-ceremony-state-lives.md` | In memory for the first account and the reset; in a signed cookie for the sign-in |
| How are refusals counted once an account has two passkeys? | `refusals-counted-once-an-account-has-two-passkeys.md` | Per account; it matters from phase 3 on |

The page for Q is `wiki/docs/phase-2-open-points.md`: it ranks these, and lists every choices page that waits for review.

## What this proposal does not cover

- The prototype. Screen 18 still shows "works once", a local time for the code's expiry, two fields side by side at step 2, and the company's name from step 1. The copies in `docs/prototype/` are snapshots and are not edited here.
- Steps 3 to 10 of setup. Phase 2 built steps 1 and 2 only. Since 2026-12-03 the section below proposes the changes that Q's decisions for phase 3 make to steps 3 and 5; it is not a record of anything built.
- Words of screens. The app's sentences are in `app/wording.ts`, and the spec does not hold them.

## After phase 3's decisions

Added on 2026-12-03. On that day Q answered the questions of the phase 3 plan, [wiki/plans/keys-and-sign-in.md](../../../wiki/plans/keys-and-sign-in.md), and approved it. Some answers change what the spec says, or what the prototype shows, for steps 3 and 5 of setup. Nothing of phase 3 is built yet, so each row below changes the spec's promise, not a description of code. The decisions are on `wiki/decisions/keys-and-sign-in-decisions.md`, numbered as there.

### Step 5, Sign-in: SAML is not in the first release

Spec now (step 5): "Single sign-on (any OpenID Connect or SAML provider) or local accounts with passkeys. Single sign-on is tested with the org admin's own account before anyone is invited. People and teams can come from the directory."

Proposed: "Single sign-on (any OpenID Connect provider) or local accounts with passkeys. Single sign-on is tested with the org admin's own account before anyone is invited. People and teams can come from the directory. SAML comes in a later release, after a trial of its libraries; until then a company whose provider offers SAML only uses local accounts."

The same change in the service "Identity", both rows. Spec now: "OpenID Connect and SAML sign-in, directory import, passkeys, invites, and the emergency account's recovery codes". Proposed: "OpenID Connect sign-in, directory import, passkeys, invites, and the emergency account's recovery codes. SAML in a later release." Feature J4 keeps its words: it names no protocol.

| Part | Wiki page | Basis |
| --- | --- | --- |
| OpenID Connect only in the first release; SAML a later step after a library trial | `wiki/decisions/keys-and-sign-in-decisions.md`, decision 9; `wiki/questions/single-sign-on-libraries-and-saml-in-the-first-release.md` | Accepted, 2026-12-03 |

### Step 5, Sign-in: who a person from single sign-on is

Spec now: "The Person record gains how they sign in." The spec says nothing on how a person from single sign-on is found, or what their session hangs from.

Proposed: "A person signs in through single sign-on only if they exist already in Observatory: imported from the directory, or added by an org admin. At their first sign-in they are found by their work email, and only when the provider marks that email as verified. From then on they are found by the provider's own id for them. No role comes from the provider; a person in Observatory grants every role. A session belongs to the person, and records how they signed in; it follows the same rules whatever the way in."

| Part | Wiki page | Basis |
| --- | --- | --- |
| Matched by a verified email at first, then by the provider's id; only an existing person; no role from the provider | `wiki/decisions/keys-and-sign-in-decisions.md`, decision 11; `wiki/questions/single-sign-on-people-accounts-roles-and-sessions.md` | Accepted, 2026-12-03 |
| A session hangs from the person; how they signed in is a column of it | The same page, decision 10 | Accepted, 2026-12-03 |
| What happens when the first org admin's work email differs from the one typed at step 2; whether an org admin can end a person's sessions | `wiki/questions/single-sign-on-people-accounts-roles-and-sessions.md`, parts 5 and 6 | Open |

### Step 2, Your account, and O19: the way back when single sign-on breaks

Spec now (step 2): "Once single sign-on works, the account is kept for emergencies only. It then needs its passkey and a code from the recovery kit, and each use is flagged in the audit log." The spec has no way back when single sign-on is broken and the kit is lost.

Proposed, added after it: "If single sign-on is broken and the recovery kit is lost, a command on the server, `observatory single-sign-on off`, turns single sign-on's rule off, and is flagged in the audit log. The emergency account then signs in with its passkey alone. The reset of O19 does not change the rule."

| Part | Wiki page | Basis |
| --- | --- | --- |
| `observatory single-sign-on off`, a flagged event; `observatory reset-admin` leaves the setting alone | `wiki/decisions/keys-and-sign-in-decisions.md`, decision 12; `wiki/questions/sign-in-test-and-turning-single-sign-on-on.md` | Accepted, 2026-12-03 |
| What the sign-in test proves, and who turns the rule on | The same question page, parts 1 and 2 | Open |

### Step 3, Vault: the company's own vault, the bundled one, and the kit

Spec now (step 3): "Use the OpenBao vault that came with the install, or connect the company's own HashiCorp Vault or OpenBao. The bundled vault unlocks itself after a restart. With either choice, a recovery kit is shown once and must be saved before going on. …"

The prototype's form for the company's own vault (screen 18, step 3) has two fields: "Vault address" and "Access token for Observatory".

Proposed, for the spec: "Use the OpenBao vault that came with the install, or connect the company's own HashiCorp Vault or OpenBao. Observatory's access to the company's own vault is given on the server, by a command of the host tool, and kept there as a file; it is never typed in the browser. The install makes the bundled vault ready and gives Observatory access to one store in it; upgrades and backups of the bundled vault are the company's, and the install guide says how. The bundled vault unlocks itself after a restart, with a key that only the vault reads. With either choice, a recovery kit is shown once and must be saved before going on. Until the person ticks that it is saved, opening the step again makes a new kit and makes the earlier one useless. …" The rest of the spec's words stay.

For the prototype: the field "Access token for Observatory" goes; the step names the command instead, and shows the address the server holds.

The spec's O9 ("The install can add OpenBao on the same server") and O16 stay as they are. The services "Install and claim" and "Vault adapter" stay as they are.

| Part | Wiki page | Basis |
| --- | --- | --- |
| The access to a vault is a file in `secrets/`, given on the server also for the company's own vault; this changes the prototype's form | `wiki/decisions/keys-and-sign-in-decisions.md`, decision 7; `wiki/questions/who-starts-and-looks-after-the-vault.md` | Accepted, 2026-12-03 |
| The install makes the bundled vault ready; upgrades and backups are the company's | The same page, decision 7 | Accepted, 2026-12-03 |
| OpenBao's static seal, its key readable inside the vault's container only | The same page, decision 8; `wiki/questions/vault-versions-and-how-the-bundled-vault-unlocks.md` | Accepted, 2026-12-03 |
| "Shown once" means once per kit; a new kit until the tick | The same page, decision 13; `wiki/questions/recovery-kit-shown-once.md` | Accepted, 2026-12-03 |
| The kit's form, who prints the unlock key's copy, and what a reset does to the codes | `wiki/questions/recovery-kit-shown-once.md`, parts 2 to 4 | Open |
| Whether a later run of the install can add the bundled vault | `wiki/questions/who-starts-and-looks-after-the-vault.md`, part 3 | Open |

### "How setup meets the intent's constraints": Self-hosted and Open source

Spec now (Open source): "No step needs a person from Bespoke Agentics. The bundled vault is open source. Secrets go to the vault, never to the repository or the database."

Proposed, added: "Every image that ships with the install is named with its licence and where its source is. The server reaches only the hosts saved in setup; that limit is kept by the server's own program in the first release, and the install guide says so. Each outside call the install makes is named in the install's notice."

| Part | Wiki page | Basis |
| --- | --- | --- |
| The licence rules cover shipped images; the OpenBao image ships with its notice | `wiki/decisions/keys-and-sign-in-decisions.md`, decisions 2 and 4 | Accepted, 2026-12-03 |
| The route out, the company's own certificate authorities as a file the install takes, and the install's notice | The same page, decision 6; `wiki/questions/server-route-to-the-internet.md` | Accepted, 2026-12-03 |

