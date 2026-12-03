---
title: "The browser test of the installed product"
type: work-item
project: observatory
status: done
plan: "[[install-and-claim]]"
owner: Q
started: 2026-12-01
finished: 2026-12-01
refs:
  - 0abe38a
  - 7095c6f
  - 45b342e
  - scripts/browser_test.py
  - scripts/tests/test_browser_test.py
  - scripts/test-install.sh
  - scripts/test-install-in-linux.sh
  - scripts/tests/test_deploy_scripts.py
  - scripts/lint.sh
  - .github/workflows/install.yml
  - 3bfa6df
created: 2026-12-02
updated: 2026-12-02
sources:
  - scripts/browser_test.py
  - scripts/tests/test_browser_test.py
  - scripts/test-install.sh
  - scripts/test-install-in-linux.sh
  - scripts/tests/test_deploy_scripts.py
  - scripts/lint.sh
  - .github/workflows/install.yml
  - crates/observatory-cli/templates/compose.yaml
  - git diff main..45b342e
  - git show 0abe38a
  - git show 7095c6f
  - git show 3bfa6df
related:
  - "[[install-guide]]"
  - "[[install-and-claim]]"
  - "[[browser-test-choices]]"
  - "[[logs-lost-at-a-second-install-run]]"
  - "[[browser-test-in-the-gate-or-with-the-install-test]]"
  - "[[install-proven-on-x86-64]]"
  - "[[ci-paused-on-github]]"
  - "[[app-tests-in-a-real-browser]]"
  - "[[deploy]]"
  - "[[back-end-gate]]"
  - "[[observatory-cli]]"
  - "[[observatory-server]]"
  - "[[app]]"
  - "[[images-and-start]]"
  - "[[what-comes-after]]"
  - "[[sign-in-screen]]"
  - "[[reset-of-the-first-org-admin]]"
  - "[[account-screen]]"
  - "[[setup-code-screen]]"
  - "[[audit-log]]"
  - "[[docker-variants-the-install-supports]]"
  - "[[firefox-in-the-first-release]]"
  - "[[reset-admin-on-an-install-written-before-the-reset-service]]"
  - "[[interviews]]"
  - "[[checklist-records-and-sample-unit]]"
tags:
  - install
  - testing
  - browser
  - secrets
  - phase-2
---

## What was done

A test now drives a real Chromium through every screen of an installed Observatory, and then searches everything the install wrote for the secrets that the run saw. This carries out step G1 of the [[install-and-claim|phase 2 plan]]. The test is `scripts/browser_test.py`. The install test runs it as its step 8, with `scripts/test-install.sh --browser-test` ([[deploy]]). The builder's choices are proposed in [[browser-test-choices]].

The test found no defect in the product.

It does not run in CI, as the plan's step says, because CI is paused by Q's decision ([[ci-paused-on-github]]). It was proven on Q's Mac and in an `ubuntu:24.04` container. The workflow file for the day CI is on exists and has not run.

### What the test drives

The test needs an install that runs and is not claimed yet, as the install test leaves one. It finds each field and button in the browser's accessibility tree, by its role and its name, so it holds the accessible names too. It types each code in small letters with a space in the hyphen's place. It presses each button once, with one click of the mouse.

The passkey is a virtual authenticator of the browser: CTAP 2, internal, with resident keys and user verification. A page's authenticator ends with the page, so the test keeps the passkeys it held and gives them to the next page of the same browser.

A full run prints 41 checks since 2026-12-02 (`3bfa6df`); it printed 38 until then. The table lists the 38 in the order they run, with their numbers of that day; the three that were added stand under the table. "Closed and opened again" means that the page is closed and a new page of the same browser, with the same cookies, opens the install's address.

| # | Path | What the test does | What must hold |
| --- | --- | --- | --- |
| 1 | Step 1 | Types the setup code in the textbox "Setup code" and presses "Continue" | `POST /api/v1/setup/claim` answers 200, and the textbox "Your name" shows |
| 2 | Step 1 | Closed and opened again | Step 2 shows, and the textbox "Setup code" does not |
| 3 | Step 2 | Types in "Your name", "Work email" and "Company name", leaves the last field with the Tab key, waits for the options, and presses "Create a passkey" once | `POST /api/v1/setup/account/options` and `POST /api/v1/setup/account` answer 200. The page has the button "Sign out" and the text "Signed in as" followed by the typed name and work email. The authenticator holds one passkey |
| 4 | Step 2 | Asks `GET /api/v1/me` from the page | 200, with the typed name, work email and company, and the role `org_admin` |
| 5 | Step 2 | Closed and opened again | The signed-in page shows |
| 6 | Sign out | Presses "Sign out" | `POST /api/v1/sign-out` answers 204, the sign-in shows, and `GET /api/v1/me` answers 401 `not_signed_in` |
| 7 | Sign out | Closed and opened again | The sign-in shows, without the textboxes "Setup code" and "Reset code" and without "Sign out" |
| 8 | Sign in | Waits for the sign-in's options and presses "Sign in" once | `POST /api/v1/sign-in` answers 200, the signed-in page shows, and `GET /api/v1/me` answers as in check 4 |
| 9 | A second claim | Opens the address in a second browser without cookies | The sign-in shows |
| 10 | A second claim | Sends the old setup code to `POST /api/v1/setup/claim` from that page | 409 `already_claimed` |
| 11 | A second claim | Runs `observatory setup-code` | Exit status 1, no code printed, "The install is claimed already, so it needs no setup code", and the name `reset-admin` |
| 12 | A session from before the reset | A third browser signs in with a copy of the passkey | 200, the signed-in page, and `GET /api/v1/me` as in check 4. The page stays open |
| 13 | The reset | Runs `observatory reset-admin` | Exit status 0, the install's address, and one line with a reset code |
| 14 | The reset | The first browser signs out, presses "I have a reset code", types the code in "Reset code" and presses "Check the code" | The textbox was empty when the reset opened. `POST /api/v1/reset/options` answers 200, and the button "Create a passkey" shows |
| 15 | The reset | Closed and opened again, then the same steps as check 14 | The sign-in shows, because the reset's screen keeps a checked code in the page's memory only. The reset opens with an empty field, and the same code passes the check again |
| 16 | The reset | Presses "Create a passkey" once | `POST /api/v1/reset` answers 200 and the sign-in shows. The authenticator holds one passkey, and it is a new one. `GET /api/v1/me` answers 401: a reset starts no session |
| 17 | The reset | Closed and opened again | The sign-in shows, and `GET /api/v1/me` answers 401 |
| 18 | The reset | Presses "Sign in" once, with the new passkey | 200, the signed-in page, and `GET /api/v1/me` as in check 4 |
| 19 | The reset | Sends the used reset code to `POST /api/v1/reset/options` | 410 `reset_code_expired` |
| 20 | After the reset | The third browser's open page asks `GET /api/v1/me` | 401 `not_signed_in`: the session from before the reset has ended |
| 21 | After the reset | The third browser, closed and opened again, presses "Sign in" with its copy of the old passkey | 403 `sign_in_refused`. The button reads "Try again", "Sign out" does not show, and `GET /api/v1/me` answers 401 |
| 22 to 28 | The first search | Plants two markers, then searches every place for every value | The seven checks of the search, below |
| 29 | A second run of the install | Runs `observatory install --local --rewrite-files` with the same images file, as for an upgrade | Exit status 0, "The install is claimed already", and no code printed |
| 30 | A second run of the install | Asks `GET /api/v1/me` from the first browser's page | 200 as in check 4: the session outlives the second run |
| 31 to 38 | The second search | Plants the markers again and searches again | The seven checks of the search, and one more: the log files of the second run's two one-off containers `admin` were caught |

Three checks were added on 2026-12-02 (`3bfa6df`):

| Where | What the test does | What must hold |
| --- | --- | --- |
| Before check 1, at the first page load | Reads the icons that the page declares, and asks for each | The page declares an icon, which answers 200 with an image type. No request of the load asked for `/favicon.ico`, and none was answered 404 |
| In check 3, at step 2 | Presses the return key in "Your name", and again in "Work email" | After each, the focus is in the next field, as the accessibility tree says, and the heading "Create your account" is still there. The test then types into the next field, which must hold what was typed. Until step F5 the return key ended the page for good in a real browser ([[what-comes-after]]) |
| After the last search | Counts the requests of every page of the run | None was answered 404, but the test's own request for its marker |

Checks 29 to 38 run only when the test is given the images file (`--images`). The install test gives it.

The test waits at most 45 seconds for a screen or an answer. A wait for an answer counts only requests that the page made after a mark the test set before its press, so an older answer to the same route cannot pass for the new one. Before each press, and before a page is closed, the test waits until no request of the page to the API is under way, and reads every answer of the API it has not read. An answer whose body the test cannot read fails the test.

### What the test searches for

Every value below is collected as the run goes: codes from what the host tool prints, cookies from the headers of the server's answers, challenges from the answers' bodies and from inside the cookie of a sign-in's options, and credential ids from the authenticator.

| Value | How many a run must see | The forms searched |
| --- | --- | --- |
| The setup code | Exactly 1 | As printed; without its hyphen; in small letters; in small letters without its hyphen; as typed, with a space |
| The reset code | Exactly 1 | The same five |
| The claim ticket's cookie | Exactly 1 | Its value; its bytes in base64 of both alphabets and in hex of both cases; the SHA-256 digest of its bytes, and of its text, in the same four forms |
| The session cookie | Exactly 4: the claim, the sign-in after the sign-out, the third browser's, and the sign-in with the new passkey | The same as the claim ticket's |
| The cookie of a sign-in's options | At least one for each sign-in the test waited for | Its value; its state; its signature, as given and as bytes in the four forms |
| A challenge | At least one for each answer with options that the test waited for | As given, as the client data carries it; its bytes in the four forms |
| A credential id | Exactly 2: the first passkey's and the new one's | As given; its bytes in the four forms |

The numbers of options and challenges are "at least", because the app also asks for a sign-in's options by itself, so their number depends on the timing. A run that saw another number of the exact kinds fails: the search would miss a value, or the product made one too many. A form shorter than 8 characters is left out, because it could stand in a log by chance; none is that short.

The search compares bytes, so it also reads a place that is no text. A line of a finding names the place, the value's kind and the form, and never holds the value. Nothing the test prints holds a code or a token: the page's content in a failure's sentence, and the browser's own last messages, go through a mask that hides every collected value and everything of a code's form.

### Where it searches, and how it proves that it can find something there

A place that cannot be read fails the test: a place that was not read is not a clean place. For each kind of place the test first proves that the search can find a text there.

| Place | How it is read | The proof that the search can find a text there |
| --- | --- | --- |
| The logs of every container of the install | `docker compose logs` | A planted marker. The test asks the server for a path that holds a harmless random text; the server logs the path, and the search must find it |
| Docker's own files of each container: its log files, and what Docker wrote down of the container | A helper container that has Docker's containers folder, read-only | The same marker, which must stand in Docker's own log file of the server |
| Docker's files of every container of the install that came and went: the one-off containers `reset` and `admin` | The helper copies them as they appear, 20 times a second, because Docker removes a one-off container's files with the container | A second planted marker. The test runs the service `admin` once with the marker as a command that the program does not know. The program says so on standard error and ends with status 2, and the helper must have caught that log file. This run is the test's own, not a path of the host tool |
| The results of the containers' health checks | `docker inspect`, right after each moment that a secret passed, and at the search | Known text, no marker: a probe prints only its own words. The readings of the database's results must hold "accepting connections", and the server's must hold a result |
| The files of the install's folder, but for the folder `secrets/` | Read from the disk | Known text, no marker: only the install writes there. `install.toml` must hold the address |
| The rows of the audit log | `psql` in the database's container, in a transaction that cannot write | Known text, no marker: an event holds no free text ([[audit-log]]). The rows must hold `install.claimed`, `account.signed_in`, `account.signed_out` and `account.reset` |

Two more things must hold at the search:

- The one-off container `reset` must have been seen, with the log driver `none` and no log file. There is no file of it to search, which is the point: the reset code reaches no log ([[reset-of-the-first-org-admin]]).
- At the second search, the helper must have caught the log files of the two `admin` containers of the second run of the install. Those files are empty, because `admin prepare` and `admin migrate` print nothing when all is well.

**The health check results.** Docker keeps the last five results of a container: about 25 seconds of the database's, and two and a half minutes of the server's. So the test reads them after the setup code was sent, after the account was made, after each sign-in, after `observatory reset-admin`, after the reset code was checked, after the reset, and at the search. A result older than five probes at a reading is not covered. Since 2026-12-02 each reading has a running number in its name, so that two readings of one moment are both kept; a full run searches 22 readings. Until then the four readings after a sign-in shared one name, and the first three were replaced before the search.

**Why two searches.** The second run of the install makes every container anew, and their logs go with them ([[logs-lost-at-a-second-install-run]]). So the first search comes before it, while the logs of the claim, the sign-ins and the reset still exist. The second search comes after it, and covers the one-off `admin` containers, which run while every secret of the run is known.

### How to run it

| Command | What it does |
| --- | --- |
| `scripts/test-install.sh --browser-test` | The install test with the browser test as its step 8, with a Chrome or Chromium of this machine |
| `scripts/test-install.sh --browser docker` | The same with the pinned Chromium image. It needs Docker for Linux. `--browser <path>` names a browser. `--browser` means `--browser-test` |
| `scripts/test-install-in-linux.sh` | Runs `scripts/test-install.sh --browser docker` in an `ubuntu:24.04` container, as the workflow will on GitHub's runner. Options after the script's name go to the install test |
| `python3 -I scripts/browser_test.py --dir <folder> --tool <observatory>` | The browser test alone, against a running install that is not claimed. Without `--setup-code-on-stdin` it makes a new code with `observatory setup-code`. With `--images <file>` it also runs the install a second time |
| `python3 -I scripts/browser_test.py --check-browser` | Says only whether the test has a browser |
| `python3 -I scripts/tests/test_browser_test.py` | The self-test, which the gate runs |

With `--browser-test`, the trial that `--keep` leaves is claimed.

`--browser auto`, the default, takes the browser that the variable `OBSERVATORY_BROWSER` names, or else a Chrome or Chromium of the machine: on a Mac the application, elsewhere `chromium`, `chromium-browser`, `google-chrome`, `google-chrome-stable` or `chrome` on the `PATH`. With no browser, the install test stops before it builds anything, and says to install Chromium, to name a browser, or to pass `--browser docker`.

### What it needs

- An install that runs and is not claimed, and the host tool that made it.
- Python 3.11 or newer, with the standard library alone. Run it with `-I`.
- A Chrome or Chromium on the machine, or `--browser docker`, which runs the image `chromedp/headless-shell` at version 159.0.8154.34, pinned by its digest, on the machine's network. Docker for Linux gives a container that network.
- Docker with its Compose plugin, and a user who may use Docker.
- A Docker with root rights: the helper mounts Docker's own containers folder. Rootless Docker does not give it, and the test then fails with a sentence that says so ([[docker-variants-the-install-supports]]).

### The install test, the Linux script and the workflow

- `scripts/test-install.sh` has two new options, `--browser-test` and `--browser auto|docker|<PATH>`, and a new step 8. The take-down is now step 9. It also stops the browser test's two helper containers when the test was stopped before it removed them.
- The install test hands the setup code to the browser test on standard input. Its older lines no longer put the code on a command line either: the claim goes to curl on standard input, and the shell itself compares the logs with the code, where `grep` did it until 2026-12-01.
- `scripts/test-install-in-linux.sh` is new. It is the Linux check of steps B4 and G1 while CI is paused, as `scripts/gate-in-linux.sh` is for the gate. The container gets Docker's socket, the machine's network, this folder at the same path as on the machine, and a user who is not root and has the machine's user id.
- `.github/workflows/install.yml` is new: the workflow "Install test", one job on `ubuntu-24.04` that runs `./scripts/test-install.sh --browser docker`, on a push to `main`, on a pull request and by hand, with a limit of 60 minutes. It carries step B4 and step G1 together. It has never run ([[ci-paused-on-github]]).

### The self-test in the gate

The gate does not run the browser test, which needs the image and a browser. It runs the test's self-test, `scripts/tests/test_browser_test.py`, 62 tests since 2026-12-02 (was 58), in the step "The images file" ([[back-end-gate]]). Without Docker and without a browser, it proves:

| Tests | What they prove |
| --- | --- |
| 7 | The forms of a code, a token, a challenge and the cookie of a sign-in's options; the cookie names are the server's |
| 5 | The search finds a value in any form and names the place, the value and the form; what it says never holds the value; the mask hides every value |
| 10 | How a browser is found; the sentence with "Install Chromium"; the image is pinned by a version and a digest; the browser's container logs nowhere and has no rights; a browser of the machine keeps its sandbox and opens no port |
| 9 | The DevTools protocol on two pipes, against a made-up browser |
| 8 | How a page waits for its requests and reads their answers; an answer from before the mark does not count; a body that cannot be read fails |
| 5 | Reading the accessibility tree, cookies, the host tool's lines of a code, an archive of Docker's files and the labels of a one-off container |
| 5 | Each name that the test looks for is the text under its key of `words` in `app/wording.ts`, a screen under `app/setup/` uses that key, and the test looks for no other textbox or button |
| 4 | No script hands a code to a program as an argument |
| 5 | A place that cannot be read fails the test |
| 4, new on 2026-12-02 | The focus is read from the tree, and the page itself does not count; the requests answered 404 are listed, but the test's own; the heading that the test waits for is step 2's, by its key in `app/wording.ts`; two readings of one moment are both kept |

**A renamed field or button fails the gate.** The test looks for five textboxes and seven buttons, and since 2026-12-02 for one heading, "Create your account" (`screens.account.title`). Each is listed in `scripts/browser_test.py` with the keys of `words` it comes from: "Create a passkey" is the text of `account.send` and of `reset.create`. The self-test reads the keys in `app/wording.ts`, so a rename fails in the gate, and not only in the browser test, which the gate does not run. The test must be changed with the wording.

`scripts/tests/test_deploy_scripts.py` has 7 tests (was 5): a browser that is no file is refused before anything is built, and the install test's sentence for an unknown option names the two new ones.

### What the test found in the product

No defect. Three facts were found and not changed:

| Fact | Where it is recorded |
| --- | --- |
| A second `observatory install --rewrite-files` makes every container anew, the database's too, so their earlier logs are gone. Sessions survive it | [[logs-lost-at-a-second-install-run]] |
| `admin prepare` and `admin migrate` print nothing when all is well, so the log files of their one-off containers are empty | [[observatory-cli]] |
| The test has run on arm64 only | [[install-proven-on-x86-64]] |

## Changes

Built on the branch `agent-aa8685fe22e04ebd6`, in a git worktree, as two commits: `0abe38a`, the test, and `7095c6f`, the fixes after the review. The coordinator joined it on the branch `browser-test-of-the-install` (`45b342e`), without a conflict. A third commit on that branch, `3bfa6df` of 2026-12-02, fixes the three gaps that this record found; it changes the test and its self-test only.

| File | Change |
| --- | --- |
| `scripts/browser_test.py` | New. The browser test. Changed on 2026-12-02 by `3bfa6df` |
| `scripts/tests/test_browser_test.py` | New. Its self-test, 58 tests; 62 since `3bfa6df` |
| `scripts/test-install.sh` | `--browser-test`, `--browser`, step 8; the code on no command line; the take-down stops the test's helpers |
| `scripts/test-install-in-linux.sh` | New. The install test with the browser test in an `ubuntu:24.04` container |
| `scripts/tests/test_deploy_scripts.py` | Two new tests, and the help's new lines |
| `scripts/lint.sh` | The self-test, in the step "The images file" |
| `.github/workflows/install.yml` | New. The workflow "Install test" |
| `CLAUDE.md`, `README.md` | The new scripts, flags and commands |

No file of the server, the host tool, the app or `deploy/` changed.

## Verification

- **The plan's check: the test passes, and the logs hold neither value. Met locally, not in CI.** The plan names the setup code and the session token. The test searches for those and for the reset code, the claim ticket, the cookie of a sign-in's options, every challenge and every credential id.
- **The builder's runs, as the builder reported them, on its branch at `7095c6f`:**
  - The self-test of the browser test: 58 tests passed.
  - The browser test on Q's Mac, with Chrome 158: passed. 38 checks; 32 values in 220 forms were found in none of 54 places.
  - The workflow's command in the `ubuntu:24.04` container, on Linux for arm64, with the build: passed, with the same counts.
  - `./scripts/lint.sh` and `./scripts/gate-in-linux.sh`: passed.
- **The install test with the browser test on the joined branch**, which also holds step F5's vault page: passed twice on Q's Mac, with Chrome 158. First at `45b342e`, before the three fixes of 2026-12-02: `scripts/test-install.sh --browser-test` passed, the install test and the browser test, with 38 checks, and none of 32 values, in 220 forms, was in any of 54 places. Then with the three fixes (`3bfa6df`), as the builder reported its run before the commit: it passed with 41 checks and 22 readings of the health check results; none of 32 values (13 of challenge, 1 of the claim ticket's cookie, 10 of the cookie of a sign-in's options, 2 of credential id, 1 of reset code, 4 of session cookie, 1 of setup code), in 220 forms, was in any of 62 places; and none of 247 requests on 9 pages was answered 404. The workflow's command in the `ubuntu:24.04` container was last run by the builder at `7095c6f` (passed, 38 checks). It was run again after the three fixes, on `3bfa6df` on 2026-12-02, by `scripts/test-install-in-linux.sh` (arm64, the build included, with the pinned Chromium 159.0.8154.34): the install test and the browser test passed, with none of 32 values, in 220 forms, in any of 62 places, and none of the 238 requests of the run's 9 pages answered 404 but the test's own for its marker. Was "It was not run again after the three fixes." until that run.
- **The full gate on the joined branch** (`./scripts/lint.sh`): passed on Q's Mac on 2026-12-02, on `3bfa6df`, the last commit of code: 510 app tests, 20 in the step of the generated types, the scripts' self-tests of 41, 52, 23, 20, 13, 16, 7, 62 (the browser test's), 25 and 44 per file, and cargo tests of 179, 4, 3, 204, 24, 250, 30, 1, 4, 9, 33, 14, 1 and 3 per file.
- **The Linux gate on the joined branch** (`./scripts/gate-in-linux.sh`): passed on 2026-12-02 on `3bfa6df`, in an `ubuntu:24.04` container on Linux for arm64, with the same counts. x86-64 is not proven.
- **Not verified:**
  - The workflow has never run on GitHub's runner. CI is paused ([[ci-paused-on-github]]).
  - The install test with the browser test in the Linux container after the three fixes of `3bfa6df`. Its last run there was at `7095c6f`.
  - x86-64 is not proven. Every run was on arm64 ([[install-proven-on-x86-64]]).
  - A real install with a host name and a certificate: the test ran against local trials on http, where the cookies have no `__Host-` prefix. The test knows both names of each cookie.
  - Safari and Firefox are not tried ([[firefox-in-the-first-release]]). No passkey of a real device was used.
  - Recovery codes: an install has none in phase 2, so the test searches for none.
  - The install test's own claim ticket: step 4 of the install test claims through curl before the browser test starts, and keeps that ticket's cookie in a file of the install's folder. The browser test never sees that value, so it does not search for it.

### How it was built

Q asked for G1 to be built after F5, and to be merged and pushed once its gates pass. To use the time, the coordinator had one agent build G1 in a git worktree, on the branch `agent-aa8685fe22e04ebd6`, while another built F5 in a worktree of its own. F5 was merged and pushed first (`69cae21`). G1 then joined on the branch `browser-test-of-the-install` (`45b342e`), without a conflict.

### The cold review

One cold review read the test through one question: does the test prove what it claims? It found no way for a broken claim, sign-in, second claim or reset to pass. It found eight gaps. All are fixed in `7095c6f`.

| # | Gap | The fix |
| --- | --- | --- |
| 1 | A failure named a file of the browser's messages that the test then deleted | The end of the browser's own messages is printed with the failure, masked, before the file is removed |
| 2 | A place that could not be read counted as clean, and only the server's log had a planted marker | A place that cannot be read fails the test. Every kind of place has a proof that the search finds a text there, or says why it has no marker |
| 3 | The gate's check of the names passed after two kinds of rename | The names are held against the keys of `words`, not against a search of the whole file. A test proves it for "Create a passkey", the text of two keys, and for "Try again", which a comment also quotes |
| 4 | Cookies and challenges of a page that closed early were never collected | A page is closed only once its requests have ended and every answer of the API has been read |
| 5 | A wait could match an older answer to the same route | A wait counts only requests made after a mark from before the press |
| 6 | Repeated presses hid a first press that did nothing. The cause was the test's own click, which left the field | The test leaves the field with the Tab key, waits for the options, and presses once |
| 7 | "Signed in as" was matched by its first three words | The text must go on with the typed name and work email, and `GET /api/v1/me` must give them |
| 8 | The install test, in lines older than this step, put the setup code on the command lines of curl and grep, where `ps` shows it | The code reaches curl and the browser test on standard input, and the shell compares. A self-test refuses the old lines |

The review also asked for a close and reopen during and after the reset. Both were added: checks 15 and 17.

## Deviations from the plan

- **The test does not run in CI.** The plan's step starts "In CI, on the stack that B4 installs". CI is off by Q's decision, and nothing here turns it on. The test hangs on the install test, was proven locally, and the workflow file holds the job for the day Q turns CI on.
- **One workflow carries B4 and G1.** Step B4 stays unticked: its job exists and has not run on a clean runner.
- **The search is wider than the plan's.** The plan names the logs, the setup code and the session token. The test also covers Docker's own files, the health check results, the install's folder and the audit log, and the values listed above.
- **The test runs the install a second time.** Not in the plan. It puts the one-off `admin` containers inside the search.
- **The older lines of the install test changed**, so that the setup code is on no command line.
- **Two things that the plan's note of step F5 asked for are not in the test.** It does not press the return key in step 2's first field, and it does not check that the browser logs no 404 for `/favicon.ico`. See the follow-ups. Fixed on 2026-12-02 (`3bfa6df`): the test does both since then.
- **The sign-in is driven through the screens**, as the plan's note of 2026-12-01 says, not through the API as the earlier note had it.

## Follow-ups

- Found while this record was written, not fixed, because this record changes no code: **the readings of the health check results after a sign-in replace each other.** `Run.read_health` keeps each reading under the name of its moment, and all four sign-ins use one name, "after a sign-in". So the readings after the first three sign-ins are replaced before any search, and only the fourth is searched. The script's own description says that every reading is searched. The server's five results span two and a half minutes, so a later reading often still holds them; the database's span about 25 seconds. The fix is one name for each sign-in. **Fixed on 2026-12-02 (`3bfa6df`):** `keep_readings` gives each reading a running number, and a self-test holds that two readings of one moment are both kept.
- Found while this record was written, not fixed: the test does not press the return key in step 2's first field, and does not watch the browser's console or its failed requests, so it does not check `/favicon.ico`. The plan's note of step F5 at G1 asked for both. The return key in a real browser is covered by the app's tests under `nsh test --target web`, which no script runs ([[app-tests-in-a-real-browser]]). **Fixed on 2026-12-02 (`3bfa6df`):** the test presses the return key in "Your name" and in "Work email", checks the declared icon, and lets no request of the run answer 404. The builder ran both new checks against a trial of the app from before step F5, and both failed there (no icon declared; the focus stuck in "Work email"), which proves that they can fail.
- Q reviews [[browser-test-choices]] before the phase ends.
- New open questions: [[logs-lost-at-a-second-install-run]], and [[browser-test-in-the-gate-or-with-the-install-test]].
- Done on 2026-12-02: the three placeholders above, and the same three at G1 of the plan, are filled. The line read, until then: "The coordinator fills the three placeholders above, and the same three at G1 of the plan."
- Done on 2026-12-02: the run of `scripts/test-install-in-linux.sh` on `3bfa6df` that was owed passed (see Verification).
- Step B4: the first run of `.github/workflows/install.yml` on GitHub's runner, once Q turns CI on. It starts with the first push to `main` after that, and takes up to 60 minutes ([[ci-paused-on-github]]).
- Owed: a run on an x86-64 machine ([[install-proven-on-x86-64]]).
- Step G2: the install guide can name `scripts/test-install.sh --browser-test` as the proof of an install, and the spec should say what never reaches a log. The plan's notes at G2 say which.
- When a later phase hands out recovery codes, the test must search for them too.
