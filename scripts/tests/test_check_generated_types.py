#!/usr/bin/env python3
"""The self-test of scripts/check_generated_types.py. The gate (scripts/lint.sh) runs it.

Each test builds a tiny cargo workspace in a temporary folder outside the repository. Its one
crate has one test, named as the tests of `ts-rs` are, that plays the generator: it copies the
files of the workspace's folder `source/` into the folder that `TS_RS_EXPORT_DIR` names, as the
real tests write the types there, and into `target/typescript/` without it. The folder
`app/api/generated/` holds what the app keeps. Then the test runs the real
scripts/check_generated_types.py on the workspace with `--manifest-dir`, as the gate runs it on
the repository, and looks at what it says and what it leaves on disk. Each run gets its own
folder for temporary files, so a test sees whether the script leaves anything behind.

Two tests run the real tests of the repository's crates, which the gate has built by then.

Nothing is downloaded: the crate depends on nothing. No test uses what another test left.

    python3 scripts/tests/test_check_generated_types.py              run every test
    python3 scripts/tests/test_check_generated_types.py -k missing   run the tests with that word
    python3 scripts/tests/test_check_generated_types.py -v           name each test as it is reported

It needs Python 3.11 or newer and cargo.
"""

from __future__ import annotations

import sys

# The same guard as in scripts/check_generated_types.py, for a run by hand with an old Python.
if sys.version_info < (3, 11):
    sys.stderr.write(
        "scripts/tests/test_check_generated_types.py needs Python 3.11 or newer and this is Python "
        "%d.%d, so install a newer Python (on macOS: brew install python) and run it again.\n"
        % sys.version_info[:2]
    )
    sys.exit(1)

import concurrent.futures
import json
import os
import re
import shlex
import shutil
import subprocess
import tempfile
import time
import tomllib
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
SCRIPT = REPO / "scripts" / "check_generated_types.py"
GATE = (REPO / "scripts" / "lint.sh").read_text(encoding="utf-8")
OLD_PYTHON = "/usr/bin/python3"  # on macOS this is Python 3.9
KEPT = Path("app") / "api" / "generated"
WRITTEN = Path("target") / "typescript"

# The line of the gate that runs the check, and the options it gives python3. The tests give
# python3 the same options, so they run the script exactly as the gate does.
GATE_CHECK = re.search(r"^python3 (.*?)\s*scripts/check_generated_types\.py$", GATE, re.MULTILINE)
PYTHON_OPTIONS = shlex.split(GATE_CHECK[1]) if GATE_CHECK else []

# The fixtures are outside the repository, so rust-toolchain.toml does not reach them. This makes
# cargo use the pinned toolchain there too. Each fixture builds in its own target folder, so the
# fixtures build at the same time without waiting for each other's lock.
TOOLCHAIN = tomllib.loads((REPO / "rust-toolchain.toml").read_text(encoding="utf-8"))["toolchain"]
ENVIRONMENT = {
    **{name: value for name, value in os.environ.items() if name != "CARGO_TARGET_DIR"},
    "RUSTUP_TOOLCHAIN": TOOLCHAIN["channel"],
}

# The generator of a fixture. It copies source/ into the folder TS_RS_EXPORT_DIR names, or else
# into target/typescript/ beside the workspace's Cargo.toml. A file `control/fail` makes it
# panic; a file `control/env` makes it also write the value of TS_RS_LARGE_INT, which the real
# `ts-rs` reads, into `env.txt`; a file `control/slow` makes it take a second, so that two runs
# overlap.
GENERATOR = r'''
#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    #[test]
    fn TEST_NAME() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        if root.join("control/fail").exists() {
            panic!("the generator was told to fail");
        }
        if root.join("control/slow").exists() {
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
        let given = std::env::var("TS_RS_EXPORT_DIR").unwrap_or_else(|_| "unset".to_owned());
        if root.join("control/log").exists() {
            use std::io::Write;
            let mut log = std::fs::OpenOptions::new().append(true).create(true).open(root.join("control/folders.log")).unwrap();
            writeln!(log, "{given}").unwrap();
        }
        let out = std::env::var_os("TS_RS_EXPORT_DIR").map(PathBuf::from).unwrap_or_else(|| root.join("target/typescript"));
        std::fs::create_dir_all(&out).unwrap();
        for entry in std::fs::read_dir(root.join("source")).unwrap() {
            let entry = entry.unwrap();
            std::fs::copy(entry.path(), out.join(entry.file_name())).unwrap();
        }
        if root.join("control/env").exists() {
            let value = std::env::var("TS_RS_LARGE_INT").unwrap_or_else(|_| "unset".to_owned());
            std::fs::write(out.join("env.txt"), value).unwrap();
        }
    }
}
'''

ERROR_CODE = 'export type ErrorCode = "not_found" | "internal";\n'
ERROR_BODY = 'import type { ErrorCode } from "./ErrorCode";\n\nexport type ErrorBody = { error: { code: ErrorCode } };\n'
TYPES = {"ErrorCode.ts": ERROR_CODE, "ErrorBody.ts": ERROR_BODY}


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

    def write(self, name: str | Path, text: str | bytes) -> Path:
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        if isinstance(text, bytes):
            path.write_bytes(text)
        else:
            path.write_text(text, encoding="utf-8")
        return path

    def kept(self) -> dict[str, bytes]:
        """The entries the app keeps, by name: a file's bytes, or `None` for anything else."""
        folder = self.root / KEPT
        if not folder.is_dir():
            return {}
        return {p.name: (p.read_bytes() if p.is_file() and not p.is_symlink() else None) for p in folder.iterdir()}

    @property
    def temporary(self) -> Path:
        """The folder for temporary files that the script gets, as TMPDIR, in this fixture."""
        return self.top / "tmp"

    def check(self, *options: str, environment: dict[str, str] | None = None, script: Path = SCRIPT) -> Result:
        """Run the script on this workspace, as the gate runs it on the repository."""
        command = [sys.executable, *PYTHON_OPTIONS, str(script), "--manifest-dir", str(self.root), *options]
        self.temporary.mkdir(exist_ok=True)
        given = {**(environment or ENVIRONMENT), "TMPDIR": str(self.temporary)}
        done = subprocess.run(command, cwd=REPO, env=given, check=False, capture_output=True, text=True)
        return Result(done)


def build(top: Path, made: dict[str, str], kept: dict[str, str] | None, test_name: str) -> Workspace:
    """Write a fixture: the workspace, what its generator makes, and what the app keeps."""
    workspace = Workspace(top.resolve())
    workspace.write("Cargo.toml", '[workspace]\nresolver = "3"\nmembers = ["gen"]\n')
    workspace.write("gen/Cargo.toml", '[package]\nname = "gen"\nversion = "0.1.0"\nedition = "2021"\npublish = false\n')
    workspace.write("gen/src/lib.rs", GENERATOR.replace("TEST_NAME", test_name))
    (workspace.root / "source").mkdir()
    for name, text in made.items():
        workspace.write(Path("source") / name, text)
    if kept is not None:
        (workspace.root / KEPT).mkdir(parents=True)
        for name, text in kept.items():
            workspace.write(KEPT / name, text)
    subprocess.run(
        ["cargo", "generate-lockfile", "--offline"],
        cwd=workspace.root, env=ENVIRONMENT, check=True, capture_output=True, text=True,
    )
    return workspace


class FixtureCase(unittest.TestCase):
    """The helper that builds a fixture from a short description, and the two assertions."""

    def workspace(
        self,
        made: dict[str, str] | None = None,
        kept: dict[str, str] | None | str = "same",
        test_name: str = "export_bindings_fixture",
    ) -> Workspace:
        """A workspace whose generator makes `made` (by default TYPES) and whose app keeps `kept`.

        `kept` defaults to the same files, which the check must pass. None leaves the folder out.
        """
        top = tempfile.TemporaryDirectory(prefix="generated-types-check-")
        self.addCleanup(top.cleanup)
        made = TYPES if made is None else made
        return build(Path(top.name), made, made if kept == "same" else kept, test_name)

    def assert_passes(self, result: Result) -> None:
        self.assertEqual(result.code, 0, f"the check must pass: {result}")
        self.assertIn("The generated types are current", result.output)

    def assert_fails(self, result: Result, *parts: str) -> None:
        """The check must fail with exit code 1 and no traceback, and say each of the parts."""
        self.assertEqual(result.code, 1, f"the check must fail with exit code 1: {result}")
        self.assertNotIn("Traceback", result.output, "a failure must be a sentence, not a traceback")
        self.assertNotIn("The generated types are current", result.output)
        for part in parts:
            self.assertIn(part, result.output)


class TheComparison(FixtureCase):
    """The app must keep exactly the files the generator makes, byte for byte."""

    FIX = "--write"

    def test_types_that_match_pass(self) -> None:
        result = self.workspace().check()
        self.assert_passes(result)
        self.assertIn("holds the 2 files the Rust types give", result.output)

    def test_a_file_edited_by_hand_fails_and_write_puts_it_right(self) -> None:
        edits = {
            "another type": ERROR_CODE.replace('"internal"', '"internal" | "teapot"').encode(),
            "Windows line ends": ERROR_CODE.replace("\n", "\r\n").encode(),
            "no final newline": ERROR_CODE.removesuffix("\n").encode(),
            "a byte that is not UTF-8": ERROR_CODE.encode() + b"\xff\n",
        }
        for name, text in edits.items():
            with self.subTest(name):
                workspace = self.workspace()
                workspace.write(KEPT / "ErrorCode.ts", text)
                result = workspace.check()
                self.assert_fails(result, "app/api/generated is out of date", "1 file differ", "ErrorCode.ts (in the app)", self.FIX)
                self.assert_passes(workspace.check("--write"))
                self.assertEqual(workspace.kept()["ErrorCode.ts"], ERROR_CODE.encode())
                self.assert_passes(workspace.check())

    def test_the_difference_shows_what_the_rust_types_give(self) -> None:
        workspace = self.workspace(kept={**TYPES, "ErrorCode.ts": 'export type ErrorCode = "not_found";\n'})
        result = workspace.check()
        self.assert_fails(result, '-export type ErrorCode = "not_found";', '+export type ErrorCode = "not_found" | "internal";')

    def test_a_missing_file_fails_and_write_adds_it(self) -> None:
        workspace = self.workspace(kept={"ErrorCode.ts": ERROR_CODE})
        self.assert_fails(workspace.check(), "out of date", "missing: ", "ErrorBody.ts", self.FIX)
        self.assert_passes(workspace.check("--write"))
        self.assertEqual(workspace.kept(), {name: text.encode() for name, text in TYPES.items()})

    def test_a_file_the_tests_no_longer_make_fails_and_write_removes_it(self) -> None:
        workspace = self.workspace(kept={**TYPES, "Gone.ts": "export type Gone = string;\n"})
        self.assert_fails(workspace.check(), "not made by the tests: ", "Gone.ts", self.FIX)
        written = workspace.check("--write")
        self.assert_passes(written)
        self.assertIn("Gone.ts, which no Rust type gives any more", written.output)
        self.assertNotIn("Gone.ts", workspace.kept())

    def test_anything_else_in_the_folder_fails_and_write_removes_it(self) -> None:
        for name in ("README.md", "a folder", "a link"):
            with self.subTest(name):
                workspace = self.workspace()
                extra = workspace.root / KEPT / name
                if name == "a folder":
                    (extra / "inside.ts").parent.mkdir()
                    (extra / "inside.ts").write_text("export type Inside = string;\n")
                elif name == "a link":
                    os.symlink(workspace.root / "source" / "ErrorCode.ts", extra)
                else:
                    extra.write_text("Notes\n")
                self.assert_fails(workspace.check(), "not made by the tests: ", name)
                self.assert_passes(workspace.check("--write"))
                self.assertEqual(sorted(workspace.kept()), sorted(TYPES))
                self.assertTrue((workspace.root / "source" / "ErrorCode.ts").is_file(), "a link's target is not ours")

    def test_a_file_whose_name_the_tests_make_but_that_is_no_plain_file_fails(self) -> None:
        workspace = self.workspace(kept={"ErrorBody.ts": ERROR_BODY})
        os.symlink(workspace.root / "source" / "ErrorCode.ts", workspace.root / KEPT / "ErrorCode.ts")
        self.assert_fails(workspace.check(), "not a plain file: ", "ErrorCode.ts")
        self.assert_passes(workspace.check("--write"))
        self.assertEqual(workspace.kept(), {name: text.encode() for name, text in TYPES.items()})

    def test_a_missing_folder_fails_and_write_makes_it(self) -> None:
        workspace = self.workspace(kept=None)
        self.assert_fails(workspace.check(), "app/api/generated is missing", "missing: ", self.FIX)
        self.assert_passes(workspace.check("--write"))
        self.assertEqual(sorted(workspace.kept()), sorted(TYPES))

    def test_a_link_in_place_of_the_folder_counts_as_missing_and_write_leaves_its_target_alone(self) -> None:
        workspace = self.workspace(kept=None)
        elsewhere = workspace.top / "elsewhere"
        elsewhere.mkdir()
        for name, text in TYPES.items():
            (elsewhere / name).write_text(text)
        (workspace.root / KEPT).parent.mkdir(parents=True)
        os.symlink(elsewhere, workspace.root / KEPT)
        self.assert_fails(workspace.check(), "app/api/generated is missing")
        self.assert_passes(workspace.check("--write"))
        self.assertFalse((workspace.root / KEPT).is_symlink())
        self.assertEqual(sorted(p.name for p in elsewhere.iterdir()), sorted(TYPES))

    def test_write_on_current_types_writes_nothing(self) -> None:
        workspace = self.workspace()
        before = {p.name: p.stat().st_mtime_ns for p in (workspace.root / KEPT).iterdir()}
        result = workspace.check("--write")
        self.assert_passes(result)
        self.assertIn("is already up to date. Nothing was written.", result.output)
        self.assertEqual({p.name: p.stat().st_mtime_ns for p in (workspace.root / KEPT).iterdir()}, before)


class TheGenerator(FixtureCase):
    """The check runs the tests that write the types, on an empty folder, with fixed settings."""

    def test_a_generator_that_fails_gives_a_sentence(self) -> None:
        workspace = self.workspace()
        workspace.write("control/fail", "")
        result = workspace.check()
        self.assert_fails(result, "the tests that write the types failed", "the generator was told to fail", "Cargo's message is above")
        self.assert_fails(workspace.check("--write"), "the tests that write the types failed")
        self.assertEqual(sorted(workspace.kept()), sorted(TYPES), "a failed run must leave the app's files as they were")

    def test_rust_that_does_not_compile_gives_a_sentence(self) -> None:
        workspace = self.workspace()
        workspace.write("gen/src/lib.rs", "fn broken( {}\n")
        self.assert_fails(workspace.check(), "the tests that write the types failed", "does not compile")

    def test_no_test_that_writes_the_types_gives_a_sentence(self) -> None:
        result = self.workspace(test_name="writes_the_types").check()
        self.assert_fails(result, "the tests wrote no file into", "export_bindings_", "typescript", "TS_RS_EXPORT_DIR")

    def test_a_file_that_a_plain_cargo_test_left_does_not_count(self) -> None:
        # A plain `cargo test` writes into target/typescript/, where a type that has gone leaves its
        # file. Each run of the check writes into a new folder of its own instead.
        workspace = self.workspace()
        workspace.write(WRITTEN / "Gone.ts", "export type Gone = string;\n")
        self.assert_passes(workspace.check())

    def test_two_runs_at_the_same_time_both_pass(self) -> None:
        # Two runs of the gate, or the gate and a run by hand, overlap. Each writes into a folder of
        # its own, so neither empties nor reads the other's files.
        # Many files make the time in which one run could empty or read the other's folder long.
        many = {**TYPES, **{f"Type{number:03}.ts": f"export type Type{number:03} = string;\n" for number in range(300)}}
        workspace = self.workspace(made=many)
        workspace.write("control/slow", "")
        workspace.write(WRITTEN / "Gone.ts", "export type Gone = string;\n")
        self.assert_passes(workspace.check())  # builds the fixture once, so the runs below overlap in their tests

        def staggered(number: int) -> Result:
            # Starts a quarter of a second apart: one run begins while another writes or compares.
            time.sleep(number / 4)
            return workspace.check()

        workspace.write("control/log", "")
        with concurrent.futures.ThreadPoolExecutor(max_workers=8) as pool:
            results = list(pool.map(staggered, range(8)))
        for result in results:
            self.assert_passes(result)
        # What makes the runs safe together: each gave its tests a new folder of its own, outside the
        # target folder, and removed it afterwards.
        folders = (workspace.root / "control" / "folders.log").read_text().split()
        self.assertEqual(len(folders), 8)
        self.assertEqual(len(set(folders)), 8, f"the runs shared a folder: {folders}")
        for folder in folders:
            self.assertTrue(Path(folder).is_absolute(), folder)
            self.assertNotIn(str(workspace.root), folder)
            self.assertFalse(Path(folder).exists(), f"{folder} was left behind")

    def test_a_run_leaves_no_folder_behind_when_it_passes_or_fails(self) -> None:
        workspace = self.workspace()
        self.assert_passes(workspace.check())
        self.assertEqual(list(workspace.temporary.iterdir()), [])
        workspace.write(KEPT / "ErrorCode.ts", "edited\n")
        self.assert_fails(workspace.check(), "out of date")
        self.assertEqual(list(workspace.temporary.iterdir()), [])
        workspace.write("control/fail", "")
        self.assert_fails(workspace.check(), "the tests that write the types failed")
        self.assertEqual(list(workspace.temporary.iterdir()), [])

    def test_the_ts_rs_settings_of_the_environment_do_not_change_the_files(self) -> None:
        # ts-rs reads TS_RS_LARGE_INT, TS_RS_IMPORT_EXTENSION and TS_RS_EXPORT_DIR. The same Rust
        # types must give the same files whatever the caller's environment holds, and a caller's
        # TS_RS_EXPORT_DIR does not send the files elsewhere.
        workspace = self.workspace(kept={**TYPES, "env.txt": "unset"})
        workspace.write("control/env", "")
        self.assert_passes(workspace.check())
        self.assert_passes(workspace.check(environment={**ENVIRONMENT, "TS_RS_LARGE_INT": "number"}))
        elsewhere = workspace.top / "elsewhere"
        elsewhere.mkdir()
        self.assert_passes(workspace.check(environment={**ENVIRONMENT, "TS_RS_EXPORT_DIR": str(elsewhere)}))
        self.assertEqual(list(elsewhere.iterdir()), [])

    def test_an_out_of_date_cargo_lock_fails(self) -> None:
        workspace = self.workspace()
        workspace.write("dep/Cargo.toml", '[package]\nname = "dep"\nversion = "0.1.0"\nedition = "2021"\n')
        workspace.write("dep/src/lib.rs", "")
        manifest = workspace.root / "gen" / "Cargo.toml"
        manifest.write_text(manifest.read_text() + '\n[dependencies]\ndep = { path = "../dep" }\n')
        self.assert_fails(workspace.check(), "the tests that write the types failed", "Cargo.lock is out of date")


class TheScriptAndTheGate(FixtureCase):
    """How the script is run, and what stands around it."""

    def test_the_gate_runs_this_check_and_this_self_test_before_the_tests(self) -> None:
        self.assertIsNotNone(GATE_CHECK, "scripts/lint.sh must run `python3 -I scripts/check_generated_types.py`")
        self_test = re.search(r"^python3 .*scripts/tests/test_check_generated_types\.py$", GATE, re.MULTILINE)
        self.assertIsNotNone(self_test, "scripts/lint.sh must run this self-test")
        tests = re.search(r'^step "Tests"$', GATE, re.MULTILINE)
        self.assertIsNotNone(tests)
        self.assertLess(GATE_CHECK.start(), self_test.start())
        self.assertLess(self_test.start(), tests.start())

    def test_the_repository_s_tests_write_into_the_folder_ts_rs_export_dir_names(self) -> None:
        # The real tests, as the script runs them. The gate has built them by the time it runs this.
        with tempfile.TemporaryDirectory(prefix="generated-types-real-") as folder:
            environment = {name: value for name, value in os.environ.items() if not name.startswith("TS_RS_")}
            done = subprocess.run(
                ["cargo", "test", "--locked", "--workspace", "--all-features", "--lib", "--", "export_bindings_"],
                cwd=REPO, env={**environment, "TS_RS_EXPORT_DIR": folder}, check=False, capture_output=True, text=True,
            )
            self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
            self.assertEqual(sorted(p.name for p in Path(folder).iterdir()), sorted(p.name for p in (REPO / KEPT).iterdir()))

    def test_a_plain_cargo_test_of_the_repository_writes_under_its_target_folder_only(self) -> None:
        # Without TS_RS_EXPORT_DIR the tests write into `typescript/` of the build's target folder,
        # wherever CARGO_TARGET_DIR puts it, and never into a folder that git keeps.
        environment = {name: value for name, value in os.environ.items() if not name.startswith("TS_RS_")}
        metadata = subprocess.run(
            ["cargo", "metadata", "--no-deps", "--offline", "--format-version", "1"],
            cwd=REPO, env=environment, check=True, capture_output=True, text=True,
        )
        target = Path(json.loads(metadata.stdout)["target_directory"])
        before = time.time() - 1
        done = subprocess.run(
            ["cargo", "test", "--locked", "--workspace", "--all-features", "--lib", "--", "export_bindings_"],
            cwd=REPO, env=environment, check=False, capture_output=True, text=True,
        )
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        self.assertGreaterEqual((target / "typescript" / "ErrorCode.ts").stat().st_mtime, before)
        self.assertFalse((REPO / "crates" / "observatory-server" / "bindings").exists())
        status = subprocess.run(["git", "status", "--porcelain", "--", "app", "crates"], cwd=REPO, capture_output=True, text=True)
        # A git that cannot read the checkout says nothing on standard output: that is no answer.
        self.assertEqual(status.returncode, 0, status.stderr)
        self.assertNotIn("bindings", status.stdout)

    def test_a_manifest_dir_that_is_no_workspace_fails(self) -> None:
        workspace = self.workspace()
        result = subprocess.run(
            [sys.executable, *PYTHON_OPTIONS, str(SCRIPT), "--manifest-dir", str(workspace.top / "missing")],
            cwd=REPO, env=ENVIRONMENT, check=False, capture_output=True, text=True,
        )
        self.assert_fails(Result(result), "is not a folder")
        (workspace.root / "Cargo.toml").unlink()
        self.assert_fails(workspace.check(), "there is no file", "Cargo.toml")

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
        done = subprocess.run(
            [OLD_PYTHON, *PYTHON_OPTIONS, "scripts/check_generated_types.py"], cwd=REPO, capture_output=True, text=True, check=False
        )
        self.assertEqual(done.returncode, 1, done)
        self.assertEqual(done.stdout, "")
        sentence = r"scripts/check_generated_types\.py needs Python 3\.11 or newer and this is Python 3\.\d+, [^\n]*\.\n"
        self.assertRegex(done.stderr, r"\A" + sentence + r"\Z")

    def test_a_file_beside_the_script_cannot_stand_in_for_the_standard_library(self) -> None:
        # Python looks for a module in the folder of the script first. A file such as
        # scripts/subprocess.py would then run in place of the real module and could end the
        # check with exit code 0. The copy below stands for scripts/ with such a file in it.
        workspace = self.workspace(kept={"ErrorCode.ts": ERROR_CODE})
        scripts = workspace.top / "scripts"
        scripts.mkdir()
        shutil.copy(SCRIPT, scripts / SCRIPT.name)
        for module in ("subprocess", "difflib", "shutil"):
            (scripts / f"{module}.py").write_text("raise SystemExit(0)\n")
        self.assert_fails(workspace.check(script=scripts / SCRIPT.name), "out of date")


# Run the tests at the same time: almost all of their time goes to cargo, and each test has its
# own fixture, so threads are enough and the tests do not disturb each other.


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
    """Runs its tests at the same time, and reports them one after the other as unittest does."""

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
