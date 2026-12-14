#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
set -eu
mkdir -p "$1/source" "$1/build"
git archive 9c465866 -o "$1/bash.tar"
tar -xf "$1/bash.tar" -C "$1/source"
cd "$1/build"
export MACOSX_DEPLOYMENT_TARGET=13.0
(../source/configure --without-bash-malloc --disable-nls --with-curses &&
 make -j"$(sysctl -n hw.ncpu)" bash) >stock.log 2>&1 || { tail -60 stock.log; exit 1; }
strip -x bash
codesign --force --sign - bash
./bash --version
