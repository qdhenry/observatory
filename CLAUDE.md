# Observatory

Observatory is a self-hosted platform for AI-native business operations. The back end is Rust. The front end is NSH (Native Shell, https://nsh.dev), written in TSX.

## State of the repository

The first features are being built, from the plan `wiki/plans/install-and-claim.md` (phase 2: install and claim). Its ticked steps say what exists. The server crate starts, reads its settings, answers two health addresses, and shapes its errors and its logs. It has no product feature yet. `app/` is still the NSH starter.

Do not start feature work from the spec alone. The functional spec in `docs/spec/functional-spec.md` is a draft for validation. Its implementation plan, backlog and gap register are not written yet. Feature work starts from a plan in `wiki/plans/`.

## Layout

- `crates/` holds the Rust back end. The root `Cargo.toml` is a workspace with `members = ["crates/*"]`. Add a new crate as a new folder under `crates/`.
- `crates/observatory-server/` is the server crate. It has a library (`src/lib.rs`) and a binary (`src/main.rs`). `wiki/components/observatory-server.md` describes its command line, its settings file, its error answers and its logs.
- `app/` holds the NSH front end. It is built by the `nsh` command, not by Cargo, so the workspace excludes it. `app/App.tsx` is the entry and `app/nsh.json` is the app's configuration.
- `docs/spec/` and `docs/prototype/` hold dated copies of the spec and the prototype. `docs/README.md` records the live links and export dates.
- `scripts/lint.sh` is the back-end gate. `scripts/check_suppressions.py` is its suppression step: it fails on `#[allow(..)]` and on `#[expect(..)]` without a reason. `scripts/check_licences.py` is its licence step: it runs cargo-deny against `deny.toml` and fails when `THIRD-PARTY-NOTICES.md` is out of date. `scripts/with-test-database.sh` is its database step: it starts a throwaway PostgreSQL 19 in Docker, runs a command with `OBSERVATORY_TEST_DATABASE_URL` set, and removes the container.
- `docs/proposals/` holds proposals that are not in the spec yet, each with its screens, sources and evidence. Nothing there is a requirement until Q accepts it into the spec.
- `intent/` holds one folder per change, each with an `intent.md`: what is wanted, why, and under which constraints. `intent/README.md` has the template and the rules.
- `wiki/` is the project wiki: plans, decisions, work done, documentation and open questions. It is the source of truth; `AGENTS.md` says how to use it and `wiki/_schema/SCHEMA.md` holds its rules.
- `plans/` holds the plans written before the wiki existed. New plans go in `wiki/plans/`.
- `PRODUCT.md` records confirmed product facts for design work: users, positioning, constraints, brand commitments and the accessibility standard. Read it before any front-end design work. Update it when Q confirms a product decision.

## Commands

Run these from the repository root.

- Back end: `cargo build`. Run the server on this machine with `cargo run -p observatory-server -- serve --local`; it answers at `http://127.0.0.1:8080`, and `--port` chooses another port.
- Back end tests: `./scripts/with-test-database.sh cargo test`. The tests need a database, and plain `cargo test` has none. The script starts a throwaway PostgreSQL 19 in Docker, gives the tests its address in `OBSERVATORY_TEST_DATABASE_URL`, and removes it afterwards, also after a failure or Ctrl-C. It needs Docker, running, and python3.
- Back end checks: `./scripts/lint.sh`. It must pass before a commit. It runs the licence check, clippy, the format check, the doc build and the tests, all with warnings as errors. It needs cargo-deny at the version the script pins, Python 3.11 or newer, and Docker, running. It checks Docker first, and says "Start Docker, then run the gate again." when Docker is not running. CI runs the same script (`.github/workflows/rust.yml`).
- Security advisories: `cargo-deny --locked --workspace check advisories`. It is not part of the gate, because it needs the network. A separate CI job (`.github/workflows/advisories.yml`) runs it when `Cargo.lock` changes and once a day. Its rules are in the `[advisories]` table of `deny.toml`. Do not add an advisory to `ignore` without a reason and Q's agreement.
- **CI is paused.** Q had CI switched off on GitHub on 2026-11-28, until Q says to turn it on again. The gate on your own machine is the check, and a step whose check names CI is checked locally, in an `ubuntu:24.04` container where it needs Linux. For the gate, `./scripts/gate-in-linux.sh` does this: it runs the workflow's steps in such a container. For any other check, give the container Docker's socket (`--volume /var/run/docker.sock:/var/run/docker.sock`) and the `docker.io` package, start it on Docker's default network (no `--network`), and run the gate in it as root, because the socket in the container belongs to root. The test database script then finds the server's address by itself. Do not turn CI on again without Q's word. It is off in GitHub's settings, not in the workflow files; `wiki/decisions/ci-paused-on-github.md` has the three commands that turn it on. While it is off, run the advisories check by hand when dependencies change.
- Front end: `nsh run app` (macOS window with hot reload), `nsh run app --target web`, `nsh check app` (type check), `nsh test app`.

## Conventions

- **Intent:** read the change's `intent/<change>/intent.md` before you write a spec or a plan for it, and name that file in the plan. If a change has no intent file, draft one from `intent/README.md` and ask Q to accept it first. Only Q sets `Status: accepted`. The intent states the reason behind each constraint, and a plan that honours the wording but defeats the reason is wrong.
- **Plans:** save each plan to `wiki/plans/` as `kebab-case.md`, named after its subject, starting from `wiki/_schema/templates/plan.md`.
- **Rust:** edition 2024. The toolchain version is pinned in `rust-toolchain.toml`.
- **Rust lints:** every lint level lives in the root `Cargo.toml`. Thresholds and banned methods live in the root `clippy.toml`, and formatting in `rustfmt.toml`. Each crate has `[lints] workspace = true` in its manifest and `#![forbid(unsafe_code)]` at the top of every crate root (`lib.rs`, `main.rs`). The gate script fails when either is missing. Do not set a lint level in a crate.
- **Dependencies:** declare a third-party crate once, in `[workspace.dependencies]` in the root `Cargo.toml`, with `default-features = false` and only the features in use. A crate takes it with `workspace = true`.
- **Server:** read `wiki/components/observatory-server.md` before you change the server. A handler returns the crate's error type and never builds an error body by hand. Log the path of a request only: never a query string, a header or a body. Add every route before the layers are put around the router.
- **Lint suppressions:** fix the code first. If a suppression is right, use `#[expect(lint, reason = "...")]` on the smallest item. `#[allow]` and a suppression without a reason fail the gate. Never lower a workspace level to silence one site.
- **Toolchain bumps:** a new clippy adds lints. After a change to `rust-toolchain.toml`, run `./scripts/lint.sh` and fix what it reports in the same change.
- **NSH:** read the model-readable docs at https://nsh.dev/llms.txt before writing front-end code. Every page there is also served as Markdown at its URL plus `.md`. Text must sit inside a `<Text>` element. Style with Tailwind classes and theme tokens.
- **Design sources:** the copies in `docs/` are snapshots and can be out of date. Check the export date in `docs/README.md`. Do not edit the copies by hand. Refresh them from the live versions instead.
- **Prototype:** the prototype's sample data (names, vendors, numbers) is illustration only. The spec marks each behaviour as Decided, Shown or Inferred. Treat Inferred behaviour as an open question, not as a requirement.
- **License:** Apache 2.0, in `LICENSE`. A new crate takes `license.workspace = true`. Dependencies may use MIT, Apache-2.0, BSD, ISC, Unicode, zlib or MPL-2.0 licences only. Q added the zlib licence on 2026-11-28, because `sqlx` needs it. Q accepted MPL-2.0 on 2026-11-28, on condition that a third-party notices file names each such crate and where its source is. Q allowed the SIL Open Font License 1.1 on 2026-11-29, for font files only; the gate does not check fonts, so check a font's licence by hand and put its licence text beside the files. The gate enforces the list for crates through `deny.toml`. Do not add a licence there: only Q widens the list. An MPL-2.0 crate needs one exception line in `deny.toml` with its exact version, and then `python3 -I scripts/check_licences.py --write-notices`, which writes `THIRD-PARTY-NOTICES.md`. Do not edit that file by hand.
- **App id:** `app/nsh.json` still has the generated id `com.example.observatory`. Set the real id before the app is packaged for release.

@AGENTS.md
