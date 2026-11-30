#!/usr/bin/env bash
# Builds what an install of Observatory needs, from deploy/Dockerfile, into target/deploy/.
#
#     deploy/build.sh [--platform linux/amd64|linux/arm64]
#
# --platform is the processor type of the server that will run Observatory. Without it, the one of
# the machine that Docker runs on. The script writes:
#
#   - target/deploy/observatory-linux-x86_64 and observatory-linux-arm64, the host tool, static;
#   - target/deploy/THIRD-PARTY-LICENCES.txt and LICENSE, which go beside the host tool, and
#     compiled-crates.txt, the list that the licence texts were checked against;
#   - target/deploy/observatory-images-<version>-<arch>.tar, for `observatory install --images`:
#     the server image observatory-server:<version> and the pinned Caddy and PostgreSQL images,
#     each under a tag of Observatory's own (observatory-front:..., observatory-database:...);
#   - target/deploy/SHA256SUMS, the checksums of every file above. The install checks the images
#     file against it; `sha256sum --check --ignore-missing SHA256SUMS` checks the others.
#
# For this machine's own processor type, this machine's Docker downloads the pinned images and
# gives them their tags of Observatory's own, and the script loads the server image into it, as
# observatory-server:<version>. For another type, the script moves no name in this machine's
# Docker: the server image goes into a file only, and deploy/fetch_image.py downloads the pinned
# images of that type from Docker Hub by their digests, without Docker. No tag that a person may
# use is moved: the pinned images get tags of Observatory's own, which the install checks against
# the pinned digests.
#
# It needs Docker with its buildx plugin, running, Python 3.9 or newer, and the network: the build
# downloads the base images, the crates of Cargo.lock, cargo-about, NSH and musl's licence, each
# pinned, and the script downloads the Caddy and PostgreSQL images by their pinned digests.
set -euo pipefail

fail() {
  echo "error: $*" >&2
  exit 1
}

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

platform=""
while [ $# -gt 0 ]; do
  case "$1" in
    --platform)
      [ $# -ge 2 ] || fail "--platform needs a value: linux/amd64 or linux/arm64."
      platform=$2
      shift 2
      ;;
    --platform=*)
      platform=${1#*=}
      shift
      ;;
    -h | --help)
      # The comment at the top of this file, whole, without its marks.
      awk 'NR > 1 { if (!/^#/) exit; sub(/^# ?/, ""); print }' "$0"
      exit 0
      ;;
    *) fail "deploy/build.sh does not know $1; its one option is --platform linux/amd64 or linux/arm64." ;;
  esac
done

command -v docker >/dev/null 2>&1 \
  || fail "Docker is not installed; install Docker (Docker Desktop on a Mac, Docker Engine on Linux), then run deploy/build.sh again."
docker_arch=$(docker version --format '{{.Server.Arch}}' 2>/dev/null) \
  || fail "Docker is not running, or this user may not use it; start Docker, then run deploy/build.sh again."
docker buildx version >/dev/null 2>&1 \
  || fail "Docker has no buildx plugin, which builds deploy/Dockerfile; install it (the package docker-buildx-plugin), then run deploy/build.sh again."
command -v python3 >/dev/null 2>&1 || fail "deploy/build.sh needs Python 3.9 or newer as python3; install it, then run it again."

[ -n "$platform" ] || platform="linux/$docker_arch"
case "$platform" in
  linux/amd64) arch=x86_64 ;;
  linux/arm64) arch=arm64 ;;
  *) fail "Observatory is built for linux/amd64 and linux/arm64, not for $platform; give --platform linux/amd64 or linux/arm64." ;;
esac
native=no
[ "$platform" = "linux/$docker_arch" ] && native=yes

version=$(sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\(.*\)"$/\1/p' Cargo.toml)
[ -n "$version" ] || fail "Cargo.toml has no version in [workspace.package]; put it back, then run deploy/build.sh again."

# The pinned images as the host tool names them in crates/observatory-cli/src/templates.rs: the
# reference after `pub const FRONT_IMAGE: &str =` (and DATABASE_IMAGE), and the `local` tag of
# `pub const FRONT: Pinned` (and DATABASE).
templates=crates/observatory-cli/src/templates.rs
pinned_reference() {
  awk -v name="$1" '
    found { gsub(/[ ";]/, ""); print; exit }
    $0 ~ "^pub const " name ": &str =" { found = 1 }
  ' "$templates"
}
local_tag() {
  awk -v name="$1" '
    found && /^    local: "/ { gsub(/^    local: "|",$/, ""); print; exit }
    $0 ~ "^pub const " name ": Pinned" { found = 1 }
  ' "$templates"
}
front=$(pinned_reference FRONT_IMAGE)
database=$(pinned_reference DATABASE_IMAGE)
front_tag=$(local_tag FRONT)
database_tag=$(local_tag DATABASE)
case "$front" in caddy:*@sha256:*) ;; *) fail "$templates pins no Caddy image in FRONT_IMAGE that deploy/build.sh can read; it must be one line \"caddy:<tag>@sha256:<digest>\" after the line of the constant." ;; esac
case "$database" in postgres:*@sha256:*) ;; *) fail "$templates pins no PostgreSQL image in DATABASE_IMAGE that deploy/build.sh can read; it must be one line \"postgres:<tag>@sha256:<digest>\" after the line of the constant." ;; esac
case "$front_tag $database_tag" in "observatory-front:"*" observatory-database:"*) ;; *) fail "$templates names no tag of its own for the pinned images (local in FRONT and DATABASE) that deploy/build.sh can read." ;; esac

out=target/deploy
mkdir -p "$out"
work=$(mktemp -d "${TMPDIR:-/tmp}/observatory-build.XXXXXX")
trap 'rm -rf "$work"' EXIT
server="observatory-server:$version"
images="observatory-images-$version-$arch.tar"

echo "Building the server image $server for $platform."
if [ "$native" = yes ]; then
  docker build --file deploy/Dockerfile --platform "$platform" --build-arg "VERSION=$version" --tag "$server" --load . \
    || fail "the server image did not build; the lines above say why. Fix it, then run deploy/build.sh again."
else
  # Another processor type: into a file only, never into this machine's Docker under the tag.
  docker buildx build --file deploy/Dockerfile --platform "$platform" --build-arg "VERSION=$version" \
    --output "type=docker,dest=$work/server.tar,name=$server" . \
    || fail "the server image did not build; the lines above say why. Fix it, then run deploy/build.sh again."
fi

echo "Building the host tool for Linux on x86-64 and arm64."
docker build --file deploy/Dockerfile --build-arg "VERSION=$version" --target tools --output "type=local,dest=$out" . \
  || fail "the host tool did not build; the lines above say why. Fix it, then run deploy/build.sh again."

if [ "$native" = yes ]; then
  echo "Downloading the Caddy and PostgreSQL images for $platform from Docker Hub, by their pinned digests."
  for pair in "$front=$front_tag" "$database=$database_tag"; do
    image=${pair%%=*}
    tag=${pair#*=}
    docker pull --quiet --platform "$platform" "$image" >/dev/null \
      || fail "Docker could not download $image; check the network connection, then run deploy/build.sh again."
    # A tag of Observatory's own: the file carries the image under it, so that Docker finds it
    # after `docker load` on either of its stores of images, and no tag that a person uses moves.
    docker tag "$image" "$tag" || fail "Docker could not tag $image as $tag; the lines above say why."
  done
  echo "Writing $out/$images."
  docker save --output "$out/$images" "$server" "$front_tag" "$database_tag" \
    || fail "Docker could not write $out/$images; check the free space in $out, then run deploy/build.sh again."
else
  # Another processor type: never through this machine's Docker. Docker's older store of images
  # keeps one platform under a name, so a pull of that type would move the pinned name and the
  # tag to that type's image, which a later install on this machine would then find and run.
  echo "Downloading the Caddy and PostgreSQL images for $platform from Docker Hub, by their pinned digests, without this machine's Docker."
  python3 -I deploy/fetch_image.py "$work/front.tar" "$front" "$platform" "$front_tag" \
    || fail "the Caddy image for $platform was not downloaded; the line above says why."
  python3 -I deploy/fetch_image.py "$work/database.tar" "$database" "$platform" "$database_tag" \
    || fail "the PostgreSQL image for $platform was not downloaded; the line above says why."
  echo "Writing $out/$images."
  python3 -I deploy/merge_images.py "$out/$images" "$work/server.tar" "$work/front.tar" "$work/database.tar" \
    || fail "the images could not be joined into $out/$images; the lines above say why."
fi

# Every file that the build wrote, and every images file in the folder, for each processor type
# built, keeps its line. compiled-crates.txt is in it: it is the list that the licence texts were
# checked against, and scripts/check_licence_texts.py checks them against it again.
files=(observatory-linux-x86_64 observatory-linux-arm64 THIRD-PARTY-LICENCES.txt LICENSE compiled-crates.txt)
while IFS= read -r built; do files+=("$built"); done < <(cd "$out" && ls observatory-images-*.tar)
(
  cd "$out"
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "${files[@]}"
  else
    shasum -a 256 "${files[@]}"
  fi
) >"$out/SHA256SUMS"

echo ""
echo "Wrote, in $out:"
for file in "${files[@]}" SHA256SUMS; do
  printf '  %-36s %s\n' "$file" "$(du -h "$out/$file" | cut -f 1)"
done
if [ "$native" = yes ]; then
  echo "and loaded the image $server into this machine's Docker."
  echo ""
  echo "To try Observatory on this machine:"
  echo "  observatory install --local --images $out/$images"
fi
echo ""
echo "To install it on a Linux server of the type $platform, copy these files there, and run:"
echo "  sudo ./observatory-linux-$arch install --images $images"
echo "The install checks the images file against SHA256SUMS beside it. To check every file that"
echo "was copied, run this in their folder before the install:"
echo "  sha256sum --check --ignore-missing SHA256SUMS"
