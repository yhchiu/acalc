# 製作安裝檔與壓縮檔

[acalc](../README.zh-TW.md) · [English](packaging.md)

請在專案根目錄執行腳本，並使用 Python 3.11 以上版本。腳本會從 [Cargo.toml](../Cargo.toml) 讀取版本號。

## Linux 與 Windows

在 x86-64 Linux 上先[編譯所需平台的可攜版](building.zh-TW.md)，再安裝封裝工具，執行對應的腳本。

```sh
sudo apt-get install nsis dpkg rpm desktop-file-utils
./scripts/package-linux.sh
./scripts/package-windows.sh
```

- Linux 腳本會解開可攜版壓縮檔，加入應用程式選單項目與圖示，產生 `dist/acalc-linux-amd64.deb` 和 `dist/acalc-linux-x86_64.rpm`。
- Windows 腳本以 NSIS 將可攜版 EXE 封裝成 `dist/acalc-windows-x86_64-setup.exe`，並檢查安裝程式匯入的函式與 DLL 是否相容於 Windows 7。

## macOS Universal 2

在 Mac 上安裝 Xcode 命令列工具，並透過 rustup 安裝 Rust，再執行下列指令。

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
./scripts/package-macos.sh
```

腳本會為兩種架構編譯適用於 macOS 11.0 以上版本的程式，再用 `lipo` 合併並簽署 App。DMG 和可攜版 `.app.zip` 位於 `dist/macos/`。

預設使用臨時簽署（ad hoc）。若要使用 Developer ID，請將 `MACOS_SIGN_IDENTITY` 設為鑰匙圈中的 Developer ID Application 身分。若要把 App 與 DMG 送交 Apple 公證，再將 `MACOS_NOTARY_PROFILE` 設為現有的 notarytool 鑰匙圈設定檔名稱。腳本會等待公證完成、附加票證、執行 Gatekeeper 檢查，並用已附票證的 App 重新打包 ZIP。請勿在 pull request 建置環境提供簽署憑證。

[測試安裝檔](testing.zh-TW.md) · [準備發行](releasing.zh-TW.md)
