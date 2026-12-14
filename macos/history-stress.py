#!/usr/bin/env python3
"""Exercise back-to-back history saves with Git discovery enabled."""
# SPDX-License-Identifier: GPL-3.0-or-later
import contextlib
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "interactive"))
from test import SHELL, session

missing = []
for case in range(10):
    with tempfile.TemporaryDirectory() as tmp:
        base = Path(tmp).resolve()
        (base / ".git").mkdir()
        (base / ".git/HEAD").write_text("ref: refs/heads/alpha\n")
        settings = dict(XDG_CONFIG_HOME=tmp, XDG_DATA_HOME=tmp)
        subprocess.run([SHELL, "--init"], env=dict(settings, HOME=tmp),
                       check=True, stdout=subprocess.DEVNULL)
        with session(width=180, **settings) as t:
            commands = ["cd " + str(base)] + [f"echo row-{i}" for i in range(19)]
            delays = []
            for item in commands:
                start = time.monotonic()
                result = t.submit(item.encode())
                elapsed = round(1000 * (time.monotonic() - start), 1)
                delays.append(elapsed)
                if b"skipped" in result or b"unavailable" in result:
                    print("Warning", case, item, elapsed, result[-400:], flush=True)
        with contextlib.closing(sqlite3.connect(base / "baash/history.sqlite3")) as db:
            exists = db.execute("SELECT 1 FROM sqlite_master WHERE name='commands'").fetchone()
            rows = [r[0] for r in db.execute("SELECT command FROM commands ORDER BY id")] if exists else []
        if rows != commands:
            missing.append((case, [c for c in commands if c not in rows]))
        print("History", case, len(rows), delays, flush=True)
assert not missing, missing
print("200 ordered history records across ten new sessions")
