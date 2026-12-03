#!/usr/bin/env bash
# Runs a command beside a throwaway PostgreSQL server, and removes the server afterwards.
#
#     scripts/with-test-database.sh cargo test         run the tests against a fresh server
#     scripts/with-test-database.sh --check            check that Docker answers, and fetch the image
#
# The gate (scripts/lint.sh) adds --gate. It changes only the sentences, so that they tell
# the person to run the gate again, and not the command.
#
# The server runs in a Docker container, from the image pinned below. The command gets:
#   OBSERVATORY_TEST_DATABASE_URL        postgres://postgres:<password>@<host>:<port>/postgres,
#                                        the superuser of the server and its database postgres
#   OBSERVATORY_TEST_DATABASE_CONTAINER  the container's name, for a look with docker exec
#
# Every connection over the network needs the password, also one from inside the container.
# The password is new on every run. The script hands it to the container through a pipe, into
# a file in the container's memory (/dev/shm), and removes that file as soon as PostgreSQL
# answers. The script never writes it to a disk, never prints it, and never puts it on a
# command line or in the container's settings, where `docker inspect` would show it. The data
# is in memory too (tmpfs), so the image's volume is never made.
#
# Where the command runs decides the host and the port, and the script finds out by itself:
# - On the machine that runs Docker (a Mac with Docker Desktop, a Linux machine, the CI
#   runner), the host is 127.0.0.1 and the port is one that Docker chose. The port is open to
#   this machine only.
# - Inside a container that reaches Docker through its socket (that is how the gate runs in
#   ubuntu:24.04 while CI is paused), 127.0.0.1 is that container's own. The host is then the
#   server's address on Docker's network, and the port is 5432. This works when that
#   container is on Docker's default network, which is where `docker run` puts it.
# The script tries the two, until the time limit, and takes the first where PostgreSQL answers.
#
# The script removes the container when the command ends or fails, and on Ctrl-C, Ctrl-\,
# SIGTERM and SIGHUP. On a signal it first ends the command and everything the command
# started, then removes the server, and then ends by that same signal. When the script dies
# without a chance to clean up (SIGKILL, a crash), PostgreSQL stops by itself: the container's
# input comes from the script, and the container stops when that input ends. A later run
# removes such stopped containers. Runs at the same time do not collide: each container has
# its own random name and its own port.
#
# Exit status: the command's own. 125 when the script itself fails (Docker, the server), 126
# when the command cannot be run, and 127 when there is no such command, as `env` does.
#
# It needs bash 3.2 or newer (macOS has 3.2), Docker, python3, and with-test-database.py,
# which lies beside it.
set -euo pipefail
# A CDPATH from the caller would send the `cd` below to a folder of its own.
unset CDPATH

# The one place that pins the image. The tag says what it is, and the digest makes every run
# use the same bytes. It is the digest of the list for all platforms, so the same line works
# on an arm64 Mac and on the x86-64 CI runner. To update it, read the "Digest:" line at the
# top of `docker buildx imagetools inspect postgres:<new tag>`, change both parts here, and
# run the gate: its self-test checks that the server is PostgreSQL 19.
POSTGRES_IMAGE="postgres:19.0-trixie@sha256:4ea94de574c17f0372722806c949757050fbb1cd7648410fe45d6bba275cc00e"

# Every container of this script carries this label. A stopped one is a leftover.
LABEL="observatory.test-database=true"

# How long PostgreSQL may take to start and to answer from here. It takes about 2 seconds on a Mac.
START_SECONDS=60

# How long the command may take to end after a signal, before the script kills it.
STOP_SECONDS=10

# A stopped container counts as left behind once it is older than this many seconds. A
# container that a run at the same time still starts, or still reads the log of, is younger.
LEFTOVER_SECONDS=$((2 * START_SECONDS))

# The files that say this script runs inside a container: Docker's, then Podman's.
CONTAINER_MARKERS="/.dockerenv /run/.containerenv"

major=${POSTGRES_IMAGE#postgres:}
major=${major%%.*}
# The helper lies beside this file. Found with bash alone, because the PATH may be bare.
self=$0
case "$self" in
  */*) ;;
  *) self=$(command -v "$self") ;;
esac
helper="${self%/*}/with-test-database.py"

say() { printf '%s\n' "$*" >&2; }

usage() {
  say "Usage: scripts/with-test-database.sh [--gate] COMMAND [ARGUMENT...], or scripts/with-test-database.sh [--gate] --check."
  exit 125
}

# Runs a command, and cuts it off after the given number of seconds (exit status 124), so that
# a Docker that has stopped answering cannot stop the script for ever.
limited() { python3 -I "$helper" limit "$@"; }

# What the container runs. Its input comes from the script. When that input ends because the
# script is gone, it asks PostgreSQL to stop, once a second until PostgreSQL is there to hear
# it, and the container stops with it. The input is kept on descriptor 3, because sh gives a
# command in the background /dev/null as its input. Then the container waits for the password,
# which the script hands over right after the start, and starts PostgreSQL as the image does.
START_IN_CONTAINER='
exec 3<&0
( cat <&3 >/dev/null; while :; do kill -INT 1 2>/dev/null; sleep 1; done ) &
exec 3<&-
tries=0
until [ -s /dev/shm/password ]; do
  tries=$((tries + 1))
  if [ "$tries" -gt 600 ]; then
    echo "The password did not arrive within 60 seconds." >&2
    exit 1
  fi
  sleep 0.1
done
exec docker-entrypoint.sh postgres'

again="the command"
check_only=no
while [ "$#" -gt 0 ]; do
  case "$1" in
    --gate) again="the gate" ;;
    --check) check_only=yes ;;
    --) shift; break ;;
    -*) usage ;;
    *) break ;;
  esac
  shift
done

inside_a_container() {
  local marker
  for marker in $CONTAINER_MARKERS; do
    [ -e "$marker" ] && return 0
  done
  return 1
}

# The first line of Docker's message that is not a warning.
first_line() {
  local rest=$1 line
  while [ -n "$rest" ]; do
    line=${rest%%$'\n'*}
    if [ "$line" = "$rest" ]; then rest=""; else rest=${rest#*$'\n'}; fi
    case "$line" in
      '' | [Ww][Aa][Rr][Nn][Ii][Nn][Gg]*) ;;
      *) printf '%s' "$line"; return 0 ;;
    esac
  done
}

docker_answers() {
  if ! command -v docker >/dev/null; then
    say "There is no docker command on the PATH, so install Docker, start it, then run $again again."
    exit 125
  fi
  local version reason first
  if version=$(docker version --format '{{.Server.Version}}' 2>/dev/null); then
    if [ -z "$version" ]; then
      say "The docker command names no server version, so no Docker server answers it; start Docker, then run $again again."
      exit 125
    fi
    if [ "$check_only" = yes ]; then
      printf 'Docker %s answers.\n' "$version"
    fi
    return 0
  fi
  # Ask again for the reason only, so that a warning on a good answer is not taken for one.
  reason=$(docker version 2>&1 >/dev/null || true)
  # Docker 29 says "failed to connect to the docker API at ...; check if the path is correct
  # and if the daemon is running", and older ones "Cannot connect to the Docker daemon".
  case "$reason" in
    *"permission denied"*)
      if inside_a_container; then
        say "Docker refuses this user, and inside a container its socket belongs to root, so run $again again as root."
      else
        say "Docker refuses this user, so give the user access to Docker (on Linux, add it to the group docker), then run $again again."
      fi ;;
    *"Cannot connect to the Docker daemon"* | *"failed to connect to the docker API"*)
      say "Start Docker, then run $again again." ;;
    *)
      first=$(first_line "$reason")
      if [ -n "$first" ]; then
        say "Docker says \"$first\", so fix that, then run $again again."
      else
        say "The docker command fails without saying why, so check Docker, then run $again again."
      fi ;;
  esac
  exit 125
}

# A run that died without a chance to clean up leaves a stopped container. Remove those, but
# never a running one, and never one so young that a run at the same time may still need it.
remove_leftovers() { python3 -I "$helper" leftovers "$LABEL" "$LEFTOVER_SECONDS"; }

# The gate calls --check first, so the download happens there, in the open, and only once.
fetch_image() {
  if docker image inspect "$POSTGRES_IMAGE" >/dev/null 2>&1; then
    return 0
  fi
  say "Downloading the image $POSTGRES_IMAGE. This happens once."
  if ! docker pull "$POSTGRES_IMAGE" >&2; then
    say "Docker could not download the image, so check the network connection, then run $again again."
    exit 125
  fi
}

if [ "$check_only" = yes ]; then
  [ "$#" -eq 0 ] || usage
else
  [ "$#" -gt 0 ] || usage
  # Find out before the server starts, which takes a few seconds.
  if ! command -v "$1" >/dev/null; then
    say "There is no command named $1, so there is nothing to run."
    exit 127
  fi
fi
if ! command -v python3 >/dev/null; then
  say "There is no python3 on the PATH, and this script needs it, so install Python 3, then run $again again."
  exit 125
fi
if [ ! -f "$helper" ]; then
  say "There is no $helper, and this script needs it, so restore it from the repository, then run $again again."
  exit 125
fi
docker_answers
if [ "$check_only" = yes ]; then
  remove_leftovers
  fetch_image
  exit 0
fi
remove_leftovers
fetch_image

random_hex() { od -An -N"$1" -tx1 /dev/urandom | tr -d ' \n'; }
name="observatory-test-database-$(random_hex 6)"
password=$(random_hex 32)
if [ "${#password}" -ne 64 ]; then
  say "The script could not read 32 random bytes from /dev/urandom for the password."
  exit 125
fi

container=""
child=""
feeder=""

cleanup() {
  set +e
  local tries=0
  if [ -n "$container" ]; then
    # Done when the container is gone and the docker command that makes it has ended: until
    # then a container that is not there yet may still appear. A removal during the start
    # can also stop the container without removing it, so try again until it is gone.
    while [ "$tries" -lt 100 ]; do
      limited 30 docker rm --force --volumes "$container" >/dev/null 2>&1
      if ! limited 30 docker container inspect "$container" >/dev/null 2>&1 \
        && { [ -z "$feeder" ] || ! kill -0 "$feeder" 2>/dev/null; }; then
        break
      fi
      tries=$((tries + 1))
      sleep 0.1
    done
    if limited 30 docker container inspect "$container" >/dev/null 2>&1; then
      say "Docker did not remove the container $container, so remove it with: docker rm --force --volumes $container"
    fi
    container=""
  fi
  # The container's input. Closing it ends the docker command that feeds it.
  exec 8>&-
}

# First end the command and everything it started, so that they end quietly and not on a
# vanished server; what does not end within STOP_SECONDS is killed. Then remove the server.
# Further signals are ignored meanwhile, so that a second Ctrl-C cannot cut that short. Last,
# end by the same signal, so that whoever started the script sees why it ended. The helper
# does that in the script's place (see `die` in with-test-database.py), because bash cannot
# for every signal. No core file for Ctrl-\, which would land in the current folder.
#
# The helper's `stop` returns only once the command and all it started have ended, so the
# trap does not wait for the command with the shell's `wait`. That `wait` could wait for ever:
# Ctrl-C and Ctrl-\ reach the command too, which dies at the moment the trap starts, and bash 5
# can then lose the command's exit in the `wait` that the signal broke off. A second `wait`
# for it then waits for any child, and the docker command that feeds the server never ends
# while this script holds its input (found on 2026-12-03, in the Linux container).
on_signal() {
  set +e
  trap '' INT TERM HUP QUIT
  if [ -n "$child" ]; then
    python3 -I "$helper" stop "$child" "$1" "$STOP_SECONDS"
  fi
  cleanup
  trap - EXIT
  ulimit -c 0 2>/dev/null
  exec python3 -I "$helper" die "$1"
}

trap cleanup EXIT
trap 'on_signal INT' INT
trap 'on_signal TERM' TERM
trap 'on_signal HUP' HUP
trap 'on_signal QUIT' QUIT

fail_start() {
  say "$1 The container's log follows, and the script removes the container."
  limited 10 docker logs "$container" 1>&2 || true
  exit 125
}

deadline=$((SECONDS + START_SECONDS))
# The seconds left until the deadline, and at least one.
left() { if [ "$deadline" -gt "$((SECONDS + 1))" ]; then echo "$((deadline - SECONDS))"; else echo 1; fi; }

# The name is set before the start, so that a signal during the start still removes it.
container=$name
# The container's input is a pipe from this script, on descriptor 8. Only this script holds
# its other end: the commands it starts for a long time get the descriptor closed. The pipe
# goes through a named pipe in a new private folder, which is gone again once both ends are open.
# The docker command that feeds it runs in a process group of its own (see with-test-database.py).
pipe_folder=$(mktemp -d)
mkfifo "$pipe_folder/input"
python3 -I "$helper" alone docker run --interactive --attach stdin --sig-proxy=false --name "$name" --label "$LABEL" \
  --publish 127.0.0.1::5432 --tmpfs /var/lib/postgresql \
  --env POSTGRES_PASSWORD_FILE=/dev/shm/password \
  --env POSTGRES_INITDB_ARGS=--auth-host=scram-sha-256 \
  --entrypoint sh "$POSTGRES_IMAGE" -c "$START_IN_CONTAINER" <"$pipe_folder/input" >/dev/null &
feeder=$!
exec 8>"$pipe_folder/input"
rm "$pipe_folder/input"
rmdir "$pipe_folder"
say "Starting PostgreSQL $major in the container $name."

state=""
until [ "$state" = running ]; do
  state=$(limited "$(left)" docker container inspect --format '{{.State.Status}}' "$name" 2>/dev/null || true)
  case "$state" in
    running) ;;
    exited | dead) fail_start "PostgreSQL stopped while it started." ;;
    *)
      if ! kill -0 "$feeder" 2>/dev/null; then
        say "Docker could not start the container; its message is above."
        exit 125
      fi
      if [ "$SECONDS" -ge "$deadline" ]; then
        fail_start "Docker did not start the container within $START_SECONDS seconds."
      fi
      sleep 0.1 ;;
  esac
done

# /dev/shm is memory. The file belongs to the user postgres, who alone may read it.
if ! printf '%s' "$password" | limited "$(left)" docker exec --interactive --user postgres "$name" \
  sh -c 'umask 077 && cat > /dev/shm/password.part && mv /dev/shm/password.part /dev/shm/password'; then
  fail_start "Docker could not hand the password to the container."
fi

# The image starts PostgreSQL twice: first for its set-up, listening on no network address,
# then for real. Only the real one listens on all addresses (*), so the check waits for that.
# It asks over the socket file inside the container, which needs no password.
until [ "$(limited "$(left)" docker exec "$name" psql -U postgres -d postgres -XAtqc 'show listen_addresses' 2>/dev/null)" = "*" ]; do
  if [ "$(limited "$(left)" docker container inspect --format '{{.State.Running}}' "$name" 2>/dev/null)" != true ]; then
    fail_start "PostgreSQL stopped while it started."
  fi
  if [ "$SECONDS" -ge "$deadline" ]; then
    fail_start "PostgreSQL did not accept connections within $START_SECONDS seconds."
  fi
  sleep 0.2
done

# PostgreSQL has read the password, so the file goes.
if ! limited "$(left)" docker exec "$name" rm -f /dev/shm/password; then
  fail_start "Docker could not remove the password file from the container."
fi

if ! published=$(limited "$(left)" docker port "$name" 5432/tcp); then
  say "Docker did not tell which port it published for PostgreSQL, so restart Docker, then run $again again."
  exit 125
fi
port=${published##*:}
case "$port" in
  '' | *[!0-9]*)
    say "Docker told the port of PostgreSQL as \"$published\", which is not a port, so restart Docker, then run $again again."
    exit 125 ;;
esac
if ! addresses=$(limited "$(left)" docker container inspect --format '{{range .NetworkSettings.Networks}}{{.IPAddress}} {{end}}' "$name"); then
  say "Docker did not tell the container's address on its network, so restart Docker, then run $again again."
  exit 125
fi
# Drop the space after the last address.
addresses=$(printf '%s' "$addresses" | tr -s ' ' | sed 's/^ //; s/ $//')

# Some tools forward a published port a moment after the container starts, so keep trying
# until the deadline. One try waits 3 seconds at most.
try_seconds() { if [ "$(left)" -lt 3 ]; then left; else echo 3; fi; }
host=""
while [ -z "$host" ]; do
  if python3 -I "$helper" answers 127.0.0.1 "$port" "$(try_seconds)"; then
    host=127.0.0.1
    break
  fi
  for address in $addresses; do
    if python3 -I "$helper" answers "$address" 5432 "$(try_seconds)"; then
      host=$address
      port=5432
      break
    fi
  done
  if [ -z "$host" ]; then
    if [ "$SECONDS" -ge "$deadline" ]; then
      listed=${addresses// /, }
      say "PostgreSQL runs, but it does not answer here, neither at 127.0.0.1:$port nor at port 5432 of ${listed:-no address}. Inside a container, start that container on Docker's default network (without --network), then run $again again."
      exit 125
    fi
    sleep 0.5
  fi
done
say "PostgreSQL $major answers at $host:$port. The script removes it when the command ends."

OBSERVATORY_TEST_DATABASE_URL="postgres://postgres:$password@$host:$port/postgres" \
  OBSERVATORY_TEST_DATABASE_CONTAINER="$name" \
  python3 -I "$helper" run "$@" <&0 8>&- &
child=$!
status=0
wait "$child" || status=$?
child=""
exit "$status"
