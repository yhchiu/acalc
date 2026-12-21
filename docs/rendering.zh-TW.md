# 繪圖方式與啟動診斷

[acalc](../README.zh-TW.md) · [English](rendering.md)

Windows 和 Linux 預設透過 GDI、X11 或原生 Wayland 使用 CPU 繪圖。視窗較大或螢幕縮放倍率較高時，可試用 OpenGL 2.0 以上版本。所有計算都由 CPU 處理。

## 選擇繪圖方式

在 Linux 上，可用下列指令讓解壓縮後的程式只在這次啟動時使用 OpenGL。

```sh
ACALC_RENDERER=opengl ./acalc
```

在 Windows 可攜版執行檔所在的資料夾開啟命令提示字元，將 `1.1.0` 換成下載的版本號。

```bat
set "ACALC_RENDERER=opengl"
acalc-1.1.0-windows-x86_64.exe
set "ACALC_RENDERER="
```

設定 `ACALC_RENDERER=software` 可指定使用 CPU 繪圖。無法辨識的設定值會套用平台預設值。若 Windows 或 Linux 上的 OpenGL 初始化失敗，acalc 會改用軟體繪圖重新啟動一次。

macOS 預設使用 OpenGL。若要啟用軟體繪圖選項與自動切換功能，請[自行編譯](building.zh-TW.md)，建置指令為 `cargo build --release --locked --features software-render`。

## 啟動診斷

啟動前設定 `ACALC_TRACE_STARTUP=1`，即可將診斷資訊輸出至標準錯誤串流。

| 欄位 | 意義 |
|---|---|
| `ACALC_RENDERER` | 實際使用的繪圖方式（`software` 或 `opengl`） |
| `ACALC_TEXT_GENERAL`、`ACALC_TEXT_MENU` | 介面縮放前的一般與選單邏輯字級 |
| `ACALC_CONTEXT_MS` | 從啟動到介面環境準備完成的毫秒數 |
| `ACALC_FIRST_FRAME_MS` | 從啟動到開始建立第一個畫面的毫秒數 |
