#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(python3 scripts/version.py)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
payload=$work/payload

desktop-file-validate packaging/acalc.desktop
mkdir -p "$payload/usr/bin"
tar -xzf dist/acalc-linux-x86_64-glibc227.tar.gz -C "$payload/usr/bin" acalc
install -Dm644 packaging/acalc.desktop "$payload/usr/share/applications/acalc.desktop"
install -Dm644 assets/acalc.png "$payload/usr/share/icons/hicolor/256x256/apps/acalc.png"

mkdir "$payload/DEBIAN"
cat > "$payload/DEBIAN/control" <<CONTROL
Package: acalc
Version: $version-1
Architecture: amd64
Maintainer: acalc contributors <maintainers@acalc.example>
Section: math
Priority: optional
Depends: libc6 (>= 2.27), libx11-6, libxcb1, libxkbcommon0, libxkbcommon-x11-0, libwayland-client0, libwayland-cursor0
Description: Native desktop calculator
 Desktop calculator with scientific, statistics and programmer modes.
CONTROL
dpkg-deb --root-owner-group -Zxz --build "$payload" dist/acalc-linux-amd64.deb
rpmbuild -bb --define "_tmppath $work" --define "_dbpath $work/db" \
    --define "_topdir $work" --define "acalc_version $version" packaging/acalc.spec
cp "$work/RPMS/x86_64/acalc-$version-1.x86_64.rpm" dist/acalc-linux-x86_64.rpm
