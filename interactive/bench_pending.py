#!/usr/bin/env python3
"""Measure a real keystroke during a stalled project scan on Linux."""
# SPDX-License-Identifier: GPL-3.0-or-later
import json
import os
import signal
import subprocess
import time
from bench import receive, summary
from test import session
from test_workers import Workers, blocked

fixture = Workers()
try:
    fixture.setUp()
    subprocess.run(["git","init","-q"], cwd=fixture.root, check=True)
    subprocess.run(["git","add","artisan"], cwd=fixture.root, check=True)
    index=fixture.root / ".git/index"
    with session(width=140) as term:
        term.submit(b"cd " + os.fsencode(fixture.root))
        term.send(b"echo draft")
        ns = []
        for i in range(100):
            with blocked(index):
                os.write(term.fd, b"\x18p")
                if not signal.sigtimedwait({signal.SIGIO}, .2):
                    raise AssertionError("worker did not request the index")
                key = b"Z" if i % 2 == 0 else b"Q"
                start = time.perf_counter_ns()
                os.write(term.fd, key)
                ns.append(receive(term.fd, key) - start)
        output = term.submit()
        if b"draft"+b"ZQ"*50+b"\r\n" not in output:
            raise AssertionError("draft was changed or lost", output)
        print(json.dumps({"pending": summary(ns), "samples_ns": ns}))
finally:
    fixture.doCleanups()
