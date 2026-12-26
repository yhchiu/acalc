# Appearance and text size

[acalc](../README.md) · [繁體中文](appearance.zh-TW.md)

## Language

Open **View → Language**. On a narrow window open the first, combined **Menu**. The item always contains **Language**. Each choice uses its own name. Select **Follow system** at the top to read system preferences again. The dot marks the active choice, including automatic mode.

| Choice | Stored value | System matches |
|---|---|---|
| English | `en` | English, including `en-GB` |
| 繁體中文 | `zh-TW` | `zh-Hant`, Taiwan, Hong Kong or Macao |
| 简体中文 | `zh-CN` | `zh-Hans`, mainland China or Singapore |
| 日本語 | `ja` | Japanese, including `ja-JP` |
| 한국어 | `ko` | Korean, including `ko-KR` |

At startup in automatic mode, Windows and macOS use the first supported language in the user's preference list. Linux uses the first nonempty value of `LC_ALL`, `LC_MESSAGES` and `LANG`. A value such as `C` or `POSIX` overrides later variables. A Chinese script tag wins over a conflicting region. Bare `zh` is skipped. English is the fallback.

Switching languages preserves the pending expression, history, memory, bits, statistics and form entries. Decimal points, digit grouping, date field order and clipboard formats stay the same. For example, pasting `1,5` gives `15`. Use ASCII digits and a period. Copied calculator errors keep their English text.

## Appearance

Open **View → Appearance…**. The preview updates as you edit. **Apply** saves changes. **Cancel** or `Esc` discards them. **Reset** immediately saves the defaults.

![Appearance preview with font choices and separate Keypad, Result and Interface sliders](images/appearance.png)

| Setting | Choices | Effect |
|---|---|---|
| Font | Default, Monospace | Keypad, expression and result |
| Keypad | 80–150% | Labels and selectors. Long labels shrink to fit. |
| Result | 80–150% | Numbers and errors. Larger text expands the display. |
| Interface | 100%, 125%, 150%, 175%, 200% | Whole window, in addition to system scaling |

Press `Ctrl + +` or `Ctrl + -` to change zoom and `Ctrl+0` to restore 100%. Use Command on macOS. On small screens acalc may temporarily reduce zoom to keep all keys visible. This preserves your saved zoom.

## Always on top

Choose **View → Always on top** to keep acalc above ordinary windows while you type in another app. This option is off by default. The operating system manages the window order, so acalc needs no timer or extra redraws to stay on top.

The option is available on Windows, macOS and X11 window managers that support it. On native Wayland, acalc hides the option and keeps your saved choice for X11. Your desktop may offer its own window rule.

## Copying values

Click anywhere in the display, including the empty space beside the number, to copy the entire value. A brief “✔ Copied” confirms the action. You can turn off **Edit → Copy value on click** and still use `Ctrl+C`.

Enable **Edit → Copy result on equals** to copy the result automatically when you press `=` or `Enter`. This option is off by default. Entering digits and calculation errors leave the clipboard unchanged.

When arrows appear beside a long result, drag or scroll over the number, or press Left, Right, Home or End. These actions leave the clipboard unchanged.

## Key sounds

Turn on **Edit → Key sounds** to hear a short click for keypad buttons and calculator keystrokes. This is off by default. On Linux, playback uses the default ALSA device. The calculator also works without audio.

## Desktop preferences

Restart acalc after changing the desktop text size. Windows supplies message and menu sizes. GNOME supplies the interface font size and text scaling through GSettings. KDE Plasma uses general and menu sizes from `kdeglobals`. On X11, XSettings can supply a missing general size. Native Wayland skips this lookup.

macOS and desktops without a usable size default to 14 logical units. Linux allows up to 20 ms for detection. Menus follow the general size when no separate value is available. All [fonts](fonts.md) are built in. Bit rows and statistics data always use JetBrains Mono NL.

## Settings file

Language, window level, key sounds and copy settings are saved immediately. If saving fails, the selections still work for this session. **Reset** and `Ctrl+0` preserve these settings. Starting the app leaves older files unchanged. Missing or unknown settings use the defaults below.

```ini
font=default
keys=100
result=100
zoom=100
language=auto
copy_on_click=true
copy_on_equals=false
always_on_top=false
key_sounds=false
```

| System | Location |
|---|---|
| Windows | `%APPDATA%\acalc\appearance.ini` |
| Linux | `$XDG_CONFIG_HOME/acalc/appearance.ini` or `$HOME/.config/acalc/appearance.ini` |
| macOS | `$HOME/Library/Application Support/acalc/appearance.ini` |
