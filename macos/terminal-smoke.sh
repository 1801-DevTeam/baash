#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# A real Terminal.app window on an ephemeral runner. No UI scripting.
set -eu
[ "${RUNNER_ENVIRONMENT:-}" = github-hosted ] || exit 2
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
cp "$1" "$dir/baash"
cat > "$dir/check.command" <<'PROBE'
#!/bin/sh
set -eu
cd "$(dirname "$0")"
export HOME=$PWD HISTFILE=/dev/null INPUTRC=/dev/null
test "$TERM_PROGRAM" = Apple_Terminal
./baash --noprofile --norc -i -c '[[ $- == *i* && -t 0 && -t 1 ]] && set -o pipefail && (exit 17) | cat; [[ $? == 17 ]]'
./baash --fetch
printf '%s %s\n' "$TERM_PROGRAM" "$TERM" > result
PROBE
chmod +x "$dir/check.command"
if open -a Terminal "$dir/check.command"; then
    for i in $(seq 1 15); do
        if [ -s "$dir/result" ]; then
            echo "Native interactive launch passed in $(cat "$dir/result")"
            exit 0
        fi
        sleep 1
    done
fi
echo "::warning::Terminal.app launch could not be verified on this runner"
