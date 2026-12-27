//! Procedural fallback pixel art for the 17 base cursors.
//! Used when no system color emoji font is available, or when the user chooses
//! "Pixel starter" instead of the default system emoji set.

use crate::pack::{CursorArt, CursorRole, PackProject, PixelImage};

pub const OUTLINE: [u8; 4] = [18, 24, 34, 255];
pub const WHITE: [u8; 4] = [255, 255, 255, 255];
pub const ACCENT: [u8; 4] = [56, 189, 248, 255];
pub const SHADE: [u8; 4] = [148, 163, 184, 255];
pub const RED: [u8; 4] = [239, 68, 68, 255];

pub const BASE_SIZE: u32 = 32;
pub const DEFAULT_EXPORT_SIZES: [u32; 4] = [24, 32, 48, 64];

/// Default starter project: derived from the host system emoji theme.
pub fn starter_project() -> PackProject {
    crate::emoji::starter_project()
}

/// Hand-drawn procedural Windows-style starter set (fallback / alternative).
pub fn pixel_starter_project() -> PackProject {
    let cursors = CursorRole::ALL
        .iter()
        .map(|&role| CursorArt::new(role, starter_cursor(role), role.default_hotspot()))
        .collect();

    PackProject {
        format_version: PackProject::FORMAT_VERSION,
        name: "My Pixel Pack".to_string(),
        author: String::new(),
        export_sizes: DEFAULT_EXPORT_SIZES.to_vec(),
        cursors,
    }
}

pub fn starter_cursor(role: CursorRole) -> PixelImage {
    let mut img = PixelImage::transparent(BASE_SIZE, BASE_SIZE);
    match role {
        CursorRole::Arrow => arrow(&mut img, 3, 1, 1.0),
        CursorRole::Help => {
            arrow(&mut img, 2, 1, 0.85);
            bubble(&mut img, 22, 22, 7);
            question_mark(&mut img, 22, 22);
            img = img.add_outline(OUTLINE);
        }
        CursorRole::AppStarting => {
            arrow(&mut img, 2, 1, 0.72);
            busy_ring(&mut img, 22, 22, 7);
        }
        CursorRole::Wait => hourglass(&mut img),
        CursorRole::Crosshair => crosshair(&mut img),
        CursorRole::IBeam => ibeam(&mut img),
        CursorRole::NWPen => pen(&mut img),
        CursorRole::No => forbidden(&mut img),
        CursorRole::SizeNS => double_arrow(&mut img, 0.0, false),
        CursorRole::SizeWE => double_arrow(&mut img, std::f64::consts::FRAC_PI_2, false),
        CursorRole::SizeNWSE => double_arrow(&mut img, std::f64::consts::FRAC_PI_4, true),
        CursorRole::SizeNESW => double_arrow(&mut img, -std::f64::consts::FRAC_PI_4, true),
        CursorRole::SizeAll => move_arrows(&mut img),
        CursorRole::UpArrow => up_arrow(&mut img),
        CursorRole::Hand => hand(&mut img),
        CursorRole::Pin => pin(&mut img),
        CursorRole::Person => person(&mut img),
    }
    img
}

// ---------------------------------------------------------------------------
// Pixel-art drawing helpers
// ---------------------------------------------------------------------------

fn fill_polygon(img: &mut PixelImage, pts: &[(i32, i32)], color: [u8; 4]) {
    if pts.len() < 3 {
        return;
    }
    let min_y = pts.iter().map(|p| p.1).min().unwrap().max(0) as u32;
    let max_y = pts
        .iter()
        .map(|p| p.1)
        .max()
        .unwrap()
        .min(img.height as i32 - 1) as u32;
    for y in min_y..=max_y {
        let yf = y as f64 + 0.5;
        let mut xs: Vec<f64> = Vec::new();
        for i in 0..pts.len() {
            let (x0, y0) = pts[i];
            let (x1, y1) = pts[(i + 1) % pts.len()];
            let (y0f, y1f) = (y0 as f64, y1 as f64);
            if (y0f <= yf && y1f > yf) || (y1f <= yf && y0f > yf) {
                let t = (yf - y0f) / (y1f - y0f);
                xs.push(x0 as f64 + t * (x1 - x0) as f64);
            }
        }
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        for pair in xs.as_chunks::<2>().0 {
            let start = pair[0].ceil() as i32;
            let end = pair[1].ceil() as i32 - 1;
            for x in start..=end {
                if x >= 0 {
                    img.set(x as u32, y, color);
                }
            }
        }
    }
}

fn polyline(img: &mut PixelImage, pts: &[(i32, i32)], color: [u8; 4]) {
    for w in pts.windows(2) {
        img.draw_line(w[0].0, w[0].1, w[1].0, w[1].1, color, 1);
    }
}

fn disc(img: &mut PixelImage, cx: i32, cy: i32, r: i32, color: [u8; 4]) {
    for y in 0..img.height as i32 {
        for x in 0..img.width as i32 {
            let dx = x - cx;
            let dy = y - cy;
            if dx * dx + dy * dy <= r * r {
                img.set(x as u32, y as u32, color);
            }
        }
    }
}

fn ring(img: &mut PixelImage, cx: i32, cy: i32, r: f64, thickness: f64, color: [u8; 4]) {
    for y in 0..img.height as i32 {
        for x in 0..img.width as i32 {
            let d = ((x - cx) as f64).hypot((y - cy) as f64);
            if (d - r).abs() <= thickness / 2.0 {
                img.set(x as u32, y as u32, color);
            }
        }
    }
}

fn transform(pts: &[(i32, i32)], origin: (i32, i32), scale: f64) -> Vec<(i32, i32)> {
    pts.iter()
        .map(|&(x, y)| {
            (
                origin.0 + (x as f64 * scale).round() as i32,
                origin.1 + (y as f64 * scale).round() as i32,
            )
        })
        .collect()
}

fn arrow(img: &mut PixelImage, ox: i32, oy: i32, scale: f64) {
    let pts = transform(
        &[
            (0, 0),
            (0, 22),
            (6, 16),
            (11, 26),
            (15, 24),
            (10, 15),
            (20, 15),
        ],
        (ox, oy),
        scale,
    );
    fill_polygon(img, &pts, WHITE);
    polyline(img, &pts, OUTLINE);
    img.draw_line(ox, oy + 2, ox, oy + (18.0 * scale) as i32, WHITE, 1);
}

fn bubble(img: &mut PixelImage, cx: i32, cy: i32, r: i32) {
    disc(img, cx, cy, r, WHITE);
    ring(img, cx, cy, r as f64, 1.6, OUTLINE);
    fill_polygon(
        img,
        &[
            (cx - 5, cy + r - 2),
            (cx - 7, cy + r + 4),
            (cx - 1, cy + r - 1),
        ],
        WHITE,
    );
    polyline(
        img,
        &[
            (cx - 5, cy + r - 2),
            (cx - 7, cy + r + 4),
            (cx - 1, cy + r - 1),
        ],
        OUTLINE,
    );
    // Repaint inside of bubble over the tail overlap.
    disc(img, cx, cy, r - 1, WHITE);
    ring(img, cx, cy, r as f64, 1.6, OUTLINE);
}

fn question_mark(img: &mut PixelImage, cx: i32, cy: i32) {
    let pts = [
        (cx - 3, cy - 3),
        (cx - 2, cy - 5),
        (cx + 1, cy - 5),
        (cx + 3, cy - 3),
        (cx + 3, cy - 1),
        (cx, cy + 1),
        (cx, cy + 3),
    ];
    polyline(img, &pts, ACCENT);
    img.set(cx as u32, cy as u32 + 6, ACCENT);
    img.set(cx as u32 + 1, cy as u32 + 6, ACCENT);
}

fn busy_ring(img: &mut PixelImage, cx: i32, cy: i32, r: i32) {
    for y in 0..img.height as i32 {
        for x in 0..img.width as i32 {
            let dx = x - cx;
            let dy = y - cy;
            let d = ((dx as f64).hypot(dy as f64)).round() as i32;
            if (r - 1..=r + 1).contains(&d) {
                let sector = (((dy as f64).atan2(dx as f64) + std::f64::consts::TAU) * 4.0
                    / std::f64::consts::TAU) as i32
                    % 8;
                if sector % 2 == 0 {
                    img.set(x as u32, y as u32, ACCENT);
                }
            }
        }
    }
}

fn hourglass(img: &mut PixelImage) {
    let outer = [
        (9, 4),
        (23, 4),
        (23, 7),
        (18, 15),
        (23, 25),
        (23, 28),
        (9, 28),
        (9, 25),
        (14, 15),
        (9, 7),
    ];
    fill_polygon(img, &outer, WHITE);
    polyline(img, &outer, OUTLINE);
    // Sand in bottom bulb
    fill_polygon(img, &[(12, 24), (20, 24), (22, 26), (10, 26)], ACCENT);
    // Falling grain
    img.draw_line(16, 15, 16, 22, ACCENT, 1);
    // Top cap highlight
    img.draw_line(10, 5, 22, 5, OUTLINE, 1);
    img.draw_line(10, 27, 22, 27, OUTLINE, 1);
}

fn crosshair(img: &mut PixelImage) {
    img.draw_line(16, 3, 16, 12, OUTLINE, 1);
    img.draw_line(16, 20, 16, 29, OUTLINE, 1);
    img.draw_line(3, 16, 12, 16, OUTLINE, 1);
    img.draw_line(20, 16, 29, 16, OUTLINE, 1);
    img.draw_line(16, 4, 16, 11, ACCENT, 1);
    img.draw_line(16, 21, 16, 28, ACCENT, 1);
    img.draw_line(4, 16, 11, 16, ACCENT, 1);
    img.draw_line(21, 16, 28, 16, ACCENT, 1);
    ring(img, 16, 16, 4.0, 1.2, OUTLINE);
    img.set(16, 16, ACCENT);
}

fn ibeam(img: &mut PixelImage) {
    img.draw_rect(13, 3, 19, 5, OUTLINE, true);
    img.draw_rect(13, 27, 19, 29, OUTLINE, true);
    img.draw_rect(14, 5, 18, 27, OUTLINE, true);
    img.draw_rect(15, 6, 17, 26, WHITE, true);
    img.draw_line(16, 7, 16, 25, ACCENT, 1);
}

fn pen(img: &mut PixelImage) {
    // Diagonal pencil body from bottom-left to top-right
    let body = [(6, 27), (11, 27), (26, 10), (21, 5), (6, 22)];
    fill_polygon(img, &body, ACCENT);
    polyline(img, &body, OUTLINE);
    // Eraser end
    fill_polygon(img, &[(21, 5), (26, 10), (28, 8), (23, 3)], SHADE);
    polyline(
        img,
        &[(21, 5), (26, 10), (28, 8), (23, 3), (21, 5)],
        OUTLINE,
    );
    // Wood tip
    fill_polygon(img, &[(6, 22), (11, 27), (4, 29)], WHITE);
    polyline(img, &[(6, 22), (11, 27), (4, 29), (6, 22)], OUTLINE);
    img.set(4, 29, OUTLINE);
}

fn forbidden(img: &mut PixelImage) {
    ring(img, 16, 16, 12.0, 3.0, OUTLINE);
    ring(img, 16, 16, 12.0, 1.2, WHITE);
    img.draw_line(8, 8, 24, 24, OUTLINE, 3);
    img.draw_line(8, 8, 24, 24, RED, 1);
}

fn double_arrow(img: &mut PixelImage, angle: f64, short: bool) {
    let arm = if short { 11 } else { 12 };
    let head = 5;
    let wide = 3;
    let mut pts = Vec::new();
    let ca = angle.cos();
    let sa = angle.sin();
    let rot = |u: f64, v: f64| -> (i32, i32) {
        (
            (16.0 + u * ca - v * sa).round() as i32,
            (16.0 + u * sa + v * ca).round() as i32,
        )
    };
    // Build a double-headed arrow along local +u/-u axis.
    pts.push(rot(arm as f64, 0.0));
    pts.push(rot((arm - head) as f64, -wide as f64));
    pts.push(rot((arm - head) as f64, -1.0));
    pts.push(rot(-(arm - head) as f64, -1.0));
    pts.push(rot(-(arm - head) as f64, -wide as f64));
    pts.push(rot(-arm as f64, 0.0));
    pts.push(rot(-(arm - head) as f64, wide as f64));
    pts.push(rot(-(arm - head) as f64, 1.0));
    pts.push(rot((arm - head) as f64, 1.0));
    pts.push(rot((arm - head) as f64, wide as f64));
    fill_polygon(img, &pts, WHITE);
    polyline(img, &pts, OUTLINE);
    polyline(img, &pts, OUTLINE);
    img.draw_line(
        rot(-(arm - head - 1) as f64, 0.0).0,
        rot(-(arm - head - 1) as f64, 0.0).1,
        rot((arm - head - 1) as f64, 0.0).0,
        rot((arm - head - 1) as f64, 0.0).1,
        ACCENT,
        1,
    );
}

fn move_arrows(img: &mut PixelImage) {
    let shafts = [
        ((16, 3), (16, 12)),
        ((16, 20), (16, 29)),
        ((3, 16), (12, 16)),
        ((20, 16), (29, 16)),
    ];
    for (a, b) in shafts {
        img.draw_line(a.0, a.1, b.0, b.1, OUTLINE, 3);
        img.draw_line(a.0, a.1, b.0, b.1, WHITE, 1);
    }
    let heads = [
        [(16, 2), (12, 7), (20, 7)],
        [(16, 30), (12, 25), (20, 25)],
        [(2, 16), (7, 12), (7, 20)],
        [(30, 16), (25, 12), (25, 20)],
    ];
    for poly in heads {
        fill_polygon(img, &poly, WHITE);
        polyline(img, &poly, OUTLINE);
    }
    ring(img, 16, 16, 3.0, 1.5, ACCENT);
}

fn up_arrow(img: &mut PixelImage) {
    let pts = [
        (16, 3),
        (25, 13),
        (20, 13),
        (20, 28),
        (12, 28),
        (12, 13),
        (7, 13),
    ];
    fill_polygon(img, &pts, WHITE);
    polyline(img, &pts, OUTLINE);
    img.draw_line(16, 5, 16, 11, ACCENT, 1);
    img.draw_line(14, 15, 14, 26, SHADE, 1);
}

fn hand(img: &mut PixelImage) {
    // Index finger + palm + folded fingers, classic Windows link hand.
    let outline_pts = [
        (11, 3),
        (14, 3),
        (15, 4),
        (15, 14),
        (17, 13),
        (19, 14),
        (20, 15),
        (21, 14),
        (23, 15),
        (24, 17),
        (25, 19),
        (25, 23),
        (23, 27),
        (20, 29),
        (13, 29),
        (9, 26),
        (7, 22),
        (7, 18),
        (9, 16),
        (11, 16),
    ];
    fill_polygon(img, &outline_pts, WHITE);
    polyline(img, &outline_pts, OUTLINE);
    // Finger crease lines
    img.draw_line(16, 17, 16, 21, OUTLINE, 1);
    img.draw_line(20, 18, 20, 22, OUTLINE, 1);
    img.draw_line(23, 19, 23, 22, OUTLINE, 1);
    img.draw_line(11, 4, 11, 14, ACCENT, 1);
}

fn pin(img: &mut PixelImage) {
    // Classic map/location pin with a center dot.
    disc(img, 16, 12, 9, WHITE);
    ring(img, 16, 12, 9.0, 1.6, OUTLINE);
    fill_polygon(img, &[(10, 18), (22, 18), (16, 29)], WHITE);
    polyline(img, &[(10, 18), (22, 18), (16, 29), (10, 18)], OUTLINE);
    disc(img, 16, 12, 3, ACCENT);
    ring(img, 16, 12, 3.0, 1.0, OUTLINE);
}

fn person(img: &mut PixelImage) {
    disc(img, 16, 9, 6, WHITE);
    ring(img, 16, 9, 6.0, 1.6, OUTLINE);
    let shoulders = [(5, 28), (7, 21), (11, 18), (21, 18), (25, 21), (27, 28)];
    fill_polygon(img, &shoulders, WHITE);
    polyline(img, &shoulders, OUTLINE);
    img.draw_line(7, 27, 25, 27, ACCENT, 1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_starter_cursor_has_opaque_pixels_and_valid_hotspot() {
        for role in CursorRole::ALL {
            let img = starter_cursor(role);
            assert_eq!((img.width, img.height), (BASE_SIZE, BASE_SIZE));
            assert!(
                img.pixels.iter().any(|p| p[3] > 0),
                "cursor {role:?} is blank"
            );
            let (hx, hy) = role.default_hotspot();
            assert!(hx < img.width && hy < img.height);
        }
    }
}
