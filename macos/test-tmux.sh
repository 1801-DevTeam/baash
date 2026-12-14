#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Test-only tools. Intel Homebrew can build OpenSSL from source for
# libevent. tmux uses only libevent_core and the system ncurses.
set -eu
[ -n "$RUNNER_TEMP" ] && [ -n "$GITHUB_PATH" ] || exit 2
if command -v tmux >/dev/null; then tmux -V; exit 0; fi
dir=$(mktemp -d "$RUNNER_TEMP/baash-screen.XXXXXXXX")
cd "$dir"
curl -fsSL --retry 2 -o event.tar.gz https://github.com/libevent/libevent/releases/download/release-2.1.12-stable/libevent-2.1.12-stable.tar.gz
curl -fsSL --retry 2 -o tmux.tar.gz https://github.com/tmux/tmux/releases/download/3.5a/tmux-3.5a.tar.gz
curl -fsSL --retry 2 -o utf8proc.tar.gz https://github.com/JuliaStrings/utf8proc/archive/refs/tags/v2.10.0.tar.gz
shasum -a 256 -c <<'HASH'
6f4f1b639daa6dca9f80bc5db1233e9cbaa31a67790887106160b33ef743f136  utf8proc.tar.gz
92e6de1be9ec176428fd2367677e61ceffc2ee1cb119035037a27d346b0403bb  event.tar.gz
16216bd0877170dfcc64157085ba9013610b12b082548c7c9542cc0103198951  tmux.tar.gz
HASH
tar -xzf event.tar.gz
tar -xzf tmux.tar.gz
tar -xzf utf8proc.tar.gz
export PKG_CONFIG=/usr/bin/false
export CC=/usr/bin/clang CFLAGS="-O1 -Wno-error"
jobs=$(sysctl -n hw.ncpu)
(
    cd libevent-2.1.12-stable
    ./configure --disable-shared --disable-openssl --disable-libevent-regress --disable-samples &&
    make include/event2/event-config.h &&
    make -j"$jobs" libevent_core.la
) >event.log 2>&1 || { tail -60 event.log; exit 1; }
event=$dir/libevent-2.1.12-stable
(
    cd utf8proc-2.10.0
    "$CC" -O2 -c utf8proc.c && ar rcs libutf8proc.a utf8proc.o
)
export LIBUTF8PROC_CFLAGS="-I$dir/utf8proc-2.10.0"
export LIBUTF8PROC_LIBS="$dir/utf8proc-2.10.0/libutf8proc.a"
(
    cd tmux-3.5a
    CPPFLAGS="-I$event/include" LDFLAGS="-L$event/.libs" ./configure --enable-utf8proc &&
    make -j"$jobs" tmux
) >tmux.log 2>&1 || { tail -60 tmux.log; exit 1; }
"$dir/tmux-3.5a/tmux" -V
echo "$dir/tmux-3.5a" >> "$GITHUB_PATH"
