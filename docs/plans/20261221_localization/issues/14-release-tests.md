# 14　驗證跨平台正式產物

[實作計畫](../spec.md) · 已實作，部分環境待驗證 · 前置為 [13](13-switching.md)

## 工作

- [x] 擴充 [GUI 測試](../../../../tests/gui/)、[封裝測試](../../../../tests/packaging/)和[工作流程](../../../../.github/workflows/build.yml)。依[現有指令](../../../testing.zh-TW.md)以隔離設定目錄啟動實際產物，測五語啟動、切換後重啟與無設定檔。失敗時保存可用畫面、語系和步驟。
- [ ] 核對 Windows 可攜版及安裝版、Linux 壓縮包及 DEB / RPM、macOS ZIP / DMG 的程式內容。檢查四個子集與授權齊全，沒有意外嵌入完整字庫或重複資產。

## 測試與驗收

- [ ] 在原生 Windows、Xvfb、停用 Xwayland 的 Sway 測試 10 秒內出現有內容的視窗。切換語系後 `12+30=` 複製為 `42`，Alt+3 後位元區更新、複製為 `0`，正常關閉後 5 秒內成功退出。
- [x] 重跑外觀偏好及小螢幕測試，驗證四行舊檔不被啟動改寫、變更縮放後保留語言。另測無 CJK 桌面字型的內嵌介面，原生標題的字形由作業系統負責，分開核對標題文字與實際顯示。
- [ ] 驗證 Windows 7 匯入、Linux glibc 2.27、macOS Universal 2 建置與封裝。macOS 對兩種發行格式啟動及關閉，抽測語言切換和偏好還原。抽測 CPU 及 OpenGL，記錄實際平台與未覆蓋項目。

Linux 正式版在無桌面字型的 Xvfb、原生 Sway 上驗證五語與 CPU、OpenGL，另通過 512×384、XSettings、DEB / RPM 安裝比對與移除。已分別核對原生標題文字和程式內畫面，另開啟 Sway 裝飾，目視確認五種系統標題。Windows 7 匯入檢查通過，安裝包解出的檔案與可攜版一致，Wine 下驗證切換與重啟。macOS 兩架構通過含測試的交叉檢查。原生 Windows 及 macOS 未執行，詳見[驗證報告](../../../reports/20261221_localization-validation.md)。
