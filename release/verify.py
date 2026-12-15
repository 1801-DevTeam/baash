#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fail closed unless every platform and its source comes from the same commit."""
from pathlib import Path
import hashlib
import json
import re
import sys
import tarfile
import zipfile


def require(ok, message):
    if not ok:
        raise SystemExit(message)


def digest(stream):
    return hashlib.file_digest(stream, "sha256").hexdigest()


def verify(folder, revision):
    require(re.fullmatch("[0-9a-f]{40}", revision), "Expected full commit ID")
    archives = ["baash-linux-x86_64.tar.gz", "baash-macos-arm64.tar.gz",
                "baash-macos-x86_64.tar.gz", "baash-source.tar.gz"]
    windows = "baash-windows-x64.zip"
    msys = "baash-windows-msys2-sources.zip"
    names = archives + [windows, msys]
    require(set(p.name for p in folder.iterdir()) == set(names), "Unexpected or missing release files")
    for archive in archives:
        with tarfile.open(folder / archive) as tar:
            paths = [m.name for m in tar]
            root, = {path.split("/")[0] for path in paths}
            prefix = root + "/"
            rev = tar.extractfile(prefix + "REVISION").read().decode().strip()
            require(rev == revision, "Revision mismatch in " + archive)
            require(prefix + "COPYING" in paths, "Missing license")
            if archive == "baash-source.tar.gz":
                require(any(p.startswith(prefix + "vendor/") for p in paths), "Missing vendor source")
                require(prefix + ".cargo/config.toml" in paths, "Missing Cargo config")
                require(prefix + "windows/msys2-sources.json" in paths, "Missing Windows source lock")
            else:
                require(tar.getmember(prefix + "baash").mode & 0o111, "Missing executable")
                require(prefix + "SHA256SUMS" in paths, "Missing internal manifest")
    with zipfile.ZipFile(folder / windows) as package:
        require(package.read("BAASH/REVISION").decode().strip() == revision, "Windows revision mismatch")
        for path in ("BAASH/baash.exe", "BAASH/usr/bin/baash.exe", "BAASH/COPYING"):
            package.getinfo(path)
        for line in package.read("BAASH/SHA256SUMS").decode().splitlines():
            sha, name = line.split("  ", 1)
            with package.open("BAASH/" + name) as f:
                require(digest(f) == sha, name)
    sources = json.loads(Path("windows/msys2-sources.json").read_text())
    with zipfile.ZipFile(folder / msys) as bundle:
        entries = {Path(p).name: p for p in bundle.namelist()}
        for name, sha in sources.items():
            with bundle.open(entries[name]) as f:
                require(digest(f) == sha, name)
    with (folder / "SHA256SUMS").open("x", encoding="ascii", newline="\n") as out:
        for name in sorted(names):
            with (folder / name).open("rb") as f:
                out.write(f"{digest(f)}  {name}\n")


if __name__ == "__main__":
    verify(Path(sys.argv[1]), sys.argv[2])
