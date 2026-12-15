#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
set -euo pipefail
platform=$1 arch=$2
[[ $(uname -m) == "$arch" ]]
root=$PWD
build=$RUNNER_TEMP/build
out=$RUNNER_TEMP/packages
mkdir "$build" "$out" dist
# Checkout order can leave configure.ac newer than the distributed configure.
# Use the script from this commit instead of regenerating it with host Autoconf.
touch configure
cargo fetch --locked --manifest-path engine/Cargo.toml
if [[ $platform == linux ]]; then
    (cd "$build"
     "$root/configure" --prefix=/usr/local --without-bash-malloc --disable-nls >configure.log
     make -j"$(nproc)" baash >build.log 2>&1 || { tail -100 build.log; exit 1; }
     ldd ./baash)
    git diff --exit-code --stat HEAD --
    sh interactive/package.sh "$build/baash" "$out"
    mv "$out"/baash-*-source.tar.gz dist/baash-source.tar.gz
    mv "$out"/baash-*-linux-x86_64.tar.gz dist/baash-linux-x86_64.tar.gz
else
    sh macos/build.sh "$build"
    git diff --exit-code --stat HEAD --
    sh macos/package.sh "$build/baash" "$arch" "$out"
    sh macos/lifecycle.sh "$out"/*.tar.gz
    mv "$out"/*.tar.gz "dist/baash-macos-$arch.tar.gz"
fi
mkdir "$out/check"
tar -xf "dist/baash-$platform-$arch.tar.gz" -C "$out/check" --strip-components=1
bin=$out/check/baash
test "$(cat "$out/check/REVISION")" = "$(git rev-parse HEAD)"
(cd "$out/check" && shasum -a 256 -c SHA256SUMS >/dev/null)
"$bin" --version
"$bin" --settings | grep 'Theme   ridge'
python3 -B interactive/test_rc2.py "$bin" -k test_art
"$bin" --script test "$out/check/examples/script/report.baax"
test "$(printf 'print(6 * 7)\n' | "$bin" --script run -)" = 42
python3 -B interactive/test_script.py "$bin"
python3 -B interactive/test_process.py "$bin"
python3 -B interactive/test_engine.py "$bin" -k test_script_prompt
