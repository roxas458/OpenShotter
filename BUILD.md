# Manual Windows x64 build

Install stable Rust with the x86_64-pc-windows-msvc toolchain and Visual Studio Build Tools with Desktop development with C++ and Windows SDK.

From the repository root in PowerShell:

```powershell
rustup target add x86_64-pc-windows-msvc
cargo check --target x86_64-pc-windows-msvc
cargo test --target x86_64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
```

Executable: target/x86_64-pc-windows-msvc/release/openshotter.exe

## Manual acceptance checks

- Launch on Windows 10/11; verify the captured desktop matches the visible desktop.
- Select a region in both directions and compare displayed dimensions with the saved PNG.
- Verify Ctrl+S, Ctrl+C, Escape, cancellation and clipboard paste after closing.
- Repeat at 100%, 125%, 150% and 200% display scaling.
- Repeat with a secondary monitor left of and above the primary, and mixed scaling.
- Check selection across monitor boundaries and verify exact saved pixels.
- Record idle CPU and peak RAM for single and multiple monitors.

## Runtime profiling

Run the app in the system tray, then from PowerShell:

```powershell
.\scripts\profile-runtime.ps1 -Seconds 300
```

The report shows process Working Set and average CPU usage both per logical core and across the system. Close other OpenShotter instances first so the script measures the intended process.

## Additional 0.1.4 regression checks

- Launch the tray executable twice; only one tray instance should remain.
- Open settings repeatedly, change the destination, and verify it persists after restart.
- Verify right-button dragging does not select a region.
- Try Alt+F4 during a large PNG export; the window should remain until the operation completes.
- Save the same region repeatedly and verify no previous file is overwritten.
- Upgrade from 0.1.3 with optional shortcuts deselected; verify shortcut removal.

## Repeated capture / leak check

1. Record the tray process Working Set after a five-minute idle warm-up.
2. Trigger and close the capture window 30 times without saving.
3. Repeat 10 captures with PNG saving and 10 with clipboard copying.
4. Wait five minutes, then record Working Set again.
5. Compare post-warm-up values; allow normal allocator and Windows cache variation. A steadily increasing baseline requires investigation.

GPU memory is not measured by this PowerShell script. Inspect the process in Task Manager (GPU memory columns) or Windows Performance Recorder/Analyzer for a dedicated GPU-resource trace.

The automated Windows workflow runs compilation and Rust tests. Interactive capture, DPI, GPU lifetime and long-duration leak checks still require a real Windows desktop and must not be marked passed until performed there.

## Create Windows distribution packages

On Windows, generate the icon, build and test the x64 executable:

```powershell
.\scripts\create-icon.ps1
cargo test --target x86_64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
```

Install Inno Setup 6, then compile the installer:

```powershell
iscc installer\OpenShotter.iss
```

The CI workflow creates both the portable ZIP and Setup.exe. It publishes them to GitHub Releases when a `v*` tag is pushed; manual workflow runs upload them as workflow artifacts.
