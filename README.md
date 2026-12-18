# acalc

Native desktop calculator for Linux, Windows, and macOS. The modes, menus, and keyboard follow classic Windows Calculator (Windows 7 / Server 2012 `calc.exe`).

Standard, Scientific, Statistics, unit conversion, date calculation, and the worksheets use exact decimal arithmetic, so `0.1 + 0.2` displays `0.3`. Programmer mode uses two's-complement integers at 64, 32, 16, and 8 bits.

acalc 是一個原生桌面計算機，模式、選單與按鍵對應 Windows 7 / Server 2012 小算盤。標準、科學、統計、單位換算、日期與工作表使用精確十進位，所以 `0.1 + 0.2` 會顯示 `0.3`。程式設計師模式則是 64/32/16/8 位元的二補數整數。`scripts/build-linux-glibc227.sh` 可做出只需 glibc 2.27 的 Linux x86_64 執行檔，`scripts/build-windows.sh` 可在 Linux 上做出 Windows 7 SP1 以上都能執行的 acalc.exe。

Windows 和 Linux 預設使用 CPU 繪圖，不需要 OpenGL 2.0。Linux 同時支援 X11 和原生 Wayland。若要使用 OpenGL，啟動前可設定環境變數 `ACALC_RENDERER=opengl`。

## Build

Install a stable Rust toolchain (1.85 or newer; current stable is the version CI uses).

Linux also needs the window-system libraries:

```sh
sudo apt-get install \
  libx11-dev libxcb1-dev libxkbcommon-dev libxkbcommon-x11-dev \
  libgl1-mesa-dev libegl1-mesa-dev libwayland-dev
```

Then, from this directory:

```sh
cargo test --locked
cargo build --release --locked
cargo run --release
```

Windows and macOS need only the Rust toolchain. `cargo build --release` produces `target/release/acalc` (on Windows, `target/release/acalc.exe`). That Linux binary is linked against the glibc on the build machine.

### Portable Linux binary (glibc 2.27+)

To build an x86_64 binary that runs on Debian 10+, Ubuntu 18.04/20.04+, and CentOS, Rocky, or AlmaLinux 8+, run:

```sh
./scripts/build-linux-glibc227.sh
```

The script checks for `cargo`, `zig`, `cargo-zigbuild`, and the `x86_64-unknown-linux-gnu` Rust target. If one is missing, it prints the install command and stops. It then runs:

```sh
cargo zigbuild --release --locked --target x86_64-unknown-linux-gnu.2.27
```

When `objdump` is installed, the script rejects the binary if any `GLIBC_` symbol is newer than 2.27. Outputs:

- `target/x86_64-unknown-linux-gnu/release/acalc`
- `dist/acalc-linux-x86_64-glibc227.tar.gz`

`dist/` is gitignored. Tested tool versions are Zig 0.17.1 and cargo-zigbuild 0.25.0. Linux CI uses this same build and checks the glibc symbol versions.

### Portable Windows executable (Windows 7 SP1+)

`cargo build --release` on Windows, or `--target x86_64-pc-windows-gnu` from Linux, uses stable Rust, whose standard library calls `ProcessPrng` and `WaitOnAddress`. That executable needs Windows 10 / Server 2016 or newer.

To build one `acalc.exe` that also runs on Windows 7 SP1, Server 2008 R2, Windows 8/8.1, and Server 2012/2012 R2, run on Linux:

```sh
./scripts/build-windows.sh
```

The script uses the tier-3 `x86_64-win7-windows-gnu` target, which rebuilds the standard library on a pinned nightly (`nightly-2026-12-18` with `rust-src`), and links with MinGW-w64. It checks for `rustup`, that nightly, `x86_64-w64-mingw32-gcc`, and `x86_64-w64-mingw32-objdump` (or `llvm-objdump`). If one is missing, it prints the install command and stops. It then runs:

```sh
cargo +nightly-2026-12-18 build -Z build-std=std,panic_abort \
  --release --locked --target x86_64-win7-windows-gnu
```

and reads the import table. The script rejects the executable if it imports a DLL that Windows 7 SP1 does not ship (such as an `api-ms-win-*` API set, `bcryptprimitives.dll`, or a MinGW runtime DLL) or a function added after Windows 7 (such as `ProcessPrng`, `WaitOnAddress`, or `GetDpiForWindow`). Outputs:

- `target/x86_64-win7-windows-gnu/release/acalc.exe`
- `dist/acalc-windows-x86_64.exe`

The executable is self-contained: it needs only DLLs that come with Windows. Linux CI runs this same script.

### System requirements

| | Minimum |
|---|---|
| Windows | Windows 7 SP1 or Server 2008 R2, 64-bit, with the executable from `build-windows.sh`. A stable-Rust build needs Windows 10 or Server 2016. |
| Linux | x86_64 with glibc 2.27 (`build-linux-glibc227.sh`), X11 or Wayland |
| CPU | x86-64 (any 64-bit Intel or AMD processor) |
| Graphics | Windows and Linux draw on the CPU by default. The optional OpenGL renderer and the default macOS build need OpenGL 2.0 or newer. |
| Memory and disk | About 15 MB of RAM with software rendering. OpenGL adds graphics driver overhead. The Windows executable is about 4.4 MB. |

The release profile uses fat LTO, a single codegen unit, and stripped symbols. Window-position persistence, accesskit, and the wgpu backend are disabled.

### Choosing a renderer

Windows and Linux start in software mode without creating an OpenGL context. The CPU painter writes to a native window buffer through GDI on Windows and through X11 or Wayland on Linux. Both Linux backends are included in the standard build.

For large windows or high display scaling, you can try the OpenGL renderer. The calculator performs the same arithmetic on the CPU in either mode.

On Linux, run the extracted executable with the variable set for one launch.

```sh
ACALC_RENDERER=opengl ./acalc
```

On Windows, run the portable executable from Command Prompt.

```bat
set "ACALC_RENDERER=opengl"
acalc-windows-x86_64.exe
set "ACALC_RENDERER="
```

Set `ACALC_RENDERER=software` to select CPU drawing explicitly. If OpenGL initialization fails on Windows or Linux, acalc restarts once in software mode. An empty or unrecognized value uses the platform default.

macOS defaults to OpenGL. Build with `cargo build --release --features software-render` to enable the software option and fallback on macOS.

Set `ACALC_TRACE_STARTUP=1` to print the selected renderer and startup timings to stderr.

- `ACALC_RENDERER` reports `software` or `opengl`.
- `ACALC_CONTEXT_MS` measures time until the UI context is ready.
- `ACALC_FIRST_FRAME_MS` measures time until the app starts building its first frame.

## GUI regression and smoke tests

GitHub Actions runs the portable builds on Windows, X11 (Xvfb), and native Wayland (headless Sway with Xwayland disabled). The startup test gives the child process 10 seconds to show its window without input. The smoke test checks the keypad, types `12+30=`, verifies that Ctrl+C copies `42`, and switches to Programmer with Alt+3. A second copy verifies that the display resets to `0` without entering the shortcut digit. The test checks the new window dimensions and the distribution of light and dark pixels across the keypad, allowing for font and DPI differences. All GUI tests request a normal close and require a successful exit within 5 seconds.

The appearance test launches with the built-in monospace font, large labels and 125% zoom. It resets zoom with Ctrl+0 and checks the saved settings and window size after a restart. Each GUI test uses a temporary configuration directory.

To repeat the Linux tests after building the tarball, run the following as a regular user. Each test desktop has its own clipboard.

```sh
sudo apt-get install xvfb xauth xdotool xclip libxkbcommon-x11-0 \
  sway grim wtype wl-clipboard libwayland-cursor0
tar -xzf dist/acalc-linux-x86_64-glibc227.tar.gz -C dist acalc
(
  set -e
  export ACALC_TEST_BINARY="$PWD/dist/acalc"
  cargo test --locked --test gui --no-run
  for desktop in x11 wayland; do
    ACALC_SCREENSHOTS="target/gui-screenshots/$desktop" \
      ./scripts/with-linux-display.sh "$desktop" \
      cargo test --locked --test gui -- --include-ignored --test-threads=1
  done
)
```

On Windows, copy the portable executable to `dist` and run PowerShell in an unlocked, disposable desktop session with a US keyboard layout. The smoke test sends keystrokes and replaces the clipboard.

```powershell
$env:ACALC_TEST_BINARY = (Resolve-Path dist/acalc-windows-x86_64.exe).Path
$env:ACALC_SCREENSHOTS = "target/gui-screenshots/windows"
cargo test --locked --test gui -- --include-ignored --test-threads=1
```

The commands save PNGs in `ACALC_SCREENSHOTS`. On failure, Actions retains available screenshots for seven days in `gui-failure-windows`, `gui-failure-x11`, or `gui-failure-wayland`. Plain `cargo test` also runs the startup test on Windows. The Linux desktop tests and the packaged release tests require explicit opt-in.

## Modes

View menu, or Alt+1 Standard, Alt+2 Scientific, Alt+3 Programmer, Alt+4 Statistics.

- **Standard** evaluates left to right. Pressing `=` again repeats the last operation.
- **Scientific** uses precedence (parentheses, then powers and roots, then multiply / divide / mod, then add / subtract). Degrees, radians, and grads. Inv and Hyp stay latched.
- **Programmer** shows hex, decimal, octal, or binary. Decimal is the signed value; the other bases show the bit pattern. And / Or / Xor / Not, shifts, and rotates stay inside the selected word size. Rsh fills with zero.
- **Statistics** stores a data set. Add inserts the current value, CAD clears it. The keys report count, mean, square of the mean, sum, sum of squares, population standard deviation, and sample standard deviation.

History (Ctrl+H) is kept for every mode except Programmer. Click an entry to recall it. Ctrl+Shift+D clears it. Digit grouping is in the View menu.

## Layout and theme

Every mode's keypad is a grid that fills the window, so there is no empty strip beside the keys, and enlarging the window enlarges the keys and their labels. Each mode opens at a size that gives 56 x 40 keys and cannot shrink below 36 x 26 keys.

Programmer mode follows the classic layout: base and word size in the left column, Mod, parentheses, rotate, logic, and shift keys with the A–F digits in the middle, the integer keypad on the right, and the 64 bits as two clickable rows of 32 above them.

Open **View → Appearance…** to change the built-in font and sizes. The sample updates while you edit. **Apply** saves your choices. **Cancel** or Esc discards changes. **Reset** immediately restores and saves the defaults.

| Setting | Choices | Applies to |
|---|---|---|
| Font | Default or Monospace | Keypad, expression and result. Both fonts are built in. |
| Keypad | 80–150% | Key labels and selectors. Long labels shrink to fit. |
| Result | 80–150% | Result and error text. The display grows for larger text. |
| Interface | 100%, 125%, 150%, 175%, 200% | Entire window, in addition to the system DPI scale. |

`Ctrl + +` and `Ctrl + -` step through the interface sizes. Ctrl+0 restores 100%. Use Command on macOS. On small screens a wide or tall mode can temporarily use less zoom to keep its controls visible.

acalc reads one small file on startup and writes it only when preferences change. No system font scan is needed. If the file is absent or invalid, acalc uses the built-in defaults. The file contains only appearance preferences.

| Platform | Settings file |
|---|---|
| Windows | `%APPDATA%\acalc\appearance.ini` |
| Linux | `$XDG_CONFIG_HOME/acalc/appearance.ini` or `$HOME/.config/acalc/appearance.ini` |
| macOS | `$HOME/Library/Application Support/acalc/appearance.ini` |

The base colors, font sizes and corner radii are defined in `src/theme.rs`. Keypad geometry is in `src/layout.rs`.

## Side panels

- Basic (Ctrl+F4) closes the side panel.
- Unit conversion (Ctrl+U): Angle, Area, Energy, Length, Power, Pressure, Temperature, Time, Velocity, Volume, Weight/Mass.
- Date calculation (Ctrl+E): difference between two dates, or add and subtract years, months, and days. Dates run from 1601 through 9999.
- Worksheets: Mortgage, Vehicle lease, Fuel economy (mpg), Fuel economy (L/100 km). Choose the field to solve for.

## Keyboard

Digits, `.`, `+`, `-`, `*`, `/`, Enter or `=`, Esc (clear), Del (clear entry), Backspace, F9 (negate), `@` (square root), `r` (reciprocal), `%`.

Memory: Ctrl+L clear, Ctrl+R recall, Ctrl+M store, Ctrl+P add, Ctrl+Q subtract.

Copy is Ctrl+C. Paste is Ctrl+V. Edit, Paste reads the system clipboard.

Scientific keys include `s` `o` `t` for sin/cos/tan, `i` for Inv, `h` for Hyp, `p` for pi, `n` for ln, `l` for log, `q` for square, `y` for x^y, and `!` for factorial. Programmer keys include F5–F8 for the base, F12 / F2 / F3 / F4 for the word size, and A–F for hex digits. Space toggles the selected bit.
