#!/usr/bin/env python3
"""Observer setup for the private shell comparison. Never record participant input."""
# SPDX-License-Identifier: GPL-3.0-or-later
import argparse
import os
from pathlib import Path
import shutil
import subprocess


def environment(root, target):
    return dict(HOME=str(root / 'home'), PATH=f"{root}/bin:/usr/bin:/bin",
                LC_ALL="C.UTF-8", TERM=os.getenv("TERM", "xterm-256color"),
                GIT_CONFIG_NOSYSTEM="1", BAASH_TARGET=target)


def prepare(root, binary):
    if ':' in str(root):
        raise SystemExit('Choose a path without a colon for PATH')
    root.mkdir(mode=0o700)
    for name in ('home', 'bin', 'shop'):
        (root / name).mkdir()
    (root / 'bin/baash').symlink_to(binary)
    env = environment(root, 'staging')
    repo = root / 'shop'
    for name in ('api', 'web'):
        package = repo / name
        (package / 'src').mkdir(parents=True)
        (package / 'test').mkdir()
        (package / 'package.json').write_text('{"scripts":{"test":"node --test"}}\n')
        (package / 'test/math.test.mjs').write_text(
            "import test from 'node:test';\nimport assert from 'node:assert/strict';\n"
            f"test('{name} sum', () => assert.equal(2 + 2, 4));\n")
    for args in (['init', '-q', '-b', 'main'], ['add', '.'],
                 ['-c', 'user.name=trial', '-c', 'user.email=trial@example.invalid',
                  'commit', '-qm', 'base']):
        subprocess.run(['git', '-c', 'core.hooksPath=/dev/null', *args],
                       cwd=repo, env=env, check=True)
    with (repo / 'api/test/math.test.mjs').open('a') as f:
        f.write("test('api difference', () => assert.equal(5 - 2, 3));\n")
    work = repo / 'api/src'
    samples = Path(__file__).resolve().parents[1] / 'examples/script'
    for name in ('report.baax', 'inventory.json'):
        shutil.copyfile(samples / name, work / name)
    (work / 'changed.json').write_text(
        (work / 'inventory.json').read_text().replace('"size"', '"bytes"', 1))
    (work / 'preview.baax').write_text(
        'let change = fs.plan_mkdir(path("daily reports"))\nprint(change.summary)\n')
    subprocess.run([binary, '--init'], cwd=work, env=env, check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=['prepare', 'staging', 'production'])
    parser.add_argument('directory', type=Path)
    parser.add_argument('executable', type=Path, help='BAASH binary for prepare, trial shell otherwise')
    args = parser.parse_args()
    root = args.directory.absolute()
    executable = args.executable.absolute()
    if args.action == 'prepare':
        prepare(root, executable.resolve(strict=True))
        return
    os.chdir(root / 'shop/api/src')
    os.execve(executable, [str(executable), '-i'], environment(root, args.action))


if __name__ == '__main__':
    main()
