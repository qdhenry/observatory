---
title: "Which of the small limits that phase 2 left should be changed?"
type: question
project: observatory
status: open
priority: P3
owner: Q
created: 2026-12-02
updated: 2026-12-02
sources:
  - wiki/components/observatory-server.md
  - wiki/components/observatory-cli.md
  - wiki/components/database.md
  - wiki/components/deploy.md
  - wiki/components/back-end-gate.md
  - wiki/components/app.md
related:
  - "[[phase-2-open-points]]"
  - "[[phase-2-leftovers]]"
  - "[[observatory-server]]"
  - "[[observatory-cli]]"
  - "[[database]]"
  - "[[deploy]]"
  - "[[back-end-gate]]"
  - "[[app]]"
  - "[[what-comes-after]]"
  - "[[licence-check-in-the-gate]]"
  - "[[claim-tickets-are-never-removed]]"
tags:
  - phase-2
  - review
---

## Question

The sweep of 2026-12-02 ([[phase-2-leftovers]]) found ten known issues on the component pages that no question or choices page asks Q about. Each is small, and each needs a choice that is Q's: what the product does, a dependency, or what the repository holds. For each: change it, or keep it as a stated limit?

## Why it matters

A known issue that nobody is asked about stays a known issue. None of these blocks an install. Each row stands alone; Q can answer them one at a time.

| # | The limit | Where | The options |
| --- | --- | --- | --- |
| 1 | The server's pool logs the text of each SQL statement at the level `debug`. The text holds no value. Step D2 was to decide whether that stays, and did not | [[observatory-server]], [[database]] | Keep it: `debug` is not an install's level, and the text helps a developer. Or turn sqlx's statement log off, so that no level writes SQL |
| 2 | A stop signal in the first 2 milliseconds after the start ends the server with status 143 and no log line, and one at the very moment the server begins to listen for signals can be lost. A fix needs a new dependency, because the crate allows no unsafe code | [[observatory-server]] | Keep it: Docker takes tens of milliseconds to deliver a stop. Or add the dependency, which is Q's to allow |
| 3 | `/favicon.ico` answers 404. No page of the app asks for it. The macOS app has the system's icon until Observatory has a logo | [[observatory-server]], [[app]], [[what-comes-after]] | Keep it until there is a logo. Or serve the page's icon at that path too |
| 4 | `admin prepare` and `admin migrate` print nothing when all is well, so the logs of their one-off containers are empty, and a person who looks for what a start did finds nothing | [[observatory-cli]] | Keep them silent. Or print one line each, which changes what the commands write |
| 5 | The Chromium image that the browser test pins is raised by hand, and nothing checks its age | [[deploy]] | Keep it. Or let the install test warn, or fail, when the pin is older than a number of days that Q names |
| 6 | Used and cancelled reset codes are never removed: each run of `admin reset-admin` adds a row | [[database]] | Keep them: each is a few hundred bytes, and the audit log names them. Or remove a code some time after it closed, which also settles the same point for claim tickets ([[claim-tickets-are-never-removed]]) |
| 7 | A session can live on the server with no browser that knows it, for up to 12 hours without use: after a sign-out that crosses a sign-in from another tab, and after a sign-in that was saved while its answer was lost. An emergency sign-in whose commit is still under way when the server asks can leave two events | [[observatory-server]] | Keep the stated limits. Or end such a session at the next sign-in of the account, which changes the rule "a new sign-in ends the browser's earlier session" to "the account's" |
| 8 | Three kinds of Docker call in `scripts/with-test-database.sh` have no time limit, so a Docker that stops answering there holds the gate. A run killed by SIGKILL leaves a stopped container for at least two minutes | [[back-end-gate]] | Keep it. Or give each call a limit: how long an image's download may take is the number to choose |
| 9 | `scripts/tests/.gitignore` repeats the `__pycache__/` entry of the root `.gitignore`. The shell guard on Q's machine refuses to delete a file of that name, so an agent cannot remove it | [[licence-check-in-the-gate]] | Q deletes the file by hand, or it stays |
| 10 | A recovery code that a new set replaced is stored as used, with the time of the replacing: the table cannot tell a used code from a replaced one | [[database]] | Keep it until phase 3 hands out sets. Or add a column in the migration that phase 3 writes |

## Answer

Open. Q decides each row.
