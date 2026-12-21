# 五語介面驗證

## 改動前基準

acalc 1.0.0，程式碼 c053153。用 scripts/build-linux-glibc227.sh（Rust 1.100.1、Zig 0.17.1）及 scripts/build-windows.sh（nightly-2026-12-18）建置 x86_64 Release。Linux 執行檔 6,875,240 bytes，腳本產出的 tar.gz 3,174,332 bytes，最高 GLIBC_2.27。Windows 可攜版 4,566,016 bytes，通過 Windows 7 SP1 匯入檢查。

Linux Xvfb 1280×900，CPU，DPI 比例 1，桌面字級和選單均為 14，預設視窗、比例字型、各項倍率 100%。以 ACALC_MEASURE=1 執行 GUI 的 release_metrics，無設定檔。從啟動至首次取得通過鍵盤內容檢查的畫面，含尋窗和擷取成本，隔一秒讀 VmRSS。首筆 250.35 ms，12,556 KiB，未清系統快取，不能視為冷啟動。後續七筆中位數 57.18 ms（54.88–62.50），12,488 KiB（12,240–12,616）。舊版無語言選單。

舊版標題固定 Calculator，無設定檔使用預設外觀，四行檔只含 font、keys、result、zoom。計算與複製基準見 Session 的 clipboard_and_history_contract。程式設計師不新增歷史，召回時按所選進位制解析原字串。無效貼上後複製前值，除零後複製英文錯誤。
