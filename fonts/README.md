# Built-in font sources

The two primary files are unmodified static fonts. The symbol files come from the locked epaint_default_fonts 0.29.1 package. Each licence includes its copyright notice.

| File | SHA-256 | Source and licence |
|---|---|---|
| Ubuntu-Regular.ttf | `3128df86a31805618436d0ae5651ba4285d0c9de0a39057d025f64ee33bceb64` | [Ubuntu 0.83](https://github.com/google/fonts/tree/main/ufl/ubuntu) · [UFL 1.0](Ubuntu-LICENSE.txt) |
| JetBrainsMonoNL-Regular.ttf | `fb3b2575d7b0657359707993288f12a7360344d39387bb26050e276d61f6bd2a` | [JetBrains Mono NL 2.304](https://github.com/JetBrains/JetBrainsMono/tree/v2.304/fonts/ttf) · [OFL 1.1](JetBrainsMono-LICENSE.txt) |
| NotoEmoji-Regular.ttf | `415dc6290378574135b64c808dc640c1df7531973290c4970c51fdeb849cb0c5` | [Noto Emoji 1.05](https://github.com/emilk/egui/tree/0.29.1/crates/epaint_default_fonts/fonts) · [OFL 1.1](NotoEmoji-LICENSE.txt) |
| emoji-icon-font.ttf | `3a706840d2f888b83c184f7d41900dbaa0151a806c4d130cc88539d53fedef0a` | [emoji-icon-font 1.1](https://github.com/emilk/egui/tree/0.29.1/crates/epaint_default_fonts/fonts) · [MIT](emoji-icon-LICENSE.txt) |

Run `sha256sum fonts/*.ttf` and `cargo test --locked --offline --bin acalc fonts:: -- --nocapture` after fetching dependencies. The coverage test checks ASCII and the additional symbols used by the interface against real glyph IDs. Ubuntu uses JetBrains for combining macron and arrow glyphs. Both families use the icon fallback for the submenu arrow. Noto covers additional symbols such as the heavy check mark. Only the NL digits, A–F, spaces and numeric punctuation are assumed to have a common advance. A combining mark adds no fixed cell and fallback icons do not have the numeric cell width.
