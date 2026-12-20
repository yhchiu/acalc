# 內建字型

[acalc](../README.zh-TW.md) · [English](fonts.md)

acalc 內嵌兩套未修改的靜態字型，備援符號來自 `epaint_default_fonts` 0.29.1。各字型沿用原授權，可在 **Help → About Calculator → Font licenses** 離線閱讀。同一視窗也提供 [acalc 的 GPL v3 授權全文](../LICENSE)。

| 檔案 | SHA-256 | 來源與授權 |
|---|---|---|
| Ubuntu-Regular.ttf | `3128df86a31805618436d0ae5651ba4285d0c9de0a39057d025f64ee33bceb64` | [Ubuntu 0.83](https://github.com/google/fonts/tree/main/ufl/ubuntu) · [UFL 1.0](../fonts/Ubuntu-LICENSE.txt) |
| JetBrainsMonoNL-Regular.ttf | `fb3b2575d7b0657359707993288f12a7360344d39387bb26050e276d61f6bd2a` | [JetBrains Mono NL 2.304](https://github.com/JetBrains/JetBrainsMono/tree/v2.304/fonts/ttf) · [OFL 1.1](../fonts/JetBrainsMono-LICENSE.txt) |
| NotoEmoji-Regular.ttf | `415dc6290378574135b64c808dc640c1df7531973290c4970c51fdeb849cb0c5` | [Noto Emoji 1.05](https://github.com/emilk/egui/tree/0.29.1/crates/epaint_default_fonts/fonts) · [OFL 1.1](../fonts/NotoEmoji-LICENSE.txt) |
| emoji-icon-font.ttf | `3a706840d2f888b83c184f7d41900dbaa0151a806c4d130cc88539d53fedef0a` | [emoji-icon-font 1.1](https://github.com/emilk/egui/tree/0.29.1/crates/epaint_default_fonts/fonts) · [MIT](../fonts/emoji-icon-LICENSE.txt) |

## 驗證字型

下載相依套件後，在專案根目錄執行下列指令，並將本機兩個檔案的雜湊值與上表比對。

```sh
sha256sum fonts/*.ttf
cargo test --locked --offline --bin acalc fonts:: -- --nocapture
```

測試會核對 ASCII 與介面符號的實際字形編號。Ubuntu 缺少的組合長音符號和箭頭由 JetBrains 補足。兩套字型的子選單箭頭都取自圖示字型，粗勾號等符號則由 Noto 提供。排版時只假設 JetBrains Mono NL 的數字、A–F、空格與數值標點等寬。
