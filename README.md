# acalc

Native desktop calculator for Linux, Windows, and macOS. The modes, menus, and keyboard follow classic Windows Calculator (Windows 7 / Server 2012 `calc.exe`).

Standard, Scientific, Statistics, unit conversion, date calculation, and the worksheets use exact decimal arithmetic, so `0.1 + 0.2` displays `0.3`. Programmer mode uses two's-complement integers at 64, 32, 16, and 8 bits.

acalc 是一個原生桌面計算機，模式、選單與按鍵對應 Windows 7 / Server 2012 小算盤。標準、科學、統計、單位換算、日期與工作表使用精確十進位，所以 `0.1 + 0.2` 會顯示 `0.3`。程式設計師模式則是 64/32/16/8 位元的二補數整數。`scripts/build-linux-glibc227.sh` 可做出只需 glibc 2.27 的 Linux x86_64 執行檔。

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

The release profile uses fat LTO, a single codegen unit, and stripped symbols. The window uses the glow renderer. Window-position persistence, accesskit, and the wgpu backend are not compiled in, so cold start stays short.

Set `ACALC_TRACE_STARTUP=1` to print two lines on stderr:

- `ACALC_CONTEXT_MS` — time until the GL context exists
- `ACALC_FIRST_FRAME_MS` — time until the first frame is drawn

### Software rendering fallback

The window needs OpenGL 2.0. Windows virtual machines, Remote Desktop sessions, and servers without a display driver often have only Microsoft's built-in OpenGL 1.1 ("GDI Generic"). On Windows, acalc still tries OpenGL first. If that fails, it starts itself again with `ACALC_RENDERER=software` and draws on the CPU (`src/raster.rs`) into a GDI window buffer (`src/software.rs`). Machines with a working driver never load the fallback, so their startup and frame times are unchanged.

- Set `ACALC_RENDERER=software` to skip the OpenGL attempt, for example on a machine where the driver is known to be missing.
- The fallback output matches the OpenGL output to within a few levels per color channel.
- On Linux and macOS the fallback is off by default. `cargo build --features software-render` turns it on (X11 only on Linux), which is how it is tested without Windows.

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

The theme is a flat light palette with one blue accent. Colors, font sizes, and corner radii are constants in `src/theme.rs`; the keypad geometry is in `src/layout.rs`. Corner radii stay at 5 px or less, because epaint tessellates larger corners with almost twice the points.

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
