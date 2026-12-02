---
title: "The leftovers of phase 2: every known issue sorted, and five fixed"
type: work-item
project: observatory
status: done
plan: "[[install-and-claim]]"
owner:
started: 2026-12-02
finished: 2026-12-02
refs:
  - app/ui/Sentence.tsx
  - app/ui/Sentence.test.tsx
  - app/testing/SentenceProbe.tsx
  - crates/observatory-cli/src/system.rs
  - crates/observatory-cli/src/checks.rs
  - crates/observatory-server/src/sign_in.rs
  - crates/observatory-server/src/settings.rs
  - scripts/tests/test_with_test_database.py
  - branch phase-2-leftovers
created: 2026-12-02
updated: 2026-12-02
sources:
  - wiki/components/
  - wiki/work/
  - wiki/questions/
  - wiki/docs/phase-2-open-points.md
related:
  - "[[install-and-claim]]"
  - "[[phase-2-open-points]]"
  - "[[the-record]]"
  - "[[observatory-server]]"
  - "[[observatory-cli]]"
  - "[[app]]"
  - "[[database]]"
  - "[[deploy]]"
  - "[[back-end-gate]]"
  - "[[wrong-reset-code-while-a-reset-holds-the-code]]"
  - "[[fonts-in-the-app-test-entries]]"
  - "[[small-choices-left-by-phase-2]]"
  - "[[what-to-report-to-nsh]]"
  - "[[app-tests-in-a-real-browser]]"
  - "[[server-skeleton]]"
  - "[[what-comes-after]]"
  - "[[account-screen]]"
  - "[[emergency-rule]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[sign-in-and-out]]"
  - "[[sign-in-screen]]"
tags:
  - first-release
  - phase-2
  - review
---

## What was done

A sweep of everything that phase 2 ([[install-and-claim]]) left behind, on 2026-12-02, on the branch `phase-2-leftovers`. Nothing was committed.

The candidates came from the "Known issues" of the six component pages, the "Deviations from the plan" and "Follow-ups" of the 22 work pages, the open question pages of phase 2, [[phase-2-open-points]], and a search of the code for comments that admit a fault (`TODO`, `FIXME`, "not yet", "for now", "known" in `crates`, `app`, `scripts` and `deploy`: no hit admits one).

Each item is one of four kinds:

| Kind | What it is | What the sweep did | Items |
| --- | --- | --- | --- |
| A | A defect or gap that can be fixed without changing what the product is meant to do | Fixed it, with a test | 5 |
| B | Something that cannot be proven on this machine | Made sure [[phase-2-open-points]] lists it once | 15 |
| C | A choice that is Q's | Changed no code; made sure the open-points page lists it, and that a page states the options | 64 |
| D | No fault after all: fixed already, or a deliberate and recorded limit | Said why; corrected the page that still called it open | 49 |

No fix changed an answer of the API, an error code, a sentence of `app/wording.ts`, a migration or a dependency.

### Kind A: fixed

| # | The item, and where it was listed | What changed | The test |
| --- | --- | --- | --- |
| A1 | At 390 points wide the command `observatory reset-admin` was cut after its hyphen ([[app]], "Known issues"; [[what-comes-after]], "Follow-ups") | `Sentence` in `app/ui/Sentence.tsx` reads the laid-out lines (`onTextLayout`). When a command is whole on none of them, a line break takes the place of the space before it, so the command starts a line (`cutCommands`, `partsWithBreaks`). The command's characters never change. A break holds for the sentence and the window width it was found for | `app/ui/Sentence.test.tsx`: two tests of the two functions in every run, and in a browser "from 320 to 1440 points wide, each command of each sentence is whole on one line", at 14 widths, for every sentence of `wording.ts` with a command. It failed before the fix, at 320 wide. New test entry `app/testing/SentenceProbe.tsx` |
| A2 | Root on a server without a program `sudo` was told to type `sudo` ([[observatory-cli]], "Known issues"; [[the-record]]) | `System::has_sudo` in `crates/observatory-cli/src/system.rs` (a file `sudo` that may be run, in a folder of `PATH`); `needs_sudo` gives root no `sudo` on a machine without one; `sudo_for_root_only` does the same for the hints `systemctl start docker` and `ss -ltnp` in `checks.rs` (`docker_failed`, `port_in_use`) | `root_on_a_machine_without_sudo_is_never_told_to_type_sudo` (`src/checks/tests.rs`), `root_on_a_machine_without_sudo_reads_the_starts_commands_without_it` (`src/start/tests.rs`), `sudo_is_found_only_as_a_file_that_may_be_run_in_a_folder_of_the_path` (`src/system.rs`) |
| A3 | A sign-in whose task panics after the emergency account's passkey passed recorded no `account.emergency_sign_in` event (`crates/observatory-server/src/sign_in.rs`, the path of `Fault::Task`; found by reading the code, on no wiki page) | The task writes that the passkey passed into a cell that `finish` shares with it. The new `in_a_task` records the attempt, with the reason `not_finished`, when the task ends without an answer. The answer stays `internal` | Three unit tests of `in_a_task` in `src/sign_in.rs`: a task that panics after the passkey passed has its attempt recorded; one that panics before records nothing; one that ends with an answer gives it. The recording itself is held by the database tests that already cover a sign-in that did not finish |
| A4 | A date as the value of `listen` gave a sentence that says "map" ([[server-skeleton]], "Follow-ups") | `a_map_in_the_words_of_the_file` in `crates/observatory-server/src/settings.rs`: "date or time" for a date or a time, "table" for a table on one line | `a_map_is_named_by_what_the_file_holds_there`, and four new cases in `a_date_or_a_time_in_the_place_of_a_table_is_refused_with_the_table_that_is_expected` |
| A5 | The two Ctrl-C self-tests of the database script failed when the self-test ran as a background job without job control ([[back-end-gate]], "Known issues") | `take_signals_as_a_terminal_starts_a_command` in `scripts/tests/test_with_test_database.py`: the self-test takes SIGINT and SIGQUIT again when it was started with them ignored | The class `StartedAsABackgroundJob`: one test proves that an ignored signal is handed on, the other that the self-test's programs take both signals |

**What A1 does not do.** A command wider than a whole line still wraps where NSH wraps it, at a space or after a hyphen: a line break inside a command would be copied with it. No command of `wording.ts` is that long. A headless run reports each text as one line, so the rule shows only under `--target web`, which the gate does not run ([[app-tests-in-a-real-browser]]). Two other ways were tried and dropped: NSH 0.7.2 ignores `whitespace-nowrap` on a part of a text, and a view inside the text keeps the command whole but takes it out of the sentence that NSH's accessibility tree reads ([[what-to-report-to-nsh]], gap 10).

**What the browser run found.** After A1, one older test failed under `--target web` and passed headless: "no problem or error of the last answer stays on screen while the server checks the next try" stopped at "Checking…". Fourteen runs with variants of `Sentence.tsx` showed that the failure followed the file's text and not what it does (code equal in effect to the old code failed; the old code with unused functions added passed), that both requests had been sent, and that a press on any button let the delayed answer through. So the stand-in's delayed answer was held back, as a note in that test file already says of longer delays. The test now delays by 200 ms, and passes. The cause in NSH's test runner is not known; [[app-tests-in-a-real-browser]] has the note. The sweep did not run the installed product in a browser afterwards (`scripts/test-install.sh --browser-test` builds the image first), so that a real page shows a real server's answer after this change rests on the app's tests alone.

### Kind B: not provable on this machine

Each is in [[phase-2-open-points]], part 1 or part 5, once.

| # | The item | Source pages |
| --- | --- | --- |
| B1 | x86-64: every run was on arm64 | [[install-proven-on-x86-64]]; the "Owed" lines of 16 work pages; [[deploy]], [[observatory-cli]], [[back-end-gate]] |
| B2 | A real server with a public hostname, and the automatic certificate (step B5) | [[observatory-cli]], [[install-guide]] |
| B3 | A passkey of a real device against the product | [[app]], [[observatory-server]], [[account-screen]], [[passkey-trial-through-nsh]] |
| B4 | Safari and Firefox | [[app]], [[firefox-in-the-first-release]] |
| B5 | CI: three workflows have never run on GitHub's runner; step B4; whether the billing fault still stands | [[ci-paused-on-github]], [[github-actions-startup-failure]], [[deploy]], [[back-end-gate]], [[security-advisories-ci-job]] |
| B6 | The emergency rule in a real install: nothing in phase 2 turns it on | [[app]], [[observatory-server]], [[emergency-rule]] |
| B7 | The host name change through the host tool | [[host-name-change-through-the-host-tool]], [[observatory-cli]] |
| B8 | The screens against screen 18 of the prototype | [[what-comes-after]] |
| B9 | `nsh test app --target web` on Linux. Added to the open-points page | [[app]], [[back-end-gate]] |
| B10 | Safari's rule once the time after a click has run out. Added | [[passkey-trial-through-nsh]] |
| B11 | The measured numbers and observed sentences that step G2's check could not prove. Added | [[observatory-server]], [[observatory-cli]], [[app]], [[deploy]] |
| B12 | The signal self-test that failed once under load. Added; see "Verification" for the runs of this day | [[back-end-gate]], [[emergency-rule]] |
| B13 | A command kept on one line (A1) outside Chromium, and with a screen reader. Added | this page |
| B14 | The wrong reset code under a held lock (C1) was read from the code, not run | [[wrong-reset-code-while-a-reset-holds-the-code]] |
| B15 | The installed product in a browser after A1: the install test with the browser test was not run on this change. Added | this page |

### Kind C: Q's choice

**Added to the open-points page by this sweep (12 items on 3 pages):**

| # | The item | Source | Where the options are |
| --- | --- | --- | --- |
| C1 | A caller whose reset code is wrong gets `passkey_busy` while a reset holds the code's row past the lock wait. A fix changes an answer of the API and touches [[reset-choices]], choice 20 | `src/reset.rs`, read on 2026-12-02 | [[wrong-reset-code-while-a-reset-holds-the-code]] |
| C2 | The test entries in `app/testing/` do not load the app's fonts. NSH refuses the import, also through a link; the one way left is a second copy of font files | [[app]], [[sign-in-screen]] | [[fonts-in-the-app-test-entries]] |
| C3 | The pool logs SQL at `debug`; step D2 did not decide | [[observatory-server]], [[database]], [[sign-in-and-out]] | [[small-choices-left-by-phase-2]], row 1 |
| C4 | A stop signal in the first 2 milliseconds; the fix needs a dependency | [[observatory-server]], [[server-skeleton]] | row 2 |
| C5 | `/favicon.ico` answers 404; the macOS app has the system's icon | [[observatory-server]], [[app]], [[what-comes-after]] | row 3 |
| C6 | `admin prepare` and `admin migrate` print nothing | [[observatory-cli]] | row 4 |
| C7 | Nothing checks the age of the pinned Chromium image | [[deploy]] | row 5 |
| C8 | Used and cancelled reset codes are never removed | [[database]] | row 6 |
| C9 | Sessions that no browser knows, and two events for one emergency sign-in whose commit is under way | [[observatory-server]] | row 7 |
| C10 | Docker calls without a time limit in the database script; the leftover after SIGKILL | [[back-end-gate]], [[database-and-the-gate]] | row 8 |
| C11 | `scripts/tests/.gitignore` repeats an entry; the shell guard refuses to delete it | [[licence-check-in-the-gate]] | row 9 |
| C12 | A replaced recovery code is stored as used | [[database]] | row 10 |

**Listed on the open-points page before this sweep, and checked: each is there once, with a link, and its page states the options (52 items).**

| Count | The items | Where |
| --- | --- | --- |
| 16 | The sixteen pages of proposed choices. They cover, among the known issues: the claim ticket and `busy` ([[claim-choices]]); the ceremony's state in memory ([[first-account-choices]]); no limit on wrong sign-in tries ([[sign-in-choices]]); the time of an answer and a recovery code's first 4 symbols ([[emergency-rule-choices]], choice 29); the passwords' owner and the Docker variants ([[host-tool-choices]]); the unpinned server image ([[images-and-start-choices]]); the second script for the database ([[database-choices]], choice 49); every "Deviations from the plan" line that names a choice | Part 2 |
| 1 | The spec's changes, as a proposal | Part 3, [[spec-changes-after-phase-2]] |
| 9 | [[reset-code-cancelled-after-30-wrong-tries]], [[reset-options-held-by-two-browsers]], [[request-limit-at-the-front]], [[server-image-pinned-by-the-host-tool]], [[firefox-in-the-first-release]], [[logs-lost-at-a-second-install-run]], [[reset-admin-on-an-install-written-before-the-reset-service]], [[browser-test-in-the-gate-or-with-the-install-test]], [[app-tests-in-a-real-browser]] | Part 4, first table |
| 1 | [[first-admin-after-the-claim]]: overtaken by the build; only Q closes a question | Part 4, first table |
| 7 | [[licences-of-the-nsh-runtime]], [[text-spacing-in-nsh]], [[what-to-report-to-nsh]] (now with gaps 10 and 11), [[repository-public-date]], [[first-release-test-process]], [[docker-variants-the-install-supports]], [[local-trial-cookies-shared-across-ports]] | Part 4, second table |
| 7 | [[where-the-reset-code-is-stored]], [[where-the-passkey-ceremony-state-lives]], [[where-sign-in-wrong-tries-are-counted]], [[a-person-acting-in-no-role]] (with "nothing checks that a person holds the role they act in"), [[reading-the-setup-state-is-no-use-of-the-session]], [[install-host-name-after-the-claim]], [[claim-tickets-are-never-removed]] | Part 4, third table |
| 10 | [[refusals-counted-once-an-account-has-two-passkeys]], [[removing-a-person-named-in-the-audit-log]], [[invisible-characters-in-names-and-emails]], [[how-a-server-says-setup-is-finished]], [[when-old-audit-events-are-removed]], [[spec-q20-audit-records-system-logs-traces]], [[when-the-audit-chain-is-sealed]], [[server-route-to-the-internet]], [[spec-q16-one-organisation-per-install]], [[dev-server-for-the-app]] | Part 4, fourth table |
| 1 | The app id `com.example.observatory` | Part 6 |

[[host-name-change-through-the-host-tool]] has nothing to decide, so it is B7 and not counted here. [[firefox-in-the-first-release]] is the choice whether to support Firefox; B4 is the proof that is missing.

### Kind D: no fault after all

**Stale lines, corrected on their pages with the old words kept (17):**

| # | The line | Why it is no fault | Page corrected |
| --- | --- | --- | --- |
| D1 to D6 | "The coordinator fills the three (or four) placeholders above" | Each page's "Verification" holds the results | [[account-screen]], [[emergency-rule]], [[reset-of-the-first-org-admin]], [[sign-in-and-out]], [[sign-in-screen]], [[what-comes-after]] |
| D7 | "`scripts/test-install-in-linux.sh` was last run at `7095c6f`" | The run on `3bfa6df` passed on 2026-12-02 | [[deploy]] |
| D8 | "the crate documentation … still says … four services" | Fixed on 2026-12-01 | [[reset-of-the-first-org-admin]] |
| D9 | "a problem's sentence still runs 165 characters to a line" | Fixed in `9ebd973` | [[what-comes-after]] |
| D10 | "Step G2: `README.md` and the spec's copies" | Done by step G2 | [[what-comes-after]] |
| D11 | "Step E1 builds `GET /api/v1/setup`; until then …" | Done by step E1 | [[app-shell]] |
| D12 | "Step B3 builds the start" | Done by step B3 | [[host-tool]] |
| D13 | "Step F4 builds the sign-in screen" | Done by step F4 | [[account-screen]] |
| D14 | "take F5's screenshots from the packaged app" | Step F5 did | [[sign-in-screen]] |
| D15 | "Step B2: the container file must give the server at least 10 seconds to stop" | Done by step B2 | [[server-skeleton]] |
| D16 | "The faults in code comments that step G2 found and did not fix" | 19 of 20 were fixed that day | [[phase-2-open-points]], part 6 |
| D17 | "Left as it is: root who has no `sudo` program" | Fixed as A2 | [[the-record]] |

**Fixed before this sweep, and recorded so on their pages (not counted again):** every "Fixed on …" bullet of the six "Known issues" sections, and the "Done" lines of the follow-ups. The sweep read each and found none that the code contradicts.

**Deliberate and recorded limits (32).** Each stands on its page as a stated limit, with its reason; none asks for a change.

| # | The limit | Source |
| --- | --- | --- |
| D18 | The HTTP library answers a request it cannot read itself, with an empty body | [[observatory-server]] |
| D19 | `/readyz` answers 503 after a stop only on a connection with a request under way | [[observatory-server]] |
| D20 | At the level `warn` or `error` the `listening` line is not written | [[observatory-server]] |
| D21 | A refused connection is retried without a log line | [[observatory-server]] |
| D22 | The request's id sits inside `span` in a log line | [[observatory-server]] |
| D23 | The server builds for Linux and macOS only | [[observatory-server]] |
| D24 | A request's log line is written before the request ends, which costs speed under load; the last line is lost when nobody reads | [[observatory-server]], [[server-skeleton]] |
| D25 | A named pipe is refused as the settings file; the program needs 16 open files | [[observatory-server]] |
| D26 | A log line in a large function can pass the limit for a stack frame; the fix is a small function | [[observatory-server]], [[database-and-the-gate]] |
| D27 | `serve --local` has no database, so the API answers `not_ready` | [[observatory-server]] |
| D28 | A flood of tries delays the rightful person's try; a setup code can be used up with 30 wrong tries, by Q's decision | [[observatory-server]], [[setup-code-wrong-try-limit]] |
| D29 | The bytes of a request that the HTTP library holds are not wiped | [[observatory-server]], [[claim-choices]] |
| D30 | The audit log is silent about refused emergency sign-ins beyond 10 in 24 hours, by Q's decision | [[observatory-server]], [[emergency-rule-and-reset-decisions]] |
| D31 | The page's cache relies on each file's etag and time | [[observatory-server]], [[deploy]] |
| D32 | `audit::read_after` is no reader for a live log; event ids have gaps | [[observatory-server]], [[database]] |
| D33 | "No secret in an audit event" rests on review as well as on the types | [[observatory-server]] |
| D34 | The three examples that must not compile name no error code: the pinned rustdoc checks none | [[observatory-server]] |
| D35 | The comments of migrations 1 and 2 are out of date; a migration that has run cannot be edited | [[database]], [[audit-log]], [[the-record]] |
| D36 | A database before migration 4 cannot tell its versions; a superuser with `replica` skips the foreign keys; the owner can change the audit log's definition | [[database]] |
| D37 | Migration 2 rewrote two tables under a lock; a later one must not | [[database]], [[audit-log]] |
| D38 | `REINDEX` after a major upgrade; `prepare` on a shared server; the verifier in `pg_authid`; no extension may be loaded | [[database]] |
| D39 | A password with a newline at its end is refused; a recovery code is found without an index on the salt; a passkey from before D1 would have no host | [[database]] |
| D40 | Fields of the spec's records that phase 3 adds: "invited by" and "end date" | [[database]] |
| D41 | The database script needs `python3`; inside a container it needs Docker's default network | [[back-end-gate]] |
| D42 | The Linux gate's container sometimes cannot resolve a name: a fault of Docker's name service on this machine | [[back-end-gate]] |
| D43 | The gate needs Docker, Compose, the Caddy image and `nsh`; the Linux check catches what the Mac cannot | [[back-end-gate]] |
| D44 | Two flaky tests, each fixed when found (the host tool's port, the 31 wrong tries) | [[back-end-gate]], [[host-tool]] |
| D45 | On Docker Desktop any user inside a container can read the passwords: a trial is a trial | [[observatory-cli]] |
| D46 | The tool cannot tell whether the hostname leads to this server, and checks no signature of the company's certificate | [[observatory-cli]] |
| D47 | No public download yet | [[observatory-cli]], [[repository-public-date]] |
| D48 | Two known limits of the licence check: a crate that offers MPL-2.0 beside another licence, and trust in what a crate states | [[licence-check-in-the-gate]] |
| D49 | Notes for phase 3 that its plan carries: `recovery::make_set`, the browser test's search for recovery codes (step G1 of [[keys-and-sign-in]]), what `later_refusals_not_recorded` means on a later screen | [[emergency-rule]], [[browser-test-of-the-install]] |

**Open questions that are not phase 2's.** Twelve open question pages belong to the plan of phase 3 ([[keys-and-sign-in]]) and are listed there, and the 33 `spec-q` pages are the spec's register. The sweep left both sets as they are.

## Changes

Code, each with its test:

| File | Change |
| --- | --- |
| `app/ui/Sentence.tsx` | `cutCommands`, `partsWithBreaks`, the prop `onLines`; a command stays on one line |
| `app/ui/Sentence.test.tsx` (new), `app/testing/SentenceProbe.tsx` (new) | The tests of A1, and their test entry |
| `app/setup/SetupCodeScreen.test.tsx` | Two tests changed. A second one delays an answer by 200 ms, was 400: see "What the browser run found" below. The first: one test compared a shown sentence with its exact spaces. In a browser the space before a command can now be a line break, so the test compares with each run of spaces as one, as the tests of the sign-in already did |
| `crates/observatory-cli/src/system.rs` | `System::has_sudo`, `sudo_in`, `sudo_for_root_only`; `needs_sudo` asks for the program |
| `crates/observatory-cli/src/checks.rs` | `docker_failed` and `port_in_use` take the machine, and name `sudo` only where it helps |
| `crates/observatory-cli/src/fake.rs`, `src/checks/tests.rs`, `src/start/tests.rs` | `FakeSystem::without_sudo`, and the tests of A2 |
| `crates/observatory-server/src/sign_in.rs` | `in_a_task`, `note_that_it_passed`; the passed passkey is shared with `finish` |
| `crates/observatory-server/src/settings.rs` | `a_map_in_the_words_of_the_file` |
| `scripts/tests/test_with_test_database.py` | `take_signals_as_a_terminal_starts_a_command`, the class `StartedAsABackgroundJob` |

Wiki: this page; three new questions ([[wrong-reset-code-while-a-reset-holds-the-code]], [[fonts-in-the-app-test-entries]], [[small-choices-left-by-phase-2]]); [[phase-2-open-points]] (three lines in part 4, six in part 5, a correction in part 6, a part 8); the six component pages; [[what-to-report-to-nsh]] (gaps 10 and 11); the work pages named under kind D; `_index.md` and `_log.md`. Outside the wiki: `CLAUDE.md`, two sentences in "Wording" on the command's line.

Changes that the brief did not name: A4 and A5 (found on wiki pages, not in the brief's examples); the two hints `systemctl start docker` and `ss -ltnp` in A2; the correction of part 6 of the open-points page.

## Verification

All on Q's Mac (arm64) on 2026-12-02, on the working tree of the branch `phase-2-leftovers`, after the last change to code.

- **`nsh check app`:** passed.
- **`nsh test app`** (headless): 515 tests in 17 files, all passed (was 510 in 16).
- **`nsh test app --target web`** (Chromium): 515 passed, none failed, in 11 minutes 17 seconds. That run includes each test file of an app file that changed: `app/ui/Sentence.test.tsx` (5 tests) and `app/setup/SetupCodeScreen.test.tsx`. The run before it, on an earlier state of the same change, had failed in two tests of `SetupCodeScreen.test.tsx`; "What the browser run found" above says why and what was changed.
- **`./scripts/lint.sh`:** "The gate passed." 769 cargo tests (185, 4, 3, 208, 24, 250, 30, 1, 4, 9, 33, 14, 1 and 3 per file), 20 in the step of the generated types, 515 app tests, and 305 self-tests of the scripts (was 303).
- **`./scripts/gate-in-linux.sh`:** "The gate passed." at the first run, in an `ubuntu:24.04` container on Linux for arm64, with the same counts. The container resolved every name this time. The signal self-test that failed once under load on 2026-12-01 (B12) passed in both gates, while a browser run of the app's tests used the machine.
- **Each fix was seen to fail first, or to be able to fail:** A1's browser test failed at 320 points wide before the fix was right; A2's start test failed once on its own folder's name, which held "sudo"; A3's and A4's tests name functions that did not exist before; A5's first test proves the cause.
- **Not run:** `deploy/build.sh`, the install test and its browser test (B15); any x86-64 run; Safari and Firefox; the advisories check, because no dependency changed. C1 was read from the code and not run (B14).

## Deviations from the plan

The plan has no step for this work; Q's rule for the repository asked for it.

- **Two of the brief's examples were not fixed.** The wrong reset code under a held lock (C1) and the fonts of the test entries (C2) each turned out to need a choice that is Q's, so each is a question with its options.
- **A1 does not make a very long command scroll or wrap only between its words.** NSH 0.7.2 gives no way to forbid a break after a hyphen inside a text without changing the text or what a screen reader is given. No such command exists.
- **`docs/README.md`, `README.md`, `PRODUCT.md` and `CLAUDE.md`** were checked in spots (the files of `docs/`, the counts of screens, the commands, the state of the steps), not line by line. No statement was found that the code contradicts.

## Follow-ups

- Q answers the three new questions, with the rest of [[phase-2-open-points]].
- When NSH takes `whitespace-nowrap` on a part of a text ([[what-to-report-to-nsh]], gap 10), `Sentence` can drop its reading of the lines.
- If Q moves the app's tests into a browser run of the gate ([[app-tests-in-a-real-browser]]), `app/ui/Sentence.test.tsx` is then proven at each gate; today a person runs `nsh test app/ui/Sentence.test.tsx --target web`.
