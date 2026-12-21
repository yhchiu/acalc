#!/usr/bin/env bash
# Exercise both downloads in isolation without touching /Applications.
set -euo pipefail
cd "$(dirname "$0")/../.."
version=$(python3 scripts/version.py)
base="dist/macos/acalc-$version-macos-universal2"
work=$(mktemp -d)
mount="$work/volume"
mounted=0
child=
cleanup() {
    if [[ -n $child ]]; then
        kill "$child" 2>/dev/null || true
        wait "$child" || true
    fi
    if [[ $mounted == 1 ]]; then
        hdiutil detach "$mount" || exit 1
    fi
    rm -rf "$work"
}
trap cleanup EXIT

ditto -x -k "$base.app.zip" "$work/portable"
hdiutil attach -readonly -nobrowse -mountpoint "$mount" "$base.dmg"
mounted=1
[[ $(readlink "$mount/Applications") == /Applications ]]
ditto "$mount/acalc.app" "$work/installed/acalc.app"
hdiutil detach "$mount"
mounted=0

diff -r "$work/portable/acalc.app/Contents" "$work/installed/acalc.app/Contents"
mkdir -p "$work/home/Library/Application Support/acalc"
prefs="$work/home/Library/Application Support/acalc/appearance.ini"
check_startup() {
    local language=$1
    HOME="$work/home" ACALC_TRACE_STARTUP=1 "$exe" 2>"$work/trace" &
    child=$!
    for ((i=0; i<150; i++)); do
        if grep -q '^ACALC_FIRST_FRAME_MS=' "$work/trace"; then break; fi
        kill -0 "$child" 2>/dev/null || break
        sleep 0.1
    done
    grep '^ACALC_FIRST_FRAME_MS=' "$work/trace" || { cat "$work/trace" >&2; exit 1; }
    if [[ $language == auto ]]; then
        grep -Eq '^ACALC_LANGUAGE=(en|zh-TW|zh-CN|ja|ko)$' "$work/trace"
        [[ ! -e $prefs ]]
    else
        grep -qx "ACALC_LANGUAGE=$language" "$work/trace"
    fi
    # Ask only our own process to quit, with no UI scripting permission.
    ACALC_PID="$child" xcrun swift -e '
        import AppKit
        let pid = Int32(ProcessInfo.processInfo.environment["ACALC_PID"]!)!
        guard let app = NSRunningApplication(processIdentifier: pid),
              app.terminate() else { exit(1) }
    '
    for ((i=0; i<100; i++)); do
        kill -0 "$child" 2>/dev/null || break
        sleep 0.1
    done
    if kill -0 "$child" 2>/dev/null; then exit 1; fi
    wait "$child"
    child=
}

for package in installed portable; do
    app="$work/$package/acalc.app"
    exe="$app/Contents/MacOS/acalc"
    plist="$app/Contents/Info.plist"
    [[ -x $exe && -s "$app/Contents/Resources/acalc.icns" ]]
    [[ $(plutil -extract CFBundleExecutable raw "$plist") == acalc ]]
    [[ $(plutil -extract CFBundleShortVersionString raw "$plist") == "$version" ]]
    [[ $(plutil -extract CFBundleVersion raw "$plist") == "$version" ]]
    [[ $(plutil -extract LSMinimumSystemVersion raw "$plist") == 11.0 ]]
    codesign --verify --strict --all-architectures "$app"
    lipo "$exe" -verify_arch arm64 x86_64
    for arch in arm64 x86_64; do
        lipo "$exe" -thin "$arch" -output "$work/$arch"
        python3 tests/packaging/fonts.py "$work/$arch"
        minos=$(xcrun vtool -arch "$arch" -show-build "$exe" | awk '$1 == "minos" {print $2}')
        [[ $minos == 11.0 || $minos == 11.0.0 ]]
    done

    check_startup auto
    for language in en zh-TW zh-CN ja ko; do
        printf 'zoom=100\nlanguage=%s\n' "$language" > "$prefs"
        cp "$prefs" "$work/original"
        check_startup "$language"
        cmp "$work/original" "$prefs"
    done
    rm "$prefs"
    rm -rf "$app"
done
