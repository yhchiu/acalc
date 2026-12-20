# acalc

Native desktop calculator for Linux, Windows, and macOS. The modes, menus, and keyboard follow classic Windows Calculator (Windows 7 / Server 2012 `calc.exe`).

Standard, Scientific, Statistics, unit conversion, date calculation, and the worksheets use exact decimal arithmetic, so `0.1 + 0.2` displays `0.3`. Programmer mode uses two's-complement integers at 64, 32, 16, and 8 bits.

acalc 是一個原生桌面計算機，模式、選單與按鍵對應 Windows 7 / Server 2012 小算盤。標準、科學、統計、單位換算、日期與工作表使用精確十進位，所以 `0.1 + 0.2` 會顯示 `0.3`。程式設計師模式則是 64/32/16/8 位元的二補數整數。`scripts/build-linux-glibc227.sh` 可做出只需 glibc 2.27 的 Linux x86_64 執行檔，`scripts/build-windows.sh` 可在 Linux 上做出 Windows 7 SP1 以上都能執行的 acalc.exe。

Windows 和 Linux 預設使用 CPU 繪圖，不需要 OpenGL 2.0。Linux 同時支援 X11 和原生 Wayland。若要使用 OpenGL，啟動前可設定環境變數 `ACALC_RENDERER=opengl`。

## Install

Choose a 64-bit download from GitHub Releases. The version is shown in **Help → About Calculator**.

| Platform | Installer | Portable |
|---|---|---|
| Windows | Run the unsigned `-setup.exe` for the current user. Windows may show a SmartScreen warning. | Run the other `.exe` directly. |
| Debian / Ubuntu | `sudo apt install ./acalc-1.0.0-linux-amd64.deb` | Extract the Linux `.tar.gz` and run `./acalc`. |
| macOS | Open the DMG and drag acalc to Applications. | Extract the .app.zip and open acalc.app. |
| Fedora / RHEL | `sudo dnf install ./acalc-1.0.0-linux-x86_64.rpm` | Use the same Linux tarball. |

Substitute the downloaded version in these examples. Close acalc before upgrading. Windows Setup installs under `%LOCALAPPDATA%\Programs\acalc`, adds a Start menu entry and offers a desktop shortcut. Run Setup again to upgrade. Uninstall through Windows Settings or Control Panel. Linux packages install `/usr/bin/acalc`, a desktop entry and an icon. Use `sudo apt remove acalc` or `sudo dnf remove acalc` to uninstall. User appearance settings survive removal.

The macOS builds in GitHub Actions are ad-hoc signed and have no Apple notarization. Gatekeeper may block a downloaded app. To upgrade, close acalc and replace the app bundle. To uninstall, move the bundle to the Trash. Appearance settings remain in Application Support.

Compare the downloaded file with its entry in `SHA256SUMS.txt` using `Get-FileHash` in PowerShell, `sha256sum` on Linux or `shasum -a 256` on macOS.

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

On Windows, MSVC builds use the Windows SDK's `rc.exe` and MinGW builds use `windres` to embed the executable icon. On macOS, no additional icon tools are needed. `cargo build --release` produces `target/release/acalc` (on Windows, `target/release/acalc.exe`). That Linux binary is linked against the glibc on the build machine.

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

The script uses the tier-3 `x86_64-win7-windows-gnu` target, which rebuilds the standard library on a pinned nightly (`nightly-2026-12-18` with `rust-src`), and links with MinGW-w64. It checks for `rustup`, that nightly, `x86_64-w64-mingw32-gcc`, `x86_64-w64-mingw32-windres`, and `x86_64-w64-mingw32-objdump` (or `llvm-objdump`). If one is missing, it prints the install command and stops. It then runs:

```sh
cargo +nightly-2026-12-18 build -Z build-std=std,panic_abort \
  --release --locked --target x86_64-win7-windows-gnu
```

and reads the import table. The script rejects the executable if it imports a DLL that Windows 7 SP1 does not ship (such as an `api-ms-win-*` API set, `bcryptprimitives.dll`, or a MinGW runtime DLL) or a function added after Windows 7 (such as `ProcessPrng`, `WaitOnAddress`, or `GetDpiForWindow`). Outputs:

- `target/x86_64-win7-windows-gnu/release/acalc.exe`
- `dist/acalc-windows-x86_64.exe`

The executable is self-contained: it needs only DLLs that come with Windows. Linux CI runs this same script.

### macOS Universal 2

On macOS with Xcode command line tools, Rust via rustup and Python 3.11 or later, run the following commands from the project root.

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
./scripts/package-macos.sh
./tests/packaging/macos.sh
```

The script targets macOS 11.0, merges both executables and creates a single app bundle with a Cargo-derived version and the embedded calculator icon. It writes the drag-and-drop DMG and portable app ZIP to `dist/macos/`. The test needs a graphical login session. It mounts the DMG read-only, compares the copied app with the extracted ZIP, checks both architectures and signatures, and starts and closes each copy on the host architecture using temporary preferences.

By default the script signs locally without credentials. For a Developer ID build, set `MACOS_SIGN_IDENTITY` to a Developer ID Application identity in the keychain. Set `MACOS_NOTARY_PROFILE` only to request submission to Apple with an existing notarytool keychain profile. This submits the app archive and disk image, staples tickets to the app and DMG, checks Gatekeeper and packages the stapled app in the final ZIP. Keep signing credentials out of pull request builds.

### Build installers and publish a release

On Linux x86_64, run the Windows and Linux portable build scripts above. For a full local release, copy the two macOS packages from the same commit into `dist/macos/` before staging. Install Python 3.11+ and the packaging tools, then use the following commands from the repository root.

```sh
sudo apt-get install nsis dpkg rpm desktop-file-utils
./scripts/package-windows.sh
./scripts/package-linux.sh
./tests/packaging/release.sh
./scripts/stage-release.sh "v$(python3 scripts/version.py)"
```

Staging creates a fresh `dist/release/` containing seven versioned downloads and their checksums. Staging fails if any required package is missing or empty. The release script test uses isolated sample files. Pass a new output directory as the second argument to stage again. Only stable three-part versions are supported.

Pushes and pull requests build the portable and installable files as Actions artifacts. The macOS runner uploads its tested DMG and ZIP as `release-macos`. A separate job combines them with the Windows and Linux artifacts for a single checksum manifest. The Linux builder checks both Windows executables for incompatible Windows 7 imports. Windows CI checks version resources, silent install, reinstall, startup and removal on a current Windows runner. Linux CI installs into temporary roots, compares the installed files, starts each calculator under Xvfb and removes it. These isolated tests use the host libraries and skip package dependency resolution.

To publish, update `package.version` in `Cargo.toml`, refresh `Cargo.lock` with `cargo check` and commit both if changed. From the intended release commit, push the matching tag.

```sh
tag="v$(python3 scripts/version.py)"
git tag "$tag"
git push origin "$tag"
```

A pushed `v` tag must exactly match the Cargo version (for example, `v1.0.0`). Only after the build, test and GUI jobs pass does the release job verify the downloaded checksums and create a GitHub Release with generated notes. It uses the built-in GitHub token with write access limited to that job. An existing release is never overwritten.

### System requirements

| | Minimum |
|---|---|
| Windows | Windows 7 SP1 or Server 2008 R2, 64-bit, with the executable from `build-windows.sh`. A stable-Rust build needs Windows 10 or Server 2016. |
| Linux | x86_64 with glibc 2.27 (`build-linux-glibc227.sh`), X11 or Wayland |
| macOS | Universal 2 downloads target macOS 11.0 on Apple Silicon or Intel x86_64. |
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

- `ACALC_TEXT_GENERAL` and `ACALC_TEXT_MENU` report logical text sizes before Interface zoom.
- `ACALC_RENDERER` reports `software` or `opengl`.
- `ACALC_CONTEXT_MS` measures time until the UI context is ready.
- `ACALC_FIRST_FRAME_MS` measures time until the app starts building its first frame.

## GUI regression and smoke tests

GitHub Actions runs the portable builds on Windows, X11 (Xvfb), and native Wayland (headless Sway with Xwayland disabled). The startup test gives the child process 10 seconds to show its window without input. The smoke test checks the keypad, types `12+30=`, verifies that Ctrl+C copies `42`, and switches to Programmer with Alt+3. A second copy verifies that the display resets to `0` without entering the shortcut digit. The test checks the new window dimensions, two rows of bits, the bottom-right equals key and the distribution of light and dark areas. It converts −1 to Qword binary, moves to the beginning with Home and checks that the clipboard still holds all 64 ones. These checks tolerate differences in fonts and DPI. All GUI tests request a normal close and require a successful exit within 5 seconds.

The appearance test launches with the built-in monospace font, large labels and 125% zoom. It resets zoom with Ctrl+0 and checks the saved settings and window size after a restart. Each GUI test uses a temporary configuration directory. CI also runs X11 at 512 × 384 and checks that fitting the screen preserves the saved zoom. The XSettings test owns a temporary selection on an isolated Xvfb server. Both Linux backends check that changes to an isolated KDE settings file take effect after a restart.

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
  ACALC_TEST_SMALL_SCREEN=1 ACALC_SCREENSHOTS=target/gui-screenshots/small \
    ./scripts/with-linux-display.sh x11 \
    cargo test --locked --test gui -- --include-ignored --test-threads=1
  ./scripts/with-linux-display.sh x11 \
    cargo test --locked --bin acalc -- --ignored isolated_manager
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

### Appearance and desktop text size

Open **View → Appearance…** to change the built-in font and sizes. The sample updates while you edit. **Apply** saves your choices. **Cancel** or Esc discards changes. **Reset** immediately restores and saves the defaults.

| Setting | Choices | Applies to |
|---|---|---|
| Font | Default or Monospace | Keypad, expression and result. Both fonts are built in. |
| Keypad | 80–150% | Key labels and selectors. Long labels shrink to fit. |
| Result | 80–150% | Result and error text. The display grows for larger text. |
| Interface | 100%, 125%, 150%, 175%, 200% | Entire window, in addition to the system DPI scale. |

`Ctrl + +` and `Ctrl + -` step through the interface sizes. Ctrl+0 restores 100%. Use Command on macOS. On small screens a wide or tall mode can temporarily use less zoom to keep its controls visible.

At startup acalc reads the desktop text size once. Restart after changing desktop preferences. General text falls back to **14 logical units**. Menus and shortcut hints use a separate menu size when available and otherwise follow general text. A desktop value of 12 stays at 12. A 10 pt setting corresponds to 13⅓ logical units. Display DPI and Interface scale the whole window once.

| Desktop | Size source |
|---|---|
| Windows | Message and menu character heights from nonclient metrics. The 96 DPI query is optional. Older systems use the source screen DPI. No extra accessibility scale is assumed. |
| GNOME | GSettings interface font size and text scaling, when GIO and the settings source are available. |
| KDE Plasma | General and menu sizes from the General section of kdeglobals in the user configuration directory. |
| Other desktops | X11 can supply a missing general size through Gtk/FontName in XSettings. Native Wayland skips X11. macOS uses the shared defaults. |

Linux gives the optional lookup up to 20 ms. Missing, late or unusable settings use the fallback. The portable executables carry [Ubuntu Regular, JetBrains Mono NL and symbol fallback fonts](fonts/README.md). Open **Help → About Calculator → Font licenses** for their licenses offline. Both builds skip system font discovery. The bit display, indexes and statistics rows always use JetBrains Mono NL.

At the fallback size, digits and results start at 18 and 42 with Default, or 17 and 40 with Monospace. Long results step down in size. Arrows mark content beyond the visible area. Drag the number, scroll over it or use Left, Right, Home and End to inspect the entire result. Ctrl+C copies the full displayed value.

The existing appearance file stores only `font`, `keys`, `result` and `zoom`. Detected sizes and temporary zoom stay in memory. Reset restores the application defaults and keeps the current desktop sizes.

| Platform | Settings file |
|---|---|
| Windows | `%APPDATA%\acalc\appearance.ini` |
| Linux | `$XDG_CONFIG_HOME/acalc/appearance.ini` or `$HOME/.config/acalc/appearance.ini` |
| macOS | `$HOME/Library/Application Support/acalc/appearance.ini` |

See `src/typography.rs` for role sizes, `src/theme.rs` for colors and corner radii, and `src/layout.rs` for geometry. The [release validation report](docs/reports/20261219_typography-validation.md) covers executable sizes, startup timings and test limits.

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
