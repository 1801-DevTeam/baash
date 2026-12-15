#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Black-box Windows acceptance with a disposable profile and a system-only PATH."""
import json
import os
from pathlib import Path
import statistics
import subprocess as sp
import sys
import tempfile
import time

root = Path(sys.argv[1]).resolve()
shell = root / 'baash.exe'
stock = root / 'usr/bin/bash.exe'
expected = [{"name":"build.zip","size":120000000},{"name":"nightly backup.tar","size":240000000}]
cases = [
    'a=(first "second item"); printf "<%s>\\n" "${a[@]}"',
    'shopt -s expand_aliases\nalias t="echo valid"\nt',
    'set -o pipefail; false | true; printf "%s\\n" "$?" "${PIPESTATUS[*]}"',
    'set -o pipefail; echo yes | (cat >/dev/null; exit 17) | cat',
    'let n=6*7; echo "$n"; [[ $n == 42 ]]',
    'trap \'echo done\' EXIT; (exit 3); echo "$?"',
    '(exit 7) & pid=$!; wait "$pid"; echo "$?"',
    'cat <<\'TEXT\'\n$HOME stays literal\nTEXT',
    'printf "A\\0B\\n" | cat',
    'f() { local v=ok; echo "$v"; }; echo "$(f)"',
    'for x in "a b" c; do printf "%s\\n" "$x"; done',
    '[[ -d /usr/bin ]] && command -v bash && command -v sh',
]
with tempfile.TemporaryDirectory(prefix="baash qa é ") as d:
    home = Path(d)
    system = Path(os.environ["SystemRoot"])
    env = {k:os.environ[k] for k in ("SystemRoot","WINDIR","COMSPEC","USERNAME")}
    env.update(PATH=str(system/"System32"), USERPROFILE=d, TEMP=d, TMP=d)
    def run(*args, exe=shell, code=0, data=b"", cwd=home, extra=None):
        proc = sp.run([exe,*args], cwd=cwd, env=env | (extra or {}), input=data,
                      capture_output=True, timeout=20)
        if code is not None:
            assert proc.returncode == code, (args,proc.returncode,proc.stdout,proc.stderr)
        return proc
    for case in cases:
        result = []
        for app in [stock,shell]:
            opts = {"PATH":str(stock.parent)+";"+env["PATH"],"HOME":d,"LANG":"C.UTF-8"} if app==stock else {}
            p = run("--norc","--noprofile","-s",exe=app,data=(case+"\n").encode(),code=None,extra=opts)
            result.append((p.returncode,p.stdout,p.stderr))
        assert result[0]==result[1],(case,result)
    print("Bash comparison",len(cases),"passed")
    args = ["", "a b", "*", "x\"y", "a'b", "line\nbreak", "$HOME", "café 猫", "a b\\", r"C:\sample dir\file"]
    assert run("-c",r'''printf '%s\0' "$@"''',"test",*args).stdout == b"".join(v.encode()+b"\0" for v in args)
    assert b"Windows (MSYS2) x86_64" in run("--doctor").stdout
    assert b"Theme   ridge" in run("--settings").stdout
    assert b"Theme   glacial" in run("--settings",extra={"BAASH_THEME":"glacial"}).stdout
    assert b"opaque" in run("--settings").stdout
    assert b"false" in run("--settings",extra={"NO_COLOR":"1"}).stdout
    assert run("-c",'cygpath -aw "$HOME"').stdout.decode().strip().casefold()==d.casefold()
    # Check where SSH will look for known_hosts, without opening it. Account
    # paths can use a short Windows name or different drive letter case.
    # The real user profile and the disposable shell HOME are distinct tests.
    profile = Path(os.environ["USERPROFILE"])
    account = run("--noprofile", "--norc", "-c",
                  """pw=$(perl -e 'print((getpwuid($<))[7])') && test -n "$pw" && cygpath -aw "$pw" "$HOME" """,
                  extra={"USERPROFILE":str(profile)}).stdout.decode().splitlines()
    assert len(account)==2 and all(Path(name).is_dir() and profile.samefile(name)
                                   for name in account), (profile,account)
    print("Bash and SSH resolve the same Windows account profile")
    assert run("-c",r"""printf '%s' ./example.pem""").stdout == b"./example.pem"
    assert b"@" in run("--art","hook").stdout
    assert run("-c",'cygpath -u "C:\\Windows"').stdout==b"/c/Windows\n"
    assert run("-c",'printf ok | grep ok | sed s/ok/pass/').stdout==b"pass\n"
    run("-c","set -e; for t in git curl ssh scp rsync vim jq tar gzip find diff awk; do command -v $t; done; git --version; curl --version; ssh -V; jq --version; vim --version")
    run("-c","perl -MGDBM_File -MNDBM_File -e 1")
    assert run("-c","make -sf -",data=b"all:\n\t@echo available\n").stdout==b"available\n"
    run("-c","patch --version && dos2unix --version")
    assert run("-c",r'''MSYS2_ARG_CONV_EXCL='*' cmd.exe /d /c echo win32''').stdout.strip()==b"win32"
    run("-c","git init -q -b fixture")
    (home/"package.json").write_text('{"scripts":{"check":"exit 7"}}')
    choices = json.loads(run("--project-json").stdout)
    assert choices['branch']=='fixture' and 'npm run check' in json.dumps(choices), choices
    print("Arguments, tools and project discovery passed")
    examples = root/"examples/script"
    job = examples/"report.baax"
    run("--script","test",r".\examples\script\report.baax",cwd=root)
    for action in ["check","test","fmt"]:
        run("--script",action,str(job),*(["--check"] if action=="fmt" else []))
    assert json.loads(run("--script","run",str(job),"--inventory",str(examples/"inventory.json"),"--as-json").stdout)==expected
    assert json.loads(run("--script","run",str(examples/"rows.baax")).stdout)==expected
    bad = run("--script","--json","run","-",data=b'print(bad_name)',code=2)
    assert not bad.stdout and json.loads(bad.stderr)["code"]=="B1101"
    failed=run("--script","--json","run","-",code=17,data=b'capture(cmd("printf","x") | cmd("sh","-c","cat >/dev/null; exit 17") | cmd("cat"))')
    assert json.loads(failed.stderr)["stages"]==[0,17,0]
    run("--script","run","-",code=124,data=b'capture("sleep","10",timeout: 200ms)')
    assert run("--script","run","-",data=b'write_stdout(capture("printf",\'a\\nb\').stdout)').stdout==b"a\nb"
    assert not list(home.rglob("history.sqlite3"))
    print("Script and default privacy passed")
    for exe in (stock,shell):
        times=[]
        for _ in range(14):
            start=time.perf_counter()
            run("-c","true",exe=exe)
            times.append((time.perf_counter()-start)*1000)
        print(exe.name,"warm -c true ms",round(statistics.median(times[2:]),2))
