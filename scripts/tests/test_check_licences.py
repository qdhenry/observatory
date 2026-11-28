#!/usr/bin/env python3
"""The self-test of scripts/check_licences.py. The gate (scripts/lint.sh) runs it.

Each test builds a tiny cargo workspace in a temporary folder outside the repository. The
workspace gets the repository's real deny.toml, changed only where the test says so. So a
test also fails when someone loosens the real policy. Then the test runs the real
scripts/check_licences.py on the workspace with `--manifest-dir`, as the gate does.

Nothing is downloaded: every crate is a folder on disk. No test uses what another test left.

    python3 scripts/tests/test_check_licences.py              run every test
    python3 scripts/tests/test_check_licences.py -k notices   run the tests with that word
    python3 scripts/tests/test_check_licences.py -v           name each test as it is reported

It needs Python 3.11 or newer, cargo, and cargo-deny at the version scripts/lint.sh pins.
The file has four parts: the description of a fixture, the fixture on disk, the tests, and
the few lines that run the tests at the same time.
"""

from __future__ import annotations

import sys

# The same guard as in scripts/check_licences.py, for a run by hand with an old Python.
if sys.version_info < (3, 11):
    sys.stderr.write(
        "scripts/tests/test_check_licences.py needs Python 3.11 or newer and this is Python "
        "%d.%d, so install a newer Python (on macOS: brew install python) and run it again.\n"
        % sys.version_info[:2]
    )
    sys.exit(1)

import atexit
import concurrent.futures
import hashlib
import json
import os
import pty
import re
import shlex
import shutil
import subprocess
import tempfile
import threading
import tomllib
import unittest
from dataclasses import dataclass
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
SCRIPT = REPO / "scripts" / "check_licences.py"
GATE = (REPO / "scripts" / "lint.sh").read_text(encoding="utf-8")
REAL_POLICY = (REPO / "deny.toml").read_text(encoding="utf-8")
NOTICES = "THIRD-PARTY-NOTICES.md"
MPL = "MPL-2.0"
OLD_PYTHON = "/usr/bin/python3"  # on macOS this is Python 3.9

# The line of the gate that runs the licence check, and the options it gives python3. The
# tests give python3 the same options, so they run the script exactly as the gate does.
GATE_CHECK = re.search(r"^python3 (.*?)\s*scripts/check_licences\.py$", GATE, re.MULTILINE)
PYTHON_OPTIONS = shlex.split(GATE_CHECK[1]) if GATE_CHECK else []

# The fixtures are outside the repository, so rust-toolchain.toml does not reach them. This
# makes cargo use the pinned toolchain there too. A cargo that is not rustup's ignores it.
TOOLCHAIN = tomllib.loads((REPO / "rust-toolchain.toml").read_text(encoding="utf-8"))["toolchain"]

# cargo asks rustc about itself on every call, unless it has a target folder to keep the
# answer in. One shared folder makes each run of the script more than twice as fast. The
# licence check builds nothing, so the folder holds little more than that one note.
TARGET = tempfile.TemporaryDirectory(prefix="licence-check-target-")
atexit.register(TARGET.cleanup)

ENVIRONMENT = {**os.environ, "RUSTUP_TOOLCHAIN": TOOLCHAIN["channel"], "CARGO_TARGET_DIR": TARGET.name}


# Part 1: the short description of a fixture.


@dataclass
class Crate:
    """One crate of a fixture. `use` says how the crate `app` depends on it."""

    name: str
    licence: str | None = "MIT"  # the `license` key; None leaves the key out
    version: str = "1.0.0"
    use: str = "normal"  # normal, dev, build, optional, windows, renamed, registry, or none
    repository: str | None = None  # the `repository` key
    needs: tuple[Crate, ...] = ()  # the crates this crate depends on
    manifest: str = ""  # more lines for the [package] table
    member: bool = False  # a member of the workspace, and not a crate from outside

    @property
    def folder(self) -> str:
        return f"{self.name}-{self.version}"


GPL = "GPL-3.0-only"  # the licence outside the list that most tests use
HOME = "https://example.org/mpl-dep"


def mpl_crate(**changes) -> Crate:
    """An MPL-2.0 crate that states where its source is."""
    return Crate(**{"name": "mpl-dep", "licence": MPL, "repository": HOME, **changes})


def mpl_exception(spec: str) -> str:
    """The exception line that deny.toml asks for: one crate, MPL-2.0 only."""
    return f'{{ crate = "{spec}", allow = ["{MPL}"] }}'


def swap(old: str, new: str):
    """An edit of deny.toml: replace the one place that reads `old`."""

    def edit(text: str) -> str:
        if text.count(old) != 1:
            raise AssertionError(f"deny.toml must hold {old!r} exactly once for this test")
        return text.replace(old, new)

    return edit


def under(header: str, line: str):
    """An edit of deny.toml: add a line right under a table header such as `[licenses]`."""
    return swap(f"\n{header}\n", f"\n{header}\n{line}\n")


def on_top(lines: str):
    """An edit of deny.toml: add lines before the first table."""
    return lambda text: f"{lines}\n{text}"


def at_end(lines: str):
    """An edit of deny.toml: add lines after everything else."""
    return lambda text: f"{text}\n{lines}\n"


EXCEPTIONS = re.compile(r"^exceptions = \[.*?\][ \t]*$", re.MULTILINE | re.DOTALL)


def policy(*edits, exceptions: tuple[str, ...] = ()) -> str:
    """The repository's deny.toml with this fixture's exceptions, and then the edits.

    The exceptions of the real file name crates of the real Cargo.lock, so a fixture cannot
    keep them. Everything else stays as it is in the repository.
    """
    lines = "".join(f"\n    {entry}," for entry in exceptions)
    text, found = EXCEPTIONS.subn(f"exceptions = [{lines}\n]" if lines else "exceptions = []", REAL_POLICY)
    if found != 1:
        raise AssertionError("deny.toml must hold `exceptions = [...]` exactly once")
    for edit in edits:
        text = edit(text)
    return text


# Part 2: the fixture on disk.


class Result:
    """What one run of the script gave."""

    def __init__(self, done: subprocess.CompletedProcess) -> None:
        self.code = done.returncode
        self.output = done.stdout + done.stderr

    def __str__(self) -> str:
        return f"exit code {self.code}, output:\n{self.output}"


class Workspace:
    """A fixture on disk. `root` is the folder the script gets as `--manifest-dir`."""

    def __init__(self, top: Path) -> None:
        self.top = top
        self.root = top / "ws"

    def write(self, name: str, text: str) -> Path:
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
        return path

    def read(self, name: str) -> str:
        return (self.root / name).read_bytes().decode("utf-8")

    def rows(self) -> list[str]:
        """The rows of the table in the notices file, one per crate."""
        return [line for line in self.read(NOTICES).splitlines() if line.startswith("| `")]

    def lock(self) -> None:
        """Write Cargo.lock. `--offline` proves that the fixture needs no download."""
        subprocess.run(
            ["cargo", "generate-lockfile", "--offline", "--manifest-path", str(self.root / "Cargo.toml")],
            cwd=self.root,
            env=ENVIRONMENT,
            check=True,
            capture_output=True,
            text=True,
        )

    def check(self, *options: str, manifest_dir: str | None = None, cwd: Path = REPO, script: Path = SCRIPT) -> Result:
        """Run the script on this workspace, as the gate runs it on the repository."""
        command = [sys.executable, *PYTHON_OPTIONS, str(script), "--manifest-dir", manifest_dir or str(self.root)]
        done = subprocess.run(
            [*command, *options], cwd=cwd, env=ENVIRONMENT, check=False, capture_output=True, text=True
        )
        return Result(done)

    def write_notices(self) -> Result:
        return self.check("--write-notices")

    def check_at_a_terminal(self) -> Result:
        """Run the script as a person does: its input and both outputs are one terminal."""
        command = [sys.executable, *PYTHON_OPTIONS, str(SCRIPT), "--manifest-dir", str(self.root)]
        terminal, end_of_program = pty.openpty()
        program = subprocess.Popen(
            command, cwd=REPO, env=ENVIRONMENT, stdin=end_of_program, stdout=end_of_program, stderr=end_of_program
        )
        os.close(end_of_program)
        shown = b""
        while True:
            try:
                piece = os.read(terminal, 65536)
            except OSError:  # Linux ends the terminal this way when the program has gone
                break
            if not piece:
                break
            shown += piece
        os.close(terminal)
        text = shown.decode("utf-8", errors="replace").replace("\r\n", "\n")
        return Result(subprocess.CompletedProcess(command, program.wait(), stdout=text, stderr=""))


def crate_manifest(crate: Crate, home: dict[str, Path]) -> str:
    lines = ["[package]", f'name = "{crate.name}"', f'version = "{crate.version}"', 'edition = "2021"']
    if crate.licence is not None:
        lines.append(f'license = "{crate.licence}"')
    if crate.repository is not None:
        lines.append(f'repository = "{crate.repository}"')
    if crate.manifest:
        lines.append(crate.manifest)
    lines += ["", "[dependencies]"]
    lines += [f'{other.name} = {{ path = "{home[other.folder]}" }}' for other in crate.needs]
    return "\n".join(lines) + "\n"


def app_manifest(crates: tuple[Crate, ...], home: dict[str, Path]) -> str:
    """The crate `app` stands for our own code: Apache-2.0 and not published."""
    windows = "target.'cfg(windows)'.dependencies"
    tables: dict[str, list[str]] = {"dependencies": [], "dev-dependencies": [], "build-dependencies": [], windows: []}
    features = []
    for crate in crates:
        where = f'path = "{home[crate.folder]}"'
        if crate.use == "normal":
            tables["dependencies"].append(f"{crate.name} = {{ {where} }}")
        elif crate.use == "dev":
            tables["dev-dependencies"].append(f"{crate.name} = {{ {where} }}")
        elif crate.use == "build":
            tables["build-dependencies"].append(f"{crate.name} = {{ {where} }}")
        elif crate.use == "optional":
            tables["dependencies"].append(f"{crate.name} = {{ {where}, optional = true }}")
            features.append(f'with-{crate.name} = ["dep:{crate.name}"]')
        elif crate.use == "windows":
            tables[windows].append(f"{crate.name} = {{ {where} }}")
        elif crate.use == "renamed":
            alias = re.sub(r"[^a-z0-9]", "-", f"alias-{crate.folder}")
            tables["dependencies"].append(f'{alias} = {{ package = "{crate.name}", {where} }}')
        elif crate.use == "registry":
            tables["dependencies"].append(f'{crate.name} = "={crate.version}"')
        elif crate.use != "none":
            raise AssertionError(f"unknown use {crate.use!r}")
    lines = ["[package]", 'name = "app"', 'version = "0.1.0"', 'edition = "2021"']
    lines += ['license = "Apache-2.0"', "publish = false"]
    for table, entries in tables.items():
        lines += ["", f"[{table}]", *entries]
    lines += ["", "[features]", *features]
    return "\n".join(lines) + "\n"


def build(top: Path, crates: tuple[Crate, ...], deny: str | None, notices: str | None, app_is_root: bool) -> Workspace:
    """Write a fixture: the workspace in `ws/`, and beside it the crates from outside.

    A crate from outside is a path dependency in `vendor/`. A crate with `use="registry"` is
    in `registry/`, and a cargo setting makes that folder stand in for crates.io, so cargo
    reports the crate as one from crates.io and still downloads nothing.
    """
    workspace = Workspace(top.resolve())

    def place(crate: Crate) -> Path:
        if crate.member:
            return workspace.root / crate.folder
        return workspace.top / ("registry" if crate.use == "registry" else "vendor") / crate.folder

    home = {crate.folder: place(crate) for crate in crates}
    members = json.dumps([*([] if app_is_root else ["app"]), *(c.folder for c in crates if c.member)])
    root = f'[workspace]\nresolver = "3"\nmembers = {members}\n'
    if app_is_root:
        workspace.write("Cargo.toml", root + "\n" + app_manifest(crates, home))
        workspace.write("src/lib.rs", "")
    else:
        workspace.write("Cargo.toml", root)
        workspace.write("app/Cargo.toml", app_manifest(crates, home))
        workspace.write("app/src/lib.rs", "")
    for crate in crates:
        files = {"Cargo.toml": crate_manifest(crate, home), "src/lib.rs": ""}
        if crate.use == "registry":
            checksum = hashlib.sha256(crate.folder.encode()).hexdigest()
            files[".cargo-checksum.json"] = json.dumps({"files": {}, "package": checksum})
        for name, text in files.items():
            (home[crate.folder] / name).parent.mkdir(parents=True, exist_ok=True)
            (home[crate.folder] / name).write_text(text, encoding="utf-8")
    if any(crate.use == "registry" for crate in crates):
        registry = workspace.top / "registry"
        replace = f'[source.crates-io]\nreplace-with = "fixture"\n\n[source.fixture]\ndirectory = "{registry}"\n'
        workspace.write(".cargo/config.toml", replace)
    workspace.lock()
    if deny is not None:
        workspace.write("deny.toml", deny)
    if notices is not None:
        workspace.write(NOTICES, notices)
    return workspace


EMPTY_NOTICES: list[str] = []
EMPTY_NOTICES_LOCK = threading.Lock()


def empty_notices() -> str:
    """The notices of a workspace with no MPL-2.0 crate, as the script itself writes them.

    Every fixture starts with this text unless the test gives another. It is made once.
    """
    with EMPTY_NOTICES_LOCK:
        if not EMPTY_NOTICES:
            with tempfile.TemporaryDirectory(prefix="licence-check-") as top:
                workspace = build(Path(top), (), policy(), None, False)
                result = workspace.write_notices()
                if result.code != 0:
                    raise AssertionError(f"the script cannot write the notices of an empty fixture: {result}")
                EMPTY_NOTICES.append(workspace.read(NOTICES))
        return EMPTY_NOTICES[0]


class FixtureCase(unittest.TestCase):
    """The helper that builds a fixture from a short description, and the two assertions."""

    def workspace(
        self, *crates: Crate, deny: str | None = "", notices: str | None = "", app_is_root: bool = False
    ) -> Workspace:
        """Build a workspace: the crate `app`, the given crates, a lock file, deny.toml, notices.

        `deny` defaults to the repository's deny.toml with no exception, and `notices` to the
        text for "no MPL-2.0 crate". None leaves the file out. `app_is_root` makes the root
        manifest the package `app` itself, and not only a list of members.
        """
        top = tempfile.TemporaryDirectory(prefix="licence-check-")
        self.addCleanup(top.cleanup)
        deny = policy() if deny == "" else deny
        notices = empty_notices() if notices == "" else notices
        return build(Path(top.name), crates, deny, notices, app_is_root)

    def assert_passes(self, result: Result) -> None:
        self.assertEqual(result.code, 0, f"the check must pass: {result}")
        self.assertIn("Licences pass.", result.output)

    def assert_fails(self, result: Result, *parts: str) -> None:
        """The check must fail with exit code 1 and no traceback, and say each of the parts."""
        self.assertEqual(result.code, 1, f"the check must fail with exit code 1: {result}")
        self.assertNotIn("Traceback", result.output, "a failure must be a sentence, not a traceback")
        self.assertNotIn("Licences pass.", result.output)
        for part in parts:
            self.assertIn(part, result.output)


# Part 3: the tests.


class TheLicenceList(FixtureCase):
    """A dependency may use a licence on the list in deny.toml, and no other."""

    REJECTED = ("cargo-deny rejected a licence", "error[rejected]", GPL, "remove the dependency")

    def assert_fails_alone(self, crate: Crate) -> None:
        self.assert_fails(self.workspace(crate).check(), *self.REJECTED, f"{crate.folder}/Cargo.toml:")

    def test_a_workspace_with_no_dependency_passes(self) -> None:
        workspace = self.workspace()
        self.assert_passes(workspace.check())
        self.assertIn("Observatory uses no such crate.", workspace.read(NOTICES))

    def test_each_licence_on_the_list_passes(self) -> None:
        families = ["MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "ISC", "Unicode-3.0", "Unicode-DFS-2016", "Zlib"]
        crates = [Crate(f"dep-{number}", licence) for number, licence in enumerate(families)]
        choice = Crate("choice", f"{GPL} OR MIT")  # a choice of licences passes when one is on the list
        self.assert_passes(self.workspace(*crates, choice).check())

    def test_the_list_in_deny_toml_is_the_list_that_q_agreed(self) -> None:
        # Only Q widens the list (see CLAUDE.md). When Q does, change this test in the same commit.
        allowed = tomllib.loads(REAL_POLICY)["licenses"]["allow"]
        agreed = ["MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "ISC", "Unicode-3.0", "Unicode-DFS-2016", "Zlib"]
        self.assertEqual(sorted(allowed), sorted(agreed))

    def test_a_licence_outside_the_list_fails_in_a_normal_dependency(self) -> None:
        self.assert_fails_alone(Crate("gpl-dep", GPL))

    def test_a_licence_outside_the_list_fails_in_a_dev_dependency(self) -> None:
        self.assert_fails_alone(Crate("gpl-dep", GPL, use="dev"))

    def test_a_licence_outside_the_list_fails_in_a_build_dependency(self) -> None:
        self.assert_fails_alone(Crate("gpl-dep", GPL, use="build"))

    def test_a_licence_outside_the_list_fails_behind_an_optional_feature(self) -> None:
        self.assert_fails_alone(Crate("gpl-dep", GPL, use="optional"))

    def test_a_licence_outside_the_list_is_rejected_wherever_else_the_crate_is(self) -> None:
        # One workspace holds every other place. cargo-deny reports each crate it rejects and
        # names the manifest of that crate, so each crate below must be in the report.
        deep = Crate("gpl-of-a-dependency", GPL, use="none")
        crates = [
            Crate("gpl-for-another-platform", GPL, use="windows"),
            Crate("gpl-renamed", GPL, use="renamed"),
            Crate("gpl-from-crates-io", GPL, use="registry"),
            deep,
            Crate("gpl-member-not-published", GPL, use="none", member=True, manifest="publish = false"),
            Crate("gpl-and-mit-at-once", f"MIT AND {GPL}"),
        ]
        no_licence = Crate("no-licence-at-all", None)
        result = self.workspace(*crates, no_licence, Crate("middle", "MIT", needs=(deep,))).check()
        self.assert_fails(result, *self.REJECTED)
        for crate in crates:
            with self.subTest(crate.name):
                self.assertIn(f"{crate.folder}/Cargo.toml:", result.output)
        with self.subTest(no_licence.name):
            self.assertIn("error[unlicensed]: no-licence-at-all = 1.0.0 is unlicensed", result.output)

    def test_a_member_that_the_root_package_does_not_depend_on_is_checked(self) -> None:
        # Without `--workspace`, cargo-deny starts from the root package only and passes this.
        hidden = Crate("gpl-dep", GPL, use="none")
        tool = Crate("tool", "Apache-2.0", use="none", member=True, needs=(hidden,))
        result = self.workspace(tool, hidden, app_is_root=True).check()
        self.assert_fails(result, *self.REJECTED, f"{hidden.folder}/Cargo.toml:")


class MplAndTheNotices(FixtureCase):
    """An MPL-2.0 crate needs its own exception, and the notices must name it and its source."""

    ROW = f"| `mpl-dep` | 1.0.0 | {HOME} | {HOME} |"
    ALLOWED = policy(exceptions=(mpl_exception("mpl-dep@1.0.0"),))

    def test_an_mpl_crate_with_no_exception_fails_and_write_notices_does_not_change_that(self) -> None:
        workspace = self.workspace(mpl_crate())
        self.assert_fails(workspace.check(), "error[rejected]", MPL, "add the crate to `exceptions`")
        self.assert_fails(workspace.write_notices(), "error[rejected]")
        self.assertEqual(workspace.read(NOTICES), empty_notices())

    def test_an_mpl_crate_with_an_exception_fails_until_write_notices_names_it(self) -> None:
        workspace = self.workspace(mpl_crate(), deny=self.ALLOWED)
        self.assert_fails(workspace.check(), f"{NOTICES} is out of date", "+" + self.ROW, "--write-notices")
        written = workspace.write_notices()
        self.assertEqual(written.code, 0, written)
        self.assertEqual(workspace.rows(), [self.ROW])  # the crate, its exact version and its source
        self.assert_passes(workspace.check())

    def test_a_notices_file_edited_by_hand_fails(self) -> None:
        workspace = self.workspace(mpl_crate(), deny=self.ALLOWED)
        self.assertEqual(workspace.write_notices().code, 0)
        good = workspace.read(NOTICES)
        edits = {
            "another source": good.replace(f"{HOME} |", "https://example.org/elsewhere |", 1),
            "the row removed": good.replace(self.ROW + "\n", ""),
            "Windows line ends": good.replace("\n", "\r\n"),
            "no final newline": good.removesuffix("\n"),
        }
        for name, text in edits.items():
            with self.subTest(name):
                (workspace.root / NOTICES).write_bytes(text.encode("utf-8"))
                self.assert_fails(workspace.check(), f"{NOTICES} is out of date", "do not edit the file by hand")
        with self.subTest("the file removed"):
            (workspace.root / NOTICES).unlink()
            self.assert_fails(workspace.check(), f"{NOTICES} is missing", "--write-notices")

    def test_an_mpl_crate_with_no_stated_source_fails(self) -> None:
        result = self.workspace(mpl_crate(repository=None), deny=self.ALLOWED).check()
        self.assert_fails(result, "nothing says where the source of mpl-dep 1.0.0 is", "add `repository = ")

    def test_an_mpl_crate_from_crates_io_is_named_with_its_page_there(self) -> None:
        crate = mpl_crate(version="1.2.3", use="registry")
        workspace = self.workspace(crate, deny=policy(exceptions=(mpl_exception("mpl-dep@1.2.3"),)))
        self.assert_passes(workspace.write_notices())
        self.assertEqual(workspace.rows(), [f"| `mpl-dep` | 1.2.3 | https://crates.io/crates/mpl-dep/1.2.3 | {HOME} |"])

    def test_an_mpl_member_of_the_workspace_needs_a_row_too(self) -> None:
        member = mpl_crate(name="tool", use="none", member=True)
        workspace = self.workspace(member, deny=policy(exceptions=(mpl_exception("tool@1.0.0"),)))
        self.assert_fails(workspace.check(), f"+| `tool` | 1.0.0 | {HOME} | {HOME} |")

    def test_an_exception_for_a_crate_that_has_gone_fails(self) -> None:
        result = self.workspace(deny=self.ALLOWED).check()
        self.assert_fails(result, "error[license-exception-not-encountered]", "Update the exception or remove it")

    def test_an_exception_for_another_version_does_not_cover_the_crate(self) -> None:
        result = self.workspace(mpl_crate(version="1.0.1"), deny=self.ALLOWED).check()
        self.assert_fails(result, "error[rejected]", "mpl-dep v1.0.1", "error[license-exception-not-encountered]")

    def test_each_version_of_an_mpl_crate_needs_its_own_exception_and_row(self) -> None:
        one = mpl_crate(name="dep", version="1.0.0", use="renamed")
        two = mpl_crate(name="dep", version="2.0.0", use="renamed")
        workspace = self.workspace(one, two, deny=policy(exceptions=(mpl_exception("dep@1.0.0"),)))
        self.assert_fails(workspace.check(), "error[rejected]", "dep v2.0.0")
        workspace.write("deny.toml", policy(exceptions=(mpl_exception("dep@1.0.0"), mpl_exception("dep@2.0.0"))))
        self.assert_passes(workspace.write_notices())
        self.assertEqual(workspace.rows(), [f"| `dep` | 1.0.0 | {HOME} | {HOME} |", f"| `dep` | 2.0.0 | {HOME} | {HOME} |"])

    def test_an_exception_covers_a_pre_release_only_when_it_names_the_pre_release(self) -> None:
        # cargo-deny ignores the part after `+`, and never the part after `-`. So 1.0.0 and
        # 1.0.0-rc.1 are two versions: each needs its own exception, and the two are not one.
        final = mpl_crate(name="dep", version="1.0.0", use="renamed")
        early = mpl_crate(name="dep", version="1.0.0-rc.1+build", use="renamed")
        workspace = self.workspace(final, early, deny=policy(exceptions=(mpl_exception("dep@1.0.0"),)))
        self.assert_fails(workspace.check(), "error[rejected]", "dep v1.0.0-rc.1+build")
        workspace.write("deny.toml", policy(exceptions=(mpl_exception("dep@1.0.0"), mpl_exception("dep@1.0.0-rc.1"))))
        self.assert_passes(workspace.write_notices())
        rows = [f"| `dep` | 1.0.0-rc.1+build | {HOME} | {HOME} |", f"| `dep` | 1.0.0 | {HOME} | {HOME} |"]
        self.assertEqual(workspace.rows(), rows)

    def test_an_mpl_crate_whose_version_differs_only_after_the_plus_gets_its_own_row(self) -> None:
        # cargo-deny takes "dep@1.0.0" to cover 1.0.0+fork as well. So the check passes both
        # crates, and both are MPL-2.0. The notices must then name both, or the check must fail.
        plain = mpl_crate(name="dep", version="1.0.0", use="renamed", repository="https://example.org/plain")
        fork = mpl_crate(name="dep", version="1.0.0+fork", use="renamed", repository="https://example.org/fork")
        workspace = self.workspace(plain, fork, deny=policy(exceptions=(mpl_exception("dep@1.0.0"),)))
        result = workspace.write_notices()
        named = any("1.0.0+fork" in row for row in workspace.rows())
        self.assertTrue(
            named or result.code == 1,
            f"dep 1.0.0+fork is MPL-2.0 and has no row, and the check passes. The rows: {workspace.rows()}. {result}",
        )


class ThePolicyFile(FixtureCase):
    """deny.toml cannot be changed so that a crate goes unchecked or unnamed."""

    def assert_refused(self, workspace: Workspace, deny: str, *parts: str) -> None:
        workspace.write("deny.toml", deny)
        self.assert_fails(workspace.check(), "deny.toml breaks the rules", *parts)

    def test_an_exception_for_a_licence_other_than_mpl_fails(self) -> None:
        workspace = self.workspace(Crate("gpl-dep", GPL))
        for allow in (f'["{GPL}"]', f'["{MPL}", "{GPL}"]', '["MIT"]', "[]", f'"{MPL}"'):
            with self.subTest(allow):
                deny = policy(exceptions=(f'{{ crate = "gpl-dep@1.0.0", allow = {allow} }}',))
                self.assert_refused(workspace, deny, f'An exception may allow exactly ["{MPL}"]')

    def test_mpl_in_the_general_allow_list_fails(self) -> None:
        workspace = self.workspace(mpl_crate())
        for entry in (MPL, " MPL-2.0 ", "mpl-2.0", "MPL-2.0 WITH Classpath-exception-2.0"):
            with self.subTest(entry):
                deny = policy(swap('    "MIT",\n', f'    "MIT",\n    "{entry}",\n'))
                self.assert_refused(workspace, deny, f"`allow` lists {MPL}", "add one exception for each crate")

    def test_an_exception_without_one_exact_version_fails(self) -> None:
        workspace = self.workspace(mpl_crate())
        for spec in ("mpl-dep", "mpl-dep@1", "mpl-dep@1.0", "mpl-dep@=1.0.0", "mpl-dep@^1.0.0", "mpl-dep:>=1.0", "mpl-dep@*"):
            with self.subTest(spec):
                deny = policy(exceptions=(mpl_exception(spec),))
                self.assert_refused(workspace, deny, "does not name one exact version", '"name@1.2.3"')

    def test_an_exception_in_another_form_fails(self) -> None:
        workspace = self.workspace(mpl_crate())
        forms = {
            "the older name and version keys": (f'{{ name = "mpl-dep", version = "1.0.0", allow = ["{MPL}"] }}', "has the keys name, version"),
            "one more key": (f'{{ crate = "mpl-dep@1.0.0", allow = ["{MPL}"], reason = "x" }}', "has the key reason"),
            "not a table": ('"mpl-dep@1.0.0"', "is not a table"),
        }
        for name, (entry, part) in forms.items():
            with self.subTest(name):
                self.assert_refused(workspace, policy(exceptions=(entry,)), part)
        twice = policy(exceptions=(mpl_exception("mpl-dep@1.0.0"), mpl_exception("mpl-dep@1.0.0")))
        self.assert_refused(workspace, twice, "is listed twice")
        # cargo-deny takes these two for the same exception, and then uses the first one only.
        after_plus = policy(exceptions=(mpl_exception("mpl-dep@1.0.0"), mpl_exception("mpl-dep@1.0.0+other")))
        self.assert_refused(workspace, after_plus, '("mpl-dep@1.0.0+other") is listed twice')

    def test_exceptions_written_as_toml_tables_are_checked_the_same(self) -> None:
        workspace = self.workspace(Crate("gpl-dep", GPL))
        tables = f'\n[[licenses.exceptions]]\ncrate = "gpl-dep@1.0.0"\nallow = ["{GPL}"]\n'
        deny = policy(swap("exceptions = []\n", ""), at_end(tables))
        self.assert_refused(workspace, deny, f'An exception may allow exactly ["{MPL}"]')

    def test_each_setting_the_script_fixes_must_keep_its_value(self) -> None:
        workspace = self.workspace()
        settings = {
            "all-features = true": ("all-features = false", "`all-features` in [graph] must be true"),
            "include-dev = true": ("include-dev = false", "`include-dev` in [licenses] must be true"),
            'unused-license-exception = "deny"': (
                'unused-license-exception = "warn"',
                '`unused-license-exception` in [licenses] must be "deny"',
            ),
        }
        for right, (wrong, message) in settings.items():
            with self.subTest(wrong):
                self.assert_refused(workspace, policy(swap(right, wrong)), message)
            with self.subTest(f"no {right}"):
                self.assert_refused(workspace, policy(swap(right + "\n", "")), message)
        with self.subTest("a number in place of true"):
            self.assert_refused(workspace, policy(swap("all-features = true", "all-features = 1")), "must be true")

    def test_every_other_key_of_cargo_deny_in_graph_and_licenses_is_refused(self) -> None:
        # These are all the other keys that cargo-deny 0.22.2 reads in the two tables. Each one
        # narrows the check or gives a crate another licence.
        workspace = self.workspace()
        keys = {
            "[graph]": [
                'targets = ["x86_64-unknown-linux-gnu"]',
                'exclude = ["gpl-dep"]',
                'features = ["some"]',
                "no-default-features = true",
                "exclude-dev = true",
                "exclude-unpublished = true",
            ],
            "[licenses]": [
                "private = { ignore = true }",
                'clarify = [{ crate = "gpl-dep", expression = "MIT", license-files = [] }]',
                "confidence-threshold = 0.1",
                "include-build = false",
                "version = 2",
                'deny = ["MIT"]',
                'copyleft = "allow"',
                'unlicensed = "allow"',
                'default = "allow"',
                'allow-osi-fsf-free = "either"',
            ],
        }
        for table, lines in keys.items():
            for line in lines:
                with self.subTest(f"{table} {line}"):
                    key = line.split(" = ")[0]
                    self.assert_refused(workspace, policy(under(table, line)), f"{table} has the key {key}.")

    def test_a_graph_key_at_the_top_level_cannot_hide_a_forbidden_crate(self) -> None:
        # cargo-deny 0.22.2 still reads these keys before the first table, with only a warning,
        # and each one takes a crate out of the check. Above, the same keys in [graph] are refused.
        hidden = {
            'exclude = ["gpl-dep"]': "normal",
            'targets = ["x86_64-unknown-linux-gnu"]': "windows",
            "all-features = false": "optional",
            "exclude-dev = true": "dev",
        }
        for line, use in hidden.items():
            with self.subTest(line):
                workspace = self.workspace(Crate("gpl-dep", GPL, use=use), deny=policy(on_top(line)))
                self.assert_fails(workspace.check())

    def test_a_top_level_exclude_cannot_hide_an_mpl_crate_from_the_notices(self) -> None:
        workspace = self.workspace(mpl_crate(), deny=policy(on_top('exclude = ["mpl-dep"]')))
        self.assert_fails(workspace.check())

    def test_every_key_above_the_first_table_is_refused(self) -> None:
        # The first seven are the keys that cargo-deny 0.22.2 still reads there.
        workspace = self.workspace()
        lines = (
            'targets = ["x86_64-unknown-linux-gnu"]',
            'exclude = ["gpl-dep"]',
            'features = ["some"]',
            "all-features = true",
            "no-default-features = true",
            "exclude-dev = true",
            "feature-depth = 1",
            "anything-else = 1",
        )
        for line in lines:
            with self.subTest(line):
                key = line.split(" = ")[0]
                self.assert_refused(workspace, policy(on_top(line)), f"The top level has the key {key}.")

    def test_a_key_in_another_table_of_cargo_deny_does_not_hide_a_crate(self) -> None:
        # The script lets the tables of the other checks be. cargo-deny 0.22.2 reads none of them
        # for the licence check. This test fails if a later version starts to.
        others = "\n".join(
            [
                "[output]",
                "feature-depth = 0",
                "[advisories]",
                'ignore = ["RUSTSEC-2020-0001"]',
                "[bans]",
                'allow = [{ crate = "app" }]',
                'skip = [{ crate = "gpl-dep" }]',
                'skip-tree = [{ crate = "gpl-dep" }]',
                "allow-workspace = true",
                "[sources]",
                "allow-registry = []",
                'private = ["https://example.org"]',
            ]
        )
        workspace = self.workspace(Crate("gpl-dep", GPL), deny=policy(at_end(others)))
        self.assert_fails(workspace.check())

    def test_a_second_exceptions_file_fails(self) -> None:
        # cargo-deny reads such a file from the folder of Cargo.toml and from every folder above it.
        workspace = self.workspace(Crate("gpl-dep", GPL))
        for folder in (workspace.root, workspace.top):
            for name in ("deny.exceptions.toml", ".deny.exceptions.toml", ".cargo/deny.exceptions.toml", ".config/deny.exceptions.toml"):
                with self.subTest(str((folder / name).relative_to(workspace.top))):
                    (folder / name).parent.mkdir(exist_ok=True)
                    (folder / name).write_text(f'exceptions = [{{ crate = "gpl-dep@1.0.0", allow = ["{GPL}"] }}]\n')
                    self.assert_fails(workspace.check(), "a second file", str(folder / name), "delete the file")
                    (folder / name).unlink()

    def test_a_missing_deny_toml_fails(self) -> None:
        result = self.workspace(deny=None).check()
        self.assert_fails(result, "there is no file", "deny.toml", "restore")

    def test_a_deny_toml_that_is_not_toml_fails(self) -> None:
        result = self.workspace(deny="[licenses\n").check()
        self.assert_fails(result, "deny.toml is not valid TOML", "correct")

    def test_a_deny_toml_with_no_licenses_table_fails(self) -> None:
        result = self.workspace(deny="[graph]\nall-features = true\n").check()
        self.assert_fails(result, "has no [licenses] table")

    def test_a_deny_toml_that_is_not_utf8_fails_with_a_sentence(self) -> None:
        workspace = self.workspace()
        (workspace.root / "deny.toml").write_bytes(b"\xff\xfe" + policy().encode("utf-8"))
        self.assert_fails(workspace.check(), "deny.toml")


class TheReportOfCargoDeny(FixtureCase):
    """The script shows the report of cargo-deny as it is, and then explains the errors in it."""

    REJECTED = "  - error[rejected]: a crate has a licence"
    NOT_NEEDED = "  - error[license-exception-not-encountered]: an exception in"
    NO_LICENCE = "  - error[unlicensed]: a crate states no licence"

    def report_and_message(self, result: Result) -> tuple[str, str]:
        """What cargo-deny wrote, and what the script says after it."""
        report, found, message = result.output.partition("Licence check failed:")
        self.assertTrue(found, result)
        return report, message

    def test_after_a_rejected_licence_the_message_explains_the_rejection_and_nothing_else(self) -> None:
        result = self.workspace(Crate("gpl-dep", GPL)).check()
        self.assert_fails(result, "cargo-deny rejected a licence. Its report is above.")
        report, message = self.report_and_message(result)
        for line in ("error[rejected]: failed to satisfy license requirements", f'license = "{GPL}"', "licenses FAILED"):
            self.assertIn(line, report)
        self.assertIn(self.REJECTED, message)
        self.assertNotIn("license-exception-not-encountered", result.output)
        self.assertNotIn("unlicensed", result.output)

    def test_after_an_unused_exception_the_message_explains_that_and_nothing_else(self) -> None:
        result = self.workspace(deny=MplAndTheNotices.ALLOWED).check()
        self.assert_fails(result, "cargo-deny found an exception that no crate needs. Its report is above.")
        report, message = self.report_and_message(result)
        for line in ("error[license-exception-not-encountered]: license exception was not encountered", "mpl-dep@1.0.0"):
            self.assertIn(line, report)
        self.assertIn(self.NOT_NEEDED, message)
        self.assertNotIn("error[rejected]", result.output)
        self.assertNotIn("rejected a licence", result.output)
        self.assertNotIn("unlicensed", result.output)

    def test_each_kind_of_error_is_explained_once_and_a_long_report_comes_through_whole(self) -> None:
        # 200 rejected crates make a report that is longer than a pipe holds at one time.
        crates = [Crate(f"gpl-{number:03}", GPL) for number in range(200)]
        result = self.workspace(*crates, Crate("no-licence", None), deny=MplAndTheNotices.ALLOWED).check()
        self.assert_fails(result)
        report, message = self.report_and_message(result)
        self.assertEqual(report.count("error[rejected]: failed to satisfy license requirements"), len(crates))
        self.assertEqual([crate.name for crate in crates if f"{crate.folder}/Cargo.toml:" not in report], [])
        for line in (self.REJECTED, self.NOT_NEEDED, self.NO_LICENCE):
            self.assertEqual(message.count(line), 1, line)

    def test_at_a_terminal_the_report_has_its_colours_and_the_message_is_the_same(self) -> None:
        # The script asks cargo-deny for colours only when a person watches, and must still
        # find the errors between the colour codes.
        result = self.workspace(Crate("gpl-dep", GPL)).check_at_a_terminal()
        self.assert_fails(result, "cargo-deny rejected a licence. Its report is above.")
        report, message = self.report_and_message(result)
        self.assertIn("\x1b[", report)
        self.assertIn(self.REJECTED, message)
        self.assertNotIn("license-exception-not-encountered", result.output)


class TheLockFile(FixtureCase):
    """The check reads the exact versions from Cargo.lock, so the file must be there and current."""

    def test_a_missing_cargo_lock_fails(self) -> None:
        workspace = self.workspace()
        (workspace.root / "Cargo.lock").unlink()
        self.assert_fails(workspace.check(), "there is no file", "Cargo.lock", "cargo generate-lockfile")

    def test_a_cargo_lock_from_before_a_dependency_was_added_fails(self) -> None:
        late = Crate("gpl-dep", GPL, use="none")
        workspace = self.workspace(late)
        added = f'[dependencies]\ngpl-dep = {{ path = "{workspace.top / "vendor" / late.folder}" }}\n'
        workspace.write("app/Cargo.toml", workspace.read("app/Cargo.toml").replace("[dependencies]\n", added, 1))
        self.assert_fails(workspace.check(), "cargo-deny could not run the check", "Cargo.lock is out of date")


class TheScriptAndTheGate(FixtureCase):
    """How the script is run, and what stands around it."""

    def test_the_gate_runs_the_licence_check_and_then_this_self_test(self) -> None:
        self.assertIsNotNone(GATE_CHECK, "scripts/lint.sh must run `python3 scripts/check_licences.py`")
        self_test = re.search(r"^python3 .*scripts/tests/test_check_licences\.py$", GATE, re.MULTILINE)
        self.assertIsNotNone(self_test, "scripts/lint.sh must run this self-test")
        self.assertLess(GATE_CHECK.start(), self_test.start())

    def test_every_cargo_manifest_of_the_repository_is_in_the_workspace_that_the_gate_checks(self) -> None:
        # The gate checks the root workspace. A crate outside it would go unchecked.
        found = set()
        for folder, folders, files in os.walk(REPO):
            folders[:] = [name for name in folders if name not in {".git", "target", "node_modules"}]
            if "Cargo.toml" in files:
                found.add(Path(folder, "Cargo.toml"))
        command = ["cargo", "metadata", "--no-deps", "--offline", "--format-version", "1"]
        metadata = subprocess.run(command, cwd=REPO, check=True, capture_output=True, text=True)
        members = {Path(package["manifest_path"]) for package in json.loads(metadata.stdout)["packages"]}
        outside = sorted(str(path.relative_to(REPO)) for path in found - members - {REPO / "Cargo.toml"})
        self.assertEqual(outside, [], "the licence check does not cover these manifests")

    def test_a_relative_manifest_dir_is_taken_from_the_current_folder(self) -> None:
        workspace = self.workspace(deny=None)
        result = workspace.check(manifest_dir="ws", cwd=workspace.top)
        self.assert_fails(result, f"there is no file {workspace.root / 'deny.toml'}")

    def test_a_manifest_dir_that_is_not_a_workspace_fails(self) -> None:
        workspace = self.workspace()
        self.assert_fails(workspace.check(manifest_dir=str(workspace.root / "missing")), "is not a folder")
        self.assert_fails(workspace.check(manifest_dir=str(workspace.top)), "there is no file")

    def test_an_unknown_option_fails_with_exit_code_1(self) -> None:
        self.assert_fails(self.workspace().check("--no-such-option"), "unrecognized arguments")

    def test_a_python_older_than_3_11_gets_one_sentence_and_no_traceback(self) -> None:
        try:
            probe = [OLD_PYTHON, "-c", "import sys; sys.exit(0 if sys.version_info < (3, 11) else 3)"]
            old = subprocess.run(probe, capture_output=True, timeout=20).returncode == 0
        except (OSError, subprocess.TimeoutExpired):
            old = False
        if not old:
            self.skipTest(f"{OLD_PYTHON} is not a Python older than 3.11")
        command = [OLD_PYTHON, *PYTHON_OPTIONS, "scripts/check_licences.py"]
        done = subprocess.run(command, cwd=REPO, capture_output=True, text=True, check=False)
        self.assertEqual(done.returncode, 1, done)
        self.assertEqual(done.stdout, "")
        sentence = r"scripts/check_licences\.py needs Python 3\.11 or newer and this is Python 3\.\d+, [^\n]*\.\n"
        self.assertRegex(done.stderr, r"\A" + sentence + r"\Z")

    def test_write_notices_fails_with_a_sentence_when_the_file_cannot_be_written(self) -> None:
        # The file is a link into a folder that does not exist, so no user can write it.
        workspace = self.workspace(mpl_crate(), deny=MplAndTheNotices.ALLOWED, notices=None)
        os.symlink(workspace.top / "no-such-folder" / NOTICES, workspace.root / NOTICES)
        self.assert_fails(workspace.write_notices(), NOTICES)

    def test_a_cargo_alias_cannot_stand_in_for_cargo_deny(self) -> None:
        # .cargo/config.toml of a repository can name a program of its own as `cargo deny`.
        # This one answers `--version` as the pinned cargo-deny does, and passes everything.
        workspace = self.workspace(Crate("gpl-dep", GPL))
        pinned = re.search(r'^CARGO_DENY_VERSION="([^"]+)"$', GATE, re.MULTILINE)[1]
        fake = workspace.top / "fake"
        (fake / "src").mkdir(parents=True)
        (fake / "Cargo.toml").write_text('[package]\nname = "fake"\nversion = "0.1.0"\nedition = "2021"\n\n[workspace]\n')
        (fake / "src" / "main.rs").write_text(
            'fn main() {\n    let version = std::env::args().any(|word| word == "--version");\n'
            f'    println!("{{}}", if version {{ "cargo-deny {pinned}" }} else {{ "licenses ok" }});\n}}\n'
        )
        alias = f'[alias]\ndeny = ["run", "--quiet", "--offline", "--manifest-path", "{fake / "Cargo.toml"}", "--"]\n'
        workspace.write(".cargo/config.toml", alias)
        self.assert_fails(workspace.check())

    def test_a_file_beside_the_script_cannot_stand_in_for_the_standard_library(self) -> None:
        # Python looks for a module in the folder of the script first. So a file such as
        # scripts/tomllib.py would run in place of the real module, and could end the check
        # with exit code 0. The copy below stands for scripts/ with such a file in it.
        workspace = self.workspace(Crate("gpl-dep", GPL))
        scripts = workspace.top / "scripts"
        scripts.mkdir()
        for name in ("check_licences.py", "lint.sh"):
            shutil.copy(REPO / "scripts" / name, scripts / name)
        (scripts / "tomllib.py").write_text("raise SystemExit(0)\n")
        self.assert_fails(workspace.check(script=scripts / "check_licences.py"), "error[rejected]")

    def test_the_file_run_by_its_first_line_keeps_to_the_standard_library_too(self) -> None:
        # `./scripts/check_licences.py` must do what `python3 -I scripts/check_licences.py` does.
        # The first line of the file says so, and this proves that `env` reads it on this system.
        workspace = self.workspace(Crate("gpl-dep", GPL))
        (workspace.top / "tomllib.py").write_text("raise SystemExit(0)\n")
        environment = {**ENVIRONMENT, "PYTHONPATH": str(workspace.top)}
        command = [str(SCRIPT), "--manifest-dir", str(workspace.root)]
        done = subprocess.run(command, cwd=REPO, env=environment, check=False, capture_output=True, text=True)
        self.assert_fails(Result(done), "error[rejected]")


# Part 4: run the tests at the same time.


class Recorder:
    """Stands in for the test result while one test runs, and keeps what the test reports."""

    failfast = False

    def __init__(self) -> None:
        self.calls: list[tuple[str, tuple]] = []

    def __getattr__(self, name: str):
        if not name.startswith(("add", "start", "stop")):
            raise AttributeError(name)
        return lambda *arguments: self.calls.append((name, arguments))


class AtTheSameTime(unittest.TestSuite):
    """Runs its tests at the same time, and reports them one after the other as unittest does.

    Almost all the time of a test goes to cargo and cargo-deny, so threads are enough. Each
    test has its own fixture, so the tests do not disturb each other.
    """

    def run(self, result, debug=False):
        def run_one(test: unittest.TestCase) -> Recorder:
            recorder = Recorder()
            test.run(recorder)
            return recorder

        workers = min(8, os.cpu_count() or 2)
        with concurrent.futures.ThreadPoolExecutor(max_workers=workers) as pool:
            for recorder in pool.map(run_one, list(self)):
                for name, arguments in recorder.calls:
                    getattr(result, name)(*arguments)
        return result


def load_tests(loader, tests, pattern):
    """unittest calls this. It puts every test into one suite that runs them at the same time."""
    together = AtTheSameTime()

    def add(suite) -> None:
        for item in suite:
            if isinstance(item, unittest.TestSuite):
                add(item)
            else:
                together.addTest(item)

    add(tests)
    return together


if __name__ == "__main__":
    unittest.main()
