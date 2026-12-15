#!/usr/bin/env python3
"""Run BAASH against a real PTY with an isolated home and seeded history."""
# SPDX-License-Identifier: GPL-3.0-or-later
import contextlib
import fcntl
import os
from pathlib import Path
import pty
import select
import signal
import struct
import subprocess
import sys
import tempfile
import termios
import time
import unittest

SHELL = str(Path(sys.argv.pop(1) if len(sys.argv) > 1 else './baash').resolve())
PROMPT = b'test$ '
HINT = b'\x1b[2;3m'
COMMAND = b'\x1b[1;36m'
RIGHT = b'\x1b[C'


class Terminal:
    def __init__(self, fd):
        self.fd = fd

    def send(self, keys=b'', until=None):
        if keys:
            os.write(self.fd, keys)
        deadline = time.monotonic() + 4
        data = b''
        while time.monotonic() < deadline:
            # A Windows fork may take longer than the original 60 ms
            # quiet window, especially during a cold project lookup.
            wait = 0.06
            # A menu lookup has a 300 ms deadline. A busy Darwin host
            # can take more than one 60 ms quiet period to issue the first byte.
            if sys.platform == "darwin" and not data and b"\x18" in keys:
                wait = 0.4
            if sys.platform in ("cygwin", "msys") and not until:
                if not data or (b"\x18" in keys and b"\r" not in data):
                    wait = 0.8
            if select.select([self.fd], [], [], wait)[0]:
                data += os.read(self.fd, 65536)
                if until and until in data:
                    return data
            elif not until:
                return data
        raise AssertionError((keys, until, data))

    def submit(self, line=b''):
        return self.send(line + b'\r', PROMPT)


@contextlib.contextmanager
def session(*args, history=b'echo first\necho final value\n', width=80,
            inputrc=b'', legacy_theme=True, **options):
    with tempfile.TemporaryDirectory() as home:
        hist = Path(home, 'history')
        hist.write_bytes(history)
        rc = Path(home, 'inputrc')
        rc.write_bytes(inputrc)
        env = dict(HOME=home, HISTFILE=str(hist), INPUTRC=str(rc), PS1='test$ ',
                   PS2='more> ', TERM='xterm-256color', LC_ALL='en_US.UTF-8' if sys.platform == 'darwin' else 'C.UTF-8',
                   PATH='/usr/bin:/bin')
        # Legacy assertions compare Ember bytes. The Ridge default is
        # tested with an unmodified environment by the palette tests.
        if legacy_theme:
            env.update(BAASH_THEME="ember", BAASH_MENU_BG="terminal")
        env.update(options)
        pid, fd = pty.fork()
        if pid == 0:
            os.chdir(home)
            fcntl.ioctl(0, termios.TIOCSWINSZ, struct.pack('HHHH', 24, width, 0, 0))
            os.execve(SHELL, [SHELL, '--noprofile', '--norc', *args, '-i'], env)
        try:
            term = Terminal(fd)
            term.pid = pid
            term.send(until=PROMPT)
            yield term
        finally:
            os.close(fd)
            with contextlib.suppress(ProcessLookupError):
                os.kill(pid, signal.SIGKILL)
            os.waitpid(pid, 0)


class Tests(unittest.TestCase):
    def test_tiny_paste(self):
        for locale in ("C", "en_US.UTF-8" if sys.platform == "darwin" else "C.UTF-8"):
            for mode in ("vi", "emacs"):
                with self.subTest(locale=locale, mode=mode), session(
                    width=15, LC_ALL=locale, inputrc=f"set editing-mode {mode}\n".encode()
                ) as t:
                    data = b"v=" + b"x" * 8192
                    t.send(b"\x1b[200~" + data + b"\x1b[201~")
                    # A narrow terminal can repaint PS1 in the middle of
                    # the paste. Wait for the computed length, which cannot
                    # appear in the echoed input, before declaring success.
                    t.send(b'\recho ${#v}\r', until=b'8192\r\n')

    def test_identity(self):
        out = subprocess.check_output([SHELL, '--version'])
        self.assertIn(b'BAASH ', out)
        self.assertIn(b'GNU bash, version ', out)

    def test_script(self):
        result = subprocess.run([SHELL, '-c', '''
            a=(one "two three")
            [[ $BASH_VERSION == 5.* ]] || exit 99
            printf "<%s>\\n" "${a[@]}"
            set -o pipefail
            (exit 17) | cat
        '''], capture_output=True)
        self.assertEqual((result.stdout, result.stderr, result.returncode),
                         (b'<one>\n<two three>\n', b'', 17))

    def test_enter_ignores_hint(self):
        with session() as t:
            self.assertIn(HINT + b'inal value', t.send(b'echo f'))
            out = t.submit()
            self.assertIn(b'f\r\n', out)
            self.assertNotIn(b'final value', out)
            self.assertNotIn(b'inal value', t.submit(b'history 2'))

    def test_accept(self):
        for key in (RIGHT, b'\x1bOC', b'\x06'):
            with self.subTest(key=key), session() as t:
                self.assertIn(HINT + b'inal value', t.send(b'echo f'))
                self.assertNotIn(b'\r\n', t.send(key))
                self.assertIn(b'final value\r\n', t.submit())

    def test_word(self):
        with session() as t:
            t.send(b'echo f')
            self.assertIn(b'inal', t.send(b'\x1bf'))
            self.assertIn(b'final\r\n', t.submit())

    def test_undo(self):
        with session() as t:
            t.send(b'echo f')
            t.send(RIGHT)
            t.send(b'\x1f')
            self.assertIn(b'f\r\n', t.submit())

    def test_move(self):
        with session() as t:
            t.send(b'echo f')
            t.send(b'\x02')
            t.send(RIGHT)
            self.assertIn(b'f\r\n', t.submit())

    def test_styles(self):
        with session() as t:
            out = t.send(b'echo "$HOME" | cat # note')
            for token in (COMMAND + b'echo', b'\x1b[32m"', b'\x1b[33m$HOME',
                          b'\x1b[1;35m|', COMMAND + b'cat', b'\x1b[2m# note'):
                self.assertIn(token, out)

    def test_cancel(self):
        with session() as t:
            t.send(b'echo f')
            t.send(b'\x03', PROMPT)
            self.assertIn(b'fine\r\n', t.submit(b'echo fine'))

    def test_opt_out(self):
        for opts, kwargs in [(['--vanilla'], {}), (['--posix'], {}),
                             ([], {'NO_COLOR': '1'}), ([], {'TERM': 'dumb'})]:
            with self.subTest(kwargs=kwargs, opts=opts), session(*opts, **kwargs) as t:
                out = t.send(b'echo f')
                self.assertNotIn(COMMAND, out)
                self.assertNotIn(HINT, out)
                t.send(RIGHT)
                self.assertIn(b'f\r\n', t.submit())

    def test_settings(self):
        with session(BAASH_HIGHLIGHT='0') as t:
            out = t.send(b'echo f')
            self.assertNotIn(COMMAND, out)
            self.assertIn(HINT, out)
        with session() as t:
            t.submit(b'BAASH_SUGGESTIONS=0')
            out = t.send(b'echo f')
            self.assertIn(COMMAND, out)
            self.assertNotIn(HINT, out)

    def test_no_history(self):
        with session() as t:
            t.submit(b'set +o history')
            self.assertNotIn(HINT, t.send(b'echo f'))

    def test_private_input(self):
        with session(history=b' echo hidden\necho bad\x1b[2J\necho bad\tstuff\n') as t:
            self.assertNotIn(HINT, t.send(b' echo h'))
            t.send(b'\x15')
            out = t.send(b'echo b')
            self.assertNotIn(HINT, out)
            self.assertNotIn(b'\x1b[2J', out)

    def test_read_builtin(self):
        with session() as t:
            t.send(b'read -e -p "data> " x\r', b'data> ')
            out = t.send(b'echo f')
            self.assertNotIn(HINT, out)
            self.assertNotIn(COMMAND, out)
            t.submit()
            self.assertIn(b'echo f\r\n', t.submit(b'echo "$x"'))

    def test_secondary_prompt(self):
        with session() as t:
            t.send(b'echo "\r', b'more> ')
            out = t.send(b'echo f')
            self.assertNotIn(HINT, out)
            self.assertNotIn(COMMAND, out)

    def test_narrow(self):
        with session(width=15) as t:
            self.assertNotIn(HINT, t.send(b'echo f'))
            t.send(RIGHT)
            self.assertIn(b'f\r\n', t.submit())

    def test_custom_key(self):
        with session(inputrc=b'"\\C-f": beginning-of-line\n') as t:
            t.send(b'echo f')
            t.send(b'\x06')
            self.assertIn(b'ok echo f\r\n', t.submit(b'echo ok '))

    def test_tab_keeps_typing_in_path(self):
        for theme in ('ember', 'glacial', 'ridge'):
            with self.subTest(theme=theme), session(BAASH_THEME=theme) as t:
                t.submit(b'mkdir -p workspace/{api,app}/src')
                for keys in (b'echo wo\t', b'ap\t', b'i\t', b's\t'):
                    self.assertNotIn(b'Matches', t.send(keys))
                self.assertIn(b'workspace/api/src/file\r\n', t.submit(b'file'))

    def test_repeat_tab_after_edit(self):
        with session() as t:
            t.submit(b"complete -W 'ab ac b' echo")
            self.assertNotIn(b'Matches', t.send(b'echo \t'))
            self.assertNotIn(b'Matches', t.send(b'a\t'))
            self.assertIn(b'Matches 1/2', t.send(b'\t'))
            t.send(b'c\x07')
            self.assertNotIn(b'Matches', t.send(b'\t'))
            self.assertIn(b'ac\r\n', t.submit(b'c'))

    def test_tab_preferences(self):
        with session() as t:
            t.submit(b"complete -W 'alpha beta' echo")
            t.submit(b'BAASH_TAB=bash')
            output = t.send(b'echo \t\t')
            self.assertIn(b'beta', output)
            self.assertNotIn(b'Matches', output)
            self.assertIn(b'History', t.send(b'\x15\x12'))
            t.send(b'\x07')
            t.submit(b'BAASH_TAB=menu')
            self.assertIn(b'Matches', t.send(b'echo \t'))
            t.send(b'\x07\x15')
            t.submit(b'unset BAASH_TAB')
            self.assertNotIn(b'Matches', t.send(b'echo \t'))
            self.assertIn(b'Matches', t.send(b'\t'))

    def test_completion_choices(self):
        for key, value in [(b'\t', b'beta'), (b'\x1b[B', b'beta'),
                           (b'\x1b[A', b'charlie'), (b'\x1b[Z', b'charlie'),
                           (b'\x0e', b'beta'), (b'\x10', b'charlie')]:
            with self.subTest(key=key), session() as t:
                t.submit(b"complete -W 'alpha beta charlie' echo")
                self.assertIn(b'Matches 1/3', t.send(b'echo \t\t'))
                t.send(key)
                self.assertNotIn(PROMPT, t.send(b'\r'))
                self.assertIn(value + b'\r\n', t.submit())

    def test_fuzzy_filter_and_empty(self):
        with session() as t:
            t.submit(b"complete -W 'branch checkout switch status' echo")
            t.send(b'echo \t\t')
            self.assertIn(b'No matches', t.send(b'zz'))
            self.assertNotIn(PROMPT, t.send(b'\r'))
            t.send(b'\x7f\x7fCkt')
            t.send(b'\r')
            self.assertIn(b'checkout\r\n', t.submit())

    def test_completion_cancel(self):
        for key in (b'\x07', b'\x1b'):
            with self.subTest(key=key), session() as t:
                t.submit(b"complete -W 'one only' echo")
                t.send(b'echo on\t\t')
                t.send(b'ly')
                t.send(key)
                time.sleep(0.10)
                self.assertIn(b'on\r\n', t.submit())

    def test_common_prefix_and_undo(self):
        with session() as t:
            t.submit(b"complete -W 'deploy describe' echo")
            first = t.send(b'echo d\t')
            self.assertNotIn(b'Matches', first)
            self.assertIn(b'Matches 1/2', t.send(b'\t'))
            t.send(b'\r')
            t.send(b'\x1f')
            self.assertIn(b'de\r\n', t.submit())

    def test_single_completion(self):
        with session() as t:
            t.submit(b"complete -W 'alpha beta' echo")
            self.assertNotIn(b'Matches', t.send(b'echo al\t'))
            self.assertIn(b'alpha\r\n', t.submit())

    def test_quote_filename(self):
        for line in (b'echo sp', b'echo "sp', b"echo 'sp"):
            with self.subTest(line=line), session() as t:
                t.submit(b"touch 'space file' 'special' 'spring'")
                self.assertIn(b'Matches', t.send(line + b'\t\t'))
                t.send(b'\r')
                self.assertIn(b'space file\r\n', t.submit())

    def test_directory_suffix(self):
        with session() as t:
            t.submit(b'mkdir docs downloads')
            t.send(b'echo do\t\t')
            t.send(b'\r')
            self.assertIn(b'docs/file\r\n', t.submit(b'file'))

    def test_programmable_nospace(self):
        with session() as t:
            t.submit(b"complete -o nospace -W 'ab ac' echo")
            t.send(b'echo a\t\t')
            t.send(b'\r')
            self.assertIn(b'abZ\r\n', t.submit(b'Z'))

    def test_large_completion_fallback(self):
        with session(width=100) as t:
            t.submit(b'''_many() { local i; COMPREPLY=(); for ((i=0;i<3000;i++)); do COMPREPLY+=("$i-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"); done; }; complete -F _many echo''')
            result = t.send(b"echo \t\t", until=b"3000")
            self.assertNotIn(b"Matches", result)
            self.assertIn(b"3000", result)
            t.send(b"n")
            self.assertIn(b"kept\r\n", t.submit(b"kept"))

    def test_completion_provider_interrupt(self):
        with session() as t:
            t.submit(b"_slow() { sleep 5; COMPREPLY=(stale); }; complete -F _slow echo")
            t.send(b"echo wait\t")
            t.send(b"\x03", until=PROMPT)
            self.assertIn(b"ready\r\n", t.submit(b"echo ready"))

    def test_completion_provider_error(self):
        with session() as t:
            t.submit(b"_none() { return 1; }; complete -F _none echo")
            self.assertNotIn(b"Matches", t.send(b"echo draft\t"))
            self.assertIn(b"draft\r\n", t.submit())

    def test_menu_interrupt(self):
        with session() as t:
            t.submit(b"complete -W 'alpha beta' echo")
            t.send(b'echo \t\t')
            t.send(b'\x03', PROMPT)
            self.assertIn(b'ok\r\n', t.submit(b'echo ok'))

    def test_completion_paste(self):
        with session() as t:
            t.submit(b"complete -W 'ab ac' echo")
            t.send(b'echo a\t\t')
            t.send(b'\x1b[200~PASTE\x1b[201~')
            self.assertIn(b'aPASTE\r\n', t.submit())

    def test_menu_opt_out(self):
        for opts, kwargs in [(['--vanilla'], {}), ([], {'BAASH_MENU': '0'}),
                             ([], {'width': 25}), ([], {'TERM': 'dumb'}),
                             ([], {'inputrc': b'"\\C-i": beginning-of-line\n'})]:
            with self.subTest(kwargs=kwargs), session(*opts, **kwargs) as t:
                t.submit(b"complete -W 'alpha beta' echo")
                self.assertNotIn(b'Matches', t.send(b'echo \t\t'))

    def test_unicode_choices(self):
        with session() as t:
            t.submit("complete -o nosort -W 'caffè 猫' echo".encode())
            self.assertIn('猫'.encode(), t.send(b'echo \t\t'))
            t.send(b'\t\r')
            self.assertIn('猫\r\n'.encode(), t.submit())

    def test_utf8_history(self):
        for text, prefix in [('caffè 猫 🚲', 'caffè '), ('cafe\u0301', 'c'),
                             ('日本語', '日'), ('κόσμος', 'κό')]:
            with self.subTest(text=text), session(history=('echo '+text+'\n').encode()) as t:
                out = t.send(('echo '+prefix).encode())
                self.assertIn(HINT + text[len(prefix):].encode(), out)
                t.send(RIGHT)
                self.assertIn(text.encode() + b'\r\n', t.submit())

    def test_utf8_width(self):
        # 6 prompt cells, 5 for echo and a space, 4 for two double-width glyphs.
        for width, allowed in [(15, False), (16, True)]:
            with session(history='echo 猫猫\n'.encode(), width=width) as t:
                self.assertEqual(HINT in t.send(b'echo '), allowed)

    def test_invisible_or_invalid_history(self):
        for suffix in [b'\x80', b'\xc0\xaf', b'\xe7\x8c', b'\x7f', b'\xc2\x9b',
                       '\u202eabc'.encode(), '\u200b'.encode(), '\u0301'.encode()]:
            with self.subTest(suffix=suffix), session(history=b'echo '+suffix+b'\n') as t:
                self.assertNotIn(HINT, t.send(b'echo '))
        with session(history='echo 猫\n'.encode(), LC_ALL='C') as t:
            self.assertNotIn(HINT, t.send(b'echo '))

    def test_unicode(self):
        with session(width=24) as t:
            value = 'caffè 猫 🚲 caffè 猫 🚲'.encode()
            t.send(b'echo ' + value)
            self.assertIn(value + b'\r\n', t.submit())


if __name__ == '__main__':
    unittest.main(verbosity=2)
