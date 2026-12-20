#!/usr/bin/env bash
# Exercise staging without requiring a Mac or touching local downloads.
set -euo pipefail
cd "$(dirname "$0")/../.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/scripts" "$work/dist/macos"
cp Cargo.toml "$work"
cp scripts/{version.py,stage-release.sh} "$work/scripts"
cd "$work"
version=$(python3 scripts/version.py)
tag="v$version"

reject() {
    if ./scripts/stage-release.sh "$1" 2>error.log; then
        echo "Unexpected success for $1" >&2
        exit 1
    fi
    [[ ! -e dist/release ]]
}
for suffix in windows-x86_64.exe windows-x86_64-setup.exe linux-amd64.deb linux-x86_64.rpm linux-x86_64-glibc227.tar.gz; do
    echo "$suffix" > "dist/acalc-$suffix"
done
base="acalc-$version-macos-universal2"
echo dmg > "dist/macos/$base.dmg"
reject "$tag"
touch "dist/macos/$base.app.zip"
reject "$tag"
echo zip > "dist/macos/$base.app.zip"
reject "$tag-extra"
echo ignored > dist/unrelated.txt
./scripts/stage-release.sh "$tag"
cd dist/release
sha256sum --check --strict SHA256SUMS.txt
[[ $(wc -l < SHA256SUMS.txt) == 7 ]]
for suffix in windows-x86_64.exe windows-x86_64-setup.exe linux-amd64.deb linux-x86_64.rpm linux-x86_64.tar.gz macos-universal2.dmg macos-universal2.app.zip; do
    [[ -s "acalc-$version-$suffix" ]]
done
cmp "$base.app.zip" "../macos/$base.app.zip"
cmp "$base.dmg" "../macos/$base.dmg"
echo changed >> "$base.dmg"
if sha256sum --check --strict SHA256SUMS.txt >/dev/null 2>&1; then
    echo "Accepted a modified disk image" >&2
    exit 1
fi
