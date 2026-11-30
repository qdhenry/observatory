"""Writes the text of an HTML file, for the file of licence texts (deploy/Dockerfile).

    python3 -I deploy/html_to_text.py FILE.html > FILE.txt

Rust ships the notices of its standard library as HTML (COPYRIGHT-library.html). The text keeps
every word of the page, in its order:

- Each block element, such as a paragraph, a heading, an item of a list or a cell of a table,
  starts a line of its own, and an empty line separates two blocks.
- The words inside a block are joined by one space wherever the page has any space between them,
  also around an element inside the line, such as <b> or <a>.
- A link keeps its text, and its address follows in brackets, as "MIT (https://...)". The
  address is left out when it is the link's text already, and for a link to a place in the same
  page (an address that starts with "#").
- A <pre> keeps its lines and its indentation.
- Entities, such as &lt; and &#34;, become their characters.

It drops what is not text that a reader sees: the tags, the comments, and what <script> and
<style> hold. It exits 1, with one sentence, when it cannot read the file.

Run it with `-I`, as the build does, so that no file of the folder stands in for a module of the
standard library. It needs Python 3.9 or newer, and the standard library only.
"""

from __future__ import annotations

import html.parser
import sys

# The elements that a line starts and ends with.
BLOCKS = {
    "address", "article", "aside", "blockquote", "br", "caption", "dd", "details", "div", "dl",
    "dt", "figcaption", "figure", "footer", "h1", "h2", "h3", "h4", "h5", "h6", "header", "hr",
    "li", "main", "nav", "ol", "p", "pre", "section", "summary", "table", "td", "th", "title",
    "tr", "ul",
}

# The elements whose content is not text that a reader sees.
HIDDEN = {"script", "style"}


class Text(html.parser.HTMLParser):
    """The text of a page, as lines: see the module's documentation."""

    def __init__(self) -> None:
        super().__init__(convert_charrefs=True)
        self.lines: list[str] = []
        self.line = ""
        # The line ends owed before the next text: one for each edge of a block since the last
        # text. Two or more give one empty line.
        self.breaks = 0
        # A space is owed before the next word on the line.
        self.space = False
        self.hidden = 0
        self.in_pre = 0
        # The newline right after <pre> is not part of its text, as in a browser.
        self.pre_opened = False
        # For each open link: its address, and the words of its text so far.
        self.links: list[tuple[str | None, list[str]]] = []

    def written(self) -> bool:
        return bool(self.lines or self.line)

    def end_line(self) -> None:
        self.lines.append(self.line.rstrip())
        self.line = ""

    def owed(self) -> None:
        """Writes the line ends owed, or else the space owed. Nothing comes before the first text."""
        if self.written():
            if self.breaks:
                # A <pre> whose text ends with a line break has started the next line already.
                for _ in range(min(self.breaks, 2) - (not self.line)):
                    self.end_line()
            elif self.space and self.line and not self.line[-1].isspace():
                self.line += " "
        self.breaks = 0
        self.space = False

    def put(self, text: str) -> None:
        """Puts `text`, which holds no line break, on the line, after what is owed before it."""
        if text:
            self.owed()
            self.line += text

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        if tag in HIDDEN:
            self.hidden += 1
        if tag in BLOCKS:
            self.breaks += 1
        if tag == "pre":
            self.in_pre += 1
        self.pre_opened = tag == "pre"
        if tag == "a":
            self.links.append((dict(attrs).get("href"), []))

    def handle_endtag(self, tag: str) -> None:
        if tag in HIDDEN and self.hidden:
            self.hidden -= 1
        if tag == "pre" and self.in_pre:
            self.in_pre -= 1
        if tag == "a" and self.links:
            address, words = self.links.pop()
            address = (address or "").strip()
            if address and not address.startswith("#") and " ".join(words) != address:
                self.space = True
                self.put(f"({address})")
        if tag in BLOCKS:
            self.breaks += 1

    def handle_data(self, data: str) -> None:
        if self.hidden:
            return
        if self.in_pre:
            if self.pre_opened:
                data = data[2:] if data.startswith("\r\n") else data[1:] if data.startswith("\n") else data
            self.pre_opened = False
            self.verbatim(data)
        else:
            if data[:1].isspace():
                self.space = True
            for word in data.split():
                self.put(word)
                self.space = True
            self.space = data[-1:].isspace()
        for _, words in self.links:
            words.extend(data.split())

    def verbatim(self, data: str) -> None:
        """Writes the text of a <pre> as it is: its spaces stay, and each of its line breaks ends a line."""
        for number, piece in enumerate(data.replace("\r\n", "\n").split("\n")):
            if number:
                self.owed()
                self.end_line()
            self.put(piece)

    def text(self) -> str:
        lines = [*self.lines, self.line.rstrip()]
        return "\n".join(lines).strip("\n") + "\n"


def main(arguments: list[str]) -> int:
    if len(arguments) != 1:
        sys.stderr.write("usage: python3 -I deploy/html_to_text.py FILE.html > FILE.txt\n")
        return 1
    path = arguments[0]
    try:
        with open(path, encoding="utf-8") as page:
            content = page.read()
    except FileNotFoundError:
        sys.stderr.write(f"{path} does not exist; check the path, or build again.\n")
        return 1
    except (OSError, UnicodeDecodeError) as error:
        sys.stderr.write(f"{path} cannot be read as UTF-8 ({error}); check the file, or build again.\n")
        return 1
    parser = Text()
    parser.feed(content)
    # Without close(), the parser keeps text at the end of the page that it has not passed on yet.
    parser.close()
    sys.stdout.write(parser.text())
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
