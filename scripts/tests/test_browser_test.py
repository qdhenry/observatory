#!/usr/bin/env python3
"""The self-test of scripts/browser_test.py, the browser test of an installed Observatory.

The browser test itself needs an install and a browser, and is no part of the gate; this self-test
is. It proves, without Docker and without a browser, what the test rests on: the forms of each
secret that it searches for, that the search finds a value and never prints it, how it finds a
browser and what it says when there is none, the DevTools protocol on two pipes against a made-up
browser, how a page waits for its requests and reads their answers against a stand-in for the
browser, and how it reads the accessibility tree, cookies, Docker's files of a container and the
host tool's lines. It also holds each name that the test looks for against the key of `words` in
app/wording.ts that the screen takes it from, and that no script hands a code to a program as an
argument.

    python3 -I scripts/tests/test_browser_test.py              run every test
    python3 -I scripts/tests/test_browser_test.py -k search    run the tests with that word
    python3 -I scripts/tests/test_browser_test.py -v           name each test

It needs Python 3.11 or newer and a shell.
"""

from __future__ import annotations

import sys

# The same guard as in the gate's other self-tests, for a run by hand with an old Python.
if sys.version_info < (3, 11):
    sys.stderr.write(
        "scripts/tests/test_browser_test.py needs Python 3.11 or newer and this is Python %d.%d, "
        "so install a newer Python (on macOS: brew install python) and run it again.\n"
        % sys.version_info[:2]
    )
    sys.exit(1)

import base64
import gzip
import hashlib
import importlib.util
import io
import json
import os
import re
import subprocess
import tarfile
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
SCRIPT = REPO / "scripts" / "browser_test.py"
WORDING = REPO / "app" / "wording.ts"
HOST_TOOL = REPO / "crates" / "observatory-cli" / "src"
TEST_INSTALL = REPO / "scripts" / "test-install.sh"

# `-I` leaves the script's folder out of the import path, so the script is loaded by its path.
spec = importlib.util.spec_from_file_location("browser_test", SCRIPT)
assert spec is not None and spec.loader is not None
browser_test = importlib.util.module_from_spec(spec)
sys.modules["browser_test"] = browser_test
spec.loader.exec_module(browser_test)

# A made-up browser: it reads the protocol from its file 3 and writes it to its file 4, as Chromium
# does with --remote-debugging-pipe. It sends an event before each answer, cuts one answer in two
# writes, refuses a method it does not know, and ends when it is told to.
FAKE_BROWSER = r"""
import json, os, time
rest = b""
def send(message):
    data = json.dumps(message).encode() + b"\0"
    os.write(4, data[:7]); time.sleep(0.01); os.write(4, data[7:])
while True:
    chunk = os.read(3, 65536)
    if not chunk:
        break
    *messages, rest = (rest + chunk).split(b"\0")
    for raw in messages:
        asked = json.loads(raw)
        if asked["method"] == "Test.end":
            os.write(2, b"first line\n\n[1:2:ERROR:page.cc] the reset code K7QM-4XPA and the cookie " + b"t" * 43 + b"\nlast line\n")
            raise SystemExit(0)
        if asked["method"] == "Test.silent":
            continue
        send({"method": "Test.event", "params": {"before": asked["id"]}, "sessionId": asked.get("sessionId", "")})
        if asked["method"] == "Browser.getVersion":
            send({"id": asked["id"], "result": {"product": "Made-up/1.0"}})
        elif asked["method"] == "Test.echo":
            send({"id": asked["id"], "result": {"params": asked["params"], "session": asked.get("sessionId")}})
        else:
            send({"id": asked["id"], "error": {"code": -32601, "message": "'" + asked["method"] + "' wasn't found"}})
"""


def token(data: bytes) -> str:
    return base64.urlsafe_b64encode(data).decode().rstrip("=")


class FormsTest(unittest.TestCase):
    def test_a_code_has_the_forms_printed_plain_small_and_typed(self) -> None:
        forms = browser_test.forms_of_code("K7QM-4XPA")
        self.assertEqual(
            set(forms.values()), {"K7QM-4XPA", "K7QM4XPA", "k7qm-4xpa", "k7qm4xpa", "k7qm 4xpa"}
        )
        self.assertEqual(browser_test.typed_form("K7QM-4XPA"), "k7qm 4xpa")

    def test_a_token_has_its_value_its_bytes_and_the_digest_that_the_database_holds(self) -> None:
        data = bytes(range(32))
        forms = set(browser_test.forms_of_token(token(data)).values())
        digest = hashlib.sha256(data).digest()
        for wanted in (
            token(data),
            base64.b64encode(data).decode().rstrip("="),
            data.hex(),
            digest.hex(),
            digest.hex().upper(),
            token(digest),
            base64.b64encode(digest).decode().rstrip("="),
            hashlib.sha256(token(data).encode()).hexdigest(),
        ):
            self.assertIn(wanted, forms)

    def test_a_challenge_has_the_form_of_the_client_data_and_the_other_forms(self) -> None:
        data = b"\xfb\xff\xfe" + bytes(range(29))
        forms = set(browser_test.forms_of_encoded(token(data)).values())
        self.assertIn(token(data), forms)
        self.assertIn(base64.b64encode(data).decode().rstrip("="), forms)
        self.assertIn(data.hex(), forms)
        # The DevTools protocol gives a credential id in base64 with padding.
        padded = base64.b64encode(data[:16]).decode()
        self.assertTrue(padded.endswith("="))
        self.assertIn(token(data[:16]), set(browser_test.forms_of_encoded(padded).values()))

    def test_the_cookie_of_a_sign_ins_options_gives_its_state_its_signature_and_its_challenge(self) -> None:
        challenge = token(b"c" * 32)
        state = token(json.dumps({"state": {"challenge": challenge}, "ends": 5}).encode())
        signature = token(b"s" * 32)
        secrets = browser_test.Secrets()
        secrets.cookie("observatory-sign-in", f"{state}.{signature}")
        secrets.cookie("observatory-sign-in", f"{state}.{signature}")
        self.assertEqual(secrets.count("the cookie of a sign-in's options"), 1)
        self.assertEqual(secrets.count("the challenge"), 1)
        every = {form for forms in secrets.values.values() for form in forms.values()}
        for wanted in (f"{state}.{signature}", state, signature, challenge, (b"c" * 32).hex(), (b"s" * 32).hex()):
            self.assertIn(wanted, every)

    def test_each_cookie_of_the_server_is_kept_under_its_kind_and_another_cookie_is_not(self) -> None:
        secrets = browser_test.Secrets()
        secrets.cookie("observatory-session", token(b"a" * 32))
        secrets.cookie("__Host-observatory-session", token(b"b" * 32))
        secrets.cookie("observatory-claim", token(b"c" * 32))
        secrets.cookie("theme", "dark-and-long-enough")
        self.assertEqual(secrets.counts, {"the session cookie": 2, "the claim ticket's cookie": 1})

    def test_the_cookie_names_are_the_servers(self) -> None:
        server = (REPO / "crates" / "observatory-server" / "src").rglob("*.rs")
        source = "\n".join(path.read_text(encoding="utf-8") for path in server)
        for name in (*browser_test.SESSION_COOKIES, *browser_test.CLAIM_COOKIES, *browser_test.SIGN_IN_COOKIES):
            self.assertIn(f'NAME: &\'static str = "{name}";', source)

    def test_challenges_are_found_at_any_depth(self) -> None:
        body = {"options": {"publicKey": {"challenge": "one", "user": [{"challenge": "two"}]}}, "challenge": 3}
        self.assertEqual(browser_test.challenges_in(body), ["one", "two"])


class SearchTest(unittest.TestCase):
    def test_the_search_finds_a_value_in_any_form_and_names_the_place_the_value_and_the_form(self) -> None:
        secrets = browser_test.Secrets()
        secrets.code("the reset code", "K7QM-4XPA")
        places = {"the log": b'{"message":"made","code":"k7qm4xpa"}', "the file": b"nothing here"}
        found = browser_test.search(places, secrets.values)
        self.assertEqual(found, ["the log holds the reset code 1, in small letters, without its hyphen"])

    def test_what_the_search_says_never_holds_the_value(self) -> None:
        secrets = browser_test.Secrets()
        value = token(b"t" * 32)
        secrets.cookie("observatory-session", value)
        digest = hashlib.sha256(b"t" * 32).hexdigest()
        found = browser_test.search({"the audit log": f"\\x{digest}".encode()}, secrets.values)
        self.assertEqual(len(found), 1)
        self.assertIn("its SHA-256 digest in hex", found[0])
        for form in secrets.values["the session cookie 1"].values():
            self.assertNotIn(form, found[0])

    def test_the_search_finds_nothing_where_nothing_is(self) -> None:
        secrets = browser_test.Secrets()
        secrets.code("the setup code", "K7QM-4XPA")
        self.assertEqual(browser_test.search({"the log": b"K7QM-4XPB k7qm 4xp"}, secrets.values), [])

    def test_the_search_reads_bytes_that_are_no_text(self) -> None:
        marker = {"the marker": {"as planted": "g1-marker-0123"}}
        place = b"\x00\x00\x00\x12\n\x06stdout\x10\xff\xfe" + b'{"path":"/api/v1/g1-marker-0123"}' + b"\x00"
        self.assertEqual(browser_test.search({"Docker's file": place}, marker), ["Docker's file holds the marker, as planted"])

    def test_the_mask_hides_every_value_and_everything_of_a_codes_form(self) -> None:
        secrets = browser_test.Secrets()
        secrets.code("the setup code", "K7QM-4XPA")
        secrets.cookie("observatory-session", token(b"t" * 32))
        text = f"typed k7qm 4xpa, cookie {token(b't' * 32)}, another code ABCD-1234"
        masked = secrets.mask(text)
        self.assertNotIn("k7qm", masked)
        self.assertNotIn(token(b"t" * 32), masked)
        self.assertNotIn("ABCD-1234", masked)
        self.assertIn("XXXX-XXXX", masked)


class BrowserChoiceTest(unittest.TestCase):
    def test_the_browser_that_the_variable_names_comes_first(self) -> None:
        found = browser_test.find_browser(
            "auto", {"OBSERVATORY_BROWSER": "/opt/chromium"}, "Linux", which=lambda name: "/usr/bin/" + name, is_file=lambda path: True
        )
        self.assertEqual(found, "/opt/chromium")

    def test_on_a_mac_the_application_is_found(self) -> None:
        chrome = browser_test.MAC_BROWSERS[0]
        found = browser_test.find_browser("auto", {}, "Darwin", which=lambda name: None, is_file=lambda path: path == chrome)
        self.assertEqual(found, chrome)

    def test_a_browser_on_the_path_is_found(self) -> None:
        found = browser_test.find_browser(
            "auto", {}, "Linux", which=lambda name: "/usr/bin/chromium" if name == "chromium" else None, is_file=lambda path: False
        )
        self.assertEqual(found, "/usr/bin/chromium")

    def test_without_a_browser_the_sentence_says_to_install_chromium(self) -> None:
        with self.assertRaises(browser_test.Failed) as raised:
            browser_test.find_browser("auto", {}, "Linux", which=lambda name: None, is_file=lambda path: False)
        sentence = str(raised.exception)
        self.assertIn("found no Chrome or Chromium", sentence)
        self.assertIn("Install Chromium", sentence)
        self.assertIn("--browser docker", sentence)

    def test_a_named_browser_that_is_no_file_is_refused(self) -> None:
        for choice, environ in (("/no/such/browser", {}), ("auto", {"OBSERVATORY_BROWSER": "/no/such/browser"})):
            with self.assertRaises(browser_test.Failed) as raised:
                browser_test.find_browser(choice, environ, "Linux", which=lambda name: None, is_file=lambda path: False)
            self.assertIn("/no/such/browser, which is no file", str(raised.exception))

    def test_the_script_says_so_and_ends_with_status_1(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            Path(folder, "install.toml").write_text('project = "observatory-test"\naddress = "http://localhost:1"\n')
            Path(folder, "settings.toml").write_text('[database]\nname = "observatory"\n')
            ran = subprocess.run(
                [sys.executable, "-I", str(SCRIPT), "--dir", folder, "--tool", "/no/such/tool", "--browser", "/no/such/browser",
                 "--setup-code-on-stdin"],
                input="K7QM-4XPA\n", capture_output=True, text=True, check=False,
            )  # fmt: skip
        self.assertEqual(ran.returncode, 1, ran.stderr)
        self.assertEqual(ran.stderr, "error: --browser names /no/such/browser, which is no file; name a Chrome or Chromium program.\n")
        self.assertNotIn("K7QM", ran.stdout + ran.stderr)

    def test_a_folder_without_an_install_is_refused(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            ran = subprocess.run(
                [sys.executable, "-I", str(SCRIPT), "--dir", folder, "--tool", "/no/such/tool"],
                capture_output=True, text=True, check=False,
            )  # fmt: skip
        self.assertEqual(ran.returncode, 1)
        self.assertIn("holds no install that the test can read", ran.stderr)

    def test_the_image_is_pinned_by_a_version_and_a_digest(self) -> None:
        self.assertRegex(browser_test.BROWSER_IMAGE, r"^[a-z0-9/-]+:\d+\.\d+\.\d+\.\d+@sha256:[0-9a-f]{64}$")

    def test_the_container_of_the_browser_logs_nowhere_and_has_no_rights(self) -> None:
        command = browser_test.docker_browser_command("observatory-test-browser-test")
        joined = " ".join(command)
        # What the browser writes is the protocol, with every secret of the run: no log may keep it.
        self.assertIn("--log-driver none", joined)
        self.assertIn("--network host", joined)
        self.assertIn("--cap-drop ALL", joined)
        self.assertIn("--read-only", joined)
        self.assertIn("--rm", command)
        self.assertIn(browser_test.BROWSER_IMAGE, command)
        self.assertIn("--remote-debugging-pipe", command)
        self.assertNotIn("--remote-debugging-port", joined)

    def test_a_browser_of_this_machine_keeps_its_sandbox_and_opens_no_port(self) -> None:
        command = browser_test.browser_command("/opt/chromium", "/tmp/profile")
        self.assertEqual(command[:4], ["sh", "-c", browser_test.WITH_PIPES, "/opt/chromium"])
        self.assertIn("--headless=new", command)
        self.assertIn("--user-data-dir=/tmp/profile", command)
        self.assertIn("--remote-debugging-pipe", command)
        self.assertNotIn("--no-sandbox", command)


class ProtocolTest(unittest.TestCase):
    def setUp(self) -> None:
        self.folder = tempfile.TemporaryDirectory()
        self.addCleanup(self.folder.cleanup)
        fake = Path(self.folder.name, "fake_browser.py")
        fake.write_text(FAKE_BROWSER)
        # The same shell line as for a real browser gives the made-up one its files 3 and 4.
        self.browser = browser_test.Browser(["sh", "-c", browser_test.WITH_PIPES, sys.executable, "-I", str(fake)])
        self.addCleanup(self.end)

    def end(self) -> None:
        self.browser.process.kill()
        self.browser.process.wait()
        self.browser.close()

    def test_a_command_gets_its_answer_also_when_the_answer_comes_in_two_parts(self) -> None:
        self.assertEqual(self.browser.call("Browser.getVersion"), {"product": "Made-up/1.0"})

    def test_a_command_carries_its_parameters_and_its_session(self) -> None:
        answer = self.browser.call("Test.echo", {"text": "zero \u0000 byte, é"}, session="page-1")
        self.assertEqual(answer, {"params": {"text": "zero \u0000 byte, é"}, "session": "page-1"})

    def test_an_event_goes_to_the_listener_of_its_session_and_to_no_other(self) -> None:
        heard: list[tuple[str, str, dict]] = []
        self.browser.listeners["page-1"] = lambda method, params: heard.append(("page-1", method, params))
        self.browser.listeners["page-2"] = lambda method, params: heard.append(("page-2", method, params))
        self.browser.call("Test.echo", session="page-1")
        self.browser.call("Test.echo", session="page-3")
        self.assertEqual(heard, [("page-1", "Test.event", {"before": 1})])

    def test_a_refused_command_is_a_protocol_error(self) -> None:
        with self.assertRaises(browser_test.ProtocolError) as raised:
            self.browser.call("No.such")
        self.assertIn("No.such", str(raised.exception))

    def test_no_answer_in_time_fails_with_one_sentence(self) -> None:
        with self.assertRaises(browser_test.BrowserFailed) as raised:
            self.browser.call("Test.silent", timeout=0.3)
        self.assertIn("gave no answer to Test.silent", str(raised.exception))

    def test_a_browser_that_ends_fails_with_one_sentence(self) -> None:
        with self.assertRaises(browser_test.BrowserFailed) as raised:
            self.browser.call("Test.end", timeout=10)
        self.assertEqual(str(raised.exception), "the browser ended before the test did.")

    def test_the_messages_of_a_browser_that_ended_are_still_there_and_are_shown_masked(self) -> None:
        with self.assertRaises(browser_test.BrowserFailed):
            self.browser.call("Test.end", timeout=10)
        self.browser.process.wait()
        secrets = browser_test.Secrets()
        secrets.cookie("observatory-session", "t" * 43)
        shown = self.browser.last_messages(secrets.mask)
        self.assertEqual(
            shown,
            "\n  The browser's own last messages:\n    first line\n"
            "    [1:2:ERROR:page.cc] the reset code XXXX-XXXX and the cookie …\n    last line",
        )
        self.assertEqual(self.browser.last_messages(secrets.mask, lines=1), "\n  The browser's own last messages:\n    last line")

    def test_the_file_of_the_messages_is_removed_when_the_browser_is_closed_and_not_before(self) -> None:
        file = Path(self.browser.errors.name)
        self.assertTrue(file.is_file())
        self.browser.process.kill()
        self.browser.process.wait()
        self.assertTrue(file.is_file())
        self.browser.close()
        self.assertFalse(file.exists())

    def test_a_browser_that_wrote_nothing_says_so(self) -> None:
        self.assertEqual(self.browser.last_messages(str), "\n  The browser wrote no message of its own.")


class StandIn:
    """A stand-in for the browser, for a page: it answers the commands that a page sends, and hands
    the page one event of `later` at each rest, as a browser's events come while a test waits."""

    def __init__(self) -> None:
        self.listeners: dict = {}
        self.calls: list[str] = []
        self.bodies: dict[str, str] = {}
        self.nodes: list[dict] = []
        self.later: list[tuple[str, dict]] = []

    def call(self, method: str, params: dict | None = None, session: str | None = None, timeout: float = 30.0) -> dict:
        self.calls.append(method)
        if method == "Network.getResponseBody":
            identifier = (params or {})["requestId"]
            if identifier not in self.bodies:
                raise browser_test.ProtocolError(method, "No resource with given identifier found")
            return {"body": self.bodies[identifier]}
        return {
            "Target.createTarget": {"targetId": "target"},
            "Target.attachToTarget": {"sessionId": "page"},
            "WebAuthn.addVirtualAuthenticator": {"authenticatorId": "authenticator"},
            "WebAuthn.getCredentials": {"credentials": []},
            "Accessibility.getFullAXTree": {"nodes": self.nodes},
        }.get(method, {})

    def rest(self, seconds: float) -> None:
        if self.later:
            self.listeners["page"](*self.later.pop(0))


class PageTest(unittest.TestCase):
    ADDRESS = "http://localhost:8081"

    def setUp(self) -> None:
        self.browser = StandIn()
        self.secrets = browser_test.Secrets()
        self.page = browser_test.Page(self.browser, "context", browser_test.Device(), self.ADDRESS, self.secrets)

    def hear(self, method: str, **params: object) -> None:
        self.browser.listeners["page"](method, params)

    def asked(self, identifier: str, method: str, path: str) -> None:
        self.hear("Network.requestWillBeSent", requestId=identifier, request={"method": method, "url": self.ADDRESS + path})

    def answered(self, identifier: str, status: int, body: str | None, cookie: str | None = None) -> None:
        self.hear("Network.responseReceived", requestId=identifier, response={"status": status})
        self.hear("Network.responseReceivedExtraInfo", requestId=identifier, headers={"Set-Cookie": cookie} if cookie else {})
        self.hear("Network.loadingFinished", requestId=identifier)
        if body is not None:
            self.browser.bodies[identifier] = body

    def test_an_answer_from_before_the_mark_does_not_count(self) -> None:
        self.asked("1", "POST", "/api/v1/sign-in/options")
        self.answered("1", 200, '{"options":{"publicKey":{"challenge":"b2xkLWNoYWxsZW5nZQ"}}}')
        mark = self.page.mark()
        with self.assertRaises(browser_test.Failed) as raised:
            self.page.answer("POST", "/api/v1/sign-in/options", mark, wait=0.05)
        self.assertIn("got no answer to POST /api/v1/sign-in/options", str(raised.exception))
        self.asked("2", "POST", "/api/v1/sign-in/options")
        self.answered("2", 200, '{"options":{"publicKey":{"challenge":"bmV3LWNoYWxsZW5nZQ"}}}')
        status, body = self.page.answer("POST", "/api/v1/sign-in/options", mark, wait=0.05)
        self.assertEqual((status, body["options"]["publicKey"]["challenge"]), (200, "bmV3LWNoYWxsZW5nZQ"))
        self.assertEqual(self.page.asked("POST", "/api/v1/sign-in/options", mark), 1)
        self.assertEqual(self.page.asked("POST", "/api/v1/sign-in/options", 0), 2)

    def test_an_answer_whose_body_cannot_be_read_fails_the_test(self) -> None:
        self.asked("1", "POST", "/api/v1/reset/options")
        self.answered("1", 200, None)
        with self.assertRaises(browser_test.Failed) as raised:
            self.page.answer("POST", "/api/v1/reset/options", 0, wait=0.05)
        self.assertIn("could not read the answer to POST /api/v1/reset/options", str(raised.exception))
        self.asked("2", "POST", "/api/v1/sign-in/options")
        self.answered("2", 200, "<html>no JSON</html>")
        with self.assertRaises(browser_test.Failed):
            self.page.answer("POST", "/api/v1/sign-in/options", 0, wait=0.05)

    def test_an_answer_without_a_body_and_a_request_that_was_given_up_are_read_as_empty(self) -> None:
        self.asked("1", "POST", "/api/v1/sign-out")
        self.answered("1", 204, None)
        self.assertEqual(self.page.answer("POST", "/api/v1/sign-out", 0, wait=0.05), (204, {}))
        self.asked("2", "GET", "/api/v1/setup")
        self.hear("Network.loadingFailed", requestId="2")
        self.page.settle(wait=2)
        self.assertNotIn("Network.getResponseBody", self.browser.calls)

    def test_settle_waits_for_a_request_under_way_and_takes_its_cookie_and_its_challenge(self) -> None:
        state = token(json.dumps({"challenge": token(b"c" * 32)}).encode())
        self.asked("1", "POST", "/api/v1/sign-in/options")
        self.browser.bodies["1"] = json.dumps({"options": {"publicKey": {"challenge": token(b"c" * 32)}}})
        # The answer, its headers and its end come while the test waits.
        self.browser.later = [
            ("Network.responseReceived", {"requestId": "1", "response": {"status": 200}}),
            ("Network.loadingFinished", {"requestId": "1"}),
            ("Network.responseReceivedExtraInfo", {"requestId": "1", "headers": {"set-cookie": f"observatory-sign-in={state}.{token(b's' * 32)}; Path=/"}}),
        ]
        self.assertEqual(self.secrets.counts, {})
        self.page.settle(wait=5)
        self.assertEqual(self.browser.later, [])
        self.assertEqual(self.secrets.counts, {"the cookie of a sign-in's options": 1, "the challenge": 1})
        self.assertIn("Network.getResponseBody", self.browser.calls)

    def test_headers_that_come_before_their_request_are_kept(self) -> None:
        self.hear("Network.responseReceivedExtraInfo", requestId="1", headers={"set-cookie": f"observatory-session={token(b'a' * 32)}"})
        self.asked("1", "GET", "/api/v1/me")
        self.hear("Network.responseReceived", requestId="1", response={"status": 200})
        self.hear("Network.loadingFinished", requestId="1")
        self.browser.bodies["1"] = "{}"
        self.page.settle(wait=2)
        self.assertEqual(self.secrets.count("the session cookie"), 1)

    def test_settle_fails_with_the_request_that_never_ended(self) -> None:
        self.asked("1", "POST", "/api/v1/sign-in")
        with self.assertRaises(browser_test.Failed) as raised:
            self.page.settle(wait=0.2)
        self.assertIn("POST /api/v1/sign-in (no answer yet, not ended, headers not seen)", str(raised.exception))
        # A file of the app is no request of the API, and holds nothing up.
        other = browser_test.Page(StandIn(), "context", browser_test.Device(), self.ADDRESS, self.secrets)
        other.browser.listeners["page"]("Network.requestWillBeSent", {"requestId": "9", "request": {"method": "GET", "url": self.ADDRESS + "/nsh.wasm"}})
        other.settle(wait=2)

    def test_a_page_is_closed_only_once_its_requests_have_ended(self) -> None:
        self.asked("1", "POST", "/api/v1/sign-in")
        self.browser.bodies["1"] = "{}"
        self.browser.later = [
            ("Network.responseReceived", {"requestId": "1", "response": {"status": 200}}),
            ("Network.responseReceivedExtraInfo", {"requestId": "1", "headers": {"set-cookie": f"observatory-session={token(b'a' * 32)}"}}),
            ("Network.loadingFinished", {"requestId": "1"}),
        ]
        self.page.close()
        self.assertEqual(self.secrets.count("the session cookie"), 1)
        self.assertLess(self.browser.calls.index("Network.getResponseBody"), self.browser.calls.index("Target.closeTarget"))
        self.assertNotIn("page", self.browser.listeners)

    def test_the_focus_is_read_from_the_tree_and_the_page_itself_does_not_count(self) -> None:
        def node(role: str, name: str, focused: bool, ignored: bool = False) -> dict:
            return {
                "role": {"value": role}, "name": {"value": name}, "ignored": ignored,
                "properties": [{"name": "focusable", "value": {"value": True}}, {"name": "focused", "value": {"value": focused}}],
            }  # fmt: skip

        self.browser.nodes = [node("RootWebArea", "Create your account", True), node("textbox", "Your name", False)]
        self.assertIsNone(self.page.focused())
        with self.assertRaises(browser_test.Failed) as raised:
            self.page.wait_for_focus("textbox", "Work email", "the return key in \"Your name\"", wait=0.05)
        self.assertIn("the focus is nowhere, and not in the textbox \"Work email\"", str(raised.exception))
        self.browser.nodes += [node("textbox", "Work email", True, ignored=True), node("textbox", "Company name", True)]
        self.assertEqual(self.page.focused(), ("textbox", "Company name"))
        self.page.wait_for_focus("textbox", "Company name", "the return key", wait=0.05)
        with self.assertRaises(browser_test.Failed) as raised:
            self.page.wait_for_focus("textbox", "Work email", "the return key", wait=0.05)
        self.assertIn("the focus is in the textbox \"Company name\"", str(raised.exception))

    def test_the_requests_answered_404_are_listed_but_the_tests_own(self) -> None:
        self.asked("1", "GET", "/favicon.ico")
        self.answered("1", 404, "{}")
        self.asked("2", "GET", "/api/v1/g1-marker-00")
        self.answered("2", 404, "{}")
        self.asked("3", "GET", "/api/v1/me")
        self.answered("3", 401, "{}")
        self.assertEqual(self.page.not_found(), ["GET /favicon.ico", "GET /api/v1/g1-marker-00"])
        self.assertEqual(self.page.not_found(but=("/api/v1/g1-marker-00",)), ["GET /favicon.ico"])

    def test_the_text_of_a_page_joins_a_sentence_that_stands_on_two_lines(self) -> None:
        def text(name: str, ignored: bool = False) -> dict:
            return {"role": {"value": "StaticText"}, "name": {"value": name}, "ignored": ignored}

        self.browser.nodes = [
            {"role": {"value": "paragraph"}, "name": {"value": "Signed in as Ada Byron, ada@northwind.example."}},
            text("Signed in as Ada Byron,"),
            text("hidden", ignored=True),
            text(" ada@northwind.example. "),
            {"role": {"value": "textbox"}, "name": {"value": "Reset code"}, "value": {"value": "k7qm 4xpa"}},
        ]
        self.assertEqual(self.page.text(), "Signed in as Ada Byron, ada@northwind.example.")
        self.assertEqual(self.page.value("Reset code"), "k7qm 4xpa")
        self.page.wait_for_text("Ada Byron, ada@northwind.example.", wait=0.05)
        with self.assertRaises(browser_test.Failed):
            self.page.wait_for_text("Grace Hopper", wait=0.05)


class ReadingTest(unittest.TestCase):
    def test_a_node_is_found_by_its_role_and_name_and_an_ignored_one_is_not(self) -> None:
        nodes = [
            {"ignored": True, "role": {"value": "button"}, "name": {"value": "Continue"}, "backendDOMNodeId": 1},
            {"role": {"value": "StaticText"}, "name": {"value": "Continue"}, "backendDOMNodeId": 2},
            {"role": {"value": "button"}, "name": {"value": "Continue"}, "backendDOMNodeId": 3},
            {"role": {"value": "StaticText"}, "name": {"value": "Signed in as Ada Byron, ada@northwind.example."}, "backendDOMNodeId": 4},
            {"role": {"value": "generic"}},
        ]
        self.assertEqual(browser_test.find_node(nodes, "button", "Continue")["backendDOMNodeId"], 3)
        self.assertIsNone(browser_test.find_node(nodes, "button", "Contin"))
        self.assertIsNone(browser_test.find_node(nodes, "StaticText", "Signed in as"))
        self.assertEqual(browser_test.find_node(nodes, "StaticText", "Signed in as", starts=True)["backendDOMNodeId"], 4)

    def test_the_cookies_of_an_answer_are_read_whatever_the_case_of_the_header(self) -> None:
        headers = {
            "Set-Cookie": "observatory-session=abc; Max-Age=604800; Path=/; HttpOnly; SameSite=Strict\nobservatory-claim=; Max-Age=0; Path=/",
            "content-type": "application/json",
        }
        self.assertEqual(browser_test.cookies_set_by(headers), [("observatory-session", "abc"), ("observatory-claim", "")])
        self.assertEqual(browser_test.cookies_set_by({"set-cookie": "a=b=c"}), [("a", "b=c")])

    def test_the_host_tools_lines_of_a_code_are_read_and_they_are_the_host_tools_words(self) -> None:
        setup = "Open http://localhost:8081 and enter this code:\n\n    K7QM-4XPA    works until the first account is made, and at most until 2026-11-30 12:00 UTC\n"
        reset = "    7KQ4-M9TX    works once, and at most until 2026-11-30 12:00 UTC\n"
        self.assertEqual(browser_test.SETUP_CODE_LINE.search(setup).group(1), "K7QM-4XPA")
        self.assertEqual(browser_test.RESET_CODE_LINE.search(reset).group(1), "7KQ4-M9TX")
        self.assertIsNone(browser_test.RESET_CODE_LINE.search(setup))
        self.assertIsNone(browser_test.SETUP_CODE_LINE.search(reset))
        source = "\n".join(path.read_text(encoding="utf-8") for path in HOST_TOOL.rglob("*.rs"))
        self.assertIn('{code}    works once, and at most until {}', source)
        self.assertIn("works until the first account is made, and at most until", source)
        self.assertIn("The install is claimed already, so it needs no setup code", source)
        self.assertIn("The install is claimed already", source)

    def test_an_archive_gives_its_files_and_a_compressed_log_as_it_was(self) -> None:
        archive = io.BytesIO()
        with tarfile.open(fileobj=archive, mode="w") as writer:
            for name, data in (
                ("./abc/config.v2.json", b"{}"),
                ("./abc/local-logs/container.log", b"new lines"),
                ("./abc/local-logs/container.log.1.gz", gzip.compress(b"old lines")),
            ):
                member = tarfile.TarInfo(name)
                member.size = len(data)
                writer.addfile(member, io.BytesIO(data))
            folder = tarfile.TarInfo("./abc/mounts")
            folder.type = tarfile.DIRTYPE
            writer.addfile(folder)
        self.assertEqual(
            browser_test.files_of_archive(archive.getvalue()),
            {"abc/config.v2.json": b"{}", "abc/local-logs/container.log": b"new lines", "abc/local-logs/container.log.1.gz": b"old lines"},
        )

    def test_the_one_off_containers_of_a_service_are_told_by_their_labels(self) -> None:
        def written_down(project: str, service: str) -> bytes:
            return json.dumps(
                {"Config": {"Labels": {"com.docker.compose.project": project, "com.docker.compose.service": service}}}
            ).encode()

        caught = {
            "aaa/config.v2.json": written_down("observatory-1", "reset"),
            "aaa/hostconfig.json": b'{"LogConfig":{"Type":"none","Config":{}}}',
            "bbb/config.v2.json": written_down("observatory-1", "admin"),
            "bbb/hostconfig.json": b'{"LogConfig":{"Type":"local","Config":{}}}',
            "bbb/local-logs/container.log": b"",
            "ccc/config.v2.json": written_down("observatory-2", "reset"),
            "ccc/ccc-json.log": b"a line",
            "ddd/config.v2.json": b"not JSON",
        }
        resets = browser_test.one_offs(caught, "observatory-1", "reset")
        self.assertEqual(list(resets), ["aaa"])
        self.assertEqual(browser_test.log_files(resets["aaa"]), {})
        admins = browser_test.one_offs(caught, "observatory-1", "admin")
        self.assertEqual(browser_test.log_files(admins["bbb"]), {"local-logs/container.log": b""})
        other = browser_test.one_offs(caught, "observatory-2", "reset")
        self.assertEqual(browser_test.log_files(other["ccc"]), {"ccc-json.log": b"a line"})


def words_of_the_app() -> dict[str, str]:
    """The texts of `words` in app/wording.ts by their keys, such as `reset.create`.

    The object is read by its lines, which the app's formatter lays out one key to a line, two
    spaces deeper for each level: `key: {` opens a level, `key: "text",` is a text, also when the
    text stands on the next line, and a function that gives a template is the template.
    """
    lines = WORDING.read_text(encoding="utf-8").splitlines()
    start = lines.index("export const words = {")
    found: dict[str, str] = {}
    path: list[str] = []
    waiting: str | None = None
    for line in lines[start + 1 :]:
        if line.startswith("}"):
            break
        if waiting is not None:
            text = re.fullmatch(r'\s+"((?:[^"\\]|\\.)*)",?', line)
            if text:
                found[waiting] = text.group(1)
            waiting = None
            continue
        key = re.match(r"^( +)(\w+):(.*)$", line)
        if not key or len(key.group(1)) % 2:
            continue
        level = len(key.group(1)) // 2 - 1
        del path[level:]
        name, rest = ".".join([*path, key.group(2)]), key.group(3).strip()
        if rest == "{":
            path.append(key.group(2))
        elif rest == "":
            waiting = name
        elif text := re.fullmatch(r'"((?:[^"\\]|\\.)*)",?', rest):
            found[name] = text.group(1)
        elif text := re.fullmatch(r"\(.*\) => `(.*)`,?", rest):
            found[name] = text.group(1)
    return found


class WordsTest(unittest.TestCase):
    """The browser test is no part of the gate, so the gate holds its names against the app's words here."""

    def test_the_words_file_is_read_by_its_keys(self) -> None:
        words = words_of_the_app()
        self.assertGreater(len(words), 100)
        self.assertEqual(words["shell.darkTheme"], "Dark theme")
        self.assertEqual(words["screens.signIn.title"], "Sign in to go on with setup")
        # A text on the line after its key, and one that a comment quotes elsewhere.
        self.assertTrue(words["account.cancelled"].startswith("No passkey was made:"))
        self.assertEqual(words["problems.retry"], "Try again")

    def test_every_name_is_the_text_under_the_key_that_its_screen_uses(self) -> None:
        words = words_of_the_app()
        screens = "\n".join(
            path.read_text(encoding="utf-8")
            for path in sorted((REPO / "app" / "setup").glob("*.ts*"))
            if ".test." not in path.name
        )
        for names in (browser_test.TEXTBOXES, browser_test.BUTTONS):
            for name, keys in names.items():
                self.assertTrue(keys)
                for key in keys:
                    self.assertEqual(words.get(key), name, f"words.{key} in app/wording.ts is not \"{name}\"")
                    self.assertRegex(screens, rf"\bwords\.{re.escape(key)}\b", f"no screen under app/setup uses words.{key}")

    def test_the_heading_that_the_test_waits_for_is_step_2s(self) -> None:
        words = words_of_the_app()
        for name, keys in browser_test.HEADINGS.items():
            for key in keys:
                self.assertEqual(words.get(key), name)
        source = SCRIPT.read_text(encoding="utf-8")
        for name in re.findall(r'\(\s*"heading", "([^"]+)"', source):
            self.assertIn(name, browser_test.HEADINGS)

    def test_a_renamed_button_is_seen_although_its_old_text_stands_elsewhere_in_the_file(self) -> None:
        # "Create a passkey" is the text of two keys, and a comment quotes "Try again": a search of
        # the whole file for the text would pass after a rename of one of them. The keys do not.
        text = WORDING.read_text(encoding="utf-8")
        self.assertGreater(text.count('"Create a passkey"'), 1)
        self.assertGreater(text.count('"Try again"'), 1)
        words = words_of_the_app()
        self.assertEqual({key for key, word in words.items() if word == "Create a passkey"}, {"account.send", "reset.create"})
        self.assertEqual({key for key, word in words.items() if word == "Try again"}, {"problems.retry"})

    def test_signed_in_as_is_how_the_sentence_starts_and_it_goes_on_with_the_name_and_the_email(self) -> None:
        sentence = words_of_the_app()[browser_test.SIGNED_IN_AS_KEY]
        self.assertTrue(sentence.startswith(browser_test.SIGNED_IN_AS + " "), sentence)
        self.assertLess(sentence.index("${name}"), sentence.index("${email}"))

    def test_the_test_looks_for_no_other_textbox_or_button(self) -> None:
        source = SCRIPT.read_text(encoding="utf-8")
        named = (
            re.findall(r'\(\s*"(textbox|button)", "([^"]+)"', source)
            + [("textbox", name) for name in re.findall(r'\.(?:type|value)\("([^"]+)"', source)]
        )
        self.assertGreater(len(named), 20)
        for role, name in named:
            self.assertIn(name, browser_test.TEXTBOXES if role == "textbox" else browser_test.BUTTONS)
        for name in (*browser_test.TEXTBOXES, *browser_test.BUTTONS):
            self.assertIn(name, {found for _, found in named}, f"the test never looks for \"{name}\"")


class NoCodeOnACommandLineTest(unittest.TestCase):
    """Every user of a machine can read the command line of a program, so no script may hand a code
    to a program as an argument. In a shell script only `printf`, which is part of the shell, a
    comparison of the shell and an assignment may name a variable that holds a code."""

    # The variables of scripts/test-install.sh that hold the setup code, in any form.
    HOLD_A_CODE = ("code", "plain", "small", "form")
    # What a line that names one of them may begin with, once a pipe before it is cut off.
    ALLOWED = (
        r"printf ",
        r"\[ ",
        r"for form in ",
        r"case ",
        r"\*\"\$form\"\*\) fail ",
        r"(code|plain|small|claim)=\$\(printf ",
    )

    def lines_that_name_a_code(self, script: str) -> list[str]:
        named = re.compile(r"\$\{?(" + "|".join(self.HOLD_A_CODE) + r")\b")
        return [line.strip() for line in script.splitlines() if named.search(line) and not line.lstrip().startswith("#")]

    def refused(self, line: str) -> bool:
        return not any(re.match(start, line) for start in self.ALLOWED)

    def test_the_install_test_hands_the_code_to_no_program_as_an_argument(self) -> None:
        lines = self.lines_that_name_a_code(TEST_INSTALL.read_text(encoding="utf-8"))
        self.assertGreaterEqual(len(lines), 6)
        for line in lines:
            self.assertFalse(self.refused(line), f"scripts/test-install.sh names a code on the line: {line}")
            # After a pipe the next program reads the code on its standard input, and must not name it.
            for later in line.split("|")[1:]:
                self.assertNotRegex(later, r"\$\{?(code|plain|small|form)\b", line)

    def test_the_check_refuses_the_lines_that_the_install_test_had(self) -> None:
        was = [
            'claim=$(curl -sS -X POST --data-binary "{\\"code\\":\\"$code\\"}" "$address/api/v1/setup/claim")',
            '--data-binary "{\\"code\\":\\"$code\\"}" "$address/api/v1/setup/claim")',
            'if printf \'%s\\n\' "$logs" | grep -qF -- "$form"; then',
            'python3 -I scripts/browser_test.py --setup-code "$code"',
        ]
        for line in was:
            piped = any(re.search(r"\$\{?(code|plain|small|form)\b", later) for later in line.split("|")[1:])
            self.assertTrue(self.refused(line) or piped, line)

    def test_the_install_test_gives_the_code_to_curl_and_to_the_browser_test_on_standard_input(self) -> None:
        script = TEST_INSTALL.read_text(encoding="utf-8")
        self.assertIn("printf '{\"code\":\"%s\"}' \"$code\" | curl ", script)
        self.assertIn("--data-binary @- \"$address/api/v1/setup/claim\"", script)
        self.assertIn("printf '%s\\n' \"$code\" | python3 -I scripts/browser_test.py", script)
        self.assertIn("--setup-code-on-stdin", script)

    def test_the_browser_test_takes_no_code_as_an_option_and_gives_none_to_a_program(self) -> None:
        source = SCRIPT.read_text(encoding="utf-8")
        options = re.findall(r'add_argument\(\s*"(--[a-z-]+)"', source)
        self.assertEqual(sorted(options), ["--browser", "--check-browser", "--dir", "--images", "--setup-code-on-stdin", "--tool"])
        # Each command that the test runs: the host tool, docker and docker compose. None names a code.
        for call in re.findall(r"(?:host_tool|compose|run)\((?:[^()]|\([^()]*\))*\)", source):
            self.assertNotRegex(call, r"\bcode\b(?!\")", call)


class PlacesTest(unittest.TestCase):
    """A place that cannot be read is not a clean place: the test fails."""

    def setUp(self) -> None:
        self.folder = tempfile.TemporaryDirectory()
        self.addCleanup(self.folder.cleanup)
        root = Path(self.folder.name)
        (root / "install").mkdir()
        (root / "install" / "install.toml").write_text('project = "observatory-test"\naddress = "http://localhost:1"\n')
        (root / "install" / "settings.toml").write_text('[database]\nname = "observatory"\n')
        (root / "install" / "secrets").mkdir()
        (root / "install" / "secrets" / "database-app-password").write_text("a documented secret")
        # A made-up docker: it lists two containers, and answers for each as FAKE_DOCKER says.
        (root / "bin").mkdir()
        docker = root / "bin" / "docker"
        docker.write_text(
            "#!/bin/sh\n"
            'case "$1" in\n'
            '  ps) echo "aaa observatory-test-server-1"; echo "bbb observatory-test-front-1" ;;\n'
            "  inspect)\n"
            '    case "$FAKE_DOCKER:$4" in\n'
            '      refuses:aaa) echo "Error: No such object: aaa" >&2; exit 1 ;;\n'
            "      *:aaa) echo '{\"Status\":\"healthy\",\"Log\":[{\"Output\":\"ready\"}]}' ;;\n"
            "      *) echo null ;;\n"
            "    esac ;;\n"
            '  compose) echo "no such service" >&2; exit 1 ;;\n'
            "esac\n"
        )
        docker.chmod(0o755)
        self.install = browser_test.Install(root / "install", root / "bin" / "observatory")
        self.path = os.environ.get("PATH", "")
        os.environ["PATH"] = f"{root / 'bin'}{os.pathsep}{self.path}"
        self.addCleanup(self.restore)

    def restore(self) -> None:
        os.environ["PATH"] = self.path
        os.environ.pop("FAKE_DOCKER", None)

    def test_the_health_results_are_given_by_container_and_a_container_without_a_check_has_none(self) -> None:
        os.environ["FAKE_DOCKER"] = "answers"
        self.assertEqual(list(self.install.health()), ["observatory-test-server-1"])
        self.assertIn(b'"Output":"ready"', self.install.health()["observatory-test-server-1"])

    def test_health_results_that_docker_does_not_give_fail_the_test(self) -> None:
        os.environ["FAKE_DOCKER"] = "refuses"
        with self.assertRaises(browser_test.Failed) as raised:
            self.install.health()
        self.assertIn("Docker gave no health check results of the container observatory-test-server-1", str(raised.exception))

    def test_logs_and_an_audit_log_that_cannot_be_read_fail_the_test(self) -> None:
        with self.assertRaises(browser_test.Failed) as raised:
            self.install.logs()
        self.assertIn("gave no logs", str(raised.exception))
        with self.assertRaises(browser_test.Failed) as raised:
            self.install.audit_log()
        self.assertIn("gave no rows of the audit log", str(raised.exception))

    def test_the_files_of_the_folder_are_all_read_but_the_documented_secrets(self) -> None:
        self.assertEqual(
            sorted(self.install.files()),
            ["the file install.toml of the install's folder", "the file settings.toml of the install's folder"],
        )

    def test_two_readings_of_one_moment_are_both_kept(self) -> None:
        kept: dict[str, bytes] = {}
        browser_test.keep_readings(kept, {"t-server-1": b"first", "t-database-1": b"one"}, "after a sign-in")
        browser_test.keep_readings(kept, {"t-server-1": b"second", "t-database-1": b"two"}, "after a sign-in")
        browser_test.keep_readings(kept, {"t-server-1": b"third"}, "after the reset")
        self.assertEqual(len(kept), 5)
        self.assertEqual(sorted(kept.values()), [b"first", b"one", b"second", b"third", b"two"])
        self.assertTrue(all(name.startswith(browser_test.HEALTH) for name in kept))
        self.assertEqual(sum("(after a sign-in)" in name and "t-server-1" in name for name in kept), 2)
        # A value that only the first reading holds is still found.
        found = browser_test.search(kept, {"the control": {"as it is": "first"}})
        self.assertEqual(len(found), 1)

    def test_a_log_file_of_docker_is_told_from_its_other_files(self) -> None:
        self.assertTrue(browser_test.is_log_file("local-logs/container.log"))
        self.assertTrue(browser_test.is_log_file("local-logs/container.log.1.gz"))
        self.assertTrue(browser_test.is_log_file("abc-json.log of the container x"))
        self.assertFalse(browser_test.is_log_file("config.v2.json"))
        self.assertFalse(browser_test.is_log_file("hostconfig.json"))


if __name__ == "__main__":
    unittest.main()
