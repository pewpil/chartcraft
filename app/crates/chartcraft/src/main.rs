//! ChartCraft — a native, local-first diagramming and whiteboard workspace.

mod app;
mod canvas;
mod control;
mod data_ui;
mod dialogs;
mod facilitation_ui;
mod headless;
mod history_ui;
mod library_ui;
mod icons;
mod panels;
mod theme;
mod ui;
mod welcome;

use std::path::{Path, PathBuf};

use app::{ChartCraftApp, Startup};
use theme::ThemeMode;

fn main() -> eframe::Result<()> {
    let startup = parse_args();
    if let Some(path) = &startup.screenshot {
        // Build checks need a picture, not a window. Rendering the sample board
        // headlessly avoids focus stealing, hidden-workspace throttling and the
        // blank frames a compositor gives an off-screen test window.
        // Preferred: rasterise the real app frame. Fallback: export the board
        // itself, so a check still gets a useful picture on an unusual host.
        match headless::run(path, startup.clone()) {
            Ok(()) => return Ok(()),
            Err(ui_error) => {
                eprintln!("UI screenshot renderer unavailable: {ui_error}; exporting board instead");
                if let Err(e) = render_screenshot(&startup, path) {
                    eprintln!("screenshot failed: {e}");
                    std::process::exit(1);
                }
                return Ok(());
            }
        }
    }
    if std::env::var("CHARTCRAFT_DEBUG").is_ok() {
        eprintln!("ChartCraft starting with {startup:?}");
    }

    // Interactive build checks opt into a separate window identity. Normal launches
    // keep the real app id, so the person's own window stays on their workspace.
    let test_window = std::env::var_os("CRAFT_TEST_WINDOW").is_some();
    let (title, app_id) = if test_window {
        ("ChartCraft [test]", "io.github.pewpil.chartcraft.test")
    } else {
        ("ChartCraft", "io.github.pewpil.chartcraft")
    };
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(title)
        .with_inner_size([1440.0, 900.0])
        .with_min_inner_size([1000.0, 640.0])
        .with_app_id(app_id);
    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../../../assets/icon.png")) {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }
    let options = eframe::NativeOptions {
        viewport,
        vsync: true,
        multisampling: 0,
        depth_buffer: 0,
        stencil_buffer: 0,
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };

    eframe::run_native(
        "ChartCraft",
        options,
        Box::new(move |cc| {
            theme::install_fonts(&cc.egui_ctx);
            let mode = match startup.theme.as_deref() {
                Some("dark") => ThemeMode::Dark,
                _ => ThemeMode::Light,
            };
            theme::Theme::for_mode(mode).apply(&cc.egui_ctx);
            Ok(Box::new(ChartCraftApp::new(cc, startup.clone())))
        }),
    )
}

fn render_screenshot(startup: &Startup, path: &Path) -> Result<(), String> {
    let doc = if let Some(p) = &startup.path {
        chartcraft_core::io::load(p).map_err(|e| e.to_string())?
    } else if let Some(template) = &startup.template {
        chartcraft_core::templates::template_document(template)
    } else {
        chartcraft_core::templates::sample_document()
    };
    let options = chartcraft_core::render::ExportOptions {
        page: doc.active_page,
        padding: 48.0,
        scale: 1.0,
        background: true,
    };
    chartcraft_core::render::export_file(&doc, path, "png", &options)?;
    println!("Screenshot saved to {}", path.display());
    Ok(())
}

fn parse_args() -> Startup {
    let mut startup = Startup::default();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--screenshot" => {
                if i + 1 < args.len() {
                    startup.screenshot = Some(PathBuf::from(&args[i + 1]));
                    i += 1;
                }
            }
            "--control" => {
                if i + 1 < args.len() {
                    startup.control = args[i + 1].parse::<u16>().ok();
                    i += 1;
                }
            }
            "--theme" => {
                if i + 1 < args.len() {
                    startup.theme = Some(args[i + 1].clone());
                    i += 1;
                }
            }
            "--template" => {
                if i + 1 < args.len() {
                    startup.template = Some(args[i + 1].clone());
                    i += 1;
                }
            }
            "--sample" => startup.sample = true,
            "--help" | "-h" => {
                println!(
                    "ChartCraft {}\n\nUsage: chartcraft [board.chartcraft] [options]\n\nOptions:\n  --screenshot <file.png>  Draw the window and save a PNG, then exit\n  --control <port>         Local JSON control channel on 127.0.0.1\n  --theme light|dark       Start in a theme\n  --template <id>          Start a new board from a template\n  --sample                 Open the built-in sample board",
                    chartcraft_core::VERSION
                );
                std::process::exit(0);
            }
            "--version" => {
                println!("ChartCraft {}", chartcraft_core::VERSION);
                std::process::exit(0);
            }
            other if other.starts_with("--") => {
                eprintln!("Unknown option {other}");
            }
            other => {
                startup.path = Some(PathBuf::from(other));
            }
        }
        i += 1;
    }
    startup
}
