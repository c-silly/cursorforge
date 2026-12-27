//! System emoji theme integration.
//!
//! Discovers the host's color emoji font (Noto Color Emoji, Apple Color Emoji,
//! Segoe UI Emoji, or `CURSORFORGE_EMOJI_FONT`), rasterizes the glyph using
//! `ttf-parser` (CBDT/EBDT/sbix bitmap strikes or COLR/CPAL vector layers),
//! and turns it into a pixel-art cursor with a sensible hotspot.
//!
//! If no color emoji font can be found, the procedural pixel starter set in
//! [`crate::art`] is used instead.

use crate::art::{BASE_SIZE, DEFAULT_EXPORT_SIZES, OUTLINE};
use crate::pack::{CursorArt, CursorRole, PackProject, PixelImage};
use std::path::{Path, PathBuf};
use ttf_parser::{
    colr::{Paint, Painter},
    Face, GlyphId, OutlineBuilder, RasterGlyphImage, RasterImageFormat, RgbaColor, Transform,
};

/// Where the click point of the cursor should sit inside the emoji artwork.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HotspotHint {
    Top,
    Right,
    BottomLeft,
    Bottom,
    Center,
}

impl HotspotHint {
    fn target(self) -> (f32, f32) {
        match self {
            Self::Top => (0.5, 0.12),
            Self::Right => (0.9, 0.5),
            Self::BottomLeft => (0.16, 0.84),
            Self::Bottom => (0.5, 0.9),
            Self::Center => (0.5, 0.5),
        }
    }
}

/// Default emoji for each of the 17 Windows pointer roles.
pub const ROLE_EMOJI: [(CursorRole, &str, HotspotHint); 17] = [
    (CursorRole::Arrow, "☝️", HotspotHint::Top),
    (CursorRole::Help, "❓", HotspotHint::Top),
    (CursorRole::AppStarting, "🌀", HotspotHint::Center),
    (CursorRole::Wait, "⏳", HotspotHint::Center),
    (CursorRole::Crosshair, "🎯", HotspotHint::Center),
    (CursorRole::IBeam, "🔤", HotspotHint::Center),
    (CursorRole::NWPen, "✍️", HotspotHint::BottomLeft),
    (CursorRole::No, "🚫", HotspotHint::Center),
    (CursorRole::SizeNS, "↕️", HotspotHint::Center),
    (CursorRole::SizeWE, "↔️", HotspotHint::Center),
    (CursorRole::SizeNWSE, "↘️", HotspotHint::Center),
    (CursorRole::SizeNESW, "↙️", HotspotHint::Center),
    (CursorRole::SizeAll, "🔀", HotspotHint::Center),
    (CursorRole::UpArrow, "⬆️", HotspotHint::Top),
    (CursorRole::Hand, "👉", HotspotHint::Right),
    (CursorRole::Pin, "📍", HotspotHint::Bottom),
    (CursorRole::Person, "👤", HotspotHint::Center),
];

/// Quick-pick palette shown in the editor for re-skinning any role with a system emoji.
pub const SUGGESTED_EMOJI: &[&str] = &[
    "☝️", "👉", "👆", "✋", "🖐️", "👍", "❓", "💡", "🌀", "⏳", "⌛", "🎯", "🔤", "✍️", "🚫", "↕️",
    "↔️", "↘️", "↙️", "⬆️", "🔀", "📍", "👤", "🖱️", "🧭", "✨",
];

pub fn emoji_for_role(role: CursorRole) -> &'static str {
    ROLE_EMOJI
        .iter()
        .find(|(r, _, _)| *r == role)
        .map(|(_, e, _)| *e)
        .unwrap_or("☝️")
}

pub fn hotspot_hint_for_role(role: CursorRole) -> HotspotHint {
    ROLE_EMOJI
        .iter()
        .find(|(r, _, _)| *r == role)
        .map(|(_, _, h)| *h)
        .unwrap_or(HotspotHint::Center)
}

/// A discovered system emoji font held in memory.
pub struct EmojiFont {
    data: Vec<u8>,
    source: String,
}

impl EmojiFont {
    /// Find and load the host system's color emoji font.
    pub fn load() -> Option<Self> {
        if let Ok(override_path) = std::env::var("CURSORFORGE_EMOJI_FONT") {
            let path = override_path.trim();
            if !path.is_empty() {
                if let Ok(data) = std::fs::read(path) {
                    if let Some(font) = Self::from_bytes(data, path.to_string()) {
                        return Some(font);
                    }
                }
            }
        }
        for path in candidate_paths() {
            if let Ok(data) = std::fs::read(&path) {
                if let Some(font) = Self::from_bytes(data, path.display().to_string()) {
                    return Some(font);
                }
            }
        }
        None
    }

    pub fn from_bytes(data: Vec<u8>, source: impl Into<String>) -> Option<Self> {
        if Face::parse(&data, 0).is_ok() {
            Some(Self {
                data,
                source: source.into(),
            })
        } else {
            None
        }
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    fn face(&self) -> Option<Face<'_>> {
        Face::parse(&self.data, 0).ok()
    }

    /// Render an emoji (optionally with a variation selector) into a square pixel-art image.
    pub fn render(&self, emoji: &str, size: u32, outline: bool) -> Result<PixelImage, String> {
        if size == 0 {
            return Err("target size must be positive".into());
        }
        let face = self
            .face()
            .ok_or_else(|| format!("cannot parse emoji font {}", self.source))?;
        let gid = glyph_for_emoji(&face, emoji)
            .ok_or_else(|| format!("emoji {emoji:?} is not in {}", self.source))?;

        let preferred = (size * 3).max(64) as u16;
        let raster = face
            .glyph_raster_image(gid, preferred)
            .or_else(|| face.glyph_raster_image(gid, u16::MAX));

        let rendered = if let Some(raster) = raster {
            let decoded = decode_raster(raster)
                .ok_or_else(|| format!("unsupported bitmap format {:?}", raster.format))?;
            fit_square(decoded, size, outline)
        } else {
            // Vector color glyph (COLR/CPAL) or monochrome outline glyph.
            let hi_res = size * 2;
            let mut painter = ColrPainter::new(&face, hi_res);
            let painted = if face.is_color_glyph(gid) {
                face.paint_color_glyph(
                    gid,
                    0,
                    RgbaColor {
                        red: 255,
                        green: 255,
                        blue: 255,
                        alpha: 255,
                    },
                    &mut painter,
                )
            } else {
                painter.outline_glyph(gid);
                painter.paint(Paint::Solid(RgbaColor {
                    red: 255,
                    green: 255,
                    blue: 255,
                    alpha: 255,
                }));
                Some(())
            };
            if painted.is_none() {
                return Err(format!("cannot rasterize emoji {emoji:?}"));
            }
            let raw = painter
                .rasterize()
                .ok_or_else(|| format!("empty vector emoji {emoji:?}"))?;
            fit_square(raw, size, outline)
        };

        if !rendered.pixels.iter().any(|p| p[3] > 0) {
            return Err(format!("emoji {emoji:?} rendered blank"));
        }
        Ok(rendered)
    }
}

/// Build the starter project from the system emoji theme, falling back to
/// procedural pixel art if no emoji font is installed.
pub fn starter_project() -> PackProject {
    emoji_project().unwrap_or_else(|_| crate::art::pixel_starter_project())
}

/// Build a project where every base role uses its default system emoji.
pub fn emoji_project() -> Result<PackProject, String> {
    let font = EmojiFont::load().ok_or_else(|| "no system emoji font found".to_string())?;
    emoji_project_with(&font)
}

pub fn emoji_project_with(font: &EmojiFont) -> Result<PackProject, String> {
    let mut cursors = Vec::with_capacity(CursorRole::ALL.len());
    for &role in &CursorRole::ALL {
        let emoji = emoji_for_role(role);
        let image = font.render(emoji, BASE_SIZE, true)?;
        let hotspot = hotspot_for_image(&image, hotspot_hint_for_role(role));
        cursors.push(CursorArt {
            role,
            image,
            hotspot,
            emoji: Some(emoji.to_string()),
        });
    }
    Ok(PackProject {
        format_version: PackProject::FORMAT_VERSION,
        name: "System Emoji Pack".to_string(),
        author: String::new(),
        export_sizes: DEFAULT_EXPORT_SIZES.to_vec(),
        cursors,
    })
}

/// Pick the opaque pixel closest to the hinted anchor point, nudged inward so
/// the hotspot stays on the painted glyph.
pub fn hotspot_for_image(image: &PixelImage, hint: HotspotHint) -> (u32, u32) {
    let Some((x0, y0, x1, y1)) = alpha_bbox(image, 96) else {
        return (image.width / 2, image.height / 2);
    };
    let (tx, ty) = hint.target();
    let target_x = x0 as f32 + (x1 - x0) as f32 * tx;
    let target_y = y0 as f32 + (y1 - y0) as f32 * ty;
    let mut best = ((x0 + x1) / 2, (y0 + y1) / 2);
    let mut best_dist = f32::MAX;
    for y in y0..=y1 {
        for x in x0..=x1 {
            if image.get(x, y).is_none_or(|p| p[3] < 128) {
                continue;
            }
            let d = (x as f32 - target_x).powi(2) + (y as f32 - target_y).powi(2);
            if d < best_dist {
                best_dist = d;
                best = (x, y);
            }
        }
    }
    best
}

fn alpha_bbox(image: &PixelImage, threshold: u8) -> Option<(u32, u32, u32, u32)> {
    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
    for y in 0..image.height {
        for x in 0..image.width {
            if image.get(x, y).is_some_and(|p| p[3] >= threshold) {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
        }
    }
    (x0 <= x1 && y0 <= y1).then_some((x0, y0, x1, y1))
}

/// Crop to opaque bounds and area-resample into a centered square canvas.
fn fit_square(src: PixelImage, target: u32, outline: bool) -> PixelImage {
    let Some((x0, y0, x1, y1)) = alpha_bbox(&src, 16) else {
        return PixelImage::transparent(target, target);
    };
    let (cw, ch) = (x1 - x0 + 1, y1 - y0 + 1);
    let mut cropped = PixelImage::transparent(cw, ch);
    for y in 0..ch {
        for x in 0..cw {
            cropped.set(x, y, src.get(x + x0, y + y0).unwrap_or_default());
        }
    }
    let avail = target as f32 * 0.88;
    let scale = avail / cw.max(ch) as f32;
    let w = (cw as f32 * scale).round() as u32;
    let h = (ch as f32 * scale).round() as u32;
    let resized = cropped.resize_area(w.max(1).min(target), h.max(1).min(target));
    let ox = (target - resized.width) / 2;
    let oy = (target - resized.height) / 2;
    let mut out = PixelImage::transparent(target, target);
    for y in 0..resized.height {
        for x in 0..resized.width {
            out.set(x + ox, y + oy, resized.get(x, y).unwrap_or_default());
        }
    }
    if outline {
        out = out.add_outline(OUTLINE);
    }
    out
}

fn glyph_for_emoji(face: &Face<'_>, emoji: &str) -> Option<GlyphId> {
    let mut chars = emoji.trim().chars();
    let first = chars.next()?;
    let variation = chars.next();
    if variation == Some('\u{FE0F}') {
        if let Some(gid) = face.glyph_variation_index(first, '\u{FE0F}') {
            return Some(gid);
        }
    }
    face.glyph_index(first)
        .or_else(|| face.glyph_variation_index(first, '\u{FE0F}'))
}

/// Un-premultiply a 0..255 channel of a premultiplied value.
fn unpremultiply(v: u32, a: u32) -> u8 {
    ((v * 255 + a / 2) / a).min(255) as u8
}

fn decode_raster(img: RasterGlyphImage<'_>) -> Option<PixelImage> {
    match img.format {
        RasterImageFormat::PNG => {
            let decoded = image::load_from_memory(img.data).ok()?.to_rgba8();
            let (w, h) = decoded.dimensions();
            let pixels = decoded
                .as_chunks::<4>()
                .0
                .iter()
                .map(|c| [c[0], c[1], c[2], c[3]])
                .collect();
            Some(PixelImage {
                width: w,
                height: h,
                pixels,
            })
        }
        RasterImageFormat::BitmapPremulBgra32 => {
            let total = img.data.len() / 4;
            let w = img.width as usize;
            let h = img.height as usize;
            if w == 0 || h == 0 || w * h != total {
                return None;
            }
            let pixels = img.data[..w * h * 4]
                .as_chunks::<4>()
                .0
                .iter()
                .map(|c| {
                    let (b, g, r, a) = (c[0] as u32, c[1] as u32, c[2] as u32, c[3] as u32);
                    if a == 0 {
                        [0, 0, 0, 0]
                    } else {
                        [
                            unpremultiply(r, a),
                            unpremultiply(g, a),
                            unpremultiply(b, a),
                            a as u8,
                        ]
                    }
                })
                .collect();
            Some(PixelImage {
                width: w as u32,
                height: h as u32,
                pixels,
            })
        }
        RasterImageFormat::BitmapGray8 => {
            let w = img.width as usize;
            let h = img.height as usize;
            if w == 0 || h == 0 || img.data.len() < w * h {
                return None;
            }
            let pixels = img.data[..w * h]
                .iter()
                .map(|&a| [255, 255, 255, a])
                .collect();
            Some(PixelImage {
                width: w as u32,
                height: h as u32,
                pixels,
            })
        }
        _ => None,
    }
}

fn candidate_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    #[cfg(target_os = "macos")]
    {
        paths.push(PathBuf::from("/System/Library/Fonts/Apple Color Emoji.ttc"));
        paths.push(PathBuf::from("/Library/Fonts/Apple Color Emoji.ttc"));
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(root) = std::env::var("WINDIR") {
            paths.push(Path::new(&root).join("Fonts/seguiemj.ttf"));
        }
        paths.push(PathBuf::from(r"C:\Windows\Fonts\seguiemj.ttf"));
    }
    #[cfg(target_os = "linux")]
    {
        // fontconfig knows the user's configured emoji font.
        if let Ok(out) = std::process::Command::new("fc-match")
            .args(["-f", "%{file}\n", "emoji"])
            .output()
        {
            if out.status.success() {
                if let Ok(text) = String::from_utf8(out.stdout) {
                    for line in text.lines() {
                        let p = PathBuf::from(line.trim());
                        if p.is_file() {
                            paths.push(p);
                        }
                    }
                }
            }
        }
    }
    // Cross-platform fallback: scan common font directories for emoji fonts.
    let dirs: Vec<PathBuf> = [
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share/fonts")),
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".fonts")),
        Some(PathBuf::from("/usr/share/fonts")),
        Some(PathBuf::from("/usr/local/share/fonts")),
    ]
    .into_iter()
    .flatten()
    .collect();
    for dir in dirs {
        collect_emoji_fonts(&dir, &mut paths, 0);
    }
    paths
}

fn collect_emoji_fonts(dir: &Path, out: &mut Vec<PathBuf>, depth: u32) {
    if depth > 4 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut children: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
    children.sort();
    for path in children {
        if path.is_dir() {
            collect_emoji_fonts(&path, out, depth + 1);
        } else if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            let lower = name.to_ascii_lowercase();
            if (lower.contains("emoji") || lower.contains("seguiemj"))
                && ["ttf", "otf", "ttc"]
                    .iter()
                    .any(|ext| lower.ends_with(&format!(".{ext}")))
            {
                out.push(path);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// COLR / CPAL vector color glyph rasterizer
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Affine(Transform);

impl Affine {
    fn identity() -> Self {
        Self(Transform::new(1.0, 0.0, 0.0, 1.0, 0.0, 0.0))
    }

    fn apply(self, x: f32, y: f32) -> (f32, f32) {
        let t = self.0;
        (t.a * x + t.c * y + t.e, t.b * x + t.d * y + t.f)
    }

    fn compose(self, inner: Self) -> Self {
        let o = self.0;
        let i = inner.0;
        Self(Transform::new(
            o.a * i.a + o.c * i.b,
            o.b * i.a + o.d * i.b,
            o.a * i.c + o.c * i.d,
            o.b * i.c + o.d * i.d,
            o.a * i.e + o.c * i.f + o.e,
            o.b * i.e + o.d * i.f + o.f,
        ))
    }
}

struct Flatten<'a> {
    out: &'a mut Vec<Polygon>,
    cur: (f32, f32),
}

impl Flatten<'_> {
    fn push(&mut self, p: (f32, f32)) {
        if let Some(last) = self.out.last_mut() {
            last.push(p);
        } else {
            self.out.push(vec![p]);
        }
        self.cur = p;
    }
}

impl OutlineBuilder for Flatten<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        if self.out.last().is_some_and(|p| !p.is_empty()) {
            self.out.push(Vec::new());
        }
        self.push((x, y));
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.push((x, y));
    }

    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        let (x0, y0) = self.cur;
        for step in 1..=6 {
            let t = step as f32 / 6.0;
            let u = 1.0 - t;
            self.push((
                u * u * x0 + 2.0 * u * t * cx + t * t * x,
                u * u * y0 + 2.0 * u * t * cy + t * t * y,
            ));
        }
    }

    fn curve_to(&mut self, c1x: f32, c1y: f32, c2x: f32, c2y: f32, x: f32, y: f32) {
        let (x0, y0) = self.cur;
        for step in 1..=8 {
            let t = step as f32 / 8.0;
            let u = 1.0 - t;
            self.push((
                u * u * u * x0 + 3.0 * u * u * t * c1x + 3.0 * u * t * t * c2x + t * t * t * x,
                u * u * u * y0 + 3.0 * u * u * t * c1y + 3.0 * u * t * t * c2y + t * t * t * y,
            ));
        }
    }

    fn close(&mut self) {}
}

type Polygon = Vec<(f32, f32)>;
type Layer = (Vec<Polygon>, [u8; 4]);

struct ColrPainter<'a, 'f> {
    face: &'f Face<'a>,
    size: u32,
    layers: Vec<Layer>,
    stored: Vec<Polygon>,
    transform: Affine,
    stack: Vec<Affine>,
}

impl<'a, 'f> ColrPainter<'a, 'f> {
    fn new(face: &'f Face<'a>, size: u32) -> Self {
        Self {
            face,
            size,
            layers: Vec::new(),
            stored: Vec::new(),
            transform: Affine::identity(),
            stack: Vec::new(),
        }
    }

    /// Composite all collected vector layers into an unpremultiplied RGBA canvas.
    fn rasterize(&self) -> Option<PixelImage> {
        let mut min_x = f32::MAX;
        let mut min_y = f32::MAX;
        let mut max_x = f32::MIN;
        let mut max_y = f32::MIN;
        for (polys, _) in &self.layers {
            for poly in polys {
                for &(x, y) in poly {
                    min_x = min_x.min(x);
                    min_y = min_y.min(y);
                    max_x = max_x.max(x);
                    max_y = max_y.max(y);
                }
            }
        }
        if min_x > max_x || min_y > max_y {
            return None;
        }
        let pad = self.size as f32 * 0.04;
        let avail = (self.size as f32 - 2.0 * pad).max(1.0);
        let scale = avail / (max_x - min_x).max(max_y - min_y).max(1.0);
        let ox = pad + (avail - (max_x - min_x) * scale) * 0.5 - min_x * scale;
        let oy = pad + (avail - (max_y - min_y) * scale) * 0.5;

        // Premultiplied RGBA accumulation buffer (0..=1).
        let mut buf = vec![[0.0f32; 4]; (self.size * self.size) as usize];
        for (polys, color) in &self.layers {
            let scale_a = color[3] as f32 / 255.0;
            if scale_a <= 0.0 {
                continue;
            }
            let src = [
                color[0] as f32 / 255.0 * scale_a,
                color[1] as f32 / 255.0 * scale_a,
                color[2] as f32 / 255.0 * scale_a,
                scale_a,
            ];
            for poly in polys {
                let px: Vec<(f32, f32)> = poly
                    .iter()
                    .map(|&(x, y)| (ox + x * scale, oy + (max_y - y) * scale))
                    .collect();
                if px.len() < 3 {
                    continue;
                }
                let bx0 =
                    (px.iter().map(|p| p.0).fold(f32::MAX, f32::min).floor() as i32).max(0) as u32;
                let bx1 = (px.iter().map(|p| p.0).fold(f32::MIN, f32::max).ceil() as i32)
                    .min(self.size as i32 - 1)
                    .max(0) as u32;
                let by0 =
                    (px.iter().map(|p| p.1).fold(f32::MAX, f32::min).floor() as i32).max(0) as u32;
                let by1 = (px.iter().map(|p| p.1).fold(f32::MIN, f32::max).ceil() as i32)
                    .min(self.size as i32 - 1)
                    .max(0) as u32;
                for y in by0..=by1 {
                    for x in bx0..=bx1 {
                        let mut hits = 0.0;
                        for (dy, dx) in [(0.25, 0.25), (0.25, 0.75), (0.75, 0.25), (0.75, 0.75)] {
                            if winding_inside(&px, x as f32 + dx, y as f32 + dy) {
                                hits += 0.25;
                            }
                        }
                        if hits <= 0.0 {
                            continue;
                        }
                        let a = hits * src[3];
                        let idx = (y * self.size + x) as usize;
                        let dst = &mut buf[idx];
                        for c in 0..4 {
                            dst[c] = src[c] * hits + dst[c] * (1.0 - a);
                        }
                    }
                }
            }
        }
        let pixels = buf
            .iter()
            .map(|&p| {
                if p[3] <= 0.0001 {
                    [0, 0, 0, 0]
                } else {
                    [
                        (p[0] / p[3] * 255.0).clamp(0.0, 255.0).round() as u8,
                        (p[1] / p[3] * 255.0).clamp(0.0, 255.0).round() as u8,
                        (p[2] / p[3] * 255.0).clamp(0.0, 255.0).round() as u8,
                        (p[3] * 255.0).clamp(0.0, 255.0).round() as u8,
                    ]
                }
            })
            .collect();
        Some(PixelImage {
            width: self.size,
            height: self.size,
            pixels,
        })
    }
}

fn winding_inside(poly: &[(f32, f32)], qx: f32, qy: f32) -> bool {
    let mut winding = 0i32;
    for pair in poly.windows(2) {
        let (x1, y1) = pair[0];
        let (x2, y2) = pair[1];
        let cross = (x2 - x1) * (qy - y1) - (qx - x1) * (y2 - y1);
        if y1 <= qy {
            if y2 > qy && cross > 0.0 {
                winding += 1;
            }
        } else if y2 <= qy && cross < 0.0 {
            winding -= 1;
        }
    }
    winding != 0
}

fn average_color(stops: impl Iterator<Item = ttf_parser::colr::ColorStop>) -> [u8; 4] {
    let (mut r, mut g, mut b, mut a, mut n) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for s in stops {
        r += s.color.red as f32;
        g += s.color.green as f32;
        b += s.color.blue as f32;
        a += s.color.alpha as f32;
        n += 1.0;
    }
    if n <= 0.0 {
        return [255, 255, 255, 255];
    }
    [
        (r / n).round() as u8,
        (g / n).round() as u8,
        (b / n).round() as u8,
        (a / n).round() as u8,
    ]
}

impl<'a> Painter<'a> for ColrPainter<'a, '_> {
    fn outline_glyph(&mut self, glyph_id: GlyphId) {
        let mut raw: Vec<Polygon> = Vec::new();
        let _ = self.face.outline_glyph(
            glyph_id,
            &mut Flatten {
                out: &mut raw,
                cur: (0.0, 0.0),
            },
        );
        self.stored = raw
            .into_iter()
            .map(|poly| {
                poly.into_iter()
                    .map(|(x, y)| self.transform.apply(x, y))
                    .collect()
            })
            .filter(|p: &Polygon| p.len() >= 3)
            .collect();
    }

    fn paint(&mut self, paint: Paint<'a>) {
        let color = match paint {
            Paint::Solid(c) => [c.red, c.green, c.blue, c.alpha],
            Paint::LinearGradient(g) => average_color(g.stops(0)),
            Paint::RadialGradient(g) => average_color(g.stops(0)),
            Paint::SweepGradient(g) => average_color(g.stops(0)),
        };
        if !self.stored.is_empty() {
            self.layers.push((std::mem::take(&mut self.stored), color));
        }
    }

    fn push_clip(&mut self) {}
    fn push_clip_box(&mut self, _clipbox: ttf_parser::colr::ClipBox) {}
    fn pop_clip(&mut self) {}
    fn push_layer(&mut self, _mode: ttf_parser::colr::CompositeMode) {}
    fn pop_layer(&mut self) {}

    fn push_transform(&mut self, transform: Transform) {
        self.stack.push(self.transform);
        self.transform = self.transform.compose(Affine(transform));
    }

    fn pop_transform(&mut self) {
        if let Some(prev) = self.stack.pop() {
            self.transform = prev;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn role_emoji_table_is_complete() {
        assert_eq!(ROLE_EMOJI.len(), 17);
        for &role in &CursorRole::ALL {
            assert!(ROLE_EMOJI.iter().any(|(r, _, _)| *r == role));
        }
    }

    #[test]
    fn emoji_starter_uses_system_font_when_present() {
        let Some(font) = EmojiFont::load() else {
            eprintln!("No system emoji font available; skipping rasterization check");
            return;
        };
        let project = emoji_project_with(&font).expect("render all 17 role emojis");
        assert_eq!(project.cursors.len(), 17);
        for art in &project.cursors {
            assert_eq!((art.image.width, art.image.height), (BASE_SIZE, BASE_SIZE));
            assert!(
                art.image.pixels.iter().any(|p| p[3] > 0),
                "{:?} blank",
                art.role
            );
            assert!(art.hotspot.0 < BASE_SIZE && art.hotspot.1 < BASE_SIZE);
            assert!(art.emoji.is_some());
        }
    }

    #[test]
    fn hotspot_follows_hint() {
        let mut img = PixelImage::transparent(32, 32);
        for x in 20..=28 {
            for y in 10..=20 {
                img.set(x, y, [255, 0, 0, 255]);
            }
        }
        let (hx, hy) = hotspot_for_image(&img, HotspotHint::Right);
        assert!(hx >= 24 && (10..=20).contains(&hy), "got ({hx}, {hy})");
    }
}
