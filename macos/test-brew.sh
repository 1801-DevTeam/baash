#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Use only on a fresh ephemeral hosted runner.
set -eu
[ "${RUNNER_ENVIRONMENT:-}" = github-hosted ] && [ "${RUNNER_OS:-}" = macOS ] || exit 2
out=$(cd "$1" && pwd -P)
export BAASH_ARCHIVE=$(echo "$out"/baash-*.tar.gz)
test -f "$BAASH_ARCHIVE"
tap="$(brew --repository)/Library/Taps/fibonoir/homebrew-private"
test ! -e "$tap"
mkdir -p "$tap/Formula"
cp "$out/baash.rb" "$tap/Formula/"
git init -q "$tap"
git -C "$tap" add Formula
git -C "$tap" -c user.name=fixture -c user.email=fixture@example.invalid commit -qm "Test local tap"
brew install --build-from-source fibonoir/private/baash
brew test fibonoir/private/baash
brew uninstall fibonoir/private/baash
