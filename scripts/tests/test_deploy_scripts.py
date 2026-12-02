#!/usr/bin/env python3
"""The self-test of the two shell scripts of an install: deploy/build.sh and scripts/test-install.sh.

It runs each script for what it does before it builds or installs anything: its help, which is
the whole comment at its top, and the install test's check of Docker Compose, against a made-up
`docker` program that answers only `docker compose version --short` and `docker buildx version`.

    python3 -I scripts/tests/test_deploy_scripts.py              run every test
    python3 -I scripts/tests/test_deploy_scripts.py -k compose   run the tests with that word
    python3 -I scripts/tests/test_deploy_scripts.py -v           name each test

It needs Python 3.11 or newer and bash. The tests of the install test's checks are skipped as
root, which the install test refuses before it checks anything else.
"""

from __future__ import annotations

import sys

# The same guard as in the gate's other self-tests, for a run by hand with an old Python.
if sys.version_info < (3, 11):
    sys.stderr.write(
        "scripts/tests/test_deploy_scripts.py needs Python 3.11 or newer and this is Python %d.%d, "
        "so install a newer Python (on macOS: brew install python) and run it again.\n"
        % sys.version_info[:2]
    )
    sys.exit(1)

import os
import re
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
BUILD = REPO / "deploy" / "build.sh"
TEST_INSTALL = REPO / "scripts" / "test-install.sh"
CHECKS = REPO / "crates" / "observatory-cli" / "src" / "checks.rs"

# What the install test says when the check of Docker Compose has passed and the made-up docker
# does not answer `docker version`: the next check, which shows that the one before it passed.
PASSED = "Docker is not running, or this user may not use it"


def comment_at_the_top(script: Path) -> str:
    """The comment at the top of `script`, after its first line, without its marks."""
    lines = []
    for line in script.read_text(encoding="utf-8").splitlines()[1:]:
        if not line.startswith("#"):
            break
        lines.append(re.sub(r"^# ?", "", line))
    return "\n".join(lines) + "\n"


def oldest_compose() -> str:
    """The oldest Docker Compose that the install takes, as checks.rs writes it."""
    found = re.search(r"^pub const OLDEST_COMPOSE: \[u32; 3\] = \[(\d+), (\d+), (\d+)\];$", CHECKS.read_text(), re.M)
    assert found, "checks.rs holds OLDEST_COMPOSE on one line"
    return ".".join(found.groups())


class HelpTest(unittest.TestCase):
    def help_of(self, script: Path) -> str:
        ran = subprocess.run([str(script), "--help"], capture_output=True, text=True, check=False, cwd=REPO)
        self.assertEqual(ran.returncode, 0, ran.stderr)
        return ran.stdout

    def test_build_prints_its_whole_comment_with_the_list_of_what_it_writes(self) -> None:
        shown = self.help_of(BUILD)
        self.assertEqual(shown, comment_at_the_top(BUILD))
        self.assertIn("The script writes:\n\n  - target/deploy/observatory-linux-x86_64", shown)
        self.assertIn("target/deploy/SHA256SUMS", shown)

    def test_the_install_test_prints_its_whole_comment_with_its_steps(self) -> None:
        shown = self.help_of(TEST_INSTALL)
        self.assertEqual(shown, comment_at_the_top(TEST_INSTALL))
        self.assertIn("The steps:\n\n 1. deploy/build.sh builds", shown)
        self.assertIn(" 8. With --browser-test: scripts/browser_test.py drives a real Chromium", shown)
        self.assertIn(" 9. The trial is taken down", shown)
        self.assertIn("[--browser-test] [--browser auto|docker|<PATH>]", shown)


@unittest.skipIf(os.geteuid() == 0, "the install test refuses root before it checks anything else")
class BrowserCheckTest(unittest.TestCase):
    def run_test_install(self, *options: str) -> subprocess.CompletedProcess[str]:
        return subprocess.run([str(TEST_INSTALL), "--skip-build", *options], capture_output=True, text=True, check=False, cwd=REPO)

    def test_a_browser_that_is_no_file_is_refused_before_anything_is_built_or_installed(self) -> None:
        ran = self.run_test_install("--browser", "/no/such/browser")
        self.assertEqual(ran.returncode, 1)
        self.assertEqual(ran.stderr, "error: --browser names /no/such/browser, which is no file; name a Chrome or Chromium program.\n")
        self.assertEqual(ran.stdout, "")

    def test_browser_needs_a_value_and_an_unknown_option_names_the_two_new_ones(self) -> None:
        ran = self.run_test_install("--browser")
        self.assertEqual(ran.returncode, 1)
        self.assertIn("--browser needs a value: auto, docker, or the path of a Chrome or Chromium.", ran.stderr)
        ran = self.run_test_install("--browsers")
        self.assertEqual(ran.returncode, 1)
        self.assertIn("its options are --skip-build, --keep, --keep-volumes, --port, --browser-test and --browser.", ran.stderr)


@unittest.skipIf(os.geteuid() == 0, "the install test refuses root before it checks Docker Compose")
class ComposeCheckTest(unittest.TestCase):
    def setUp(self) -> None:
        self.folder = Path(tempfile.mkdtemp(prefix="deploy-scripts-test-"))
        self.addCleanup(shutil.rmtree, self.folder)
        docker = self.folder / "docker"
        docker.write_text(
            "#!/bin/sh\n"
            'if [ "$1 $2 $3" = "compose version --short" ]; then\n'
            '  [ -n "$FAKE_COMPOSE" ] || { echo "docker: unknown command: docker compose" >&2; exit 1; }\n'
            '  echo "$FAKE_COMPOSE"; exit 0\n'
            "fi\n"
            '[ "$1 $2" = "buildx version" ] && exit 0\n'
            "exit 1\n",
            encoding="utf-8",
        )
        docker.chmod(0o755)

    def run_with_compose(self, version: str | None) -> subprocess.CompletedProcess[str]:
        environment = {**os.environ, "PATH": f"{self.folder}{os.pathsep}{os.environ.get('PATH', '')}"}
        environment.pop("FAKE_COMPOSE", None)
        if version is not None:
            environment["FAKE_COMPOSE"] = version
        return subprocess.run(
            [str(TEST_INSTALL), "--skip-build"], capture_output=True, text=True, check=False, cwd=REPO, env=environment
        )

    def test_a_compose_as_new_as_the_install_needs_passes(self) -> None:
        oldest = oldest_compose()
        for version in (oldest, f"v{oldest}", "2.40.3-desktop.1", "5.5.1", "v2.21", "3"):
            ran = self.run_with_compose(version)
            self.assertEqual(ran.returncode, 1, version)
            self.assertIn(PASSED, ran.stderr, version)

    def test_an_older_compose_is_refused_with_the_version_that_the_install_needs(self) -> None:
        oldest = oldest_compose()
        major, minor, patch = (int(part) for part in oldest.split("."))
        older = [f"{major}.{minor}.{patch - 1}" if patch else f"{major}.{minor - 1}.99", f"v{major}.{minor}", "1.29.2"]
        for version in older:
            ran = self.run_with_compose(version)
            self.assertEqual(ran.returncode, 1, version)
            self.assertIn(
                f"Docker Compose {version} is too old for the install, which needs version {oldest} or newer", ran.stderr
            )

    def test_without_the_plugin_or_with_a_version_it_cannot_read_the_test_says_so(self) -> None:
        ran = self.run_with_compose(None)
        self.assertIn(f"the install test needs Docker's Compose plugin, version {oldest_compose()} or newer", ran.stderr)
        ran = self.run_with_compose("dev")
        self.assertIn("Docker Compose gave a version that the install cannot read (dev)", ran.stderr)


if __name__ == "__main__":
    unittest.main()
