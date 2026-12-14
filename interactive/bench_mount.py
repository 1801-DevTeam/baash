#!/usr/bin/env python3
"""Run with BAASH_BINARY SCRATCH_DIRECTORY on a slow writable volume."""
# SPDX-License-Identifier: GPL-3.0-or-later
import json
import os
from pathlib import Path
import select
import shlex
import sys
import tempfile
import termios
import time
from test import session
from bench import receive, summary

with tempfile.TemporaryDirectory(dir=sys.argv[1]) as folder:
    root = Path(folder).resolve()
    (root / "artisan").touch()
    (root / "tests").mkdir()
    for i in range(1024):
        (root / "tests" / f"Sample{i}Test.php").touch()
    with session(width=100) as t:
        t.submit(b"cd -- " + os.fsencode(shlex.quote(str(root))))
        children = Path(f"/proc/{t.pid}/task/{t.pid}/children")
        samples = []
        start = time.perf_counter_ns()
        os.write(t.fd, b"\x18p")
        data = b""
        while b"php artisan test" not in data and b"Lookup unavailable" not in data:
            if not select.select([t.fd], [], [], 1)[0]:
                raise TimeoutError(data[-160:])
            data += os.read(t.fd, 65536)
        first = time.perf_counter_ns() - start
        if b"Lookup unavailable" in data:
            raise AssertionError(("Missing full test fallback", first/1000))
        t.send(b"\x07")
        for width in [44, 80, 52, 30, 65, 92] * 4:
            t.send(b"echo draft\x02\x02")
            os.write(t.fd, b"\x18p")
            deadline = time.monotonic() + 1
            while not children.read_text().strip():
                if time.monotonic() > deadline:
                    raise RuntimeError("Could not observe a live lookup")
            time.sleep(.003)
            if not children.read_text().strip():
                raise RuntimeError("Lookup finished before resize. Use a slower volume.")
            termios.tcsetwinsize(t.fd, (18, width))
            start = time.perf_counter_ns()
            os.write(t.fd, b"\x07Z")
            samples.append(receive(t.fd, b"Z") - start)
            result = t.submit()
            if b"draZft\r\n" not in result:
                raise AssertionError((width, result))
        print(json.dumps({"first_menu_us": first/1000, "resize_cancel": summary(samples),
                          "samples_ns": samples}))
