# 07　接入 Windows 桌面字級

[實作計畫](../spec.md) · 已實作，待原生環境驗證 · 前置為 [06](06-activate-fonts.md)

## 工作

- [x] 在 Windows 專用模組以 `SPI_GETNONCLIENTMETRICS` 取得 `lfMenuFont` 與 `lfMessageFont`。後者作為一般介面文字的參考。啟動時讀一次，分別檢查各值。
- [x] 在支援的 Windows 上動態取得 `SystemParametersInfoForDpi`，指定 96 DPI。缺少函式或查詢失敗時使用 `SystemParametersInfoW`，確認其實際座標單位與來源 DPI。負的 `lfHeight` 代表字元高度，正值含內部留白，無法可靠換算時捨棄該欄位。
- [ ] 實測 Windows 顯示縮放和協助工具文字大小對回傳值的影響。只有可證實尚未包含的文字倍率才另外套用。讀取失敗時使用共用回退，避免新增靜態匯入的新系統函式。
- [x] 檢查 [Windows 建置腳本](../../../../scripts/build-windows.sh)的匯入表驗證，補上本次新增 API 的相容性檢查。必要的依賴限定於 Windows 執行目標。

## 測試與驗收

- [x] **單元測試**注入新函式可用、缺失、呼叫失敗和舊 API 也失敗。覆蓋正負高度、零值、一般與選單值不同、96、120、144、192 DPI。確保高 DPI 正規化後相同的桌面字級產生一致的邏輯值。
- [ ] **平台整合測試**在 Windows 驗證真實查詢及不同文字倍率，記錄系統版本與實際涵蓋範圍。多螢幕移動只套用一次顯示縮放，重啟才重新抓取桌面字級。
- [ ] **Release 測試**以腳本生成的 `acalc-windows-x86_64.exe` 通過 Windows 7 SP1 匯入表檢查和原生 Windows runner 的 GUI 測試。舊版實機未測時明確記錄，匯入表檢查只驗證靜態依賴。

開發環境已通過 Windows 7 SP1 靜態匯入表檢查及 Wine 10 的可攜版 GUI 測試。Wine 下兩條查詢路徑皆回傳一般和選單高度 −11，舊介面來源為 96 DPI。未另外乘上協助工具文字倍率。原生 Windows runner 由 CI 執行查詢與 GUI 測試，未實測 Windows 7、Windows 11 的文字倍率及多螢幕移動。
