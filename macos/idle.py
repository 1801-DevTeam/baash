#!/usr/bin/env python3
"""Sample ten simultaneous idle PTYs per build with BSD ps."""
# SPDX-License-Identifier: GPL-3.0-or-later
import contextlib
import json
import os
from pathlib import Path
import pty
import signal
import statistics
import subprocess
import sys
import tempfile
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'interactive'))
from bench import receive


def sample(pids):
    output = subprocess.check_output(['ps', '-p', ','.join(map(str, pids)),
                                      '-o', 'rss=,time='], text=True)
    rss, cpu = [], []
    for line in output.splitlines():
        size, stamp = line.split()
        rss.append(int(size))
        total = 0
        for field in stamp.split(':'):
            total = total * 60 + float(field)
        cpu.append(total)
    assert len(pids) == len(cpu)
    return statistics.median(rss), sum(cpu)


with tempfile.TemporaryDirectory() as home:
    children = {}
    groups = {}
    try:
        for path in sys.argv[1:]:
            binary = str(Path(path).resolve())
            name = Path(path).name
            groups[name] = []
            for _ in range(10):
                pid, fd = pty.fork()
                if pid == 0:
                    try:
                        os.chdir(home)
                        os.execve(binary, [binary, '--norc', '--noprofile', '-i'],
                                  dict(TERM='xterm-256color', PS1='ready> ', HOME=home,
                                       INPUTRC='/dev/null', PATH='/usr/bin:/bin',
                                       LC_ALL='en_US.UTF-8' if sys.platform=='darwin' else 'C.UTF-8'))
                    finally:
                        os._exit(127)
                children[pid] = fd
                groups[name].append(pid)
                receive(fd, b'ready> ')
        time.sleep(1)
        initial = {k: sample(v) for k, v in groups.items()}
        time.sleep(60)
        result = {}
        for k, v in groups.items():
            size, cpu = sample(v)
            result[k] = dict(sessions=len(v), seconds=60, median_rss_kib=size,
                             total_cpu_delta_s=round(cpu-initial[k][1], 3))
        print(json.dumps(result, indent=2))
    finally:
        for pid, fd in children.items():
            os.close(fd)
            with contextlib.suppress(ProcessLookupError):
                os.kill(pid, signal.SIGKILL)
            os.waitpid(pid, 0)
