#!/usr/bin/env python3
"""Pause disposable lookup workers and exercise cancellation."""
# SPDX-License-Identifier: GPL-3.0-or-later
import contextlib
import fcntl
import sys
import os
from pathlib import Path
import signal
import tempfile
import termios
import time
import unittest
from test import session, PROMPT


@contextlib.contextmanager
def blocked(path):
    old = signal.pthread_sigmask(signal.SIG_BLOCK, {signal.SIGIO})
    try:
        with path.open("r+") as f:
            fcntl.fcntl(f, fcntl.F_SETLEASE, fcntl.F_WRLCK)
            yield
    finally:
        signal.sigtimedwait({signal.SIGIO}, 0)
        signal.pthread_sigmask(signal.SIG_SETMASK, old)


class Workers(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.file = self.root / "package.json"
        self.file.write_text('{"scripts":{"before":"true"}}')
        (self.root / ".git").mkdir()
        self.head = self.root / ".git" / "HEAD"
        self.head.write_text("ref: refs/heads/test\n")

        # Give the scheduler time to see the isolated process, even on
        # a warm filesystem. Stop just this shell's own lookup child.
        (self.root / "artisan").touch()
        tests = self.root / "tests"
        tests.mkdir()
        for i in range(1024):
            (tests / f"Sample{i}Test.php").touch()
        for item in tests.iterdir():
            os.utime(item, (1, 1))

    def lookup(self, t):
        children = Path(f"/proc/{t.pid}/task/{t.pid}/children")
        if sys.platform == "darwin":
            import ctypes
            proc = ctypes.CDLL("/usr/lib/libproc.dylib")
            buf = (ctypes.c_int * 8)()
        os.write(t.fd, b"\x18p")
        deadline = time.monotonic() + 1
        while time.monotonic() < deadline:
            if sys.platform == "darwin":
                # This disposable shell has no other jobs. Resolve only
                # direct children, with no external ps launch in the loop.
                count = proc.proc_listchildpids(t.pid, buf, ctypes.sizeof(buf))
                if count > 0 and buf[0] > 1:
                    os.kill(buf[0], signal.SIGSTOP)
                    return
                continue
            kids = children.read_text().split()
            if kids:
                pid = int(kids[0])
                with open(f"/proc/{pid}/comm") as f:
                    self.assertEqual(f.read(), Path(f"/proc/{t.pid}/comm").read_text())
                os.kill(pid, signal.SIGSTOP)
                return
        self.fail("worker did not start")

    def test_edit_and_retry(self):
        with session() as t:
            t.submit(b"cd " + os.fsencode(self.root))
            t.submit(b"trap 'echo UNEXPECTED_CHILD' CHLD")
            t.send(b"echo draft")
            self.lookup(t)
            start = time.monotonic()
            data = t.send(b"Z", until=b"Z")
            self.assertLess(time.monotonic() - start, .15)
            self.assertNotIn(b"UNEXPECTED_CHILD", data)
            self.lookup(t)
            self.assertNotIn(PROMPT, t.send(b"\r"))
            self.file.write_text('{"scripts":{"after":"true"}}')
            (self.root / "artisan").unlink()
            menu = t.send(b"\x18p")
            self.assertIn(b"npm run after", menu)
            self.assertNotIn(b"before", menu)
            out = t.submit(b"\x07")
            self.assertIn(b"draftZ\r\n", out)
            self.assertNotIn(b"UNEXPECTED_CHILD", out)
            self.assertIn(b"status=17", t.submit(b"trap - CHLD; (exit 17) & wait $!; echo status=$?"))

    def test_resize(self):
        with session() as t:
            t.submit(b"cd " + os.fsencode(self.root))
            t.send(b"echo kept")
            self.lookup(t)
            termios.tcsetwinsize(t.fd, (12, 44))
            time.sleep(.02)
            self.assertIn(b"keptQ\r\n", t.send(b"\x07") + t.submit(b"Q"))

    def test_timeout(self):
        with session() as t:
            t.submit(b"cd " + os.fsencode(self.root))
            self.lookup(t)
            t.send(until=b"Lookup unavailable")
            self.assertIn(b"alive\r\n", t.submit(b"\x07echo alive"))

    @unittest.skipUnless(sys.platform == "linux" and hasattr(fcntl, "F_SETLEASE"), "Linux file lease")
    def test_git_deadline(self):
        config = self.root / "baash"
        config.mkdir(mode=0o700)
        (config / "config.toml").write_text("history=true\n")
        with session(XDG_CONFIG_HOME=str(self.root), XDG_DATA_HOME=str(self.root)) as t:
            with blocked(self.head):
                start = time.monotonic()
                t.submit(b"cd " + os.fsencode(self.root))
                self.assertIsNotNone(signal.sigtimedwait({signal.SIGIO}, .1))
                self.assertLess(time.monotonic() - start, .15)
                self.assertIn(b"ok\r\n", t.submit(b"echo ok"))


if __name__ == "__main__":
    unittest.main(verbosity=2)
