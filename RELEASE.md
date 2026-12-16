# Releasing

A release raises the version, merges the changelog, and tags the merged commit. The tag starts the release workflow, which builds the packages and publishes the GitHub release.

## The release commit

On a `release/X.Y.Z` branch, in one commit:

1. Raise `[workspace.package] version` in `Cargo.toml`. Run `cargo check` to update `Cargo.lock`. The Android app takes its version from the tag in the release, and from `Cargo.toml` in a local build.
2. Merge the changelog fragments:

   ```sh
   task changelog:release -- X.Y.Z
   ```

   This adds the `## [X.Y.Z] - <date>` section to `CHANGELOG.md` and deletes the fragments in `changelog.d/`. Read the new section and fix its wording in `CHANGELOG.md` if needed. The command fails when there are no fragments; a release with nothing to tell users still needs one.

3. Run `task check`.

Change nothing else in this commit. The CI workflow recognizes a commit that changes only the version numbers and the changelog, and skips the build jobs for it, since `master` has already passed them and the release workflow builds everything again.

## Merging and tagging

`master` is protected, so open a pull request for the release branch and merge it once the checks pass. Then tag the merged commit with an annotated tag and push the tag:

```sh
git tag -a vX.Y.Z -m "X.Y.Z" <merged commit>
git push origin vX.Y.Z
```

The release workflow first checks the tag: it must be `vX.Y.Z` on `master` and match `[workspace.package] version`, and `CHANGELOG.md` must have a section for its version. It fails at once if not. It then runs the full CI on the tag, every platform, next to the release builds, and publishes the release only when both pass. The GitHub release notes are the changelog section, followed by GitHub's list of merged pull requests. The release also carries `SHA256SUMS.txt` and `update.json`, from which the apps learn that a newer version is out (`releases/latest/download/update.json`; a prerelease is never `latest`).

A tag `vX.Y.Z-rc.N` (with `version = "X.Y.Z-rc.N"` in `Cargo.toml`) is published as a prerelease. It merges no fragments and needs no changelog section; its notes are GitHub's list only.
