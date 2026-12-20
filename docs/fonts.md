# Bundled fonts

[acalc](../README.md) · [繁體中文](fonts.zh-TW.md)

acalc embeds two unmodified static fonts. The fallback symbols come from `epaint_default_fonts` 0.29.1. These fonts retain their own licenses. Read them offline under **Help → About Calculator → Font licenses**. The [GPL v3 license for acalc](../LICENSE) is in the same dialog.

| File | SHA-256 | Source and licence |
|---|---|---|
| Ubuntu-Regular.ttf | `3128df86a31805618436d0ae5651ba4285d0c9de0a39057d025f64ee33bceb64` | [Ubuntu 0.83](https://github.com/google/fonts/tree/main/ufl/ubuntu) · [UFL 1.0](../fonts/Ubuntu-LICENSE.txt) |
| JetBrainsMonoNL-Regular.ttf | `fb3b2575d7b0657359707993288f12a7360344d39387bb26050e276d61f6bd2a` | [JetBrains Mono NL 2.304](https://github.com/JetBrains/JetBrainsMono/tree/v2.304/fonts/ttf) · [OFL 1.1](../fonts/JetBrainsMono-LICENSE.txt) |
| NotoEmoji-Regular.ttf | `415dc6290378574135b64c808dc640c1df7531973290c4970c51fdeb849cb0c5` | [Noto Emoji 1.05](https://github.com/emilk/egui/tree/0.29.1/crates/epaint_default_fonts/fonts) · [OFL 1.1](../fonts/NotoEmoji-LICENSE.txt) |
| emoji-icon-font.ttf | `3a706840d2f888b83c184f7d41900dbaa0151a806c4d130cc88539d53fedef0a` | [emoji-icon-font 1.1](https://github.com/emilk/egui/tree/0.29.1/crates/epaint_default_fonts/fonts) · [MIT](../fonts/emoji-icon-LICENSE.txt) |

## Verify the fonts

After fetching dependencies, run these commands from the repository root. Compare the two local files with the hashes above.

```sh
sha256sum fonts/*.ttf
cargo test --locked --offline --bin acalc fonts:: -- --nocapture
```

The tests check actual glyph IDs for ASCII and UI symbols. Ubuntu falls back to JetBrains for combining macrons and arrows. Both families use the icon font for the submenu arrow. Noto supplies symbols such as the heavy check mark. Only JetBrains Mono NL digits, A–F, spaces and numeric punctuation are assumed to have equal width.
