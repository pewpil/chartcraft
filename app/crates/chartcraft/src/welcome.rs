//! First-run welcome screen and the template gallery.

use egui::{pos2, vec2, Align, Button, Color32, CornerRadius, Layout, Rect, RichText, Sense, Stroke, StrokeKind, Ui};
use chartcraft_core::templates;

use crate::app::{recent_time, safe_name, ChartCraftApp, Screen, TemplateModal};
use crate::icons::Icon;
use crate::theme::{self, Theme};
use crate::ui;
use crate::canvas;

pub fn welcome_screen(app: &mut ChartCraftApp, ctx: &egui::Context) {
    let t = app.theme();
    if app.theme_applied != Some(app.theme_mode) {
        t.apply(ctx);
        app.theme_applied = Some(app.theme_mode);
    }
    app.build_welcome_previews();
    egui::TopBottomPanel::top("welcome-top")
        .exact_height(56.0)
        .frame(
            egui::Frame::new()
                .fill(t.panel)
                .inner_margin(egui::Margin::symmetric(24, 10)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                let _ = app.wordmark(ui, &t);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui::icon_button(ui, &t, Icon::Sun, "Toggle theme", None, false, true).clicked() {
                        app.toggle_theme();
                    }
                    offline(&t, ui);
                    ui.label(RichText::new("All boards stay on this device").size(11.0).color(t.text_faint));
                });
            });
        });

    egui::CentralPanel::default()
        .frame(egui::Frame::new().fill(if t.dark { t.chrome } else { theme::color("#fafbfc") }))
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add_space(26.0);
                    let avail = ui.available_width();
                    let content_w = 1180.0f32.min(avail - 48.0);
                    let margin = ((avail - content_w) / 2.0).max(24.0);
                    ui.horizontal(|ui| {
                        ui.add_space(margin);
                        ui.vertical(|ui| {
                            ui.set_width(content_w);
                            ui.horizontal_top(|ui| {
                                let left_w = (content_w * 0.36).max(320.0);
                                ui.vertical(|ui| {
                                    ui.set_width(left_w - 24.0);
                                    hero(app, ui, &t);
                                    ui.add_space(28.0);
                                    recents(app, ui, &t);
                                });
                                ui.add_space(24.0);
                                ui.vertical(|ui| {
                                    let right_w = content_w - left_w - 24.0;
                                    ui.set_width(right_w);
                                    featured_templates(app, ui, &t);
                                });
                            });
                            ui.add_space(26.0);
                            feature_strip(ui, &t, content_w);
                            ui.add_space(24.0);
                            footer(ui, &t);
                        });
                    });
                    ui.add_space(24.0);
                });
        });
}

fn hero(app: &mut ChartCraftApp, ui: &mut Ui, t: &Theme) {
    ui.add_space(6.0);
    ui.label(
        RichText::new("CHARTCRAFT WORKSPACE")
            .size(10.0)
            .color(t.accent)
            .family(egui::FontFamily::Name(theme::FAMILY_SEMIBOLD.into())),
    );
    ui.add_space(6.0);
    ui.label(
        RichText::new("Where ideas take shape")
            .size(34.0)
            .color(t.text)
            .family(egui::FontFamily::Name(theme::FAMILY_SEMIBOLD.into())),
    );
    ui.add_space(8.0);
    ui.label(
        RichText::new("Diagram, plan and think together on one infinite canvas. Flowcharts, mind maps, wireframes and whiteboards — all local, all unlocked.")
            .size(13.0)
            .color(t.text_dim),
    );
    ui.add_space(18.0);
    ui.horizontal(|ui| {
        if ui::primary_button(ui, t, "New blank board").clicked() {
            app.new_blank();
        }
        if ui::secondary_button(ui, t, "Open a board…").clicked() {
            app.open_dialog();
        }
    });
    ui.add_space(10.0);
    let sample = ui.add(
        Button::new(RichText::new("Explore the sample board  ›").size(12.0).color(t.accent))
            .frame(false),
    );
    if sample.clicked() {
        app.open_sample();
    }
    ui.add_space(20.0);
    // Quick facts
    egui::Frame::new()
        .fill(if t.dark { t.panel_alt } else { theme::color("#f2f2ff") })
        .stroke(Stroke::new(1.0, t.accent.gamma_multiply(0.25)))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
                icons::paint_icon(ui.painter(), rect.shrink(3.0), Icon::Cloud, t.accent, 1.4);
                ui.vertical(|ui| {
                    ui.label(RichText::new("Offline by design").size(12.0).color(t.text).family(egui::FontFamily::Name(theme::FAMILY_SEMIBOLD.into())));
                    ui.label(RichText::new("No account, no cloud, no telemetry. Save files wherever you like.").size(10.5).color(t.text_dim));
                });
            });
        });
}

fn recents(app: &mut ChartCraftApp, ui: &mut Ui, t: &Theme) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("Recent boards").size(13.0).color(t.text).family(egui::FontFamily::Name(theme::FAMILY_SEMIBOLD.into())));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.add(Button::new(RichText::new("Open…").size(11.0).color(t.text_dim)).frame(false)).clicked() {
                app.open_dialog();
            }
        });
    });
    ui.add_space(6.0);
    let recents = app.settings.recent.clone();
    if recents.is_empty() {
        egui::Frame::new()
            .fill(t.panel)
            .stroke(Stroke::new(1.0, t.border))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(14, 14))
            .show(ui, |ui| {
                ui.label(RichText::new("No boards yet").size(12.0).color(t.text_dim));
                ui.label(RichText::new("Create a board or open one of the templates to get started.").size(11.0).color(t.text_faint));
            });
    }
    let mut to_open = None;
    for recent in recents.iter().take(5) {
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 50.0), Sense::click());
        if resp.hovered() {
            ui.painter().rect_filled(rect, CornerRadius::same(7), t.hover);
        }
        let icon_rect = Rect::from_min_size(rect.min + vec2(10.0, 14.0), vec2(20.0, 20.0));
        icons::paint_icon(ui.painter(), icon_rect, Icon::Page, t.accent, 1.3);
        ui.painter().text(
            pos2(rect.left() + 40.0, rect.top() + 16.0),
            egui::Align2::LEFT_CENTER,
            truncate(&recent.title, 34),
            theme::medium(12.0),
            t.text,
        );
        ui.painter().text(
            pos2(rect.left() + 40.0, rect.top() + 33.0),
            egui::Align2::LEFT_CENTER,
            truncate(&recent.path, 46),
            theme::body(9.5),
            t.text_faint,
        );
        ui.painter().text(
            pos2(rect.right() - 12.0, rect.top() + 16.0),
            egui::Align2::RIGHT_CENTER,
            recent_time(recent.opened_at),
            theme::body(9.5),
            t.text_faint,
        );
        if resp.clicked() {
            to_open = Some(recent.path.clone());
        }
        ui.add_space(2.0);
    }
    if let Some(path) = to_open {
        app.open_path(std::path::PathBuf::from(path));
    }
    ui.add_space(6.0);
    if ui::secondary_button(ui, t, "Browse all templates").clicked() {
        app.open_template_modal();
    }
}

fn featured_templates(app: &mut ChartCraftApp, ui: &mut Ui, t: &Theme) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("Start from a template").size(15.0).color(t.text).family(egui::FontFamily::Name(theme::FAMILY_SEMIBOLD.into())));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let template_count = templates::all_templates().len();
            ui::small_pill(ui, t, &format!("{template_count} UNLOCKED"), t.success);
        });
    });
    ui.add_space(3.0);
    ui.label(RichText::new("Every template is fully editable, offline and free.").size(11.0).color(t.text_dim));
    ui.add_space(10.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
        for category in templates::template_categories().into_iter().take(6) {
            let selected = app.welcome_category.as_str() == category;
            let button = Button::new(
                RichText::new(category)
                    .size(10.5)
                    .color(if selected { Color32::WHITE } else { t.text_dim }),
            )
            .fill(if selected { t.accent } else { t.panel })
            .stroke(Stroke::new(1.0, if selected { t.accent } else { t.border }))
            .corner_radius(CornerRadius::same(20))
            .min_size(vec2(0.0, 25.0));
            if ui.add(button).clicked() {
                app.welcome_category = category.to_string();
            }
        }
    });
    ui.add_space(10.0);
    let list: Vec<&templates::TemplateDef> = templates::templates_in(&app.welcome_category)
        .into_iter()
        .take(6)
        .collect();
    let card_w = ((ui.available_width() - 12.0) / 3.0).max(150.0);
    let mut open = None;
    for chunk in list.chunks(3) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            for def in chunk {
                let (rect, resp) = ui.allocate_exact_size(vec2(card_w, 148.0), Sense::click());
                let hover = resp.hovered();
                ui.painter().rect_filled(
                    rect,
                    CornerRadius::same(9),
                    if hover { t.hover } else { t.panel },
                );
                ui.painter().rect_stroke(
                    rect,
                    CornerRadius::same(9),
                    Stroke::new(1.0, if hover { t.accent.gamma_multiply(0.4) } else { t.border }),
                    StrokeKind::Inside,
                );
                let preview_rect = Rect::from_min_size(rect.min + vec2(8.0, 8.0), vec2(rect.width() - 16.0, 86.0));
                if let Some(doc) = app.preview_doc(def.id) {
                    canvas::paint_doc_preview(ui.painter(), preview_rect, doc, t);
                }
                ui.painter().text(
                    pos2(rect.left() + 11.0, rect.bottom() - 38.0),
                    egui::Align2::LEFT_CENTER,
                    truncate(def.name, 24),
                    theme::semibold(11.0),
                    t.text,
                );
                ui.painter().text(
                    pos2(rect.left() + 11.0, rect.bottom() - 21.0),
                    egui::Align2::LEFT_CENTER,
                    def.category,
                    theme::body(9.0),
                    t.text_faint,
                );
                if resp.clicked() {
                    open = Some(def.id.to_string());
                }
                resp.on_hover_text(def.description);
            }
        });
    }
    ui.add_space(8.0);
    if ui.add(Button::new(RichText::new("Browse the full gallery  ›").size(11.5).color(t.accent)).frame(false)).clicked() {
        app.open_template_modal();
    }
    if let Some(id) = open {
        app.open_template(&id);
    }
}

fn feature_strip(ui: &mut Ui, t: &Theme, content_w: f32) {
    let gap = 10.0;
    let card_w = (content_w - gap * 2.0) / 3.0;
    let features = [
        (Icon::Frame, "Infinite canvas", "Pan, zoom and arrange anything without running out of room."),
        (Icon::Template, "Every library unlocked", "Flowcharts, UML, wireframes, org charts and 90+ shapes."),
        (Icon::Save, "Local by default", "Plain JSON on your device. Save, export and move it anywhere."),
    ];
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = vec2(gap, 0.0);
        for (icon, title, desc) in features {
            let (rect, _) = ui.allocate_exact_size(vec2(card_w, 96.0), Sense::hover());
            ui.painter().rect_filled(rect, CornerRadius::same(10), t.panel);
            ui.painter().rect_stroke(rect, CornerRadius::same(10), Stroke::new(1.0, t.border), StrokeKind::Inside);
            let icon_rect = Rect::from_min_size(rect.min + vec2(16.0, 18.0), vec2(22.0, 22.0));
            icons::paint_icon(ui.painter(), icon_rect, icon, t.accent, 1.4);
            ui.painter().text(
                pos2(rect.left() + 48.0, rect.top() + 30.0),
                egui::Align2::LEFT_CENTER,
                title,
                theme::semibold(12.5),
                t.text,
            );
            ui.painter().text(
                pos2(rect.left() + 48.0, rect.top() + 54.0),
                egui::Align2::LEFT_CENTER,
                desc,
                theme::body(10.5),
                t.text_dim,
            );
        }
    });
}

fn footer(ui: &mut Ui, t: &Theme) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("ChartCraft").size(10.0).color(t.text_faint).family(egui::FontFamily::Name(theme::FAMILY_SEMIBOLD.into())));
        ui.label(RichText::new("· A local-first visual workspace · .chartcraft JSON · PNG & SVG export").size(10.0).color(t.text_faint));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new("v0.1 · Offline").size(10.0).color(t.text_faint));
        });
    });
}

fn offline(t: &Theme, ui: &mut Ui) {
    egui::Frame::new()
        .fill(t.panel_alt)
        .stroke(Stroke::new(1.0, t.border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(8, 4))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(6.0, 6.0), Sense::hover());
                ui.painter().circle_filled(r.center(), 3.0, t.success);
                ui.label(RichText::new("Offline").size(10.5).color(t.text_dim));
            });
        });
}

// ---------------------------------------------------------------------------
// Template gallery
// ---------------------------------------------------------------------------

pub fn template_gallery(app: &mut ChartCraftApp, ctx: &egui::Context) {
    let t = app.theme();
    let screen = ctx.screen_rect();
    ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("gallery-dim")))
        .rect_filled(screen, CornerRadius::ZERO, Color32::from_black_alpha(if t.dark { 150 } else { 90 }));

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.template_modal = None;
        return;
    }
    let Some(modal) = &app.template_modal else { return };
    let mut category = modal.category.clone();
    let mut search = modal.search.clone();
    let mut close = false;
    let mut open: Option<String> = None;

    egui::Window::new("Templates")
        .title_bar(false)
        .resizable(false)
        .collapsible(false)
        .anchor(egui::Align2::CENTER_CENTER, vec2(0.0, 0.0))
        .fixed_size(vec2(1080.0, 700.0))
        .frame(
            egui::Frame::new()
                .fill(t.panel)
                .stroke(Stroke::new(1.0, t.border))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(egui::Margin::same(0)),
        )
        .show(ctx, |ui| {
            ui.set_width(1080.0);
            ui.set_height(700.0);
            // Header
            ui.horizontal(|ui| {
                ui.add_space(20.0);
                ui.vertical(|ui| {
                    ui.add_space(14.0);
                    ui.label(RichText::new("Templates").size(18.0).color(t.text).family(egui::FontFamily::Name(theme::FAMILY_SEMIBOLD.into())));
                    ui.label(RichText::new("Start with a populated board — every shape and template is unlocked.").size(11.0).color(t.text_dim));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_space(12.0);
                    if ui::close_button(ui, &t) {
                        close = true;
                    }
                    let mut s = search.clone();
                    let frame = egui::Frame::new()
                        .fill(t.panel_alt)
                        .stroke(Stroke::new(1.0, t.border))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(egui::Margin::symmetric(8, 3));
                    frame.show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                            icons::paint_icon(ui.painter(), r, Icon::Search, t.text_faint, 1.2);
                            if ui.add(egui::TextEdit::singleline(&mut s).hint_text("Search templates").frame(false).desired_width(170.0)).changed() {
                                search = s.clone();
                            }
                        });
                    });
                });
            });
            let line_y = ui.max_rect().top() + 62.0;
            ui.painter().line_segment([pos2(ui.max_rect().left(), line_y), pos2(ui.max_rect().right(), line_y)], Stroke::new(1.0, t.border));
            ui.add_space(10.0);
            ui.horizontal_top(|ui| {
                ui.add_space(16.0);
                // Category rail
                ui.vertical(|ui| {
                    ui.set_width(190.0);
                    ui.add_space(4.0);
                    for c in templates::template_categories() {
                        let selected = category.as_str() == c;
                        let (rect, resp) = ui.allocate_exact_size(vec2(174.0, 30.0), Sense::click());
                        if selected {
                            ui.painter().rect_filled(rect, CornerRadius::same(6), t.accent_soft);
                        } else if resp.hovered() {
                            ui.painter().rect_filled(rect, CornerRadius::same(6), t.hover);
                        }
                        let count = templates::templates_in(c).len();
                        ui.painter().text(
                            pos2(rect.left() + 10.0, rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            c,
                            theme::medium(11.5),
                            if selected { t.accent_text } else { t.text },
                        );
                        ui.painter().text(
                            pos2(rect.right() - 10.0, rect.center().y),
                            egui::Align2::RIGHT_CENTER,
                            count.to_string(),
                            theme::body(9.5),
                            t.text_faint,
                        );
                        if resp.clicked() {
                            category = c.to_string();
                        }
                    }
                    ui.add_space(16.0);
                    ui.label(RichText::new("Tip").size(10.0).color(t.text_faint).family(egui::FontFamily::Name(theme::FAMILY_SEMIBOLD.into())));
                    ui.label(RichText::new("Opening a template adds it as a new page in this board.").size(10.0).color(t.text_dim));
                });
                ui.add_space(12.0);
                // Cards
                ui.vertical(|ui| {
                    ui.set_width(850.0);
                    let q = search.trim().to_ascii_lowercase();
                    let items: Vec<&templates::TemplateDef> = templates::templates_in(&category)
                        .into_iter()
                        .filter(|d| q.is_empty() || d.name.to_ascii_lowercase().contains(&q) || d.description.to_ascii_lowercase().contains(&q))
                        .collect();
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .max_height(590.0)
                        .show(ui, |ui| {
                            let card_w = 264.0;
                            let scroll_clip = ui.clip_rect();
                            let paint = ui.painter().with_clip_rect(scroll_clip);
                            for chunk in items.chunks(3) {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
                                    for def in chunk {
                                        let (rect, resp) = ui.allocate_exact_size(vec2(card_w, 170.0), Sense::click());
                                        let hover = resp.hovered();
                                        paint.rect_filled(rect, CornerRadius::same(9), if hover { t.hover } else { t.panel_alt });
                                        paint.rect_stroke(rect, CornerRadius::same(9), Stroke::new(1.0, if hover { t.accent.gamma_multiply(0.5) } else { t.border }), StrokeKind::Inside);
                                        let preview = Rect::from_min_size(rect.min + vec2(8.0, 8.0), vec2(rect.width() - 16.0, 108.0));
                                        if let Some(doc) = app.preview_doc(def.id) {
                                            canvas::paint_doc_preview(&paint, preview, doc, &t);
                                        }
                                        paint.text(
                                            pos2(rect.left() + 12.0, rect.bottom() - 38.0),
                                            egui::Align2::LEFT_CENTER,
                                            truncate(def.name, 28),
                                            theme::semibold(11.5),
                                            t.text,
                                        );
                                        paint.text(
                                            pos2(rect.left() + 12.0, rect.bottom() - 20.0),
                                            egui::Align2::LEFT_CENTER,
                                            truncate(def.description, 40),
                                            theme::body(9.0),
                                            t.text_faint,
                                        );
                                        if resp.clicked() {
                                            open = Some(def.id.to_string());
                                        }
                                    }
                                });
                            }
                        });
                });
            });
        });

    if let Some(modal) = &mut app.template_modal {
        modal.category = category;
        modal.search = search;
    }
    if close {
        app.template_modal = None;
    }
    if let Some(id) = open {
        app.template_modal = None;
        app.open_template(&id);
    }
}

fn truncate(s: &str, n: usize) -> String {
    let mut out: String = s.chars().take(n).collect();
    if s.chars().count() > n {
        out.push('…');
    }
    out
}

use crate::icons;
