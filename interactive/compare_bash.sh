#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Run from the checkout. Supply matching out-of-tree build directories.
set -eu
if [ "$#" != 3 ]; then
    echo "usage: $0 STOCK_BUILD BAASH_BUILD NEW_RESULTS_DIRECTORY" >&2
    exit 2
fi
stock=$(realpath "$1")
candidate=$(realpath "$2")
mkdir -m 700 -- "$3"
results=$(realpath "$3")
make -C "$candidate" recho zecho printenv xcase
for which in stock candidate; do
    root=$results/$which
    mkdir -p "$root/home" "$root/tmp"
    mkdir "$root/tests"
    for helper in recho zecho printenv xcase; do
        cp "$candidate/$helper" "$root/tests/"
    done
    case $which in
        stock) build=$stock; cp "$stock/bash" "$root/bash" ;;
        candidate) build=$candidate; cp "$candidate/baash" "$root/bash" ;;
    esac
    (
        cd tests
        env -i HOME="$root/home" TMPDIR="$root/tmp" LOCPATH="${LOCPATH:-}" \
            LANG=C.UTF-8 BUILD_DIR="$build" PATH="$root/tests:/usr/bin:/bin" \
            THIS_SH="$root/bash" /bin/sh run-all </dev/null >"$root/log" 2>&1
    )
    printf '%s groups ' "$which"
    grep -c '^run-' "$root/log"
done
# Review the entire diff. run-all also returns success on fixture mismatches.
diff -u "$results/stock/log" "$results/candidate/log"
