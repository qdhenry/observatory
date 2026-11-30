"""Downloads one pinned image for one processor type into a file that `docker load` reads.

    python3 -I deploy/fetch_image.py OUT.tar REFERENCE PLATFORM TAG [--registry URL]

deploy/build.sh needs it for another processor type than the local Docker's. A download of that
type through the local Docker could move the local Docker's names: Docker's older store of images
keeps one platform under a name, so `docker pull --platform` of the other type puts that type's
image under the pinned name, and a tag made from it follows. This script never calls Docker, so
the local Docker's names stay as they were.

REFERENCE is the image as crates/observatory-cli/src/templates.rs pins it at Docker Hub:
`<name>:<tag>@sha256:<digest of the list of platforms>`. PLATFORM is linux/amd64 or linux/arm64.
The script downloads the list, the one manifest of PLATFORM that the list names, its
configuration and its layers, and checks each against the digest and the size that name it.
OUT.tar holds them as `docker save` writes an image, under the tag TAG (such as
observatory-front:2.11.9-alpine). `docker load` then gives the image one of the ids that the host
tool checks: the manifest's digest in Docker's containerd store, the configuration's digest in
the older store.

It refuses, with one sentence and exit status 1, and leaves no OUT.tar behind:

- a reference that is not pinned by the digest of a list, or a platform or a tag of another form;
- a registry that cannot be reached, or that refuses or does not find what the script asks for;
- a list without exactly one manifest for PLATFORM;
- bytes that do not give the digest or the size that names them.

It sends the registry's token to the registry only, never to the address that a download is sent
on to. --registry names another registry with the same API, for the self-test. Run it with `-I`,
as deploy/build.sh does. It needs Python 3.9 or newer, and the standard library only.
"""

from __future__ import annotations

import hashlib
import http.client
import io
import json
import os
import re
import sys
import tarfile
import tempfile
import urllib.error
import urllib.parse
import urllib.request

# Docker Hub's registry.
REGISTRY = "https://registry-1.docker.io"

# The kinds of a list of platforms, and of one platform's manifest, that the script reads.
LIST_TYPES = (
    "application/vnd.oci.image.index.v1+json",
    "application/vnd.docker.distribution.manifest.list.v2+json",
)
MANIFEST_TYPES = (
    "application/vnd.oci.image.manifest.v1+json",
    "application/vnd.docker.distribution.manifest.v2+json",
)

# Each platform that Observatory is built for: its architecture, and the variants that the list
# may give it.
PLATFORMS = {"linux/amd64": ("amd64", (None,)), "linux/arm64": ("arm64", (None, "v8"))}

# A reference pinned by digest, as templates.rs writes it; a name of Docker Hub's own images
# (`caddy`) or of a namespace there (`library/caddy`).
REFERENCE = re.compile(
    r"^(?P<name>[a-z0-9]+(?:[._-][a-z0-9]+)*(?:/[a-z0-9]+(?:[._-][a-z0-9]+)*)?)"
    r":(?P<tag>[A-Za-z0-9_][A-Za-z0-9_.-]{0,127})@(?P<digest>sha256:[0-9a-f]{64})$"
)

# A tag of Observatory's own, as templates.rs writes it.
TAG = re.compile(r"^(?P<name>[a-z0-9]+(?:[._-][a-z0-9]+)*):(?P<tag>[A-Za-z0-9_][A-Za-z0-9_.-]{0,127})$")

# The most bytes of a list, a manifest or a configuration: they are some kilobytes.
LARGEST_DOCUMENT = 4 << 20

# How long a request waits for the registry, in seconds, each time it reads.
TIMEOUT = 60

# The size of each read of a layer.
CHUNK = 1 << 20


class Refused(Exception):
    """The download is refused. The message is one sentence."""


def said(error: BaseException) -> str:
    """What an error says, on one line: the refusal is one sentence."""
    return " ".join(str(error).split()) or type(error).__name__


class Registry:
    """The registry's API for one repository, with the token that it asks for."""

    def __init__(self, base: str, repository: str) -> None:
        self.base = base.rstrip("/")
        self.repository = repository
        self.token: str | None = None

    def open(self, path: str, accept: tuple[str, ...] = ()) -> http.client.HTTPResponse:
        """Asks for `path` of the repository, and for a token once, when the registry wants one."""
        url = f"{self.base}/v2/{self.repository}/{path}"
        while True:
            request = urllib.request.Request(url)
            if accept:
                request.add_header("Accept", ", ".join(accept))
            if self.token is not None:
                # Not sent on with a redirect: a download of a layer goes on to another address.
                request.add_unredirected_header("Authorization", f"Bearer {self.token}")
            try:
                return urllib.request.urlopen(request, timeout=TIMEOUT)
            except urllib.error.HTTPError as error:
                error.close()
                if error.code == 401 and self.token is None:
                    self.token = self.ask_token(error.headers.get("WWW-Authenticate", ""))
                    continue
                raise Refused(
                    f"the registry {self.base} answered {error.code} {said(error.reason)} for {self.repository} "
                    f"{path}; check the pin in crates/observatory-cli/src/templates.rs, then build again."
                ) from None
            except (urllib.error.URLError, OSError) as error:
                raise Refused(
                    f"the registry {self.base} cannot be reached ({said(error)}); check the network connection, "
                    "then build again."
                ) from None

    def ask_token(self, challenge: str) -> str:
        """The token that the registry's `WWW-Authenticate: Bearer ...` asks for, without a login."""
        if not challenge.lower().startswith("bearer "):
            raise Refused(f"the registry {self.base} asks for a login that the script cannot give ({challenge}).")
        fields = dict(re.findall(r'(\w+)="([^"]*)"', challenge))
        realm = fields.pop("realm", "")
        if not realm.startswith(("https://", "http://")):
            raise Refused(f"the registry {self.base} names no address for its token ({challenge}).")
        url = realm + "?" + urllib.parse.urlencode(fields)
        try:
            with urllib.request.urlopen(url, timeout=TIMEOUT) as answer:
                content = json.loads(answer.read(LARGEST_DOCUMENT))
        except urllib.error.HTTPError as error:
            error.close()
            raise Refused(f"the registry's token address {realm} answered {error.code} {said(error.reason)}.") from None
        except (urllib.error.URLError, OSError) as error:
            raise Refused(
                f"the registry's token address {realm} cannot be reached ({said(error)}); check the network "
                "connection, then build again."
            ) from None
        except ValueError as error:
            raise Refused(f"the registry's token address {realm} gave no JSON ({said(error)}).") from None
        token = (content.get("token") or content.get("access_token")) if isinstance(content, dict) else None
        if not isinstance(token, str) or not token:
            raise Refused(f"the registry's token address {realm} gave no token.")
        return token


def read_document(registry: Registry, path: str, digest: str, size: int | None, accept: tuple[str, ...] = ()) -> bytes:
    """The bytes of a list, a manifest or a configuration, once they give `digest` and `size`."""
    answer = registry.open(path, accept)
    try:
        with answer:
            data = answer.read(LARGEST_DOCUMENT + 1)
    except OSError as error:
        raise Refused(f"the download of {digest} from {registry.base} broke off ({said(error)}); build again.") from None
    check(data, digest, size, registry)
    return data


def check(data: bytes, digest: str, size: int | None, registry: Registry) -> None:
    if size is not None and len(data) != size:
        raise Refused(f"{registry.repository} {digest} from {registry.base} has {len(data)} bytes, not {size}.")
    if "sha256:" + hashlib.sha256(data).hexdigest() != digest:
        raise Refused(f"the bytes of {registry.repository} {digest} from {registry.base} do not give that digest.")


def descriptor(entry: object, kinds: tuple[str, ...], what: str) -> tuple[str, str, int]:
    """The kind, the digest and the size of a descriptor in a list or a manifest."""
    if not isinstance(entry, dict):
        raise Refused(f"{what} is not a descriptor with a digest and a size.")
    kind, digest, size = entry.get("mediaType"), entry.get("digest"), entry.get("size")
    if not (isinstance(digest, str) and re.fullmatch(r"sha256:[0-9a-f]{64}", digest)):
        raise Refused(f"{what} names no SHA-256 digest.")
    if not isinstance(size, int) or isinstance(size, bool) or size < 0:
        raise Refused(f"{what} names no size.")
    if kinds and kind not in kinds:
        raise Refused(f"{what} is of the kind {kind}, which the script does not read.")
    return str(kind), digest, size


def parsed(data: bytes, what: str) -> dict:
    try:
        content = json.loads(data)
    except ValueError as error:
        raise Refused(f"{what} is not JSON ({said(error)}).") from None
    if not isinstance(content, dict):
        raise Refused(f"{what} is not a JSON object.")
    return content


def manifest_of(registry: Registry, list_digest: str, platform: str) -> tuple[str, str, bytes]:
    """The kind, the digest and the bytes of the one manifest of `platform` in the pinned list."""
    data = read_document(registry, f"manifests/{list_digest}", list_digest, None, LIST_TYPES + MANIFEST_TYPES)
    content = parsed(data, f"the list {list_digest}")
    # An OCI list may leave out its kind; a manifest of one platform never has "manifests".
    is_list = content.get("mediaType") in LIST_TYPES or ("mediaType" not in content and "manifests" in content)
    if not is_list:
        raise Refused(
            f"{registry.repository} {list_digest} is not a list of platforms; pin the digest of the list in "
            "crates/observatory-cli/src/templates.rs."
        )
    architecture, variants = PLATFORMS[platform]
    found = []
    for entry in content.get("manifests") or []:
        if not isinstance(entry, dict) or not isinstance(entry.get("platform"), dict):
            continue
        named = entry["platform"]
        if named.get("os") == "linux" and named.get("architecture") == architecture and named.get("variant") in variants:
            found.append(descriptor(entry, MANIFEST_TYPES, f"the manifest of {platform} in the list {list_digest}"))
    if len(found) != 1:
        raise Refused(f"the list {list_digest} of {registry.repository} names {len(found)} manifests for {platform}, not one.")
    kind, digest, size = found[0]
    return kind, digest, read_document(registry, f"manifests/{digest}", digest, size, (kind,))


class Counted(io.RawIOBase):
    """The bytes of one download of `size` bytes, hashed as tarfile copies them.

    A download that ends before `size` is refused here, before tarfile sees it short.
    """

    def __init__(self, source: http.client.HTTPResponse, registry: Registry, digest: str, size: int) -> None:
        super().__init__()
        self.source = source
        self.registry = registry
        self.digest = digest
        self.size = size
        self.count = 0
        self.hash = hashlib.sha256()

    def read(self, size: int = -1) -> bytes:
        wanted = self.size - self.count if size < 0 else min(size, self.size - self.count)
        data = b""
        while len(data) < wanted:
            try:
                more = self.source.read(wanted - len(data))
            except OSError as error:
                raise Refused(
                    f"the download of {self.digest} from {self.registry.base} broke off ({said(error)}); build again."
                ) from None
            if not more:
                raise Refused(
                    f"{self.registry.repository} {self.digest} from {self.registry.base} has fewer bytes than {self.size}."
                )
            data += more
        self.count += len(data)
        self.hash.update(data)
        return data


def add(out: tarfile.TarFile, name: str, data: bytes) -> None:
    info = tarfile.TarInfo(name)
    info.size = len(data)
    info.mode = 0o644
    out.addfile(info, io.BytesIO(data))


def add_blob(out: tarfile.TarFile, registry: Registry, digest: str, size: int) -> None:
    """Copies one layer from the registry into the archive, and checks its digest and its size."""
    info = tarfile.TarInfo("blobs/sha256/" + digest.removeprefix("sha256:"))
    info.size = size
    info.mode = 0o644
    answer = registry.open(f"blobs/{digest}")
    with answer:
        counted = Counted(answer, registry, digest, size)
        out.addfile(info, counted)
    if "sha256:" + counted.hash.hexdigest() != digest:
        raise Refused(f"the bytes of {registry.repository} {digest} from {registry.base} do not give that digest.")


def fetch(out: tarfile.TarFile, registry_url: str, reference: str, platform: str, tag: str) -> None:
    pinned = REFERENCE.match(reference)
    if pinned is None:
        raise Refused(f"{reference} is not an image pinned by digest, as <name>:<tag>@sha256:<digest of the list>.")
    if platform not in PLATFORMS:
        raise Refused(f"Observatory is built for linux/amd64 and linux/arm64, not for {platform}.")
    tagged = TAG.match(tag)
    if tagged is None:
        raise Refused(f"{tag} is not a tag of the form <name>:<tag>, such as observatory-front:2.11.9-alpine.")
    name = pinned["name"] if "/" in pinned["name"] else "library/" + pinned["name"]
    registry = Registry(registry_url, name)
    kind, manifest_digest, manifest = manifest_of(registry, pinned["digest"], platform)
    content = parsed(manifest, f"the manifest {manifest_digest}")
    _, config_digest, config_size = descriptor(content.get("config"), (), f"the configuration of {manifest_digest}")
    layers = content.get("layers")
    if not isinstance(layers, list) or not layers:
        raise Refused(f"the manifest {manifest_digest} names no layers.")
    named = [descriptor(layer, (), f"a layer of {manifest_digest}") for layer in layers]
    config = read_document(registry, f"blobs/{config_digest}", config_digest, config_size)

    blobs = "blobs/sha256/"
    add(out, blobs + manifest_digest.removeprefix("sha256:"), manifest)
    add(out, blobs + config_digest.removeprefix("sha256:"), config)
    written = {manifest_digest, config_digest}
    for _, digest, size in named:
        if digest not in written:
            add_blob(out, registry, digest, size)
            written.add(digest)
    add(out, "oci-layout", json.dumps({"imageLayoutVersion": "1.0.0"}).encode())
    index = {
        "schemaVersion": 2,
        "mediaType": "application/vnd.oci.image.index.v1+json",
        "manifests": [
            {
                "mediaType": kind,
                "digest": manifest_digest,
                "size": len(manifest),
                "annotations": {
                    "io.containerd.image.name": f"docker.io/library/{tag}",
                    "org.opencontainers.image.ref.name": tagged["tag"],
                },
            }
        ],
    }
    add(out, "index.json", json.dumps(index).encode())
    entry = {
        "Config": blobs + config_digest.removeprefix("sha256:"),
        "RepoTags": [tag],
        "Layers": [blobs + digest.removeprefix("sha256:") for _, digest, _ in named],
    }
    add(out, "manifest.json", json.dumps([entry]).encode())


def main(arguments: list[str]) -> int:
    registry = REGISTRY
    if len(arguments) == 6 and arguments[4] == "--registry":
        registry = arguments[5]
        arguments = arguments[:4]
    if len(arguments) != 4:
        sys.stderr.write("usage: python3 -I deploy/fetch_image.py OUT.tar REFERENCE PLATFORM TAG [--registry URL]\n")
        return 1
    output, reference, platform, tag = arguments
    folder = os.path.dirname(os.path.abspath(output))
    try:
        handle, partial = tempfile.mkstemp(prefix=".fetch-image-", suffix=".tar", dir=folder)
    except OSError as error:
        sys.stderr.write(f"The image {reference} was not downloaded: {output} cannot be written ({said(error)}); check the folder.\n")
        return 1
    try:
        with os.fdopen(handle, "wb") as file, tarfile.open(fileobj=file, mode="w") as out:
            fetch(out, registry, reference, platform, tag)
        # mkstemp makes the file readable by its owner only; the archive gets the mode of a new file.
        mask = os.umask(0)
        os.umask(mask)
        os.chmod(partial, 0o666 & ~mask)
        os.replace(partial, output)
    except Refused as refusal:
        os.unlink(partial)
        sys.stderr.write(f"The image {reference} for {platform} was not downloaded: {refusal}\n")
        return 1
    except OSError as error:
        os.unlink(partial)
        sys.stderr.write(f"The image {reference} was not downloaded: {output} cannot be written ({said(error)}); check the free space.\n")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
