# <img src="assets/acalc.png" width="40" height="40" alt=""> acalc

English · [繁體中文](README.zh-TW.md)

A native desktop calculator for Windows, Linux and macOS with the familiar modes and keyboard shortcuts of the Windows 7 calculator.

## Features

- Calculate with exact fractions and decimals. `0.1 + 0.2` gives `0.3`, and `1 ÷ 3 × 3` gives `1`.
- Switch between four modes, from everyday arithmetic to editing individual bits in a 64-bit integer.
- Keep previous results, convert units or compare dates alongside the keypad.
- Adjust the font, key labels and result size independently.

![Standard mode showing 0.1 + 0.2 = 0.3 with the View menu open](docs/images/view-menu.png)

## Language

acalc follows the system language and falls back to English. Choose **View → Language** to switch between English, 繁體中文, 简体中文, 日本語 and 한국어. To get back, open the first menu, look for **Language**, then choose **English** or the first option, **Follow system**. In compact windows use **Menu**.

The change takes effect immediately, keeps your calculation and saves your choice. All five languages and their UI fonts work offline. See [language preferences and input formats](docs/appearance.md).

## Install

**[Download the latest release from GitHub](https://github.com/yhchiu/acalc/releases/latest)** and choose a file under **Assets**. Replace `VERSION` below with the downloaded version.

| Platform | Install | Portable |
|---|---|---|
| Windows x64 | Run the file ending in `-setup.exe`. | Run the other `.exe` directly. |
| macOS (Apple silicon or Intel) | Open the `.dmg` and drag acalc to Applications. | Extract the `.app.zip` and open `acalc.app`. |
| Debian / Ubuntu | `sudo apt install ./acalc-VERSION-linux-amd64.deb` | Extract the x86-64 `.tar.gz` and run `./acalc`. |
| Fedora / RHEL | `sudo dnf install ./acalc-VERSION-linux-x86_64.rpm` | Use the same Linux archive. |

Windows builds are unsigned and may trigger SmartScreen. macOS builds are ad-hoc signed without notarization, so Gatekeeper may block them.

[Requirements, checksums and upgrades](docs/installation.md) · [Build from source](docs/building.md)

## Usage

Click the keys or type a calculation and press `Enter`. Choose a mode from **View** or use a shortcut. Try `2 + 3 * 4` in the first two modes to see how the order of operations changes.

| Shortcut | Mode | Try it |
|---|---|---|
| `Alt+1` | Standard | Evaluate left to right to get `20`. |
| `Alt+2` | Scientific | Multiply first to get `14`. |
| `Alt+3` | Programmer | Enter `42` in **Dec** and select **Hex** to see `2A`. |
| `Alt+4` | Statistics | Press **Add** for each value and **CE** between entries. Press **avg** for the mean. |

On Windows, macOS and Linux with X11, enable **View → Always on top** to keep the calculator visible while you work in another window.

Click anywhere in the display to copy the value. To copy results automatically when you press `=` or `Enter`, enable **Edit → Copy result on equals**.

Enable **Edit → Key sounds** to hear a click when using the keypad or typing a calculation.

Press `Ctrl+H` to open History and click a result to reuse it. Use `Ctrl+U` to convert units or `Ctrl+E` to compare dates. Close the panel with `Ctrl+F4`. On macOS, use Command for Ctrl and Option for Alt.

[Modes](docs/modes.md) · [Side panels and worksheets](docs/panels.md) · [Keyboard shortcuts](docs/shortcuts.md) · [Appearance](docs/appearance.md) · [Rendering](docs/rendering.md)

## License

Copyright (C) Yu-Hsiung Chiu

[GNU GPL v3.0 only](LICENSE)

---

[Testing](docs/testing.md) · [Packaging](docs/packaging.md) · [Publishing releases](docs/releasing.md) · [Bundled fonts](docs/fonts.md)
