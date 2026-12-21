# 12　讀取系統介面語言

[實作計畫](../spec.md) · 已實作，部分環境待驗證 · 前置為 [06](06-preferences.md)

## 工作

- [x] 提供可注入的系統介面語言來源，交由第 06 項解析。只於自動模式啟動或重新選擇跟隨系統時查詢。失敗沿用英文，避免變更程序的數字區域設定或逐幀呼叫系統服務。
- [x] Linux 依序取 `LC_ALL`、`LC_MESSAGES`、`LANG` 第一個非空值。高優先值為 `C` 或 `POSIX` 時維持英文。無圖形桌面服務也可取得結果。
- [x] Windows 讀取使用者介面語言偏好清單，沿用 [Windows 匯入檢查](../../../../scripts/check-windows-imports.sh)。macOS 讀取使用者偏好語言順序，驗證 App 封裝與直接啟動行為。

## 測試與驗收

- [x] 注入多個偏好、未知首選、繁簡與地區衝突、空值、非有效字串和來源失敗，驗證優先順序。手動語系不得被偵測結果覆蓋。
- [ ] 分別在 Windows、X11、原生 Wayland 與 macOS 抽測。驗證可攜版不增加不相容匯入，macOS 兩種架構均可建置。

來源及優先順序單元測試通過。Windows 7 目標與兩個 Apple 目標通過 cargo check。實機及發行驗證詳見[報告](../../../reports/20261221_localization-validation.md)。
