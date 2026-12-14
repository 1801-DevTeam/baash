#!/usr/bin/env python3
"""Exercise Script argv boundaries, direct child lifecycle and byte pipes."""
# SPDX-License-Identifier: GPL-3.0-or-later
import json
import os
from pathlib import Path
import signal
import sys
import subprocess
import time
import unittest
import test_script


class Process(unittest.TestCase):
    setUp = test_script.Script.setUp
    invoke = test_script.Script.invoke
    script = test_script.Script.script

    def test_unterminated_bytes(self):
        write = 'write_stdout(capture("printf", "left").stdout)'
        self.assertEqual(self.script(write), b"left")
        self.assertEqual(self.script(write + '\nrun("printf", "right")'), b"leftright")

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

    @staticmethod
    def python_fixture(source):
        # /usr/bin/python3 on macOS adds a developer-tools launcher
        # before the workload. Use this suite's Python without site
        # initialization, preserving all byte counts and timeouts.
        if sys.platform == "darwin":
            return source.replace('"python3"', json.dumps(sys.executable) + ',"-S"')
        return source

    def test_pressure(self):
        code = '''let src = cmd("python3", "-c", "import sys; sys.stderr.write('e'*300000); sys.stdout.write('a'*300000)")
let out = capture(src | cmd("wc", "-c"), timeout: 4s)
write_stdout(out.stdout)
write_stdout(out.errors[0])'''
        self.assertEqual(self.script(self.python_fixture(code)).lstrip(), b"300000\n" + b"e"*300000)
        for fd in ("stderr", "stdout"):
            self.assertIn(b"B2301", self.script(
                self.python_fixture(f'''capture("python3", "-c", "import sys; sys.{fd}.write('a'*9000000)")'''), status=1))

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

    def test_batch_load(self):
        (self.root / "count.py").write_text("""import fcntl, sys, time
def record(delta):
    with open("active", "a+") as f:
        fcntl.flock(f, fcntl.LOCK_EX)
        f.seek(0)
        values = [int(n) for n in f]
        f.write(str((values[-1] if values else 0)+delta)+"\\n")
record(1)
# Give all four Windows processes time to start before the first exit.
time.sleep(0.18 if sys.platform in ("cygwin", "msys") and int(sys.argv[1]) < 4
           else 0.01 if int(sys.argv[1])%3 else 0.06)
record(-1)
print(sys.argv[1], end="")
""")
        jobs = [str(n) for n in range(60)]
        src = """fn worker(n: String) -> String {
    let output = capture("python3","count.py",n,timeout: 2s)
    return text.decode(output.stdout)
}
let values = parallel_map(JOBS,limit: 4,do: worker)
json.write(values)""".replace("JOBS", json.dumps(jobs))
        src = self.python_fixture(src)
        self.script(src, mode="check")
        self.assertFalse((self.root / "active").exists())
        self.assertEqual(json.loads(self.script(src)), jobs)
        counts = list(map(int, (self.root / "active").read_text().splitlines()))
        self.assertEqual(
            (len(counts), min(counts), max(counts), counts[-1]), (120, 0, 4, 0)
        )

    def test_batch_collect(self):
        src = """fn read(name: String) -> String {
    return read_text(name)
}
let r = parallel_map(["a","missing","b"],limit: 2,do: read,on_error: "collect")
for row in r {
    print(row.ok)
    print(row.value ?? "none")
    print(row.error?.code ?? "-")
}"""
        (self.root / "a").write_text("first")
        (self.root / "b").write_text("last")
        self.assertEqual(
            self.script(src), b"true\nfirst\n-\nfalse\nnone\nB2201\ntrue\nlast\n-\n"
        )
        for bad in ["limit: 0", "limit: 33", "limit: 1,limit: 2", 'on_error: "ignore"']:
            self.script(src.replace("limit: 2", bad), status=2)
        self.script(src.replace('["a","missing","b"]', "[1]"), status=2)
        self.script(src.replace("limit: 2", "limit: 2-2"), status=1)
        self.assertEqual(
            self.script("""let result=parallel_map([3,1,2],limit:2,
            do: fn(n:Int) -> Int { return n+1 })
json.write(result)"""),
            b"[4,2,3]\n",
        )

    def test_batch_sources(self):
        os.mkfifo(self.root / "fifo")
        src = """fn worker(name: String) -> String { return OP }
let values = parallel_map(["fifo"], limit: 1, do: worker)
json.write(values)"""
        for op, message in [
            ("read_text(name)", b"regular file"),
            ("read_stdin()", b"shared stdin"),
        ]:
            self.assertIn(message, self.script(src.replace("OP", op), status=1))
        self.assertIn(
            b"Nested",
            self.script(
                src.replace(
                    "OP",
                    "parallel_map([name],limit:1,do: fn(x:String) -> String { return x })[0]",
                ),
                status=1,
            ),
        )

    def test_batch_stop(self):
        for interrupt in (False, True):
            with self.subTest(interrupt=interrupt):
                folder = self.root / str(interrupt)
                folder.mkdir()
                self.job.write_text("""fn worker(name: String) -> String {
    defer run("touch", name)
    if name == "fail" {
        run("sh","-c","while ! test -s one.pid; do sleep .01; done; exit 17",timeout: 2s)
    }
    run("sh","-c",'echo $$ > "$1.pid"; exec sleep 15',"job",name)
    return name
}
let x=parallel_map(["one","SECOND","later"],limit: 2,do: worker)
json.write(x)""".replace("SECOND", "two" if interrupt else "fail"))
                with subprocess.Popen(
                    [test_script.SHELL, "--script", "run", self.job],
                    cwd=folder,
                    env=self.env,
                    stdout=subprocess.PIPE,
                    stderr=subprocess.PIPE,
                ) as proc:
                    active = ["one", "two"] if interrupt else ["one"]
                    if interrupt:
                        deadline = time.monotonic() + 2
                        while time.monotonic() < deadline and not all(
                            f.exists() and f.stat().st_size
                            for f in [folder / (n + ".pid") for n in active]
                        ):
                            time.sleep(0.005)
                        proc.send_signal(signal.SIGINT)
                    out, err = proc.communicate(timeout=3)
                self.assertEqual(proc.returncode, 130 if interrupt else 17, err)
                self.assertEqual(out, b"")
                self.assertIn(b"3 cancelled" if interrupt else b"2 cancelled", err)
                self.assertFalse((folder / "later").exists())
                for name in active:
                    self.assertTrue((folder / name).exists())
                    pid = int((folder / (name + ".pid")).read_text())
                    with self.assertRaises(ProcessLookupError):
                        os.kill(pid, 0)
                if not interrupt:
                    self.assertTrue((folder / "fail").exists())


if __name__ == "__main__":
    unittest.main(verbosity=2)
