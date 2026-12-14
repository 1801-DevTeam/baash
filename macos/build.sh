#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Build from a clean source tree into a separate directory.
set -eu
[ "$(uname -s)" = Darwin ] && [ "$#" = 1 ] || { echo "usage on macOS: sh macos/build.sh BUILD_DIR" >&2; exit 2; }
src=$(cd "$(dirname "$0")/.." && pwd -P)
mkdir -p "$1"
cd "$1"
export MACOSX_DEPLOYMENT_TARGET=13.0
export LIBGIT2_NO_PKG_CONFIG=1
# Use SDK libraries even on Macs with Homebrew installed.
export PKG_CONFIG=/usr/bin/false
export CC=/usr/bin/clang
export CFLAGS="-O2 -mmacosx-version-min=$MACOSX_DEPLOYMENT_TARGET"
"$src/configure" --without-bash-malloc --disable-nls --with-curses >configure.log 2>&1 || { tail -60 configure.log; exit 1; }
echo "Compiling BAASH"
make -j"$(sysctl -n hw.ncpu)" baash >build.log 2>&1 || { tail -100 build.log; exit 1; }
strip -x baash
codesign --force --sign - baash
codesign -v --strict baash
lipo baash -verify_arch "$(uname -m)"
otool -L baash
otool -l baash | grep -A5 LC_BUILD_VERSION
./baash --version
./baash --settings
