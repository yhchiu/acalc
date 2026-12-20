#!/usr/bin/env bash
# Assemble an explicit set of release assets in a fresh directory.
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(python3 scripts/version.py "${1:?expected vX.Y.Z}")
output=${2:-dist/release}
mkdir "$output"
prefix="$output/acalc-$version"
cp dist/acalc-windows-x86_64.exe "$prefix-windows-x86_64.exe"
cp dist/acalc-windows-x86_64-setup.exe "$prefix-windows-x86_64-setup.exe"
cp dist/acalc-linux-amd64.deb "$prefix-linux-amd64.deb"
cp dist/acalc-linux-x86_64.rpm "$prefix-linux-x86_64.rpm"
cp dist/acalc-linux-x86_64-glibc227.tar.gz "$prefix-linux-x86_64.tar.gz"
cd "$output"
sha256sum acalc-* > SHA256SUMS.txt
