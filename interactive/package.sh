#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Run from the repository root with a built binary and an output directory.
set -eu
out=$2
name=baash-1.0.0-rc.2-linux-x86_64
mkdir -p "$out"
stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT
dir="$stage/$name"
mkdir -p "$dir/docs" "$dir/interactive"
install -m 755 "$1" "$dir/baash"
strip --strip-unneeded "$dir/baash"
cp COPYING README.md engine/Cargo.lock "$dir"
cp -R brand "$dir/"
cp docs/*.md docs/*.toml "$dir/docs"
cp interactive/project.bash interactive/demo.sh "$dir/interactive"
python3 - "$dir" <<'PY'
import os
from pathlib import Path
import shutil
import sys
import tomllib

dest = Path(sys.argv[1]) / 'licenses'
root = Path(os.environ.get('CARGO_HOME', Path.home()/'.cargo')) / 'registry/src'
for package in tomllib.loads(Path('engine/Cargo.lock').read_text())['package']:
    if 'source' not in package:
        continue
    name = f"{package['name']}-{package['version']}"
    source = next(root.glob('*/'+name), None)
    if not source:
        raise SystemExit(f'Build with Cargo first. Missing {name}')
    folder = dest/name
    folder.mkdir(parents=True)
    metadata = tomllib.loads((source/'Cargo.toml').read_text())['package']
    (folder/'NOTICE').write_text(name+'\n'+metadata.get('license','')+'\n'
                                 +metadata.get('repository','')+'\n')
    for f in source.iterdir():
        if f.is_file() and f.name.lower().startswith(('license','copying','notice','copyright')):
            shutil.copyfile(f,folder/f.name)
PY
(cd "$dir" && sha256sum baash > SHA256SUMS)
tar -C "$stage" -czf "$out/$name.tar.gz" "$name"
(cd "$out" && sha256sum "$name.tar.gz" > "$name.tar.gz.sha256")
