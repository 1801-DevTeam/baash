#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Run in a clean checkout. Arguments are a signed binary, architecture and output directory.
set -eu
[ "$#" = 3 ]
bin=$1
case "$2" in
    arm64|x86_64) [ "$(lipo -archs "$bin")" = "$2" ] ;;
    universal) lipo "$bin" -verify_arch arm64 x86_64 ;;
    *) exit 2 ;;
esac
codesign --verify --all-architectures --strict "$bin"
if otool -L "$bin" | awk '/^\t/ && $1 !~ "^(/usr/lib/|/System/Library/)" {print; bad=1} END{exit !bad}'; then
    echo "Unexpected dependency" >&2
    exit 1
fi
git diff --quiet HEAD
[ -z "$(git ls-files --others --exclude-standard -- docs brand editors examples/script interactive/fixtures)" ]
rev=$(git rev-parse --short=12 HEAD)
name="baash-$rev-macos-$2"
mkdir -p "$3"
out=$(cd "$3" && pwd -P)
[ ! -e "$out/$name.tar.gz" ]
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
dir="$stage/$name"
mkdir -p "$dir/examples" "$dir/interactive"
git rev-parse HEAD > "$dir/REVISION"
install -m 755 "$bin" "$dir/baash"
for script in install uninstall; do
    install -m 755 macos/install.sh "$dir/$script.sh"
done
mkdir "$dir/engine"
cp -R engine/tests "$dir/engine/"
cp COPYING README README.md CONTRIBUTING.md engine/Cargo.lock "$dir/"
cp -R docs brand editors "$dir/"
cp -R examples/script "$dir/examples/"
cp -R interactive/fixtures interactive/demo.sh interactive/project.* "$dir/interactive/"
python3 macos/presets.py "$dir/presets"
# Include the actual notices from the exact crates used for this build.
cargo vendor --locked --versioned-dirs --manifest-path engine/Cargo.toml "$stage/vendor" >/dev/null 2>"$stage/vendor.log" || { tail "$stage/vendor.log"; exit 1; }
python3 - "$stage/vendor" "$dir" <<'PY'
from pathlib import Path
import hashlib, shutil, sys, tomllib
vendor, dest = map(Path, sys.argv[1:])
for pkg in tomllib.loads((dest/'Cargo.lock').read_text())['package']:
    if 'source' not in pkg:
        continue
    name = pkg['name'] + '-' + pkg['version']
    crate = vendor/name
    meta = tomllib.loads((crate/'Cargo.toml').read_text())['package']
    target = dest/'licenses'/name
    target.mkdir(parents=True)
    (target/'NOTICE.baash').write_text('\n'.join([name, meta.get('license',''), meta.get('repository','')])+'\n')
    for f in crate.rglob('*'):
        if f.is_file() and f.name.lower().startswith(('license','copying','notice','copyright','authors')):
            out = target/f.relative_to(crate)
            out.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(f,out)
with (dest/'SHA256SUMS').open('w') as manifest:
    for f in sorted(dest.rglob('*')):
        if f.is_file() and f != dest/'SHA256SUMS':
            manifest.write(f'{hashlib.sha256(f.read_bytes()).hexdigest()}  {f.relative_to(dest)}\n')
PY
export COPYFILE_DISABLE=1
tar -C "$stage" -czf "$out/$name.tar.gz" "$name"
(cd "$out" && shasum -a 256 "$name.tar.gz" >"$name.tar.gz.sha256")
sha=$(cut -d' ' -f1 "$out/$name.tar.gz.sha256")
sed -e "s/@ARCHIVE@/$name.tar.gz/" -e "s/@SHA@/$sha/" -e "s/@REV@/$rev/" macos/baash.rb.in >"$out/baash.rb"
cat "$out/$name.tar.gz.sha256"
