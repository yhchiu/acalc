# 內建字型

[acalc](../README.zh-TW.md) · [English](fonts.md)

acalc 內嵌兩套未修改的主字型與四套地區子集，備援符號來自 `epaint_default_fonts` 0.29.1。各字型沿用原授權，可在 **說明 → 關於小算盤 → 字型授權** 離線閱讀。同一視窗也提供 [acalc 的 GPL v3 授權全文](../LICENSE)。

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

系統負責繪製原生標題列。若作業系統缺少對應字型，標題列可能缺字。程式內的子集涵蓋內建訊息與語言名稱，任意貼入的其他文字可能超出範圍。

## 重建地區字型子集

四份子集取自 [Noto Sans CJK 2.004](https://github.com/notofonts/noto-cjk/releases/tag/Sans2.004) 的 TC、SC、JP、KR Regular OTF。[維護腳本](../scripts/subset-fonts.py)固定來源、摘要與工具版本。修改後使用新的家族名與 PostScript 名稱，保留[著作權聲明和 SIL OFL 1.1](../fonts/NotoSansCJK-LICENSE.txt)。一般建置直接使用庫內檔案。

在 Python 3.13 虛擬環境中，從專案根目錄執行。首次執行會抓取缺少的原檔，備妥快取與 Cargo 相依套件後可離線重建。只要驗證時可省略寫入子集那一步。

```sh
export CACHE_DIR="${XDG_CACHE_HOME:-$HOME/.cache}/acalc-fonts"
python3 -m pip install fonttools==4.59.1
python3 scripts/subset-fonts.py "$CACHE_DIR"
python3 scripts/subset-fonts.py "$CACHE_DIR" --check
sha256sum fonts/acalc-*.otf
cargo test --locked --offline --bin acalc fonts::
```

腳本取用 Rust 測試匯出的字元清單，檢查 NFC，沿用原檔時間戳，移除排版功能與微調指令，排除 Ubuntu 和 JetBrains 已涵蓋的字元。以「骨」「返」兩字比對各區原始輪廓。兩種主字型都只在符號備援前加入當前地區字型。自稱透過專用家族重用各區子集。若為自稱和兩個比對字另製四份樣本，合計會多 12,724 bytes。egui 在啟動時解析已註冊的字型，依需求填入字形圖集。

| 來源 → 子集 | 位元組 | 原檔 SHA-256 | 子集 SHA-256 |
|---|---:|---|---|
| TC → [`acalc-zh-TW.otf`](../fonts/acalc-zh-TW.otf) | 55,660 | `dce08bd4fd91aa8aa76ed8fea4b694c2dfb8550f67871e326843212ddbeb88b4` | `57bd65d49d90d089c3a8b900a1db63b727c315c39e5aa6abc026fa4233a0238b` |
| SC → [`acalc-zh-CN.otf`](../fonts/acalc-zh-CN.otf) | 47,648 | `2c76254f6fc379fddfce0a7e84fb5385bb135d3e399294f6eeb6680d0365b74b` | `c2158d44df7f0ec73b6d5111d2adf4f5fdbd76816a9f9f0fe70e468ed6d632e2` |
| JP → [`acalc-ja.otf`](../fonts/acalc-ja.otf) | 42,640 | `68a3fc98800b2a27b371f2fb79991daf3633bd89309d4ffaa6946fd587f375b5` | `f17bd3d423bf506e02fd299f9ae8ca3f3be567a735470f304428c1803a3e3c80` |
| KR → [`acalc-ko.otf`](../fonts/acalc-ko.otf) | 25,024 | `6bcb2a0703aa137e874fc2dffa85f6c21ba9a67fa329e81b8c801663af7e992a` | `68fbcc5f8ba934d3f2e1db61f0075b819cbdd23d53a7a20d08a58f01d75acb8b` |

## 新增及維護語言

1. 在 [language.rs](../src/i18n/language.rs) 加入代碼、自稱與系統比對規則，並註冊完整的[型別化字典](../src/i18n/mod.rs)。翻譯整句，涵蓋單複數、負值與錯誤。欄位及單位仍以識別碼處理。
2. 增加欄位或句型分支時，同步擴充訊息清單。執行 `python3 scripts/subset-fonts.py --inventory target/inventory.tsv` 即可檢視語系、訊息鍵及文字，這一步不需 FontTools。每次請指定尚未存在的輸出檔。
3. 新增字型時，固定來源及摘要，核對授權，在 [fonts.rs](../src/fonts.rs) 註冊子集與自稱家族，更新[封裝檢查](../tests/packaging/fonts.py)與 GUI 標題。重建後用 `--check` 比對，執行[測試](testing.zh-TW.md)。若缺字，依錯誤列出的語系、訊息鍵、碼位和來源回查。字典、子集及新摘要一併提交。
