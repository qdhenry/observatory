---
title: "Phase 2: what waits for Q"
type: doc
project: observatory
category: reference
status: current
owner: Q
covers:
  - wiki/plans/install-and-claim.md
  - wiki/decisions/
  - wiki/questions/
created: 2026-12-02
updated: 2026-12-03
sources:
  - wiki/plans/install-and-claim.md
  - wiki/_index.md
  - docs/proposals/spec-changes-after-phase-2/README.md
related:
  - "[[keys-and-sign-in-decisions]]"
  - "[[the-record]]"
  - "[[fonts-in-the-app-test-entries]]"
  - "[[small-choices-left-by-phase-2]]"
  - "[[wrong-reset-code-while-a-reset-holds-the-code]]"
  - "[[phase-2-leftovers]]"
  - "[[a-person-acting-in-no-role]]"
  - "[[account-screen-choices]]"
  - "[[app]]"
  - "[[app-shell-choices]]"
  - "[[app-tests-in-a-real-browser]]"
  - "[[audit-log-choices]]"
  - "[[back-end-gate]]"
  - "[[browser-test-choices]]"
  - "[[browser-test-in-the-gate-or-with-the-install-test]]"
  - "[[claim-choices]]"
  - "[[claim-tickets-are-never-removed]]"
  - "[[database]]"
  - "[[database-choices]]"
  - "[[dev-server-for-the-app]]"
  - "[[docker-variants-the-install-supports]]"
  - "[[emergency-rule-choices]]"
  - "[[firefox-in-the-first-release]]"
  - "[[first-account-choices]]"
  - "[[first-admin-after-the-claim]]"
  - "[[first-release-test-process]]"
  - "[[github-actions-startup-failure]]"
  - "[[host-name-change-through-the-host-tool]]"
  - "[[host-tool-choices]]"
  - "[[how-a-server-says-setup-is-finished]]"
  - "[[images-and-start-choices]]"
  - "[[install-host-name-after-the-claim]]"
  - "[[invisible-characters-in-names-and-emails]]"
  - "[[licences-of-the-nsh-runtime]]"
  - "[[local-trial-cookies-shared-across-ports]]"
  - "[[logs-lost-at-a-second-install-run]]"
  - "[[observatory-cli]]"
  - "[[observatory-server]]"
  - "[[passkey-trial-through-nsh]]"
  - "[[reading-the-setup-state-is-no-use-of-the-session]]"
  - "[[refusals-counted-once-an-account-has-two-passkeys]]"
  - "[[removing-a-person-named-in-the-audit-log]]"
  - "[[repository-public-date]]"
  - "[[request-limit-at-the-front]]"
  - "[[reset-admin-on-an-install-written-before-the-reset-service]]"
  - "[[reset-choices]]"
  - "[[reset-code-cancelled-after-30-wrong-tries]]"
  - "[[reset-options-held-by-two-browsers]]"
  - "[[server-image-pinned-by-the-host-tool]]"
  - "[[server-route-to-the-internet]]"
  - "[[setup-code-screen-choices]]"
  - "[[setup-state-choices]]"
  - "[[sign-in-choices]]"
  - "[[sign-in-screen-choices]]"
  - "[[spec-q16-one-organisation-per-install]]"
  - "[[spec-q20-audit-records-system-logs-traces]]"
  - "[[text-spacing-in-nsh]]"
  - "[[what-comes-after]]"
  - "[[what-comes-after-choices]]"
  - "[[what-to-report-to-nsh]]"
  - "[[when-old-audit-events-are-removed]]"
  - "[[when-the-audit-chain-is-sealed]]"
  - "[[where-sign-in-wrong-tries-are-counted]]"
  - "[[where-the-passkey-ceremony-state-lives]]"
  - "[[where-the-reset-code-is-stored]]"
  - "[[install-and-claim]]"
  - "[[onboarding-flow]]"
  - "[[install-guide]]"
  - "[[spec-changes-after-phase-2]]"
  - "[[ci-paused-on-github]]"
  - "[[install-proven-on-x86-64]]"
  - "[[keys-and-sign-in]]"
  - "[[phase-2-choices-that-phase-3-builds-on]]"
  - "[[interviews]]"
  - "[[checklist-records-and-sample-unit]]"
tags:
  - first-release
  - review
---

## Purpose

This page is for Q. It gathers everything of phase 2 ([[install-and-claim]]) that waits for a person: two steps, sixteen pages of choices, the open questions, and what is not proven. Each line has a link and says what Q must do or decide. It was written on 2026-12-02, when every step but B4 and B5 was done.

## Content

### 1. Two steps need something from Q

| Step | What it is | What it needs from Q |
| --- | --- | --- |
| B4 | The install test in CI. The workflow `.github/workflows/install.yml` exists and has never run | Turn CI on again. It is switched off in GitHub's settings by Q's decision of 2026-11-28. [[ci-paused-on-github]] has the three commands. If the account's billing fault of 2026-11-28 still stands, clear it first ([[github-actions-startup-failure]]); nobody has checked it since. The first run is also the first run of the install on x86-64, and may take up to 60 minutes |
| B5 | The install on a real server, once with the automatic certificate and once with the company's own | A Linux server with a public hostname, for about 30 minutes. [[install-guide]] has the steps. An x86-64 server also settles [[install-proven-on-x86-64]]. **Deferred by Q on 2026-12-03**: skipped for now, not done ([[keys-and-sign-in-decisions]], decision 16) |

Phase 2 is not finished until both are done. [[onboarding-flow]] records it so.

Added on 2026-12-03: Q decided both for now. CI stays off, so B4 waits ([[ci-paused-on-github]]); and B5 is deferred: Q said to skip it for now. Neither is done. Phase 3 starts without them, and proves on a local install only what it meant to prove on B5's server ([[keys-and-sign-in-decisions]], decisions 15 and 16).

### 2. Sixteen pages of choices wait for review

Each page has the status `proposed`. Agents made these choices while they built; only Q accepts them. By the counts in `wiki/_index.md` they hold 722 rows, some of which are Q's own decisions already. The order below puts first what a person outside the team can feel.

| Page | Step | Rows | Start with |
| --- | --- | --- | --- |
| [[reset-choices]] | D4 | 47 | A reset starts no session (13); the 30th wrong try cancels the code (17 to 19); rename, then reset (37, 38) |
| [[sign-in-choices]] | D2 | 52 | No limit on wrong tries, 10 recorded refusals in 24 hours (36 to 38); one error code for every failure (47) |
| [[emergency-rule-choices]] | D3 | 40 | The passkey is used a second time with the code (20); the form of a recovery code |
| [[first-account-choices]] | D1 | 56 | The passkey rules (8, 9, 12); the state in the server's memory (24); the host is fixed at the claim (4) |
| [[claim-choices]] | C1, C2 | 50 | The claim ticket (18 to 21); the address checks (27, 28); `busy` (11 to 13) |
| [[host-tool-choices]] | B1, B2 | 49 | The password files belong to the server's user, not to root (29); the Docker variants refused |
| [[images-and-start-choices]] | B3 | 53 | The server's image is not pinned; the licence file's stated limits |
| [[setup-state-choices]] | E1 | 39 | Reading the setup state is no use of the session (9) |
| [[audit-log-choices]] | A5 | 40 | No free text in an event's details |
| [[database-choices]] | A4 | 60 | One organisation per install |
| [[sign-in-screen-choices]] | F4 | 53 | The reset opens in the sign-in's place; a checked code goes stale after 5 minutes |
| [[account-screen-choices]] | F3 | 46 | The button is never disabled; typed fields kept 15 minutes |
| [[setup-code-screen-choices]] | F2 | 32 | No list of setup's steps; "Try again" only where it can help |
| [[what-comes-after-choices]] | F5 | 30 | The words of the page after step 2 (1 to 9); the desktop notice names no address (15 to 19) |
| [[app-shell-choices]] | F1 | 37 | The theme tokens' place; the fonts are Q's decision already |
| [[browser-test-choices]] | G1 | 38 | The test is one Python script with no dependency; what it searches |

The plan asked for the pages of steps A4 to F1 to be reviewed "before step D". Step D was built without that review. Nothing was built against a rejected choice, because none was rejected; a rejection now means a change to code that exists.

### 3. The spec

[[spec-changes-after-phase-2]] points to one proposal: each place where the build differs from the spec, with the present words, the proposed words, and whether the choice behind it is accepted. Q accepts or rejects each row. Review the choices pages first: most rows rest on them.

### 4. Open questions, ranked by what they block

**They stand between phase 2 and a company's real install.** Decide these before anyone outside the team installs.

| Question | One line | Q decides |
| --- | --- | --- |
| [[install-proven-on-x86-64]] | Every run so far was on arm64 | Nothing to decide: B4 or B5 settles it |
| [[host-name-change-through-the-host-tool]] | Rename-then-reset is proven on the server only | Have it run once on the server of B5 |
| [[reset-code-cancelled-after-30-wrong-tries]] | A stranger can use up each reset code with 30 requests, and can see when one is open | Whether the cancel stays, and whether the two answers stay different |
| [[reset-options-held-by-two-browsers]] | Two pages can leave a device with a passkey that the server did not store | Whether the stated limit is enough |
| [[request-limit-at-the-front]] | The https front limits no client's requests | Whether it should, and where |
| [[server-image-pinned-by-the-host-tool]] | Someone who replaces the images file and its checksums gets another server installed | Whether the tool pins the server's image |
| [[firefox-in-the-first-release]] | Firefox was never tried | Whether the first release supports it |
| [[logs-lost-at-a-second-install-run]] | A second install run removes the containers' earlier logs | Whether the install keeps them |
| [[reset-admin-on-an-install-written-before-the-reset-service]] | `reset-admin` on older files fails with Docker's reason and no fix | Whether the tool checks first |
| [[browser-test-in-the-gate-or-with-the-install-test]] | Nothing runs the browser test unless a person does, while CI is off | Where it runs |
| [[app-tests-in-a-real-browser]] | Two real faults reached `main` unseen by the headless tests | Whether the gate runs the app's tests in a browser |
| [[first-admin-after-the-claim]] | Overtaken by the build | Close it, or say what must still be said to a person |
| [[wrong-reset-code-while-a-reset-holds-the-code]] | A caller with a wrong reset code gets `passkey_busy` while a reset holds the code's row past the lock wait, against the module's own documentation. Added on 2026-12-02 | Which of three answers such a caller gets |

**They stand before the first release.**

| Question | One line | Q decides |
| --- | --- | --- |
| [[licences-of-the-nsh-runtime]] | The licence file cannot cover what NSH's browser runtime holds | Who asks NSH, and what ships until then |
| [[text-spacing-in-nsh]] | WCAG 2.2's text spacing is not met, and the app cannot fix it | How to record it, and what to ask of NSH |
| [[what-to-report-to-nsh]] | NSH's gaps in one list | Who sends it |
| [[repository-public-date]] | No public download until the repository is public | The date |
| [[first-release-test-process]] | No process is named for our own test | The process |
| [[docker-variants-the-install-supports]] | Rootless Docker, remapped ids and the snap package are refused | Whether that stays |
| [[local-trial-cookies-shared-across-ports]] | Other programs on `localhost` can read a trial's cookies | Whether the install warns |
| [[small-choices-left-by-phase-2]] | Ten small limits on the component pages that nobody had asked Q about: SQL in the `debug` log, a stop signal in the first 2 milliseconds, `/favicon.ico`, silent `prepare` and `migrate`, the Chromium pin's age, reset codes never removed, sessions no browser knows, Docker calls without a time limit, a doubled `.gitignore`, replaced recovery codes. Added on 2026-12-02 | Each row: change it, or keep it as a stated limit |
| [[fonts-in-the-app-test-entries]] | The app's test entries show the system's font, and NSH refuses the import that would load the app's. Added on 2026-12-02 | Copy the font files, ask NSH, or leave it |

**Built as a proposal; accepting the choices page closes them.**

| Question | Closed by accepting |
| --- | --- |
| [[where-the-reset-code-is-stored]] | [[reset-choices]], choices 2 to 8 |
| [[where-the-passkey-ceremony-state-lives]] | [[first-account-choices]], choice 24; [[reset-choices]], choices 22 to 24 |
| [[where-sign-in-wrong-tries-are-counted]] | [[sign-in-choices]], choices 36 to 40 |
| [[a-person-acting-in-no-role]] | The events of D1 to D4 as built |
| [[reading-the-setup-state-is-no-use-of-the-session]] | [[setup-state-choices]], choice 9 |
| [[install-host-name-after-the-claim]] | [[reset-choices]], choices 37 and 38, once the run above is done |
| [[claim-tickets-are-never-removed]] | [[claim-choices]], choice 21 |

**They concern phase 3 or later, and block nothing now.**

| Question | Concerns |
| --- | --- |
| [[refusals-counted-once-an-account-has-two-passkeys]] | The step that first gives an account a second passkey |
| [[removing-a-person-named-in-the-audit-log]] | End dates of local accounts |
| [[invisible-characters-in-names-and-emails]] | Invites |
| [[how-a-server-says-setup-is-finished]] | The phase that builds the last step of setup |
| [[when-old-audit-events-are-removed]], [[spec-q20-audit-records-system-logs-traces]] | How long records are kept |
| [[when-the-audit-chain-is-sealed]] | Feature G8 |
| [[server-route-to-the-internet]] | The phase that first calls an AI model. Answered by Q on 2026-12-03 for phase 3 ([[keys-and-sign-in-decisions]], decision 6) |
| [[spec-q16-one-organisation-per-install]] | The tables, if the answer is "no" |
| [[dev-server-for-the-app]] | Hot reload against a real server |

### 5. What is not proven

| Not proven | Why | What proves it |
| --- | --- | --- |
| x86-64 | Q's Mac is arm64; an x86-64 container there runs under an emulator | B4 or B5 |
| A real server with a public hostname | No install has run on one. The automatic certificate was never asked for | B5, deferred by Q on 2026-12-03 |
| A passkey of a real device, against the product | Every passkey sent to the product came from a software or virtual authenticator. Q's Touch ID trial of 2026-11-29 used a trial page ([[passkey-trial-through-nsh]]) | Q does steps 1 and 2 of [[install-guide]] by hand, on a trial or on the server of B5 |
| Safari and Firefox | The product was driven in Chromium only | The same, in each browser |
| CI | Switched off by Q's decision; three workflows wait | B4 |
| The emergency rule in a real install | Nothing in phase 2 turns it on or hands out codes | Phase 3 |
| The host name change through the host tool | Never run | The run named in part 4 |
| The screens against screen 18 of the prototype | Step F5 measured 140 shots, and recorded no shot-by-shot comparison ([[what-comes-after]]) | Q looks at the screens |
| `nsh test app --target web` on Linux | It needs a Chrome, and was run on the Mac only ([[app]], [[back-end-gate]]). Added on 2026-12-02 | One run in a Linux container or on CI's runner, once [[app-tests-in-a-real-browser]] is decided |
| Safari's rule once the time after a click has run out | The trial of step A2 did not try it ([[passkey-trial-through-nsh]]). It matters only if a screen cannot call the page at once from the press. Added on 2026-12-02 | The same hand run as for Safari above, with a wait before the passkey prompt |
| The installed product in a browser after the fix of 2026-12-02 to the app's sentences | The install test with the browser test was not run on that change; the app's own tests passed in Chromium ([[phase-2-leftovers]]). Added on 2026-12-02 | `scripts/test-install.sh --browser-test`, about 20 minutes with the build |
| A command kept on one line, outside Chromium | The fix of 2026-12-02 was proven in Chromium, from 320 to 1440 points wide ([[phase-2-leftovers]]). Safari and Firefox were not tried, and no screen reader was used | The same hand run, at a phone's width |
| The measured numbers and the observed sentences on the component pages | Step G2 read the code and ran nothing; each page lists under "Known issues" what its check could not prove ([[observatory-server]], [[observatory-cli]], [[app]], [[deploy]]). The gate of 2026-12-02 proves the tests and their counts only. Added on 2026-12-02 | A run of `scripts/test-install.sh --browser-test`, and a load test for the server's numbers |
| The signal self-test that failed once under load | `test_ctrl_backslash_which_reaches_the_script_and_the_command` failed once on 2026-12-01 on a busy machine ([[back-end-gate]]). [[phase-2-leftovers]] says whether it came back in the runs of 2026-12-02. Added on 2026-12-02 | More runs on a quiet machine; a failure there is a defect of the script or of the test's limit |

### 6. Small things that are Q's

- The app id in `app/nsh.json` is still the generated `com.example.observatory`. Set the real one before the app is packaged for release (`PRODUCT.md`, "Not decided").
- The faults in code comments that step G2 found and did not fix, because the record changes no code. They are listed under "Known issues" on [[observatory-server]], [[observatory-cli]], [[app]], [[database]] and [[back-end-gate]], and in the log entry of 2026-12-02. Corrected on 2026-12-02: 19 of the 20 were fixed later that day ([[the-record]]). The one left is the comment of migration 2, which cannot be edited: a migration that has run stays as it is. Nothing here waits for Q.

### 7. Phase 3 is planned, as a draft (approved since 2026-12-03)

Added on 2026-12-02. The plan of phase 3 is [[keys-and-sign-in]], a draft that waits for Q. Since 2026-12-03 it is approved: Q answered its eight questions and approved it the same day ([[keys-and-sign-in-decisions]]). [[request-limit-at-the-front]] is still open; [[server-route-to-the-internet]] is answered. Was "a draft that waits for Q" until 2026-12-03. Its step P0 lists what Q does before building starts. It asks which of the sixteen pages of part 2 to accept first ([[phase-2-choices-that-phase-3-builds-on]]), and it makes two questions of part 4 pressing: [[request-limit-at-the-front]] and [[server-route-to-the-internet]].

### 8. The sweep of the leftovers

Added on 2026-12-02. [[phase-2-leftovers]] sorts every known issue, follow-up and open question of phase 2 into four kinds: fixed now, not provable on this machine, Q's choice, and no fault after all. It fixed five and changed no answer of the API, no sentence in the app, no migration and no dependency. What it added to this page: three lines in part 4 ([[wrong-reset-code-while-a-reset-holds-the-code]], [[small-choices-left-by-phase-2]], [[fonts-in-the-app-test-entries]]), six lines in part 5, and the correction in part 6.
