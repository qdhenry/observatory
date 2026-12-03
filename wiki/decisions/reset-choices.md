---
title: "The reset of the first org admin: choices made in step D4"
type: decision
project: observatory
status: proposed
decided-date:
decided-by:
supersedes:
created: 2026-12-01
updated: 2026-12-02
sources:
  - crates/observatory-server/src/reset.rs
  - crates/observatory-server/src/api/reset.rs
  - crates/observatory-server/src/http/reset.rs
  - crates/observatory-server/src/http.rs
  - crates/observatory-server/src/passkey.rs
  - crates/observatory-server/src/server.rs
  - crates/observatory-server/src/cli/admin.rs
  - crates/observatory-server/src/error.rs
  - crates/observatory-server/src/audit.rs
  - crates/observatory-server/migrations/0006_reset_code.sql
  - crates/observatory-server/tests/database/reset.rs
  - crates/observatory-cli/src/running.rs
  - crates/observatory-cli/src/start.rs
  - crates/observatory-cli/src/cli.rs
  - crates/observatory-cli/templates/compose.yaml
  - git show afb2157
  - git show c22cacb
related:
  - "[[phase-2-open-points]]"
  - "[[install-and-claim]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[emergency-rule-and-reset-decisions]]"
  - "[[emergency-rule]]"
  - "[[emergency-rule-choices]]"
  - "[[sign-in-screen]]"
  - "[[sign-in-screen-choices]]"
  - "[[sign-in-and-out]]"
  - "[[sign-in-choices]]"
  - "[[first-account-choices]]"
  - "[[claim-choices]]"
  - "[[host-tool-choices]]"
  - "[[images-and-start-choices]]"
  - "[[install-and-claim-decisions]]"
  - "[[setup-code-wrong-try-limit]]"
  - "[[observatory-server]]"
  - "[[observatory-cli]]"
  - "[[database]]"
  - "[[deploy]]"
  - "[[where-the-reset-code-is-stored]]"
  - "[[where-the-passkey-ceremony-state-lives]]"
  - "[[install-host-name-after-the-claim]]"
  - "[[first-admin-after-the-claim]]"
  - "[[reset-code-cancelled-after-30-wrong-tries]]"
  - "[[host-name-change-through-the-host-tool]]"
  - "[[reset-admin-on-an-install-written-before-the-reset-service]]"
  - "[[reset-options-held-by-two-browsers]]"
  - "[[a-person-acting-in-no-role]]"
  - "[[app]]"
  - "[[where-sign-in-wrong-tries-are-counted]]"
  - "[[browser-test-choices]]"
  - "[[keys-and-sign-in]]"
  - "[[recovery-kit-shown-once]]"
  - "[[sign-in-test-and-turning-single-sign-on-on]]"
  - "[[second-passkey-for-one-account]]"
  - "[[phase-2-choices-that-phase-3-builds-on]]"
  - "[[wrong-reset-code-while-a-reset-holds-the-code]]"
tags:
  - server
  - host-tool
  - passkeys
  - sign-in
  - security
  - audit
  - phase-2
---

## Context

Step D4 of [[install-and-claim]] builds the reset of the first org admin: someone on the server runs `observatory reset-admin`, which prints a one-time code, and with it the first org admin registers a new passkey in place of the ones they had. Earlier decisions fix the frame:

- **Q's decision of 2026-11-28, accepted** (decision 2 of [[install-and-claim-decisions]], spec decision O19): a lost passkey is recovered with a one-time code that a command on the server prints, valid 24 hours; the old passkeys and sessions are removed, and the reset is a flagged audit event.
- **Q's decision of 2026-11-29, accepted** ([[setup-code-wrong-try-limit]]): a setup code has no limit of wrong tries in a period, because such a limit let one person keep the rightful person out; the cancel after 30 wrong tries stays.
- **Q's decision of 2026-12-01, accepted** ([[emergency-rule-and-reset-decisions]]): a reset keeps the account's unused recovery codes. It is a fact here, marked as Q's.
- [[first-account-choices]], proposed: the module `passkey`, the options of a new passkey, and their state in the server's memory (choice 24).
- [[claim-choices]], proposed: the setup code's type, its hash, its one turn for checks, and that a checked try runs to its end.
- [[host-tool-choices]] and [[images-and-start-choices]], proposed: the one-off service `admin`, and that a setup code is made with `docker compose exec` so that it reaches no log.

Claude made the other choices below while building the step on 2026-12-01 ([[reset-of-the-first-org-admin]]). One agent built it; two cold reviews read it, one for what a client can send and one for concurrency; a further commit fixed their findings (`c22cacb`). The choices include what the reviews changed. One row, choice 13, is the coordinating session's, made in the API contract that the three builders shared. Every row is proposed until Q accepts it, apart from the row marked as Q's.

### How to review

The choices are in six groups, one per sitting. Each row names the option not taken and why. Where the code gives no reason, the row says "Claude's reading".

| Sitting | Group | Choices |
| --- | --- | --- |
| 1 | The code and its table | 1 to 8 |
| 2 | The routes and what a caller learns | 9 to 16 |
| 3 | The limit on wrong tries | 17 to 21 |
| 4 | The state of the options, and a reset under way | 22 to 28 |
| 5 | The reset's transaction and the events | 29 to 36 |
| 6 | A renamed install, the command and the host tool | 37 to 47 |

## Decision

### 1. The code and its table

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 1 | A reset code has the form of a setup code and is made, read, hashed and checked by the same type, `SetupCode`: 8 symbols without look-alikes, shown as `XXXX-XXXX`, 40 random bits, read by the rules of `app/api/setup-code-reading.json` | A form of its own: a person on the server and a person at the browser learn one form, and one reading is tested once |
| 2 | A new table, `reset_code`, in migration 6. It answers [[where-the-reset-code-is-stored]] | The table `setup_code`: at most one setup code is ever used (`setup_code_used_once`), and the claim used that one. A reset may happen many times |
| 3 | The table holds only the code's Argon2id hash. The database gives the code its time and its 24 hours; the application names neither | The application's clock: every time of the schema is the database's ([[database]]) |
| 4 | A code names the account that it resets: the first org admin's, which is the account with the emergency mark | No account: a later phase may reset other accounts, and the event's target is the account |
| 5 | **One open code per install**, not per account (the index `reset_code_one_open`). An expired code stays open until it is replaced, so `admin reset-admin` cancels the open code, with the reason `replaced`, before it makes the next | One per account: phase 2 resets one account. A later phase that resets others decides whether each may have a code of its own |
| 6 | A closed code, used or cancelled, never changes again; a code keeps its account, its hash, its time and its expiry; its wrong tries rise by one at a time. A trigger, `reset_code_change`, keeps these for every role, and fires ALWAYS | Rules in the program alone: the database's rules hold whatever the server does |
| 7 | The application may read a code, add one with its account and hash, and change its wrong tries, its cancel reason and its use. It never removes one: a used or cancelled code stays as the record of the reset | Delete used codes: the audit events name them by id |
| 8 | Two runs of `admin reset-admin` at once come one after the other, under an advisory lock (`REPLACE_LOCK`, the text `obs-rset`) | Let the unique index refuse the second: the person would see a fault for a command that should always work |

### 2. The routes and what a caller learns

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 9 | Two routes, as step 2 of setup has: `POST /api/v1/reset/options` with `{"code":"…"}` answers the options of a new passkey; `POST /api/v1/reset` with `{"code":"…","credential":{…}}` resets the account | One request: the browser needs the challenge before it can make the passkey |
| 10 | The code travels in the body of both requests, and the server checks it in both, in the same way | A ticket in a cookie after the first check, as the claim has: Claude's reading, a reset is two presses close together, and a second kind of ticket would be one more thing that can be stolen and one more table |
| 11 | The answer to the options has the shape of step 2's, `AccountOptions`; the answer to the reset is `{}` (`NoFields`). The bodies are at most 1024 bytes and 32 KiB (`RESET_OPTIONS_BODY`, `RESET_BODY`), each set on its own route | Types of their own: the page reads both with what it has |
| 12 | The new passkey is made for the account's existing id, so its user handle stays the same, and a device that held the earlier passkey replaces it with the new one. The options exclude no credential | A new account id: the account is the same account, and its person, role and audit events keep pointing at it |
| 13 | **A reset starts no session and sets no cookie.** The person registers the new passkey, then signs in with it through the ordinary sign-in. So every rule of the sign-in holds after a reset too: while single sign-on works, the emergency account still needs its recovery code. The coordinating session's choice, in the API contract of 2026-12-01 | Sign the person in at the reset: a reset code, which someone with access to the server can make, would then be a way around the emergency rule's second proof |
| 14 | Before the claim both routes answer `not_found`, and `admin reset-admin` makes no code: there is no account to reset. A text that has not the form of a code answers `reset_code_malformed` first, also before the claim | `already_claimed` turned round, or a code of its own: whether the install is claimed is what `GET /api/v1/status` says to anyone |
| 15 | A caller without the code learns nothing of a reset under way. The answers that say so (`passkey_busy` for a reset that runs) come only after the caller's code passed. Changed by the review: in the first build a caller without a code could learn that a reset runs | — |
| 16 | The options carry the account's id, the person's name and their work email, as a passkey shows them. The holder of a correct code is about to take the account over, and learns them | Hide them: the browser's prompt needs a name to show |

### 3. The limit on wrong tries

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 17 | **The 30th wrong try cancels the code, and there is no limit in a period**, as for a setup code, following Q's decision for the setup code ([[setup-code-wrong-try-limit]]). A wrong try in either request counts | No cancel: a code has 40 bits, and a server that checks some tens of codes a second would give a stranger about two million tries in the code's 24 hours, for the one account that owns the install. A limit in a period: Q refused it for the setup code, because it lets a stranger keep the rightful person out |
| 18 | **What this costs, as the review found it: a stranger can use up each new reset code with 30 requests.** The person on the server then runs `reset-admin` again, and the stranger can do it again. The event of the 30th wrong try is flagged. Kept as built, and put to Q as a question ([[reset-code-cancelled-after-30-wrong-tries]]) | — |
| 19 | **A stranger can also see when a code is open**: "no open code" answers `reset_code_expired`, and a wrong code while one is open answers `reset_code_wrong`. So a stranger who asks now and then learns the moment a reset code is made, which is the moment to send the 30 requests | One answer for both: the person who typed a code that ended would then be told to check their typing, and never to make a new code. Part of the same question |
| 20 | The server checks one code at a time, in turns (`Resets`). A request waits at most 10 seconds for its turn (`QUEUE_WAIT`), then answers `passkey_busy`, uncounted. Once it has its turn, the check runs to its end in a task of its own, so that every code that is checked and wrong is counted and recorded | Checks side by side: each is some tens of milliseconds of Argon2, and a flood of them would take every core ([[claim-choices]]) |
| 21 | A code that was replaced is checked against the open code that replaced it, so typing it is a wrong try. The server keeps no way to tell an old code from any other | Remember old codes: their hashes would have to be checked too, one more Argon2 for each |

### 4. The state of the options, and a reset under way

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 22 | The state of the options waits in the server's memory, in `passkey::Ceremonies`, as step 2's does. Only the holder of a correct code can ask for options, so the flood that moved the sign-in's state into a cookie does not reach it. It proposes the answer for D4 to [[where-the-passkey-ceremony-state-lives]] | A signed cookie, as for the sign-in: the state of a new passkey is not written out anywhere ([[sign-in-choices]]), and no caller without the code reaches the store |
| 23 | The state's key is made from the open code's id. One code holds one state, new options replace the earlier ones, and at most one state waits (`ROOM` is 1), because one code is open at a time | A key from a token of the browser: a reset has no cookie (choice 10) |
| 24 | A state is used once: the reset takes it out before it checks the passkey. It waits at most 600 seconds, and never past the end of the code. A restart of the server loses it; the browser then asks for new options, and the person presses again | — |
| 25 | **No options are answered once a reset has begun.** A reset counts itself under way from inside the turn of its code's check until its task has ended, and options are answered inside their own turn, so no reset begins in between. Added by the review of concurrency: options answered while a reset's code was being checked let the browser make a second passkey with the same user handle, which the device kept in place of the one that the reset stored, and the code, used by then, could store no other. The admin was locked out | — |
| 26 | Options ask again whether the code is open, after they saw that no reset is under way: a reset that ended in between has committed, and its code is used. Then `reset_code_expired` | Trust the first check: it is older than the look |
| 27 | Every busy case answers `passkey_busy`: a wait for the turn, a reset under way, and a wait of 5 seconds for a lock (`LOCK_WAIT`). Nothing is written then | A code of its own for a reset: Claude's reading, the fix is the same for each, wait and try again, and the sentence of `passkey_busy` says it |
| 28 | The count of resets under way is this server's own. A second server process on the same database would not see it, as it would not see the state of the options. Phase 2 runs one process per install | A lock in the database for the whole of a reset: the same limit already holds for step 2's state |

### 5. The reset's transaction and the events

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 29 | One transaction at READ COMMITTED, in this order: lock the code by its id, when it is still open and has not expired; delete every passkey of the account; end every session of the account (`session::end_all_of`); store the new passkey; mark the code used; record the event; commit | Several transactions: a failure in between would leave an account with no passkey |
| 30 | A failure at any step rolls everything back: nothing is written, the old passkeys and sessions still work, and the code still works. The state of the options is used up all the same, so the browser asks for new options before the next try | — |
| 31 | The hash is checked outside any transaction, against the open code as one statement read it. The reset's transaction then locks the code by its id and asks again that it is open. A code's hash never changes, so the code that was checked is the code that is used | Check the hash under the lock: tens of milliseconds of Argon2 with a row held |
| 32 | Two resets at the same moment with one code end with exactly one: the state is taken once, and behind it the lock of the code orders the transactions | — |
| 33 | The reset deletes the passkeys and then the sessions, the order in which a sign-in locks its passkey and then writes a session, so the two cannot wait for each other in a ring. A sign-in that waited for a reset that committed finds no passkey, and is `sign_in_refused` | — |
| 34 | **A reset leaves the account's recovery codes as they are. Q's decision of 2026-12-01, accepted** ([[emergency-rule-and-reset-decisions]]) | A reset ends them: the decision page has it |
| 35 | **`account.reset` is recorded twice**, always flagged: when the code is made (the word `stage` is `code_made`, from the server by a command, with the ids `reset_code` and, when one was cancelled, `replaced`), and when the code is used (`passkey_replaced`, with the ids `reset_code` and `passkey`, the numbers `passkeys_removed`, `sessions_ended` and `algorithm`, and the flags `backup_eligible` and `backed_up`). A code that was asked for and never used leaves the first event alone | Once, at the use: a reset that someone asked for on the server, and that nobody finished, would leave no trace. Two actions: the database's rule of always-flagged actions names `account.reset`, and a new action needs a migration |
| 36 | **The user of the code is a visitor.** Whoever typed the code proved only the code, and the reset exists because the person's own proof is gone. A wrong try is `reset_code.wrong_try`, from a visitor, on the code, with the facts `wrong_tries` and `cancelled`; the 30th is flagged | From the person: the server cannot know that the person typed it |

### 6. A renamed install, the command and the host tool

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 37 | **Rename the address first, then reset.** A reset before the rename would make a passkey for the old host. It proposes an answer to [[install-host-name-after-the-claim]] | Reset first: the new passkey would work for the old host alone |
| 38 | So that the server starts at the new address, `serve` and `/readyz` leave out the passkeys of an account that has an open reset code which has not expired (`passkey::relying_party_ids`). `admin reset-admin` is the word of the person on the server that those passkeys go. When the code ends unused, `/readyz` is not ready again, and `serve` refuses at its next start, until a new code is made | Drop the check of the host: a renamed install would start and sign nobody in, without a word. A setting that turns the check off: one more thing to forget to turn on again |
| 39 | `admin reset-admin` logs in as the application role, as `admin setup-code` does, needs the settings and the database alone, and prints the new code once on standard output, and nothing else. It refuses until the install is claimed, and when the database's migrations are not exactly this program's | The owner's role: the command changes no schema, and the owner's password stays with the one command that migrates |
| 40 | **The host tool runs the command in a one-off container**, so it works while the server refuses to start. `observatory reset-admin` needs the database to run, and not the server | `docker compose exec` in the running server, as `setup-code` does: a renamed install's server does not run |
| 41 | **That container logs nowhere.** It is a service of its own in the container file, `reset`, with the log driver `none`, and it holds the application's password alone. Changed by the review: the first build ran the command in the one-off `admin` container, whose output Docker's `local` log driver wrote into the container's log file, where the code lay until the container was removed. Observed on Docker 29.7.2: with `local` the daemon's log file held the printed text; with `none` no log file existed, and `docker compose run -T` still delivered the output to the host tool | No log for the `admin` service either: `prepare` and `migrate` print no secret, and Claude's reading is that their output in a log helps when they fail. The `admin` service also holds the superuser's and the owner's passwords, which this command does not need |
| 42 | The host tool prints the address, the code, when it ends ("works once, and at most until … UTC"), and what the code does: it removes the admin's earlier passkeys and signs the admin out everywhere, and until it is used nothing changes. Then "Any earlier reset code no longer works." | The code alone: a person must know what they are about to do before they do it |
| 43 | When the server does not run, the command still makes the code, and ends with the command that starts the server | Refuse: that is the renamed install of choice 37 |
| 44 | When the server runs and says the install is not claimed, the host tool refuses before it asks for a code, and names `observatory setup-code`. When the server does not run, the server's command says so itself | — |
| 45 | The line with the code is wiped from memory once it is written. A reason that the host tool quotes never holds what the command printed on standard output, and output that is not of the form `XXXX-XXXX` is never shown | — |
| 46 | **The host tool's exit status 3 is gone.** It meant "the command needs a part that is not built yet", and `reset-admin` was the last such command | Keep the number reserved: Claude's reading, a status that nothing returns is a line of help that misleads |
| 47 | After the claim, `observatory setup-code`, the server's `admin setup-code` and the last line of an install name `observatory reset-admin` as the way to a new passkey. Until this step they said that a reset comes with a later version | — |

## Options considered

Each row above names the option not taken for that choice. Two options concern the step as a whole:

| Option | Why not |
| --- | --- |
| The command on the server replaces the passkey itself, with no code | A passkey is made in a browser, by the person, at the install's address; the server cannot make one for them |
| A link with the code in it, in place of a typed code | The code would be in the browser's history and in the front's log of addresses. A typed code travels in a request's body alone |

## Rows that Q accepted

On 2026-12-03 Q accepted, as written, rows 13 (a reset starts no session), 22 to 24 (where a reset's options wait), 37 and 38 (rename, then reset) ([[phase-2-choices-that-phase-3-builds-on]]). Q chose to accept the rows that the question page names, so that phase 3's contract (step A3 of [[keys-and-sign-in]]) could be written; Q did not read the other rows, and every other row of this page stays `proposed`. The page's status stays `proposed` because not all its rows are accepted.

## Consequences

- The work is recorded in [[reset-of-the-first-org-admin]]. The server is described in [[observatory-server]], the host tool in [[observatory-cli]], the table in [[database]], and the new service of the container file in [[deploy]].
- Q reviews these choices before phase 2 ends, with [[emergency-rule-choices]], [[sign-in-screen-choices]] and the proposed choices of the earlier steps.
- If a choice changes, what builds on it changes first: 9 to 13 and 27 shape the reset's screen ([[sign-in-screen-choices]]); 17 to 19 are open as [[reset-code-cancelled-after-30-wrong-tries]]; 37 and 38 shape the install guide of step G2.
- Four questions come from these choices: [[reset-code-cancelled-after-30-wrong-tries]]; [[host-name-change-through-the-host-tool]], because the rename is proven on the server only; [[reset-admin-on-an-install-written-before-the-reset-service]], because an install written before this step has no service `reset` in its container file; and [[reset-options-held-by-two-browsers]], because choice 25 cannot take back options that two browsers already hold.
- [[where-the-reset-code-is-stored]] is answered by choices 2 to 8 once Q accepts them. [[where-the-passkey-ceremony-state-lives]] has its proposed answer for D4 in choices 22 to 24.
- [[first-admin-after-the-claim]]: a lost passkey now has a way back.
