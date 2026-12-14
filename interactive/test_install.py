#!/usr/bin/env python3
"""Check extracted archives and exercise installation inside a temporary root."""
# SPDX-License-Identifier: GPL-3.0-or-later
import argparse
import hashlib
import re
from pathlib import Path
import shutil
import subprocess
import tempfile
import tomllib


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def verify(source, binary):
    subprocess.run(["sha256sum", "--quiet", "-c", "SHA256SUMS"], cwd=binary, check=True)
    for name in ["COPYING", "README.md", "CONTRIBUTING.md", "REVISION",
                 "interactive/project.bash", "interactive/project.zsh", "interactive/project.fish",
                 "interactive/project.ps1", "interactive/trial.py", "interactive/demo.sh"]:
        assert digest(source / name) == digest(binary / name), name
    for folder in ("docs", "examples/script", "brand", "editors"):
        for path in (source / folder).rglob("*"):
            if path.is_file():
                assert digest(path) == digest(binary / path.relative_to(source)), path
    for document in [*binary.glob("*.md"), *binary.glob("docs/*.md")]:
        for link in re.findall(r"\]\(([^ )]+)\)", document.read_text()):
            target = link.split("#")[0]
            if target and "://" not in target:
                assert (document.parent / target).exists(), (document.name, target)
    assert digest(binary / "Cargo.lock") == digest(source / "engine/Cargo.lock")
    packages = tomllib.loads((binary / "Cargo.lock").read_text())["package"]
    for package in packages:
        if "source" in package:
            name = f"{package['name']}-{package['version']}"
            assert (source / "vendor" / name / ".cargo-checksum.json").is_file(), name
            assert (binary / "licenses" / name / "NOTICE").is_file(), name
    license_file, = (binary / "licenses").glob("libgit2-sys-*/libgit2/COPYING")
    assert "LINKING EXCEPTION" in license_file.read_text()


def exercise(build, prior, source, binary):
    with tempfile.TemporaryDirectory() as work:
        root = Path(work)
        home = root / "home"
        home.mkdir()
        target = root / "usr/local/bin/baash"
        profiles = [home / f for f in (".profile", ".bashrc", ".bash_history",
                                       ".inputrc", ".local/share/baash/history.sqlite3")]
        for f in profiles:
            f.parent.mkdir(parents=True, exist_ok=True)
            f.write_bytes(b"fixture\n")
        protected = {f: digest(f) for f in profiles + [Path("/bin/bash"), prior]}
        env = dict(PATH="/usr/bin:/bin", HOME=str(home), LC_ALL="C.UTF-8")

        def intact():
            for f, original in protected.items():
                assert digest(f) == original, f
            assert sorted(p for p in home.rglob("*") if p.is_file()) == sorted(profiles)

        def make(goal):
            subprocess.run(["make", "-C", build, "prefix=/usr/local",
                            f"DESTDIR={root}", goal], check=True, timeout=180)
            intact()

        def smoke(exe):
            assert subprocess.check_output([exe, "--noprofile", "--norc", "-c",
                                            "printf '%s' 'a b'"], cwd=home, env=env) == b"a b"
            result = subprocess.check_output([exe, "--script", "run",
                                              source / "examples/script/rows.baax"],
                                             cwd=home, env=env)
            assert b"nightly backup.tar" in result
            intact()

        make("install")
        assert [p for p in (root / "usr").rglob("*") if p.is_file()] == [target]
        smoke(target)
        make("uninstall")
        assert not target.exists()
        shutil.copy2(prior, target)
        backup = root / "previous"
        shutil.copy2(target, backup)
        make("install")
        assert digest(prior) != digest(target)
        smoke(target)
        shutil.copy2(binary / "baash", target)
        smoke(target)
        backup.replace(target)
        assert digest(target) == digest(prior)
        assert subprocess.check_output([target, "--norc", "-c", "echo restored"],
                                       env=env, cwd=home) == b"restored\n"
        make("uninstall")
        assert not target.exists()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for option in ("build", "prior", "source", "binary"):
        parser.add_argument(option, type=lambda s: Path(s).resolve(strict=True))
    args = parser.parse_args()
    verify(args.source, args.binary)
    exercise(**vars(args))
    print("PASS: archive notices, clean install, upgrade, rollback and uninstall")
