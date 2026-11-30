#!/usr/bin/env bash
# Runs the gate (scripts/lint.sh) inside an ubuntu:24.04 container, with the steps that
# .github/workflows/rust.yml runs on GitHub's runner. It is the Linux check
# while CI is paused (wiki/decisions/ci-paused-on-github.md). It needs Docker, running.
#
# The first run takes several minutes: it installs the toolchain and builds everything
# for Linux. All of that goes to the Docker volume `observatory-linux-gate`, so the
# target/ folder of this machine stays as it is and a later run is quick. Remove that
# volume to start from nothing again.
set -euo pipefail
# A CDPATH from the caller would send the relative `cd` below to a folder of its own.
unset CDPATH
cd -- "$(dirname -- "$0")/.."

# The gate starts its test database through Docker's socket, so the container gets the
# socket and the docker command. It runs as root, because the socket in the container
# belongs to root, and on Docker's default network, where the test database script finds
# the server's address by itself.
#
# `rustup toolchain install` without a name installs what rust-toolchain.toml pins, as
# the workflow does. Without it, the self-test of the suppression check finds no rustfmt.
#
# The container has this machine's own processor type. GitHub's runner is x86-64, but on
# an Apple silicon Mac an x86-64 container runs under an emulator, and two tests of the
# server program fail there for reasons of the emulator: it needs open files of its own,
# and it cuts reads short. So on such a Mac this run proves Linux, not x86-64.
#
# In a worktree of git (`git worktree add`), .git is a file that names a folder inside the
# main checkout's .git, which the container would not see: git would fail there with status
# 128. So the container then also gets git's folders of this worktree, read-only, at the same
# paths as on this machine, and git is told that it may read them. In the main checkout .git
# is a folder inside /work, and nothing is added.
git_folders=()
if [ -f .git ]; then
  common=$(git rev-parse --path-format=absolute --git-common-dir)
  own=$(git rev-parse --path-format=absolute --git-dir)
  git_folders+=("$common")
  case "$own/" in
    "$common"/*) ;;
    *) git_folders+=("$own") ;;
  esac
fi
mounts=()
for folder in ${git_folders[@]+"${git_folders[@]}"}; do
  mounts+=(--volume "$folder:$folder:ro")
done
# The folders go to the container one to a line; no path of git's holds a line break.
exec docker run --rm \
  --volume "$PWD":/work --workdir /work \
  ${mounts[@]+"${mounts[@]}"} \
  --env GIT_FOLDERS="$(printf '%s\n' ${git_folders[@]+"${git_folders[@]}"})" \
  --volume /var/run/docker.sock:/var/run/docker.sock \
  --volume observatory-linux-gate:/root \
  --env CARGO_TARGET_DIR=/root/target \
  ubuntu:24.04 bash -c '
    set -euo pipefail
    apt-get update -qq
    DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends \
      ca-certificates curl gcc git libc6-dev python3 docker.io docker-compose-v2 >/dev/null
    # A self-test of the gate asks git what a test run changed. The folder belongs to the
    # user of this machine and not to root, so git must be told that it may read it.
    # The setting is kept in the volume, so each folder is added once.
    safe() {
      git config --global --get-all safe.directory | grep -qxF -- "$1" \
        || git config --global --add safe.directory "$1"
    }
    safe /work
    # In a worktree, also the folders of git that it points to, which the container has read-only.
    while IFS= read -r folder; do
      [ -z "$folder" ] || safe "$folder"
    done <<<"$GIT_FOLDERS"
    # So that a fault of git shows here, and not as a test that cannot see what changed. It
    # reads the checkout and writes nothing, as git status would to the index of this machine.
    git rev-parse --show-toplevel >/dev/null
    curl --proto "=https" --tlsv1.2 -sSf https://sh.rustup.rs \
      | sh -s -- -y --profile minimal --default-toolchain none
    . "$HOME/.cargo/env"
    rustup show active-toolchain || rustup toolchain install
    # The script of the workflow installs a ready-made cargo-deny, which exists for x86-64
    # only. On another processor type cargo builds the same version, once per volume.
    if [ "$(uname -m)" = x86_64 ]; then
      ./scripts/ci-install-cargo-deny.sh
    else
      version=$(sed -n "s/^CARGO_DENY_VERSION=\"\(.*\)\"$/\1/p" scripts/lint.sh)
      [ "$(cargo-deny --version 2>/dev/null)" = "cargo-deny $version" ] \
        || cargo install --locked "cargo-deny@$version"
    fi
    # The gate checks and tests the app with nsh, at the one version app/nsh.json names. The
    # install script of nsh.dev checks the download against the checksum of its release. It goes
    # to the volume, once; so does TypeScript 7, which the first nsh check downloads from npm.
    nsh_version=$(python3 -I -c "import json; print(json.load(open(\"app/nsh.json\"))[\"nsh\"].removeprefix(\"=\"))")
    export PATH="$HOME/.local/bin:$PATH"
    [ "$(nsh --version 2>/dev/null | cut -d " " -f 2)" = "$nsh_version" ] \
      || curl -fsSL https://nsh.dev/install.sh | NSH_VERSION="v$nsh_version" sh
    ./scripts/lint.sh'
