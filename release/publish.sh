#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Publish only a fully uploaded, verified draft. Never modify a prior release.
set -euo pipefail
test "$GITHUB_REPOSITORY" = 1801-DevTeam/baash
test "$GITHUB_REF" = refs/heads/main
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
tag="preview-${GITHUB_SHA:0:12}"
(cd dist && sha256sum --strict -c SHA256SUMS)
test "$(gh api "repos/$GITHUB_REPOSITORY/commits/main" --jq .sha)" = "$GITHUB_SHA"
gh release create "$tag" --draft --prerelease --target "$GITHUB_SHA" \
    --title "BAASH preview · ${GITHUB_SHA:0:12}" --notes-file release/notes.md dist/*
release_id=$(gh release view "$tag" --json databaseId --jq .databaseId)
gh api "repos/$GITHUB_REPOSITORY/releases/$release_id" > "$RUNNER_TEMP/uploaded.json"
python3 - "$RUNNER_TEMP/uploaded.json" <<'PY'
from pathlib import Path
import json, hashlib, sys
assets = json.loads(Path(sys.argv[1]).read_text())['assets']
uploaded = {a['name']:a['digest'] for a in assets if a['state']=='uploaded'}
local = {}
for path in Path('dist').iterdir():
    with path.open('rb') as f:
        local[path.name] = 'sha256:' + hashlib.file_digest(f, 'sha256').hexdigest()
if uploaded != local or len(assets) != 7:
    raise SystemExit('Upload mismatch. Inspect the unpublished draft.')
PY
gh release edit "$tag" --draft=false --prerelease
