#!/usr/bin/env python3
"""The self-test of deploy/merge_images.py.

deploy/build.sh joins image archives with that script when it builds for another processor type
than the local Docker's: the server image and each pinned image. Each test writes small
made-up archives, in the layout that `docker save` writes, into a temporary folder outside the
repository, and runs the real script on them as the build does.

    python3 -I scripts/tests/test_merge_images.py              run every test
    python3 -I scripts/tests/test_merge_images.py -k clash     run the tests with that word
    python3 -I scripts/tests/test_merge_images.py -v           name each test

It needs Python 3.11 or newer.
"""

from __future__ import annotations

import sys

# The same guard as in the gate's other self-tests, for a run by hand with an old Python.
if sys.version_info < (3, 11):
    sys.stderr.write(
        "scripts/tests/test_merge_images.py needs Python 3.11 or newer and this is Python %d.%d, "
        "so install a newer Python (on macOS: brew install python) and run it again.\n"
        % sys.version_info[:2]
    )
    sys.exit(1)

import hashlib
import io
import json
import os
import shutil
import subprocess
import tarfile
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
SCRIPT = REPO / "deploy" / "merge_images.py"
OLD_PYTHON = "/usr/bin/python3"  # on macOS this is Python 3.9
BLOBS = "blobs/sha256/"


def digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


class Image:
    """A made-up image: one layer, its config and its manifest, under one tag."""

    def __init__(self, tag: str, layer: bytes) -> None:
        self.tag = tag
        self.layer = layer
        self.config = json.dumps(
            {"architecture": "amd64", "os": "linux", "rootfs": {"type": "layers", "diff_ids": [f"sha256:{digest(layer)}"]}}
        ).encode()
        self.manifest = json.dumps(
            {
                "schemaVersion": 2,
                "mediaType": "application/vnd.oci.image.manifest.v1+json",
                "config": {"digest": f"sha256:{digest(self.config)}", "size": len(self.config)},
                "layers": [{"digest": f"sha256:{digest(layer)}", "size": len(layer)}],
            }
        ).encode()

    def blobs(self) -> dict[str, bytes]:
        return {BLOBS + digest(data): data for data in (self.layer, self.config, self.manifest)}

    def index_entry(self) -> dict:
        return {
            "mediaType": "application/vnd.oci.image.manifest.v1+json",
            "digest": f"sha256:{digest(self.manifest)}",
            "size": len(self.manifest),
            "annotations": {
                "io.containerd.image.name": f"docker.io/library/{self.tag}",
                "org.opencontainers.image.ref.name": self.tag.split(":")[1],
            },
        }

    def manifest_entry(self) -> dict:
        return {"Config": BLOBS + digest(self.config), "RepoTags": [self.tag], "Layers": [BLOBS + digest(self.layer)]}


SERVER = Image("observatory-server:0.1.0", b"the server's layer " * 300)
FRONT = Image("observatory-front:2.10.2", b"the front's layer " * 200)
DATABASE = Image("observatory-database:19.1", b"the database's layer " * 200)


def files_of(
    images: list[Image],
    index: bool = True,
    manifest: bool = True,
    repositories: dict | None = None,
) -> dict[str, bytes]:
    """The files of an archive of `images`, as `docker save` writes them, by their names."""
    files: dict[str, bytes] = {}
    for image in images:
        files.update(image.blobs())
    if index:
        files["index.json"] = json.dumps(
            {"schemaVersion": 2, "mediaType": "application/vnd.oci.image.index.v1+json", "manifests": [i.index_entry() for i in images]}
        ).encode()
    if manifest:
        files["manifest.json"] = json.dumps([image.manifest_entry() for image in images]).encode()
    if repositories is None:
        repositories = {}
        for image in images:
            name, tag = image.tag.split(":")
            repositories.setdefault(name, {})[tag] = digest(image.config)
    if repositories:
        files["repositories"] = json.dumps(repositories).encode()
    files["oci-layout"] = b'{"imageLayoutVersion": "1.0.0"}'
    return files


def write_tar(path: Path, files: dict[str, bytes], prefix: str = "") -> Path:
    with tarfile.open(path, "w") as tar:
        for folder in ("blobs", "blobs/sha256"):
            info = tarfile.TarInfo(prefix + folder)
            info.type = tarfile.DIRTYPE
            info.mode = 0o755
            tar.addfile(info)
        for name, data in files.items():
            info = tarfile.TarInfo(prefix + name)
            info.size = len(data)
            info.mode = 0o644
            tar.addfile(info, io.BytesIO(data))
    return path


def read_tar(path: Path) -> tuple[list[str], dict[str, bytes]]:
    """The names of the members of the archive, in their order, and the bytes of each file."""
    names: list[str] = []
    files: dict[str, bytes] = {}
    with tarfile.open(path) as tar:
        for member in tar:
            names.append(member.name)
            if member.isfile():
                source = tar.extractfile(member)
                assert source is not None
                files[member.name] = source.read()
    return names, files


class Ran:
    def __init__(self, result: subprocess.CompletedProcess[str]) -> None:
        self.status = result.returncode
        self.stdout = result.stdout
        self.stderr = result.stderr


class MergeImagesTest(unittest.TestCase):
    def setUp(self) -> None:
        self.folder = Path(tempfile.mkdtemp(prefix="merge-images-"))
        self.addCleanup(shutil.rmtree, self.folder)
        self.out = self.folder / "observatory-images-0.1.0-x86_64.tar"

    def run_script(self, *arguments: str | Path, python: str = sys.executable) -> Ran:
        # The script runs from a folder of its own, so that nothing of the repository's folder
        # can stand in for a module of the standard library.
        result = subprocess.run(
            [python, "-I", str(SCRIPT), *map(str, arguments)], capture_output=True, text=True, cwd=self.folder, check=False
        )
        return Ran(result)

    def archive(self, name: str, files: dict[str, bytes], prefix: str = "") -> Path:
        return write_tar(self.folder / name, files, prefix)

    def assert_joined(self, ran: Ran) -> tuple[list[str], dict[str, bytes]]:
        self.assertEqual(ran.status, 0, ran.stderr)
        self.assertEqual(ran.stderr, "")
        self.assertEqual(ran.stdout, "")
        return read_tar(self.out)

    def assert_refused(self, ran: Ran, *words: str) -> None:
        self.assertEqual(ran.status, 1, ran.stdout + ran.stderr)
        self.assertTrue(ran.stderr.startswith("The images were not joined: "), ran.stderr)
        # One sentence on one line, and no traceback.
        self.assertEqual(ran.stderr.count("\n"), 1, ran.stderr)
        self.assertTrue(ran.stderr.rstrip().endswith("."), ran.stderr)
        self.assertNotIn("Traceback", ran.stderr)
        for word in words:
            self.assertIn(word, ran.stderr)
        # A refused join leaves nothing behind: no images file, and no part of one.
        self.assertFalse(self.out.exists(), "a refused join wrote the images file")
        self.assertEqual([path.name for path in self.folder.glob(".merge-images-*")], [])

    # What the join holds.

    def test_every_image_and_tag_of_both_archives_is_in_the_result(self) -> None:
        server = self.archive("server.tar", files_of([SERVER]))
        pinned = self.archive("pinned.tar", files_of([FRONT, DATABASE]))
        names, files = self.assert_joined(self.run_script(self.out, server, pinned))
        # Every blob of both archives, each once and with its bytes.
        for image in (SERVER, FRONT, DATABASE):
            for name, data in image.blobs().items():
                self.assertEqual(files.get(name), data, name)
        self.assertEqual(len(names), len(set(names)), "a member is in the join twice")
        self.assertEqual(
            sorted(files),
            sorted([*SERVER.blobs(), *FRONT.blobs(), *DATABASE.blobs(), "index.json", "manifest.json", "repositories", "oci-layout"]),
        )
        # Every image, in each of the three places that name it.
        index = json.loads(files["index.json"])
        self.assertEqual(index["manifests"], [SERVER.index_entry(), FRONT.index_entry(), DATABASE.index_entry()])
        self.assertEqual(index["schemaVersion"], 2)
        self.assertEqual(
            json.loads(files["manifest.json"]),
            [SERVER.manifest_entry(), FRONT.manifest_entry(), DATABASE.manifest_entry()],
        )
        self.assertEqual(
            json.loads(files["repositories"]),
            {
                "observatory-server": {"0.1.0": digest(SERVER.config)},
                "observatory-front": {"2.10.2": digest(FRONT.config)},
                "observatory-database": {"19.1": digest(DATABASE.config)},
            },
        )
        self.assertEqual(json.loads(files["oci-layout"]), {"imageLayoutVersion": "1.0.0"})

    def test_a_blob_that_both_archives_hold_is_written_once(self) -> None:
        # Two images with the same layer, as two images from one base have.
        twin = Image("observatory-front:2.10.2", SERVER.layer)
        server = self.archive("server.tar", files_of([SERVER]))
        pinned = self.archive("pinned.tar", files_of([twin]))
        names, files = self.assert_joined(self.run_script(self.out, server, pinned))
        self.assertEqual(names.count(BLOBS + digest(SERVER.layer)), 1)
        self.assertEqual(files[BLOBS + digest(SERVER.layer)], SERVER.layer)
        self.assertEqual(len(json.loads(files["manifest.json"])), 2)

    def test_names_that_start_with_dot_slash_are_read_like_the_others(self) -> None:
        server = self.archive("server.tar", files_of([SERVER]), prefix="./")
        pinned = self.archive("pinned.tar", files_of([FRONT]))
        names, files = self.assert_joined(self.run_script(self.out, server, pinned))
        self.assertFalse([name for name in names if name.startswith("./")], names)
        self.assertEqual([entry["RepoTags"] for entry in json.loads(files["manifest.json"])], [[SERVER.tag], [FRONT.tag]])

    def test_an_archive_with_only_index_json_or_only_manifest_json_is_joined(self) -> None:
        server = self.archive("server.tar", files_of([SERVER], manifest=False, repositories={}))
        pinned = self.archive("pinned.tar", files_of([FRONT], index=False, repositories={}))
        _, files = self.assert_joined(self.run_script(self.out, server, pinned))
        self.assertEqual(json.loads(files["index.json"])["manifests"], [SERVER.index_entry()])
        self.assertEqual(json.loads(files["manifest.json"]), [FRONT.manifest_entry()])
        self.assertNotIn("repositories", files)

    def test_the_join_has_the_mode_of_a_new_file(self) -> None:
        server = self.archive("server.tar", files_of([SERVER]))
        self.assert_joined(self.run_script(self.out, server))
        mask = os.umask(0)
        os.umask(mask)
        self.assertEqual(self.out.stat().st_mode & 0o777, 0o666 & ~mask)

    # A clash.

    def test_a_tag_that_both_archives_give_is_refused_in_each_place_that_gives_tags(self) -> None:
        other = Image(SERVER.tag, b"another server " * 100)
        places = {
            "manifest.json": dict(index=False, repositories={}),
            "index.json": dict(manifest=False, repositories={}),
            "repositories": dict(index=False, repositories={"observatory-server": {"0.1.0": "x"}}),
            "every place": {},
        }
        for place, options in places.items():
            with self.subTest(place=place):
                first = Image(SERVER.tag, SERVER.layer)
                second = other
                if place == "repositories":
                    # The two images carry other tags in manifest.json; only repositories clash.
                    first = Image("observatory-server:first", SERVER.layer)
                    second = Image("observatory-server:second", other.layer)
                server = self.archive("server.tar", files_of([first], **options))
                pinned = self.archive("pinned.tar", files_of([second], **options))
                ran = self.run_script(self.out, server, pinned)
                self.assert_refused(ran, str(server), str(pinned), "observatory-server:0.1.0", "both give the tag")

    def test_two_archives_with_different_files_of_one_name_are_refused(self) -> None:
        # The layout of an older docker save names layers by folder, not by their digest.
        server = self.archive("server.tar", {**files_of([SERVER]), "4f1e/layer.tar": b"one layer"})
        pinned = self.archive("pinned.tar", {**files_of([FRONT]), "4f1e/layer.tar": b"another layer"})
        self.assert_refused(self.run_script(self.out, server, pinned), "hold different files named 4f1e/layer.tar")

    def test_two_archives_with_the_same_file_of_one_name_are_joined_with_it_once(self) -> None:
        server = self.archive("server.tar", {**files_of([SERVER]), "4f1e/layer.tar": b"one layer"})
        pinned = self.archive("pinned.tar", {**files_of([FRONT]), "4f1e/layer.tar": b"one layer"})
        names, files = self.assert_joined(self.run_script(self.out, server, pinned))
        self.assertEqual(names.count("4f1e/layer.tar"), 1)
        self.assertEqual(files["4f1e/layer.tar"], b"one layer")

    # A broken archive.

    def test_a_broken_archive_is_refused_with_one_sentence(self) -> None:
        layer = BLOBS + digest(FRONT.layer)
        manifest_blob = BLOBS + digest(FRONT.manifest)
        whole = files_of([FRONT])

        def without(*names: str) -> dict[str, bytes]:
            return {name: data for name, data in whole.items() if name not in names}

        cases: dict[str, tuple[object, str]] = {
            "a missing archive": (None, "does not exist"),
            "a file that is not a tar archive": (b"\x89PNG not an archive at all" * 40, "is not a tar archive"),
            "an empty file": (b"", "is not a tar archive"),
            "an archive cut short in a blob": ("cut", "is cut short or damaged"),
            "no index.json and no manifest.json": (without("index.json", "manifest.json", "repositories"), "holds neither index.json nor manifest.json"),
            "manifest.json that is not JSON": ({**whole, "manifest.json": b"[{"}, "its manifest.json is not JSON"),
            "index.json of another shape": ({**whole, "index.json": b'{"manifests": {}}'}, "its index.json has no list of manifests"),
            "manifest.json of another shape": ({**whole, "manifest.json": b'[{"Config": 1}]'}, "its manifest.json is not a list of images"),
            "repositories of another shape": ({**whole, "repositories": b'["observatory-front"]'}, "its repositories is not a table"),
            "a layer that manifest.json names and the archive lacks": (without(layer), f"it names {layer}, which it does not hold"),
            "a manifest that index.json names and the archive lacks": (without(manifest_blob), f"it names {manifest_blob}, which it does not hold"),
            "a blob whose bytes do not give its digest": ({**whole, layer: b"other bytes"}, f"the bytes of {layer} do not give the digest"),
            "a name that leads out of the archive": ({**whole, "../outside": b"x"}, "whose name leads out of the archive"),
        }
        server = self.archive("server.tar", files_of([SERVER]))
        for case, (content, words) in cases.items():
            with self.subTest(case):
                broken = self.folder / "pinned.tar"
                broken.unlink(missing_ok=True)
                if isinstance(content, bytes):
                    broken.write_bytes(content)
                elif isinstance(content, dict):
                    write_tar(broken, content)
                elif content == "cut":
                    write_tar(broken, whole)
                    with tarfile.open(broken) as tar:
                        offset = tar.getmember(layer).offset_data
                    with open(broken, "r+b") as file:
                        file.truncate(offset + 100)
                # The broken archive comes second, after the first is copied into the join.
                self.assert_refused(self.run_script(self.out, server, broken), str(broken), words)

    def test_a_refused_join_keeps_an_earlier_images_file(self) -> None:
        self.out.write_bytes(b"the images file of an earlier build")
        server = self.archive("server.tar", files_of([SERVER]))
        ran = self.run_script(self.out, server, self.folder / "nowhere.tar")
        self.assertEqual(ran.status, 1)
        self.assertEqual(self.out.read_bytes(), b"the images file of an earlier build")
        self.assertEqual([path.name for path in self.folder.glob(".merge-images-*")], [])

    # The command line.

    def test_an_images_file_that_cannot_be_written_is_one_sentence(self) -> None:
        server = self.archive("server.tar", files_of([SERVER]))
        ran = self.run_script(self.folder / "no-such-folder" / "images.tar", server)
        self.assertEqual(ran.status, 1)
        self.assertIn("cannot be written", ran.stderr)
        self.assertNotIn("Traceback", ran.stderr)

    def test_without_an_archive_to_join_the_script_prints_its_usage_and_exits_1(self) -> None:
        for arguments in ((), (self.out,)):
            with self.subTest(arguments=arguments):
                ran = self.run_script(*arguments)
                self.assertEqual(ran.status, 1)
                self.assertTrue(ran.stderr.startswith("usage: python3 -I deploy/merge_images.py"), ran.stderr)

    @unittest.skipUnless(
        os.path.exists(OLD_PYTHON)
        and subprocess.run([OLD_PYTHON, "-c", "import sys; sys.exit(sys.version_info >= (3, 11))"], check=False).returncode == 0,
        f"{OLD_PYTHON} is not older than Python 3.11 here",
    )
    def test_the_script_runs_on_an_older_python_as_deploy_build_sh_allows(self) -> None:
        # deploy/build.sh asks for Python 3 only, and macOS's own is 3.9.
        server = self.archive("server.tar", files_of([SERVER]))
        pinned = self.archive("pinned.tar", files_of([FRONT]))
        _, files = self.assert_joined(self.run_script(self.out, server, pinned, python=OLD_PYTHON))
        self.assertEqual(len(json.loads(files["manifest.json"])), 2)
        ran = self.run_script(self.out, server, server, python=OLD_PYTHON)
        self.assertEqual(ran.status, 1)
        self.assertIn("both give the tag", ran.stderr)


if __name__ == "__main__":
    unittest.main()
