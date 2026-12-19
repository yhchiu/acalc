#!/usr/bin/env bash
# Build a Linux x86_64 acalc binary that needs only glibc 2.27.

set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

zig_version=0.17.1
zigbuild_version=0.25.0
rust_target=x86_64-unknown-linux-gnu
zig_target=x86_64-unknown-linux-gnu.2.27
glibc_limit=2.27
binary="target/${rust_target}/release/acalc"
tarball=dist/acalc-linux-x86_64-glibc227.tar.gz

if [[ "$(uname -s)" != "Linux" ]]; then
    echo "This script builds the Linux x86_64 binary and must run on Linux." >&2
    exit 1
fi

missing=0

if ! command -v cargo >/dev/null 2>&1; then
    missing=1
    cat >&2 <<'EOF'
cargo was not found. Install Rust, then open a new shell:
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  . "$HOME/.cargo/env"

EOF
fi

if ! command -v zig >/dev/null 2>&1; then
    missing=1
    host_arch=$(uname -m)
    case "$host_arch" in
        x86_64 | aarch64) ;;
        arm64) host_arch=aarch64 ;;
        *) host_arch="" ;;
    esac
    if [[ -n "$host_arch" ]]; then
        cat >&2 <<EOF
zig was not found. Install Zig ${zig_version} and put it on PATH:
  curl -fsSL -o /tmp/zig.tar.xz \\
    https://ziglang.org/download/${zig_version}/zig-${host_arch}-linux-${zig_version}.tar.xz
  mkdir -p "\$HOME/.local"
  tar -C "\$HOME/.local" -xf /tmp/zig.tar.xz
  export PATH="\$HOME/.local/zig-${host_arch}-linux-${zig_version}:\$PATH"

EOF
    else
        cat >&2 <<EOF
zig was not found. Install Zig ${zig_version} for this machine from
  https://ziglang.org/download/
and put the zig binary on PATH.

EOF
    fi
fi

if ! command -v cargo-zigbuild >/dev/null 2>&1; then
    missing=1
    cat >&2 <<EOF
cargo-zigbuild was not found. Install it with:
  cargo install cargo-zigbuild --version ${zigbuild_version} --locked

EOF
fi

have_target=0
if command -v rustup >/dev/null 2>&1; then
    if rustup target list --installed | grep -qx "$rust_target"; then
        have_target=1
    fi
elif command -v rustc >/dev/null 2>&1; then
    sysroot=$(rustc --print sysroot)
    if [[ -d "${sysroot}/lib/rustlib/${rust_target}" ]]; then
        have_target=1
    fi
fi
if [[ "$have_target" -ne 1 ]]; then
    missing=1
    cat >&2 <<EOF
The ${rust_target} Rust target is not installed. Install it with:
  rustup target add ${rust_target}

EOF
fi

if [[ "$missing" -ne 0 ]]; then
    echo "Install the missing tools above, then run this script again." >&2
    exit 1
fi

rustc_version=$(rustc --version | awk '{print $2}')
rustc_version=${rustc_version%%-*}
oldest=$(printf '%s\n%s\n' "1.85.0" "$rustc_version" | sort -V | head -1)
if [[ "$oldest" != "1.85.0" ]]; then
    cat >&2 <<EOF
rustc ${rustc_version} is too old. acalc needs Rust 1.85 or newer:
  rustup update stable
  rustup default stable

EOF
    exit 1
fi

echo "Using $(cargo --version)"
echo "Using $(rustc --version)"
echo "Using zig $(zig version)"
echo "Using $(cargo-zigbuild --version)"
echo "Building ${zig_target}"

cargo zigbuild --release --locked --target "$zig_target"

if [[ ! -x "$binary" ]]; then
    echo "error: expected executable at ${binary}" >&2
    exit 1
fi

if command -v objdump >/dev/null 2>&1; then
    # Desktop preferences are optional even on minimal X11 installations.
    needed=$(objdump -p "$binary" | awk '$1 == "NEEDED" { print $2 }')
    if grep -Eq '^lib(gio-|glib-|gobject-|gtk|Qt)' <<<"$needed"; then
        echo "error: unexpected desktop runtime dependency" >&2
        exit 1
    fi
    versions=$(objdump -T "$binary" | grep -o 'GLIBC_[0-9.]*' | sort -Vu || true)
    if [[ -z "$versions" ]]; then
        echo "error: no GLIBC_ symbols found in ${binary}" >&2
        exit 1
    fi
    echo "GLIBC symbol versions:"
    echo "$versions" | tail -10 | sed 's/^/  /'
    highest=$(echo "$versions" | tail -1)
    highest_num=${highest#GLIBC_}
    top=$(printf '%s\n%s\n' "$glibc_limit" "$highest_num" | sort -V | tail -1)
    if [[ "$top" != "$glibc_limit" ]]; then
        echo "error: ${highest} is newer than GLIBC_${glibc_limit}" >&2
        exit 1
    fi
    echo "Highest GLIBC symbol is ${highest} (<= GLIBC_${glibc_limit})."
else
    echo "objdump was not found, so the GLIBC symbol check was skipped."
    echo "Install it with: sudo apt-get install binutils"
fi

mkdir -p dist
tar -C "$(dirname "$binary")" -czf "$tarball" "$(basename "$binary")"

echo "Binary: ${binary}"
echo "Tarball: ${tarball}"
