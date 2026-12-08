<p align="center">
  <img src="assets/tree/sprite_07_200x310.png" alt="Green Christmas Tree" width="160">
</p>

<h1 align="center">Christmas Widgets — Rust</h1>

<p align="center">
  Native Windows desktop Christmas widgets recreated in Rust.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-2b2b2b?style=flat&logo=rust&logoColor=DEA584" alt="Rust">
  <img src="docs/win32-badge.svg" alt="Win32 API">
  <img src="https://img.shields.io/badge/NSIS_Installer-2b2b2b?style=flat&logo=nsis&logoColor=white" alt="NSIS Installer">
</p>

---

## Apps

- **Green Christmas Tree** (`green-christmas-tree.exe`) — draggable desktop tree with garland, 150 twinkling stars, opacity, always-on-top, tray menu, and autostart.
- **Cursor Snowflakes** (`cursor-snowflakes.exe`) — click-through multi-monitor cursor snowflakes, holiday countdown (`Christmas`, `New Year`, `Julian`), speed, opacity, and tray menu.
- **Installer** (`christmas-widgets-setup.exe`) — NSIS installer with component checkboxes and `Start with Windows` option.

## Build

```powershell
cargo build --release
& "C:\Program Files (x86)\NSIS\makensis.exe" installer\christmas-widgets.nsi
```

Outputs: `target\release\*.exe` and `installer\christmas-widgets-setup.exe`.

## Releases

Push a `v*` tag (`git tag v0.1.2; git push origin v0.1.2`) to build and publish a GitHub Release automatically.

## License

Code: [MIT](./LICENSE) © 2026 Andrii Lytvyn.  
Original sprites and icons in `assets/` belong to their respective authors.
