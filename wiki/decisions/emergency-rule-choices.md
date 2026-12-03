---
title: "The emergency rule and recovery codes: choices made in step D3"
type: decision
project: observatory
status: proposed
decided-date:
decided-by:
supersedes:
created: 2026-12-01
updated: 2026-12-02
sources:
  - crates/observatory-server/src/recovery.rs
  - crates/observatory-server/src/sign_in.rs
  - crates/observatory-server/src/http/sign_in.rs
  - crates/observatory-server/src/api.rs
  - crates/observatory-server/src/error.rs
  - crates/observatory-server/src/audit.rs
  - crates/observatory-server/src/setup/code.rs
  - crates/observatory-server/tests/database/sign_in.rs
  - crates/observatory-server/migrations/0001_install_and_claim.sql
  - git show 483601f
  - git show c22cacb
  - git show de82dd5
related:
  - "[[phase-2-open-points]]"
  - "[[install-and-claim]]"
  - "[[emergency-rule]]"
  - "[[emergency-rule-and-reset-decisions]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[reset-choices]]"
  - "[[sign-in-screen]]"
  - "[[sign-in-screen-choices]]"
  - "[[sign-in-and-out]]"
  - "[[sign-in-choices]]"
  - "[[observatory-server]]"
  - "[[database]]"
  - "[[claim-choices]]"
  - "[[setup-state-choices]]"
  - "[[audit-log-choices]]"
  - "[[setup-code-wrong-try-limit]]"
  - "[[a-person-acting-in-no-role]]"
  - "[[where-sign-in-wrong-tries-are-counted]]"
  - "[[refusals-counted-once-an-account-has-two-passkeys]]"
  - "[[recovery-kit-and-the-vault-unlock-key]]"
  - "[[app]]"
  - "[[keys-and-sign-in]]"
  - "[[recovery-kit-shown-once]]"
  - "[[sign-in-test-and-turning-single-sign-on-on]]"
  - "[[phase-2-choices-that-phase-3-builds-on]]"
tags:
  - server
  - sign-in
  - recovery-codes
  - security
  - audit
  - phase-2
---

## Context

Step D3 of [[install-and-claim]] builds the emergency rule: while single sign-on works, the first org admin's account, which carries the emergency mark, needs a one-time recovery code beside its passkey. Earlier decisions fix the frame:

- The plan's "Sign-in and the emergency rule": phase 2 builds the storing, checking and using up of recovery codes and proves the rule with tests; phase 3 hands the codes out in the recovery kit.
- [[sign-in-choices]], proposed: `every_proof` is the one place that decides whether every proof of a sign-in has passed (choice 43), and step D2 already refused the emergency account with `recovery_code_required` (choice 44).
- [[setup-state-choices]], proposed: a session starts only after every proof.
- Migration 1: the table `recovery_code` holds an Argon2id hash, and a trigger keeps a used code used ([[database]]).
- **Q's decision of 2026-11-29, accepted** ([[setup-code-wrong-try-limit]]): no limit that lets one person keep the rightful person out.
- **Q's decisions of 2026-12-01, accepted** ([[emergency-rule-and-reset-decisions]]): refused emergency sign-ins are recorded up to 10 for one account in any 24 hours, and a reset keeps the unused recovery codes. They are facts here, marked as Q's.

Claude made the other choices below while building the step on 2026-12-01 ([[emergency-rule]]). One agent built it; one cold review read it for what a client can send; a further commit fixed its findings (`c22cacb`). The choices include what the review changed. One row, choice 20, is the coordinating session's, made in the API contract that the three builders shared. Every row is proposed until Q accepts it, apart from the rows marked as Q's.

### How to review

The choices are in five groups, one per sitting. Each row names the option not taken and why. Where the code gives no reason, the row says "Claude's reading".

| Sitting | Group | Choices |
| --- | --- | --- |
| 1 | The code and a set | 1 to 10 |
| 2 | The hash, and how a code is found | 11 to 17 |
| 3 | The rule in a sign-in | 18 to 26 |
| 4 | Wrong tries and the events | 27 to 35 |
| 5 | Error codes, logs and tests | 36 to 40 |

## Decision

### 1. The code and a set

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 1 | A recovery code is 16 symbols of the setup code's alphabet, Crockford's Base32, which has no two symbols that look alike. It is 80 random bits, from the operating system's random source | The setup code's 8 symbols: a setup code lives 24 hours, and a recovery code lies in a kit for years, so it must hold against a stolen copy of the database for as long |
| 2 | It is shown in four groups of four, `XXXX-XXXX-XXXX-XXXX`: 19 characters | Longer: it is typed from paper, perhaps once in years, by a person whose sign-in is broken, so it is no longer than choice 1 needs |
| 3 | The first 4 symbols find a code, 20 bits. The other 12 prove it, 60 bits | One part: the server would have to hash a typed code against each of the account's ten stored hashes, some tens of milliseconds each |
| 4 | With the finding part known, the 60 bits that are left take half of 2^60 hashes of 19 MiB each to search, for one code | A longer proving part: Claude's reading, 60 bits under Argon2id is enough for a code of this use |
| 5 | A typed code is read as a setup code is, with the same functions: wide forms of ASCII are taken as ASCII; white space and characters that show no letter are dropped; hyphens and dashes are dropped; small letters are capitals; `O` is `0`, and `I` and `L` are `1` | Rules of its own: a person learns one way to type a code, and one set of functions is tested once ([[claim-choices]]) |
| 6 | At most 64 characters may be left once white space and the unseen characters are dropped (`LONGEST_TYPED`, the setup code's), and what is left after the rules must be 16 symbols | Read any length: a bound keeps the work of reading small |
| 7 | A set has ten codes (`CODES_IN_A_SET`): enough that a person who used some has others left before a new kit is needed, and few enough to print on one page | Fewer or more: Claude's reading; phase 3 may change the number with the kit's design ([[recovery-kit-and-the-vault-unlock-key]]) |
| 8 | No two codes of a set have the same finding part, so each is found alone | Allow it: the lookup of choice 13 would then find one of two rows, and the right code of the other row would be refused |
| 9 | A new set ends every code of the account that was left unused, as a new kit replaces the old one. The table has one way to end a code, its time of use, so those codes are written as used | Delete them: the application may not delete a code. A column for "replaced": a migration, for a difference that no reader needs yet |
| 10 | Two sets made at once come one after the other, under an advisory lock (`MAKE_LOCK`, the text `obs-rcvr`), and the second ends the codes of the first. `make_set` runs in the caller's transaction, records no audit event and writes no log line | Record the event in `make_set`: the caller knows who asked for the kit and why. Phase 3 records it |

### 2. The hash, and how a code is found

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 11 | The database holds only the code's hash: Argon2id, version 19, as a PHC string, of all 16 symbols. A new code is hashed with 19 MiB of memory, 2 passes and 1 lane (`recovery::PARAMETERS`), the lowest values that OWASP's guide to storing passwords recommends | A plain SHA-256, as for a token: a code is typed by a person and is shorter than a token, so a copy of the database must not give it up to a fast search |
| 12 | The salt of the hash is not random. It is the first 16 bytes of the SHA-256 of a fixed text, the account's id and the finding part | A random salt: the server could not tell from a typed code which row to check |
| 13 | The server finds the stored code of a typed one by that salt alone, the fifth part of the PHC string, in one statement that locks the row (`FOR UPDATE`) | A column of its own for the finding part: it would hold the same, and need a migration and a right of the application on it; the code would no longer be stored only as a hash |
| 14 | What the salt gives away is the finding part, to someone who holds a copy of the database and tries the 2^20 finding parts against a salt. That part was never counted as secret | Hide it: only the 60 bits of the proving part are what the hash guards (choice 4) |
| 15 | **A code outlives the cost it was made with.** The cost constant is the recovery code's own, apart from the setup code's. A stored code is found without it, and checked with the cost that its own hash names. Changed by the review: the first build compared the start of the PHC string, which holds the cost, so a later change of the cost would have ended every code in every kit without a word | Only the program's exact cost, as for a setup code ([[claim-choices]]): a setup code lives 24 hours; a recovery code lies in a kit for years, and nothing tells its person that the cost changed |
| 16 | A stored hash is checked only when its cost lies between `LOWEST` (19 MiB, 2 passes, 1 lane) and `HIGHEST` (256 MiB, 16 passes, 4 lanes). A row outside them is a fault (`internal`), not a wrong code | No upper bound: a planted row with a memory cost of gigabytes would make each try of its code take that much memory |
| 17 | `LOWEST` must never be raised, and `HIGHEST` never lowered below a cost that codes were made with. A test holds `PARAMETERS` between the two | — |

### 3. The rule in a sign-in

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 18 | Both proofs come in one request: `POST /api/v1/sign-in` takes `{"credential":{…},"recovery_code":"…"}`. A body without the field is as valid as before | A request of its own for the code: the server would have to remember, between two requests, a passkey that passed, which is a half-open sign-in that someone could finish |
| 19 | The code is looked at only once the passkey passed every check. A caller without the passkey learns nothing of the rule: every failure of the passkey stays `sign_in_refused` | Check the code first: anyone could then have codes checked |
| 20 | **After `recovery_code_required` the person uses the passkey a second time.** The options of the first try are used, because options work once for a passkey that passes (choice 16 of [[sign-in-choices]], Q's). The page asks for new options, and the next press sends a new answer of the passkey with the code. The coordinating session's choice, in the API contract of 2026-12-01 | Keep the first answer of the passkey for the code: that is the half-open sign-in of choice 18. Ask for the code before the first press: a caller would learn which account needs one, and most sign-ins need none |
| 21 | The session starts only after both proofs passed, in the transaction that uses the code up. A fault after the use rolls the use back: the code is unused, and there is no session | Use the code up first, in a transaction of its own: a fault would then cost the person a code for nothing |
| 22 | A code is used up by writing its time of use, under the lock of its row. Of two sign-ins at once with one code, exactly one passes; a test holds it | — |
| 23 | A code for an account that needs none is ignored, and not used up: an account without the emergency mark, or any account while single sign-on does not work | Refuse such a request: a page may send a code that a person typed before the setting changed |
| 24 | The passkey's counter and its flag BS are written only once every proof has passed. A sign-in that is refused for its code writes its event and nothing else | Write the counter at once: section 7.2 of Web Authentication Level 3 defers its updates until every check of the relying party has passed ([[sign-in-choices]], choice 27) |
| 25 | A text of more than 64 characters, and any other text that is no code, answers `recovery_code_wrong`, and costs no statement. It is `Typed::Unreadable` | `bad_request`: the body is valid JSON, and the answer must not tell an unreadable code from a wrong one (choice 36) |
| 26 | The typed code is a type of its own in the body (`TypedRecoveryCode`): its `Debug` form hides it, and it is wiped from memory when it is dropped. The bytes of the request that the HTTP library holds are not | A plain string: a log line or a fault could then show it |

### 4. Wrong tries and the events

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 27 | **No tries are refused for their number.** No count of wrong codes ends a code or closes the account | A count: it would let a person who took the passkey, but has no code, keep the rightful person out of the one account that is there for the day when single sign-on breaks. The remedy for a passkey in the wrong hands is `observatory reset-admin` ([[setup-code-wrong-try-limit]]) |
| 28 | What a wrong code costs is small. A code whose finding part matches no unused code costs one statement that reads at most one row, and no hash. A code whose finding part matches costs one check of the hash, on a thread that may wait, under the locks of the passkey's row and the code's row | Limit the rate: only a holder of the passkey reaches the check at all, and a guessed finding part matches one of ten codes once in about a hundred thousand tries |
| 29 | A used code and a replaced code are looked up like an unknown one: none is found, and no hash is checked. So the time of an answer tells a holder of the passkey whether the first 4 symbols they sent are those of an unused code, and nothing of the other 12 | Check a hash for every try, to even out the time: it would give every wrong code the cost of Argon2, which a holder of the passkey could then use to keep a core busy |
| 30 | **Refused emergency sign-ins are recorded up to 10 for one account in any 24 hours; the 10th carries the flag `later_refusals_not_recorded`; one that passes is always recorded. Q's decision of 2026-12-01, accepted** ([[emergency-rule-and-reset-decisions]]). The first build recorded every attempt | Every attempt, or a cap of 100: the decision page has both |
| 31 | The refused ones are counted from the audit log, under the lock of the passkey's row, with the new `audit::count_by_a_visitor_on_within`: a refused attempt and a sign-in that passed share the action `account.emergency_sign_in`, and only the refused one comes from a visitor | A second action for the refused ones: the database's rule of always-flagged actions names this one action, and a new one needs a migration |
| 32 | A sign-in with a recovery code that passes is one event, `account.emergency_sign_in`, from the person, in no role, in place of `account.signed_in`. It holds the facts of `account.signed_in`, the id `recovery_code` of the row it used up, and the number `recovery_codes_left` | Both events: one act would then be two rows, and a count of sign-ins would count it twice. From a visitor: the person proved both proofs ([[a-person-acting-in-no-role]]) |
| 33 | A refused attempt is the same action from a visitor, with the id `passkey` and the word `reason`: `recovery_code_needed` or `recovery_code_wrong` | From the person: nobody was signed in ([[sign-in-choices]], choice 42) |
| 34 | **An attempt that did not finish is recorded too.** Once the emergency account's passkey has passed, a sign-in can still end without an answer about the code: the memory of answers that passed is full, a wait for a lock ran out, a statement failed, or the commit did. The transaction then saves nothing. So the sign-in records one event afterwards, in a transaction of its own on the pool, with the reason `not_finished`, within the cap of choice 30. Added by the review: the first build left no event there. Two points were added after a second review. Beyond the cap such an attempt is the log line of a refusal, with the word `not_finished`. And a commit whose answer was lost leaves one event, not two: the sign-in first asks whether the audit log holds an event of this request's id already (`audit::recorded_in_request_within`) | Nothing: a holder of the passkey who can make sign-ins fail busy would try without a trace |
| 35 | An answer sent a second time is no attempt, and records nothing: its options were used | — |

### 5. Error codes, logs and tests

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 36 | One new code, `recovery_code_wrong` (403), for every code that does not pass: a wrong code, one that was used or replaced, and a text that is no code. The server's list has 31 codes with step D4's three | A code for each: no answer may tell which, or a holder of the passkey could sort guessed codes |
| 37 | No code `recovery_code_busy`. The API contract of 2026-12-01 had one, for a limit on tries; choice 27 has no such limit, so the code was dropped before the joining. A sign-in that waits too long answers `sign_in_busy`, as before | Keep the code unused: every code needs a sentence in the app, and a sentence for an answer that never comes is a promise of nothing |
| 38 | A refusal for the code is the log line of a refused sign-in, `a sign-in was refused`, with the reason `recovery_code_needed` or `recovery_code_wrong` and `recorded`. Beyond the cap it is the only trace | No line: see choice 30 |
| 39 | No function of `recovery` writes a log line or an audit event. No statement takes a code: the lookup binds the salt of a hash. A `RecoveryCode` hides itself from `Debug`, has no `Display`, and is wiped when dropped. `reveal` gives its text to the one caller that shows a new set to its person | — |
| 40 | Phase 2 has no route that makes a set and no way to turn the setting on, so the tests do both: they call `recovery::make_set` and set `single_sign_on_works` in the database | A route for the tests: a route that hands out codes is phase 3's, with the kit |

## Options considered

Each row above names the option not taken for that choice. Two options concern the step as a whole:

| Option | Why not |
| --- | --- |
| A second passkey as the second proof | The plan and the spec name a one-time recovery code, which works when the person's devices are gone |
| A time-based one-time code from an app (TOTP) | It needs a device and a secret that the server stores in a form it can read; a recovery code is stored only as a hash and can lie in a safe |

## Rows that Q accepted

On 2026-12-03 Q accepted, as written, rows 7 to 10 (a kit has ten codes, a new set ends the old), 20 (the passkey is used a second time with the code), 30 to 34 (what the events say) ([[phase-2-choices-that-phase-3-builds-on]]). Q chose to accept the rows that the question page names, so that phase 3's contract (step A3 of [[keys-and-sign-in]]) could be written; Q did not read the other rows, and every other row of this page stays `proposed`. The page's status stays `proposed` because not all its rows are accepted.

## Consequences

- The work is recorded in [[emergency-rule]]. The server is described in [[observatory-server]], and the table and the events in [[database]].
- Q reviews these choices before phase 2 ends, with [[reset-choices]], [[sign-in-screen-choices]] and the proposed choices of the earlier steps.
- If a choice changes, what builds on it changes first: 1, 2 and 5 shape the field of the sign-in screen and its hint ([[sign-in-screen-choices]]); 18 and 20 shape the screen's flow; 7 to 10 shape phase 3's recovery kit; 30 to 34 shape what a reader of the audit log is told.
- **Phase 3 calls `recovery::make_set` to hand out the kit, and records the event itself.** It is also the first way to turn `single_sign_on_works` on. Until then the rule runs only in tests.
- A reset leaves the codes as they are, by Q's decision; a new set ends the old one (choice 9).
- [[a-person-acting-in-no-role]] rests on choices 32 and 33 for the emergency sign-in. [[where-sign-in-wrong-tries-are-counted]] gains its answer for a wrong recovery code: choices 27 to 31.
- The count of choice 31 is ordered by the lock of the passkey's row, as step D2's is ([[refusals-counted-once-an-account-has-two-passkeys]]).
