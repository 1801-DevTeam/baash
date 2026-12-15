#!/usr/bin/env python3
"""Measure Tab to preview text on a warm PTY, excluding terminal painting."""
# SPDX-License-Identifier: GPL-3.0-or-later
import json
import os
import time
from test import session
from bench import receive, summary


def measure(bg):
    timings = []
    with session(width=100, BAASH_THEME='glacial', BAASH_MENU_BG=bg) as t:
        t.submit(b"complete -W '--stat --staged' git")
        first = b'Compare the index with HEAD'
        second = b'Show a summary of changes by file'
        t.send(b'git diff --sta\t\t', until=first)
        for i in range(110):
            time.sleep(0.005)
            start = time.perf_counter_ns()
            os.write(t.fd, b'\t')
            elapsed = receive(t.fd, first if i % 2 else second) - start
            if i >= 10:
                timings.append(elapsed)
    return summary(timings)


if __name__ == '__main__':
    print(json.dumps({bg: measure(bg) for bg in ('terminal', 'opaque')}, indent=2))
