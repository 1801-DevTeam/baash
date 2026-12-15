#!/usr/bin/env python3
"""Treat idle CPU separately from prompt and repaint latency. Linux PTY."""
# SPDX-License-Identifier: GPL-3.0-or-later
import contextlib
import json
import os
from pathlib import Path
import pty
import signal
import sys
import tempfile
import termios
import time
from bench import receive, summary


def usage(pid):
    cpu = sum(map(int, Path(f"/proc/{pid}/stat").read_text().split()[13:15]))
    rss = int(Path(f"/proc/{pid}/status").read_text().split("VmRSS:")[1].split()[0])
    children = Path(f"/proc/{pid}/task/{pid}/children").read_text().split()
    return cpu, rss, children


@contextlib.contextmanager
def launch(binary, home):
    start = time.perf_counter_ns()
    pid, fd = pty.fork()
    if pid == 0:
        os.chdir(home)
        termios.tcsetwinsize(0, (30, 100))
        os.execve(binary, [binary, "--noprofile", "--rcfile", str(home / "rc"), "-i"],
                  dict(PATH="/usr/bin:/bin", HOME=str(home), TERM="xterm-256color",
                       LC_ALL="C.UTF-8", INPUTRC="/dev/null", HISTFILE=str(home / "history")))
    try:
        yield pid, fd, receive(fd, b"ready> ") - start
    finally:
        os.close(fd)
        with contextlib.suppress(ProcessLookupError):
            os.kill(pid, signal.SIGKILL)
        os.waitpid(pid, 0)


def elapsed(fd, keys, marker):
    start = time.perf_counter_ns()
    os.write(fd, keys)
    return receive(fd, marker) - start


with tempfile.TemporaryDirectory() as tmp, contextlib.ExitStack() as stack:
    root = Path(tmp)
    (root / "rc").write_text("""
source /usr/share/bash-completion/bash_completion
eval "$(zoxide init bash)"
complete -W 'alpha beta gamma delta' echo
PS1='ready> '
""")
    (root / "history").write_text("".join(f"echo previous-{i}\n" for i in range(2000)))
    (root / ".git").mkdir()
    (root / ".git/HEAD").write_text("ref: refs/heads/bench\n")
    (root / "artisan").touch()
    (root / "tests").mkdir()
    for i in range(10000):
        (root / "tests" / f"Sample{i}Test.php").touch()
    groups = {}
    for binary in sys.argv[1:]:
        sessions = [stack.enter_context(launch(str(Path(binary).resolve()), root)) for _ in range(10)]
        groups[binary] = sessions
        pid, fd, _ = sessions[0]
        print(binary, "first_us", sessions[0][2]/1000, "configured", summary([s[2] for s in sessions[1:]]))
        elapsed(fd, b"echo draft", b"draft")
        print("repaint", summary([elapsed(fd, b"\x0c", b"draft") for _ in range(50)]))
        if binary == sys.argv[1]:
            elapsed(fd, b"\x15echo ", b"echo")
            samples = []
            for _ in range(51):
                samples.append(elapsed(fd, b"\t\t", b"delta"))
                elapsed(fd, b"\x07", b"\033[J")
            print("completion first_us", samples[0]/1000, "warm", summary(samples[1:]))
            cold = elapsed(fd, b"\x18p", b"Project")
            elapsed(fd, b"\x07", b"\033[J")
            print("10k repo first_us", cold/1000)
    time.sleep(1)
    before = {pid:usage(pid) for sessions in groups.values() for pid, _, _ in sessions}
    time.sleep(60)
    for binary, sessions in groups.items():
        for pid, _, _ in sessions:
            cpu, rss, workers = usage(pid)
            print(json.dumps(dict(binary=binary, rss_kib=rss, cpu_ticks=cpu-before[pid][0],
                                  children=len(workers))))
