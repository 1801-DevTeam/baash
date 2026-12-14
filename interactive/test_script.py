#!/usr/bin/env python3
"""Black-box Script tests. No test code runs in the shell's own profile."""
# SPDX-License-Identifier: GPL-3.0-or-later
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

SHELL = Path(sys.argv.pop(1)).resolve()
FIXTURES = Path(__file__).resolve().parents[1] / "examples/script"
EXPECTED = b'[{"name":"build.zip","size":120000000},{"name":"nightly backup.tar","size":240000000}]\n'


class Script(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.env = dict(PATH="/usr/bin:/bin", HOME=tmp.name, LC_ALL="en_US.UTF-8" if sys.platform=="darwin" else "C.UTF-8")
        self.job = self.root / "job.baax"

    def invoke(self, *args, data=b"", status=0):
        proc = subprocess.run([SHELL, *args], cwd=self.root, env=self.env,
                              input=data, capture_output=True, timeout=6)
        self.assertEqual(proc.returncode, status, proc)
        if not status:
            self.assertEqual(proc.stderr, b"")
            return proc.stdout
        self.assertEqual(proc.stdout, b"")
        return proc.stderr

    def script(self, code, *, mode="run", machine=False, **kw):
        self.job.write_text(code)
        return self.invoke("--script", *(["--json"] if machine else []), mode, self.job, **kw)

    def test_explicit_mode(self):
        startup = self.root / "profile"
        startup.write_text('echo bash-startup\n')
        self.env["BASH_ENV"] = str(startup)
        self.job.write_text("let x=2+3\nprintf '%s\\0' \"$x\" | cat\n")
        self.assertEqual(self.invoke(self.job), b"bash-startup\n5\0")
        self.assertEqual(self.invoke("-c", "shopt -s expand_aliases\nalias x='echo ok'\nx"),
                         b"bash-startup\nok\n")
        self.assertEqual(self.invoke("--script", "run", "-", data=b'print("ok")\r\n'), b"ok\n")
        self.assertIn(b"B1001", self.invoke("--script", "run", self.job, status=2))
        self.assertEqual(self.invoke("-c", 'echo "$1"', "demo", "--script"), b"bash-startup\n--script\n")

    def test_prompt_pipe(self):
        self.assertIn(b'needs a terminal',self.invoke('--script','prompt',data=b'print(45)',status=2))

    def test_whole_file(self):
        for bad in ['print(', 'print(missing)', 'if false { print(unknown) }',
                    'let x = 1MB + 5s', 'let x = "2" + 2', 'let a = [1, false]',
                    'let x = 1\nif true { let x = 2 }', 'let x = 1\nx = 2',
                    'let x = null', 'let a = []', 'break', 'files(".")',
                    'files(".") | where(.siz > 0B) | table()', 'let d = 9999999999999999999GB']:
            with self.subTest(bad=bad):
                msg = self.script('print("must not run")\n' + bad, status=2)
                self.assertIn(b"job.baax", msg)
        self.assertEqual(self.script('print(read_text("missing"))', mode="check"), b"")
        self.assertIn(b"B2201", self.script('print(read_text("missing"))', status=1))

    def test_examples(self):
        for name in ("rows", "inventory"):
            script = FIXTURES / (name + ".baax")
            self.assertEqual(self.invoke("--script", "check", script), b"")
            (self.root / "inventory.json").write_bytes((FIXTURES / "inventory.json").read_bytes())
            self.assertEqual(self.invoke("--script", "run", script), EXPECTED)
        script = FIXTURES / "large.baax"
        self.assertEqual(self.invoke("--script", "run", script), b"")
        for name, size in [("nightly backup.tar", 240000000), ("exact.tar", 100000000),
                           ("build.zip", 120000000), (".é猫", 130000000)]:
            with (self.root / name).open("wb") as f:
                f.truncate(size)
        (self.root / "ignore").symlink_to("build.zip")
        (self.root / "folder").mkdir()
        self.assertEqual(self.invoke("--script", "run", script),
                         "name\tsize\nbuild.zip\t120000000\n.é猫\t130000000\nnightly backup.tar\t240000000\n".encode())

        # Identical record order and exact byte counts across all sources.
        pipeline = ' | where(.size > 100MB) | sort_by(.size) | select("name", "size") | collect() | json.write()'
        disk = self.script('files(".")' + pipeline)
        self.assertIn(".é猫", disk.decode())
        self.assertEqual(self.script('type Row = {name: String, size: Size}\n'
                                     'json.decode(read_stdin(), as: List[Row])' + pipeline, data=disk), disk)
        self.assertEqual(self.script('[{name: "nightly backup.tar", size: 240MB}, '
                                     '{name: ".é猫", size: 130MB}, {name: "build.zip", size: 120MB}]'
                                     + pipeline), disk)

    def test_fields(self):
        src = 'type Entry = {name: String, size: Size}\njson.decode(read_stdin(), as: List[Entry]) | json.write()'
        for value in ['"hidden input"', '-1', 'null', '1.2', '18446744073709551616', 'true']:
            data = ('[{"name":"ok","size":0},{"name":"bad","size":' + value + '}]').encode()
            err = json.loads(self.script(src, machine=True, data=data, status=1))
            self.assertEqual((err["code"], err["field"], err["span"]["line"]), ("B2104", "$[1].size", 2))
            self.assertNotIn("hidden input", str(err))
            self.assertIn("Size", err["message"])
        self.assertIn(b"$[0].size", self.script(src, data=b'[{"name":"x"}]', status=1))
        self.assertIn(b"120000000", self.invoke("--script", "explain", "B2104"))
        self.assertEqual(self.script(src, data=b"[]"), b"[]\n")

    def test_json(self):
        code = "json.decode(read_stdin()) | json.write()"
        raw = b'[null,[true,{"id":9999999999999999999999999,"ratio":1.23000000000000000001e+99}]]'
        self.assertEqual(self.script(code, data=raw), raw + b"\n")
        for data in [b"", b"bad", b"[] []", b'{"a":1,"a":2}', b'[{"a":0,"\\u0061":1}]']:
            self.assertIn(b"B2101", self.script(code, data=data, status=1))
        self.assertEqual(self.script('type User = {name: String, tag: String?}\n'
                                     'json.decode(read_stdin(), as: List[User]) | json.write()',
                                     data=b'[{"name":"a","extra":3}]'), b'[{"name":"a","tag":null}]\n')

    def test_units_and_control(self):
        self.assertEqual(self.script('''let name = "Valentin"
var total: Int = 0
for x in [1, 2, 3, 4] {
    if x == 2 { continue }
    total += x
    if total >= 4 { break }
}
while total < 5 { total += 1 }
let region: String? = null
let desc = region ?? "local"
if 100MiB > 100MB && 1m == 60s {
    print("{name} {{ok}} {desc} {total}")
}
print(false && 1 / 0 == 1)'''), b"Valentin {ok} local 5\nfalse\n")
        for expr in ["1 / 0", "9223372036854775807 + 1", "[1][4]", "1B - 2B"]:
            self.assertIn(b"B2401", self.script(f"print({expr})", status=1))

    def test_stream(self):
        self.assertEqual(self.script('''let r = [{a: 2, b: "x"}, {a: 1, b: "a"}, {a: 1, b: "b"}]
r | sort_by(.a) | map(.b) | take(2) | collect() | json.write()
[{value: 1}, {value: 0}] | map(10 / .value) | take(1) | collect() | json.write()'''), b'["a","b"]\n[10]\n')
        self.assertIn(b"consumed", self.script('let s = stream([1])\nlet x = count(s)\nprint(count(s))', status=1))
        self.assertIn(b"B2201", self.script('files("missing") | table()', status=1))

    def test_modules(self):
        lib = self.root / "lib"
        lib.mkdir()
        mod = lib / "data.baax"
        mod.write_text('export type Row = {size: Size}\nexport let min = 5B\n')
        app = lib / "main.baax"
        app.write_text('use "./data.baax" {Row, min}\n'
                       'let row = json.decode(read_stdin(), as: Row)\nprint(row.size > min)')
        self.assertEqual(self.invoke("--script", "run", app, data=b'{"size":6}'), b"true\n")
        for bad in ['print("unsafe")', 'let x = read_text("input")', 'let x: Int = "a"',
                    'use "./main.baax" {min}', 'type Row = {size: Int}']:
            mod.write_text(bad)
            self.assertIn(b"B1101", self.invoke("--script", "check", app, status=2))
        self.assertIn(b"source file", self.invoke("--script", "run", "-",
                      data=b'use "./lib/data.baax" {min}', status=2))

    def test_import_tree(self):
        tree = self.root / "example folder"
        lib = tree / "lib"
        lib.mkdir(parents=True)
        main = tree / "main.baax"
        unit = lib / "row.baax"
        base = tree / "base.baax"
        base.write_text('export type Count = Int\nlet private_name = 42')
        unit.write_text('use "../base.baax" {Count}\nexport type Row = {count: Count}')
        main.write_text('use "./lib/row.baax" {Row}\n'
                        'print(json.decode(read_stdin(), as: Row).count)')
        for directory in (self.root, tree, lib):
            result = subprocess.run([SHELL, "--script", "run", main], cwd=directory,
                                    input=b'{"count":3}', capture_output=True, env=self.env, timeout=3)
            self.assertEqual((result.returncode, result.stdout, result.stderr), (0, b"3\n", b""))
        visited = tree / "again.baax"
        visited.symlink_to(main)
        base.write_text('use "./again.baax" {Row}')
        self.assertIn(b"Import cycle", self.invoke("--script", "check", main, status=2))
        base.write_text('export type Count = Int\nlet hidden = run("touch", "marker")')
        self.assertIn(b"literal", self.invoke("--script", "run", main, status=2))
        self.assertFalse((self.root / "marker").exists())
        base.write_text('type Count = Int')
        self.assertIn(b"Missing export Count", self.invoke("--script", "check", main, status=2))
        base.write_text('export type Count = Int\nexport type Count = Int')
        self.assertIn(b"Duplicate export", self.invoke("--script", "check", main, status=2))

    def test_preview(self):
        plan = 'let change = fs.plan_mkdir(path("new folder"))\n'
        target = self.root / "new folder"
        self.script(plan + 'change.apply()', mode='check')
        msg = self.script(plan + 'print(change.summary)')
        self.assertIn(b"host ", msg)
        self.assertIn(b"0700", msg)
        self.assertIn(bytes(target), msg)
        self.assertFalse(target.exists())
        self.assertEqual(self.script(plan+'print(change.apply())'), b"Created\n")
        self.assertTrue(target.is_dir())
        self.assertEqual(target.stat().st_mode & 0o077, 0)
        self.assertEqual(self.script(plan+'print(change.apply())'), b"Unchanged\n")
        self.assertIn(b"Unsupported preview", self.script(
            'preview(cmd("touch", "marker"))', status=2))
        self.assertFalse((self.root / "marker").exists())
        (self.root / "link").symlink_to(target)
        (self.root / "plain").write_text("unchanged")
        for path in ("plain", "link", "new folder/.", "/", ".."):
            self.assertIn(b"B2601", self.script(
                f'let c = fs.plan_mkdir(path("{path}"))', status=1))
        self.assertEqual((self.root / "plain").read_text(), "unchanged")
        self.assertEqual(self.script('let c = fs.plan_mkdir(path("a\\nb"))\nprint(c.summary)').count(b"\n"), 1)

    def test_stale_preview(self):
        parent = self.root / "parent"
        parent.mkdir()
        plan = 'let change = fs.plan_mkdir(path("parent/child"))\n'
        for mutate in ('run("mkdir", "parent/child")',
                       'run("mv", "parent/child", "previous")\nrun("mkdir", "parent/child")',
                       'run("mv", "parent", "old")\nrun("mkdir", "parent")'):
            src = plan + mutate + "\nchange.apply()"
            err = self.script(src, status=1)
            if sys.platform in ("cygwin", "msys") and mutate.startswith('run("mv", "parent",') and b"B2501" in err:
                # NTFS can refuse the rename itself while the parent is pinned.
                self.assertIn(b"Permission denied", err)
                self.assertFalse((self.root / "old").exists())
                self.assertTrue((parent / "child").is_dir())
                self.assertTrue((self.root / "previous").is_dir())
                return
            self.assertIn(b"B2601", err)
        self.assertFalse((parent / "child").exists())
        self.assertTrue((self.root / "old/child").is_dir())
        self.assertTrue((self.root / "previous").is_dir())

    def test_match(self):
        src = """for code in [0,1,2,130] {
    print(match code {
        0 => "ok",
        1 => "none",
        n if n > 128 => "signal?",
        _ => "other",
    })
}
let item = {name:"huge", size:11MB}
print(match item { {name:n, size:s} if s>10MB => n, {name} => name })
print(match false { true => "yes", false => "no" })
try { read_text("absent") } catch err {
    match err.kind {
        ErrorKind.NotFound => print("missing"),
        _ => throw err
    }
}
let n = 20
print(n)"""
        self.assertEqual(self.script(src), b"ok\nnone\nother\nsignal?\nhuge\nno\nmissing\n20\n")
        for value, reason in [
            ('true {true=>1}', b'Missing false'),
            ('1 { 1=>1 }', b'fallback'),
            ('1 { x if true => x }', b'fallback'),
            ('1 { _=>1, 2=>2 }', b'Unreachable'),
            ('1 { 1=>2, 1=>3, _=>0 }', b'already covered'),
            ('false { true=>1, false=>"no" }', b'Expected Int'),
            ('{size:5B} { {typo} => typo }', b'Unknown field'),
            ('{size:5B} { {size} if size => 1, _=>0 }', b'Expected Bool'),
        ]:
            with self.subTest(value=value):
                msg = self.script('run("touch", "marker")\nlet a = match '+value, status=2)
                self.assertIn(reason, msg)
                self.assertFalse((self.root / "marker").exists())
        err = json.loads(self.script("""try {
    read_text(".")
} catch err {
    match err.kind { ErrorKind.NotFound => print("no"), _ => throw err }
}""", machine=True, status=1))
        self.assertEqual((err["kind"], err["span"]["line"]), ("Io", 2))

    def test_functions(self):
        src = """fn plus(x: Int) -> fn(Int) -> Int {
    return fn(y: Int) -> Int { return x+y }
}
fn transform(xs: List[Int], f: fn(Int) -> Int) -> List[Int] {
    return xs | map(f) | collect()
}
let offset = 4
fn one(n: Int) -> Int {
    defer print("done")
    for v in [1,2] {
        if v == n { return v + offset }
    }
    return 0
}
let add = plus(5)
json.write(transform([1,2],add))
print(one(2))
print(one(3))"""
        self.assertEqual(self.script(src), b"[6,7]\ndone\n6\ndone\n0\n")
        for bad in [
            "fn f(n: Int) -> Int { if n == 0 { return 1 } }",
            'fn f(n: Int) -> Int { return "no" }',
            "var a = 1\nfn f() -> Int { return a }",
            "return 1",
            "fn f(n: Int) {}\nf(false)",
            "fn f(n: Int) {}\nf()",
            "fn f() { return 1 }",
        ]:
            with self.subTest(bad=bad):
                self.script('run("touch", "marker")\n'+bad, status=2)
                self.assertFalse((self.root / "marker").exists())

    def test_report_cli(self):
        report = FIXTURES / "report.baax"
        inv = self.root / "inventory with spaces.json"
        inv.write_bytes((FIXTURES / "inventory.json").read_bytes())
        self.assertEqual(self.invoke("--script", "run", report, "--inventory", inv, "--as-json"), EXPECTED)
        self.assertEqual(self.invoke("--script", "run", report, "--min=240MB", "--inventory", inv, "--as-json"), b"[]\n")
        folder = self.root / "--dir"
        folder.mkdir()
        (folder / "test log").write_text("1")
        self.assertEqual(self.invoke("--script","run",report,"--as-json","--min","0B","--","--dir"),
                         b'[{"name":"test log","size":1}]\n')
        self.assertEqual(self.invoke("--script", "complete", report),
                         b"--help\n--min\n--inventory\n--as-json\n")

    def test_cli_no_action(self):
        self.job.write_text("""/// Publish a small report
fn main(file: Path, *, size: Size, as_json: Bool=false) -> Int {
    run("touch", "marker")
    return 9
}""")
        run = ("--script","run",self.job)
        self.assertIn(b"Publish a small report", self.invoke(*run, "--help"))
        self.assertIn(b"--as-json", self.invoke("--script","complete",self.job))
        self.invoke("--script","check",self.job)
        for args in [[], ["x"], ["x","--size"], ["x","--size","1s"], ["x","--bad"],
                     ["x","--size","2MB","--size","1B"], ["x","--size","2B","--as-json","--as-json"]]:
            self.assertIn(b"Usage", self.invoke(*run, *args, status=2))
        self.assertFalse((self.root / "marker").exists())
        self.assertEqual(self.invoke(*run,"x","--size","2B",status=9), b"")
        self.assertTrue((self.root / "marker").exists())
        self.script('fn main() -> Int { return 126 }', status=1)
        self.script('fn main() {}\nfn main() {}', status=2)
        self.script('fn main(a: String=read_text("f")) {}', status=2)

    def test_runner(self):
        src = """run("touch", "marker")
let expected = 42
test "write fixture" {
    let a = 1
    run("touch", "isolated")
    assert_eq(read_text("isolated"), "")
}
test "read clean fixture" {
    let a = 2
    assert(run("test", "!", "-e", "isolated").code == 0)
    assert_eq(a + 40, expected)
}"""
        self.assertIn(b"2 passed",self.script(src, mode="test"))
        self.assertFalse((self.root / "marker").exists())
        self.assertFalse((self.root / "isolated").exists())
        self.assertEqual(self.script('test "never" { assert(false) }'), b"")
        self.script('test "never" { assert(false) }', mode="check")
        self.script('test "same" {}\ntest "same" {}', mode="test", status=2)
        self.script('test "bad" { assert(1) }', mode="test", status=2)
        self.script('print("not a test")', mode="test", status=1)
        err = json.loads(self.script('test "delta" {\nassert_eq([1, 3], [1, 2])\n}',
                                   mode="test", machine=True, status=1))
        self.assertEqual((err["code"], err["span"]["line"]), ("B2701",2))
        self.assertIn("index 1", err["message"])
        self.assertIn("delta",err["message"])
        self.assertIn(b"1 passed", self.invoke("--script", "test", FIXTURES / "report.baax"))

    def test_formatter(self):
        src = """# leading comment
fn main(){
   let a=1+2 # keep  this
   print("=> # (  inside )  ")
    print(a)
}"""
        expected = b'# leading comment\nfn main() {\n    let a = 1 + 2 # keep  this\n    print("=> # (  inside )  ")\n    print(a)\n}\n'
        formatted = self.script(src, mode="fmt")
        self.assertEqual(formatted, expected)
        self.assertEqual(self.job.read_text(),src)
        fmt = ("--script","fmt",self.job)
        self.assertIn(b"B2702", self.invoke(*fmt, "--check",status=1))
        self.job.chmod(0o750)
        self.invoke(*fmt,"--write")
        self.assertEqual(self.job.stat().st_mode & 0o777, 0o750)
        self.assertEqual(self.job.read_bytes(),formatted)
        self.invoke(*fmt,"--check")
        self.assertEqual(self.invoke(*fmt), formatted)
        self.job.write_text("let x=(")
        self.invoke(*fmt,"--write",status=2)
        self.assertEqual(self.job.read_text(),"let x=(")
        self.job.write_text(src)
        link = self.root / "link"
        link.symlink_to(self.job)
        self.invoke("--script", "fmt",link,"--write",status=1)
        self.assertEqual(self.job.read_text(),src)
        for file in FIXTURES.glob("*.baax"):
            self.invoke("--script", "fmt",file,"--check")

    def test_function_module(self):
        module = self.root / "labels.baax"
        module.write_text("""let prefix = "module "
export fn status_name(ok: Bool) -> String {
    return prefix + if ok { "ready" } else { "stop" }
}
export fn bad() -> Int {
    return 1 / 0
}
test "skip on import" { assert(false) }""")
        src = """use "./labels.baax" {status_name, bad}
let prefix = "caller "
test "labels" { assert_eq(status_name(false), "module stop") }
fn main() { print(status_name(true)) }"""
        self.assertIn(b"1 passed", self.script(src, mode="test"))
        self.assertEqual(self.script(src), b"module ready\n")
        msg = json.loads(self.script('use "./labels.baax" {bad}\nprint(bad())',
                                     status=1, machine=True))
        self.assertEqual((msg["file"], msg["span"]["line"]), (str(module.resolve()), 6))
        self.script('use "./labels.baax" {prefix}', status=2)
        module.write_text('export fn fail() -> Int { return "no" }')
        self.script('use "./labels.baax" {fail}', mode="check", status=2)

    def test_terminal_error(self):
        import pty
        src = 'json.decode(read_stdin(), as: List[{size: Size}]) | json.write()'
        self.job.write_text(src)
        master, slave = pty.openpty()
        try:
            proc = subprocess.run([SHELL, "--script", "run", self.job],
                                  env=dict(self.env, TERM="xterm-256color"), stderr=slave,
                                  stdout=subprocess.PIPE, input=b'[{"size":"bad"}]', timeout=3)
            self.assertEqual((proc.returncode, proc.stdout), (1, b""))
            # A PTY may split a single diagnostic over several reads.
            import select
            msg = b""
            while select.select([master], [], [], 0.2)[0]:
                msg += os.read(master, 8192)
            for part in (b"B2104", b"$[0].size", b"String", b"120000000", b"job.baax"):
                self.assertIn(part, msg)
        finally:
            os.close(slave)
            os.close(master)

    def test_limits(self):
        with (self.root / "huge").open("wb") as f:
            f.truncate(64 * 1024 * 1024 + 1)
        self.assertIn(b"B2301", self.script('print(read_text("huge"))', status=1))
        self.assertIn(b"B2301", self.script('let big = read_stdin()\n[1,2,3] | map(big) | sort_by(big) | table()',
                                           data=b"x" * (12 * 1024 * 1024), status=1))

    def package_fixture(self):
        for parent, name, dep in [
            ("", "demo", "labels"),
            ("labels", "labels", "prefix"),
            ("labels/prefix", "prefix", None),
        ]:
            path = self.root / parent
            path.mkdir(exist_ok=True)
            data = f'[package]\nname="{name}"\nversion="1.2.3"\nedition=1\n'
            if dep:
                data += f'[dependencies]\n{dep}={{path="./{dep}"}}\n'
            (path / "baash.toml").write_text(data)
        (self.root / "labels/prefix/lib.baax").write_text(
            'export let title = "offline "'
        )
        (self.root / "labels/lib.baax").write_text(
            'use "prefix" {title}\nexport fn label(name: String) -> String { return title+name }'
        )
        self.job.write_text('use "labels" {label}\nprint(label("ok"))')
        return self.root / "baash.lock", self.root / ".baash-cache.json"

    def test_package_bundle(self):
        import hashlib

        lock, cache = self.package_fixture()
        sync = ["--script", "pkg", "sync", "--locked", "--offline"]
        self.assertIn(b"B1301", self.invoke("--script", "run", self.job, status=2))
        self.invoke(*sync, status=2)
        self.assertFalse(cache.exists())
        self.invoke("--script", "pkg", "lock")
        original = lock.read_bytes()
        record = json.loads(original)["packages"]["labels/prefix"]
        self.assertEqual(record["version"], "1.2.3")
        self.assertEqual(
            record["source_sha256"],
            hashlib.sha256(
                (self.root / "labels/prefix/lib.baax").read_bytes()
            ).hexdigest(),
        )
        self.invoke("--script", "pkg", "lock")
        self.assertEqual(original, lock.read_bytes())
        self.invoke("--script", "check", self.job, status=2)
        self.assertFalse(cache.exists())
        self.invoke(*sync)
        self.assertEqual(self.invoke("--script", "run", self.job), b"offline ok\n")
        fresh = self.root / "clean project"
        fresh.mkdir()
        for src in [lock, self.job, self.root / "baash.toml"]:
            (fresh / src.name).write_bytes(src.read_bytes())
        restored = fresh / self.job.name
        self.invoke("--script", "run", restored, status=2)
        self.root = fresh
        self.invoke(*sync, "--bundle", cache)
        self.assertEqual(cache.read_bytes(), (fresh / cache.name).read_bytes())
        self.assertEqual(self.invoke("--script", "run", restored), b"offline ok\n")
        self.assertFalse((fresh / "labels").exists())

    def test_package_integrity(self):
        lock, cache = self.package_fixture()
        sync = ["--script", "pkg", "sync", "--locked", "--offline"]
        self.invoke("--script", "pkg", "lock")
        self.invoke(*sync)
        original = cache.read_bytes()
        src = self.root / "labels/prefix/lib.baax"
        src.write_text('export let title = "changed"')
        self.assertIn(b"integrity", self.invoke(*sync, status=2))
        self.assertEqual(cache.read_bytes(), original)
        self.assertEqual(self.invoke("--script", "run", self.job), b"offline ok\n")
        altered = self.root / "altered"
        altered.write_bytes(original.replace(b"offline", b"modified"))
        self.invoke(*sync, "--bundle", altered, status=2)
        self.assertEqual(cache.read_bytes(), original)
        cache.write_bytes(altered.read_bytes())
        self.job.write_text(
            'run("touch","marker")\nuse "labels" {label}\nprint(label("ok"))'
        )
        self.assertIn(b"integrity", self.invoke("--script", "run", self.job, status=2))
        self.assertFalse((self.root / "marker").exists())
        cache.write_bytes(original)
        self.assertIn(
            b"Undeclared", self.script('use "prefix" {title}', mode="check", status=2)
        )
        lock.write_text("{}")
        self.invoke("--script", "check", self.job, status=2)

    def test_package_resolution(self):
        lock, cache = self.package_fixture()
        manifest = self.root / "baash.toml"
        src = manifest.read_text()
        for bad in [
            "../labels",
            "https://invalid.invalid/labels",
            "./labels/..",
            "./missing",
            "/labels",
            "./symlink",
        ]:
            if bad == "./symlink":
                (self.root / "symlink").symlink_to(self.root / "labels")
            manifest.write_text(src.replace("./labels", bad))
            self.invoke("--script", "pkg", "lock", status=2)
            self.assertFalse(lock.exists())
        manifest.write_text(src.replace("1.2.3", "1.*"))
        self.invoke("--script", "pkg", "lock", status=2)
        manifest.write_text(src)
        (self.root / "labels/lib.baax").write_text('use "../other.baax" {label}')
        self.invoke("--script", "pkg", "lock")
        self.invoke("--script", "pkg", "sync", "--locked")
        self.assertIn(
            b"declared packages", self.invoke("--script", "check", self.job, status=2)
        )

    def test_csv_rows(self):
        src = """type Row = {name: String, size: Size, ok: Bool, count: Int?}
let rows = csv.decode(read_stdin(), as: Row)
json.write(collect(rows))"""
        payload = b'size,name,count,ok\r\n12,"a,""b""\nc",,true\r\n0,plain,5,false\r\n'
        expected = [
            dict(name='a,"b"\nc', size=12, ok=True, count=None),
            dict(name="plain", size=0, ok=False, count=5),
        ]
        self.assertEqual(json.loads(self.script(src, data=payload)), expected)
        output = self.script(
            src.replace("json.write(collect(rows))", "csv.write(rows)"), data=payload
        )
        self.assertEqual(json.loads(self.script(src, data=output)), expected)
        for bad in [
            b"size,size,count,ok\n",
            b"size,name,count\n",
            payload + b'1,"dangling,,true',
            payload + b'1,"a"b,,true',
            payload + b"1,short",
            payload + b"-1,abc,,true",
            payload + b"3,bad,,1",
        ]:
            self.assertIn(b"B21", self.script(src, data=bad, status=1))
        err = json.loads(
            self.script(src, data=payload + b"1,x,1.5,true", status=1, machine=True)
        )
        self.assertEqual(err["field"], "$[2].count")

    def test_json_lines(self):
        src = """type Row = {n: Int}
let rows = json.lines.decode(read_stdin(), as: Row)
json.write(collect(rows))"""
        payload = b'{"n":9007199254740993}\r\n{"n":2}\n'
        self.assertEqual(
            json.loads(self.script(src, data=payload)),
            [{"n": 9007199254740993}, {"n": 2}],
        )
        for bad in [b"\n", b'{"n":"3"}', b'{"n":1,"n":2}', b"{"]:
            err = self.script(src, data=payload + bad, status=1)
            self.assertIn(b"record 3", err)
        self.assertEqual(
            self.script(
                src.replace("collect(rows)", "collect(take(rows, 1))"),
                data=payload + b"invalid",
            ),
            b'[{"n":9007199254740993}]\n',
        )
        self.assertEqual(
            self.script(
                "json.lines.write(json.lines.decode(read_stdin()))",
                data=b"0.00100\nnull\n",
            ),
            b"0.00100\nnull\n",
        )

    def test_time_paths(self):
        src = """print(time.format(time.parse("2024-03-01T00:30:00+01:00")))
assert(time.now() > 0)
let file = path("logs folder").join("archive.tar.gz")
print(fs.parent(file) ?? path("."))
print(fs.name(file) ?? "")
print(fs.extension(file) ?? "")
print(fs.name(path("/")) ?? "root")
print(fs.extension(path(".profile")) ?? "none")"""
        self.assertEqual(
            self.script(src),
            b"2024-02-29T23:30:00Z\nlogs folder\narchive.tar.gz\ngz\nroot\nnone\n",
        )
        for value in ["2025-02-29T12:00:00Z", "2024-01-01", "2024-01-01T00:00:00.001Z"]:
            self.script(f'time.parse("{value}")', status=1)

    def test_http_local(self):
        import http.server
        import threading
        import time

        seen = []

        class Service(http.server.BaseHTTPRequestHandler):
            def log_message(self, *args):
                pass

            def do_GET(self):
                seen.append(self.path)
                if self.path == "/wait":
                    time.sleep(0.25)
                self.send_response({"/redirect": 302, "/bad": 503}.get(self.path, 200))
                if self.path == "/redirect":
                    self.send_header("Location", "/hidden")
                self.end_headers()
                try:
                    self.wfile.write(
                        b"x" * 50000 if self.path == "/huge" else b"a\x00bc"
                    )
                except BrokenPipeError:
                    pass

        with http.server.ThreadingHTTPServer(("127.0.0.1", 0), Service) as httpd:
            base = f"http://127.0.0.1:{httpd.server_port}"
            code = f"""let r = http.get("{base}/ok",timeout: 2s,max_bytes: 4B)
print(r.status)
write_stdout(r.body)"""
            thread = threading.Thread(
                target=httpd.serve_forever, args=(0.01,), daemon=True
            )
            thread.start()
            try:
                self.script(code, mode="check")
                for bad in [
                    code.replace("timeout: 2s,", ""),
                    code.replace(",max_bytes: 4B", ""),
                    code.replace("2s", "2B"),
                ]:
                    self.script(bad, status=2)
                for bad in [
                    code.replace("4B", "0B"),
                    code.replace("2s", "0s"),
                    code.replace("http://", "file://"),
                ]:
                    self.script(bad, status=1)
                self.assertEqual(seen, [])
                self.assertEqual(self.script(code), b"200\na\x00bc")
                for path, reason in [
                    ("bad", b"503"),
                    ("redirect", b"302"),
                    ("huge", b"max_bytes"),
                ]:
                    self.assertIn(
                        reason, self.script(code.replace("/ok", "/" + path), status=1)
                    )
                self.script(
                    code.replace("/ok", "/wait").replace("2s", "60ms"), status=124
                )
                self.assertEqual(seen, ["/ok", "/bad", "/redirect", "/huge", "/wait"])
            finally:
                httpd.shutdown()
                thread.join()
        # Windows can retry a refused loopback connect for over 2 seconds.
        if sys.platform in ("cygwin", "msys"):
            code = code.replace("2s", "5s")
        self.assertIn(b"transport", self.script(code, status=1))

    def test_versions(self):
        info = json.loads(self.invoke("--script", "--json", "version"))
        self.assertEqual((info["edition"], info["stdlib"]), (1, "0.1.0"))
        header = "#!/usr/bin/env -S baash --script run\n# edition 1\n# stdlib 0.1.0\n"
        self.assertEqual(
            self.script(header + 'let time = {name: "ok"}\nprint(time.name)'), b"ok\n"
        )
        for bad in [
            "# edition 2",
            "# stdlib 0.2.0",
            "# edition 1\n# edition 1",
            "# edition 1.0",
        ]:
            self.assertIn(
                b"B1302", self.script(bad + '\nrun("touch","marker")', status=2)
            )
        (self.root / "future.baax").write_text("# edition 2\nexport let x=1")
        self.script('run("touch","marker")\nuse "./future.baax" {x}', status=2)
        self.assertFalse((self.root / "marker").exists())

    def test_checkpoint_b_compatibility(self):
        original = Path(__file__).parent / "fixtures/edition1"
        (self.root / "inventory.json").write_bytes(
            (original / "inventory.json").read_bytes()
        )
        for name in ["rows", "inventory", "large"]:
            script = original / (name + ".baax")
            self.invoke("--script", "check", script)
            self.assertEqual(
                self.invoke("--script", "run", script),
                b"" if name == "large" else EXPECTED,
            )

    def test_vim(self):
        import shutil

        if not shutil.which("vim", path=self.env["PATH"]):
            self.skipTest("Vim unavailable")
        self.env.update(
            BAASH_BIN=str(SHELL), BAASH_VIM=str(FIXTURES.parents[1] / "editors/vim")
        )
        file = self.root / "two words'job.baax"
        file.write_text('run("touch","marker")\nprint(  2+3 )\n')
        check = self.root / "editor.vim"
        check.write_text(r"""set nomore
execute 'set runtimepath^=' . fnameescape($BAASH_VIM)
let g:baash_executable = $BAASH_BIN
filetype plugin on
execute 'edit ' . fnameescape($BAASH_TEST)
call assert_equal('baash', &filetype)
BaashCheck
call assert_equal([], getloclist(0))
call cursor(2, 2)
call assert_match('scalar', baash#hover())
BaashFormat
call assert_equal('print(2 + 3)', getline(2))
call assert_equal(1, &modified)
try
    BaashCheck
    call assert_report('Unsaved check accepted')
catch /^BAASH requires/
endtry
call setline(2,'print("é" + missing)')
write
BaashCheck
let errors = getloclist(0)
call assert_equal(1, len(errors))
call assert_equal(2, errors[0].lnum)
call assert_equal(14, errors[0].col)
call assert_match('B1101', errors[0].text)
if !empty(v:errors)
    call writefile(v:errors,'failures')
    cquit
endif
qa!
""")
        self.env["BAASH_TEST"] = str(file)
        proc = subprocess.run(
            ["vim", "-Nu", "NONE", "-i", "NONE", "-n", "-es", "-V1", "-S", check],
            cwd=self.root,
            env=self.env,
            capture_output=True,
            timeout=5,
        )
        errors = self.root / "failures"
        self.assertEqual(
            proc.returncode, 0, errors.read_text() if errors.exists() else proc.stderr
        )
        self.assertFalse((self.root / "marker").exists())


if __name__ == "__main__":
    unittest.main(verbosity=2)
