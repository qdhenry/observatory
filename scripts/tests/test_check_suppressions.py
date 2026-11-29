#!/usr/bin/env python3
"""The self-test of scripts/check_suppressions.py. The gate (scripts/lint.sh) runs it.

Each test writes a few Rust files into a temporary folder outside the repository. Then it
runs the real scripts/check_suppressions.py on that folder, as the gate runs it on `crates`,
and reads the exit code and the sentences.

Where a test is about an attribute that rustfmt wraps over several lines, the test runs
rustfmt on the attribute, with the repository's rustfmt.toml. So the test proves the shape
that rustfmt really writes, and not a shape that someone typed.

    python3 scripts/tests/test_check_suppressions.py              run every test
    python3 scripts/tests/test_check_suppressions.py -k comment   run the tests with that word
    python3 scripts/tests/test_check_suppressions.py -v           name each test as it is reported

It needs Python 3.11 or newer, and rustfmt. The file has three parts: the folder of a test
on disk, the sentences of the script, and the tests.
"""

from __future__ import annotations

import sys

# The same guard as in scripts/check_suppressions.py, for a run by hand with an old Python.
if sys.version_info < (3, 11):
    sys.stderr.write(
        "scripts/tests/test_check_suppressions.py needs Python 3.11 or newer and this is Python "
        "%d.%d, so install a newer Python (on macOS: brew install python) and run it again.\n"
        % sys.version_info[:2]
    )
    sys.exit(1)

import os
import re
import shlex
import shutil
import subprocess
import tempfile
import tomllib
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
SCRIPT = REPO / "scripts" / "check_suppressions.py"
GATE = (REPO / "scripts" / "lint.sh").read_text(encoding="utf-8")
OLD_PYTHON = "/usr/bin/python3"  # on macOS this is Python 3.9

# The line of the gate that runs the check, the options it gives python3, and the folders it
# names. The tests give python3 the same options, so they run the script as the gate does.
GATE_CHECK = re.search(r"^python3 (.*?)\s*scripts/check_suppressions\.py (.+)$", GATE, re.MULTILINE)
PYTHON_OPTIONS = shlex.split(GATE_CHECK[1]) if GATE_CHECK else []
GATE_FOLDERS = shlex.split(GATE_CHECK[2]) if GATE_CHECK else []

# The folders of the tests are outside the repository, so rust-toolchain.toml does not reach
# them. This makes rustfmt the one of the pinned toolchain there too.
TOOLCHAIN = tomllib.loads((REPO / "rust-toolchain.toml").read_text(encoding="utf-8"))["toolchain"]
ENVIRONMENT = {**os.environ, "RUSTUP_TOOLCHAIN": TOOLCHAIN["channel"]}


# Part 1: the folder of a test on disk.


class Result:
    """What one run of the script gave."""

    def __init__(self, done: subprocess.CompletedProcess) -> None:
        self.code = done.returncode
        self.stdout = done.stdout
        self.stderr = done.stderr
        self.output = done.stdout + done.stderr

    def __str__(self) -> str:
        return f"exit code {self.code}, output:\n{self.output}"

    def places(self) -> list[tuple[str, int, str]]:
        """Each place the script names: the file, the line (0 for a whole file) and the sentence."""
        places = []
        for line in self.stderr.splitlines()[1:]:
            where, _, sentence = line.partition(": ")
            path, _, number = where.rpartition(":")
            if path and number.isdigit():
                places.append((path, int(number), sentence))
            else:
                places.append((where, 0, sentence))
        return places


class Folder:
    """Rust files on disk. The script runs in `top` and is given the folder `crates` there,
    so its sentences name a file as `crates/name.rs`, as they do in the gate."""

    def __init__(self, top: Path) -> None:
        self.top = top.resolve()
        self.root = self.top / "crates"
        self.root.mkdir()

    def write(self, name: str, content: str | bytes) -> Path:
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(content.encode("utf-8") if isinstance(content, str) else content)
        return path

    def check(self, *folders: str, script: Path = SCRIPT, python: str = sys.executable) -> Result:
        """Run the script here, on `crates` unless other folders are named."""
        command = [python, *PYTHON_OPTIONS, str(script), *(folders or ("crates",))]
        done = subprocess.run(
            command, cwd=self.top, env=ENVIRONMENT, check=False, capture_output=True, text=True
        )
        return Result(done)


def rustfmt(text: str) -> str:
    """The text as rustfmt writes it, with the settings of the repository."""
    with tempfile.TemporaryDirectory(prefix="suppression-check-") as top:
        path = Path(top) / "code.rs"
        path.write_text(text, encoding="utf-8")
        command = ["rustfmt", "--config-path", str(REPO / "rustfmt.toml"), str(path)]
        subprocess.run(command, cwd=top, env=ENVIRONMENT, check=True, capture_output=True, text=True)
        return path.read_text(encoding="utf-8")


# Part 2: the sentences of the script. A test compares whole sentences, so a change of the
# wording is a change of this list.

EXAMPLE = 'expect(lint, reason = "...")'
ALLOW = f"Use #[{EXAMPLE}] instead of #[allow(..)]."
INNER_ALLOW = f"Use #![{EXAMPLE}] instead of #![allow(..)]."
ALLOW_IN_CFG_ATTR = f"Use {EXAMPLE} instead of allow(..) inside #[cfg_attr(..)]."
INNER_ALLOW_IN_CFG_ATTR = f"Use {EXAMPLE} instead of allow(..) inside #![cfg_attr(..)]."
NO_REASON = 'Every #[expect(..)] needs reason = "...".'
INNER_NO_REASON = 'Every #![expect(..)] needs reason = "...".'
NO_REASON_IN_CFG_ATTR = 'Every expect(..) inside #[cfg_attr(..)] needs reason = "...".'
EMPTY_REASON = (
    'The reason of this #[expect(..)] is empty; write why the lint is wrong here, as reason = "...".'
)
REFUSED = "and the check cannot tell whether that suppresses a lint, so it is refused"
TEACH = "teach scripts/check_suppressions.py that this attribute suppresses nothing"
PASSES = "Suppressions pass."

LONG_REASON = "this reason is long enough to push the attribute past the 120 columns that rustfmt allows"
LONG_LINTS = "clippy::too_many_lines, clippy::cognitive_complexity, clippy::too_many_arguments"


class FolderCase(unittest.TestCase):
    """The helper that writes a folder of Rust files, and the assertions."""

    def folder(self, files: dict[str, str | bytes] | None = None) -> Folder:
        top = tempfile.TemporaryDirectory(prefix="suppression-check-")
        self.addCleanup(top.cleanup)
        folder = Folder(Path(top.name))
        for name, content in (files or {}).items():
            folder.write(name, content)
        return folder

    def check(self, text: str | bytes) -> Result:
        """Run the script on a folder with one file, `crates/code.rs`, that holds the text."""
        return self.folder({"code.rs": text}).check()

    def assert_passes(self, result: Result, files: int | None = None) -> None:
        self.assertEqual(result.code, 0, f"the check must pass: {result}")
        self.assertEqual(result.stderr, "")
        self.assertTrue(result.stdout.startswith(PASSES), result)
        if files is not None:
            count = "1 Rust file " if files == 1 else f"{files} Rust files "
            self.assertIn(count, result.stdout)

    def assert_fails(self, result: Result, *places: tuple[str, int, str]) -> None:
        """The check must fail with exit code 1, no traceback, and exactly these places."""
        self.assertEqual(result.code, 1, f"the check must fail with exit code 1: {result}")
        self.assertNotIn("Traceback", result.output, "a failure must be a sentence, not a traceback")
        self.assertNotIn(PASSES, result.output)
        self.assertEqual(result.stdout, "")
        count = "1 place" if len(places) == 1 else f"{len(places)} places"
        self.assertEqual(result.stderr.splitlines()[0], f"Suppression check failed in {count}:", result)
        self.assertEqual(result.places(), list(places))

    def assert_text_fails(self, text: str, *places: tuple[int, str]) -> None:
        """One file with this text must fail at exactly these lines, with these sentences."""
        expected = [("crates/code.rs", line, sentence) for line, sentence in places]
        self.assert_fails(self.check(text), *expected)

    def assert_each_file_passes(self, files: dict[str, str]) -> None:
        """Every file passes. They are checked in one run, so a failure names the file."""
        self.assert_passes(self.folder(files).check(), files=len(files))

    def assert_each_file_fails_once(self, files: dict[str, tuple[str, int, str]]) -> None:
        """Each file must have exactly one place, at its line and with its sentence.

        `files` gives for each name the text, the line and the sentence. All files are
        checked in one run.
        """
        folder = self.folder({name: text for name, (text, _, _) in files.items()})
        expected = sorted((f"crates/{name}", line, sentence) for name, (_, line, sentence) in files.items())
        self.assert_fails(folder.check(), *expected)


# Part 3: the tests.


class EveryAllowFails(FolderCase):
    """`#[allow(..)]` is not accepted in any form. The repository uses `#[expect(..)]`."""

    def test_an_allow_on_one_line_fails_and_the_sentence_names_the_file_the_line_and_the_fix(self) -> None:
        result = self.check("//! A crate.\n\n#[allow(dead_code)]\nfn unused() {}\n")
        self.assert_fails(result, ("crates/code.rs", 3, ALLOW))
        self.assertEqual(
            result.stderr,
            "Suppression check failed in 1 place:\n"
            'crates/code.rs:3: Use #[expect(lint, reason = "...")] instead of #[allow(..)].\n',
        )

    def test_an_inner_allow_fails(self) -> None:
        # Clippy's own check, `allow_attributes`, misses this form.
        self.assert_text_fails("#![allow(dead_code)]\n", (1, INNER_ALLOW))
        self.assert_text_fails("mod inner {\n    #![allow(clippy::all)]\n}\n", (2, INNER_ALLOW))

    def test_an_allow_inside_cfg_attr_fails(self) -> None:
        self.assert_each_file_fails_once(
            {
                "outer.rs": ("#[cfg_attr(test, allow(dead_code))]\nfn f() {}\n", 1, ALLOW_IN_CFG_ATTR),
                "inner.rs": ("#![cfg_attr(test, allow(dead_code))]\n", 1, INNER_ALLOW_IN_CFG_ATTR),
                "after_another.rs": (
                    "#[cfg_attr(test, derive(Debug), allow(dead_code))]\nstruct S;\n",
                    1,
                    ALLOW_IN_CFG_ATTR,
                ),
                "cfg_attr_in_cfg_attr.rs": (
                    "#[cfg_attr(test, cfg_attr(unix, allow(dead_code)))]\nfn f() {}\n",
                    1,
                    ALLOW_IN_CFG_ATTR,
                ),
                "condition_with_brackets.rs": (
                    '#[cfg_attr(all(test, feature = "x"), allow(dead_code))]\nfn f() {}\n',
                    1,
                    ALLOW_IN_CFG_ATTR,
                ),
            }
        )

    def test_an_allow_fails_even_when_it_states_a_reason(self) -> None:
        self.assert_text_fails('#[allow(dead_code, reason = "kept for later")]\nfn f() {}\n', (1, ALLOW))

    def test_an_allow_with_space_a_line_break_or_a_comment_between_its_parts_fails(self) -> None:
        # The compiler accepts each of these as `#[allow(dead_code)]`. A search for the
        # text `#[allow(` finds none of them.
        self.assert_each_file_fails_once(
            {
                "space.rs": ("# [allow(dead_code)]\nfn f() {}\n", 1, ALLOW),
                "spaces_everywhere.rs": ("# [ allow ( dead_code ) ]\nfn f() {}\n", 1, ALLOW),
                "line_break.rs": ("#\n[allow(dead_code)]\nfn f() {}\n", 2, ALLOW),
                "inner_with_spaces.rs": ("# ! [allow(dead_code)]\n", 1, INNER_ALLOW),
                "inner_with_line_breaks.rs": ("#\n!\n[\nallow(dead_code)\n]\n", 4, INNER_ALLOW),
                "comment.rs": ("#/* why */[allow(dead_code)]\nfn f() {}\n", 1, ALLOW),
                "comment_after_name.rs": ("#[allow /* why */ (dead_code)]\nfn f() {}\n", 1, ALLOW),
                "line_comment.rs": ("#[ // why\nallow(dead_code)]\nfn f() {}\n", 2, ALLOW),
                "cfg_attr_spread.rs": (
                    "#[cfg_attr(\n    test,\n    allow(dead_code)\n)]\nfn f() {}\n",
                    3,
                    ALLOW_IN_CFG_ATTR,
                ),
                "no_brackets.rs": ("#[allow]\nfn f() {}\n", 1, ALLOW),
            }
        )

    def test_an_allow_written_as_a_raw_name_fails(self) -> None:
        # `r#allow` is the name `allow`, written so that it could also be a keyword.
        self.assert_text_fails("#[r#allow(dead_code)]\nfn f() {}\n", (1, ALLOW))

    def test_an_allow_that_rustfmt_wrapped_fails_at_its_first_line(self) -> None:
        wrapped = rustfmt(f"// A comment.\n#[allow({LONG_LINTS}, clippy::struct_excessive_bools, dead_code)]\nfn f() {{}}\n")
        lines = wrapped.splitlines()
        self.assertEqual(lines[1], "#[allow(", f"rustfmt must wrap the attribute:\n{wrapped}")
        self.assertEqual(lines[2], "    clippy::too_many_lines,")
        self.assert_text_fails(wrapped, (2, ALLOW))

    def test_an_allow_inside_a_macro_fails(self) -> None:
        # A macro can put the attribute on an item, so what it holds is code.
        in_a_definition = "macro_rules! quiet {\n    ($item:item) => {\n        #[allow(dead_code)]\n        $item\n    };\n}\n"
        self.assert_each_file_fails_once(
            {
                "definition.rs": (in_a_definition, 3, ALLOW),
                "call.rs": ("make! {\n    #[allow(dead_code)]\n    fn f() {}\n}\n", 2, ALLOW),
                "quote.rs": ("fn f() { quote! { #[allow(dead_code)] fn g() {} }; }\n", 1, ALLOW),
            }
        )

    def test_an_allow_inside_another_attribute_fails_and_the_sentence_says_why(self) -> None:
        # The other attribute can be a macro that hands `allow(..)` on to the compiler. The
        # check cannot know, so it refuses the attribute and says that it cannot tell.
        held = f"allow(..), {REFUSED}; use {EXAMPLE} there, or {TEACH}."
        self.assert_each_file_fails_once(
            {
                "macro.rs": (
                    "#[some_macro(attrs(allow(dead_code)))]\nfn f() {}\n",
                    1,
                    f"This #[some_macro(..)] holds {held}",
                ),
                "doc_tests.rs": (
                    "#![doc(test(attr(allow(dead_code))))]\n",
                    1,
                    f"This #![doc(..)] holds {held}",
                ),
                "path.rs": ("#[tool::allow(dead_code)]\nfn f() {}\n", 1, f"This #[tool::allow(..)] holds {held}"),
            }
        )

    def test_every_place_is_reported_in_the_order_of_the_files_and_lines(self) -> None:
        folder = self.folder(
            {
                "b/src/lib.rs": "#![allow(dead_code)]\n\n#[expect(clippy::panic)]\nfn f() {}\n",
                "a/src/main.rs": "fn main() {}\n\n#[allow(dead_code)]\nfn f() {}\n",
                "a/src/clean.rs": '#[expect(dead_code, reason = "kept for the next step")]\nfn f() {}\n',
            }
        )
        self.assert_fails(
            folder.check(),
            ("crates/a/src/main.rs", 3, ALLOW),
            ("crates/b/src/lib.rs", 1, INNER_ALLOW),
            ("crates/b/src/lib.rs", 3, NO_REASON),
        )


class EveryExpectNeedsAReason(FolderCase):
    """`#[expect(..)]` is accepted only with `reason = "..."` inside it."""

    def test_an_expect_without_a_reason_fails(self) -> None:
        self.assert_each_file_fails_once(
            {
                "outer.rs": ("fn main() {}\n\n#[expect(dead_code)]\nfn f() {}\n", 3, NO_REASON),
                "inner.rs": ("#![expect(dead_code)]\n", 1, INNER_NO_REASON),
                "cfg_attr.rs": ("#[cfg_attr(test, expect(dead_code))]\nfn f() {}\n", 1, NO_REASON_IN_CFG_ATTR),
                "several_lints.rs": ("#[expect(dead_code, clippy::panic)]\nfn f() {}\n", 1, NO_REASON),
                "raw_name.rs": ("#[r#expect(dead_code)]\nfn f() {}\n", 1, NO_REASON),
                "spaces.rs": ("# [ expect ( dead_code ) ]\nfn f() {}\n", 1, NO_REASON),
                "no_brackets.rs": ("#[expect]\nfn f() {}\n", 1, NO_REASON),
            }
        )

    def test_an_expect_that_rustfmt_wrapped_fails_without_a_reason(self) -> None:
        wrapped = rustfmt(f"#[expect({LONG_LINTS}, clippy::struct_excessive_bools, dead_code)]\nfn f() {{}}\n")
        self.assertEqual(wrapped.splitlines()[0], "#[expect(", f"rustfmt must wrap the attribute:\n{wrapped}")
        self.assert_text_fails(wrapped, (1, NO_REASON))

    def test_a_reason_that_is_not_inside_the_expect_does_not_count(self) -> None:
        self.assert_each_file_fails_once(
            {
                "comment.rs": ('#[expect(dead_code)] // reason = "kept for later"\nfn f() {}\n', 1, NO_REASON),
                "comment_inside.rs": ('#[expect(dead_code /* reason = "x" */)]\nfn f() {}\n', 1, NO_REASON),
                "next_attribute.rs": (
                    '#[expect(dead_code)]\n#[doc = "reason = \\"x\\""]\nfn f() {}\n',
                    1,
                    NO_REASON,
                ),
                "other_part_of_cfg_attr.rs": (
                    '#[cfg_attr(feature = "reason", expect(dead_code))]\nfn f() {}\n',
                    1,
                    NO_REASON_IN_CFG_ATTR,
                ),
                "inside_brackets.rs": ('#[expect(dead_code, note(reason = "x"))]\nfn f() {}\n', 1, NO_REASON),
                "not_a_string.rs": ("#[expect(dead_code, reason = 1)]\nfn f() {}\n", 1, NO_REASON),
                "as_a_lint_name.rs": ("#[expect(dead_code, reason)]\nfn f() {}\n", 1, NO_REASON),
            }
        )

    def test_an_empty_reason_fails(self) -> None:
        # A reason of no words states no reason.
        self.assert_each_file_fails_once(
            {
                "empty.rs": ('#[expect(dead_code, reason = "")]\nfn f() {}\n', 1, EMPTY_REASON),
                "blank.rs": ('#[expect(dead_code, reason = "   ")]\nfn f() {}\n', 1, EMPTY_REASON),
                "raw.rs": ('#[expect(dead_code, reason = r#""#)]\nfn f() {}\n', 1, EMPTY_REASON),
            }
        )

    def test_an_expect_without_a_reason_inside_another_attribute_fails_and_the_sentence_says_why(self) -> None:
        sentence = (
            f'This #[some_macro(..)] holds expect(..) without reason = "...", {REFUSED}; '
            f"add the reason, or {TEACH}."
        )
        self.assert_text_fails("#[some_macro(attrs(expect(dead_code)))]\nfn f() {}\n", (1, sentence))
        with_reason = '#[some_macro(attrs(expect(dead_code, reason = "the macro makes a name that is not used")))]\nfn f() {}\n'
        self.assert_passes(self.check(with_reason))


class WhatPasses(FolderCase):
    """An `#[expect(..)]` with a reason passes, wherever rustfmt put the line breaks."""

    def test_an_expect_with_a_reason_on_one_line_passes(self) -> None:
        self.assert_each_file_passes(
            {
                "outer.rs": '#[expect(dead_code, reason = "kept for the next step")]\nfn f() {}\n',
                "inner.rs": '#![expect(dead_code, reason = "this file is a sketch")]\n',
                "several_lints.rs": '#[expect(dead_code, clippy::panic, reason = "a test handler")]\nfn f() {}\n',
                "raw_string.rs": '#[expect(dead_code, reason = r#"it is "kept" for later"#)]\nfn f() {}\n',
                "raw_name.rs": '#[r#expect(dead_code, r#reason = "kept for the next step")]\nfn f() {}\n',
                "spaces.rs": '# [ expect ( dead_code , reason = "kept for the next step" ) ]\nfn f() {}\n',
                "trailing_comma.rs": '#[expect(dead_code, reason = "kept for the next step",)]\nfn f() {}\n',
            }
        )

    def test_an_expect_that_rustfmt_wrapped_passes_with_its_reason_on_a_line_of_its_own(self) -> None:
        # This is the shape that the gate got wrong before: it looked for the reason on the
        # line of `#[expect(`.
        wrapped = rustfmt(f'#[expect(clippy::panic, reason = "{LONG_REASON}")]\nfn f() {{}}\n')
        self.assertEqual(
            wrapped,
            f'#[expect(\n    clippy::panic,\n    reason = "{LONG_REASON}"\n)]\nfn f() {{}}\n',
            "rustfmt must put the reason on a line of its own",
        )
        self.assert_passes(self.check(wrapped), files=1)

    def test_an_inner_expect_that_rustfmt_wrapped_passes(self) -> None:
        wrapped = rustfmt(f'#![expect(clippy::panic, reason = "{LONG_REASON}")]\n\nfn f() {{}}\n')
        self.assertEqual(wrapped.splitlines()[:2], ["#![expect(", "    clippy::panic,"], wrapped)
        self.assert_passes(self.check(wrapped), files=1)

    def test_an_expect_with_a_reason_inside_cfg_attr_passes(self) -> None:
        one_line = '#[cfg_attr(test, expect(dead_code, reason = "only the tests use it"))]\nfn f() {}\n'
        self.assert_passes(self.check(one_line), files=1)

        wrapped = rustfmt(f'#[cfg_attr(test, expect(clippy::panic, reason = "{LONG_REASON}"))]\nfn f() {{}}\n')
        self.assertEqual(wrapped.splitlines()[0], "#[cfg_attr(", f"rustfmt must wrap the attribute:\n{wrapped}")
        self.assertIn(f'\n        reason = "{LONG_REASON}"\n', wrapped)
        self.assert_passes(self.check(wrapped), files=1)

    def test_other_attributes_and_the_same_words_in_code_pass(self) -> None:
        code = (
            "#![forbid(unsafe_code)]\n"
            "#![warn(missing_docs)]\n"
            "#[derive(Debug, Clone)]\n"
            "#[command(allow_hyphen_values = true)]\n"
            '#[should_panic(expected = "allow(dead_code)")]\n'
            "#[rustfmt::skip]\n"
            "#[allow::helper(dead_code)]\n"
            "#[expect::helper(dead_code)]\n"
            "struct S;\n"
            "fn allow(expect: u8) -> u8 { expect }\n"
            'fn main() { let reason = allow(1); Some(reason).expect("#[allow(dead_code)]"); }\n'
            "fn index(list: &[u8]) -> u8 { list[0] }\n"
            "macro_rules! with_attributes { ($(#[$attribute:meta])* $item:item) => { $(#[$attribute])* $item }; }\n"
        )
        self.assert_passes(self.check(code), files=1)

    def test_the_crates_of_this_repository_pass_today(self) -> None:
        self.assertEqual(GATE_FOLDERS, ["crates"], "scripts/lint.sh must run the check on `crates`")
        command = [sys.executable, *PYTHON_OPTIONS, str(SCRIPT), *GATE_FOLDERS]
        done = subprocess.run(command, cwd=REPO, check=False, capture_output=True, text=True)
        result = Result(done)
        self.assert_passes(result)
        files = int(re.search(r"(\d+) Rust files? under crates ", result.stdout)[1])
        self.assertGreater(files, 0, "the check must have read the Rust files of the repository")


class CommentsAndStrings(FolderCase):
    """Text in a comment or in a string is not code. It passes, and it hides no code."""

    def test_an_attribute_in_a_comment_passes(self) -> None:
        self.assert_each_file_passes(
            {
                "line_comment.rs": "// Do not write #[allow(dead_code)] here.\nfn f() {}\n",
                "comment_after_code.rs": "fn f() {} // was: #[allow(dead_code)]\n",
                "commented_out.rs": "// #[allow(dead_code)]\n// #![expect(clippy::panic)]\nfn f() {}\n",
                "block_comment.rs": "/* #[allow(dead_code)] */\nfn f() {}\n",
                "block_comment_lines.rs": "/*\n#[allow(dead_code)]\nfn old() {}\n*/\nfn f() {}\n",
                "block_in_block.rs": "/* outer /* inner */ #[allow(dead_code)] */\nfn f() {}\n",
                "comment_in_an_attribute.rs": '#[expect(dead_code, /* not allow(x) */ reason = "kept")]\nfn f() {}\n',
            }
        )

    def test_an_attribute_in_the_example_of_a_doc_comment_passes(self) -> None:
        # The example is compiled only as a doc test, and the lints of the gate do not run there.
        self.assert_each_file_passes(
            {
                "item.rs": "/// An example:\n///\n/// ```\n/// #[allow(dead_code)]\n/// fn unused() {}\n/// ```\nfn f() {}\n",
                "crate.rs": "//! ```\n//! #![allow(dead_code)]\n//! #[expect(clippy::panic)]\n//! ```\n",
                "hidden_line.rs": "/// ```\n/// # #[allow(dead_code)]\n/// # fn hidden() {}\n/// ```\nfn f() {}\n",
                "block.rs": "/**\n```\n#[allow(dead_code)]\nfn unused() {}\n```\n*/\nfn f() {}\n",
                "inner_block.rs": "/*!\n```\n#![allow(dead_code)]\n```\n*/\n",
                "prose.rs": "/// Use `#[expect(lint, reason = \"...\")]`, never `#[allow(lint)]`.\nfn f() {}\n",
            }
        )

    def test_an_attribute_in_a_string_passes(self) -> None:
        self.assert_each_file_passes(
            {
                "string.rs": 'const TEXT: &str = "#[allow(dead_code)]";\n',
                "string_over_lines.rs": 'const TEXT: &str = "\n#![allow(dead_code)]\n#[expect(clippy::panic)]\n";\n',
                "escaped_quotes.rs": r'const TEXT: &str = "say \"#[allow(dead_code)]\" never";' + "\n",
                "raw_string.rs": 'const TEXT: &str = r"#[allow(dead_code)]";\n',
                "raw_string_with_quotes.rs": 'const TEXT: &str = r#"a "word" and #[allow(dead_code)]"#;\n',
                "raw_string_with_hashes.rs": 'const TEXT: &str = r##"ends "# not yet: #[allow(dead_code)]"##;\n',
                "byte_string.rs": 'const BYTES: &[u8] = b"#[allow(dead_code)]";\n',
                "raw_byte_string.rs": 'const BYTES: &[u8] = br#"#[allow(dead_code)]"#;\n',
                "c_string.rs": 'const TEXT: &core::ffi::CStr = c"#[allow(dead_code)]";\n',
                "doc_attribute.rs": '#[doc = "Never write #[allow(dead_code)]."]\nfn f() {}\n',
                "written_by_a_macro.rs": 'fn f() { println!("#[allow({})]", "dead_code"); }\n',
            }
        )

    def test_an_attribute_after_text_that_only_looks_like_the_start_of_a_string_or_a_comment_fails(self) -> None:
        # Each text below could make a careless reader take what follows for a string or a
        # comment. Then the `#[allow(..)]` after it would pass unseen. It must not.
        before = {
            "quote_as_a_character": """const QUOTE: char = '"';""",
            "quote_as_a_byte": """const QUOTE: u8 = b'"';""",
            "apostrophe_then_quote": r"""const BOTH: [char; 2] = ['\'', '"'];""",
            "escaped_quote_as_a_character": r"""const QUOTE: char = '\"';""",
            "characters_with_no_space_between": r"""const BOTH: [char; 2] = ['\\','"'];""",
            "backslash_as_a_character": r"""const BOTH: [char; 2] = ['\\', '"'];""",
            "escape_as_a_character": r"""const BOTH: [char; 3] = ['\u{1F600}', '\x22', '"'];""",
            "slash_as_a_character": "const SLASH: char = '/'; const STAR: char = '*';",
            "escaped_quote_in_a_string": r'''const TEXT: &str = "say \"hi\"";''',
            "backslash_at_the_end_of_a_string": r'''const TEXT: &str = "a path\\";''',
            "comment_signs_in_a_string": 'const TEXT: &str = "http://example.org /* not a comment";',
            "quote_in_a_raw_string": 'const TEXT: &str = r#"a "quoted" word"#;',
            "hash_in_a_raw_string": 'const TEXT: &str = r##"holds "# inside"##;',
            "backslash_at_the_end_of_a_raw_string": r'''const TEXT: &str = r"a path\";''',
            "quote_in_a_raw_byte_string": 'const BYTES: &[u8] = br#"a "b" c"#;',
            "lifetime": "fn first<'a>(text: &'a str) -> &'a str { text }",
            "lifetime_before_a_character": "fn dash<'a>(_: &'a str) -> char { '-' }",
            "label": "fn stop() { 'outer: loop { break 'outer; } }",
            "raw_name": "fn r#type() {}",
            "quote_in_a_line_comment": '// it\'s a "comment with one quote',
            "block_start_in_a_line_comment": "// a /* that opens nothing",
            "block_comment_in_a_block_comment": "/* outer /* inner */ still the comment */",
            "quote_in_a_block_comment": '/* one " quote and one \' apostrophe */',
            "division": "const HALF: u32 = 10 / 2; const QUARTER: u32 = 10 / 4;",
            "string_over_lines": 'const TEXT: &str = "one\ntwo\nthree";',
            "line_break_kept_out_of_a_string": 'const TEXT: &str = "one \\\n    two";',
        }
        files = {}
        for name, text in before.items():
            line = text.count("\n") + 2
            files[f"{name}.rs"] = (f"{text}\n#[allow(dead_code)]\nfn f() {{}}\n", line, ALLOW)
        self.assert_each_file_fails_once(files)

    def test_a_string_a_comment_or_an_attribute_that_never_ends_fails(self) -> None:
        # What follows could be code. The check cannot read it, so it fails and says so.
        cannot_read = "so the check cannot read the rest of the file"
        self.assert_each_file_fails_once(
            {
                "string.rs": (
                    'fn f() {}\nconst TEXT: &str = "no end;\n#[allow(dead_code)]\n',
                    2,
                    f'The string that starts here never ends, {cannot_read}; close the string with ".',
                ),
                "raw_string.rs": (
                    'const TEXT: &str = r#"no end";\n#[allow(dead_code)]\n',
                    1,
                    f'The raw string that starts here never ends, {cannot_read}; close the string with "#.',
                ),
                "block_comment.rs": (
                    "\n\n/* outer /* inner */\n#[allow(dead_code)]\n",
                    3,
                    f"The block comment that starts here never ends, {cannot_read}; close the comment with */.",
                ),
                "attribute.rs": (
                    "fn f() {}\n#[derive(Debug\nstruct S;\n",
                    2,
                    f"The attribute that starts here never closes its bracket, {cannot_read}; "
                    "close the attribute with ].",
                ),
            }
        )


class FilesAndFolders(FolderCase):
    """Which files the check reads, and what it says about a file or folder it cannot read."""

    def test_a_file_that_is_not_utf8_fails_with_the_line_of_the_first_wrong_byte(self) -> None:
        latin1 = b"fn f() {}\n// caf\xe9\n#[allow(dead_code)]\nfn g() {}\n"
        sentence = "From this line on the file is not UTF-8 text, so the check cannot read it; save the file as UTF-8."
        self.assert_fails(self.check(latin1), ("crates/code.rs", 2, sentence))

    def test_a_folder_with_no_rust_file_passes(self) -> None:
        folder = self.folder()
        result = folder.check()
        self.assert_passes(result, files=0)
        self.assertEqual(
            result.stdout,
            "Suppressions pass. 0 Rust files under crates hold no #[allow(..)] and no #[expect(..)] without a reason.\n",
        )
        (folder.root / "empty" / "deeper").mkdir(parents=True)
        self.assert_passes(folder.check(), files=0)

    def test_a_folder_that_does_not_exist_fails(self) -> None:
        usage = "pass the folders that hold the Rust files, as the gate does: python3 -I scripts/check_suppressions.py crates."
        folder = self.folder({"code.rs": "fn f() {}\n"})
        self.assert_fails(folder.check("crate"), ("crate", 0, f"There is no such folder; {usage}"))
        # One folder that is there does not make up for one that is not.
        self.assert_fails(folder.check("crates", "crate"), ("crate", 0, f"There is no such folder; {usage}"))
        self.assert_fails(
            folder.check("crates/code.rs"),
            ("crates/code.rs", 0, f"This is a file and the check takes folders; {usage}"),
        )

    def test_a_run_without_a_folder_fails_with_exit_code_1(self) -> None:
        folder = self.folder()
        command = [sys.executable, *PYTHON_OPTIONS, str(SCRIPT)]
        done = subprocess.run(command, cwd=folder.top, check=False, capture_output=True, text=True)
        self.assertEqual(done.returncode, 1, done)
        self.assertEqual(done.stdout, "")
        self.assertIn("the following arguments are required: FOLDER", done.stderr)
        self.assertNotIn("Traceback", done.stderr)

    def test_an_unknown_option_fails_with_exit_code_1(self) -> None:
        result = self.folder().check("--no-such-option", "crates")
        self.assertEqual(result.code, 1, result)
        self.assertIn("unrecognized arguments", result.stderr)

    def test_every_rust_file_under_every_folder_is_read_and_no_other_file(self) -> None:
        folder = self.folder(
            {
                "one/src/deep/er/module.rs": "#[allow(dead_code)]\nfn f() {}\n",
                "one/tests/common/mod.rs": "#[allow(dead_code)]\nfn f() {}\n",
                "one/build.rs": "#[allow(dead_code)]\nfn main() {}\n",
                ".hidden/code.rs": "#[allow(dead_code)]\nfn f() {}\n",
                "one/src/SHOUTED.RS": "#[allow(dead_code)]\nfn f() {}\n",
                "one/notes.txt": "#[allow(dead_code)]\n",
                "one/README.md": "Never write `#[allow(dead_code)]`.\n",
                "one/code.rs.orig": "#[allow(dead_code)]\n",
                "one/code.rs~": "#[allow(dead_code)]\n",
            }
        )
        (folder.top / "more").mkdir()
        (folder.top / "more" / "lib.rs").write_text("#![allow(dead_code)]\n", encoding="utf-8")
        self.assert_fails(
            folder.check("crates", "more"),
            ("crates/.hidden/code.rs", 1, ALLOW),
            ("crates/one/build.rs", 1, ALLOW),
            # A file system that ignores case gives the compiler this file for `mod shouted;`.
            ("crates/one/src/SHOUTED.RS", 1, ALLOW),
            ("crates/one/src/deep/er/module.rs", 1, ALLOW),
            ("crates/one/tests/common/mod.rs", 1, ALLOW),
            ("more/lib.rs", 1, INNER_ALLOW),
        )

    def test_a_link_to_a_folder_is_followed_and_a_link_in_a_circle_ends(self) -> None:
        folder = self.folder({"one/src/lib.rs": "fn f() {}\n"})
        outside = folder.top / "elsewhere"
        outside.mkdir()
        (outside / "linked.rs").write_text("#[allow(dead_code)]\nfn f() {}\n", encoding="utf-8")
        os.symlink(outside, folder.root / "one" / "src" / "shared")
        os.symlink(folder.root, folder.root / "one" / "back_to_the_top")
        os.symlink(folder.root / "nowhere.rs", folder.root / "one" / "leads_nowhere.rs")
        self.assert_fails(folder.check(), ("crates/one/src/shared/linked.rs", 1, ALLOW))

    def test_a_file_that_cannot_be_read_fails(self) -> None:
        folder = self.folder()
        secret = folder.write("secret.rs", "#[allow(dead_code)]\nfn f() {}\n")
        secret.chmod(0o000)
        self.addCleanup(secret.chmod, 0o600)
        if os.access(secret, os.R_OK):
            self.skipTest("this user may read every file, so no file is unreadable")
        sentence = "The file cannot be read (Permission denied); make it a file that can be read, or remove it."
        self.assert_fails(folder.check(), ("crates/secret.rs", 0, sentence))

    def test_the_line_is_right_with_windows_line_ends_and_with_a_byte_order_mark(self) -> None:
        self.assert_each_file_fails_once(
            {
                "windows.rs": ("fn f() {}\r\n\r\n#[allow(dead_code)]\r\nfn g() {}\r\n", 3, ALLOW),
                "byte_order_mark.rs": ("\ufeff#![allow(dead_code)]\n", 1, INNER_ALLOW),
                "long_string_before.rs": ('const TEXT: &str = r#"\n\n\n"#;\n#[allow(dead_code)]\nfn f() {}\n', 5, ALLOW),
                "long_comment_before.rs": ("/*\n\n\n*/\n#[allow(dead_code)]\nfn f() {}\n", 5, ALLOW),
            }
        )

    def test_the_first_line_of_a_script_is_not_code_and_an_inner_attribute_there_is(self) -> None:
        # `#!` at the very start names the program that runs the file, unless `[` follows.
        self.assert_each_file_fails_once(
            {
                "script.rs": ("#!/usr/bin/env -S cargo run \"\n#[allow(dead_code)]\nfn main() {}\n", 2, ALLOW),
                "attribute.rs": ("#![allow(dead_code)]\nfn main() {}\n", 1, INNER_ALLOW),
                "attribute_on_two_lines.rs": ("#!\n[allow(dead_code)]\nfn main() {}\n", 2, INNER_ALLOW),
                "attribute_after_a_comment.rs": ("#! /* c */ [allow(dead_code)]\nfn main() {}\n", 1, INNER_ALLOW),
                "manifest_block.rs": (
                    "#!/usr/bin/env cargo\n---\n[dependencies]\n---\n#[allow(dead_code)]\nfn main() {}\n",
                    2,
                    "The file starts with the --- block of a cargo script, which this check cannot read, "
                    "so the file is refused; move what the block holds to a Cargo.toml.",
                ),
            }
        )
        # One quote on that line must not make the rest of the file a string.
        self.assert_passes(self.check("#!/usr/bin/env -S cargo run \"it's\nfn main() {}\n"), files=1)
        self.assert_passes(self.check("\ufeff#!/usr/bin/env -S cargo run \"it's\nfn main() {}\n"), files=1)


class HowTheGateRunsIt(FolderCase):
    """The gate runs the check on `crates`, with `python3 -I`, and then this self-test."""

    def test_the_gate_runs_the_check_and_then_this_self_test(self) -> None:
        self.assertIsNotNone(GATE_CHECK, "scripts/lint.sh must run `python3 scripts/check_suppressions.py crates`")
        self_test = re.search(r"^python3 .*scripts/tests/test_check_suppressions\.py$", GATE, re.MULTILINE)
        self.assertIsNotNone(self_test, "scripts/lint.sh must run this self-test")
        self.assertLess(GATE_CHECK.start(), self_test.start())
        self.assertEqual(PYTHON_OPTIONS, ["-I"])

    def test_the_gate_looks_for_python3_before_it_first_runs_it(self) -> None:
        looks = GATE.find("command -v python3")
        first_run = re.search(r"^\s*python3 ", GATE, re.MULTILINE)
        self.assertNotEqual(looks, -1, "scripts/lint.sh must check that python3 is there")
        self.assertLess(looks, first_run.start(), "the check for python3 must come before its first use")

    def test_a_file_beside_the_script_cannot_stand_in_for_the_standard_library(self) -> None:
        # Python looks for a module in the folder of the script first. So a file such as
        # scripts/argparse.py would run in place of the real module, and could end the check
        # with exit code 0. The copy below stands for scripts/ with such a file in it.
        folder = self.folder({"code.rs": "#[allow(dead_code)]\nfn f() {}\n"})
        scripts = folder.top / "scripts"
        scripts.mkdir()
        shutil.copy(SCRIPT, scripts / SCRIPT.name)
        (scripts / "argparse.py").write_text("raise SystemExit(0)\n")
        self.assert_fails(folder.check(script=scripts / SCRIPT.name), ("crates/code.rs", 1, ALLOW))

    def test_the_file_run_by_its_first_line_keeps_to_the_standard_library_too(self) -> None:
        # `./scripts/check_suppressions.py crates` must do what `python3 -I` does with it.
        folder = self.folder({"code.rs": "#[allow(dead_code)]\nfn f() {}\n"})
        (folder.top / "argparse.py").write_text("raise SystemExit(0)\n")
        environment = {**os.environ, "PYTHONPATH": str(folder.top)}
        done = subprocess.run(
            [str(SCRIPT), "crates"], cwd=folder.top, env=environment, check=False, capture_output=True, text=True
        )
        self.assert_fails(Result(done), ("crates/code.rs", 1, ALLOW))

    def test_a_python_older_than_3_11_gets_one_sentence_and_no_traceback(self) -> None:
        try:
            probe = [OLD_PYTHON, "-c", "import sys; sys.exit(0 if sys.version_info < (3, 11) else 3)"]
            old = subprocess.run(probe, capture_output=True, timeout=20).returncode == 0
        except (OSError, subprocess.TimeoutExpired):
            old = False
        if not old:
            self.skipTest(f"{OLD_PYTHON} is not a Python older than 3.11")
        command = [OLD_PYTHON, *PYTHON_OPTIONS, "scripts/check_suppressions.py", "crates"]
        done = subprocess.run(command, cwd=REPO, capture_output=True, text=True, check=False)
        self.assertEqual(done.returncode, 1, done)
        self.assertEqual(done.stdout, "")
        sentence = r"scripts/check_suppressions\.py needs Python 3\.11 or newer and this is Python 3\.\d+, [^\n]*\.\n"
        self.assertRegex(done.stderr, r"\A" + sentence + r"\Z")


if __name__ == "__main__":
    unittest.main()
