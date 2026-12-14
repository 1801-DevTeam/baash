#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
set -eu
archive=$1
probe="$PWD/macos/check-profiles.swift"
sandbox=$(mktemp -d)
trap 'rm -rf "$sandbox"' EXIT
export HOME="$sandbox/home with é"
mkdir -p "$HOME" "$sandbox/extracted"
export BAASH_PREFIX="$HOME/.local"
for file in .bashrc .zshrc .bash_history .bash_profile; do
    echo '# fixture' >"$HOME/$file"
done
shasum -a 256 /bin/bash "$HOME"/.*sh* > "$sandbox/before"
(cd "$(dirname "$archive")" && shasum -a 256 -c "$(basename "$archive").sha256")
tar -xf "$archive" -C "$sandbox/extracted"
cd "$sandbox"/extracted/baash-*
test "$(wc -l < REVISION)" -eq 1
test -f COPYING
test -n "$(find licenses -iname 'copying*' -o -iname 'license*')"
test -f editors/vim/ftplugin/baash.vim
swift "$probe" presets/*/*.terminal
bin="$BAASH_PREFIX/bin/baash"
mkdir -p "$BAASH_PREFIX/bin"
ln -s /bin/bash "$bin"
if ./install.sh; then exit 1; fi
test -L "$bin"
rm "$bin"
./install.sh
"$bin" --script test examples/script/report.baax
"$bin" --private -c 'set -o pipefail; (exit 17) | cat; test "$?" -eq 17'
./install.sh
cmp baash "$bin"
./uninstall.sh
test ! -e "$bin"
test ! -e "$HOME/.local/share/baash"
shasum -a 256 -c "$sandbox/before"
echo 'Verified private staged install, replacement and removal'
