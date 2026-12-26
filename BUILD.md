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

No CI workflow is required. These checks are pending until performed on Windows.
