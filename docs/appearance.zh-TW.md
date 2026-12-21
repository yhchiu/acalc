# 外觀與文字大小

[acalc](../README.zh-TW.md) · [English](appearance.md)

## 語言

從 **檢視 → 語言 / Language** 選擇語言。視窗很窄時請開啟最左邊的 **選單**，找含 **Language** 的項目。圓點標示目前的選擇。第一項 **跟隨系統** 可重新讀取系統偏好。

| 選項 | 儲存值 | 系統語言範例 |
|---|---|---|
| English | `en` | 英文，包含 `en-GB` |
| 繁體中文 | `zh-TW` | `zh-Hant`、台灣、香港、澳門 |
| 简体中文 | `zh-CN` | `zh-Hans`、中國大陸、新加坡 |
| 日本語 | `ja` | 日文，包含 `ja-JP` |
| 한국어 | `ko` | 韓文，包含 `ko-KR` |

自動模式啟動時，Windows、macOS 依使用者偏好順序取第一種支援的語言。Linux 依序取 `LC_ALL`、`LC_MESSAGES`、`LANG` 的第一個非空值，即使是 `C` 或 `POSIX` 也會蓋過後面的設定。中文明示的書寫系統優先於地區，單獨的 `zh` 會略過。無可用語言時使用英文。

切換會保留算式、歷程記錄、記憶值、位元、統計資料與表單。小數點、千分位、日期欄位順序及剪貼簿格式不變。請用半形數字與小數點，貼上 `1,5` 仍會得到 `15`。複製計算錯誤時沿用原本的英文訊息。

## 外觀

開啟 **檢視 → 外觀…**，調整時可即時預覽。按 **套用** 儲存，按 **取消** 或 `Esc` 放棄變更。**重設** 會立即還原並儲存預設值。

![英文介面的外觀預覽、字型選項，以及按鍵、結果和整體介面的三個滑桿](images/appearance.png)

| 設定 | 選項 | 調整範圍 |
|---|---|---|
| 字型 | 預設、等寬字型 | 按鍵、算式與結果的字型 |
| 按鍵 | 80–150% | 按鍵文字和選項，過長的文字會自動縮小。 |
| 結果 | 80–150% | 數值和錯誤訊息，放大時顯示區會跟著增高。 |
| 介面 | 100%、125%、150%、175%、200% | 在系統縮放的基礎上調整整個視窗 |

按 `Ctrl + +` 或 `Ctrl + -` 調整介面縮放，按 `Ctrl+0` 回到 100%。macOS 使用 Command。螢幕較小時，acalc 會視需要暫時縮小介面，讓按鍵保持可見，已儲存的倍率會保留。

長數值旁出現箭頭時，可拖曳數字、在數字上捲動，或按左右方向鍵、Home、End 查看。按 `Ctrl+C` 可複製完整數值。

## 桌面偏好設定

變更桌面字級後請重新啟動 acalc。Windows 提供訊息和選單字級。GNOME 透過 GSettings 提供介面字級與文字縮放，KDE Plasma 則從 `kdeglobals` 取得一般與選單字級。X11 可透過 XSettings 補上缺少的一般字級。原生 Wayland 會略過這項查詢。

macOS 或無法取得有效字級的桌面預設採用 14 個邏輯單位。Linux 最多等候 20 毫秒。若無獨立選單字級，選單會沿用一般字級。所有[字型](fonts.zh-TW.md)均已內建，位元列與統計資料固定使用 JetBrains Mono NL。

## 設定檔

選擇語言後立即儲存。若寫入失敗，選擇仍在本次使用時生效。**重設** 與 `Ctrl+0` 都保留語言。缺少或無法辨識的 `language` 視為 `auto`。啟動時不改寫舊的四行設定檔。以下為預設值。

```ini
font=default
keys=100
result=100
zoom=100
language=auto
```

| 系統 | 位置 |
|---|---|
| Windows | `%APPDATA%\acalc\appearance.ini` |
| Linux | `$XDG_CONFIG_HOME/acalc/appearance.ini` 或 `$HOME/.config/acalc/appearance.ini` |
| macOS | `$HOME/Library/Application Support/acalc/appearance.ini` |
