# BAASH preview releases

The [preview workflow](https://github.com/1801-DevTeam/baash/actions/workflows/preview.yml) builds from a single commit on `main`. Publishing requires a maintainer to start a run with **Publish a GitHub prerelease if all packages pass** selected. Leave it unchecked for a rehearsal. No merge or ordinary push publishes code to users.

## Cut a preview

1. Review the release commit, platform test results and [public notes](notes.md). Keep the unsigned Windows and unnotarized Mac disclosures current.
2. Start the workflow on `main`. Check the Linux, Apple silicon, Intel and Windows jobs. The runners build fresh archives. The staging artifacts expire after one day.
3. Review the verification job. It checks revision files, licenses, executables, source dependencies and the extracted Windows file hashes. It builds a single `SHA256SUMS`. The publication job requires the same HEAD on main and compares GitHub’s upload digests to the local bytes before publishing the draft.
4. Confirm the GitHub prerelease named `preview-<12 hex characters>`. Check the public asset links in [Downloads](https://baashell.com/download/). Check the revision under the platform heading and in the copyable Linux commands. Extract and try the relevant downloads. Compare the SHA-256 values with the release.
5. The site checks for complete prereleases when a download guide opens. To refresh the offline fallback, set `website/preview.txt` to the verified tag, build and deploy the site as described in [website/README.md](../website/README.md). Never point the fallback at a candidate or draft.

## Updates and failures

- Publishing a release requires a fresh commit. Keep prior tags and archives intact. The banner may remain the same across builds, so compare the full `REVISION`.
- Check availability of the pinned MSYS2 packages before publishing. When rotating the runtime, review the binaries and corresponding source archives together. Update `windows/msys2.json` and `windows/msys2-sources.json` as a pair. The Windows build compares each package recipe with the binary build record. Check any change to the supplemental libffi recipe.
- A failed build never promotes a subset of platforms. For a transient infrastructure failure, rerun failed jobs while their dependencies are still available. If publishing failed, first inspect the draft, assets and tag. Reconcile what was uploaded before attempting another publication. Avoid uploading a mixed set.
- For rollback, restore the last known good site fallback if necessary, withdraw the affected public preview and confirm a fresh Downloads page resolves the previous complete set. Keep matching source available for distributed binaries. People who installed a preview should switch their PATH or profile back to the previous folder. BAASH does not replace installed binaries in the background.

Keep the GitHub repository public for these standard hosted jobs. Check billing and permissions before changing repository visibility or runner classes.
