#!/usr/bin/env python3
"""Measure a cold process, a worst-position match, and idle resident memory."""
# SPDX-License-Identifier: GPL-3.0-or-later
import ctypes
import mmap
import json
import pty
import resource
import select
import os
from pathlib import Path
import sqlite3
import statistics
import subprocess
import sys
import tempfile
import time

binary = str(Path(sys.argv[1]).resolve())
with tempfile.TemporaryDirectory() as home:
    data = Path(home, '.local/share/baash')
    data.mkdir(mode=0o700, parents=True)
    env = dict(HOME=home, PATH='/usr/bin:/bin', LC_ALL='en_US.UTF-8' if sys.platform == 'darwin' else 'C.UTF-8')
    subprocess.run([binary, '--init'], env=env, check=True, stdout=subprocess.DEVNULL)
    path = data / 'history.sqlite3'
    path.touch(mode=0o600)
    with sqlite3.connect(path) as db:
        db.execute("""CREATE TABLE commands(id INTEGER PRIMARY KEY, command TEXT,
            cwd TEXT, branch TEXT, status INTEGER, elapsed_ms INTEGER, started INTEGER,
            session TEXT, pipeline TEXT)""")
        db.executemany("INSERT INTO commands VALUES (NULL,?,'/tmp','main',0,4,1234,'bench','0')",
            ((f'echo sample-{i:06}',) for i in range(100000)))
    db.close()
    env.update(TERM="xterm-256color", PS1="ready> ", INPUTRC="/dev/null")
    pid, fd = pty.fork()
    if pid == 0:
        os.execve(binary, [binary, "--norc", "--noprofile", "-i"], env)
    try:
        output = b""
        while b"ready> " not in output:
            if not select.select([fd], [], [], 4)[0]:
                raise TimeoutError(output)
            output += os.read(fd, 65536)
        resident_kib = int(subprocess.check_output(
            ["ps", "-o", "rss=", "-p", str(pid)]))
    finally:
        os.close(fd)
        os.waitpid(pid, 0)
    # Evict only the disposable database. Confirm Linux page residency
    # without reading the data and keep the warm distribution separate.
    cold = []
    libc = ctypes.CDLL(None, use_errno=True)
    pages = None
    with path.open("rb") as f:
        if sys.platform == "linux":
            os.fsync(f.fileno())
        for _ in range(20 if sys.platform == "linux" else 0):
            os.posix_fadvise(f.fileno(), 0, 0, os.POSIX_FADV_DONTNEED)
            with mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_COPY) as mapping:
                pages = (len(mapping)+mmap.PAGESIZE-1)//mmap.PAGESIZE
                flags = (ctypes.c_ubyte * pages)()
                addr = ctypes.c_void_p(ctypes.addressof(ctypes.c_char.from_buffer(mapping)))
                if libc.mincore(addr, ctypes.c_size_t(len(mapping)), flags) != 0:
                    raise OSError(ctypes.get_errno(), "mincore")
                resident = sum(n & 1 for n in flags)
            start = time.perf_counter_ns()
            out = subprocess.check_output([binary,'--search','sample-000000'], env=env)
            elapsed = (time.perf_counter_ns()-start)/1e6
            assert out.count(b'sample-000000') == 1
            if resident == 0:
                cold.append(elapsed)
    samples = []
    for _ in range(32):
        start = time.perf_counter_ns()
        out = subprocess.check_output([binary,'--search','sample-000000'], env=env)
        samples.append((time.perf_counter_ns()-start)/1e6)
        assert out.count(b'sample-000000') == 1
    # Keep launch, output volume and filtering constant. The newest prefix
    # fills the 100-result limit immediately. The oldest scans 99k rows first.
    # Measure CPU separately from elapsed time to expose scheduling delays.
    def compare(prefix):
        before = resource.getrusage(resource.RUSAGE_CHILDREN)
        start = time.perf_counter_ns()
        out = subprocess.check_output([binary, '--search', prefix], env=env)
        wall = (time.perf_counter_ns() - start) / 1e6
        after = resource.getrusage(resource.RUSAGE_CHILDREN)
        assert len(out.splitlines()) == 100 and out.count(prefix.encode()) == 100
        cpu = after.ru_utime + after.ru_stime - before.ru_utime - before.ru_stime
        return [round(wall, 4), round(cpu * 1000, 4),
                after.ru_nivcsw - before.ru_nivcsw]

    pairs = {'sample-099': [], 'sample-000': []}
    for i in range(30):
        for key in list(pairs)[::1 if i % 2 else -1]:
            pairs[key].append(compare(key))
    print(json.dumps(dict(count=100000, runs=30, resident_kib=resident_kib,
                          median_ms=statistics.median(samples[2:]),
                          p95_ms=sorted(samples[2:])[28], warm_ms=samples[2:],
                          cold_pages=pages, cold_ms=cold,
                          cold_median_ms=statistics.median(cold) if cold else None,
                          pair_columns=['wall_ms', 'child_cpu_ms', 'involuntary_switches'],
                          paired_prefixes=pairs)))
