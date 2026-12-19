# acalc 字型選擇與多國語系評估

2026 年 12 月 19 日 · 評估基準為 acalc 1.0.0（`2677f36`）、egui 0.29.1，以及當時的 Windows、Linux x86_64 Release 產物。

**建議維持現有介面和兩種字型選項。** Ubuntu Regular 的數字寬度與現有 Ubuntu Light 相同，每個數字都是 0.564 em。單純為了讓十進位數字對齊，無須額外搭配等寬字型。Monospace 的價值在於同時對齊數字、字母與空格。

| 使用位置 | 建議字型 |
|---|---|
| 選單、設定、一般文字、預設按鍵與結果 | Ubuntu Regular |
| Monospace 按鍵、算式與結果、程式設計師模式位元數字、統計資料列 | JetBrains Mono NL Regular |
| 兩種模式缺少的翻譯字元 | 依目前語系載入 Noto Sans 系列的字型子集 |

本報告區分現況、實測及設計建議。現有執行檔仍使用 Ubuntu Light 和 Hack Regular。以下字寬來自字型檔與排版測試，尚未建置替換字型後的 acalc，也沒有新版的啟動時間或記憶體實測值。

## 1. 目前的字型和外觀設定

[建置設定](../../Cargo.toml)啟用 eframe 的 `default_fonts`。從 Windows 執行檔和 Linux 壓縮包內的 `acalc` 擷取字型後，兩個平台的四份字型資料逐一比對相同。啟動時不需要掃描使用者安裝的字型。

| 內建字型 | 未壓縮大小 | 目前用途 |
|---|---:|---|
| Ubuntu Light 0.83 | 353.2 KiB | 一般文字、選單、預設按鍵、算式和結果 |
| Hack Regular | 302.2 KiB | Monospace、程式設計師模式的位元數字、統計資料列 |
| Noto Emoji Regular | 409.0 KiB | 表情與符號備援 |
| emoji-icon-font | 310.4 KiB | 額外的符號備援 |

合計約 1.34 MiB。依 [egui 的預設字型順序](https://github.com/emilk/egui/blob/0.29.1/crates/epaint/src/text/fonts.rs#L250-L292)，比例字型從 Ubuntu Light 開始，等寬字型從 Hack 開始，缺字時再找 Ubuntu Light。兩者最後都會查找兩套符號字型。這些備援無法涵蓋完整的中文介面。

### 為什麼選單可能顯得偏小

[外觀設定](../../src/appearance.rs)預設使用 Default，三個尺寸選項均為 100%。[外觀面板](../../src/appearance_ui.rs)與[主視窗](../../src/app.rs)對各選項的處理如下。

| 設定 | 範圍 | 影響 |
|---|---|---|
| Font | Default、Monospace | 按鍵、算式、結果和結果區的錯誤訊息。一般選單維持比例字型 |
| Keypad | 80–150% | 按鍵與選擇器文字，長標籤會縮小以配合格子 |
| Result | 80–150% | 結果和錯誤文字，放大時顯示區會增高 |
| Interface | 100%、125%、150%、175%、200% | 在系統 DPI 縮放之上調整整個視窗，包含選單。小螢幕可能暫時降低實際倍率 |

Interface 預設 100% 會保留系統 DPI 縮放。選單和一般文字則沿用 [egui 的 Body、Button 預設值 12.5](https://github.com/emilk/egui/blob/0.29.1/crates/egui/src/style.rs#L1100-L1115)，沒有另外讀取桌面偏好的文字大小。Ubuntu Light 的筆畫也較細，兩者都可能影響小字的閱讀感受。

若希望貼近桌面，可在啟動時讀取可用的介面字級，轉成 egui 邏輯單位，讀取失敗時採用 13，並避免重複套用 DPI。建議將這項調整與字型替換分開驗證。從 Light 換成 Regular 會增加字重，字級仍由樣式指定。

## 2. 預設字型選擇

以下比較傳統 Ubuntu Regular 0.83 和 Inter Regular 的文字版本，兩者字重均為 400。風格與閱讀感受屬於設計判斷，仍需在實際視窗檢查。

| 面向 | Ubuntu Regular | Inter Regular |
|---|---|---|
| 介面風格 | 圓潤、辨識度高，延續現有外觀，在 Windows 上較有 Ubuntu 特色 | 中性、簡潔，容易融入不同桌面環境 |
| 小字選單 | 相較現有 Light，筆畫較厚 | 小寫字母高度較高，文字版針對小字辨識設計 |
| 計算結果 | 預設數字等寬，字寬與現有 Light 相同 | 預設數字為比例寬度，等寬數字需啟用 OpenType 的 `tnum` 或另配字型 |
| 語言涵蓋 | 拉丁、希臘及西里爾字母，部分越南文需補字 | 官方列出 147 種語言，仍需另外補齊中日韓 |
| 變更成本 | 純數字行的寬度可沿用，仍須檢驗標籤與符號 | 需重新驗證文字寬度、長結果縮字與按鍵配置 |

設計與字元涵蓋資料見 [Ubuntu 官方介紹](https://design.ubuntu.com/font)與 [Inter 官方介紹](https://rsms.me/inter/)。[Inter 作者說明了預設數字的取捨](https://github.com/rsms/inter/issues/413)。目前 [egui 的排版程式](https://github.com/emilk/egui/blob/0.29.1/crates/epaint/src/text/text_layout.rs#L130-L195)逐字處理，acalc 沒有啟用 `tnum`。結果靠右對齊時，比例數字會讓相同位數的左邊界隨內容移動，也可能提前觸發[結果字級](../../src/theme.rs)從 42 降到 34、28、22 或 18。

### 普及程度如何解讀

[HTTP Archive 2024 Web Almanac 圖 4.18](https://almanac.httparchive.org/en/2024/fonts#fig-18)提供同年度、同口徑的比較。

| 字型家族 | 桌面版網站 | 行動版網站 |
|---|---:|---:|
| Ubuntu | 0.6% | 0.8% |
| Inter | 1.0% | 1.1% |

這些數字涵蓋整個字型家族，無法推算 Regular 單一字重或原生桌面程式的市占率。桌面方面，Canonical 使用 Ubuntu 作為品牌介面字型，[GNOME 48](https://release.gnome.org/48/) 則採用由 Inter 客製的 Adwaita Sans。若未來全面調整視覺風格，可重新評估 Inter 搭配獨立數字字型。維持現有介面並增加語言時，Ubuntu Regular 的排版延續性更有價值。

## 3. Ubuntu Regular 數字實測

比對 Release 內建的 Ubuntu Light 與 [Google Fonts 的 Ubuntu Regular](https://github.com/google/fonts/blob/main/ufl/ubuntu/Ubuntu-Regular.ttf)。兩份檔案都是 0.83 版，每 em 為 1,000 設計單位。下表的字寬指排版時游標前進的距離，筆畫實際占用的像素會隨字重、字級及 DPI 改變。

| 項目 | Ubuntu Light | Ubuntu Regular |
|---|---:|---:|
| 字重 | 300 | 400 |
| 檔案大小 | 361,676 bytes | 351,884 bytes |
| 字形數 | 1,261 | 1,264 |
| `0` 至 `9` 每個數字 | 564 | 564 |
| `+`、`−`、`×`、`÷`、`=` 各自字寬 | 564 | 564 |
| 小數點 `.`、逗號 `,` 各自字寬 | 246 | 246 |
| ASCII 連字號 `-` | 282 | 299 |
| `√` | 547 | 564 |
| `π` | 571 | 578 |

先依 `cmap` 找出字形，再讀取 `hmtx` 的水平前進寬度，並以 HarfBuzz 的預設排版功能交叉檢查。兩套字型的 `00` 至 `99` 共 100 種雙位數組合，每個位置都前進 564 單位，沒有數字配對造成的間距變化。

| 測試內容 | Light 總寬 | Regular 總寬 |
|---|---:|---:|
| `11111111`、`88888888`、`12345678`、`10000000` 各一行 | 4,512 | 4,512 |
| `1,234.56`、`9,876.54` 各一行 | 3,876 | 3,876 |

因此常見的純數字和分組顯示可維持原有寬度。ASCII 連字號與數學減號 `−` 的寬度不同，負數、科學算式和長錯誤訊息仍應個別驗證。HarfBuzz 在此用於檢查字型資料，實際介面仍由 egui 排版。

本次 Ubuntu Regular 檔案的 SHA-256 為 `3128df86a31805618436d0ae5651ba4285d0c9de0a39057d025f64ee33bceb64`。更新版本時應重新量測。

## 4. Monospace 是否仍有必要

Ubuntu Regular 可以固定十進位數字的寬度。等寬字型還能讓 `A–F`、數字和空格在十六進位資料、位元欄位與統計資料列中對齊，因此建議保留使用者的 Monospace 選項。

- **Hack Regular** 已隨程式發行，保留它的改動最少。實測每個數字約 0.602 em，比 Ubuntu 的 0.564 em 寬，長結果可能較早縮字。
- **JetBrains Mono NL Regular** 是建議的替代方案，適合需要區分 `0/O`、`1/I/l` 及十六進位字元的情境。[NL 版本](https://github.com/JetBrains/JetBrainsMono/tree/v2.304)移除程式碼連字，不需依賴介面提供連字開關。現有排版流程也未啟用這些連字，因此選 NL 主要是為了讓符號顯示規則明確。

採用前應實測候選檔的數字、十六進位字母與運算符號，並檢查最小視窗能否容納兩排各 32 個位元。缺字交給 Ubuntu 或其他字型時，混排文字可能不再等寬。可先保留 Hack 作為比較基準，確認後再替換，無須同時發行兩套等寬字型。

## 5. 多國語系如何沿用現有介面

建議分開處理翻譯文字與字型。翻譯決定要顯示的內容，字型備援負責找出對應的字形。翻譯缺漏可回到英文，字型缺字則應在建置時列出語系、字串和缺少的碼位。

| 語系 | Ubuntu Regular 0.83 抽查 | 建議 |
|---|---|---|
| 英、德、法、西、義、希臘、俄文等 | 涵蓋主要字母，`Wissenschaftlich`、`Calculatrice`、`Калькулятор` 等樣本完整 | 先沿用 Ubuntu，逐份檢查實際翻譯 |
| 越南文 | `Máy tính` 完整，`Giao diện` 缺 `ệ` | 補入含越南文的 Noto Sans 子集 |
| 繁體中文、簡體中文 | 缺 `標準型`、`标准型` | 分別採用 Noto Sans CJK TC、SC 子集 |
| 日文、韓文 | 缺 `電卓`、`계산기` | 分別採用 Noto Sans CJK JP、KR 子集 |
| 阿拉伯文 | 缺 `إعدادات` | 另評估文字塑形、雙向排版與版面方向 |

以上為抽樣結果。即使 [JetBrains Mono 官方](https://www.jetbrains.com/lp/mono/)列出 148 種語言，仍應以實際採用的 NL 檔和完整翻譯逐字驗證。中日韓部分漢字共用碼位，字形慣例卻隨地區不同，建議依[語系選擇 Noto CJK 版本](https://github.com/notofonts/noto-cjk)。

### 備援順序與封裝

| egui 字型家族 | 建議的字型搜尋順序 |
|---|---|
| Proportional | Ubuntu Regular → 目前語系的字型子集 → 符號備援 |
| Monospace | JetBrains Mono NL Regular → Ubuntu Regular → 目前語系的字型子集 → 符號備援 |

兩條路徑都需要語系備援，因為使用者切換 Monospace 後，翻譯過的錯誤訊息也會經過結果區。固定介面文字適合在建置時從翻譯檔收集字元，連同標點、快捷鍵、數字格式、單位與動態插值可能產生的字元製成子集。若未來允許任意文字輸入，需另外規劃子集範圍外的文字顯示方式。

| 方案 | 檔案與啟動成本 | 取捨 |
|---|---|---|
| 內建完整字型 | 單一完整 CJK 字型即可大於目前程式 | 涵蓋廣，發行成本高 |
| 使用系統字型 | 內建資料少，需查找並載入本機字型 | 跨平台外觀有差異，精簡系統可能缺字 |
| **內建翻譯字型子集** | 容量隨語系與字元增加，可只註冊當前語系 | 保留單一執行檔與一致外觀，更新翻譯時需重建子集 |
| 外掛語言包 | 主程式小，按需載入 | 需要處理額外檔案的安裝、缺漏與版本匹配 |

建議先採用內建子集。只註冊目前語系可減少解析工作，所有嵌入的子集仍計入執行檔大小。發行時應隨附實際字型的版權及授權資訊，製作子集前確認修改和命名條款。可查閱 [Ubuntu Font Licence 1.0](https://github.com/google/fonts/blob/main/ufl/ubuntu/UFL.txt)、[JetBrains Mono 授權](https://github.com/JetBrains/JetBrainsMono/blob/v2.304/OFL.txt)與 [Noto Sans CJK 授權](https://github.com/notofonts/noto-cjk/blob/main/Sans/LICENSE)。

### 版面與翻譯風險

[選單列高度](../../src/layout.rs)為 23 邏輯單位，Appearance 面板最多寬 280，標準模式的最小視窗可縮至寬 216。德文長標籤、中文按鈕和快捷鍵提示應在最小視窗檢查。優先採用精簡譯詞，避免自動縮字使文字難以閱讀。

目前顯示區會比對 `Cannot divide by zero`、`Invalid input` 和 `Overflow` 等英文文字，以決定是否套用錯誤樣式。翻譯前宜改由錯誤類型決定樣式，再查詢翻譯，避免換語言後失去提示。介面翻譯與小數點、千分位、輸入解析和剪貼簿格式也應分開驗證。

## 6. 檔案大小和效能

本次 Windows 執行檔為 4,480,000 bytes（約 4.27 MiB），Linux 解壓後為 6,814,872 bytes（約 6.50 MiB）。以下比較單一靜態字重，區分本機實測與上游頁面列出的約數。

| 方案 | 字型資料量 | 對 acalc 的意義 |
|---|---:|---|
| Ubuntu Light → Ubuntu Regular | 353.2 → 343.6 KiB | 實測減少 9,792 bytes |
| [Inter Regular 4.1](https://github.com/storytold/craft-fonts/blob/main/fonts/inter/Inter-Regular.ttf) | 約 402 KB | 比 Ubuntu Regular 大約 58 KB，約為現有 Windows 執行檔的 1.3% |
| [JetBrains Mono NL Regular 2.304](https://github.com/JetBrains/JetBrainsMono/blob/v2.304/fonts/ttf/JetBrainsMonoNL-Regular.ttf) | 約 204 KB | 小於現有的 Hack，實際差額取決於採用的版本 |
| [Noto Sans CJK TC Regular 完整 OTF](https://github.com/notofonts/noto-cjk/blob/main/Sans/OTF/TraditionalChinese/NotoSansCJKtc-Regular.otf) | 約 15.7 MB | 繁中單一字重就超過目前兩個平台各自的執行檔大小 |

Inter 的檔案來源可由[字型清單](https://github.com/storytold/craft-fonts/blob/main/fonts/latin-manifest.txt)核對。上述容量差只計算字型本身。若保留 `default_fonts` 又新增字型，即使調整搜尋順序，舊字型仍可能留在執行檔內。應以最終 Release 確認有無重複封裝，並分開記錄原始執行檔和壓縮包大小。

**效能預估。** egui 會[快取排版與字形圖集](https://github.com/emilk/egui/blob/0.29.1/crates/epaint/src/text/fonts.rs#L337-L380)。計算機反覆使用的數字及符號有限，替換單一靜態字重對日常操作的影響預期很小。啟動和首次顯示新文字時，字型解析、字形點陣化與圖集更新較值得量測。縮放或切換語系可能重建快取，應避免每幀重新設定字型。沒有翻譯字庫與候選建置前，無法可靠預估子集容量、啟動毫秒數或記憶體增減。

## 7. 建議的驗證順序

1. **替換預設字型。** 先固定字級與縮放，比較 Ubuntu Light 和 Regular。在兩種字型模式檢查數字、負號、`π`、`√`、長算式及錯誤文字，並確認無缺字、重疊或意外縮字。
2. **替換等寬字型。** 對照 Hack 和 JetBrains Mono NL，驗證 `0–9`、`A–F` 的寬度、64 位元欄位與統計資料對齊，再決定是否取代 Hack。將桌面字級與讀取失敗回退到 13 的測試獨立進行。
3. **加入語系與子集。** 以完整翻譯集檢查兩條備援路徑。在最小、預設視窗及 100%、125%、150%、175%、200% 縮放下，檢查選單、Appearance、各計算模式與錯誤提示。
4. **比較正式產物。** 用相同建置腳本、硬體及 DPI，分別記錄新舊版本檔案大小、冷啟動與暖啟動至首次可見且有內容的視窗所需時間、首次切換模式或語系的延遲及穩定後記憶體。重複量測並比較中位數。
5. **沿用 [GUI 回歸測試](../../README.md#gui-regression-and-smoke-tests)。** 在原生 Windows、X11（Xvfb）與原生 Wayland 驗證 10 秒內出現視窗、正常繪製、`12+30=` 可複製出 `42`、切換模式後更新，以及正常關閉。保留失敗截圖，以文字涵蓋率、版面邊界、畫面內容分布和操作結果判斷，避免跨 DPI 逐像素比對。
