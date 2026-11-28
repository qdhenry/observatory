#!/usr/bin/env -S python3 -I
"""Check the licence of every dependency, and keep THIRD-PARTY-NOTICES.md true.

The gate (scripts/lint.sh) runs this file. It does four things, in this order:

1. It reads deny.toml and checks the rules that cargo-deny does not check. It
   also refuses the settings, the keys above the first table and the second
   exceptions file that would let a crate through unchecked.
2. It runs `cargo-deny check licenses`. That fails when a crate has a licence
   outside the list in deny.toml.
3. It asks `cargo metadata` where the source of each MPL-2.0 crate is.
4. It compares THIRD-PARTY-NOTICES.md with the text that steps 1 to 3 give.

Why the notices file: Q accepted MPL-2.0 on one condition, that this file names
each MPL-2.0 crate and where its source is. So MPL-2.0 is never in the general
`allow` list. Each MPL-2.0 crate needs its own exception in deny.toml, and each
crate that an exception covers becomes one row of the notices.

    python3 -I scripts/check_licences.py                   check
    python3 -I scripts/check_licences.py --write-notices   rewrite the notices file

Run it with `-I`, as the gate does. Without `-I`, Python looks for modules in
this folder and in `PYTHONPATH` first, so a file named `tomllib.py` there would
run in place of the standard library.

It exits 0 when everything passes and 1 on any failure. It needs Python 3.11 or
newer (for `tomllib`) and cargo-deny, and it uses the standard library only.
"""

from __future__ import annotations

import sys

# This check comes before the other imports, and the whole file keeps to syntax
# that Python 3.9 can read, so that an old Python prints this sentence and not
# a syntax error. The Python that ships with macOS is 3.9.
if sys.version_info < (3, 11):
    sys.stderr.write(
        "scripts/check_licences.py needs Python 3.11 or newer and this is Python %d.%d, "
        "so install a newer Python (on macOS: brew install python) and run it again.\n"
        % sys.version_info[:2]
    )
    sys.exit(1)

import argparse
import difflib
import json
import os
import re
import shlex
import shutil
import subprocess
import tomllib
from pathlib import Path
from typing import NamedTuple

SCRIPT = Path(__file__).resolve()
REPO_ROOT = SCRIPT.parent.parent

POLICY = "deny.toml"
NOTICES = "THIRD-PARTY-NOTICES.md"
MPL = "MPL-2.0"
MPL_TEXT = "https://mozilla.org/MPL/2.0/"
EXCEPTION_FORM = '{ crate = "name@1.2.3", allow = ["MPL-2.0"] }'

# The settings in deny.toml that decide which crates cargo-deny checks. Each must have this
# value. The text after it says what goes unchecked otherwise.
REQUIRED = {
    ("graph", "all-features"): (True, "a crate behind an optional feature is not checked"),
    ("licenses", "include-dev"): (True, "a crate that only tests use is not checked"),
    ("licenses", "unused-license-exception"): (
        "deny",
        f"an exception can stay after its crate has gone, and {NOTICES} would name a crate that "
        f"is not used under {MPL}",
    ),
}

# The only keys the top level of deny.toml may hold: the tables of cargo-deny. cargo-deny 0.22.2
# still reads the keys of [graph] when they are written above the first table, and only warns
# that they have moved. So `exclude = ["name"]` there takes a crate out of the check.
TOP_LEVEL = {"advisories", "bans", "graph", "licenses", "output", "sources"}

# The only keys these two tables may hold. cargo-deny has more, and each of the others narrows
# the check or relabels a crate. With `[graph] exclude` or `[licenses] private`, cargo-deny 0.22.2
# passes an MPL-2.0 crate that has no exception; `targets`, `include-build` and `clarify` do the
# same for some crates. A new key here changes the licence policy, so add it only with Q's
# agreement (see CLAUDE.md).
ALLOWED_KEYS = {
    "graph": {"all-features"},
    "licenses": {
        "allow",
        "exceptions",
        "include-dev",
        "unused-allowed-license",
        "unused-license-exception",
    },
}

# cargo-deny 0.22.2 also reads exceptions from a file with one of these names, in the folder of
# Cargo.toml or in any folder above it, and it does not say that it did. Such a file lets any
# licence through without a line in deny.toml, so the check refuses it. This list was found by
# trying cargo-deny 0.22.2. Try it again when the version pinned in scripts/lint.sh changes.
SIDE_FILES = (
    "deny.exceptions.toml",
    ".deny.exceptions.toml",
    ".cargo/deny.exceptions.toml",
    ".config/deny.exceptions.toml",
)

# `cargo metadata` gives one of these as the source of a crate from crates.io.
CRATES_IO = (
    "registry+https://github.com/rust-lang/crates.io-index",
    "sparse+https://index.crates.io/",
)

# A crate name, `@`, and one full version. cargo-deny 0.22.2 also accepts a bare
# name, `name@1.2` (any 1.2.x), `name:>=1.0` (a range) and the older `name` plus
# `version` keys. None of those pins one version, so none is accepted here.
VERSION = (
    r"(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)"
    r"(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?"
)
CRATE_SPEC = re.compile(r"(?P<name>[A-Za-z0-9_][A-Za-z0-9_-]*)@(?P<version>" + VERSION + r")")
PLAIN_URL = re.compile(r"https?://[^\s<>|`\\]+")

# How the report of cargo-deny is read: its colour codes, and the line that starts each error.
COLOUR = re.compile(r"\x1b\[[0-9;]*m")
DENY_ERROR = re.compile(r"^error\[([^\]\n]+)\]", re.MULTILINE)


class Failure(Exception):
    """A failure the check expects. It is printed without a traceback."""


class Crate(NamedTuple):
    """One exception in deny.toml: a crate used under MPL-2.0."""

    name: str
    version: str

    def covers(self, name: str, version: str) -> bool:
        """Whether cargo-deny applies this exception to that package."""
        return name == self.name and without_build(version) == without_build(self.version)


def without_build(version: str) -> str:
    """`1.0.0+fork` gives `1.0.0`.

    cargo-deny ignores the part of a version after `+` when it matches an exception. So an
    exception for `name@1.0.0` also covers `name 1.0.0+fork`, and this script must match the
    same way, or it would leave that crate out of the notices.
    """
    return version.partition("+")[0]


class Row(NamedTuple):
    """One row of the notices table."""

    name: str
    version: str
    source: str
    home: str


class Target:
    """The folder under check. It holds Cargo.toml, deny.toml and the notices file."""

    def __init__(self, manifest_dir: str | None) -> None:
        self.is_repo = manifest_dir is None
        self.dir = REPO_ROOT if manifest_dir is None else Path(manifest_dir).resolve()

    def path(self, name: str) -> Path:
        return self.dir / name

    def shown(self, name: str) -> str:
        """How a message names a file: from the repository root, or in full for another folder."""
        return name if self.is_repo else str(self.dir / name)

    def command(self, write: bool = False) -> str:
        """The command that runs this script again on the same folder."""
        if self.is_repo:
            words = ["python3", "-I", "scripts/check_licences.py"]
        else:
            words = ["python3", "-I", str(SCRIPT), "--manifest-dir", str(self.dir)]
        if write:
            words.append("--write-notices")
        return " ".join(shlex.quote(word) for word in words)


def fail(headline: str, *lines: str) -> Failure:
    return Failure("\n".join(["Licence check failed: " + headline, *lines]))


def say(text: str) -> None:
    print(text, flush=True)


# Step 1: the rules in deny.toml that cargo-deny does not check.


def licence_id(entry: str) -> str:
    """`" MPL-2.0 WITH x"` gives `mpl-2.0`. cargo-deny trims spaces too, so this must."""
    return re.split(r"\s+WITH\s+", entry.strip(), maxsplit=1, flags=re.IGNORECASE)[0].casefold()


def read_policy(target: Target) -> list[Crate]:
    """Check deny.toml and return the crates it allows under MPL-2.0."""
    path = target.path(POLICY)
    shown = target.shown(POLICY)
    if not target.dir.is_dir():
        raise fail(
            f"{target.dir} is not a folder.",
            "Fix: pass the folder that holds Cargo.toml, deny.toml and THIRD-PARTY-NOTICES.md "
            "with --manifest-dir.",
        )
    if not path.is_file():
        raise fail(
            f"there is no file {shown}.",
            "It holds the list of allowed licences. Without it cargo-deny falls back to its own "
            "defaults.",
            f"Fix: restore {shown}. Then run: {target.command()}",
        )
    try:
        with path.open("rb") as handle:
            config = tomllib.load(handle)
    except tomllib.TOMLDecodeError as error:
        raise fail(
            f"{shown} is not valid TOML ({error}).",
            f"Fix: correct {shown}. Then run: {target.command()}",
        ) from None
    except UnicodeDecodeError as error:
        raise fail(
            f"{shown} is not UTF-8 text ({error}).",
            f"Fix: save {shown} as UTF-8. Then run: {target.command()}",
        ) from None
    except OSError as error:
        raise fail(
            f"{shown} cannot be read ({error}).",
            f"Fix: make {shown} a file that can be read. Then run: {target.command()}",
        ) from None

    licenses = config.get("licenses")
    if not isinstance(licenses, dict):
        raise fail(
            f"{shown} has no [licenses] table.",
            f"Fix: restore the [licenses] table in {shown}. Then run: {target.command()}",
        )

    side_files = [
        folder / name
        for folder in (target.dir, *target.dir.parents)
        for name in SIDE_FILES
        if os.path.lexists(folder / name)
    ]
    if side_files:
        raise fail(
            "cargo-deny would read more exceptions from a second file, and would not say so.",
            *(f"  - {path}" for path in side_files),
            f"An exception there gets round the rules for {shown}: it can allow any licence, "
            f"and it puts no crate in {NOTICES}.",
            f"Fix: delete the file. An {MPL} exception belongs in {shown}. "
            f"Then run: {target.command()}",
        )

    problems: list[str] = []

    extra = sorted(set(config) - TOP_LEVEL)
    if extra:
        problems.append(
            f"The top level has the key{'s' if len(extra) > 1 else ''} {', '.join(extra)}. "
            "cargo-deny still reads a key of [graph] that is written above the first table, so "
            "such a key can take a crate out of the check. The top level may hold only the "
            f"tables {', '.join(sorted(TOP_LEVEL))}."
        )

    for table, allowed in ALLOWED_KEYS.items():
        section = config.get(table, {})
        if not isinstance(section, dict):
            problems.append(f"`{table}` must be a table.")
            continue
        extra = sorted(set(section) - allowed)
        if extra:
            problems.append(
                f"[{table}] has the key{'s' if len(extra) > 1 else ''} {', '.join(extra)}. "
                f"The check accepts only {', '.join(sorted(allowed))} there. Any other key "
                "changes which crates are checked, or which licence a crate is taken to have. "
                "That changes the licence policy, so it needs Q's agreement (see CLAUDE.md). "
                "With it, add the key to ALLOWED_KEYS in scripts/check_licences.py."
            )
        for (required_table, key), (value, otherwise) in REQUIRED.items():
            if required_table != table:
                continue
            found = section.get(key)
            # The types are compared too, because Python takes 1 to equal True.
            if type(found) is not type(value) or found != value:
                problems.append(
                    f"`{key}` in [{table}] must be {json.dumps(value)}. With any other value "
                    f"{otherwise}."
                )

    allow = licenses.get("allow")
    if not isinstance(allow, list) or not all(isinstance(entry, str) for entry in allow):
        problems.append("`allow` in [licenses] must be a list of licence names.")
    elif any(licence_id(entry) == MPL.casefold() for entry in allow):
        problems.append(
            f"`allow` lists {MPL}. {MPL} is allowed one crate at a time, so that each such crate "
            f"gets a row in {NOTICES}. Remove it from `allow`, and add one exception for each "
            f"crate: {EXCEPTION_FORM}"
        )

    crates: list[Crate] = []
    exceptions = licenses.get("exceptions", [])
    if not isinstance(exceptions, list):
        problems.append(f"`exceptions` in [licenses] must be a list of {EXCEPTION_FORM}")
        exceptions = []
    for number, entry in enumerate(exceptions, start=1):
        if not isinstance(entry, dict):
            problems.append(f"Exception {number} is not a table. Write it as {EXCEPTION_FORM}")
            continue
        spec = entry.get("crate")
        label = f"Exception {number}"
        if isinstance(spec, str):
            label += f" ({json.dumps(spec)})"
        extra = sorted(set(entry) - {"crate", "allow"})
        if extra:
            problems.append(
                f"{label} has the key{'s' if len(extra) > 1 else ''} {', '.join(extra)}. "
                f"An exception has `crate` and `allow` only: {EXCEPTION_FORM}"
            )
        if entry.get("allow") != [MPL]:
            problems.append(
                f'{label} allows {json.dumps(entry.get("allow"))}. An exception may allow exactly '
                f'["{MPL}"]. Any other licence is a change of policy. Only Q makes that change '
                "(see CLAUDE.md), and it belongs in `allow`."
            )
        match = CRATE_SPEC.fullmatch(spec) if isinstance(spec, str) else None
        if match is None:
            problems.append(
                f"{label} does not name one exact version. Write `crate` as a name, `@` and the "
                'full version from Cargo.lock, for example "name@1.2.3". A bare name, "name@1.2", '
                '"name@=1.2.3" and a range such as "name:>=1.0" are not accepted.'
            )
            continue
        crate = Crate(match["name"], match["version"])
        if any(other.covers(*crate) for other in crates):
            problems.append(
                f"{label} is listed twice. Remove one of the two. cargo-deny ignores the part of "
                "a version after `+`, so two exceptions that differ only there are the same one."
            )
            continue
        crates.append(crate)

    if problems:
        raise fail(
            f"{shown} breaks the rules that keep {NOTICES} complete.",
            *("  - " + problem for problem in problems),
            f"Fix: change {shown}. Then run: {target.command(write=True)}",
        )
    return crates


# Step 2: cargo-deny checks every licence against the list.


def install_command() -> str:
    """The install command with the version that scripts/lint.sh pins."""
    try:
        gate = (SCRIPT.parent / "lint.sh").read_text(encoding="utf-8")
    except OSError:
        gate = ""
    pin = re.search(r'^CARGO_DENY_VERSION="([^"]+)"', gate, re.MULTILINE)
    return "cargo install --locked cargo-deny" + (f"@{pin[1]}" if pin else "")


def rejection(errors: list[str], target: Target) -> Failure:
    """The failure for a report of cargo-deny that holds these errors, and no others.

    Each error in the report gets one line that says what to change. An error that is not in
    the report gets none, so the reader is not sent after something that did not happen.
    """
    policy = target.shown(POLICY)
    whose = "The report shows which Cargo.toml of ours brings the crate in."
    known = {
        "rejected": (
            "rejected a licence",
            f"a crate has a licence that {policy} does not allow. If the licence is {MPL}, add "
            f"the crate to `exceptions` in {policy} as {EXCEPTION_FORM}. For any other licence, "
            f"remove the dependency. {whose} Only Q widens the list (see CLAUDE.md).",
        ),
        "unlicensed": (
            "found a crate that states no licence",
            "a crate states no licence that cargo-deny can read, so nothing on the list allows "
            f"it. Take the crate out. {whose} Only Q can accept such a crate (see CLAUDE.md).",
        ),
        "license-exception-not-encountered": (
            "found an exception that no crate needs",
            f"an exception in {policy} matches no crate that needs {MPL}. The crate has gone, "
            "has a new version, or does not need the exception. Update the exception or remove "
            "it.",
        ),
    }
    did = [known[error][0] for error in errors if error in known] or ["failed the licence check"]
    headline = " and ".join([", ".join(did[:-1]), did[-1]] if len(did) > 1 else did)
    lines = [
        f"  - error[{error}]: "
        + (known[error][1] if error in known else f"see the report for what to change in {policy}.")
        for error in errors
    ]
    return fail(
        f"cargo-deny {headline}. Its report is above.",
        *lines,
        f"Then run: {target.command(write=True)}",
    )


def run_cargo_deny(target: Target) -> None:
    """Run `cargo-deny check licenses`, show its report, and explain a failure."""
    manifest = target.path("Cargo.toml")
    if not manifest.is_file():
        raise fail(
            f"there is no file {target.shown('Cargo.toml')}.",
            "Fix: pass the folder that holds Cargo.toml, deny.toml and THIRD-PARTY-NOTICES.md "
            "with --manifest-dir.",
        )
    if not target.path("Cargo.lock").is_file():
        raise fail(
            f"there is no file {target.shown('Cargo.lock')}.",
            "The check reads the exact version of each crate from it.",
            f"Fix: run `cargo generate-lockfile --manifest-path {shlex.quote(str(manifest))}`. "
            f"Then run: {target.command()}",
        )
    if shutil.which("cargo") is None:
        raise fail(
            "cargo is not on the PATH.",
            f"Fix: install Rust with rustup (https://rustup.rs). Then run: {target.command()}",
        )
    # The program is run by its own name and not as `cargo deny`. An `[alias]` named `deny` in
    # a `.cargo/config.toml` of the repository would make `cargo deny` run another program.
    program = shutil.which("cargo-deny")
    if program is None:
        raise fail(
            "cargo-deny is not installed (there is no program `cargo-deny` on the PATH).",
            f"Fix: install it with: {install_command()}",
            f"Then run: {target.command()}",
        )

    # The options before `check` belong to cargo-deny itself. It refuses them after `check`.
    # `--workspace` checks every member. Without it, a root manifest that is itself a package
    # would be the only starting point, and a member it does not depend on would go unchecked.
    command = [program, "--locked", "--workspace", "--manifest-path", str(manifest)]
    command += ["--config", str(target.path(POLICY)), "check", "licenses"]
    # The report is caught so that the message below can say which errors are in it. cargo-deny
    # drops its colours when its output is caught, so they are asked for when a person watches.
    if sys.stdout.isatty() and sys.stderr.isatty():
        command[1:1] = ["--color", "always"]
    try:
        done = subprocess.run(
            command, cwd=target.dir, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, check=False
        )
    except OSError as error:
        raise fail(
            f"cargo-deny could not be started ({error}).",
            f"Fix: install it again with: {install_command()}",
            f"Then run: {target.command()}",
        ) from None
    # The report goes out as cargo-deny wrote it, in one piece, before anything is said about it.
    code = done.returncode
    stream = sys.stdout if code == 0 else sys.stderr
    sys.stdout.flush()
    stream.buffer.write(done.stdout)
    stream.flush()
    if code == 0:
        return
    policy = target.shown(POLICY)
    if code == 4:
        report = COLOUR.sub("", done.stdout.decode("utf-8", errors="replace"))
        raise rejection(list(dict.fromkeys(DENY_ERROR.findall(report))), target)
    if code == 1:
        raise fail(
            "cargo-deny could not run the check. Its message is above.",
            "The usual causes: Cargo.lock is out of date (run `cargo update --workspace`), "
            f"{policy} has a key that cargo-deny does not know, or a crate could not be "
            "downloaded.",
            f"Then run: {target.command()}",
        )
    raise fail(
        f"cargo-deny stopped with exit code {code}. Its message is above.",
        f"Then run: {target.command()}",
    )


# Step 3: where the source of each MPL-2.0 crate is.


def cell(text: str) -> str:
    """Make text from a crate's manifest safe inside one table cell."""
    text = " ".join(text.split())
    if PLAIN_URL.fullmatch(text):
        return text
    return "`" + text.replace("`", "'").replace("|", "/") + "`"


def source_of(package: dict, target: Target) -> str:
    """Where to get the source of exactly this version of the crate."""
    name, version = package["name"], package["version"]
    source = package.get("source") or ""
    repository = (package.get("repository") or "").strip()
    if source in CRATES_IO:
        return f"https://crates.io/crates/{name}/{version}"
    if source.startswith("git+"):
        url, _, commit = source[len("git+") :].partition("#")
        url = url.partition("?")[0]
        if url and commit:
            return f"{cell(url)} at commit `{commit}`"
    if repository:
        return cell(repository)
    raise fail(
        f"nothing says where the source of {name} {version} is.",
        f"Cargo.lock gives its source as {source or 'a local path'}, which is not crates.io and "
        "not a git commit, and its manifest has no `repository`.",
        f"Q accepted {MPL} on the condition that {NOTICES} says where the source of each such "
        "crate is.",
        f'Fix: add `repository = "https://..."` to {package.get("manifest_path", "its Cargo.toml")}'
        " if the crate is ours, or remove the dependency. "
        f"Then run: {target.command(write=True)}",
    )


def version_key(version: str) -> tuple:
    numbers, _, rest = version.partition("-")
    core = numbers.partition("+")[0].split(".")
    return (tuple(int(part) for part in core), rest == "", version)


def locate_sources(target: Target, crates: list[Crate]) -> list[Row]:
    """Find each excepted crate in the locked dependency graph, and say where its source is."""
    command = ["cargo", "metadata", "--format-version", "1", "--locked", "--all-features"]
    command += ["--manifest-path", str(target.path("Cargo.toml"))]
    result = subprocess.run(
        command, cwd=target.dir, capture_output=True, encoding="utf-8", errors="replace", check=False
    )
    if result.returncode != 0:
        sys.stderr.write(result.stderr)
        raise fail(
            "`cargo metadata` could not read the dependencies. Its message is above.",
            "If Cargo.lock is out of date, run `cargo update --workspace`.",
            f"Then run: {target.command()}",
        )
    packages = json.loads(result.stdout)["packages"]

    rows: set[Row] = set()
    for crate in crates:
        # One exception can cover more than one package: see `without_build`. Each package it
        # covers gets its own row, with its full version.
        found = [p for p in packages if crate.covers(p["name"], p["version"])]
        if not found:
            others = sorted(p["version"] for p in packages if p["name"] == crate.name)
            has = f"it has {crate.name} {', '.join(others)}" if others else "it has no such crate"
            raise fail(
                f"{target.shown(POLICY)} has an exception for {crate.name}@{crate.version}, and "
                f"Cargo.lock has no crate with that name and version ({has}).",
                f"Fix: write the version in {target.shown(POLICY)} as Cargo.lock has it, or "
                f"remove the exception. Then run: {target.command(write=True)}",
            )
        for package in found:
            repository = (package.get("repository") or "").strip()
            rows.add(
                Row(
                    name=package["name"],
                    version=package["version"],
                    source=source_of(package, target),
                    home=cell(repository) if repository else "not stated",
                )
            )
    return sorted(rows, key=lambda row: (row.name, version_key(row.version), row.source))


# Step 4: the notices file.


def render_notices(rows: list[Row]) -> str:
    """The whole text of THIRD-PARTY-NOTICES.md. The same input always gives the same text."""
    lines = [
        "# Third-party notices",
        "",
        "Observatory is licensed under the Apache License 2.0. The text is in `LICENSE`.",
        "",
    ]
    scope = (
        "This file names each crate that Observatory uses under the Mozilla Public License 2.0 "
        f"({MPL})."
    )
    if rows:
        lines += [
            f"{scope} Observatory uses each of these crates unchanged. "
            f"The text of that licence is at {MPL_TEXT}.",
            "",
            "The table says where to get the source code of the exact version of each crate.",
            "",
            "| Crate | Version | Source of this version | Project home |",
            "|---|---|---|---|",
        ]
        lines += [f"| `{r.name}` | {r.version} | {r.source} | {r.home} |" for r in rows]
    else:
        lines += [f"{scope} Observatory uses no such crate."]
    lines += [
        "",
        "Do not edit this file by hand. `scripts/check_licences.py` writes it from `deny.toml` "
        "and `Cargo.lock`, and the gate (`scripts/lint.sh`) fails when it is out of date. "
        "To rewrite it, run `python3 -I scripts/check_licences.py --write-notices`.",
    ]
    return "\n".join(lines) + "\n"


def difference(old: str, new: str, shown: str) -> str:
    """A unified diff from the file on disk to the text it must have."""
    diff = difflib.unified_diff(
        old.splitlines(keepends=True),
        new.splitlines(keepends=True),
        fromfile=f"{shown} (on disk)",
        tofile=f"{shown} (as it must be)",
    )
    return "".join(
        line if line.endswith("\n") else line + "\n\\ No newline at end of file\n" for line in diff
    )


def check_or_write_notices(target: Target, expected: str, write: bool) -> None:
    path = target.path(NOTICES)
    shown = target.shown(NOTICES)
    try:
        current = path.read_bytes().decode("utf-8", errors="replace") if path.exists() else None
    except OSError as error:
        raise fail(
            f"{shown} cannot be read ({error}).",
            f"Fix: make {shown} a file that can be read, or remove it. "
            f"Then run: {target.command(write=True)}",
        ) from None

    if current == expected:
        if write:
            say(f"{shown} is already up to date. Nothing was written.")
        return

    diff = difference(current or "", expected, shown)
    if write:
        try:
            path.write_bytes(expected.encode("utf-8"))
        except OSError as error:
            raise fail(
                f"{shown} cannot be written ({error}).",
                f"Fix: make {shown} a file that can be written, or remove what is in its place. "
                f"Then run: {target.command(write=True)}",
            ) from None
        say(f"{'Created' if current is None else 'Rewrote'} {shown}. This changed:")
        say(diff.rstrip("\n"))
        return
    raise fail(
        f"{shown} is {'missing' if current is None else 'out of date'}.",
        f"It must name each {MPL} crate in {target.shown(POLICY)} and where its source is. "
        "This is the difference:",
        diff.rstrip("\n"),
        f"Fix: do not edit the file by hand. Run: {target.command(write=True)}",
    )


class Parser(argparse.ArgumentParser):
    """An argument parser that exits 1 on a usage error, so the script has two exit codes."""

    def error(self, message: str) -> None:
        self.print_usage(sys.stderr)
        sys.stderr.write(f"{self.prog}: {message}\n")
        sys.exit(1)


def main() -> int:
    parser = Parser(
        description="Check the licence of every dependency and the third-party notices.",
        allow_abbrev=False,
    )
    parser.add_argument(
        "--manifest-dir",
        metavar="DIR",
        help="the folder that holds Cargo.toml, deny.toml and THIRD-PARTY-NOTICES.md "
        "(default: the repository root)",
    )
    parser.add_argument(
        "--write-notices",
        action="store_true",
        help="rewrite THIRD-PARTY-NOTICES.md instead of checking it",
    )
    args = parser.parse_args()

    target = Target(args.manifest_dir)
    crates = read_policy(target)
    run_cargo_deny(target)
    rows = locate_sources(target, crates)
    check_or_write_notices(target, render_notices(rows), args.write_notices)
    if rows:
        crates_word = "crate" if len(rows) == 1 else "crates"
        say(f"Licences pass. {target.shown(NOTICES)} names {len(rows)} {MPL} {crates_word}.")
    else:
        say(f"Licences pass. No crate is under {MPL}, and {target.shown(NOTICES)} says so.")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Failure as failure:
        sys.stdout.flush()
        sys.stderr.write(f"{failure}\n")
        sys.exit(1)
