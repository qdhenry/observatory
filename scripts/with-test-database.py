#!/usr/bin/env -S python3 -I
r"""The parts of scripts/with-test-database.sh that bash 3.2 cannot do well. Only that script calls it.

    with-test-database.py run COMMAND [ARGUMENT...]   become the command, with Ctrl-C working
    with-test-database.py alone COMMAND [ARGUMENT...] become the command, in a process group of its own
    with-test-database.py limit SECONDS COMMAND...     run a command, and cut it off after SECONDS
    with-test-database.py answers HOST PORT SECONDS    whether PostgreSQL answers there
    with-test-database.py stop PID SIGNAL SECONDS      end a process and everything it started
    with-test-database.py die SIGNAL                   end by the signal, in place of the shell
    with-test-database.py leftovers LABEL SECONDS      remove stopped containers older than SECONDS

The Docker commands run in process groups of their own, so that the keys a person presses
for the command (Ctrl-C, Ctrl-\) do not reach them: on Ctrl-\ a docker command prints the
stacks of all its threads, a hundred lines that help nobody here.

It needs Python 3.8 or newer and nothing outside the standard library. Run it with `python3 -I`.
"""

from __future__ import annotations

import datetime
import os
import re
import signal
import socket
import subprocess
import sys
import time

SCRIPT = "scripts/with-test-database.sh"


def run(command: list[str]) -> int:
    """Become the command.

    The shell script starts the command in the background, so that it can act on a signal at
    once. But bash starts a background command with Ctrl-C (SIGINT) and SIGQUIT ignored, and
    bash 3.2 cannot undo that. This sets them back, and SIGPIPE and SIGXFSZ too, which Python
    itself ignores, and then becomes the command, so the command has the process of its own.
    """
    for name in ("SIGINT", "SIGQUIT", "SIGPIPE", "SIGXFSZ"):
        signal.signal(getattr(signal, name), signal.SIG_DFL)
    try:
        os.execvp(command[0], command)
    except OSError as error:
        sys.stderr.write(f"{SCRIPT} cannot run {command[0]}: {error.strerror}.\n")
        return 127 if isinstance(error, FileNotFoundError) else 126


def alone(command: list[str]) -> int:
    """Become the command, in a process group of its own."""
    os.setpgid(0, 0)
    try:
        os.execvp(command[0], command)
    except OSError as error:
        sys.stderr.write(f"{SCRIPT} cannot run {command[0]}: {error.strerror}.\n")
        return 127


def limit(seconds: float, command: list[str]) -> int:
    """Run the command, with its input and output, and kill it after the time limit.

    The exit status is the command's own, or 124 when the limit cut it off, as `timeout` does.
    A signal ends this program as it would end the shell's own command, without a Python trace.
    """
    for name in ("SIGINT", "SIGQUIT", "SIGPIPE"):
        signal.signal(getattr(signal, name), signal.SIG_DFL)
    try:
        # preexec_fn is safe here, because this program runs no threads.
        process = subprocess.Popen(command, preexec_fn=os.setpgrp)
    except OSError as error:
        sys.stderr.write(f"{SCRIPT} cannot run {command[0]}: {error.strerror}.\n")
        return 127
    try:
        return process.wait(timeout=max(seconds, 1))
    except subprocess.TimeoutExpired:
        try:
            os.killpg(process.pid, signal.SIGKILL)
        except OSError:
            pass
        process.wait()
        return 124


def answers(host: str, port: int, seconds: float) -> int:
    """0 when PostgreSQL answers at the host and port, seen from here, and 1 when it does not.

    It sends the request that opens TLS, and only PostgreSQL answers that with the one byte N
    or S. So a port that some proxy accepts, with nothing behind it, does not count.
    """
    try:
        with socket.create_connection((host, port), timeout=max(seconds, 0.5)) as connection:
            connection.sendall(bytes([0, 0, 0, 8, 4, 210, 22, 47]))
            return 0 if connection.recv(1) in (b"N", b"S") else 1
    except OSError:
        return 1


def processes() -> dict[int, tuple[int, bool]]:
    """Every process of this machine: its parent, and whether it has ended (a zombie)."""
    found: dict[int, tuple[int, bool]] = {}
    if os.path.isdir("/proc/self"):
        for name in os.listdir("/proc"):
            if not name.isdigit():
                continue
            try:
                with open(f"/proc/{name}/stat", encoding="utf-8", errors="replace") as stat:
                    # The name of the program is in brackets and may hold spaces, so read after it.
                    fields = stat.read().rpartition(")")[2].split()
            except OSError:
                continue
            found[int(name)] = (int(fields[1]), fields[0] == "Z")
        return found
    listed = subprocess.run(["ps", "-A", "-o", "pid=", "-o", "ppid=", "-o", "stat="], capture_output=True, text=True, check=False)
    for line in listed.stdout.splitlines():
        parts = line.split()
        if len(parts) >= 3 and parts[0].isdigit() and parts[1].isdigit():
            found[int(parts[0])] = (int(parts[1]), parts[2].startswith("Z"))
    return found


def stop(root: int, number: int, seconds: float) -> int:
    """Send the signal to the process and to every process below it, then wait for them.

    A process that is still there after the time limit gets SIGKILL. The tree is read again
    while it waits, so a process that one of them starts in the meantime is not missed, and
    one whose parent has ended is still known by its number.
    """
    known: set[int] = set()
    signalled: set[int] = set()

    def look() -> set[int]:
        """Add the processes below known ones, and return those that still run."""
        table = processes()
        known.add(root)
        grew = True
        while grew:
            grew = False
            for pid, (parent, _) in table.items():
                if parent in known and pid not in known:
                    known.add(pid)
                    grew = True
        return {pid for pid in known if pid in table and not table[pid][1]}

    def send(pids: set[int], which: int) -> None:
        for pid in pids:
            try:
                os.kill(pid, which)
            except OSError:
                pass

    deadline = time.monotonic() + seconds
    while True:
        alive = look()
        send(alive - signalled, number)
        signalled |= alive
        if not alive:
            return 0
        if time.monotonic() >= deadline:
            break
        time.sleep(0.05)
    sys.stderr.write(
        f"The command did not end within {seconds:g} seconds of the signal, so {SCRIPT} killed it "
        "and what it started.\n"
    )
    end = time.monotonic() + 5
    while alive and time.monotonic() < end:
        send(alive, signal.SIGKILL)
        time.sleep(0.05)
        alive = look()
    return 0


def die(number: int) -> int:
    """End this process by the signal.

    The shell script becomes this program with `exec`, so the process is still the script's,
    and whoever started the script sees it end by the signal. A shell cannot do that itself
    for every signal: bash 5 lives on after it sends itself SIGQUIT, and bash 3.2 may first
    run the next line. The signal may be blocked while the shell handled it, so unblock it.
    """
    signal.signal(number, signal.SIG_DFL)
    signal.pthread_sigmask(signal.SIG_UNBLOCK, [number])
    os.kill(os.getpid(), number)
    time.sleep(1)  # the signal ends the program before this ends
    return 128 + number


# A moment as Docker writes it, to the nanosecond, in UTC or with an offset:
# 2026-11-29T16:13:40.335858592Z, or 2026-11-29T17:13:40.335858592+01:00.
INSTANT = re.compile(r"(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d)(?:\.(\d+))?(?:Z|([+-])(\d\d):(\d\d))")


def instant(text: str) -> float | None:
    """The moment in `text`, in seconds since 1970 with its fraction, or None for another form.

    The fraction counts: a container whose time is rounded down to the second looks up to a
    second older than it is.
    """
    found = INSTANT.fullmatch(text.strip())
    if not found:
        return None
    whole, fraction, sign, hours, minutes = found.groups()
    offset = datetime.timedelta(hours=int(hours or 0), minutes=int(minutes or 0)) * (-1 if sign == "-" else 1)
    moment = datetime.datetime.strptime(whole, "%Y-%m-%dT%H:%M:%S").replace(tzinfo=datetime.timezone(offset))
    return moment.timestamp() + (float("0." + fraction) if fraction else 0.0)


def leftovers(label: str, seconds: float) -> int:
    """Remove the containers with the label that do not run and are older than SECONDS.

    A run that died without a chance to clean up leaves such a container. A younger one may
    belong to a run at the same time that still starts it, or still reads its log. `docker
    container prune` would do the same, but Docker runs one prune at a time, so two runs that
    start together would collide, and a prune leaves the containers' volumes behind. This
    removes each one with its volumes, and without --force, so that Docker refuses one that
    started to run in the meantime. One that another run removed first is no failure.

    Docker writes a container's time of creation by its own clock, so the age is measured on
    that clock too (`docker info`), and not on this machine's. On a Mac, Docker runs in a
    virtual machine, whose clock can be behind or ahead of the Mac's.
    """
    signal.signal(signal.SIGINT, signal.SIG_DFL)
    listed = subprocess.run(["docker", "ps", "--all", "--quiet", "--no-trunc", "--filter", f"label={label}"], capture_output=True, text=True, check=False)
    if listed.returncode != 0:
        reason = (listed.stderr.strip().splitlines() or ["no reason given"])[0]
        sys.stderr.write(f"Docker could not list the test databases that earlier runs left behind: {reason}\n")
        return 0
    if not listed.stdout.split():
        return 0
    # One that went since the listing makes this fail for it alone, and the others are still printed.
    details = subprocess.run(
        ["docker", "container", "inspect", "--format", "{{.Id}} {{.State.Status}} {{.Created}}", *listed.stdout.split()],
        capture_output=True, text=True, check=False,
    )
    stopped = []
    for line in details.stdout.splitlines():
        parts = line.split()
        if len(parts) != 3 or parts[1] in ("running", "restarting", "paused", "removing"):
            continue
        # A time of another form leaves the container where it is.
        created = instant(parts[2])
        if created is not None:
            stopped.append((parts[0], created))
    if not stopped:
        return 0
    clock = subprocess.run(["docker", "info", "--format", "{{.SystemTime}}"], capture_output=True, text=True, check=False)
    now = instant(clock.stdout) if clock.returncode == 0 else None
    if now is None:
        reason = (clock.stderr.strip().splitlines() or [f"it answered {clock.stdout.strip()!r}"])[0]
        sys.stderr.write(f"Docker could not tell the time of its clock, so the test databases that earlier runs left behind stay: {reason}\n")
        return 0
    removed = 0
    for container, created in stopped:
        if now - created < seconds:
            continue
        done = subprocess.run(["docker", "container", "rm", "--volumes", container], capture_output=True, check=False)
        removed += done.returncode == 0
    if removed == 1:
        sys.stderr.write("Removed 1 stopped test database that an earlier run left behind.\n")
    elif removed > 1:
        sys.stderr.write(f"Removed {removed} stopped test databases that earlier runs left behind.\n")
    return 0


def main(arguments: list[str]) -> int:
    if len(arguments) >= 2 and arguments[0] == "run":
        return run(arguments[1:])
    if len(arguments) >= 2 and arguments[0] == "alone":
        return alone(arguments[1:])
    if len(arguments) >= 3 and arguments[0] == "limit":
        return limit(float(arguments[1]), arguments[2:])
    if len(arguments) == 4 and arguments[0] == "answers":
        return answers(arguments[1], int(arguments[2]), float(arguments[3]))
    if len(arguments) == 4 and arguments[0] == "stop":
        return stop(int(arguments[1]), getattr(signal, "SIG" + arguments[2]), float(arguments[3]))
    if len(arguments) == 2 and arguments[0] == "die":
        return die(getattr(signal, "SIG" + arguments[1]))
    if len(arguments) == 3 and arguments[0] == "leftovers":
        return leftovers(arguments[1], float(arguments[2]))
    sys.stderr.write(f"{sys.argv[0]} is a part of {SCRIPT}, and only that script calls it.\n")
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
