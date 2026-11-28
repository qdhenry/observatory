---
title: "May dependencies use the zlib licence, which sqlx needs through foldhash?"
type: question
project: observatory
status: answered
priority: P1
owner: Q
created: 2026-11-28
updated: 2026-11-28
sources:
  - https://crates.io/crates/foldhash
  - https://spdx.org/licenses/Zlib.html
  - https://opensource.org/license/zlib
  - deny.toml
  - CLAUDE.md
related:
  - "[[install-and-claim]]"
  - "[[licence-check-in-the-gate]]"
  - "[[install-and-claim-decisions]]"
  - "[[install-and-claim-technical-choices]]"
  - "[[dependency-licences-and-advisories]]"
tags:
  - licence
  - dependencies
  - phase-2
---

## Question

The licence rule allows MIT, Apache-2.0, BSD, ISC, Unicode and MPL-2.0. May dependencies also use the zlib licence (SPDX id `Zlib`)?

The crate `foldhash` 0.2.0 is under the zlib licence only. `sqlx` 0.9.1 always needs it, through `hashbrown` 0.16.1 and `sqlx-core`. A trial on 2026-11-28 resolved the crates that [[install-and-claim|phase 2]] names and ran the licence check on them. `foldhash` was the only crate the check rejected in the set-up the plan describes. It was still rejected with `sqlx` cut down to `postgres` and `runtime-tokio`, and with `sqlx-core` alone, so no feature choice avoids it.

## Why it matters

It blocks step A4 of [[install-and-claim]], which adds `sqlx`. The [[licence-check-in-the-gate|licence check]] fails the gate as soon as `foldhash` enters `Cargo.lock`. Only Q widens the licence rule.

The zlib licence is short and permissive. It is approved by the Open Source Initiative. It asks three things: do not claim you wrote the original software, mark changed source versions as changed, and keep the notice in source copies. It asks nothing of a program that only uses the crate unchanged.

| Option | Effect |
| --- | --- |
| Add `Zlib` to the allowed list | Step A4 can use `sqlx` as chosen. The rule in `CLAUDE.md` and `deny.toml` each gain one word |
| Allow it for `foldhash` only | Same result today. A second zlib crate later needs a new decision. The check script reserves per-crate allowances for MPL-2.0, so it needs a small change |
| Do not allow it | `sqlx` cannot be used. Choice 3 of [[install-and-claim-technical-choices]] has to change to another PostgreSQL library, and nobody has checked whether another one avoids `foldhash` |

Claude recommends the first option.

Two other licences came up in the same trial. Neither needs a decision, because a feature choice avoids each:

- `CDLA-Permissive-2.0` comes with `webpki-roots`, only when `sqlx` uses rustls with bundled root certificates. Use no TLS inside the container network, or a `-native-roots` feature.
- `Apache-2.0 WITH LLVM-exception` comes only with the `format` feature of `ts-rs`. Leave that feature off.

## Answer

Q decided on 2026-11-28: add the zlib licence to the allowed list. It is decision 1 of [[dependency-licences-and-advisories]].

`deny.toml`, the rule in `CLAUDE.md` and the self-test of the licence check name it since that day. Step A4 of [[install-and-claim]] is no longer blocked by this.

