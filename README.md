<p align="center">
  <img src="assets/tree/sprite_07_200x310.png" alt="Green Christmas Tree" width="160">
</p>

<h1 align="center">Christmas Widgets — Rust</h1>

<p align="center">
  Lightweight native Windows desktop widgets recreated in Rust from classic Delphi originals.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-2b2b2b?style=flat&logo=rust&logoColor=DEA584" alt="Rust">
  <img src="https://img.shields.io/badge/Win32_API-2b2b2b?style=flat&logo=windows&logoColor=0078D4" alt="Win32 API">
  <img src="https://img.shields.io/badge/DPI-PerMonitorV2-2b2b2b?style=flat" alt="PerMonitorV2">
  <img src="https://img.shields.io/badge/NSIS-Installer-2b2b2b?style=flat" alt="NSIS">
  <img src="https://img.shields.io/badge/GitHub_Actions-2b2b2b?style=flat&logo=githubactions&logoColor=2088FF" alt="GitHub Actions">
  <img src="https://img.shields.io/badge/License-MIT-2b2b2b?style=flat" alt="MIT License">
</p>

---

## What's inside

- **Green Christmas Tree** (`green-christmas-tree.exe`): Borderless layered PNG tree (`200×310`) with an 8-frame animated garland, 150 falling twinkling stars, smooth drag, opacity (`0%`–`90%`), always-on-top, system tray menu, and HKCU persistence.
- **Cursor Snowflakes** (`cursor-snowflakes.exe`): Click-through multi-monitor overlay (`SM_*VIRTUALSCREEN`) that spawns snowflakes around the cursor (`GetCursorPos`), renders a holiday countdown (`Christmas`, `New Year`, `Julian`), and exposes speed, opacity, and tray controls.
- **NSIS Installer** (`christmas-widgets-setup.exe`): Per-user installer with component checkboxes (`Green Christmas Tree`, `Cursor Snowflakes`, `Desktop Shortcuts`, `Start with Windows`), Per-Monitor V2 DPI manifest, and uninstaller.

## Stack

| Layer     | Choice                                                                 |
| --------- | ---------------------------------------------------------------------- |
| Language  | Rust (`edition = "2021"`, `windows_subsystem = "windows"`)             |
| Win32     | `windows-sys` (`UpdateLayeredWindow`, `Shell_NotifyIconW`, `Reg*`)     |
| Graphics  | `png` crate decoded to premultiplied BGRA DIB sections                 |
| DPI       | `SetProcessDpiAwarenessContext(PER_MONITOR_AWARE_V2)`                  |
| Packaging | NSIS 3 (`MUI2`, `Unicode True`, `ManifestDPIAwareness PerMonitorV2`)   |
| CI / CD   | GitHub Actions (`windows-latest` build + automated `v*` tag releases)  |

## Structure

```text
crates/widget-core           — shared Win32 layered renderer, PNG loader, DPI, tray, menu, registry
crates/green-christmas-tree  — desktop Christmas tree widget
crates/cursor-snowflakes     — multi-monitor cursor snowflakes & countdown overlay
assets/                      — extracted PNG sprites and multi-resolution .ico files
installer/                   — NSIS installer script and icon
.github/workflows/           — CI build and tag-based GitHub Release workflows
```

## Getting started

```powershell
cargo build --release
& "C:\Program Files (x86)\NSIS\makensis.exe" installer\christmas-widgets.nsi
```

Outputs land in `target\release\*.exe` and `installer\christmas-widgets-setup.exe`.

## Commands

| Command                                                                  | What it does                         |
| ------------------------------------------------------------------------ | ------------------------------------ |
| `cargo check --workspace`                                                | Type-check all crates                |
| `cargo build --release --workspace`                                      | Build optimized Windows binaries     |
| `& "C:\Program Files (x86)\NSIS\makensis.exe" installer\christmas-widgets.nsi` | Build `christmas-widgets-setup.exe` |

## Releases

Pushing a `v*` tag (for example `git tag v0.1.1; git push origin v0.1.1`) triggers [release.yml](.github/workflows/release.yml) and attaches `green-christmas-tree.exe`, `cursor-snowflakes.exe`, and `christmas-widgets-setup.exe` to a new GitHub Release.

## License

[MIT License](./LICENSE) — Copyright © 2026 Andrii Lytvyn.
