# 自行編譯

[acalc](../README.zh-TW.md) · [English](building.md)

安裝含 Cargo 的 Rust 穩定版。[Cargo.toml](../Cargo.toml) 指定的最低版本是 Rust 1.85，CI 使用最新穩定版。以下指令都在專案根目錄執行。

## 在本機編譯

- **Windows** 使用 MSVC 時，請安裝 Visual Studio C++ 建置工具與 Windows SDK。嵌入圖示時，MSVC 會用到 `rc.exe`，MinGW 則使用 `windres`。
- **macOS** 執行 `xcode-select --install` 安裝 Xcode 命令列工具。
- **Linux** 需要 C 編譯工具與視窗系統函式庫。Debian 或 Ubuntu 可執行下列指令。

```sh
sudo apt-get install build-essential pkg-config libglib2.0-dev-bin libx11-dev \
  libxcb1-dev libxkbcommon-dev libxkbcommon-x11-dev \
  libgl1-mesa-dev libegl1-mesa-dev libwayland-dev
```

上述三個平台都能用以下指令編譯並啟動 acalc。

```sh
cargo build --release --locked
cargo run --release --locked
```

執行檔位於 `target/release/acalc`，Windows 則是 `target/release/acalc.exe`。開發時可用 `cargo run --locked` 加快編譯。Linux 本機版會連結建置環境的 glibc。Rust 穩定版編譯的 Windows 程式需 Windows 10、Server 2016 或更新版本。

## Linux 可攜版

在 Linux 安裝 Zig 0.17.1 和 GNU binutils，並確認 PATH 能找到它們。腳本會提示如何安裝缺少的工具。

```sh
rustup target add x86_64-unknown-linux-gnu
cargo install cargo-zigbuild --version 0.25.0 --locked
./scripts/build-linux-glibc227.sh
```

此版本以 x86-64、glibc 2.27 為目標。若有 `objdump`，腳本會檢查符號版本與桌面函式庫相依性，最後將 `target/x86_64-unknown-linux-gnu/release/acalc` 封裝為 `dist/acalc-linux-x86_64-glibc227.tar.gz`。

## Windows 可攜版

若要支援 Windows 7 SP1 以上版本，請在 Linux 交叉編譯。以下使用 Debian 或 Ubuntu 套件。

```sh
sudo apt-get install gcc-mingw-w64-x86-64 binutils-mingw-w64-x86-64
rustup toolchain install nightly-2026-12-18 --profile minimal --component rust-src
./scripts/build-windows.sh
```

腳本會為 `x86_64-win7-windows-gnu` 重新編譯標準函式庫，檢查匯入的 DLL 與函式是否相容於 Windows 7，再把執行檔複製到 `dist/acalc-windows-x86_64.exe`。

[製作 macOS Universal 2 與各平台安裝檔](packaging.zh-TW.md) · [執行測試](testing.zh-TW.md)
