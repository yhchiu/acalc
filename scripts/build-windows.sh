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

nightly=nightly-2026-12-18
rust_target=x86_64-win7-windows-gnu
linker=x86_64-w64-mingw32-gcc
export WINDRES="${WINDRES:-x86_64-w64-mingw32-windres}"
exe="${CARGO_TARGET_DIR:-target}/${rust_target}/release/acalc.exe"
out=dist/acalc-windows-x86_64.exe

# DLLs that ship with Windows 7 SP1. Anything else (for example an
# api-ms-win-* API set, bcryptprimitives.dll, shcore.dll or a MinGW runtime
# DLL) would stop the program from starting there.
allowed_dlls=(
    advapi32.dll bcrypt.dll comctl32.dll comdlg32.dll crypt32.dll dwmapi.dll
    gdi32.dll imm32.dll kernel32.dll msvcrt.dll ntdll.dll ole32.dll
    oleaut32.dll opengl32.dll secur32.dll setupapi.dll shell32.dll
    shlwapi.dll user32.dll userenv.dll uxtheme.dll version.dll winmm.dll
    ws2_32.dll
)

# Functions that those DLLs only gained after Windows 7.
denied_functions=(
    AddDllDirectory AdjustWindowRectExForDpi AreDpiAwarenessContextsEqual
    CopyFile2 CreateFile2 EnableNonClientDpiScaling GetCurrentThreadStackLimits
    GetDpiForSystem GetDpiForWindow GetOverlappedResultEx GetPointerInfo
    GetPointerType GetSystemMetricsForDpi GetSystemTimePreciseAsFileTime
    GetThreadDpiAwarenessContext GetWindowDpiAwarenessContext
    InitializeSynchronizationBarrier PrefetchVirtualMemory ProcessPrng
    RemoveDllDirectory SetDefaultDllDirectories SetProcessDpiAwarenessContext
    SetThreadDescription SetThreadDpiAwarenessContext SystemParametersInfoForDpi WaitOnAddress
    WakeByAddressAll WakeByAddressSingle
)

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

objdump=""
for candidate in x86_64-w64-mingw32-objdump llvm-objdump; do
    if command -v "$candidate" >/dev/null 2>&1; then
        objdump=$candidate
        break
    fi
done
if [[ -z "$objdump" ]]; then
    missing=1
    cat >&2 <<'EOF'
No objdump for Windows executables was found. Install one of:
  Debian/Ubuntu: sudo apt-get install binutils-mingw-w64-x86-64
  any system:    llvm-objdump from LLVM

EOF
fi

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

# GNU objdump can include an Ordinal column before the hint. Match only
# import rows, never the six-address descriptors between DLLs. Reject a
# DLL with no readable names so a format change cannot bypass the check.
if ! imports=$("$objdump" -p "$exe" | awk '
    /DLL Name:/ {
        if (dll != "" && !seen) exit 1
        dll = tolower($3)
        seen = 0
        next
    }
    dll == "" || $1 !~ /^[[:xdigit:]]+$/ { next }
    NF == 4 && $2 == "<none>" { print dll, $4; seen = 1; next }
    NF == 3 && $2 ~ /^[0-9]+$/ { print dll, $3; seen = 1; next }
    NF == 2 && $1 ~ /^[0-9]+$/ { print dll, $2; seen = 1 } # llvm-objdump
    END { if (!seen) exit 1 }
' | sort -u); then
    echo "error: could not read the import table of ${exe}" >&2
    exit 1
fi

bad=0
dlls=$(echo "$imports" | awk '{print $1}' | sort -u)
echo "Imported DLLs:"
for dll in $dlls; do
    count=$(echo "$imports" | awk -v d="$dll" '$1 == d' | wc -l)
    if printf '%s\n' "${allowed_dlls[@]}" | grep -qx "$dll"; then
        echo "  ${dll} (${count} functions)"
    else
        echo "  ${dll} (${count} functions)  <- not part of Windows 7" >&2
        bad=1
    fi
done
for fn in "${denied_functions[@]}"; do
    hit=$(echo "$imports" | awk -v f="$fn" '$2 == f {print $1}' | head -1)
    if [[ -n "$hit" ]]; then
        echo "error: ${hit}!${fn} is not available on Windows 7" >&2
        bad=1
    fi
done
if [[ "$bad" -ne 0 ]]; then
    echo "error: ${exe} would not start on Windows 7" >&2
    exit 1
fi
echo "All imports are available on Windows 7 SP1."

mkdir -p dist
cp "$exe" "$out"

echo "Executable: ${exe}"
echo "Copy: ${out}"
