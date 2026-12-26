<div align="center">

# OpenShotter

**A lightweight, open-source screenshot utility for Windows, written in Rust.**

[![Windows build](https://github.com/roxas458/OpenShotter/actions/workflows/windows.yml/badge.svg)](https://github.com/roxas458/OpenShotter/actions/workflows/windows.yml)
![Version](https://img.shields.io/badge/version-0.1.3-blue)
![Rust](https://img.shields.io/badge/language-Rust-orange)
![Platform](https://img.shields.io/badge/platform-Windows%20x64-blue)
![License](https://img.shields.io/badge/license-MIT-green)

[Releases](https://github.com/roxas458/OpenShotter/releases) · [Report an issue](https://github.com/roxas458/OpenShotter/issues)

</div>

## About

OpenShotter is a free, open-source screenshot utility for Windows. Capture a region of your desktop, save it as PNG or copy it to the clipboard. It runs from the system tray and supports a global Print Screen shortcut.

## Features

- Region capture with a dimmed desktop overlay
- Multi-monitor desktop capture
- PNG export and clipboard copying
- Global Print Screen hotkey and system tray
- Configurable screenshot destination
- Optional Windows startup through the installer
- Lightweight native Windows executable written in Rust

## Download

Open [GitHub Releases](https://github.com/roxas458/OpenShotter/releases) and download one of the Windows x64 packages:

| Package | Description |
| --- | --- |
| **OpenShotter-Setup** | Installer for Program Files, Start Menu shortcuts, optional desktop shortcut, uninstaller and optional startup task |
| **OpenShotter-Portable** | ZIP package; extract it and run `openshotter.exe` without installation |

The installer asks for administrator permission to install under Program Files. Startup is opt-in and disabled by default.

## Usage

1. Install OpenShotter or extract the portable ZIP.
2. Launch `openshotter.exe`. The app appears in the Windows system tray.
3. Press **Print Screen** or choose **Take screenshot** from the tray menu.
4. Drag to select a region.
5. Press **Ctrl + S** to save PNG or **Ctrl + C** to copy it.
6. Press **Esc** to close the capture overlay.

Screenshots are saved to the Pictures\OpenShotter folder by default. Change the destination from the tray menu.

| Shortcut | Action |
| --- | --- |
| Print Screen | Start a screenshot |
| Ctrl + S | Save PNG |
| Ctrl + C | Copy selection |
| Esc | Close capture |

## Build from source

Requirements: Windows 10/11 x64, stable Rust, Visual Studio C++ Build Tools and Windows SDK.

```powershell
git clone https://github.com/roxas458/OpenShotter.git
cd OpenShotter
.\scripts\create-icon.ps1
cargo test --target x86_64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
```

To create the installer, install Inno Setup 6 and run:

```powershell
iscc installer\OpenShotter.iss
```

See [BUILD.md](BUILD.md) for runtime validation and profiling instructions.

## Architecture

| Module | Responsibility |
| --- | --- |
| app | Capture UI and interaction |
| capture | Desktop image acquisition |
| selection | Region geometry and tests |
| overlay | Selection rendering |
| platform | Native Windows integration and DPI |
| clipboard | Clipboard image transfer |
| export | PNG saving |
| config | Screenshot folder settings |
| tray | Background runtime and global hotkey |

## Release process

The Windows workflow can be started manually from GitHub Actions. Pushing a version tag such as `v0.1.3` runs tests, builds the executable, creates both distribution packages and publishes them as GitHub Release assets.

## Contributing

Bug reports, suggestions and pull requests are welcome. Include your Windows version, monitor layout and display scaling when reporting capture issues.

## License

MIT. OpenShotter is an independent project and is not affiliated with Lightshot.
