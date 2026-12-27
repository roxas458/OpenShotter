# Changelog

## 0.1.4 — Stable Release

- Prevent duplicate tray and capture instances using Windows mutexes.
- Prevent multiple settings dialogs from the tray.
- Restrict selection to the primary mouse button and disable editing during export.
- Avoid an extra full-frame allocation on single-monitor capture.
- Reject inconsistent monitor dimensions instead of silently producing incomplete screenshots.
- Correct CPU profiling units and report system-wide CPU percentage separately.
- Remove deselected installer shortcuts during upgrades and include the license.

- Protect settings writes with temporary-file replacement and a separate instance guard.
- Reject empty PNG exports and add PNG roundtrip, collision and settings parsing tests.
- Prevent window close requests during an active export.

- Replace periodic tray polling with a blocking Windows message loop.
- Recheck child process state on each launch request and report query failures.
- Bound overlay positioning retries and reject invalid viewport geometry.
- Avoid texture allocation when the capture is cancelled before rendering.

- Fix hotkey guard creation when registration fails, preventing unintended unregistration.
- Validate release tag against package version before publishing.

- Reject non-finite selection geometry and clamp pixel bounds to the image.
- Reject empty clipboard images and invalid overlay coordinates.
- Release stale child handles before attempting a new launch.
- Require explicit process selection when profiling multiple instances.

- Handle allocation failures for composite desktop and preview buffers.
- Handle export worker creation failure without panicking.
- Flush PNG file data to storage before reporting success.

- Report capture window initialization failures in the Windows GUI.
- Handle selected-region allocation failures without aborting.
- Prioritize cancellation over export shortcuts in the same frame.

- Wake the native tray message loop explicitly when menu events arrive.
- Avoid starting exports after an OS window-close request.
- Truncate long status labels with a tooltip and use nearest-neighbor screenshot preview filtering.

Windows x64 build and packaging passed. Interactive runtime testing completed by the maintainer.

## 0.1.3 — Windows distribution and performance

- Windows x64 installer and portable ZIP packaging.
- Embedded application icon and installer icon.
- Optional startup and desktop shortcuts.
- Sequential monitor capture and reduced temporary texture allocations.
- Background PNG saving and clipboard processing.
- Runtime profiling script and manual validation instructions.
- Manual and version-tag release builds with concurrency control.

Windows CI compilation and packaging passed. Interactive installer, uninstall, DPI and performance validation remain pending.

## 0.1.2

- Automatic PNG filenames and configurable screenshot folder.
- Direct saving without a blocking file dialog.

## 0.1.1

- System tray and global Print Screen shortcut.

## 0.1.0

- Desktop region capture, PNG export and clipboard copying.
