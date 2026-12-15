#!/usr/bin/env python3
"""Capture reproducible terminal frames from two real BAASH sessions in tmux."""
# SPDX-License-Identifier: GPL-3.0-or-later
import argparse
import contextlib
import json
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import tempfile
import time

COLS, ROWS = 76, 14
SGR = re.compile(r'\x1b\[[\d;]*m')


class Session:
    def __init__(self, path, home, binary):
        self.socket = str(home / 'tmux.sock')
        self.frames = []
        self.path = path
        self.env = dict(HOME=str(home), TERM='xterm-256color', LC_ALL='C.UTF-8',
                        INPUTRC='/dev/null', HISTFILE=str(home / 'history'), PATH='/usr/bin:/bin',
                        GIT_CONFIG_NOSYSTEM='1', GIT_PAGER='cat', BAASH_PROMPT='compact',
                        BAASH_THEME='ridge', BAASH_MENU_BG='opaque')
        shell = home / 'bin' / 'baash'
        shell.parent.mkdir()
        shell.symlink_to(binary)
        self.env['PATH'] = str(shell.parent) + ':' + self.env['PATH']
        self.prompt = '~/' + path.name

    def tmux(self, *args):
        return subprocess.check_output(
            ['tmux', '-S', self.socket, '-f', '/dev/null', *args],
            text=True, timeout=5, cwd=self.path, env=self.env)

    @contextlib.contextmanager
    def run(self):
        cmd = shlex.join(['env', '-i'] + [f'{k}={v}' for k, v in self.env.items()] +
                         ['baash', '--noprofile', '--norc', '-i'])
        self.tmux('new-session', '-d', '-x', str(COLS), '-y', str(ROWS), cmd)
        try:
            self.wait(self.prompt)
            yield self
        finally:
            self.tmux('kill-server')

    def wait(self, needle):
        deadline = time.monotonic() + 6
        while True:
            output = self.tmux('capture-pane', '-p')
            if needle in output:
                return
            if time.monotonic() > deadline:
                raise RuntimeError(f'Cannot find {needle!r}\n{output}')
            time.sleep(.025)

    def hold(self, ms, *, poster=False, keys=()):
        ansi = self.tmux('capture-pane', '-p', '-e').rstrip()
        cells = SGR.sub('', ansi)
        if '/tmp/' in cells or '\x1b' in cells:
            raise RuntimeError(cells)
        if ms >= 300:
            print(f'\n{ms} ms\n{cells}')
        cursor = list(map(int, self.tmux(
            'display-message', '-p', '#{cursor_x} #{cursor_y}').split()))
        self.frames.append(dict(ms=ms, ansi=ansi, cursor=cursor, poster=poster, keys=keys))

    def keys(self, *keys):
        self.tmux('send-keys', *keys)

    def type(self, line, speed=60):
        start = int(self.tmux('display-message', '-p', '#{cursor_x}'))
        for i, char in enumerate(line):
            self.keys('-l', char)
            deadline = time.monotonic() + 2
            while int(self.tmux('display-message', '-p', '#{cursor_x}')) != start + i + 1:
                if time.monotonic() > deadline:
                    raise RuntimeError(self.tmux('capture-pane', '-p'))
                time.sleep(.015)
            self.hold(speed + (60 if char == ' ' else 0))

    def save(self, output):
        output.write_text(json.dumps(self.frames, ensure_ascii=False), encoding='utf-8')


def project(home, laravel, binary, output):
    path = home / 'shop'
    shutil.copytree(laravel, path, symlinks=True,
                    ignore=shutil.ignore_patterns('.git', '.env', 'node_modules'))
    session = Session(path, home, binary)
    test = path / 'tests/Unit/CartTest.php'
    if any(entry.is_symlink() for entry in (test, test.parent, test.parent.parent)):
        raise ValueError('Use a clean Laravel test tree without symlinks')
    test.write_text(r"""<?php
namespace Tests\Unit;
use PHPUnit\Framework\TestCase;

class CartTest extends TestCase
{
    public function test_empty_cart_has_no_items(): void
    {
        $this->assertSame(0, array_sum([]));
    }
}
""")
    for args in [['init', '-q', '-b', 'main'], ['add', '--', 'tests'],
                 ['-c', 'user.name=Demo', '-c', 'user.email=demo@example.invalid',
                  'commit', '-qm', 'Test an empty cart']]:
        subprocess.run(['git', *args], env=session.env, cwd=path, check=True)
    test.write_text(test.read_text().removesuffix('}\n') + """
    public function test_quantities_add_up(): void
    {
        $this->assertSame(5, array_sum([2, 3]));
    }
}
""")
    with session.run() as t:
        t.hold(400)
        t.type('git diff --name-only')
        t.hold(300)
        t.keys('Enter')
        t.wait('tests/Unit/CartTest.php')
        t.hold(850)
        t.keys('C-x', 'p')
        t.wait('Unstaged test')
        t.hold(2600, poster=True, keys=('Ctrl-X', 'p'))
        t.keys('Enter')
        t.wait('$ php artisan test tests/Unit/CartTest.php')
        time.sleep(.08)
        t.hold(900, keys=('Enter',))
        t.hold(300)
        t.keys('Enter')
        t.wait('2 passed (2 assertions)')
        time.sleep(.1)
        t.hold(950, keys=('Enter',))
        t.hold(1550)
        t.save(output / 'project.json')

        t.keys('C-l')
        time.sleep(.1)
        t.keys('-l', r"printf '%s\n' paid unpaid | grep refunded | wc -l")
        t.keys('Enter')
        t.wait('\n0\n')
        time.sleep(.1)
        t.keys('C-x', 'i')
        t.wait('no matches')
        t.keys('Down', 'Down')
        t.wait('3/5')
        t.frames.clear()
        t.hold(1000, poster=True, keys=('Ctrl-X', 'i'))
        t.save(output / 'pipeline.json')
        t.keys('C-g')
        for command, result in [
            ('php artisan --version', 'Laravel Framework'),
            ('php artisan route:list', 'Showing'),
            ('php artisan test --filter=Cart', '2 passed'),
            ('git diff --stat', 'changed'),
            ('php artisan test --filter=quantities', '1 passed'),
        ]:
            t.keys('C-l')
            time.sleep(.06)
            t.keys('-l', command)
            t.keys('Enter')
            t.wait(result)
            time.sleep(.15)
        t.keys('C-l')
        time.sleep(.1)
        t.keys('-l', 'git status -sb -- tests/Unit/CartTest.php')
        t.keys('Enter')
        t.wait(' M tests/Unit/CartTest.php')
        time.sleep(.1)
        t.keys('C-r')
        t.wait('History')
        t.keys('C-t')
        t.wait('Session')
        t.keys('C-t')
        t.wait('Directory')
        t.keys('-l', 'artisan')
        t.wait('/artisan')
        t.wait('php artisan test tests/Unit/CartTest.php')
        t.frames.clear()
        t.hold(1000, poster=True, keys=('Ctrl-R', 'Ctrl-T', 'Ctrl-T'))
        t.save(output / 'history.json')


def script(home, examples, binary, output):
    path = home / 'data'
    path.mkdir()
    shutil.copyfile(examples / 'report.baax', path / 'report.baax')
    shutil.copyfile(examples / 'inventory.json', path / 'inventory.json')
    with Session(path, home, binary).run() as t:
        t.keys('-l', 'head -7 report.baax')
        t.keys('Enter')
        t.wait('sort_by(.size)')
        time.sleep(.12)
        t.hold(1800)
        t.type('baash --script run report.baax --inventory inventory.json \\', 40)
        t.keys('Enter')
        time.sleep(.1)
        t.type('  --min 100MB | expand -t 24', 40)
        t.hold(400)
        t.keys('Enter')
        t.wait('build.zip')
        t.wait('nightly backup.tar')
        t.wait('240000000')
        time.sleep(.12)
        t.hold(2400, poster=True)
        t.type('baash --script test report.baax', 40)
        t.keys('Enter')
        t.wait('1 passed')
        time.sleep(.12)
        t.hold(2000)
        t.save(output / 'script.json')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('binary', type=Path)
    parser.add_argument('laravel', type=Path)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    examples = Path.cwd() / 'examples/script'
    with tempfile.TemporaryDirectory() as home:
        project(Path(home), args.laravel.resolve(), args.binary.resolve(strict=True),
                args.output)
    with tempfile.TemporaryDirectory() as home:
        script(Path(home), examples, args.binary.resolve(strict=True), args.output)
