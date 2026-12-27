# CursorForge

A fast, cross-platform Rust studio for creating pixel-art mouse cursor packs.

**Draw one base set of 17 pointers once.** CursorForge adapts it to Windows, Linux (X11 / Wayland), and macOS, writes native multi-resolution cursor files, and installs/activates the pack on your current system with one click.

> ⚠️ This README and other docs were drafted with AI assistance. See [AI_NOTICE.md](AI_NOTICE.md) for details.

By default the base set is derived from your **system emoji theme** (Noto Color Emoji, Apple Color Emoji, Segoe UI Emoji, or any color emoji TTF/OTF/TTC that you point at via `CURSORFORGE_EMOJI_FONT`). The hand-drawn pixel starter set remains available as a fallback.

## Features

- **Any RGBA color** — full color picker, hex/RGBA inputs, palette, opacity, eraser, bucket fill, eyedropper, line, rectangle, and hotspot tool.
- **Fast pixel canvas** — zoom, checkerboard, grid, hotspot crosshair, undo/redo (`Ctrl+Z` / `Ctrl+Shift+Z`), flip, outline, PNG import/export, autosave.
- **One base set → every platform** — the 17 Windows pointer roles are mapped to ~125 Xcursor alias names on Linux and 43 Apple cursor IDs on macOS.
- **System emoji base set** — emoji → pixel-art conversion (CBDT/EBDT/sbix bitmap strikes, COLR/CPAL vector layers), with a per-role emoji override and quick-pick palette.
- **Native formats written in pure Rust** (no external tools or runtime dependencies):
  - Windows `.cur`: ICONDIR + 16-byte ICONDIRENTRY (hotspot) + 40-byte BITMAPINFOHEADER with 32bpp BGRA XOR mask and 1bpp padded AND mask, multiple sizes (24/32/48/64/96/128px).
  - Linux Xcursor: `"Xcur"` binary with TOC, comment chunk, and multi-size ARGB image chunks plus `index.theme`.
  - macOS `.cursor`: Mousecape/MaCursor-compatible XML plist with uncompressed RGBA TIFF representations at 24pt and 48pt (Retina).
- **Auto-install and restore** — your previous settings are backed up before any change.
- **Scriptable CLI** for export, install, and restore.

## Build & Run

Requires a Rust toolchain (1.88+). On Linux, `x11`/`wayland` development headers are used by `eframe` (e.g. `libx11-dev`, `libwayland-dev`, `libxkbcommon-dev`).

```sh
cargo build --release
./target/release/cursorforge          # launch GUI
cargo test                            # run unit tests
```

Builds on Windows (`x86_64-pc-windows-gnu` / `msvc`), macOS, and Linux.

## Workflow

1. **Design base set** — pick one of the 17 roles on the left (Windows standard order) and paint on the canvas. Right-click the canvas to place the pointer hotspot (the exact click point).
2. **Adapt & export** — choose the resolutions to include, preview platform mappings, and export:
   - `Export all platforms (.zip)` for a complete shareable archive (also includes `cursorforge.json`, your editable source).
   - Individual platform folders for manual installation or packaging.
3. **Auto-install** — installs the adapted pack for the detected OS and applies it live. Use **Restore previous settings** to roll back.

### Using system emoji icons

The default base set is rendered from your system emoji font:
- Linux: found via `fc-match emoji` or font directories (Noto Color Emoji, etc.).
- macOS: `/System/Library/Fonts/Apple Color Emoji.ttc`.
- Windows: `%WINDIR%\Fonts\seguiemj.ttf`.

To use a custom font, set `CURSORFORGE_EMOJI_FONT=/path/to/emoji.ttf` and restart the app (or pass it on the CLI). In the GUI, the **Design** tab shows the loaded font path; the **↻ Emoji Set** button regenerates all 17 base cursors from the default emoji for each role, and the quick-pick palette applies any emoji to the active role. The hand-drawn **Pixel Starter** button restores the procedural pixel set.

## CLI

```sh
cursorforge                              # GUI
cursorforge --export <dir> [project.json] # export all platform packs + ZIP
cursorforge --install <project.json>     # install a saved project
cursorforge --restore                    # restore backed-up OS settings
cursorforge --help
```

Without a `project.json`, `--export` uses the built-in (emoji-derived, or procedural if no emoji font is found) starter set.

## Platform install behavior

### Windows
- Writes 17 `.cur` files to `%LOCALAPPDATA%\CursorForge\Cursors\<slug>\`.
- Registers the scheme under `HKCU\Control Panel\Cursors` and `HKCU\Control Panel\Cursors\Schemes` with `Scheme Source=1`.
- Calls `SystemParametersInfoW(SPI_SETCURSORS, ..., SPIF_UPDATEINIFILE | SPIF_SENDCHANGE)` to apply cursors immediately. No administrator privileges required.
- A shareable `install.inf` is included in the Windows export folder.

### Linux (X11 / Wayland)
- Writes `~/.icons/<slug>/cursors/*` (Xcursor files for ~125 standard names) and `index.theme`.
- Sets `~/.icons/default/index.theme` to `Inherits=<slug>` so all Xcursor-compatible apps pick it up.
- Applies live via `gsettings` (GNOME / Wayland), `xrdb -merge` `Xcursor.theme` (X11), and `~/.config/kcminputrc` (KDE Plasma) when available.
- Some running apps cache cursor themes and require a restart.

### macOS
- Writes `<slug>.cursor` (Mousecape/MaCursor plist) to `~/Library/Cursors/` and `~/Library/Application Support/CursorForge/`.
- If **MaCursor** or **Mousecape** is installed in `/Applications`, CursorForge opens the theme with it so you can click Apply.
- **Limitation:** macOS does not permit an unsigned app to swap system cursors directly. A third-party tool with its privileged helper (MaCursor or Mousecape) is required for system-wide activation. The generated `.cursor` file can also be double-clicked or imported manually.

See [INSTALL.md](INSTALL.md) for detailed install/restore instructions.

## Project layout

```text
src/
  main.rs        # entry point, CLI, eframe bootstrap
  app.rs         # egui UI: Design / Adapt / Install tabs
  editor.rs      # drawing tools, color, undo/redo, canvas widget
  pack.rs        # CursorRole, PixelImage, PackProject (serde JSON)
  art.rs         # procedural 17-piece starter pixel set (fallback)
  emoji.rs       # system emoji font discovery + rasterization
  adapt.rs       # Windows <-> X11 <-> macOS mappings, pack generation, ZIP
  formats/       # cur.rs, xcursor.rs, macos.rs (TIFF + plist)
  install.rs     # per-OS install/restore + backup
```

## License

MIT OR Apache-2.0.

[![Rust](https://img.shields.io/badge/rust-1.88%2B-orange)](https://www.rust-lang.org)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](https://spdx.org/licenses/)
