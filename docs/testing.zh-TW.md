# 測試 acalc

[acalc](../README.zh-TW.md) · [English](testing.md)

安裝[編譯所需工具](building.zh-TW.md)後，在專案根目錄執行 `cargo test --locked`，測試計算功能、版面與繪圖。Windows 也會實際啟動程式。

下列桌面測試會送出按鍵並改寫剪貼簿。測試會確認視窗在十秒內出現、輸入 `12+30=` 後複製到 `42`，以及切換至程式設計師模式後顯示 `0`。也會檢查按鍵、位元列、64 位元結果複製、外觀設定保存，以及程式能否在五秒內正常關閉。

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

## Windows

請使用測試專用的桌面工作階段，保持螢幕解鎖，並選用美式鍵盤配置。將[可攜版執行檔](building.zh-TW.md)放入 `dist/`，再用 PowerShell 執行下列指令。

```powershell
$env:ACALC_TEST_BINARY = (Resolve-Path dist/acalc-windows-x86_64.exe).Path
$env:ACALC_SCREENSHOTS = "target/gui-screenshots/windows"
cargo test --locked --test gui -- --include-ignored --test-threads=1
```

若要驗證安裝程式，請一併將[安裝檔](packaging.zh-TW.md)放入 `dist/`，用全新的測試帳號執行 `./tests/packaging/windows.ps1`，檢查版本資訊、無人值守安裝、重新安裝、啟動與移除。

## macOS

[製作兩種發行檔](packaging.zh-TW.md)後，登入圖形桌面並執行 `./tests/packaging/macos.sh`。測試會以唯讀方式掛載 DMG，比對其中的 App 與 ZIP 解壓縮後的版本，檢查架構與簽章，再使用臨時偏好設定，以主機架構分別啟動並關閉兩份 App。

## 測試失敗時的截圖

PNG 截圖會存入 `ACALC_SCREENSHOTS` 指定的目錄。測試失敗時，GitHub Actions 會將可用的圖片保留七天，產物名稱為 `windows-startup-failure`、`gui-failure-windows`、`gui-failure-x11` 或 `gui-failure-wayland`。
