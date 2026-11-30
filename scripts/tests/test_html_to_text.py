#!/usr/bin/env python3
"""The self-test of deploy/html_to_text.py.

The build turns the notices of Rust's standard library from HTML into text with that script, and
the text goes into THIRD-PARTY-LICENCES.txt (deploy/Dockerfile, stage licence-texts). Each test
writes a small page into a temporary folder outside the repository and runs the real script on it
as the build does. The last test runs it on the page of the toolchain that rust-toolchain.toml
pins, when this machine has that toolchain, and counts every character of the page's text.

    python3 -I scripts/tests/test_html_to_text.py              run every test
    python3 -I scripts/tests/test_html_to_text.py -k link      run the tests with that word
    python3 -I scripts/tests/test_html_to_text.py -v           name each test

It needs Python 3.11 or newer.
"""

from __future__ import annotations

import sys

# The same guard as in the gate's other self-tests, for a run by hand with an old Python.
if sys.version_info < (3, 11):
    sys.stderr.write(
        "scripts/tests/test_html_to_text.py needs Python 3.11 or newer and this is Python %d.%d, "
        "so install a newer Python (on macOS: brew install python) and run it again.\n"
        % sys.version_info[:2]
    )
    sys.exit(1)

import html
import os
import re
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
SCRIPT = REPO / "deploy" / "html_to_text.py"
OLD_PYTHON = "/usr/bin/python3"  # on macOS this is Python 3.9


class Ran:
    def __init__(self, result: subprocess.CompletedProcess[str]) -> None:
        self.status = result.returncode
        self.stdout = result.stdout
        self.stderr = result.stderr


def characters(text: str) -> str:
    """The characters of `text` that are not space, in their order."""
    return "".join(text.split())


def by_another_way(page: str) -> str:
    """The characters of the page's text that are not space, found without the script's parser.

    Links get their address as the script writes it; then comments, scripts, styles and tags go,
    and the entities become their characters.
    """
    page = re.sub(r"<!--.*?-->", "", page, flags=re.S)
    page = re.sub(r"<(script|style)\b.*?</\1\s*>", "", page, flags=re.S | re.I)

    def link(found: re.Match[str]) -> str:
        address = html.unescape(found.group(1)).strip()
        text = found.group(2)
        words = " ".join(html.unescape(re.sub(r"<[^>]*>", "", text)).split())
        if not address or address.startswith("#") or words == address:
            return text
        return f"{text}({html.escape(address)})"

    page = re.sub(r'<a\s[^>]*?href="([^"]*)"[^>]*>(.*?)</a\s*>', link, page, flags=re.S | re.I)
    return characters(html.unescape(re.sub(r"<[^>]*>", "", page)))


def rust_page() -> Path | None:
    """COPYRIGHT-library.html of the toolchain that rust-toolchain.toml pins, if it is here."""
    rustc = shutil.which("rustc")
    if rustc is None:
        return None
    result = subprocess.run([rustc, "--print", "sysroot"], cwd=REPO, capture_output=True, text=True, check=False)
    if result.returncode != 0:
        return None
    page = Path(result.stdout.strip()) / "share" / "doc" / "rust" / "COPYRIGHT-library.html"
    return page if page.is_file() else None


class HtmlToTextTest(unittest.TestCase):
    def setUp(self) -> None:
        self.folder = Path(tempfile.mkdtemp(prefix="html-to-text-"))
        self.addCleanup(shutil.rmtree, self.folder)

    def run_script(self, *arguments: str, python: str = sys.executable) -> Ran:
        # The script runs from a folder of its own, so that nothing of the repository's folder
        # can stand in for a module of the standard library.
        result = subprocess.run(
            [python, "-I", str(SCRIPT), *arguments], capture_output=True, text=True, cwd=self.folder, check=False
        )
        return Ran(result)

    def text_of(self, page: str, python: str = sys.executable) -> str:
        """Runs the script on `page`, as the build does, and gives what it wrote."""
        path = self.folder / "page.html"
        path.write_text(page, encoding="utf-8")
        ran = self.run_script(str(path), python=python)
        self.assertEqual(ran.status, 0, ran.stderr)
        self.assertEqual(ran.stderr, "")
        return ran.stdout

    # Text.

    def test_each_block_is_a_line_and_two_blocks_have_an_empty_line_between(self) -> None:
        page = "<html><head><title>Notices</title></head><body><h1>The heading</h1><p>One\n  paragraph.</p><div>A part</div></body></html>"
        self.assertEqual(self.text_of(page), "Notices\n\nThe heading\n\nOne paragraph.\n\nA part\n")

    def test_the_words_around_an_element_inside_a_line_keep_their_spaces(self) -> None:
        # The case that the first version missed: "License:Apache-2.0" and "2.0or the MITlicense".
        self.assertEqual(self.text_of("<p><b>License:</b> Apache-2.0 OR MIT</p>"), "License: Apache-2.0 OR MIT\n")
        self.assertEqual(self.text_of("<p>Copyright <b>2024</b> the authors</p>"), "Copyright 2024 the authors\n")
        # Where the page has no space, none is added.
        self.assertEqual(self.text_of("<p>the <code>core</code>, <code>alloc</code>.</p>"), "the core, alloc.\n")

    def test_a_line_break_starts_a_line(self) -> None:
        self.assertEqual(self.text_of("<p>first<br>second</p>"), "first\nsecond\n")

    def test_the_text_after_the_last_tag_is_kept(self) -> None:
        # The parser holds back text that may end in an entity until it is closed: "AT&T" at the
        # end of a page was lost.
        self.assertEqual(self.text_of("<p>Notices</p>Fees to AT&T"), "Notices\nFees to AT&T\n")

    def test_a_pre_keeps_its_lines_and_its_indentation(self) -> None:
        page = "<p>before</p><pre>\n                 Apache License\n\n   1. Definitions.\n</pre><p>after</p>"
        self.assertEqual(
            self.text_of(page), "before\n\n                 Apache License\n\n   1. Definitions.\n\nafter\n"
        )

    def test_the_cells_of_a_table_do_not_run_together(self) -> None:
        text = self.text_of("<table><tr><th>Crate</th><th>Licence</th></tr><tr><td>libc</td><td>MIT</td></tr></table>")
        self.assertEqual(text.split(), ["Crate", "Licence", "libc", "MIT"])

    def test_details_and_summary_are_blocks_as_the_rust_page_uses_them(self) -> None:
        page = "<details><summary>MIT License</summary><pre>Permission is hereby granted</pre></details>"
        self.assertEqual(self.text_of(page), "MIT License\n\nPermission is hereby granted\n")

    # Lists.

    def test_each_item_of_a_list_is_a_line_of_its_own_also_in_a_list_inside_it(self) -> None:
        page = "<ul><li>aho-corasick</li><li>libc<ol><li>0.2.184</li><li>0.2.189</li></ol></li><li>zmij</li></ul>"
        lines = [line for line in self.text_of(page).splitlines() if line]
        self.assertEqual(lines, ["aho-corasick", "libc", "0.2.184", "0.2.189", "zmij"])

    # Links.

    def test_a_link_keeps_its_text_and_its_address_follows(self) -> None:
        page = '<p>under the <a href="http://www.apache.org/licenses/LICENSE-2.0">Apache License, Version 2.0</a> or the MIT license.</p>'
        self.assertEqual(
            self.text_of(page),
            "under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0) or the MIT license.\n",
        )

    def test_a_link_whose_text_is_its_address_names_it_once(self) -> None:
        page = '<p>See <a href="https://crates.io/crates/libc/0.2.184">https://crates.io/crates/libc/0.2.184</a>.</p>'
        self.assertEqual(self.text_of(page), "See https://crates.io/crates/libc/0.2.184.\n")

    def test_a_link_into_the_same_page_and_a_link_without_an_address_keep_their_text(self) -> None:
        page = '<p><a href="#short-version">Short version</a> and <a name="here">here</a>.</p>'
        self.assertEqual(self.text_of(page), "Short version and here.\n")

    def test_a_link_without_text_keeps_its_address(self) -> None:
        self.assertEqual(self.text_of('<p>Source: <a href="https://example.org/x"></a></p>'), "Source: (https://example.org/x)\n")

    # Entities.

    def test_entities_become_their_characters_in_text_in_a_pre_and_in_an_address(self) -> None:
        page = (
            "<p>&lt;year&gt; &amp; &#34;AS IS&#34; &#x27;Software&#x27; &copy; a&nbsp;b</p>"
            "<pre>&lt;copyright holders&gt;</pre>"
            '<p><a href="https://example.org/?a=1&amp;b=2">terms</a></p>'
        )
        self.assertEqual(
            self.text_of(page),
            "<year> & \"AS IS\" 'Software' © a b\n\n<copyright holders>\n\nterms (https://example.org/?a=1&b=2)\n",
        )

    # What is not text.

    def test_scripts_styles_and_comments_are_left_out_and_nothing_else(self) -> None:
        page = "<style>p { color: red }</style><p>kept <!-- a comment --> words</p><script>let x = 1;</script>"
        self.assertEqual(self.text_of(page), "kept words\n")

    # Nothing is dropped.

    def test_every_character_of_a_page_with_every_element_that_the_rust_page_uses_comes_through(self) -> None:
        page = """<!DOCTYPE html>
<html><head><meta charset="UTF-8"><title>Copyright notices for The Rust Standard Library</title></head>
<body>
<h1>Copyright notices for The Rust Standard Library</h1>
<div><h2>Table of Contents</h2><ul><li><a href="#in-tree-files">In-tree files</a></li></ul></div>
<p>licensed under the <a href="http://www.apache.org/licenses/LICENSE-2.0">Apache License, Version 2.0</a>
or the <a href="http://opensource.org/licenses/MIT">MIT</a> license, at your option.</p>
<h3>📦 aho-corasick-1.1.4</h3>
<p><b>URL:</b> <a href="https://crates.io/crates/aho-corasick/1.1.4">https://crates.io/crates/aho-corasick/1.1.4</a></p>
<p><b>In <code>Cargo.toml</code>:</b> <code>Unlicense OR MIT</code></p>
<details><summary>License: Unlicense OR MIT</summary>
<pre>The MIT License (MIT)
Copyright (c) 2015 Andrew Gallant
THE SOFTWARE IS PROVIDED &#34;AS IS&#34;, WITHOUT WARRANTY OF ANY KIND &lt;here&gt;.</pre></details>
Text after the last tag, &amp; more"""
        text = self.text_of(page)
        self.assertEqual(characters(text), by_another_way(page))
        self.assertIn("License: Unlicense OR MIT", text)
        self.assertIn("URL: https://crates.io/crates/aho-corasick/1.1.4\n", text)
        self.assertTrue(text.endswith("Text after the last tag, & more\n"), text)

    def test_every_character_of_the_rust_page_of_the_pinned_toolchain_comes_through(self) -> None:
        page = rust_page()
        if page is None:
            self.skipTest("this machine has no COPYRIGHT-library.html of the toolchain that rust-toolchain.toml pins")
        content = page.read_text(encoding="utf-8")
        ran = self.run_script(str(page))
        self.assertEqual(ran.status, 0, ran.stderr)
        self.assertEqual(characters(ran.stdout), by_another_way(content))
        # The check of the build (scripts/check_licence_texts.py) looks for the page's first line.
        self.assertTrue(ran.stdout.startswith("Copyright notices for The Rust Standard Library\n"))
        self.assertNotRegex(ran.stdout, r"License:\S", "a word ran into the one before it")

    # The file and the command line.

    def test_a_missing_file_is_one_sentence_and_exit_status_1(self) -> None:
        missing = self.folder / "nowhere.html"
        ran = self.run_script(str(missing))
        self.assertEqual(ran.status, 1)
        self.assertEqual(ran.stderr, f"{missing} does not exist; check the path, or build again.\n")
        self.assertEqual(ran.stdout, "")

    def test_a_file_that_is_not_utf_8_is_one_sentence(self) -> None:
        path = self.folder / "page.html"
        path.write_bytes(b"<p>caf\xe9</p>")
        ran = self.run_script(str(path))
        self.assertEqual(ran.status, 1)
        self.assertIn(f"{path} cannot be read as UTF-8", ran.stderr)
        self.assertNotIn("Traceback", ran.stderr)

    def test_without_one_file_the_script_prints_its_usage_and_exits_1(self) -> None:
        for arguments in ((), ("a.html", "b.html")):
            with self.subTest(arguments=arguments):
                ran = self.run_script(*arguments)
                self.assertEqual(ran.status, 1)
                self.assertTrue(ran.stderr.startswith("usage: python3 -I deploy/html_to_text.py"), ran.stderr)

    @unittest.skipUnless(
        os.path.exists(OLD_PYTHON)
        and subprocess.run([OLD_PYTHON, "-c", "import sys; sys.exit(sys.version_info >= (3, 11))"], check=False).returncode == 0,
        f"{OLD_PYTHON} is not older than Python 3.11 here",
    )
    def test_the_script_runs_on_an_older_python_as_its_documentation_says(self) -> None:
        self.assertEqual(self.text_of("<p>Copyright <b>2024</b></p>", python=OLD_PYTHON), "Copyright 2024\n")


if __name__ == "__main__":
    unittest.main()
