<div align="center">

# OpenShotter

**A lightweight, open-source screenshot utility for Windows, written in Rust.**

[![Windows build](https://github.com/roxas458/OpenShotter/actions/workflows/windows.yml/badge.svg)](https://github.com/roxas458/OpenShotter/actions/workflows/windows.yml)
[![Release](https://img.shields.io/github/v/release/roxas458/OpenShotter?include_prereleases)](https://github.com/roxas458/OpenShotter/releases)
[![Downloads](https://img.shields.io/github/downloads/roxas458/OpenShotter/total)
![Latest release](https://img.shields.io/github/release-date/roxas458/OpenShotter)](https://github.com/roxas458/OpenShotter/releases)
![Rust](https://img.shields.io/badge/language-Rust-orange)
![Platform](https://img.shields.io/badge/platform-Windows%20x64-blue)
![License](https://img.shields.io/badge/license-MIT-green)

[**Download OpenShotter 0.1.4**](https://github.com/roxas458/OpenShotter/releases/tag/v0.1.4) · [Changelog](CHANGELOG.md) · [Report an issue](https://github.com/roxas458/OpenShotter/issues)

</div>

## Download

**Latest version: 0.1.4 — Windows 10/11 (64-bit)**

| Download | Description |
| --- | --- |
| [**Windows Installer (.exe)**](https://github.com/roxas458/OpenShotter/releases/download/v0.1.3/OpenShotter-Setup-0.1.4-Windows-x64.exe) | Standard installation with shortcuts, optional startup and uninstaller. |
| [**Portable Edition (.zip)**](https://github.com/roxas458/OpenShotter/releases/download/v0.1.3/OpenShotter-Portable-0.1.4-Windows-x64.zip) | Extract and run `openshotter.exe`. No installation required. |

[All releases](https://github.com/roxas458/OpenShotter/releases) · [Release notes](CHANGELOG.md)

The installer requires administrator permission. Startup is optional and disabled by default. Windows may display a SmartScreen warning for unsigned executables.

## What's new in 0.1.4

- Event-driven system tray processing with no periodic idle polling.
- Improved native Windows runtime and child-process handling.
- Safer memory allocation and screenshot buffer management.
- More reliable PNG export and error handling.
- Improved multi-monitor capture and selection stability.
- Additional regression and reliability fixes.

See the [0.1.4 release notes](https://github.com/roxas458/OpenShotter/releases/tag/v0.1.4) and [full changelog](CHANGELOG.md).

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

## Performance

OpenShotter uses a lightweight tray runtime, sequential monitor capture and background PNG encoding. Capture resources are isolated in a separate process. See [BUILD.md](BUILD.md) for profiling instructions; measured performance depends on hardware and monitor configuration.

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

The Windows workflow can be started manually from GitHub Actions. Pushing a version tag such as `v0.1.4` runs tests, builds the executable, creates both distribution packages and publishes them as GitHub Release assets.

## Contributing

Bug reports, suggestions and pull requests are welcome. Include your Windows version, monitor layout and display scaling when reporting capture issues.

## License

MIT. OpenShotter is an independent project and is not affiliated with Lightshot.
