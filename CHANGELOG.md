# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.0] - 2026-12-14

### Added
- **Desktop Typing Companion (Windows 10/11)**: Frameless per-pixel alpha layered window (`UpdateLayeredWindow`), `WS_EX_NOACTIVATE`, `WS_EX_TOOLWINDOW`, PerMonitorV2 DPI awareness, multi-monitor recovery, single-instance wake notification, reusable `DIBSection`, and idle dirty-checking.
- **Typing Engine & Physics**: 5-state mood machine (`Rest`, `Typing`, `Fast`, `Back`, `Enter`), 1.2s sliding CPS window with hysteresis, dynamic frame speed scaling, and 3-axis damped spring physics (`squash`, `tilt`, `lift`).
- **Multi-Character Support**: Up to 12 independent characters with per-instance skin, size, idle delay, always-on-top, position lock, and coordinates persisted atomically to `%APPDATA%\desk-mate\config.json`, plus non-overlapping spawn placement and tray bulk controls (`Show All`, `Hide All`, `Arrange All`).
- **Custom Skin System**: Automatic `skins/` discovery, PNG sequence and animated GIF decoding, lenient `skin.json` configuration, automatic intra-skin and tray icon fallbacks, template export, path traversal rejection, and `Arc`/`Weak` `SkinPool` resource sharing.
- **Embedded Default Skin**: 5 animated GIF moods (`rest`, `type`, `fast`, `back`, `enter`) trimmed uniformly to a shared bounding box for crisp scaling and zero jitter.
- **Built-in On-Demand GUI Skin Editor**: `egui`/`wgpu`/`winit` child process editor with drag-and-drop PNG/JPG/WebP/BMP/GIF import, gap-closing background removal (`close_gap` Chamfer distance barrier + geodesic outline expansion), live 120 ms debounced preview, Magic Wand region erase, Eraser/Restore brushes with radius cursor, uniform grid and auto connected-component slicers, bottom-center auto-trim & align, 48×48 thumbnail filmstrip, copy-between-actions, 25-step Undo/Redo (`Ctrl+Z`/`Ctrl+Y`), Clear Action / Clear All / Reset Frame, live spring preview, and atomic save with instant Hot Reload via IPC.
- **Bilingual UI (`en` / `ko`) & Friendly UX**: OS language auto-detection, live switching without restart, plain-language labels, and 300 ms hover tooltips for every editor control.
- **Privacy by Construction**: Zero network dependencies and immediate classification of global keyboard hook signals (`Enter`/`Backspace`/`Other`) without recording or transmitting typed text.
- **Repository Polish**: Bilingual READMEs with live GIF gallery, `docs/SKIN_GUIDE.md`, MIT license, CI/release GitHub Actions workflows, issue/PR templates, and `scripts/package.ps1`.
