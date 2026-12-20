# 安裝、更新與移除 acalc

[acalc](../README.zh-TW.md) · [English](installation.md)

前往 [GitHub Releases](https://github.com/yhchiu/acalc/releases/latest) 的 **Assets** 清單選擇下載檔。各平台的安裝指令請見 [README](../README.zh-TW.md)。

## 系統需求

| 發行版本 | 最低系統需求 |
|---|---|
| Windows x64 | Windows 7 SP1 或 Windows Server 2008 R2 |
| Linux x86-64 | glibc 2.27，搭配 X11 或 Wayland 桌面 |
| macOS Universal 2 | macOS 11.0，搭配 Apple 晶片或 Intel x86-64 |

Windows 和 Linux 預設使用 CPU 繪圖。macOS 版和選用的 [OpenGL 繪圖模式](rendering.zh-TW.md)需要 OpenGL 2.0 以上版本。[自行編譯](building.zh-TW.md)的版本可能有不同的系統需求。

## 核對下載檔

從同一版的發行頁下載 `SHA256SUMS.txt`。在下載目錄中依平台執行下列指令，檔名請換成實際下載的檔案。比對清單中同檔名那一行的完整校驗碼。若不一致，請刪除該檔並重新下載。

| 平台 | 指令範例 |
|---|---|
| Windows (PowerShell) | `Get-FileHash -Algorithm SHA256 .\acalc-1.0.0-windows-x86_64-setup.exe` |
| Linux | `sha256sum acalc-1.0.0-linux-x86_64.tar.gz` |
| macOS | `shasum -a 256 acalc-1.0.0-macos-universal2.dmg` |

## 更新與移除

從 **Help → About Calculator** 查看已安裝的版本。更新或移除前請先關閉 acalc。使用者的[外觀設定](appearance.zh-TW.md)會保留。

- **Windows** 安裝程式會將 acalc 裝到目前使用者的 `%LOCALAPPDATA%\Programs\acalc`，加入「開始」功能表，並可選擇建立桌面捷徑。執行新版安裝程式即可更新。從「設定」或「控制台」解除安裝。
- **Linux** DEB 和 RPM 會安裝 `/usr/bin/acalc`、應用程式選單項目與圖示。安裝新版套件即可更新。移除時執行 `sudo apt remove acalc` 或 `sudo dnf remove acalc`。
- **macOS** 用新版取代原來的 `acalc.app` 即可更新。移除時將 App 移到垃圾桶。
- **Windows 與 Linux 免安裝版** 直接替換或刪除執行檔即可。
