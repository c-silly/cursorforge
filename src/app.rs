//! Main egui/eframe application: design, adapt, and install.

use crate::adapt::{
    generate_all, generate_linux, generate_macos, generate_windows, Platform, MACOS_MAP, X11_MAP,
};
use crate::art::{pixel_starter_project, OUTLINE};
use crate::editor::{self, EditorState, Tool};
use crate::emoji::{self, EmojiFont};
use crate::install::{self, InstallReport};
use crate::pack::{CursorArt, CursorRole, PackProject, PixelImage};
use eframe::egui::{
    self, pos2, vec2, Color32, ColorImage, Rect, RichText, TextureHandle, TextureOptions,
};
use std::collections::HashMap;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Design,
    Adapt,
    Install,
}

const EXPORT_SIZE_CHOICES: [u32; 6] = [24, 32, 48, 64, 96, 128];

pub struct CursorForgeApp {
    project: PackProject,
    active: CursorRole,
    editor: EditorState,
    tab: Tab,
    status: String,
    report: Option<InstallReport>,
    dirty: bool,
    last_autosave: Duration,
    thumbs: HashMap<CursorRole, (Vec<[u8; 4]>, TextureHandle)>,
    emoji_font: Option<EmojiFont>,
    emoji_input: String,
}

impl CursorForgeApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::dark());
        let emoji_font = EmojiFont::load();
        let project = Self::load_autosave().unwrap_or_else(|| match &emoji_font {
            Some(font) => {
                emoji::emoji_project_with(font).unwrap_or_else(|_| pixel_starter_project())
            }
            None => pixel_starter_project(),
        });
        let editor = EditorState::new();
        let status = match &emoji_font {
            Some(font) => format!(
                "Base set generated from your system emoji theme: {}",
                font.source()
            ),
            None => "No system emoji font found; using the procedural pixel starter set.".into(),
        };
        Self {
            project,
            active: CursorRole::Arrow,
            editor,
            tab: Tab::Design,
            status,
            report: None,
            dirty: false,
            last_autosave: Duration::from_secs(0),
            thumbs: HashMap::new(),
            emoji_input: emoji::emoji_for_role(CursorRole::Arrow).to_string(),
            emoji_font,
        }
    }

    fn autosave_path() -> std::path::PathBuf {
        install::app_data_dir().join("autosave.json")
    }

    fn load_autosave() -> Option<PackProject> {
        let text = std::fs::read_to_string(Self::autosave_path()).ok()?;
        let mut project: PackProject = serde_json::from_str(&text).ok()?;
        project.ensure_all_roles(32);
        Some(project)
    }

    fn save_autosave(&self) {
        if let Ok(text) = serde_json::to_string_pretty(&self.project) {
            let path = Self::autosave_path();
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(path, text);
        }
    }

    fn active_art(&mut self) -> &mut CursorArt {
        self.project.cursor_mut(self.active).unwrap()
    }

    fn set_status(&mut self, msg: impl Into<String>) {
        self.status = msg.into();
    }

    fn reload_emoji_set(&mut self) {
        let Some(font) = EmojiFont::load() else {
            self.set_status(
                "No system color emoji font found (set CURSORFORGE_EMOJI_FONT to use one)",
            );
            return;
        };
        match emoji::emoji_project_with(&font) {
            Ok(project) => {
                let source = font.source().to_string();
                self.project = project;
                self.emoji_font = Some(font);
                self.emoji_input = emoji::emoji_for_role(self.active).to_string();
                self.editor.clear_history();
                self.dirty = true;
                self.set_status(format!("Reloaded 17 base cursors from {source}"));
            }
            Err(e) => self.set_status(format!("Emoji set failed: {e}")),
        }
    }

    fn apply_emoji_to_active(&mut self, emoji: &str) {
        let font = match &self.emoji_font {
            Some(font) => font,
            None => {
                self.set_status("No system emoji font loaded");
                return;
            }
        };
        let role = self.active;
        match font.render(emoji, crate::art::BASE_SIZE, true) {
            Ok(image) => {
                let hotspot = emoji::hotspot_for_image(&image, emoji::hotspot_hint_for_role(role));
                if let Some(art) = self.project.cursor_mut(role) {
                    self.editor.push_undo(art);
                    art.image = image;
                    art.hotspot = hotspot;
                    art.emoji = Some(emoji.to_string());
                }
                self.emoji_input = emoji.to_string();
                self.dirty = true;
                self.set_status(format!(
                    "Applied {emoji} to {} from {}",
                    role.label(),
                    font.source()
                ));
            }
            Err(e) => self.set_status(e),
        }
    }

    fn select_role(&mut self, role: CursorRole) {
        self.active = role;
        self.emoji_input = self
            .project
            .cursor(role)
            .and_then(|a| a.emoji.clone())
            .unwrap_or_else(|| emoji::emoji_for_role(role).to_string());
        self.editor.clear_history();
    }

    fn save_project_dialog(&mut self) {
        let name = format!("{}.cursorforge.json", self.project.slug());
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name(&name)
            .add_filter("CursorForge project", &["json"])
            .save_file()
        {
            match serde_json::to_string_pretty(&self.project) {
                Ok(text) => match std::fs::write(&path, text) {
                    Ok(()) => self.set_status(format!("Saved project to {}", path.display())),
                    Err(e) => self.set_status(format!("Save failed: {e}")),
                },
                Err(e) => self.set_status(format!("Save failed: {e}")),
            }
        }
    }

    fn open_project_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("CursorForge project", &["json"])
            .pick_file()
        {
            match std::fs::read_to_string(&path) {
                Ok(text) => match serde_json::from_str::<PackProject>(&text) {
                    Ok(mut project) => {
                        project.ensure_all_roles(32);
                        self.project = project;
                        self.editor.clear_history();
                        self.dirty = true;
                        self.set_status(format!("Opened {}", path.display()));
                    }
                    Err(e) => self.set_status(format!("Invalid project: {e}")),
                },
                Err(e) => self.set_status(format!("Read failed: {e}")),
            }
        }
    }

    fn export_zip(&mut self) {
        match generate_all(&self.project).and_then(|pack| pack.to_zip()) {
            Ok(zip) => {
                let name = format!("{}-cursor-pack.zip", self.project.slug());
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name(&name)
                    .add_filter("ZIP archive", &["zip"])
                    .save_file()
                {
                    match std::fs::write(&path, zip) {
                        Ok(()) => self.set_status(format!(
                            "Exported Windows, Linux & macOS packs to {}",
                            path.display()
                        )),
                        Err(e) => self.set_status(format!("Export failed: {e}")),
                    }
                }
            }
            Err(e) => self.set_status(format!("Export failed: {e}")),
        }
    }

    fn export_platform(&mut self, platform: Platform) {
        let result = match platform {
            Platform::Windows => generate_windows(&self.project).map(|p| (p, "windows")),
            Platform::Linux => generate_linux(&self.project).map(|p| (p, "linux")),
            Platform::Macos => generate_macos(&self.project).map(|p| (p, "macos")),
        };
        let (pack, sub) = match result {
            Ok(v) => v,
            Err(e) => {
                self.set_status(format!("Export failed: {e}"));
                return;
            }
        };
        if let Some(dir) = rfd::FileDialog::new()
            .set_title(format!("Choose folder for {} pack", platform.label()))
            .pick_folder()
        {
            let root = dir.join(sub);
            match pack.write_to(&root) {
                Ok(()) => self.set_status(format!(
                    "Exported {} pack to {}",
                    platform.label(),
                    root.display()
                )),
                Err(e) => self.set_status(format!("Export failed: {e}")),
            }
        }
    }

    fn import_png_to_active(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("PNG image", &["png"])
            .pick_file()
        {
            match std::fs::read(&path) {
                Ok(bytes) => match PixelImage::from_png(&bytes) {
                    Ok(img) => {
                        let art = self.project.cursor_mut(self.active).unwrap();
                        self.editor.push_undo(art);
                        art.image = img.scale_nearest(art.image.width, art.image.height);
                        self.dirty = true;
                        self.set_status(format!("Imported {}", path.display()));
                    }
                    Err(e) => self.set_status(e),
                },
                Err(e) => self.set_status(format!("Read failed: {e}")),
            }
        }
    }

    fn export_active_png(&mut self) {
        let art = self.active_art();
        match art.image.to_png() {
            Ok(bytes) => {
                let name = format!("{}.png", art.role.id());
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name(&name)
                    .add_filter("PNG image", &["png"])
                    .save_file()
                {
                    match std::fs::write(&path, bytes) {
                        Ok(()) => self.set_status(format!("Saved PNG to {}", path.display())),
                        Err(e) => self.set_status(format!("Save failed: {e}")),
                    }
                }
            }
            Err(e) => self.set_status(e),
        }
    }

    fn thumbnail(
        &mut self,
        ctx: &egui::Context,
        role: CursorRole,
        image: &PixelImage,
        _size: f32,
    ) -> TextureHandle {
        let key = image.pixels.clone();
        let name = format!("thumb-{}", role.id());
        if let Some((cached_key, handle)) = self.thumbs.get_mut(&role) {
            if *cached_key == key {
                return handle.clone();
            }
            let color_image = make_color_image(image);
            handle.set(color_image, TextureOptions::NEAREST);
            *cached_key = key;
            return handle.clone();
        }
        let handle = ctx.load_texture(name, make_color_image(image), TextureOptions::NEAREST);
        self.thumbs.insert(role, (key, handle.clone()));
        handle
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("top").show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("✦ CursorForge").size(18.0).strong());
                ui.separator();
                ui.label("Pack:");
                if ui
                    .add(
                        egui::TextEdit::singleline(&mut self.project.name)
                            .desired_width(170.0)
                            .hint_text("Pack name"),
                    )
                    .changed()
                {
                    self.dirty = true;
                }
                ui.separator();
                if ui.button("↻ Emoji Set").clicked() {
                    self.reload_emoji_set();
                }
                if ui.button("Pixel Starter").clicked() {
                    self.project = pixel_starter_project();
                    self.emoji_input = emoji::emoji_for_role(self.active).to_string();
                    self.editor.clear_history();
                    self.dirty = true;
                    self.set_status("Reset to the hand-drawn procedural pixel starter set");
                }
                if ui.button("Open…").clicked() {
                    self.open_project_dialog();
                }
                if ui.button("Save…").clicked() {
                    self.save_project_dialog();
                }
                if ui.button("Export ZIP").clicked() {
                    self.export_zip();
                }
                ui.separator();
                let platform = Platform::current();
                ui.label(
                    RichText::new(format!("OS: {}", platform.label()))
                        .color(Color32::from_rgb(125, 211, 252))
                        .small(),
                );
            });
            ui.separator();
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.tab, Tab::Design, "1 · Design base set");
                ui.selectable_value(&mut self.tab, Tab::Adapt, "2 · Adapt & export");
                ui.selectable_value(&mut self.tab, Tab::Install, "3 · Auto-install");
            });
        });
    }

    fn design_left_panel(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        egui::Panel::left("roles")
            .resizable(true)
            .default_size(215.0)
            .show(ui, |ui| {
                ui.heading("Base set (17)");
                ui.label(
                    RichText::new("The Windows pointer roles. Design each once.")
                        .small()
                        .weak(),
                );
                ui.separator();
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for role in CursorRole::ALL {
                        let Some(art) = self.project.cursor(role) else {
                            continue;
                        };
                        let filled = art.image.pixels.iter().any(|p| p[3] > 0);
                        let selected = self.active == role;
                        let image = art.image.clone();
                        let tex = self.thumbnail(&ctx, role, &image, 24.0);
                        let item = ui
                            .horizontal(|ui| {
                                let (rect, _) =
                                    ui.allocate_exact_size(vec2(28.0, 28.0), egui::Sense::hover());
                                ui.painter().rect_filled(rect, 2.0, Color32::from_gray(235));
                                ui.painter().image(
                                    tex.id(),
                                    rect.shrink(2.0),
                                    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                                    Color32::WHITE,
                                );
                                let label = RichText::new(role.label()).size(12.5);
                                let resp = ui.selectable_label(selected, label);
                                if !filled {
                                    ui.label(RichText::new("·").weak());
                                }
                                resp
                            })
                            .inner;
                        if item.clicked() {
                            self.select_role(role);
                        }
                    }
                });
            });
    }

    fn design_right_panel(&mut self, ui: &mut egui::Ui) {
        egui::Panel::right("tools")
            .resizable(true)
            .default_size(255.0)
            .show(ui, |ui| {
                ui.heading("Tools");
                for row in Tool::ALL.chunks(2) {
                    ui.horizontal(|ui| {
                        for &tool in row {
                            let label = format!("{}  {}", tool_icon(tool), tool.label());
                            if ui
                                .selectable_value(&mut self.editor.tool, tool, label)
                                .clicked()
                            {
                                // nothing else needed
                            }
                        }
                    });
                }
                ui.label(RichText::new(self.editor.tool.hint()).small().weak());
                ui.separator();

                ui.horizontal(|ui| {
                    ui.label("Brush");
                    ui.add(egui::Slider::new(&mut self.editor.brush, 1..=5).integer());
                });
                ui.horizontal(|ui| {
                    ui.label("Zoom");
                    ui.add(egui::Slider::new(&mut self.editor.zoom, 2.0..=24.0));
                    if ui.button("Fit").clicked() {
                        self.editor.zoom = 10.0;
                    }
                });
                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.editor.show_grid, "Grid");
                    ui.checkbox(&mut self.editor.show_hotspot, "Hotspot");
                    ui.checkbox(&mut self.editor.checker, "Checker");
                });
                ui.separator();

                ui.heading("Color (any RGBA)");
                ui.horizontal(|ui| {
                    if ui
                        .color_edit_button_srgba_unmultiplied(&mut self.editor.color)
                        .changed()
                    {
                        self.editor.hex_input = editor::hex_string(self.editor.color);
                    }
                    let mut hex = self.editor.hex_input.clone();
                    if ui
                        .add(egui::TextEdit::singleline(&mut hex).desired_width(95.0))
                        .changed()
                    {
                        if let Some(c) = editor::parse_hex(&hex) {
                            self.editor.set_color(c);
                        } else {
                            self.editor.hex_input = hex;
                        }
                    }
                    if ui.button("+").clicked() {
                        self.editor.remember_swatch(self.editor.color);
                    }
                });
                ui.horizontal(|ui| {
                    for (i, name) in ["R", "G", "B", "A"].iter().enumerate() {
                        ui.label(*name);
                        ui.add(
                            egui::DragValue::new(&mut self.editor.color[i])
                                .range(0..=255)
                                .speed(1.0)
                                .prefix(""),
                        );
                    }
                });
                if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    self.editor.hex_input = editor::hex_string(self.editor.color);
                }
                ui.label(RichText::new("Palette (click to pick)").small().weak());
                let swatch_size = 21.0;
                let per_row =
                    ((ui.available_width() - 8.0) / (swatch_size + 4.0)).max(4.0) as usize;
                let palette = self.editor.palette.clone();
                for row in palette.chunks(per_row) {
                    ui.horizontal(|ui| {
                        for &c in row {
                            let (rect, resp) = ui.allocate_exact_size(
                                vec2(swatch_size, swatch_size),
                                egui::Sense::click(),
                            );
                            let is_alpha = c[3] < 255;
                            ui.painter()
                                .rect_filled(rect, 3.0, Color32::from_rgb(230, 230, 230));
                            ui.painter().rect_filled(
                                rect,
                                3.0,
                                Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]),
                            );
                            if is_alpha {
                                ui.painter().rect_stroke(
                                    rect,
                                    3.0,
                                    egui::Stroke::new(1.0, Color32::from_gray(90)),
                                    egui::StrokeKind::Inside,
                                );
                            }
                            if self.editor.color == c {
                                ui.painter().rect_stroke(
                                    rect.expand(1.5),
                                    4.0,
                                    egui::Stroke::new(2.0, Color32::from_rgb(125, 211, 252)),
                                    egui::StrokeKind::Outside,
                                );
                            }
                            if resp.clicked() {
                                self.editor.set_color(c);
                            }
                            resp.on_hover_text(editor::hex_string(c));
                        }
                    });
                }
            });
    }

    fn design_central(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        egui::CentralPanel::default().show(ui, |ui| {
            let art = self.project.cursor(self.active).unwrap().clone();
            ui.horizontal(|ui| {
                ui.heading(art.role.label());
                ui.label(
                    RichText::new(format!(
                        "{}×{}  ·  hotspot ({}, {})  ·  right-click canvas sets hotspot",
                        art.image.width, art.image.height, art.hotspot.0, art.hotspot.1
                    ))
                    .small()
                    .weak(),
                );
            });

            // Edit actions
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(self.editor.can_undo(), egui::Button::new("↶ Undo"))
                    .clicked()
                {
                    if let Some(a) = self.project.cursor_mut(self.active) {
                        self.editor.undo(a);
                        self.dirty = true;
                    }
                }
                if ui
                    .add_enabled(self.editor.can_redo(), egui::Button::new("↷ Redo"))
                    .clicked()
                {
                    if let Some(a) = self.project.cursor_mut(self.active) {
                        self.editor.redo(a);
                        self.dirty = true;
                    }
                }
                ui.separator();
                ui.label("Canvas:");
                for size in [16, 24, 32, 48] {
                    if ui
                        .selectable_label(
                            art.image.width == size && art.image.height == size,
                            format!("{size}"),
                        )
                        .clicked()
                    {
                        let a = self.project.cursor_mut(self.active).unwrap();
                        self.editor.push_undo(a);
                        a.image.set_size(size, size);
                        a.hotspot.0 = a.hotspot.0.min(size - 1);
                        a.hotspot.1 = a.hotspot.1.min(size - 1);
                        self.dirty = true;
                    }
                }
                ui.separator();
                if ui.button("Flip H").clicked() {
                    let a = self.project.cursor_mut(self.active).unwrap();
                    self.editor.push_undo(a);
                    a.image = a.image.flip_horizontal();
                    a.hotspot.0 = a.image.width.saturating_sub(1) - a.hotspot.0;
                    self.dirty = true;
                }
                if ui.button("Flip V").clicked() {
                    let a = self.project.cursor_mut(self.active).unwrap();
                    self.editor.push_undo(a);
                    a.image = a.image.flip_vertical();
                    a.hotspot.1 = a.image.height.saturating_sub(1) - a.hotspot.1;
                    self.dirty = true;
                }
                if ui.button("Add outline").clicked() {
                    let a = self.project.cursor_mut(self.active).unwrap();
                    self.editor.push_undo(a);
                    a.image = a.image.add_outline(OUTLINE);
                    self.dirty = true;
                }
                if ui.button("Clear").clicked() {
                    let a = self.project.cursor_mut(self.active).unwrap();
                    self.editor.push_undo(a);
                    a.image.clear();
                    self.dirty = true;
                }
                ui.separator();
                if ui.button("Import PNG…").clicked() {
                    self.import_png_to_active();
                }
                if ui.button("Export PNG…").clicked() {
                    self.export_active_png();
                }
            });
            ui.horizontal(|ui| {
                ui.label("Hotspot X");
                let mut hx = art.hotspot.0 as i32;
                if ui
                    .add(egui::DragValue::new(&mut hx).range(0..=art.image.width.saturating_sub(1)))
                    .changed()
                {
                    let a = self.project.cursor_mut(self.active).unwrap();
                    self.editor.push_undo(a);
                    a.hotspot.0 = hx as u32;
                    self.dirty = true;
                }
                ui.label("Y");
                let mut hy = art.hotspot.1 as i32;
                if ui
                    .add(
                        egui::DragValue::new(&mut hy).range(0..=art.image.height.saturating_sub(1)),
                    )
                    .changed()
                {
                    let a = self.project.cursor_mut(self.active).unwrap();
                    self.editor.push_undo(a);
                    a.hotspot.1 = hy as u32;
                    self.dirty = true;
                }
                if ui.button("Reset hotspot").clicked() {
                    let a = self.project.cursor_mut(self.active).unwrap();
                    self.editor.push_undo(a);
                    a.hotspot = a.role.default_hotspot();
                    a.hotspot.0 = a.hotspot.0.min(a.image.width - 1);
                    a.hotspot.1 = a.hotspot.1.min(a.image.height - 1);
                    self.dirty = true;
                }
            });
            ui.separator();

            // System emoji theme controls
            let font_source = self.emoji_font.as_ref().map(|f| f.source().to_string());
            ui.collapsing("Emoji from system theme", |ui| {
                let Some(source) = &font_source else {
                    ui.label(
                        RichText::new(
                            "No system emoji font detected. Set CURSORFORGE_EMOJI_FONT to a .ttf/.otf/.ttc color emoji font and restart.",
                        )
                        .small()
                        .weak(),
                    );
                    return;
                };
                ui.label(RichText::new(source).small().weak());
                ui.horizontal(|ui| {
                    ui.label("Emoji:");
                    let apply = ui
                        .add(
                            egui::TextEdit::singleline(&mut self.emoji_input)
                                .desired_width(100.0)
                                .hint_text("emoji"),
                        )
                        .lost_focus()
                        && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if ui.button("Apply to role").clicked() || apply {
                        let emoji = self.emoji_input.clone();
                        self.apply_emoji_to_active(&emoji);
                    }
                    if ui.button("Default emoji").clicked() {
                        let emoji = emoji::emoji_for_role(self.active);
                        self.apply_emoji_to_active(emoji);
                    }
                });
                ui.label(RichText::new("Quick pick (applies to the active role):").small().weak());
                let mut picked = None;
                ui.horizontal_wrapped(|ui| {
                    for &e in emoji::SUGGESTED_EMOJI {
                        if ui.button(e).clicked() {
                            picked = Some(e);
                        }
                    }
                });
                if let Some(e) = picked {
                    self.apply_emoji_to_active(e);
                }
            });
            ui.separator();

            // Canvas centered in remaining space
            let art_mut = self.project.cursor_mut(self.active).unwrap();
            let changed = egui::ScrollArea::both()
                .show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(8.0);
                        let resp = editor::show_canvas(ui, art_mut, &mut self.editor);
                        ui.add_space(8.0);
                        resp
                    })
                    .inner
                })
                .inner;
            if changed {
                self.dirty = true;
            }

            ui.separator();
            ui.horizontal(|ui| {
                ui.label(RichText::new("Live actual-size preview:").small().strong());
                let current = self.project.cursor(self.active).unwrap().clone();
                for &size in &[16u32, 24, 32, 48] {
                    let scaled = current.image.scale_nearest(size, size);
                    let tex = self.thumbnail(&ctx, self.active, &scaled, size as f32);
                    ui.label(format!("{size}px"));
                    for bg in [Color32::from_gray(235), Color32::from_gray(35)] {
                        let (rect, _) = ui.allocate_exact_size(
                            vec2(size as f32 + 8.0, size as f32 + 8.0),
                            egui::Sense::hover(),
                        );
                        ui.painter().rect_filled(rect, 2.0, bg);
                        ui.painter().image(
                            tex.id(),
                            rect.shrink(4.0),
                            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                }
            });
            ui.label(RichText::new(&self.status).small().weak());
        });
    }

    fn adapt_tab(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Adapt once → every platform");
            ui.label(
                "The default 17 base pointers come from your system emoji theme; edit them \
                 pixel by pixel if you like. CursorForge maps them to Xcursor names on Linux, \
                 Apple cursor IDs on macOS, and writes native multi-resolution .cur files \
                 for Windows.",
            );
            ui.add_space(6.0);

            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Export resolutions:").strong());
                for size in EXPORT_SIZE_CHOICES {
                    let mut on = self.project.export_sizes.contains(&size);
                    if ui.checkbox(&mut on, format!("{size}px")).changed() {
                        if on {
                            self.project.export_sizes.push(size);
                        } else {
                            self.project.export_sizes.retain(|s| *s != size);
                        }
                        self.project.export_sizes.sort_unstable();
                        self.dirty = true;
                    }
                }
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if ui.button("📦 Export all platforms (.zip)").clicked() {
                    self.export_zip();
                }
                if ui.button("Windows folder").clicked() {
                    self.export_platform(Platform::Windows);
                }
                if ui.button("Linux theme folder").clicked() {
                    self.export_platform(Platform::Linux);
                }
                if ui.button("macOS .cursor theme").clicked() {
                    self.export_platform(Platform::Macos);
                }
                if ui.button("Save project JSON…").clicked() {
                    self.save_project_dialog();
                }
            });
            ui.separator();

            ui.label(RichText::new("Generated set preview (24px)").strong());
            egui::ScrollArea::vertical().show(ui, |ui| {
                for role in CursorRole::ALL {
                    let Some(art) = self.project.cursor(role) else {
                        continue;
                    };
                    let scaled = art.image.scale_nearest(24, 24);
                    let tex = self.thumbnail(&ctx, role, &scaled, 24.0);
                    let x11_count = X11_MAP.iter().filter(|(_, r)| *r == role).count();
                    let mac_count = MACOS_MAP.iter().filter(|(_, r)| *r == role).count();
                    ui.horizontal(|ui| {
                        let (rect, _) =
                            ui.allocate_exact_size(vec2(28.0, 28.0), egui::Sense::hover());
                        ui.painter().rect_filled(rect, 2.0, Color32::from_gray(235));
                        ui.painter().image(
                            tex.id(),
                            rect.shrink(2.0),
                            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                        ui.label(RichText::new(role.label()).strong());
                        ui.label(
                            RichText::new(format!(
                                "→ {}  |  Linux: {x11_count} names  |  macOS: {mac_count} IDs",
                                role.win_file()
                            ))
                            .small()
                            .weak(),
                        );
                    });
                }
            });
            ui.label(RichText::new(&self.status).small().weak());
        });
    }

    fn install_tab(&mut self, ui: &mut egui::Ui) {
        let platform = Platform::current();
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("One-click auto-install");
            ui.label(format!("Detected platform: {}", platform.label()));
            ui.add_space(6.0);

            match platform {
                Platform::Windows => ui.label(
                    "Writes 17 .cur files to %LOCALAPPDATA%\\CursorForge\\Cursors, registers \
                     the scheme under HKCU\\Control Panel\\Cursors, and reloads live cursors \
                     via SystemParametersInfo(SPI_SETCURSORS). No admin needed.",
                ),
                Platform::Linux => ui.label(
                    "Writes ~/.icons/<pack>/cursors/* (Xcursor format + 100+ standard aliases), \
                     points ~/.icons/default at the pack, and applies live via gsettings \
                     (GNOME/Wayland), xrdb (X11) and kcminputrc (KDE).",
                ),
                Platform::Macos => ui.label(
                    "Writes a .cursor theme plist to ~/Library/Cursors (Mousecape/MaCursor format) \
                     and opens MaCursor or Mousecape automatically if installed. macOS requires \
                     their privileged helper to swap system cursors.",
                ),
            };
            ui.add_space(10.0);

            ui.horizontal_wrapped(|ui| {
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new("⚡ Install & apply now").size(15.0).strong(),
                        )
                        .min_size(vec2(190.0, 36.0)),
                    )
                    .clicked()
                {
                    match install::install(&self.project) {
                        Ok(report) => {
                            self.report = Some(report);
                            self.set_status("Installation completed");
                        }
                        Err(e) => self.set_status(format!("Install failed: {e}")),
                    }
                }
                if ui
                    .add(
                        egui::Button::new("↩ Restore previous settings")
                            .min_size(vec2(190.0, 36.0)),
                    )
                    .clicked()
                {
                    match install::restore() {
                        Ok(report) => {
                            self.report = Some(report);
                            self.set_status("Restored previous cursor settings");
                        }
                        Err(e) => self.set_status(format!("Restore failed: {e}")),
                    }
                }
            });
            ui.add_space(8.0);
            ui.label(RichText::new(&self.status).small());

            if let Some(report) = &self.report {
                ui.separator();
                ui.heading("Result");
                for msg in &report.messages {
                    ui.label(
                        RichText::new(format!("✓ {msg}")).color(Color32::from_rgb(134, 239, 172)),
                    );
                }
                for warn in &report.warnings {
                    ui.label(
                        RichText::new(format!("⚠ {warn}")).color(Color32::from_rgb(253, 224, 71)),
                    );
                }
                ui.label(
                    RichText::new(
                        "Your previous settings are backed up so you can restore anytime.",
                    )
                    .small()
                    .weak(),
                );
            }
            ui.separator();
            ui.label(
                RichText::new("Tip: export a ZIP on the Adapt tab to share your pack across OSes.")
                    .small()
                    .weak(),
            );
        });
    }
}

fn make_color_image(image: &PixelImage) -> ColorImage {
    ColorImage::from_rgba_unmultiplied(
        [image.width as usize, image.height as usize],
        &image.rgba_bytes(),
    )
}

fn tool_icon(tool: Tool) -> &'static str {
    match tool {
        Tool::Pencil => "✎",
        Tool::Eraser => "▱",
        Tool::Fill => "◧",
        Tool::Eyedropper => "◉",
        Tool::Line => "╱",
        Tool::Rect => "▢",
        Tool::RectFilled => "■",
        Tool::Hotspot => "✛",
    }
}

impl eframe::App for CursorForgeApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // Keyboard shortcuts
        if ctx.input(|i| i.modifiers.command || i.modifiers.ctrl) {
            if ctx.input(|i| i.key_pressed(egui::Key::Z)) {
                let shift = ctx.input(|i| i.modifiers.shift);
                if let Some(art) = self.project.cursor_mut(self.active) {
                    if shift {
                        self.dirty |= self.editor.redo(art);
                    } else {
                        self.dirty |= self.editor.undo(art);
                    }
                }
            }
            if ctx.input(|i| i.key_pressed(egui::Key::Y)) {
                if let Some(art) = self.project.cursor_mut(self.active) {
                    self.dirty |= self.editor.redo(art);
                }
            }
        }
        if ctx.input(|i| i.key_pressed(egui::Key::B)) {
            self.editor.tool = Tool::Pencil;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::E)) {
            self.editor.tool = Tool::Eraser;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::G)) {
            self.editor.tool = Tool::Fill;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::I)) {
            self.editor.tool = Tool::Eyedropper;
        }

        self.top_bar(ui);
        if self.tab == Tab::Design {
            self.design_left_panel(ui);
            self.design_right_panel(ui);
            self.design_central(ui);
        } else if self.tab == Tab::Adapt {
            self.adapt_tab(ui);
        } else {
            self.install_tab(ui);
        }

        // Periodic autosave
        let now = ctx.input(|i| i.time);
        let elapsed = Duration::from_secs_f64(now) - self.last_autosave;
        if self.dirty && elapsed >= Duration::from_secs(2) {
            self.save_autosave();
            self.dirty = false;
            self.last_autosave = Duration::from_secs_f64(now);
        }
    }
}
