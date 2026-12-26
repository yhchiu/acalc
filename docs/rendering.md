# Rendering and startup diagnostics

[acalc](../README.md) · [繁體中文](rendering.zh-TW.md)

Windows and Linux draw on the CPU by default using GDI, X11 or native Wayland. You can try OpenGL 2.0 or later for large windows or high display scaling. Calculations always run on the CPU.

## Select a renderer

On Linux, run the extracted executable with OpenGL for one launch.

```sh
ACALC_RENDERER=opengl ./acalc
```

On Windows, open Command Prompt in the portable executable’s folder. Replace `1.1.2` with the downloaded version.

```bat
set "ACALC_RENDERER=opengl"
acalc-1.1.2-windows-x86_64.exe
set "ACALC_RENDERER="
```

Set `ACALC_RENDERER=software` to select CPU drawing. Unrecognized values use the platform default. If OpenGL initialization fails on Windows or Linux, acalc retries once in software mode.

macOS defaults to OpenGL. To enable the software option and fallback, [build from source](building.md) with `cargo build --release --locked --features software-render`.

## Startup diagnostics

Set `ACALC_TRACE_STARTUP=1` before launch to write diagnostics to standard error.

| Field | Meaning |
|---|---|
| `ACALC_RENDERER` | Active renderer (`software` or `opengl`) |
| `ACALC_TEXT_GENERAL`, `ACALC_TEXT_MENU` | Logical text sizes before interface zoom |
| `ACALC_CONTEXT_MS` | Milliseconds from startup until the UI context is ready |
| `ACALC_FIRST_FRAME_MS` | Milliseconds from startup until work on the first frame begins |
