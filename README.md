# Observatory

Observatory is a self-hosted platform for AI-native business operations. A business unit describes a process in plain words, Observatory turns it into rules that AI agents run, and every run is logged, explainable and governed by an admin.

This repository is the starting point. It builds and runs, and it has no Observatory features yet. Features start after the functional spec is validated and its implementation plan is written.

## Layout

| Path | What it holds |
|---|---|
| `crates/` | The Rust back end. One Cargo workspace, one crate per folder. |
| `crates/observatory-server/` | The server crate. Today it only prints its name and version. |
| `app/` | The front end, an [NSH](https://nsh.dev) app written in TSX. Today it is the NSH starter counter. |
| `docs/spec/` | A dated copy of the functional spec. |
| `docs/prototype/` | A dated copy of the Claude Design prototype (22 screens and the unified app). |
| `scripts/lint.sh` | The back-end gate. CI runs the same script when CI is on. |
| `deny.toml` | The rules for every dependency: the licences it may use, which the gate checks, and the known security advisories, which a separate CI job checks. |
| `THIRD-PARTY-NOTICES.md` | Names each dependency under MPL-2.0 and where its source is. `scripts/check_licences.py` writes it. |
| `intent/` | One `intent.md` per change: what is wanted, why, and under which constraints. |
| `wiki/` | The project wiki: plans, decisions, work done and open questions. New plans go in `wiki/plans/`. |
| `plans/` | The plans written before the wiki existed. Kept for its history. |

## What you need

- Rust, installed with [rustup](https://rustup.rs). `rust-toolchain.toml` pins the version, and rustup installs it on first use.
- cargo-deny, for the licence check in the gate: `cargo install --locked cargo-deny@0.22.2`. `scripts/lint.sh` pins the version, and it prints this command when the installed version is missing or differs. The gate runs the program `cargo-deny` itself, so it must be on the `PATH`.
- Python 3.11 or newer as `python3`, for the same check. The Python that ships with macOS is older: `brew install python`.
- The `nsh` command: `brew install longbridge/tap/nsh`. This repository was set up with nsh 0.7.2.

## Commands

Run these from the repository root.

| To do this | Run |
|---|---|
| Build the back end | `cargo build` |
| Run the server | `cargo run -p observatory-server` |
| Test the back end | `cargo test` |
| Check the back end before a commit (licences, lints, format, docs, tests) | `./scripts/lint.sh` |
| Rewrite `THIRD-PARTY-NOTICES.md` after an MPL-2.0 crate is added to `deny.toml` or changes version | `python3 -I scripts/check_licences.py --write-notices` |
| Check the dependencies for known security advisories. This needs the network. When CI is on, it runs this on every change to `Cargo.lock` and once a day | `cargo-deny --locked --workspace check advisories` |
| Format the back end | `cargo fmt --all` |
| Run the front end in a macOS window, with hot reload | `nsh run app` |
| Run the front end in a browser | `nsh run app --target web` |
| Type check the front end | `nsh check app` |
| Test the front end | `nsh test app` |

CI on GitHub is paused since 2026-11-28, until Q turns it on again. Both workflows are switched off in the repository's settings, and the files in `.github/workflows/` are unchanged. Until then, run the gate on your own machine, and the advisories check when dependencies change. See [wiki/decisions/ci-paused-on-github.md](wiki/decisions/ci-paused-on-github.md).

## Design sources

The spec and the prototype are maintained on claude.ai. The copies in `docs/` are snapshots. See [docs/README.md](docs/README.md) for the links and the export dates.

## License

Observatory is licensed under the [Apache License 2.0](LICENSE). The repository is private for now; the date it becomes public is not decided.
