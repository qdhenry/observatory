# Design sources

The spec and the prototype are maintained on claude.ai. The files in this folder are dated copies, so that work in this repository can read them without leaving it. The live versions are the source of truth.

| Source | Live version | Copy in this repository | Exported |
|---|---|---|---|
| Functional spec | https://claude.ai/artifact/WRdcRKtCcUMkRQ6kJe2oQK | [spec/functional-spec.md](spec/functional-spec.md) | 2026-11-27, document revision 37 |
| Prototype | https://claude.ai/artifact/ED4fXtFieQLomD8L2YheST | [prototype/](prototype/) | 2026-11-27, version 1795820893-aab5 |

## Spec

`spec/functional-spec.md` is the spec exported as Markdown. The spec is a draft for validation. Its implementation plan, backlog and gap register are not written yet.

## Prototype

`prototype/` holds the source files of the Claude Design prototype.

| File | Screen |
|---|---|
| `App.dc.html` | The unified app, with every screen in one place |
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
| `Sidebar.dc.html` | The top navigation component |
| `canvas.json` | The prototype's page list, screen titles and review notes |
| `ds/` | The Bespoke Agentics design system the prototype uses: color, type, spacing and effect tokens |

The `.dc.html` files are Claude Design source files. Read them for markup, styles and behaviour. To see the prototype running, open the live version.

All names, vendors and numbers in the prototype are sample data.

## Refreshing the copies

When the live versions change, export them again, replace the files here, and update the dates and versions in the table above.
