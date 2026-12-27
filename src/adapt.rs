//! Adapts the 17 base Windows-style cursors to Windows, Linux/X11/Wayland and macOS packs.

use crate::formats::{cur, macos, xcursor, SizedImage};
use crate::pack::{CursorRole, PackProject};
use serde::{Deserialize, Serialize};
use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Platform {
    Windows,
    Macos,
    #[default]
    Linux,
}

impl Platform {
    pub fn current() -> Self {
        if cfg!(windows) {
            Self::Windows
        } else if cfg!(target_os = "macos") {
            Self::Macos
        } else {
            Self::Linux
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Windows => "Windows",
            Self::Macos => "macOS",
            Self::Linux => "Linux / X11 / Wayland",
        }
    }
}

/// Standard Xcursor symbolic names mapped to the base roles.
/// Covering the common Adwaita, Breeze, Qogir and Bibata name sets means
/// applications across GNOME, KDE, XFCE and Wayland all find their cursors.
pub const X11_MAP: &[(&str, CursorRole)] = &[
    ("left_ptr", CursorRole::Arrow),
    ("default", CursorRole::Arrow),
    ("arrow", CursorRole::Arrow),
    ("top_left_arrow", CursorRole::Arrow),
    ("alias", CursorRole::Arrow),
    ("wayland-cursor", CursorRole::Arrow),
    ("center_ptr", CursorRole::Pin),
    ("dot_box_mask", CursorRole::Pin),
    ("icon", CursorRole::Arrow),
    ("help", CursorRole::Help),
    ("question_arrow", CursorRole::Help),
    ("whats_this", CursorRole::Help),
    ("left_ptr_help", CursorRole::Help),
    ("dnd-ask", CursorRole::Help),
    ("dnd_ask", CursorRole::Help),
    ("progress", CursorRole::AppStarting),
    ("left_ptr_watch", CursorRole::AppStarting),
    ("half-busy", CursorRole::AppStarting),
    ("wait", CursorRole::Wait),
    ("watch", CursorRole::Wait),
    ("clock", CursorRole::Wait),
    ("crosshair", CursorRole::Crosshair),
    ("cross", CursorRole::Crosshair),
    ("cross_reverse", CursorRole::Crosshair),
    ("tcross", CursorRole::Crosshair),
    ("diamond_cross", CursorRole::Crosshair),
    ("plus", CursorRole::Crosshair),
    ("cell", CursorRole::Crosshair),
    ("color-picker", CursorRole::Crosshair),
    ("target", CursorRole::Crosshair),
    ("xterm", CursorRole::IBeam),
    ("text", CursorRole::IBeam),
    ("ibeam", CursorRole::IBeam),
    ("vertical-text", CursorRole::IBeam),
    ("text_(old)", CursorRole::IBeam),
    ("ibeam_(old)", CursorRole::IBeam),
    ("pencil", CursorRole::NWPen),
    ("draft", CursorRole::NWPen),
    ("draft_large", CursorRole::NWPen),
    ("draft_small", CursorRole::NWPen),
    ("not-allowed", CursorRole::No),
    ("no-drop", CursorRole::No),
    ("forbidden", CursorRole::No),
    ("circle", CursorRole::No),
    ("crossed_circle", CursorRole::No),
    ("X_cursor", CursorRole::No),
    ("x-cursor", CursorRole::No),
    ("dnd-no-drop", CursorRole::No),
    ("dnd_no_drop", CursorRole::No),
    ("dnd-none", CursorRole::No),
    ("ns-resize", CursorRole::SizeNS),
    ("n-resize", CursorRole::SizeNS),
    ("s-resize", CursorRole::SizeNS),
    ("size_ver", CursorRole::SizeNS),
    ("size-ver", CursorRole::SizeNS),
    ("v_double_arrow", CursorRole::SizeNS),
    ("sb_v_double_arrow", CursorRole::SizeNS),
    ("top_side", CursorRole::SizeNS),
    ("bottom_side", CursorRole::SizeNS),
    ("top_tee", CursorRole::SizeNS),
    ("bottom_tee", CursorRole::SizeNS),
    ("row-resize", CursorRole::SizeNS),
    ("down-arrow", CursorRole::SizeNS),
    ("ew-resize", CursorRole::SizeWE),
    ("e-resize", CursorRole::SizeWE),
    ("w-resize", CursorRole::SizeWE),
    ("size_hor", CursorRole::SizeWE),
    ("size-hor", CursorRole::SizeWE),
    ("h_double_arrow", CursorRole::SizeWE),
    ("sb_h_double_arrow", CursorRole::SizeWE),
    ("left_side", CursorRole::SizeWE),
    ("right_side", CursorRole::SizeWE),
    ("left_tee", CursorRole::SizeWE),
    ("right_tee", CursorRole::SizeWE),
    ("col-resize", CursorRole::SizeWE),
    ("left-arrow", CursorRole::SizeWE),
    ("right-arrow", CursorRole::SizeWE),
    ("nwse-resize", CursorRole::SizeNWSE),
    ("nw-resize", CursorRole::SizeNWSE),
    ("se-resize", CursorRole::SizeNWSE),
    ("size_fdiag", CursorRole::SizeNWSE),
    ("size-fdiag", CursorRole::SizeNWSE),
    ("bd_double_arrow", CursorRole::SizeNWSE),
    ("bottom_right_corner", CursorRole::SizeNWSE),
    ("top_left_corner", CursorRole::SizeNWSE),
    ("ul_angle", CursorRole::SizeNWSE),
    ("lr_angle", CursorRole::SizeNWSE),
    ("nesw-resize", CursorRole::SizeNESW),
    ("ne-resize", CursorRole::SizeNESW),
    ("sw-resize", CursorRole::SizeNESW),
    ("size_bdiag", CursorRole::SizeNESW),
    ("size-bdiag", CursorRole::SizeNESW),
    ("fd_double_arrow", CursorRole::SizeNESW),
    ("bottom_left_corner", CursorRole::SizeNESW),
    ("top_right_corner", CursorRole::SizeNESW),
    ("ur_angle", CursorRole::SizeNESW),
    ("ll_angle", CursorRole::SizeNESW),
    ("move", CursorRole::SizeAll),
    ("fleur", CursorRole::SizeAll),
    ("all-scroll", CursorRole::SizeAll),
    ("all-resize", CursorRole::SizeAll),
    ("size_all", CursorRole::SizeAll),
    ("double_arrow", CursorRole::SizeAll),
    ("dnd-move", CursorRole::SizeAll),
    ("up-arrow", CursorRole::UpArrow),
    ("sb_up_arrow", CursorRole::UpArrow),
    ("sb_down_arrow", CursorRole::UpArrow),
    ("sb_left_arrow", CursorRole::UpArrow),
    ("sb_right_arrow", CursorRole::UpArrow),
    ("pointer", CursorRole::Hand),
    ("hand2", CursorRole::Hand),
    ("hand1", CursorRole::Hand),
    ("hand", CursorRole::Hand),
    ("openhand", CursorRole::Hand),
    ("pointing_hand", CursorRole::Hand),
    ("grab", CursorRole::Hand),
    ("grabbing", CursorRole::Hand),
    ("closedhand", CursorRole::Hand),
    ("link", CursorRole::Hand),
    ("copy", CursorRole::Hand),
    ("context-menu", CursorRole::Hand),
    ("dnd-link", CursorRole::Hand),
    ("dnd-copy", CursorRole::Hand),
    ("person", CursorRole::Person),
    ("user", CursorRole::Person),
];

/// Apple cursor identifiers used by MaCursor / Mousecape themes.
pub const MACOS_MAP: &[(&str, CursorRole)] = &[
    ("com.apple.coregraphics.Alias", CursorRole::Hand),
    ("com.apple.coregraphics.Arrow", CursorRole::Arrow),
    ("com.apple.coregraphics.ArrowCtx", CursorRole::Arrow),
    ("com.apple.coregraphics.ArrowS", CursorRole::Arrow),
    ("com.apple.coregraphics.Copy", CursorRole::Hand),
    ("com.apple.coregraphics.IBeam", CursorRole::IBeam),
    ("com.apple.coregraphics.IBeamS", CursorRole::IBeam),
    ("com.apple.coregraphics.Move", CursorRole::SizeAll),
    ("com.apple.coregraphics.Wait", CursorRole::Wait),
    ("com.apple.cursor.2", CursorRole::Hand),
    ("com.apple.cursor.3", CursorRole::SizeAll),
    ("com.apple.cursor.4", CursorRole::AppStarting),
    ("com.apple.cursor.5", CursorRole::Arrow),
    ("com.apple.cursor.7", CursorRole::IBeam),
    ("com.apple.cursor.8", CursorRole::IBeam),
    ("com.apple.cursor.11", CursorRole::SizeAll),
    ("com.apple.cursor.12", CursorRole::SizeNS),
    ("com.apple.cursor.13", CursorRole::SizeNWSE),
    ("com.apple.cursor.17", CursorRole::SizeWE),
    ("com.apple.cursor.18", CursorRole::SizeWE),
    ("com.apple.cursor.19", CursorRole::SizeAll),
    ("com.apple.cursor.21", CursorRole::SizeNESW),
    ("com.apple.cursor.22", CursorRole::SizeNS),
    ("com.apple.cursor.23", CursorRole::Hand),
    ("com.apple.cursor.24", CursorRole::Arrow),
    ("com.apple.cursor.25", CursorRole::Crosshair),
    ("com.apple.cursor.26", CursorRole::SizeAll),
    ("com.apple.cursor.27", CursorRole::SizeWE),
    ("com.apple.cursor.28", CursorRole::No),
    ("com.apple.cursor.29", CursorRole::NWPen),
    ("com.apple.cursor.30", CursorRole::Wait),
    ("com.apple.cursor.31", CursorRole::UpArrow),
    ("com.apple.cursor.32", CursorRole::SizeNS),
    ("com.apple.cursor.33", CursorRole::Hand),
    ("com.apple.cursor.34", CursorRole::Crosshair),
    ("com.apple.cursor.35", CursorRole::SizeAll),
    ("com.apple.cursor.36", CursorRole::SizeNESW),
    ("com.apple.cursor.37", CursorRole::SizeNWSE),
    ("com.apple.cursor.38", CursorRole::SizeWE),
    ("com.apple.cursor.40", CursorRole::UpArrow),
    ("com.apple.cursor.41", CursorRole::Help),
    ("com.apple.cursor.42", CursorRole::Pin),
    ("com.apple.cursor.43", CursorRole::Person),
];

#[derive(Clone, Debug)]
pub struct GeneratedPack {
    /// Relative path -> file bytes.
    pub files: Vec<(String, Vec<u8>)>,
}

impl GeneratedPack {
    pub fn write_to(&self, root: &std::path::Path) -> Result<(), String> {
        for (rel, data) in &self.files {
            let path = root.join(rel);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("create {}: {e}", parent.display()))?;
            }
            std::fs::write(&path, data).map_err(|e| format!("write {}: {e}", path.display()))?;
        }
        Ok(())
    }

    pub fn to_zip(&self) -> Result<Vec<u8>, String> {
        let mut buf = Cursor::new(Vec::new());
        let mut zip = ZipWriter::new(&mut buf);
        let options =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        for (rel, data) in &self.files {
            zip.start_file(rel, options)
                .map_err(|e| format!("zip entry {rel}: {e}"))?;
            zip.write_all(data)
                .map_err(|e| format!("zip write {rel}: {e}"))?;
        }
        zip.finish().map_err(|e| format!("zip finish: {e}"))?;
        Ok(buf.into_inner())
    }
}

fn sizes(project: &PackProject) -> Vec<u32> {
    let mut sizes = project.export_sizes.clone();
    sizes.retain(|&s| (8..=256).contains(&s));
    if sizes.is_empty() {
        sizes.push(32);
    }
    sizes.sort_unstable();
    sizes.dedup();
    sizes
}

fn frames_for(
    project: &PackProject,
    role: CursorRole,
    out_sizes: &[u32],
) -> Option<Vec<SizedImage>> {
    let art = project.cursor(role)?;
    Some(
        out_sizes
            .iter()
            .map(|&size| SizedImage::from_base(&art.image, art.hotspot, size))
            .collect(),
    )
}

/// Windows `.cur` files + a shareable `install.inf` scheme installer.
pub fn generate_windows(project: &PackProject) -> Result<GeneratedPack, String> {
    let slug = project.slug();
    let out_sizes = sizes(project);
    let mut files = Vec::new();
    for role in CursorRole::ALL {
        if let Some(frames) = frames_for(project, role, &out_sizes) {
            let data = cur::encode_cur(&frames)?;
            files.push((format!("windows/{slug}/{}", role.win_file()), data));
        }
    }
    files.push((format!("windows/{slug}/install.inf"), windows_inf(project)));
    Ok(GeneratedPack { files })
}

/// X11 / Wayland cursor theme (`~/.icons/<slug>/cursors/*` + `index.theme`).
pub fn generate_linux(project: &PackProject) -> Result<GeneratedPack, String> {
    let slug = project.slug();
    let out_sizes = sizes(project);
    let mut by_role: Vec<(CursorRole, Vec<u8>)> = Vec::new();
    for role in CursorRole::ALL {
        if let Some(frames) = frames_for(project, role, &out_sizes) {
            let data = xcursor::encode_xcursor(
                &frames,
                Some(&format!("Created with CursorForge - {}", project.name)),
            )?;
            by_role.push((role, data));
        }
    }
    let mut files = Vec::new();
    for &(name, role) in X11_MAP {
        if let Some((_, data)) = by_role.iter().find(|(r, _)| *r == role) {
            files.push((format!("linux/{slug}/cursors/{name}"), data.clone()));
        }
    }
    let index_theme = format!(
        "[Icon Theme]\nName={}\nComment=Pixel-art cursor pack created with CursorForge\nInherits=\n",
        project.name
    );
    files.push((
        format!("linux/{slug}/index.theme"),
        index_theme.into_bytes(),
    ));
    Ok(GeneratedPack { files })
}

/// macOS `.cursor` theme plist (Mousecape / MaCursor compatible).
pub fn generate_macos(project: &PackProject) -> Result<GeneratedPack, String> {
    let slug = project.slug();
    // Apple themes use 24pt logical size and a 48px @2x Retina representation.
    let frames = |role| {
        let art = project.cursor(role)?;
        Some(vec![
            SizedImage::from_base(&art.image, art.hotspot, 24),
            SizedImage::from_base(&art.image, art.hotspot, 48),
        ])
    };
    let entries: Vec<(&str, Vec<SizedImage>)> = MACOS_MAP
        .iter()
        .filter_map(|&(id, role)| Some((id, frames(role)?)))
        .collect();
    let plist = macos::encode_theme(&project.name, &slug, &project.author, 24.0, &entries);
    Ok(GeneratedPack {
        files: vec![(format!("macos/{slug}.cursor"), plist)],
    })
}

/// All three platform packs plus the editable source project.
pub fn generate_all(project: &PackProject) -> Result<GeneratedPack, String> {
    let mut files = Vec::new();
    files.extend(generate_windows(project)?.files);
    files.extend(generate_linux(project)?.files);
    files.extend(generate_macos(project)?.files);
    files.push((
        "cursorforge.json".into(),
        serde_json::to_vec_pretty(project).map_err(|e| format!("serialize project: {e}"))?,
    ));
    Ok(GeneratedPack { files })
}

fn windows_inf(project: &PackProject) -> Vec<u8> {
    let slug = project.slug();
    let order: [CursorRole; 17] = [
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
    let mut s = String::new();
    s.push_str("; Windows cursor scheme generated by CursorForge\n");
    s.push_str("; Right-click this file and choose \"Install\" to register the scheme.\n");
    s.push_str("; Copying into the Windows Cursors folder may require administrator privileges,\n");
    s.push_str(
        "; or use CursorForge's one-click install for a per-user install without elevation.\n",
    );
    s.push_str("[Version]\nSignature=\"$Windows NT$\"\n");
    s.push_str("[DefaultInstall]\nCopyFiles=Cursors.Files\nAddReg=Cursors.Reg\n");
    s.push_str(&format!(
        "[DestinationDirs]\nCursors.Files=10,\"Cursors\\{slug}\"\n"
    ));
    s.push_str("[Cursors.Files]\n");
    for role in order {
        s.push_str(role.win_file());
        s.push('\n');
    }
    s.push_str("[Cursors.Reg]\n");
    s.push_str(&format!(
        "HKCU,\"Control Panel\\Cursors\\Schemes\",\"{}\",,\"{}\"\n",
        project.name.replace('"', ""),
        order
            .iter()
            .map(|r| format!("%10%\\Cursors\\{slug}\\{}", r.win_file()))
            .collect::<Vec<_>>()
            .join(",")
    ));
    s.push_str("[Strings]\n");
    s.push_str("CUR_DIR=\"Cursors\\");
    s.push_str(&slug);
    s.push_str("\"\nSCHEME_NAME=\"");
    s.push_str(&project.name.replace('"', ""));
    s.push_str("\"\n");
    s.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::starter_project;

    #[test]
    fn mappings_cover_all_roles() {
        let x11: std::collections::HashSet<_> = X11_MAP.iter().map(|(_, r)| *r).collect();
        let mac: std::collections::HashSet<_> = MACOS_MAP.iter().map(|(_, r)| *r).collect();
        for role in CursorRole::ALL {
            assert!(x11.contains(&role), "X11 map missing {role:?}");
            assert!(mac.contains(&role), "macOS map missing {role:?}");
        }
        let mut xnames = std::collections::HashSet::new();
        for (name, _) in X11_MAP {
            assert!(xnames.insert(*name), "duplicate X11 name {name}");
        }
    }

    #[test]
    fn generates_complete_platform_packs() {
        let project = starter_project();
        let win = generate_windows(&project).unwrap();
        assert_eq!(win.files.len(), 18); // 17 .cur + install.inf
        assert!(win.files.iter().all(|(_, b)| !b.is_empty()));

        let linux = generate_linux(&project).unwrap();
        assert_eq!(linux.files.len(), X11_MAP.len() + 1);
        assert!(linux
            .files
            .iter()
            .any(|(p, _)| p.ends_with("cursors/left_ptr")));
        for (path, data) in &linux.files {
            if path.ends_with("/cursors/left_ptr") {
                assert_eq!(&data[0..4], b"Xcur");
            }
        }

        let mac = generate_macos(&project).unwrap();
        assert_eq!(mac.files.len(), 1);
        assert!(String::from_utf8(mac.files[0].1.clone())
            .unwrap()
            .contains("<plist"));

        let all = generate_all(&project).unwrap();
        let zip = all.to_zip().unwrap();
        assert_eq!(&zip[0..2], b"PK");
    }
}
