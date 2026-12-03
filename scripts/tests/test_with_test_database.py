#!/usr/bin/env python3
"""The self-test of scripts/with-test-database.sh. The gate (scripts/lint.sh) runs it.

Most tests run the real script with the real Docker, as the gate does: the script starts a
throwaway PostgreSQL, runs a small command beside it, and the test looks at what is left
afterwards. The command of many tests waits for a line on its input, so the test can look
at the server while it runs and then choose the exit status. That also proves that the
command keeps its input.

The tests of what the script says about Docker put a fake `docker` program first on the
PATH. Some fakes answer everything themselves; others pass most calls on to the real
docker and get only one call wrong. Some tests run a copy of the script with one setting
changed, such as a shorter time limit. One test runs the gate itself, which then stops at
its first step.

No outcome depends on how fast the machine is. A short time limit starts at the phase that
its test is about, and the earlier phases keep the script's own limit. The tests of leftovers
choose the time that Docker's clock tells the script, so the age of each container is known.

    python3 scripts/tests/test_with_test_database.py              run every test
    python3 scripts/tests/test_with_test_database.py -k signal    run the tests with that word
    python3 scripts/tests/test_with_test_database.py -v           name each test as it is reported
    python3 scripts/tests/test_with_test_database.py --gate       as the gate runs it

Before any test, it runs `scripts/with-test-database.sh --check`, which fetches the image once.
When Docker does not answer, that prints one sentence, and no test runs. With --gate, the
sentence tells the person to run the gate again.

It needs Python 3.11 or newer, and Docker, running. It works on the machine that runs Docker
and inside a container that reaches Docker through its socket. The tests run at the same
time, which also proves that runs at the same time do not collide. The file has four parts:
one run of the script, Docker and PostgreSQL seen from the test, the tests, and the lines
that run the tests at the same time.
"""

from __future__ import annotations

import sys

# The same guard as in the other self-tests, for a run by hand with an old Python.
if sys.version_info < (3, 11):
    sys.stderr.write(
        "scripts/tests/test_with_test_database.py needs Python 3.11 or newer and this is Python "
        "%d.%d, so install a newer Python (on macOS: brew install python) and run it again.\n"
        % sys.version_info[:2]
    )
    sys.exit(1)

import base64
import concurrent.futures
import datetime
import hashlib
import hmac
import json
import os
import re
import resource
import secrets
import shutil
import signal
import socket
import struct
import subprocess
import tempfile
import threading
import time
import unittest
from collections.abc import Callable
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
SCRIPT = REPO / "scripts" / "with-test-database.sh"
HELPER = REPO / "scripts" / "with-test-database.py"
GATE_FILE = REPO / "scripts" / "lint.sh"
GATE = GATE_FILE.read_text(encoding="utf-8")
SCRIPT_TEXT = SCRIPT.read_text(encoding="utf-8")
IMAGE = re.search(r'^POSTGRES_IMAGE="([^"]+)"$', SCRIPT_TEXT, re.M)[1]
# The age at which the script takes a stopped container for a leftover: twice its time limit.
LEFTOVER_SECONDS = 2 * int(re.search(r"^START_SECONDS=(\d+)$", SCRIPT_TEXT, re.M)[1])
assert "\nLEFTOVER_SECONDS=$((2 * START_SECONDS))\n" in SCRIPT_TEXT, "the self-test reads the limit for leftovers in this form"

# A command that dies by Ctrl-\ may write a core file into its folder. None is wanted.
resource.setrlimit(resource.RLIMIT_CORE, (0, resource.getrlimit(resource.RLIMIT_CORE)[1]))


def take_signals_as_a_terminal_starts_a_command() -> None:
    """Take Ctrl-C and Ctrl-\\ again in this process, when it was started with them ignored.

    A shell without job control starts a background job with SIGINT and SIGQUIT ignored, and a
    program hands an ignored signal on to every program it starts. The script under test and its
    command would then never hear the Ctrl-C of the two tests that send one, and the tests
    failed (found on 2026-11-30, when the self-test ran as a background job). A terminal starts
    a command with both signals taken, and `Run` promises that. So this process takes them
    again: a program that it starts then gets the system's default for both.
    """
    if signal.getsignal(signal.SIGINT) is signal.SIG_IGN:
        signal.signal(signal.SIGINT, signal.default_int_handler)
    if signal.getsignal(signal.SIGQUIT) is signal.SIG_IGN:
        signal.signal(signal.SIGQUIT, signal.SIG_DFL)


take_signals_as_a_terminal_starts_a_command()

# The sentences of the script. A test compares whole sentences, so a change of the wording is
# a change of this list. The first is the plan's wording (wiki/plans/install-and-claim.md).
NOT_RUNNING_IN_THE_GATE = "Start Docker, then run the gate again.\n"
NOT_RUNNING = "Start Docker, then run the command again.\n"
NO_DOCKER_IN_THE_GATE = "There is no docker command on the PATH, so install Docker, start it, then run the gate again.\n"
REFUSED_IN_THE_GATE = (
    "Docker refuses this user, so give the user access to Docker (on Linux, add it to the group docker), "
    "then run the gate again.\n"
)
REFUSED_INSIDE_A_CONTAINER = (
    "Docker refuses this user, and inside a container its socket belongs to root, so run the gate again as root.\n"
)
NO_SERVER_VERSION = (
    "The docker command names no server version, so no Docker server answers it; start Docker, then run the gate again.\n"
)
NO_REASON = "The docker command fails without saying why, so check Docker, then run the gate again.\n"
NO_DOWNLOAD = "Docker could not download the image, so check the network connection, then run the gate again.\n"
DOWNLOADING = f"Downloading the image {IMAGE}. This happens once.\n"
USAGE = (
    "Usage: scripts/with-test-database.sh [--gate] COMMAND [ARGUMENT...], "
    "or scripts/with-test-database.sh [--gate] --check.\n"
)
LOG_FOLLOWS = " The container's log follows, and the script removes the container."
STOPPED = "PostgreSQL stopped while it started." + LOG_FOLLOWS
TOO_SLOW = "PostgreSQL did not accept connections within 3 seconds." + LOG_FOLLOWS
NO_PORT = "Docker did not tell which port it published for PostgreSQL, so restart Docker, then run the command again."
NO_ADDRESS = "Docker did not tell the container's address on its network, so restart Docker, then run the command again."
KILLED = "The command did not end within 2 seconds of the signal, so scripts/with-test-database.sh killed it and what it started."


def says_docker(message: str) -> str:
    return f'Docker says "{message}", so fix that, then run the gate again.\n'


# What the script prints about the server. Its name is the only way the test learns it.
STARTING = re.compile(r"^Starting PostgreSQL 19 in the container (observatory-test-database-[0-9a-f]{12})\.$", re.M)
URL = re.compile(r"^postgres://postgres:(?P<password>[0-9a-f]{64})@(?P<host>[0-9.]+):(?P<port>[0-9]+)/postgres$")
PASSWORD = re.compile(r"[0-9a-f]{64}")

# The messages of the Docker command line that the fakes imitate. Docker 28 and older say the
# first when no daemon answers, and Docker 29 the second.
DAEMON_DOWN = "Cannot connect to the Docker daemon at unix:///var/run/docker.sock. Is the docker daemon running?"
DAEMON_GONE = (
    "failed to connect to the docker API at unix:///var/run/docker.sock; check if the path is correct and if the "
    "daemon is running: dial unix /var/run/docker.sock: connect: no such file or directory"
)
DAEMON_REFUSES = (
    "permission denied while trying to connect to the docker API at unix:///var/run/docker.sock: "
    "dial unix /var/run/docker.sock: connect: permission denied"
)
NO_CONTEXT = 'context "elsewhere": context not found: open /home/someone/.docker/contexts/meta/0/meta.json: no such file or directory'

# The command of a held run. It tells the test who it is and what it got, then waits for the
# exit status on its input.
HELD = 'printf "%s %s %s\\n" "$$" "$OBSERVATORY_TEST_DATABASE_URL" "$OBSERVATORY_TEST_DATABASE_CONTAINER"; read status; exit "$status"'

# How long a run may take. A start takes about 2 seconds; many at once take longer.
PATIENCE = 120


def masked(text: str) -> str:
    """The text with every password replaced, so a failing test does not print one."""
    return PASSWORD.sub("<password>", text)


# Part 1: one run of the script.


class Result:
    """What one run of the script gave."""

    def __init__(self, code: int, stdout: str, stderr: str) -> None:
        self.code = code
        self.stdout = stdout
        self.stderr = stderr

    def __str__(self) -> str:
        return masked(f"exit code {self.code}, standard output:\n{self.stdout}\nstandard error:\n{self.stderr}")


class Run:
    """The script, started in a process group of its own, as a terminal starts a command.

    It runs in a folder of its own, so that nothing it or its command leaves lands in the
    repository. Two threads read what it writes, so a test can wait for a line while it runs.
    """

    def __init__(self, *arguments: str, cwd: Path, env: dict[str, str] | None = None, script: Path = SCRIPT) -> None:
        self.process = subprocess.Popen(
            [str(script), *arguments],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            cwd=cwd,
            env=env,
            text=True,
            start_new_session=True,
        )
        self.lines: dict[str, list[str]] = {"stdout": [], "stderr": []}
        self.changed = threading.Condition()
        self.readers = [
            threading.Thread(target=self.read, args=(self.process.stdout, "stdout"), daemon=True),
            threading.Thread(target=self.read, args=(self.process.stderr, "stderr"), daemon=True),
        ]
        for reader in self.readers:
            reader.start()

    def read(self, stream, name: str) -> None:
        for line in stream:
            with self.changed:
                self.lines[name].append(line)
                self.changed.notify_all()
        with self.changed:
            self.lines[name].append("")  # the end of the stream
            self.changed.notify_all()

    def text(self, name: str) -> str:
        with self.changed:
            return "".join(self.lines[name])

    def wait_for(self, name: str, pattern: re.Pattern[str], timeout: float = PATIENCE) -> re.Match[str]:
        """Wait until the stream holds a line that matches, and return the match."""
        deadline = time.monotonic() + timeout
        with self.changed:
            while True:
                for line in self.lines[name]:
                    found = pattern.search(line.rstrip("\n"))
                    if found:
                        return found
                ended = bool(self.lines[name]) and self.lines[name][-1] == ""
                left = deadline - time.monotonic()
                if ended or left <= 0:
                    held = "".join(self.lines[name])
                    raise AssertionError(masked(f"no line on {name} matches {pattern.pattern}; it holds:\n{held}"))
                self.changed.wait(left)

    def container(self) -> str | None:
        """The name of the server's container, once the script has said it."""
        found = STARTING.search(self.text("stderr"))
        return found[1] if found else None

    def finish(self, timeout: float = PATIENCE) -> Result:
        try:
            code = self.process.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            self.stop()
            raise AssertionError(masked(f"the script did not end within {timeout} seconds:\n{self.text('stderr')}"))
        for reader in self.readers:
            reader.join(timeout=10)
        return Result(code, self.text("stdout"), self.text("stderr"))

    def stop(self) -> None:
        """Make sure nothing of this run is left: the script, and its container."""
        if self.process.poll() is None:
            self.process.terminate()
            try:
                self.process.wait(timeout=30)
            except subprocess.TimeoutExpired:
                self.process.kill()
                self.process.wait()
        # Only the input. The reader threads hold the two outputs, and closing one under a
        # thread that waits on it would wait too, as long as a process that the script left
        # behind keeps it open. The threads end with the outputs, and stop no test.
        try:
            self.process.stdin.close()
        except OSError:
            pass
        name = self.container()
        if name:
            subprocess.run(["docker", "rm", "--force", "--volumes", name], capture_output=True, check=False)


class Held:
    """A run whose command waits until the test gives it an exit status."""

    def __init__(self, run: Run) -> None:
        self.run = run
        line = run.wait_for("stdout", re.compile(r"^(\d+) (\S+) (\S+)$"))
        self.pid = int(line[1])
        self.url = line[2]
        self.container = line[3]
        found = URL.match(self.url)
        if not found:
            raise AssertionError(masked(f"the URL has the wrong shape: {self.url}"))
        self.password = found["password"]
        self.host = found["host"]
        self.port = int(found["port"])

    def release(self, status: int) -> Result:
        self.run.process.stdin.write(f"{status}\n")
        self.run.process.stdin.close()
        return self.run.finish()


# Part 2: Docker and PostgreSQL, seen from the test.


def docker(*arguments: str, stdin: str | None = None) -> subprocess.CompletedProcess:
    return subprocess.run(["docker", *arguments], input=stdin, capture_output=True, text=True, check=False)


def state(container: str) -> str:
    """running, exited and so on, or gone."""
    found = docker("container", "inspect", "--format", "{{.State.Status}}", container)
    return found.stdout.strip() if found.returncode == 0 else "gone"


def inspect(container: str) -> dict:
    found = docker("container", "inspect", container)
    if found.returncode != 0:
        raise AssertionError(f"docker cannot inspect {container}: {found.stderr}")
    return json.loads(found.stdout)[0]


def made_at(container: str) -> float:
    """When Docker made the container, by Docker's clock, in seconds since 1970 with the fraction."""
    return datetime.datetime.fromisoformat(inspect(container)["Created"]).timestamp()


def psql_inside(container: str, query: str) -> str:
    """The answer to a query over the socket file inside the container, where no password is asked."""
    done = docker("exec", container, "psql", "-U", "postgres", "-d", "postgres", "-XAtc", query)
    if done.returncode != 0:
        raise AssertionError(f"psql inside {container} failed: {done.stderr}")
    return done.stdout.strip()


def running(pid: int) -> bool:
    """Whether the process is there and has not ended. An ended one may wait as a zombie."""
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    if os.path.isdir("/proc/self"):
        try:
            return Path(f"/proc/{pid}/stat").read_text(errors="replace").rpartition(")")[2].split()[0] != "Z"
        except OSError:
            return False
    status = subprocess.run(["ps", "-o", "stat=", "-p", str(pid)], capture_output=True, text=True).stdout.strip()
    return bool(status) and not status.startswith("Z")


def kill_what_runs(pids: list[int]) -> None:
    for pid in pids:
        if running(pid):
            os.kill(pid, signal.SIGKILL)


def answers(host: str, port: int) -> bool:
    """Whether PostgreSQL answers there, seen from the test. The script asks the same way."""
    try:
        with socket.create_connection((host, port), timeout=3) as connection:
            connection.sendall(bytes([0, 0, 0, 8, 4, 210, 22, 47]))
            return connection.recv(1) in (b"N", b"S")
    except OSError:
        return False


class Postgres:
    """Just enough of PostgreSQL's protocol to sign in as postgres with SCRAM-SHA-256.

    The test signs in from where it runs, at the address the command got, without a client
    program: none is on a Mac, and one inside the container would come from elsewhere.
    """

    def __init__(self, host: str, port: int) -> None:
        self.connection = socket.create_connection((host, port), timeout=10)

    def __enter__(self) -> Postgres:
        return self

    def __exit__(self, *_) -> None:
        self.connection.close()

    def exact(self, size: int) -> bytes:
        data = b""
        while len(data) < size:
            piece = self.connection.recv(size - len(data))
            if not piece:
                raise AssertionError("the server closed the connection")
            data += piece
        return data

    def receive(self) -> tuple[bytes, bytes]:
        kind = self.exact(1)
        return kind, self.exact(struct.unpack("!I", self.exact(4))[0] - 4)

    def send(self, kind: bytes, body: bytes) -> None:
        self.connection.sendall(kind + struct.pack("!I", len(body) + 4) + body)

    def start(self) -> tuple[bytes, bytes]:
        """Ask to sign in as postgres, and return the server's first answer."""
        body = struct.pack("!I", 196608) + b"user\0postgres\0database\0postgres\0\0"
        self.connection.sendall(struct.pack("!I", len(body) + 4) + body)
        return self.receive()

    @staticmethod
    def code_of(body: bytes) -> str:
        """The SQLSTATE of an error message."""
        return next((field[1:].decode() for field in body.split(b"\0") if field.startswith(b"C")), "?")


def what_the_server_asks_for(host: str, port: int) -> str:
    """The server's first answer to a sign-in without a password."""
    with Postgres(host, port) as server:
        kind, body = server.start()
    if kind == b"E":
        return f"error {Postgres.code_of(body)}"
    method = struct.unpack("!I", body[:4])[0]
    return {0: "nothing", 10: "a password (SCRAM)"}.get(method, f"authentication method {method}")


def sign_in(host: str, port: int, password: str) -> str:
    """Sign in as postgres with the password: "signed in", or the SQLSTATE of the refusal."""
    with Postgres(host, port) as server:
        kind, body = server.start()
        if kind == b"E":
            return Postgres.code_of(body)
        if struct.unpack("!I", body[:4])[0] != 10 or b"SCRAM-SHA-256\0" not in body[4:]:
            return "no SCRAM-SHA-256 was asked for"
        nonce = base64.b64encode(secrets.token_bytes(18)).decode()
        first_bare = f"n=,r={nonce}"
        first = f"n,,{first_bare}".encode()
        server.send(b"p", b"SCRAM-SHA-256\0" + struct.pack("!I", len(first)) + first)
        kind, body = server.receive()
        if kind == b"E":
            return Postgres.code_of(body)
        server_first = body[4:].decode()
        parts = dict(item.split("=", 1) for item in server_first.split(","))
        salted = hashlib.pbkdf2_hmac("sha256", password.encode(), base64.b64decode(parts["s"]), int(parts["i"]))
        client_key = hmac.new(salted, b"Client Key", "sha256").digest()
        final_bare = f"c=biws,r={parts['r']}"
        signature = hmac.new(hashlib.sha256(client_key).digest(), f"{first_bare},{server_first},{final_bare}".encode(), "sha256").digest()
        proof = base64.b64encode(bytes(a ^ b for a, b in zip(client_key, signature))).decode()
        server.send(b"p", f"{final_bare},p={proof}".encode())
        while True:
            kind, body = server.receive()
            if kind == b"E":
                return Postgres.code_of(body)
            if kind == b"R" and struct.unpack("!I", body[:4])[0] == 0:
                return "signed in"


class ScriptCase(unittest.TestCase):
    """The helpers that start runs, fakes and copies, and clean up after them."""

    def start(self, *arguments: str, env: dict[str, str] | None = None, script: Path = SCRIPT) -> Run:
        run = Run(*arguments, cwd=self.folder(), env=env, script=script)
        self.addCleanup(run.stop)
        return run

    def hold(self, script: Path = SCRIPT, env: dict[str, str] | None = None) -> Held:
        self.need_docker()
        return Held(self.start("sh", "-c", HELD, script=script, env=env))

    def need_docker(self) -> None:
        if docker("version", "--format", "{{.Server.Version}}").returncode != 0:
            self.fail("These tests need Docker, running: start Docker, then run the self-test again.")

    def folder(self) -> Path:
        top = tempfile.TemporaryDirectory(prefix="test-database-")
        self.addCleanup(top.cleanup)
        return Path(top.name)

    def fake(self, folder: Path, name: str, body: str) -> Path:
        """A program in `folder` that records each call in `folder/<name>.log`, then runs `body`."""
        path = folder / name
        path.write_text(f'#!/bin/sh\nprintf "%s\\n" "$*" >> "{folder / name}.log"\n{body}\n', encoding="utf-8")
        path.chmod(0o755)
        return path

    def with_fake(self, folder: Path) -> dict[str, str]:
        return {**os.environ, "PATH": f"{folder}{os.pathsep}{os.environ['PATH']}"}

    def fake_docker(self, version: str, more: str = "") -> tuple[dict[str, str], Path]:
        """An environment whose `docker` answers `docker version` with `version` (shell code).

        `more` adds cases. Any other call fails, so a test also sees when the script asks for more.
        """
        folder = self.folder()
        cases = f"  version) {version} ;;\n{more}  *) echo \"fake docker: $*\" >&2; exit 99 ;;"
        self.fake(folder, "docker", f'case "$1" in\n{cases}\nesac')
        return self.with_fake(folder), folder / "docker.log"

    def docker_that_gets_one_thing_wrong(self, cases: str) -> dict[str, str]:
        """An environment whose `docker` handles the cases, matched on all its words, and passes
        everything else to the real docker."""
        real = shutil.which("docker")
        if real is None:
            self.fail("This test needs the docker command; install Docker, then run the self-test again.")
        folder = self.folder()
        self.fake(folder, "docker", f'case "$*" in\n{cases}\n  *) exec "{real}" "$@" ;;\nesac')
        return self.with_fake(folder)

    def copy_of_the_script(self, *edits: tuple[str, str]) -> Path:
        """A copy of the script, beside a copy of its helper, with each `old` text, found exactly
        once, replaced by `new`."""
        text = SCRIPT_TEXT
        for old, new in edits:
            if text.count(old) != 1:
                raise AssertionError(f"the script must hold {old!r} exactly once for this test")
            text = text.replace(old, new)
        folder = self.folder()
        shutil.copy(HELPER, folder / HELPER.name)
        path = folder / SCRIPT.name
        path.write_text(text, encoding="utf-8")
        path.chmod(0o755)
        return path

    def assert_removed(self, container: str | None) -> None:
        self.assertIsNotNone(container, "the script never said which container it started")
        self.assertEqual(state(container), "gone", f"the container {container} is still there")

    def assert_ended(self, *pids: int) -> None:
        self.assertEqual([pid for pid in pids if running(pid)], [], "these processes of the command still run")


# Part 3: the tests.


class WhenDockerDoesNotAnswer(ScriptCase):
    """One sentence on standard error, exit status 125, and nothing else happens."""

    def assert_says(self, result: Result, sentence: str) -> None:
        self.assertEqual(result.code, 125, result)
        self.assertEqual(result.stdout, "", result)
        self.assertEqual(result.stderr, sentence, result)

    def test_in_the_gate_the_person_reads_the_sentence_of_the_plan_and_nothing_runs(self) -> None:
        env, calls = self.fake_docker(f'echo "{DAEMON_DOWN}" >&2; exit 1')
        marker = self.folder() / "the command ran"
        for arguments in (["--gate", "--check"], ["--gate", "touch", str(marker)]):
            with self.subTest(arguments[1]):
                self.assert_says(self.start(*arguments, env=env).finish(), NOT_RUNNING_IN_THE_GATE)
        self.assertFalse(marker.exists(), "the command ran without Docker")
        # Each run asks for the version, and after the failure for the reason. Nothing more.
        asked = calls.read_text(encoding="utf-8").splitlines()
        self.assertEqual(asked, ["version --format {{.Server.Version}}", "version"] * 2, "the script asked Docker for more")

    def test_the_real_docker_command_with_no_daemon_behind_it_gets_the_same_sentence(self) -> None:
        # The real command line, pointed at a socket where nothing listens.
        env = {**os.environ, "DOCKER_HOST": f"unix://{self.folder() / 'no-docker.sock'}"}
        self.assert_says(self.start("--gate", "--check", env=env).finish(), NOT_RUNNING_IN_THE_GATE)

    def test_the_words_of_docker_29_for_a_missing_daemon_get_the_same_sentence(self) -> None:
        env, _ = self.fake_docker(f'echo "{DAEMON_GONE}" >&2; exit 1')
        self.assert_says(self.start("--gate", "--check", env=env).finish(), NOT_RUNNING_IN_THE_GATE)

    def test_outside_the_gate_the_sentence_says_to_run_the_command_again(self) -> None:
        env, _ = self.fake_docker(f'echo "{DAEMON_DOWN}" >&2; exit 1')
        self.assert_says(self.start("true", env=env).finish(), NOT_RUNNING)

    def test_without_a_docker_command_the_sentence_says_to_install_docker(self) -> None:
        # The PATH holds only the two programs that the script needs before it asks Docker.
        folder = self.folder()
        for program in ("bash", "python3"):
            os.symlink(shutil.which(program), folder / program)
        env = {**os.environ, "PATH": str(folder)}
        for arguments in (["--gate", "--check"], ["--gate", "true"]):
            with self.subTest(arguments[1]):
                self.assert_says(self.start(*arguments, env=env).finish(), NO_DOCKER_IN_THE_GATE)

    def test_a_user_that_docker_refuses_is_told_what_helps_on_a_machine_and_in_a_container(self) -> None:
        # Inside a container, the socket that the container was given belongs to root, so a
        # group cannot help there. The copies say where the script runs.
        env, _ = self.fake_docker(f'echo "{DAEMON_REFUSES}" >&2; exit 1')
        markers = 'CONTAINER_MARKERS="/.dockerenv /run/.containerenv"\n'
        marker = self.folder() / "dockerenv"
        on_a_machine = self.copy_of_the_script((markers, f'CONTAINER_MARKERS="{marker}"\n'))
        self.assert_says(self.start("--gate", "--check", env=env, script=on_a_machine).finish(), REFUSED_IN_THE_GATE)
        marker.write_text("")
        in_a_container = self.copy_of_the_script((markers, f'CONTAINER_MARKERS="{marker}"\n'))
        self.assert_says(self.start("--gate", "--check", env=env, script=in_a_container).finish(), REFUSED_INSIDE_A_CONTAINER)

    def test_any_other_error_of_docker_is_quoted_and_not_taken_for_docker_being_stopped(self) -> None:
        cases = {
            "a context that does not exist": (f"echo '{NO_CONTEXT}' >&2; exit 1", says_docker(NO_CONTEXT)),
            "a warning before the error": (f"echo 'WARNING: something' >&2; echo '{NO_CONTEXT}' >&2; exit 1", says_docker(NO_CONTEXT)),
            "no message at all": ("exit 1", NO_REASON),
            "no server version": ("exit 0", NO_SERVER_VERSION),
        }
        for name, (version, sentence) in cases.items():
            with self.subTest(name):
                env, _ = self.fake_docker(version)
                self.assert_says(self.start("--gate", "--check", env=env).finish(), sentence)

    def test_the_real_docker_command_with_a_wrong_setting_is_quoted(self) -> None:
        settings = {
            "DOCKER_CONTEXT": ("no-such-context-of-the-self-test", "no-such-context-of-the-self-test"),
            "DOCKER_API_VERSION": ("1.20", "1.20 is too old"),
        }
        for variable, (value, quoted) in settings.items():
            with self.subTest(variable):
                env = {key: item for key, item in os.environ.items() if key != "DOCKER_HOST"}
                result = self.start("--gate", "--check", env={**env, variable: value}).finish()
                self.assertEqual(result.code, 125, result)
                self.assertRegex(result.stderr, r'\ADocker says "[^\n]*' + re.escape(quoted) + r'[^\n]*", so fix that, then run the gate again\.\n\Z')

    def test_the_check_passes_and_names_the_version_when_docker_answers(self) -> None:
        # Docker can warn on standard error and still answer. The warning is not the version.
        more = "  ps) ;;\n  image) exit 0 ;;\n"
        env, _ = self.fake_docker('echo "WARNING: Error loading config file" >&2; echo 29.7.2', more)
        result = self.start("--gate", "--check", env=env).finish()
        self.assertEqual(result.code, 0, result)
        self.assertEqual((result.stdout, result.stderr), ("Docker 29.7.2 answers.\n", ""), result)

    def test_the_gate_stops_at_its_first_step_with_the_sentence(self) -> None:
        # The gate itself, with a fake docker and a fake cargo. It must stop before cargo runs.
        env, _ = self.fake_docker(f'echo "{DAEMON_DOWN}" >&2; exit 1')
        folder = Path(env["PATH"].split(os.pathsep)[0])
        self.fake(folder, "cargo", "exit 99")
        self.fake(folder, "cargo-deny", "exit 99")
        started = time.monotonic()
        done = subprocess.run([str(GATE_FILE)], env=env, capture_output=True, text=True, check=False, timeout=PATIENCE)
        result = Result(done.returncode, done.stdout, done.stderr)
        self.assertNotEqual(result.code, 0, result)
        self.assertEqual(result.stdout, "\n==> Docker is running\n", result)
        self.assertEqual(result.stderr, NOT_RUNNING_IN_THE_GATE, result)
        self.assertFalse((folder / "cargo.log").exists(), "the gate ran cargo before it checked Docker")
        self.assertFalse((folder / "cargo-deny.log").exists(), "the gate ran cargo-deny before it checked Docker")
        self.assertLess(time.monotonic() - started, 30)

    def test_this_self_test_says_the_sentence_once_and_runs_no_test(self) -> None:
        # When Docker stops in the middle of the gate, the person reads one sentence, not a
        # failure for every test.
        env, _ = self.fake_docker(f'echo "{DAEMON_DOWN}" >&2; exit 1')
        command = [sys.executable, "-I", str(Path(__file__).resolve()), "--gate"]
        done = subprocess.run(command, env=env, capture_output=True, text=True, check=False, timeout=PATIENCE)
        self.assertEqual((done.returncode, done.stdout, done.stderr), (125, "", NOT_RUNNING_IN_THE_GATE), done)


class TheImage(ScriptCase):
    """--check fetches a missing image in the open, so the download never hides in a test."""

    MISSING = "  ps) ;;\n  image) exit 1 ;;\n"

    def test_check_downloads_a_missing_image_and_shows_it(self) -> None:
        env, calls = self.fake_docker("echo 29.7.2", self.MISSING + '  pull) echo "layer 1 of 9: done"; exit 0 ;;\n')
        result = self.start("--gate", "--check", env=env).finish()
        self.assertEqual(result.code, 0, result)
        self.assertEqual(result.stderr, DOWNLOADING + "layer 1 of 9: done\n", result)
        self.assertIn(f"pull {IMAGE}", calls.read_text(encoding="utf-8").splitlines())

    def test_a_download_that_fails_gets_one_sentence(self) -> None:
        env, _ = self.fake_docker("echo 29.7.2", self.MISSING + '  pull) echo "dial tcp: lookup registry-1.docker.io: no such host" >&2; exit 1 ;;\n')
        result = self.start("--gate", "--check", env=env).finish()
        self.assertEqual(result.code, 125, result)
        self.assertEqual(result.stderr, DOWNLOADING + "dial tcp: lookup registry-1.docker.io: no such host\n" + NO_DOWNLOAD, result)

    def test_the_image_is_pinned_once_by_its_postgresql_19_tag_and_its_digest(self) -> None:
        pins = re.findall(r'^POSTGRES_IMAGE="(postgres:19\.\d+-[a-z]+@sha256:[0-9a-f]{64})"$', SCRIPT_TEXT, re.M)
        self.assertEqual(len(pins), 1, "the script must pin the image in exactly one line")
        self.assertEqual(SCRIPT_TEXT.count("postgres:19"), 1, "the image must be named in that line only")


class StartedAsABackgroundJob(unittest.TestCase):
    """The self-test started with Ctrl-C and Ctrl-\\ ignored, as a shell without job control starts
    a background job, still starts its programs with both signals taken."""

    # What a program started by the self-test sees: whether each signal is ignored there.
    SEEN = "import signal; print(signal.getsignal(signal.SIGINT) is signal.SIG_IGN, signal.getsignal(signal.SIGQUIT) is signal.SIG_IGN)"

    def seen_by_a_started_program(self, before: str) -> str:
        """Run a Python with both signals ignored that runs `before` and then starts a program."""
        inner = f"import subprocess, sys\n{before}\nsubprocess.run([sys.executable, '-I', '-c', {self.SEEN!r}], check=True)"
        command = 'trap "" INT QUIT; exec "$0" -I -c "$1"'
        result = subprocess.run(["sh", "-c", command, sys.executable, inner], capture_output=True, text=True, check=False)
        self.assertEqual((result.returncode, result.stderr), (0, ""), result)
        return result.stdout

    def test_a_program_started_with_both_signals_ignored_hands_that_on(self) -> None:
        # This is the fault's cause, and proves that the next test can fail.
        self.assertEqual(self.seen_by_a_started_program("pass"), "True True\n")

    def test_the_self_test_takes_both_signals_again_before_it_starts_a_program(self) -> None:
        load = (
            "import importlib.util\n"
            f"spec = importlib.util.spec_from_file_location('self_test', {str(Path(__file__).resolve())!r})\n"
            "module = importlib.util.module_from_spec(spec)\n"
            "sys.modules['self_test'] = module\n"
            "spec.loader.exec_module(module)"
        )
        self.assertEqual(self.seen_by_a_started_program(load), "False False\n")


class TheArguments(ScriptCase):
    """A call the script cannot act on fails before Docker is asked anything."""

    def test_a_call_without_a_command_or_with_an_unknown_option_fails_with_the_usage(self) -> None:
        env, calls = self.fake_docker("exit 99")
        for arguments in ([], ["--gate"], ["--unknown", "true"], ["--check", "true"]):
            with self.subTest(" ".join(arguments) or "nothing"):
                result = self.start(*arguments, env=env).finish()
                self.assertEqual((result.code, result.stdout, result.stderr), (125, "", USAGE), result)
        self.assertFalse(calls.exists(), "the script asked Docker before it read its arguments")

    def test_a_command_that_does_not_exist_fails_with_127_before_a_server_starts(self) -> None:
        env, calls = self.fake_docker("exit 99")
        result = self.start("--gate", "no-such-command-for-the-test", env=env).finish()
        sentence = "There is no command named no-such-command-for-the-test, so there is nothing to run.\n"
        self.assertEqual((result.code, result.stdout, result.stderr), (127, "", sentence), result)
        self.assertFalse(calls.exists(), "the script asked Docker for a command that does not exist")

    def test_two_dashes_end_the_options(self) -> None:
        env, _ = self.fake_docker(f'echo "{DAEMON_DOWN}" >&2; exit 1')
        result = self.start("--gate", "--", "true", env=env).finish()
        self.assertEqual(result.stderr, NOT_RUNNING_IN_THE_GATE, result)


class TheServer(ScriptCase):
    """The command gets a PostgreSQL 19 superuser, and the server leaves nothing behind."""

    def test_every_connection_over_the_network_needs_the_password(self) -> None:
        held = self.hold()
        self.assertTrue(answers(held.host, held.port), f"PostgreSQL does not answer at {held.host}:{held.port}")
        self.assertEqual(what_the_server_asks_for(held.host, held.port), "a password (SCRAM)")
        self.assertEqual(sign_in(held.host, held.port, "0" * 64), "28P01", "the server took a wrong password")
        self.assertEqual(sign_in(held.host, held.port, held.password), "signed in")
        rules = psql_inside(held.container, "select type || ' ' || auth_method from pg_hba_file_rules where type like 'host%'")
        self.assertEqual(set(rules.splitlines()), {"host scram-sha-256"}, "a rule for the network needs no password")
        self.assertEqual(held.release(0).code, 0)
        self.assert_removed(held.container)

    def test_the_server_is_postgresql_19_and_the_user_a_superuser(self) -> None:
        held = self.hold()
        self.assertEqual(psql_inside(held.container, "show server_version_num")[:2], "19")
        self.assertEqual(psql_inside(held.container, "select rolsuper from pg_roles where rolname = 'postgres'"), "t")
        self.assertEqual(held.release(0).code, 0)

    def test_the_data_is_in_memory_no_volume_is_made_and_the_port_is_open_to_this_machine_only(self) -> None:
        held = self.hold()
        details = inspect(held.container)
        self.assertEqual([mount for mount in details["Mounts"] if mount["Type"] == "volume"], [])
        self.assertIn("/var/lib/postgresql", details["HostConfig"]["Tmpfs"])
        mounts = docker("exec", held.container, "cat", "/proc/mounts").stdout.splitlines()
        self.assertIn("tmpfs", [line.split()[2] for line in mounts if line.split()[1] == "/var/lib/postgresql"])
        bindings = details["HostConfig"]["PortBindings"]["5432/tcp"]
        self.assertEqual([binding["HostIp"] for binding in bindings], ["127.0.0.1"])
        self.assertEqual(details["Config"]["Labels"].get("observatory.test-database"), "true")
        self.assertEqual(held.release(0).code, 0)
        self.assert_removed(held.container)

    def test_the_password_is_not_printed_nor_kept_in_the_settings_the_log_or_a_file_of_the_container(self) -> None:
        held = self.hold()
        self.assertNotIn(held.password, json.dumps(inspect(held.container)), "docker inspect shows the password")
        log = docker("logs", held.container)
        self.assertNotIn(held.password, log.stdout + log.stderr, "the container's log holds the password")
        left = docker("exec", held.container, "sh", "-c", "ls -A /dev/shm | grep password || true").stdout.strip()
        self.assertEqual(left, "", "the password file is still in the container")
        result = held.release(0)
        self.assertNotIn(held.password, result.stderr, "the script printed the password")
        self.assertEqual(result.stdout.count(held.password), 1, "only the command's own line may hold it")

    def test_the_exit_status_is_passed_on_and_runs_at_the_same_time_do_not_collide(self) -> None:
        self.need_docker()
        statuses = [0, 1, 7, 255]
        with concurrent.futures.ThreadPoolExecutor(max_workers=len(statuses)) as pool:
            helds = list(pool.map(lambda _: Held(self.start("sh", "-c", HELD)), statuses))
        self.assertEqual(len({held.container for held in helds}), len(helds), "two runs share a container")
        self.assertEqual(len({(held.host, held.port) for held in helds}), len(helds), "two runs share an address")
        self.assertEqual(len({held.password for held in helds}), len(helds), "two runs share a password")
        for held, status in zip(helds, statuses):
            with self.subTest(status=status):
                self.assertEqual(held.release(status).code, status)
                self.assert_removed(held.container)

    def test_the_command_starts_only_once_the_real_server_listens(self) -> None:
        # The image first starts PostgreSQL for its set-up, listening on no network address,
        # and runs the files in /docker-entrypoint-initdb.d then. One that sleeps makes that
        # phase last 3 seconds, so a check that passes too early lets the command start in it.
        # The copy also skips the check of the address, which would catch that a second time,
        # so this test proves the check of readiness alone.
        slow = 'echo "sleep 3" > /docker-entrypoint-initdb.d/slow.sh; exec docker-entrypoint.sh postgres\''
        skip = ('if python3 -I "$helper" answers 127.0.0.1 "$port" "$(try_seconds)"; then', "if true; then")
        held = self.hold(script=self.copy_of_the_script((WhenTheServerFails.ENTRYPOINT, slow), skip))
        self.assertEqual(psql_inside(held.container, "show listen_addresses"), "*", "the command started during the set-up")
        self.assertEqual(held.release(0).code, 0)
        self.assert_removed(held.container)

    def test_the_address_is_tried_again_until_the_time_limit(self) -> None:
        # Some tools forward a published port late. Here the port that Docker tells is a fake
        # one, where something like PostgreSQL begins to answer only 2 seconds after the script
        # asked for the port, and the container's own address is one that leads nowhere.
        # The port is free until then. A port that is taken but not yet listening would not
        # refuse a connection on macOS: it would hold it, and take it once it listens.
        with socket.socket() as probe:
            probe.bind(("127.0.0.1", 0))
            port = probe.getsockname()[1]
        late = socket.socket()
        late.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        self.addCleanup(late.close)
        asked = self.folder() / "the script asked for the port"

        def answer_later() -> None:
            deadline = time.monotonic() + PATIENCE
            while not asked.exists() and time.monotonic() < deadline:
                time.sleep(0.05)
            time.sleep(2)
            late.bind(("127.0.0.1", port))
            late.listen(8)
            while True:
                try:
                    connection, _ = late.accept()
                except OSError:
                    return
                with connection:
                    connection.recv(8)
                    connection.sendall(b"N")

        threading.Thread(target=answer_later, daemon=True).start()
        env = self.docker_that_gets_one_thing_wrong(
            f'  "port "*) touch "{asked}"; echo "127.0.0.1:{port}" ;;\n  *NetworkSettings.Networks*) echo "192.0.2.1 " ;;'
        )
        held = self.hold(env=env)
        self.assertEqual((held.host, held.port), ("127.0.0.1", port))
        self.assertEqual(held.release(0).code, 0)
        self.assert_removed(held.container)

    def test_the_arguments_reach_the_command_unchanged(self) -> None:
        self.need_docker()
        words = ["one word", "", "*", "$HOME", "--gate", "two\nlines"]
        result = self.start("python3", "-c", "import sys, json; print(json.dumps(sys.argv[1:]))", *words).finish()
        self.assertEqual(result.code, 0, result)
        self.assertEqual(json.loads(result.stdout), words)
        self.assert_removed(STARTING.search(result.stderr)[1])


class Signals(ScriptCase):
    """After a signal the script ends the command and all it started, removes the server, and
    ends by that signal."""

    def assert_signal_cleans_up(self, number: signal.Signals, to_the_group: bool) -> None:
        held = self.hold()
        if to_the_group:
            os.killpg(held.run.process.pid, number)  # what a terminal does on Ctrl-C or Ctrl-\
        else:
            held.run.process.send_signal(number)  # what `kill` does
        result = held.run.finish(timeout=30)
        self.assertEqual(result.code, -number, result)
        self.assert_removed(held.container)
        self.assert_ended(held.pid)

    def test_sigterm_to_the_script_alone(self) -> None:
        self.assert_signal_cleans_up(signal.SIGTERM, to_the_group=False)

    def test_ctrl_c_which_reaches_the_script_and_the_command(self) -> None:
        self.assert_signal_cleans_up(signal.SIGINT, to_the_group=True)

    def test_ctrl_backslash_which_reaches_the_script_and_the_command(self) -> None:
        self.assert_signal_cleans_up(signal.SIGQUIT, to_the_group=True)

    def test_sigint_to_the_script_alone(self) -> None:
        self.assert_signal_cleans_up(signal.SIGINT, to_the_group=False)

    def test_sighup_to_the_script_alone(self) -> None:
        self.assert_signal_cleans_up(signal.SIGHUP, to_the_group=False)

    # The part of the script that starts the server and finds its address: from its first line
    # to the start of the command.
    SERVER_FROM = "# The name is set before the start, so that a signal during the start still removes it.\n"
    SERVER_TO = 'OBSERVATORY_TEST_DATABASE_URL="postgres://'

    def without_a_server(self) -> tuple[Path, dict[str, str]]:
        """A copy of the script whose server is a stand-in, and a docker that passes the checks before it.

        The stand-in starts no container. Like the docker command that feeds the real one, it is a
        child of the script in a process group of its own, which lives until the script closes its
        input. A run then takes a fraction of a second, so a test can repeat it many times.
        """
        start, end = SCRIPT_TEXT.index(self.SERVER_FROM), SCRIPT_TEXT.index(self.SERVER_TO)
        stand_in = (
            "pipe_folder=$(mktemp -d)\n"
            'mkfifo "$pipe_folder/input"\n'
            'python3 -I "$helper" alone cat <"$pipe_folder/input" >/dev/null &\n'
            "feeder=$!\n"
            'exec 8>"$pipe_folder/input"\n'
            'rm "$pipe_folder/input"\n'
            'rmdir "$pipe_folder"\n'
            "host=192.0.2.1\n"
            "port=5432\n"
        )
        script = self.copy_of_the_script((SCRIPT_TEXT[start:end], stand_in))
        env, _ = self.fake_docker("echo 29.7.2", "  ps) ;;\n  image) exit 0 ;;\n")
        return script, env

    def test_a_signal_to_the_group_never_holds_the_script_after_the_command_died_of_it(self) -> None:
        # Found on 2026-12-03 in the Linux container: after Ctrl-C or Ctrl-\, which end the command
        # at the moment the script's trap starts, bash 5 can lose the command's exit, and a `wait`
        # for it in the trap then waited for the docker command that feeds the server, which never
        # ends while the script holds its input. The two tests above caught it about once in 60
        # signals. Without a server a run takes a fraction of a second, so this test makes 400.
        # Against the old script it failed 5 times in 5 (12 hangs in 2,000 runs); the next test
        # catches the cause itself every time.
        script, env = self.without_a_server()
        folder = self.folder()
        runs = [number for number in (signal.SIGINT, signal.SIGQUIT) for _ in range(200)]

        def one(number: signal.Signals) -> str | None:
            run = Run("sh", "-c", HELD, cwd=folder, env=env, script=script)
            try:
                held = Held(run)
                os.killpg(run.process.pid, number)
                try:
                    code = run.process.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    return f"{number.name}: the script did not end within 10 seconds"
                if code != -number:
                    return f"{number.name}: {run.finish()}"
                if running(held.pid):
                    return f"{number.name}: the command still runs"
                return None
            finally:
                if run.process.poll() is None:
                    os.killpg(run.process.pid, signal.SIGKILL)
                run.stop()

        with concurrent.futures.ThreadPoolExecutor(max_workers=8) as pool:
            failures = [failure for failure in pool.map(one, runs) if failure]
        self.assertEqual(failures, [], f"{len(failures)} of {len(runs)} runs failed")

    def test_the_trap_does_not_wait_for_the_command_with_the_shells_wait(self) -> None:
        # The cause of the fault above, read from the script: the helper's `stop` waits for the
        # command and all it started, and bash's `wait` in a trap may wait for ever.
        trap = SCRIPT_TEXT[SCRIPT_TEXT.index("\non_signal() {\n") :]
        trap = trap[: trap.index("\n}\n")]
        self.assertIn('python3 -I "$helper" stop "$child"', trap)
        self.assertNotRegex(trap, r"(?m)^\s*wait\b", "on_signal must not call the shell's wait")

    def tree(self, command: str, script: Path = SCRIPT) -> tuple[Run, list[int]]:
        """A run whose command prints its own number and that of the process it started."""
        self.need_docker()
        run = self.start("sh", "-c", command, script=script)
        pids = [int(pid) for pid in run.wait_for("stdout", re.compile(r"^(\d+) (\d+)$")).groups()]
        self.addCleanup(kill_what_runs, pids)  # what a broken script would leave
        return run, pids

    def test_a_signal_reaches_what_the_command_started_too(self) -> None:
        # cargo test is such a command: the test program is a process that cargo started.
        run, pids = self.tree('sleep 600 & echo "$$ $!"; wait')
        run.process.send_signal(signal.SIGTERM)
        result = run.finish(timeout=30)
        self.assertEqual(result.code, -signal.SIGTERM, result)
        self.assert_ended(*pids)
        self.assert_removed(run.container())

    def test_a_command_that_ignores_the_signal_is_killed_after_the_time_limit(self) -> None:
        script = self.copy_of_the_script(("STOP_SECONDS=10\n", "STOP_SECONDS=2\n"))
        run, pids = self.tree('trap "" TERM; sleep 600 & echo "$$ $!"; wait', script=script)
        started = time.monotonic()
        run.process.send_signal(signal.SIGTERM)
        result = run.finish(timeout=30)
        self.assertEqual(result.code, -signal.SIGTERM, result)
        self.assertIn(KILLED, result.stderr)
        self.assertLess(time.monotonic() - started, 20)
        self.assert_ended(*pids)
        self.assert_removed(run.container())

    def test_a_signal_while_the_server_starts_removes_it_and_the_command_never_runs(self) -> None:
        self.need_docker()
        marker = self.folder() / "the command ran"
        run = self.start("touch", str(marker))
        container = run.wait_for("stderr", STARTING)[1]
        run.process.send_signal(signal.SIGTERM)
        result = run.finish(timeout=30)
        self.assertEqual(result.code, -signal.SIGTERM, result)
        self.assert_removed(container)
        self.assertFalse(marker.exists(), "the command ran after the signal")


class WhenTheScriptDiesWithoutCleaningUp(ScriptCase):
    """A run killed by SIGKILL cannot clean up. Its server stops by itself, and a later run
    removes it once it is old enough, but never a running server."""

    def assert_server_stops(self, to_the_group: bool) -> None:
        held = self.hold()
        if to_the_group:
            os.killpg(held.run.process.pid, signal.SIGKILL)  # as when the gate's container is killed
        else:
            held.run.process.kill()
        deadline = time.monotonic() + 20
        while state(held.container) == "running" and time.monotonic() < deadline:
            time.sleep(0.2)
        self.assertEqual(state(held.container), "exited", "the server still runs after its script died")

    def test_the_server_stops_when_the_script_alone_is_killed(self) -> None:
        self.assert_server_stops(to_the_group=False)

    def test_the_server_stops_when_the_script_and_its_command_are_killed(self) -> None:
        self.assert_server_stops(to_the_group=True)

    def test_a_later_run_removes_old_stopped_servers_with_their_volumes_and_no_running_one(self) -> None:
        # Two runs start at the same moment, as two gates may: Docker runs one prune at a time,
        # so a prune would make one of them fail.
        #
        # The ages do not depend on how fast the machine is. The helper measures them on
        # Docker's clock, and a fake docker tells it the time that the test chooses: the
        # script's own limit after the moment halfway between the making of the old container
        # and of the young one. The old one is then just older than the limit, and the young
        # one just younger, however long the runs take to start. The time is written with an
        # offset, as a Docker in another time zone writes it.
        script, container = self.script_with_a_label_of_its_own()
        old = container("old", "true", volume=True)
        volumes = [mount["Name"] for mount in inspect(old)["Mounts"] if mount["Type"] == "volume"]
        self.assertEqual(len(volumes), 1, "the old container must have the image's volume for this test")
        young = container("young", "true")
        busy = container("busy", "sleep", "600", detach=True)
        made_old, made_young = made_at(old), made_at(young)
        self.assertLess(made_old, made_young, "Docker made the young container before the old one ended")
        now = (made_old + made_young) / 2 + LEFTOVER_SECONDS
        written = datetime.datetime.fromtimestamp(now, datetime.timezone(datetime.timedelta(hours=1))).isoformat()
        env = self.docker_that_gets_one_thing_wrong(f'  "info --format {{{{.SystemTime}}}}") echo "{written}" ;;')
        results = [run.finish() for run in [self.start("--check", script=script, env=env) for _ in range(2)]]
        for result in results:
            self.assertEqual(result.code, 0, result)
            self.assertNotIn("could not", result.stderr, result)
        removed = "Removed 1 stopped test database that an earlier run left behind.\n"
        self.assertEqual(sum(result.stderr.count(removed) for result in results), 1, [str(result) for result in results])
        self.assertEqual((state(old), state(young), state(busy)), ("gone", "exited", "running"))
        self.assertNotEqual(docker("volume", "inspect", volumes[0]).returncode, 0, "the old container's volume is still there")
        # By Docker's real clock the young one is seconds old, far from the limit, and stays.
        # The run reads that clock, for a stopped container is there.
        again = self.start("--check", script=script).finish()
        self.assertEqual(again.code, 0, again)
        self.assertNotIn("could not", again.stderr, again)
        self.assertNotIn("Removed", again.stderr, again)
        self.assertEqual((state(young), state(busy)), ("exited", "running"))

    def test_without_the_time_of_dockers_clock_a_later_run_removes_nothing_and_says_why(self) -> None:
        script, container = self.script_with_a_label_of_its_own()
        old = container("old", "true")
        env = self.docker_that_gets_one_thing_wrong('  "info --format {{.SystemTime}}") echo "fake docker: no time" >&2; exit 1 ;;')
        result = self.start("--check", script=script, env=env).finish()
        self.assertEqual(result.code, 0, result)
        self.assertIn(
            "Docker could not tell the time of its clock, so the test databases that earlier runs left behind stay: "
            "fake docker: no time\n",
            result.stderr,
            result,
        )
        self.assertEqual(state(old), "exited")

    def script_with_a_label_of_its_own(self) -> tuple[Path, Callable[..., str]]:
        """A copy of the script with a label of its own, so that it touches no container of the
        other tests, and a maker of containers with that label, which the test removes again."""
        label = f"observatory.test-database=leftover-{secrets.token_hex(4)}"
        script = self.copy_of_the_script(('LABEL="observatory.test-database=true"\n', f'LABEL="{label}"\n'))
        self.need_docker()

        def container(name: str, *command: str, detach: bool = False, volume: bool = False) -> str:
            # Without a volume, as the script's own servers have their data in memory. A test
            # may ask for the image's volume, which must go with the container.
            full = f"{label.rpartition('=')[2]}-{name}"
            self.addCleanup(docker, "rm", "--force", "--volumes", full)
            options = ["--name", full, "--label", label, "--entrypoint", command[0]]
            options += [] if volume else ["--tmpfs", "/var/lib/postgresql"]
            started = docker("run", *(["--detach"] if detach else []), *options, IMAGE, *command[1:])
            self.assertEqual(started.returncode, 0, started.stderr)
            return full

        return script, container


class WhenTheServerFails(ScriptCase):
    """A plain sentence, the container's log, exit status 125, and no container left."""

    ENTRYPOINT = "exec docker-entrypoint.sh postgres'"
    # The first lines of two phases of the start: the wait until PostgreSQL listens, and the
    # tries of the addresses.
    LISTENING = "# The image starts PostgreSQL twice"
    ANSWERING = "# Some tools forward a published port"

    def short_limit_from(self, phase: str, *edits: tuple[str, str]) -> Path:
        """A copy of the script whose time limit is 3 seconds from the start of `phase`, and the
        script's own 60 seconds for what comes before it.

        So a slow machine cannot run out of time before the phase that the test is about, and
        the test does not depend on how fast Docker starts a container or PostgreSQL starts.
        """
        return self.copy_of_the_script(
            ("START_SECONDS=60\n", "START_SECONDS=3\n"),
            ("deadline=$((SECONDS + START_SECONDS))\n", "deadline=$((SECONDS + 60))\n"),
            (phase, "deadline=$((SECONDS + START_SECONDS))\n" + phase),
            *edits,
        )

    def assert_fails(self, result: Result, run: Run, sentence: str, in_the_log: str | None, marker: Path) -> None:
        self.assertEqual(result.code, 125, result)
        self.assertIn(f"\n{sentence}\n", result.stderr, result)
        if in_the_log is not None:
            self.assertIn(in_the_log, result.stderr.partition(sentence)[2], result)
        self.assert_removed(run.container())
        self.assertFalse(marker.exists(), "the command ran without a server")

    def run_to_the_end(self, script: Path = SCRIPT, env: dict[str, str] | None = None) -> tuple[Result, Run, Path]:
        self.need_docker()
        marker = self.folder() / "the command ran"
        run = self.start("touch", str(marker), script=script, env=env)
        return run.finish(), run, marker

    def test_a_server_that_stops_while_it_starts(self) -> None:
        script = self.copy_of_the_script((self.ENTRYPOINT, "exec docker-entrypoint.sh postgres -c no_such_setting=on'"))
        result, run, marker = self.run_to_the_end(script)
        self.assert_fails(result, run, STOPPED, 'unrecognized configuration parameter "no_such_setting"', marker)

    def test_a_server_that_does_not_answer_within_the_time_limit(self) -> None:
        # The line is written once the password is there, before the phase starts.
        script = self.short_limit_from(self.LISTENING, (self.ENTRYPOINT, "echo a line for the log; exec sleep 600'"))
        result, run, marker = self.run_to_the_end(script)
        self.assert_fails(result, run, TOO_SLOW, "a line for the log", marker)

    def test_a_docker_that_stops_answering_cannot_stretch_the_time_limit(self) -> None:
        # The docker command hangs for 600 seconds. The run must end long before that, counted
        # from the first call that hangs.
        script = self.short_limit_from(self.LISTENING)
        hung = self.folder() / "the first call hung"
        env = self.docker_that_gets_one_thing_wrong(f'  "exec "*listen_addresses*) touch "{hung}"; exec sleep 600 ;;')
        result, run, marker = self.run_to_the_end(script, env)
        self.assertLess(time.time() - hung.stat().st_mtime, 60, "a docker command that hangs held up the script")
        self.assert_fails(result, run, TOO_SLOW, None, marker)

    def test_a_docker_that_does_not_tell_the_port_or_the_address(self) -> None:
        cases = {
            NO_PORT: '  "port "*) echo "fake docker: no port" >&2; exit 1 ;;',
            NO_ADDRESS: '  *NetworkSettings.Networks*) echo "fake docker: no address" >&2; exit 1 ;;',
        }
        for sentence, case in cases.items():
            with self.subTest(sentence):
                result, run, marker = self.run_to_the_end(env=self.docker_that_gets_one_thing_wrong(case))
                self.assert_fails(result, run, sentence, None, marker)

    def test_a_server_that_does_not_answer_from_here_is_named_with_every_address(self) -> None:
        script = self.short_limit_from(self.ANSWERING)
        env = self.docker_that_gets_one_thing_wrong(
            '  "port "*) echo "127.0.0.1:1" ;;\n  *NetworkSettings.Networks*) echo "192.0.2.1 192.0.2.2 " ;;'
        )
        result, run, marker = self.run_to_the_end(script, env)
        sentence = (
            "PostgreSQL runs, but it does not answer here, neither at 127.0.0.1:1 nor at port 5432 of 192.0.2.1, "
            "192.0.2.2. Inside a container, start that container on Docker's default network (without --network), "
            "then run the command again."
        )
        self.assert_fails(result, run, sentence, None, marker)


class TheGate(ScriptCase):
    """The gate uses the script as the plan says."""

    def test_the_gate_checks_docker_before_anything_else(self) -> None:
        commands = [line for line in GATE.splitlines() if line and not line.startswith(("#", " ", "\t"))]
        check = "scripts/with-test-database.sh --gate --check"
        self.assertIn(check, commands, "scripts/lint.sh must check Docker with the script")
        before = commands[: commands.index(check)]
        self.assertEqual(
            [line for line in before if not line.startswith(("set ", "unset ", "cd ", "CARGO_DENY_VERSION=", "step"))],
            [],
            "the gate runs these before it checks Docker",
        )
        self.assertEqual([line for line in before if line.startswith("step ")], ['step "Docker is running"'])

    def test_the_gate_runs_the_tests_only_through_the_script_and_this_self_test_first(self) -> None:
        runs = [line for line in GATE.splitlines() if "cargo test" in line and not line.lstrip().startswith("#")]
        self.assertEqual(runs, ["scripts/with-test-database.sh --gate cargo test --locked --workspace --all-features"])
        self_test = GATE.find("\npython3 -I scripts/tests/test_with_test_database.py --gate\n")
        self.assertNotEqual(self_test, -1, "scripts/lint.sh must run this self-test with --gate")
        self.assertLess(self_test, GATE.find(runs[0]))


# Part 4: run the tests at the same time.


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
    """Runs its tests at the same time, and reports them one after the other as unittest does.

    Almost all the time of a test goes to waiting for Docker, so threads are enough. Each test
    has its own server, so the tests do not disturb each other.
    """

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
    # The script checks Docker and fetches the image once, before any test. When that fails,
    # its one sentence is all the person needs to read, so no test runs.
    in_the_gate = "--gate" in sys.argv[1:]
    if in_the_gate:
        sys.argv.remove("--gate")
    check = subprocess.run([str(SCRIPT), *(["--gate"] if in_the_gate else []), "--check"], stdout=subprocess.DEVNULL, check=False)
    if check.returncode != 0:
        sys.exit(check.returncode)
    unittest.main()
