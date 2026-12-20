#!/usr/bin/env bash
# Assemble an explicit set of release assets in a fresh directory.
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(python3 scripts/version.py "${1:?expected vX.Y.Z}")
output=${2:-dist/release}
inputs=(
    dist/acalc-windows-x86_64.exe
    dist/acalc-windows-x86_64-setup.exe
    dist/acalc-linux-amd64.deb
    dist/acalc-linux-x86_64.rpm
    dist/acalc-linux-x86_64-glibc227.tar.gz
    "dist/macos/acalc-$version-macos-universal2.dmg"
    "dist/macos/acalc-$version-macos-universal2.app.zip"
)
for file in "${inputs[@]}"; do
    if [[ ! -f $file || ! -s $file || -L $file ]]; then
        echo "Missing or invalid release file: $file" >&2
        exit 1
    fi
done
mkdir "$output"
for file in "${inputs[@]}"; do
    name=${file##*/}
    case "$file" in
        dist/macos/*) cp "$file" "$output/$name" ;;
        *) name=${name/-glibc227.tar.gz/.tar.gz}
           cp "$file" "$output/acalc-$version-${name#acalc-}" ;;
    esac
done
cd "$output"
sha256sum acalc-* > SHA256SUMS.txt
