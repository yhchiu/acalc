# Build from source

[acalc](../README.md) · [繁體中文](building.zh-TW.md)

Install stable Rust with Cargo. [Cargo.toml](../Cargo.toml) declares Rust 1.85 as the minimum. CI uses current stable. Run the commands from the repository root.

## Native build

- **Windows** — For MSVC, install Visual Studio C++ Build Tools and the Windows SDK. The icon needs `rc.exe` on MSVC or `windres` on MinGW.
- **macOS** — Install the Xcode Command Line Tools with `xcode-select --install`.
- **Linux** — Install a C toolchain and the window libraries. On Debian or Ubuntu, run the following command.

```sh
sudo apt-get install build-essential pkg-config libglib2.0-dev-bin libx11-dev \
  libxcb1-dev libxkbcommon-dev libxkbcommon-x11-dev \
  libgl1-mesa-dev libegl1-mesa-dev libwayland-dev
```

Build and launch acalc on any of the three platforms.

```sh
cargo build --release --locked
cargo run --release --locked
```

The executable is `target/release/acalc` or `target/release/acalc.exe` on Windows. Use `cargo run --locked` for a quicker debug build. A native Linux build links against the host glibc. Stable Rust builds for Windows target Windows 10 or Server 2016 and later.

## Portable Linux build

On Linux, put Zig 0.17.1 and GNU binutils on your PATH. The script prints setup instructions for missing tools.

```sh
rustup target add x86_64-unknown-linux-gnu
cargo install cargo-zigbuild --version 0.25.0 --locked
./scripts/build-linux-glibc227.sh
```

This targets x86-64 with glibc 2.27. When available, `objdump` checks the symbol versions and desktop library dependencies. The script packs `target/x86_64-unknown-linux-gnu/release/acalc` into `dist/acalc-linux-x86_64-glibc227.tar.gz`.

## Portable Windows build

Cross-compile on Linux for Windows 7 SP1 and later. These commands use Debian or Ubuntu packages.

```sh
sudo apt-get install gcc-mingw-w64-x86-64 binutils-mingw-w64-x86-64
rustup toolchain install nightly-2026-12-18 --profile minimal --component rust-src
./scripts/build-windows.sh
```

The script rebuilds the standard library for `x86_64-win7-windows-gnu` and checks imported DLLs and functions for Windows 7 compatibility. It copies the executable to `dist/acalc-windows-x86_64.exe`.

[Build macOS Universal 2 and installers](packaging.md) · [Run tests](testing.md)
