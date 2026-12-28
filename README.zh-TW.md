# <img src="assets/acalc.png" width="40" height="40" alt=""> acalc

[English](README.md) · 繁體中文

acalc 是適用於 Windows、Linux 和 macOS 的原生桌面計算機，沿用 Windows 7 小算盤的模式與快捷鍵。

## 特色

- 以分數精確運算，`0.1 + 0.2` 得到 `0.3`，`1 ÷ 3 × 3` 也能得到 `1`。
- 提供四種運算模式，支援日常加減乘除，也能逐位編輯 64 位元整數。
- 在按鍵區旁查看歷程記錄、換算單位或計算日期差。
- 可選擇字型，並分別調整按鍵文字和結果的大小。

![標準模式顯示 0.1 + 0.2 = 0.3，並展開檢視選單](docs/images/view-menu.zh-TW.png)

## 介面語言

初次啟動會跟隨系統，找不到支援的語言時使用英文。從 **檢視 → 語言 / Language** 選擇 English、繁體中文、简体中文、日本語或 한국어。若不熟悉目前的語言，請打開最左邊的選單，找到 **Language**，選 **繁體中文** 或第一項 **跟隨系統**。窄視窗請先開啟 **選單**。

切換會立即生效並儲存偏好，計算可以接著做。五語介面和所需字型都能離線使用。詳見[語言設定與輸入格式](docs/appearance.zh-TW.md)。

## 安裝

建議從 **[GitHub Releases 下載最新版本](https://github.com/yhchiu/acalc/releases/latest)**，在 **Assets** 選擇適合的檔案。請將下列指令中的 `VERSION` 換成下載的版本號。

| 平台 | 安裝方式 | 免安裝版 |
|---|---|---|
| Windows x64 | 執行檔名以 `-setup.exe` 結尾的安裝程式。 | 直接執行另一個 `.exe`。 |
| macOS（Apple 晶片或 Intel） | 開啟 `.dmg`，將 acalc 拖到「應用程式」。 | 解開 `.app.zip`，開啟 `acalc.app`。 |
| Debian / Ubuntu | `sudo apt install ./acalc-VERSION-linux-amd64.deb` | 解開 x86-64 的 `.tar.gz`，執行 `./acalc`。 |
| Fedora / RHEL | `sudo dnf install ./acalc-VERSION-linux-x86_64.rpm` | 使用同一份 Linux 壓縮檔。 |

Windows 版未簽署，可能出現 SmartScreen 警告。macOS 版採臨時簽署，未經 Apple 公證，Gatekeeper 可能會阻擋開啟。

[系統需求、校驗碼與更新](docs/installation.zh-TW.md) · [自行編譯](docs/building.zh-TW.md)

## 使用方法

點選按鍵，或用鍵盤輸入算式後按 `Enter`。從 **檢視** 選單或用快捷鍵切換模式。試著在前兩種模式輸入 `2 + 3 * 4`，比較運算順序。

| 快捷鍵 | 模式 | 操作範例 |
|---|---|---|
| `Alt+1` | Standard（標準） | 從左到右計算，得到 `20`。 |
| `Alt+2` | Scientific（科學） | 先乘除後加減，得到 `14`。 |
| `Alt+3` | Programmer（程式設計師） | 在 **Dec** 輸入 `42`，切到 **Hex** 就會顯示 `2A`。 |
| `Alt+4` | Statistics（統計） | 每筆輸入後按 **新增**，下一筆前按 **CE**。最後按 **avg** 求平均值。 |

在 Windows、macOS 或 Linux（X11）上，勾選 **檢視 → 保持在最上層**，切換到其他視窗時仍能看見小算盤。

點一下數字顯示區的任意位置即可複製數值。若想在按下 `=` 或 `Enter` 後直接貼上結果，請勾選 **編輯 → 計算完成後自動複製**。

勾選 **編輯 → 按鍵音**，點選計算機按鍵或用鍵盤輸入算式時就會發出短促的按鍵聲。

按 `Ctrl+H` 開啟歷程記錄，點選先前的結果即可再次使用。按 `Ctrl+U` 換算單位，按 `Ctrl+E` 計算日期差，按 `Ctrl+F4` 關閉側欄。macOS 可用 Command 代替 Ctrl、Option 代替 Alt。

[運算模式](docs/modes.zh-TW.md) · [側欄與工作表](docs/panels.zh-TW.md) · [快捷鍵](docs/shortcuts.zh-TW.md) · [外觀設定](docs/appearance.zh-TW.md) · [繪圖方式](docs/rendering.zh-TW.md)

## 授權

Copyright (C) Yu-Hsiung Chiu

[GNU GPL 授權（僅第 3 版）](LICENSE)

---

[測試](docs/testing.zh-TW.md) · [封裝](docs/packaging.zh-TW.md) · [發布版本](docs/releasing.zh-TW.md) · [內建字型](docs/fonts.zh-TW.md)
