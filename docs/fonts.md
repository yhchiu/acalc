# Bundled fonts

[acalc](../README.md) · [繁體中文](fonts.zh-TW.md)

acalc embeds two unmodified base fonts and four regional UI subsets. The fallback symbols come from `epaint_default_fonts` 0.29.1. These fonts retain their own licenses. Read them offline under **Help → About Calculator → Font licenses**. The [GPL v3 license for acalc](../LICENSE) is in the same dialog.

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

The operating system draws the native title bar and may lack glyphs for a title. The UI subsets cover the shipped messages and language names. Arbitrary pasted text can contain unsupported characters.

## Rebuild regional UI subsets

The four acalc UI faces derive from the regional Regular OTF files of [Noto Sans CJK 2.004](https://github.com/notofonts/noto-cjk/releases/tag/Sans2.004). The [maintenance script](../scripts/subset-fonts.py) pins the source paths, SHA-256 checksums and FontTools version. The [copyright and SIL OFL 1.1 notice](../fonts/NotoSansCJK-LICENSE.txt) ships in Help → About Calculator → Font licenses. Subsets use new family and PostScript names and retain the font license. Normal builds only use committed files.

Install Python 3.13 and FontTools 4.59.1 in a virtual environment. From the repository root run the following commands with a cache directory outside the checkout. The first run fetches missing originals. Subsequent runs work offline with the cache and Cargo dependencies available.

```sh
export CACHE_DIR="${XDG_CACHE_HOME:-$HOME/.cache}/acalc-fonts"
python3 -m pip install fonttools==4.59.1
python3 scripts/subset-fonts.py "$CACHE_DIR"
python3 scripts/subset-fonts.py "$CACHE_DIR" --check
sha256sum fonts/acalc-*.otf
cargo test --locked --offline --bin acalc fonts::
```

The script uses the Rust test inventory, NFC checks and a fixed timestamp from the originals. It drops layout features and hinting and excludes characters already covered by Ubuntu and JetBrains. It compares outlines for 骨 and 返 with each original. Together they distinguish all four regions. Both main families search only the active regional face before the symbol fonts. Each language name selects its own named family. Reuse avoids adding a second set of faces and duplicating glyphs. Four name-only samples including the two reference characters totaled 12,724 bytes. egui parses registered faces at startup, including the four regional faces, and populates the atlas on demand.

| Source → subset | Bytes | Original SHA-256 | Subset SHA-256 |
|---|---:|---|---|
| TC → [`acalc-zh-TW.otf`](../fonts/acalc-zh-TW.otf) | 54,888 | `dce08bd4fd91aa8aa76ed8fea4b694c2dfb8550f67871e326843212ddbeb88b4` | `a4befbe320cd55babfeef3de807ea30a733dbb8a8499c072564e67186c2fcf04` |
| SC → [`acalc-zh-CN.otf`](../fonts/acalc-zh-CN.otf) | 47,200 | `2c76254f6fc379fddfce0a7e84fb5385bb135d3e399294f6eeb6680d0365b74b` | `af157bd98121108062621a834672ac0cbfea638d948011b2452129a43ec43000` |
| JP → [`acalc-ja.otf`](../fonts/acalc-ja.otf) | 42,152 | `68a3fc98800b2a27b371f2fb79991daf3633bd89309d4ffaa6946fd587f375b5` | `30dba2b2ad41018bf5dd0d3bf3f482de64ad547fbe7d9792e45a821917f23bd3` |
| KR → [`acalc-ko.otf`](../fonts/acalc-ko.otf) | 25,024 | `6bcb2a0703aa137e874fc2dffa85f6c21ba9a67fa329e81b8c801663af7e992a` | `68fbcc5f8ba934d3f2e1db61f0075b819cbdd23d53a7a20d08a58f01d75acb8b` |

## Maintain a language

1. Add the locale code, autonym and system matches in [language.rs](../src/i18n/language.rs). Register a complete typed [catalog](../src/i18n/mod.rs). Translate whole messages including singular, plural, negative and error forms. Keep field and unit IDs independent of text.
2. Extend the message inventory for new fields or branches. Run `python3 scripts/subset-fonts.py --inventory target/inventory.tsv` to inspect locale, key and text without installing FontTools. Choose a new output path each time.
3. For a new face, pin its download and checksum, review the license and register the subset and autonym family in [fonts.rs](../src/fonts.rs). Update [package checks](../tests/packaging/fonts.py) and GUI titles. Rebuild, compare with `--check`, then run [tests](testing.md). On missing glyphs, use the reported locale, message key, code point and face to find the missing input. Commit the catalog, subsets and updated checksums together.
