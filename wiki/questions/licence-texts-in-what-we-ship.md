---
title: "Where do the licence texts of our dependencies go in what we ship?"
type: question
project: observatory
status: answered
priority: P2
owner: Q
created: 2026-11-28
updated: 2026-12-02
sources:
  - https://www.apache.org/licenses/LICENSE-2.0
  - https://opensource.org/license/mit
  - https://opensource.org/license/bsd-3-clause
  - https://github.com/EmbarkStudios/cargo-about
  - THIRD-PARTY-NOTICES.md
  - deploy/Dockerfile
  - deploy/about.toml
  - scripts/check_licence_texts.py
related:
  - "[[install-and-claim]]"
  - "[[licence-check-in-the-gate]]"
  - "[[repository-public-date]]"
  - "[[dependency-licences-and-advisories]]"
  - "[[app]]"
  - "[[open-font-licence-for-fonts]]"
  - "[[images-and-start]]"
  - "[[deploy]]"
  - "[[licences-of-the-nsh-runtime]]"
  - "[[images-and-start-choices]]"
  - "[[licences-of-what-phase-3-adds]]"
tags:
  - licence
  - dependencies
  - build
---

## Question

The server image and the host tool will contain compiled code from about 330 third-party crates. Most of their licences ask that the copyright notice and the licence text travel with every copy, including a compiled one:

- MIT: the notice "shall be included in all copies or substantial portions of the Software".
- BSD-2-Clause and BSD-3-Clause: a copy in binary form must reproduce the notice "in the documentation and/or other materials provided with the distribution".
- Apache-2.0, section 4: give recipients a copy of the licence, and carry over any `NOTICE` file.

`THIRD-PARTY-NOTICES.md` covers the MPL-2.0 crates only, because that was the condition Q set for MPL-2.0. Nothing in [[install-and-claim]] puts the other licence texts into the image or beside the host tool. Should a step be added that does, and where?

## Why it matters

Without the texts, a company that receives the image does not get what those licences ask us to pass on. It matters from the first time anyone outside receives a build: step B5 installs on a real server, and the repository is to become public ([[repository-public-date]]).

It does not block step A1, which this question came out of ([[licence-check-in-the-gate]]). It shapes step B3, which writes the build file.

| Option | Effect |
| --- | --- |
| Generate one file with every dependency's licence text during the image build, and put it in the image and beside the host tool | The texts always match what was compiled. One more tool in the build, such as `cargo-about` (MIT or Apache-2.0). About half a day in step B3 |
| Write the file by hand | No new tool. It goes stale with every dependency change, and about 330 crates make it long |
| Leave it until the repository becomes public | No work now. Step B5 hands a build to a real server without the texts |

Claude recommends the first option, as an added part of step B3.

## Answer

Q decided on 2026-11-28: generate the file during the image build. It is decision 2 of [[dependency-licences-and-advisories]].

Step B3 of [[install-and-claim]] carries the work: one file with every dependency's licence text, in the image and beside the host tool.


Found in step F1 on 2026-11-29 ([[app]]): what ships is more than Rust crates. The image will hold the packaged web app, with the fonts DM Sans and DM Mono under the SIL Open Font License ([[open-font-licence-for-fonts]]; their `OFL.txt` files are in `app/assets/fonts/`) and NSH's runtime. The file of B3 must cover those too. The gate's licence check reads Rust crates only, so it does not see them.

Built in step B3 on 2026-11-29 ([[images-and-start]], [[deploy]]). The build writes `THIRD-PARTY-LICENCES.txt` into the image, at `/usr/share/observatory/`, and beside the host tools in `target/deploy/`. It holds:

| Part | Source |
| --- | --- |
| The crates compiled into the server and the host tool, for x86-64 and arm64 | `cargo-about` 0.9.3, checked against `cargo tree` lists of what is compiled |
| Rust's standard library | The pinned toolchain's notices, as text |
| musl | Its `COPYRIGHT`, v1.2.5 |
| DM Sans and DM Mono | Their SIL Open Font License texts ([[open-font-licence-for-fonts]]) |
| NSH | Its licence, and its list of the JavaScript packages in its browser runtime |

The build fails when a compiled crate has no entry, or when a required licence text is missing. **Its limits**, which its first lines state: it does not cover the Rust crates compiled into NSH's browser runtime (`nsh.<digest>.wasm`), nor the origin and licence of `nsh-syntaxes.<digest>.bin` and `nsh-math.<digest>.bin`, because NSH publishes neither ([[licences-of-the-nsh-runtime]]); nor the files of the server image's base, whose notices the image carries in `/usr/share/doc/`. A new MPL-2.0 crate needs its entry in `deploy/about.toml` as well as in `deny.toml`.
