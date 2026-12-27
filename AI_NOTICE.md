# AI Notice

This project (CursorForge) was created with the assistance of AI coding tools (including an AI agent) for:

- Implementing the egui/eframe GUI, editor tools, undo/redo, and canvas interactions.
- Writing the native format writers for Windows `.cur`, Linux Xcursor, and macOS `.cursor` (plist + TIFF) files.
- Adapting the 17 Windows pointer roles to ~125 Xcursor alias names and 43 Apple cursor IDs.
- System emoji theme discovery and color glyph rasterization (bitmap strikes via `ttf-parser`, COLR/CPAL vector layers).
- Install/restore logic for Windows registry / SPI_SETCURSORS, Linux Xcursor themes, and macOS MaCursor/Mousecape plist themes.
- Documentation, build/CI configuration, and testing.

All code and documentation may contain AI-generated sections. Human review is recommended before relying on the output in production. The MIT OR Apache-2.0 license applies as declared in `Cargo.toml`.
