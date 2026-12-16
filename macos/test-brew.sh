#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Use only on a fresh ephemeral hosted runner.
set -eu
[ "${RUNNER_ENVIRONMENT:-}" = github-hosted ] && [ "${RUNNER_OS:-}" = macOS ] || exit 2
out=$(cd "$1" && pwd -P)
set -- "$out"/baash-*.tar.gz
test "$#" -eq 1 && test -f "$1" || exit 1
# Homebrew runs the formula in a clean environment.
mkdir -p "$HOME/Downloads"
test ! -e "$HOME/Downloads/$(basename "$1")"
cp "$1" "$HOME/Downloads/"
tap="$(brew --repository)/Library/Taps/1801-devteam/homebrew-private"
test ! -e "$tap"
mkdir -p "$tap/Formula"
cp "$out/baash.rb" "$tap/Formula/"
git init -q "$tap"
git -C "$tap" add Formula
git -C "$tap" -c user.name=fixture -c user.email=fixture@example.invalid commit -qm "Test local tap"
brew install 1801-devteam/private/baash
brew test 1801-devteam/private/baash
brew uninstall 1801-devteam/private/baash
