# 測試 acalc

[acalc](../README.zh-TW.md) · [English](testing.md)

安裝[編譯所需工具](building.zh-TW.md)後，在專案根目錄執行 `cargo test --locked`，測試計算功能、版面與繪圖。Windows 也會實際啟動程式。

下列桌面測試會送出按鍵並改寫剪貼簿。測試會確認視窗在十秒內出現、輸入 `12+30=` 後複製到 `42`，以及切換至程式設計師模式後顯示 `0`。也會檢查按鍵、位元列、64 位元結果複製、外觀設定保存，以及程式能否在五秒內正常關閉。

[字典與字型檢查](fonts.zh-TW.md)涵蓋五語、兩種字型、所有模式、側欄及 20 個有方向的切換。桌面測試依 PID 尋窗，另核對原生標題，要求十秒內取得有按鍵內容的畫面。在 `12+` 和 `30=` 之間選日文、重設縮放，確認置頂設定仍保留，且按下等號後自動複製 `42`，之後重啟核對語言。另測四行舊檔維持原樣、無設定檔及五個手動偏好。

在 Windows、macOS 或有視窗管理員的 X11 桌面，讓小算盤與另一個一般視窗重疊。勾選 **檢視 → 保持在最上層**，切到另一個視窗輸入文字，確認小算盤仍在前方，重開小算盤後也一樣。取消勾選後，切到另一個視窗應能蓋住小算盤。原生 Wayland 應隱藏這個選項，並保留已儲存的偏好。

## Linux

先[編譯 Linux 可攜版](building.zh-TW.md)，再以一般使用者身分執行測試。腳本會建立獨立的 Xvfb 或無螢幕 Sway 工作階段，各自使用獨立剪貼簿。Sway 測試會停用 Xwayland。

```sh
sudo apt-get install xvfb xauth xdotool xclip libxkbcommon-x11-0 \
  sway grim wtype wl-clipboard libwayland-cursor0
tar -xzf dist/acalc-linux-x86_64-glibc227.tar.gz -C dist acalc
(
  set -e
  export ACALC_TEST_BINARY="$PWD/dist/acalc"
  cargo test --locked --test gui --no-run
  for desktop in x11 wayland; do
    ACALC_SCREENSHOTS="target/gui-screenshots/$desktop" \
      ./scripts/with-linux-display.sh "$desktop" \
      cargo test --locked --test gui -- --include-ignored --test-threads=1
  done
  ACALC_TEST_SMALL_SCREEN=1 ACALC_SCREENSHOTS=target/gui-screenshots/small \
    ./scripts/with-linux-display.sh x11 \
    cargo test --locked --test gui -- --include-ignored --test-threads=1
  ./scripts/with-linux-display.sh x11 \
    cargo test --locked --bin acalc -- --ignored isolated_manager
)
```

兩種顯示環境都會測試重新啟動後是否套用 KDE 設定。X11 另測試 512 × 384 桌面的縮放行為，以及能否讀取臨時 XSettings 管理程式提供的設定。

完成[封裝](packaging.zh-TW.md)後，在安裝了 dpkg 和 RPM 的環境執行 `./tests/packaging/linux.sh`。測試會在臨時根目錄中安裝套件、比對檔案、透過 Xvfb 啟動程式，最後移除套件。測試使用主機函式庫，略過相依套件解析。

測 OpenGL 時請安裝 Mesa 並確認追蹤輸出有 `ACALC_RENDERER=opengl`。效能量測採預設 CPU、Xvfb 1280 × 900、比例 1、桌面與選單字級 14。測無系統字型環境時，可將 `FONTCONFIG_FILE` 指向內容為 `<fontconfig></fontconfig>` 的暫存檔，確認 `fc-list` 無輸出。

```sh
export ACALC_TEST_BINARY="$PWD/dist/acalc"
ACALC_TEST_RENDERER=opengl ACALC_TRACE_STARTUP=1 \
  ./scripts/with-linux-display.sh x11 cargo test --locked --test gui \
  release_switch_during_calculation -- --ignored --nocapture
ACALC_MEASURE=final ACALC_TRACE_STARTUP=1 \
  ./scripts/with-linux-display.sh x11 cargo test --locked --test gui \
  metrics:: -- --ignored --test-threads=1 --nocapture
```

比較舊版時，讓同一套測試的 `ACALC_TEST_BINARY` 指向舊程式並設定 `ACALC_MEASURE=baseline`。舊版只測啟動與縮放。樣本條件和結果見[量測報告](reports/20261221_localization-validation.md)。

## Windows

請使用測試專用的桌面工作階段，保持螢幕解鎖，並選用美式鍵盤配置。將[可攜版執行檔](building.zh-TW.md)放入 `dist/`，再用 PowerShell 執行下列指令。

```powershell
$env:ACALC_TEST_BINARY = (Resolve-Path dist/acalc-windows-x86_64.exe).Path
$env:ACALC_SCREENSHOTS = "target/gui-screenshots/windows"
cargo test --locked --test gui -- --include-ignored --test-threads=1
```

若已知顯示語言，請在測試前將 `$env:ACALC_TEST_SYSTEM_LANGUAGE` 設為預期代碼，例如日文桌面填 `'ja'`。這只設定預期值，不會覆寫程式的偏好。未指定時自動模式接受五種標題之一。手動模式一律比對完整標題。

若要驗證安裝程式，請一併將[安裝檔](packaging.zh-TW.md)放入 `dist/`，用全新的測試帳號執行 `./tests/packaging/windows.ps1`，檢查版本資訊、無人值守安裝、重新安裝、啟動與移除。

## macOS

[製作兩種發行檔](packaging.zh-TW.md)後，登入圖形桌面並執行 `./tests/packaging/macos.sh`。測試會以唯讀方式掛載 DMG，比對其中的 App 與 ZIP 解壓縮後的版本，檢查架構與簽章，再使用臨時偏好設定，以主機架構分別啟動並關閉兩份 App。

腳本分別檢查兩個架構的字型和授權，核對無設定檔與五種手動偏好的第一幀。另請在隔離帳號中，從 Finder 開啟兩種 App 並直接執行 `Contents/MacOS` 下的程式。比對系統偏好順序與標題，計算途中切換語言，結束後重開並選回 **跟隨系統**。標題列字形和內嵌介面分開驗證。

## 測試失敗時的截圖

PNG 截圖會存入 `ACALC_SCREENSHOTS` 指定的目錄。失敗檔名包含測試、語言與步驟。Windows 會略過無法辨識的畫面，避免誤存桌面。測試失敗時，GitHub Actions 會將可用的圖片保留七天，產物名稱為 `windows-startup-failure`、`gui-failure-windows`、`gui-failure-x11` 或 `gui-failure-wayland`。
