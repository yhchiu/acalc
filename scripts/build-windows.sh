#!/usr/bin/env bash
# Cross-compile a Windows x86_64 acalc.exe on Linux that runs on
# Windows 7 SP1 / Server 2008 R2 and every later version.
#
# Stable Rust's x86_64-pc-windows-gnu target needs Windows 10: its standard
# library imports ProcessPrng and WaitOnAddress. The x86_64-win7-windows-gnu
# target keeps the older APIs but is tier 3, so it builds the standard
# library from source on a pinned nightly toolchain.

set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

nightly="nightly-2026-12-18"
rust_target=x86_64-win7-windows-gnu
linker=x86_64-w64-mingw32-gcc
export WINDRES="${WINDRES:-x86_64-w64-mingw32-windres}"
exe="${CARGO_TARGET_DIR:-target}/${rust_target}/release/acalc.exe"
out=dist/acalc-windows-x86_64.exe

missing=0

if ! command -v rustup >/dev/null 2>&1; then
    missing=1
    cat >&2 <<'EOF'
rustup was not found. Install Rust with rustup, then open a new shell:
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  . "$HOME/.cargo/env"

EOF
elif ! rustup toolchain list | grep -q "^${nightly}"; then
    missing=1
    cat >&2 <<EOF
The ${nightly} toolchain with rust-src is not installed. Install it with:
  rustup toolchain install ${nightly} --profile minimal --component rust-src

EOF
elif ! rustup component list --toolchain "$nightly" --installed | grep -q '^rust-src'; then
    missing=1
    cat >&2 <<EOF
rust-src is missing from ${nightly}. Install it with:
  rustup component add rust-src --toolchain ${nightly}

EOF
fi

if ! command -v "$linker" >/dev/null 2>&1; then
    missing=1
    cat >&2 <<EOF
${linker} was not found. Install the MinGW-w64 cross compiler:
  Debian/Ubuntu: sudo apt-get install gcc-mingw-w64-x86-64
  Fedora:        sudo dnf install mingw64-gcc
  Arch:          sudo pacman -S mingw-w64-gcc

EOF
fi

if ! command -v "$WINDRES" >/dev/null 2>&1; then
    missing=1
    cat >&2 <<EOF
$WINDRES was not found. Install the MinGW-w64 resource compiler for the icon:
  Debian/Ubuntu: sudo apt-get install binutils-mingw-w64-x86-64

EOF
fi

./scripts/check-windows-imports.sh --check-tools || missing=1

if [[ "$missing" -ne 0 ]]; then
    echo "Install the missing tools above, then run this script again." >&2
    exit 1
fi

echo "Using $(rustup run "$nightly" rustc --version)"
echo "Using $($linker --version | head -1)"
echo "Building ${rust_target}"

cargo "+${nightly}" build \
    -Z build-std=std,panic_abort \
    --release --locked --target "$rust_target"

if [[ ! -f "$exe" ]]; then
    echo "error: expected executable at ${exe}" >&2
    exit 1
fi

./scripts/check-windows-imports.sh "$exe"

mkdir -p dist
cp "$exe" "$out"

echo "Executable: ${exe}"
echo "Copy: ${out}"
