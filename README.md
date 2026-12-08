<p align="center">
  <img src="assets/tree/sprite_07_200x310.png" alt="Christmas Widgets" width="120" />
</p>

<h1 align="center">christmas-widgets-rs</h1>

<p align="center">
  Native Windows desktop Christmas widgets recreated in Rust.
  <br />
  <a href="https://github.com/nneeeooo/christmas-widgets-rs/releases/latest"><strong>Download</strong></a>
  ·
  <a href="https://github.com/nneeeooo/christmas-widgets-rs/issues">Report Bug</a>
  ·
  <a href="./LICENSE">License</a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-2b2b2b?style=flat&logo=rust&logoColor=DEA584" alt="Rust">
  <img src="docs/win32-badge.svg" alt="Win32 API">
  <img src="https://img.shields.io/badge/NSIS_Installer-2b2b2b?style=flat&logo=nsis&logoColor=white" alt="NSIS Installer">
</p>

## Apps

Supports **Windows 10 & Windows 11 (x64)** with Per-Monitor V2 DPI scaling and multi-monitor support.

- **Green Christmas Tree** (`green-christmas-tree.exe`) — draggable layered tree, garland, 150 twinkling stars, opacity, always-on-top, tray menu.
- **Cursor Snowflakes** (`cursor-snowflakes.exe`) — click-through multi-monitor cursor snowflakes, holiday countdown, speed, opacity, tray menu.
- **NSIS Installer** (`christmas-widgets-setup.exe`) — component checkboxes, `Start with Windows` option, Per-Monitor V2 DPI manifest.

## Quick Start

```powershell
cargo build --release
& "C:\Program Files (x86)\NSIS\makensis.exe" installer\christmas-widgets.nsi
```

## Releases

Push a `v*` tag (`git tag v0.1.2; git push origin v0.1.2`) to build and publish a GitHub Release.  
Standalone `green-christmas-tree.exe` and `cursor-snowflakes.exe` release builds are portable (no installation required).

## License

Code licensed under the [MIT License](./LICENSE).  
Original sprites and icons in `assets/` belong to their respective authors.
