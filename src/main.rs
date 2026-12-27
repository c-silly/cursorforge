mod adapt;
mod app;
mod art;
mod editor;
mod emoji;
mod formats;
mod install;
mod pack;

use std::path::PathBuf;

fn print_help() {
    println!(
        "CursorForge - pixel-art mouse cursor pack studio\n\
         \n\
         Usage:\n\
           cursorforge                     Launch the graphical editor\n\
           cursorforge --export <dir>      Generate all platform packs + ZIP into <dir>\n\
           cursorforge --install <json>    Install a saved .cursorforge.json pack\n\
           cursorforge --restore           Restore previously backed-up OS settings\n\
           cursorforge --help              Show this help"
    );
}

fn cli(args: &[String]) -> Result<(), String> {
    match args.first().map(|s| s.as_str()) {
        Some("--help") | Some("-h") => {
            print_help();
            Ok(())
        }
        Some("--export") => {
            let dir = PathBuf::from(args.get(1).ok_or("--export needs a directory")?);
            let project = load_project(args.get(2))?;
            let pack = adapt::generate_all(&project)?;
            let zip = pack.to_zip()?;
            pack.write_to(&dir)?;
            let zip_path = dir.join(format!("{}-cursor-pack.zip", project.slug()));
            std::fs::write(&zip_path, zip).map_err(|e| e.to_string())?;
            println!(
                "Exported {} files to {} and {}",
                pack.files.len(),
                dir.display(),
                zip_path.display()
            );
            Ok(())
        }
        Some("--install") => {
            let path = args.get(1).ok_or("--install needs a project .json path")?;
            let project = load_project(Some(path))?;
            let report = install::install(&project)?;
            for msg in &report.messages {
                println!("OK: {msg}");
            }
            for warn in &report.warnings {
                println!("NOTE: {warn}");
            }
            Ok(())
        }
        Some("--restore") => {
            let report = install::restore()?;
            for msg in &report.messages {
                println!("OK: {msg}");
            }
            for warn in &report.warnings {
                println!("NOTE: {warn}");
            }
            Ok(())
        }
        Some(other) => Err(format!("Unknown argument: {other} (try --help)")),
        None => Ok(()),
    }
}

fn load_project(path: Option<&String>) -> Result<pack::PackProject, String> {
    match path {
        Some(p) => {
            let text = std::fs::read_to_string(p).map_err(|e| format!("read {p}: {e}"))?;
            let mut project: pack::PackProject =
                serde_json::from_str(&text).map_err(|e| format!("parse {p}: {e}"))?;
            project.ensure_all_roles(32);
            Ok(project)
        }
        None => Ok(art::starter_project()),
    }
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !args.is_empty() {
        if let Err(e) = cli(&args) {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
        return Ok(());
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 780.0])
            .with_min_inner_size([880.0, 620.0]),
        ..Default::default()
    };
    eframe::run_native(
        "CursorForge - Pixel Cursor Pack Studio",
        options,
        Box::new(|cc| Ok(Box::new(app::CursorForgeApp::new(cc)))),
    )
}
