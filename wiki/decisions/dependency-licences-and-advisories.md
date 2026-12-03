---
title: "Dependencies: Q's decisions of 2026-11-28 on zlib, licence texts and security advisories"
type: decision
project: observatory
status: accepted
decided-date: 2026-11-28
decided-by: Q
supersedes:
created: 2026-11-28
updated: 2026-12-03
sources:
  - https://crates.io/crates/foldhash
  - https://spdx.org/licenses/Zlib.html
  - https://www.apache.org/licenses/LICENSE-2.0
  - https://opensource.org/license/mit
  - https://embarkstudios.github.io/cargo-deny/checks/advisories/index.html
  - https://rustsec.org/
  - deny.toml
  - CLAUDE.md
related:
  - "[[keys-and-sign-in-decisions]]"
  - "[[open-font-licence-for-fonts]]"
  - "[[install-and-claim]]"
  - "[[install-and-claim-decisions]]"
  - "[[licence-check-in-the-gate]]"
  - "[[zlib-licence-for-foldhash]]"
  - "[[licence-texts-in-what-we-ship]]"
  - "[[security-advisories-check]]"
  - "[[security-advisories-ci-job]]"
  - "[[ci-paused-on-github]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[images-and-start]]"
  - "[[images-and-start-choices]]"
  - "[[deploy]]"
  - "[[licences-of-the-nsh-runtime]]"
  - "[[keys-and-sign-in]]"
  - "[[licences-of-what-phase-3-adds]]"
tags:
  - licence
  - dependencies
  - security
  - ci
---

## Context

Step A1 of [[install-and-claim]] put a licence check into the gate ([[licence-check-in-the-gate]]). Building it raised three points that only Q could settle. Q answered them on 2026-11-28 as multiple-choice questions, each with a recommendation, and took the recommended option each time.

- A trial of the licence list against the crates the plan names found one crate with no way around: `foldhash` 0.2.0, under the zlib licence, which `sqlx` always needs.
- The notices file covers MPL-2.0 crates only. MIT, BSD and Apache-2.0 ask that their texts travel with every copy, and no plan step put them into what we ship.
- Nothing compared the dependencies with the public list of known security problems in Rust crates.

## Decision

| # | Question | Q's decision |
| --- | --- | --- |
| 1 | May dependencies use the zlib licence? | Yes. The zlib licence joins the list. The list is now MIT, Apache-2.0, BSD, ISC, Unicode, zlib and MPL-2.0. Was the same list without zlib until 2026-11-28. |
| 2 | Where do the licence texts of the other dependencies go? | They are generated during the image build. Step B3 of [[install-and-claim]] gains that part: one file with every dependency's licence text, in the image and beside the host tool. |
| 3 | Should dependencies be checked for known security advisories, and where? | Yes, in a separate CI job. It runs when `Cargo.lock` changes and once a day on `main`. The gate stays offline. |

## Options considered

| # | Other options | Why not |
| --- | --- | --- |
| 1 | Allow zlib for `foldhash` only | A second zlib crate would need a new decision, and the check would need a single-crate entry for a licence other than MPL-2.0 |
| 1 | Do not allow it | `sqlx` could not be used, and nobody had checked whether another database library avoids `foldhash` |
| 2 | Write the file by hand | It goes stale with every dependency change, and about 330 crates make it long |
| 2 | Wait until the repository is public | Step B5 would hand a build to a real server without the texts |
| 3 | Inside the gate | The gate would need the network, and an unrelated commit could fail on a problem published that morning |
| 3 | No check for now | A known problem in a dependency would go unnoticed |

## Consequences

- `deny.toml`, the rule in `CLAUDE.md` and the self-test of the licence check each name the zlib licence. Step A4 is no longer blocked.
- Step B3 grows by about half a day and adds one tool to the build, such as `cargo-about`.
- CI gains a second workflow, built the same day: [[security-advisories-ci-job]]. A failed daily run means a dependency needs an update, even when nobody changed the repository.
- Decision 3 is built, and its job is switched off for now: Q paused CI on GitHub the same day ([[ci-paused-on-github]]). The check runs by hand until CI is back.
- The zlib licence asks that changed source versions are marked as changed. Observatory uses its crates unchanged.
- Noted on 2026-12-03: **the licence rules now cover shipped images**, by Q's decision of that day ([[keys-and-sign-in-decisions]], decision 4). Each image in the images file must fit the list or carry a named exception and a notice, as a crate does, checked by hand and recorded per image. Images that only tests run are not covered. Q's acceptance of MPL-2.0 extends to the OpenBao image (decision 2). This asks for a record of the images that phase 2 already ships, which this page's decisions did not cover: Caddy, PostgreSQL, and the server's base `distroless/static` with Debian's certificate bundle, whose `mozilla/certdata.txt` is MPL-2.0. Step A6 of [[keys-and-sign-in]] makes it. The same day Q kept CI off, so the advisories check still runs by hand (decision 15).
