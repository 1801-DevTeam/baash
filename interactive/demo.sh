#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# A disposable project with seeded history, independent of user config.
set -eu
binary=$(command -v "$1") || { echo "Pass the path to baash." >&2; exit 1; }
binary=$(realpath "$binary")
home=$(mktemp -d)
trap 'rm -rf -- "$home"' EXIT
trap 'exit 1' HUP INT TERM
mkdir -p "$home/orchard/.git" "$home/.config/baash"
cd "$home/orchard"
printf '%s\n' 'ref: refs/heads/orchard' > .git/HEAD
printf '%s\n' '{"scripts":{"build":"echo Orchard build","test":"echo Orchard tests"}}' > package.json
printf 'harvest:\n\t@echo "Picked 12 apples"\n' > Makefile
printf '%s\n' 'echo summer peaches' 'echo autumn apples' 'make harvest' > "$home/history"
printf '%s\n' 'history = true' '[[snippets]]' 'label = "Name a fruit"' \
    'command = "echo Picking {} today"' > "$home/.config/baash/config.toml"
env -i HOME="$home" BAASH_THEME="${BAASH_THEME:-ridge}" NO_COLOR="${NO_COLOR:-}" \
    TERM="${TERM:-xterm-256color}" "$binary" --art
cat <<'GUIDE'

  BAASH    Practice in a temporary project

  1   Type echo au and press Right to accept the suggestion.
  2   Press Ctrl-X then p and type harvest. Enter inserts the command.
      Press Enter again to run it.
  3   Press Ctrl-X then n. Enter inserts a snippet. Type apples.
  4   Run false | true and press Ctrl-X then i to see both statuses.
  5   Press Ctrl-R to search. Esc closes any menu.
  6   Try Ctrl-X then j for outcomes, or type git diff --stat and Ctrl-X h.

  In wide Ridge or Glacial menus, Ctrl-O toggles the preview.
  Type exit to leave. Demo history and files are removed on exit.
  This is a real shell. Commands can still affect files outside the demo.

GUIDE
env -i HOME="$home" BAASH_THEME="${BAASH_THEME:-ridge}" NO_COLOR="${NO_COLOR:-}" \
    TERM="${TERM:-xterm-256color}" PATH=/usr/bin:/bin LC_ALL=C.UTF-8 \
    BAASH_MENU_BG="${BAASH_MENU_BG:-opaque}" BAASH_PREVIEW="${BAASH_PREVIEW:-auto}" \
    HISTFILE="$home/history" BAASH_PROMPT=compact INPUTRC=/dev/null \
    "$binary" --noprofile --norc -i
