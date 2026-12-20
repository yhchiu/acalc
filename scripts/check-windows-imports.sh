#!/usr/bin/env bash
set -euo pipefail
exe=${1:?expected an executable or --check-tools}

objdump=""
for candidate in x86_64-w64-mingw32-objdump llvm-objdump; do
    if command -v "$candidate" >/dev/null 2>&1; then
        objdump=$candidate
        break
    fi
done
if [[ -z "$objdump" ]]; then
    cat >&2 <<'EOF'
No objdump for Windows executables was found. Install one of:
  Debian/Ubuntu: sudo apt-get install binutils-mingw-w64-x86-64
  any system:    llvm-objdump from LLVM

EOF
    exit 1
fi

if [[ "$exe" == --check-tools ]]; then
    exit 0
fi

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
