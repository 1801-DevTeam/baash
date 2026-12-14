#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Run from the repository root with a built binary and an output directory.
set -eu
[ "$#" = 2 ] || { echo "usage: $0 BINARY OUTPUT_DIRECTORY" >&2; exit 2; }
revision=$(git rev-parse --verify HEAD)
git diff --quiet HEAD -- || { echo "Commit tracked changes before packaging" >&2; exit 1; }
base=baash-dev-$(git rev-parse --short=12 HEAD)
name=$base-linux-x86_64
src=$base-source
mkdir -p "$2"
out=$(realpath "$2")
for file in "$name" "$src"; do
    for ext in tar.gz tar.gz.sha256; do
        [ ! -e "$out/$file.$ext" ] || { echo "Archive already exists in $out" >&2; exit 1; }
    done
done
stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT
dir="$stage/$name"
mkdir -p "$dir/docs" "$dir/interactive" "$dir/examples"
printf '%s\n' "$revision" > "$dir/REVISION"
git archive --prefix="$src/" --format=tar -o "$stage/tree.tar" "$revision"
tar -C "$stage" -xf "$stage/tree.tar"
cp "$dir/REVISION" "$stage/$src/"
(
    cd "$stage/$src"
    mkdir -p .cargo
    cargo vendor --locked --offline --versioned-dirs --manifest-path engine/Cargo.toml vendor > .cargo/config.toml
)
install -m 755 "$1" "$dir/baash"
strip --strip-unneeded "$dir/baash"
cp COPYING README README.md CONTRIBUTING.md engine/Cargo.lock "$dir"
cp -R examples/script "$dir/examples/"
cp -R brand editors "$dir/"
cp docs/*.md docs/*.toml docs/*.schema.json docs/events-v1.json "$dir/docs"
cp -R docs/measurements "$dir/docs/"
mkdir -p "$dir/engine/tests"
cp engine/tests/core.rs "$dir/engine/tests/"
cp -R interactive/fixtures "$dir/interactive/"
cp interactive/bench.py interactive/bench_shells.py interactive/bench_extension.py interactive/test_adapters.py "$dir/interactive/"
cp interactive/trial.py interactive/project.fish interactive/project.ps1 interactive/project.bash interactive/project.zsh interactive/demo.sh "$dir/interactive"
python3 - "$dir" "$stage/$src/vendor" <<'PY'
from pathlib import Path
import shutil
import sys
import tomllib

dest = Path(sys.argv[1]) / 'licenses'
root = Path(sys.argv[2])
for package in tomllib.loads(Path('engine/Cargo.lock').read_text())['package']:
    if 'source' not in package:
        continue
    name = f"{package['name']}-{package['version']}"
    source = root/name
    if not source.is_dir():
        raise SystemExit(f'Build with Cargo first. Missing {name}')
    folder = dest/name
    folder.mkdir(parents=True)
    metadata = tomllib.loads((source/'Cargo.toml').read_text())['package']
    (folder/'NOTICE').write_text(name+'\n'+metadata.get('license','')+'\n'
                                 +metadata.get('repository','')+'\n')
    for f in source.rglob('*'):
        if f.is_file() and f.name.lower().startswith(('license','copying','notice','copyright','authors')):
            target = folder/f.relative_to(source)
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(f,target)
PY
(cd "$dir" && find . -type f ! -name SHA256SUMS -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > SHA256SUMS)
for archive in "$name" "$src"; do
    tar -C "$stage" -czf "$stage/$archive.tar.gz" "$archive"
    (cd "$stage" && sha256sum "$archive.tar.gz" > "$archive.tar.gz.sha256")
done
for archive in "$name" "$src"; do
    cp -n "$stage/$archive.tar.gz" "$stage/$archive.tar.gz.sha256" "$out/"
done
