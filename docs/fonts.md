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

## Rebuild regional UI subsets

The four acalc UI faces derive from the regional Regular OTF files of [Noto Sans CJK 2.004](https://github.com/notofonts/noto-cjk/releases/tag/Sans2.004). The [maintenance script](../scripts/subset-fonts.py) pins the source paths, SHA-256 checksums and FontTools version. The [copyright and SIL OFL 1.1 notice](../fonts/NotoSansCJK-LICENSE.txt) ships in Help → About Calculator → Font licenses. Subsets use new family and PostScript names and retain the font license. Normal builds only use committed files.

Install Python 3.13 and FontTools 4.59.1 in a virtual environment. From the repository root run the following commands with a cache directory outside the checkout. The first run fetches missing originals. Subsequent runs work offline with the cache and Cargo dependencies available.

```sh
python3 scripts/subset-fonts.py "$CACHE_DIR"
python3 scripts/subset-fonts.py "$CACHE_DIR" --check
sha256sum fonts/acalc-*.otf
cargo test --locked --offline --bin acalc fonts::
```

The script uses the Rust test inventory, NFC checks and a fixed timestamp from the originals. It drops layout features and hinting and excludes characters already covered by Ubuntu and JetBrains. It compares outlines for 骨 and 返 with each original. Together they distinguish all four regions. Both main families search only the active regional face before the symbol fonts. Each language name selects its own named family. Reuse avoids adding a second set of faces and duplicating glyphs. Four name-only samples including the two reference characters totaled 12,724 bytes. egui parses registered faces at startup, including the four regional faces, and populates the atlas on demand.
