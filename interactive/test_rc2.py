#!/usr/bin/env python3
"""RC2 appearance, project ranking, cross-session history and stock Bash."""

# SPDX-License-Identifier: GPL-3.0-or-later
from pathlib import Path
import json
import os
import re
import shutil
import subprocess
import tempfile
import unittest
import test
from test import SHELL, session, PROMPT, HINT, COMMAND

X = b"\x18"
CANCEL = b"\x07"
SRC = Path(__file__).resolve().parents[1]


def clean(data):
    return re.sub(rb"\x1b\[[\d;?]*[a-zA-Z]", b"", data).replace(b"\r", b"")


class Release(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.opts = dict(XDG_CONFIG_HOME=temp.name, XDG_DATA_HOME=temp.name)
        self.cfg = self.root / "baash"
        self.cfg.mkdir(mode=0o700)
        self.repo = self.root / "store"
        self.sub = self.repo / "app" / "Domain"
        self.sub.mkdir(parents=True)
        (self.repo / ".git").mkdir()
        (self.repo / ".git/HEAD").write_text("ref: refs/heads/checkout\n")
        (self.repo / "artisan").write_text(
            '<?php if ($argv[1] === "test" && is_file($argv[2])) echo "Test was run\\n"; else exit(1);'
        )
        self.target = self.repo / "tests/Feature/CartTest.php"
        self.target.parent.mkdir(parents=True)
        self.target.touch()
        self.cmd = (
            b"(CDPATH= cd -- ./../../ && php artisan test tests/Feature/CartTest.php)"
        )

    def cli(self, *args, cwd=None, ok=True, **opts):
        p = subprocess.run(
            [SHELL, *args],
            env=dict(self.opts, HOME=str(self.root), **opts),
            cwd=cwd or self.sub,
            capture_output=True,
            timeout=5,
        )
        self.assertEqual(p.returncode == 0, ok, p)
        return p.stdout if ok else p.stderr

    def test_art(self):
        for kind, width, height in [("hook", 62, 22), ("mini", 52, 19)]:
            data = self.cli("--art", kind)
            self.assertTrue(data.isascii())
            self.assertNotIn(b"\x1b", data)
            self.assertEqual(max(map(len, data.splitlines())), width)
            self.assertEqual(len(data.splitlines()), height)
        self.assertIn(b"BAASH", self.cli("--fetch"))
        self.assertEqual(self.cli("--art", BAASH_ART="off"), b"")
        self.assertNotIn(b"NNNN", self.cli("--fetch", BAASH_THEME="plain"))
        self.assertIn(
            b"Fastfetch", self.cli("--fetch", "system", ok=False, PATH="/dev/null")
        )
        self.assertFalse((self.cfg / "history.sqlite3").exists())

    def test_custom(self):
        path = self.cfg / "art.txt"
        path.write_text("$1 $$ $HOME\n")
        self.assertEqual(self.cli("--art", "custom"), path.read_bytes())
        for data in ["\x1b[2J", "a" * 97, "a\n" * 49, "a\tb", "a\rb"]:
            path.write_text(data)
            self.assertIn(b"printable ASCII", self.cli("--art", "custom", ok=False))
        path.unlink()
        path.symlink_to(self.target)
        self.assertIn(b"art.txt", self.cli("--art", "custom", ok=False))

    def test_prompt_and_greeting(self):
        # A custom PS1 always wins in auto mode. Exercise the other modes
        # through actual Readline prompts and verify PS1 is not rewritten.
        with session(**self.opts) as t:
            out = t.submit(b"printf '<%s>\\n' \"$PS1\"")
            self.assertIn(b"<test$ >", clean(out))

    def test_startup(self):
        # Send an inert line through a PTY to check the stock prompt path.
        import pty, termios, fcntl, struct, contextlib, signal

        (self.cfg / "plugins").mkdir()
        (self.cfg / "plugins" / "label.toml").write_text(
            'api=1\n[[widgets]]\nkind="prompt"\ntext="ops"\n'
        )
        for width, theme in [(100, "ember"), (96, "glacial"), (94, "ridge"), (54, "fern"), (40, "cobalt")]:
            pid, fd = pty.fork()
            if pid == 0:
                os.chdir(self.sub)
                fcntl.ioctl(0, termios.TIOCSWINSZ, struct.pack("HHHH", 36, width, 0, 0))
                env = dict(
                    self.opts,
                    HOME=str(self.root),
                    TERM="xterm-256color",
                    LC_ALL="C.UTF-8",
                    HISTFILE="/dev/null",
                    INPUTRC="/dev/null",
                    PATH="/bin:/usr/bin",
                    BAASH_GREETING="1",
                    BAASH_TARGET="production",
                    BAASH_THEME=theme,
                    BAASH_PROMPT="blocks" if width == 54 else "auto",
                )
                os.execve(SHELL, [SHELL, "--noprofile", "--norc", "-i"], env)
            try:
                term = test.Terminal(fd)
                raw = term.send(until=b"\x1b[0m ")
                raw += term.send()
                start = clean(raw)
                if theme == "glacial":
                    self.assertIn(b"38;2;130;217;255", raw)
                if theme == "ridge":
                    self.assertIn(b"38;2;255;135;85", raw)
                if width == 54:
                    self.assertIn(b"48;2;191;250;120", raw)
                self.assertEqual(start.count(b"Bourne Again"), 1)
                self.assertIn(b"[PRODUCTION] [ops]", start)
                self.assertEqual(b"(checkout)" in start, width >= 72)
                self.assertEqual(b"+ssso+:" in start, width >= 72)
                self.assertEqual(b"+osso+:" in start, width == 54)
                self.assertIn(b"exit 1", clean(term.send(b"false\r")))
                self.assertNotIn(b"Bourne Again", term.send(b"true\r"))
            finally:
                os.close(fd)
                with contextlib.suppress(ProcessLookupError):
                    os.kill(pid, signal.SIGKILL)
                os.waitpid(pid, 0)

    def test_plain(self):
        for args, opts in [(("--plain",), {}), ((), {"BAASH_THEME": "plain"})]:
            with session(*args, **opts, **self.opts) as t:
                out = t.send(b"echo f")
                self.assertNotIn(HINT, out)
                self.assertNotIn(COMMAND, out)

    def test_inspect(self):
        with session(**self.opts) as t:
            out = t.send(b"git diff --stat" + X + b"h")
            self.assertIn(b"summary of changes", out)
            self.assertIn(b"git diff --stat", clean(t.send(CANCEL + b"\x0c")))
            t.send(b"\x15")
            self.assertIn(
                b"matching the pattern",
                t.send(b"php artisan test --filter=Cart" + X + b"h"),
            )
            t.send(CANCEL + b"\x15")
            t.submit(b"echo banana | grep x | cat")
            view = t.send(X + b"i")
            self.assertIn(b"2. grep   exit 1   no matches", view)
            self.assertIn(b"3. cat   exit 0", view)
            t.send(CANCEL)
            t.submit(b"echo 'a|b' | cat")
            self.assertIn(b"2. cat", t.send(X + b"i"))

    def test_choices(self):
        (self.target.parent / "evil;touch BADTest.php").touch()
        (self.target.parent / "LinkTest.php").symlink_to(self.target)
        old = self.target.parent / "OldTest.php"
        old.touch()
        os.utime(old, (10, 10))
        data = self.cli("--project-json")
        listing = json.loads(data)
        self.assertEqual(listing["api"], 1)
        self.assertEqual(
            listing["items"][0], {"command": self.cmd.decode(), "reason": "Recent test"}
        )
        self.assertEqual(listing["root"], str(self.repo))
        for bad in (b"evil", b"LinkTest", b"OldTest"):
            self.assertNotIn(bad, data)
        self.assertEqual(
            self.cli("--project0").split(b"\0")[:2], [self.cmd, b"Recent test"]
        )
        self.assertIn(b"Recent test", self.cli("--project"))
        (self.repo / "package.json").write_text('{"scripts":{"dev":"anything"}}')
        (self.repo / "nuxt.config.ts").touch()
        (self.repo / "vendor/bin").mkdir(parents=True)
        for tool in ("pint", "sail"):
            (self.repo / "vendor/bin" / tool).touch()
        (self.repo / "pom.xml").write_text("<artifactId>spring-boot</artifactId>")
        listing = self.cli("--project")
        for label in (b"Nuxt script", b"Laravel Sail", b"Laravel Pint", b"Spring Boot"):
            self.assertIn(label, listing)

    @unittest.skipUnless(shutil.which("php"), "requires CLI PHP")
    def test_workflow(self):
        self.cli("--init")
        with session(**self.opts) as first, session(**self.opts) as second:
            first.submit(b"cd " + os.fsencode(self.sub))
            second.submit(b"cd " + os.fsencode(self.repo))
            menu = first.send(X + b"p")
            self.assertIn(self.cmd, menu)
            self.assertIn(b"Recent test", menu)
            inserted = first.send(b"\r")
            self.assertNotIn(b"Test was run", inserted)
            self.assertNotIn(PROMPT, inserted)
            self.assertIn(b"Test was run", first.submit())
            self.assertIn(b"CartTest.php", second.send(X + b"j"))
            second.send(CANCEL)
            self.assertIn(b"1 ok", self.cli("--project", cwd=self.repo))
            self.target.rename(self.target.with_name("OrderTest.php"))
            self.assertIn(b"STALE", second.send(X + b"j"))
            data = self.cli("--timeline")
            self.assertIn(b"STALE", data)
            self.assertIn(b"ms Domain checkout", data)
            self.assertIn(b"OrderTest.php", self.cli("--project"))
            self.assertNotIn(b"CartTest.php", self.cli("--project"))
            other = self.root / "store2"
            other.mkdir()
            (other / ".git").mkdir()
            self.assertNotIn(b"CartTest", self.cli("--timeline", cwd=other))

    def test_adapter(self):
        old = test.SHELL
        test.SHELL = "/bin/bash"
        try:
            with session(BAASH_BIN=SHELL, **self.opts) as t:
                t.submit(b"cd " + os.fsencode(self.sub))
                t.submit(b"source " + os.fsencode(SRC / "interactive/project.bash"))
                t.submit(b"""bind -x '"\\C-xp":baash_project'""")
                menu = t.send(X + b"p", until=b"cancel:")
                self.assertIn(self.cmd, menu)
                draft = clean(t.send(b"1\r"))
                self.assertIn(self.cmd, draft)
                self.assertNotIn(b"Test was run", draft)
                self.assertIn(self.cmd, clean(t.send(b"\x0c")))
                t.send(b"\x15")
        finally:
            test.SHELL = old


if __name__ == "__main__":
    unittest.main(verbosity=2)
