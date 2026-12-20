#!/usr/bin/env bash
# Build both CPUs from the locked dependency graph on a Mac.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $(uname -s) != Darwin ]]; then
    echo "macOS packaging requires macOS and Xcode command line tools" >&2
    exit 1
fi
version=$(python3 scripts/version.py)
export MACOSX_DEPLOYMENT_TARGET=11.0
identity=${MACOS_SIGN_IDENTITY:--}
profile=${MACOS_NOTARY_PROFILE:-}
if [[ -n $profile && $identity == - ]]; then
    echo "Notarization requires a Developer ID Application identity" >&2
    exit 1
fi

cargo build --release --locked --bin acalc \
    --target aarch64-apple-darwin --target x86_64-apple-darwin
target=${CARGO_TARGET_DIR:-target}

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
app="$work/image/acalc.app"
exe="$app/Contents/MacOS/acalc"
plist="$app/Contents/Info.plist"
icons="$work/acalc.iconset"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$icons" dist/macos
cp packaging/Info.plist "$plist"
plutil -insert CFBundleVersion -string "$version" "$plist"
plutil -insert CFBundleShortVersionString -string "$version" "$plist"
plutil -insert LSMinimumSystemVersion -string "$MACOSX_DEPLOYMENT_TARGET" "$plist"
plutil -lint "$plist"
for size in 16 32 128 256 512; do
    sips -z "$size" "$size" assets/acalc.png --out "$icons/icon_${size}x${size}.png" >/dev/null
    double=$((2 * size))
    sips -z "$double" "$double" assets/acalc.png --out "$icons/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$icons" -o "$app/Contents/Resources/acalc.icns"

lipo -create "$target/aarch64-apple-darwin/release/acalc" \
    "$target/x86_64-apple-darwin/release/acalc" -output "$exe"
chmod 755 "$exe"
lipo "$exe" -verify_arch arm64 x86_64
if [[ $identity == - ]]; then
    codesign --force --sign - "$app"
else
    codesign --force --options runtime --timestamp --sign "$identity" "$app"
fi
codesign --verify --strict --all-architectures "$app"

notarize() {
    xcrun notarytool submit "$1" --keychain-profile "$profile" --wait
    xcrun stapler staple "$2"
    xcrun stapler validate "$2"
}
if [[ -n $profile ]]; then
    ditto -c -k --keepParent "$app" "$work/submission.zip"
    notarize "$work/submission.zip" "$app"
    spctl --assess --type execute "$app"
fi

base="acalc-$version-macos-universal2"
ditto -c -k --keepParent "$app" "$work/$base.app.zip"
ln -s /Applications "$work/image/Applications"
dmg="$work/$base.dmg"
hdiutil create -volname acalc -srcfolder "$work/image" -format UDZO -fs HFS+ "$dmg"
if [[ $identity != - ]]; then
    codesign --timestamp --sign "$identity" "$dmg"
fi
if [[ -n $profile ]]; then
    notarize "$dmg" "$dmg"
    spctl --assess --type open --context context:primary-signature "$dmg"
fi
hdiutil verify "$dmg"
mv "$dmg" "$work/$base.app.zip" dist/macos/
