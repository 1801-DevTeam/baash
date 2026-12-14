#!/usr/bin/env python3
"""Exercise desktop terminal launches only on disposable macOS runners."""
# SPDX-License-Identifier: GPL-3.0-or-later
import json
import os
from pathlib import Path
import plistlib
import shlex
import subprocess
import sys
import tempfile
import time

if os.getenv('RUNNER_ENVIRONMENT') != 'github-hosted' or sys.platform != 'darwin':
    sys.exit('Requires a disposable macOS runner')
binary = Path(sys.argv[1]).resolve()
probe = Path(__file__).resolve().with_name('window-test.py')
profiles = binary.parent / 'presets'
apps = Path('/Applications')
iterm = Path.home() / 'Library/Application Support/iTerm2/DynamicProfiles'
iterm.mkdir(parents=True, exist_ok=True)
(iterm/'BAASH.json').write_bytes((profiles/'BAASH-iTerm2.json').read_bytes())
failed = []


def launch(name, mode, d):
    preset = profiles/mode
    command = d/'launch.command'
    command.write_text('#!/bin/sh\ncd ' + shlex.quote(str(d)) +
                       '\nexport HOME="$PWD" HISTFILE=/dev/null INPUTRC=/dev/null\n' +
                       shlex.join([sys.executable, '-B', str(probe), str(binary)]) +
                       ' 2> error.log\necho $? > status\n')
    command.chmod(0o700)
    if name == 'Terminal':
        p = plistlib.loads(next(preset.glob('*.terminal')).read_bytes())
        p.update(CommandString=str(command), RunCommandAsShell=True)
        profile = d/'probe.terminal'
        profile.write_bytes(plistlib.dumps(p))
        args = ['open', '-a', 'Terminal', profile]
    elif name == 'iTerm':
        guid = next(p['Guid'] for p in json.loads((iterm/'BAASH.json').read_text())['Profiles']
                    if p['Name'].endswith(mode))
        subprocess.run(['defaults', 'write', 'com.googlecode.iterm2', 'Default Bookmark Guid',
                        '-string', guid], check=True)
        args = ['open', '-na', 'iTerm', command]
    elif name == 'Ghostty':
        exe = apps/'Ghostty.app/Contents/MacOS/ghostty'
        args = [exe, '--config-file=' + str(preset/'ghostty.conf'), '-e', command]
    elif name == 'kitty':
        exe = apps/'kitty.app/Contents/MacOS/kitty'
        args = [exe, '--config', preset/'kitty.conf', command]
    else:
        exe = apps/'WezTerm.app/Contents/MacOS/wezterm'
        args = [exe, '--config-file', preset/'wezterm.lua', 'start', '--always-new-process', '--', command]
    with (d/'app.log').open('w') as log:
        proc = subprocess.Popen(args, stdout=log, stderr=log)
        for _ in range(80):
            if (d/'status').exists() or proc.poll() not in (0, None):
                break
            time.sleep(.25)
    if (d/'passed').exists():
        print('PASS', name, mode, (d/'passed').read_text(), flush=True)
        return
    for f in ('error.log', 'app.log'):
        if (d/f).exists():
            print((d/f).read_text(errors='replace')[-1000:])
    raise RuntimeError('No successful terminal result')


for app in ('Terminal', 'iTerm', 'Ghostty', 'kitty', 'WezTerm'):
    for theme in ('Solid', 'Glass'):
        with tempfile.TemporaryDirectory() as tmp:
            try:
                launch(app, theme, Path(tmp))
            except Exception as error:
                print('FAIL', app, theme, error, flush=True)
                failed.append((app, theme))
if failed:
    sys.exit(str(failed))
