<p align="center">
  <img src="assets/tree/sprite_07_200x310.png" alt="Christmas Widgets" width="120" />
</p>

<h1 align="center">christmas-widgets-rs</h1>

<p align="center">
  Festive desktop Christmas widgets for Windows 10/11 and macOS (Intel &amp; Apple Silicon).
  <br />
  <a href="https://github.com/nneeeooo/christmas-widgets-rs/releases/latest"><strong>Download</strong></a>
  ·
  <a href="https://nneeeooo.github.io/christmas-widgets-rs/">Website</a>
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

- **Green Christmas Tree** (`green-christmas-tree.exe`) - draggable desktop tree with an animated garland, falling twinkling stars, adjustable opacity, and always-on-top mode.
- **Cursor Snowflakes** (`cursor-snowflakes.exe`) - snowflakes following your cursor across all monitors, holiday countdown (Christmas, New Year, Julian), and speed/opacity controls.
- **Windows Installer** (`christmas-widgets-setup.exe`) - choose which widgets to install and optionally start them with Windows.

## Highlights

- **Lightweight & standalone:** Fast native apps with no extra runtimes required.
- **Multi-monitor ready:** Smooth across multiple displays while keeping your taskbars visible.
- **Easy controls:** Right-click or use the system tray icon to toggle effects, opacity, startup, or exit.

## Support

- **Supported OS:** Windows 10 &amp; Windows 11 (x64), macOS (Intel `x86_64` &amp; Apple Silicon `arm64`)
- **Bugs &amp; Feedback:** [GitHub Issues](https://github.com/nneeeooo/christmas-widgets-rs/issues)
- **More Work:** [andriilytvyn.pp.ua](https://andriilytvyn.pp.ua)

## Releases

Download `christmas-widgets-setup.exe`, portable Windows EXEs, or `christmas-widgets-macos-arm64.zip` / `christmas-widgets-macos-x86_64.zip` from [GitHub Releases](https://github.com/nneeeooo/christmas-widgets-rs/releases).

## Build

```powershell
cargo build --release
& "C:\Program Files (x86)\NSIS\makensis.exe" installer\christmas-widgets.nsi
```

## License

Code licensed under the [MIT License](./LICENSE).  
Original sprites and icons in `assets/` belong to their respective authors.
