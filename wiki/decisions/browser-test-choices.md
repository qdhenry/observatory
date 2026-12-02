---
title: "The browser test of the installed product: choices made in step G1"
type: decision
project: observatory
status: proposed
decided-date:
decided-by:
supersedes:
created: 2026-12-02
updated: 2026-12-02
sources:
  - scripts/browser_test.py
  - scripts/tests/test_browser_test.py
  - scripts/test-install.sh
  - scripts/test-install-in-linux.sh
  - scripts/lint.sh
  - .github/workflows/install.yml
  - git show 0abe38a
  - git show 7095c6f
  - git show 3bfa6df
related:
  - "[[phase-2-open-points]]"
  - "[[install-and-claim]]"
  - "[[browser-test-of-the-install]]"
  - "[[logs-lost-at-a-second-install-run]]"
  - "[[browser-test-in-the-gate-or-with-the-install-test]]"
  - "[[ci-paused-on-github]]"
  - "[[install-proven-on-x86-64]]"
  - "[[app-tests-in-a-real-browser]]"
  - "[[images-and-start-choices]]"
  - "[[reset-choices]]"
  - "[[sign-in-screen-choices]]"
  - "[[what-comes-after-choices]]"
  - "[[deploy]]"
  - "[[back-end-gate]]"
  - "[[app]]"
  - "[[docker-variants-the-install-supports]]"
  - "[[keys-and-sign-in]]"
  - "[[phase-2-choices-that-phase-3-builds-on]]"
tags:
  - install
  - testing
  - browser
  - secrets
  - phase-2
---

## Context

Step G1 of [[install-and-claim]] asks for a browser test of the installed product: claim, create the account with a virtual passkey, close and reopen at each point, sign out, sign in, try a second claim, and reset; then search the logs for the code and the session token. Earlier work fixes the frame:

- The plan's notes at G1, written as steps A4 to F5 were built, name the fields and buttons to press, the values to search for, and Docker's log files of the one-off containers.
- **Q's decision, accepted** ([[ci-paused-on-github]]): CI on GitHub is off. A step whose check names CI is checked locally, in an `ubuntu:24.04` container where it needs Linux.
- [[reset-choices]], proposed: the reset code is printed by a one-off container that logs nowhere.
- [[images-and-start-choices]], proposed: the install test, which builds the files and installs a local trial.
- The repository has Rust, Python scripts and NSH. It has no Node toolchain.

Claude made the choices below while building the step on 2026-12-01 ([[browser-test-of-the-install]]). One agent built it; a cold review then asked whether the test proves what it claims. The fixes for the review's eight gaps are in `7095c6f`, and the rows they touch say what changed. Every row is proposed until Q accepts it.

### How to review

The choices are in six groups, one per sitting (five until 2026-12-02). Each row names the option not taken and why. Where the code gives no reason, the row says "Claude's reading".

| Sitting | Group | Choices |
| --- | --- | --- |
| 1 | The tool and the browser | 1 to 9 |
| 2 | The paths | 10 to 16 |
| 3 | The search | 17 to 27 |
| 4 | The test's own handling of secrets | 28 to 31 |
| 5 | Where the test runs | 32 to 35 |
| 6 | Added on 2026-12-02, after the record found three gaps | 36 to 38 |

## Decision

### 1. The tool and the browser

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 1 | **The test is one Python script that uses the standard library alone.** It speaks the DevTools protocol with Chromium through the browser's two pipes (`--remote-debugging-pipe`): JSON messages, each ended by a zero byte. So it has no dependency, no WebSocket code and no open port | Playwright or another driver: the repository has no Node toolchain, and adding one is a larger decision than this step. The protocol over a WebSocket: Python's standard library has no WebSocket client, and a port could be reached by other programs of the machine |
| 2 | `--browser auto`, the default, takes the browser that `OBSERVATORY_BROWSER` names, or else a Chrome or Chromium of the machine. It runs headless, with a profile of its own in a temporary folder, which the test removes | Download a browser when none is found: Claude's reading: it would be a download that nobody pinned |
| 3 | **`--browser docker` runs the image `chromedp/headless-shell`, version 159.0.8154.34, pinned by the digest of its list of platforms** (x86-64 and arm64). The image is MIT, and Chromium is BSD-3-Clause. The workflow uses it | The runner's own Chrome: it changes with the runner. A Chromium package: Ubuntu 24.04 has no Chromium that is not a snap. Claude's reading, for Q to confirm: the image is a tool of the test and no part of what ships, so the licence list for dependencies and the shipped licence file do not concern it |
| 4 | The browser's container has Chromium's sandbox off, because the sandbox needs rights that a container does not have. The container stands in for it: no capability, no new privileges, a user who is not root, and a file system that cannot be written but for `/tmp`. Its log driver is `none`: what it writes is the protocol, with every code and cookie of the run. It is on the machine's network, where the trial's port is | A log: Docker would keep the run's secrets in a log file. A network of its own: the trial listens on the machine |
| 5 | With no browser, the install test fails before the build, which takes minutes. The sentence says to install Chromium, to name a browser, or to pass `--browser docker` (`--check-browser`) | Fail at step 8: the person would wait for the build first |
| 6 | The test finds each field and button in the browser's accessibility tree, by its role and its name | A test id or a CSS selector: the test would not hold the accessible names |
| 7 | **A button is pressed once**, with one click of the mouse in its middle. At step 2 the test leaves the last field with the Tab key and waits for the passkey's options before it presses. Changed after the review: the first version pressed again until something happened, which hid a press that did nothing; the cause was the test's own click, which left the field | Press until it works: a real defect of a button would pass |
| 8 | The passkey is a virtual authenticator of the browser: CTAP 2, internal, with resident keys and user verification, as the plan's note of step D1 says. A page's authenticator ends with the page, so the test keeps its passkeys and gives them to the next page | A passkey of a real device: no test can press it |
| 9 | The test waits at most 45 seconds for a screen or an answer. A wait for an answer counts only requests made after a mark that the test set before its press. Added after the review, which found that a wait could match an older answer | A fixed sleep: Claude's reading: slow, and still not sure |

### 2. The paths

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 10 | "Closed and opened again" closes the page and opens a new page of the same browser, which keeps its cookies. A page is closed only once its requests have ended and their answers are read; added after the review, which found that the cookies and challenges of a page that closed early were never collected | Quit the browser and start it again: Claude's reading: a new page of the same browser is what a person's closed and reopened tab is. A browser that is quit and started again was not tried |
| 11 | A person counts as signed in when the page has the button "Sign out" and the text "Signed in as" followed by the typed name and work email, and `GET /api/v1/me` gives them, the company and the role `org_admin`. The test asserts on no title and no row of the vault's page, as the plan's note of step F5 asks. Changed after the review: the first version matched the first three words only | The page's title: its words change when a later phase builds the vault |
| 12 | The second claim comes from a second browser without cookies: the app must land on the sign-in, the old code must answer `already_claimed`, and `observatory setup-code` must refuse and name `reset-admin` | The first browser: it holds the session, and would not show what a stranger sees |
| 13 | **The session from before the reset is a live sign-in in a third browser**, with a copy of the passkey. After the reset its open page must be signed out, and its copy of the old passkey must be refused with `sign_in_refused` | A stored cookie sent by hand: Claude's reading: a live page is what a second device is, and it proves the old passkey too |
| 14 | The page is closed and opened again twice around the reset: after the code is checked, and after the new passkey is made. After the first, the app shows the sign-in, and the code is typed and checked again: the reset's screen keeps a checked code in the page's memory only ([[sign-in-screen-choices]]). Added at the review's request | Leave the reset out of the close and reopen: the plan says "at each point" |
| 15 | With the images file, the test runs `observatory install --rewrite-files` a second time, as for an upgrade. It must say that the install is claimed already, print no code, and leave the browser signed in | Leave it out: the one-off `admin` containers would run only before any secret exists (choice 19) |
| 16 | What the test types at step 2 is made up, and no secret: a name, a work email at `northwind.example` and a company name | - |

### 3. The search

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 17 | The values: the setup code and the reset code; every session cookie's and claim ticket's value, its bytes and its SHA-256 digest, which is what the database holds; every value of the cookie of a sign-in's options, with its state and its signature; every challenge; every credential id. Bytes are searched in base64 of both alphabets and in hex of both cases. A form shorter than 8 characters is left out | The plan's two values alone: the plan's notes at G1 added the others step by step |
| 18 | The run must have seen exactly one setup code, one reset code, one claim ticket, four sessions and two credential ids, and at least one cookie of options and one challenge for each answer that the test waited for | No count: a value that the test never collected would never be searched for. Exact counts of options: the app also asks for them by itself, so their number depends on the timing |
| 19 | **The secrets are searched twice**: after the reset, and after the second run of the install. The second run makes every container anew, and their logs with them, so the first search must come before it. The second search covers the two one-off `admin` containers, which then run while the secrets are known | One search at the end: the logs of the claim, the sign-ins and the reset would be gone ([[logs-lost-at-a-second-install-run]]) |
| 20 | **A helper container copies Docker's files of the install's one-off containers before Docker removes them.** It mounts Docker's containers folder read-only, looks 20 times a second, and leaves the containers of every other Compose project alone. It runs as root with one capability, the right to read any file, with no network and a file system that cannot be written but for its spool in memory. It uses the database's image, which the machine already has | Read Docker's folder from the test: only root on the machine can. `docker logs`: a one-off container is gone when the command ends. The image: Claude's reading: it needs no download, and has bash and tar |
| 21 | A place that cannot be read fails the test. Changed after the review: the first version counted such a place as clean | Skip it: a place that was not read is not a clean place |
| 22 | **For each kind of place the test proves that the search can find a text there.** Where a text from outside can reach the place, it plants a harmless random marker: the path of a request for the server's log, and an unknown command for the log file of a one-off container. Where none can, it asks for a text that must be there, and says why: the words of the database's probe, the address in `install.toml`, and the events of the run in the audit log. Added after the review: the first version planted a marker in the server's log only | A marker everywhere: a probe prints only its own words, only the install writes into its folder, and an audit event holds no free text |
| 23 | The second marker comes from a run of the service `admin` with the marker as a command that the program does not know. That run is the test's own, and no path of the host tool | The host tool's own `admin` runs: they print nothing when all is well, so they cannot carry a marker |
| 24 | The health check results are read right after each moment that a secret passed, and again at the search, because Docker keeps only the last five results of a container | One reading at the end: the database's five results span about 25 seconds |
| 25 | The files of the install's folder are searched but for the folder `secrets/`, which holds the documented secrets: the passwords | Search it too: it holds the install's passwords, which are secrets by design, and none of the run's values belongs there |
| 26 | The audit log is read through the database's container, with `psql` as the superuser, in a transaction that cannot write | A connection from the test: the database publishes no port |
| 27 | An answer of the API whose body the test cannot read fails the test | Go on: a challenge in it would never be searched for |

### 4. The test's own handling of secrets

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 28 | **The setup code reaches the test on standard input, never on a command line.** No option of the test takes a code, and no command that the test runs names one. A self-test holds both | An option `--setup-code`: every user of a machine can read the command line of a program |
| 29 | The install test's older lines follow the same rule since this step: the claim goes to curl on standard input, and the shell itself compares the logs with the code. The review found the code on the command lines of curl and grep. A self-test refuses the old lines | Leave them: the install test would show the code to `ps` |
| 30 | Nothing the test prints holds a code or a token. A finding names the place, the kind of value and the form. What the page shows in a failure's sentence goes through a mask that hides every collected value and everything of a code's form | Print the value found: the test's own output would be a new place that holds it |
| 31 | What the browser writes on standard error goes to a file of its own, outside the profile. When the browser itself failed, its last 15 lines are printed with the failure, masked; then the file is removed. Changed after the review: the first version named the file in the failure and then deleted it | Name the file and keep it: a file with the browser's messages would stay on the disk |

### 5. Where the test runs

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 32 | The test hangs on the install test, as its step 8 (`--browser-test`). It is no part of the gate: it needs the built image and a browser | In the gate: open, see [[browser-test-in-the-gate-or-with-the-install-test]] |
| 33 | **The gate runs the test's self-test, which holds each field's and button's name against its key of `words` in `app/wording.ts`.** A renamed field or button fails the gate until the test is changed with it. Changed after the review: the first version searched the whole file for the text, which passed after two kinds of rename | Only the browser test itself: nothing that runs before a commit would see the rename |
| 34 | `scripts/test-install-in-linux.sh` runs the workflow's command in an `ubuntu:24.04` container: with Docker's socket, on the machine's network, with the repository at the same path as on the machine, as a user who is not root and has the machine's user id | Run as root, as the Linux gate does: the install test refuses root. A path of the container's own: Docker mounts the trial's files by their path on the machine |
| 35 | `.github/workflows/install.yml` holds one job for steps B4 and G1: `./scripts/test-install.sh --browser docker` on `ubuntu-24.04`, on a push to `main`, on a pull request and by hand, with a limit of 60 minutes, and with the checkout action pinned to a commit. It has not run, and nothing here turns CI on | Two jobs: the browser test needs the trial that the install test builds. Wait with the file until CI is on: Claude's reading: the job is best written while the Linux run that stands in for it is fresh |

### 6. Added on 2026-12-02

The record of the step found three gaps on 2026-12-02 ([[browser-test-of-the-install]]). They are closed in `3bfa6df`.

| # | Choice | Not taken, and why |
| --- | --- | --- |
| 36 | Each reading of the health check results gets a running number in its name, so that no reading replaces another. A self-test holds it. It completes choice 24 | A name by the moment alone: the four readings after a sign-in shared one name, and only the last was searched |
| 37 | At step 2 the test presses the return key in "Your name" and in "Work email". After each, the focus must be in the next field, read from the accessibility tree, the heading "Create your account" must still be there, and the next field must take typing. The heading's name is held against its key in `app/wording.ts`, as the fields' and buttons' are | Leave the return key to the app's own tests: the fault of step F5 showed in a real browser only, and no script runs those tests in one ([[app-tests-in-a-real-browser]]) |
| 38 | At the first page load the page must declare its icon, the icon must answer 200 as an image, and nothing may ask for `/favicon.ico`. At the end no request of the run may have been answered 404, but the test's own for its marker | Watch the browser's console: Claude's reading: the requests say the same, and the test already keeps them |

## Options considered

Each row above names the option not taken for that choice. Two options concern the step as a whole:

| Option | Why not |
| --- | --- |
| Playwright, which drove the hand-run browser check of steps D3, D4 and F4 | The repository has no Node toolchain, and adding one is a larger decision than this step |
| Run the test in CI, as the plan's step says | CI is off by Q's decision. The workflow file holds the job for the day it is on (choice 35) |

## Consequences

- The work is recorded in [[browser-test-of-the-install]]. The install test and its new step are described in [[deploy]], and the gate's self-test in [[back-end-gate]].
- Q reviews these choices before phase 2 ends, with the proposed choices of the earlier steps.
- A field's or a button's words in `app/wording.ts` are now also the names that the browser test presses ([[app]]). A rename changes `scripts/browser_test.py` in the same change.
- No script may hand a code or a token to a program as an argument. The self-test holds the install test and the browser test to it.
- The test needs a Docker with root rights, because the helper reads Docker's own folder ([[docker-variants-the-install-supports]]).
- The pinned Chromium image is one more pin to raise by hand. Nothing checks it for age.
- Two questions come from these choices: [[logs-lost-at-a-second-install-run]] and [[browser-test-in-the-gate-or-with-the-install-test]].
- The test has run on arm64 only ([[install-proven-on-x86-64]]), and never on GitHub's runner ([[ci-paused-on-github]]).
