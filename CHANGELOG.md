# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.3.0] - 2026-12-17

This release upgrades the Windows MSI installer with a guided setup wizard and launch-on-finish flow, adds a native About dialog with one-click developer links and update checks, embeds Windows version metadata into `desk-mate.exe`, and publishes formatted release changelogs automatically.

### Added
- **Guided Windows MSI Installer (`WixUI_Minimal`)**: Added a setup wizard with MIT license screen (`installer/license.rtf`), Desktop shortcut, "Launch Desk Mate now" finish checkbox, and automatic termination of running `desk-mate.exe` during install or upgrade (`WixToolset.UI.wixext`, `WixToolset.Util.wixext`).
- **Native About Dialog & Update Check**: Replaced the plain `MessageBoxW` About popup with a custom selectable Win32 dialog (`show_about_dialog`) featuring **Open GitHub**, **Copy Email** (with copied confirmation), **Check for Updates**, and **Close** buttons, plus a **Check for Updates (GitHub)...** item in the tray and character context menus (zero-network privacy preserved).
- **Skin Gallery Footer & First-Run Welcome**: Added a version/developer/links footer with one-click email copy in the Skin Gallery, and a first-launch `Enter` celebration animation with a tray welcome notification.
- **Windows Executable Version Metadata**: Embedded `RT_VERSION` (`VS_VERSION_INFO`) metadata (ProductName, CompanyName, FileVersion, ProductVersion, Copyright) and Common Controls v6 visual styles manifest into `desk-mate.exe` via `build.rs`.
- **WinGet Manifest Generator**: Added `scripts/generate-winget.ps1` to generate `seobaeksol.DeskMate` WinGet package manifests (en-US / ko-KR) from the built MSI.
- **Formatted GitHub Release Notes**: Added `scripts/extract-release-notes.ps1` and updated `.github/workflows/release.yml` so GitHub Releases automatically display structured changelog notes from `CHANGELOG.md` alongside the full compare link.

### Changed
- Updated MSI publisher metadata (`Manufacturer`, `ARPCONTACT`, `ARPURLUPDATEINFO`) and README documentation with installer features, update check instructions, and developer contact details.

## [1.2.0] - 2026-12-16

### Added
- **Visual Skin Gallery**: Replaced the text-only editor start screen with a responsive thumbnail card gallery (`Open Skin Gallery...` / `스킨 보관함 열기`) featuring 72×72 previews, a drag-and-drop banner, one-click `Apply` / `Add` / `Edit` / `Export (.dmskin)` / 2-step `Delete`, and a **Sample Skins** section for re-installing deleted samples.
- **`.dmskin` Package Association & Export**: Added `.dmskin` export from both the Skin Gallery and Skin Editor, CLI argument + silent single-instance IPC forwarding (`IPC_IMPORT_PATH`) for double-click installation, and per-user `.dmskin` file association in the WiX MSI installer (`installer/desk-mate.wxs`).
- **Smart Multi-Format Skin Import**: Added `import_skin_folder`, `import_skin_images` (loose PNG/GIF/JPG/WebP/BMP), multi-file `WM_DROPFILES` support, double-nested wrapper folder stripping, expanded filename alias normalization, automatic fallback mapping to `type` for non-standard filenames, and an **Overwrite / Keep Both / Cancel** conflict dialog (`ImportConflictPolicy`).
- **Bundled Sample Seeding on First Run**: Automatically seeds `Mochi Pup` and `Pixel Frog` into `skins/` on first launch when no custom skins exist yet.
- **Multi-Resolution App Icon**: Generated `crates/desk-mate-app/assets/app_icon.ico` (`16×16`, `32×32`, `48×48`, `256×256`) from the built-in mascot, embedded it into `desk-mate.exe` via a zero-dependency `build.rs`, set the Skin Gallery/Editor window icon, and registered `AppIcon.ico` in the MSI installer.
- **Bilingual Documentation Parity**: Added `docs/SKIN_GUIDE.ko.md`, translated `docs/SKIN_GUIDE.md` into English, and embedded `docs/assets/showcase_skin_gallery.png` in both READMEs and Skin Guides.

### Fixed
- **Eliminated Silent Built-in Fallback on Broken Imports**: Staged skin imports now verify that at least one valid sprite frame actually decodes via `try_load_skin_dir` before committing, returning `SkinError::NoValidSprites` with a clear error message instead of silently falling back to the built-in robot.
- **Unsupported Drop Feedback**: Dropping unsupported files onto a character now shows a clear bilingual guidance popup instead of being silently ignored.

## [1.1.1] - 2026-12-14

### Fixed
- Fixed character window interaction (right-click, dragging, `Ctrl + Mouse Wheel`) becoming unresponsive after drag-and-drop `.zip` skin import by releasing `RefCell` handler borrows before invoking callbacks (`Rc<dyn Fn>`), calling `DragFinish(hdrop)` immediately in `WM_DROPFILES`, deferring drop import via `WM_APP_DEFERRED`, and replacing the blocking drop-success `MessageBoxW` with a non-blocking tray balloon notification.
- Added `MB_SETFOREGROUND | MB_TOPMOST` to `MessageBoxW` dialogs so warning and info popups never hide behind Windows Explorer or other windows.

### Added
- Added MIT-licensed original sample custom skins (`examples/skins/mochi_pup.zip`, `examples/skins/pixel_frog.zip`) and README showcase visuals (`docs/assets/showcase_multi_character.gif`, `docs/assets/showcase_bg_removal.png`).

## [1.1.0] - 2026-12-14

### Added
- **Character Size Uniformity**: Automatic content bounding-box normalization (`alpha > 10`) for all `autoFit` skins, area-balanced geometric-mean scaling across wide/tall/square sprites, dashed standard-size guide in the editor preview, and `Auto-trim & match size on save` (enabled by default).
- **Windows Per-User MSI Installer**: Added WiX 5 installer (`installer/desk-mate.wxs`, `scripts/build-msi.ps1`) installing to `%LOCALAPPDATA%\Programs\Desk Mate\` with Start Menu shortcut and automatic upgrade support — no administrator UAC prompt required.
- **Writable Skins Fallback**: Automatically falls back to `%APPDATA%\desk-mate\skins\` when the executable directory is read-only.
- **Desktop Power-User Controls**: Drag and drop `.zip` skin packages directly onto any character window to install & apply, plus `Ctrl + Mouse Wheel` fine-grained resizing anchored at bottom-center.
- **Skin Editor UX Upgrades**: Welcome/start picker screen (`Create New Skin`, `Import ZIP Skin`, `Edit Existing Skin`), `Required` / `Optional` action badges with completion checkmarks, and smooth canvas zoom (`50%`–`600%`) & pan (`Middle`/`Right`/`Space + Drag`).

### Changed
- Simplified character size presets to 5 clear steps (`40%`, `65%`, `100%`, `135%`, `180%`).
- Refined Korean and English menu and editor wording to be shorter, clearer, and more intuitive.
- Updated GitHub Release workflow to publish both portable ZIP and Windows MSI installer artifacts.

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
