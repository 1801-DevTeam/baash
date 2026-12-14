#!/usr/bin/env python3
"""Real, local Git fixtures with a linked checkout and sibling packages."""
# SPDX-License-Identifier: GPL-3.0-or-later
import json
import os
from pathlib import Path
import sqlite3
from contextlib import closing
import subprocess
import tempfile
import unittest
from test import SHELL, session


class Projects(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.home = Path(tmp.name).resolve()
        self.opts = dict(XDG_CONFIG_HOME=tmp.name, XDG_DATA_HOME=tmp.name)
        self.env = dict(self.opts, HOME=tmp.name, PATH="/usr/bin:/bin", GIT_CONFIG_NOSYSTEM="1")
        self.repo = self.home / "repo"
        self.repo.mkdir()
        self.git("init", "-q", "-b", "main")
        for pkg in ("api", "other"):
            root = self.repo / "packages" / pkg
            (root / "tests").mkdir(parents=True)
            (root / "artisan").write_text("<?php exit(1);")
            (root / "package.json").write_text('{"scripts":{"test":"touch BAD"}}')
            (root / "tests/OldTest.php").write_text("first fixture\n")
            (root / "tests/SecondTest.php").write_text("second fixture\n")
        self.git("add", "packages")
        self.git("-c", "user.name=fixture", "-c", "user.email=fixture@example.invalid",
                 "commit", "-qm", "base")
        self.link = self.home / "linked checkout"
        self.git("worktree", "add", "-qb", "feature/check", str(self.link))
        self.pkg = self.link / "packages/api"
        self.sub = self.pkg / "src"
        self.sub.mkdir()
        self.old = self.pkg / "tests/OldTest.php"

    def git(self, *args, cwd=None):
        subprocess.run(["git", *args], cwd=cwd or self.repo, env=self.env, check=True, timeout=5)

    def cli(self, flag, cwd=None):
        return subprocess.check_output([SHELL, flag], cwd=cwd or self.sub, env=self.env, timeout=5)

    def info(self, cwd=None):
        return json.loads(self.cli("--project-json", cwd))

    def test_roots_and_metadata(self):
        data = self.info()
        self.assertEqual((data["root"], data["repository"], data["package"], data["branch"]),
                         (str(self.link), str(self.link), str(self.pkg), "feature/check"))
        self.assertNotIn("Test.php", str(data))
        self.assertIn("npm run test", str(data))
        self.assertFalse((self.pkg / "BAD").exists())
        (self.pkg / "package.json").write_text('{"scripts":{"lint":"exit 1"}}')
        (self.pkg / "pnpm-lock.yaml").touch()
        data = self.info()
        self.assertIn("pnpm run lint", str(data))
        self.assertNotIn("npm run test", str(data))
        self.assertIsNone(self.info(self.home)["repository"])

    def test_target_context(self):
        self.env.update(BAASH_TARGET="production", SSH_CONNECTION="private-connection",
                        VIRTUAL_ENV="/unprinted/location/active", container="private-container",
                        NO_COLOR="1")
        text = self.cli("--context")
        for expected in [b"Local host", b"SSH (SSH_CONNECTION)", b"possible", b"active",
                         b"PRODUCTION", b"linked", b"feature/check", b"Git HEAD"]:
            self.assertIn(expected, text)
        for hidden in [b"private-", b"unprinted", b"\x1b"]:
            self.assertNotIn(hidden, text)
        self.env.update(BAASH_TARGET="bad\x1b[34m", VIRTUAL_ENV="/bad/\x1b[34m")
        self.env.pop("SSH_CONNECTION")
        text = self.cli("--context", self.home)
        self.assertIn(b"Connection   unknown", text)
        self.assertIn(b"Target label   unknown", text)
        self.assertNotIn(b"\x1b", text)

    def test_git_changes(self):
        self.old.write_text("changed fixture\n")
        self.assertEqual(self.info()["items"][0]["reason"], "Unstaged test")
        self.git("add", "tests/OldTest.php", cwd=self.pkg)
        self.assertEqual(self.info()["items"][0]["reason"], "Staged test")
        self.git("mv", "tests/SecondTest.php", "tests/RenamedTest.php", cwd=self.pkg)
        (self.pkg / "tests/NewTest.php").touch()
        (self.pkg / "tests/LinkTest.php").symlink_to(self.old)
        (self.pkg / "tests/unsafe;echoXTest.php").touch()
        data = self.info()
        self.assertIn("Renamed test", str(data))
        self.assertIn("Untracked test", str(data))
        for bad in ("SecondTest", "LinkTest", "unsafe;"):
            self.assertNotIn(bad, str(data))
        self.old.unlink()
        self.assertNotIn("OldTest", str(self.info()))

    def test_timeline_summary(self):
        self.cli("--init")
        with session(**self.opts) as shell:
            shell.submit(b"true")
        path = self.home / "baash/history.sqlite3"
        self.assertTrue(path.exists())
        with closing(sqlite3.connect(path)) as db, db:
            rows = [
                ("bash build.sh", str(self.pkg), "main", 0, 5, 100),
                ("bash build.sh", str(self.pkg), "main", 0, 10, 104),
                ("bash build.sh", str(self.pkg), "test", 1, 45, 109),
                ("bash build.sh", str(self.sub), "", 3, 400, 110),
                ("bash $BUILD", str(self.pkg), "", 0, 1, 111),
                ("echo ignored", str(self.pkg / "deleted"), "", 0, 1, 112),
                ("echo password=hidden", str(self.pkg), "", 0, 1, 113),
            ]
            db.executemany("INSERT INTO commands(command,cwd,branch,status,elapsed_ms,started,session,pipeline) VALUES (?,?,?,?,?,?,'fixture','')", rows)
        out = self.cli("--timeline")
        self.assertIn(b"3 runs, 1 failed, median 10.0ms, mean 20.0ms, last success 104", out)
        self.assertIn(b"last success unknown", out)
        self.assertIn(b"STALE directory", out)
        self.assertIn(b"STALE file", out)
        self.assertIn(b"branch unknown  target unknown", out)
        self.assertNotIn(b"hidden", out)
        (self.pkg / "build.sh").write_text("touch should_not_run")
        self.assertIn(b"target file present", self.cli("--timeline"))
        self.assertFalse((self.pkg / "should_not_run").exists())

    def test_reviewed_override(self):
        self.old.write_text("changed fixture")
        override = f'[[test_overrides]]\npackage = "{self.pkg}"\ncommand = "make team-test"\n'
        (self.pkg / "config.toml").write_text(override)
        self.assertNotIn("team-test", str(self.info()))
        cfg = self.home / "baash"
        cfg.mkdir(exist_ok=True)
        (cfg / "config.toml").write_text(override)
        data = self.info()["items"]
        self.assertIn("make team-test", data[0]["command"])
        self.assertNotIn("OldTest.php", str(data))
        self.assertIn("php artisan test", str(data))
        self.assertNotIn("team-test", str(self.info(self.link / "packages/other")))

    def test_outcome_scope_and_reset(self):
        self.cli("--init")
        self.old.write_text("changed fixture\n")
        cmd = "php artisan test tests/OldTest.php"
        other = self.link / "packages/other"
        (other / "tests/OldTest.php").write_text("changed fixture\n")
        with session(**self.opts) as first, session(**self.opts) as second:
            first.submit(b"cd '" + os.fsencode(self.pkg) + b"'")
            second.submit(b"cd '" + os.fsencode(self.sub) + b"'")
            first.submit(b"php() { return 1; }")
            first.submit(cmd.encode())
            self.assertIn("1 failed", str(self.info()))
            self.assertNotIn("failed", str(self.info(other)))
            self.assertIn(b"OldTest.php", second.send(b"\x18j"))
            second.send(b"\x07")
            self.cli("--reset-ranking")
            self.assertNotIn("failed", str(self.info()))
            self.assertIn(cmd.encode(), self.cli("--timeline"))
            first.submit(b"php() { return 0; }")
            first.submit(cmd.encode())
            self.assertIn("1 ok", str(self.info()))
            self.old.rename(self.pkg / "tests/ChangedTest.php")
            self.assertIn(b"STALE", second.send(b"\x18j"))
            self.assertNotIn("OldTest.php", str(self.info()))

    def test_timeline_evidence(self):
        self.cli("--init")
        tools = self.home / "bin"
        tools.mkdir()
        runtime = tools / "node"
        runtime.write_text("#!/bin/sh\nexit 0\n")
        runtime.chmod(0o700)
        path = f"{tools}:/usr/bin:/bin"
        self.env["PATH"] = path
        manifest = self.pkg / "package.json"
        with session(PATH=path, **self.opts) as term:
            term.submit(b"cd '" + os.fsencode(self.pkg) + b"'")
            term.submit(b"node demo.js")
        text = self.cli("--timeline")
        self.assertIn(b"PATH candidate node same metadata", text)
        self.assertIn(b"cwd package.json same metadata", text)
        runtime.write_text("#!/bin/sh\ntouch BAD\n")
        manifest.write_text("config-content-must-stay-local")
        text = self.cli("--timeline")
        self.assertIn(b"PATH candidate node changed", text)
        self.assertIn(b"cwd package.json changed", text)
        self.assertNotIn(b"content-must", text)
        self.assertFalse((self.sub / "BAD").exists())
        manifest.unlink()
        self.assertIn(b"cwd package.json missing", self.cli("--timeline"))
        manifest.symlink_to(self.old)
        self.assertIn(b"cwd package.json unknown", self.cli("--timeline"))
        with closing(sqlite3.connect(self.home / "baash/history.sqlite3")) as db, db:
            row_id, evidence = db.execute("SELECT command_id,evidence FROM command_context").fetchone()
            self.assertNotIn(str(tools), evidence)
            self.assertNotIn("scripts", evidence)
            db.execute("DELETE FROM commands WHERE id=?", [row_id])
            self.assertEqual(db.execute("SELECT count(*) FROM command_context").fetchone()[0], 0)

    def test_container_evidence(self):
        self.cli("--init")
        with session(**self.opts) as term:
            term.submit(b"true")
        tools = self.home / "bin"
        tools.mkdir()
        for engine in ("docker", "podman"):
            exe = tools / engine
            exe.write_text("#!/bin/sh\ntouch BAD\n")
            exe.chmod(0o700)
        self.env["PATH"] = f"{tools}:/usr/bin:/bin"
        with closing(sqlite3.connect(self.home / "baash/history.sqlite3")) as db, db:
            db.executemany("INSERT INTO commands(command,cwd,branch,status,elapsed_ms,started,session,pipeline) VALUES (?,?,'main',?,5,101,'fixture','')", [
                ("docker logs web", str(self.pkg), 0),
                ("podman logs web", str(self.pkg), 0),
                ("docker logs web", str(self.sub), 0),
                ("docker rm web", str(self.pkg), 0),
                ("podman rm web", str(self.pkg), 1),
                ("docker rm $name", str(self.sub), 0),
                ("docker rm web || true", str(self.sub), 0),
            ])
        text = self.cli("--timeline")
        self.assertEqual(text.count(b"possibly STALE container"), 1)
        self.assertEqual(text.count(b"STALE?"), 1)
        self.assertIn(b"live state unknown", text)
        self.assertFalse((self.sub / "BAD").exists())


if __name__ == "__main__":
    unittest.main(verbosity=2)
