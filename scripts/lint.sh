#!/usr/bin/env bash
# The back-end gate. Run it from anywhere before a commit; CI runs the same file.
# It needs four things. rustup: rust-toolchain.toml pins the compiler, clippy and
# rustfmt. cargo-deny, at the version pinned below. Python 3.11 or newer, for the
# suppression check, the licence check and the self-tests of the scripts. Docker, running:
# the tests run against a throwaway PostgreSQL 19 in Docker (scripts/with-test-database.sh).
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

step "Clippy"
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings

step "Format"
cargo fmt --all -- --check

step "Docs"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features

step "Tests"
# The self-test proves that the script below removes its server after success, after a failure and after a signal, and that it passes the command's exit status on.
# With --gate, a Docker that stopped meanwhile gets the one sentence above, and no test runs.
python3 -I scripts/tests/test_with_test_database.py --gate
# The database tests need a PostgreSQL server. The script starts a throwaway one in Docker,
# gives the tests its address in OBSERVATORY_TEST_DATABASE_URL, and removes it afterwards.
scripts/with-test-database.sh --gate cargo test --locked --workspace --all-features

printf '\nThe gate passed.\n'
