#!/usr/bin/env python3
"""Exercise real test runners in new projects. Supply a disposable Laravel skeleton."""
# SPDX-License-Identifier: GPL-3.0-or-later
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from test import SHELL, session

LARAVEL = Path(sys.argv.pop(1)).resolve()
POM = """<project xmlns="http://maven.apache.org/POM/4.0.0">
<modelVersion>4.0.0</modelVersion><groupId>demo</groupId>
<artifactId>demo</artifactId><version>1.0</version>
<properties><maven.compiler.release>17</maven.compiler.release></properties>
<dependencies><dependency><groupId>junit</groupId><artifactId>junit</artifactId>
<version>4.13.2</version><scope>test</scope></dependency></dependencies>
<build><plugins><plugin><artifactId>maven-surefire-plugin</artifactId>
<version>3.5.2</version></plugin></plugins></build>
</project>"""


class Applications(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        home = Path(tmp.name)
        self.root = home / "nested package"
        self.root.mkdir()
        self.env = dict(HOME=str(home), PATH=os.environ["PATH"], LC_ALL="C.UTF-8",
                        GIT_CONFIG_NOSYSTEM="1", CARGO_NET_OFFLINE="true")
        for key in ("JAVA_HOME", "MAVEN_OPTS", "LD_LIBRARY_PATH"):
            if key in os.environ:
                self.env[key] = os.environ[key]
        self.opts = dict(XDG_CONFIG_HOME=tmp.name, XDG_DATA_HOME=tmp.name)
        self.env.update(self.opts)

    def invoke(self, *args, cwd=None):
        proc = subprocess.run(args, cwd=cwd or self.root, env=self.env, stdout=subprocess.PIPE,
                              stderr=subprocess.STDOUT, timeout=180)
        self.assertEqual(proc.returncode, 0, proc.stdout[-1500:])
        return proc.stdout

    def change(self, file):
        self.invoke("git", "init", "-q")
        self.invoke("git", "add", "--", file)
        self.invoke("git", "-c", "user.name=fixture", "-c", "user.email=t@example.invalid",
                    "commit", "-qm", "base")
        with (self.root / file).open("a") as f:
            f.write("\n")

    def options(self):
        return json.loads(self.invoke(SHELL, "--project-json"))["items"]

    def verify(self, file, command, full, proof):
        self.change(file)
        items = self.options()
        self.assertEqual(items[0], {"command": command, "reason": "Unstaged test"})
        self.assertIn(full, [i["command"] for i in items])
        self.assertIn(proof, self.invoke(SHELL, "--norc", "-c", command))
        (self.root / file).unlink()
        remaining = [i["command"] for i in self.options()]
        self.assertNotIn(command, remaining)
        self.assertIn(full, remaining)

    def test_laravel_picker(self):
        shutil.copytree(LARAVEL, self.root, dirs_exist_ok=True, symlinks=True,
                        ignore=shutil.ignore_patterns(".git", ".env", "node_modules"))
        file = "tests/Unit/ExampleTest.php"
        self.change(file)
        self.invoke(SHELL, "--init")
        with session(width=140, **self.opts) as a, session(width=140, **self.opts) as b:
            a.submit(b"cd '" + os.fsencode(self.root / "app") + b"'")
            b.submit(b"cd '" + os.fsencode(self.root) + b"'")
            self.assertIn(b"Unstaged test", a.send(b"\x18p"))
            inserted = a.send(b"\r")
            self.assertIn(file.encode(), inserted)
            self.assertNotIn(b"PASS", inserted)
            self.assertIn(b"PASS", a.submit())
            self.assertIn(file.encode(), b.send(b"\x18j"))
            b.send(b"\x07")
            (self.root / file).rename(self.root / "tests/Unit/ChangedTest.php")
            self.assertIn(b"STALE", b.send(b"\x18j"))

    def test_node(self):
        file = "test/math.test.mjs"
        (self.root / "test").mkdir()
        (self.root / file).write_text('import test from "node:test"\nimport assert from "node:assert"\n'
                                      'test("addition", () => assert.equal(2+3,5))\n')
        pkg = self.root / "package.json"
        pkg.write_text('{"scripts":{"test":"node --test"}}')
        self.verify(file, "node --test " + file, "npm run test", b"addition")
        (self.root / file).write_text("throw Error()")
        pkg.write_text('{"scripts":{"pretest":"touch BAD","test":"node --test"}}')
        self.assertNotIn(file, str(self.options()))
        self.assertFalse((self.root / "BAD").exists())

    def test_cargo(self):
        file = "tests/math.rs"
        (self.root / "src").mkdir()
        (self.root / "src/lib.rs").touch()
        (self.root / "tests").mkdir()
        (self.root / file).write_text("#[test]\nfn addition() { assert_eq!(2 + 3, 5); }\n")
        pkg = self.root / "Cargo.toml"
        pkg.write_text('[package]\nname="demo"\nversion="0.1.0"\nedition="2021"\n')
        self.verify(file, "cargo test --test math", "cargo test", b"addition ... ok")
        (self.root / file).write_text("noop")
        pkg.write_text(pkg.read_text()+"autotests=false\n")
        self.assertNotIn("--test math", str(self.options()))

    def test_maven(self):
        file = "src/test/java/demo/MathTest.java"
        (self.root / file).parent.mkdir(parents=True)
        (self.root / file).write_text("package demo;\npublic class MathTest {\n"
                                     "@org.junit.Test public void addition() { org.junit.Assert.assertEquals(5,2+3); }\n}\n")
        (self.root / "pom.xml").write_text(POM)
        self.verify(file, "mvn -Dtest=demo.MathTest test", "mvn test", b"Tests run: 1")


if __name__ == "__main__":
    unittest.main(verbosity=2)
