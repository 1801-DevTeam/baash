#!/usr/bin/env python3
"""Measure warm PTY startup and visible key echo, using disposable homes."""
# SPDX-License-Identifier: GPL-3.0-or-later
import argparse
import contextlib
import fcntl
import json
import math
import os
from pathlib import Path
import pty
import random
import select
import signal
import statistics
import struct
import sys
import tempfile
import termios
import time

PROMPT = b'benchQ> '
KEYS = b'qzxjkvwy' * 3


def receive(fd, marker):
    deadline = time.monotonic() + 3
    data = b''
    while marker not in data:
        if time.monotonic() > deadline:
            raise TimeoutError((marker, data[-200:]))
        if not select.select([fd], [], [], 0.1)[0]:
            continue
        chunk = os.read(fd, 65536)
        if not chunk:
            raise EOFError(data[-200:])
        # Answer Fish terminal queries as a basic VT100-compatible PTY.
        if b'\x1b[6n' in chunk:
            os.write(fd, b'\x1b[1;1R')
        if b'\x1b[0c' in chunk:
            os.write(fd, b'\x1b[?1;2c')
        data += chunk
    return time.perf_counter_ns()


def sample(binary, fish, history, library):
    with tempfile.TemporaryDirectory() as home:
        hist = Path(home, 'history')
        hist.write_text(history)
        env = dict(HOME=home, HISTFILE=str(hist), HISTSIZE='3000',
                   INPUTRC='/dev/null', PATH='/usr/bin:/bin', LC_ALL='en_US.UTF-8' if sys.platform == 'darwin' else 'C.UTF-8',
                   PS1=PROMPT.decode(), TERM='xterm-256color')
        args = [binary, '--noprofile', '--norc', '-i']
        if fish:
            if library:
                env['LD_LIBRARY_PATH'] = library
            args = [binary, '--no-config', '-i', '-C',
                    "function fish_prompt; printf 'benchQ> '; end"]
        start = time.perf_counter_ns()
        pid, fd = pty.fork()
        if pid == 0:
            try:
                os.chdir(home)
                fcntl.ioctl(0, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 100, 0, 0))
                os.execve(binary, args, env)
            finally:
                os._exit(127)
        try:
            startup = receive(fd, PROMPT) - start
            os.write(fd, b'echo ')
            receive(fd, b'echo')
            timings = []
            for key in KEYS:
                # Allow asynchronous repaints to settle between samples.
                time.sleep(0.002)
                while select.select([fd], [], [], 0)[0]:
                    if not os.read(fd, 65536):
                        raise EOFError('shell closed during measurement')
                char = bytes([key])
                start = time.perf_counter_ns()
                os.write(fd, char)
                timings.append(receive(fd, char) - start)
            return startup, timings
        finally:
            os.close(fd)
            with contextlib.suppress(ProcessLookupError):
                os.kill(pid, signal.SIGKILL)
            os.waitpid(pid, 0)


def summary(ns):
    return {'samples': len(ns), 'median_us': round(statistics.median(ns)/1000, 2),
            'p99_us': round(sorted(ns)[math.ceil(len(ns)*.99)-1]/1000, 2),
            'p95_us': round(sorted(ns)[math.ceil(len(ns)*.95)-1]/1000, 2)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--baash', type=Path, required=True)
    parser.add_argument('--bash', type=Path, required=True)
    parser.add_argument('--fish', type=Path)
    parser.add_argument('--fish-library')
    parser.add_argument('--runs', type=int, default=30)
    args = parser.parse_args()
    if args.runs < 1:
        parser.error('runs must be positive')
    history = ''.join(f'echo previous-{i}\n' for i in range(2000))
    cases = [('bash', args.bash, ''), ('baash', args.baash, ''),
             ('baash-2k-miss', args.baash, history)]
    if args.fish:
        cases.append(('fish', args.fish, ''))
    results = {label: ([], []) for label, _, _ in cases}
    rng = random.Random(42)
    for iteration in range(args.runs + 2):
        rng.shuffle(cases)
        for label, binary, hist in cases:
            startup, keys = sample(str(binary.resolve(strict=True)), label == 'fish',
                                   hist, args.fish_library)
            if iteration >= 2:
                results[label][0].append(startup)
                results[label][1].extend(keys)
    print(json.dumps({name: {'prompt': summary(startup), 'key_echo': summary(keys)}
                      for name, (startup, keys) in results.items()}, indent=2))


if __name__ == '__main__':
    main()
