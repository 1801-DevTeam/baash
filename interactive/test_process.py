#!/usr/bin/env python3
"""Exercise Script argv boundaries, direct child lifecycle and byte pipes."""
# SPDX-License-Identifier: GPL-3.0-or-later
import json
import os
from pathlib import Path
import signal
import subprocess
import time
import unittest
import test_script


class Process(unittest.TestCase):
    setUp = test_script.Script.setUp
    invoke = test_script.Script.invoke
    script = test_script.Script.script

    def test_exact_arguments(self):
        src = r'''let args = ["", "a b", "line\nbreak", "*", "$HOME", "--option", "'quote'"]
let result = capture("printf", '<%s>\n', ...args, path("new folder/log"))
write_stdout(result.stdout)'''
        self.assertEqual(self.script(src),
                         b"<>\n<a b>\n<line\nbreak>\n<*>\n<$HOME>\n<--option>\n<'quote'>\n<new folder/log>\n")
        self.assertEqual(self.script(r'''let r = capture("printf", 'hi\0x\n')
write_stdout(r.stdout)'''), b"hi\0x\n")
        self.assertIn(b"NUL", self.script('capture("printf", read_stdin())', data=b"a\0b", status=1))
        self.assertIn(b"B2201", self.script(r'''print(text.decode(capture("printf", '\377').stdout))''', status=1))

    def test_no_action(self):
        self.script('run("touch", "marker")', mode="check")
        self.script('run("touch", "marker")\ncapture("cat", timeout: 1B)', status=2)
        self.script('let inert = cmd("touch", "marker")')
        self.assertFalse((self.root / "marker").exists())
        self.script('cmd("touch", "marker")', status=2)
        self.script('run("echo", 3)', status=2)
        self.script('capture("cat", accept: [0], accept: [1])', status=2)

        self.script('cmd("cat") | cmd(...["echo"])', status=2)
        self.script('run("true", accept: [1])', status=1)

    def test_pipeline(self):
        failed = '''let spec = cmd("printf", "data") | cmd("sh", "-c", "cat >/dev/null; exit 17") | cmd("cat")
let output = capture(spec)
print("unreachable")'''
        err = json.loads(self.script(failed, machine=True, status=17))
        self.assertEqual((err["stage"], err["stages"]), (2, [0, 17, 0]))
        self.assertEqual(self.script('''let p = cmd("printf", "data") | cmd("grep", "nomatch", accept: [0, 1]) | cmd("cat")
let result = capture(p)
json.write(result.stages)'''), b"[0,1,0]\n")
        self.assertEqual(self.script('''let out = run("printf", "bytes")
print(out.code)'''), b"bytes0\n")
        self.assertEqual(self.script('''let r = capture("sh", "-c", "exit 4", accept: [4])
print(r.code)'''), b"4\n")
        self.assertIn(b"Stage 2", self.script('capture(cmd("sleep", "10") | cmd("missing-xyz-baash"))', status=127))
        self.job.chmod(0o600)
        self.assertIn(b"Stage 1", self.script('run("./job.baax")', status=126))

    def test_pressure(self):
        code = '''let src = cmd("python3", "-c", "import sys; sys.stderr.write('e'*300000); sys.stdout.write('a'*300000)")
let out = capture(src | cmd("wc", "-c"), timeout: 4s)
write_stdout(out.stdout)
write_stdout(out.errors[0])'''
        self.assertEqual(self.script(code), b"300000\n" + b"e"*300000)
        for fd in ("stderr", "stdout"):
            self.assertIn(b"B2301", self.script(
                f'''capture("python3", "-c", "import sys; sys.{fd}.write('a'*9000000)")''', status=1))

    def test_cwd_env(self):
        (self.root / "some path").mkdir()
        self.assertEqual(self.script('''let result = capture("printenv", "LABEL", cwd: path("some path"), env: {LABEL: "a b"})
print(text.decode(result.stdout))
print(env.get("LABEL") ?? "unset")'''), b"a b\n\nunset\n")

    def test_recovery(self):
        src = """try {
    capture("missing-xyz-baash")
} catch err {
    if err.kind != ErrorKind.NotFound { throw err }
    print(err.status ?? 0)
}
let r = capture("grep", "absent", "/dev/null", accept: [0, 1])
print(r.code)
try {
    read_text(".")
} catch err {
    if err.kind != ErrorKind.Io { throw err }
    print(err.code)
}"""
        self.assertEqual(self.script(src), b"127\n1\nB2201\n")
        err = json.loads(self.script("""try {
    capture("sh", "-c", "exit 130")
} catch err {
    if err.kind == ErrorKind.Exit { throw err }
}""", status=130, machine=True))
        self.assertEqual((err["span"]["line"], err["kind"]), (2, "Exit"))
        for bad in ['throw "oops"', 'defer 1', 'defer cmd("touch", "marker")',
                    'try {} catch err { print(err.missing) }',
                    'try {} catch err { print(err.kind == "Io") }']:
            self.script('run("touch", "marker")\n'+bad, status=2)
            self.assertFalse((self.root / "marker").exists())

    def test_cleanup(self):
        src = """defer print("end")
for i in [1,2,3] {
    defer print(i)
    if i == 1 { continue }
    break
}
try {
    let a = "released"
    defer print(a)
    defer print("first")
    read_text("absent")
} catch e {
    let a = "caught"
    print(a)
}"""
        self.assertEqual(self.script(src), b"1\n2\nfirst\nreleased\ncaught\nend\n")
        err = json.loads(self.script("""defer run("touch", "done")
defer run("sh", "-c", "exit 4")
run("sh", "-c", "exit 7")""", status=7, machine=True))
        self.assertEqual(err["cleanup"][0][2], 4)
        self.assertTrue((self.root / "done").exists())
        self.script('defer run("false")', status=1)

    def test_interrupt_and_timeout(self):
        for interrupt in (True, False):
            with self.subTest(interrupt=interrupt):
                marker = self.root / "pid"
                marker.unlink(missing_ok=True)
                timeout = "5s" if interrupt else "200ms"
                done = self.root / "done"
                done.unlink(missing_ok=True)
                self.job.write_text(f'''defer run("touch", "done")
try {{ capture("sh", "-c", "echo $$ >pid; exec sleep 15", timeout: {timeout}) }} catch err {{
    if err.kind == ErrorKind.Cancelled {{ print("caught") }}
    throw err
}}''')
                with subprocess.Popen([test_script.SHELL, "--script", "run", self.job],
                                      cwd=self.root, env=self.env, stdout=subprocess.PIPE,
                                      stderr=subprocess.PIPE) as proc:
                    deadline = time.monotonic() + 2
                    while not (marker.exists() and marker.stat().st_size) and time.monotonic() < deadline:
                        time.sleep(.005)
                    child = int(marker.read_text())
                    if interrupt:
                        proc.send_signal(signal.SIGINT)
                    out, err = proc.communicate(timeout=3)
                    self.assertEqual(proc.returncode, 130 if interrupt else 124, err)
                    self.assertTrue(done.exists())
                    self.assertEqual(out, b"")
                    self.assertNotIn(b"exec sleep", err)
                    with self.assertRaises(ProcessLookupError):
                        os.kill(child, 0)


if __name__ == "__main__":
    unittest.main(verbosity=2)
