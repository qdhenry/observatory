#!/usr/bin/env bash
# The install test: builds what an install needs, installs a local trial from it, checks that the
# setup page and the API answer through the front, and takes the trial down again. It is check
# 2.1 of wiki/plans/install-and-claim.md in its automated form (step B4), and runs on a developer's
# machine as well as on a clean Ubuntu runner.
#
#     scripts/test-install.sh [--skip-build] [--keep] [--keep-volumes] [--port <PORT>]
#                             [--browser-test] [--browser auto|docker|<PATH>]
#
#   --skip-build    use what deploy/build.sh wrote before, in target/deploy/
#   --keep          leave the trial running, and print how to take it down
#   --keep-volumes  take the containers down, but leave the volumes of the database and the front
#   --port          the port of the trial on this machine; without it, a free one
#   --browser-test  also run the browser test of the installed product (step 8), which claims the
#                   trial; with --keep the trial that is left is claimed
#   --browser       the browser of that test: auto, a Chrome or Chromium of this machine (the
#                   default); docker, the pinned Chromium image, which needs Docker for Linux; or
#                   the path of a Chrome or Chromium. Means --browser-test
#
# The steps:
#
#  1. deploy/build.sh builds the server image, the host tool for Linux, the images file and the
#     file of licence texts (unless --skip-build).
#  2. The host tool installs a local trial into a new folder, with --images: on Linux the static
#     tool that the build wrote, elsewhere the tool built for this machine with cargo.
#  3. Through the front, at http://localhost:<port>: /readyz is ready; the page is HTML with its
#     content security policy; every script and style sheet that the page names, and its .wasm,
#     load with their types and are kept for a year; GET /api/v1/status says not claimed; GET
#     /api/v1/setup gives the first row of app/api/setupState.ts: not claimed, no claim ticket.
#  4. The setup code that the install printed, on the line that says it works until the first
#     account is made and at most until a time in UTC, gives a claim ticket (POST
#     /api/v1/setup/claim), and GET /api/v1/setup gives the second row to the browser that holds
#     its cookie, and to no other.
#  5. observatory status ends with status 0.
#  6. No log of the trial, and no result of its health check, holds the setup code.
#  7. THIRD-PARTY-LICENCES.txt, copied out of the image, names every crate in the list that the
#     build wrote (target/deploy/compiled-crates.txt, from cargo tree), and holds the fonts'
#     licences whole (scripts/check_licence_texts.py).
#  8. With --browser-test: scripts/browser_test.py drives a real Chromium through the screens of
#     the trial (step G1 of the plan): the claim, the first account with a virtual passkey, closing
#     and opening the page at each point, signing out and in, a second claim, and a reset with
#     observatory reset-admin. It then searches the logs, Docker's log files, the install's folder
#     and the audit log for the codes, the tokens, the challenges and the credential ids of the run.
#     The comment at the top of that script has the list.
#  9. The trial is taken down: its containers, its networks and its volumes, and its folder. Also
#     after a failure, and after Ctrl-C at any moment: the take-down finds the trial by its record,
#     or by the label that Docker Compose gives its containers.
#
# Needs Docker, running, with its buildx plugin and its Compose plugin; the network for the first
# build; Python 3.11 or newer and curl; and cargo only on a machine other than Linux, to build the
# host tool for that machine. The Compose plugin must be as new as the install needs: the script
# reads the oldest version from OLDEST_COMPOSE in crates/observatory-cli/src/checks.rs.
# On Linux it runs the static host tool that the build wrote. Never as root:
# a local trial needs no root. The setup code never appears in what the script prints.
# The browser test needs a Chrome or Chromium on this machine, or --browser docker.
#
# In a container that uses the Docker of the machine around it (its socket), the trial's folder
# must have the same path inside and outside, because Docker mounts the trial's files by their
# path: give TMPDIR a folder that is mounted at the same path.
set -euo pipefail

fail() {
  echo "error: $*" >&2
  exit 1
}

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

build=yes
keep=no
keep_volumes=no
port=""
browser_test=no
browser=auto
while [ $# -gt 0 ]; do
  case "$1" in
    --skip-build) build=no; shift ;;
    --keep) keep=yes; shift ;;
    --keep-volumes) keep_volumes=yes; shift ;;
    --port)
      [ $# -ge 2 ] || fail "--port needs a value, such as 18081."
      port=$2
      shift 2
      ;;
    --browser-test) browser_test=yes; shift ;;
    --browser)
      [ $# -ge 2 ] || fail "--browser needs a value: auto, docker, or the path of a Chrome or Chromium."
      browser=$2
      browser_test=yes
      shift 2
      ;;
    # The comment at the top of this file, whole, without its marks.
    -h | --help) awk 'NR > 1 { if (!/^#/) exit; sub(/^# ?/, ""); print }' "$0"; exit 0 ;;
    *) fail "scripts/test-install.sh does not know $1; its options are --skip-build, --keep, --keep-volumes, --port, --browser-test and --browser." ;;
  esac
done

[ "$(id -u)" != 0 ] || fail "the install test runs a local trial, which needs no root; run it as your own user."
command -v curl >/dev/null 2>&1 || fail "the install test needs curl; install it, then run the test again."
command -v python3 >/dev/null 2>&1 || fail "the install test needs Python 3.11 or newer as python3; install it, then run the test again."
# Before the build, which takes minutes: the browser test must have its browser.
if [ "$browser_test" = yes ]; then
  python3 -I scripts/browser_test.py --check-browser --browser "$browser" || exit 1
fi
# The install's own rule for Docker Compose: OLDEST_COMPOSE in crates/observatory-cli/src/checks.rs,
# read from there, and a version read as the install reads it (version_numbers there): the digits
# at the start of each of the first three parts, after a leading v, and 0 for a part without any.
checks=crates/observatory-cli/src/checks.rs
oldest_compose=$(sed -n 's/^pub const OLDEST_COMPOSE: \[u32; 3\] = \[\([0-9]*\), \([0-9]*\), \([0-9]*\)\];$/\1.\2.\3/p' "$checks")
[ -n "$oldest_compose" ] \
  || fail "$checks names no OLDEST_COMPOSE that the install test can read; it must be one line \"pub const OLDEST_COMPOSE: [u32; 3] = [<major>, <minor>, <patch>];\"."
# Whether the version $1, whose first part starts with a digit, is the version $2 or newer.
at_least() {
  local IFS=. i given wanted found least
  read -r -a given <<<"${1#v}"
  read -r -a wanted <<<"$2"
  for i in 0 1 2; do
    found=${given[$i]:-}
    found=${found%%[!0-9]*}
    found=$((10#${found:-0}))
    least=$((10#${wanted[$i]}))
    [ "$found" -eq "$least" ] || { [ "$found" -gt "$least" ]; return; }
  done
}
compose_version=$(docker compose version --short 2>/dev/null) \
  || fail "the install test needs Docker's Compose plugin, version $oldest_compose or newer; install it (the package docker-compose-plugin), then run the test again."
case "${compose_version#v}" in
  [0-9]*) ;;
  *) fail "Docker Compose gave a version that the install cannot read ($compose_version); check that docker compose version works, then run the test again." ;;
esac
at_least "$compose_version" "$oldest_compose" \
  || fail "Docker Compose $compose_version is too old for the install, which needs version $oldest_compose or newer; install a newer one (the package docker-compose-plugin), then run the test again."
docker buildx version >/dev/null 2>&1 || fail "the install test needs Docker's buildx plugin; install it (the package docker-buildx-plugin), then run the test again."
if [ "$(uname -s)" != Linux ]; then
  command -v cargo >/dev/null 2>&1 || fail "off Linux the install test builds the host tool with cargo; install Rust (https://rustup.rs), then run the test again."
fi

version=$(sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\(.*\)"$/\1/p' Cargo.toml)
case "$(docker version --format '{{.Server.Arch}}' 2>/dev/null || true)" in
  amd64) arch=x86_64 ;;
  arm64) arch=arm64 ;;
  "") fail "Docker is not running, or this user may not use it; start Docker, then run the test again." ;;
  *) fail "Docker runs on a processor type that Observatory is not built for; use linux/amd64 or linux/arm64." ;;
esac
images="target/deploy/observatory-images-$version-$arch.tar"

step() {
  echo ""
  echo "== $*"
}

# 1. The build.
if [ "$build" = yes ]; then
  step "Building with deploy/build.sh"
  ./deploy/build.sh
fi
[ -f "$images" ] || fail "$images is missing; run the test without --skip-build, or run deploy/build.sh first."

# 2. The install.
if [ "$(uname -s)" = Linux ]; then
  tool="$root/target/deploy/observatory-linux-$arch"
  [ -x "$tool" ] || fail "$tool is missing; run the test without --skip-build."
else
  step "Building the host tool for this machine with cargo"
  cargo build --locked --release --package observatory-cli
  tool="$root/target/release/observatory"
fi
if [ -z "$port" ]; then
  port=$(python3 -I -c 'import socket; s = socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')
fi
folder=$(mktemp -d "${TMPDIR:-/tmp}/observatory-install-test.XXXXXX")
address="http://localhost:$port"
project=""

# The trial's project: from its record, or else from the label of a container that Compose made
# from its folder. Empty when nothing was started.
project_of_the_trial() {
  local found
  found=$(sed -n 's/^project = "\(.*\)"$/\1/p' "$folder/install.toml" 2>/dev/null || true)
  if [ -z "$found" ]; then
    found=$(docker ps --all --filter "label=com.docker.compose.project.working_dir=$folder" \
      --format '{{.Label "com.docker.compose.project"}}' 2>/dev/null | head -n 1 || true)
  fi
  printf '%s' "$found"
}

take_down() {
  local status=$?
  trap - EXIT INT TERM
  project=$(project_of_the_trial)
  # The two helper containers of the browser test, when it was stopped before it removed them.
  if [ -n "$project" ] && [ "$browser_test" = yes ]; then
    docker kill "$project-browser-test" "$project-browser-test-logs" >/dev/null 2>&1 || true
  fi
  if [ -n "$project" ] && [ "$keep" = no ]; then
    step "Taking the trial down"
    if [ "$keep_volumes" = yes ]; then
      docker compose --project-name "$project" --file "$folder/compose.yaml" down --remove-orphans || true
      echo "The volumes of the project $project are left; remove them with: docker volume rm ${project}_database ${project}_front-data ${project}_front-config"
    else
      docker compose --project-name "$project" --file "$folder/compose.yaml" down --remove-orphans --volumes || true
    fi
  fi
  if [ "$keep" = no ]; then
    rm -rf "$folder"
  else
    echo "The trial runs at $address from $folder; take it down with: docker compose --file $folder/compose.yaml down --volumes"
  fi
  exit "$status"
}
trap take_down EXIT
# Ctrl-C and a stop end the script through the take-down, whatever it is doing.
trap 'exit 130' INT
trap 'exit 143' TERM

step "Installing a local trial on port $port into $folder"
set +e
# --accept-earlier-data: a machine that runs tests often holds the volumes of earlier trials.
output=$("$tool" install --local --port "$port" --dir "$folder" --images "$root/$images" --accept-earlier-data </dev/null 2>&1)
installed=$?
set -e
project=$(sed -n 's/^project = "\(.*\)"$/\1/p' "$folder/install.toml" 2>/dev/null || true)
# The code is in the output, which a log of the test must not hold. The code is read only from a
# line in the install's words; the mask hides any code of its form, whatever words follow it.
code=$(printf '%s\n' "$output" | sed -n 's/^    \([0-9A-Z]\{4\}-[0-9A-Z]\{4\}\)    works until the first account is made, and at most until .* UTC$/\1/p' | tail -n 1)
printf '%s\n' "$output" | sed 's/^    [0-9A-Z]\{4\}-[0-9A-Z]\{4\}    /    XXXX-XXXX    /'
[ "$installed" = 0 ] || fail "the install ended with status $installed; its last line above says why."
printf '%s\n' "$output" | grep -qx "✓ Observatory is running at $address" \
  || fail "the install did not say that Observatory runs at $address."
printf '%s\n' "$output" | grep -qx "Open $address and enter this code:" \
  || fail "the install did not print the address in the words of the prototype."
[ -n "$code" ] || fail "the install printed no setup code of the form XXXX-XXXX that works until the first account is made, and at most until a time in UTC."

# 3. The front.
step "Checking the page and the API through the front"
headers() {
  curl -sS -D - -o /dev/null "$@"
}
# The value of the header $1 (in small letters) in the headers on standard input.
header() {
  tr -d '\r' | awk -v name="$1" 'tolower(substr($0, 1, length(name) + 2)) == name ": " { print substr($0, length(name) + 3); exit }'
}
ready=$(curl -sS "$address/readyz")
[ "$ready" = '{"status":"ready"}' ] || fail "/readyz through the front answered $ready."
echo "✓ /readyz is ready"
page=$(headers "$address/")
[ "$(printf '%s' "$page" | head -n 1 | tr -d '\r')" = "HTTP/1.1 200 OK" ] || fail "the page did not answer 200: $(printf '%s' "$page" | head -n 1)"
[ "$(printf '%s' "$page" | header content-type)" = "text/html" ] || fail "the page is not text/html."
printf '%s' "$page" | header content-security-policy | grep -q "script-src 'self' 'wasm-unsafe-eval'" \
  || fail "the page has no content security policy that lets its WebAssembly run."
[ "$(printf '%s' "$page" | header cache-control)" = "no-cache" ] || fail "the page may be kept without being asked for again."
echo "✓ The page is HTML, with its content security policy, and asked for again each time"
html=$(curl -sS "$address/")
# Every script and style sheet that the page names, as the browser loads them first.
named=$(printf '%s' "$html" | grep -o '\(src\|href\)="[^"]*\.\(js\|css\)"' | sed 's/^[a-z]*="//; s/"$//; s|^\./||' | sort -u)
[ -n "$named" ] || fail "the page names no script and no style sheet."
for file in $named; do
  answer=$(headers "$address/$file")
  [ "$(printf '%s' "$answer" | head -n 1 | tr -d '\r')" = "HTTP/1.1 200 OK" ] || fail "$file, which the page names, did not load: $(printf '%s' "$answer" | head -n 1)"
  case "$file" in
    *.js) wanted=text/javascript ;;
    *.css) wanted=text/css ;;
  esac
  [ "$(printf '%s' "$answer" | header content-type)" = "$wanted" ] || fail "$file is not $wanted."
  [ "$(printf '%s' "$answer" | header cache-control)" = "public, max-age=31536000, immutable" ] \
    || fail "$file is not kept as a file that never changes."
done
echo "✓ Every script and style sheet that the page names loads, with its type: $(printf '%s' "$named" | tr '\n' ' ')"
wasm=$(printf '%s' "$html" | grep -o 'nsh\.[0-9a-f]*\.wasm' | head -n 1)
[ -n "$wasm" ] || fail "the page names no .wasm file."
runtime=$(headers -H 'Accept-Encoding: br' "$address/$wasm")
[ "$(printf '%s' "$runtime" | header content-type)" = "application/wasm" ] || fail "$wasm is not application/wasm."
[ "$(printf '%s' "$runtime" | header cache-control)" = "public, max-age=31536000, immutable" ] \
  || fail "$wasm is not kept as a file that never changes."
echo "✓ $wasm is application/wasm, kept for a year"
status=$(curl -sS "$address/api/v1/status")
[ "$status" = '{"claimed":false}' ] || fail "GET /api/v1/status answered $status."
echo "✓ The API says that the install is not claimed"
# Where setup stands (step E1), as the app reads it (app/api/setupState.ts): the first row of its
# table for a browser without a ticket, the second for the browser that holds one.
no_ticket='{"claimed":false,"claim_ticket":false,"signed_in":false,"organisation_name":null,"next_step":null}'
with_ticket='{"claimed":false,"claim_ticket":true,"signed_in":false,"organisation_name":null,"next_step":null}'
setup=$(curl -sS "$address/api/v1/setup")
[ "$setup" = "$no_ticket" ] || fail "GET /api/v1/setup on a fresh install answered $setup, and not the first row: not claimed, no claim ticket, not signed in."
echo "✓ GET /api/v1/setup says: not claimed, no claim ticket, not signed in, no company name, no next step"

# 4. The claim.
step "Typing the printed setup code through the API"
# The browser's cookies: the claim ticket's cookie comes back with the answer to the claim. The
# jar is in the trial's folder, which only this user may read, and which the take-down removes.
cookies="$folder/install-test-cookies.txt"
# The code goes to curl on its standard input (--data-binary @-), written by printf, which is part
# of the shell: the command line of a program can be read by every user of the machine.
claim=$(printf '{"code":"%s"}' "$code" | curl -sS -X POST -H 'Content-Type: application/json' -H "Origin: $address" \
  --cookie-jar "$cookies" --data-binary @- "$address/api/v1/setup/claim")
[ "$claim" = '{"ticket_expires_in_seconds":1800}' ] || fail "the printed setup code got no claim ticket: $claim"
echo "✓ The printed setup code gives a claim ticket"
setup=$(curl -sS --cookie "$cookies" "$address/api/v1/setup")
[ "$setup" = "$with_ticket" ] || fail "GET /api/v1/setup with the cookie of the claim answered $setup, and not the second row: a claim ticket."
echo "✓ GET /api/v1/setup says to the browser that sent the code: not claimed, a claim ticket"
setup=$(curl -sS "$address/api/v1/setup")
[ "$setup" = "$no_ticket" ] || fail "GET /api/v1/setup without the cookie answered $setup after the claim ticket; the ticket belongs to one browser."
echo "✓ GET /api/v1/setup says to another browser: no claim ticket"

# 5. The status.
step "observatory status"
"$tool" status --dir "$folder" </dev/null

# 6. The logs.
step "Searching the logs of the trial for the setup code"
logs=$(docker compose --project-name "$project" --file "$folder/compose.yaml" logs --no-color 2>&1)
health=$(docker inspect --format '{{json .State.Health}}' "$project-server-1")
plain=$(printf '%s' "$code" | tr -d '-')
small=$(printf '%s' "$plain" | tr 'A-Z' 'a-z')
# The shell compares, and no program gets the code on its command line. A code has letters,
# digits and a hyphen only, so it stands for itself in a pattern.
for form in "$code" "$plain" "$small"; do
  case "$logs
$health" in
    *"$form"*) fail "a log of the trial holds the setup code." ;;
  esac
done
echo "✓ No log of the trial holds the setup code"

# 7. The licence texts in the image.
step "Checking THIRD-PARTY-LICENCES.txt in the image"
texts="$folder/THIRD-PARTY-LICENCES.txt"
container=$(docker create "observatory-server:$version")
docker cp "$container:/usr/share/observatory/THIRD-PARTY-LICENCES.txt" "$texts" >/dev/null
docker rm "$container" >/dev/null
python3 -I scripts/check_licence_texts.py --texts "$texts" --crates target/deploy/compiled-crates.txt \
  --whole app/assets/fonts/OFL-DMSans.txt --whole app/assets/fonts/OFL-DMMono.txt

# 8. The browser test.
if [ "$browser_test" = yes ]; then
  step "The browser test of the installed product"
  # The code goes to the test on its standard input: a command line can be read by other users.
  # No program of this script gets the code as an argument; a self-test holds that.
  printf '%s\n' "$code" | python3 -I scripts/browser_test.py --dir "$folder" --tool "$tool" \
    --images "$root/$images" --browser "$browser" --setup-code-on-stdin
fi

step "The install test passed."
