#!/usr/bin/env bash
# Exercise package transactions in empty roots using the host desktop libraries.
set -euo pipefail
cd "$(dirname "$0")/../.."
version=$(python3 scripts/version.py)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
tar -xzf dist/acalc-linux-x86_64-glibc227.tar.gz -C "$work" acalc

python3 tests/packaging/fonts.py "$work/acalc"

check_install() {
    cmp "$work/acalc" "$1/usr/bin/acalc"
    cmp packaging/acalc.desktop "$1/usr/share/applications/acalc.desktop"
    cmp assets/acalc.png "$1/usr/share/icons/hicolor/256x256/apps/acalc.png"
    ACALC_TEST_BINARY="$1/usr/bin/acalc" ./scripts/with-linux-display.sh x11 \
        cargo test --locked --test gui -- --ignored --test-threads=1 \
            default_renderer_shows_the_window_without_user_input release_languages
}

check_removal() {
    [[ ! -e "$1/usr/bin/acalc" && ! -e "$1/usr/share/applications/acalc.desktop" &&
        ! -e "$1/usr/share/icons/hicolor/256x256/apps/acalc.png" ]]
}

deb=dist/acalc-linux-amd64.deb
[[ $(dpkg-deb -f "$deb" Version) == "$version-1" ]]
mkdir -p "$work/deb/var/lib/dpkg"
touch "$work/deb/var/lib/dpkg/status"
dpkg --root="$work/deb" --force-not-root --force-depends -i "$deb"
check_install "$work/deb"
dpkg --root="$work/deb" --force-not-root -r acalc
check_removal "$work/deb"

mkdir "$work/rpm"
# Relocate the three files for this test so rpm needs no privileged chroot.
rpm_args=(--dbpath "$work/rpm/db" --noplugins)
package=dist/acalc-linux-x86_64.rpm
[[ $(rpm -qp --qf "%{LICENSE}" "$package") == GPL-3.0-only ]]
rpm "${rpm_args[@]}" -qpl "$package" > "$work/files"
diff -u "$work/files" - <<'FILES'
/usr/bin/acalc
/usr/share/applications/acalc.desktop
/usr/share/icons/hicolor/256x256/apps/acalc.png
FILES
rpm "${rpm_args[@]}" --nodeps --noscripts --badreloc --relocate "/usr=$work/rpm/usr" -i "$package"
[[ $(rpm "${rpm_args[@]}" -q acalc) == "acalc-$version-1.x86_64" ]]
check_install "$work/rpm"
rpm "${rpm_args[@]}" --nodeps --noscripts -e acalc
check_removal "$work/rpm"
