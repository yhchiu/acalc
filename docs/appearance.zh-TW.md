# 外觀與文字大小

[acalc](../README.zh-TW.md) · [English](appearance.md)

開啟 **View → Appearance…**，調整時可即時預覽。按 **Apply** 儲存，按 **Cancel** 或 `Esc` 放棄變更。**Reset** 會立即還原並儲存預設值。

![外觀預覽、字型選項，以及按鍵、結果和整體介面的三個滑桿](images/appearance.png)

| 設定 | 選項 | 調整範圍 |
|---|---|---|
| Font | Default、Monospace | 按鍵、算式與結果的字型 |
| Keypad | 80–150% | 按鍵文字和選項，過長的文字會自動縮小。 |
| Result | 80–150% | 數值和錯誤訊息，放大時顯示區會跟著增高。 |
| Interface | 100%、125%、150%、175%、200% | 在系統縮放的基礎上調整整個視窗 |

按 `Ctrl + +` 或 `Ctrl + -` 調整介面縮放，按 `Ctrl+0` 回到 100%。macOS 使用 Command。螢幕較小時，acalc 會視需要暫時縮小介面，讓按鍵保持可見，已儲存的倍率會保留。

長數值旁出現箭頭時，可拖曳數字、在數字上捲動，或按左右方向鍵、Home、End 查看。按 `Ctrl+C` 可複製完整數值。

## 桌面偏好設定

變更桌面字級後請重新啟動 acalc。Windows 提供訊息和選單字級。GNOME 透過 GSettings 提供介面字級與文字縮放，KDE Plasma 則從 `kdeglobals` 取得一般與選單字級。X11 可透過 XSettings 補上缺少的一般字級。原生 Wayland 會略過這項查詢。

macOS 或無法取得有效字級的桌面預設採用 14 個邏輯單位。Linux 最多等候 20 毫秒。若無獨立選單字級，選單會沿用一般字級。所有[字型](fonts.zh-TW.md)均已內建，位元列與統計資料固定使用 JetBrains Mono NL。

## 設定檔

設定檔只保存 `font`、`keys`、`result` 與 `zoom`。

| 系統 | 位置 |
|---|---|
| Windows | `%APPDATA%\acalc\appearance.ini` |
| Linux | `$XDG_CONFIG_HOME/acalc/appearance.ini` 或 `$HOME/.config/acalc/appearance.ini` |
| macOS | `$HOME/Library/Application Support/acalc/appearance.ini` |
