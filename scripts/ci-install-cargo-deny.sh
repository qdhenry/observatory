#!/usr/bin/env bash
# Installs cargo-deny on a CI runner. Both workflows call this file
# (.github/workflows/rust.yml and .github/workflows/advisories.yml).
#
# It reads the version from scripts/lint.sh, the one place that pins it. It downloads
# the release for Linux on x86-64, checks the SHA-256 of the download, and puts the
# program in $HOME/.cargo/bin.
#
# The checksum below is the one place that holds it. It belongs to the pinned version.
# Change the two in the same commit: a new version with the old checksum fails here.
#
# On your own machine, install cargo-deny with the command in README.md instead.
set -euo pipefail
unset CDPATH
here="$(cd -- "$(dirname -- "$0")" && pwd)"

SHA256="9f831cfb5d03a5093c0810091a7bd3b5e4724a1288cbe5718d8ce8cef2590adf"

version="$(sed -n 's/^CARGO_DENY_VERSION="\([0-9.]*\)"$/\1/p' "$here/lint.sh")"
if ! [[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo 'scripts/lint.sh must have exactly one line of the form CARGO_DENY_VERSION="1.2.3".' >&2
  exit 1
fi

if [ "$(uname -s)" != "Linux" ] || [ "$(uname -m)" != "x86_64" ]; then
  echo "scripts/ci-install-cargo-deny.sh installs the build for Linux on x86-64 only and this machine is $(uname -s) on $(uname -m), so run this here instead: cargo install --locked cargo-deny@$version" >&2
  exit 1
fi

archive="cargo-deny-$version-x86_64-unknown-linux-musl"
tmp="$(mktemp -d)"
curl --proto '=https' --tlsv1.2 -fsSL --retry 3 -o "$tmp/$archive.tar.gz" \
  "https://github.com/EmbarkStudios/cargo-deny/releases/download/$version/$archive.tar.gz"
echo "$SHA256  $tmp/$archive.tar.gz" | sha256sum --check -
mkdir -p "$HOME/.cargo/bin"
tar -xzf "$tmp/$archive.tar.gz" -C "$HOME/.cargo/bin" --strip-components=1 "$archive/cargo-deny"
rm "$tmp/$archive.tar.gz"
rmdir "$tmp"

# The workflows run the program by this name. So this proves that it is on the PATH, and
# that no other copy of another version comes before it there.
found="$(cargo-deny --version)"
if [ "$found" != "cargo-deny $version" ]; then
  echo "The cargo-deny on the PATH answers \"$found\" and the pinned version is $version, so another copy comes before \$HOME/.cargo/bin on the PATH." >&2
  exit 1
fi
echo "$found"
