---
title: "What must the recovery kit hold so that the bundled vault can be recovered?"
type: question
project: observatory
status: answered
priority: P1
owner: Q
created: 2026-11-28
updated: 2026-12-02
sources:
  - https://openbao.org/docs/configuration/seal/static/
  - https://openbao.org/docs/concepts/seal/
  - docs/spec/functional-spec.md
  - docs/proposals/onboarding/src/setup.js
related:
  - "[[onboarding-flow]]"
  - "[[install-and-claim]]"
  - "[[setup-and-onboarding-decisions]]"
  - "[[spec-q11-secrets-vaults-supported]]"
  - "[[emergency-rule]]"
  - "[[emergency-rule-and-reset-decisions]]"
  - "[[emergency-rule-choices]]"
  - "[[keys-and-sign-in]]"
  - "[[vault-versions-and-how-the-bundled-vault-unlocks]]"
  - "[[recovery-kit-shown-once]]"
tags:
  - vault
  - recovery
  - phase-3
---

## Question

Q decided that the bundled OpenBao vault unlocks itself after a restart, with a key kept on the server, and that setup shows a recovery kit once (spec decision O16). The prototype tells the org admin: "If the server is lost or that key is damaged, the recovery kit is the only way back in."

OpenBao can unlock itself from a key file on the same server, with its "static" seal. Its documentation says two things about that mode:

- The recovery keys that OpenBao hands out when it is first set up cannot unlock the vault.
- If the unlock key is lost, the vault's data cannot be recovered, "even from backups".

So the recovery kit gets a company back in only if the kit holds a copy of the unlock key itself. Should it? A kit that holds the unlock key is as sensitive as the vault.

## Why it matters

It decides what step 3 of setup puts in the recovery kit, and whether the sentence in the prototype is true. It blocks step 3.1 of the [[onboarding-flow|onboarding plan]]. It does not block [[install-and-claim|phase 2]], which no longer starts the vault.

OpenBao's documentation also asks for care with this mode: it recommends it only where a source of trust already exists. That is the trade-off Q accepted in decision O16, and the install notes must state it.

Options to weigh when phase 3 is planned:

| Option | Effect |
| --- | --- |
| The kit holds the unlock key | The sentence in the prototype is true. Whoever holds the kit and a backup can open the vault |
| The kit holds no unlock key | Losing the server's key file loses every secret in the vault. Each data connection and the AI model key would have to be entered again |
| Unlock with the company's cloud key service where it has one | No key on the server. Only for companies on one of those clouds; Q set this aside as the default in O16 |

## Answer

Q decided on 2026-11-28: the kit holds a copy of the unlock key, together with the emergency sign-in codes. The sentence in the prototype is then true. Whoever holds the kit and a backup can open the vault, so setup tells the org admin to keep the kit off the server and offline.

Recorded in the spec (revision 123: step 3 of the flow and decision O16), in `PRODUCT.md`, in the prototype's vault step, and in [[setup-and-onboarding-decisions]]. Step 3.1 of the [[onboarding-flow|onboarding plan]] is no longer blocked by this.

Noted on 2026-12-02: phase 3 is planned, as a draft: [[keys-and-sign-in]]. What this answer leaves open is asked on three new pages: how the kit is shown once, and how the copy of the unlock key gets into it ([[recovery-kit-shown-once]]); by which mechanism the vault unlocks, and where the key file is ([[vault-versions-and-how-the-bundled-vault-unlocks]]); and who makes the bundled vault ready ([[who-starts-and-looks-after-the-vault]]).
