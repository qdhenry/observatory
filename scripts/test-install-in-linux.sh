#!/usr/bin/env bash
# Runs the install test with the browser test inside an ubuntu:24.04 container, with the command
# that .github/workflows/install.yml runs on GitHub's runner:
#
#     scripts/test-install.sh --browser docker
#
# It is the Linux check of steps B4 and G1 while CI is paused
# (wiki/decisions/ci-paused-on-github.md), as scripts/gate-in-linux.sh is for the gate. It needs
# Docker, running. Options after the script's name go to the install test, such as --skip-build.
#
#     scripts/test-install-in-linux.sh [options of scripts/test-install.sh]
#
# What the container gets, and why:
#
# - Docker's socket and the docker command with its buildx and Compose plugins: the build, the
#   trial and the pinned Chromium all run in the Docker of this machine.
# - The network of the machine (--network host), where the trial's port is. The browser's
#   container gets the same. Docker Desktop gives a container the network of its Linux machine,
#   where the trial's port is too.
# - This folder at the same path as on this machine, and a TMPDIR inside it (target/install-test):
#   Docker mounts the trial's files by their path, so the path must be the same inside and outside.
# - A user who is not root and may use Docker's socket, as the runner has: the install test
#   refuses root. The user has this machine's user id, so that the files it writes into target/
#   belong to the person who runs this script.
#
# The container has this machine's own processor type, so on an Apple silicon Mac this run proves
# Linux, not x86-64.
set -euo pipefail
# A CDPATH from the caller would send the relative `cd` below to a folder of its own.
unset CDPATH
cd -- "$(dirname -- "$0")/.."
here=$PWD
mkdir -p target/install-test

user=$(id -u)
[ "$user" != 0 ] || user=1000

exec docker run --rm \
  --network host \
  --volume "$here:$here" --workdir "$here" \
  --volume /var/run/docker.sock:/var/run/docker.sock \
  --env TMPDIR="$here/target/install-test" \
  --env TEST_USER="$user" \
  ubuntu:24.04 bash -c '
    set -euo pipefail
    apt-get update -qq
    DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends \
      ca-certificates curl python3 docker.io docker-buildx docker-compose-v2 >/dev/null
    # The user of the test: this machine'"'"'s user id, in the group that owns the socket.
    group=$(stat --format %g /var/run/docker.sock)
    getent group "$group" >/dev/null || groupadd --gid "$group" docker-socket
    useradd --non-unique --uid "$TEST_USER" --gid "$group" --create-home --shell /bin/bash tester
    exec runuser --user tester -- env HOME=/home/tester TMPDIR="$TMPDIR" ./scripts/test-install.sh --browser docker "$@"
  ' bash "$@"
