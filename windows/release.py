#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Build a Windows x64 ZIP and its pinned MSYS2 source companion from Git HEAD."""
import argparse
import concurrent.futures
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tarfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]
MIRROR = "https://repo.msys2.org/msys/"
# The published libffi source predates the removal of two package group labels.
# Include the exact recipe identified by the binary's .BUILDINFO as well.
FFI_RECIPE = "https://raw.githubusercontent.com/msys2/MSYS2-packages/f90a2ecd5b7a4e34bd65ea53da630dd785bac73e/libffi/PKGBUILD"
BINARY = "baash-windows-x64.zip"
SOURCES = "baash-windows-msys2-sources.zip"


def sha(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def fetch(args, files):
    def one(name):
        url, digest = files[name]
        if not re.fullmatch(r"[a-zA-Z0-9+_.~-]+", name) or name in (".", ".."):
            raise ValueError(f"Bad package name {name}")
        path = args.workspace / "cache" / name
        if args.cache and (args.cache / name).is_file():
            shutil.copyfile(args.cache / name, path)
        elif args.offline:
            raise FileNotFoundError(name)
        else:
            subprocess.run(["curl.exe" if os.name == "nt" else "curl", "--fail", "--silent",
                            "--show-error", "--location", "--proto", "=https", "--retry", "3",
                            "--max-time", "600", "-o", path, url], check=True)
        if sha(path) != digest:
            raise ValueError(f"SHA256 mismatch for {name}")

    with concurrent.futures.ThreadPoolExecutor(5) as pool:
        list(pool.map(one, files))


def recipe(path):
    with tarfile.open(path, "r|*") as archive:
        for entry in archive:
            if entry.isfile() and entry.name.endswith("/PKGBUILD"):
                return hashlib.file_digest(archive.extractfile(entry), "sha256").hexdigest()
    raise ValueError(f"No PKGBUILD in {path.name}")


def sources(args, runtime):
    cache = args.workspace / "cache"
    pins = json.loads((ROOT / "windows/msys2-sources.json").read_text())
    rows = []
    for package, (name, digest, _) in sorted(runtime.items()):
        with tarfile.open(cache / name, "r|*") as binary:
            for entry in binary:
                if entry.name == ".BUILDINFO":
                    lines = binary.extractfile(entry).read().decode().splitlines()
                    break
            else:
                raise ValueError(f"Missing .BUILDINFO in {name}")
        info = dict(line.split(" = ", 1) for line in lines if " = " in line)
        if info["pkgname"] != package:
            raise ValueError(f"Package mismatch in {name}")
        source = f"{info['pkgbase']}-{info['pkgver']}.src.tar.zst"
        rows.append(dict(binary=name, binary_sha256=digest, source=source,
                         source_sha256=pins[source], pkgbuild_sha256=info["pkgbuild_sha256sum"]))
    if set(pins) != {row["source"] for row in rows}:
        raise ValueError("Update windows/msys2-sources.json to match the runtime packages")
    fetch(args, {name: (MIRROR + "sources/" + name, digest) for name, digest in pins.items()})
    recipes = {name: recipe(cache / name) for name in pins}
    supplements = {}
    for row in rows:
        source = row["source"]
        if recipes[source] == row["pkgbuild_sha256"]:
            continue
        if source != "libffi-3.8.3-1.src.tar.zst":
            raise ValueError(f"PKGBUILD mismatch in {source}")
        fetch(args, {"libffi.PKGBUILD": (FFI_RECIPE, row["pkgbuild_sha256"])})
        supplements["libffi.PKGBUILD"] = row["pkgbuild_sha256"]
        row.update(use_recipe="libffi.PKGBUILD", recipe_url=FFI_RECIPE)

    with zipfile.ZipFile(args.workspace / SOURCES, "x", zipfile.ZIP_STORED) as out:
        sums = pins | supplements
        for name in sorted(sums):
            out.write(cache / name, name)
        out.writestr("SHA256SUMS", "".join(f"{sums[name]}  {name}\n" for name in sorted(sums)))
        out.writestr("index.json", json.dumps(rows, indent=2) + "\n")
        out.writestr("README.txt", "MSYS2 runtime sources for BAASH Windows x64\n\n"
                     "See index.json for the source archive and build recipe for each binary.\n"
                     "Extract each .src.tar.zst separately. For any use_recipe entry replace\n"
                     "the extracted PKGBUILD with that file before building with MSYS2 makepkg.\n"
                     "The libffi recipe differs only in two package group labels.\n"
                     "Original source archives: https://repo.msys2.org/msys/sources/\n"
                     "BAASH and vendored Rust crates are in the separate BAASH source release.\n")
    print(f"Matched {len(rows)} binary packages to {len(pins)} source archives", flush=True)


def vendor(args):
    # Extract LF sources from the commit even when the runner checks out CRLF.
    tree = args.workspace / "src"
    tree.mkdir()
    git = ["git", "-c", "core.autocrlf=false", "-C", str(ROOT)]
    revision = subprocess.check_output(git + ["rev-parse", "HEAD"]).decode().strip()
    archive = args.workspace / "checkout.tar"
    subprocess.run(git + ["archive", "--format=tar", "-o", archive, revision], check=True)
    with tarfile.open(archive) as tar:
        tar.extractall(tree, filter="data")
    (tree / "REVISION").write_text(revision + "\n", newline="\n")
    (tree / ".cargo").mkdir()
    cmd = ["cargo", "vendor", "--locked", "--versioned-dirs",
           "--manifest-path", "engine/Cargo.toml", "vendor"]
    if args.offline:
        cmd.append("--offline")
    with (tree / ".cargo/config.toml").open("wb") as file:
        subprocess.run(cmd, cwd=tree, check=True, stdout=file)
    return tree


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--workspace", type=Path, required=True, help="fresh, short local path outside checkout")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--cache", type=Path, help="optional directory of pinned files, read only")
    parser.add_argument("--offline", action="store_true", help="use --cache and local Cargo registry only")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--sources-only", action="store_true", help="verify and bundle MSYS2 runtime sources only")
    mode.add_argument("--build-only", action="store_true", help="build and test Windows ZIP only")
    args = parser.parse_args()
    args.workspace = args.workspace.resolve()
    args.out = args.out.resolve()
    if sys.version_info < (3, 14):
        parser.error("Use Python 3.14 or newer with zstd support")
    if not args.sources_only and (os.name != "nt" or re.search(r"\s", str(args.workspace))):
        parser.error("Build on Windows with a short workspace path without spaces")
    if args.workspace.is_relative_to(ROOT) or args.out.is_relative_to(args.workspace):
        parser.error("Choose a workspace outside the checkout and keep output outside the workspace")
    args.workspace.mkdir(parents=True, exist_ok=True)
    (args.workspace / "cache").mkdir()
    args.out.mkdir(parents=True, exist_ok=True)
    packages = json.loads((ROOT / "windows/msys2.json").read_text())
    needed = packages["run"] if args.sources_only else (packages["build"] | packages["run"])
    fetch(args, {name: (MIRROR + "x86_64/" + name, digest) for name, digest, _ in needed.values()})
    files = []
    if not args.build_only:
        sources(args, packages["run"])
        files.append(args.workspace / SOURCES)
    if not args.sources_only:
        tree = vendor(args)
        subprocess.run([sys.executable, "-u", tree / "windows/package.py", args.workspace, "--offline"],
                       cwd=tree, check=True)
        files.append((args.workspace / "BAASH.zip").rename(args.workspace / BINARY))
    for file in files:
        with zipfile.ZipFile(file) as archive:
            if archive.testzip() is not None:
                raise ValueError(f"Damaged ZIP {file.name}")
        target = args.out / file.name
        with file.open("rb") as src, target.open("xb") as dst:
            shutil.copyfileobj(src, dst)
        print(sha(target), file.name, flush=True)


if __name__ == "__main__":
    main()
