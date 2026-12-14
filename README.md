<div align="center">

<img src="crates/desk-mate-skin/assets/default_skin/type.gif" alt="Desk Mate mascot typing" width="220" />

# Desk Mate

**A lightweight, privacy-first Windows desktop typing companion written in Rust.**  
Reacts to your typing in real time with spring physics, supports up to 12 characters, and ships with a built-in GUI skin editor.

![Platform](https://img.shields.io/badge/platform-Windows%2010%20%2F%2011-0078D6?logo=windows&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-2021%20Edition-DEA584?logo=rust&logoColor=black)
![License: MIT](https://img.shields.io/badge/license-MIT-2EA043)
![Privacy: Zero Network](https://img.shields.io/badge/network-0%20crates-6F42C1)
![i18n: EN / KO](https://img.shields.io/badge/UI-English%20%7C%20한국어-1F6FEB)

**English** | [한국어](README.ko.md)

</div>

---

## Live Animation Gallery

The embedded default skin includes 5 animated states trimmed to a shared bounding box for crisp scaling and zero jitter:

| Idle (`rest`) | Typing (`type`) | Fast (`fast`) | Backspace (`back`) | Enter (`enter`) |
| :---: | :---: | :---: | :---: | :---: |
| <img src="crates/desk-mate-skin/assets/default_skin/rest.gif" width="120" alt="Idle animation" /> | <img src="crates/desk-mate-skin/assets/default_skin/type.gif" width="120" alt="Typing animation" /> | <img src="crates/desk-mate-skin/assets/default_skin/fast.gif" width="120" alt="Fast typing animation" /> | <img src="crates/desk-mate-skin/assets/default_skin/back.gif" width="120" alt="Backspace animation" /> | <img src="crates/desk-mate-skin/assets/default_skin/enter.gif" width="120" alt="Enter animation" /> |
| Waiting for input | Normal typing speed | High CPS burst | Deleting text | Submitting input |

---

## Custom Skins & Multi-Character Showcase

Mix built-in animations, hand-drawn illustrations, and crisp pixel art on the same desktop — Desk Mate automatically balances visual sizes across different resolutions and keeps every character synced to your typing.

<div align="center">
  <img src="docs/assets/showcase_multi_character.gif" width="760" alt="Multi-character custom skin showcase: Default Robot, Mochi Pup, and Pixel Frog typing together" />
</div>

| Default Robot (Built-in) | Mochi Pup (Sample Skin) | Pixel Frog (Sample Skin) |
| :---: | :---: | :---: |
| Embedded animated GIF | Illustrated PNG (`autoFit`) | 32×32 Pixel Art (`pixelArt` + `autoFit`) |

> **Try it right now**: Download [`mochi_pup.zip`](examples/skins/mochi_pup.zip) or [`pixel_frog.zip`](examples/skins/pixel_frog.zip) from [`examples/skins/`](examples/skins/README.md) and **drag and drop the `.zip` straight onto a character** (or right-click → **Import Skin from ZIP...**). All showcase and sample assets are original MIT-licensed artwork.

---

## Turn Any Image or GIF into a Skin

Have your own drawing, sprite sheet, or animated GIF? Open the built-in **Skin Editor**, drop it in, and remove the background automatically — **gap-closing flood fill** protects white and light-colored characters even when outlines have small gaps.

<div align="center">
  <img src="docs/assets/showcase_bg_removal.png" width="740" alt="Skin Editor before and after automatic gap-closing background removal" />
</div>

| Before | After |
| :---: | :---: |
| Original white-background illustration | Automatic background removal in the built-in Skin Editor |

---

## Key Features

- **Real-time Typing Reactions & 3-Axis Spring Physics**
  - Transitions smoothly across `Idle`, `Typing`, `Fast`, `Backspace`, and `Enter` using a 1.2s sliding CPS window with hysteresis.
  - Applies damped harmonic springs for squash, tilt, and jump (`lift`), plus dynamic frame-rate scaling.
- **Multi-Character Support (up to 12)**
  - Run up to 12 independent characters simultaneously, each with its own skin, size, idle delay, always-on-top flag, position lock, and screen coordinates.
  - Automatic non-overlapping placement when adding characters and one-click `Arrange All`, `Show All`, and `Hide All` from the tray menu.
  - Shared `SkinPool` (`Arc` / `Weak`) avoids duplicating decoded sprite buffers across characters using the same skin.
- **Built-in GUI Skin Editor (On-Demand)**
  - Launched only when needed from the right-click or tray menu; closing it frees all editor GUI and GPU memory immediately.
  - Import PNG, JPG, WebP, BMP, or animated GIF (with automatic frame splitting and FPS suggestion) via drag-and-drop or file picker.
  - **Gap-closing background removal** (Chamfer distance barrier + geodesic outline expansion) protects white/light characters with open lineart gaps, paired with live 120 ms debounced preview, Magic Wand region erase, manual Eraser / Restore brush with radius cursor, and edge refinement options.
  - Sprite sheet slicers (uniform grid and auto connected-component), bottom-center auto-trim & align, real 48×48 thumbnail filmstrip, copy-between-actions, 25-step Undo/Redo (`Ctrl+Z` / `Ctrl+Y`), and Clear Action / Clear All / Reset Frame.
  - Atomic save with instant Hot Reload to running desktop characters via Win32 IPC.
- **Privacy by Construction**
  - **Zero network crates** in `Cargo.lock` (verified automatically in CI).
  - The global keyboard hook (`WH_KEYBOARD_LL`) immediately classifies key-down signals into `Enter`, `Backspace`, or `Other` inside the callback — typed text is never stored, logged, or transmitted.
- **Bilingual UI & Plain-Language UX**
  - Ships with full **English (`en`)** and **Korean (`ko`)** translations with OS language auto-detection and live switching without restart.
  - Uses everyday labels instead of graphics jargon, with 300 ms hover tooltips explaining every editor control.
- **Windows Desktop Polish**
  - Frameless per-pixel alpha layered window (`UpdateLayeredWindow`) with `WS_EX_NOACTIVATE` and `WS_EX_TOOLWINDOW`.
  - PerMonitorV2 DPI awareness, multi-monitor recovery, single-instance wake notification, reusable `DIBSection`, idle dirty-checking, and optional launch at Windows startup.

---

## Installation

Download from the GitHub Releases page:

- **Windows Installer (recommended)**: `desk-mate-v1.1.0-x64.msi` — Per-user install to `%LOCALAPPDATA%\Programs\Desk Mate\` with a Start Menu shortcut and automatic upgrades (no admin prompt required).
- **Portable Archive**: `desk-mate-v1.1.0-win64.zip` — Extract anywhere and run `desk-mate.exe` directly.

> **Note**: Because this open-source release is not code-signed, Windows SmartScreen may show a warning on first run. Click **More info → Run anyway** to launch.

## Quick Start

1. Run `desk-mate.exe` (no external runtime required).
2. Drag the character anywhere on your screen.
3. Right-click a character or the system tray icon (`^`) to:
   - **Add Character** (default or any skin inside `skins/`).
   - **Open Skin Editor** to build or tweak skins visually.
   - **Import Skin from ZIP...** to install and apply a shared skin `.zip` package in one click (or simply drag and drop a `.zip` directly onto a character).
   - Adjust **Size** (5 presets: `40%`–`180%`, or hold `Ctrl + Mouse Wheel` over a character), **Idle Delay** (`0.5s` / `0.8s` / `1.5s` / `3.0s`), **Always on Top**, and **Lock Position**.
   - Switch **Language / 언어** (`System Default`, `한국어`, `English`) live.

---

## Custom Skins

Create custom skins either visually with the built-in **Skin Editor** (recommended) or by placing files in `skins/<skin_name>/` next to `desk-mate.exe`.

Ready-to-import original sample skins (`mochi_pup.zip`, `pixel_frog.zip`) are available in [`examples/skins/`](examples/skins/README.md).  
See the [Custom Skin Guide (docs/SKIN_GUIDE.md)](docs/SKIN_GUIDE.md) for the editor workflow, PNG/GIF naming rules, fallback chain, and `skin.json` reference.

---

## Build & Package from Source

### Prerequisites

- Windows 10 or 11 (x86_64)
- Rust stable toolchain (`x86_64-pc-windows-msvc`)

### Commands

```powershell
# Run all unit and integration tests
cargo test --workspace

# Build optimized release binary
cargo build --release

# Run built-in self-test
.\target\release\desk-mate.exe --self-test

# Create portable release archive (dist/desk-mate-v1.1.0-win64.zip)
pwsh -File scripts/package.ps1

# Build Windows MSI installer (requires WiX 5 CLI)
pwsh -File scripts/build-msi.ps1
```

---

## Architecture

Desk Mate is organized as a 6-crate Cargo workspace. Every crate except `desk-mate-platform` enforces `#![forbid(unsafe_code)]`:

| Crate | Purpose |
| --- | --- |
| `desk-mate-core` | State machine, 1.2s CPS window, 3-axis spring physics, config schema, layout algorithms, compile-time exhaustive `i18n` (`ko` / `en`) |
| `desk-mate-skin` | `skins/` discovery, PNG/GIF decoding, `skin.json` parser, fallbacks, embedded default GIF skin, `Arc`/`Weak` `SkinPool` |
| `desk-mate-render` | `tiny-skia` affine transforms, `Nearest`/`Bicubic` filtering, premultiplied BGRA compositing |
| `desk-mate-editor` | On-demand `egui`/`wgpu`/`winit` skin editor, gap-closing background removal, Magic Wand, slicers, auto-trim, undo/redo, live preview |
| `desk-mate-platform` | Isolated Win32 `unsafe` FFI wrapped in RAII types (`LayeredWindow`, `GlobalKeyHook`, `TrayIcon`, `SingleInstanceGuard`, `MessageHost`, IPC) |
| `desk-mate-app` | Main executable (`desk-mate`), multi-character controller, dynamic menus, `--skin-editor` and `--self-test` modes |

Design documents and requirements live in [docs/prd/00-overview.md](docs/prd/00-overview.md).

---

## Contributing & Security

- Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request.
- Review [SECURITY.md](SECURITY.md) for privacy guarantees and reporting instructions.
- See [CHANGELOG.md](CHANGELOG.md) for release history.

---

## License

Licensed under the [MIT License](LICENSE).
