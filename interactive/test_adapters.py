#!/usr/bin/env python3
"""Conformance fixtures for consumers of BAASH Core."""

# SPDX-License-Identifier: GPL-3.0-or-later
import json
import shutil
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

    def test_widget_frames(self):
        items = json.loads(self.call("--project-json"))["items"]
        for shell in ["bash", "zsh"]:
            expected = [f"baash-widget-1-{shell}"]
            for item in items:
                expected.extend([item["command"], item["reason"]])
            expected += ["end", ""]
            self.assertEqual(
                self.call("--widget", shell).decode().split("\0"), expected
            )
            self.assertEqual(
                self.call("--widget-private", shell).decode().split("\0"), expected
            )
        self.call("--widget", "missing", status=2)

    def test_saved_ranking_and_private(self):
        import sqlite3

        self.call("--init")
        db = self.root / ".local/share/baash/history.sqlite3"
        ordinary = self.call("--widget", "bash").split(b"\0")
        db.parent.mkdir(exist_ok=True, mode=0o700, parents=True)
        db.touch(mode=0o600)
        with sqlite3.connect(db) as conn:
            conn.execute(
                "CREATE TABLE commands(id INTEGER PRIMARY KEY, command TEXT,cwd TEXT,branch TEXT,status INTEGER,elapsed_ms INTEGER,started INTEGER,session TEXT,pipeline TEXT)"
            )
            conn.execute(
                "INSERT INTO commands VALUES (1,?,?,'',0,1,1,'test','0')",
                (ordinary[3].decode(), str(self.cwd)),
            )
        for shell in ["bash", "zsh"]:
            self.assertEqual(self.call("--widget", shell).split(b"\0")[1], ordinary[3])
            self.assertEqual(
                self.call("--widget-private", shell).split(b"\0")[1], ordinary[1]
            )

    def test_bash_widget(self):
        self.editor("bash")

    @unittest.skipUnless(
        os.environ.get("TEST_ZSH") or shutil.which("zsh"), "Zsh unavailable"
    )
    def test_zsh_widget(self):
        self.editor("zsh")

    def test_widget_rejects_stale_frames(self):
        shells = ["bash"]
        if os.environ.get("TEST_ZSH") or shutil.which("zsh"):
            shells.append("zsh")
        for shell in shells:
            header = f"baash-widget-1-{shell}"
            for frame in [
                [header, "echo bad"],
                [header, "echo bad", "", "end"],
                ["baash-widget-99-" + shell, "echo bad", "bad", "end"],
            ]:
                with self.subTest(shell=shell, frame=frame):
                    self.editor(shell, frame)

    def editor(self, shell, frame=None):
        import contextlib
        import pty
        import signal
        import termios
        from bench import receive

        env = dict(
            self.env,
            BAASH_BIN=str(SHELL),
            WIDGET=str(HERE / ("project." + shell)),
            TERM="xterm-256color",
        )
        if frame:
            fake = self.root / "bad backend"
            fake.write_text(
                "#!/bin/sh\nprintf '%s\\000' "
                + " ".join("'" + s + "'" for s in frame)
                + "\n"
            )
            fake.chmod(0o700)
            env["BAASH_BIN"] = str(fake)
        if shell == "bash":
            rc = self.root / "bash.rc"
            rc.write_text(r"""PS1='widget> '
source "$WIDGET"
bind -x '"\C-xp":baash_project'
dump() { printf '\nSNAP[%s|%d]\n' "$READLINE_LINE" "$READLINE_POINT"; }
bind -x '"\C-xd":dump'
""")
            args = ["/bin/bash", "--noprofile", "--rcfile", str(rc), "-i"]
        else:
            if "TEST_ZSH_MODULES" in os.environ:
                env["MODULES"] = os.environ["TEST_ZSH_MODULES"]
                (self.root / ".zshenv").write_text(
                    'module_path=("$MODULES" $module_path)\n'
                )
            (self.root / ".zshrc").write_text(r"""PS1='widget> '
source "$WIDGET"
bindkey -e
bindkey '^Xp' baash_project
dump() { printf '\nSNAP[%s|%d]\n' "$BUFFER" "$CURSOR"; }
zle -N dump
bindkey '^Xd' dump
""")
            args = [os.environ.get("TEST_ZSH") or shutil.which("zsh"), "-d", "-i"]
        pid, fd = pty.fork()
        if pid == 0:
            try:
                os.chdir(self.cwd)
                termios.tcsetwinsize(0, (24, 120))
                os.execve(args[0], args, env)
            finally:
                os._exit(127)
        try:
            receive(fd, b"widget> ")
            os.write(fd, b"echo draft\x02\x02\x18p")
            if frame:
                os.write(fd, b"\x18d")
                receive(fd, b"SNAP[echo draft|8]")
                return
            receive(fd, b"cancel:")
            os.write(fd, b"\x07\x18d")
            receive(fd, b"SNAP[echo draft|8]")
            os.write(fd, b"\x18p")
            receive(fd, b"cancel:")
            os.write(fd, b"1\r\x18d")
            expected = json.loads(self.call("--project-json"))["items"][0]["command"]
            receive(fd, f"SNAP[{expected}|{len(expected)}]".encode())
            self.assertFalse(list(self.root.rglob("BAD")))
        finally:
            os.close(fd)
            with contextlib.suppress(ProcessLookupError):
                os.kill(pid, signal.SIGKILL)
            os.waitpid(pid, 0)


if __name__ == "__main__":
    unittest.main(verbosity=2)
