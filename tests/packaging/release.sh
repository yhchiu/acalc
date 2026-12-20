#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
version=$(python3 scripts/version.py)
if ./scripts/stage-release.sh "v$version-extra" "$work/assets"; then
    echo "Accepted a mismatched tag" >&2
    exit 1
fi
./scripts/stage-release.sh "v$version" "$work/assets"
cd "$work/assets"
sha256sum --check --strict SHA256SUMS.txt
[[ $(wc -l < SHA256SUMS.txt) == 5 ]]
for suffix in windows-x86_64.exe windows-x86_64-setup.exe linux-amd64.deb linux-x86_64.rpm linux-x86_64.tar.gz; do
    [[ -s "acalc-$version-$suffix" ]]
done
