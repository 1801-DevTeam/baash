#!/usr/bin/env python3
"""Compare status and both output channels in a disposable home."""
# SPDX-License-Identifier: GPL-3.0-or-later
import os
from pathlib import Path
import subprocess
import sys
import tempfile

CASES = [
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
    'echo "OK" >&2; exit 42',
    'trap "echo signal" USR1; kill -USR1 $$; echo alive',
    'diff <(printf "hello\\n") <(printf "world\\n")',
    "printf 'a\\nb\\n' | while read -r line; do printf '[%s]' \"$line\"; done",
    'set -eu; (false); echo unreachable',
    "printf 'INFO up\\nERROR disk\\nERROR disk\\n' | grep ERROR | sort | uniq -c",
]
candidate, stock = [str(Path(a).resolve()) for a in sys.argv[1:]]
with tempfile.TemporaryDirectory() as home:
    env = dict(PATH='/usr/bin:/bin', HOME=home, LC_ALL='C')
    for case in CASES:
        results = []
        for app in (stock, candidate):
            proc = subprocess.run([app, "--norc", "--noprofile", "-s"], env=env,
                                  input=(case+"\n").encode(), cwd=home, timeout=5,
                                  capture_output=True)
            results.append((proc.returncode, proc.stdout, proc.stderr))
        assert results[0] == results[1], (case, results)
    print(len(CASES), "paired workflows passed against", stock)
