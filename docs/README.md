# Design sources

The spec and the prototype are maintained on claude.ai. The files in this folder are dated copies, so that work in this repository can read them without leaving it. The live versions are the source of truth.

| Source | Live version | Copy in this repository | Exported |
|---|---|---|---|
| Functional spec | https://claude.ai/artifact/WRdcRKtCcUMkRQ6kJe2oQK | [spec/functional-spec.md](spec/functional-spec.md) | 2026-11-28, document revision 123 |
| Prototype | https://claude.ai/artifact/ED4fXtFieQLomD8L2YheST | [prototype/](prototype/) | 2026-11-28, version 1795893426-a03f (setup and onboarding added; the five ideas are in the unified app) |
| Five ideas, accepted into the spec on 2026-11-27 (the original proposal canvas) | https://claude.ai/artifact/Cf7sDN4P7JrupyggCotDqW | [proposals/five-ideas/](proposals/five-ideas/) | 2026-11-27, version 1795826175-25bf |

## Spec

`spec/functional-spec.md` is the spec exported as Markdown. The spec is a draft for validation. Its implementation plan, backlog and gap register are not written yet.

## Prototype

`prototype/` holds the source files of the Claude Design prototype.

| File | Screen |
|---|---|
| `App.dc.html` | The unified app. It opens on setup and reaches every screen, with the redesigned Desk |
| `Main.dc.html` | 1 · Unit home |
| `Describe.dc.html` | 2 · Describe a process |
| `Editor.dc.html` | 3 · Playbook editor |
| `Rehearsal.dc.html` | 4 · Rehearsal results |
| `Desk.dc.html` | 5 · Desk |
| `Receipt.dc.html` | 6 · Receipt |
| `Admin.dc.html` | 7 · Admin |
| `Live.dc.html` | 8 · All activity |
| `Process.dc.html` | 9 · Process drill-down |
| `Connections.dc.html` | 10 · Data connections |
| `Logs.dc.html` | 11 · Logs, audit and traces |
| `Learning.dc.html` | 12 · Learning |
| `Library.dc.html` | 13 · Skills, plugins and agents |
| `Analytics.dc.html` | 14 · Analytics |
| `Xray.dc.html` | 15 · What your team already does |
| `Language.dc.html` | 16 · Business language |
| `WorkMap.dc.html` | 17 · Work map |
| `Handover.dc.html` | 3b · Playbook: Handover |
| `Autonomy.dc.html` | 3c · Playbook: How far it acts alone |
| `Setup.dc.html` | 18 · Set up Observatory |
| `Interview.dc.html` | 19 · Interviews |
| `Checklist.dc.html` | 20 · Setup checklist |
| `Sidebar.dc.html` | The top navigation component |
| `canvas.json` | The prototype's page list, screen titles and review notes |
| `ds/` | The Bespoke Agentics design system the prototype uses: color, type, spacing and effect tokens |

The `.dc.html` files are Claude Design source files. Read them for markup, styles and behaviour. To see the prototype running, open the live version.

All names, vendors and numbers in the prototype are sample data.

## Refreshing the copies

When the live versions change, export them again, replace the files here, and update the dates and versions in the table above.

## Setup and onboarding

`proposals/onboarding/` holds the decisions, sources, build and check for screens 18 to 20, decided by Q on 2026-11-28. The plan is [wiki/plans/onboarding-flow.md](../wiki/plans/onboarding-flow.md).

## Spec changes after phase 2

`proposals/spec-changes-after-phase-2/` lists each place where what phase 2 built differs from the spec or goes beyond it, with the proposed words and the wiki page behind each, proposed on 2026-12-02. Nothing in it is a requirement until Q accepts it into the spec. The plan is [wiki/plans/install-and-claim.md](../wiki/plans/install-and-claim.md), step G2.
