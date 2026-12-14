#!/usr/bin/env python3
"""Compare a single PTY workflow across shells in fresh disposable homes."""

# SPDX-License-Identifier: GPL-3.0-or-later
import argparse
import contextlib
import fcntl
import json
import os
from pathlib import Path
import pty
import random
import re
import select
import signal
import struct
import tempfile
import termios
import time

PROMPT = "benchP> "
COMMAND = rb"/usr/bin/printf 'OK:%s\n' bx9"
ANSI = re.compile(
    rb"\x1b(?:\[[0-?]*[ -/]*[@-~]|\][^\x07]*?(?:\x07|\x1b\\)|[()][A-Z0-9])"
)


def launch(name, args, home):
    env = dict(
        HOME=str(home),
        PATH="/usr/bin:/bin",
        LC_ALL="C.UTF-8",
        INPUTRC="/dev/null",
        PS1=PROMPT,
        TERM="xterm-256color",
    )
    if name in ("bash", "baash"):
        cmd = [getattr(args, name), "--noprofile", "--norc", "-i"]
    elif name == "ble":
        rc = home / "ble.rc"
        env["BLE_FILE"] = str(args.ble)
        rc.write_text('source "$BLE_FILE" --norc --attach=attach || exit 1\n')
        cmd = [args.bash, "--noprofile", "--rcfile", rc, "-i"]
    elif name == "zsh":
        if args.zsh_modules:
            env["MODULES"] = str(args.zsh_modules)
            (home / ".zshenv").write_text('module_path=("$MODULES" $module_path)\n')
        cmd = [args.zsh, "-d", "-i"]
    elif name == "fish":
        if args.fish_library:
            env["LD_LIBRARY_PATH"] = str(args.fish_library)
        cmd = [
            args.fish,
            "--no-config",
            "-i",
            "-C",
            f"function fish_prompt; printf '{PROMPT}'; end",
        ]
    elif name == "nu":
        cmd = [
            args.nu,
            "-n",
            "-i",
            "-e",
            f"$env.PROMPT_COMMAND = {{|| '{PROMPT}' }}; $env.PROMPT_INDICATOR = ''; $env.PROMPT_COMMAND_RIGHT = {{|| '' }}",
        ]
    return cmd, env


def receive(fd, marker):
    end = time.monotonic() + 5
    output = b""
    while time.monotonic() < end:
        if not select.select([fd], [], [], 0.1)[0]:
            continue
        try:
            chunk = os.read(fd, 65536)
        except OSError:
            break
        if not chunk:
            break
        output += chunk
        for query, answer in [(b"\x1b[6n", b"\x1b[1;1R"), (b"\x1b[0c", b"\x1b[?1;2c")]:
            if query in chunk:
                os.write(fd, answer)
        if marker in ANSI.sub(b"", output):
            return time.perf_counter_ns()
    raise RuntimeError((marker, output[-450:]))


def sample(name, args):
    with tempfile.TemporaryDirectory() as tmp:
        cmd, env = launch(name, args, Path(tmp))
        start = time.perf_counter_ns()
        pid, fd = pty.fork()
        if pid == 0:
            try:
                os.chdir(tmp)
                fcntl.ioctl(0, termios.TIOCSWINSZ, struct.pack("HHHH", 24, 100, 0, 0))
                os.execve(cmd[0], cmd, env)
            finally:
                os._exit(127)
        try:
            prompt = receive(fd, PROMPT.encode()) - start
            os.write(fd, COMMAND)
            receive(fd, b"bx9")
            os.write(fd, b"\x1b[D")
            time.sleep(0.025)
            start = time.perf_counter_ns()
            os.write(fd, b"Q")
            insert = receive(fd, b"Q") - start
            os.write(fd, b"\r")
            receive(fd, b"OK:bxQ9")
            return [prompt, insert]
        finally:
            os.close(fd)
            with contextlib.suppress(ProcessLookupError):
                os.kill(pid, signal.SIGKILL)
            os.waitpid(pid, 0)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    cases = ["bash", "baash", "ble", "zsh", "fish", "nu"]
    for name in cases + ["zsh-modules", "fish-library"]:
        parser.add_argument(
            "--" + name,
            type=lambda s: Path(s).resolve(strict=True),
            required=name in cases,
        )
    parser.add_argument("--runs", type=int, default=20)
    args = parser.parse_args()
    if args.runs < 1:
        parser.error("runs must be positive")
    data = {name: [] for name in cases}
    rng = random.Random(42)
    for i in range(args.runs + 2):
        rng.shuffle(cases)
        for name in cases:
            try:
                row = sample(name, args)
            except Exception as err:
                raise RuntimeError(name) from err
            if i >= 2:
                data[name].append(row)
    print(
        json.dumps({"columns": ["prompt_ns", "insert_ns"], "samples": data}, indent=2)
    )


if __name__ == "__main__":
    main()
