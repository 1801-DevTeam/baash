#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
set -eu
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
for arch in arm64 x86_64; do
    d="$work/$arch"
    mkdir "$d"
    (cd "$1/$arch" && shasum -a 256 -c *.tar.gz.sha256 && tar -xzf *.tar.gz -C "$d")
    test "$(cat "$d"/baash-*/REVISION)" = "$(git rev-parse HEAD)"
    codesign --verify --strict "$d"/baash-*/baash
    cp "$d"/baash-*/baash "$work/$arch.bin"
done
lipo -create "$work/arm64.bin" "$work/x86_64.bin" -output "$work/baash"
codesign --force --sign - "$work/baash"
lipo -archs "$work/baash"
"$work/baash" --script test examples/script/report.baax
sh macos/package.sh "$work/baash" universal "$2"
sh macos/lifecycle.sh "$2"/*.tar.gz
# Swap distinct binaries and restore the original in an isolated prefix.
export HOME="$work/home"
export BAASH_PREFIX="$HOME/.local"
mkdir "$HOME" "$work/universal"
tar -xf "$2"/*.tar.gz -C "$work/universal"
for kind in arm64 universal arm64; do
    pkg=$(echo "$work/$kind"/baash-*)
    "$pkg/install.sh"
    cmp "$pkg/baash" "$BAASH_PREFIX/bin/baash"
done
"$pkg/uninstall.sh"
