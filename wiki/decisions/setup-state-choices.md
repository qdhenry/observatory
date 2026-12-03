---
title: "Where setup stands, and sessions: choices made in step E1"
type: decision
project: observatory
status: proposed
decided-date:
decided-by:
supersedes:
created: 2026-11-29
updated: 2026-12-02
sources:
  - crates/observatory-server/src/setup/state.rs
  - crates/observatory-server/src/session.rs
  - crates/observatory-server/src/cookie.rs
  - crates/observatory-server/src/setup/ticket.rs
  - crates/observatory-server/src/api.rs
  - crates/observatory-server/src/http/setup.rs
  - crates/observatory-server/migrations/0005_session_use_moves_forward.sql
  - crates/observatory-server/tests/database/resume.rs
  - app/api/setupState.ts
  - app/setup/SetupApp.tsx
  - app/wording.ts
  - git log main..51bb3a2
related:
  - "[[phase-2-open-points]]"
  - "[[setup-code-screen-choices]]"
  - "[[first-account-choices]]"
  - "[[first-account-with-a-passkey]]"
  - "[[install-and-claim]]"
  - "[[setup-state]]"
  - "[[observatory-server]]"
  - "[[database]]"
  - "[[app]]"
  - "[[company-name-before-sign-in]]"
  - "[[claim-choices]]"
  - "[[app-shell-choices]]"
  - "[[database-choices]]"
  - "[[audit-log-choices]]"
  - "[[host-tool-choices]]"
  - "[[images-and-start-choices]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[how-a-server-says-setup-is-finished]]"
  - "[[reading-the-setup-state-is-no-use-of-the-session]]"
  - "[[local-trial-cookies-shared-across-ports]]"
  - "[[images-and-start]]"
  - "[[sign-in-and-out]]"
  - "[[sign-in-choices]]"
  - "[[emergency-rule-choices]]"
  - "[[what-comes-after-choices]]"
  - "[[keys-and-sign-in]]"
  - "[[single-sign-on-people-accounts-roles-and-sessions]]"
  - "[[macos-app-link-scheme-app-id-and-session-hand-over]]"
  - "[[phase-2-choices-that-phase-3-builds-on]]"
tags:
  - server
  - app
  - sessions
  - security
  - phase-2
---

## Context

Step E1 of [[install-and-claim]] builds `GET /api/v1/setup`, which tells a browser where setup stands, and the landing rules of the plan's table. Earlier decisions fix the frame:

- The plan's Approach: each step's completion is a fact in the database, not in the browser. Sessions are kept in the database, so they can be ended at once. A session ends after 12 hours without use and after 7 days at most.
- Migration 1 ([[database]]): the table `session` keeps a token's digest, and the trigger `session_use` refuses an ended session and writes the time of each use.
- [[claim-choices]], proposed: the claim ticket's token and cookie (choices 18 to 25).
- [[app-shell-choices]], proposed: the app's proposal of the answer's shape, and its landing.
- **Q's decision of 2026-11-29, accepted:** a visitor who is not signed in does not see the company's name, and neither does a browser that holds only a claim ticket ([[company-name-before-sign-in]]). This is a fact here, not a proposal.

Claude made the other choices below while building the step on 2026-11-29 ([[setup-state]]). One agent built it, and a second reviewed it on its own; the choices include what the review changed. Every row is proposed until Q accepts it, apart from the one marked as Q's.

### How to review

The choices are in five groups, one per sitting. Each row names the option not taken and why. Where the code gives no reason, the row says "Claude's reading".

| Sitting | Group | Choices |
| --- | --- | --- |
| 1 | The answer of `GET /api/v1/setup` | 1 to 12 |
| 2 | The session's token, cookie and life | 13 to 19 |
| 3 | Who calls which function of the session | 20 to 26 |
| 4 | Cookies, shared and read | 27 to 31 |
| 5 | Migration 5, and the app | 32 to 39 |

### Weigh these most

| # | Why |
| --- | --- |
| 9 | Reading the state is no use of the session. A person with the page open is signed out 12 hours after their last real action. Q should accept or change it ([[reading-the-setup-state-is-no-use-of-the-session]]) |
| 8, 36 | `next_step` is `null` when no step this server knows is open, and the app shows the vault page. No server of phase 2 can say "setup is finished" ([[how-a-server-says-setup-is-finished]]) |
| 16 | A session's token never changes, and is never rotated at a use. Only a new sign-in gives a new token |
| 22 | `use_live` runs on the pool, never inside a longer transaction: a use holds the session's row |
| 24 | Step D3 starts a session only after both proofs. A session after the passkey alone would defeat the emergency rule |
| 31 | The local trial's cookies are not kept apart by port, so another program on `localhost` can read and overwrite them ([[local-trial-cookies-shared-across-ports]]) |
| 3 | One statement reads every fact. This closed the review's second defect |

## Decision

Build where setup stands, and the session module, on the 39 choices below.

### 1. The answer of `GET /api/v1/setup`

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 1 | Five fields: `claimed`, `claim_ticket`, `signed_in`, `organisation_name`, `next_step`, exactly the app's proposal of F1. The Rust type `SetupState` takes the one derive line, and the app imports the generated type | Correct the shape: Claude's reading, the proposal held every row of the plan's table, and a change would have changed the app too |
| 2 | A Rust test writes the JSON of the four rows into `app/api/generated/setupStateRows.ts`, from the constructors the route uses, and the gate fails when the app's copy differs. The app's tests read each row back | Hand-written JSON in the app's tests: it could drift from what the server sends |
| 3 | One SQL statement reads `setup_code`, `organisation`, `claim_ticket`, `session` and `setup_step`, so the answer is one moment's truth. A claim that commits while it runs is in the answer wholly or not at all | Several reads one after another, as the first build had. The review found that a claim committing between them gave an answer that never existed |
| 4 | `claimed` uses the same condition as `GET /api/v1/status`: a used setup code, or an organisation. The conditions of a valid ticket and of a live session are shared the same way with `setup::ticket` and `session`; a unit test checks it | A condition of its own: two routes could disagree |
| 5 | `claim_ticket` counts only before the claim, and `signed_in` only after it. With both cookies, the claim decides which one is read | Report each on its own: a ticket after the claim, or a sign-in before it, means nothing, and the app would have to decide |
| 6 | **The company's name only for a signed-in browser. Q's decision of 2026-11-29, accepted** ([[company-name-before-sign-in]]). The statement itself gives `null` to every other browser (`CASE WHEN signed_in`) | The name for every browser once step 2 saved it, as the prototype shows: anyone who can open the address would read it |
| 7 | `Step::ALL` holds the database's two steps, `setup_code` and `account`. The server names only steps it has | The app's ten names: the server would name steps that no part of it builds |
| 8 | `next_step` is the first step of `Step::ALL` that `setup_step` does not mark done; `null` when none is open, and for every browser that is not signed in. A name in `setup_step` that the server does not know is dropped. A newer server may name a step that an older app does not know | A field that says "setup is finished": a server of phase 2 cannot know the steps of later phases ([[how-a-server-says-setup-is-finished]]) |
| 9 | Reading the state is no use of the session: the statement only reads. The app asks by itself when its page loads, when its tab is shown again and when the computer wakes, so as a use it would keep a session alive for 7 days in a tab that nobody touches | Count it as a use, which the plan left open. Its cost, the other way: a person with the page open is signed out 12 hours after their last real action ([[reading-the-setup-state-is-no-use-of-the-session]]) |
| 10 | `cache-control: no-store`, as every route of the API; no cookie is set | — |
| 11 | The route sits inside the check of the address: a request must name `public_address` in `Host` | Leave it outside, as `/healthz` is: it reads facts of the install, and the API's routes all check it |
| 12 | No new error code. A fault of the database answers as the API's other routes do | — |

### 2. The session's token, cookie and life

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 13 | A token is 32 random bytes from the operating system's random source, as a claim ticket's is, sent as 43 characters of URL-safe base64 without padding. The database keeps only its SHA-256 digest. Its `Debug` form hides it, and its bytes are wiped when it is dropped | A token that carries its own proof, such as a signed one: the plan keeps sessions in the database so they can be ended at once |
| 14 | The token of a session is a type of its own, so a claim ticket's token cannot be given where a session's is asked for. Neither has `==`: two tokens are told apart by their digests | One type for both: a mistake would compile. Equality on secrets: Claude's reading, a comparison by digest is the one the database makes anyway |
| 15 | The cookie is `__Host-observatory-session` on https and `observatory-session` on http, with the claim ticket's attributes: `Path=/`, `HttpOnly`, `SameSite=Strict`, no `Domain`, and `Secure` on https. The prefix makes the browser take the cookie only from an https page of this host | `SameSite=Lax`: the browser would send it with a link from another site, and the app's requests are all of the page itself. The prefix on http: it needs `Secure`, which a browser may refuse on `http://localhost` |
| 16 | A session's token never changes. A new sign-in starts a new session with a new token, the only time a browser gets one. No rotation at a use | Rotate at each use: a new session gets 7 new days, so rotating would keep a person signed in past the 7-day limit without ever signing in again |
| 17 | `Max-Age` is the seconds until the session's 7 days end, 604,800 when it starts, and is not written again at a use. The 12 hours without use are kept by the server, not by the browser | A cookie without `Max-Age`, gone when the browser closes: Claude's reading, a person would sign in again after each restart of the browser |
| 18 | The database gives a session its start and its end. `find_live` and `use_live` ask for a session that has not ended with the trigger's two conditions, word for word, so a session the trigger would refuse is never found and a use never meets the trigger | The server's clock, or a condition of its own: two clocks, and an ended session the trigger refuses with an error in place of "not signed in" |
| 19 | `use_live` marks a use: the session lasts another 12 hours, never beyond its 7 days. `find_live` only reads | — |

### 3. Who calls which function of the session

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 20 | Step D1 calls `start` in the claim's transaction, and sends `SessionCookie::set` after the commit | Send the cookie before the commit: Claude's reading, a rolled-back claim would leave the browser a cookie for no session |
| 21 | Step D2: a sign-in calls `start` and `set`; a sign-out calls `end`, which removes the session's row whether or not it had ended, and sends `SessionCookie::clear` either way | Mark the row as ended: the trigger and the conditions already end sessions by time, and a removed row is found by nothing |
| 22 | A route that acts for the person calls `use_live` on the pool, where the statement is a transaction of its own. A use holds the session's row until its transaction ends | Inside a longer transaction of the request: every other request of the same browser would wait for the whole request |
| 23 | Step D4's reset calls `end_all_of` in the reset's transaction, which removes every session of the account | — |
| 24 | Step D3 starts a session only after both proofs: the passkey and, while single sign-on works, a recovery code | After the passkey: a session after the passkey alone would defeat the emergency rule |
| 25 | No function of the session records an audit event. The claim's, the sign-in's, the sign-out's and the reset's own events record the act, in the same transaction | An event per function: the act would be recorded twice |
| 26 | `ClaimCookie::clear` and `SessionCookie::clear` give the same name and attributes with no value and `Max-Age=0`. Step D1 may clear the claim cookie with the claim. No route creates or ends a session in E1 | — |

### 4. Cookies, shared and read

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 27 | One private module, `cookie`, holds the token's form, the attributes, `set`, `clear` and `find` for both cookies; only the names differ | Two copies: the claim ticket's and the session's rules could drift |
| 28 | Cookies are read from the bytes of each `cookie` header. Each part between two `;` is trimmed of ASCII white space, its name compared byte for byte, and its value used only when it is ASCII | Read the header as text, as the first build and step C2 did. The review found that one byte that is not ASCII in any cookie, such as another site's word in UTF-8 or Latin-1, hid both of the server's cookies |
| 29 | On https only the names with the `__Host-` prefix count | Take either name: on https every site under the same registered domain may set a cookie for this host without the prefix |
| 30 | A malformed or foreign cookie is neither a ticket nor a session, and answers as no cookie | An error: the browser would show a problem for another site's cookie |
| 31 | The local trial on `http://localhost` keeps its known limits, documented in the module: a browser does not separate cookies by port, so every other server on `localhost` receives both cookies and can overwrite them; and they go over http on this machine's own interface. Neither holds on https | A warning in the install's words, or another name than `localhost`: open ([[local-trial-cookies-shared-across-ports]]) |

### 5. Migration 5, and the app

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 32 | Migration 5 makes a use write the later of `last_used_at` and `now()` | Leave migration 1's `now()`: a transaction that began before another use, and changed the row after it, wrote the earlier time, so a session could end up to the length of that transaction too early (never too late) |
| 33 | The function is replaced in place, keeps its rule word for word, keeps its rights and grants nothing; the file enables the trigger ALWAYS again, as migration 3's rule asks | A new function and trigger: the list of rights and the test of ALWAYS triggers would change for nothing |
| 34 | The app imports the generated `SetupState`, reads it through `Fields<SetupState>` so a renamed field fails `nsh check app`, and leaves out a field a newer server adds | Refuse an unknown field: a newer server would break an older app |
| 35 | The app shows the company's name only when the answer says `claimed` and `signed_in`, so a fault of one side alone does not show it to a stranger | Trust the server alone |
| 36 | A signed-in answer with `next_step: null` lands on the vault page, the step after the server's (`STEP_AFTER_THE_SERVERS`). The "finished" screen of F1 and its words are gone | Keep "Setup is finished": a person would read it right after step 2, though setup goes on with the vault |
| 37 | A signed-in answer whose next step is `setup_code` or `account` shows a problem, "This page cannot show where setup stands", with a sentence that names whom to ask, the request's id and "Try again" | Land on step 1 or 2: those screens claim an install that is already claimed |
| 38 | A next step the app knows but has no screen for, or does not know, lands on the next-step page with "Setup goes on" | A problem: a newer server may name a step an older app lacks |
| 39 | A ticket after the claim, or a sign-in before it, counts for nothing in the app too | — |

## Options considered

Each row above names the option not taken for that choice. Two options concern the step as a whole:

| Option | Why not |
| --- | --- |
| Build only the route, and the session module with step D | The route must know whether a browser is signed in, and that rests on the same conditions as the trigger. One module keeps them in one place, and D1 to D4 call it |
| Let the app decide from `GET /api/v1/status` and its own memory | The plan's Approach: each step's completion is a fact in the database, not in the browser |

## Rows that Q accepted

On 2026-12-03 Q accepted, as written, rows 8 and 36 (`next_step: null`), 9 (reading the state is no use of the session). The rows on the session module that the question page names without numbers are not covered; they stay proposed ([[phase-2-choices-that-phase-3-builds-on]]). Q chose to accept the rows that the question page names, so that phase 3's contract (step A3 of [[keys-and-sign-in]]) could be written; Q did not read the other rows, and every other row of this page stays `proposed`. The page's status stays `proposed` because not all its rows are accepted.

## Consequences

- The work is recorded in [[setup-state]]. The server is described in [[observatory-server]], migration 5 in [[database]], and the app in [[app]].
- Q reviews these choices before step D of [[install-and-claim]] starts, with [[database-choices]], [[audit-log-choices]], [[claim-choices]], [[host-tool-choices]], [[app-shell-choices]] and [[images-and-start-choices]].
- If a choice changes, the steps that build on it change first: 13 to 26 affect D1 to D4; 8 and 36 affect F5; 31 affects the install's words ([[observatory-cli]]).
- Three open questions come from these choices: [[how-a-server-says-setup-is-finished]], [[reading-the-setup-state-is-no-use-of-the-session]] and [[local-trial-cookies-shared-across-ports]].
- Choices 24 to 26 of [[app-shell-choices]], on the app's proposal of the setup state, are now built on the server's type; the "finished" screen they assumed is gone.
