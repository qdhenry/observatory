#!/usr/bin/env bash
# The gate. Run it from anywhere before a commit; CI runs the same file.
# It needs six things. rustup: rust-toolchain.toml pins the compiler, clippy and
# rustfmt. cargo-deny, at the version pinned below. Python 3.11 or newer, for the
# suppression check, the licence check and the self-tests of the scripts. Docker, running:
# the tests run against a throwaway PostgreSQL 19 in Docker (scripts/with-test-database.sh).
# Docker's Compose plugin, which the tests of the host tool hand the container files to.
# nsh, at the version app/nsh.json pins, for the app's type check and tests.
# `--locked` makes each step fail when Cargo.lock is out of date, so every run
# checks the same dependency versions.
set -euo pipefail
# A CDPATH from the caller would send the relative `cd` below to a folder of its own.
unset CDPATH
cd -- "$(dirname -- "$0")/.."

# The one place that pins the cargo-deny version. CI reads this line to install the
# same version (scripts/ci-install-cargo-deny.sh). When you change it, change the
# checksum in that script and the install command in README.md in the same commit.
CARGO_DENY_VERSION="0.22.2"

step() { printf '\n==> %s\n' "$*"; }

step "Docker is running"
# The tests need a database, and the gate starts one in Docker. This check comes first, so
# that without Docker the gate says so at once, and not after the minutes that clippy takes.
# When Docker is not running, the person reads: "Start Docker, then run the gate again."
# The check also fetches the PostgreSQL image on the first run, here in the open, and removes
# the stopped test databases that runs killed earlier left behind.
scripts/with-test-database.sh --gate --check

step "Docker has what the tests of the host tool need"
# Those tests hand the files that `observatory install` writes to the real tools: Docker's
# Compose plugin reads each container file, and the Caddy image reads each file of the https
# front. This step comes early for the same reason as the one above. It fetches the Caddy
# image on the first run, here in the open, and not hidden inside a test.
if ! docker compose version >/dev/null 2>&1; then
  echo "The gate needs Docker's Compose plugin; install it (the package docker-compose-plugin, or docker-compose-v2 on Ubuntu), then run the gate again." >&2
  exit 1
fi
# The one place that pins the image is the host tool's source, so the gate reads it there.
front_image=$(sed -n 's/^ *"\(caddy:[^"]*\)";$/\1/p' crates/observatory-cli/src/templates.rs)
if [ -z "$front_image" ]; then
  echo 'The gate found no Caddy image in crates/observatory-cli/src/templates.rs; put the pin back on a line of its own.' >&2
  exit 1
fi
if ! docker image inspect "$front_image" >/dev/null 2>&1; then
  echo "Downloading the Caddy image for the tests of the host tool (once)."
  if ! docker pull --quiet "$front_image" >/dev/null; then
    echo "Docker could not download $front_image; check the network, then run the gate again." >&2
    exit 1
  fi
fi

step "Every crate root forbids unsafe code"
missing=$(find crates \( -path '*/src/lib.rs' -o -path '*/src/main.rs' -o -path '*/src/bin/*.rs' \) \
  -exec grep -L '^#!\[forbid(unsafe_code)\]' {} +)
if [ -n "$missing" ]; then
  printf 'These crate roots lack #![forbid(unsafe_code)]:\n%s\n' "$missing" >&2
  exit 1
fi

step "Every crate inherits the workspace lints"
missing=$(find crates -mindepth 2 -maxdepth 2 -name Cargo.toml \
  -exec sh -c 'grep -A1 "^\[lints\]" "$1" | grep -q "^workspace = true" || echo "$1"' _ {} \;)
if [ -n "$missing" ]; then
  printf 'These manifests lack "[lints] workspace = true":\n%s\n' "$missing" >&2
  exit 1
fi

step "No suppression without a reason, and no #[allow]"
# Clippy's own check misses an inner #![allow(..)], so this check covers it. The script
# reads each attribute whole, so it judges one that rustfmt wrapped over several lines like
# one on a single line. For each place it names the file and the line and prints one sentence:
# 'Use #[expect(lint, reason = "...")] instead of #[allow(..)].' or
# 'Every #[expect(..)] needs reason = "...".'
if ! command -v python3 >/dev/null; then
  echo 'The gate needs Python 3.11 or newer, and there is no python3 on the PATH.' >&2
  exit 1
fi
# `-I` keeps Python to its own standard library. Without it, a file such as
# scripts/tomllib.py or a folder in PYTHONPATH would run in place of a module.
python3 -I scripts/check_suppressions.py crates
# The self-test proves that the check above fails on each form of #[allow(..)], and on an #[expect(..)] with no reason.
python3 -I scripts/tests/test_check_suppressions.py

step "Licences"
# deny.toml lists the licences a dependency may use. The script runs cargo-deny against
# it, and fails when THIRD-PARTY-NOTICES.md does not name each MPL-2.0 crate and where
# its source is.
# The program is called as `cargo-deny`, here and in the script, and not as `cargo deny`.
# An alias named `deny` in a .cargo/config.toml would make `cargo deny` run something else.
found=$(cargo-deny --version 2>/dev/null || true)
if [ "$found" != "cargo-deny $CARGO_DENY_VERSION" ]; then
  printf 'The gate needs cargo-deny %s and found %s.\nInstall it with: cargo install --locked cargo-deny@%s\n' \
    "$CARGO_DENY_VERSION" "${found:-no cargo-deny}" "$CARGO_DENY_VERSION" >&2
  exit 1
fi
# The step above has checked that python3 is there, and says why the scripts run with `-I`.
python3 -I scripts/check_licences.py
# The self-test proves that the check above fails on a licence outside the list, and on an MPL-2.0 crate with no notice.
python3 -I scripts/tests/test_check_licences.py
# The build checks the file of licence texts that ships (deploy/Dockerfile, stage licence-texts).
# Its self-test proves that the check fails on a crate without its licence, and on a file without
# the fonts or NSH, that deploy/about.toml keeps the licence list of deny.toml, and that it has an
# MPL-2.0 table for exactly the crates with an exception that a program compiles.
python3 -I scripts/tests/test_check_licence_texts.py
# The build turns the notices of Rust's standard library from HTML into text for that file
# (deploy/html_to_text.py). Its self-test proves that text, lists, links and entities come through,
# and that no character of the page is lost, also of the pinned toolchain's own page.
python3 -I scripts/tests/test_html_to_text.py

step "The images file"
# deploy/build.sh joins the server image and the pinned images into one images file with
# deploy/merge_images.py when it builds for another processor type. Its self-test proves, with
# small made-up archives, that every image and tag of each is in the join, and that a tag that two
# archives give, or a broken archive, is refused with one sentence and leaves no file.
python3 -I scripts/tests/test_merge_images.py
# For another processor type, deploy/fetch_image.py downloads the pinned images without this
# machine's Docker, so that no name there moves. Its self-test proves, against a fake registry on
# this machine, that it writes the platform's manifest as docker save does, under the tag, sends
# the token to the registry only, and refuses bytes that do not give their digest or their size.
python3 -I scripts/tests/test_fetch_image.py
# The help of deploy/build.sh and of scripts/test-install.sh is the whole comment at their top,
# and the install test takes Docker Compose by the install's own rule (OLDEST_COMPOSE).
python3 -I scripts/tests/test_deploy_scripts.py
# The browser test of an installed product (scripts/browser_test.py) runs with the install test
# (scripts/test-install.sh --browser-test), not here: it needs the image and a browser. Its
# self-test proves here, without either, that its search finds each form of a secret and never
# prints one, that it says "Install Chromium" when it finds no browser, that it speaks the
# DevTools protocol on two pipes, and that the names it looks for are in app/wording.ts.
python3 -I scripts/tests/test_browser_test.py

step "Clippy"
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings

step "Format"
cargo fmt --all -- --check

step "Docs"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features

step "Generated types are current"
# The app reads the server's JSON through TypeScript types made from the Rust types, and keeps
# them in app/api/generated/. The script runs the tests that write the types into
# target/typescript/, and fails when the app's copy differs, with the difference and the command
# that puts it right: python3 -I scripts/check_generated_types.py --write
# The step above has checked that python3 is there, and says why the scripts run with `-I`.
python3 -I scripts/check_generated_types.py
# The self-test proves that the check above fails on a file edited by hand, a missing file and a file that no type makes any more.
python3 -I scripts/tests/test_check_generated_types.py

step "The app type-checks"
# The app's checks need nsh at the one version that app/nsh.json asks for ("nsh": "=0.7.2"), as
# the gate pins cargo-deny above. nsh would refuse another version itself; this says how to fix it.
# nsh check downloads TypeScript 7 (about 9 MB) from the npm registry the first time it runs on a
# machine, into nsh's cache, so the first run of the gate there needs the network.
nsh_wanted=$(python3 -I -c 'import json; print(json.load(open("app/nsh.json")).get("nsh", "").removeprefix("="))')
nsh_found=$(nsh --version 2>/dev/null | sed -n 's/^nsh \([^ ]*\).*/\1/p' || true)
if [ -z "$nsh_wanted" ]; then
  echo 'The gate cannot tell which nsh to use: app/nsh.json must name one version, as "nsh": "=0.7.2".' >&2
  exit 1
fi
if [ "$nsh_found" != "$nsh_wanted" ]; then
  printf 'The gate needs nsh %s, which app/nsh.json asks for, and found %s. Install it with: curl -fsSL https://nsh.dev/install.sh | NSH_VERSION=v%s sh\n' \
    "$nsh_wanted" "${nsh_found:-no nsh}" "$nsh_wanted" >&2
  exit 1
fi
nsh check app

step "The app's tests pass"
# Headless, as nsh test runs by default: no browser and no window is needed, so it runs on Linux too.
nsh test app

step "Tests"
# The self-test proves that the script below removes its server after success, after a failure and after a signal, and that it passes the command's exit status on.
# With --gate, a Docker that stopped meanwhile gets the one sentence above, and no test runs.
python3 -I scripts/tests/test_with_test_database.py --gate
# The database tests need a PostgreSQL server. The script starts a throwaway one in Docker,
# gives the tests its address in OBSERVATORY_TEST_DATABASE_URL, and removes it afterwards.
scripts/with-test-database.sh --gate cargo test --locked --workspace --all-features

printf '\nThe gate passed.\n'
