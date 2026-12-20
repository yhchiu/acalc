# Appearance and text size

[acalc](../README.md) · [繁體中文](appearance.zh-TW.md)

Open **View → Appearance…**. The preview updates as you edit. **Apply** saves changes. **Cancel** or `Esc` discards them. **Reset** immediately saves the defaults.

![Appearance preview with font choices and separate Keypad, Result and Interface sliders](images/appearance.png)

| Setting | Choices | Effect |
|---|---|---|
| Font | Default, Monospace | Keypad, expression and result |
| Keypad | 80–150% | Labels and selectors. Long labels shrink to fit. |
| Result | 80–150% | Numbers and errors. Larger text expands the display. |
| Interface | 100%, 125%, 150%, 175%, 200% | Whole window, in addition to system scaling |

Press `Ctrl + +` or `Ctrl + -` to change zoom and `Ctrl+0` to restore 100%. Use Command on macOS. On small screens acalc may temporarily reduce zoom to keep all keys visible. This preserves your saved zoom.

When arrows appear beside a long result, drag or scroll over the number, or press Left, Right, Home or End. `Ctrl+C` copies the entire value.

## Desktop preferences

Restart acalc after changing the desktop text size. Windows supplies message and menu sizes. GNOME supplies the interface font size and text scaling through GSettings. KDE Plasma uses general and menu sizes from `kdeglobals`. On X11, XSettings can supply a missing general size. Native Wayland skips this lookup.

macOS and desktops without a usable size default to 14 logical units. Linux allows up to 20 ms for detection. Menus follow the general size when no separate value is available. All [fonts](fonts.md) are built in. Bit rows and statistics data always use JetBrains Mono NL.

## Settings file

Only `font`, `keys`, `result` and `zoom` are saved.

| System | Location |
|---|---|
| Windows | `%APPDATA%\acalc\appearance.ini` |
| Linux | `$XDG_CONFIG_HOME/acalc/appearance.ini` or `$HOME/.config/acalc/appearance.ini` |
| macOS | `$HOME/Library/Application Support/acalc/appearance.ini` |
