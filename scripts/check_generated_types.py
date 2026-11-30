#!/usr/bin/env -S python3 -I
"""Check that the app's TypeScript types are the ones the Rust types of the API give.

The gate (scripts/lint.sh) runs this file. The server answers in JSON, and the app reads that
JSON through TypeScript types made from the Rust types, with `ts-rs` (accepted choice 10 of
wiki/decisions/install-and-claim-technical-choices.md). The made files are kept in the
repository, in app/api/generated/, because the `nsh` command that builds the app knows nothing
of Rust. This check fails when those files are not the ones the Rust types give now.

It does three things, in this order:

1. It makes a new, empty folder of its own, in the system's folder for temporary files.
2. It runs the tests that write the types into that folder, which `TS_RS_EXPORT_DIR` names:
   `cargo test --locked --workspace --all-features --lib -- export_bindings_`. A type takes part
   with one attribute; `typescript` in crates/observatory-server/src/lib.rs says which.
3. It compares that folder with app/api/generated/, file by file and byte by byte, and removes it.

Each run has its own folder, so two runs at the same time do not disturb each other, and a file
left from an earlier run never counts. A plain `cargo test`, without `TS_RS_EXPORT_DIR`, writes
the types into `typescript/` of the build's target folder and changes no file that git keeps.

    python3 -I scripts/check_generated_types.py            check
    python3 -I scripts/check_generated_types.py --write    copy the new types into the app

Run it with `-I`, as the gate does. Without `-I`, Python looks for modules in this folder and in
`PYTHONPATH` first, so a file named `subprocess.py` there would run in place of the standard
library.

It exits 0 when the types are current and 1 on any failure. It needs Python 3.11 or newer and
cargo, and it uses the standard library only.
"""

from __future__ import annotations

import sys

# This check comes before the other imports, and the whole file keeps to syntax that Python 3.9
# can read, so that an old Python prints this sentence and not a syntax error. The Python that
# ships with macOS is 3.9.
if sys.version_info < (3, 11):
    sys.stderr.write(
        "scripts/check_generated_types.py needs Python 3.11 or newer and this is Python %d.%d, "
        "so install a newer Python (on macOS: brew install python) and run it again.\n"
        % sys.version_info[:2]
    )
    sys.exit(1)

import argparse
import difflib
import os
import shlex
import shutil
import subprocess
import tempfile
from pathlib import Path

SCRIPT = Path(__file__).resolve()
REPO_ROOT = SCRIPT.parent.parent

# Where the app keeps the types, relative to the folder that holds the workspace's Cargo.toml.
KEPT = Path("app") / "api" / "generated"

# The variable that tells the tests where to write the types. `ts-rs` and our own test read it.
EXPORT_DIR = "TS_RS_EXPORT_DIR"

# The tests that write the types. `ts-rs` names each test it makes `export_bindings_<type>`, and a
# test of our own that writes a file there takes a name of the same form.
TEST_FILTER = "export_bindings_"
GENERATOR = [
    "cargo", "test", "--locked", "--workspace", "--all-features", "--lib", "--", TEST_FILTER,
]

# `ts-rs` reads these from the environment when its tests run. Each one changes the files it
# writes, so the check takes them out and sets only TS_RS_EXPORT_DIR: the same Rust types must
# always give the same files.
TS_RS_PREFIX = "TS_RS_"


class Failure(Exception):
    """A failure the check expects. It is printed without a traceback."""


def fail(headline: str, *lines: str) -> Failure:
    return Failure("\n".join(["Generated types check failed: " + headline, *lines]))


def say(text: str) -> None:
    print(text, flush=True)


class Target:
    """The folder under check: the one that holds the workspace's Cargo.toml and the app."""

    def __init__(self, manifest_dir: str | None) -> None:
        self.is_repo = manifest_dir is None
        self.dir = REPO_ROOT if manifest_dir is None else Path(manifest_dir).resolve()

    def shown(self, path: Path) -> str:
        """How a message names a path: from the repository root, or in full for another folder."""
        return path.as_posix() if self.is_repo else str(self.dir / path)

    def command(self, write: bool = False) -> str:
        """The command that runs this script again on the same folder."""
        if self.is_repo:
            words = ["python3", "-I", "scripts/check_generated_types.py"]
        else:
            words = ["python3", "-I", str(SCRIPT), "--manifest-dir", str(self.dir)]
        if write:
            words.append("--write")
        return " ".join(shlex.quote(word) for word in words)


# Step 2: the tests that write the types.


def run_generator(target: Target, written: Path) -> None:
    """Run the tests that write the types into `written`, a new and empty folder."""
    if not (target.dir / "Cargo.toml").is_file():
        raise fail(
            f"there is no file {target.shown(Path('Cargo.toml'))}.",
            "Fix: pass the folder that holds the workspace's Cargo.toml with --manifest-dir.",
        )
    if shutil.which("cargo") is None:
        raise fail(
            "cargo is not on the PATH.",
            f"Fix: install Rust with rustup (https://rustup.rs). Then run: {target.command()}",
        )
    environment = {name: value for name, value in os.environ.items() if not name.startswith(TS_RS_PREFIX)}
    environment[EXPORT_DIR] = str(written)
    say(f"Writing the types with: {EXPORT_DIR}={written} {' '.join(GENERATOR)}")
    # Cargo's output goes straight to the terminal, so a long first build shows its progress.
    sys.stdout.flush()
    try:
        done = subprocess.run(GENERATOR, cwd=target.dir, env=environment, check=False)
    except OSError as error:
        raise fail(
            f"cargo could not be started ({error}).",
            f"Fix: install Rust again with rustup (https://rustup.rs). Then run: {target.command()}",
        ) from None
    if done.returncode != 0:
        raise fail(
            f"the tests that write the types failed (cargo stopped with exit code {done.returncode}). "
            "Cargo's message is above.",
            "The usual causes: the Rust code does not compile, a test whose name starts with "
            f"`{TEST_FILTER}` failed, or Cargo.lock is out of date (run `cargo update --workspace`).",
            f"Fix what cargo names. Then run: {target.command()}",
        )


# Step 3: the comparison.


def entries(folder: Path) -> dict[str, Path]:
    """The entries directly in the folder, by name. A missing folder has none."""
    if not folder.is_dir():
        return {}
    return {entry.name: entry for entry in sorted(folder.iterdir())}


def difference(old: bytes, new: bytes, name: str, kept: str) -> str:
    """A unified diff from the file the app keeps to the file it must be."""
    diff = difflib.unified_diff(
        old.decode("utf-8", errors="replace").splitlines(keepends=True),
        new.decode("utf-8", errors="replace").splitlines(keepends=True),
        fromfile=f"{kept}/{name} (in the app)",
        tofile=f"{kept}/{name} (as the Rust types give it)",
    )
    return "".join(
        line if line.endswith("\n") else line + "\n\\ No newline at end of file\n" for line in diff
    )


def compare(target: Target, written: Path) -> tuple[list[str], list[str], list[str]]:
    """What differs: the files to add, the entries to remove, and the diffs of the files that changed."""
    made = entries(written)
    if not made:
        raise fail(
            f"the tests wrote no file into {written}.",
            f"No test whose name starts with `{TEST_FILTER}` wrote a type. A type of the API takes "
            "part with one attribute, which `typescript` in crates/observatory-server/src/lib.rs "
            f"shows. The tests must write into the folder that {EXPORT_DIR} names.",
            f"Fix: give the types that attribute. Then run: {target.command()}",
        )
    odd = [name for name, path in made.items() if path.is_symlink() or not path.is_file()]
    if odd:
        raise fail(
            f"the tests wrote something other than a file into {written}: {', '.join(odd)}.",
            f"Fix: write each type as a file of its own. Then run: {target.command()}",
        )
    kept_folder = target.dir / KEPT
    # A link in the place of the folder is not the folder: its files are elsewhere.
    kept = {} if kept_folder.is_symlink() else entries(kept_folder)
    shown = target.shown(KEPT)
    added = [name for name in made if name not in kept]
    removed = [name for name in kept if name not in made]
    changed = []
    for name in made:
        if name in kept:
            path = kept[name]
            if path.is_symlink() or not path.is_file():
                removed.append(name)
                added.append(name)
                continue
            old, new = path.read_bytes(), made[name].read_bytes()
            if old != new:
                changed.append(difference(old, new, name, shown).rstrip("\n"))
    return sorted(added), sorted(removed), changed


def write_kept(target: Target, written: Path, added: list[str], removed: list[str], changed: int) -> None:
    """Make app/api/generated/ hold exactly the files the tests wrote."""
    kept_folder = target.dir / KEPT
    shown = target.shown(KEPT)
    try:
        if kept_folder.is_symlink() or (kept_folder.exists() and not kept_folder.is_dir()):
            kept_folder.unlink()
        kept_folder.mkdir(parents=True, exist_ok=True)
        for name in removed:
            path = kept_folder / name
            if path.is_dir() and not path.is_symlink():
                shutil.rmtree(path)
            else:
                path.unlink()
        for name, path in entries(written).items():
            (kept_folder / name).write_bytes(path.read_bytes())
    except OSError as error:
        raise fail(
            f"{shown} cannot be written ({error}).",
            f"Fix: make {shown} a folder that can be written. Then run: {target.command(write=True)}",
        ) from None
    for name in added:
        say(f"Added {shown}/{name}")
    for name in removed:
        if name not in added:
            say(f"Removed {shown}/{name}, which no Rust type gives any more")
    if changed:
        say(f"Rewrote {changed} file{'s' if changed > 1 else ''} in {shown}")


class Parser(argparse.ArgumentParser):
    """An argument parser that exits 1 on a usage error, so the script has two exit codes."""

    def error(self, message: str) -> None:
        self.print_usage(sys.stderr)
        sys.stderr.write(f"{self.prog}: {message}\n")
        sys.exit(1)


def main() -> int:
    parser = Parser(
        description="Check that app/api/generated/ holds the TypeScript types the Rust types give.",
        allow_abbrev=False,
    )
    parser.add_argument(
        "--manifest-dir",
        metavar="DIR",
        help="the folder that holds the workspace's Cargo.toml and app/ (default: the repository root)",
    )
    parser.add_argument(
        "--write",
        action="store_true",
        help="copy the types the Rust types give into app/api/generated/ instead of checking it",
    )
    args = parser.parse_args()

    target = Target(args.manifest_dir)
    if not target.dir.is_dir():
        raise fail(
            f"{target.dir} is not a folder.",
            "Fix: pass the folder that holds the workspace's Cargo.toml with --manifest-dir.",
        )
    try:
        written = Path(tempfile.mkdtemp(prefix="observatory-types-"))
    except OSError as error:
        raise fail(
            f"no folder for temporary files can be made ({error}).",
            "Fix: free some disk space, or set TMPDIR to a folder that can be written. "
            f"Then run: {target.command()}",
        ) from None
    try:
        return check(target, written, args.write)
    finally:
        shutil.rmtree(written, ignore_errors=True)


def check(target: Target, written: Path, write: bool) -> int:
    """Steps 2 and 3: write the types into `written`, and compare them with the app's."""
    run_generator(target, written)
    added, removed, changed = compare(target, written)
    count = len(entries(written))
    files = f"{count} file{'s' if count > 1 else ''}"
    shown = target.shown(KEPT)

    if not (added or removed or changed):
        if write:
            say(f"{shown} is already up to date. Nothing was written.")
        say(f"The generated types are current: {shown} holds the {files} the Rust types give.")
        return 0
    if write:
        write_kept(target, written, added, removed, len(changed))
        say(f"The generated types are current: {shown} holds the {files} the Rust types give.")
        return 0

    lines = [f"It must hold exactly the {files} that the Rust types give, as they are now."]
    lines += [f"  - missing: {shown}/{name}" for name in added if name not in removed]
    lines += [f"  - not made by the tests: {shown}/{name}" for name in removed if name not in added]
    lines += [f"  - not a plain file: {shown}/{name}" for name in removed if name in added]
    if changed:
        lines.append(f"  - {len(changed)} file{'s' if len(changed) > 1 else ''} differ. This is the difference:")
        lines += changed
    lines.append(f"Fix: do not edit these files by hand. Run: {target.command(write=True)}")
    kept_folder = target.dir / KEPT
    missing = kept_folder.is_symlink() or not kept_folder.is_dir()
    raise fail(f"{shown} is {'missing' if missing else 'out of date'}.", *lines)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Failure as failure:
        sys.stdout.flush()
        sys.stderr.write(f"{failure}\n")
        sys.exit(1)
