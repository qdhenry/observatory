---
title: "Which of the sixteen proposed choices pages of phase 2 must Q accept before phase 3 builds on them?"
type: question
project: observatory
status: answered
priority: P1
owner: Q
created: 2026-12-02
updated: 2026-12-03
sources:
  - wiki/docs/phase-2-open-points.md
  - wiki/plans/install-and-claim.md
  - wiki/plans/keys-and-sign-in.md
related:
  - "[[keys-and-sign-in]]"
  - "[[phase-2-open-points]]"
  - "[[install-and-claim]]"
  - "[[sign-in-choices]]"
  - "[[emergency-rule-choices]]"
  - "[[reset-choices]]"
  - "[[first-account-choices]]"
  - "[[setup-state-choices]]"
  - "[[database-choices]]"
  - "[[audit-log-choices]]"
  - "[[host-tool-choices]]"
  - "[[images-and-start-choices]]"
  - "[[claim-choices]]"
  - "[[app-shell-choices]]"
  - "[[account-screen-choices]]"
  - "[[sign-in-screen-choices]]"
  - "[[what-comes-after-choices]]"
  - "[[setup-code-screen-choices]]"
  - "[[browser-test-choices]]"
  - "[[licences-of-what-phase-3-adds]]"
  - "[[recovery-kit-shown-once]]"
  - "[[second-passkey-for-one-account]]"
  - "[[server-route-to-the-internet]]"
  - "[[sign-in-test-and-turning-single-sign-on-on]]"
tags:
  - review
  - phase-2
  - phase-3
---

## Question

Sixteen pages of choices from phase 2 have the status `proposed` ([[phase-2-open-points]], part 2). Phase 3 ([[keys-and-sign-in]]) builds on many of their rows. Which pages, and which rows in them, should Q accept or change before phase 3 starts, and in what order?

## Why it matters

The plan of phase 2 asked for the pages of steps A4 to F1 to be reviewed "before step D". Step D was built without that review. Nothing was rejected, so nothing broke. But each phase that builds on an unreviewed row raises the price of changing it: a change now costs phase 2's code; after phase 3 it costs phase 3's code too.

The rows named below are the ones that this plan's reading met by number in the wiki. They are a place to start, not the whole of each page. Claude did not read all 722 rows for this page.

### First: seven pages whose rows phase 3 extends directly

| Order | Page | Rows to start with | What phase 3 builds on them |
| --- | --- | --- | --- |
| 1 | [[sign-in-choices]] | 36 to 40 (no limit on wrong tries; 10 recorded refusals), 41 and 42 (who an event comes from), 43 and 44 (`every_proof` is the one place that decides), 47 (one error code for every failure) | Single sign-on adds a second way to pass every proof. End dates add a refusal. The counts decide [[second-passkey-for-one-account]] |
| 2 | [[emergency-rule-choices]] | 7 to 10 (a kit has ten codes, a new set ends the old), 20 (the passkey is used a second time with the code), 30 to 34 (what the events say) | The recovery kit is these rows shown to a person. The rule runs in a real install for the first time |
| 3 | [[reset-choices]] | 13 (a reset starts no session), 22 to 24 (where a reset's options wait), 37 and 38 (rename, then reset) | The way back when single sign-on breaks ([[sign-in-test-and-turning-single-sign-on-on]]); what a reset does to the kit ([[recovery-kit-shown-once]]); the rename once other people have passkeys |
| 4 | [[setup-state-choices]] | 8 and 36 (`next_step: null`), 9 (reading the state is no use of the session), and the rows on the session module | Three new steps of setup. Sessions for people from single sign-on and for the macOS app |
| 5 | [[database-choices]] | 18 (one organisation per install), 29 (the fields left for phase 3: "invited by", "end date"), 30 and after (the roles and their passwords) | Six new migrations follow these rules. The vault's files follow the password files' pattern |
| 6 | [[first-account-choices]] | 4 (the host is fixed at the claim), 8, 9 and 12 (the passkey rules), 24 (a new passkey's options wait in memory), 33, 34 and 36 (what a name and an email may hold) | An invited person makes a passkey by the same rules. Emails are compared for invites and for single sign-on |
| 7 | [[host-tool-choices]] | 29 (the password files belong to the server's user), 41 (the server has no route out), and the rows on the container file | The vault's unlock key and Observatory's access to the vault are new secret files. The server gets a route out ([[server-route-to-the-internet]]) |

### Second: four pages that phase 3 follows as patterns

| Page | Rows to start with | What phase 3 takes from them |
| --- | --- | --- |
| [[audit-log-choices]] | 6 (a person may act in no role), 25 (a role named in an event stays for good), and no free text in an event's details | Every new event. A provider's reason is a word of a fixed list |
| [[claim-choices]] | 18 to 21 (the claim ticket), 27 and 28 (the checks of `Host` and `Origin`) | An invite's token follows the ticket. The return from a sign-in provider and the macOS app's requests need their own rule beside 27 and 28 |
| [[images-and-start-choices]] | 12 (what the licence file covers and what it says it does not), and the rows on pinned images | The OpenBao image is pinned and shipped the same way ([[licences-of-what-phase-3-adds]]) |
| [[what-comes-after-choices]] | 1 to 9 (the words of the page after step 2), 15 to 19 (the desktop notice) | Phase 3 replaces both. Accepting them matters least; knowing that they go matters |

### Third: five pages that phase 3 touches lightly

[[sign-in-screen-choices]] (the sign-in screen gains a second way in), [[account-screen-choices]] (the invite's screen reuses step 2's passkey flow), [[app-shell-choices]], [[setup-code-screen-choices]] and [[browser-test-choices]] (step G1 extends the test). They can be reviewed while phase 3 is built.

### Options

| Option | Cost or risk |
| --- | --- |
| Review the seven first pages before step A3, the four next before their group starts, the last five during the phase | The most that changes after the fact is a screen. About 350 rows before building starts, by the index's counts |
| Review only the rows named above before step A3 | Much less to read. A row that was not named may still be built on |
| Start phase 3 at once and review as it goes, as phase 2 did | No waiting. A changed row then costs two phases of code |

### Claude's recommendation

The first option, and for the seven pages at least every row named here before A3 writes the contract. This is Claude's; Q decides how much to review and when.

### What it blocks

A3, the contract, which fixes routes, error codes and tables on top of these rows. Through A3, every group.

## Answer

Answered by Q on 2026-12-03, asked with four options (accept the named rows; accept all sixteen pages; review the seven first pages before building; build and review later): **accept the rows this page names, as written**. They are marked on each page under "Rows that Q accepted":

- [[sign-in-choices]]: rows 36 to 47.
- [[emergency-rule-choices]]: rows 7 to 10, 20, 30 to 34.
- [[reset-choices]]: rows 13, 22 to 24, 37, 38.
- [[setup-state-choices]]: rows 8, 9, 36.
- [[database-choices]]: rows 18, 29, 30 and after.
- [[first-account-choices]]: rows 4, 8, 9, 12, 24, 33, 34, 36.
- [[host-tool-choices]]: rows 29, 41.

Every other row of the sixteen pages stays `proposed`, and so do the rows named here without numbers (the session module's rows of [[setup-state-choices]], the container file's rows of [[host-tool-choices]]). The four pattern pages and the five light pages of this question are not accepted yet. A row that was not accepted can still be changed, at the price of the code built on it. Was "Not answered." until 2026-12-03.
