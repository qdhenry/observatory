#!/usr/bin/env python3
"""The self-test of scripts/browser_test.py, the browser test of an installed Observatory.

The browser test itself needs an install and a browser, and is no part of the gate; this self-test
is. It proves, without Docker and without a browser, what the test rests on: the forms of each
secret that it searches for, that the search finds a value and never prints it, how it finds a
browser and what it says when there is none, the DevTools protocol on two pipes against a made-up
browser, and how it reads the accessibility tree, cookies, Docker's files of a container and the
host tool's lines. It also holds the names that the test looks for against app/wording.ts.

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
        self.browser = browser_test.Browser(
            ["sh", "-c", browser_test.WITH_PIPES, sys.executable, "-I", str(fake)], Path(self.folder.name, "messages.txt")
        )
        self.addCleanup(self.end)

    def end(self) -> None:
        self.browser.process.kill()
        self.browser.process.wait()
        for stream in (self.browser.process.stdin, self.browser.process.stdout, self.browser.errors):
            if stream is not None:
                stream.close()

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
        with self.assertRaises(browser_test.Failed) as raised:
            self.browser.call("Test.silent", timeout=0.3)
        self.assertIn("gave no answer to Test.silent", str(raised.exception))

    def test_a_browser_that_ends_fails_with_one_sentence(self) -> None:
        with self.assertRaises(browser_test.Failed) as raised:
            self.browser.call("Test.end", timeout=10)
        self.assertIn("the browser ended before the test did", str(raised.exception))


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


class WordsTest(unittest.TestCase):
    """The browser test is no part of the gate, so the gate holds its names against the app's words here."""

    def test_every_name_that_the_test_looks_for_is_in_the_apps_words(self) -> None:
        words = WORDING.read_text(encoding="utf-8")
        for name in (*browser_test.TEXTBOXES, *browser_test.BUTTONS):
            self.assertIn(f'"{name}"', words, f"app/wording.ts has no \"{name}\"")
        self.assertIn(f"`{browser_test.SIGNED_IN_AS} ", words)

    def test_the_test_looks_for_no_other_textbox_or_button(self) -> None:
        source = SCRIPT.read_text(encoding="utf-8")
        named = re.findall(r'\(\s*"(textbox|button)", "([^"]+)"', source) + [
            ("textbox", name) for name in re.findall(r'\.type\("([^"]+)"', source)
        ]
        self.assertGreater(len(named), 20)
        for role, name in named:
            self.assertIn(name, browser_test.TEXTBOXES if role == "textbox" else browser_test.BUTTONS)

    def test_the_install_test_runs_the_script_with_the_code_on_standard_input(self) -> None:
        script = TEST_INSTALL.read_text(encoding="utf-8")
        self.assertIn("printf '%s\\n' \"$code\" | python3 -I scripts/browser_test.py", script)
        self.assertIn("--setup-code-on-stdin", script)
        self.assertNotRegex(script, r'browser_test\.py[^\n|]*"\$code"')


if __name__ == "__main__":
    unittest.main()
