#!/usr/bin/env bash
# The back-end gate. Run it from anywhere before a commit; CI runs the same file.
# It needs only rustup: rust-toolchain.toml pins the compiler, clippy and rustfmt.
# `--locked` makes each step fail when Cargo.lock is out of date, so every run
# checks the same dependency versions.
set -euo pipefail
cd "$(dirname "$0")/.."

step() { printf '\n==> %s\n' "$*"; }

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
# Clippy's own check misses an inner #![allow(..)], so this search covers it.
if grep -rnE --include='*.rs' '#!?\[(cfg_attr\(.*)?allow\(' crates; then
  echo 'Use #[expect(lint, reason = "...")] instead of #[allow(..)].' >&2
  exit 1
fi
if grep -rnE --include='*.rs' '#!?\[(cfg_attr\(.*)?expect\(' crates | grep -v 'reason = "'; then
  echo 'Every #[expect(..)] needs reason = "...".' >&2
  exit 1
fi

step "Clippy"
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings

step "Format"
cargo fmt --all -- --check

step "Docs"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features

step "Tests"
cargo test --locked --workspace --all-features

printf '\nThe gate passed.\n'
