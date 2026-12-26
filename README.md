<div align="center">

# OpenShotter

**A lightweight, open-source screenshot utility for Windows, written in Rust.**

[![Windows build](https://github.com/roxas458/OpenShotter/actions/workflows/windows.yml/badge.svg)](https://github.com/roxas458/OpenShotter/actions/workflows/windows.yml)
![Version](https://img.shields.io/badge/version-0.1.1-blue)
![Rust](https://img.shields.io/badge/language-Rust-orange)
![Platform](https://img.shields.io/badge/platform-Windows%20x64-blue)
![License](https://img.shields.io/badge/license-MIT-green)

[Download builds](https://github.com/roxas458/OpenShotter/actions) · [Report an issue](https://github.com/roxas458/OpenShotter/issues)

</div>

## About

OpenShotter is a free alternative to Lightshot focused on simple region capture, local image storage and a lightweight desktop experience. No account or cloud upload is required.

## Features

- Desktop capture and rectangular region selection
- Dimmed overlay with pixel dimensions
- PNG export and clipboard copying
- Multi-monitor capture and Windows DPI awareness (runtime validation ongoing)
- Global Print Screen shortcut and system tray integration in 0.1.1 (experimental)

## Getting started

1. Open [GitHub Actions](https://github.com/roxas458/OpenShotter/actions) and select a successful Windows x64 build.
2. Download its artifact, extract the ZIP and run `openshotter.exe`.
3. In 0.1.1, press Print Screen or use the tray menu to start capture.
4. Drag to select a region, then save or copy it.

The verified 0.1.0 build opens capture directly. The new tray runtime requires further testing. If Print Screen is already registered by another application, use the tray menu.

| Shortcut | Action |
| --- | --- |
| Print Screen | Start capture (0.1.1) |
| Ctrl + S | Save PNG |
| Ctrl + C | Copy image |
| Escape | Close capture |

## Build from source

Requirements: Windows 10/11 x64, stable Rust, Visual Studio C++ Build Tools and Windows SDK.

```powershell
git clone https://github.com/roxas458/OpenShotter.git
cd OpenShotter
cargo test
cargo build --release
```

Executable: `target/release/openshotter.exe`.

See [BUILD.md](BUILD.md) for additional build and validation instructions.

## Architecture

| Module | Responsibility |
| --- | --- |
| app | Capture UI and interaction |
| capture | Desktop image acquisition |
| selection | Region geometry and regression tests |
| overlay | Selection rendering |
| platform | Native Windows integration and DPI |
| clipboard | Image clipboard |
| export | PNG export |
| tray | Background runtime and global hotkey |

Built with Rust, egui/eframe, screenshots, arboard, rfd and Windows APIs.

## Roadmap

- [x] 0.1.0 — Region capture and PNG export
- [ ] 0.1.1 — Validate global hotkeys and system tray
- [ ] 0.2.0 — Annotation tools and screenshot editor
- [ ] Settings, optional startup and installer
- [ ] Performance and multi-monitor improvements

## Contributing

Bug reports, suggestions and pull requests are welcome. For capture issues, include your Windows version, monitor layout and display scaling.

## License

MIT. OpenShotter is an independent project and is not affiliated with Lightshot.
