---
title: "The model provider's key: what does the live test send and cost, which model does it name, and what leaves the company's server?"
type: question
project: observatory
status: open
priority: P2
owner: Q
created: 2026-12-02
updated: 2026-12-02
sources:
  - intent/first-release/intent.md
  - docs/spec/functional-spec.md
  - docs/proposals/onboarding/src/setup.js
  - crates/observatory-cli/templates/compose.yaml
related:
  - "[[keys-and-sign-in]]"
  - "[[server-route-to-the-internet]]"
  - "[[spec-q03-ai-models-selfhosted-install-use]]"
  - "[[setup-and-onboarding-decisions]]"
  - "[[licences-of-what-phase-3-adds]]"
  - "[[who-starts-and-looks-after-the-vault]]"
  - "[[audit-log-choices]]"
  - "[[observatory-server]]"
  - "[[interviews]]"
  - "[[which-model-reads-answers-into-facts-and-what-it-is-sent]]"
tags:
  - ai-model
  - security
  - self-hosted
  - phase-3
---

## Question

1. What does "Test the model" send to the provider, and what does that cost the company?
2. Which model does the test, and later the product, name? The spec's record has no field for it.
3. What are the exact words of "What leaves your network", when phase 3 itself sends none of it?
4. Where does the key live between the form and the vault, and what of a failed test may be shown, logged and recorded?

## Why it matters

### What is decided

- The first release supports Anthropic and any service that speaks the OpenAI API (O-Q2), with the company's own key, "behind a layer that lets a local model be swapped in later" ([[spec-q03-ai-models-selfhosted-install-use]]).
- "The key goes straight to the vault." The record "Model provider": provider, address, key reference in the vault, last test.
- "The AI model step lists what is sent to the provider and what never is", because "the positioning promises data stays in the customer's network; a hosted model is the exception, so it is stated" ([[setup-and-onboarding-decisions]]).
- When the test fails: "Which check failed, in plain words. Fix the key or provider and test again. Interviews stay closed until it passes."
- The prototype's three checks: reached the provider; the key was accepted; "The model answered in 1.4 seconds". The time is sample data. Its lists: sent to the provider are interview answers, playbook text, and the cases a playbook works on; never sent are keys and passwords, fields hidden from agents, and anything from a system that is not connected. And: "Nothing is sent until the first interview starts."

### What the intent implies

The self-hosted constraint gives its reason: "data and agent activity must stay in the customer's network". A plan that keeps the wording and sends a company's text to a provider in a test would defeat it. So the live test must carry nothing of the company: no name, no email, no answer. And the prototype's sentence "Nothing is sent until the first interview starts" must be true: the test sends something, so either the sentence changes or it means "nothing of yours".

### 1. What the test sends

| Option | Proves | Cost or risk |
| --- | --- | --- |
| A. One smallest request for an answer: a fixed, harmless text of a few words, with the answer cut short | All three checks, the third truly: a model answered | A few tokens on the company's bill at each press. Claude names no price: none was checked. The fixed text is the same for every install and says nothing of the company |
| B. Only ask the provider for its list of models | Reached, and the key accepted | Costs nothing, by Claude's knowledge of both APIs. It does not prove that the key may use a model, or that the account can pay; the third check would then be untrue |
| C. B first, then A only if B passes | Each check is its own call, so "which check failed" is exact | Two calls. The clearest answers |

Some OpenAI-compatible servers do not offer a list of models; the adapter must cope with that.

### 2. The model's name

The form in the prototype has a provider, an address and a key. No model. But every request for an answer must name one, and for a compatible service the names are whatever that service calls its models.

| Option | Cost or risk |
| --- | --- |
| The step asks for the model, chosen from the provider's own list when it gives one, typed otherwise | True to how the APIs work. One more field, with a word ("model") that needs a plain explanation; a change to a Decided screen |
| A name built into Observatory for Anthropic; asked for a compatible service | The short form for the common case. A built-in name goes out of date as a provider retires models, and an install cannot be fixed without a new version |
| Observatory picks the first model that the list gives | No field. It may pick a model that is wrong or costly for the work |

The record "Model provider" would gain the field. Which model the product should use for interviews is phase 4's; this phase needs a name only to test.

### 3. The words of "What leaves your network"

The lists in the prototype describe later phases. In this phase the true statement is shorter: the test sends the key and a fixed sentence, and nothing of the company. Q decides whether step 4 shows the prototype's full lists now, as a promise of what later phases will send, or only what is true today with the rest added when it becomes true. The wording rules of `app/wording.test.ts` forbid a promise of what is not built.

### 4. The key, and a failed test

| Point | What the plan proposes, for Q to change |
| --- | --- |
| The path of the key | From the request's body into memory, to the vault, then wiped. Never in the database, a log, an audit event, the settings or an error's text. The route sets its own body limit |
| Order | The key is written to the vault before the test, so that the test reads it as later use will. A failed test leaves the key in the vault, marked untested; a new key replaces it |
| The provider's reason | A provider's error text can repeat parts of the request. So it is mapped to one of a fixed list of reasons (wrong key, no credit, no such model, not this kind of service, no answer in time, refused for another reason), and the raw text is neither shown nor logged. This is how the plan reads "the provider's reason in plain words" |
| The address of a compatible service | Typed by an org admin, called by the server. It can point inside the company's network, which is the wanted case for a local model server, and so cannot be refused. The route out decides what it can reach ([[server-route-to-the-internet]]) |
| Who pays | The company, on its own key. The test's cost should be said on the screen if option A or C is chosen |

### Claude's recommendation

1C. 2: ask for the model, from the provider's list where there is one; record it. 3: say only what is true in this version, and that the test sends the key and one fixed sentence. 4: as proposed. These are Claude's; Q decides. Point 2 and point 3 change a Decided screen.

### What it blocks

C1 (what the adapters do in a test) and C3 (the words). C4 needs Q's own keys at the two providers.

Noted on 2026-12-02: which model reads interview answers, what one reading sends, and what is kept of it are asked in [[which-model-reads-answers-into-facts-and-what-it-is-sent]], from the draft plan of phase 4 ([[interviews]], step C1). Its option A builds on point 2 of this page: a model name in the record "Model provider". Phase 4 is where the prototype's sentence "Nothing is sent until the first interview starts" stops being about the future.

## Answer

Not answered.
