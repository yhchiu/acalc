# 08　接入 Linux 桌面字級

[實作計畫](../spec.md) · 已實作，待實機抽測 · 前置為 [06](06-activate-fonts.md)

## 工作

- [x] 依目前桌面環境挑選可信來源。GNOME 讀取 GSettings 的 `org.gnome.desktop.interface`，分辨 `font-name` 中的 pt、px 與 `text-scaling-factor`。KDE Plasma 讀取 `kdeglobals` 的 `[General]`，解析 Qt 序列化的 `font` 和 `menuFont`。忽略其他桌面遺留的設定。
- [x] X11 在缺少桌面來源時可補查 XSettings 的 `Gtk/FontName`。原生 Wayland 不連 X11。入口網站或設定服務沒有適用值時走共用回退，避免以螢幕 DPI 猜測使用者字級。
- [x] 用現有或輕量的程序內讀取方式，檢查服務、函式庫、schema 和鍵是否存在。限制外部等待與輸入長度，避免在啟動路徑同步呼叫外部命令、啟動常駐程序或強制依賴完整 GTK、Qt。無法快速取得時直接回退。
- [x] 以 [Linux 建置腳本](../../../../scripts/build-linux-glibc227.sh) 檢查 glibc 與新增動態依賴，保留精簡系統的啟動能力。

## 測試與驗收

- [x] **解析單元測試**用隔離資料驗證多字詞及含數字的家族名稱、小數點數、px、KDE 點數與像素欄位、選單獨立字級、文字倍率與無效欄位。測試來源競爭、只有選單、完全缺失與讀取逾時。
- [ ] **桌面整合測試**在臨時設定目錄驗證 KDE，透過可控的設定來源驗證 GNOME。勿更動開發者桌面。補做實際 GNOME、KDE 抽測，檢查純文字縮放沒有重複套用。
- [x] **Release 測試**在 Xvfb 及關閉 Xwayland 的 Sway 驗證無設定服務時的啟動與操作。確認 `GLIBC_` 版本符合 2.27 上限，記錄未覆蓋的桌面環境。

已測臨時 kdeglobals、GIO 記憶體後端及獨立 schema、隔離 Xvfb 的 XSettings 管理者、沒有設定服務的 X11 和原生 Wayland。尚未抽測完整 GNOME 和 Plasma 工作階段。20 ms 上限套用在啟動時的一次查詢，讀取失敗不重試。Linux CPU 繪圖先建立事件迴圈，再查字級和建窗。
