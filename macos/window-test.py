#!/usr/bin/env python3
"""Run inside a real terminal and send the isolated editor transcript to its tty."""
# SPDX-License-Identifier: GPL-3.0-or-later
import fcntl
import json
import os
import re
from pathlib import Path
import struct
import subprocess
import sys
import termios

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'interactive'))
from test import SHELL, session

assert os.isatty(0) and os.isatty(1)
subprocess.run([SHELL, '--noprofile', '--norc', '-i', '-c',
                '[[ -t 0 && -t 1 && $- == *i* ]] || exit 1; set -o pipefail; '
                '(exit 17) | cat; [[ $? == 17 ]]'], check=True)
caps = {k: os.environ[k] for k in ('TERM', 'TERM_PROGRAM', 'COLORTERM',
                                   'TERMINFO', 'TERMINFO_DIRS') if k in os.environ}
opts = dict(caps, BAASH_THEME='glacial', BAASH_MENU_BG='opaque')
with session(width=108, **opts) as shell:
    def show(keys, until=None):
        # The echoed draft can arrive before the first menu frame.
        # Wait for the requested content, then drain the rest of the frame.
        data = shell.send(keys, until=until)
        if until:
            data += shell.send()
        os.write(1, data)
        return re.sub(rb"\x1b\[[0-9;]*[a-zA-Z]", b"", data)
    assert b'Preview' in show(b'echo draft\x18n', b'Preview')
    assert b"ten latest commits" in show(b'\t', b'ten latest commits')
    for width in (40, 108):
        fcntl.ioctl(shell.fd, termios.TIOCSWINSZ, struct.pack('HHHH', 24, width, 0, 0))
        data = show(b'') + show(b'\t')
        assert b'Snippets' in data and (b'Preview' in data) == (width == 108)
    assert b'Preview' not in show(b'\x0f')
    assert b'Preview' in show(b'\x0f')
    assert b'draftZ\r\n' in shell.submit(b'\x07Z')
    show(b'\x18n', b'Preview')
    assert b'du -sh' in show(b'\r')
    show(b'\x03')
    assert b'130\r\n' in shell.submit(b'echo $?')
with session(width=108, NO_COLOR='1', **opts) as plain:
    assert b'Preview' not in plain.send(b'\x18n')
    plain.send(b'\x03', until=b'test$ ')
    assert b'OK\r\n' in plain.submit(b'echo OK')
Path('passed').write_text(json.dumps({**caps, 'columns': os.get_terminal_size().columns}))
