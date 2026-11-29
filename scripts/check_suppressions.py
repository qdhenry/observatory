#!/usr/bin/env -S python3 -I
"""Check that no Rust file suppresses a lint without a reason.

The gate (scripts/lint.sh) runs this file on the folder `crates`. It reads every
`*.rs` file under the folders it is given, and fails on two things:

1. An `#[allow(..)]` or `#![allow(..)]`, also inside `cfg_attr(..)`. The rule of this
   repository is `#[expect(lint, reason = "...")]`, which warns when the suppression
   is no longer needed. Clippy's own check for this misses an inner `#![allow(..)]`.
2. An `#[expect(..)]` or `#![expect(..)]`, also inside `cfg_attr(..)`, that has no
   `reason = "..."`, or an empty one.

    python3 -I scripts/check_suppressions.py crates

How it reads a file. It does not search lines for a pattern. It splits the file into
the words, strings and signs that the Rust compiler would see, finds each attribute
from its `#` to the `]` that closes it, and judges the attribute whole. So an
attribute that rustfmt wrapped over several lines is judged like one on a single
line, and so is one with spaces or a comment between its parts, such as
`# [allow(dead_code)]`, which the compiler accepts too.

What only looks like an attribute:

- A comment is not code, and is skipped: a line comment, a doc comment with an
  example in it, and a block comment, also one inside another. An attribute in the
  example of a doc comment is compiled only as a doc test, and the lints of the
  gate do not run on doc tests, so it suppresses nothing that the gate checks.
- A string is not code, and is skipped: a plain, raw, byte or C string, and the
  text of `#[doc = "..."]`. A character such as `'"'` is not the start of a string.
- An attribute inside a macro is code, and is judged: the macro can put it on an item.

Where the check cannot be sure, it fails, and its sentence says so:

- A string, a block comment or an attribute that never ends. The rest of the file
  cannot be read then.
- A file that is not UTF-8 text, or that starts with the `---` block of a cargo script.
- `allow(..)`, or `expect(..)` without a reason, inside an attribute that is neither
  of the two nor `cfg_attr`, such as `#[some_macro(allow(dead_code))]`. A macro can
  hand that on to the compiler as a suppression, and the check cannot know.

What it cannot see: Rust code in a file whose name does not end in `.rs` (one that
`include!` or `#[path = "..."]` names), and an attribute that a macro builds from
parts or from a string.

It exits 0 when everything passes and 1 on any failure. It needs Python 3.11 or
newer, as the rest of the gate does, and it uses the standard library only. Run it
with `-I`, as the gate does, so that no file beside it and no folder in `PYTHONPATH`
can stand in for a module of the standard library.
"""

from __future__ import annotations

import sys

# This check comes before the other imports, and the whole file keeps to syntax
# that Python 3.9 can read, so that an old Python prints this sentence and not
# a syntax error. The Python that ships with macOS is 3.9.
if sys.version_info < (3, 11):
    sys.stderr.write(
        "scripts/check_suppressions.py needs Python 3.11 or newer and this is Python %d.%d, "
        "so install a newer Python (on macOS: brew install python) and run it again.\n"
        % sys.version_info[:2]
    )
    sys.exit(1)

import argparse
import os
from typing import NamedTuple

EXAMPLE = 'expect(lint, reason = "...")'
TEACH = "teach scripts/check_suppressions.py that this attribute suppresses nothing"

# The kinds of token. A token is one piece of a Rust file as the compiler splits it.
WORD = "word"  # a name, a keyword or a number
STRING = "string"  # a string of any form; the token's text is what is between the quotes
SIGN = "sign"  # one character that is none of the others, such as `#`, `[` or `=`
CHARACTER = "character"  # a character such as 'a'

OPENERS = "([{"
CLOSERS = ")]}"

# The words that make a raw string when `"`, or `#` and then `"`, follows: `r#"..."#`.
RAW_STRING_PREFIXES = ("r", "br", "cr")


class Failure(Exception):
    """A failure the check expects. It is printed without a traceback."""


class Unreadable(Exception):
    """A file that cannot be read as Rust from one line on. The check fails on it."""

    def __init__(self, line: int, sentence: str) -> None:
        super().__init__(sentence)
        self.line = line
        self.sentence = sentence


class Token(NamedTuple):
    kind: str
    text: str
    line: int


class Finding(NamedTuple):
    """One place that needs a change. `line` is 0 when the whole file or folder is meant."""

    path: str
    line: int
    sentence: str

    def __str__(self) -> str:
        where = f"{self.path}:{self.line}" if self.line else self.path
        return f"{where}: {self.sentence}"


# Part 1: split a Rust file into tokens.


def is_word_character(character: str) -> bool:
    return character == "_" or character.isalnum()


class Lexer:
    """Splits the text of a Rust file into tokens, and leaves out comments and white space.

    It follows the rules of the Rust compiler where they decide what is code: a comment
    can hold a quote, a string can hold `//` or `#[`, a block comment can hold another,
    a raw string ends only at its own number of `#`, and `'"'` is a character and not the
    start of a string. A mistake here could hide a real attribute inside what the check
    takes for a string, so each of these rules has a test.
    """

    def __init__(self, text: str) -> None:
        self.text = text
        self.end = len(text)
        self.position = 0
        self.line = 1
        self.tokens: list[Token] = []

    def run(self) -> list[Token]:
        self.skip_what_comes_before_the_code()
        while self.position < self.end:
            character = self.text[self.position]
            if character == "\n":
                self.line += 1
                self.position += 1
            elif character.isspace():
                self.position += 1
            elif self.text.startswith("//", self.position):
                self.position = self.end_of_line(self.position)
            elif self.text.startswith("/*", self.position):
                self.block_comment()
            elif character == '"':
                self.string(self.position)
            elif character == "'":
                self.character_or_lifetime()
            elif is_word_character(character):
                self.word()
            else:
                self.tokens.append(Token(SIGN, character, self.line))
                self.position += 1
        return self.tokens

    def end_of_line(self, start: int) -> int:
        found = self.text.find("\n", start)
        return self.end if found == -1 else found

    def after_blanks_and_comments(self, start: int) -> int:
        """The position of the next code after `start`. It changes nothing."""
        position = start
        while position < self.end:
            if self.text[position].isspace():
                position += 1
            elif self.text.startswith("//", position):
                position = self.end_of_line(position)
            elif self.text.startswith("/*", position):
                depth, position = 1, position + 2
                while depth and position < self.end:
                    if self.text.startswith("/*", position):
                        depth, position = depth + 1, position + 2
                    elif self.text.startswith("*/", position):
                        depth, position = depth - 1, position + 2
                    else:
                        position += 1
            else:
                break
        return position

    def skip_what_comes_before_the_code(self) -> None:
        """Skip the byte order mark and a first line such as `#!/usr/bin/env cargo`.

        The compiler takes a first line that starts with `#!` for such a line, unless the
        next code after the `#!` is `[`. Then it is an attribute, `#![...]`. That first
        line can hold a quote, so it must not be read as code.
        """
        if self.text.startswith("\ufeff"):
            self.position = 1
        if self.text.startswith("#!", self.position):
            next_code = self.after_blanks_and_comments(self.position + 2)
            if not self.text.startswith("[", next_code):
                self.position = self.end_of_line(self.position)
        # A cargo script may go on with a block between two `---` lines that holds the
        # text of a Cargo.toml. It is not Rust, and no Rust file starts with `---`.
        first_code = self.after_blanks_and_comments(self.position)
        if self.text.startswith("---", first_code):
            line = 1 + self.text.count("\n", 0, first_code)
            raise Unreadable(
                line,
                "The file starts with the --- block of a cargo script, which this check cannot "
                "read, so the file is refused; move what the block holds to a Cargo.toml.",
            )

    def block_comment(self) -> None:
        start_line = self.line
        depth = 1
        position = self.position + 2
        while depth:
            if position >= self.end:
                raise Unreadable(
                    start_line,
                    "The block comment that starts here never ends, so the check cannot read "
                    "the rest of the file; close the comment with */.",
                )
            if self.text.startswith("/*", position):
                depth, position = depth + 1, position + 2
            elif self.text.startswith("*/", position):
                depth, position = depth - 1, position + 2
            else:
                if self.text[position] == "\n":
                    self.line += 1
                position += 1
        self.position = position

    def string(self, quote: int) -> None:
        """Read a string whose opening quote is at `quote`. A backslash keeps the next character."""
        start_line = self.line
        position = quote + 1
        while position < self.end:
            character = self.text[position]
            if character == '"':
                self.tokens.append(Token(STRING, self.text[quote + 1 : position], start_line))
                self.position = position + 1
                return
            if character == "\\":
                position += 1
            if position < self.end and self.text[position] == "\n":
                self.line += 1
            position += 1
        raise Unreadable(
            start_line,
            "The string that starts here never ends, so the check cannot read the rest of the "
            'file; close the string with ".',
        )

    def raw_string(self, quote: int, hashes: int) -> None:
        """Read a raw string such as `r#"..."#`. It ends at a quote with as many `#` after it."""
        start_line = self.line
        closing = '"' + "#" * hashes
        found = self.text.find(closing, quote + 1)
        if found == -1:
            raise Unreadable(
                start_line,
                "The raw string that starts here never ends, so the check cannot read the rest "
                f"of the file; close the string with {closing}.",
            )
        content = self.text[quote + 1 : found]
        self.line += content.count("\n")
        self.tokens.append(Token(STRING, content, start_line))
        self.position = found + len(closing)

    def character_or_lifetime(self) -> None:
        """Read `'a'`, `'\\n'` or `'"'` as one character, and leave `'a` in `&'a str` alone.

        A character is one character between two quotes, or a backslash and what follows
        it up to the closing quote. Anything else after a quote is a lifetime or a label,
        and the quote alone is passed over.
        """
        quote = self.position
        after = self.text[quote + 1 : quote + 3]
        if after.startswith("\\"):
            # `'\''` and `'\\'`: the character after the backslash is never the closing quote.
            closing = self.text.find("'", quote + 3, self.end_of_line(quote))
            if closing != -1:
                self.tokens.append(Token(CHARACTER, self.text[quote : closing + 1], self.line))
                self.position = closing + 1
                return
        elif len(after) == 2 and after[1] == "'" and after[0] not in "'\n":
            self.tokens.append(Token(CHARACTER, self.text[quote : quote + 3], self.line))
            self.position = quote + 3
            return
        self.position = quote + 1

    def word(self) -> None:
        start = self.position
        position = start
        while position < self.end and is_word_character(self.text[position]):
            position += 1
        word = self.text[start:position]

        if word in RAW_STRING_PREFIXES:
            hashes = 0
            while self.text[position + hashes : position + hashes + 1] == "#":
                hashes += 1
            if self.text[position + hashes : position + hashes + 1] == '"':
                self.raw_string(position + hashes, hashes)
                return
            # `r#allow` is the name `allow` written the raw way, and it means the same.
            raw_name = self.text[position + 1 : position + 2]
            if word == "r" and hashes == 1 and is_word_character(raw_name):
                self.position = position + 1
                self.word()
                return
        # `b"bytes"`, `c"for C"` and `b'x'` need no rule of their own: the quote after the
        # word is read like any other quote.
        self.position = position
        self.tokens.append(Token(WORD, word, self.line))


# Part 2: find the attributes among the tokens and judge them.


class Place(NamedTuple):
    """A line of one file, and the sentence that says what to change there."""

    line: int
    sentence: str


def is_sign(token: Token, sign: str) -> bool:
    return token.kind == SIGN and token.text == sign


def is_word(token: Token, word: str) -> bool:
    return token.kind == WORD and token.text == word


def closing_index(tokens: list[Token], opener: int) -> int | None:
    """The index of the bracket that closes the one at `opener`, or None when nothing does."""
    depth = 0
    for index in range(opener, len(tokens)):
        token = tokens[index]
        if token.kind != SIGN:
            continue
        if token.text in OPENERS:
            depth += 1
        elif token.text in CLOSERS:
            depth -= 1
            if depth == 0:
                return index
    return None


def arguments_of(tokens: list[Token], name: int) -> list[Token] | None:
    """The tokens inside the brackets that follow the name at `name`, or None without brackets."""
    opener = name + 1
    if opener < len(tokens) and is_sign(tokens[opener], "("):
        closer = closing_index(tokens, opener)
        if closer is not None:
            return tokens[opener + 1 : closer]
    return None


def split_at_commas(tokens: list[Token]) -> list[list[Token]]:
    """The parts between the commas that are not inside a bracket."""
    parts: list[list[Token]] = [[]]
    depth = 0
    for token in tokens:
        if token.kind == SIGN and token.text in OPENERS:
            depth += 1
        elif token.kind == SIGN and token.text in CLOSERS:
            depth -= 1
        if depth == 0 and is_sign(token, ","):
            parts.append([])
        else:
            parts[-1].append(token)
    return parts


def reason_of(arguments: list[Token]) -> str | None:
    """The text of `reason = "..."` among the arguments of an `expect`, or None without one."""
    for part in split_at_commas(arguments):
        if len(part) == 3 and is_word(part[0], "reason") and is_sign(part[1], "="):
            if part[2].kind == STRING:
                return part[2].text
    return None


def judge_expect(arguments: list[Token] | None, no_reason: str, empty_reason: str) -> str | None:
    """The sentence for an `expect` with these arguments, or None when it states a reason."""
    reason = reason_of(arguments or [])
    if reason is None:
        return no_reason
    if not reason.strip():
        return empty_reason
    return None


def judge_meta(meta: list[Token], shape: str, in_cfg_attr: bool, places: list[Place]) -> None:
    """Judge one attribute, or one of the attributes that a `cfg_attr` holds.

    `shape` is `#[` or `#![`, for the sentences. `places` collects what needs a change.
    """
    if not meta:
        return
    first = meta[0]
    # Only a single name can be `allow`, `expect` or `cfg_attr`. A path such as `a::allow` cannot.
    is_path = len(meta) > 1 and is_sign(meta[1], ":")
    name = first.text if first.kind == WORD and not is_path else None
    arguments = arguments_of(meta, 0)
    holder = f"{shape}cfg_attr(..)]"

    if name == "cfg_attr" and arguments is not None:
        # The first part is the condition. Each part after it is an attribute.
        for part in split_at_commas(arguments)[1:]:
            judge_meta(part, shape, True, places)
    elif name == "allow":
        if in_cfg_attr:
            sentence = f"Use {EXAMPLE} instead of allow(..) inside {holder}."
        else:
            sentence = f"Use {shape}{EXAMPLE}] instead of {shape}allow(..)]."
        places.append(Place(first.line, sentence))
    elif name == "expect":
        what = f"expect(..) inside {holder}" if in_cfg_attr else f"{shape}expect(..)]"
        sentence = judge_expect(
            arguments,
            f'Every {what} needs reason = "...".',
            f"The reason of this {what} is empty; write why the lint is wrong here, "
            'as reason = "...".',
        )
        if sentence:
            places.append(Place(first.line, sentence))
    else:
        judge_what_another_attribute_holds(meta, shape, places)


def judge_what_another_attribute_holds(meta: list[Token], shape: str, places: list[Place]) -> None:
    """Fail on `allow(..)`, and on `expect(..)` without a reason, inside another attribute.

    The attribute can be a macro that hands its arguments on to the compiler as
    attributes. The check cannot know, so it refuses them and says so.
    """
    outer = "".join(token.text for token in meta[: end_of_name(meta)]) or "..."
    this = f"This {shape}{outer}(..)] holds"
    refused = "and the check cannot tell whether that suppresses a lint, so it is refused"
    for index, token in enumerate(meta):
        if index + 1 >= len(meta) or not is_sign(meta[index + 1], "("):
            continue
        if is_word(token, "allow"):
            sentence = f"{this} allow(..), {refused}; use {EXAMPLE} there, or {TEACH}."
            places.append(Place(token.line, sentence))
        elif is_word(token, "expect"):
            sentence = judge_expect(
                arguments_of(meta, index),
                f'{this} expect(..) without reason = "...", {refused}; add the reason, or {TEACH}.',
                f"{this} expect(..) with an empty reason, {refused}; write the reason, or {TEACH}.",
            )
            if sentence:
                places.append(Place(token.line, sentence))


def end_of_name(meta: list[Token]) -> int:
    """The index of the first bracket or `=` in an attribute: where its name ends."""
    for index, token in enumerate(meta):
        if token.kind == SIGN and (token.text in OPENERS or token.text == "="):
            return index
    return len(meta)


def judge_tokens(tokens: list[Token]) -> list[Place]:
    """Find each attribute, from its `#` to the `]` that closes it, and judge it."""
    places: list[Place] = []
    index = 0
    while index < len(tokens):
        if not is_sign(tokens[index], "#"):
            index += 1
            continue
        opener = index + 1
        inner = opener < len(tokens) and is_sign(tokens[opener], "!")
        if inner:
            opener += 1
        if opener >= len(tokens) or not is_sign(tokens[opener], "["):
            index += 1
            continue
        closer = closing_index(tokens, opener)
        if closer is None:
            raise Unreadable(
                tokens[index].line,
                "The attribute that starts here never closes its bracket, so the check cannot "
                "read the rest of the file; close the attribute with ].",
            )
        judge_meta(tokens[opener + 1 : closer], "#![" if inner else "#[", False, places)
        index = closer + 1
    return places


def judge_text(text: str) -> list[Place]:
    """Each place in the text of a Rust file that needs a change."""
    try:
        return judge_tokens(Lexer(text).run())
    except Unreadable as unreadable:
        return [Place(unreadable.line, unreadable.sentence)]


# Part 3: the files and the folders.

USAGE = (
    "pass the folders that hold the Rust files, as the gate does: "
    "python3 -I scripts/check_suppressions.py crates"
)


def judge_file(path: str) -> list[Finding]:
    try:
        with open(path, "rb") as file:
            data = file.read()
    except OSError as error:
        why = error.strerror or str(error)
        sentence = f"The file cannot be read ({why}); make it a file that can be read, or remove it."
        return [Finding(path, 0, sentence)]
    try:
        text = data.decode("utf-8")
    except UnicodeDecodeError as error:
        line = 1 + data.count(b"\n", 0, error.start)
        sentence = (
            "From this line on the file is not UTF-8 text, so the check cannot read it; "
            "save the file as UTF-8."
        )
        return [Finding(path, line, sentence)]
    return [Finding(path, place.line, place.sentence) for place in judge_text(text)]


def rust_files(folder: str) -> tuple[list[str], list[Finding]]:
    """Every `*.rs` file under the folder, and a finding for each folder that cannot be listed.

    A link to a folder is followed, because the compiler follows it too. Each folder is
    read once, so a link back to a folder above it ends the walk there.
    """
    files: list[str] = []
    findings: list[Finding] = []
    seen: set[str] = set()

    def cannot_list(error: OSError) -> None:
        why = error.strerror or str(error)
        sentence = (
            f"The folder cannot be read ({why}); make it a folder that can be read, or remove it."
        )
        findings.append(Finding(error.filename or folder, 0, sentence))

    for here, folders, names in os.walk(folder, followlinks=True, onerror=cannot_list):
        real = os.path.realpath(here)
        if real in seen:
            folders[:] = []
            continue
        seen.add(real)
        folders.sort()
        for name in sorted(names):
            path = os.path.join(here, name)
            # `.RS` counts too: on a file system that ignores case, as on most Macs, the
            # compiler finds `module.RS` when the code says `mod module;`.
            # A link that leads nowhere holds no code. An editor's lock file is one.
            if name.lower().endswith(".rs") and os.path.exists(path):
                files.append(path)
    return files, findings


def judge_folder(folder: str) -> tuple[int, list[Finding]]:
    """The number of Rust files under the folder, and the findings in them."""
    if not os.path.exists(folder):
        return 0, [Finding(folder, 0, f"There is no such folder; {USAGE}.")]
    if not os.path.isdir(folder):
        return 0, [Finding(folder, 0, f"This is a file and the check takes folders; {USAGE}.")]
    files, findings = rust_files(folder)
    for path in files:
        findings.extend(judge_file(path))
    return len(files), findings


class Parser(argparse.ArgumentParser):
    """An argument parser that exits 1 on a usage error, so the script has two exit codes."""

    def error(self, message: str) -> None:
        self.print_usage(sys.stderr)
        sys.stderr.write(f"{self.prog}: {message}\n")
        sys.exit(1)


def main() -> int:
    parser = Parser(
        description="Check that no Rust file suppresses a lint without a reason.",
        allow_abbrev=False,
    )
    parser.add_argument(
        "folders",
        nargs="+",
        metavar="FOLDER",
        help="a folder to search for *.rs files, such as crates",
    )
    args = parser.parse_args()

    files = 0
    findings: list[Finding] = []
    for folder in args.folders:
        count, found = judge_folder(folder)
        files += count
        findings.extend(found)
    if findings:
        places = "1 place" if len(findings) == 1 else f"{len(findings)} places"
        lines = [f"Suppression check failed in {places}:"]
        lines += [str(finding) for finding in sorted(findings)]
        raise Failure("\n".join(lines))
    files_word = "1 Rust file" if files == 1 else f"{files} Rust files"
    holds = "holds" if files == 1 else "hold"
    print(
        f"Suppressions pass. {files_word} under {', '.join(args.folders)} {holds} no #[allow(..)] "
        "and no #[expect(..)] without a reason.",
        flush=True,
    )
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Failure as failure:
        sys.stdout.flush()
        sys.stderr.write(f"{failure}\n")
        sys.exit(1)
