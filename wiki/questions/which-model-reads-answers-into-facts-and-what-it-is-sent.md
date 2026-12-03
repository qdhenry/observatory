---
title: "Which model reads interview answers into facts, what is it sent, and is a local model offered first?"
type: question
project: observatory
status: open
priority: P1
owner: Q
created: 2026-12-02
updated: 2026-12-02
sources:
  - intent/first-release/intent.md
  - PRODUCT.md
  - docs/spec/functional-spec.md
  - docs/proposals/onboarding/src/setup.body.html
related:
  - "[[interviews]]"
  - "[[model-provider-keys-the-live-test-and-what-leaves-the-server]]"
  - "[[spec-q03-ai-models-selfhosted-install-use]]"
  - "[[server-route-to-the-internet]]"
  - "[[keys-and-sign-in]]"
  - "[[blanking-a-passage-and-the-copies-outside-the-database]]"
  - "[[what-a-document-is-in-an-interview]]"
  - "[[five-person-test-what-is-measured-and-what-changes-the-plan]]"
  - "[[intent-first-release]]"
  - "[[how-the-first-process-is-suggested]]"
  - "[[sample-unit-data-isolation-and-model-use]]"
tags:
  - ai-model
  - self-hosted
  - interviews
  - phase-4
---

## Question

1. Which model reads an answer into facts: the one the org admin chose at step 4, a model Observatory names, or a model the org admin picks for this use?
2. What exactly is sent to the model provider for one reading, and what never leaves the server?
3. Should setup offer a model on the company's own network (through the OpenAI-compatible adapter) first, or as an equal choice, for the interviews?
4. What is kept of a reading: the model's raw reply, or only the facts and the reading's record?
5. In which language does a fact read, when the answer is in another language?

## Why it matters

Phase 4 is the first time a company's own words leave its server ([[interviews]], fact 1). Phase 3 tests the key with a fixed sentence and sends nothing of the company ([[model-provider-keys-the-live-test-and-what-leaves-the-server]]).

### What is decided

- Q3 (Decided 2026-11-26): "the customer's own key for a hosted model at first, behind a layer that lets a local model be swapped in later" ([[spec-q03-ai-models-selfhosted-install-use]]).
- O-Q2: Anthropic, and any service that speaks the OpenAI API.
- The prototype's step 4: sent to the provider are "Interview answers, so the model can read them", playbook text and cases; never sent are keys and passwords, fields hidden from agents, and anything from a system that is not connected. "Nothing is sent until the first interview starts." "OpenAI, Azure OpenAI and most local model servers are OpenAI-compatible."
- Decision 18: answers in any language; the company's words keep their spelling.

### What the intent implies

The self-hosted constraint's reason is "data and agent activity must stay in the customer's network". The positioning ranks "Self-hosted" third, and the smaller point "What leaves the network" calls a hosted model "the exception, so it is stated". Interview answers are among the most sensitive text the product will hold: who approves what, who covers for whom, what the company never wants seen. The reason asks at the least that the person knows before the first answer that it leaves, and that no more leaves than the reading needs.

### 1. Which model

| Option | Cost or risk |
| --- | --- |
| A. The model chosen at step 4, for everything | One choice for the org admin. The step 4 record has no model name yet; phase 3's question proposes adding it |
| B. A model Observatory names for each provider, for reading | Good results by default. Goes out of date as providers retire models; a compatible service's names are its own |
| C. The org admin picks a model for interviews, from the provider's list | Most control; one more choice in setup, with a word ("model") that needs a plain explanation |

### 2. What one reading sends

The plan proposes: the fixed instruction (in the repository), the question as shown, the one answer, the text of a document attached to that answer, and the fact kinds the question may yield. Never: another answer, earlier facts, names of people not in the answer, keys, the audit log, anything from a system.

| Option | Cost or risk |
| --- | --- |
| A. One answer per request, as above | The provider sees one answer at a time. The model cannot use an earlier answer to resolve "the CEO" or "the same as before"; the set's follow-ups do that work |
| B. The answer and the facts confirmed so far in this interview | Better readings of answers that refer back. Each request then carries more of the company |
| C. The whole interview at the end | Fewest requests. No "What I understood" after each answer, which decision 2 requires |

### 3. A local model

A company can already point the OpenAI-compatible adapter at a model server on its own network (O-Q2). Then nothing leaves. Small models may read worse; nobody has measured it for these questions.

| Option | Cost or risk |
| --- | --- |
| A. Equal choice at step 4, as the prototype shows | As decided. Most companies will choose a hosted model |
| B. Step 4 names the local option first for companies that must keep everything inside | True to the reason of the constraint. A local model needs a server with enough memory and speed; the install guide must say how, without naming a price |
| C. The five-person test also runs one local model, and the result decides how the screen speaks of it | Evidence before wording. Needs Q to run or name a model server |

### 4. What is kept of a reading

The constraint "every run is explainable" asks that each setting can be traced. Keeping the model's raw reply helps explain a strange fact, but the reply repeats the answer's words, so it would hold a copy of every passage, which blanking would then have to reach too.

| Option | Cost or risk |
| --- | --- |
| A. Keep the facts and the reading's record (provider, model, time, outcome word, token counts); not the raw reply | No second copy of the answer. A fact is explained by its source words in the answer, which the server checked |
| B. Keep the raw reply as well | More to explain with. A second copy to blank, keep and protect |

### 5. The language of a fact

| Option | Cost or risk |
| --- | --- |
| A. A fact reads in the answer's language, names and the company's words as written | True to the answer. The screens are in English and a fact may not be |
| B. A fact reads in English, with names and the company's words kept as written | One language on screen, as O17 says. The model translates, which is one more place to misread |

### Claude's recommendation

1: A, with the model name added at step 4 as phase 3's question proposes. 2: A. 3: C, and then B if the local model reads well enough. 4: A. 5: B. These are Claude's; Q decides.

### What it blocks

M1 (the test kit needs a model), C1, C2 and C4 of [[interviews]], and the words of B5.

## Answer

Not answered.
