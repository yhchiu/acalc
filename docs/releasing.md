# Publish a GitHub Release

[acalc](../README.md) · [繁體中文](releasing.zh-TW.md)

## Prepare the version

Update `package.version` in [Cargo.toml](../Cargo.toml). Use three numeric components from 0 to 65535, such as `1.1.2`. Run `cargo check` to refresh the lockfile. Run the [tests](testing.md) and commit the manifest and any lockfile changes.

## Check the downloads locally

On Linux with Python 3.11+, run `./tests/packaging/release.sh` to test staging with temporary sample files. For a full rehearsal, collect all [packages](packaging.md) from the same commit in `dist/`, with the DMG and ZIP under `dist/macos/`.

```sh
./scripts/stage-release.sh "v$(python3 scripts/version.py)"
(cd dist/release && sha256sum --check --strict SHA256SUMS.txt)
```

Staging creates a new directory with seven versioned downloads and their SHA-256 checksums. If `dist/release/` exists, pass a fresh path as the second argument and verify the files there. Staging rejects missing or empty files.

## Publish

Push the matching tag **only when ready to publish**. From the intended release commit, run the following commands.

```sh
tag="v$(python3 scripts/version.py)"
git tag "$tag"
git push origin "$tag"
```

The [workflow](../.github/workflows/build.yml) builds and tests packages on pushes and pull requests. Only a pushed tag matching the Cargo version (for example `v1.1.2`) triggers publication after staging and GUI tests pass. The release job verifies the checksums again and creates a release with generated notes. Only that job has write access. It will not replace an existing release.
