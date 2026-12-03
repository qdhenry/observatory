---
title: "Which phase gives the server a route to the internet, and how?"
type: question
project: observatory
status: answered
priority: P1
owner: Q
created: 2026-11-29
updated: 2026-12-03
sources:
  - crates/observatory-cli/templates/compose.yaml
  - intent/first-release/intent.md
related:
  - "[[keys-and-sign-in-decisions]]"
  - "[[phase-2-open-points]]"
  - "[[install-guide]]"
  - "[[install-and-claim]]"
  - "[[observatory-cli]]"
  - "[[host-tool]]"
  - "[[host-tool-choices]]"
  - "[[observatory-server]]"
  - "[[spec-q03-ai-models-selfhosted-install-use]]"
  - "[[images-and-start]]"
  - "[[keys-and-sign-in]]"
  - "[[licences-of-what-phase-3-adds]]"
  - "[[directory-import-source-and-scope]]"
  - "[[model-provider-keys-the-live-test-and-what-leaves-the-server]]"
  - "[[phase-2-choices-that-phase-3-builds-on]]"
  - "[[interviews]]"
  - "[[which-model-reads-answers-into-facts-and-what-it-is-sent]]"
  - "[[checklist-records-and-sample-unit]]"
  - "[[what-the-records-check-compares-against-in-the-first-release]]"
  - "[[mail-server-transports-settings-and-what-is-sent]]"
  - "[[first-kind-of-data-connection]]"
tags:
  - install
  - architecture
  - security
---

## Question

In the container file that the host tool writes, the server sits on two internal networks only: one to the https front and one to the database. It has no route to the internet. Later features call AI models, and some of those run outside the company's server. Which phase opens a route for the server, and how?

## Why it matters

Phase 2 of [[install-and-claim]] needs no outside call from the server, so the container file gives it none ([[host-tool-choices]], choice 41). Only the https front has a network with a way out, for its certificate ([[observatory-cli]]).

A route out changes what a fault in the server can reach. The ways to open one differ in what they let through:

| Way | What it lets through |
| --- | --- |
| Put the server on the front's outside network | Every address on the internet |
| A proxy container that lets out only named hosts, such as a model provider's | The named hosts |
| The model runs on the server, in a container of its own on an internal network | Nothing outside |

Which models a self-hosted install uses, and where they run, is the spec's question Q03 ([[spec-q03-ai-models-selfhosted-install-use]]). The intent's "self-hosted" constraint also bears on it: today the automatic route's notice says which outside calls the install makes, and a route for the server would add one.

### Added on 2026-12-02, for phase 3

Phase 3 is the phase that needs the route: its plan, [[keys-and-sign-in]], cannot build step A2 without the answer, and five more steps rest on A2. The priority is P1 since that day (was P3 until 2026-12-02).

The table above was written for AI models alone. Phase 3 has four kinds of host to reach, and they are not all on the internet:

| Host | Where it is | When the server calls it |
| --- | --- | --- |
| The bundled vault | A container of the install, on an internal network | Always. It needs no route out |
| The company's own vault | Usually inside the company's network, not on the internet | Whenever a secret is read or written |
| The model provider | On the internet for Anthropic; anywhere for an OpenAI-compatible service, also inside the network | At the test of step 4, and from phase 4 on |
| The company's sign-in provider, and its directory if one is read | Usually on the internet; sometimes inside | At every sign-in through it |

So "the model runs on the server" no longer closes the question: single sign-on alone needs a call out. And "named hosts" now means hosts that an org admin types in setup, after the install has written its files.

| Way | What it lets through | Cost or risk |
| --- | --- | --- |
| The server joins a network with a way out; the server's one client calls only the hosts saved in setup | In the network: everything. In the program: the saved hosts | The least to build. The limit is kept by the program that the limit is meant to guard against; a fault that makes the server call a typed address is stopped, a server that an attacker runs code in is not |
| A proxy container on the way out, which lets named hosts through | The named hosts, kept by something that is not the server | The stronger wall. Someone must give the proxy its list after setup: the host tool, by a command on the server, each time an org admin changes a provider. If the server could write the list, the wall would be the server's own again. One more image to pin, ship and license |
| The first way now, the second later | As the first | States the limit honestly in the install guide, and leaves the container file ready for a proxy |

A second point belongs here: **whose certificates the server trusts** for these calls. A company with its own certificate authority has a vault and a sign-in provider whose certificates no public list holds.

| Option | Cost or risk |
| --- | --- |
| The public authorities that the server's image carries, and nothing else | A company's own vault or provider behind its own authority cannot be reached |
| Those, and a file of the company's own authorities that `observatory install` takes, as it takes the company's certificate for the front | One more question at install, for the companies that need it. The file is no secret |
| An org admin uploads the authority in setup | No command on the server. A signed-in org admin can then make the server trust any authority, and the server would have to keep the file somewhere it can write |

The intent's self-hosted constraint, by its reason: every outside call is named before it is made. The install's notice names three today; each row of the first table that leaves the network is a new line of that notice, and step 4 of setup already must say what goes to the model provider.

Claude's recommendation, for Q to accept or change: the first way for this phase, said plainly in the install guide, with the container file laid out so that a proxy can be added; and the company's own authorities as a file that the install takes.

Noted on 2026-12-03: the draft plan of phase 5, [[checklist-records-and-sample-unit]], adds two more kinds of host. The company's mail server, which the server reaches over SMTP, not HTTP (its step F2): a proxy that lets named hosts through must pass SMTP too. And a source of records for the records check, if it is outside the server (its step C1) ([[mail-server-transports-settings-and-what-is-sent]], [[what-the-records-check-compares-against-in-the-first-release]]).

## Answer

**Answered by Q on 2026-12-03**, with Claude's recommendation. The decision page is [[keys-and-sign-in-decisions]], decisions 1 and 6. The status was `open` until 2026-12-03.

- **Which phase:** phase 3, step A2 of [[keys-and-sign-in]].
- **How, for this phase:** the server joins a network with a way out, and its one client calls only the hosts saved in setup. The install guide says plainly that the program keeps this limit, not the network. The container file is laid out so that a proxy can be added later.
- **Whose certificates:** the public authorities that the server's image carries, and a file of the company's own authorities that `observatory install` takes, as it takes the company's certificate today.
- **The notice:** each new outside call is a line of the install's notice.
- **The client:** `hyper-rustls` with `rustls`, `ring` and `rustls-native-certs` ([[licences-of-what-phase-3-adds]]).

Still open: the phase that adds the proxy. The note of 2026-12-03 above stands: a proxy must then pass SMTP too, for phase 5's mail server.
