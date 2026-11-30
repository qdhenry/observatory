#!/usr/bin/env python3
"""The self-test of scripts/check_licence_texts.py.

Each test writes a small file of licence texts and a small list of crates, as cargo tree prints
it, into a temporary folder outside the repository, and runs the real script on them with the
options the build gives it. Three tests hold the settings of cargo-about (deploy/about.toml) to the
licence policy (deny.toml) and to the crates that the programs compile, and one holds the
template and the build file to the form the script reads.

    python3 -I scripts/tests/test_check_licence_texts.py              run every test
    python3 -I scripts/tests/test_check_licence_texts.py -k fonts     run the tests with that word
    python3 -I scripts/tests/test_check_licence_texts.py -v           name each test

It needs Python 3.11 or newer. Two tests also need cargo, and are skipped without it.
"""

from __future__ import annotations

import sys

# The same guard as in scripts/check_licence_texts.py, for a run by hand with an old Python.
if sys.version_info < (3, 11):
    sys.stderr.write(
        "scripts/tests/test_check_licence_texts.py needs Python 3.11 or newer and this is "
        "Python %d.%d, so install a newer Python (on macOS: brew install python) and run it again.\n"
        % sys.version_info[:2]
    )
    sys.exit(1)

import importlib.util
import os
import shutil
import subprocess
import tempfile
import tomllib
import unittest
from pathlib import Path
from types import ModuleType

REPO = Path(__file__).resolve().parents[2]
SCRIPT = REPO / "scripts" / "check_licence_texts.py"
DOCKERFILE = REPO / "deploy" / "Dockerfile"
TEMPLATE = REPO / "deploy" / "about.hbs"
ABOUT = REPO / "deploy" / "about.toml"
POLICY = REPO / "deny.toml"
OLD_PYTHON = "/usr/bin/python3"  # on macOS this is Python 3.9

# What cargo tree prints for a small program: a crate of the workspace, crates printed again
# (`(*)`), and a procedural macro.
TREE = """\
observatory-server v0.1.0 (/build/crates/observatory-server)
axum v0.8.9
tokio v1.54.1
tokio v1.54.1 (*)
serde_derive v1.0.229 (proc-macro)
"""

# What the build writes around the texts: its own headings, which name the licences in words of
# their own. A file of headings alone must fail.
HEADINGS = {
    "Rust standard library": "Rust's standard library is under the MIT License or the Apache License 2.0.\n",
    "musl": "musl 1.2.5, the C library of the two programs, is under the MIT License.\n",
    "Fonts": "DM Sans 4.004 and DM Mono 1.000, each under the SIL Open Font License 1.1.\n",
    "NSH": "NSH 0.7.2 is under the Apache License 2.0.\n",
}

# The texts themselves, as far as the check reads them.
TEXTS = {
    "Rust standard library": "Copyright notices for The Rust Standard Library\n",
    "musl": "musl as a whole is licensed under the following standard MIT license:\n",
    "Fonts": "SIL OPEN FONT LICENSE Version 1.1\nPERMISSION & CONDITIONS\n\nSIL OPEN FONT LICENSE Version 1.1\nPERMISSION & CONDITIONS\n",
    "NSH": "                                 Apache License\nTERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION\n\nbase64-js 1.5.1\n",
}


def section(name: str, with_text: bool = True) -> str:
    return f"== {name} ==\n\n" + HEADINGS[name] + ("\n" + TEXTS[name] if with_text else "")


def others(*leaving_out: str, without_texts: tuple[str, ...] = ()) -> str:
    return "\n".join(section(name, name not in without_texts) for name in HEADINGS if name not in leaving_out)


FONTS = section("Fonts")
NSH = section("NSH")


def crates_section(*crates: str) -> str:
    """The section of the crates as deploy/about.hbs writes it, with one licence for all of them."""
    used_by = "".join(f"  {crate}\n" for crate in crates)
    return f"""\
== Rust crates ==

The Rust crates below are compiled into observatory-server, observatory, or both.

--- MIT License (MIT) ---

Used by:
{used_by}
Permission is hereby granted, free of charge, to any person obtaining a copy
"""


CRATES = crates_section("axum 0.8.9", "tokio 1.54.1", "serde_derive 1.0.229")
COMPLETE = CRATES + "\n" + others()


class Ran:
    def __init__(self, result: subprocess.CompletedProcess[str]) -> None:
        self.status = result.returncode
        self.stdout = result.stdout
        self.stderr = result.stderr


class CheckTest(unittest.TestCase):
    def setUp(self) -> None:
        self.folder = Path(tempfile.mkdtemp(prefix="licence-texts-check-"))
        self.addCleanup(shutil.rmtree, self.folder)

    def run_check(
        self, texts: str | None, tree: str | None = TREE, python: str = sys.executable, whole: tuple[str, ...] = ()
    ) -> Ran:
        """Runs the real script as the build does: `python3 -I` with --texts and --crates."""
        command = [python, "-I", str(SCRIPT)]
        if texts is not None:
            path = self.folder / "THIRD-PARTY-LICENCES.txt"
            path.write_text(texts, encoding="utf-8")
            command += ["--texts", str(path)]
        if tree is not None:
            path = self.folder / "compiled-crates.txt"
            path.write_text(tree, encoding="utf-8")
            command += ["--crates", str(path)]
        for number, content in enumerate(whole):
            path = self.folder / f"licence-{number}.txt"
            path.write_text(content, encoding="utf-8")
            command += ["--whole", str(path)]
        # The script runs from a folder of its own, so that nothing of the repository's folder
        # can stand in for a module of the standard library.
        result = subprocess.run(command, capture_output=True, text=True, cwd=self.folder, check=False)
        return Ran(result)

    def assert_fails_with(self, ran: Ran, *words: str) -> None:
        self.assertEqual(ran.status, 1, ran.stdout + ran.stderr)
        self.assertIn("Licence texts check failed", ran.stderr)
        for word in words:
            self.assertIn(word, ran.stderr)

    # The crates.

    def test_a_file_that_covers_every_crate_the_fonts_and_nsh_passes(self) -> None:
        ran = self.run_check(COMPLETE)
        self.assertEqual(ran.status, 0, ran.stderr)
        self.assertIn("Licence texts pass", ran.stdout)
        # Three third-party crates: the workspace's own is left out, and tokio counts once.
        self.assertIn("each of the 3 third-party crates", ran.stdout)

    def test_a_crate_without_a_licence_is_named_with_its_version(self) -> None:
        texts = crates_section("axum 0.8.9", "serde_derive 1.0.229") + "\n" + others()
        self.assert_fails_with(self.run_check(texts), "names no licence for the crate tokio 1.54.1")

    def test_another_version_of_the_crate_does_not_count(self) -> None:
        texts = crates_section("axum 0.8.8", "tokio 1.54.1", "serde_derive 1.0.229") + "\n" + others()
        self.assert_fails_with(self.run_check(texts), "the crate axum 0.8.9")

    def test_a_crate_named_outside_a_used_by_list_does_not_count(self) -> None:
        texts = (
            crates_section("tokio 1.54.1", "serde_derive 1.0.229")
            + "\nThe licence of axum is not listed here:\n  axum 0.8.9\n\n"
            + others()
        )
        self.assert_fails_with(self.run_check(texts), "the crate axum 0.8.9")

    def test_a_crate_of_the_workspace_needs_no_licence(self) -> None:
        tree = TREE + "observatory-cli v0.1.0 (/build/crates/observatory-cli)\n"
        ran = self.run_check(COMPLETE, tree)
        self.assertEqual(ran.status, 0, ran.stderr)

    def test_a_line_that_is_not_a_crate_fails_and_names_its_line(self) -> None:
        ran = self.run_check(COMPLETE, TREE + "├── axum v0.8.9\n")
        self.assert_fails_with(ran, "Line 6 of", "--prefix none")

    def test_a_mark_that_cargo_tree_does_not_print_fails(self) -> None:
        ran = self.run_check(COMPLETE, TREE + "axum v0.8.9 [build-dependencies]\n")
        self.assert_fails_with(ran, "Line 6 of", "[build-dependencies]")

    def test_a_list_without_a_third_party_crate_fails(self) -> None:
        ran = self.run_check(COMPLETE, "observatory-server v0.1.0 (/build/crates/observatory-server)\n\n")
        self.assert_fails_with(ran, "names no third-party crate")

    def test_a_file_without_the_section_of_the_crates_fails(self) -> None:
        texts = others()
        self.assert_fails_with(self.run_check(texts), 'no section "== Rust crates =="', "tokio 1.54.1")

    # The fonts and NSH.

    def test_a_file_without_any_one_of_the_other_sections_fails(self) -> None:
        for name in HEADINGS:
            with self.subTest(name):
                self.assert_fails_with(self.run_check(CRATES + "\n" + others(name)), f'no section "== {name} =="')

    def test_a_section_with_its_heading_and_without_its_licence_text_fails(self) -> None:
        for name in HEADINGS:
            with self.subTest(name):
                ran = self.run_check(CRATES + "\n" + others(without_texts=(name,)))
                self.assert_fails_with(ran, f'The section "== {name} =="', "so a licence text is missing")

    def test_the_headings_alone_fail_although_they_name_every_licence(self) -> None:
        # The case the first check missed: both Open Font License texts and NSH's removed.
        ran = self.run_check(CRATES + "\n" + others(without_texts=("Fonts", "NSH")))
        self.assert_fails_with(ran, 'The section "== Fonts =="', 'The section "== NSH =="')

    def test_one_open_font_license_for_two_fonts_fails(self) -> None:
        texts = COMPLETE.replace("PERMISSION & CONDITIONS\n", "", 1)
        self.assert_fails_with(self.run_check(texts), '"PERMISSION & CONDITIONS" 1 time(s) and needs it 2')

    def test_a_licence_file_given_with_whole_must_be_there_whole(self) -> None:
        self.assertEqual(self.run_check(COMPLETE, whole=("base64-js 1.5.1\n",)).status, 0)
        ran = self.run_check(COMPLETE, whole=("base64-js 1.5.1\nieee754 1.2.1\n",))
        self.assert_fails_with(ran, "does not hold the whole of", "licence-0.txt")

    # The files and the command line.

    def test_a_missing_file_is_one_sentence(self) -> None:
        missing = self.folder / "nowhere.txt"
        result = subprocess.run(
            [sys.executable, "-I", str(SCRIPT), "--texts", str(missing), "--crates", str(missing)],
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(result.returncode, 1)
        self.assertIn(f"The file of licence texts {missing} does not exist", result.stderr)
        self.assertNotIn("Traceback", result.stderr)

    def test_the_texts_option_is_required_and_a_usage_error_exits_1(self) -> None:
        ran = self.run_check(None)
        self.assertEqual(ran.status, 1)
        self.assertIn("--texts", ran.stderr)

    def test_the_help_names_every_part_that_the_check_requires(self) -> None:
        # Each section that the check requires, by the words that the help gives it.
        named = {"Rust standard library": "Rust's standard library", "musl": "musl", "Fonts": "the fonts", "NSH": "NSH"}
        self.assertEqual(set(named), set(HEADINGS), "a section was added: name it in the help, then here")
        result = subprocess.run(
            [sys.executable, "-I", str(SCRIPT), "--help"], capture_output=True, text=True, cwd=self.folder, check=False
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        help_text = " ".join(result.stdout.split())
        for words in ("every crate compiled into the programs", *named.values()):
            self.assertIn(words, help_text)

    @unittest.skipUnless(
        os.path.exists(OLD_PYTHON)
        and subprocess.run([OLD_PYTHON, "-c", "import sys; sys.exit(sys.version_info >= (3, 11))"], check=False).returncode == 0,
        f"{OLD_PYTHON} is not older than Python 3.11 here",
    )
    def test_an_old_python_gets_a_sentence_and_not_a_syntax_error(self) -> None:
        ran = self.run_check(COMPLETE, python=OLD_PYTHON)
        self.assertEqual(ran.status, 1)
        self.assertIn("needs Python 3.11 or newer", ran.stderr)

    @unittest.skipUnless(shutil.which("cargo"), "cargo is not on the PATH")
    def test_without_a_list_the_script_asks_cargo_about_this_repository(self) -> None:
        # The texts name none of the repository's crates, so every crate that cargo compiles
        # into the programs is named; axum and clap are among them.
        ran = self.run_check(crates_section("nothing 0.0.0") + "\n" + others(), tree=None)
        self.assert_fails_with(ran, "the crate axum ", "the crate clap ")

    # The build's own files.

    def test_the_template_and_the_build_write_the_form_that_the_script_reads(self) -> None:
        template = TEMPLATE.read_text(encoding="utf-8")
        self.assertIn("\nUsed by:\n{{#each used_by}}\n  {{{crate.name}}} {{{crate.version}}}\n{{/each}}\n", template)
        # Triple braces: Handlebars would write `&lt;` for `<` in a licence text otherwise.
        self.assertIn("{{{text}}}", template)
        build = DOCKERFILE.read_text(encoding="utf-8")
        for heading in ["Rust crates", *HEADINGS]:
            self.assertIn(f'echo "== {heading} =="', build)
        self.assertIn(
            "python3 -I check_licence_texts.py --texts THIRD-PARTY-LICENCES.txt --crates compiled-crates.txt",
            build,
        )
        # Every licence file that the build copies in is checked whole.
        for copied in ("fonts/OFL-DMSans.txt", "fonts/OFL-DMMono.txt", "nsh/LICENSE-APACHE", "musl/COPYRIGHT", '"$browser"'):
            self.assertIn(f"--whole {copied}", build)

    def test_cargo_about_accepts_exactly_the_licences_of_the_policy(self) -> None:
        about = tomllib.loads(ABOUT.read_text(encoding="utf-8"))
        policy = tomllib.loads(POLICY.read_text(encoding="utf-8"))
        self.assertEqual(
            sorted(about["accepted"]),
            sorted(policy["licenses"]["allow"]),
            "deploy/about.toml must accept the licences in `allow` of deny.toml, and no other",
        )
        self.assertNotIn("MPL-2.0", about["accepted"], "MPL-2.0 is allowed one crate at a time, as in deny.toml")

    def test_cargo_about_allows_mpl_only_for_crates_that_the_policy_allows_it_for(self) -> None:
        tables, allowed = mpl_tables_and_exceptions()
        self.assertLessEqual(
            tables,
            allowed,
            "a table [name] with accepted = [\"MPL-2.0\"] in deploy/about.toml needs an MPL-2.0 "
            "exception for that crate in deny.toml",
        )

    @unittest.skipUnless(shutil.which("cargo"), "cargo is not on the PATH")
    def test_cargo_about_has_a_table_for_each_mpl_crate_that_a_program_compiles_and_no_other(self) -> None:
        # The same cargo tree lists that the build checks the licence texts against. A crate that
        # only tests use is not in them: cargo-about leaves it out, and warns about its table.
        check = the_check()
        compiled = {crate.name for crate in check.compiled_crates(check.tree_of_this_repository(), "cargo tree")}
        tables, allowed = mpl_tables_and_exceptions()
        self.assertEqual(
            sorted(tables),
            sorted(allowed & compiled),
            "deploy/about.toml needs a table [name] with accepted = [\"MPL-2.0\"] for each MPL-2.0 "
            "exception of deny.toml whose crate a program compiles, and for no other crate",
        )


def mpl_tables_and_exceptions() -> tuple[set[str], set[str]]:
    """The crates with an MPL-2.0 table in deploy/about.toml, and those with an MPL-2.0 exception
    in deny.toml, by name."""
    about = tomllib.loads(ABOUT.read_text(encoding="utf-8"))
    policy = tomllib.loads(POLICY.read_text(encoding="utf-8"))
    tables = {
        name for name, table in about.items() if isinstance(table, dict) and "MPL-2.0" in table.get("accepted", [])
    }
    allowed = {
        exception["crate"].split("@")[0]
        for exception in policy["licenses"].get("exceptions", [])
        if "MPL-2.0" in exception.get("allow", [])
    }
    return tables, allowed


def the_check() -> ModuleType:
    """scripts/check_licence_texts.py, loaded as a module for its cargo tree lists."""
    spec = importlib.util.spec_from_file_location("check_licence_texts", SCRIPT)
    if spec is None or spec.loader is None:
        raise AssertionError(f"{SCRIPT} cannot be loaded as a module")
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


if __name__ == "__main__":
    unittest.main()
