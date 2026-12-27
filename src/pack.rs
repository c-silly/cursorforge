//! Core data model: the base cursor set, pixel images, and project serialization.

use image::ImageEncoder;
use serde::{Deserialize, Serialize};
use std::fmt;

/// The 17 roles Windows exposes in Mouse Properties -> Pointers.
/// Designing these once is enough: every platform pack is derived from them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CursorRole {
    Arrow,
    Help,
    AppStarting,
    Wait,
    Crosshair,
    IBeam,
    NWPen,
    No,
    SizeNS,
    SizeWE,
    SizeNWSE,
    SizeNESW,
    SizeAll,
    UpArrow,
    Hand,
    Pin,
    Person,
}

impl CursorRole {
    pub const ALL: [CursorRole; 17] = [
        CursorRole::Arrow,
        CursorRole::Help,
        CursorRole::AppStarting,
        CursorRole::Wait,
        CursorRole::Crosshair,
        CursorRole::IBeam,
        CursorRole::NWPen,
        CursorRole::No,
        CursorRole::SizeNS,
        CursorRole::SizeWE,
        CursorRole::SizeNWSE,
        CursorRole::SizeNESW,
        CursorRole::SizeAll,
        CursorRole::UpArrow,
        CursorRole::Hand,
        CursorRole::Pin,
        CursorRole::Person,
    ];

    /// Human-friendly name shown in the editor.
    pub fn label(self) -> &'static str {
        match self {
            Self::Arrow => "Normal Select",
            Self::Help => "Help Select",
            Self::AppStarting => "Working in Background",
            Self::Wait => "Busy",
            Self::Crosshair => "Precision Select",
            Self::IBeam => "Text Select",
            Self::NWPen => "Handwriting",
            Self::No => "Unavailable",
            Self::SizeNS => "Vertical Resize",
            Self::SizeWE => "Horizontal Resize",
            Self::SizeNWSE => "Diagonal Resize 1",
            Self::SizeNESW => "Diagonal Resize 2",
            Self::SizeAll => "Move",
            Self::UpArrow => "Alternate Select",
            Self::Hand => "Link Select",
            Self::Pin => "Location Select",
            Self::Person => "Person Select",
        }
    }

    /// Value name under `HKCU\Control Panel\Cursors`.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn win_registry(self) -> &'static str {
        match self {
            Self::Arrow => "Arrow",
            Self::Help => "Help",
            Self::AppStarting => "AppStarting",
            Self::Wait => "Wait",
            Self::Crosshair => "Crosshair",
            Self::IBeam => "IBeam",
            Self::NWPen => "NWPen",
            Self::No => "No",
            Self::SizeNS => "SizeNS",
            Self::SizeWE => "SizeWE",
            Self::SizeNWSE => "SizeNWSE",
            Self::SizeNESW => "SizeNESW",
            Self::SizeAll => "SizeAll",
            Self::UpArrow => "UpArrow",
            Self::Hand => "Hand",
            Self::Pin => "Pin",
            Self::Person => "Person",
        }
    }

    /// File name inside a Windows cursor scheme folder.
    pub fn win_file(self) -> &'static str {
        match self {
            Self::Arrow => "arrow.cur",
            Self::Help => "help.cur",
            Self::AppStarting => "appstarting.cur",
            Self::Wait => "wait.cur",
            Self::Crosshair => "crosshair.cur",
            Self::IBeam => "ibeam.cur",
            Self::NWPen => "nwpen.cur",
            Self::No => "no.cur",
            Self::SizeNS => "sizens.cur",
            Self::SizeWE => "sizewe.cur",
            Self::SizeNWSE => "sizenwse.cur",
            Self::SizeNESW => "sizenesw.cur",
            Self::SizeAll => "sizeall.cur",
            Self::UpArrow => "uparrow.cur",
            Self::Hand => "hand.cur",
            Self::Pin => "pin.cur",
            Self::Person => "person.cur",
        }
    }

    /// Short id for project files and UI lists.
    pub fn id(self) -> &'static str {
        match self {
            Self::Arrow => "arrow",
            Self::Help => "help",
            Self::AppStarting => "appstarting",
            Self::Wait => "wait",
            Self::Crosshair => "crosshair",
            Self::IBeam => "ibeam",
            Self::NWPen => "nwpen",
            Self::No => "no",
            Self::SizeNS => "sizens",
            Self::SizeWE => "sizewe",
            Self::SizeNWSE => "sizenwse",
            Self::SizeNESW => "sizenesw",
            Self::SizeAll => "sizeall",
            Self::UpArrow => "uparrow",
            Self::Hand => "hand",
            Self::Pin => "pin",
            Self::Person => "person",
        }
    }

    /// Default hotspot for a 32x32 starter drawing.
    pub fn default_hotspot(self) -> (u32, u32) {
        match self {
            Self::Arrow | Self::Help | Self::AppStarting | Self::Pin => (5, 3),
            Self::Wait => (15, 16),
            Self::Crosshair => (16, 16),
            Self::IBeam => (15, 15),
            Self::NWPen => (4, 27),
            Self::No => (16, 16),
            Self::SizeNS => (16, 16),
            Self::SizeWE => (16, 16),
            Self::SizeNWSE => (16, 16),
            Self::SizeNESW => (16, 16),
            Self::SizeAll => (16, 16),
            Self::UpArrow => (16, 4),
            Self::Hand => (13, 6),
            Self::Person => (16, 10),
        }
    }
}

impl fmt::Display for CursorRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Straight (unpremultiplied) RGBA pixel buffer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PixelImage {
    pub width: u32,
    pub height: u32,
    /// Row-major, RGBA bytes.
    pub pixels: Vec<[u8; 4]>,
}

impl PixelImage {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            pixels: vec![[0, 0, 0, 0]; (width * height) as usize],
        }
    }

    pub fn transparent(width: u32, height: u32) -> Self {
        Self::new(width, height)
    }

    pub fn index(&self, x: u32, y: u32) -> Option<usize> {
        if x < self.width && y < self.height {
            Some((y * self.width + x) as usize)
        } else {
            None
        }
    }

    pub fn get(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        self.index(x, y).map(|i| self.pixels[i])
    }

    pub fn set(&mut self, x: u32, y: u32, rgba: [u8; 4]) {
        if let Some(i) = self.index(x, y) {
            self.pixels[i] = rgba;
        }
    }

    pub fn clear(&mut self) {
        self.pixels.fill([0, 0, 0, 0]);
    }

    pub fn set_size(&mut self, width: u32, height: u32) {
        let mut next = Self::new(width, height);
        let copy_w = width.min(self.width);
        let copy_h = height.min(self.height);
        for y in 0..copy_h {
            for x in 0..copy_w {
                next.set(x, y, self.get(x, y).unwrap_or_default());
            }
        }
        *self = next;
    }

    /// Nearest-neighbour scaling (keeps pixel-art edges crisp).
    pub fn scale_nearest(&self, new_width: u32, new_height: u32) -> Self {
        let mut out = Self::new(new_width, new_height);
        for y in 0..new_height {
            let sy = (y * self.height / new_height).min(self.height.saturating_sub(1));
            for x in 0..new_width {
                let sx = (x * self.width / new_width).min(self.width.saturating_sub(1));
                out.set(x, y, self.get(sx, sy).unwrap_or_default());
            }
        }
        out
    }

    /// Area-average downsampling in premultiplied alpha space.
    /// Used when converting high-resolution emoji bitmaps into pixel-art cursors.
    pub fn resize_area(&self, new_width: u32, new_height: u32) -> Self {
        if new_width == 0 || new_height == 0 || self.width == 0 || self.height == 0 {
            return Self::new(new_width, new_height);
        }
        let mut out = Self::new(new_width, new_height);
        for y in 0..new_height {
            let y0 = (y * self.height) as f64 / new_height as f64;
            let y1 = ((y + 1) * self.height) as f64 / new_height as f64;
            let iy0 = y0.floor() as u32;
            let iy1 = (y1.ceil() as u32).min(self.height);
            for x in 0..new_width {
                let x0 = (x * self.width) as f64 / new_width as f64;
                let x1 = ((x + 1) * self.width) as f64 / new_width as f64;
                let ix0 = x0.floor() as u32;
                let ix1 = (x1.ceil() as u32).min(self.width);
                let (mut r, mut g, mut b, mut a, mut wsum) = (0.0, 0.0, 0.0, 0.0, 0.0);
                for sy in iy0..iy1 {
                    let wy = (y1.min((sy + 1) as f64) - y0.max(sy as f64)).max(0.0);
                    if wy <= 0.0 {
                        continue;
                    }
                    for sx in ix0..ix1 {
                        let wx = (x1.min((sx + 1) as f64) - x0.max(sx as f64)).max(0.0);
                        let w = wx * wy;
                        if w <= 0.0 {
                            continue;
                        }
                        let p = self.get(sx, sy).unwrap_or_default();
                        let af = p[3] as f64 / 255.0;
                        r += p[0] as f64 * af * w;
                        g += p[1] as f64 * af * w;
                        b += p[2] as f64 * af * w;
                        a += af * w;
                        wsum += w;
                    }
                }
                if a > 0.0 && wsum > 0.0 {
                    out.set(
                        x,
                        y,
                        [
                            (r / a).clamp(0.0, 255.0).round() as u8,
                            (g / a).clamp(0.0, 255.0).round() as u8,
                            (b / a).clamp(0.0, 255.0).round() as u8,
                            (255.0 * a / wsum).clamp(0.0, 255.0).round() as u8,
                        ],
                    );
                }
            }
        }
        out
    }

    pub fn flip_horizontal(&self) -> Self {
        let mut out = self.clone();
        for y in 0..self.height {
            for x in 0..self.width {
                out.set(x, y, self.get(self.width - 1 - x, y).unwrap_or_default());
            }
        }
        out
    }

    pub fn flip_vertical(&self) -> Self {
        let mut out = self.clone();
        for y in 0..self.height {
            for x in 0..self.width {
                out.set(x, y, self.get(x, self.height - 1 - y).unwrap_or_default());
            }
        }
        out
    }

    /// Add a 1px dark outline around opaque pixels (a classic cursor finishing touch).
    pub fn add_outline(&self, color: [u8; 4]) -> Self {
        let mut out = self.clone();
        let w = self.width as i32;
        let h = self.height as i32;
        for y in 0..h {
            for x in 0..w {
                if self.get(x as u32, y as u32).is_some_and(|p| p[3] > 0) {
                    continue;
                }
                let adjacent = [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().any(|&(dx, dy)| {
                    let nx = x + dx;
                    let ny = y + dy;
                    nx >= 0
                        && ny >= 0
                        && nx < w
                        && ny < h
                        && self.get(nx as u32, ny as u32).is_some_and(|p| p[3] > 32)
                });
                if adjacent {
                    out.set(x as u32, y as u32, color);
                }
            }
        }
        out
    }

    pub fn draw_line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, color: [u8; 4], brush: u32) {
        let dx = (x1 - x0).abs();
        let dy = (y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx - dy;
        let (mut x, mut y) = (x0, y0);
        loop {
            self.stamp(x, y, color, brush);
            if x == x1 && y == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 > -dy {
                err -= dy;
                x += sx;
            }
            if e2 < dx {
                err += dx;
                y += sy;
            }
        }
    }

    pub fn stamp(&mut self, x: i32, y: i32, color: [u8; 4], brush: u32) {
        let radius = brush.saturating_sub(1) as i32 / 2;
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                if brush == 2 && (dx + dy) < 0 {
                    continue;
                }
                let px = x + dx;
                let py = y + dy;
                if px >= 0 && py >= 0 {
                    self.set(px as u32, py as u32, color);
                }
            }
        }
    }

    pub fn draw_rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, color: [u8; 4], filled: bool) {
        let (left, right) = (x0.min(x1), x0.max(x1));
        let (top, bottom) = (y0.min(y1), y0.max(y1));
        for y in top..=bottom {
            for x in left..=right {
                if filled || x == left || x == right || y == top || y == bottom {
                    self.set(x as u32, y as u32, color);
                }
            }
        }
    }

    pub fn flood_fill(&mut self, x: u32, y: u32, replacement: [u8; 4]) {
        let Some(target) = self.get(x, y) else { return };
        if target == replacement {
            return;
        }
        let w = self.width as i32;
        let h = self.height as i32;
        let mut stack = vec![(x as i32, y as i32)];
        while let Some((cx, cy)) = stack.pop() {
            if cx < 0 || cy < 0 || cx >= w || cy >= h {
                continue;
            }
            if self.get(cx as u32, cy as u32) != Some(target) {
                continue;
            }
            self.set(cx as u32, cy as u32, replacement);
            stack.push((cx - 1, cy));
            stack.push((cx + 1, cy));
            stack.push((cx, cy - 1));
            stack.push((cx, cy + 1));
        }
    }

    /// Flip RGBA byte order to BGRA (Windows DIB / CUR XOR mask).
    #[allow(dead_code)]
    pub fn bgra_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.pixels.len() * 4);
        for p in &self.pixels {
            out.extend_from_slice(&[p[2], p[1], p[0], p[3]]);
        }
        out
    }

    pub fn rgba_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.pixels.len() * 4);
        for p in &self.pixels {
            out.extend_from_slice(p);
        }
        out
    }

    pub fn to_png(&self) -> Result<Vec<u8>, String> {
        let mut buf = std::io::Cursor::new(Vec::new());
        let encoder = image::codecs::png::PngEncoder::new(&mut buf);
        encoder
            .write_image(
                &self.rgba_bytes(),
                self.width,
                self.height,
                image::ExtendedColorType::Rgba8,
            )
            .map_err(|e| format!("PNG encode failed: {e}"))?;
        Ok(buf.into_inner())
    }

    pub fn from_png(bytes: &[u8]) -> Result<Self, String> {
        let img = image::load_from_memory(bytes).map_err(|e| format!("PNG decode failed: {e}"))?;
        let rgba = img.to_rgba8();
        let (width, height) = rgba.dimensions();
        Ok(Self {
            width,
            height,
            pixels: rgba
                .as_chunks::<4>()
                .0
                .iter()
                .map(|c| [c[0], c[1], c[2], c[3]])
                .collect(),
        })
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CursorArt {
    pub role: CursorRole,
    pub image: PixelImage,
    pub hotspot: (u32, u32),
    /// Emoji from the system emoji font that generated this art, if any.
    #[serde(default)]
    pub emoji: Option<String>,
}

impl CursorArt {
    pub fn new(role: CursorRole, image: PixelImage, hotspot: (u32, u32)) -> Self {
        Self {
            role,
            image,
            hotspot,
            emoji: None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PackProject {
    pub format_version: u32,
    pub name: String,
    pub author: String,
    pub export_sizes: Vec<u32>,
    pub cursors: Vec<CursorArt>,
}

impl PackProject {
    pub const FORMAT_VERSION: u32 = 1;

    /// Filesystem / theme safe identifier for the pack.
    pub fn slug(&self) -> String {
        slugify(&self.name)
    }

    pub fn cursor(&self, role: CursorRole) -> Option<&CursorArt> {
        self.cursors.iter().find(|c| c.role == role)
    }

    pub fn cursor_mut(&mut self, role: CursorRole) -> Option<&mut CursorArt> {
        self.cursors.iter_mut().find(|c| c.role == role)
    }

    pub fn ensure_all_roles(&mut self, base_size: u32) {
        for role in CursorRole::ALL {
            if self.cursor(role).is_none() {
                self.cursors.push(CursorArt::new(
                    role,
                    PixelImage::transparent(base_size, base_size),
                    role.default_hotspot(),
                ));
            }
        }
        // Keep canonical Windows order in the editor.
        self.cursors.sort_by_key(|c| {
            CursorRole::ALL
                .iter()
                .position(|r| *r == c.role)
                .unwrap_or(99)
        });
    }
}

pub fn slugify(name: &str) -> String {
    let mut slug = String::new();
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
        } else if !slug.ends_with('-') && !slug.is_empty() {
            slug.push('-');
        }
    }
    let slug = slug.trim_matches('-').to_string();
    if slug.is_empty() {
        "cursorforge-pack".to_string()
    } else {
        slug
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_set_has_17_windows_roles() {
        assert_eq!(CursorRole::ALL.len(), 17);
        let mut regs = std::collections::HashSet::new();
        let mut files = std::collections::HashSet::new();
        for r in CursorRole::ALL {
            assert!(regs.insert(r.win_registry()));
            assert!(files.insert(r.win_file()));
            assert!(r.win_file().ends_with(".cur"));
        }
    }

    #[test]
    fn pixel_ops() {
        let mut img = PixelImage::new(8, 8);
        img.draw_line(0, 0, 7, 7, [255, 0, 0, 255], 1);
        assert_eq!(img.get(0, 0), Some([255, 0, 0, 255]));
        assert_eq!(img.get(7, 7), Some([255, 0, 0, 255]));
        assert_eq!(img.get(1, 0), Some([0, 0, 0, 0]));

        img.flood_fill(0, 0, [0, 255, 0, 255]);
        assert_eq!(img.get(0, 0), Some([0, 255, 0, 255]));
        img.flood_fill(1, 0, [0, 255, 0, 255]);
        assert_eq!(img.get(1, 0), Some([0, 255, 0, 255]));
        assert_eq!(img.get(2, 0), Some([0, 255, 0, 255]));

        let flipped = img.flip_horizontal();
        assert_eq!(flipped.get(6, 0), Some([0, 255, 0, 255]));

        let scaled = img.scale_nearest(16, 16);
        assert_eq!(scaled.width, 16);
        assert_eq!(scaled.get(0, 0), img.get(0, 0));
        assert_eq!(scaled.get(1, 1), img.get(0, 0));

        let outlined = scaled.add_outline([0, 0, 0, 255]);
        assert!(outlined.pixels.contains(&[0, 0, 0, 255]));
    }

    #[test]
    fn resize_area_averages_pixels() {
        let mut img = PixelImage::new(4, 4);
        for y in 0..4 {
            for x in 0..4 {
                let c = if y < 2 {
                    [255, 0, 0, 255]
                } else {
                    [0, 0, 255, 255]
                };
                img.set(x, y, c);
            }
        }
        let out = img.resize_area(2, 2);
        assert_eq!(out.get(0, 0), Some([255, 0, 0, 255]));
        assert_eq!(out.get(0, 1), Some([0, 0, 255, 255]));
        assert_eq!(out.get(1, 0), Some([255, 0, 0, 255]));
        assert_eq!(out.get(1, 1), Some([0, 0, 255, 255]));
    }

    #[test]
    fn png_roundtrip() {
        let mut img = PixelImage::new(4, 3);
        img.set(1, 2, [10, 20, 30, 128]);
        let png = img.to_png().unwrap();
        let decoded = PixelImage::from_png(&png).unwrap();
        assert_eq!(decoded, img);
    }

    #[test]
    fn slugify_sanitizes() {
        assert_eq!(slugify("My Cool Pack!"), "my-cool-pack");
        assert_eq!(slugify("  "), "cursorforge-pack");
    }
}
