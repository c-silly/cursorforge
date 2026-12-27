//! Platform detection, automatic installation, and one-click restore.

use crate::adapt::Platform;
use crate::pack::PackProject;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct InstallReport {
    pub ok: bool,
    pub platform: Platform,
    pub messages: Vec<String>,
    pub warnings: Vec<String>,
}

impl InstallReport {
    fn new(platform: Platform) -> Self {
        Self {
            ok: true,
            platform,
            messages: Vec::new(),
            warnings: Vec::new(),
        }
    }
}

pub fn app_data_dir() -> std::path::PathBuf {
    #[cfg(windows)]
    let base = std::env::var("LOCALAPPDATA")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".into());
    #[cfg(target_os = "macos")]
    let base = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    #[cfg(all(unix, not(target_os = "macos")))]
    let base = std::env::var("XDG_DATA_HOME")
        .unwrap_or_else(|_| format!("{}/.local/share", std::env::var("HOME").unwrap_or_default()));
    #[cfg(not(any(windows, unix)))]
    let base = ".".to_string();

    std::path::PathBuf::from(base).join("CursorForge")
}

#[cfg(windows)]
mod platform_impl {
    pub use super::windows::{install, restore};
}
#[cfg(target_os = "macos")]
mod platform_impl {
    pub use super::macos::{install, restore};
}
#[cfg(all(unix, not(target_os = "macos")))]
mod platform_impl {
    pub use super::linux::{install, restore};
}
#[cfg(not(any(windows, unix)))]
mod platform_impl {
    use super::*;
    pub fn install(_project: &PackProject) -> Result<InstallReport, String> {
        Err(
            "automatic installation is not supported on this operating system; use Export ZIP"
                .into(),
        )
    }
    pub fn restore() -> Result<InstallReport, String> {
        Err("automatic restore is not supported on this operating system".into())
    }
}

pub fn install(project: &PackProject) -> Result<InstallReport, String> {
    platform_impl::install(project)
}

pub fn restore() -> Result<InstallReport, String> {
    platform_impl::restore()
}

fn save_backup<T: Serialize>(backup: &T) -> Result<std::path::PathBuf, String> {
    let dir = app_data_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("create {}: {e}", dir.display()))?;
    let path = dir.join("backup.json");
    let text = serde_json::to_string_pretty(backup).map_err(|e| e.to_string())?;
    std::fs::write(&path, text).map_err(|e| format!("write {}: {e}", path.display()))?;
    Ok(path)
}

fn read_backup<T: for<'de> Deserialize<'de>>() -> Result<Option<T>, String> {
    let path = app_data_dir().join("backup.json");
    if !path.exists() {
        return Ok(None);
    }
    let text =
        std::fs::read_to_string(&path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let backup = serde_json::from_str(&text).map_err(|e| format!("parse backup: {e}"))?;
    Ok(Some(backup))
}

#[cfg(all(unix, not(target_os = "macos")))]
fn run_command(program: &str, args: &[&str]) -> Option<String> {
    let output = std::process::Command::new(program)
        .args(args)
        .output()
        .ok()?;
    if output.status.success() {
        Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// Linux / X11 / Wayland
// ---------------------------------------------------------------------------
#[cfg(all(unix, not(target_os = "macos")))]
mod linux {
    use super::*;
    use crate::adapt::generate_linux;
    use std::path::PathBuf;

    #[derive(Default, Serialize, Deserialize)]
    struct LinuxBackup {
        default_index_theme: Option<String>,
        gsettings_theme: Option<String>,
        kcminputrc: Option<String>,
        xcursor_theme_resource: Option<String>,
        installed_theme_dir: PathBuf,
    }

    fn home() -> PathBuf {
        PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()))
    }

    fn set_kde_theme(theme: &str) -> Result<(), String> {
        let path = home().join(".config/kcminputrc");
        let mut content = std::fs::read_to_string(&path).unwrap_or_default();
        let mut found_section = false;
        let mut found_key = false;
        let mut out = String::new();
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with('[') && trimmed.ends_with(']') {
                if found_section && !found_key {
                    out.push_str("cursorTheme=");
                    out.push_str(theme);
                    out.push('\n');
                    found_key = true;
                }
                found_section = trimmed.eq_ignore_ascii_case("[Mouse]");
            }
            if found_section && trimmed.starts_with("cursorTheme=") {
                out.push_str("cursorTheme=");
                out.push_str(theme);
                found_key = true;
            } else {
                out.push_str(line);
                out.push('\n');
            }
        }
        if found_section && !found_key {
            out.push_str("cursorTheme=");
            out.push_str(theme);
            out.push('\n');
        } else if !found_section {
            if !content.is_empty() && !content.ends_with('\n') {
                content.push('\n');
            }
            content.push_str(&format!("[Mouse]\ncursorTheme={theme}\n"));
            out = content;
        }
        std::fs::create_dir_all(path.parent().unwrap())
            .map_err(|e| format!("create {}: {e}", path.display()))?;
        std::fs::write(&path, out).map_err(|e| format!("write {}: {e}", path.display()))
    }

    pub fn install(project: &PackProject) -> Result<InstallReport, String> {
        let slug = project.slug();
        let mut report = InstallReport::new(Platform::Linux);
        let pack = generate_linux(project)?;
        let icons_dir = home().join(".icons");
        let theme_dir = icons_dir.join(&slug);

        let mut backup = LinuxBackup {
            installed_theme_dir: theme_dir.clone(),
            ..Default::default()
        };
        let default_theme_file = icons_dir.join("default/index.theme");
        backup.default_index_theme = std::fs::read_to_string(&default_theme_file).ok();
        backup.gsettings_theme = run_command(
            "gsettings",
            &["get", "org.gnome.desktop.interface", "cursor-theme"],
        )
        .map(|s| s.trim_matches('\'').to_string());
        backup.kcminputrc = std::fs::read_to_string(home().join(".config/kcminputrc")).ok();
        backup.xcursor_theme_resource = run_command("xrdb", &["-query"]).and_then(|q| {
            q.lines()
                .find(|l| l.starts_with("Xcursor.theme:"))
                .map(|l| l.to_string())
        });
        save_backup(&backup)?;

        // Write theme files into ~/.icons/<slug>/
        for (rel, data) in &pack.files {
            let rel = rel
                .strip_prefix(&format!("linux/{slug}/"))
                .unwrap_or(rel.as_str());
            let path = theme_dir.join(rel);
            std::fs::create_dir_all(path.parent().unwrap())
                .map_err(|e| format!("create {}: {e}", path.display()))?;
            std::fs::write(&path, data).map_err(|e| format!("write {}: {e}", path.display()))?;
        }
        report.messages.push(format!(
            "Wrote {} cursor theme files to {}",
            pack.files.len(),
            theme_dir.display()
        ));

        // Make this the fallback theme for any Xcursor-compatible app.
        std::fs::create_dir_all(icons_dir.join("default"))
            .map_err(|e| format!("create default theme dir: {e}"))?;
        std::fs::write(
            &default_theme_file,
            format!("[Icon Theme]\nInherits={slug}\n"),
        )
        .map_err(|e| format!("write {}: {e}", default_theme_file.display()))?;
        report
            .messages
            .push("Set ~/.icons/default/index.theme to inherit this pack".into());

        if run_command(
            "gsettings",
            &["set", "org.gnome.desktop.interface", "cursor-theme", &slug],
        )
        .is_some()
        {
            report
                .messages
                .push("Applied live via GNOME / Wayland (gsettings)".into());
        }

        let mut xrdb_input = format!(
            "Xcursor.theme: {slug}\nXcursor.size: {}\n",
            project.export_sizes.first().copied().unwrap_or(24)
        );
        if let Some(prev) = &backup.xcursor_theme_resource {
            xrdb_input.push_str(prev);
            xrdb_input.push('\n');
        }
        if std::env::var("DISPLAY").is_ok() {
            if let Ok(mut child) = std::process::Command::new("xrdb")
                .arg("-merge")
                .stdin(std::process::Stdio::piped())
                .spawn()
            {
                use std::io::Write;
                if let Some(stdin) = child.stdin.as_mut() {
                    let _ = stdin.write_all(xrdb_input.as_bytes());
                }
                if child.wait().is_ok() {
                    report
                        .messages
                        .push("Updated X11 Xcursor.theme resource (xrdb)".into());
                }
            }
        }

        if home().join(".config/kcminputrc").exists()
            || run_command("kwriteconfig6", &["--help"]).is_some()
        {
            if let Err(e) = set_kde_theme(&slug) {
                report
                    .warnings
                    .push(format!("KDE config update skipped: {e}"));
            } else {
                report
                    .messages
                    .push("Updated KDE Plasma cursor theme".into());
            }
        }

        report.warnings.push(
            "Apps that cache cursors (browsers, terminals) may need a restart to pick up the new theme."
                .into(),
        );
        Ok(report)
    }

    pub fn restore() -> Result<InstallReport, String> {
        let mut report = InstallReport::new(Platform::Linux);
        let Some(backup): Option<LinuxBackup> = read_backup()? else {
            return Err("No CursorForge backup found to restore".into());
        };
        let default_theme_file = home().join(".icons/default/index.theme");
        match backup.default_index_theme {
            Some(prev) => std::fs::write(&default_theme_file, prev)
                .map_err(|e| format!("restore default index.theme: {e}"))?,
            None => {
                let _ = std::fs::remove_file(&default_theme_file);
            }
        }
        report
            .messages
            .push("Restored ~/.icons/default/index.theme".into());

        if let Some(prev) = &backup.gsettings_theme {
            run_command(
                "gsettings",
                &["set", "org.gnome.desktop.interface", "cursor-theme", prev],
            );
            report
                .messages
                .push(format!("Restored gsettings theme to '{prev}'"));
        }
        if let Some(prev) = &backup.kcminputrc {
            std::fs::write(home().join(".config/kcminputrc"), prev)
                .map_err(|e| format!("restore kcminputrc: {e}"))?;
            report.messages.push("Restored KDE Plasma settings".into());
        } else {
            let _ = std::fs::remove_file(home().join(".config/kcminputrc"));
        }
        if let Some(prev) = &backup.xcursor_theme_resource {
            if let Ok(mut child) = std::process::Command::new("xrdb")
                .arg("-merge")
                .stdin(std::process::Stdio::piped())
                .spawn()
            {
                use std::io::Write;
                if let Some(stdin) = child.stdin.as_mut() {
                    let _ = stdin.write_all(format!("{prev}\n").as_bytes());
                }
                let _ = child.wait();
            }
        }
        if backup.installed_theme_dir.exists() {
            let _ = std::fs::remove_dir_all(&backup.installed_theme_dir);
        }
        report.ok = true;
        Ok(report)
    }
}

// ---------------------------------------------------------------------------
// Windows
// ---------------------------------------------------------------------------
#[cfg(windows)]
mod windows {
    use super::*;
    use crate::adapt::generate_windows;
    use crate::pack::CursorRole;
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    const SPI_SETCURSORS: u32 = 0x0057;
    const SPIF_UPDATEINIFILE: u32 = 0x01;
    const SPIF_SENDCHANGE: u32 = 0x02;

    #[link(name = "user32")]
    extern "system" {
        fn SystemParametersInfoW(
            uiAction: u32,
            uiParam: u32,
            pvParam: *mut std::ffi::c_void,
            fWinIni: u32,
        ) -> i32;
    }

    fn apply_system_cursors() -> Result<(), String> {
        let ok = unsafe {
            SystemParametersInfoW(
                SPI_SETCURSORS,
                0,
                std::ptr::null_mut(),
                SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
            )
        };
        if ok == 0 {
            Err("SystemParametersInfoW(SPI_SETCURSORS) failed".into())
        } else {
            Ok(())
        }
    }

    #[derive(Default, Serialize, Deserialize)]
    struct WindowsBackup {
        values: std::collections::BTreeMap<String, Option<String>>,
        scheme: Option<String>,
        scheme_name: Option<String>,
        installed_scheme_name: Option<String>,
        installed_dir: std::path::PathBuf,
    }

    fn cursor_key() -> Result<RegKey, String> {
        RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey_with_flags("Control Panel\\Cursors", winreg::enums::KEY_ALL_ACCESS)
            .map_err(|e| format!("open HKCU\\Control Panel\\Cursors: {e}"))
    }

    fn scheme_key() -> Result<RegKey, String> {
        RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey_with_flags(
                "Control Panel\\Cursors\\Schemes",
                winreg::enums::KEY_ALL_ACCESS,
            )
            .map_err(|e| format!("open Cursors\\Schemes: {e}"))
    }

    pub fn install(project: &PackProject) -> Result<InstallReport, String> {
        let slug = project.slug();
        let mut report = InstallReport::new(Platform::Windows);
        let pack = generate_windows(project)?;
        let dir = app_data_dir().join("Cursors").join(&slug);
        std::fs::create_dir_all(&dir).map_err(|e| format!("create {}: {e}", dir.display()))?;

        for (rel, data) in &pack.files {
            if let Some(file) = rel.strip_prefix(&format!("windows/{slug}/")) {
                if file.ends_with(".cur") {
                    let path = dir.join(file);
                    std::fs::write(&path, data)
                        .map_err(|e| format!("write {}: {e}", path.display()))?;
                }
            }
        }
        report
            .messages
            .push(format!("Installed 17 .cur files into {}", dir.display()));

        let key = cursor_key()?;
        let mut backup = WindowsBackup {
            installed_dir: dir.clone(),
            ..Default::default()
        };
        let names: Vec<String> = key
            .enum_values()
            .filter_map(|v| v.ok().map(|(name, _)| name))
            .collect();
        for name in &names {
            if name == "Scheme Source" {
                continue;
            }
            let prev = key.get_value::<String, _>(name).ok();
            backup.values.insert(name.clone(), prev);
        }
        backup.scheme_name = key.get_value::<String, _>("").ok();
        backup.installed_scheme_name = Some(project.name.clone());
        if let Ok(schemes) = scheme_key() {
            backup.scheme = schemes.get_value::<String, _>(&project.name).ok();
        }
        save_backup(&backup)?;

        key.set_value("Scheme Source", &"1")
            .map_err(|e| format!("set Scheme Source: {e}"))?;
        key.set_value("", &project.name)
            .map_err(|e| format!("set scheme name: {e}"))?;
        for role in CursorRole::ALL {
            let path = dir.join(role.win_file()).to_string_lossy().into_owned();
            key.set_value(role.win_registry(), &path)
                .map_err(|e| format!("set {}: {e}", role.win_registry()))?;
        }
        let scheme_paths: Vec<String> = CursorRole::ALL
            .iter()
            .map(|r| dir.join(r.win_file()).to_string_lossy().into_owned())
            .collect();
        scheme_key()?
            .set_value(&project.name, &scheme_paths.join(","))
            .map_err(|e| format!("register scheme: {e}"))?;
        report
            .messages
            .push(format!("Registered scheme '{}' in HKCU", project.name));

        apply_system_cursors()?;
        report
            .messages
            .push("Applied cursors live via SystemParametersInfo(SPI_SETCURSORS)".into());
        Ok(report)
    }

    pub fn restore() -> Result<InstallReport, String> {
        let mut report = InstallReport::new(Platform::Windows);
        let Some(backup): Option<WindowsBackup> = read_backup()? else {
            return Err("No CursorForge backup found to restore".into());
        };
        let key = cursor_key()?;
        for (name, value) in &backup.values {
            match value {
                Some(v) => key
                    .set_value(name, v)
                    .map_err(|e| format!("restore {name}: {e}"))?,
                None => {
                    let _ = key.delete_value(name);
                }
            }
        }
        match &backup.scheme_name {
            Some(v) => key.set_value("", v).map_err(|e| e.to_string())?,
            None => {
                let _ = key.delete_value("");
            }
        }
        if let Ok(schemes) = scheme_key() {
            if let Some(name) = &backup.installed_scheme_name {
                let _ = schemes.delete_value(name);
            }
        }
        apply_system_cursors()?;
        if backup.installed_dir.exists() {
            let _ = std::fs::remove_dir_all(&backup.installed_dir);
        }
        report
            .messages
            .push("Restored previous Windows cursor scheme".into());
        Ok(report)
    }
}

// ---------------------------------------------------------------------------
// macOS
// ---------------------------------------------------------------------------
#[cfg(target_os = "macos")]
mod macos {
    use super::*;
    use crate::adapt::generate_macos;

    #[derive(Default, Serialize, Deserialize)]
    struct MacosBackup {
        theme_path: std::path::PathBuf,
        support_path: std::path::PathBuf,
    }

    pub fn install(project: &PackProject) -> Result<InstallReport, String> {
        let slug = project.slug();
        let mut report = InstallReport::new(Platform::Macos);
        let pack = generate_macos(project)?;
        let (_, plist) = pack
            .files
            .first()
            .ok_or_else(|| "no macOS theme generated".to_string())?;

        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()));
        let cursors_dir = home.join("Library/Cursors");
        let support_dir = app_data_dir();
        std::fs::create_dir_all(&cursors_dir)
            .map_err(|e| format!("create {}: {e}", cursors_dir.display()))?;
        std::fs::create_dir_all(&support_dir)
            .map_err(|e| format!("create {}: {e}", support_dir.display()))?;
        let theme_path = cursors_dir.join(format!("{slug}.cursor"));
        let support_path = support_dir.join(format!("{slug}.cursor"));
        std::fs::write(&theme_path, plist)
            .map_err(|e| format!("write {}: {e}", theme_path.display()))?;
        std::fs::write(&support_path, plist)
            .map_err(|e| format!("write {}: {e}", support_path.display()))?;
        save_backup(&MacosBackup {
            theme_path: theme_path.clone(),
            support_path: support_path.clone(),
        })?;
        report
            .messages
            .push(format!("Installed macOS theme to {}", theme_path.display()));

        // macOS protects system cursors; MaCursor / Mousecape provide the
        // privileged helper that actually swaps them. Auto-open if installed.
        let macursor = std::path::Path::new("/Applications/MaCursor.app").exists()
            || home.join("Applications/MaCursor.app").exists();
        let mousecape = std::path::Path::new("/Applications/Mousecape.app").exists();
        if macursor {
            if std::process::Command::new("open")
                .args(["-a", "MaCursor"])
                .arg(&theme_path)
                .status()
                .is_ok()
            {
                report
                    .messages
                    .push("Opened MaCursor to import the theme - click Apply to activate".into());
            }
        } else if mousecape {
            if std::process::Command::new("open")
                .args(["-a", "Mousecape"])
                .arg(&theme_path)
                .status()
                .is_ok()
            {
                report
                    .messages
                    .push("Opened Mousecape to import the theme - click Apply to activate".into());
            }
        } else {
            report.warnings.push(
                "macOS restricts direct system cursor replacement. Install the free MaCursor app \
                 (or Mousecape) to apply this .cursor theme system-wide; the theme file is ready \
                 to double-click."
                    .into(),
            );
        }
        Ok(report)
    }

    pub fn restore() -> Result<InstallReport, String> {
        let mut report = InstallReport::new(Platform::Macos);
        let Some(backup): Option<MacosBackup> = read_backup()? else {
            return Err("No CursorForge backup found to restore".into());
        };
        let _ = std::fs::remove_file(&backup.theme_path);
        let _ = std::fs::remove_file(&backup.support_path);
        report
            .messages
            .push("Removed installed macOS theme file".into());
        report.warnings.push(
            "Use MaCursor -> Restore Default (or Mousecape -> Restore Default Cursors) to revert live cursors."
                .into(),
        );
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn app_data_path_is_nonempty() {
        assert!(app_data_dir().to_string_lossy().contains("CursorForge"));
    }
}
