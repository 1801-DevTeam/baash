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
iterm = json.loads((profiles/'BAASH-iTerm2.json').read_text())['Profiles']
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
        profile = next(p.copy() for p in iterm if p['Name'].endswith(mode))
        profile.update({'Custom Command': 'Yes', 'Command': str(command)})
        settings = {'New Bookmarks': [profile], 'Default Bookmark Guid': profile['Guid'],
                    'SUEnableAutomaticChecks': False, 'OpenArrangementAtStartup': False}
        subprocess.run(['defaults', 'import', 'com.googlecode.iterm2', '-'],
                       input=plistlib.dumps(settings), check=True)
        args = [apps/'iTerm.app/Contents/MacOS/iTerm2', '--command=' + str(command)]
    elif name == 'Ghostty':
        exe = apps/'Ghostty.app/Contents/MacOS/ghostty'
        args = [exe, '--config-file=' + str(preset/'ghostty.conf'), '-e', command]
    elif name == 'kitty':
        exe = apps/'kitty.app/Contents/MacOS/kitty'
        code = ('from kitty.config import load_config; '
                f'opts=load_config({str(preset/"kitty.conf")!r}); '
                f'assert abs(opts.background_opacity - {0.88 if mode=="Glass" else 1}) < .001; '
                'assert int(opts.background)==0x111B2B')
        subprocess.run([exe, '+runpy', code], check=True)
        print('PASS kitty native config parser', mode, flush=True)
        args = [exe, '--config', preset/'kitty.conf', command]
    else:
        exe = apps/'WezTerm.app/Contents/MacOS/wezterm'
        config = [exe, '--config-file', preset/'wezterm.lua']
        subprocess.run([*config, 'show-keys'], check=True, stdout=subprocess.DEVNULL)
        print('PASS WezTerm native config parser', mode, flush=True)
        args = [*config, '--config', 'front_end="Software"', 'start', '--always-new-process', '--', command]
    with (d/'app.log').open('w') as log:
        proc = subprocess.Popen(args, stdout=log, stderr=log)
        for _ in range(80):
            output = (d/'app.log').read_text(errors='replace')
            if ((name == 'kitty' and 'Failed to find a suitable pixel format' in output)
                    or (name == 'WezTerm' and 'failed to create NSOpenGLPixelFormat' in output)):
                print('::warning::SKIP', name, mode, 'window requires OpenGL on this runner')
                return
            if (d/'status').exists() or proc.poll() not in (0, None):
                break
            time.sleep(.25)
    # iTerm2 enforces a single running instance. Close only the test
    # instance we launched before selecting the next disposable profile.
    if name == 'iTerm' and proc.poll() is None:
        proc.terminate()
        proc.wait(timeout=8)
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
