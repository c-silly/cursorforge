//! Pixel-art editor: tools, color, undo/redo, and the egui canvas widget.

use crate::pack::{CursorArt, PixelImage};
use egui::{pos2, vec2, Color32, ColorImage, Rect, Sense, Shape, TextureHandle, TextureOptions};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Pencil,
    Eraser,
    Fill,
    Eyedropper,
    Line,
    Rect,
    RectFilled,
    Hotspot,
}

impl Tool {
    pub const ALL: [Tool; 8] = [
        Tool::Pencil,
        Tool::Eraser,
        Tool::Fill,
        Tool::Eyedropper,
        Tool::Line,
        Tool::Rect,
        Tool::RectFilled,
        Tool::Hotspot,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Pencil => "Pencil",
            Self::Eraser => "Eraser",
            Self::Fill => "Bucket",
            Self::Eyedropper => "Eyedropper",
            Self::Line => "Line",
            Self::Rect => "Rectangle",
            Self::RectFilled => "Filled Rect",
            Self::Hotspot => "Hotspot",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Self::Pencil => "Drag to paint. Right-click sets the hotspot.",
            Self::Eraser => "Drag to erase to transparent. Right-click sets the hotspot.",
            Self::Fill => "Click to flood-fill a connected area.",
            Self::Eyedropper => "Click a pixel to pick its RGBA color.",
            Self::Line => "Drag from start to end to draw a line.",
            Self::Rect => "Drag to draw an outline rectangle.",
            Self::RectFilled => "Drag to draw a filled rectangle.",
            Self::Hotspot => "Click or drag to place the pointer's hot spot.",
        }
    }
}

pub const DEFAULT_PALETTE: [[u8; 4]; 20] = [
    [15, 23, 42, 255],    // slate-900
    [51, 65, 85, 255],    // slate-700
    [148, 163, 184, 255], // slate-400
    [241, 245, 249, 255], // slate-100
    [255, 255, 255, 255], // white
    [239, 68, 68, 255],   // red
    [249, 115, 22, 255],  // orange
    [250, 204, 21, 255],  // yellow
    [34, 197, 94, 255],   // green
    [20, 184, 166, 255],  // teal
    [56, 189, 248, 255],  // sky
    [59, 130, 246, 255],  // blue
    [99, 102, 241, 255],  // indigo
    [168, 85, 247, 255],  // purple
    [236, 72, 153, 255],  // pink
    [120, 53, 15, 255],   // brown
    [0, 0, 0, 128],       // translucent black
    [255, 255, 255, 128], // translucent white
    [56, 189, 248, 128],  // translucent sky
    [0, 0, 0, 0],         // transparent
];

pub struct EditorState {
    pub tool: Tool,
    pub color: [u8; 4],
    pub brush: u32,
    pub zoom: f32,
    pub show_grid: bool,
    pub show_hotspot: bool,
    pub checker: bool,
    pub palette: Vec<[u8; 4]>,
    pub hex_input: String,
    undo: Vec<CursorArt>,
    redo: Vec<CursorArt>,
    drag_start: Option<(i32, i32)>,
    last_pixel: Option<(i32, i32)>,
    stroke_open: bool,
    texture: Option<TextureHandle>,
    cached_pixels: Vec<[u8; 4]>,
    cached_size: (u32, u32),
}

impl EditorState {
    pub fn new() -> Self {
        let color = DEFAULT_PALETTE[0];
        Self {
            tool: Tool::Pencil,
            color,
            brush: 1,
            zoom: 10.0,
            show_grid: true,
            show_hotspot: true,
            checker: true,
            palette: DEFAULT_PALETTE.to_vec(),
            hex_input: hex_string(color),
            undo: Vec::new(),
            redo: Vec::new(),
            drag_start: None,
            last_pixel: None,
            stroke_open: false,
            texture: None,
            cached_pixels: Vec::new(),
            cached_size: (0, 0),
        }
    }

    pub fn set_color(&mut self, color: [u8; 4]) {
        self.color = color;
        self.hex_input = hex_string(color);
    }

    pub fn push_undo(&mut self, art: &CursorArt) {
        self.undo.push(art.clone());
        if self.undo.len() > 80 {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    pub fn undo(&mut self, art: &mut CursorArt) -> bool {
        if let Some(prev) = self.undo.pop() {
            self.redo.push(art.clone());
            *art = prev;
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self, art: &mut CursorArt) -> bool {
        if let Some(next) = self.redo.pop() {
            self.undo.push(art.clone());
            *art = next;
            true
        } else {
            false
        }
    }

    pub fn clear_history(&mut self) {
        self.undo.clear();
        self.redo.clear();
        self.drag_start = None;
        self.last_pixel = None;
        self.stroke_open = false;
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn remember_swatch(&mut self, color: [u8; 4]) {
        if !self.palette.contains(&color) {
            if self.palette.len() >= 32 {
                self.palette.truncate(24);
            }
            self.palette.insert(0, color);
        }
    }

    fn texture(&mut self, ctx: &egui::Context, image: &PixelImage) -> egui::TextureId {
        let size = (image.width, image.height);
        if self.texture.is_none() || self.cached_size != size || self.cached_pixels != image.pixels
        {
            let color_image = ColorImage::from_rgba_unmultiplied(
                [image.width as usize, image.height as usize],
                &image.rgba_bytes(),
            );
            match &mut self.texture {
                Some(tex) => tex.set(color_image, TextureOptions::NEAREST),
                None => {
                    self.texture = Some(ctx.load_texture(
                        "cursorforge-canvas",
                        color_image,
                        TextureOptions::NEAREST,
                    ));
                }
            }
            self.cached_pixels = image.pixels.clone();
            self.cached_size = size;
        }
        self.texture.as_ref().unwrap().id()
    }
}

pub fn hex_string(color: [u8; 4]) -> String {
    if color[3] == 255 {
        format!("#{:02X}{:02X}{:02X}", color[0], color[1], color[2])
    } else {
        format!(
            "#{:02X}{:02X}{:02X}{:02X}",
            color[0], color[1], color[2], color[3]
        )
    }
}

pub fn parse_hex(input: &str) -> Option<[u8; 4]> {
    let s = input.trim().trim_start_matches('#');
    let parse = |s: &str| u8::from_str_radix(s, 16).ok();
    match s.len() {
        3 => Some([
            parse(&s[0..1])? * 17,
            parse(&s[1..2])? * 17,
            parse(&s[2..3])? * 17,
            255,
        ]),
        6 => Some([parse(&s[0..2])?, parse(&s[2..4])?, parse(&s[4..6])?, 255]),
        8 => Some([
            parse(&s[0..2])?,
            parse(&s[2..4])?,
            parse(&s[4..6])?,
            parse(&s[6..8])?,
        ]),
        _ => None,
    }
}

/// Draws the editable pixel canvas (checkerboard + art + hotspot + grid) and handles input.
/// Returns true if the artwork changed.
pub fn show_canvas(ui: &mut egui::Ui, art: &mut CursorArt, editor: &mut EditorState) -> bool {
    let cell = editor.zoom.max(1.0);
    let w = art.image.width;
    let h = art.image.height;
    let size = vec2(w as f32 * cell, h as f32 * cell);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let painter = ui.painter();

    // Checkerboard background
    if editor.checker {
        let check = (cell * 2.0).max(8.0);
        let mut row = 0;
        let mut y = rect.min.y;
        while y < rect.max.y {
            let mut col = 0;
            let mut x = rect.min.x;
            while x < rect.max.x {
                let c = if (row + col) % 2 == 0 {
                    Color32::from_gray(224)
                } else {
                    Color32::from_gray(246)
                };
                painter.rect_filled(
                    Rect::from_min_size(
                        pos2(x, y),
                        vec2(check.min(rect.max.x - x), check.min(rect.max.y - y)),
                    ),
                    0.0,
                    c,
                );
                x += check;
                col += 1;
            }
            y += check;
            row += 1;
        }
    } else {
        painter.rect_filled(rect, 0.0, Color32::from_gray(30));
    }

    let tex_id = editor.texture(ui.ctx(), &art.image);
    painter.add(Shape::image(
        tex_id,
        rect,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        Color32::WHITE,
    ));

    if editor.show_grid && cell >= 6.0 {
        for x in 1..w {
            let px = rect.min.x + x as f32 * cell;
            painter.line_segment(
                [pos2(px, rect.min.y), pos2(px, rect.max.y)],
                egui::Stroke::new(0.5, Color32::from_black_alpha(45)),
            );
        }
        for y in 1..h {
            let py = rect.min.y + y as f32 * cell;
            painter.line_segment(
                [pos2(rect.min.x, py), pos2(rect.max.x, py)],
                egui::Stroke::new(0.5, Color32::from_black_alpha(45)),
            );
        }
    }

    painter.rect_stroke(
        rect,
        0.0,
        egui::Stroke::new(1.0, Color32::from_gray(120)),
        egui::StrokeKind::Inside,
    );

    // Preview for line / rectangle drag
    if let (Some(start), Some(pos)) = (
        editor.drag_start,
        pointer_pixel(&response, rect, cell, w, h),
    ) {
        if matches!(editor.tool, Tool::Line | Tool::Rect | Tool::RectFilled) {
            let p0 = pixel_center(rect, cell, start.0, start.1);
            let p1 = pixel_center(rect, cell, pos.0, pos.1);
            let stroke = egui::Stroke::new(
                2.0,
                Color32::from_rgba_unmultiplied(
                    editor.color[0],
                    editor.color[1],
                    editor.color[2],
                    180,
                ),
            );
            match editor.tool {
                Tool::Line => {
                    painter.line_segment([p0, p1], stroke);
                }
                _ => {
                    painter.rect_stroke(
                        Rect::from_two_pos(p0, p1).expand(cell * 0.5),
                        0.0,
                        stroke,
                        egui::StrokeKind::Inside,
                    );
                }
            }
        }
    }

    if editor.show_hotspot {
        let hx = rect.min.x + (art.hotspot.0 as f32 + 0.5) * cell;
        let hy = rect.min.y + (art.hotspot.1 as f32 + 0.5) * cell;
        let red = Color32::from_rgb(239, 68, 68);
        let r = (cell * 0.45).max(3.0);
        painter.line_segment(
            [pos2(hx - r, hy), pos2(hx + r, hy)],
            egui::Stroke::new(1.5, red),
        );
        painter.line_segment(
            [pos2(hx, hy - r), pos2(hx, hy + r)],
            egui::Stroke::new(1.5, red),
        );
        painter.circle_stroke(pos2(hx, hy), r, egui::Stroke::new(1.0, Color32::WHITE));
    }

    // Interactions
    let mut changed = false;
    let pixel = pointer_pixel(&response, rect, cell, w, h);
    let secondary = ui.input(|i| i.pointer.secondary_clicked());

    if secondary && response.hovered() {
        if let Some((x, y)) = pixel {
            editor.push_undo(art);
            art.hotspot = (x as u32, y as u32);
            changed = true;
        }
    }

    if response.drag_started() || response.clicked() {
        if let Some((x, y)) = pixel {
            match editor.tool {
                Tool::Hotspot => {
                    editor.push_undo(art);
                    art.hotspot = (x as u32, y as u32);
                    changed = true;
                }
                Tool::Eyedropper => {
                    if let Some(c) = art.image.get(x as u32, y as u32) {
                        if c[3] > 0 {
                            editor.set_color(c);
                        }
                    }
                }
                Tool::Fill => {
                    editor.push_undo(art);
                    art.image.flood_fill(x as u32, y as u32, editor.color);
                    changed = true;
                }
                Tool::Pencil | Tool::Eraser => {
                    editor.push_undo(art);
                    let color = if editor.tool == Tool::Eraser {
                        [0, 0, 0, 0]
                    } else {
                        editor.color
                    };
                    art.image.stamp(x, y, color, editor.brush);
                    editor.last_pixel = Some((x, y));
                    editor.stroke_open = true;
                    changed = true;
                }
                Tool::Line | Tool::Rect | Tool::RectFilled => {
                    editor.drag_start = Some((x, y));
                }
            }
        }
    }

    if response.dragged() {
        if let Some((x, y)) = pixel {
            if editor.tool == Tool::Hotspot && editor.stroke_open {
                art.hotspot = (x as u32, y as u32);
                changed = true;
            } else if matches!(editor.tool, Tool::Pencil | Tool::Eraser) && editor.stroke_open {
                let color = if editor.tool == Tool::Eraser {
                    [0, 0, 0, 0]
                } else {
                    editor.color
                };
                if let Some((lx, ly)) = editor.last_pixel {
                    art.image.draw_line(lx, ly, x, y, color, editor.brush);
                } else {
                    art.image.stamp(x, y, color, editor.brush);
                }
                editor.last_pixel = Some((x, y));
                changed = true;
            }
        }
    }

    if response.drag_stopped() || response.clicked() {
        editor.stroke_open = false;
        editor.last_pixel = None;
        if let (Some((x0, y0)), Some((x1, y1))) = (editor.drag_start, pixel) {
            editor.push_undo(art);
            match editor.tool {
                Tool::Line => art
                    .image
                    .draw_line(x0, y0, x1, y1, editor.color, editor.brush),
                Tool::Rect => art.image.draw_rect(x0, y0, x1, y1, editor.color, false),
                Tool::RectFilled => art.image.draw_rect(x0, y0, x1, y1, editor.color, true),
                _ => {}
            }
            changed = true;
        }
        editor.drag_start = None;
    }

    if response.hovered() {
        response.on_hover_text(format!("{} | Right-click: hotspot", editor.tool.label()));
    }
    changed
}

fn pointer_pixel(
    response: &egui::Response,
    rect: Rect,
    cell: f32,
    w: u32,
    h: u32,
) -> Option<(i32, i32)> {
    let pos = response.interact_pointer_pos()?;
    if pos.x < rect.min.x || pos.y < rect.min.y || pos.x > rect.max.x || pos.y > rect.max.y {
        return None;
    }
    let x = ((pos.x - rect.min.x) / cell).floor() as i32;
    let y = ((pos.y - rect.min.y) / cell).floor() as i32;
    Some((x.clamp(0, w as i32 - 1), y.clamp(0, h as i32 - 1)))
}

fn pixel_center(rect: Rect, cell: f32, x: i32, y: i32) -> egui::Pos2 {
    pos2(
        rect.min.x + (x as f32 + 0.5) * cell,
        rect.min.y + (y as f32 + 0.5) * cell,
    )
}
