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

[Build from source](docs/building.md) · [Test](docs/testing.md) · [Package](docs/packaging.md) · [Release](docs/releasing.md)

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

Linux gives the optional lookup up to 20 ms. Missing, late or unusable settings use the fallback. The portable executables carry [Ubuntu Regular, JetBrains Mono NL and symbol fallback fonts](docs/fonts.md). Open **Help → About Calculator → Font licenses** for their licenses offline. Both builds skip system font discovery. The bit display, indexes and statistics rows always use JetBrains Mono NL.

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
