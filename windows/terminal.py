#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""ConPTY acceptance. Test dependencies only: pywinpty and pyte."""
import os
from pathlib import Path
import re
import select
import sqlite3
import statistics
import subprocess
import sys
import tempfile
import time
from contextlib import closing
from winpty import PtyProcess
import pyte

exe = Path(sys.argv[1]).resolve() / "baash.exe"
clock = time.perf_counter
with tempfile.TemporaryDirectory(prefix="baash terminal é ") as d:
    home = Path(d)
    (home/"package.json").write_text('{"scripts":{"check":"exit 13"}}')
    env = {k:os.environ[k] for k in ("SystemRoot","WINDIR","COMSPEC","USERNAME")}
    env.update(PATH=env["SystemRoot"]+"\\System32",USERPROFILE=d,TEMP=d,TMP=d)
    def launch():
        global proc, screen, stream
        screen = pyte.Screen(111,28)
        screen.write_process_input = lambda data: proc.write(data)
        stream = pyte.Stream(screen)
        proc = PtyProcess.spawn([str(exe),"--noprofile","--norc","-i"],cwd=d,env=env,dimensions=(28,111))
    def cells():
        return "\n".join(x.rstrip() for x in screen.display if x.strip())
    def send(keys, match, timeout=8):
        start = clock()
        if keys:
            proc.write(keys)
        raw = ""
        while clock()-start < timeout:
            if select.select([proc],[],[],0.1)[0]:
                data = proc.read(65536)
                raw += data
                stream.feed(data)
                if match(raw) and (len(keys) == 1 and keys.isalpha() or not select.select([proc],[],[],0.1)[0]):
                    return (clock()-start)*1000
        raise AssertionError((keys,raw[-150:],cells()[-1400:]))
    def prompt(raw):
        return "$" in raw and cells().endswith("$")
    def resize(cols):
        proc.setwinsize(28,cols)
        screen.resize(28,cols)
    def finish():
        proc.write("\x03")
        time.sleep(.15)
        proc.write("exit\r")
        end=clock()+5
        while proc.isalive() and clock()<end:
            time.sleep(.05)
        proc.close(force=True)

    launch()
    try:
        send("",prompt,timeout=20)
        echo=[]
        for i in range(24):
            key = chr(97+i)
            echo.append(send(key,lambda raw:key in raw))
        send("\x03",prompt)
        print("ConPTY echo ms median/max",round(statistics.median(echo),3),round(max(echo),3),flush=True)
        delay=send("\x18n",lambda raw:"Preview" in cells() and "Ctrl-O" in cells())
        print(cells(),flush=True)
        assert "Disk usage" in cells() and "du -sh" in cells()
        print("Snippet open ms",round(delay,2))
        send("\x0f",lambda raw:"Preview" not in cells() and "Disk usage" in cells())
        send("\x0f",lambda raw:"Preview" in cells())
        # ConPTY may deliver WINCH on the next key. Check both the new
        # border and selection to avoid accepting a clipped previous frame.
        for i in range(4):
            for cols in (52,111):
                time.sleep(.15)
                resize(cols)
                # Answer the cursor position query before sending input.
                # ConPTY can consume keys during this handshake.
                until = clock()+.45
                while clock()<until:
                    if select.select([proc],[],[],.02)[0]:
                        stream.feed(proc.read(65536))
                def complete():
                    return ("╮" in cells() and "Snippets" in cells()
                            and ("Preview" in cells()) == (cols == 111))
                if not complete():
                    print("Deferred resize",cols,flush=True)
                    send("\t",lambda raw: complete())
                selected = int(re.search(r"([1-5])/5",cells()).group(1))
                expected = str(selected % 5 + 1) + "/5"
                send("\t",lambda raw: expected in cells() and complete())
        send("\x07",lambda raw:"Snippets" not in cells())
        send("\x18p",lambda raw:"npm run check" in cells())
        send("\x07",lambda raw:"npm run check" not in cells())
        send("echo draft",lambda raw:"draft" in cells())
        send("\x18n",lambda raw:"Preview" in cells())
        send("\x07",lambda raw:"Snippets" not in cells())
        send("Z\r",lambda raw:"draftZ" in raw and prompt(raw))
        send("sleep 20\r",lambda raw:"sleep 20" in cells())
        time.sleep(1.5)
        send("\x03",prompt)
        send("echo status=$?\r",lambda raw:"status=130" in raw and prompt(raw))
        print("Preview, resize, project, draft and Ctrl-C passed",flush=True)
    finally:
        finish()
    db=home/".local/share/baash/history.sqlite3"
    assert not db.exists()
    subprocess.run([exe,"--init"],env=env,cwd=d,check=True,capture_output=True)
    launch()
    try:
        send("",prompt,timeout=20)
        send("echo saved-314\r",prompt)
        print(cells(),flush=True)
        assert db.is_file()
        with closing(sqlite3.connect(db)) as conn:
            assert conn.execute("select command from commands where command='echo saved-314'").fetchone()
    finally:
        finish()
    private=subprocess.run([exe,"--private","-c","echo private-271"],cwd=d,env=env,capture_output=True,check=True)
    assert private.stdout.strip()==b"private-271"
    with closing(sqlite3.connect(db)) as conn:
        assert not conn.execute("select command from commands where command like '%private-271%'").fetchone()
    print("Opt-in history and private exclusion passed")
