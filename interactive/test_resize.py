#!/usr/bin/env python3
"""Check the actual terminal cells across a resize. Requires tmux."""
# SPDX-License-Identifier: GPL-3.0-or-later
import fcntl
import os
import signal
from pathlib import Path
import shlex
import subprocess
import sys
import tempfile
import time

binary = str(Path(sys.argv[1] if len(sys.argv) > 1 else './baash').resolve())
with tempfile.TemporaryDirectory() as home:
    sock = str(Path(home, 'socket'))
    history = Path(home, 'history')
    history.write_text('git diff --stat\necho caffè 猫 🚲\n')
    cmd = ['env', '-i', 'HOME=' + home, 'TERM=tmux-256color', 'PS1=baash$ ',
           'HISTFILE=' + str(history), 'INPUTRC=/dev/null', 'PATH=/bin:/usr/bin',
           'LC_ALL=en_US.UTF-8' if sys.platform == 'darwin' else 'LC_ALL=C.UTF-8', binary, '--norc', '--noprofile', '-i']

    if sys.platform == "darwin":
        cmd[cmd.index("TERM=tmux-256color")] = "TERM=xterm-256color"
        cmd.insert(cmd.index(binary), "BAASH_THEME=ember")

    def tm(*args):
        return subprocess.check_output(['tmux', '-S', sock, '-f', '/dev/null', *args],
                                       text=True, timeout=5)

    def check_screen(expected, cursor=None):
        deadline = time.monotonic() + 4
        while time.monotonic() < deadline:
            screen = tm('capture-pane', '-p').rstrip()
            col = int(tm('display-message', '-p', '#{cursor_x}'))
            if screen.endswith(expected) and (cursor is None or col == cursor):
                return
            time.sleep(0.03)
        raise AssertionError((expected, cursor, screen, col))

    tm('new-session', '-d', '-x', '80', '-y', '24', '-s', 'resize', shlex.join(cmd))
    try:
        check_screen('baash$')
        tm('send-keys', '-l', r'printf "A\nB\nC\nD\n"')
        tm('send-keys', 'Enter')
        check_screen('A\nB\nC\nD\nbaash$')
        tm('send-keys', '-l', 'git di')
        check_screen('baash$ git diff --stat', 13)
        tm('resize-window', '-x', '16', '-y', '24')
        check_screen('D\nbaash$ git di', 13)
        tm('send-keys', 'Right', 'C-u')
        check_screen('D\nbaash$')
        time.sleep(0.2)  # let tmux finish the first reflow before widening
        tm('resize-window', '-x', '80', '-y', '24')
        tm('send-keys', 'C-l')
        check_screen('baash$')
        time.sleep(0.1)  # let the shell finish its SIGWINCH redraw
        tm('send-keys', '-l', 'git d')
        check_screen('baash$ git diff --stat', 12)
        tm('send-keys', 'Escape', 'f')
        check_screen('baash$ git diff --stat', 15)
        tm('send-keys', 'Right')
        check_screen('baash$ git diff --stat', 22)
        tm('send-keys', 'C-u', 'echo caffè ')
        check_screen('baash$ echo caffè 猫 🚲', 18)
        tm('send-keys', 'Right')
        check_screen('baash$ echo caffè 猫 🚲', 23)
        tm('send-keys', 'C-u', "complete -W 'alpha beta bravo charlie delta echo' echo", 'Enter')
        check_screen('baash$', 7)
        tm('send-keys', 'echo ', 'Tab', 'Tab')
        check_screen(' * alpha\n   beta\n   bravo\n   charlie\n   delta', 12)
        tm('resize-window', '-x', '40', '-y', '24')
        check_screen('Matches 1/6\n * alpha\n   beta\n   bravo\n   charlie\n   delta', 12)
        tm('send-keys', 'Up')
        check_screen(' * echo', 12)
        tm('send-keys', 'Down', 'b', 'v')
        check_screen(' * bravo', 12)
        tm('send-keys', 'Enter')
        check_screen('baash$ echo bravo', 18)
        tm('send-keys', 'C-u', 'echo ', 'Tab', 'Tab')
        check_screen('   delta', 12)
        tm('send-keys', 'C-c')
        check_screen('baash$', 7)
        if 'Matches' in tm('capture-pane', '-p'):
            raise AssertionError('Menu was left on screen after Ctrl-C')
        tm('resize-window', '-x', '80', '-y', '24')
        check_screen('baash$', 7)
        for width in (42, 34, 52, 38, 42, 32):
            tm('send-keys', 'echo draft', 'C-x', 'n')
            check_screen("Search path", 17)
            # tmux can reflow its grid before notifying the foreground
            # process. Queue cancellation and the next key in that frame.
            tm('resize-window', '-x', str(width), '-y', '24', ';',
               'send-keys', 'C-g', 'Z')
            check_screen('baash$ echo draftZ', 18)
            screen = tm('capture-pane', '-p')
            assert screen.count('echo draftZ') == 1 and 'Snippets' not in screen, screen
            tm('send-keys', 'C-u')
            check_screen('baash$', 7)
            tm('resize-window', '-x', '80', '-y', '24')
            check_screen('baash$', 7)
        tm('send-keys', 'echo draft', 'C-x', 'n')
        check_screen("Search path", 17)
        tm('resize-window', '-x', '42', '-y', '24')
        check_screen(r"""   printf '%s\n' "$PATH" | tr ':' '\n'""", 17)
        tm('send-keys', 'C-g')
        check_screen('baash$ echo draft', 17)
        tm('send-keys', 'C-u', 'C-r', 'd', 'i', 'f', 'f')
        check_screen(' * git diff --stat', 7)
        tm('send-keys', 'Enter')
        check_screen('baash$ git diff --stat', 22)
        print('PASS: snippet resize, draft restoration and history insertion')
        print('PASS: resize, UTF-8 cursor cells, menu paging, filter, insertion, interrupt')
        # Hold a real manifest read in the lookup process. This also works
        # through a loopback SSH PTY when both ends share the fixture.
        manifest = Path(home, 'package.json')
        manifest.write_text('{"scripts":{"trial":"true"}}')
        tm('send-keys', 'C-u', 'cd', 'Enter')
        check_screen('baash$', 7)
        if sys.platform == "linux":
            with manifest.open('r+') as handle:
                old = signal.pthread_sigmask(signal.SIG_BLOCK, {signal.SIGIO})
                try:
                    fcntl.fcntl(handle, fcntl.F_SETLEASE, fcntl.F_WRLCK)
                    tm('send-keys', 'echo draft', 'Left', 'Left', 'C-x', 'p')
                    if not signal.sigtimedwait({signal.SIGIO}, 2):
                        raise AssertionError('No manifest lookup observed')
                    tm('resize-window', '-x', '35', '-y', '18', ';',
                       'send-keys', 'C-g', 'Z')
                    check_screen('baash$ echo draZft', 16)
                    tm('send-keys', 'Enter')
                    check_screen('draZft\nbaash$', 7)
                finally:
                    fcntl.fcntl(handle, fcntl.F_SETLEASE, fcntl.F_UNLCK)
                    signal.sigtimedwait({signal.SIGIO}, 0)
                    signal.pthread_sigmask(signal.SIG_SETMASK, old)
            print('PASS: pending manifest read, resize, cancel and next key')
        tm('resize-window', '-x', '80', '-y', '24')
        tm('send-keys', '-l', r"PS1='\[\e7\e[72GRIGHT\e8\]left> '")
        tm('send-keys', 'Enter')
        check_screen('left>' + ' ' * 66 + 'RIGHT',6)
        tm('send-keys', '-l', 'echo 猫e\u0301')
        check_screen('left> echo 猫e\u0301' + ' ' * 57 + 'RIGHT',14)
        tm('send-keys','Enter')
        check_screen('猫e\u0301\nleft>' + ' ' * 66 + 'RIGHT',6)
        print('PASS: custom right prompt and combined cursor cells')
        # Restart with the same terminal and history. Check rendered cells,
        # since a PTY transcript alone cannot detect leftover pane fragments.
        cmd.insert(cmd.index(binary), "BAASH_THEME=glacial")
        cmd.insert(cmd.index(binary), "BAASH_MENU_BG=opaque")
        tm("respawn-pane", "-k", shlex.join(cmd))
        check_screen("baash$", 7)

        def frame(match, width, split, cursor):
            deadline = time.monotonic() + 4
            while time.monotonic() < deadline:
                screen = tm("capture-pane", "-p").rstrip()
                lines = screen.splitlines()
                pos = int(tm("display-message", "-p", "#{cursor_x}"))
                if (match in screen and screen.endswith("╯") and screen.count("╭") == 1
                        and ("┬" in screen) == split and pos == cursor
                        and len(lines) > 2 and lines[1].startswith("╭")
                        and all(len(line) == width-1 for line in lines[1:])):
                    return screen
                time.sleep(0.03)
            raise AssertionError((match, screen, pos))

        tm("send-keys", "echo draft", "C-x", "n")
        frame("Disk usage", 80, True, 17)
        tm("send-keys", "Down", "Down")
        frame("Cursor at {}", 80, True, 17)
        for width in (62, 32, 45, 98, 80):
            tm("resize-window", "-x", str(width))
            frame("3/5", width, width >= 80, 17)
        tm("send-keys", "C-o")
        frame("3/5", 80, False, 17)
        tm("send-keys", "C-o")
        frame("Cursor at {}", 80, True, 17)
        tm("send-keys", "C-g", "Z")
        check_screen("baash$ echo draftZ", 18)
        tm("send-keys", "C-u", "complete -W '--stat --staged --summary' git", "Enter", "C-l")
        check_screen("baash$", 7)
        tm("send-keys", "git diff --s", "Tab", "Tab")
        frame("Compare the index with HEAD", 80, True, 19)
        tm("send-keys", "Tab")
        frame("Show a summary of changes by file", 80, True, 19)
        tm("send-keys", "z")
        empty = frame("No matches", 80, False, 19)
        assert "0/0" in empty and "Backspace edit" in empty, empty
        tm("send-keys", "BSpace")
        frame("Compare the index with HEAD", 80, True, 19)
        tm("send-keys", "Enter")
        check_screen("baash$ git diff --staged", 25)
        tm("send-keys", "C-u", "C-r")
        time.sleep(0.2)
        tm("send-keys", "caff")
        check_screen("╯", 7)
        screen = tm("capture-pane", "-p")
        assert "猫 🚲" in screen and "�" not in screen, screen
        tm("send-keys", "C-c")
        check_screen("baash$", 7)
        assert "╭" not in tm("capture-pane", "-p")
        print("PASS: Glacial preview, resize, filtering, UTF-8 and draft recovery")
    finally:
        tm('kill-server')
