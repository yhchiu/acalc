# Build installers and archives

[acalc](../README.md) · [繁體中文](packaging.zh-TW.md)

Run the scripts from the project root with Python 3.11 or newer. They read the package version from [Cargo.toml](../Cargo.toml).

## Linux and Windows

On x86-64 Linux, [build the portable versions](building.md) for the platforms you need. Install the packaging tools, then run the corresponding scripts.

```sh
sudo apt-get install nsis dpkg rpm desktop-file-utils
./scripts/package-linux.sh
./scripts/package-windows.sh
```

- The Linux script extracts the portable tarball and adds a desktop entry and icon. It writes `dist/acalc-linux-amd64.deb` and `dist/acalc-linux-x86_64.rpm`.
- NSIS packages the portable EXE as `dist/acalc-windows-x86_64-setup.exe`. The script also checks the installer's Windows 7 imports.

## macOS Universal 2

On a Mac with Xcode Command Line Tools and Rust installed via rustup, run the following commands.

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
./scripts/package-macos.sh
```

The script builds both architectures for macOS 11.0 or newer, merges them with `lipo` and signs the app. Find the DMG and portable `.app.zip` in `dist/macos/`.

Signing defaults to ad hoc. To sign with Developer ID, set `MACOS_SIGN_IDENTITY` to a Developer ID Application identity in the keychain. To submit the app and DMG to Apple, also set `MACOS_NOTARY_PROFILE` to an existing notarytool keychain profile. The script waits for notarization, staples tickets, checks Gatekeeper and rebuilds the ZIP with the stapled app. Keep credentials out of pull request builds.

[Test packages](testing.md) · [Stage a release](releasing.md)
