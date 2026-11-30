"""Joins image archives into one file that `docker load` reads (deploy/build.sh).

    python3 -I deploy/merge_images.py OUT.tar IN.tar [IN.tar ...]

deploy/build.sh needs it for another processor type than the local Docker's: the server image
for that type is written to an archive and never loaded here, and deploy/fetch_image.py writes
each pinned image of that type to an archive without the local Docker, so that no name in the
local Docker moves. This joins the three archives into the images file.

Each archive is in the layout that `docker save` and BuildKit's docker exporter write: blobs
under `blobs/sha256/`, `index.json` and `oci-layout` (OCI), and `manifest.json` and maybe
`repositories` (Docker's own). The result holds every blob once, the manifests of `index.json`
and the entries of `manifest.json` of all the archives, and the union of `repositories`.

It refuses to join, with one sentence and exit status 1, and leaves no OUT.tar behind:

- an archive that it cannot read: missing, not a tar archive, cut short, without `index.json`
  and `manifest.json`, with JSON that does not parse or has another shape, or with a file whose
  name leads out of the archive;
- an archive whose `index.json` or `manifest.json` names a file that the archive does not hold;
- a blob whose bytes do not give the digest in its name;
- two archives that hold different files of the same name;
- a tag that two archives give: `docker load` would load both images and leave the tag on one.

Run it with `-I`, as deploy/build.sh does. It needs Python 3.9 or newer, and the standard library
only.
"""

from __future__ import annotations

import hashlib
import io
import json
import os
import sys
import tarfile
import tempfile

# The files that describe an archive, which are joined and not copied.
JOINED = ("index.json", "manifest.json", "repositories", "oci-layout")

# The prefix of a blob's name; the rest of the name is the SHA-256 of its bytes.
BLOBS = "blobs/sha256/"

# The annotation of a manifest in `index.json` that names the image with its tag.
IMAGE_NAME = "io.containerd.image.name"


class Refused(Exception):
    """The join is refused. The message is one sentence."""


def said(error: BaseException) -> str:
    """What an error says, on one line: the refusal is one sentence."""
    return " ".join(str(error).split())


class Hashed(io.RawIOBase):
    """The bytes of one file of an archive, hashed as tarfile copies them."""

    def __init__(self, source: io.BufferedReader, archive: str) -> None:
        super().__init__()
        self.source = source
        self.archive = archive
        self.digest = hashlib.sha256()

    def read(self, size: int = -1) -> bytes:
        try:
            data = self.source.read(size)
        except (OSError, EOFError, tarfile.TarError) as error:
            raise Refused(f"{self.archive} is cut short or damaged ({said(error)}); write it again with docker save.") from None
        self.digest.update(data)
        return data


def add(out: tarfile.TarFile, name: str, data: bytes) -> None:
    info = tarfile.TarInfo(name)
    info.size = len(data)
    info.mode = 0o644
    out.addfile(info, io.BytesIO(data))


def broken(archive: str, fault: str) -> Refused:
    return Refused(f"{archive} is not an image archive as docker save writes it: {fault}; write it again with docker save.")


def json_of(archive: str, tar: tarfile.TarFile, member: tarfile.TarInfo, name: str) -> object:
    source = tar.extractfile(member)
    if source is None:
        raise broken(archive, f"its {name} is not a file")
    try:
        return json.loads(Hashed(source, archive).read())
    except (ValueError, UnicodeDecodeError) as error:
        raise broken(archive, f"its {name} is not JSON ({said(error)})") from None


class Archive:
    """What one archive gives the join: its JSON, and the names of its files."""

    def __init__(self, path: str) -> None:
        self.path = path
        self.index: list[dict] | None = None
        self.manifest: list[dict] | None = None
        self.repositories: dict[str, dict[str, str]] = {}
        self.names: set[str] = set()

    def read_json(self, tar: tarfile.TarFile, member: tarfile.TarInfo, name: str) -> None:
        if name == "oci-layout":
            return
        content = json_of(self.path, tar, member, name)
        if name == "index.json":
            manifests = content.get("manifests") if isinstance(content, dict) else None
            if not isinstance(manifests, list) or not all(
                isinstance(entry, dict) and isinstance(entry.get("digest"), str) for entry in manifests
            ):
                raise broken(self.path, "its index.json has no list of manifests, each with its digest")
            self.index = manifests
        elif name == "manifest.json":
            if not isinstance(content, list) or not all(
                isinstance(entry, dict)
                and isinstance(entry.get("Config"), str)
                and isinstance(entry.get("Layers"), list)
                and all(isinstance(layer, str) for layer in entry["Layers"])
                and isinstance(entry.get("RepoTags") or [], list)
                for entry in content
            ):
                raise broken(self.path, "its manifest.json is not a list of images, each with its Config and its Layers")
            self.manifest = content
        else:
            if not isinstance(content, dict) or not all(isinstance(tags, dict) for tags in content.values()):
                raise broken(self.path, "its repositories is not a table of names, each with its tags")
            self.repositories = content

    def check(self) -> None:
        """Checks that the archive describes its images, and holds every file that it names."""
        if self.index is None and self.manifest is None:
            raise broken(self.path, "it holds neither index.json nor manifest.json")
        named = [BLOBS + entry["digest"].removeprefix("sha256:") for entry in self.index or []]
        for entry in self.manifest or []:
            named += [entry["Config"], *entry["Layers"]]
        for name in named:
            if name.removeprefix("./") not in self.names:
                raise broken(self.path, f"it names {name}, which it does not hold")

    def tags(self) -> set[str]:
        """Every tag that the archive gives, in each of the three places that can give one."""
        tags = {f"{tag} (manifest.json)" for entry in self.manifest or [] for tag in entry.get("RepoTags") or []}
        tags |= {
            f"{entry['annotations'][IMAGE_NAME]} (index.json)"
            for entry in self.index or []
            if isinstance(entry.get("annotations"), dict) and IMAGE_NAME in entry["annotations"]
        }
        tags |= {f"{name}:{tag} (repositories)" for name, of_name in self.repositories.items() for tag in of_name}
        return tags


def join(out: tarfile.TarFile, inputs: list[str]) -> None:
    index_manifests: list[dict] = []
    manifest: list[dict] = []
    repositories: dict[str, dict[str, str]] = {}
    # Each file written so far, with the SHA-256 of its bytes and the archive it came from.
    written: dict[str, tuple[str, str]] = {}
    tagged: dict[str, str] = {}
    for path in inputs:
        archive = Archive(path)
        try:
            tar = tarfile.open(path)
        except FileNotFoundError:
            raise Refused(f"{path} does not exist; check the path, or build again.") from None
        except tarfile.ReadError:
            raise Refused(f"{path} is not a tar archive; write it again with docker save.") from None
        except (OSError, EOFError, tarfile.TarError) as error:
            raise Refused(f"{path} cannot be read ({said(error)}); check it, or write it again with docker save.") from None
        with tar:
            # Only the reads of the archive are turned into a refusal here: the bytes of a file
            # are read through Hashed, which does it itself. A fault of writing the join stays an
            # OSError, which main reports as such.
            members = iter(tar)
            while True:
                try:
                    member = next(members)
                except StopIteration:
                    break
                except (OSError, EOFError, tarfile.TarError) as error:
                    raise Refused(f"{path} is cut short or damaged ({said(error)}); write it again with docker save.") from None
                name = member.name.removeprefix("./")
                if name.startswith("/") or ".." in name.split("/"):
                    raise broken(path, f"it holds {member.name}, whose name leads out of the archive")
                archive.names.add(name)
                if name in JOINED:
                    archive.read_json(tar, member, name)
                    continue
                copy(out, tar, member, name, path, written)
        archive.check()
        for tag in sorted(archive.tags()):
            if tag in tagged:
                raise Refused(
                    f"{tagged[tag]} and {path} both give the tag {tag}, and docker load would leave it on one "
                    "image only; join archives whose tags differ."
                )
            tagged[tag] = path
        index_manifests.extend(archive.index or [])
        manifest.extend(archive.manifest or [])
        for name, tags in archive.repositories.items():
            repositories.setdefault(name, {}).update(tags)
    add(out, "oci-layout", json.dumps({"imageLayoutVersion": "1.0.0"}).encode())
    index = {"schemaVersion": 2, "mediaType": "application/vnd.oci.image.index.v1+json", "manifests": index_manifests}
    add(out, "index.json", json.dumps(index).encode())
    add(out, "manifest.json", json.dumps(manifest).encode())
    if repositories:
        add(out, "repositories", json.dumps(repositories).encode())


def copy(
    out: tarfile.TarFile,
    tar: tarfile.TarFile,
    member: tarfile.TarInfo,
    name: str,
    path: str,
    written: dict[str, tuple[str, str]],
) -> None:
    """Copies one file of an archive into the join, once, after its checks."""
    if not member.isfile():
        if name not in written:
            written[name] = ("", path)
            member.name = name
            out.addfile(member)
        return
    source = tar.extractfile(member)
    if source is None:
        raise broken(path, f"its {name} cannot be read")
    hashed = Hashed(source, path)
    if name in written:
        # A second copy: read it only to compare it with the first.
        while hashed.read(1 << 20):
            pass
    else:
        member.name = name
        out.addfile(member, hashed)
    digest = hashed.digest.hexdigest()
    if name.startswith(BLOBS) and digest != name.removeprefix(BLOBS):
        raise broken(path, f"the bytes of {name} do not give the digest in its name")
    first = written.setdefault(name, (digest, path))
    if first[0] != digest:
        raise Refused(f"{first[1]} and {path} hold different files named {name}; build the images again.")


def main(output: str, inputs: list[str]) -> int:
    folder = os.path.dirname(os.path.abspath(output))
    try:
        handle, partial = tempfile.mkstemp(prefix=".merge-images-", suffix=".tar", dir=folder)
    except OSError as error:
        sys.stderr.write(f"The images were not joined: {output} cannot be written ({said(error)}); check the folder.\n")
        return 1
    try:
        with os.fdopen(handle, "wb") as file, tarfile.open(fileobj=file, mode="w") as out:
            join(out, inputs)
        # mkstemp makes the file readable by its owner only; the join gets the mode of a new file.
        mask = os.umask(0)
        os.umask(mask)
        os.chmod(partial, 0o666 & ~mask)
        os.replace(partial, output)
    except Refused as refusal:
        os.unlink(partial)
        sys.stderr.write(f"The images were not joined: {refusal}\n")
        return 1
    except OSError as error:
        os.unlink(partial)
        sys.stderr.write(f"The images were not joined: {output} cannot be written ({said(error)}); check the free space.\n")
        return 1
    return 0


if __name__ == "__main__":
    if len(sys.argv) < 3:
        sys.stderr.write("usage: python3 -I deploy/merge_images.py OUT.tar IN.tar [IN.tar ...]\n")
        sys.exit(1)
    sys.exit(main(sys.argv[1], sys.argv[2:]))
