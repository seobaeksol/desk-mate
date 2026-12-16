**English** | [한국어](SKIN_GUIDE.ko.md)

# Custom Skin Guide

Desk Mate supports four ways to add and manage custom skins:

1. **Double-Click `.dmskin` & Drag-and-Drop (Easiest)**
   - **Double-Click `.dmskin`**: When installed via the Windows MSI installer, double-clicking any `.dmskin` package installs and applies it immediately (launching Desk Mate if it is not already running, or forwarding silently to the running instance).
   - **Drag-and-Drop**: Drag a `.dmskin` package, `.zip` archive, **unzipped skin folder**, or **loose image files** (`PNG`, `GIF`, `JPG`, `WebP`, `BMP`) directly onto any running character window.
   - **Auto-Mapping & Conflict Choice**: Images whose filenames do not match `type`/`rest` naming rules are automatically mapped to `Typing` (`type`), and importing an existing skin ID prompts **Overwrite / Keep Both / Cancel**.
2. **Visual Skin Gallery (Thumbnail Browser)**
   - Right-click a character or the tray icon → **Open Skin Gallery...** to browse 72×72 thumbnails and apply, add, edit, export (`.dmskin`), or delete skins in one click.
3. **Built-in GUI Skin Editor (Recommended for Creation)**
   - Import images/GIFs, remove backgrounds automatically, slice sprite sheets, preview typing physics live, and export shareable `.dmskin` packages.
4. **Manual Folder Layout**
   - Place PNG/GIF files and an optional `skin.json` in `skins/<skin_name>/` next to `desk-mate.exe` (or `%APPDATA%\desk-mate\skins\` when the executable folder is read-only).

---

## 1. Using the Skin Gallery

Bundled original sample skins (`Mochi Pup`, `Pixel Frog`) are seeded on first launch and can be browsed at any time from **Open Skin Gallery...**.

<div align="center">
  <img src="assets/showcase_skin_gallery.png" width="740" alt="Desk Mate Skin Gallery showing thumbnail cards, drag-and-drop banner, and sample skins" />
</div>

- **Header Actions & Drop Zone**: Use **Import .dmskin / .zip**, **Import Folder**, **Create New Skin**, or drop files directly onto the dashed drop zone.
- **My Skins Cards**: Each card displays a 72×72 thumbnail and one-click **Apply**, **Add** (spawn another character), **Edit**, **Export** (`.dmskin`), and 2-click **Delete** actions.
- **Sample Skins**: If you delete a bundled sample, it remains available at the bottom under **Sample Skins** with a one-click **Install & Apply** button.

---

## 2. Creating Skins with the Built-in Editor

Right-click a character or the tray icon and choose **Open Skin Editor**, or click **Create New Skin** / **Edit** inside the Skin Gallery.

1. **Pick Action & Add Media**
   - Select an action slot on the left (`Idle`, `Typing`, `Fast Typing`, `Backspace`, `Enter`, `Tray Icon`).
   - Drop images (`PNG`, `JPG`, `WebP`, `BMP`) or animated `GIF`s onto the canvas, or click **Add Images / GIF**.
   - Animated GIFs are automatically split into frames with a suggested FPS.
2. **Remove Background / Touch Up / Slice & Align**
   - **1. Remove Background**: Adjust options with a 120 ms debounced live preview.
     - Raise **Seal Outline Gaps** (default `10 px`) if light/white interiors disappear through small lineart gaps.
     - Click **Apply to Entire Skin** to process every action at once.
   - **2. Manual Touch-Up**: Use **Magic Wand Erase** on closed background pockets, and **Eraser** / **Restore** brushes for fine cleanup.
   - **3. Slice & Align**: Use **Split by Grid** or **Auto-Split Characters** for sprite sheets, then **Auto-Trim & Align Entire Skin** to strip dead margins and align every pose at bottom-center.
   - Use **Undo (`Ctrl+Z`)**, **Redo (`Ctrl+Y`)**, or **Reset Frame** at any time.
3. **Preview, Save & Share**
   - Type in the live preview box on the right to verify spring reactions and proportions.
   - Enter a **Skin Name** at the top and click **Save & Apply** for atomic save and instant Hot Reload to desktop characters.
   - Click **Export .dmskin** to package the skin into a single double-clickable `.dmskin` file for sharing.

<div align="center">
  <img src="assets/showcase_bg_removal.png" width="680" alt="Skin Editor before and after automatic gap-closing background removal" />
</div>

*Actual output from the built-in Skin Editor's automatic background removal on a white-background illustration.*

---

## 3. Manual Skin Folder Structure

### 3.1 Directory Layout

Create a subfolder under `skins/` with your desired skin ID. Folders starting with `.` are ignored.

```text
skins/
└── my_character/
    ├── skin.json          # (Optional) display name, scale, autoFit, pixelArt, FPS
    ├── tray.png           # (Optional) system tray icon (auto-resized to 32×32)
    └── sprites/           # (Optional) dedicated PNG/GIF folder
        ├── type_00.png
        ├── type_01.png
        ├── fast_00.png
        ├── rest_00.png
        ├── back_00.png
        └── enter_00.png
```

> If `sprites/` contains at least one `.png` or `.gif`, files inside `sprites/` take precedence; otherwise Desk Mate reads media from the skin root folder.

### 3.2 Filename Rules & Fallbacks

All filenames are matched case-insensitively with:

```text
^(type|fast|rest|back|enter)(?:[_\-]?(\d+))?\.(png|gif)$
```

- Examples: `type.png`, `type_0.png`, `type_00.png`, `type-01.png`, `type01.png`, `type.gif`, `enter.gif`.
- When importing `.dmskin`, `.zip`, or folders, common aliases (`normal_typing`, `typing`, `rest_typing`, `idle`, `stand`, `wait`, `fast_typing`, `back_typing`, `backspace`, `delete`, `enter_typing`, `return`) are automatically normalized.
- If both PNG sequences and a GIF exist for the same mood, the PNG sequence is preferred.
- Unnumbered files sort before numbered files, which play in ascending numerical order.

| Prefix | Action | Fallback if omitted |
| --- | --- | --- |
| `type` | Normal Typing | `rest`, or any loaded action |
| `fast` | Fast Typing | `type` |
| `rest` | Idle | First frame of `type` |
| `back` | Backspace | `type` |
| `enter` | Enter | `type` |
| `tray.png` | Tray Icon | Auto-generated from first `rest` or `type` frame |

### 3.3 `skin.json` Options

`skin.json` is optional; omitted keys fall back to sensible defaults.

```json
{
  "name": "My Character",
  "scale": 1.0,
  "autoFit": true,
  "pixelArt": false,
  "enterHoldSec": 1.2,
  "moodScale": {
    "type": 1.0,
    "fast": 1.0,
    "rest": 1.0,
    "back": 1.0,
    "enter": 1.0
  },
  "fps": {
    "type": 0,
    "fast": 0,
    "rest": 10,
    "back": 20,
    "enter": 20
  }
}
```

| Key | Type | Default | Description |
| --- | --- | --- | --- |
| `name` | `string` | Folder name | Display name shown in menus and the Skin Gallery |
| `scale` | `number` | `1.0` | Overall size multiplier (`> 0.05`) |
| `autoFit` | `boolean` | `true` | Automatically normalizes size to fit the character window |
| `pixelArt` | `boolean` | `false` | Uses nearest-neighbor filtering to keep pixel art crisp |
| `enterHoldSec` | `number` | `1.2` | Minimum seconds to hold the `enter` pose before returning to `rest` |
| `moodScale` | `object` | `1.0` each | Per-action size multiplier |
| `fps` | `object` | `0` | Fixed FPS per action (`0` or omitted = dynamic/default speed) |
