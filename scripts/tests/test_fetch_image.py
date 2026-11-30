#!/usr/bin/env python3
"""The self-test of deploy/fetch_image.py.

deploy/build.sh downloads the pinned Caddy and PostgreSQL images with that script when it builds
for another processor type than the local Docker's, so that the local Docker's names never move.
Each test serves a small made-up image from a fake registry on this machine, with the API of
Docker Hub's (a token, a list of platforms, manifests, and layers sent on to another address),
and runs the real script against it as the build does.

    python3 -I scripts/tests/test_fetch_image.py              run every test
    python3 -I scripts/tests/test_fetch_image.py -k layer     run the tests with that word
    python3 -I scripts/tests/test_fetch_image.py -v           name each test

It needs Python 3.11 or newer, and no network.
"""

from __future__ import annotations

import sys

# The same guard as in the gate's other self-tests, for a run by hand with an old Python.
if sys.version_info < (3, 11):
    sys.stderr.write(
        "scripts/tests/test_fetch_image.py needs Python 3.11 or newer and this is Python %d.%d, "
        "so install a newer Python (on macOS: brew install python) and run it again.\n"
        % sys.version_info[:2]
    )
    sys.exit(1)

import hashlib
import http.server
import json
import shutil
import socket
import subprocess
import tarfile
import tempfile
import threading
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
SCRIPT = REPO / "deploy" / "fetch_image.py"
MERGE = REPO / "deploy" / "merge_images.py"
TOKEN = "made-up-token"
TAG = "observatory-front:2.11.9-alpine"
OCI_INDEX = "application/vnd.oci.image.index.v1+json"
OCI_MANIFEST = "application/vnd.oci.image.manifest.v1+json"


def sha(data: bytes) -> str:
    return "sha256:" + hashlib.sha256(data).hexdigest()


class Platform:
    """One platform's made-up image: two layers, the configuration and the manifest."""

    def __init__(self, architecture: str, variant: str | None) -> None:
        self.architecture = architecture
        self.variant = variant
        self.layers = [f"layer one of {architecture}".encode() * 1000, f"layer two of {architecture}".encode()]
        self.config = json.dumps({"architecture": architecture, "os": "linux"}).encode()
        self.manifest = json.dumps(
            {
                "schemaVersion": 2,
                "mediaType": OCI_MANIFEST,
                "config": {"mediaType": "application/vnd.oci.image.config.v1+json", "digest": sha(self.config), "size": len(self.config)},
                "layers": [
                    {"mediaType": "application/vnd.oci.image.layer.v1.tar+gzip", "digest": sha(layer), "size": len(layer)}
                    for layer in self.layers
                ],
            }
        ).encode()

    def entry(self) -> dict:
        platform = {"architecture": self.architecture, "os": "linux"}
        if self.variant:
            platform["variant"] = self.variant
        return {"mediaType": OCI_MANIFEST, "digest": sha(self.manifest), "size": len(self.manifest), "platform": platform}


class Fake:
    """What the fake registry serves, and what it saw."""

    def __init__(self) -> None:
        self.amd64 = Platform("amd64", None)
        self.arm64 = Platform("arm64", "v8")
        attestation = {"mediaType": OCI_MANIFEST, "digest": sha(b"attestation"), "size": 11, "platform": {"architecture": "unknown", "os": "unknown"}}
        self.list = json.dumps(
            {"schemaVersion": 2, "mediaType": OCI_INDEX, "manifests": [self.amd64.entry(), self.arm64.entry(), attestation]}
        ).encode()
        # Each document by its digest, and each blob by its digest; a test may change what is sent.
        self.manifests = {sha(self.list): self.list, sha(self.amd64.manifest): self.amd64.manifest, sha(self.arm64.manifest): self.arm64.manifest}
        self.blobs = {sha(data): data for platform in (self.amd64, self.arm64) for data in (platform.config, *platform.layers)}
        self.sent: dict[str, bytes] = {}
        self.authorized_downloads: list[str] = []
        self.paths: list[str] = []

    def reference(self) -> str:
        return f"caddy:2.11.9-alpine@{sha(self.list)}"


def serve(fake: Fake) -> tuple[http.server.ThreadingHTTPServer, str]:
    class Handler(http.server.BaseHTTPRequestHandler):
        def log_message(self, *_: object) -> None:
            pass

        def answer(self, status: int, data: bytes = b"", headers: dict[str, str] | None = None) -> None:
            self.send_response(status)
            for name, value in (headers or {}).items():
                self.send_header(name, value)
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)

        def do_GET(self) -> None:
            fake.paths.append(self.path)
            base = f"http://127.0.0.1:{self.server.server_address[1]}"
            if self.path.startswith("/token?"):
                self.answer(200, json.dumps({"token": TOKEN}).encode())
                return
            if self.path.startswith("/downloads/"):
                # The address that a layer is sent on to, as Docker Hub sends it to its CDN.
                if self.headers.get("Authorization"):
                    fake.authorized_downloads.append(self.path)
                digest = self.path.removeprefix("/downloads/")
                self.answer(200, fake.sent.get(digest, fake.blobs.get(digest, b"")))
                return
            if self.headers.get("Authorization") != f"Bearer {TOKEN}":
                challenge = f'Bearer realm="{base}/token",service="registry.test",scope="repository:library/caddy:pull"'
                self.answer(401, b"{}", {"WWW-Authenticate": challenge})
                return
            prefix = "/v2/library/caddy/"
            if self.path.startswith(prefix + "manifests/"):
                digest = self.path.removeprefix(prefix + "manifests/")
                if digest not in fake.manifests:
                    self.answer(404, b"{}")
                    return
                self.answer(200, fake.manifests[digest], {"Content-Type": OCI_INDEX})
                return
            if self.path.startswith(prefix + "blobs/"):
                digest = self.path.removeprefix(prefix + "blobs/")
                if digest not in fake.blobs:
                    self.answer(404, b"{}")
                    return
                # A configuration is answered here; a layer is sent on to another address.
                if any(digest == sha(platform.config) for platform in (fake.amd64, fake.arm64)):
                    self.answer(200, fake.sent.get(digest, fake.blobs[digest]))
                else:
                    self.answer(307, b"", {"Location": f"{base}/downloads/{digest}"})
                return
            self.answer(404, b"{}")

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, kwargs={"poll_interval": 0.05}, daemon=True).start()
    return server, f"http://127.0.0.1:{server.server_address[1]}"


def blob(data: bytes) -> str:
    """The name of a blob in an archive."""
    return "blobs/sha256/" + sha(data).removeprefix("sha256:")


def read_tar(path: Path) -> dict[str, bytes]:
    with tarfile.open(path) as tar:
        return {member.name: tar.extractfile(member).read() for member in tar if member.isfile()}


class FetchImageTest(unittest.TestCase):
    def setUp(self) -> None:
        self.folder = Path(tempfile.mkdtemp(prefix="fetch-image-test-"))
        self.addCleanup(shutil.rmtree, self.folder)
        self.fake = Fake()
        server, self.registry = serve(self.fake)
        self.addCleanup(server.server_close)
        self.addCleanup(server.shutdown)
        self.out = self.folder / "front.tar"

    def run_script(self, *arguments: str, registry: str | None = None) -> subprocess.CompletedProcess[str]:
        command = [sys.executable, "-I", str(SCRIPT), *arguments, "--registry", registry or self.registry]
        return subprocess.run(command, capture_output=True, text=True, cwd=self.folder, check=False, timeout=60)

    def fetch(self, platform: str = "linux/amd64", reference: str | None = None) -> subprocess.CompletedProcess[str]:
        return self.run_script(str(self.out), reference or self.fake.reference(), platform, TAG)

    def assert_refused(self, ran: subprocess.CompletedProcess[str], *words: str) -> None:
        self.assertEqual(ran.returncode, 1, ran.stdout + ran.stderr)
        self.assertEqual(len(ran.stderr.strip().splitlines()), 1, ran.stderr)
        self.assertIn("was not downloaded", ran.stderr)
        for word in words:
            self.assertIn(word, ran.stderr)
        self.assertNotIn("Traceback", ran.stderr)
        self.assertEqual([path.name for path in self.folder.iterdir()], [], "no file is left behind")

    def test_the_manifest_of_the_platform_is_written_as_docker_save_writes_it_under_the_tag(self) -> None:
        ran = self.fetch()
        self.assertEqual(ran.returncode, 0, ran.stderr)
        files = read_tar(self.out)
        image = self.fake.amd64
        self.assertEqual(
            set(files),
            {"oci-layout", "index.json", "manifest.json", blob(image.manifest), blob(image.config), *map(blob, image.layers)},
        )
        index = json.loads(files["index.json"])
        self.assertEqual(
            index["manifests"],
            [
                {
                    "mediaType": OCI_MANIFEST,
                    "digest": sha(image.manifest),
                    "size": len(image.manifest),
                    "annotations": {
                        "io.containerd.image.name": "docker.io/library/observatory-front:2.11.9-alpine",
                        "org.opencontainers.image.ref.name": "2.11.9-alpine",
                    },
                }
            ],
        )
        self.assertEqual(
            json.loads(files["manifest.json"]),
            [{"Config": blob(image.config), "RepoTags": [TAG], "Layers": list(map(blob, image.layers))}],
        )
        for name, data in files.items():
            if name.startswith("blobs/"):
                self.assertEqual(sha(data).removeprefix("sha256:"), name.removeprefix("blobs/sha256/"))

    def test_arm64_takes_the_manifest_of_arm64_and_never_another_platforms(self) -> None:
        ran = self.fetch("linux/arm64")
        self.assertEqual(ran.returncode, 0, ran.stderr)
        files = read_tar(self.out)
        self.assertEqual(json.loads(files["index.json"])["manifests"][0]["digest"], sha(self.fake.arm64.manifest))
        self.assertFalse(any(sha(layer).removeprefix("sha256:") in name for layer in self.fake.amd64.layers for name in files))

    def test_the_token_goes_to_the_registry_only_and_never_where_a_layer_is_sent_on(self) -> None:
        ran = self.fetch()
        self.assertEqual(ran.returncode, 0, ran.stderr)
        self.assertTrue(any(path.startswith("/downloads/") for path in self.fake.paths), self.fake.paths)
        self.assertEqual(self.fake.authorized_downloads, [])

    def test_merge_images_joins_the_download_as_an_archive_of_docker_save(self) -> None:
        self.assertEqual(self.fetch().returncode, 0)
        joined = self.folder / "joined.tar"
        ran = subprocess.run([sys.executable, "-I", str(MERGE), str(joined), str(self.out)], capture_output=True, text=True, check=False)
        self.assertEqual(ran.returncode, 0, ran.stderr)

    def test_a_list_whose_bytes_do_not_give_the_pinned_digest_is_refused(self) -> None:
        pinned = self.fake.reference()
        self.fake.manifests[sha(self.fake.list)] = self.fake.list.replace(b"amd64", b"amd65", 1)
        self.assert_refused(self.fetch(reference=pinned), "do not give that digest")

    def test_a_manifest_that_is_not_the_one_the_list_names_is_refused(self) -> None:
        self.fake.manifests[sha(self.fake.amd64.manifest)] = self.fake.arm64.manifest
        self.assert_refused(self.fetch(), "linux/amd64")

    def test_a_layer_with_other_bytes_of_the_same_size_is_refused(self) -> None:
        layer = self.fake.amd64.layers[0]
        self.fake.sent[sha(layer)] = b"x" * len(layer)
        self.assert_refused(self.fetch(), "do not give that digest")

    def test_a_layer_that_is_cut_short_is_refused(self) -> None:
        layer = self.fake.amd64.layers[0]
        self.fake.sent[sha(layer)] = layer[: len(layer) // 2]
        self.assert_refused(self.fetch(), "fewer bytes than")

    def test_a_configuration_with_other_bytes_is_refused(self) -> None:
        config = self.fake.amd64.config
        self.fake.sent[sha(config)] = config.replace(b"amd64", b"arm64")
        self.assert_refused(self.fetch(), "do not give that digest")

    def test_a_list_without_the_platform_is_refused(self) -> None:
        listed = json.dumps({"schemaVersion": 2, "mediaType": OCI_INDEX, "manifests": [self.fake.arm64.entry()]}).encode()
        self.fake.manifests[sha(listed)] = listed
        self.assert_refused(self.fetch(reference=f"caddy:2.11.9-alpine@{sha(listed)}"), "names 0 manifests for linux/amd64")

    def test_a_pin_of_one_platforms_manifest_is_refused(self) -> None:
        pinned = f"caddy:2.11.9-alpine@{sha(self.fake.amd64.manifest)}"
        self.assert_refused(self.fetch(reference=pinned), "is not a list of platforms")

    def test_a_reference_without_a_digest_another_platform_or_a_bad_tag_is_refused(self) -> None:
        self.assert_refused(self.fetch(reference="caddy:2.11.9-alpine"), "is not an image pinned by digest")
        self.assert_refused(self.fetch("linux/riscv64"), "not for linux/riscv64")
        ran = self.run_script(str(self.out), self.fake.reference(), "linux/amd64", "observatory-front")
        self.assert_refused(ran, "is not a tag of the form")

    def test_a_pin_that_the_registry_does_not_have_is_refused(self) -> None:
        self.assert_refused(self.fetch(reference=f"caddy:2.11.9-alpine@{sha(b'nothing')}"), "answered 404")

    def test_a_registry_that_cannot_be_reached_is_one_sentence(self) -> None:
        ran = self.run_script(str(self.out), self.fake.reference(), "linux/amd64", TAG, registry=refusing_address())
        self.assert_refused(ran, "cannot be reached", "check the network connection")

    def test_a_refused_download_keeps_an_earlier_file(self) -> None:
        self.out.write_bytes(b"an earlier file")
        layer = self.fake.amd64.layers[0]
        self.fake.sent[sha(layer)] = b"x" * len(layer)
        ran = self.fetch()
        self.assertEqual(ran.returncode, 1)
        self.assertEqual(self.out.read_bytes(), b"an earlier file")
        self.assertEqual([path.name for path in self.folder.iterdir()], ["front.tar"])

    def test_without_its_four_arguments_the_script_prints_its_usage_and_exits_1(self) -> None:
        ran = subprocess.run([sys.executable, "-I", str(SCRIPT), str(self.out)], capture_output=True, text=True, check=False)
        self.assertEqual(ran.returncode, 1)
        self.assertIn("usage: python3 -I deploy/fetch_image.py OUT.tar REFERENCE PLATFORM TAG", ran.stderr)


def refusing_address() -> str:
    """The address of a port on this machine where nothing listens: one that was free a moment ago."""
    with socket.socket() as free:
        free.bind(("127.0.0.1", 0))
        port = free.getsockname()[1]
    return f"http://127.0.0.1:{port}"


if __name__ == "__main__":
    unittest.main()
