#!/usr/bin/env -S python3 -I
"""Check that THIRD-PARTY-LICENCES.txt covers everything that ships.

The build (deploy/Dockerfile, stage licence-texts) writes THIRD-PARTY-LICENCES.txt and runs this
file on it, so that no image and no host tool leaves the build with a file that misses a part.
The file must hold:

1. A licence, with a "Used by" line, for every third-party crate that cargo compiles into
   observatory-server or observatory, for Linux on x86-64 and on arm64. The crates of the
   workspace itself are Observatory's own and are left out.
2. The sections "Rust standard library", "musl", "Fonts" and "NSH", each with text that only the
   licences of that part hold (REQUIRED): never the words of the file's own headings, which name
   the licences too.
3. With --whole FILE, which may be given more than once: the whole text of FILE, as the build
   copied it in. The build names every licence file it copies.

    python3 -I scripts/check_licence_texts.py --texts FILE [--crates LIST] [--whole FILE ...]

LIST is what `cargo tree --edges normal --target <target> --package <program> --prefix none
--format '{p}'` prints, for each program and each target, in one file; the build writes it beside
the texts. Without --crates the script runs those cargo tree commands itself, in this
repository, so that a file copied out of a built image can be checked on any machine with cargo.

Run it with `-I`, as the build does. Without `-I`, Python looks for modules in this folder and in
`PYTHONPATH` first, so a file named `re.py` there would run in place of the standard library.

It exits 0 when the file passes and 1 on any failure, with one sentence for each fault. It needs
Python 3.11 or newer and uses the standard library only.
"""

from __future__ import annotations

import sys

# This check comes before the other imports, and the whole file keeps to syntax that Python 3.9
# can read, so that an old Python prints this sentence and not a syntax error.
if sys.version_info < (3, 11):
    sys.stderr.write(
        "scripts/check_licence_texts.py needs Python 3.11 or newer and this is Python %d.%d, "
        "so install a newer Python (on macOS: brew install python) and run it again.\n"
        % sys.version_info[:2]
    )
    sys.exit(1)

import argparse
import re
import subprocess
from pathlib import Path
from typing import NamedTuple

SCRIPT = Path(__file__).resolve()
REPO_ROOT = SCRIPT.parent.parent

# The programs that ship, by their package, and the targets they are built for
# (deploy/Dockerfile, stage programs).
PACKAGES = ("observatory-server", "observatory-cli")
TARGETS = ("x86_64-unknown-linux-musl", "aarch64-unknown-linux-musl")

# The sections of the file. Each starts with a line `== <name> ==`.
CRATES_SECTION = "Rust crates"

# What each of the other sections must hold, with how many times, letter for letter: words that
# only the licence texts hold. The headings that the build writes name the licences in other
# words ("SIL Open Font License 1.1", "Apache License 2.0"), so a section that lost its texts and
# kept its headings fails.
REQUIRED = {
    # The first line of Rust's COPYRIGHT-library.html, as text.
    "Rust standard library": (("Copyright notices for The Rust Standard Library", 1),),
    # The first line of musl's COPYRIGHT.
    "musl": (("musl as a whole is licensed under the following standard MIT license", 1),),
    # Once in each of the two texts of the SIL Open Font License.
    "Fonts": (("PERMISSION & CONDITIONS", 2),),
    # The Apache License, and NSH's list of what its browser runtime holds.
    "NSH": (("TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION", 1), ("base64-js", 1)),
}

SECTION = re.compile(r"^== (.+) ==$")
USED_BY = "Used by:"
# One crate under "Used by:": two spaces, the name, one space, the version.
USED_BY_CRATE = re.compile(r"^  (\S+) (\S+)$")
# One line of cargo tree: the name, a space, `v` and the version, then what cargo adds.
TREE_LINE = re.compile(r"^(\S+) v(\S+)(?: (.*))?$")


class Failure(Exception):
    """The check failed. The message holds one sentence for each fault."""


class Crate(NamedTuple):
    name: str
    version: str

    def __str__(self) -> str:
        return f"{self.name} {self.version}"


def compiled_crates(tree: str, source: str) -> set[Crate]:
    """The third-party crates in the output of cargo tree.

    cargo marks a crate that it printed before with `(*)` and a procedural macro with
    `(proc-macro)`; both are still crates. A crate of the workspace carries its folder in
    parentheses, such as `(/build/crates/observatory-server)`, and is left out.
    """
    crates: set[Crate] = set()
    faults = []
    for number, line in enumerate(tree.splitlines(), start=1):
        line = line.strip()
        if not line:
            continue
        found = TREE_LINE.match(line)
        if not found:
            faults.append(
                f"Line {number} of {source} is not a crate as cargo tree prints it "
                f"(\"name vVERSION\"): {line!r}; write the list again with cargo tree "
                "--prefix none --format '{p}'."
            )
            continue
        name, version, rest = found.groups()
        marks = (rest or "").replace("(*)", "").replace("(proc-macro)", "").strip()
        if marks.startswith("(") and marks.endswith(")"):
            continue  # a crate of the workspace: Observatory's own
        if marks:
            faults.append(
                f"Line {number} of {source} ends with {marks!r}, which cargo tree does not "
                "print; write the list again with cargo tree --prefix none --format '{p}'."
            )
            continue
        crates.add(Crate(name, version))
    if faults:
        raise Failure("\n".join(faults))
    if not crates:
        raise Failure(
            f"{source} names no third-party crate, so it cannot be the list of what the programs "
            "compile; write it again with cargo tree, as deploy/Dockerfile does."
        )
    return crates


def sections(texts: str) -> dict[str, list[str]]:
    """The lines of each section of the file, by the section's name."""
    found: dict[str, list[str]] = {}
    current: list[str] | None = None
    for line in texts.splitlines():
        heading = SECTION.match(line)
        if heading:
            current = found.setdefault(heading.group(1), [])
            continue
        if current is not None:
            current.append(line)
    return found


def licensed_crates(lines: list[str]) -> set[Crate]:
    """The crates named under each "Used by:" line, one on each line until the first other line."""
    crates: set[Crate] = set()
    listing = False
    for line in lines:
        if line.strip() == USED_BY:
            listing = True
            continue
        if listing:
            found = USED_BY_CRATE.match(line)
            if found:
                crates.add(Crate(*found.groups()))
            else:
                listing = False
    return crates


def check(texts: str, compiled: set[Crate], texts_name: str, whole: list[tuple[str, str]] | None = None) -> int:
    """Checks the text of the file against the compiled crates. Returns how many crates it covers."""
    found = sections(texts)
    faults = []
    crates_lines = found.get(CRATES_SECTION)
    if crates_lines is None:
        faults.append(
            f"{texts_name} has no section \"== {CRATES_SECTION} ==\", so it gives no crate its "
            "licence; write it again with deploy/build.sh."
        )
        crates_lines = []
    licensed = licensed_crates(crates_lines)
    for crate in sorted(compiled - licensed):
        faults.append(
            f"{texts_name} names no licence for the crate {crate}, which is compiled into a "
            "program that ships; find out why cargo-about left it out (deploy/about.toml), then "
            "write the file again with deploy/build.sh."
        )
    for section, phrases in REQUIRED.items():
        lines = found.get(section)
        if lines is None:
            faults.append(
                f"{texts_name} has no section \"== {section} ==\", whose licences ship in the "
                "programs or the web app; write the file again with deploy/build.sh."
            )
            continue
        text = "\n".join(lines)
        for phrase, needed in phrases:
            times = text.count(phrase)
            if times < needed:
                faults.append(
                    f"The section \"== {section} ==\" of {texts_name} holds \"{phrase}\" {times} "
                    f"time(s) and needs it {needed}, so a licence text is missing; write the file "
                    "again with deploy/build.sh, and check its stage licence-texts in deploy/Dockerfile."
                )
    for name, content in whole or []:
        if content.strip() not in texts:
            faults.append(
                f"{texts_name} does not hold the whole of {name}, which the build copies into it; "
                "write the file again with deploy/build.sh, and check its stage licence-texts in "
                "deploy/Dockerfile."
            )
    if faults:
        raise Failure("\n".join(faults))
    return len(compiled)


def read(path: Path, what: str) -> str:
    try:
        return path.read_text(encoding="utf-8")
    except FileNotFoundError:
        raise Failure(f"{what} {path} does not exist; check the path, or build again.") from None
    except (OSError, UnicodeDecodeError) as error:
        raise Failure(f"{what} {path} cannot be read ({error}); check the path, or build again.") from None


def tree_of_this_repository() -> str:
    """What cargo tree prints for each program and each target, in this repository."""
    printed = []
    for package in PACKAGES:
        for target in TARGETS:
            command = [
                "cargo", "tree", "--locked", "--manifest-path", str(REPO_ROOT / "Cargo.toml"),
                "--edges", "normal", "--target", target, "--package", package,
                "--prefix", "none", "--format", "{p}",
            ]
            try:
                # cargo runs in the repository, whatever folder the caller is in. rustup then
                # takes the toolchain that rust-toolchain.toml pins, and not the caller's default,
                # which a machine may not even have.
                result = subprocess.run(command, cwd=REPO_ROOT, capture_output=True, text=True, check=False)
            except FileNotFoundError:
                raise Failure("cargo is not on the PATH; install Rust (https://rustup.rs), or give the list with --crates.") from None
            if result.returncode != 0:
                words = result.stderr.strip().splitlines()
                raise Failure(
                    f"cargo tree failed for {package} on {target} "
                    f"({words[-1] if words else 'it gave no reason'}); fix that, or give the list with --crates."
                )
            printed.append(result.stdout)
    return "".join(printed)


class Parser(argparse.ArgumentParser):
    """An argument parser that exits 1 on a usage error, so the script has two exit codes."""

    def error(self, message: str) -> None:
        self.print_usage(sys.stderr)
        sys.stderr.write(f"{self.prog}: {message}\n")
        sys.exit(1)


def main() -> int:
    parser = Parser(
        description=(
            "Check that THIRD-PARTY-LICENCES.txt covers every crate compiled into the programs, "
            "Rust's standard library, musl, the fonts and NSH."
        ),
        allow_abbrev=False,
    )
    parser.add_argument("--texts", metavar="FILE", required=True, help="the file of licence texts")
    parser.add_argument(
        "--crates",
        metavar="LIST",
        help="what cargo tree prints for the programs (default: run cargo tree in this repository)",
    )
    parser.add_argument(
        "--whole",
        metavar="FILE",
        action="append",
        default=[],
        help="a licence file whose whole text the file must hold; may be given more than once",
    )
    args = parser.parse_args()
    texts_path = Path(args.texts)
    texts = read(texts_path, "The file of licence texts")
    if args.crates:
        compiled = compiled_crates(read(Path(args.crates), "The list of crates"), args.crates)
    else:
        compiled = compiled_crates(tree_of_this_repository(), "the output of cargo tree")
    whole = [(name, read(Path(name), "The licence file")) for name in args.whole]
    covered = check(texts, compiled, texts_path.name, whole)
    print(
        f"Licence texts pass. {texts_path.name} gives a licence to each of the {covered} "
        "third-party crates compiled into the programs, holds the texts of Rust's standard "
        f"library, musl, the fonts and NSH, and {len(whole)} licence file(s) whole.",
        flush=True,
    )
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Failure as failure:
        sys.stdout.flush()
        sys.stderr.write(f"Licence texts check failed:\n{failure}\n")
        sys.exit(1)
