#!/usr/bin/env python3
"""Conformance fixtures for consumers of BAASH Core."""

# SPDX-License-Identifier: GPL-3.0-or-later
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

SHELL = Path(sys.argv.pop(1)).resolve()
HERE = Path(__file__).resolve().parent


class Core(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.env = dict(HOME=tmp.name, PATH="/usr/bin:/bin", LC_ALL="C.UTF-8")
        self.repo = self.root / "job '猫 $(touch BAD)"
        self.cwd = self.repo / "component #1"
        self.cwd.mkdir(parents=True)
        (self.repo / ".git").mkdir()
        (self.repo / "package.json").write_text(
            json.dumps(
                {
                    "scripts": {
                        "check": "touch BAD",
                        "test:unit": "nothing",
                        "bad;touch BAD": "no",
                    }
                }
            )
        )
        self.base = dict(api=1, private=False, cwd=str(self.cwd))

    def call(self, flag, *args, data=b"", status=0):
        proc = subprocess.run(
            [SHELL, flag, *args],
            cwd=self.cwd,
            env=self.env,
            input=data,
            capture_output=True,
            timeout=4,
        )
        self.assertEqual(proc.returncode, status, proc)
        if status:
            self.assertEqual(proc.stdout, b"")
            return proc.stderr
        self.assertEqual(proc.stderr, b"")
        return proc.stdout

    def request(self, **kw):
        return json.loads(
            self.call("--core", data=json.dumps(dict(self.base, **kw)).encode())
        )

    def test_explicit_inputs(self):
        caps = json.loads(self.call("--capabilities"))
        self.assertEqual(caps["api"], 1)
        self.assertIn("private", caps["features"])
        items = self.request()["items"]
        self.assertEqual(items, json.loads(self.call("--project-json"))["items"])
        self.assertNotIn("BAD", str(items))
        self.assertTrue(items[0]["command"].startswith("(CDPATH= cd -- ./../ && "))
        candidate = items[1]["command"]
        event = dict(command=candidate, status=0, cwd=str(self.cwd))
        ranked = self.request(history=[event])
        self.assertEqual(ranked["items"][0]["command"], candidate)
        self.assertIn("1 ok", ranked["items"][0]["reason"])
        self.assertEqual(self.request(history=[event], private=True)["items"], items)
        self.assertEqual(
            self.request(history=[dict(event, cwd="/unrelated")])["items"], items
        )
        self.assertEqual(
            self.request(candidates=["one item", "One", "one\\ two"], prefix="one")[
                "completions"
            ],
            ["one item", "one\\ two"],
        )
        self.assertFalse((self.root / ".local").exists())
        self.assertEqual(list(self.root.rglob("BAD")), [])

    def test_invalid_requests(self):
        for req in [
            {k: v for k, v in self.base.items() if k != field} for field in self.base
        ] + [
            dict(self.base, api=33),
            dict(self.base, extra=True),
            dict(self.base, private=1),
            dict(self.base, cwd="."),
            dict(self.base, history=[{"command": "whoops"}]),
            dict(self.base, candidates=["a\nb"]),
            dict(self.base, candidates=["x"] * 3001),
        ]:
            self.call("--core", data=json.dumps(req).encode(), status=2)
        for raw in [b"{}", b"not json", b"x" * 1048577]:
            self.call("--core", data=raw, status=2)


if __name__ == "__main__":
    unittest.main(verbosity=2)
