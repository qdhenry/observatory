---
title: "Which phase gives the server a route to the internet, and how?"
type: question
project: observatory
status: open
priority: P3
owner: Q
created: 2026-11-29
updated: 2026-11-29
sources:
  - crates/observatory-cli/templates/compose.yaml
  - intent/first-release/intent.md
related:
  - "[[phase-2-open-points]]"
  - "[[install-guide]]"
  - "[[install-and-claim]]"
  - "[[observatory-cli]]"
  - "[[host-tool]]"
  - "[[host-tool-choices]]"
  - "[[observatory-server]]"
  - "[[spec-q03-ai-models-selfhosted-install-use]]"
  - "[[images-and-start]]"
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

## Answer
