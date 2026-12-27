# CursorForge — Install & Restore Guide

CursorForge can install a pack automatically for the detected OS, and it backs up your previous settings before changing anything. You can also install manually from the exported files.

## Automatic install (recommended)

Launch the GUI (or run the CLI):

```sh
./target/release/cursorforge
```

Then open the **3 · Auto-install** tab and click **⚡ Install & apply now**, or run:

```sh
./target/release/cursorforge --install my-pixel-pack.cursorforge.json
```

CursorForge creates a backup of the current OS cursor settings first; use **↩ Restore previous settings** (GUI) or `cursorforge --restore` (CLI) to roll back.

### Linux notes

- The install writes `~/.icons/<slug>/cursors/*` (Xcursor files for ~125 standard names) plus `~/.icons/default/index.theme` (`Inherits=<slug>`).
- It tries to apply the new theme live: `gsettings` (GNOME/Wayland), `xrdb -merge` (X11), and `~/.config/kcminputrc` (KDE). If a DE is not detected, restart apps that cache cursor themes (browsers, terminals).
- If you don't want a global install, run the GUI and use the **Adapt** tab to export a folder, then copy `~/.icons/<slug>/` into `~/.icons/` yourself.

### macOS notes

macOS does not let an unsigned app swap system cursors directly. CursorForge writes the theme files and opens **MaCursor** or **Mousecape** if one is installed. To actually activate cursors system-wide, apply the theme in MaCursor/Mousecape (their privileged helper is required). Without those apps, the theme file is still written to `~/Library/Cursors/` and `~/Library/Application Support/CursorForge/` and can be double-clicked or imported manually.

### Windows notes

- The install writes the 17 `.cur` files to `%LOCALAPPDATA%\CursorForge\Cursors\<slug>\`, registers the scheme under `HKCU\Control Panel\Cursors`, and applies it via `SystemParametersInfoW(SPI_SETCURSORS)`. No admin rights needed.
- To restore, run `cursorforge --restore` or click **Restore previous settings**.

## Manual install

Export a pack (CLI):

```sh
./target/release/cursorforge --export ~/Downloads/cursorforge-pack
```

The export contains, per platform folder:
- `windows/<slug>/` — `.cur` files (copy into `%LOCALAPPDATA%\CursorForge\Cursors\<slug>\`, then register the scheme under `HKCU\Control Panel\Cursors`, or use CursorForge's auto-install).
- `linux/<slug>/` — Xcursor files, `index.theme`, aliases; copy to `~/.icons/<slug>/` and set `~/.icons/default/index.theme` to `Inherits=<slug>`.
- `macos/<slug>.cursor` — Mousecape/MaCursor plist; copy to `~/Library/Cursors/`.

## Environment variable for the emoji font

CursorForge looks for the system emoji font automatically. To use a custom one:

```sh
export CURSORFORGE_EMOJI_FONT=/path/to/NotoColorEmoji.ttf
./target/release/cursorforge
```

Supported values: `.ttf`, `.otf`, `.ttc` color emoji fonts (CBDT/EBDT/sbix bitmap strikes, COLR/CPAL vector layers, or SVG fonts are not supported).

## Restoring

Backups are stored in CursorForge's app data directory:

- Linux: `~/.local/share/cursorforge/` (or `$XDG_DATA_HOME/cursorforge/`)
- macOS: `~/Library/Application Support/CursorForge/`
- Windows: `%LOCALAPPDATA%\CursorForge\`

Run `cursorforge --restore`, or use the GUI's **↩ Restore previous settings** button.

## Troubleshooting

| Symptom | Fix |
| --- | --- |
| "No system emoji font found" | Install a color emoji font (Noto Color Emoji, Apple Color Emoji, Segoe UI Emoji) or set `CURSORFORGE_EMOJI_FONT`. CursorForge then falls back to the hand-drawn pixel starter set. |
| Linux: cursor doesn't change | Restart the app/DE that caches cursor themes; check `xrdb -query \| grep Xcursor.theme` or `gsettings get org.gnome.desktop.interface cursor-theme`. |
| macOS: cursors don't swap | Install MaCursor or Mousecape and apply the theme there. |
| Export produces all files but install says "no backup" | `--restore` before any install, or the backup dir was cleared. |
