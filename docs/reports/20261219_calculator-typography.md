# acalc 桌面字級、按鍵與結果顯示評估

2026 年 12 月 19 日 · 評估基準為 `8faa3a6`、egui 0.29.1。本文記錄設計建議，程式尚未套用。後續工作見[實作計畫](../plans/20261219_calculator-typography/spec.md)。

**建議採用桌面的一般文字與選單字級，讀不到一般字級時回退到 14。** 按鍵與結果也跟隨一般文字等比例調整，保留原有的大小層次和使用者設定。綜合可讀性、視窗大小與相容性，預設使用 Ubuntu Regular，需要等寬時使用 JetBrains Mono NL Regular。

14 有兩個用途，一是桌面資訊缺失時的預設值，二是換算各區域字級的設計基準。**有效的桌面字級即使小於 14，也應優先採用。** 如果桌面提供有效的 12，選單仍可能顯示為 12。這時改大回退值沒有幫助，換成 Regular 能增加筆畫厚度，需要更大介面時可調高 Interface。

## 1. 現況與問題

- [Appearance](../../src/appearance.rs) 的 Interface 預設 100%，保留系統顯示縮放。選單和一般文字使用 [egui 的 Body、Button 預設 12.5](https://github.com/emilk/egui/blob/0.29.1/crates/egui/src/style.rs#L1100-L1115)。程式目前沒有另外讀取桌面偏好的字級。螢幕 DPI 相同，兩個應用程式仍可能使用不同字級和字重。
- [按鍵與結果](../../src/theme.rs)已有層次。數字及運算符號為 18，等號 20，結果最高 42。[繪製邏輯](../../src/app.rs)會依格子與可用空間調整。[外觀面板](../../src/appearance_ui.rs)的 Keypad 和 Result 可各自調整 80–150%。
- [上一份字型與多國語系報告](20261219_font-selection-and-localization.md)記錄了現行 Release 的 Ubuntu Light、Hack Regular、符號備援和 Ubuntu Regular 的數字字寬實測。其中第 1、7 節的 13 是初步建議。本次增加其他候選值、字型與版面分析後，**實作以本報告的 14 為準**。多國語系與字型子集另案處理。

## 2. 按鍵與結果應如何跟隨桌面

只放大選單，會讓調高系統字級的使用者仍得另行放大數字和答案。全部套用同一個字級，又會讓最常看的答案失去視覺優先順序。建議讓一般文字決定整體比例，由各區域保留自己的閱讀層次。結果最醒目，其次是等號、數字和運算符號，功能鍵與記憶鍵接近一般文字。算式和位元索引提供輔助資訊，應清楚且不擠壓主內容。

| 參考實作 | 可查證的作法 | 對 acalc 的啟示 |
|---|---|---|
| [KCalc 的預設字型](https://github.com/KDE/kcalc/blob/master/kcalc.kcfg#L85-L101)與[按鍵配置](https://github.com/KDE/kcalc/blob/master/kcalc.cpp#L2400-L2446) | 按鍵與歷史採用系統一般字型，顯示區預設放大 1.4 倍並加粗，按鍵另考慮可用尺寸 | 共用系統基準，保留不同區域的用途和空間限制 |
| [GNOME Calculator](https://github.com/GNOME/gnome-calculator/blob/main/src/ui/style.css#L204-L235) | 一般計算按鍵 1.1 em，數字與清除 1.2 em，運算與主要動作 1.6 em | 用相對大小區分按鍵角色，acalc 可沿用原有數字與運算鍵等大的設計 |
| [Windows 小算盤](https://github.com/microsoft/calculator/blob/main/src/Calculator/Views/Calculator.xaml#L547-L578) | 視窗高度低於 640、達到 640、達到 800 時，結果字級上限分別為 26、46、72 | 結果字級有上限，實際顯示要配合空間與字串長度 |

[GNOME 排版指引](https://developer.gnome.org/hig/guidelines/typography.html)與 [Apple 排版指引](https://developer.apple.com/design/human-interface-guidelines/typography)提供相對字級和閱讀層次的設計依據。[Windows 的文字無障礙指引](https://learn.microsoft.com/en-us/windows/apps/design/accessibility/accessible-text-requirements)也提醒設計者考慮使用者的文字縮放。這些參考支持分層原則，各產品的字型、空間和單位不同，acalc 的具體數字仍須以自身版面驗證。

## 3. 為何從 12.5、13 改推 14

下文皆用 egui 邏輯單位。若來源是排版點數 pt，以 96 DPI 為換算基準，`邏輯字級 = pt × 96 / 72`。已正規化的邏輯值可直接使用，來源若為實體像素，須先扣除該來源已包含的顯示縮放。

| 桌面或框架的參考值 | 換算後的量級 |
|---|---:|
| [傳統 Windows 介面 9 pt](https://learn.microsoft.com/en-us/windows/win32/uxguide/vis-fonts) | 12 |
| egui 0.29.1 一般文字 | 12.5 |
| [KDE Plasma 一般與選單 10 pt](https://github.com/KDE/plasma-integration/blob/master/qt6/src/platformtheme/kfontsettingsdata.cpp#L41-L48) | 13⅓ |
| [Windows 現代介面的 Body](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/typography) | 14 有效像素 |
| [GNOME 上游介面設定 11 pt](https://github.com/GNOME/gsettings-desktop-schemas/blob/master/schemas/org.gnome.desktop.interface.gschema.xml.in#L106-L126) | 14⅔ |

發行版、系統版本和個人設定都會改變這些數值。14 是跨桌面的折衷，沒有一個所有平台通用的標準字級。

### 從邏輯字級看實際差異

以現行 Ubuntu Light 0.83 的每 em 1,000 單位、上升部 932、下降部 −189 試算。依 epaint 的[縮放換算](https://github.com/emilk/egui/blob/0.29.1/crates/epaint/src/text/fonts.rs#L719-L738)和[點陣化取整](https://github.com/emilk/egui/blob/0.29.1/crates/epaint/src/text/font.rs#L90-L122)，在 Interface 100%、無額外字型微調下，約為 `round(字級 × 顯示倍率 × 1.121)`。表格列出點陣化使用的尺度，可以比較哪些候選值會落在同一格。字形墨跡高度、行高和實際可讀性須分別檢查。

| 候選值 | 100% | 125% | 150% | 175% | 200% | 取捨 |
|---|---:|---:|---:|---:|---:|---|
| 12.5 | 14 | 18 | 21 | 25 | 28 | 維持目前密度，改善有限 |
| 13 | 15 | 18 | 22 | 26 | 29 | 比 12.5 大 4%，125% 時尺度相同 |
| 13⅓ | 15 | 19 | 22 | 26 | 30 | 適合直接保留 10 pt 的換算值 |
| 13.5 | 15 | 19 | 23 | 26 | 30 | 100% 時與 13 同一級 |
| **14** | **16** | **20** | **24** | **27** | **31** | 比 12.5 大 12%，在表列倍率都能拉開差距 |
| 14⅔ | 16 | 21 | 25 | 29 | 33 | 適合直接保留 11 pt 的換算值 |
| 15 | 17 | 21 | 25 | 29 | 34 | 可讀性值得試看，對窄選單和緊密面板要求較高 |

最初只比較 12.5 和 13 時，13 是保守的小幅改善。納入更多倍率與候選值後，14 比 13 更有機會讓小字的差異清楚可見，也比 15 少占空間。選用 Regular 可以增加筆畫厚度，無須因此把一般文字退回 12.5。桌面提供的 13⅓ 或 14⅔ 應保留小數精度，避免一讀到就取整。

## 4. 換字型後的字級建議

建議內建傳統 [Ubuntu Regular 0.83](https://github.com/google/fonts/tree/main/ufl/ubuntu) 和 [JetBrains Mono NL Regular](https://github.com/JetBrains/JetBrainsMono/tree/v2.304) 各一個靜態字重。前者延續既有 Ubuntu 的風格，與 Ubuntu Sans 分開辨識。後者的 NL 版本移除了程式碼連字，方便保持運算符號逐字可辨。現有排版流程也沒有啟用這些連字。

| 使用區域 | 預設字型 | 選取 Monospace 後 |
|---|---|---|
| 選單列 | Ubuntu Regular | 維持 Ubuntu Regular |
| 下拉選單 | Ubuntu Regular | 維持 Ubuntu Regular |
| 設定頁、側邊面板與歷史 | Ubuntu Regular | 維持 Ubuntu Regular，外觀預覽反映草稿 |
| 一般計算機按鍵與選擇器 | Ubuntu Regular | JetBrains Mono NL Regular |
| 算式、預設計算結果與錯誤訊息 | Ubuntu Regular | JetBrains Mono NL Regular |
| Monospace 選項的字型示例 | JetBrains Mono NL Regular | JetBrains Mono NL Regular |
| 程式設計師模式的位元數字與索引 | JetBrains Mono NL Regular | 維持等寬 |
| 統計資料列表的資料列與列號 | JetBrains Mono NL Regular | 維持等寬，標題使用 Ubuntu Regular |

程式設計師模式的主結果仍套用一般結果規則。Ubuntu Regular 的十進位數字已經等寬，前份報告實測兩種 Ubuntu 字重的數字前進寬度皆為 0.564 em。位元、十六進位字母、列號和空白需共同對齊的資料則適合等寬字型。

### 字型尺寸與視覺校準

Ubuntu Light 與候選 Regular 的大寫高度約 0.693 em，小寫 x 高度約 0.517、0.520 em。[JetBrains Mono 的設計資料](https://github.com/JetBrains/JetBrainsMono/blob/master/sources/JetBrainsMono.glyphs#L60-L86)顯示大寫和 x 高度約 0.730、0.550 em。據此，Ubuntu 的 42 與 JetBrains Mono 的 40 所對應的大寫高度約為 29.1 和 29.2。後者可先試小約 5–6%，再依數字、運算符號的實際外觀與可用寬度調整。

以下是**待驗證的設計起點**。大寫高度只是視覺比例的參考，等寬字型的資料先以家族規格估算，指定版本的 NL Regular 檔案與新版畫面仍待量測。位元索引和統計資料在原介面已偏小，建議優先增加行高、維持可讀性，避免機械式縮小所有等寬文字。

### 字級表

基準為一般文字 `G = 14`、選單 `M = 14`、三項外觀倍率均為 100%、視窗採建議尺寸。數字為邏輯字級，結果與錯誤列為可用空間充足時的上限。

| 角色 | 現行 | 建議 Default | 建議 Monospace | 額外套用的設定 |
|---|---:|---:|---:|---|
| 選單列、下拉選單 | 12.5 | 14 | 14 | 直接採 M |
| 一般文字、設定與側欄內容 | 12.5 | 14 | 14 | 直接採 G |
| 面板標題、輔助說明 | 依元件 | 18、13 | 18、13 | 隨 G |
| 歷史算式、歷史結果 | 12、19 | 13、19 | 13、19 | 隨 G |
| 記憶鍵 | 13 | 14 | 13 | Keypad |
| 功能鍵、切換鍵 | 14 | 14 | 13 | Keypad |
| 分段選擇器 | 13 | 14 | 13 | Keypad，長標籤依格寬調整 |
| 清除鍵 | 15 | 15 | 14 | Keypad |
| 數字鍵、運算鍵 | 18 | 18 | 17 | Keypad |
| 等號 | 20 | 20 | 19 | Keypad |
| 算式、記憶指示 M | 14、13 | 14、13 | 13、13 | 隨 G |
| 計算結果 | 42 | 42 | 40 | Result |
| 錯誤訊息 | 28 | 28 | 26 | Result |
| 位元數字、位元索引 | 14、10 | 14、11 | 14、11 | 隨 G，固定等寬 |
| 統計資料列與列號 | 12 | 13 | 13 | 隨 G，固定等寬 |

最初以 13 為基準反推的倍率約為 1.00、1.08、1.15、1.38、1.54、3.23，分別對應原有的記憶鍵、功能鍵、清除鍵、數字、等號與結果。這些倍率僅用來解釋舊設計。改用 14 後若沿用 3.23，結果會意外變成約 45.2。新方案直接以表格除以 14，讓預設結果保持 42 或 40。

## 5. 桌面設定與外觀倍率如何合併

1. 在啟動時嘗試取得一般文字與選單字級，只採用可判斷單位、來源可靠、有限且為正的數值。無效、缺失或無法安全換算時，一般文字 `G` 回退到 14，選單 `M` 回退到 `G`。只有選單可讀時保留該值，其他文字用 14。桌面偏好的字型家族不會取代內建字型。
2. 選單直接使用 `M`。其餘角色的字級為 `表列字級 × G / 14`，按鍵和結果再分別乘上 Keypad、Result 百分比。算式維持獨立，避免放大結果時也擴大次要文字。拖曳視窗調整按鍵時，以已配合文字調整的建議鍵格為分母，防止桌面字級被乘兩次。
3. Interface 繼續透過 egui 縮放整個介面，保留 100%、125%、150%、175%、200% 五級。系統顯示倍率由視窗後端處理。若螢幕空間足夠，系統 125% 搭配 Interface 125% 合計 156.25%。系統另設的純文字倍率只在來源尚未包含時套用一次。參見 [egui 的像素換算](https://github.com/emilk/egui/blob/0.29.1/crates/egui/src/context.rs)。
4. 啟動讀取一次並保留在記憶體。`appearance.ini` 只保存現有選項，不寫回偵測值或小螢幕臨時倍率。Reset 還原預設字型與三項 100%，仍跟隨桌面。Ctrl+0 僅重設 Interface。首版重啟後更新桌面字級，移動視窗時照常回應螢幕 DPI。

| 讀到的一般字級 | 讀到的選單字級 | 採用的 G / M | 預設數字鍵 | 預設結果上限 |
|---|---|---|---:|---:|
| 無 | 無 | 14 / 14 | 18 | 42 |
| 無 | 13 | 14 / 13 | 18 | 42 |
| 12 | 無 | 12 / 12 | 15.43 | 36 |
| 14 | 16 | 14 / 16 | 18 | 42 |
| 16 | 無 | 16 / 16 | 20.57 | 48 |

表中是縮放前的設計值，實際繪製仍受像素取整與可用格寬影響。若桌面設定為 12，使用者覺得結果偏小，Result 125% 可把 36 提高到 45。若要強制所有選單至少為 14，需另外決定是否覆蓋使用者偏好的緊密介面，本次不採用。

### 各平台的讀取策略

| 平台 | 建議方式與限制 |
|---|---|
| Windows | 透過 [NONCLIENTMETRICSW](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-nonclientmetricsw) 的 `lfMenuFont` 和 `lfMessageFont` 取得選單與一般文字的參考值。在支援時動態查找 [SystemParametersInfoForDpi](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfofordpi)，以 96 DPI 查詢。舊系統以 `SystemParametersInfoW` 查詢實際來源並正規化。依 [LOGFONTW](https://learn.microsoft.com/en-us/windows/win32/api/wingdi/ns-wingdi-logfontw) 區分負的字元高度與正的字格高度，無法可靠換算即回退。需保留 Windows 7 SP1 可攜版相容性。 |
| Linux GNOME | 讀取 `org.gnome.desktop.interface` 的 `font-name` 與 `text-scaling-factor`。依 [Pango 的單位規則](https://docs.gtk.org/Pango/method.FontDescription.get_size.html)區分點數和絕對尺寸。只要桌面設定服務可用，X11 和原生 Wayland 都能採用這個來源。 |
| Linux KDE Plasma | 參考 [KDE 的字型設定](https://github.com/KDE/plasma-integration/blob/master/qt6/src/platformtheme/kfontsettingsdata.cpp)，從 `kdeglobals` 的 `[General]` 讀取 `font` 和 `menuFont`，分別處理點數與像素欄位。 |
| 其他 Linux 桌面 | X11 可補查 [XSettings 的 Gtk/FontName](https://github.com/GNOME/gtk/blob/main/gdk/x11/gdksettings.c)。[Settings portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Settings.html) 可用的設定依後端而異。原生 Wayland 不依賴 XWayland，缺少可靠來源就回退。 |
| macOS | 可另行驗證 [AppKit 的系統字級](https://developer.apple.com/documentation/appkit/nsfont/systemfontsize)與選單字級。第一階段先保留通用回退，避免把 Windows 的 pt 換算直接套在 AppKit 邏輯座標。 |

## 6. 版面必須跟著改的地方

### 結果顯示區

[目前的高度](../../src/layout.rs)在 Result 100% 時為 82。[顯示區](../../src/app.rs)扣除上下各 8 後，算式與結果合計只能使用 66。以下以 `(上升部 − 下降部 + 行距) / 每 em 單位` 估算行高，Ubuntu 暫用 1.149、JetBrains Mono 暫用 1.32。這些數值只用於找出風險，實作應由 egui 量測實際字型和備援字形。

| 字型及設定 | 兩行試算 | 估計內容高度 | 加上留白 16 與行間距 4 後向上取整 |
|---|---|---:|---:|
| Ubuntu，Result 100% | (14 + 42) × 1.149 | 64.3 | 約 85 |
| 等寬，直接沿用 14、42 | (14 + 42) × 1.32 | 73.9 | 約 94 |
| 等寬，採建議字級 | (13 + 40) × 1.32 | 70.0 | 約 90 |
| 等寬，Result 150% | (13 + 60) × 1.32 | 96.4 | 約 117 |

等寬結果即使從 42 調到 40，有算式時仍可能因高度不足而縮字。建議依兩行實測行高、記憶指示、間距與留白預留空間。算式暫時空白時也保留這一行，避免輸入數字就改變視窗或按鍵位置。

目前結果按 42、34、28、22、18 試排，錯誤按 28、22、18 試排，最終可能以省略號結尾。建議保留逐級縮字，等寬模式另按比例校準。到達可讀下限仍超寬時，提供可辨識的溢位提示與水平捲動，負號和指數必須能查閱。Ctrl+C 一律複製完整計算結果。避免為了塞進畫面就改變引擎精度、捨入或複製格式。

### 其他容易裁切的位置

| 區域 | 現況與風險 | 建議 |
|---|---|---|
| 選單、設定與側欄 | 選單列高度 23，外觀面板最寬 280、高 280，預覽高 82，側欄寬 300 | 依行高和留白決定尺寸，窄視窗提供換行或捲動，保留快捷鍵提示與全部操作按鈕 |
| 按鍵 | 建議鍵格 56 × 40，原最小值 36 × 26。科學模式標籤較長 | 先安排合理鍵格，再處理個別過長標籤。維持同組數字的字級一致，避免縮成難以辨認的小字 |
| 程式設計師模式 | 每排 32 位，扣除 7 個寬 8 的間隔後，建議與最小格寬約 15.5、9.875。14 號等寬數字以 0.6 em 估計寬 8.4 | 以實際字寬檢查 64 個點擊區。索引 11 的估計行高為 14.52，既有高度 13 不足，可先試 16 並依量測調整 |
| 統計列表 | 建議寬 176，扣左右各 6 後約 164。13 號等寬字每格約 7.8，列號與空白已用至少 5 格 | 約 21 格的容量尚未扣除捲軸。測試 16 位有效數字、負號、分組與指數，超寬時保留整列並允許橫向查閱 |

[視窗配置](../../src/layout.rs)仍應優先縮小視窗至可操作範圍，必要時才暫時降低 Interface。切換模式、開啟側欄或移動到別的螢幕時重新評估。尺寸計算要涵蓋 [CPU 路徑](../../src/software.rs)與 [OpenGL 路徑](../../src/main.rs)不同的建窗順序，避免啟動時閃爍或重複縮放。

## 7. 輕量化與驗證重點

- **封裝**。替換既有的兩套主要字型，保留必要的數學和符號備援。檢查 Cargo 的 `default_fonts` 與最終 Release，避免只更改搜尋順序而把四套主要字型一起打包。發行時附上相應授權和來源。
- **啟動**。不掃描系統字型、不在啟動畫面同步執行 `gsettings` 或 `fc-list`。平台讀取必須能快速失敗。尚未取得可靠資料時採用回退值，不等待桌面服務恢復。
- **操作**。字級換算成本預期低。較需要量測的是字型解析、首次字形點陣化、較大 CPU 繪圖面積，以及連續縮放產生的大量相近字級。沿用 [egui 字形與排版快取](https://github.com/emilk/egui/blob/0.29.1/crates/epaint/src/text/fonts.rs)，避免每幀重設字型或讀取桌面。
- **成效**。先固定字級比較兩份字型，再比較新舊版面，最後啟用各平台偵測。以相同機器、腳本與顯示倍率量測檔案大小、冷暖啟動至畫面有內容的時間、第一次切換模式和穩定後記憶體。尚無新版實測，無法承諾具體毫秒數或記憶體差異。
- **回歸**。保留 [Windows、Linux X11 與原生 Wayland 的 Release GUI 測試](../../README.md#gui-regression-and-smoke-tests)。字級與字型是否正確由可重現的排版測試確認，操作結果與視窗更新由 GUI 測試確認。失敗時保留截圖，避免跨平台逐像素比對。

建議先驗證字型與版面，再分平台接入桌面字級。完整任務、測試矩陣與驗收條件列於[實作計畫](../plans/20261219_calculator-typography/spec.md)。
