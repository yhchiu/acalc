# Test acalc

[acalc](../README.md) · [繁體中文](testing.zh-TW.md)

Run `cargo test --locked` from the repository root after installing the [build dependencies](building.md). This runs the calculator, layout and rendering tests. On Windows it also launches the calculator.

The desktop tests below send keystrokes and replace the clipboard. They check that a window appears within ten seconds, `12+30=` copies as `42`, and switching to Programmer resets the display to `0`. They also check the keypad, bit rows, copying a 64-bit result, saved appearance settings and a clean exit within five seconds.

## Linux

[Build the portable tarball](building.md) first. Run the tests as a regular user. The wrapper starts an isolated Xvfb or headless Sway session with its own clipboard. Sway runs with Xwayland disabled.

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

Both backends check KDE settings after a restart. X11 also tests zoom on a 512 × 384 desktop and reads settings from a temporary XSettings manager.

After [packaging](packaging.md), run `./tests/packaging/linux.sh` with dpkg and RPM installed. It installs into temporary roots, compares files, starts each copy under Xvfb and removes it. The test uses host libraries and skips dependency resolution.

## Windows

Use a disposable desktop session with an unlocked screen and US keyboard layout. Copy the [portable executable](building.md) to `dist/`, then run PowerShell.

```powershell
$env:ACALC_TEST_BINARY = (Resolve-Path dist/acalc-windows-x86_64.exe).Path
$env:ACALC_SCREENSHOTS = "target/gui-screenshots/windows"
cargo test --locked --test gui -- --include-ignored --test-threads=1
```

To test Setup, also put the [installer](packaging.md) in `dist/` and run `./tests/packaging/windows.ps1` on a clean test account. It checks version information, silent installation, reinstallation, startup and removal.

## macOS

[Build both packages](packaging.md), then run `./tests/packaging/macos.sh` in a graphical login session. It mounts the DMG read-only, compares its app with the ZIP copy, checks architectures and signatures, and launches and closes both copies on the host CPU with temporary preferences.

## Failure screenshots

Look in `ACALC_SCREENSHOTS` for PNG files. On failure, GitHub Actions keeps available images for seven days in `windows-startup-failure`, `gui-failure-windows`, `gui-failure-x11` or `gui-failure-wayland`.
