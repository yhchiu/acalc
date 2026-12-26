# Install, update or remove acalc

[acalc](../README.md) · [繁體中文](installation.zh-TW.md)

Choose a file from the **Assets** list on [GitHub Releases](https://github.com/yhchiu/acalc/releases/latest). For installation commands, see the [README](../README.md).

## System requirements

| Release build | Minimum system |
|---|---|
| Windows x64 | Windows 7 SP1 or Windows Server 2008 R2 |
| Linux x86-64 | glibc 2.27 and an X11 or Wayland desktop |
| macOS Universal 2 | macOS 11.0 on Apple silicon or Intel x86-64 |

Windows and Linux draw on the CPU by default. macOS and the optional [OpenGL renderer](rendering.md) require OpenGL 2.0 or later. [Local builds](building.md) can have different system requirements.

## Verify a download

Download `SHA256SUMS.txt` from the same release. Run the command for your platform in the download directory, substituting your actual filename. Compare the full digest with the line for that file. If they differ, discard the file and download it again.

| Platform | Example |
|---|---|
| Windows (PowerShell) | `Get-FileHash -Algorithm SHA256 .\acalc-1.1.2-windows-x86_64-setup.exe` |
| Linux | `sha256sum acalc-1.1.2-linux-x86_64.tar.gz` |
| macOS | `shasum -a 256 acalc-1.1.2-macos-universal2.dmg` |

## Upgrades and removal

Check the installed version under **Help → About Calculator**. Close acalc before upgrading or removing it. [Appearance and language settings](appearance.md) remain in your user profile.

- **Windows** — Setup installs to `%LOCALAPPDATA%\Programs\acalc` for the current user, creates a Start menu entry and offers a desktop shortcut. Run the new installer to upgrade. Uninstall from Settings or Control Panel.
- **Linux** — DEB and RPM packages install `/usr/bin/acalc`, a desktop entry and an icon. Install the new package to upgrade. Remove it with `sudo apt remove acalc` or `sudo dnf remove acalc`.
- **macOS** — Replace `acalc.app` with the new copy to upgrade. To remove it, move the app to the Trash.
- **Portable Windows and Linux builds** — Replace or delete the executable.
