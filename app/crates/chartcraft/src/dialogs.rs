//! Modal dialogs: shortcuts, about, share, export and renaming.

use egui::{pos2, vec2, Color32, CornerRadius, Layout, RichText, Stroke};
use serde_json::json;

use chartcraft_core::render::ExportOptions;

use crate::app::ChartCraftApp;
use crate::theme::{self, Theme};
use crate::ui;

#[derive(Clone, Debug)]
pub struct ExportDialog {
    pub format: String,
    pub scale: f32,
    pub page: usize,
    pub transparent: bool,
    pub path: String,
}

impl ExportDialog {
    pub fn new(app: &ChartCraftApp) -> Self {
        let folder = if !app.settings.last_folder.is_empty() {
            app.settings.last_folder.clone()
        } else {
            dirs::document_dir()
                .or_else(dirs::home_dir)
                .unwrap_or_default()
                .to_string_lossy()
                .to_string()
        };
        let name = format!("{}.png", crate::app::safe_name(&app.doc.title));
        let path = std::path::Path::new(&folder).join(name);
        Self {
            format: "png".into(),
            scale: 2.0,
            page: app.doc.active_page,
            transparent: false,
            path: path.to_string_lossy().to_string(),
        }
    }
}

fn dim(ctx: &egui::Context, t: &Theme) {
    let screen = ctx.screen_rect();
    ctx.layer_painter(egui::LayerId::new(
        egui::Order::Middle,
        egui::Id::new("modal-dim"),
    ))
    .rect_filled(
        screen,
        CornerRadius::ZERO,
        Color32::from_black_alpha(if t.dark { 160 } else { 80 }),
    );
}

fn modal_window<'a>(title: &str, t: &Theme, width: f32) -> egui::Window<'a> {
    egui::Window::new(title)
        .title_bar(false)
        .resizable(false)
        .collapsible(false)
        .anchor(egui::Align2::CENTER_CENTER, vec2(0.0, 0.0))
        .fixed_size(vec2(width, 0.0))
        .frame(
            egui::Frame::new()
                .fill(t.panel)
                .stroke(Stroke::new(1.0, t.border))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(egui::Margin::same(0)),
        )
}

fn modal_header(ui: &mut egui::Ui, t: &Theme, title: &str, subtitle: Option<&str>, close: &mut bool) {
    ui.horizontal(|ui| {
        ui.add_space(18.0);
        ui.vertical(|ui| {
            ui.add_space(14.0);
            ui.label(RichText::new(title).size(18.0).color(t.text).family(egui::FontFamily::Name(theme::FAMILY_SEMIBOLD.into())));
            if let Some(subtitle) = subtitle {
                ui.label(RichText::new(subtitle).size(11.0).color(t.text_dim));
            }
            ui.add_space(12.0);
        });
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add_space(12.0);
            if ui::close_button(ui, t) {
                *close = true;
            }
        });
    });
    let y = ui.max_rect().top() + 62.0;
    ui.painter().line_segment(
        [pos2(ui.max_rect().left(), y), pos2(ui.max_rect().right(), y)],
        Stroke::new(1.0, t.border),
    );
}

pub fn shortcuts_modal(app: &mut ChartCraftApp, ctx: &egui::Context) {
    let t = app.theme();
    let mut close = false;
    dim(ctx, &t);
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        close = true;
    }
    modal_window("Keyboard shortcuts", &t, 640.0)
        .show(ctx, |ui| {
            modal_header(ui, &t, "Keyboard shortcuts", Some("Work quickly without leaving the canvas."), &mut close);
            ui.add_space(12.0);
            ui.horizontal_top(|ui| {
                ui.add_space(20.0);
                ui.vertical(|ui| {
                    shortcut_group(ui, &t, "TOOLS", &[
                        ("Select", "V"),
                        ("Pan", "H"),
                        ("Rectangle", "R"),
                        ("Connector", "L"),
                        ("Text", "T"),
                        ("Sticky note", "S"),
                        ("Frame", "F"),
                        ("Freehand", "P"),
                    ]);
                });
                ui.add_space(26.0);
                ui.vertical(|ui| {
                    shortcut_group(ui, &t, "EDIT", &[
                        ("Undo", "Ctrl Z"),
                        ("Redo", "Ctrl Shift Z"),
                        ("Copy", "Ctrl C"),
                        ("Paste", "Ctrl V"),
                        ("Duplicate", "Ctrl D"),
                        ("Delete", "Delete"),
                        ("Select all", "Ctrl A"),
                        ("Group", "Ctrl G"),
                    ]);
                });
                ui.add_space(26.0);
                ui.vertical(|ui| {
                    shortcut_group(ui, &t, "VIEW & FILE", &[
                        ("Zoom in", "Ctrl +"),
                        ("Zoom out", "Ctrl −"),
                        ("Actual size", "Ctrl 0"),
                        ("Fit to screen", "Shift 1"),
                        ("Save", "Ctrl S"),
                        ("Export", "Ctrl Shift E"),
                        ("Present", "F5"),
                        ("Finish text", "Esc"),
                    ]);
                });
            });
            ui.add_space(16.0);
        });
    if close {
        app.shortcuts_open = false;
    }
}

fn shortcut_group(ui: &mut egui::Ui, t: &Theme, title: &str, items: &[(&str, &str)]) {
    ui.label(RichText::new(title).size(9.5).color(t.text_faint).family(egui::FontFamily::Name(theme::FAMILY_SEMIBOLD.into())));
    ui.add_space(5.0);
    for (label, shortcut) in items {
        ui.horizontal(|ui| {
            ui.add_sized([96.0, 18.0], egui::Label::new(RichText::new(*label).size(11.5).color(t.text)));
            ui.label(RichText::new(*shortcut).size(10.0).monospace().color(t.text_faint));
        });
        ui.add_space(2.0);
    }
}

pub fn about_modal(app: &mut ChartCraftApp, ctx: &egui::Context) {
    let t = app.theme();
    let mut close = false;
    dim(ctx, &t);
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        close = true;
    }
    modal_window("About ChartCraft", &t, 540.0)
        .show(ctx, |ui| {
            modal_header(ui, &t, "ChartCraft", Some("A native, offline visual workspace."), &mut close);
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.add_space(22.0);
                let (rect, _) = ui.allocate_exact_size(vec2(54.0, 54.0), egui::Sense::hover());
                ui.painter().rect_filled(rect, CornerRadius::same(14), t.accent);
                for (x, y) in [(12.0, 12.0), (31.0, 12.0), (21.0, 34.0)] {
                    let r = egui::Rect::from_min_size(
                        rect.min + vec2(x, y),
                        vec2(13.0, 10.0),
                    );
                    ui.painter().rect_filled(r, CornerRadius::same(2), Color32::WHITE);
                }
                ui.vertical(|ui| {
                    ui.label(RichText::new(format!("Version {}", chartcraft_core::VERSION)).size(11.0).color(t.text_dim));
                    ui.label(RichText::new("Rust · egui · eframe").size(11.0).color(t.text_faint));
                    ui.label(RichText::new("Document format v1").size(11.0).color(t.text_faint));
                });
            });
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                ui.add_space(22.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new("No account. No cloud. No telemetry.").size(13.0).color(t.text).family(egui::FontFamily::Name(theme::FAMILY_SEMIBOLD.into())));
                    ui.label(RichText::new("Boards are plain .chartcraft JSON files that stay on your device. The CLI and MCP server use the same command engine as this window.").size(11.5).color(t.text_dim));
                    ui.add_space(8.0);
                    ui.label(RichText::new("Documentation lives in docs/format.md, docs/cli.md and docs/mcp.md.").size(10.5).color(t.text_faint));
                });
            });
            ui.add_space(16.0);
        });
    if close {
        app.about_open = false;
    }
}

pub fn share_modal(app: &mut ChartCraftApp, ctx: &egui::Context) {
    let t = app.theme();
    let mut close = false;
    dim(ctx, &t);
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        close = true;
    }
    let mut export_png = false;
    let mut export_svg = false;
    let mut export_more = false;
    modal_window("Share", &t, 480.0)
        .show(ctx, |ui| {
            modal_header(ui, &t, "Share this board", Some("ChartCraft is local-first. Sharing means exporting a file."), &mut close);
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                ui.add_space(22.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new("Everything stays on this device").size(12.0).color(t.text).family(egui::FontFamily::Name(theme::FAMILY_SEMIBOLD.into())));
                    ui.label(RichText::new("There is no cloud workspace, login or link sharing. Export a crisp PNG or an editable SVG and send it however you like.").size(11.0).color(t.text_dim));
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui::primary_button(ui, &t, "Export PNG").clicked() {
                            export_png = true;
                        }
                        if ui::secondary_button(ui, &t, "Export SVG").clicked() {
                            export_svg = true;
                        }
                        if ui::secondary_button(ui, &t, "More options…").clicked() {
                            export_more = true;
                        }
                    });
                    ui.add_space(6.0);
                    ui.label(RichText::new("Tip: the .chartcraft file itself is a readable JSON document.").size(10.0).color(t.text_faint));
                });
            });
            ui.add_space(16.0);
        });
    if export_png {
        close = true;
        app.export_now("png");
    }
    if export_svg {
        close = true;
        app.export_now("svg");
    }
    if export_more {
        close = true;
        app.open_export();
    }
    if close {
        app.share_open = false;
    }
}

pub fn export_modal(app: &mut ChartCraftApp, ctx: &egui::Context) {
    let t = app.theme();
    let Some(mut dialog) = app.export_dialog.clone() else {
        return;
    };
    let mut close = false;
    let mut do_export = false;
    let mut browse = false;
    dim(ctx, &t);
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        close = true;
    }
    modal_window("Export", &t, 540.0)
        .show(ctx, |ui| {
            modal_header(ui, &t, "Export board", Some("PNG for sharing, SVG for editing elsewhere."), &mut close);
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                ui.add_space(22.0);
                ui.vertical(|ui| {
                    ui.set_width(492.0);
                    ui.label(RichText::new("Format").size(10.0).color(t.text_faint).family(egui::FontFamily::Name(theme::FAMILY_SEMIBOLD.into())));
                    let idx = if dialog.format == "svg" { 1 } else { 0 };
                    let chosen = ui::segmented(ui, &t, ["PNG", "SVG"], idx);
                    dialog.format = if chosen == 1 { "svg".into() } else { "png".into() };
                    if !dialog.path.trim().is_empty() {
                        let mut path = std::path::PathBuf::from(dialog.path.trim());
                        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                            if ext.eq_ignore_ascii_case("png") || ext.eq_ignore_ascii_case("svg") {
                                path.set_extension(&dialog.format);
                                dialog.path = path.to_string_lossy().into_owned();
                            }
                        }
                    }
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Page").size(11.0).color(t.text_dim));
                        egui::ComboBox::from_id_salt("export-page")
                            .selected_text(
                                app.doc
                                    .pages
                                    .get(dialog.page)
                                    .map(|p| p.name.clone())
                                    .unwrap_or_else(|| "Page 1".into()),
                            )
                            .width(180.0)
                            .show_ui(ui, |ui| {
                                for (i, page) in app.doc.pages.iter().enumerate() {
                                    if ui.selectable_label(dialog.page == i, page.name.clone()).clicked() {
                                        dialog.page = i;
                                    }
                                }
                            });
                    });
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Scale").size(11.0).color(t.text_dim));
                        ui.add(egui::Slider::new(&mut dialog.scale, 0.5..=4.0).show_value(true).suffix("×"));
                    });
                    ui.checkbox(&mut dialog.transparent, "Transparent background");
                    ui.add_space(10.0);
                    ui.label(RichText::new("File").size(10.0).color(t.text_faint).family(egui::FontFamily::Name(theme::FAMILY_SEMIBOLD.into())));
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut dialog.path)
                                .desired_width(390.0)
                                .hint_text("Where to save"),
                        );
                        if ui::secondary_button(ui, &t, "Browse…").clicked() {
                            browse = true;
                        }
                    });
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui::primary_button(ui, &t, "Export").clicked() {
                            do_export = true;
                        }
                        if ui::secondary_button(ui, &t, "Cancel").clicked() {
                            close = true;
                        }
                        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(format!("{} · {:.1}×", app.doc.page_or_first().name, dialog.scale)).size(9.5).color(t.text_faint));
                        });
                    });
                });
            });
            ui.add_space(18.0);
        });

    if browse {
        let mut fd = rfd::FileDialog::new()
            .set_title("Export board")
            .set_file_name(format!("{}.{}", crate::app::safe_name(&app.doc.title), dialog.format))
            .add_filter(dialog.format.to_uppercase(), &[dialog.format.as_str()]);
        if !app.settings.last_folder.is_empty() {
            fd = fd.set_directory(&app.settings.last_folder);
        }
        if let Some(path) = fd.save_file() {
            dialog.path = path.to_string_lossy().to_string();
        }
    }
    if do_export {
        if dialog.path.trim().is_empty() {
            app.toast("Choose where to save the export");
        } else {
            let mut path = std::path::PathBuf::from(dialog.path.clone());
            if path.extension().is_none_or(|e| !e.eq_ignore_ascii_case(&dialog.format)) {
                path.set_extension(&dialog.format);
            }
            let options = ExportOptions {
                page: dialog.page,
                padding: 48.0,
                scale: dialog.scale as f64,
                background: !dialog.transparent,
            };
            match chartcraft_core::render::export_file(&app.doc, &path, &dialog.format, &options) {
                Ok(()) => {
                    if let Some(folder) = path.parent() {
                        app.settings.last_folder = folder.to_string_lossy().to_string();
                    }
                    app.toast(format!(
                        "Exported {}",
                        path.file_name().and_then(|f| f.to_str()).unwrap_or("board")
                    ));
                    close = true;
                }
                Err(e) => app.toast(e),
            }
        }
    }
    if close {
        app.export_dialog = None;
    } else {
        app.export_dialog = Some(dialog);
    }
}

pub fn rename_modal(app: &mut ChartCraftApp, ctx: &egui::Context) {
    let t = app.theme();
    let mut close = false;
    let mut commit_page: Option<(usize, String)> = None;
    let mut commit_layer: Option<(String, String)> = None;
    dim(ctx, &t);
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        close = true;
    }
    if let Some((idx, mut text)) = app.rename_page.clone() {
        modal_window("Rename page", &t, 420.0).show(ctx, |ui| {
            modal_header(ui, &t, "Rename page", Some("Keep page names short and descriptive."), &mut close);
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.add_space(20.0);
                let resp = ui.add_sized([370.0, 30.0], egui::TextEdit::singleline(&mut text));
                resp.request_focus();
                if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    commit_page = Some((idx, text.clone()));
                    close = true;
                }
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.add_space(20.0);
                if ui::primary_button(ui, &t, "Rename").clicked() {
                    commit_page = Some((idx, text.clone()));
                    close = true;
                }
                if ui::secondary_button(ui, &t, "Cancel").clicked() {
                    close = true;
                }
            });
            ui.add_space(14.0);
        });
    } else if let Some((id, mut text)) = app.rename_layer.clone() {
        modal_window("Rename layer", &t, 420.0).show(ctx, |ui| {
            modal_header(ui, &t, "Rename layer", Some("Layers keep annotations and content organised."), &mut close);
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.add_space(20.0);
                let resp = ui.add_sized([370.0, 30.0], egui::TextEdit::singleline(&mut text));
                resp.request_focus();
                if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    commit_layer = Some((id.clone(), text.clone()));
                    close = true;
                }
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.add_space(20.0);
                if ui::primary_button(ui, &t, "Rename").clicked() {
                    commit_layer = Some((id.clone(), text.clone()));
                    close = true;
                }
                if ui::secondary_button(ui, &t, "Cancel").clicked() {
                    close = true;
                }
            });
            ui.add_space(14.0);
        });
    }
    if let Some((idx, name)) = commit_page {
        app.run("page.rename", json!({"page": idx, "name": name}));
    }
    if let Some((layer, name)) = commit_layer {
        app.run("layer.update", json!({"layer": layer, "name": name}));
    }
    if close {
        app.rename_page = None;
        app.rename_layer = None;
    }
}
