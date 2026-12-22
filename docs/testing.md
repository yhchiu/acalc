# Test acalc

[acalc](../README.md) · [繁體中文](testing.zh-TW.md)

Run `cargo test --locked` from the repository root after installing the [build dependencies](building.md). This runs the calculator, layout and rendering tests. On Windows it also launches the calculator.

The desktop tests below send keystrokes and replace the clipboard. They check that a window appears within ten seconds, `12+30=` copies as `42`, and switching to Programmer resets the display to `0`. They also check the keypad, bit rows, copying a 64-bit result, saved appearance settings and a clean exit within five seconds.

The [catalog and font checks](fonts.md) cover the five languages, both font families, all modes, panels and 20 directed language changes. The desktop suite finds windows by PID, checks the native titles separately and waits for a painted keypad within ten seconds. It selects Japanese and resets zoom between `12+` and `30=`, checks that **Always on top** stays saved and that equals automatically copies `42`, then restarts with the saved language. It also tests an unchanged four-line file, a missing file and five manual preferences.

To check window order on Windows, macOS or X11 with a window manager, overlap acalc with an ordinary window. Enable **View → Always on top**, then type in the other window. Verify that acalc remains visible, including after restarting it. Disable the option and activate the other window again to check that it can cover acalc. Native Wayland should hide the option and preserve the saved preference.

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

For OpenGL, install Mesa and look for `ACALC_RENDERER=opengl` in the trace. Use the CPU default for measurements. Use Xvfb at 1280 × 900 with scale 1 and desktop sizes 14. To test without system fonts, point `FONTCONFIG_FILE` at a temporary file containing `<fontconfig></fontconfig>` and confirm `fc-list` returns no faces.

```sh
export ACALC_TEST_BINARY="$PWD/dist/acalc"
ACALC_TEST_RENDERER=opengl ACALC_TRACE_STARTUP=1 \
  ./scripts/with-linux-display.sh x11 cargo test --locked --test gui \
  release_switch_during_calculation -- --ignored --nocapture
ACALC_MEASURE=final ACALC_TRACE_STARTUP=1 \
  ./scripts/with-linux-display.sh x11 cargo test --locked --test gui \
  metrics:: -- --ignored --test-threads=1 --nocapture
```

Compare the same test harness with `ACALC_TEST_BINARY` pointing at the old executable and `ACALC_MEASURE=baseline`. The older version only exercises startup and zoom. See the [measurement report](reports/20261221_localization-validation.md) for sample conditions and results.

## Windows

Use a disposable desktop session with an unlocked screen and US keyboard layout. Copy the [portable executable](building.md) to `dist/`, then run PowerShell.

```powershell
$env:ACALC_TEST_BINARY = (Resolve-Path dist/acalc-windows-x86_64.exe).Path
$env:ACALC_SCREENSHOTS = "target/gui-screenshots/windows"
cargo test --locked --test gui -- --include-ignored --test-threads=1
```

For a known display language, set `$env:ACALC_TEST_SYSTEM_LANGUAGE` to the expected code before running the tests, for example `'ja'` on a Japanese desktop. This checks automatic detection without overriding the app's preference. Without it, automatic mode accepts any supported title. Manual preferences always check the exact title.

To test Setup, also put the [installer](packaging.md) in `dist/` and run `./tests/packaging/windows.ps1` on a clean test account. It checks version information, silent installation, reinstallation, startup and removal.

## macOS

[Build both packages](packaging.md), then run `./tests/packaging/macos.sh` in a graphical login session. It mounts the DMG read-only, compares its app with the ZIP copy, checks architectures and signatures, and launches and closes both copies on the host CPU with temporary preferences.

The script checks each architecture for the bundled fonts and licenses. It checks the first frame with automatic preferences and each saved language. In a disposable account, open both apps from Finder and directly run the executable in `Contents/MacOS`. Check the title against the ordered language list. Switch languages during a sum, quit and reopen, then reselect **Follow system**. Verify title-bar glyphs separately from the embedded UI.

## Failure screenshots

Look in `ACALC_SCREENSHOTS` for PNG files. Failure names include the test, language and step. Windows omits unrecognized images to avoid capturing the desktop. On failure, GitHub Actions keeps available images for seven days in `windows-startup-failure`, `gui-failure-windows`, `gui-failure-x11` or `gui-failure-wayland`.
