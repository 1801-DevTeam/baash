#!/usr/bin/env python3
"""Exercise the native shell and engine across real, isolated PTYs."""
# SPDX-License-Identifier: GPL-3.0-or-later
import os
import json
from pathlib import Path
import sqlite3
from contextlib import closing
import sys
import subprocess
import tempfile
import unittest
from test import SHELL, HINT, PROMPT, session

X = b'\x18'
CANCEL = b'\x07'


class Engine(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name).resolve()
        self.base = self.root / 'baash'
        self.db = self.base / 'history.sqlite3'
        self.cfg = self.base / 'config.toml'
        self.opts = dict(XDG_CONFIG_HOME=temp.name, XDG_DATA_HOME=temp.name)

    def cli(self, *args, ok=True, cwd=None):
        proc = subprocess.run([SHELL, *args], cwd=cwd or self.root,
                              env=dict(HOME=str(self.root), **self.opts),
                              capture_output=True, timeout=3)
        self.assertEqual(proc.returncode == 0, ok, proc)
        return proc.stdout + proc.stderr

    def init(self):
        self.cli('--init')

    def rows(self):
        self.assertTrue(self.db.is_file())
        conn = sqlite3.connect(self.db)
        try:
            return conn.execute('select command,status,pipeline,branch,elapsed_ms,session,cwd from commands order by id').fetchall()
        finally:
            conn.close()

    def test_context_profiles(self):
        self.base.mkdir()
        self.cfg.write_text("""[[contexts]]
when="ssh"
branch=false
suggest_from="bash"
actions=[{label="First", command="echo superseded"}]

[[contexts]]
when="production"
exit_status=true
suggest_from="off"
actions=[{label="Inspect", command="echo inspect-target"}]
""")
        self.opts.update(SSH_TTY="fixture", BAASH_TARGET="production")
        before=self.cfg.read_bytes()
        preview=self.cli("--settings")
        for part in (b"ssh, production", b"Branch   false", b"Suggestions   Off", b"actions   1"):
            self.assertIn(part,preview)
        with session(width=160, **self.opts) as t:
            self.assertNotIn(HINT,t.send(b"echo f"))
            menu=t.send(b"\x15"+X+b"p")
            self.assertIn(b"inspect-target",menu)
            self.assertNotIn(b"superseded",menu)
            t.send(CANCEL)
            t.submit(b"unset BAASH_TARGET")
            t.submit(os.fsencode(SHELL)+b" --noprofile --norc -i")
            nested=t.send(X+b"p")
            self.assertIn(b"superseded",nested)
            self.assertNotIn(b"inspect-target",nested)
            t.send(CANCEL)
            t.submit(b"exit")
            self.assertIn(b"inspect-target",t.send(X+b"p"))
        self.opts.update(NO_COLOR="1")
        self.assertIn(b"Prompt integration   false",self.cli("--settings"))
        self.assertNotIn(b"\x1b",self.cli("--tour"))
        self.assertEqual(self.cfg.read_bytes(),before)
        self.assertFalse(self.db.exists())

    def test_ridge_default(self):
        for opts, command, focus in [
                ({}, b"38;2;255;135;85m", b"38;2;255;255;255;48;2;69;89;245m"),
                ({"TERM_PROGRAM":"Apple_Terminal"}, b"38;5;209m", b"38;5;231;48;5;62m")]:
            with self.subTest(opts=opts), session(legacy_theme=False, width=104, **opts) as t:
                self.assertIn(command, t.send(b"echo"))
                t.submit(b" ok")
                t.submit(b"complete -W 'ab ac' echo")
                self.assertNotIn(b"Matches", t.send(b"echo a\t"))
                screen = t.send(b"\t")
                self.assertIn(focus, screen)
                self.assertIn(b"Completion preview", screen)
                if opts:
                    self.assertNotIn(b"38;2;", screen)
                    self.assertNotIn(b"48;2;", screen)
                else:
                    self.assertIn(b"48;2;25;34;53m", screen)
                    self.assertIn(b"38;2;133;148;223", screen)
                    self.assertIn(b"38;2;167;179;255", screen)
                self.assertIn(b"ac\r\n", t.submit(CANCEL + b"c"))
        self.assertIn(b"Ridge menus   opaque    Preview   auto", self.cli("--settings"))
        self.init()
        self.assertIn(b"Theme   ridge", self.cli("--settings"))
        self.assertIn(b"Ridge menus   opaque    Preview   auto", self.cli("--settings"))
        self.opts.update(BAASH_MENU_BG="terminal", BAASH_PREVIEW="off")
        self.assertIn(b"Ridge menus   terminal    Preview   off", self.cli("--settings"))
        self.opts.update(BAASH_THEME="ember")
        self.assertIn(b"Theme   ember", self.cli("--settings"))

    def test_glacial_settings(self):
        self.base.mkdir()
        self.cfg.write_text('[appearance]\ntheme="glacial"\nmenu_background="opaque"\npreview="off"\n')
        self.assertIn(b"Glacial menus   opaque    Preview   off", self.cli("--settings"))
        self.opts.update(BAASH_MENU_BG="terminal", BAASH_PREVIEW="auto")
        self.assertIn(b"Glacial menus   terminal    Preview   auto", self.cli("--settings"))
        self.opts.update(BAASH_PREVIEW="never", BAASH_MENU_BG="blur")
        settings = self.cli("--settings", ok=False)
        self.assertIn(b"BAASH_PREVIEW must be", settings)
        self.assertIn(b"BAASH_MENU_BG must be", settings)
        self.assertFalse(self.db.exists())

    def test_apple_terminal_palette(self):
        for depth, prefix in [("", b"5;"), ("truecolor", b"2;"), ("24bit", b"2;")]:
            with session(TERM_PROGRAM="Apple_Terminal", COLORTERM=depth,
                         BAASH_THEME="glacial", BAASH_MENU_BG="opaque", width=104) as t:
                screen = t.send(b"echo draft" + X + b"n")
                self.assertIn(b"Preview", screen)
                for channel in (b"38;", b"48;"):
                    self.assertIn(channel + prefix, screen)
                    if not depth:
                        self.assertNotIn(channel + b"2;", screen)
                self.assertIn(b"draftZ\r\n", t.submit(CANCEL + b"Z"))

    def test_glacial_modes(self):
        for opts in (dict(BAASH_MENU_BG="terminal"), dict(BAASH_MENU_BG="opaque"),
                     dict(BAASH_PREVIEW="off"), dict(LC_ALL="C")):
            with self.subTest(opts=opts), session(BAASH_THEME="glacial", **opts) as t:
                screen = t.send(X+b"n")
                self.assertEqual(b"48;2;25;34;53m" in screen, opts.get("BAASH_MENU_BG") == "opaque")
                self.assertEqual(b"Preview" in screen, opts.get("BAASH_PREVIEW") != "off")
                self.assertEqual("╭".encode() in screen, opts.get("LC_ALL") != "C")
                self.assertIn(b"48;2;135;225;205m", screen)
                if opts.get("BAASH_PREVIEW") == "off":
                    self.assertIn(b"Preview", t.send(b"\x0f"))
                t.send(CANCEL)
                self.assertIn(b"38;2;130;217;255", t.send(b"echo"))
                self.assertIn(b"38;2;168;186;255", t.send(b" --flag"))
        for opts in (dict(NO_COLOR="1"), dict(TERM="dumb"), dict(BAASH_MENU="0")):
            with self.subTest(opts=opts), session(BAASH_THEME="glacial", **opts) as t:
                self.assertNotIn(b"Preview", t.send(X+b"n"))

    def test_glacial_preview_is_inert(self):
        self.base.mkdir()
        marker = self.root / "ran"
        self.cfg.write_text("[[snippets]]\nlabel='Selected item'\ncommand='echo $(touch "
                            + str(marker) + ")'\n")
        with session(BAASH_THEME="glacial", width=104, **self.opts) as t:
            screen = t.send(b"echo draft"+X+b"n")
            self.assertIn(b"Selected item", screen)
            self.assertIn(b"touch", screen)
            self.assertFalse(marker.exists())
            t.send(b"\r")
            self.assertFalse(marker.exists())
            t.send(b"\x1f")
            self.assertIn(b"draft\r\n", t.submit())
            self.assertFalse(marker.exists())

    def test_history_alias_and_leaf_links(self):
        alias = self.root / "alias"
        alias.symlink_to(self.root, target_is_directory=True)
        self.init()
        if sys.platform == "darwin":
            self.opts.update(XDG_DATA_HOME=str(alias))
        with session(**self.opts) as t:
            t.submit(b"echo known")
        self.assertIn(b"echo known", self.cli("--export-history", "known"))
        saved = self.root / "original"
        self.db.rename(saved)
        self.db.symlink_to(saved)
        before = saved.read_bytes()
        self.cli("--export-history", "known", ok=False)
        with session(**self.opts) as t:
            t.submit(b"echo rejected")
        self.assertEqual(before, saved.read_bytes())
        self.db.unlink()
        saved.rename(self.db)
        self.base.rename(self.root / "moved")
        self.base.symlink_to(self.root / "moved", target_is_directory=True)
        self.cli("--export-history", "known", ok=False)

    def test_settings_preview(self):
        self.assertIn(b"Theme   ridge", self.cli("--settings"))
        self.opts.update(BAASH_THEME="fern")
        self.assertIn(b"Theme   fern",self.cli("--settings"))
        self.assertIn(b"exit",self.cli("--tour"))
        self.opts.pop("BAASH_THEME")
        self.assertIn(b"Theme   ridge", self.cli("--settings"))
        self.assertFalse(self.base.exists())
        self.base.mkdir()
        for source, expected in (("baash", False), ("bash",True), ("both", True), ("off",False)):
            self.cfg.write_text(f'suggest_from="{source}"\n')
            with session(**self.opts) as t:
                self.assertEqual(HINT in t.send(b"echo f"),expected,source)

    def test_history_queries(self):
        self.init()
        with session(**self.opts) as t:
            t.submit(b"echo initial")
        fixture = self.root / ".bash_history"
        fixture.write_text("echo keep native\n")
        stamp = 1735689600
        with closing(sqlite3.connect(self.db)) as db, db:
            db.executemany("INSERT INTO commands(command,cwd,branch,status,elapsed_ms,started,session,pipeline) VALUES (?,'/tmp','main',?,?,?,'demo','0')", [
                ("printf x | grep --color=auto y",1,120,stamp),
                ("grep --color=auto z",0,12,stamp),
                ("grep -- --color",1,120,stamp),
                ("grep '--color'",1,120,stamp),
                ("grep --color=value token=excluded",1,120,stamp),
                ("grep --color=y my-private-command",1,120,stamp),
                ("grep --color=auto y",1,120,stamp-1)])
        query="cmd=grep flag=--color min_ms=100 since=2025-01-01 before=2025-01-02 status=failed"
        result = self.cli("--find-history",query)
        self.assertIn(query.encode(),result)
        self.assertEqual(len(result.splitlines()),2)
        record=json.loads(self.cli("--export-history",query))
        self.assertEqual(record["command"],"printf x | grep --color=auto y")
        self.assertNotIn("session",record)
        self.assertIn(record["key"].encode(),result)
        self.assertEqual(len(self.cli("--export-history","flag=--color status=1").splitlines()),2)
        for q in ["", "since=2025-02-29", "typo=bad", "min_ms=-1", "status=999"]:
            self.cli("--export-history",q,ok=False)
        self.cli("--remove-history",record["key"]+"a",ok=False)
        self.assertIn(b"Bash history",self.cli("--remove-history",record["key"]))
        self.assertEqual(self.cli("--export-history",query),b"")
        self.cli("--remove-history",record["key"],ok=False)
        self.assertEqual(fixture.read_text(),"echo keep native\n")
        self.assertIn(b"auto z", self.cli("--export-history","status=ok"))

    def test_private_artifacts(self):
        self.init()
        with session(**self.opts) as t:
            t.submit(b"echo saved-public")
        before={p.name:p.read_bytes() for p in self.base.iterdir() if p.is_file()}
        with session("--private",history=b"echo prior\n", **self.opts) as t:
            t.submit(b"echo isolated-private")
            self.assertNotIn(HINT,t.send(b"echo iso"))
            events=t.send(b"\x15"+X+b"v")
            self.assertNotIn(b"isolated-private",events)
            t.send(CANCEL)
            self.assertNotIn(b"isolated-private", t.send(X+b"n"))
            t.send(CANCEL)
            self.assertNotIn(b"saved-public", t.send(b"\x12"))
        self.assertEqual(before,{p.name:p.read_bytes() for p in self.base.iterdir() if p.is_file()})
        self.assertNotIn(b"isolated-private",self.cli("--export-history","cmd=echo"))

    def test_retention_across_views(self):
        self.init()
        self.cfg.write_text('history=true\nretention=2\nsuggest_from="baash"\nexclude=["omit-me"]\n')
        with session(history=b"", **self.opts) as t:
            for cmd in (b"echo expired-value", b"echo keep-one", b"echo omit-me", b"echo keep-two"):
                t.submit(cmd)
            self.assertNotIn(HINT, t.send(b"echo expir"))
            self.assertNotIn(HINT, t.send(b"\x15echo omit-"))
            self.assertIn(HINT, t.send(b"\x15echo keep-"))
            for key in (b"v",b"n"):
                view=t.send(b"\x15"+X+key)
                self.assertNotIn(b"expired-value",view)
                self.assertNotIn(b"omit-me",view)
                t.send(CANCEL)
        for option in ("--export-history","--find-history","--search"):
            text=self.cli(option,"echo")
            self.assertNotIn(b"expired-value",text)
            self.assertNotIn(b"omit-me",text)
            self.assertIn(b"keep-one",text)
        with session(history=b"",**self.opts) as fresh:
            self.assertNotIn(HINT,fresh.send(b"echo expir"))
            self.assertNotIn(HINT,fresh.send(b"\x15echo omit-"))
            self.assertIn(HINT,fresh.send(b"\x15echo keep-"))
            view=fresh.send(b"\x15\x12")
            self.assertIn(b"keep-two",view)
            self.assertNotIn(b"expired-value",view)
            self.assertNotIn(b"omit-me",view)

    def test_slow_export_consumer(self):
        self.init()
        with session(**self.opts) as t:
            t.submit(b"echo initial")
        with closing(sqlite3.connect(self.db)) as db, db:
            db.executemany("INSERT INTO commands(command,cwd,branch,status,elapsed_ms,started,session,pipeline) VALUES (?,'/tmp','main',0,1,1,'demo','0')",
                           [(f"echo batch-{i} " + "x"*1000,) for i in range(500)])
        with subprocess.Popen([SHELL, "--export-history", "batch-"], cwd=self.root,
                              env=dict(HOME=str(self.root),**self.opts), stdout=subprocess.PIPE) as export:
            first = export.stdout.readline()
            self.assertIn(b"batch-499", first)
            try:
                with closing(sqlite3.connect(self.db, timeout=1)) as db, db:
                    db.execute("BEGIN EXCLUSIVE")
                    db.execute("UPDATE commands SET elapsed_ms=2 WHERE id=1")
            finally:
                rest = export.stdout.read()
                export.wait(timeout=4)
            self.assertEqual(export.returncode,0)
            rows = [json.loads(line) for line in (first+rest).splitlines()]
            self.assertEqual(len(set(row["key"] for row in rows)),500)
            self.assertIn("batch-0 ",rows[-1]["command"])

    def test_setup(self):
        self.assertIn(b'SQLite history  off', self.cli('--doctor'))
        with session(**self.opts) as t:
            t.submit(b'echo hello')
        self.assertFalse(self.base.exists())
        self.init()
        self.assertIn(b'SQLite history  on', self.cli('--doctor'))
        self.cfg.write_text('history = false\n')
        self.cli('--init', ok=False)
        self.assertEqual(self.cfg.read_text(), 'history = false\n')
        self.assertIn(b'Ctrl-X', self.cli('--keys'))

    def test_private(self):
        self.init()
        with session('--private', **self.opts) as t:
            self.assertNotIn(HINT, t.send(b'echo f'))
            t.submit()
            self.assertIn(b'/dev/null', t.submit(b'echo $HISTFILE'))
            self.assertNotIn(b'echo f', t.submit(b'history'))
        self.assertFalse(self.db.exists())

    def test_capture(self):
        self.init()
        (self.root / '.git').mkdir()
        (self.root / '.git/HEAD').write_text('ref: refs/heads/feature/demo\n')
        with session(PROMPT_COMMAND='true', **self.opts) as t:
            transcript = t.submit(b'cd ' + os.fsencode(self.root))
            transcript += t.submit(b'false | true')
            self.assertIn(b'Stages [1 | 0]', t.send(X+b'i'))
            t.send(CANCEL)
            transcript += t.submit(b'false')
            self.assertIn(b'exit 1', t.send(X+b'i'))
            self.assertIn(b'command.finish', t.send(CANCEL+X+b'v'))
        data = self.rows()
        self.assertEqual(len(data), 3, (data, transcript))
        self.assertEqual(data[1][:4], ('false | true', 0, '1 | 0', 'feature/demo'))
        self.assertEqual(data[2][:2], ('false', 1))
        self.assertEqual(data[2][-1], str(self.root))
        self.assertEqual(data[1][-2], data[2][-2])
        self.assertEqual(self.db.stat().st_mode & 0o777, 0o600)
        self.assertIn(b'false | true', self.cli('--search', 'false |'))
        with session(history=b'', **self.opts) as t:
            self.assertIn(b'false | true', t.send(b'\x12'))

    def test_filters(self):
        self.init()
        with session(HISTIGNORE='echo omit', **self.opts) as t:
            for cmd in [b'echo keep', b' echo skip', b'echo omit', b'echo TOKEN=dummy',
                        b'echo "one\ntwo"', b'cat <<END\nhi\nEND', b'echo my-private-command',
                        b'set +o history', b'echo hidden']:
                t.submit(cmd)
        self.assertEqual([r[0] for r in self.rows()], ['echo keep'])

    def test_retention_and_lock(self):
        self.init()
        self.cfg.write_text('history = true\nretention = 2\n')
        with session(**self.opts) as t:
            for word in [b'one', b'two', b'three']:
                t.submit(b'echo ' + word)
            conn = sqlite3.connect(self.db)
            try:
                conn.execute('BEGIN EXCLUSIVE')
                self.assertIn(b'write skipped', t.submit(b'echo locked'))
            finally:
                conn.close()
            self.assertIn(b'recovered', t.submit(b'echo recovered'))
        self.assertEqual([r[0] for r in self.rows()], ['echo three','echo recovered'])

    def test_history_insertion(self):
        with session(**self.opts) as t:
            self.assertIn(b'History', t.send(b'echo original\x12'))
            self.assertNotIn(PROMPT, t.send(b'final\r'))
            self.assertIn(b'original\r\n', t.submit(b'\x1f'))
            self.assertIn(b'History', t.send(b'\x12'))
            self.assertNotIn(PROMPT, t.send(b'first\r'))
            self.assertIn(b'first\r\n', t.submit())

    def test_cancel_and_custom_binding(self):
        with session(**self.opts) as t:
            for key in [X+b'?', X+b'p', X+b'n', X+b'i', b'\x12']:
                t.send(b'echo untouched'+key)
                self.assertIn(b'untouched\r\n', t.submit(CANCEL))
        with session(inputrc=b'"\\C-r": "echo custom"\n"\\C-xp": "echo bound"\n', **self.opts) as t:
            self.assertIn(b'custom\r\n', t.submit(b'\x12'))
            self.assertIn(b'bound\r\n', t.submit(X+b'p'))

    def test_snippet(self):
        self.init()
        self.cfg.write_text('''[[snippets]]
label = "Greeting"
command = "echo 'hi {}!'"
''')
        with session(**self.opts) as t:
            self.assertIn(b'Greeting', t.send(X+b'n'))
            self.assertNotIn(PROMPT, t.send(b'\r'))
            self.assertIn(b'hi world!\r\n', t.submit(b'world'))

    def test_project_detection(self):
        (self.root/'.git').mkdir()
        (self.root/'package.json').write_text('{"scripts":{"dev":"touch RAN","-bad":"oops","x;bad":"oops"}}')
        (self.root/'pnpm-lock.yaml').touch()
        (self.root/'artisan').touch()
        (self.root/'composer.json').write_text('{"scripts":{"check":"noop"}}')
        (self.root/'compose.yml').touch()
        (self.root/'Makefile').write_text('build: deps\n\t@touch RAN\n')
        sub = self.root/'src'
        sub.mkdir()
        listing = self.cli('--project', cwd=sub)
        for choice in [b'git status', b'pnpm run dev', b'php artisan', b'make build',
                       b'docker compose ps', b'composer run-script check', b'cd -- ./../']:
            self.assertIn(choice, listing)
        self.assertNotIn(b'bad', listing)
        with session(**self.opts) as t:
            t.submit(b'cd '+os.fsencode(self.root))
            self.assertIn(b'Project', t.send(X+b'p'))
            self.assertNotIn(PROMPT, t.send(b'build\r'))
            t.send(b'\x15')
        self.assertFalse((self.root/'RAN').exists())

    def test_malformed_and_irregular_files(self):
        self.init()
        self.cfg.write_text('bad = [')
        self.assertIn(b'invalid TOML', self.cli('--doctor', ok=False))
        self.cfg.write_text('history = true\n')
        (self.root/'data').write_text('{"scripts":{"bypass":"ignored"}}')
        (self.root/'package.json').symlink_to('data')
        os.mkfifo(self.root/'Makefile')
        self.assertNotIn(b'bypass', self.cli('--project'))
        self.db.write_text('bad')
        self.assertIn(b'History error', self.cli('--doctor', ok=False))
        with session(**self.opts) as t:
            self.assertIn(b'works\r\n', t.submit(b'echo works'))

    def test_widget_session(self):
        directory = self.base / "plugins"
        directory.mkdir(parents=True)
        (directory / "one.toml").write_text("""api=1
[[widgets]]
kind="help"
key="demo --plan"
text="Preview only"
[[widgets]]
kind="highlight"
key="demo"
[[widgets]]
kind="complete"
key="demo "
text="demo --plan"
[[widgets]]
kind="suggest"
key="demo a"
text="demo action"
[[widgets]]
kind="prompt"
text="ops"
""")
        (directory / "two.toml").write_text("""api=1
[[widgets]]
kind="help"
key="demo --plan"
text="Duplicate label"
""")
        self.assertIn(b"duplicate widget", self.cli("--plugins", ok=False))
        with session(**self.opts) as t:
            self.assertIn(b"\x1b[1;35mdemo", t.send(b"demo"))
            self.assertIn(HINT + b"ction", t.send(b" a"))
            menu = t.send(b"\x15demo " + X + b";")
            self.assertIn(b"demo --plan", menu)
            self.assertNotIn(PROMPT, t.send(b"\r"))
            help = t.send(X + b"h")
            self.assertIn(b"Preview only", help)
            self.assertNotIn(b"Duplicate label", help)
            t.send(CANCEL)
            self.assertIn(b"Plugins disabled", t.send(X + b"x"))
            self.assertIn(b"No offline help", t.send(X + b"h"))
            self.assertIn(b"still-here\r\n", t.submit(CANCEL + b"\x15echo still-here"))
        with session(BAASH_PLUGINS="0", **self.opts) as t:
            self.assertNotIn(HINT + b"ction", t.send(b"demo a"))

    @unittest.skipUnless(sys.platform == "linux", "Linux proc task children")
    def test_widget_timeout(self):
        import signal
        import time

        directory = self.base / "plugins"
        directory.mkdir(parents=True)
        for i in range(24):
            (directory / f"test{i}.toml").write_text("api=1\n#" + "a" * 220000)
        with subprocess.Popen(
            [SHELL, "--plugins"],
            cwd=self.root,
            env=dict(self.opts, HOME=str(self.root)),
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
        ) as proc:
            children = Path(f"/proc/{proc.pid}/task/{proc.pid}/children")
            deadline = time.monotonic() + 1
            while time.monotonic() < deadline and proc.poll() is None:
                ids = children.read_text().split()
                if ids:
                    os.kill(int(ids[0]), signal.SIGSTOP)
                    break
            else:
                self.fail("could not observe plugin worker")
            out, err = proc.communicate(timeout=2)
            self.assertIn(b"timed out", err)
            self.assertIn(b"Plugins  0", out)

    def test_widget_bad_and_slow(self):
        import fcntl, signal

        directory = self.base / "plugins"
        directory.mkdir(parents=True)
        path = directory / "bad.toml"
        path.write_text('api=1\n[[widgets]]\nkind="prompt"\ntext="$(bad)"\n')
        self.assertIn(b"invalid widget", self.cli("--plugins", ok=False))
        path.write_text('api=1\n[[widgets]]\nkind="prompt"\ntext="ops"\n')
        if sys.platform != "linux" or not hasattr(fcntl, "F_SETLEASE"):
            self.skipTest("Linux file leases")
        old = signal.pthread_sigmask(signal.SIG_BLOCK, {signal.SIGIO})
        try:
            with path.open("r+") as handle:
                fcntl.fcntl(handle, fcntl.F_SETLEASE, fcntl.F_WRLCK)
                with session(**self.opts) as t:
                    self.assertIsNotNone(signal.sigtimedwait({signal.SIGIO}, 1))
                    self.assertIn(b"ok\r\n", t.submit(b"echo ok"))
                self.assertIn(b"unavailable", self.cli("--plugins", ok=False))
                fcntl.fcntl(handle, fcntl.F_SETLEASE, fcntl.F_UNLCK)
        finally:
            signal.sigtimedwait({signal.SIGIO}, 0)
            signal.pthread_sigmask(signal.SIG_SETMASK, old)

    def test_subscription_contract(self):
        catalog = json.loads(self.cli("--events-json"))
        self.assertEqual(catalog["api"], 1)
        self.assertFalse(catalog["reentrant"])
        events = {e["name"]: e for e in catalog["events"]}
        self.assertEqual(len(events), 12)
        for event in events.values():
            self.assertLessEqual(
                set(event["fields"]), {"revision", "status", "statuses"}
            )
        directory = self.base / "plugins"
        directory.mkdir(parents=True)
        (directory / "trial.toml").write_text(
            "api=1\n"
            + "".join(
                f'[[snippets]]\nlabel="sample"\ncommand="echo {name}"\non="{name}"\n'
                for name in (
                    "shell.start",
                    "prompt.render",
                    "job.finish",
                    "command.finish",
                )
            )
        )
        with session(**self.opts) as t:
            first = t.send(X + b"n")
            self.assertIn(b"echo shell.start", first)
            self.assertIn(b"echo prompt.render", first)
            self.assertNotIn(b"echo job.finish", first)
            t.submit(CANCEL + b"echo private-argument")
            next_menu = t.send(X + b"n")
            self.assertIn(b"echo command.finish", next_menu)
            self.assertNotIn(b"echo shell.start", next_menu)
            events = t.send(CANCEL + X + b"v")
            self.assertNotIn(b"private-argument", events)

    def test_plugins(self):
        (self.base/'plugins').mkdir(parents=True)
        example = Path(__file__).resolve().parents[1]/'docs/example-plugin.toml'
        (self.base/'plugins/demo.toml').write_bytes(example.read_bytes())
        self.assertIn(b'demo', self.cli('--plugins'))
        with session(**self.opts) as t:
            self.assertNotIn(b'type -a', t.send(X+b'n'))
            t.submit(CANCEL+b'false')
            self.assertIn(b'type -a', t.send(X+b'n'))

    def test_prediction_comparison(self):
        self.init()
        self.cfg.write_text('history=true\nexclude=["omit-me"]\n')
        pkg = self.root/'api'
        pkg.mkdir()
        (pkg/'package.json').write_text('{}')
        sub = pkg/'src'
        sub.mkdir()
        git = self.root/'.git'
        git.mkdir()
        (git/'HEAD').write_text('ref: refs/heads/main\n')
        with session(**self.opts) as t:
            t.submit(b'echo seed')
        # Insertion order is oldest first. Equal rows differ only in branch.
        db = sqlite3.connect(self.db)
        self.addCleanup(db.close)
        for word, directory, branch, status in [
                ('target',pkg,'main',0),('target',pkg,'main',0),
                ('target',pkg,'main',0),('branch',pkg,'main',0),
                ('other',pkg,'topic',0),('one',sub,'topic',0),
                ('two',sub,'topic',0),('three',sub,'topic',0),
                ('failed',pkg,'main',0),('failed',pkg,'main',1),
                ('omit-me',pkg,'main',0),('sibling',self.root,'main',0)]:
            for cmd in ['true','echo '+word]:
                db.execute("INSERT INTO commands VALUES(NULL,?,?,?,?,0,0,'seed','')",
                           (cmd,str(directory),branch,status))
        db.commit()
        # Both algorithms receive the same successful package candidates.
        recent = [row[0] for row in db.execute(
            "SELECT command FROM commands WHERE (cwd=? OR cwd=?) AND command LIKE 'echo %' "
            "AND command != 'echo omit-me' GROUP BY command HAVING max(status)=0 "
            "ORDER BY max(id) DESC LIMIT 3", (str(sub),str(pkg)))]
        self.assertEqual(recent,['echo three','echo two','echo one'])
        with session(width=155,**self.opts) as t:
            t.submit(b'cd '+os.fsencode(pkg))
            t.submit(b'true')
            for prefix in [b'',b'echo ']:
                view=t.send(prefix+X+b'a')
                for rejected in [b'echo failed',b'echo omit-me',b'echo sibling']:
                    self.assertNotIn(rejected,view)
                self.assertLess(view.index(b'echo target'),view.index(b'echo branch'))
                self.assertLess(view.index(b'echo branch'),view.index(b'echo other'))
                self.assertLess(view.index(b'echo other'),view.index(b'echo three'))
                t.send(CANCEL+b'\x01\x0b')
            self.assertIn(b'echo target',t.send(b'echo t'+X+b'a'))
            self.assertIn(b'target', t.send(b'\r\x0c'))
            self.assertIn(b'target\r\n',t.submit())
            self.cli('--reset-ranking',cwd=pkg)
            self.assertIn(b'No matching arguments',t.send(b'echo t'+X+b'a'))
        with session('--private', **self.opts) as t:
            self.assertNotIn(b'echo target', t.send(b'echo t'+X+b'a'))

    def test_prediction(self):
        with session(**self.opts) as t:
            for cmd in [b'echo start', b'echo expected', b'echo extra', b'echo start']:
                t.submit(cmd)
            self.assertIn(b'expected', t.send(X+b'a'))
            self.assertIn(HINT+b'xpected', t.send(CANCEL+b'echo e'))

    def test_explicit_inspection(self):
        def inspect(fmt,data,ok=True):
            result=subprocess.run([SHELL,"--inspect",fmt],input=data,capture_output=True,
                                  cwd=self.root,timeout=3)
            self.assertEqual(result.returncode,0 if ok else 2,result)
            self.assertFalse(self.base.exists())
            return result.stdout if ok else result.stderr
        self.assertIn(b'{"n":9007199254740993}',inspect("json",b'[{"n":9007199254740993}]'))
        self.assertIn(b"Invalid JSON",inspect("json",b"[{",False))
        csv=inspect("csv",b'name,notes\n"team, api","line\nbreak"\n')
        self.assertEqual(len(csv.splitlines()),2)
        self.assertIn(b'["team, api","line\\nbreak"]',csv)
        self.assertIn(b"record 2",inspect("csv",b"a,b\none\n",False))
        log=inspect("log",b"$(touch marker)\x1b[2J\n"+b"ok\n"*51)
        self.assertNotIn(b"\x1b",log)
        self.assertIn(b"first 50",log)
        self.assertFalse((self.root/'marker').exists())
        self.assertIn(b"truncated",inspect("log",b"x"*262144))
        self.assertIn(b"256 KiB",inspect("log",b"x"*262145,False))
        self.assertIn(b"UTF-8",inspect("log",b"\xff",False))

    def test_stage_measurement(self):
        data=bytes(range(256))*2048
        proc=subprocess.run([SHELL,"--measure","filter"],input=data,capture_output=True,timeout=3)
        self.assertEqual(proc.stdout,data)
        self.assertEqual(proc.returncode,0)
        self.assertRegex(proc.stderr,rb"^filter  524288 bytes  [0-9.]+ ms elapsed\n$")
        self.assertIn(b'short stage name',self.cli('--measure','\n',ok=False))

    def test_script_prompt(self):
        with session(width=140,**self.opts) as t:
            t.submit(b'parent=still-bash')
            shell=os.fsencode(SHELL)
            start=t.send(shell+b' --script prompt\r',until=b'script> ')
            self.assertIn(b':quit',start)
            self.assertIn(b'42\r\n',t.send(b'print(21 * 2)\r',until=b'script> '))
            self.assertIn(b'42\r\n',t.send(b'\x10\r',until=b'script> '))
            t.send(b':begin\r',until=b'script ... ')
            t.send(b'let n = 20\r',until=b'script ... ')
            t.send(b'print(n + 2)\r',until=b'script ... ')
            self.assertIn(b'22\r\n',t.send(b':end\r',until=b'script> '))
            bad=t.send(b'print(n)\r',until=b'script> ')
            self.assertIn(b'<prompt>',bad)
            self.assertIn(b'Script exit 2',bad)
            t.send(b':begin\r',until=b'script ... ')
            t.send(b'print(99)\r',until=b'script ... ')
            self.assertNotIn(b'99\r\n',t.send(b':cancel\r',until=b'script> '))
            t.send(b':quit\r',until=PROMPT)
            self.assertIn(b'still-bash\r\n',t.submit(b'echo "$parent"'))
            self.assertNotIn(b'print(', t.submit(b'history'))

    def test_reviewed_patterns(self):
        self.init()
        self.cfg.write_text('history=true\nexclude=["git log"]\n')
        pkg=self.root/"team's app"
        pkg.mkdir()
        (pkg/'package.json').write_text('{}')
        sub=pkg/'src'
        sub.mkdir()
        with session(**self.opts) as t:
            t.submit(b'echo seed')
        db=sqlite3.connect(self.db)
        self.addCleanup(db.close)
        for word,status in [('npm test',0),('git status',1),('git log --oneline',0),
                            ('npm run test -- confidential-value',0)]:
            db.executemany("INSERT INTO commands VALUES(NULL,?,?,'',?,0,0,'demo','')",
                           [(word,str(pkg),status)]*3)
        db.commit()
        review=self.cli('--review-snippets',cwd=sub)
        self.assertIn(b'npm_test',review)
        self.assertIn(b'{package}',review)
        for key in [b'confidential-value',b'git_status',b'git_log',b"team's app"]:
            self.assertNotIn(key,review)
        for name in ['dismiss','nt']:
            self.cfg.write_text(f'history=true\n[patterns]\nnpm_test="{name}"\n')
            self.assertNotIn(b'npm_test',self.cli('--review-snippets',cwd=sub))
            with session(width=150,BAASH_HIGHLIGHT='0',**self.opts) as t:
                t.submit(b'cd "' + os.fsencode(sub)+b'"')
                view=t.send(b'nt'+X+b'n')
                if name=='dismiss':
                    self.assertNotIn(b'npm --prefix',view)
                else:
                    self.assertIn(b'npm --prefix',view)
                    self.assertIn(b"team'\\''s app' test", t.send(b'\r\x0c'))
                    self.assertIn(b"test$ nt",t.send(b'\x1f\x0c'))

    def test_draft_review(self):
        with session(width=150,**self.opts) as t:
            view=t.send(b"git diff --stgaed"+X+b"w")
            self.assertIn(b"Possible typo",view)
            self.assertIn(b"git diff --staged",view)
            self.assertIn(b"\x1b[4m--stgaed",view)
            self.assertIn(b"--stgaed",t.send(CANCEL+b"\x0c"))
            t.send(X+b'w')
            self.assertIn(b'--staged',t.send(b'\r\x0c'))
            self.assertIn(b'--stgaed',t.send(b'\x1f\x0c'))
            t.send(b'\x01\x0b')
            self.assertIn(b"Possibly sensitive", t.send(b"echo token=value"+X+b'w'))
            t.send(CANCEL+b'\x01\x0b')
            self.assertIn(b"summary of changes",t.send(b"git diff --stat"+X+b"w"))
            t.send(CANCEL+b'\x01\x0b')
            t.submit(b'baash_missing_fixture')
            self.assertIn(b"Check spelling and PATH", t.send(X+b'i'))

    def test_literal_path_review(self):
        with session(width=120,**self.opts) as t:
            t.submit(b"printf 'example' > notes.txt")
            view=t.send(b"cat ntes.txt"+X+b"w")
            self.assertIn(b"Missing literal path",view)
            self.assertIn(b"cat notes.txt",view)
            self.assertIn(b"\x1b[4mntes.txt",view)
            self.assertNotIn(b"example",t.send(b"\r"))
            self.assertIn(b"example",t.submit())
            for arg in [b"$FILE",b"*.txt",b"$(echo note)",b"/mnt/unknown/file"]:
                view=t.send(b"cat "+arg+X+b"w")
                self.assertIn(b"No check",view)
                self.assertNotIn(b"Missing",view)
                t.send(CANCEL+b"\x01\x0b")

    def test_grouped_completions(self):
        with session(width=128,**self.opts) as t:
            view=t.send(b"git "+X+b"l")
            self.assertLess(view.index(b"git log"),view.index(b"git diff"))
            self.assertLess(view.index(b"Subcommand"),view.index(b"Flag"))
            t.send(CANCEL+b'\x01\x0b')
            self.assertIn(b"--color=auto",t.send(b'grep --color=a'+X+b'l'))
            t.send(CANCEL+b'\x01\x0b')
            t.submit(b"printf test > \"team's notes\"")
            path=t.send(b'cat te'+X+b'l')
            self.assertIn(b'Path',path)
            self.assertIn(b"team'\\''s notes",path)
            t.send(b'\r')
            self.assertIn(b'test\x1b',t.submit())
        self.base.mkdir()
        self.cfg.write_text('''[completions]
git = [{group="subcommand",text="help",help="Local help"}]
''')
        with session(**self.opts) as t:
            menu=t.send(b'git '+X+b'l')
            self.assertIn(b'Local help',menu)
            self.assertNotIn(b'git log',menu)
            t.send(CANCEL+b'\x01\x0b')
            self.assertIn(b'No catalog entries',t.send(b'cat $DATA'+X+b'l'))

    @unittest.skipUnless(Path('/usr/bin/vim').exists(), "Vim unavailable")
    def test_external_draft(self):
        with session(width=140, BAASH_HIGHLIGHT='0', **self.opts) as t:
            t.send(b"echo original\x02\x02"+X+b"o",until=b"F2 return")
            t.send(b"A trash\x1b:BaashCancel\r",until=PROMPT)
            self.assertIn(b"originZal\r\n",t.submit(b"Z"))
            t.send(b"echo initial"+X+b"o",until=b"F2 return")
            t.send(b"A revised\x1b:BaashAccept\r",until=PROMPT)
            self.assertIn(b"echo initial revised",t.send(b"\x0c"))
            self.assertIn(b"test$ echo initial",t.send(b"\x1f\x0c"))
            self.assertIn(b"initial\r\n",t.submit())
            doc=b"cat <<'EOF'\n  two spaces\n\tliteral $HOME\nEOF"
            t.send(b"\x1b[200~"+doc+b"\x1b[201~"+X+b"o",until=b"F2 return")
            t.send(b"2GA!\x1b:BaashAccept\r",until=PROMPT)
            self.assertIn(b"  two spaces!\r\n\tliteral $HOME\r\n",t.submit())

    @unittest.skipUnless(Path('/usr/bin/vim').exists(), "Vim unavailable")
    def test_multiple_line_marks(self):
        with session(width=140,BAASH_HIGHLIGHT='0', **self.opts) as t:
            text=b"echo first\necho second\necho third"
            t.send(b"\x1b[200~"+text+b"\x1b[201~"+X+b"o",until=b"F2 return")
            t.send(b":1BaashMark\r:3BaashMark\r:BaashIndent\r:BaashAccept\r",until=PROMPT)
            view=t.send(b"\x0c")
            self.assertIn(b"test$   echo first",view)
            self.assertIn(b"  echo third",view)
            self.assertNotIn(b"  echo second",view)

    @unittest.skipUnless(Path('/usr/bin/vim').exists(), "Vim unavailable")
    def test_mouse_and_keyboard(self):
        for mouse in [False, True]:
            with session(width=140, BAASH_HIGHLIGHT='0', **self.opts) as t:
                t.send(b"echo ask"+X+b"o",until=b"F2 return")
                if mouse:
                    self.assertIn(b"1006",t.send(b"\x1b[17~"))
                    t.send(b"\x1b[<0;2;1M\x1b[<0;2;1m")
                else:
                    t.send(b"0l")
                t.send(b"rZ:BaashAccept\r",until=PROMPT)
                self.assertIn(b"test$ eZho ask",t.send(b"\x0c"))

    def test_narrow_combining(self):
        for width in [15,80]:
            with session(width=width, NO_COLOR="1", **self.opts) as t:
                raw="猫e\u0301".encode()
                view=t.send(b"\x1b[200~echo "+raw+b"\necho OK\x1b[201~")
                self.assertNotIn(b"\x1b[1;36m",view)
                self.assertIn(raw+b"\r\nOK\r\n", t.send(b"\r",until=raw+b"\r\nOK\r\n"))

    def test_local_plugin_lifecycle(self):
        import hashlib
        src=Path(__file__).resolve().parents[1]/'docs/project-tools.toml'
        def tool(*args,ok=True):
            return self.cli('--plugin',*args,ok=ok)
        old=json.loads(tool('inspect',src))['sha256']
        self.assertEqual(old,hashlib.sha256(src.read_bytes()).hexdigest())
        self.assertFalse(self.base.exists())
        tool('install','tools',src,old)
        active=self.base/'plugins/tools.toml'
        before=active.read_bytes()
        new=self.root/'next.toml'
        new.write_text(src.read_text().replace('psql --version','psql -V'))
        review=json.loads(tool('review','tools',new))
        pin=review['proposed']['sha256']
        self.assertEqual(review['current']['sha256'],old)
        tool('install','../tools',src,old,ok=False)
        tool('update','tools',old,new,old,ok=False)
        tool('update','tools',pin,new,pin,ok=False)
        self.assertEqual(active.read_bytes(),before)
        tool('update','tools',old,new,pin)
        self.assertIn('psql -V',active.read_text())
        tool('remove','tools',old,ok=False)
        tool('remove','tools',pin)
        self.assertFalse(active.exists())
        new.unlink()
        tool('restore','tools',old)
        self.assertEqual(before,active.read_bytes())
        active.write_bytes(before+b'\n')
        self.assertIn(b'Pin mismatch',self.cli('--plugins',ok=False))
        tool('remove','tools',old,ok=False)
        new.write_text("api=1\n")
        other=self.base/'plugins/manual.toml'
        other.write_bytes(new.read_bytes())
        tool('remove','manual',old,ok=False)
        self.assertEqual(other.read_bytes(),new.read_bytes())

    def test_plugin_discovery_no_services(self):
        src=Path(__file__).resolve().parents[1]/'docs/project-tools.toml'
        pin=json.loads(self.cli('--plugin','inspect',src))['sha256']
        self.cli('--plugin','install','tools',src,pin)
        for marker in ['.git','artisan','compose.yaml','nuxt.config.ts','schema.sql']:
            (self.root/marker).touch()
        for exe in ['git','php','docker','npm','psql']:
            runner=self.root/exe
            runner.write_text('#!/bin/sh\n: > invoked\n')
            runner.chmod(0o700)
        proc=subprocess.run([SHELL,'--project-json'],env=dict(HOME=str(self.root),
                            PATH=str(self.root),**self.opts),cwd=self.root,capture_output=True,check=True)
        cmds=[i['command'] for i in json.loads(proc.stdout)['items']]
        for cmd in ['git status --short --branch','php artisan route:list --except-vendor',
                    'docker compose config --profiles','npm run typecheck','psql --version']:
            self.assertIn(cmd,cmds)
        self.assertFalse((self.root/'invoked').exists())

    def test_runbook_plan(self):
        plan=self.root/'flow.toml'
        plan.write_text('''api=1
requires=["BAASH_TRIAL_VAR"]
[parameters]
limit="int"
ready="bool"
message="string"
[[steps]]
name="prepare"
cwd="."
argv=["/usr/bin/touch","started"]
[[steps]]
name="report"
cwd="."
argv=["/usr/bin/printf","%s|%s|%s","{limit}","{ready}","{message}"]
''')
        args=['limit=004','ready=true','message=two words $(touch BAD)']
        preview=json.loads(self.cli('--runbook','plan',plan,*args))
        marker=self.root/'started'
        self.assertEqual(preview['missing'],["BAASH_TRIAL_VAR"])
        self.assertEqual(preview['steps'][1]['argv'][2:],["4","true","two words $(touch BAD)"])
        pin=preview['sha256']
        self.assertIn(b'No steps ran',self.cli('--runbook','run',plan,pin,*args,ok=False))
        self.assertIn(b'Expected an integer',self.cli('--runbook','plan',plan,'limit=x',*args[1:],ok=False))
        self.opts['BAASH_TRIAL_VAR']='never-echo-env'
        self.assertIn(b'Plan changed', self.cli('--runbook','run',plan,pin,'limit=2',*args[1:],ok=False))
        self.assertFalse(marker.exists())
        out=self.cli('--runbook','run',plan,pin,*args)
        self.assertIn(b'4|true|two words $(touch BAD)',out)
        self.assertNotIn(b'never-echo-env',out)
        self.assertTrue(marker.exists())
        self.assertFalse((self.root/'BAD').exists())

    def test_runbook_retry(self):
        plan=self.root/'retry.toml'
        plan.write_text('''api=1
[[steps]]
name="prerequisite"
cwd="."
argv=["/bin/sh","-c","test -f ready"]
[[steps]]
name="next"
cwd="."
argv=["/usr/bin/touch","done"]
''')
        pin=json.loads(self.cli('--runbook','plan',plan))['sha256']
        args=['--runbook','run',str(plan),pin]
        out=self.cli(*args,ok=False)
        self.assertIn(b'"status":1',out)
        self.assertFalse((self.root/'done').exists())
        with session(**self.opts) as t:
            cmd=' '.join([SHELL,*args,'--ask-retry']).encode()
            t.send(cmd+b'\r',until=b'Type retry')
            self.assertFalse((self.root/'done').exists())
            (self.root/'ready').touch()
            out=t.send(b'retry\r',until=PROMPT)
            self.assertIn(b'"attempt":2',out)
            self.assertTrue((self.root/'done').exists())

    def test_runbook_report(self):
        plan=Path(__file__).resolve().parents[1]/'examples/script/report.toml'
        (self.root/'baash').symlink_to(SHELL)
        self.opts['PATH']=str(self.root)+':/usr/bin:/bin'
        pin=json.loads(self.cli('--runbook','plan',plan,'inventory=inventory.json'))['sha256']
        self.assertIn(b'nightly backup.tar',self.cli('--runbook','run',plan,pin,'inventory=inventory.json'))
        self.assertIn(b'relative path',self.cli('--runbook','plan',plan,'inventory=../other',ok=False))

    def test_bookmarks(self):
        self.base.mkdir()
        target=self.root/"team's files $HOME"
        target.mkdir()
        self.cfg.write_text('[bookmarks]\napi='+json.dumps(str(target))+
                            '\nretired="/does/not/exist/trial"\n')
        with session(width=max(150,len(os.fsencode(target))+96),**self.opts) as t:
            self.assertIn(b'Skipped 1 unavailable',t.send(b'echo preserved'+X+b'k'))
            self.assertIn(b'preserved\r\n',t.submit(CANCEL))
            self.assertIn(b'Directories', t.send(X+b'k'))
            t.send(b'api\r')
            t.submit()
            self.assertIn(os.fsencode(target)+b'\r\n',t.submit(b'pwd'))
            self.assertIn(b'Back', t.send(X+b'-'))
            t.send(b'\r')
            t.submit()
            self.assertIn(b'Forward', t.send(X+b'+'))
            t.send(b'\r')
            t.submit()
            self.assertIn(os.fsencode(target)+b'\r\n',t.submit(b'pwd'))
        with session('--private', **self.opts) as t:
            self.assertNotIn(b'team',t.send(X+b'k'))

    def test_directory_failure(self):
        with session(width=160,**self.opts) as t:
            a,b,c=[self.root/x for x in ['one','two','three']]
            for folder in (a,b,c):
                folder.mkdir()
                t.submit(b'cd '+os.fsencode(folder))
            b.rmdir()
            view=t.send(X+b'-')
            self.assertIn(b'Skipped 1 unavailable',view)
            self.assertNotIn(os.fsencode(b),view)
            self.assertIn(os.fsencode(a),view)
            t.send(b'\r')
            a.rmdir()
            self.assertIn(b'No such file',t.submit())
            self.assertIn(os.fsencode(c)+b'\r\n',t.submit(b'pwd'))
            self.assertIn(b'No available directories',t.send(X+b'+'))

    def test_directory_priority(self):
        with session(**self.opts) as t:
            t.submit(b'echo local')
            t.submit(b'cd /')
            t.submit(b'echo later')
            t.submit(b'cd -')
            self.assertIn(HINT+b'ocal', t.send(b'echo l'))

    def test_cache_invalidation(self):
        with session(**self.opts) as t:
            t.submit(b'echo gone')
            t.submit(b'history -c')
            self.assertNotIn(HINT, t.send(b'echo g'))
            self.assertNotIn(b'echo gone', t.send(b'\x15\x12'))

    def test_local_recall(self):
        with session(**self.opts) as t:
            t.submit(b'echo home')
            t.submit(b'cd /')
            t.submit(b'echo root')
            result = t.send(X+b'd')
            self.assertIn(b'echo root', result)
            self.assertNotIn(b'echo home', result)

    def test_unicode_preview_and_filter(self):
        line = 'echo '+('猫'*30)
        with session(width=36, history=(line+'\n').encode(), **self.opts) as t:
            self.assertIn(b'...', t.send(b'\x12'))
            self.assertNotIn(PROMPT, t.send(b'\r'))
            self.assertIn(('猫'*30+'\r\n').encode(), t.submit())

    @unittest.skipUnless(Path('/usr/bin/zoxide').exists() and
                         Path('/usr/share/bash-completion/bash_completion').exists(),
                         'requires Ubuntu bash-completion and zoxide')
    def test_ubuntu_prompt(self):
        with session(**self.opts) as t:
            t.submit(b'source /usr/share/bash-completion/bash_completion')
            t.submit(b'eval "$(zoxide init bash)"')
            t.submit(b'cd /tmp')
            result = t.submit(b'echo BAASH')
            self.assertNotIn(b'__zoxide_hook', result)
            t.submit(b'false | true')
            self.assertIn(b'1 | 0', t.send(X+b'i'))
            result = t.send(CANCEL+b'echo /usr/\t\t')
            self.assertIn(b'Matches', result)
            self.assertNotIn(b'paths+=', result)

    def test_parsed_stages(self):
        with session(width=100) as t:
            t.submit(b"alias nope=false")
            t.submit(b"fail() { return 7; }")
            t.submit(b"set -o pipefail")
            for cmd, expected in [
                (b"nope | true", (b"1. false", b"exit 1", b"pipefail on", b"typed nope")),
                (b"fail | cat", (b"function fail", b"[7 | 0]   exit 7")),
                (b"{ false; } | (exit 4) | cat", (b"[1 | 4 | 0]   exit 4", b"1. group", b"2. subshell")),
                (b'echo "$(echo A | cat)" | cat', (b"[0 | 0]", b"1. echo", b"2. cat")),
                (b"true; false | cat", (b"Stage mapping unknown",)),
            ]:
                t.submit(cmd)
                output = t.send(X+b"i")
                for piece in expected:
                    self.assertIn(piece, output)
                t.send(CANCEL)
            t.send(b"sleep 15 | cat\r")
            t.send(b"\x03", until=PROMPT)
            out = t.send(X+b"i")
            self.assertIn(b"exit 130", out)
            self.assertIn(b"interrupted", out)

    def test_argument_edit(self):
        with session(width=150, BAASH_HIGHLIGHT='0') as t:
            nested = b'"$(printf %s "$(echo inside)")"'
            prefix = b"printf '<%s>\\n' ''  "
            line = prefix + nested
            self.assertIn(prefix+nested+b" "+nested,t.send(line+X+b"u\x0c"))
            self.assertIn(line,t.send(b"\x1f\x0c"))
            self.assertIn(b"printf '<%s>\\n' "+nested+b"  ''",t.send(X+b"<\x0c"))
            self.assertIn(line,t.send(X+b">\x0c"))
            self.assertIn(b"<>\r\n<inside>\r\n", t.submit())
            self.assertIn(b"echo 'two words'",t.send(b"echo two\\ words"+X+b"q\x0c"))
            self.assertIn(b'echo "two words"',t.send(X+b"q\x0c"))
            self.assertIn(b"echo two\\ words",t.send(X+b"q\x0c"))
            self.assertIn(b"two words\r\n",t.submit())
            self.assertIn(b'echo ""',t.send(b"echo ''"+X+b"q\x0c"))
            self.assertIn(b"echo ''",t.send(X+b"q\x0c"))
            t.submit()
            self.assertIn(b'Zwc',t.send(b"echo 'a|b' | wc -l"+X+b"{Z\x0c"))
            self.assertIn(b'QZwc',t.send(b"\x01"+X+b"}Q\x0c"))

    def test_argument_reject_and_mark(self):
        with session(width=130, BAASH_HIGHLIGHT='0') as t:
            for cmd, key, why in [(b"echo > file",b"u",b"Ambiguous"),
                                  (b"echo $(touch sentinel)",b"q",b"literal argument"),
                                  (b"echo 'unfinished",b"u",b"Finish"),
                                  (b"echo *.txt",b"q",b"literal argument"),
                                  (b"echo only",b"<",b"No adjacent")]:
                out=t.send(cmd+X+key+b"\x0c")
                self.assertIn(why,out)
                self.assertIn(cmd,out)
                t.send(b"\x01\x0b")
            self.assertIn(b"untouched\r\n",t.submit(b"test ! -e sentinel && echo untouched"))
            # Exchange point and mark, then kill the selected suffix.
            self.assertIn(b"echo keep end", t.send(b"echo keep 'two words'"+X+b"m\x18\x18\x0bend\x0c"))
        with session(inputrc=b'"\\C-xq": "echo custom"\n') as t:
            self.assertIn(b"custom\r\n",t.submit(X+b"q"))

    def test_move_stage(self):
        with session(width=110) as t:
            cmd = "echo '猫|a' | grep x | cat".encode()
            t.submit(cmd)
            jump = X+b","
            t.send(b"\x10"+jump+jump+jump+X+b".")
            line = t.send(b"Z\x0c")
            self.assertIn(b"Zgrep", line)
            self.assertIn(b"ZQgrep", t.send(jump+b"Q\x0c"))
            t.send(b"\x01\x0b")
            t.submit(b'echo "$(echo A | cat)" | cat')
            self.assertIn(b'catZ', t.send(b"\x10"+jump+b"Z\x0c"))

    def test_scopes_and_refresh(self):
        self.init()
        self.base.joinpath('package.json').write_text('{}')
        self.root.joinpath('.git').mkdir()
        with session(**self.opts) as a, session(**self.opts) as b:
            for t in (a, b):
                t.submit(b'cd ' + os.fsencode(self.base))
            a.submit(b'echo needle-local')
            b.submit(b'echo needle-remote')
            a.send(b'echo parked\x12needle')
            for title in [b'Session', b'Directory', b'Package', b'Repository', b'History']:
                out = a.send(b'\x14')
                self.assertIn(title, out)
                self.assertIn(b'/needle', out)
                if title == b'Session':
                    self.assertNotIn(b'needle-remote', out)
                else:
                    self.assertIn(b'needle-remote', out)
            b.submit(b'echo needle-new')
            self.assertIn(b'needle-new', a.send(b'\x19'))
            self.assertNotIn(PROMPT, a.send(b'\r'))
            self.assertIn(b'needle-local\r\n', a.submit())

    def test_concurrent_writers(self):
        self.init()
        with session(**self.opts) as a, session(**self.opts) as b:
            for i in range(8):
                cmd = str(i).encode()
                os.write(a.fd, b'echo left-' + cmd + b'\r')
                os.write(b.fd, b'echo right-' + cmd + b'\r')
                a.send(until=PROMPT)
                b.send(until=PROMPT)
            a.submit(b'echo done-left')
            b.submit(b'echo done-right')
            rows = self.rows()
            self.assertEqual(len(set(r[5] for r in rows)), 2)
            self.assertLessEqual(len(rows), 18)
            self.assertIn('echo done-left', [r[0] for r in rows])
            self.assertIn('echo done-right', [r[0] for r in rows])

    def test_draft_stack(self):
        self.init()
        with session(**self.opts) as t:
            t.send(b"echo ac\x02"+X+b"[")
            t.send(b"echo two"+X+b"[")
            self.assertIn(b"lookup\r\n", t.submit(b"echo lookup"))
            t.send(b"echo busy"+X+b"]")
            self.assertIn(b"busy\r\n", t.submit())
            self.assertNotIn(PROMPT, t.send(X+b"]"))
            self.assertIn(b"two\r\n", t.submit())
            t.send(X+b"]")
            self.assertIn(b"abc\r\n", t.submit(b"b"))
            t.send(b"echo parked"+X+b"[")
            self.assertNotIn(b"parked", t.submit(b"history"))
            t.send(X+b"]"+b"\x1f")
            self.assertIn(b"clean\r\n", t.submit(b"echo clean"))
        self.assertNotIn("echo parked", [r[0] for r in self.rows()])
        with session(**self.opts) as t:
            self.assertNotIn(b"parked", t.send(X+b"]"))

    def test_draft_mark(self):
        with session() as t:
            t.send(b"echo ac\x02\x00\x05\x18\x18")
            t.send(X+b"[")
            t.submit(b"true")
            t.send(X+b"]")
            self.assertIn(b"acZ\r\n", t.submit(b"\x18\x18Z"))

    def test_argument_editing(self):
        with session(**self.opts) as t:
            self.assertIn(b'two one\r\n', t.submit(b'echo one two'+X+b't'))
            self.assertIn(b'one pre-two\r\n', t.submit(b'echo one two'+X+b'bpre-'))


if __name__ == '__main__':
    unittest.main(verbosity=2)
