#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
set -eu
cd "$(dirname "$0")"
prefix=${BAASH_PREFIX:-"$HOME/.local"}
case "$prefix" in /*) ;; *) echo "Use an absolute BAASH_PREFIX" >&2; exit 2;; esac
dest=$prefix/bin/baash
receipt=$prefix/bin/.baash-sha256
mkdir -p "$prefix/bin"
lock="$prefix/bin/.baash-lock"
mkdir -m 700 "$lock" || { echo "Another install may be active at $lock" >&2; exit 1; }
trap 'rm -f "$lock/baash" "$lock/receipt"; rmdir "$lock"' EXIT
trap 'exit 1' HUP INT TERM
refuse() { echo "Refusing to replace an unmanaged or modified $dest" >&2; exit 1; }
[ ! -L "$dest" ] && [ ! -L "$receipt" ] || refuse
if [ -e "$dest" ] || [ -e "$receipt" ]; then
    [ -f "$dest" ] && [ -f "$receipt" ] || refuse
    [ "$(shasum -a 256 < "$dest")" = "$(cat "$receipt")" ] || refuse
fi
if [ "$(basename "$0")" = uninstall.sh ]; then
    [ -f "$dest" ] || { echo "No managed installation"; exit 0; }
    rm "$dest" "$receipt"
    echo "Removed $dest. Kept configuration and history."
    exit 0
fi
shasum -a 256 -c SHA256SUMS >/dev/null
codesign --verify --strict ./baash
install -m 755 ./baash "$lock/baash"
"$lock/baash" --private -c 'test "$((6 * 7))" = 42'
shasum -a 256 < "$lock/baash" > "$lock/receipt"
mv -f "$lock/baash" "$dest"
mv -f "$lock/receipt" "$receipt"
echo "Installed $dest"
