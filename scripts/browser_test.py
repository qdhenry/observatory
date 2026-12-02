#!/usr/bin/env python3
"""The browser test of an installed Observatory: step G1 of wiki/plans/install-and-claim.md.

    python3 -I scripts/browser_test.py --dir FOLDER --tool OBSERVATORY [--browser auto|docker|PATH]
                                       [--images FILE] [--setup-code-on-stdin]
    python3 -I scripts/browser_test.py --check-browser [--browser auto|docker|PATH]

It drives a real Chromium through every screen of an install that runs and is not claimed yet,
as scripts/test-install.sh leaves one (its option --browser-test runs this script), and then
searches everything the install wrote for the secrets that the run saw. FOLDER is the install's
folder, and OBSERVATORY the host tool that made it.

The paths, in order. The test finds each field and button in the browser's accessibility tree, by
its role and its name, so it holds the accessible names too.

 1. The first page load: the page declares its icon, the icon answers 200 with an image type, and
    nothing asks for /favicon.ico. At the end of the run no request of any page may have been
    answered 404, but the test's own for its marker.
    Step 1: the textbox "Setup code" takes the code in small letters with a space, and the button
    "Continue" sends it. The page is closed and opened again: the app lands on step 2.
 2. Step 2: the textboxes "Your name", "Work email" and "Company name", with the return key from
    each of the first two to the next, which must get the focus and take typing; and one press of the
    button "Create a passkey", with a virtual authenticator of the browser (CTAP 2, internal, with
    resident keys and user verification). The app lands on the page of a signed-in person, which
    has "Sign out" and "Signed in as" with the typed name and work email; GET /api/v1/me gives
    them, the company and the role org_admin. Closed and opened again: the same page.
 3. "Sign out": the sign-in. Closed and opened again: still the sign-in. One press of "Sign in":
    signed in.
 4. A second claim, in a second browser without cookies: the app lands on the sign-in, POST
    /api/v1/setup/claim with the old code answers already_claimed, and `observatory setup-code`
    refuses and names `observatory reset-admin`.
 5. A third browser signs in with a copy of the passkey: a session from before the reset.
 6. A reset: `observatory reset-admin` prints a code; the first browser signs out, presses "I have
    a reset code", types the code in "Reset code" and presses "Check the code". Closed and opened
    again: the app shows the sign-in, because the reset's screen keeps a checked code in the
    page's memory only; the reset opens with an empty field, and the same code passes the check
    again. One press of "Create a passkey" makes the new passkey. Closed and opened again: still
    the sign-in, and nobody is signed in. Then the sign-in with the new passkey.
 7. After the reset: GET /api/v1/me in the third browser answers not_signed_in, and its copy of the
    old passkey is refused with sign_in_refused.
 8. The search below.
 9. With --images, the file that the install was made from: `observatory install --rewrite-files`
    runs a second time, as for an upgrade. It says that the install is claimed already, and the
    browser is still signed in. It makes the containers anew, and their logs with them, so the
    search comes before it, and a second time after it.

The search. The values: the setup code and the reset code (as printed, without the hyphen, in
small letters, and as typed); every session cookie's and every claim ticket's value, its bytes in
hex, and its SHA-256 digest; every value of the cookie of a sign-in's options, and the state
inside it; every challenge, as the client data carries it and in the other forms; and every
credential id. The places:

 - the logs of every container of the install, as `docker compose logs` gives them;
 - the results of the containers' health checks;
 - Docker's own files of those containers (their log files and what Docker wrote down of them),
   and of every container of the install that came and went while the host tool ran: the one-off containers
   `reset` and `admin`. A helper container copies them as they appear, because Docker removes a
   one-off container's files with it;
 - the files of the install's folder, but for the folder secrets/;
 - the rows of the audit log, read through the database's container, in a read-only transaction.

None may hold a value, and a place that cannot be read fails the test. For each kind of place the
test proves that the search can find a text there:

 - the containers' logs, and Docker's own log file of a container: a planted marker. The test asks
   the server for a path that holds a harmless random text, which the server logs;
 - Docker's log file of a one-off container: a second planted marker. The test runs the service
   `admin` once with the marker as a command that the program does not know, which the program
   says on standard error, and the helper must have caught that log file before Docker removed it.
   That run is the test's own, not the host tool's;
 - the health check results: known text, no marker. A probe prints only its own words, so the
   results must hold the words of the database's probe, and results of the server's;
 - the install's folder: known text, no marker. Only the install writes there, so install.toml
   must hold the address;
 - the audit log: known text, no marker. An event holds no free text, so the rows must hold the
   events of the claim, the sign-ins, the sign-outs and the reset.

The one-off container `reset` must have been seen, with no log at all: it has no file to search.
The two `admin` containers of the second run of the install must have been caught with their log
files, which are empty, because `admin prepare` and `admin migrate` print nothing when all is well.

What the health check results cover. Docker keeps the last five results of a container: about 25
seconds of the database's, and two and a half minutes of the server's. So the test reads them
right after each moment that a secret passed (the setup code sent, the account made, each
sign-in, `observatory reset-admin`, the reset code checked, the reset) and searches every
reading. A result older than that at each reading is not covered.

The run must have seen exactly one setup code, one reset code, one claim ticket, four sessions and
two credential ids. Of a sign-in's options and of challenges it must have seen at least one for
each answer that the test waited for: the app also asks for options by itself, so their number
depends on the timing. An answer of the API whose body the test cannot read fails the test.

The browser. `--browser auto`, the default, takes the browser that OBSERVATORY_BROWSER names, or
else a Chrome or Chromium of this machine. `--browser docker` runs the Chromium of one image,
pinned by its digest (BROWSER_IMAGE), on the network of the machine, which Docker for Linux gives
a container; a clean Ubuntu has no Chromium that is not a snap, and this needs none. The test
speaks the DevTools protocol through two pipes (--remote-debugging-pipe), so it opens no port.
`--check-browser` only says whether the test has a browser, which the install test asks before it
builds anything.

It needs Python 3.11 or newer with the standard library alone, Docker with its Compose plugin, and
a user who may use Docker. Nothing it prints holds a code or a token. Run it with `-I`.
"""

from __future__ import annotations

import sys

if sys.version_info < (3, 11):
    sys.stderr.write(
        "scripts/browser_test.py needs Python 3.11 or newer and this is Python %d.%d, so install a "
        "newer Python (on macOS: brew install python) and run it again.\n" % sys.version_info[:2]
    )
    sys.exit(1)

import argparse
import base64
import binascii
import gzip
import hashlib
import io
import json
import os
import queue
import re
import secrets as random_source
import shutil
import subprocess
import tarfile
import tempfile
import threading
import time
import tomllib
from collections.abc import Callable, Iterable, Mapping
from pathlib import Path

# The Chromium that --browser docker runs: chromedp's headless-shell (MIT; Chromium itself is
# BSD-3-Clause), version 159.0.8154.34, by the digest of its list of platforms (linux/amd64 and
# linux/arm64). Docker downloads it once, and checks the bytes against the digest.
BROWSER_IMAGE = (
    "chromedp/headless-shell:159.0.8154.34@sha256:5bb2432d550896f4cb4266c367c48d82e6e2ed61f71ced68687bb175d62ce312"
)
BROWSER_IN_IMAGE = "/headless-shell/headless-shell"

# Where a Chrome or Chromium is on a Mac, and what one is called on the PATH.
MAC_BROWSERS = (
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    "/Applications/Chromium.app/Contents/MacOS/Chromium",
    "~/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    "~/Applications/Chromium.app/Contents/MacOS/Chromium",
)
BROWSER_NAMES = ("chromium", "chromium-browser", "google-chrome", "google-chrome-stable", "chrome")

NO_BROWSER = (
    "the browser test found no Chrome or Chromium on this machine. Install Chromium (on macOS: brew install "
    "--cask chromium; on Linux: a chromium package that is not a snap), or name a browser with --browser "
    "<path> or OBSERVATORY_BROWSER, or pass --browser docker to run the pinned Chromium image in Docker. "
    "Then run the test again."
)

# The form of a setup code and of a reset code as the host tool prints them.
CODE = re.compile(r"[0-9A-Z]{4}-[0-9A-Z]{4}")
SETUP_CODE_LINE = re.compile(
    r"^    ([0-9A-Z]{4}-[0-9A-Z]{4})    works until the first account is made, and at most until .* UTC$", re.M
)
RESET_CODE_LINE = re.compile(r"^    ([0-9A-Z]{4}-[0-9A-Z]{4})    works once, and at most until .* UTC$", re.M)

# The names of the server's cookies on http, where a local trial runs, and on https.
SESSION_COOKIES = ("observatory-session", "__Host-observatory-session")
CLAIM_COOKIES = ("observatory-claim", "__Host-observatory-claim")
SIGN_IN_COOKIES = ("observatory-sign-in", "__Host-observatory-sign-in")

# What the test types at step 2. Made-up, and no secret.
PERSON = "Ada Byron"
EMAIL = "ada@northwind.example"
COMPANY = "Northwind Trading"

# The names that the test looks for in the app's accessibility tree, each with the keys of `words`
# in app/wording.ts that the screens take it from. The self-test reads those keys in that file and
# holds each name against the text under its key, so that a renamed field or button fails in the
# gate, and not only in this test, which the gate does not run. It also holds that the test looks
# for no textbox and no button that is not listed here.
TEXTBOXES = {
    "Setup code": ("setupCode.label",),
    "Your name": ("account.nameLabel",),
    "Work email": ("account.emailLabel",),
    "Company name": ("account.organisationLabel",),
    "Reset code": ("reset.label",),
}
BUTTONS = {
    "Continue": ("setupCode.send",),
    "Create a passkey": ("account.send", "reset.create"),
    "Sign out": ("signedIn.signOut",),
    "Sign in": ("signIn.send",),
    "I have a reset code": ("signIn.haveResetCode",),
    "Check the code": ("reset.check",),
    "Try again": ("problems.retry",),
}
# The heading of step 2, which must still be there after the return key.
HEADINGS = {"Create your account": ("screens.account.title",)}
# How the sentence of `words.signedIn.as` starts. The sentence goes on with the name and the work email.
SIGNED_IN_AS = "Signed in as"
SIGNED_IN_AS_KEY = "signedIn.as"

# How long the test waits for a screen, and for an answer of the server, in seconds.
WAIT = 45.0


class Failed(Exception):
    """The test failed. The text is one sentence for the person who runs it."""


class BrowserFailed(Failed):
    """The browser itself failed: it ended, or gave no answer. The end of its own messages is printed with it."""


def say(text: str) -> None:
    print(text, flush=True)


def passed(text: str) -> None:
    say(f"✓ {text}")


# --- The values to search for -------------------------------------------------------------------


def unpadded(text: str) -> str:
    return text.rstrip("=")


def decoded(text: str) -> bytes | None:
    """The bytes of base64 text, of either alphabet, with or without padding; None when it is none."""
    plain = unpadded(text).replace("-", "+").replace("_", "/")
    try:
        return base64.b64decode(plain + "=" * (-len(plain) % 4), validate=True)
    except (binascii.Error, ValueError):
        return None


def forms_of_bytes(data: bytes) -> dict[str, str]:
    """The ways a log could write some bytes: both base64 alphabets, and hex in both cases."""
    standard = base64.b64encode(data).decode()
    for_urls = base64.urlsafe_b64encode(data).decode()
    return {
        "in base64 for URLs": unpadded(for_urls),
        "in base64": unpadded(standard),
        "in hex": data.hex(),
        "in hex, capitals": data.hex().upper(),
    }


def forms_of_code(code: str) -> dict[str, str]:
    """A setup code or a reset code: as printed, without its hyphen, in small letters, as typed."""
    plain = code.replace("-", "")
    return {
        "as printed": code,
        "without its hyphen": plain,
        "in small letters": code.lower(),
        "in small letters, without its hyphen": plain.lower(),
        "as typed, with a space": typed_form(code),
    }


def typed_form(code: str) -> str:
    """How the test types a code: in small letters, with a space where the hyphen is."""
    return code.lower().replace("-", " ")


def forms_of_token(value: str) -> dict[str, str]:
    """A token of a cookie: its value, its bytes, and its SHA-256 digest, which the database holds."""
    forms = {"as the cookie holds it": value}
    data = decoded(value)
    if data is not None:
        for name, form in forms_of_bytes(data).items():
            forms.setdefault(f"its bytes {name}", form)
        for name, form in forms_of_bytes(hashlib.sha256(data).digest()).items():
            forms[f"its SHA-256 digest {name}"] = form
    for name, form in forms_of_bytes(hashlib.sha256(value.encode()).digest()).items():
        forms[f"the SHA-256 digest of its text {name}"] = form
    return forms


def forms_of_encoded(value: str) -> dict[str, str]:
    """A challenge or a credential id, given in base64: as given, and its bytes in every form."""
    forms = {"as given": unpadded(value)}
    data = decoded(value)
    if data is not None:
        for name, form in forms_of_bytes(data).items():
            forms[name] = form
    return forms


def forms_of_sign_in_cookie(value: str) -> dict[str, str]:
    """The cookie of a sign-in's options: `<state>.<signature>`, each in base64 for URLs."""
    forms = {"as the cookie holds it": value}
    state, dot, signature = value.partition(".")
    if dot:
        forms["its state"] = state
        forms["its signature"] = signature
        for name, form in forms_of_bytes(decoded(signature) or b"").items():
            if form:
                forms[f"its signature {name}"] = form
    return forms


def challenges_in(value: object) -> list[str]:
    """Every text under a key named `challenge`, anywhere in a JSON value."""
    found: list[str] = []
    if isinstance(value, dict):
        for key, inner in value.items():
            if key == "challenge" and isinstance(inner, str):
                found.append(inner)
            else:
                found.extend(challenges_in(inner))
    elif isinstance(value, list):
        for inner in value:
            found.extend(challenges_in(inner))
    return found


class Secrets:
    """Every value that no log may hold, under a name that says what it is, in each of its forms."""

    def __init__(self) -> None:
        self.values: dict[str, dict[str, str]] = {}
        self.counts: dict[str, int] = {}
        self.seen: set[tuple[str, str]] = set()

    def add(self, kind: str, value: str, forms: Mapping[str, str]) -> None:
        if (kind, value) in self.seen or not value:
            return
        self.seen.add((kind, value))
        self.counts[kind] = self.counts.get(kind, 0) + 1
        # A form shorter than 8 characters could stand in a log by chance; none is that short.
        self.values[f"{kind} {self.counts[kind]}"] = {name: form for name, form in forms.items() if len(form) >= 8}

    def code(self, kind: str, code: str) -> None:
        self.add(kind, code, forms_of_code(code))

    def cookie(self, name: str, value: str) -> None:
        """A cookie that the server set. The cookie of a sign-in's options also gives its challenge."""
        if name in SESSION_COOKIES:
            self.add("the session cookie", value, forms_of_token(value))
        elif name in CLAIM_COOKIES:
            self.add("the claim ticket's cookie", value, forms_of_token(value))
        elif name in SIGN_IN_COOKIES:
            self.add("the cookie of a sign-in's options", value, forms_of_sign_in_cookie(value))
            state = decoded(value.partition(".")[0])
            try:
                inside = json.loads(state) if state else None
            except ValueError:
                inside = None
            for challenge in challenges_in(inside):
                self.challenge(challenge)

    def challenge(self, value: str) -> None:
        self.add("the challenge", value, forms_of_encoded(value))

    def credential(self, value: str) -> None:
        self.add("the credential id", value, forms_of_encoded(value))

    def count(self, kind: str) -> int:
        return self.counts.get(kind, 0)

    def mask(self, text: str) -> str:
        """The text with every value, and everything of a code's form, hidden."""
        for forms in self.values.values():
            for form in forms.values():
                text = text.replace(form, "…")
        return CODE.sub("XXXX-XXXX", text)


def search(places: Mapping[str, bytes], values: Mapping[str, Mapping[str, str]]) -> list[str]:
    """Where a value stands: one line for each value, form and place, which names all three.

    The line never holds the value itself.
    """
    found = []
    for place, content in places.items():
        for value, forms in values.items():
            for form, text in forms.items():
                if text.encode() in content:
                    found.append(f"{place} holds {value}, {form}")
    return found


# --- The browser --------------------------------------------------------------------------------


def find_browser(
    choice: str,
    environ: Mapping[str, str],
    system: str,
    which: Callable[[str], str | None] = shutil.which,
    is_file: Callable[[str], bool] = os.path.isfile,
) -> str:
    """The browser's program for `choice`: a path, or `auto`. Raises `Failed` with what to install."""
    if choice != "auto":
        if not is_file(choice):
            raise Failed(f"--browser names {choice}, which is no file; name a Chrome or Chromium program.")
        return choice
    named = environ.get("OBSERVATORY_BROWSER", "")
    if named:
        if not is_file(named):
            raise Failed(f"OBSERVATORY_BROWSER names {named}, which is no file; name a Chrome or Chromium program.")
        return named
    if system == "Darwin":
        for path in MAC_BROWSERS:
            path = os.path.expanduser(path)
            if is_file(path):
                return path
    for name in BROWSER_NAMES:
        path = which(name)
        if path:
            return path
    raise Failed(NO_BROWSER)


# What every Chromium of the test runs with. A page of the test is the install's own, and nothing else.
BROWSER_OPTIONS = (
    "--remote-debugging-pipe",
    "--no-first-run",
    "--no-default-browser-check",
    "--disable-background-networking",
    "--disable-component-update",
    "--disable-sync",
    "--disable-extensions",
    "--disable-dev-shm-usage",
    "--password-store=basic",
    "--use-mock-keychain",
    "--window-size=1280,900",
)

# The browser reads the protocol from its file 3 and writes it to its file 4. A shell gives it the
# test's two pipes under those numbers, and then becomes the browser.
WITH_PIPES = 'exec "$0" "$@" 3<&0 4>&1'


def browser_command(program: str, profile: str) -> list[str]:
    """The command that starts a browser of this machine, headless, with the protocol on its pipes."""
    return ["sh", "-c", WITH_PIPES, program, "--headless=new", f"--user-data-dir={profile}", *BROWSER_OPTIONS, "about:blank"]


def docker_browser_command(name: str) -> list[str]:
    """The command that starts the pinned Chromium in a container on the machine's own network.

    The sandbox of Chromium needs rights that a container does not have, so it is off; the
    container stands in for it: no capability, no new privileges, a user that is not root, and a
    file system that cannot be written but for /tmp. The container logs nowhere: what it writes is
    the protocol, with every code and cookie of the run, and Docker would keep it in a log file.
    """
    return [
        "docker", "run", "--rm", "--interactive", "--name", name, "--network", "host", "--log-driver", "none",
        "--user", "1000:1000", "--cap-drop", "ALL", "--security-opt", "no-new-privileges:true",
        "--read-only", "--tmpfs", "/tmp", "--env", "HOME=/tmp", "--entrypoint", "sh", BROWSER_IMAGE,
        "-c", WITH_PIPES, BROWSER_IN_IMAGE, "--no-sandbox", "--user-data-dir=/tmp/profile", *BROWSER_OPTIONS,
        "about:blank",
    ]  # fmt: skip


class Browser:
    """A running browser, and the DevTools protocol on its two pipes: JSON messages, each ended by a zero byte."""

    def __init__(self, command: list[str]) -> None:
        # What the browser writes on standard error. It is a file of its own, outside the browser's
        # profile, so that it is still there when the browser has ended; `close` removes it.
        self.errors = tempfile.NamedTemporaryFile(prefix="observatory-browser-messages.", delete=False)  # noqa: SIM115
        self.process = subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=self.errors)
        self.incoming: queue.Queue[dict | None] = queue.Queue()
        self.sent = 0
        self.answers: dict[int, dict] = {}
        self.listeners: dict[str, Callable[[str, dict], None]] = {}
        threading.Thread(target=self._read, daemon=True).start()

    def _read(self) -> None:
        rest = b""
        assert self.process.stdout is not None
        while True:
            chunk = self.process.stdout.read1(1 << 16)
            if not chunk:
                self.incoming.put(None)
                return
            *messages, rest = (rest + chunk).split(b"\0")
            for message in messages:
                self.incoming.put(json.loads(message))

    def _take(self, timeout: float) -> bool:
        """Reads one message, waiting at most `timeout` seconds. False when none came."""
        try:
            message = self.incoming.get(timeout=max(timeout, 0.001))
        except queue.Empty:
            return False
        if message is None:
            raise BrowserFailed("the browser ended before the test did.")
        if "id" in message:
            self.answers[message["id"]] = message
        else:
            listener = self.listeners.get(message.get("sessionId", ""))
            if listener:
                listener(message["method"], message.get("params", {}))
        return True

    def call(self, method: str, params: dict | None = None, session: str | None = None, timeout: float = 30.0) -> dict:
        """Sends one command and gives its result. Events that come meanwhile go to their pages."""
        self.sent += 1
        number = self.sent
        message: dict = {"id": number, "method": method, "params": params or {}}
        if session:
            message["sessionId"] = session
        assert self.process.stdin is not None
        try:
            self.process.stdin.write(json.dumps(message).encode() + b"\0")
            self.process.stdin.flush()
        except OSError as error:
            raise BrowserFailed(f"the browser took no command ({error}).") from None
        end = time.monotonic() + timeout
        while number not in self.answers:
            if not self._take(end - time.monotonic()) and time.monotonic() >= end:
                raise BrowserFailed(f"the browser gave no answer to {method} within {timeout:.0f} seconds.")
        answer = self.answers.pop(number)
        if "error" in answer:
            raise ProtocolError(method, answer["error"].get("message", ""))
        return answer.get("result", {})

    def rest(self, seconds: float) -> None:
        """Reads what the browser says for `seconds`."""
        end = time.monotonic() + seconds
        while (left := end - time.monotonic()) > 0:
            self._take(left)

    def last_messages(self, mask: Callable[[str], str], lines: int = 15) -> str:
        """The end of what the browser wrote on standard error, each line through `mask`, for a failure.

        A browser writes no page content there, but nothing is printed that `mask` has not seen.
        """
        try:
            self.errors.flush()
            written = Path(self.errors.name).read_bytes()[-8000:].decode(errors="replace")
        except OSError:
            return ""
        kept = [line for line in written.splitlines() if line.strip()][-lines:]
        if not kept:
            return "\n  The browser wrote no message of its own."
        return "\n  The browser's own last messages:\n" + "\n".join(f"    {mask(line)}" for line in kept)

    def close(self) -> None:
        if self.process.poll() is None:
            try:
                self.call("Browser.close", timeout=5)
            except (Failed, ProtocolError):
                pass
        try:
            self.process.wait(timeout=10)
        except subprocess.TimeoutExpired:
            self.process.kill()
            self.process.wait()
        for stream in (self.process.stdin, self.process.stdout, self.errors):
            if stream is not None:
                try:
                    stream.close()
                except OSError:
                    pass
        Path(self.errors.name).unlink(missing_ok=True)


class ProtocolError(Exception):
    """The browser refused a command."""

    def __init__(self, method: str, message: str) -> None:
        super().__init__(f"{method}: {message}")


def text_of_nodes(nodes: Iterable[dict]) -> str:
    """Every text of an accessibility tree in its order, joined by single spaces."""
    texts = []
    for node in nodes:
        if node.get("ignored") or node.get("role", {}).get("value") != "StaticText":
            continue
        texts.append(str(node.get("name", {}).get("value", "")))
    return " ".join(" ".join(texts).split())


def focused_node(nodes: Iterable[dict]) -> tuple[str, str] | None:
    """The role and the name of the node that has the keyboard focus, but for the page itself."""
    for node in nodes:
        role = node.get("role", {}).get("value")
        if node.get("ignored") or role in ("RootWebArea", "WebArea"):
            continue
        for held in node.get("properties", []):
            if held.get("name") == "focused" and held.get("value", {}).get("value") is True:
                return str(role), str(node.get("name", {}).get("value", ""))
    return None


def find_node(nodes: Iterable[dict], role: str, name: str, starts: bool = False) -> dict | None:
    """The first node of the accessibility tree with this role and name that is not ignored."""
    for node in nodes:
        if node.get("ignored"):
            continue
        if node.get("role", {}).get("value") != role:
            continue
        found = node.get("name", {}).get("value", "")
        if found == name or (starts and isinstance(found, str) and found.startswith(name)):
            return node
    return None


def cookies_set_by(headers: Mapping[str, str]) -> list[tuple[str, str]]:
    """The name and value of each cookie that an answer's headers set. The protocol joins them with line breaks."""
    found = []
    for key, value in headers.items():
        if key.lower() != "set-cookie":
            continue
        for line in value.split("\n"):
            name, equals, rest = line.partition("=")
            if equals:
                found.append((name.strip(), rest.split(";", 1)[0].strip()))
    return found


class Device:
    """The passkeys of one person's device. A page's virtual authenticator ends with the page, so
    the test keeps what it held, and gives it to the next page of the same browser."""

    def __init__(self) -> None:
        self.credentials: list[dict] = []

    def copy(self) -> Device:
        other = Device()
        other.credentials = [dict(credential) for credential in self.credentials]
        return other

    def ids(self) -> list[str]:
        return [credential["credentialId"] for credential in self.credentials]


class Page:
    """One open page of the app, in one browser context, with the context's device."""

    def __init__(self, browser: Browser, context: str, device: Device, address: str, secrets: Secrets) -> None:
        self.browser = browser
        self.device = device
        self.address = address
        self.secrets = secrets
        self.requests: dict[str, dict] = {}
        self.order: list[str] = []
        # The requests whose answer's headers came. The browser may tell of the headers before it
        # tells of the request, so they are kept by the request's id, apart from the requests.
        self.with_headers: set[str] = set()
        self.target = browser.call("Target.createTarget", {"url": "about:blank", "browserContextId": context})["targetId"]
        self.session = browser.call("Target.attachToTarget", {"targetId": self.target, "flatten": True})["sessionId"]
        browser.listeners[self.session] = self._hear
        for domain in ("Page", "Network", "Accessibility", "DOM"):
            self.call(f"{domain}.enable")
        self.call("WebAuthn.enable")
        self.authenticator = self.call(
            "WebAuthn.addVirtualAuthenticator",
            {
                "options": {
                    "protocol": "ctap2",
                    "transport": "internal",
                    "hasResidentKey": True,
                    "hasUserVerification": True,
                    "isUserVerified": True,
                    "automaticPresenceSimulation": True,
                }
            },
        )["authenticatorId"]
        for credential in device.credentials:
            self.call("WebAuthn.addCredential", {"authenticatorId": self.authenticator, "credential": credential})
        self.call("Page.navigate", {"url": address + "/"})

    def call(self, method: str, params: dict | None = None, timeout: float = 30.0) -> dict:
        return self.browser.call(method, params, self.session, timeout)

    # What the page asked the server, and what the server set.

    def _hear(self, method: str, params: dict) -> None:
        if method == "Network.requestWillBeSent":
            request = params["request"]
            if params["requestId"] not in self.requests:
                self.order.append(params["requestId"])
            self.requests[params["requestId"]] = {
                "method": request["method"],
                "path": request["url"].removeprefix(self.address),
                "status": None,
                "finished": False,
                "failed": False,
                "body": None,
            }
        elif method == "Network.responseReceived":
            request = self.requests.get(params["requestId"])
            if request is not None:
                request["status"] = params["response"]["status"]
        elif method == "Network.responseReceivedExtraInfo":
            # The answer's headers as they came, with the cookies that no script of the page can read.
            self.with_headers.add(params["requestId"])
            for name, value in cookies_set_by(params.get("headers", {})):
                self.secrets.cookie(name, value)
        elif method in ("Network.loadingFinished", "Network.loadingFailed"):
            request = self.requests.get(params["requestId"])
            if request is not None:
                request["finished"] = True
                request["failed"] = method == "Network.loadingFailed"

    def mark(self) -> int:
        """A place in the list of requests: `answer` looks only at what came after it."""
        return len(self.order)

    def _body(self, identifier: str) -> dict:
        """The JSON body of a finished request, read once. A body that cannot be read fails the test:
        an answer whose challenge the test never saw would never be searched for."""
        request = self.requests[identifier]
        if request["body"] is None:
            # Nothing to read: an answer without a body, or a request that the page gave up.
            if request["status"] in (204, 304) or request["status"] is None or request["failed"]:
                request["body"] = {}
                return request["body"]
            try:
                text = self.call("Network.getResponseBody", {"requestId": identifier}).get("body", "")
                request["body"] = json.loads(text) if text else {}
            except (ProtocolError, ValueError) as error:
                raise Failed(
                    f"the test could not read the answer to {request['method']} {request['path']} ({type(error).__name__}), "
                    "so a challenge in it would not be searched for."
                ) from None
            for challenge in challenges_in(request["body"]):
                self.secrets.challenge(challenge)
        return request["body"]

    def answer(self, method: str, path: str, since: int, wait: float = WAIT) -> tuple[int, dict]:
        """The status and the JSON body of the first answer to `method path` among the requests after `since`."""
        end = time.monotonic() + wait
        while True:
            for identifier in self.order[since:]:
                request = self.requests[identifier]
                if request["method"] == method and request["path"] == path and request["finished"]:
                    return request["status"] or 0, self._body(identifier)
            if time.monotonic() >= end:
                raise Failed(f"the page got no answer to {method} {path} within {wait:.0f} seconds.{self.shown()}")
            self.browser.rest(0.1)

    def asked(self, method: str, path: str, since: int) -> int:
        """How many requests `method path` the page made after `since`."""
        return sum(
            1 for identifier in self.order[since:]
            if self.requests[identifier]["method"] == method and self.requests[identifier]["path"] == path
        )  # fmt: skip

    def _open_requests(self) -> list[str]:
        """The requests of the API that are still under way, or whose headers the test has not seen yet."""
        return [
            f"{request['method']} {request['path']} (" + ("answered" if request["status"] else "no answer yet")
            + ("" if request["finished"] else ", not ended") + ("" if identifier in self.with_headers else ", headers not seen") + ")"
            for identifier, request in self.requests.items()
            if request["path"].startswith("/api/")
            and not (request["finished"] and (identifier in self.with_headers or request["failed"] or request["status"] is None))
        ]

    def settle(self, wait: float = WAIT) -> None:
        """Waits until no request of the page to the API is under way, and has been none for a moment;
        then reads every answer of the API that the test has not read, for the challenges in them.

        The app asks by itself, as for new options after an answer; a press, or the end of the
        page, that came in the middle of such a request would miss its cookie and its challenge.
        """
        end = time.monotonic() + wait
        quiet_since = None
        while True:
            self.browser.rest(0.05)
            if self._open_requests():
                quiet_since = None
            elif quiet_since is None:
                quiet_since = time.monotonic()
            elif time.monotonic() - quiet_since >= 0.4:
                break
            if time.monotonic() >= end:
                raise Failed(
                    f"requests of the page were still under way after {wait:.0f} seconds: " + ", ".join(self._open_requests())
                )
        for identifier in list(self.order):
            request = self.requests[identifier]
            if request["path"].startswith("/api/") and request["finished"]:
                self._body(identifier)

    def fetch(self, method: str, path: str, body: dict | None = None) -> tuple[int, dict]:
        """A request of the page's own script to the server, with the browser's cookies: the status and the JSON body."""
        options: dict = {"method": method, "cache": "no-store"}
        if body is not None:
            options["headers"] = {"content-type": "application/json"}
            options["body"] = json.dumps(body)
        script = (
            f"fetch({json.dumps(path)}, {json.dumps(options)})"
            ".then(async (answer) => JSON.stringify({status: answer.status, text: await answer.text()}))"
        )
        result = self.call("Runtime.evaluate", {"expression": script, "awaitPromise": True, "returnByValue": True})
        if "exceptionDetails" in result:
            raise Failed(f"the page could not ask the server for {method} {path}.")
        got = json.loads(result["result"]["value"])
        try:
            return got["status"], json.loads(got["text"]) if got["text"] else {}
        except ValueError:
            raise Failed(f"the answer to {method} {path} ({got['status']}) is no JSON.") from None

    # What the page shows, as a screen reader gets it.

    def nodes(self) -> list[dict]:
        return self.call("Accessibility.getFullAXTree")["nodes"]

    def find(self, role: str, name: str) -> dict | None:
        return find_node(self.nodes(), role, name)

    def wait_for(self, role: str, name: str, wait: float = WAIT) -> dict:
        end = time.monotonic() + wait
        while True:
            node = self.find(role, name)
            if node is not None:
                return node
            if time.monotonic() >= end:
                raise Failed(f"the page shows no {role} named \"{name}\" after {wait:.0f} seconds.{self.shown()}")
            self.browser.rest(0.2)

    def has(self, role: str, name: str) -> bool:
        return self.find(role, name) is not None

    def text(self) -> str:
        """Every text of the page in its order, joined by single spaces: a sentence that the page
        breaks over two lines is two texts in the tree, and one sentence here."""
        return text_of_nodes(self.nodes())

    def wait_for_text(self, sentence: str, wait: float = WAIT) -> None:
        end = time.monotonic() + wait
        while sentence not in self.text():
            if time.monotonic() >= end:
                raise Failed(f"the page does not say \"{sentence}\" after {wait:.0f} seconds.{self.shown()}")
            self.browser.rest(0.2)

    def shown(self) -> str:
        """What the page shows now, for the sentence of a failure, with every secret hidden."""
        try:
            lines = []
            for node in self.nodes():
                role = node.get("role", {}).get("value")
                name = node.get("name", {}).get("value", "")
                if node.get("ignored") or not name or role in ("generic", "none", "InlineTextBox", "RootWebArea"):
                    continue
                lines.append(f"    {role}: {self.secrets.mask(str(name))}")
            return "\n  The page shows:\n" + "\n".join(lines) if lines else "\n  The page shows nothing."
        except (Failed, ProtocolError):
            return ""

    def _middle(self, node: dict) -> tuple[float, float]:
        backend = node["backendDOMNodeId"]
        self.call("DOM.scrollIntoViewIfNeeded", {"backendNodeId": backend})
        quad = self.call("DOM.getContentQuads", {"backendNodeId": backend})["quads"][0]
        return sum(quad[0::2]) / 4, sum(quad[1::2]) / 4

    def press(self, role: str, name: str) -> None:
        """One click of the mouse in the middle of the thing, as a person makes it."""
        x, y = self._middle(self.wait_for(role, name))
        self.call("Input.dispatchMouseEvent", {"type": "mouseMoved", "x": x, "y": y})
        for kind in ("mousePressed", "mouseReleased"):
            self.call("Input.dispatchMouseEvent", {"type": kind, "x": x, "y": y, "button": "left", "clickCount": 1})

    def value(self, name: str) -> str:
        """What the textbox holds."""
        return self.wait_for("textbox", name).get("value", {}).get("value", "")

    def type(self, name: str, text: str) -> None:
        """Clicks the textbox and types the text into it, then checks that the textbox holds it."""
        self.press("textbox", name)
        self.call("Input.insertText", {"text": text})
        end = time.monotonic() + 10
        while self.value(name) != text:
            if time.monotonic() >= end:
                raise Failed(f"the textbox \"{name}\" does not hold what the test typed into it.{self.shown()}")
            self.browser.rest(0.1)

    def tab(self) -> None:
        """The Tab key: the person leaves the field."""
        key = {"key": "Tab", "code": "Tab", "windowsVirtualKeyCode": 9, "nativeVirtualKeyCode": 9}
        self.call("Input.dispatchKeyEvent", {"type": "rawKeyDown", **key})
        self.call("Input.dispatchKeyEvent", {"type": "keyUp", **key})

    def return_key(self) -> None:
        """The return key, in the field that has the focus."""
        key = {"key": "Enter", "code": "Enter", "windowsVirtualKeyCode": 13, "nativeVirtualKeyCode": 13}
        self.call("Input.dispatchKeyEvent", {"type": "keyDown", "text": "\r", "unmodifiedText": "\r", **key})
        self.call("Input.dispatchKeyEvent", {"type": "keyUp", **key})

    def focused(self) -> tuple[str, str] | None:
        """The role and the name of the thing that has the keyboard focus, as the accessibility tree says."""
        return focused_node(self.nodes())

    def wait_for_focus(self, role: str, name: str, after: str, wait: float = 10.0) -> None:
        end = time.monotonic() + wait
        while self.focused() != (role, name):
            if time.monotonic() >= end:
                found = self.focused()
                where = f"in the {found[0]} \"{found[1]}\"" if found else "nowhere"
                raise Failed(f"after {after} the focus is {where}, and not in the {role} \"{name}\".{self.shown()}")
            self.browser.rest(0.1)

    def not_found(self, but: Iterable[str] = ()) -> list[str]:
        """The requests of the page that were answered 404, but those of the paths `but`."""
        return [
            f"{request['method']} {request['path']}"
            for request in self.requests.values()
            if request["status"] == 404 and request["path"] not in but
        ]

    def icons(self) -> list[tuple[str, int, str]]:
        """The icons that the page declares: the address of each, with the status and the type that it answers with."""
        script = (
            "Promise.all([...document.querySelectorAll('link[rel~=\"icon\"]')].map(async (link) => {"
            " const answer = await fetch(link.href, {cache: 'no-store'});"
            " return [link.href, answer.status, answer.headers.get('content-type') || '']; }))"
            ".then((found) => JSON.stringify(found))"
        )
        result = self.call("Runtime.evaluate", {"expression": script, "awaitPromise": True, "returnByValue": True})
        if "exceptionDetails" in result:
            raise Failed("the page could not ask for the icon that it declares.")
        return [(address, status, kind) for address, status, kind in json.loads(result["result"]["value"])]

    # The device.

    def held(self) -> list[str]:
        """The credential ids that the page's authenticator holds now."""
        credentials = self.call("WebAuthn.getCredentials", {"authenticatorId": self.authenticator})["credentials"]
        return [credential["credentialId"] for credential in credentials]

    def keep_passkeys(self) -> None:
        """Takes what the page's authenticator holds now into the device, and into the values to search for."""
        self.device.credentials = self.call("WebAuthn.getCredentials", {"authenticatorId": self.authenticator})["credentials"]
        for identifier in self.device.ids():
            self.secrets.credential(identifier)

    def close(self) -> None:
        """Closes the page, once nothing of it is under way and every answer has been read."""
        self.settle()
        self.keep_passkeys()
        self.browser.call("Target.closeTarget", {"targetId": self.target})
        self.browser.listeners.pop(self.session, None)


# --- The install --------------------------------------------------------------------------------


def run(command: list[str], stdin: bytes | None = None, timeout: float = 300.0) -> subprocess.CompletedProcess[bytes]:
    try:
        return subprocess.run(command, input=stdin, capture_output=True, check=False, timeout=timeout)
    except FileNotFoundError:
        raise Failed(f"{command[0]} is not on this machine; install it, then run the test again.") from None
    except subprocess.TimeoutExpired:
        raise Failed(f"{command[0]} {command[1]} did not end within {timeout:.0f} seconds.") from None


def text_of(ran: subprocess.CompletedProcess[bytes]) -> str:
    return (ran.stdout + b"\n" + ran.stderr).decode(errors="replace")


class Install:
    """A running install: its folder, its Compose project, its address, and the host tool that made it."""

    def __init__(self, folder: Path, tool: Path) -> None:
        self.folder = folder
        self.tool = tool
        try:
            record = tomllib.loads((folder / "install.toml").read_text(encoding="utf-8"))
            settings = tomllib.loads((folder / "settings.toml").read_text(encoding="utf-8"))
            self.project: str = record["project"]
            self.address: str = record["address"]
            self.database: str = settings["database"]["name"]
        except (OSError, KeyError, tomllib.TOMLDecodeError):
            raise Failed(f"{folder} holds no install that the test can read; name the folder of a running install with --dir.") from None

    def compose(self, *arguments: str, stdin: bytes | None = None) -> subprocess.CompletedProcess[bytes]:
        return run(
            ["docker", "compose", "--project-name", self.project, "--file", str(self.folder / "compose.yaml"), *arguments],
            stdin=stdin,
        )

    def host_tool(self, *arguments: str) -> subprocess.CompletedProcess[bytes]:
        return run([str(self.tool), *arguments], stdin=b"")

    def containers(self) -> dict[str, str]:
        """The id of each container of the install, running or not, by its name."""
        ran = run(
            ["docker", "ps", "--all", "--no-trunc", "--filter", f"label=com.docker.compose.project={self.project}",
             "--format", "{{.ID}} {{.Names}}"]
        )  # fmt: skip
        if ran.returncode != 0:
            raise Failed("Docker did not list the install's containers; check that Docker runs, then run the test again.")
        return {name: identifier for identifier, name in (line.split() for line in ran.stdout.decode().splitlines())}

    def image_of_the_database(self) -> str:
        ran = self.compose("config", "--format", "json")
        try:
            return json.loads(ran.stdout)["services"]["database"]["image"]
        except (ValueError, KeyError):
            raise Failed("docker compose could not read the install's container file.") from None

    def logs(self) -> bytes:
        ran = self.compose("logs", "--no-color", "--no-log-prefix")
        if ran.returncode != 0:
            raise Failed("docker compose gave no logs of the install.")
        return ran.stdout + ran.stderr

    def health(self) -> dict[str, bytes]:
        """The health check results that Docker holds now, by container: the last five of each.

        A container without a health check, as the front, has none. A container that Docker
        cannot be asked about fails the test: a place that was not read is not a clean place.
        """
        results = {}
        for name, identifier in self.containers().items():
            ran = run(["docker", "inspect", "--format", "{{json .State.Health}}", identifier])
            if ran.returncode != 0:
                raise Failed(f"Docker gave no health check results of the container {name}: " + ran.stderr.decode(errors="replace").strip())
            if ran.stdout.strip() not in (b"null", b""):
                results[name] = ran.stdout
        if not results:
            raise Failed("Docker gave the health check results of no container of the install.")
        return results

    def files(self) -> dict[str, bytes]:
        """Every file of the install's folder but the documented secrets, the folder secrets/."""
        found = {}
        for path in sorted(self.folder.rglob("*")):
            relative = path.relative_to(self.folder)
            if relative.parts[0] == "secrets" or not path.is_file():
                continue
            try:
                found[f"the file {relative} of the install's folder"] = path.read_bytes()
            except OSError:
                raise Failed(f"the test cannot read {path}, which is no documented secret.") from None
        return found

    def audit_log(self) -> bytes:
        """Every row of the audit log, as JSON, read in a transaction that cannot write."""
        ran = self.compose(
            "exec", "-T", "--env", "PGOPTIONS=-c default_transaction_read_only=on", "database",
            "psql", "--no-psqlrc", "--username", "postgres", "--dbname", self.database, "--tuples-only", "--no-align",
            "--set", "ON_ERROR_STOP=1", "--command", "SELECT row_to_json(event) FROM audit_event AS event",
        )  # fmt: skip
        if ran.returncode != 0:
            raise Failed("the database's container gave no rows of the audit log: " + ran.stderr.decode(errors="replace").strip())
        return ran.stdout


# The helper that copies Docker's files of each container of the install that appears after it
# started: what Docker wrote down of the container, and its log files. Docker removes a one-off
# container's files with the container, within a second or so of its start; this loop looks 20
# times a second. It leaves the containers of every other Compose project alone: it reads what
# Docker wrote down of a new container, sees another project's name or none, and never opens
# that container's folder again.
CATCHER = r"""
set -u
declare -A skip
for folder in /logs/*; do skip[${folder##*/}]=1; done
mkdir /spool/new
touch /spool/ready
while :; do
  for folder in /logs/*; do
    id=${folder##*/}
    [ -n "${skip[$id]:-}" ] && continue
    if [ ! -d "/spool/new/$id" ]; then
      [ -s "$folder/config.v2.json" ] || continue
      if ! grep -q -F "\"com.docker.compose.project\":\"$PROJECT\"" "$folder/config.v2.json" 2>/dev/null; then
        skip[$id]=1
        continue
      fi
    fi
    mkdir -p "/spool/new/$id"
    for file in "$folder"/config.v2.json "$folder"/hostconfig.json "$folder"/*-json.log*; do
      [ -e "$file" ] && cp "$file" "/spool/new/$id/" 2>/dev/null
    done
    [ -d "$folder/local-logs" ] && cp -r "$folder/local-logs" "/spool/new/$id/" 2>/dev/null
  done
  sleep 0.05
done
"""


def files_of_archive(archive: bytes) -> dict[str, bytes]:
    """The files of a tar archive by their paths. A file that Docker compressed is given as it was."""
    found = {}
    with tarfile.open(fileobj=io.BytesIO(archive)) as opened:
        for member in opened:
            if not member.isfile():
                continue
            content = opened.extractfile(member)
            data = content.read() if content else b""
            if member.name.endswith(".gz"):
                try:
                    data = gzip.decompress(data)
                except (OSError, EOFError):
                    pass
            found[member.name.removeprefix("./")] = data
    return found


class LogCatcher:
    """A container that reads Docker's own files of the containers, which only root on the machine can."""

    def __init__(self, install: Install) -> None:
        self.install = install
        self.name = f"{install.project}-browser-test-logs"
        self.running = False

    def start(self) -> None:
        root = run(["docker", "info", "--format", "{{.DockerRootDir}}"]).stdout.decode().strip()
        if not root:
            raise Failed("Docker did not say where it keeps its files; check that Docker runs, then run the test again.")
        ran = run(
            ["docker", "run", "--detach", "--rm", "--name", self.name, "--network", "none", "--user", "0:0",
             "--cap-drop", "ALL", "--cap-add", "DAC_READ_SEARCH", "--security-opt", "no-new-privileges:true",
             "--read-only", "--tmpfs", "/spool", "--volume", f"{root}/containers:/logs:ro",
             "--env", f"PROJECT={self.install.project}",
             "--entrypoint", "bash", self.install.image_of_the_database(), "-c", CATCHER]
        )  # fmt: skip
        if ran.returncode != 0:
            raise Failed("Docker did not start the helper that reads its log files: " + ran.stderr.decode(errors="replace").strip())
        self.running = True
        end = time.monotonic() + 30
        while run(["docker", "exec", self.name, "test", "-e", "/spool/ready"]).returncode != 0:
            if time.monotonic() >= end:
                raise Failed(
                    f"the helper that reads Docker's log files did not get ready; it needs Docker's folder {root}/containers, "
                    "which a Docker without root rights does not give."
                )
            time.sleep(0.2)

    def _archive(self, *arguments: str) -> dict[str, bytes]:
        ran = run(["docker", "exec", self.name, "tar", "--create", "--ignore-failed-read", *arguments])
        if ran.returncode not in (0, 1) or not ran.stdout:
            raise Failed("the helper that reads Docker's log files gave no files: " + ran.stderr.decode(errors="replace").strip())
        return files_of_archive(ran.stdout)

    def came_and_went(self) -> dict[str, bytes]:
        """Docker's files of every container that appeared since the helper started, by `<id>/<file>`."""
        time.sleep(0.2)
        return self._archive("--directory", "/spool/new", ".")

    def files_of(self, identifiers: Iterable[str]) -> dict[str, bytes]:
        """Docker's files of these containers now: what it wrote down of each, and its log files."""
        found = {}
        for identifier in identifiers:
            for name, data in self._archive("--directory", "/logs", "--exclude", "mounts", identifier).items():
                if name.endswith((".json", ".log")) or "/local-logs/" in name or "-json.log" in name:
                    found[name] = data
        return found

    def stop(self) -> None:
        if self.running:
            run(["docker", "kill", self.name])
            self.running = False


def one_offs(caught: Mapping[str, bytes], project: str, service: str) -> dict[str, dict[str, bytes]]:
    """Of the files that the helper caught, those of the one-off containers of this service, by container."""
    found: dict[str, dict[str, bytes]] = {}
    for name, data in caught.items():
        identifier, _, file = name.partition("/")
        if file != "config.v2.json":
            continue
        try:
            labels = json.loads(data).get("Config", {}).get("Labels", {})
        except ValueError:
            continue
        if labels.get("com.docker.compose.project") == project and labels.get("com.docker.compose.service") == service:
            found[identifier] = {other.partition("/")[2]: content for other, content in caught.items() if other.startswith(identifier + "/")}
    return found


def log_files(files: Mapping[str, bytes]) -> dict[str, bytes]:
    """Of one container's files, its log files."""
    return {name: data for name, data in files.items() if name.startswith("local-logs/") or "-json.log" in name}


# --- The test -----------------------------------------------------------------------------------

# The names of the places that are searched. `search_everything` proves for each kind that the
# search can find something in it.
LOGS = "the logs of the install's containers (docker compose logs)"
AUDIT = "the rows of the audit log"
HEALTH = "the results of the health check of "
FILE = "the file "
DOCKER_FILE = "Docker's file "
CAME_AND_WENT = " of a container that came and went "

# What the database's health check prints, with every probe: the words of pg_isready.
HEALTH_WORDS = "accepting connections"


def keep_readings(kept: dict[str, bytes], results: Mapping[str, bytes], moment: str) -> None:
    """Adds one reading of each container's health check results to `kept`, under a name of its own.

    The name carries a running number: the test reads at one moment more than once, as after each
    of its sign-ins, and a later reading must not take the place of an earlier one.
    """
    for container, result in results.items():
        kept[f"{HEALTH}{container}, reading {len(kept) + 1} ({moment})"] = result


def is_log_file(file: str) -> bool:
    """Whether a file of Docker's folder of a container is one of its log files."""
    return file.startswith("local-logs/") or "-json.log" in file


class Run:
    """One run of the test against one install."""

    def __init__(self, install: Install, browser: Browser, images: Path | None, secrets: Secrets) -> None:
        self.install = install
        self.browser = browser
        self.images = images
        self.secrets = secrets
        self.catcher = LogCatcher(install)
        self.marker = "g1-marker-" + random_source.token_hex(12)
        self.one_off_marker = "g1-one-off-marker-" + random_source.token_hex(12)
        self.caught: dict[str, bytes] = {}
        self.health: dict[str, bytes] = {}
        self.pages: list[Page] = []
        # How many answers with options the test waited for: each gave one challenge at least.
        self.sign_in_options = 0
        self.other_options = 0

    def context(self) -> str:
        """A new browser of its own: no cookie, no storage."""
        return self.browser.call("Target.createBrowserContext")["browserContextId"]

    def open(self, context: str, device: Device) -> Page:
        page = Page(self.browser, context, device, self.install.address, self.secrets)
        self.pages.append(page)
        return page

    def expect_the_icon(self, page: Page) -> None:
        """The first page load: the page declares its icon, the icon is an image, and nothing asked for /favicon.ico."""
        page.settle()
        icons = page.icons()
        if not icons:
            raise Failed("the page declares no icon; a browser then asks for /favicon.ico, which the server does not have.")
        for address, status, kind in icons:
            if status != 200 or not kind.startswith("image/"):
                raise Failed(f"the icon that the page declares, {address}, answered {status} with the type \"{kind}\", and not 200 with an image.")
        asked = [request["path"] for request in page.requests.values()]
        if any(path.split("?")[0] == "/favicon.ico" for path in asked):
            raise Failed("the first page load asked for /favicon.ico.")
        missing = page.not_found()
        if missing:
            raise Failed("requests of the first page load were answered 404: " + ", ".join(missing))
        passed(f"The first page load made {len(asked)} requests, none for /favicon.ico and none answered 404; the page's declared icon is an image ({icons[0][2]})")

    def expect_nothing_missing(self) -> None:
        """No request of any page of the run was answered 404, but the test's own for its marker."""
        missing = [found for page in self.pages for found in page.not_found(but=(f"/api/v1/{self.marker}",))]
        if missing:
            raise Failed("requests of the run were answered 404: " + ", ".join(sorted(set(missing))))
        requests = sum(len(page.requests) for page in self.pages)
        passed(f"None of the {requests} requests of the run's {len(self.pages)} pages was answered 404, but the test's own for its marker")

    def read_health(self, moment: str) -> None:
        """Keeps the health check results as they are now. Docker keeps the last five of a container:
        about 25 seconds of the database's, and two and a half minutes of the server's. So the test
        reads them at each moment that a secret has just passed, and searches them all at the end."""
        keep_readings(self.health, self.install.health(), moment)

    def expect_signed_in(self, page: Page) -> None:
        """The page of a signed-in person: "Sign out", and "Signed in as" with the typed name and work email."""
        page.wait_for("button", "Sign out")
        end = time.monotonic() + WAIT
        while True:
            said = page.text()
            start = said.find(SIGNED_IN_AS)
            if start >= 0 and PERSON in said[start:] and EMAIL in said[start:]:
                return
            if time.monotonic() >= end:
                raise Failed(f"the page does not say \"{SIGNED_IN_AS}\" with the name and the work email that were typed.{page.shown()}")
            page.browser.rest(0.2)

    def expect_sign_in(self, page: Page) -> None:
        page.wait_for("button", "Sign in")
        for role, name in (("textbox", "Setup code"), ("textbox", "Reset code"), ("button", "Sign out")):
            if page.has(role, name):
                raise Failed(f"the page shows the sign-in together with the {role} \"{name}\".{page.shown()}")

    def expect_me(self, page: Page, whose: str) -> None:
        """GET /api/v1/me says who is signed in: the typed name, work email and company, and the role org_admin."""
        wanted = {"name": PERSON, "email": EMAIL, "organisation_name": COMPANY, "roles": ["org_admin"]}
        status, body = page.fetch("GET", "/api/v1/me")
        if status != 200 or body != wanted:
            raise Failed(
                f"GET /api/v1/me answered {status} to {whose}, and not 200 with the name, the work email and the company "
                f"that were typed and the role org_admin: {self.secrets.mask(json.dumps(body))}"
            )

    def expect_not_signed_in(self, page: Page, when: str) -> None:
        status, body = page.fetch("GET", "/api/v1/me")
        if (status, body.get("error", {}).get("code")) != (401, "not_signed_in"):
            raise Failed(f"GET /api/v1/me answered {status} {when}, and not 401 not_signed_in.")

    def sign_in(self, page: Page, since: int) -> tuple[int, dict]:
        """Presses "Sign in" once, and gives the server's answer.

        `since` is a mark from before the sign-in showed: the options must have come after it, so
        that an answer of an earlier sign-in of the same page does not count. The app asks for
        the options by itself; the press comes once they are there and nothing is under way.
        """
        self.expect_sign_in(page)
        status, _ = page.answer("POST", "/api/v1/sign-in/options", since)
        if status != 200:
            raise Failed(f"POST /api/v1/sign-in/options answered {status}.")
        self.sign_in_options += 1
        page.settle()
        pressed = page.mark()
        page.press("button", "Sign in")
        answer = page.answer("POST", "/api/v1/sign-in", pressed)
        page.keep_passkeys()
        self.read_health("after a sign-in")
        return answer

    def claim_and_account(self, first: str, device: Device, code: str) -> Page:
        say("\n-- Step 1: the setup code")
        page = self.open(first, device)
        page.wait_for("textbox", "Setup code")
        self.expect_the_icon(page)
        page.type("Setup code", typed_form(code))
        since = page.mark()
        page.press("button", "Continue")
        status, _ = page.answer("POST", "/api/v1/setup/claim", since)
        if status != 200:
            raise Failed(f"the printed setup code, typed in small letters with a space, was answered {status}.")
        self.read_health("after the setup code was sent")
        page.wait_for("textbox", "Your name")
        passed("The textbox \"Setup code\" and the button \"Continue\" lead to step 2")
        page.close()
        page = self.open(first, device)
        page.wait_for("textbox", "Your name")
        if page.has("textbox", "Setup code"):
            raise Failed("closed and opened again after step 1, the page shows step 1 again." + page.shown())
        passed("Closed and opened again, the app lands on step 2")

        say("\n-- Step 2: the first account, with a passkey")
        # The return key takes a person from one field to the next. Until step F5 it ended the page
        # for good in a real browser: the app gave the next field a selection, which the browser
        # refuses for an email field. So after each return key the focus must be in the next
        # field, the heading must still be there, and the next field must take what is typed.
        page.type("Your name", PERSON)
        page.return_key()
        page.wait_for_focus("textbox", "Work email", "the return key in \"Your name\"")
        page.wait_for("heading", "Create your account", wait=5)
        page.type("Work email", EMAIL)
        page.return_key()
        page.wait_for_focus("textbox", "Company name", "the return key in \"Work email\"")
        page.wait_for("heading", "Create your account", wait=5)
        passed("The return key leads from \"Your name\" to \"Work email\" and on to \"Company name\", and the page goes on working")
        since = page.mark()
        page.type("Company name", COMPANY)
        # The app asks for the passkey's options by itself once the person leaves the last field,
        # and makes a passkey only at a press that finds them in hand (app/setup/accountFlow.ts).
        # So the test leaves the field with the Tab key, waits for the options, and presses once.
        page.tab()
        status, _ = page.answer("POST", "/api/v1/setup/account/options", since)
        if status != 200:
            raise Failed(f"POST /api/v1/setup/account/options answered {status}.{page.shown()}")
        self.other_options += 1
        page.settle()
        pressed = page.mark()
        page.press("button", "Create a passkey")
        status, _ = page.answer("POST", "/api/v1/setup/account", pressed)
        if status != 200:
            raise Failed(f"POST /api/v1/setup/account answered {status}.{page.shown()}")
        self.read_health("after the first account was made")
        self.expect_signed_in(page)
        page.keep_passkeys()
        if len(device.credentials) != 1:
            raise Failed(f"the virtual authenticator holds {len(device.credentials)} passkeys after step 2, and not one.")
        passed(
            "\"Your name\", \"Work email\", \"Company name\" and one press of \"Create a passkey\" make the account; "
            "the page has \"Sign out\" and \"Signed in as\" with the typed name and work email"
        )
        self.expect_me(page, "the browser that made the account")
        passed("GET /api/v1/me gives the typed name, work email and company, and the role org_admin")
        page.close()
        page = self.open(first, device)
        self.expect_signed_in(page)
        passed("Closed and opened again, the app shows the signed-in page")
        return page

    def sign_out(self, page: Page) -> int:
        """Presses "Sign out", and gives a mark from before the press, for the sign-in that follows."""
        page.settle()
        since = page.mark()
        page.press("button", "Sign out")
        status, _ = page.answer("POST", "/api/v1/sign-out", since)
        if status != 204:
            raise Failed(f"POST /api/v1/sign-out answered {status}.")
        self.expect_sign_in(page)
        return since

    def out_and_in(self, first: str, device: Device, page: Page) -> Page:
        say("\n-- Sign out, and sign in")
        self.sign_out(page)
        passed("\"Sign out\" leads to the sign-in")
        self.expect_not_signed_in(page, "after the sign-out")
        page.close()
        page = self.open(first, device)
        self.expect_sign_in(page)
        passed("Closed and opened again, the app shows the sign-in")
        status, _ = self.sign_in(page, 0)
        if status != 200:
            raise Failed(f"the sign-in with the passkey was answered {status}.{page.shown()}")
        self.expect_signed_in(page)
        self.expect_me(page, "the browser that signed in")
        passed("One press of \"Sign in\", with the passkey, leads to the signed-in page")
        return page

    def second_claim(self, code: str) -> None:
        say("\n-- A second claim, in a browser without cookies")
        page = self.open(self.context(), Device())
        self.expect_sign_in(page)
        passed("The app lands on the sign-in")
        status, body = page.fetch("POST", "/api/v1/setup/claim", {"code": code})
        if (status, body.get("error", {}).get("code")) != (409, "already_claimed"):
            raise Failed(f"POST /api/v1/setup/claim with the old setup code answered {status}, and not 409 already_claimed.")
        passed("POST /api/v1/setup/claim with the old setup code answers 409 already_claimed")
        page.close()
        ran = self.install.host_tool("setup-code", "--dir", str(self.install.folder))
        said = text_of(ran)
        if CODE.search(said):
            raise Failed("observatory setup-code printed a code for an install that is claimed.")
        if ran.returncode != 1 or "The install is claimed already, so it needs no setup code" not in said or "reset-admin" not in said:
            raise Failed(
                f"observatory setup-code ended with status {ran.returncode} for a claimed install, and did not say that "
                "the install is claimed already and name reset-admin: " + self.secrets.mask(said.strip())
            )
        passed("observatory setup-code refuses, says that the install is claimed already, and names reset-admin")

    def session_before_the_reset(self, device: Device) -> tuple[str, Device, Page]:
        say("\n-- A session from before the reset, in a third browser")
        third = self.context()
        copy = device.copy()
        page = self.open(third, copy)
        status, _ = self.sign_in(page, 0)
        if status != 200:
            raise Failed(f"the sign-in of the third browser, with a copy of the passkey, was answered {status}.")
        self.expect_signed_in(page)
        self.expect_me(page, "the third browser")
        passed("A third browser signs in with a copy of the passkey, and GET /api/v1/me answers 200")
        return third, copy, page

    def reset_code(self) -> str:
        ran = self.install.host_tool("reset-admin", "--dir", str(self.install.folder))
        said = text_of(ran)
        found = RESET_CODE_LINE.search(ran.stdout.decode(errors="replace"))
        for code in CODE.findall(said):
            self.secrets.code("the reset code", code)
        if ran.returncode != 0 or not found:
            raise Failed(f"observatory reset-admin ended with status {ran.returncode} and printed no reset code: " + self.secrets.mask(said.strip()))
        if self.install.address not in said:
            raise Failed("observatory reset-admin did not print the install's address.")
        return found.group(1)

    def check_the_reset_code(self, page: Page, code: str) -> None:
        """Opens the reset from the sign-in, types the code, and presses "Check the code" once."""
        page.press("button", "I have a reset code")
        if page.value("Reset code") != "":
            raise Failed("the textbox \"Reset code\" of a reset that was just opened is not empty." + page.shown())
        page.type("Reset code", typed_form(code))
        since = page.mark()
        page.press("button", "Check the code")
        status, _ = page.answer("POST", "/api/v1/reset/options", since)
        if status != 200:
            raise Failed(f"the printed reset code, typed in small letters with a space, was answered {status}.{page.shown()}")
        self.other_options += 1
        page.wait_for("button", "Create a passkey")

    def reset(self, first: str, device: Device, page: Page) -> Page:
        say("\n-- A reset of the first org admin")
        old = device.ids()
        code = self.reset_code()
        self.caught |= self.catcher.came_and_went()
        self.read_health("after observatory reset-admin")
        passed("observatory reset-admin prints the address and a reset code")
        self.sign_out(page)
        self.check_the_reset_code(page, code)
        self.read_health("after the reset code was checked")
        passed("\"I have a reset code\", \"Reset code\" and \"Check the code\": the server takes the code")

        # The reset's screen keeps the checked code in the page's memory only, never in its storage
        # or its address (app/setup/resetFlow.ts), and nobody is signed in. So a page that is closed
        # and opened again knows nothing of the reset: it shows the sign-in, the reset opens with
        # an empty field, and the code, which a check does not use up, is typed and checked again.
        page.close()
        page = self.open(first, device)
        self.expect_sign_in(page)
        self.check_the_reset_code(page, code)
        passed(
            "Closed and opened again after the check, the app shows the sign-in, and the reset opens with an empty field; "
            "the same code passes the check again"
        )
        page.settle()
        pressed = page.mark()
        page.press("button", "Create a passkey")
        status, _ = page.answer("POST", "/api/v1/reset", pressed)
        if status != 200:
            raise Failed(f"POST /api/v1/reset answered {status}.{page.shown()}")
        self.read_health("after the reset")
        self.expect_sign_in(page)
        page.keep_passkeys()
        if len(device.credentials) != 1 or device.ids() == old:
            raise Failed("the virtual authenticator does not hold one new passkey in the old one's place after the reset.")
        self.expect_not_signed_in(page, "after the reset, which must start no session")
        passed("One press of \"Create a passkey\" makes the new passkey, and the app shows the sign-in; nobody is signed in")
        page.close()
        page = self.open(first, device)
        self.expect_sign_in(page)
        self.expect_not_signed_in(page, "on a page opened after the reset")
        passed("Closed and opened again after the reset, the app shows the sign-in, and nobody is signed in")
        status, _ = self.sign_in(page, 0)
        if status != 200:
            raise Failed(f"the sign-in with the new passkey was answered {status}.{page.shown()}")
        self.expect_signed_in(page)
        self.expect_me(page, "the browser that signed in with the new passkey")
        passed("One press of \"Sign in\", with the new passkey, leads to the signed-in page")
        status, body = page.fetch("POST", "/api/v1/reset/options", {"code": code})
        if (status, body.get("error", {}).get("code")) != (410, "reset_code_expired"):
            raise Failed(f"the used reset code was answered {status}, and not 410 reset_code_expired.")
        passed("The used reset code answers 410 reset_code_expired")
        return page

    def after_the_reset(self, third: str, copy: Device, page: Page) -> None:
        say("\n-- After the reset: the old session and the old passkey")
        self.expect_not_signed_in(page, "with a session from before the reset")
        passed("GET /api/v1/me with the session from before the reset answers 401 not_signed_in")
        page.close()
        page = self.open(third, copy)
        status, body = self.sign_in(page, 0)
        if (status, body.get("error", {}).get("code")) != (403, "sign_in_refused"):
            raise Failed(f"the sign-in with the old passkey was answered {status}, and not 403 sign_in_refused.")
        # The sign-in stays, and its button reads "Try again" under the sentence of the refusal.
        page.wait_for("button", "Try again")
        if page.has("button", "Sign out"):
            raise Failed("the old passkey led to the signed-in page after the reset." + page.shown())
        self.expect_not_signed_in(page, "after the sign-in with the old passkey")
        passed(f"\"Sign in\" with the old passkey answers {status} sign_in_refused, and nobody is signed in")
        page.close()

    def install_again(self, page: Page) -> None:
        say("\n-- observatory install --rewrite-files again, as for an upgrade")
        port = self.install.address.rpartition(":")[2] if self.install.address.count(":") == 2 else "80"
        ran = self.install.host_tool(
            "install", "--local", "--port", port, "--dir", str(self.install.folder), "--images", str(self.images),
            "--accept-earlier-data", "--rewrite-files",
        )  # fmt: skip
        said = text_of(ran)
        if ran.returncode != 0 or "The install is claimed already" not in said or CODE.search(said):
            raise Failed(f"the second run of the install ended with status {ran.returncode}, or did not say that the install is claimed already: " + self.secrets.mask(said.strip()))
        self.caught |= self.catcher.came_and_went()
        passed("The second run of the install says that the install is claimed already, and prints no code")
        self.expect_me(page, "the signed-in browser after the second run of the install")
        passed("The browser is still signed in after it")

    def plant_the_markers(self, page: Page) -> None:
        """Puts a harmless random text where the search must then find it.

        The first marker goes into the server's log through the front, as the path of a request,
        which the server logs. The second goes into the log file of a one-off container: the
        service admin is run once with the marker as a command it does not know, and says so on
        standard error. That is not a path of the host tool; it proves that the helper catches the
        log file of a container that lives a third of a second, and that the search reads it.
        """
        status, _ = page.fetch("GET", f"/api/v1/{self.marker}")
        if status != 404:
            raise Failed(f"the request that plants the marker in the server's log was answered {status}, and not 404.")
        ran = self.install.compose("--profile", "admin", "run", "--rm", "--no-deps", "-T", "admin", "admin", self.one_off_marker)
        if ran.returncode != 2 or self.one_off_marker.encode() not in ran.stderr:
            raise Failed(f"the one-off container that plants the second marker ended with status {ran.returncode}, and not with 2 and the marker.")
        self.caught |= self.catcher.came_and_went()

    def places(self) -> dict[str, bytes]:
        """Everything that is searched, by a name that says what it is. A place that cannot be read fails the test."""
        containers = self.install.containers()
        places: dict[str, bytes] = {LOGS: self.install.logs(), AUDIT: self.install.audit_log()}
        self.read_health("at the search")
        places |= self.health
        places |= self.install.files()
        by_id = {identifier: name for name, identifier in containers.items()}
        for name, data in self.catcher.files_of(containers.values()).items():
            identifier, _, file = name.partition("/")
            places[f"{DOCKER_FILE}{file} of the container {by_id[identifier]}"] = data
        self.caught |= self.catcher.came_and_went()
        for name, data in self.caught.items():
            identifier, _, file = name.partition("/")
            places[f"{DOCKER_FILE}{file}{CAME_AND_WENT}({identifier[:12]})"] = data
        return places

    def prove_the_search(self, places: Mapping[str, bytes], admin: bool) -> None:
        """Proves, for each kind of place, that the search can find a text in it."""
        containers = self.install.containers()
        server = next((name for name in containers if name.endswith("-server-1")), "")

        def holds(text: str, kind: Callable[[str], bool]) -> bool:
            among = {name: data for name, data in places.items() if kind(name)}
            return bool(search(among, {"the control": {"as it is": text}}))

        def docker_log_of(container: str) -> Callable[[str], bool]:
            return lambda name: name.startswith(DOCKER_FILE) and name.endswith(f" of the container {container}") and is_log_file(name.removeprefix(DOCKER_FILE))

        if not holds(self.marker, lambda name: name == LOGS):
            raise Failed("the search did not find the marker in the logs that docker compose gives, so it proves nothing.")
        if not server or not holds(self.marker, docker_log_of(server)):
            raise Failed("the search did not find the marker in Docker's own log file of the server, so it proves nothing.")
        passed("Planted marker: found in the server's log, through docker compose and in Docker's own log file")
        if not holds(self.one_off_marker, lambda name: CAME_AND_WENT in name and is_log_file(name.removeprefix(DOCKER_FILE))):
            raise Failed("the search did not find the second marker in the log file of the one-off container that printed it; the helper missed that file.")
        passed("Planted marker: found in Docker's log file of a one-off container, which Docker has removed since")

        # The three kinds below take no text from outside, so the control is a text that must be there.
        if not holds(HEALTH_WORDS, lambda name: name.startswith(HEALTH) and "-database-1" in name):
            raise Failed(f"the health check results of the database, as the test read them, do not hold \"{HEALTH_WORDS}\".")
        if not any(name.startswith(HEALTH) and "-server-1" in name and b'"Output"' in data for name, data in places.items()):
            raise Failed("the health check results of the server, as the test read them, hold no result.")
        passed(
            f"Known text, no marker (a probe prints only its own words): the {sum(name.startswith(HEALTH) for name in places)} readings "
            "of the health check results hold the database's probe's words, and the server's results"
        )
        if not holds(self.install.address, lambda name: name == f"{FILE}install.toml of the install's folder"):
            raise Failed("the install's folder, as the test read it, holds no install.toml with the address.")
        passed("Known text, no marker (only the install writes there): the files of the install's folder hold the address")
        rows = places[AUDIT].count(b"\n")
        for event in ("install.claimed", "account.signed_in", "account.signed_out", "account.reset"):
            if not holds(f'"{event}"', lambda name: name == AUDIT):
                raise Failed(f"the rows of the audit log, as the test read them, hold no event {event}.")
        passed(
            f"Known text, no marker (an event holds no free text): the {rows} rows of the audit log hold the claim, "
            "the sign-ins, the sign-outs and the reset"
        )

        resets = one_offs(self.caught, self.install.project, "reset")
        if not resets:
            raise Failed("the helper did not see the one-off container reset, so Docker's log files of it were not searched.")
        for identifier, files in resets.items():
            try:
                driver = json.loads(files.get("hostconfig.json", b"{}")).get("LogConfig", {}).get("Type")
            except ValueError:
                driver = None
            if driver != "none" or log_files(files):
                raise Failed(f"the one-off container reset ({identifier[:12]}) had a log (driver {driver}); the reset code must reach no log.")
        passed("The one-off container reset was seen, and it had no log: there is no file of it to search")
        if admin:
            # admin prepare and admin migrate print nothing when all is well, so their log files are empty.
            admins = {
                identifier: files
                for identifier, files in one_offs(self.caught, self.install.project, "admin").items()
                if self.one_off_marker.encode() not in files.get("config.v2.json", b"")
            }
            if len(admins) != 2 or not all(log_files(files) for files in admins.values()):
                raise Failed(f"the helper caught the log files of {len(admins)} one-off containers admin of the second run of the install, and not of its two.")
            size = sum(len(data) for files in admins.values() for data in log_files(files).values())
            passed(f"The log files of the install's 2 one-off containers admin were caught before Docker removed them ({size} bytes)")

    def expect_every_value(self) -> None:
        """Fails unless the run saw as many values of each kind as its paths give."""
        # Exactly: the paths give these numbers, whatever the timing. Four sessions: the claim, the
        # sign-in after the sign-out, the third browser's, and the one with the new passkey.
        exactly = {
            "the setup code": 1, "the reset code": 1, "the claim ticket's cookie": 1, "the session cookie": 4,
            "the credential id": 2,
        }  # fmt: skip
        # At least: the app also asks for a sign-in's options by itself (when the sign-in shows,
        # after each answer, before the ones it holds grow old), so their number depends on the
        # timing. Each answer that the test waited for gave one cookie and one challenge.
        at_least = {
            "the cookie of a sign-in's options": self.sign_in_options,
            "the challenge": self.sign_in_options + self.other_options,
        }
        for kind, wanted in exactly.items():
            if self.secrets.count(kind) != wanted:
                raise Failed(f"the run saw {self.secrets.count(kind)} of \"{kind}\", and its paths give exactly {wanted}; the search would miss one, or the product made one too many.")
        for kind, least in at_least.items():
            if self.secrets.count(kind) < least:
                raise Failed(f"the run saw {self.secrets.count(kind)} of \"{kind}\", and its paths give at least {least}; the search would miss some.")

    def search_everything(self, when: str, admin: bool) -> None:
        """Searches every place for every value. `admin`: the install's one-off containers admin ran since the helper started."""
        say(f"\n-- Searching what the install wrote for every secret of this run, {when}")
        places = self.places()
        self.prove_the_search(places, admin)
        self.expect_every_value()
        found = search(places, self.secrets.values)
        if found:
            raise Failed("a secret of this run was found where it must not be:\n  " + "\n  ".join(found))
        forms = sum(len(forms) for forms in self.secrets.values.values())
        counts = ", ".join(f"{count} of {kind.removeprefix('the ')}" for kind, count in sorted(self.secrets.counts.items()))
        passed(f"None of {len(self.secrets.values)} values ({counts}), in {forms} forms, is in any of {len(places)} places")

    def all(self, code: str) -> None:
        self.secrets.code("the setup code", code)
        self.catcher.start()
        try:
            first = self.context()
            device = Device()
            page = self.claim_and_account(first, device, code)
            page = self.out_and_in(first, device, page)
            self.second_claim(code)
            third, copy, other = self.session_before_the_reset(device)
            page = self.reset(first, device, page)
            self.after_the_reset(third, copy, other)
            self.plant_the_markers(page)
            page.settle()
            self.search_everything("after the reset", admin=False)
            # The second run of the install makes every container anew, and with it its log; so
            # the search above comes before it, and another one after it.
            if self.images is None:
                say("\n-- The install is not run a second time: the test was given no --images")
            else:
                self.install_again(page)
                self.plant_the_markers(page)
                page.settle()
                self.search_everything("after the second run of the install", admin=True)
            page.close()
            self.expect_nothing_missing()
        finally:
            self.catcher.stop()


def new_setup_code(install: Install) -> str:
    ran = install.host_tool("setup-code", "--dir", str(install.folder))
    found = SETUP_CODE_LINE.search(ran.stdout.decode(errors="replace"))
    if ran.returncode != 0 or not found:
        raise Failed(
            "observatory setup-code printed no setup code; the browser test needs an install that runs and is not claimed: "
            + CODE.sub("XXXX-XXXX", text_of(ran).strip())
        )
    return found.group(1)


def arguments(given: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        prog="scripts/browser_test.py",
        description="The browser test of an installed Observatory (step G1). The comment at the top of the script says what it does.",
    )
    parser.add_argument("--dir", type=Path, help="the folder of a running install that is not claimed")
    parser.add_argument("--tool", type=Path, help="the host tool observatory that made the install")
    parser.add_argument("--check-browser", action="store_true", help="only check that the test has a browser, and end")
    parser.add_argument("--browser", default="auto", help="auto (the default), docker, or the path of a Chrome or Chromium")
    parser.add_argument("--images", type=Path, help="the images file of the install; with it the install is run a second time")
    parser.add_argument(
        "--setup-code-on-stdin", action="store_true",
        help="read the install's setup code from standard input; without it the test makes a new one with observatory setup-code",
    )  # fmt: skip
    options = parser.parse_args(given)
    if not options.check_browser and (options.dir is None or options.tool is None):
        parser.error("the test needs --dir and --tool")
    return options


def main(given: list[str]) -> int:
    options = arguments(given)
    if options.check_browser:
        try:
            if options.browser != "docker":
                find_browser(options.browser, os.environ, os.uname().sysname)
        except Failed as failure:
            sys.stderr.write(f"error: {failure}\n")
            return 1
        return 0
    profile = tempfile.mkdtemp(prefix="observatory-browser-test.")
    browser = None
    secrets = Secrets()
    try:
        install = Install(options.dir.resolve(), options.tool.resolve())
        if options.setup_code_on_stdin:
            code = sys.stdin.readline().strip()
            if not CODE.fullmatch(code):
                raise Failed("standard input gave no setup code of the form XXXX-XXXX.")
        else:
            code = new_setup_code(install)
        if options.browser == "docker":
            command = docker_browser_command(f"{install.project}-browser-test")
            if run(["docker", "image", "inspect", BROWSER_IMAGE]).returncode != 0:
                say(f"Downloading the pinned Chromium image for the browser test (once): {BROWSER_IMAGE}")
                if run(["docker", "pull", "--quiet", BROWSER_IMAGE], timeout=900).returncode != 0:
                    raise Failed(f"Docker could not download {BROWSER_IMAGE}; check the network, then run the test again.")
        else:
            command = browser_command(find_browser(options.browser, os.environ, os.uname().sysname), profile)
        browser = Browser(command)
        product = browser.call("Browser.getVersion").get("product", "a browser")
        say(f"The browser test drives {product} against {install.address}")
        Run(install, browser, options.images.resolve() if options.images else None, secrets).all(code)
    except (Failed, ProtocolError) as failure:
        said = str(failure) if isinstance(failure, Failed) else f"the browser refused a command of the test ({failure})."
        # When the browser itself failed, the end of its own messages, which often say why. The
        # file of them is removed with the browser below, so they are printed here.
        told = browser is not None and isinstance(failure, (BrowserFailed, ProtocolError))
        messages = browser.last_messages(secrets.mask) if told else ""
        sys.stderr.write(f"error: {said}{messages}\n")
        return 1
    finally:
        if browser is not None:
            browser.close()
        shutil.rmtree(profile, ignore_errors=True)
    say("\nThe browser test passed.")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
