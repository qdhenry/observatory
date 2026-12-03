# Observatory

Observatory is a self-hosted platform for AI-native business operations. A business unit describes a process in plain words, Observatory turns it into rules that AI agents run, and every run is logged, explainable and governed by an admin.

The first features are being built, from the plan in [wiki/plans/install-and-claim.md](wiki/plans/install-and-claim.md). Today one command installs Observatory from files that this repository builds: the host tool `observatory` checks the server, writes the install's files, starts the containers, and prints the address and the first setup code. The server serves the app, makes and checks the setup code that claims a fresh install, gives a claim ticket for a correct code, creates the first org admin's account with a passkey, which claims the install and signs the person in, signs a person in with that passkey and out again, says who is signed in, resets the first org admin with a one-time code, and tells the browser where setup stands. While single sign-on works, the first org admin's account also needs a one-time recovery code to sign in; nothing turns that on yet, and the phase that brings single sign-on hands the codes out. The app has its shell, step 1's form, where a person types the setup code, and step 2's form, where the first person gives their name, work email and the company's name and makes a passkey. It has the sign-in, where a person signs in with the passkey, and the reset, where a first org admin who lost the passkey types the code that `observatory reset-admin` printed on the server and makes a new one. A signed-in person can sign out. So a fresh install lands on step 1, the first account can be created in the browser, and its person can come back. The page after step 2 says that the first two steps of setup are done, that the next step, the vault, comes with a later version, and how to come back. The macOS app shows one notice that points to the browser. A browser test of the installed product exists: `scripts/test-install.sh --browser-test` drives a real Chromium through the claim, the first account, the sign-in and a reset of an installed trial, and then finds none of the run's codes and tokens in what the install wrote. It has run on developers' machines only, because CI is paused. Phase 2, install and claim, is built except for those two steps: the install test in CI, which waits until CI is turned on again, and an install on a real server. No install has run on a real server, on x86-64, or with a passkey of a real device. [wiki/docs/install-guide.md](wiki/docs/install-guide.md) says how to install Observatory and create the first account, and what is not proven yet. [wiki/docs/phase-2-open-points.md](wiki/docs/phase-2-open-points.md) gathers what waits for a decision. (Until 2026-12-02, later that day, the last sentence read: "What comes next: the install test in CI, and an install on a real server." Until 2026-12-02 the last sentences read: "What comes next: the install test in CI, an install on a real server, and a browser test of the installed product." Until 2026-12-01 this read: "The page after step 2 is a placeholder. What comes next: that page, the install test in CI, an install on a real server, and a browser test of the installed product.")

The next phase, keys and sign-in, has an approved plan: [wiki/plans/keys-and-sign-in.md](wiki/plans/keys-and-sign-in.md), approved by Q on 2026-12-03, with Q's decisions of that day in [wiki/decisions/keys-and-sign-in-decisions.md](wiki/decisions/keys-and-sign-in-decisions.md). It brings the vault and the recovery kit, the AI model's key, single sign-on through OpenID Connect (SAML comes in a later release), local accounts with invites, and the macOS app's sign-in. Nothing of it is built yet. The install on a real server, step B5 of phase 2, is deferred by Q since 2026-12-03, so phase 3 is proven on a local install until it is done. The plans of phases 4 and 5 are drafts in `wiki/plans/`.

## Layout

| Path | What it holds |
|---|---|
| `crates/` | The Rust back end. One Cargo workspace, one crate per folder. |
| `crates/observatory-server/` | The server crate. `observatory-server serve` answers `/healthz`, `/readyz`, `GET /api/v1/status`, `POST /api/v1/setup/claim`, `GET /api/v1/setup`, `POST /api/v1/setup/account/options` and `POST /api/v1/setup/account` (the first account, with a passkey), `POST /api/v1/sign-in/options`, `POST /api/v1/sign-in`, `POST /api/v1/sign-out` and `GET /api/v1/me` (signing in and out, and who is signed in), `POST /api/v1/reset/options` and `POST /api/v1/reset` (a new passkey for the first org admin, with a reset code), and serves the web app from the folder that the setting `web_app` names; `observatory-server admin` prepares and migrates the database, and makes a setup code or a reset code; `healthcheck` and `status` ask the running server. `settings.example.toml` in that folder shows the settings file. |
| `crates/observatory-cli/` | The host tool, the program `observatory`. `observatory install` checks a Linux server with Docker, writes the install's files into `/etc/observatory/`, starts the containers, and prints the address and the first setup code. `observatory status` says what runs; `observatory setup-code` makes a new code. `observatory reset-admin` prints a one-time code with which the first org admin makes a new passkey; using it removes that admin's earlier passkeys and sessions. |
| `app/` | The front end, an [NSH](https://nsh.dev) app written in TSX. Today it is the setup shell (theme, wording, the client of the server), step 1's and step 2's forms, the sign-in with the reset and the sign-out, the page after them, which says where setup stands in this version, and the macOS app's notice (was "and a placeholder for the page after them" until 2026-12-01). `app/assets/` holds the fonts and the browser page's icon. `app/web/host.js` is the page host script, which makes passkeys in the browser and signs in with them; the app may call four functions of it, which `app/nsh.json` grants by name. `app/api/generated/` holds TypeScript types made from the server's Rust types. `app/ui/TextField.tsx` is the field that every form uses. `app/api/setup-code-reading.json` says how a typed setup code is read; the server's tests and the app's both check it. |
| `deploy/` | The build of what a company installs. `deploy/Dockerfile` makes the server image, the host tool for Linux on x86-64 and arm64, and `THIRD-PARTY-LICENCES.txt`; `deploy/build.sh` writes them into `target/deploy/`, with an images file and `SHA256SUMS`. |
| `docs/spec/` | A dated copy of the functional spec. |
| `docs/prototype/` | A dated copy of the Claude Design prototype (22 screens and the unified app). |
| `scripts/lint.sh` | The gate, for the back end and the app. CI runs the same script when CI is on. |
| `scripts/gate-in-linux.sh` | Runs the gate in an `ubuntu:24.04` container, the Linux check while CI is paused. |
| `scripts/check_generated_types.py` | Checks that `app/api/generated/` is what the Rust types give; `--write` rewrites it. |
| `scripts/check_licence_texts.py` | Checks the shipped licence file against the crates that are compiled. The image's build runs it. |
| `scripts/test-install.sh` | The install test: builds the files, installs a local trial from them, checks it through the front, and takes it down. |
| `scripts/browser_test.py` | The browser test of the installed product, which the install test runs with `--browser-test`: a real Chromium goes through the claim, the first account, the sign-in and a reset, and then nothing the install wrote may hold a code or a token. Python's standard library alone. Its self-test in `scripts/tests/` runs in the gate, and fails when a field or a button of `app/wording.ts` that the test presses is renamed. |
| `scripts/test-install-in-linux.sh` | Runs the install test with the browser test in an `ubuntu:24.04` container, the Linux check of both while CI is paused. `.github/workflows/install.yml` runs the same command on GitHub's runner once CI is on; it has never run. |
| `scripts/with-test-database.sh` | Runs a command beside a throwaway PostgreSQL 19 in Docker, and removes the server afterwards. The gate runs the tests with it. `scripts/with-test-database.py` beside it does the parts that bash cannot do well. |
| `deny.toml` | The rules for every dependency: the licences it may use, which the gate checks, and the known security advisories, which a separate CI job checks. |
| `THIRD-PARTY-NOTICES.md` | Names each dependency under MPL-2.0 and where its source is: today the six crates of the passkey library, `webauthn-rs`. `scripts/check_licences.py` writes it. |
| `intent/` | One `intent.md` per change: what is wanted, why, and under which constraints. |
| `wiki/` | The project wiki: plans, decisions, work done and open questions. New plans go in `wiki/plans/`. The install guide is `wiki/docs/install-guide.md`. |
| `docs/proposals/` | Proposals that are not in the spec. `spec-changes-after-phase-2/` lists where what was built differs from the spec. Nothing there is a requirement until Q accepts it. |
| `plans/` | The plans written before the wiki existed. Kept for its history. |

## What you need

- Rust, installed with [rustup](https://rustup.rs). `rust-toolchain.toml` pins the version, and rustup installs it on first use.
- cargo-deny, for the licence check in the gate: `cargo install --locked cargo-deny@0.22.2`. `scripts/lint.sh` pins the version, and it prints this command when the installed version is missing or differs. The gate runs the program `cargo-deny` itself, so it must be on the `PATH`.
- Python 3.11 or newer as `python3`, for the same check and for the gate's check of lint suppressions. The Python that ships with macOS is older: `brew install python`.
- Docker, running, with its Compose plugin (2.20.2 or newer for an install), for the back-end tests and so for the gate. Building the image also needs `buildx` and the network. On a Mac, that is [Docker Desktop](https://www.docker.com/products/docker-desktop/). The tests run against a throwaway PostgreSQL 19 that `scripts/with-test-database.sh` starts in Docker and removes afterwards. The first run downloads the image, about 170 MB.
- The `nsh` command, at the version `app/nsh.json` names (now 0.7.2); the gate checks it. On a Mac: `brew install longbridge/tap/nsh`. On Linux: `curl -fsSL https://nsh.dev/install.sh | NSH_VERSION=v0.7.2 sh`. The first `nsh check` downloads TypeScript 7, about 9 MB.
- A Chrome or Chromium, for the browser test of the installed product only (`scripts/test-install.sh --browser-test`). On a Mac: `brew install --cask chromium`. On Linux, `--browser docker` needs none. The gate needs none.

## Commands

Run these from the repository root.

| To do this | Run |
|---|---|
| Build the back end | `cargo build` |
| Run the server on this machine. It listens on `http://127.0.0.1:8080`, and `--port <PORT>` chooses another port. It has no database, so `/readyz` answers 503 and the API answers `not_ready` | `cargo run -p observatory-server -- serve --local` |
| Run the server with a settings file, as an install does. Start the file from `crates/observatory-server/settings.example.toml` | `cargo run -p observatory-server -- serve --config <PATH>` |
| Test the back end. Docker must be running: the script starts a throwaway PostgreSQL 19 for the tests and removes it afterwards. Plain `cargo test` has no database | `./scripts/with-test-database.sh cargo test` |
| Check everything before a commit (licences, lints, format, docs, generated types, the app's type check and tests, the tests). Docker must be running | `./scripts/lint.sh` |
| Run the same gate on Linux, in an `ubuntu:24.04` container | `./scripts/gate-in-linux.sh` |
| Rewrite the app's generated types after a change to a Rust type of the API or to the error codes | `python3 -I scripts/check_generated_types.py --write` |
| Build the server image, the host tools and the licence file into `target/deploy/`. Add `--platform linux/amd64` or `linux/arm64` for another processor type. Not part of the gate | `deploy/build.sh` |
| Try an install on this machine, after `deploy/build.sh`. It checks Docker and the port, writes a local trial's files into the folder, starts it, and prints the address and a setup code. `--port <PORT>` chooses another port than 80 | `cargo run -p observatory-cli -- install --local --dir <FOLDER> --images target/deploy/observatory-images-<VERSION>-<ARCH>.tar` |
| Say what runs in that trial, or make a new setup code | `cargo run -p observatory-cli -- status --dir <FOLDER>`, `cargo run -p observatory-cli -- setup-code --dir <FOLDER>` |
| Make a reset code for that trial's first org admin, once the trial is claimed. Open the printed address, press "I have a reset code" at the sign-in, and enter the code. Using it removes that admin's earlier passkeys and sessions | `cargo run -p observatory-cli -- reset-admin --dir <FOLDER>` |
| Take that trial down and remove its data | `docker compose --file <FOLDER>/compose.yaml down --volumes`, then remove the folder |
| Run the install test: build, install a trial, check it, take it down. As a user who is not root and may use Docker. `--keep` leaves the trial running | `scripts/test-install.sh` |
| Run the install test with the browser test. It needs a Chrome or Chromium on this machine, and says so before it builds; `--browser docker` uses a pinned Chromium image instead, on Linux. It is not part of the gate, and nothing else runs it while CI is paused | `scripts/test-install.sh --browser-test` |
| Run both in an `ubuntu:24.04` container, as CI will | `scripts/test-install-in-linux.sh` |
| Rewrite `THIRD-PARTY-NOTICES.md` after an MPL-2.0 crate is added to `deny.toml` or changes version | `python3 -I scripts/check_licences.py --write-notices` |
| Check the dependencies for known security advisories. This needs the network. When CI is on, it runs this on every change to `Cargo.lock` and once a day | `cargo-deny --locked --workspace check advisories` |
| Format the back end | `cargo fmt --all` |
| Run the front end in a macOS window, with hot reload | `nsh run app` |
| Run the front end in a browser | `nsh run app --target web` |
| Type check the front end | `nsh check app` |
| Test the front end | `nsh test app` |

Each run of `scripts/with-test-database.sh` removes its own server. A run that is killed without a chance to clean up leaves a stopped container, and a later run removes it once it is two minutes old. To remove them by hand while no run is going on: `docker rm --force --volumes $(docker ps --all --quiet --filter label=observatory.test-database=true)`.

CI on GitHub is paused since 2026-11-28, until Q turns it on again. Both workflows are switched off in the repository's settings, and the files in `.github/workflows/` are unchanged. A third workflow, `install.yml`, was added on 2026-12-01 while CI was off. It runs the install test with the browser test, has never run, and starts with the first push to `main` once CI is on; its job may take up to 60 minutes. Q chose again on 2026-12-03 to keep it off. Until then, run the gate on your own machine, and the advisories check when dependencies change. See [wiki/decisions/ci-paused-on-github.md](wiki/decisions/ci-paused-on-github.md).

## Design sources

The spec and the prototype are maintained on claude.ai. The copies in `docs/` are snapshots. See [docs/README.md](docs/README.md) for the links and the export dates.

## License

Observatory is licensed under the [Apache License 2.0](LICENSE). The repository is private for now; the date it becomes public is not decided.
