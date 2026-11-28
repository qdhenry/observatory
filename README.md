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
| `docs/prototype/` | A dated copy of the Claude Design prototype (13 screens and the unified app). |
| `scripts/lint.sh` | The back-end gate. CI runs the same script. |
| `intent/` | One `intent.md` per change: what is wanted, why, and under which constraints. |
| `plans/` | Implementation plans, one Markdown file per plan. |

## What you need

- Rust, installed with [rustup](https://rustup.rs). `rust-toolchain.toml` pins the version, and rustup installs it on first use.
- The `nsh` command: `brew install longbridge/tap/nsh`. This repository was set up with nsh 0.7.2.

## Commands

Run these from the repository root.

| To do this | Run |
|---|---|
| Build the back end | `cargo build` |
| Run the server | `cargo run -p observatory-server` |
| Test the back end | `cargo test` |
| Check the back end before a commit (lints, format, docs, tests) | `./scripts/lint.sh` |
| Format the back end | `cargo fmt --all` |
| Run the front end in a macOS window, with hot reload | `nsh run app` |
| Run the front end in a browser | `nsh run app --target web` |
| Type check the front end | `nsh check app` |
| Test the front end | `nsh test app` |

## Design sources

The spec and the prototype are maintained on claude.ai. The copies in `docs/` are snapshots. See [docs/README.md](docs/README.md) for the links and the export dates.

## License

Observatory is licensed under the [Apache License 2.0](LICENSE). The repository is private for now; the date it becomes public is not decided.
