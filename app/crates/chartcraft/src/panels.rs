//! Editor shell: menus, toolbar, shape library, format/pages panel, page tabs
//! and the status bar.

use egui::{
    pos2, vec2, Align, Button, Color32, ComboBox, CornerRadius, FontId, Layout, RichText, Sense,
    Stroke, StrokeKind, TextEdit, Ui, Vec2,
};
use serde_json::json;

use chartcraft_core::model::{
    Arrow, DashStyle, Fill, NodeKind, Routing, Style, TextAlign, VAlign,

};
use chartcraft_core::templates;

use crate::app::{plural, FormatTab, ChartCraftApp, RightTab, Tool};
use crate::icons;
use crate::icons::Icon;
use crate::theme::{self, Theme};
use crate::ui;

const PAGE_LIGHT: &[&str] = &[
    "#ffffff", "#fafbfc", "#f2f3f5", "#fff9ed", "#f2f2ff", "#e5fffc", "#fff7fb", "#edffde",
];
const PAGE_DARK: &[&str] = &[
    "#20242b", "#171a1f", "#23272e", "#2b2118", "#212438", "#132a28", "#2e1a26", "#1c2b16",
];

pub fn menu_action(ui: &mut Ui, label: &str, shortcut: &str, enabled: bool) -> bool {
    let response = ui.add_enabled(
        enabled,
        Button::new(RichText::new(label).size(12.5))
            .shortcut_text(RichText::new(shortcut).size(10.5).color(Color32::from_gray(140))),
    );
    if response.clicked() {
        ui.close();
        true
    } else {
        false
    }
}

impl ChartCraftApp {
    // -----------------------------------------------------------------------
    // Top bar
    // -----------------------------------------------------------------------

    pub fn menu_bar(&mut self, ui: &mut Ui) {
        let t = self.theme();
        ui.spacing_mut().item_spacing = vec2(2.0, 0.0);
        // Keep the menu row compact so the top bar keeps a predictable height.
        ui.spacing_mut().interact_size.y = 28.0;
        ui.spacing_mut().button_padding = vec2(10.0, 2.0);
        ui.horizontal(|ui| {
            let mark = self.wordmark(ui, &t);
            if mark.clicked() {
                self.screen = crate::app::Screen::Welcome;
                self.build_welcome_previews();
            }
            ui.add_space(8.0);
            ui.spacing_mut().item_spacing = vec2(1.0, 0.0);
            self.file_menu(ui);
            self.edit_menu(ui);
            self.view_menu(ui);
            self.insert_menu(ui);
            self.arrange_menu(ui);
            self.format_menu(ui);
            self.help_menu(ui);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
                if ui::icon_text_button(ui, &t, Icon::Share, "Share", true, Some("Everything stays on this device")).clicked() {
                    self.share_open = true;
                }
                if ui::icon_text_button(ui, &t, Icon::Present, "Present", false, Some("Present (F5)")).clicked() {
                    let ctx = ui.ctx().clone();
                    self.start_presentation(&ctx);
                }
                if ui::icon_text_button(ui, &t, Icon::Play, "Facilitate", false, Some("Timer, dot voting, polls and board lock")).clicked() {
                    self.facilitation_open = !self.facilitation_open;
                }
                if ui::icon_text_button(ui, &t, Icon::Grid, "Data", false, Some("Import tables, link shapes and conditional formatting")).clicked() {
                    self.data_open = !self.data_open;
                }
                let comments = self.doc.page_or_first().comments.len();
                let label = if comments > 0 {
                    format!("Comments ({comments})")
                } else {
                    "Comments".into()
                };
                if ui::icon_button(ui, &t, Icon::Comment, &label, None, self.right_tab == RightTab::Comments && self.show_right, true).clicked() {
                    self.show_right = true;
                    self.right_tab = RightTab::Comments;
                }
                if self.doc.facilitation.timer.running {
                    let now = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_millis() as u64)
                        .unwrap_or(0);
                    let secs = self.doc.facilitation.timer_remaining(now);
                    ui.label(
                        RichText::new(format!("{:02}:{:02}", secs / 60, secs % 60))
                            .size(11.0)
                            .color(t.accent),
                    );
                }
                offline_pill(ui, &t, self.control_port);
            });
        });
    }

    pub fn wordmark(&mut self, ui: &mut Ui, t: &Theme) -> egui::Response {
        let (rect, response) = ui.allocate_exact_size(vec2(138.0, 30.0), Sense::click());
        let mark = egui::Rect::from_min_size(pos2(rect.left(), rect.center().y - 11.0), vec2(22.0, 22.0));
        ui.painter().rect_filled(mark, CornerRadius::same(6), t.accent);
        let node = |x: f32, y: f32| {
            egui::Rect::from_min_size(pos2(mark.left() + x, mark.top() + y), vec2(6.0, 5.0))
        };
        let white = Color32::from_white_alpha(240);
        ui.painter().line_segment(
            [pos2(mark.center().x, mark.top() + 8.0), pos2(mark.left() + 7.0, mark.top() + 16.0)],
            Stroke::new(1.2, white.gamma_multiply(0.6)),
        );
        ui.painter().line_segment(
            [pos2(mark.center().x, mark.top() + 8.0), pos2(mark.right() - 7.0, mark.top() + 16.0)],
            Stroke::new(1.2, white.gamma_multiply(0.6)),
        );
        for (x, y) in [(4.0, 5.0), (12.0, 5.0), (8.0, 14.0)] {
            ui.painter()
                .rect_filled(node(x, y), CornerRadius::same(1), white);
        }
        ui.painter().text(
            pos2(rect.left() + 30.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            "ChartCraft",
            theme::semibold(16.0),
            t.text,
        );
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "ChartCraft home"));
        if response.hovered() {
            response.on_hover_text("ChartCraft home")
        } else {
            response
        }
    }

    fn file_menu(&mut self, ui: &mut Ui) {
        ui.menu_button(RichText::new("File").size(12.5), |ui| {
            ui.set_min_width(230.0);
            if menu_action(ui, "New board", "Ctrl N", true) {
                self.new_blank();
            }
            if menu_action(ui, "New from template…", "", true) {
                self.open_template_modal();
            }
            if menu_action(ui, "Open…", "Ctrl O", true) {
                self.open_dialog();
            }
            let recents = self.settings.recent.clone();
            ui.menu_button("Open Recent", |ui| {
                if recents.is_empty() {
                    ui.add_enabled(false, Button::new("No recent boards"));
                }
                for recent in recents {
                    if ui.button(format!("{}  ·  {}", recent.title, short_path(&recent.path))).clicked() {
                        ui.close();
                        self.open_path(std::path::PathBuf::from(recent.path));
                    }
                }
            });
            if menu_action(ui, "Save", "Ctrl S", true) {
                self.save();
            }
            if menu_action(ui, "Save As…", "Ctrl Shift S", true) {
                self.save_as();
            }
            if menu_action(ui, "Version history…", "", true) {
                self.history_open = true;
            }
            if menu_action(ui, "Board library…", "", true) {
                self.library_open = true;
            }
            ui.separator();
            if menu_action(ui, "Export PNG…", "", true) {
                self.export_now("png");
            }
            if menu_action(ui, "Export SVG…", "", true) {
                self.export_now("svg");
            }
            if menu_action(ui, "Export…", "Ctrl Shift E", true) {
                self.open_export();
            }
            ui.separator();
            if menu_action(ui, "Present", "F5", true) {
                let ctx = ui.ctx().clone();
                self.start_presentation(&ctx);
            }
            ui.separator();
            if menu_action(ui, "Home", "", true) {
                self.screen = crate::app::Screen::Welcome;
                self.build_welcome_previews();
            }
            if menu_action(ui, "Quit", "", true) {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
    }

    fn edit_menu(&mut self, ui: &mut Ui) {
        ui.menu_button(RichText::new("Edit").size(12.5), |ui| {
            ui.set_min_width(220.0);
            if menu_action(ui, "Undo", "Ctrl Z", !self.undo_stack.is_empty()) {
                self.undo();
            }
            if menu_action(ui, "Redo", "Ctrl Shift Z", !self.redo_stack.is_empty()) {
                self.redo();
            }
            ui.separator();
            let has_sel = !self.selection.is_empty() || !self.selected_connectors.is_empty();
            if menu_action(ui, "Cut", "Ctrl X", has_sel) {
                self.cut_selection();
            }
            if menu_action(ui, "Copy", "Ctrl C", has_sel) {
                self.copy_selection();
            }
            if menu_action(ui, "Paste", "Ctrl V", !self.clipboard.is_empty()) {
                self.paste_clipboard();
            }
            if menu_action(ui, "Duplicate", "Ctrl D", has_sel) {
                self.duplicate_selection();
            }
            if menu_action(ui, "Delete", "Del", has_sel) {
                self.delete_selection();
            }
            ui.separator();
            if menu_action(ui, "Select all", "Ctrl A", true) {
                self.select_all();
            }
        });
    }

    fn view_menu(&mut self, ui: &mut Ui) {
        ui.menu_button(RichText::new("View").size(12.5), |ui| {
            ui.set_min_width(230.0);
            if menu_action(ui, "Zoom in", "Ctrl +", true) {
                self.view_zoom = (self.view_zoom * 1.15).min(8.0);
            }
            if menu_action(ui, "Zoom out", "Ctrl -", true) {
                self.view_zoom = (self.view_zoom / 1.15).max(0.05);
            }
            if menu_action(ui, "Actual size", "Ctrl 0", true) {
                self.view_zoom = 1.0;
            }
            if menu_action(ui, "Fit to screen", "Shift 1", true) {
                self.needs_fit = true;
            }
            ui.separator();
            ui.checkbox(&mut self.show_grid, "Show grid");
            ui.checkbox(&mut self.show_rulers, "Show rulers");
            ui.checkbox(&mut self.snap, "Snap to grid & guides");
            ui.separator();
            ui.menu_button("Panels", |ui| {
                let mut left = self.show_left;
                let mut right = self.show_right;
                if ui.checkbox(&mut left, "Shape library").changed() {
                    self.show_left = left;
                }
                if ui.checkbox(&mut right, "Format panel").changed() {
                    self.show_right = right;
                }
                if ui.button("Pages & layers").clicked() {
                    ui.close();
                    self.show_right = true;
                    self.right_tab = RightTab::Pages;
                }
                if ui.button("Comments").clicked() {
                    ui.close();
                    self.show_right = true;
                    self.right_tab = RightTab::Comments;
                }
                if ui.button("Data tables…").clicked() {
                    ui.close();
                    self.data_open = true;
                }
            });
            ui.separator();
            ui.menu_button("Theme", |ui| {
                if ui.radio(self.theme_mode == crate::theme::ThemeMode::Light, "Light").clicked() {
                    self.set_theme_mode(crate::theme::ThemeMode::Light);
                    ui.close();
                }
                if ui.radio(self.theme_mode == crate::theme::ThemeMode::Dark, "Dark").clicked() {
                    self.set_theme_mode(crate::theme::ThemeMode::Dark);
                    ui.close();
                }
            });
        });
    }

    fn insert_menu(&mut self, ui: &mut Ui) {
        ui.menu_button(RichText::new("Insert").size(12.5), |ui| {
            ui.set_min_width(230.0);
            if menu_action(ui, "Shape", "R", true) {
                self.set_tool(Tool::Shape("rectangle".into()));
            }
            if menu_action(ui, "Connector", "L", true) {
                self.set_tool(Tool::Connector);
            }
            if menu_action(ui, "Text", "T", true) {
                self.set_tool(Tool::Text);
            }
            if menu_action(ui, "Sticky note", "S", true) {
                self.set_tool(Tool::Sticky);
            }
            if menu_action(ui, "Frame", "F", true) {
                self.set_tool(Tool::Frame);
            }
            if menu_action(ui, "Freehand", "P", true) {
                self.set_tool(Tool::Pen);
            }
            if menu_action(ui, "Image…", "", true) {
                self.import_image();
            }
            ui.separator();
            if menu_action(ui, "Page", "", true) {
                self.run("page.add", json!({}));
            }
            if menu_action(ui, "Layer", "", true) {
                self.run("layer.add", json!({}));
                self.right_tab = RightTab::Pages;
                self.show_right = true;
            }
            ui.separator();
            if menu_action(ui, "Template…", "", true) {
                self.open_template_modal();
            }
        });
    }

    fn arrange_menu(&mut self, ui: &mut Ui) {
        ui.menu_button(RichText::new("Arrange").size(12.5), |ui| {
            ui.set_min_width(240.0);
            let has_sel = !self.selection.is_empty();
            let ids = self.selection.clone();
            ui.menu_button("Order", |ui| {
                if menu_action(ui, "Bring to front", "]", has_sel) {
                    self.run("shape.order", json!({"ids": ids, "mode": "front"}));
                }
                if menu_action(ui, "Bring forward", "", has_sel) {
                    self.run("shape.order", json!({"ids": ids, "mode": "forward"}));
                }
                if menu_action(ui, "Send backward", "", has_sel) {
                    self.run("shape.order", json!({"ids": ids, "mode": "backward"}));
                }
                if menu_action(ui, "Send to back", "[", has_sel) {
                    self.run("shape.order", json!({"ids": ids, "mode": "back"}));
                }
            });
            ui.menu_button("Align", |ui| {
                for (label, mode) in [
                    ("Align left", "left"),
                    ("Align center", "hcenter"),
                    ("Align right", "right"),
                    ("Align top", "top"),
                    ("Align middle", "vcenter"),
                    ("Align bottom", "bottom"),
                ] {
                    if menu_action(ui, label, "", has_sel) {
                        self.run("shape.align", json!({"ids": self.selection, "mode": mode}));
                    }
                }
            });
            ui.menu_button("Distribute", |ui| {
                if menu_action(ui, "Horizontally", "", ids.len() > 2) {
                    self.run("shape.distribute", json!({"ids": ids, "axis": "horizontal"}));
                }
                if menu_action(ui, "Vertically", "", ids.len() > 2) {
                    self.run("shape.distribute", json!({"ids": ids, "axis": "vertical"}));
                }
            });
            ui.separator();
            if menu_action(ui, "Group", "Ctrl G", ids.len() > 1) {
                self.group_selection();
            }
            if menu_action(ui, "Ungroup", "Ctrl Shift G", has_sel) {
                self.ungroup_selection();
            }
            ui.separator();
            if menu_action(ui, "Lock / unlock", "", has_sel) {
                self.toggle_lock();
            }
            if menu_action(ui, "Hide", "", has_sel) {
                self.toggle_hide();
            }
        });
    }

    fn format_menu(&mut self, ui: &mut Ui) {
        ui.menu_button(RichText::new("Format").size(12.5), |ui| {
            ui.set_min_width(200.0);
            for (label, tab) in [
                ("Fill", FormatTab::Fill),
                ("Line", FormatTab::Line),
                ("Text", FormatTab::Text),
                ("Arrange", FormatTab::Arrange),
            ] {
                if menu_action(ui, label, "", true) {
                    self.show_right = true;
                    self.right_tab = RightTab::Format;
                    self.format_tab = tab;
                }
            }
        });
    }

    fn help_menu(&mut self, ui: &mut Ui) {
        ui.menu_button(RichText::new("Help").size(12.5), |ui| {
            ui.set_min_width(220.0);
            if menu_action(ui, "Keyboard shortcuts", "?", true) {
                self.shortcuts_open = true;
            }
            if menu_action(ui, "About ChartCraft", "", true) {
                self.about_open = true;
            }
            if menu_action(ui, "Documentation", "", true) {
                self.about_open = true;
            }
        });
    }

    // -----------------------------------------------------------------------
    // Toolbar
    // -----------------------------------------------------------------------

    pub fn toolbar(&mut self, ui: &mut Ui) {
        let t = self.theme();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(2.0, 0.0);
            if ui::icon_button(ui, &t, Icon::Undo, "Undo", Some("Ctrl Z"), false, !self.undo_stack.is_empty()).clicked() {
                self.undo();
            }
            if ui::icon_button(ui, &t, Icon::Redo, "Redo", Some("Ctrl Shift Z"), false, !self.redo_stack.is_empty()).clicked() {
                self.redo();
            }
            ui::divider(ui, &t);
            if ui::icon_button(ui, &t, Icon::Select, "Select", Some("V"), self.tool == Tool::Select, true).clicked() {
                self.set_tool(Tool::Select);
            }
            if ui::icon_button(ui, &t, Icon::Hand, "Pan", Some("H"), self.tool == Tool::Pan, true).clicked() {
                self.set_tool(Tool::Pan);
            }
            ui::divider(ui, &t);
            let shape_selected = matches!(self.tool, Tool::Shape(_));
            if ui::icon_button(ui, &t, Icon::Shape, "Shape", Some("R"), shape_selected, true).clicked() {
                let kind = match &self.tool {
                    Tool::Shape(kind) => kind.clone(),
                    _ => "rectangle".into(),
                };
                self.set_tool(Tool::Shape(kind));
            }
            if ui::icon_button(ui, &t, Icon::Connector, "Connector", Some("L"), self.tool == Tool::Connector, true).clicked() {
                self.set_tool(Tool::Connector);
            }
            if ui::icon_button(ui, &t, Icon::Text, "Text", Some("T"), self.tool == Tool::Text, true).clicked() {
                self.set_tool(Tool::Text);
            }
            if ui::icon_button(ui, &t, Icon::Sticky, "Sticky note", Some("S"), self.tool == Tool::Sticky, true).clicked() {
                self.set_tool(Tool::Sticky);
            }
            if ui::icon_button(ui, &t, Icon::Frame, "Frame", Some("F"), self.tool == Tool::Frame, true).clicked() {
                self.set_tool(Tool::Frame);
            }
            if ui::icon_button(ui, &t, Icon::Pen, "Freehand", Some("P"), self.tool == Tool::Pen, true).clicked() {
                self.set_tool(Tool::Pen);
            }
            if ui::icon_button(ui, &t, Icon::Image, "Image", None, false, true).clicked() {
                self.import_image();
            }
            ui::divider(ui, &t);
            if color_tool(ui, &t, Icon::Fill, &self.current_fill_color(), "Fill", Some("Fill and background")).clicked() {
                self.show_right = true;
                self.right_tab = RightTab::Format;
                self.format_tab = FormatTab::Fill;
            }
            if color_tool(ui, &t, Icon::Line, &self.current_stroke_color(), "Line", Some("Line colour and width")).clicked() {
                self.show_right = true;
                self.right_tab = RightTab::Format;
                self.format_tab = FormatTab::Line;
            }
            ui::divider(ui, &t);
            if ui::icon_button(ui, &t, Icon::ZoomOut, "Zoom out", Some("Ctrl −"), false, true).clicked() {
                self.view_zoom = (self.view_zoom / 1.15).max(0.05);
            }
            let zoom_label = format!("{:.0}%", self.view_zoom * 100.0);
            let zoom_resp = ui.add(
                Button::new(RichText::new(zoom_label).size(11.0).color(t.text_dim))
                    .frame(false)
                    .min_size(vec2(42.0, 30.0)),
            );
            if zoom_resp.clicked() {
                self.view_zoom = 1.0;
            }
            if ui::icon_button(ui, &t, Icon::ZoomIn, "Zoom in", Some("Ctrl +"), false, true).clicked() {
                self.view_zoom = (self.view_zoom * 1.15).min(8.0);
            }
            if ui::icon_button(ui, &t, Icon::Fit, "Zoom to fit", Some("Shift 1"), false, true).clicked() {
                self.needs_fit = true;
            }
            if ui::icon_button(ui, &t, Icon::Grid, "Grid", None, self.show_grid, true).clicked() {
                self.show_grid = !self.show_grid;
            }
            if ui::icon_button(ui, &t, Icon::Rulers, "Rulers", None, self.show_rulers, true).clicked() {
                self.show_rulers = !self.show_rulers;
            }
            let theme_icon = if self.theme_mode == crate::theme::ThemeMode::Dark {
                Icon::Sun
            } else {
                Icon::Moon
            };
            if ui::icon_button(ui, &t, theme_icon, "Toggle theme", None, false, true).clicked() {
                self.toggle_theme();
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing = vec2(2.0, 0.0);
                if ui::icon_button(ui, &t, Icon::Export, "Export", Some("Ctrl Shift E"), false, true).clicked() {
                    self.open_export();
                }
                if ui::icon_button(ui, &t, Icon::Present, "Present", Some("F5"), false, true).clicked() {
                    let ctx = ui.ctx().clone();
                    self.start_presentation(&ctx);
                }
                if ui::icon_button(ui, &t, Icon::Comment, "Comments", None, false, true).clicked() {
                    self.show_right = true;
                    self.right_tab = RightTab::Comments;
                }
            });
        });
    }

    fn current_fill_color(&self) -> String {
        self.primary_selected_node()
            .map(|n| n.style.fill.primary())
            .unwrap_or_else(|| "#ffffff".into())
    }

    fn current_stroke_color(&self) -> String {
        self.primary_selected_node()
            .map(|n| n.style.stroke.clone())
            .unwrap_or_else(|| "#3a414a".into())
    }

    // -----------------------------------------------------------------------
    // Shape library
    // -----------------------------------------------------------------------

    pub fn left_panel(&mut self, ui: &mut Ui) {
        let t = self.theme();
        ui.horizontal(|ui| {
            ui.label(RichText::new("Shapes").size(14.0).color(t.text).family(egui::FontFamily::Name(theme::FAMILY_SEMIBOLD.into())));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui::icon_button_sized(ui, &t, Icon::PanelLeft, "Hide shape library", None, false, true, 24.0, 1.3).clicked() {
                    self.show_left = false;
                }
                ui::small_pill(ui, &t, "UNLOCKED", t.success);
            });
        });
        ui.add_space(8.0);
        // Search
        let frame = egui::Frame::new()
            .fill(t.panel_alt)
            .stroke(Stroke::new(1.0, t.border))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(egui::Margin::symmetric(8, 4));
        frame.show(ui, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                icons::paint_icon(ui.painter(), rect, Icon::Search, t.text_faint, 1.3);
                ui.add(
                    TextEdit::singleline(&mut self.shape_search)
                        .hint_text(RichText::new("Search shapes").size(12.0).color(t.text_faint))
                        .frame(false)
                        .desired_width(f32::INFINITY),
                );
            });
        });
        ui.add_space(8.0);

        let footer_height = 132.0;
        let scroll_height = (ui.available_height() - footer_height).max(120.0);
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .max_height(scroll_height)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(4.0, 3.0);
                let query = self.shape_search.trim().to_ascii_lowercase();
                if !query.is_empty() {
                    let matches: Vec<_> = chartcraft_core::shapes_extra::all_shapes()
                        .into_iter()
                        .filter(|s| {
                            s.label.to_ascii_lowercase().contains(&query)
                                || s.kind.to_ascii_lowercase().contains(&query)
                                || s.category.to_ascii_lowercase().contains(&query)
                        })
                        .collect();
                    if matches.is_empty() {
                        ui.label(RichText::new("No shapes match that search.").size(12.0).color(t.text_faint));
                    } else {
                        shape_grid(ui, &t, &matches, self, None);
                    }
                } else {
                    for (key, label) in chartcraft_core::shapes_extra::all_shape_categories() {
                        let open = self.open_categories.get(key).copied().unwrap_or(true);
                        if category_header(ui, &t, label, chartcraft_core::shapes_extra::shapes_in_including_extra(key).len(), open).clicked() {
                            self.open_categories.insert(key.to_string(), !open);
                        }
                        if open {
                            let list = chartcraft_core::shapes_extra::shapes_in_including_extra(key);
                            shape_grid(ui, &t, &list, self, Some(ui.available_width()));
                            ui.add_space(4.0);
                        }
                    }
                }
            });

        ui.add_space(6.0);
        let frame = egui::Frame::new()
            .fill(if t.dark { t.panel_alt } else { theme::color("#f7fbff") })
            .stroke(Stroke::new(1.0, t.border))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(10, 8));
        frame.show(ui, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                icons::paint_icon(ui.painter(), rect, Icon::Check, t.success, 1.6);
                ui.vertical(|ui| {
                    ui.label(RichText::new("All shapes unlocked").size(11.0).color(t.text).family(egui::FontFamily::Name(theme::FAMILY_SEMIBOLD.into())));
                    ui.label(RichText::new("Every library and template is available offline.").size(10.0).color(t.text_dim));
                });
            });
        });
        ui.add_space(4.0);
        if ui::secondary_button(ui, &t, "Browse templates").clicked() {
            self.open_template_modal();
        }
    }

    // -----------------------------------------------------------------------
    // Right panel
    // -----------------------------------------------------------------------

    pub fn right_panel(&mut self, ui: &mut Ui) {
        let t = self.theme();
        ui.horizontal(|ui| {
            let title = match self.right_tab {
                RightTab::Format => "Format",
                RightTab::Pages => "Pages & layers",
                RightTab::Comments => "Comments",
            };
            ui.label(RichText::new(title).size(14.0).color(t.text).family(egui::FontFamily::Name(theme::FAMILY_SEMIBOLD.into())));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui::close_button(ui, &t) {
                    self.show_right = false;
                }
            });
        });
        ui.add_space(8.0);
        let tab = ui::segmented(ui, &t, ["Format", "Pages", "Comments"], self.right_tab as usize);
        self.right_tab = match tab {
            1 => RightTab::Pages,
            2 => RightTab::Comments,
            _ => RightTab::Format,
        };
        ui.add_space(8.0);
        match self.right_tab {
            RightTab::Format => self.format_panel(ui),
            RightTab::Pages => self.pages_panel(ui),
            RightTab::Comments => self.comments_panel(ui),
        }
    }

    fn format_panel(&mut self, ui: &mut Ui) {
        let t = self.theme();
        let tab = ui::segmented(
            ui,
            &t,
            ["Fill", "Line", "Text", "Arrange"],
            self.format_tab as usize,
        );
        self.format_tab = match tab {
            1 => FormatTab::Line,
            2 => FormatTab::Text,
            3 => FormatTab::Arrange,
            _ => FormatTab::Fill,
        };
        ui.add_space(8.0);
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if self.selection.is_empty() && self.selected_connectors.is_empty() {
                    self.page_settings(ui);
                    return;
                }
                match self.format_tab {
                    FormatTab::Fill => self.fill_tab(ui),
                    FormatTab::Line => self.line_tab(ui),
                    FormatTab::Text => self.text_tab(ui),
                    FormatTab::Arrange => self.arrange_tab(ui),
                }
            });
    }

    fn selection_label(&self) -> String {
        let n = self.selection.len();
        let c = self.selected_connectors.len();
        match (n, c) {
            (1, 0) => self
                .primary_selected_node()
                .map(|node| format!("{} selected", title_case(node.kind_name())))
                .unwrap_or_else(|| "1 selected".into()),
            (0, 1) => "Connector selected".into(),
            (0, _) if c > 1 => format!("{c} connectors selected"),
            (_, 0) => format!("{n} objects selected"),
            _ => format!("{n} objects · {c} connectors"),
        }
    }

    fn page_settings(&mut self, ui: &mut Ui) {
        let t = self.theme();
        section_title(ui, &t, "PAGE");
        let page_idx = self.doc.active_page;
        let page = self.doc.page_or_first();
        let mut name = page.name.clone();
        let name_resp = ui.add(
            TextEdit::singleline(&mut name)
                .frame(false)
                .desired_width(f32::INFINITY)
                .font(theme::semibold(14.0))
                .text_color(t.text),
        );
        if name_resp.changed() {
            self.execute_no_undo("page.rename", json!({"page": page_idx, "name": name}));
        }
        ui.add_space(10.0);
        section_title(ui, &t, "BACKGROUND");
        let current = t.effective_page_bg_hex(&self.doc.page_or_first().background);
        let colors = if t.dark { PAGE_DARK } else { PAGE_LIGHT };
        if let Some(color) = ui::color_row(ui, &t, colors, &current, 22.0) {
            self.run("page.update", json!({"page": page_idx, "background": color}));
        }
        ui.add_space(10.0);
        section_title(ui, &t, "CANVAS");
        let mut grid = self.doc.page_or_first().grid;
        if ui.checkbox(&mut grid, "Show dot grid").changed() {
            self.run("page.update", json!({"page": page_idx, "grid": grid}));
        }
        let mut spacing = self.doc.page_or_first().grid_size as f32;
        ui.horizontal(|ui| {
            ui.label(RichText::new("Grid size").size(11.0).color(t.text_dim));
            let resp = ui.add(egui::DragValue::new(&mut spacing).range(4.0..=200.0).speed(1.0).suffix(" px"));
            if resp.changed() {
                self.run("page.update", json!({"page": page_idx, "grid_size": spacing}));
            }
        });
        ui.add_space(16.0);
        let frame = egui::Frame::new()
            .fill(t.panel_alt)
            .stroke(Stroke::new(1.0, t.border))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(12, 10));
        frame.show(ui, |ui| {
            ui.label(RichText::new("Select an object to format it").size(12.0).color(t.text).family(egui::FontFamily::Name(theme::FAMILY_SEMIBOLD.into())));
            ui.label(RichText::new("Or pick a shape from the library and click the canvas to place it.").size(11.0).color(t.text_dim));
        });
        ui.add_space(12.0);
        if ui::secondary_button(ui, &t, "Open template gallery").clicked() {
            self.open_template_modal();
        }
    }

    fn fill_tab(&mut self, ui: &mut Ui) {
        let t = self.theme();
        let Some(node) = self.primary_selected_node().cloned() else {
            if !self.selected_connectors.is_empty() {
                ui.label(RichText::new("Connectors use the Line tab.").size(12.0).color(t.text_dim));
                if ui::secondary_button(ui, &t, "Edit line").clicked() {
                    self.format_tab = FormatTab::Line;
                }
            }
            return;
        };
        let multi = self.selection.len() > 1;
        ui.horizontal(|ui| {
            ui.label(RichText::new(self.selection_label()).size(11.0).color(t.text_dim));
            if multi {
                ui::small_pill(ui, &t, "MULTI", t.accent);
            }
        });
        ui.add_space(8.0);
        section_title(ui, &t, "FILL");
        let fill_index = match node.style.fill {
            Fill::None => 0,
            Fill::Solid { .. } => 1,
            Fill::Gradient { .. } => 2,
        };
        let chosen = ui::segmented(ui, &t, ["None", "Solid", "Gradient"], fill_index);
        if chosen != fill_index {
            let fill = match chosen {
                0 => Fill::None,
                1 => Fill::solid(node.style.fill.primary()),
                _ => Fill::Gradient {
                    from: node.style.fill.primary(),
                    to: "#dedeff".into(),
                    angle: 45.0,
                },
            };
            self.run("shape.update", json!({"ids": self.selection, "fill": fill_json(&fill)}));
        }
        ui.add_space(8.0);
        match &node.style.fill {
            Fill::None => {
                ui.label(RichText::new("No fill").size(11.0).color(t.text_faint));
            }
            Fill::Solid { color } => {
                if let Some(hex) = ui::color_row(ui, &t, chartcraft_core::color::PALETTE, color, 18.0) {
                    self.run("shape.update", json!({"ids": self.selection, "fill": hex}));
                }
                color_field(ui, &t, self, "fill", color);
            }
            Fill::Gradient { from, to, angle } => {
                ui.label(RichText::new("From").size(11.0).color(t.text_dim));
                if let Some(hex) = ui::color_row(ui, &t, chartcraft_core::color::PALETTE, from, 18.0) {
                    self.run("shape.update", json!({
                        "ids": self.selection,
                        "gradient_from": hex,
                        "gradient_to": to,
                        "gradient_angle": angle
                    }));
                }
                ui.label(RichText::new("To").size(11.0).color(t.text_dim));
                if let Some(hex) = ui::color_row(ui, &t, chartcraft_core::color::PALETTE, to, 18.0) {
                    self.run("shape.update", json!({
                        "ids": self.selection,
                        "gradient_from": from,
                        "gradient_to": hex,
                        "gradient_angle": angle
                    }));
                }
                let mut angle = *angle as f32;
                if ui.add(egui::Slider::new(&mut angle, 0.0..=360.0).text("Angle")).changed() {
                    self.run("shape.update", json!({
                        "ids": self.selection,
                        "gradient_from": from,
                        "gradient_to": to,
                        "gradient_angle": angle
                    }));
                }
            }
        }
        ui.add_space(10.0);
        section_title(ui, &t, "OPACITY");
        let mut opacity = node.style.opacity as f32;
        style_slider(ui, &t);
        if ui.add(egui::Slider::new(&mut opacity, 0.0..=1.0).show_value(false)).changed() {
            self.run("shape.update", json!({"ids": self.selection, "opacity": opacity}));
        }
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("{}%", (opacity * 100.0).round())).size(11.0).color(t.text_dim));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let mut shadow = node.style.shadow;
                if ui.checkbox(&mut shadow, "Shadow").changed() {
                    self.run("shape.update", json!({"ids": self.selection, "shadow": shadow}));
                }
            });
        });
        ui.add_space(10.0);
        section_title(ui, &t, "CORNERS");
        let mut radius = node.style.radius as f32;
        ui.horizontal(|ui| {
            ui.label(RichText::new("Radius").size(11.0).color(t.text_dim));
            ui.push_id("shape-corner-radius", |ui| {
                if ui.add(egui::DragValue::new(&mut radius).range(0.0..=200.0).speed(1.0).suffix(" px")).changed() {
                    self.run("shape.update", json!({"ids": self.selection, "radius": radius}));
                }
            });
        });
    }

    fn line_tab(&mut self, ui: &mut Ui) {
        let t = self.theme();
        let node = self.primary_selected_node().cloned();
        let conn = self.selected_connectors().first().cloned().cloned();
        if node.is_none() && conn.is_none() {
            return;
        }
        ui.label(RichText::new(self.selection_label()).size(11.0).color(t.text_dim));
        ui.add_space(8.0);
        if let Some(node) = &node {
            section_title(ui, &t, "LINE");
            let stroke = node.style.stroke.clone();
            if let Some(hex) = ui::color_row(ui, &t, chartcraft_core::color::PALETTE, &stroke, 18.0) {
                self.run("shape.update", json!({"ids": self.selection, "stroke": hex}));
            }
            color_field(ui, &t, self, "stroke", &stroke);
            let mut width = node.style.stroke_width as f32;
            ui.horizontal(|ui| {
                ui.label(RichText::new("Weight").size(11.0).color(t.text_dim));
                ui.push_id("shape-line-weight", |ui| {
                    if ui.add(egui::DragValue::new(&mut width).range(0.0..=10.0).speed(0.1).suffix(" px")).changed() {
                        self.run("shape.update", json!({"ids": self.selection, "stroke_width": width}));
                    }
                });
            });
            ui.add_space(6.0);
            ui.label(RichText::new("Style").size(11.0).color(t.text_dim));
            let dash = dash_index(node.style.stroke_dash);
            let chosen = ui::segmented(ui, &t, ["Solid", "Dashed", "Dotted"], dash);
            if chosen != dash {
                self.run("shape.update", json!({"ids": self.selection, "stroke_dash": dash_name(chosen)}));
            }
        }
        if let Some(conn) = &conn {
            if node.is_some() {
                ui.add_space(12.0);
            }
            section_title(ui, &t, "CONNECTOR");
            let routing = match conn.routing {
                Routing::Straight => 0,
                Routing::Elbow => 1,
                Routing::Curved => 2,
            };
            let chosen = ui::segmented(ui, &t, ["Straight", "Elbow", "Curved"], routing);
            if chosen != routing {
                let name = ["straight", "elbow", "curved"][chosen];
                self.run("connector.update", json!({"id": conn.id, "routing": name}));
            }
            ui.add_space(6.0);
            let mut color = conn.stroke.clone();
            if let Some(hex) = ui::color_row(ui, &t, chartcraft_core::color::PALETTE, &color, 18.0) {
                color = hex.clone();
                self.run("connector.update", json!({"id": conn.id, "stroke": hex}));
            }
            ui.horizontal(|ui| {
                ui.label(RichText::new("Width").size(11.0).color(t.text_dim));
                let mut width = conn.stroke_width as f32;
                if ui.add(egui::DragValue::new(&mut width).range(0.2..=20.0).speed(0.1).suffix(" px")).changed() {
                    self.run("connector.update", json!({"id": conn.id, "width": width}));
                }
            });
            let dash = dash_index(conn.dash);
            let chosen = ui::segmented(ui, &t, ["Solid", "Dashed", "Dotted"], dash);
            if chosen != dash {
                self.run("connector.update", json!({"id": conn.id, "dash": dash_name(chosen)}));
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Start").size(11.0).color(t.text_dim));
                ComboBox::from_id_salt("start_arrow")
                    .selected_text(conn.start_arrow.label())
                    .width(90.0)
                    .show_ui(ui, |ui| {
                        for arrow in [Arrow::None, Arrow::Triangle, Arrow::Open, Arrow::Diamond, Arrow::Circle] {
                            if ui.selectable_label(conn.start_arrow == arrow, arrow.label()).clicked() {
                                self.run("connector.update", json!({"id": conn.id, "start_arrow": arrow_name(arrow)}));
                            }
                        }
                    });
                ui.label(RichText::new("End").size(11.0).color(t.text_dim));
                ComboBox::from_id_salt("end_arrow")
                    .selected_text(conn.end_arrow.label())
                    .width(90.0)
                    .show_ui(ui, |ui| {
                        for arrow in [Arrow::None, Arrow::Triangle, Arrow::Open, Arrow::Diamond, Arrow::Circle] {
                            if ui.selectable_label(conn.end_arrow == arrow, arrow.label()).clicked() {
                                self.run("connector.update", json!({"id": conn.id, "end_arrow": arrow_name(arrow)}));
                            }
                        }
                    });
            });
            ui.add_space(6.0);
            ui.label(RichText::new("Label").size(11.0).color(t.text_dim));
            let mut label = conn.label.clone();
            if ui.add(TextEdit::singleline(&mut label).hint_text("Optional label").desired_width(f32::INFINITY)).changed() {
                self.run("connector.update", json!({"id": conn.id, "label": label}));
            }
        }
    }

    fn text_tab(&mut self, ui: &mut Ui) {
        let t = self.theme();
        let node = self.primary_selected_node().cloned();
        let conn = self.selected_connectors().first().cloned().cloned();
        if node.is_none() && conn.is_none() {
            return;
        }
        if let Some(node) = &node {
            section_title(ui, &t, "TEXT");
            ui.horizontal(|ui| {
                let mut family = node.style.font_family.clone();
                ComboBox::from_id_salt("font_family")
                    .selected_text(RichText::new(&family).size(11.5))
                    .width(150.0)
                    .show_ui(ui, |ui| {
                        for font in ["Noto Sans", "Monospace"] {
                            if ui.selectable_label(family == font, font).clicked() {
                                family = font.to_string();
                            }
                        }
                    });
                if family != node.style.font_family {
                    self.run("shape.update", json!({"ids": self.selection, "font_family": family}));
                }
            });
            ui.horizontal(|ui| {
                let mut size = node.style.font_size as f32;
                if ui.add(egui::DragValue::new(&mut size).range(4.0..=200.0).speed(0.5).suffix(" px")).changed() {
                    self.run("shape.update", json!({"ids": self.selection, "font_size": size}));
                }
                let mut bold = node.style.bold;
                if ui::icon_button_sized(ui, &t, Icon::Bold, "Bold", None, bold, true, 28.0, 1.5).clicked() {
                    bold = !bold;
                    self.run("shape.update", json!({"ids": self.selection, "bold": bold}));
                }
                let mut italic = node.style.italic;
                if ui::icon_button_sized(ui, &t, Icon::Italic, "Italic", None, italic, true, 28.0, 1.5).clicked() {
                    italic = !italic;
                    self.run("shape.update", json!({"ids": self.selection, "italic": italic}));
                }
                let mut underline = node.style.underline;
                if ui::icon_button_sized(ui, &t, Icon::Underline, "Underline", None, underline, true, 28.0, 1.5).clicked() {
                    underline = !underline;
                    self.run("shape.update", json!({"ids": self.selection, "underline": underline}));
                }
            });
            ui.add_space(6.0);
            let align = match node.style.align {
                TextAlign::Left => 0,
                TextAlign::Center => 1,
                TextAlign::Right => 2,
            };
            let chosen = ui::segmented(ui, &t, ["Left", "Center", "Right"], align);
            if chosen != align {
                let value = ["left", "center", "right"][chosen];
                self.run("shape.update", json!({"ids": self.selection, "align": value}));
            }
            let valign = match node.style.valign {
                VAlign::Top => 0,
                VAlign::Middle => 1,
                VAlign::Bottom => 2,
            };
            let chosen = ui::segmented(ui, &t, ["Top", "Middle", "Bottom"], valign);
            if chosen != valign {
                let value = ["top", "middle", "bottom"][chosen];
                self.run("shape.update", json!({"ids": self.selection, "valign": value}));
            }
            ui.add_space(8.0);
            section_title(ui, &t, "TEXT COLOUR");
            if let Some(hex) = ui::color_row(ui, &t, chartcraft_core::color::PALETTE, &node.style.text_color, 18.0) {
                self.run("shape.update", json!({"ids": self.selection, "text_color": hex}));
            }
            ui.add_space(8.0);
            section_title(ui, &t, "CONTENT");
            let mut text = node.text.clone();
            if ui.add(TextEdit::multiline(&mut text).desired_rows(3).desired_width(f32::INFINITY)).changed() {
                self.run("shape.update", json!({"ids": self.selection, "text": text}));
            }
        }
        if let Some(conn) = &conn {
            if node.is_some() {
                ui.add_space(12.0);
            }
            section_title(ui, &t, "CONNECTOR LABEL");
            let mut label = conn.label.clone();
            if ui.add(TextEdit::multiline(&mut label).desired_rows(2).desired_width(f32::INFINITY)).changed() {
                self.run("connector.update", json!({"id": conn.id, "label": label}));
            }
        }
    }

    fn arrange_tab(&mut self, ui: &mut Ui) {
        let t = self.theme();
        let node = self.primary_selected_node().cloned();
        let Some(node) = node else {
            if !self.selected_connectors.is_empty() {
                ui.label(RichText::new("Connectors follow the page's object order.").size(11.0).color(t.text_dim));
            }
            return;
        };
        ui.label(RichText::new(self.selection_label()).size(11.0).color(t.text_dim));
        ui.add_space(8.0);
        section_title(ui, &t, "POSITION & SIZE");
        ui.horizontal(|ui| {
            ui.label(RichText::new("X").size(11.0).color(t.text_faint));
            let mut x = node.x as f32;
            if ui.add(egui::DragValue::new(&mut x).speed(1.0)).changed() {
                self.run("shape.update", json!({"ids": self.selection, "x": x}));
            }
            ui.label(RichText::new("Y").size(11.0).color(t.text_faint));
            let mut y = node.y as f32;
            if ui.add(egui::DragValue::new(&mut y).speed(1.0)).changed() {
                self.run("shape.update", json!({"ids": self.selection, "y": y}));
            }
        });
        ui.horizontal(|ui| {
            ui.label(RichText::new("W").size(11.0).color(t.text_faint));
            let mut w = node.w as f32;
            if ui.add(egui::DragValue::new(&mut w).range(2.0..=10000.0).speed(1.0)).changed() {
                self.run("shape.update", json!({"ids": self.selection, "w": w}));
            }
            ui.label(RichText::new("H").size(11.0).color(t.text_faint));
            let mut h = node.h as f32;
            if ui.add(egui::DragValue::new(&mut h).range(2.0..=10000.0).speed(1.0)).changed() {
                self.run("shape.update", json!({"ids": self.selection, "h": h}));
            }
        });
        ui.horizontal(|ui| {
            ui.label(RichText::new("Rotation").size(11.0).color(t.text_dim));
            let mut rotation = node.rotation as f32;
            if ui.add(egui::DragValue::new(&mut rotation).speed(1.0).suffix("°")).changed() {
                self.run("shape.update", json!({"ids": self.selection, "rotation": rotation}));
            }
        });
        ui.add_space(10.0);
        section_title(ui, &t, "ALIGN");
        let has = !self.selection.is_empty();
        ui.horizontal(|ui| {
            for (icon, mode, label) in [
                (Icon::AlignLeft, "left", "Align left"),
                (Icon::AlignCenterH, "hcenter", "Align center"),
                (Icon::AlignRight, "right", "Align right"),
                (Icon::AlignTop, "top", "Align top"),
                (Icon::AlignCenterV, "vcenter", "Align middle"),
                (Icon::AlignBottom, "bottom", "Align bottom"),
            ] {
                if ui::icon_button_sized(ui, &t, icon, label, None, false, has, 26.0, 1.4).clicked() {
                    self.run("shape.align", json!({"ids": self.selection, "mode": mode}));
                }
            }
        });
        ui.horizontal(|ui| {
            if ui::icon_button_sized(ui, &t, Icon::DistributeH, "Distribute horizontally", None, false, self.selection.len() > 2, 26.0, 1.4).clicked() {
                self.run("shape.distribute", json!({"ids": self.selection, "axis": "horizontal"}));
            }
            if ui::icon_button_sized(ui, &t, Icon::DistributeV, "Distribute vertically", None, false, self.selection.len() > 2, 26.0, 1.4).clicked() {
                self.run("shape.distribute", json!({"ids": self.selection, "axis": "vertical"}));
            }
        });
        ui.add_space(10.0);
        section_title(ui, &t, "ORDER");
        ui.horizontal(|ui| {
            for (icon, mode, label) in [
                (Icon::BringFront, "front", "Bring to front"),
                (Icon::ArrowUp, "forward", "Bring forward"),
                (Icon::ArrowDown, "backward", "Send backward"),
                (Icon::SendBack, "back", "Send to back"),
            ] {
                if ui::icon_button_sized(ui, &t, icon, label, None, false, has, 26.0, 1.4).clicked() {
                    self.run("shape.order", json!({"ids": self.selection, "mode": mode}));
                }
            }
        });
        ui.add_space(10.0);
        section_title(ui, &t, "GROUP & PROTECT");
        ui.horizontal(|ui| {
            if ui::icon_button_sized(ui, &t, Icon::Group, "Group", Some("Ctrl G"), false, self.selection.len() > 1, 26.0, 1.4).clicked() {
                self.group_selection();
            }
            if ui::icon_button_sized(ui, &t, Icon::Ungroup, "Ungroup", Some("Ctrl Shift G"), false, has, 26.0, 1.4).clicked() {
                self.ungroup_selection();
            }
            let locked = node.locked;
            if ui::icon_button_sized(ui, &t, if locked { Icon::Lock } else { Icon::Unlock }, "Lock", None, locked, has, 26.0, 1.4).clicked() {
                self.toggle_lock();
            }
            if ui::icon_button_sized(ui, &t, if node.hidden { Icon::EyeOff } else { Icon::Eye }, "Hide", None, node.hidden, has, 26.0, 1.4).clicked() {
                self.toggle_hide();
            }
            if ui::icon_button_sized(ui, &t, Icon::Trash, "Delete", Some("Del"), false, has, 26.0, 1.4).clicked() {
                self.delete_selection();
            }
        });
        ui.add_space(12.0);
        if ui::secondary_button(ui, &t, "Edit text").clicked() {
            if let Some(id) = self.selection.first().cloned() {
                self.begin_text_edit(&id);
            }
        }
    }

    // -----------------------------------------------------------------------
    // Pages & layers / comments
    // -----------------------------------------------------------------------

    fn pages_panel(&mut self, ui: &mut Ui) {
        let t = self.theme();
        section_title(ui, &t, "PAGES");
        let pages: Vec<(usize, String, bool)> = self
            .doc
            .pages
            .iter()
            .enumerate()
            .map(|(i, p)| (i, p.name.clone(), i == self.doc.active_page))
            .collect();
        for (idx, name, active) in pages {
            ui.horizontal(|ui| {
                let width = (ui.available_width() - 128.0).max(60.0);
                let resp = ui.add_sized(
                    vec2(width, 26.0),
                    Button::new(
                        RichText::new(format!("{}  {}", idx + 1, truncate(&name, 18)))
                            .size(12.0)
                            .color(if active { t.accent_text } else { t.text }),
                    )
                    .fill(if active { t.accent_soft } else { Color32::TRANSPARENT })
                    .stroke(if active { Stroke::new(1.0, t.accent.gamma_multiply(0.4)) } else { Stroke::NONE })
                    .corner_radius(CornerRadius::same(5)),
                );
                if resp.clicked() {
                    self.run("page.select", json!({"page": idx}));
                }
                if resp.double_clicked() {
                    self.rename_page = Some((idx, name.clone()));
                }
                if ui::icon_button_sized(ui, &t, Icon::ArrowUp, "Move page up", None, false, idx > 0, 20.0, 1.2).clicked() {
                    self.run("page.reorder", json!({"page": idx, "to": idx.saturating_sub(1)}));
                }
                if ui::icon_button_sized(ui, &t, Icon::ArrowDown, "Move page down", None, false, idx + 1 < self.doc.pages.len(), 20.0, 1.2).clicked() {
                    self.run("page.reorder", json!({"page": idx, "to": (idx + 1).min(self.doc.pages.len() - 1)}));
                }
                if ui::icon_button_sized(ui, &t, Icon::More, "Rename page", None, false, true, 20.0, 1.2).clicked() {
                    self.rename_page = Some((idx, name.clone()));
                }
                if ui::icon_button_sized(ui, &t, Icon::Duplicate, "Duplicate page", None, false, true, 20.0, 1.2).clicked() {
                    self.run("page.duplicate", json!({"page": idx}));
                }
                if ui::icon_button_sized(ui, &t, Icon::Trash, "Delete page", None, false, self.doc.pages.len() > 1, 20.0, 1.2).clicked() {
                    self.run("page.delete", json!({"page": idx}));
                }
            });
        }
        ui.add_space(4.0);
        if ui::secondary_button(ui, &t, "+ Add page").clicked() {
            self.run("page.add", json!({}));
        }
        ui.add_space(16.0);
        section_title(ui, &t, "LAYERS");
        let page = self.doc.page_or_first();
        let layers: Vec<(String, String, bool, bool, usize)> = page
            .layers
            .iter()
            .enumerate()
            .map(|(i, l)| {
                (
                    l.id.clone(),
                    l.name.clone(),
                    l.visible,
                    l.locked,
                    i,
                )
            })
            .collect();
        let layer_count = layers.len();
        for (id, name, visible, locked, idx) in layers {
            ui.horizontal(|ui| {
                let toggle = ui::icon_button_sized(
                    ui,
                    &t,
                    if visible { Icon::Eye } else { Icon::EyeOff },
                    "Show or hide layer",
                    None,
                    false,
                    true,
                    20.0,
                    1.2,
                );
                if toggle.clicked() {
                    self.run("layer.update", json!({"layer": id, "visible": !visible}));
                }
                let lock = ui::icon_button_sized(
                    ui,
                    &t,
                    if locked { Icon::Lock } else { Icon::Unlock },
                    "Lock layer",
                    None,
                    locked,
                    true,
                    20.0,
                    1.2,
                );
                if lock.clicked() {
                    self.run("layer.update", json!({"layer": id, "locked": !locked}));
                }
                let width = (ui.available_width() - 150.0).max(40.0);
                let resp = ui.add_sized(
                    vec2(width, 22.0),
                    Button::new(RichText::new(truncate(&name, 16)).size(11.5).color(if visible { t.text } else { t.text_faint }))
                        .frame(false),
                );
                if resp.double_clicked() {
                    self.rename_layer = Some((id.clone(), name.clone()));
                }
                if ui::icon_button_sized(ui, &t, Icon::ArrowUp, "Move layer up", None, false, idx + 1 < layer_count, 20.0, 1.2).clicked() {
                    self.run("layer.reorder", json!({"layer": id, "to": idx + 1}));
                }
                if ui::icon_button_sized(ui, &t, Icon::ArrowDown, "Move layer down", None, false, idx > 0, 20.0, 1.2).clicked() {
                    self.run("layer.reorder", json!({"layer": id, "to": idx.saturating_sub(1)}));
                }
                if ui::icon_button_sized(ui, &t, Icon::Duplicate, "Duplicate layer", None, false, true, 20.0, 1.2).clicked() {
                    self.run("layer.duplicate", json!({"layer": id}));
                }
                if ui::icon_button_sized(ui, &t, Icon::Trash, "Delete layer", None, false, layer_count > 1, 20.0, 1.2).clicked() {
                    self.run("layer.delete", json!({"layer": id}));
                }
            });
        }
        ui.add_space(4.0);
        if ui::secondary_button(ui, &t, "+ Add layer").clicked() {
            self.run("layer.add", json!({}));
        }
        ui.add_space(10.0);
        ui.label(
            RichText::new("Layers control visibility, locking and stacking order on this page.")
                .size(10.5)
                .color(t.text_faint),
        );
    }

    fn comments_panel(&mut self, ui: &mut Ui) {
        let t = self.theme();
        let comments = self.doc.page_or_first().comments.clone();
        let unresolved = comments.iter().filter(|c| !c.resolved).count();
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("{unresolved} open")).size(11.0).color(t.text_dim));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui::small_pill(ui, &t, "LOCAL", t.success);
            });
        });
        ui.add_space(8.0);
        if comments.is_empty() {
            ui.label(RichText::new("No comments yet").size(12.0).color(t.text).family(egui::FontFamily::Name(theme::FAMILY_SEMIBOLD.into())));
            ui.label(RichText::new("Pin a note for yourself or the next person who opens this board.").size(11.0).color(t.text_dim));
        }
        for comment in comments {
            let frame = egui::Frame::new()
                .fill(t.panel_alt)
                .stroke(Stroke::new(1.0, t.border))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(egui::Margin::symmetric(10, 8));
            frame.show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&comment.author).size(11.0).color(t.text).family(egui::FontFamily::Name(theme::FAMILY_SEMIBOLD.into())));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui::icon_button_sized(ui, &t, Icon::Trash, "Delete comment", None, false, true, 20.0, 1.2).clicked() {
                            self.run("comment.delete", json!({"id": comment.id}));
                        }
                        if ui::icon_button_sized(ui, &t, Icon::Check, "Resolve", None, comment.resolved, true, 20.0, 1.2).clicked() {
                            self.run("comment.resolve", json!({"id": comment.id, "resolved": !comment.resolved}));
                        }
                    });
                });
                ui.label(RichText::new(&comment.text).size(11.5).color(if comment.resolved { t.text_faint } else { t.text }));
                if let Some(node) = &comment.node {
                    if ui.link(RichText::new("Go to object").size(10.5)).clicked() {
                        self.selection = vec![node.clone()];
                        self.selected_connectors.clear();
                    }
                }
            });
            ui.add_space(4.0);
        }
        ui.add_space(8.0);
        section_title(ui, &t, "ADD A COMMENT");
        ui.add(
            TextEdit::multiline(&mut self.comment_draft)
                .hint_text("Write a note…")
                .desired_rows(3)
                .desired_width(f32::INFINITY),
        );
        if ui::primary_button(ui, &t, "Add comment").clicked() {
            if !self.comment_draft.trim().is_empty() {
                let center = self
                    .selection_bounds()
                    .map(|r| (r.center().x, r.center().y))
                    .unwrap_or((120.0, 120.0));
                self.run(
                    "comment.add",
                    json!({
                        "text": self.comment_draft.trim(),
                        "x": center.0,
                        "y": center.1,
                        "node": self.selection.first()
                    }),
                );
                self.comment_draft.clear();
            }
        }
    }

    // -----------------------------------------------------------------------
    // Page tabs
    // -----------------------------------------------------------------------

    pub fn page_bar(&mut self, ui: &mut Ui) {
        let t = self.theme();
        let rect = ui.max_rect();
        ui.painter().rect_filled(rect, 0, t.panel_alt);
        ui.painter().line_segment(
            [rect.left_top(), rect.right_top()],
            Stroke::new(1.0, t.border),
        );
        ui.add_space(3.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(2.0, 0.0);
            let pages: Vec<(usize, String, bool)> = self
                .doc
                .pages
                .iter()
                .enumerate()
                .map(|(i, p)| (i, p.name.clone(), i == self.doc.active_page))
                .collect();
            for (idx, name, active) in pages {
                let (tab_rect, resp) = ui.allocate_exact_size(vec2(150.0, 26.0), Sense::click());
                let bg = if active { t.panel } else { Color32::TRANSPARENT };
                ui.painter().rect_filled(tab_rect, CornerRadius::same(4), bg);
                if active {
                    ui.painter().line_segment(
                        [pos2(tab_rect.left() + 6.0, tab_rect.bottom() - 1.0), pos2(tab_rect.right() - 6.0, tab_rect.bottom() - 1.0)],
                        Stroke::new(2.0, t.accent),
                    );
                }
                let icon_rect = egui::Rect::from_center_size(pos2(tab_rect.left() + 13.0, tab_rect.center().y), vec2(12.0, 12.0));
                icons::paint_icon(ui.painter(), icon_rect, Icon::Page, if active { t.accent } else { t.text_faint }, 1.2);
                ui.painter().text(
                    pos2(tab_rect.left() + 24.0, tab_rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    truncate(&name, 18),
                    theme::body(11.5),
                    if active { t.text } else { t.text_dim },
                );
                if resp.clicked() {
                    if self.doc.active_page != idx {
                        self.run("page.select", json!({"page": idx}));
                    }
                }
                if resp.double_clicked() {
                    self.rename_page = Some((idx, name.clone()));
                }
                resp.context_menu(|ui| {
                    if ui.button("Rename").clicked() {
                        self.rename_page = Some((idx, name.clone()));
                        ui.close();
                    }
                    if ui.button("Duplicate").clicked() {
                        self.run("page.duplicate", json!({"page": idx}));
                        ui.close();
                    }
                    if ui.add_enabled(self.doc.pages.len() > 1, Button::new("Delete")).clicked() {
                        self.run("page.delete", json!({"page": idx}));
                        ui.close();
                    }
                });
            }
            if ui::icon_button_sized(ui, &t, Icon::Plus, "Add page", None, false, true, 24.0, 1.4).clicked() {
                self.run("page.add", json!({}));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
                if ui::icon_button_sized(ui, &t, Icon::Layers, "Pages & layers", None, self.right_tab == RightTab::Pages, true, 24.0, 1.4).clicked() {
                    self.show_right = true;
                    self.right_tab = RightTab::Pages;
                }
                ui.label(RichText::new(format!("Page {} of {}", self.doc.active_page + 1, self.doc.pages.len())).size(10.5).color(t.text_faint));
            });
        });
    }

    // -----------------------------------------------------------------------
    // Status bar
    // -----------------------------------------------------------------------

    pub fn status_bar(&mut self, ui: &mut Ui) {
        let t = self.theme();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
            let dot = if self.dirty { t.warning } else { t.success };
            let (rect, _) = ui.allocate_exact_size(vec2(7.0, 7.0), Sense::hover());
            ui.painter().circle_filled(rect.center(), 3.5, dot);
            let save_text = if self.dirty {
                "Unsaved changes".to_string()
            } else if let Some(path) = &self.path {
                format!("Saved · {}", path.file_name().and_then(|f| f.to_str()).unwrap_or("board"))
            } else {
                "Local draft".to_string()
            };
            ui.label(RichText::new(save_text).size(10.5).color(t.text_dim));
            if self.doc.facilitation.board_locked {
                ui.label(RichText::new("· Board locked").size(10.5).color(t.warning));
            }
            if let Some(port) = self.control_port {
                ui.label(RichText::new(format!("· control :{port}")).size(10.0).color(t.text_faint));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new("Offline · No account · No telemetry").size(10.0).color(t.text_faint));
                ui.label(RichText::new(format!("· {}%", (self.view_zoom * 100.0).round())).size(10.0).color(t.text_faint));
                if !self.selection.is_empty() {
                    ui.label(
                        RichText::new(format!(
                            "· {} object{} selected",
                            self.selection.len(),
                            plural(self.selection.len())
                        ))
                        .size(10.0)
                        .color(t.text_faint),
                    );
                }
                ui.label(RichText::new(self.tool.label()).size(10.0).color(t.text_faint));
            });
        });
    }
}

// ---------------------------------------------------------------------------
// Small composable pieces
// ---------------------------------------------------------------------------

pub fn style_slider(ui: &mut Ui, t: &Theme) {
    let widgets = &mut ui.style_mut().visuals.widgets;
    widgets.inactive.bg_fill = t.panel_alt;
    widgets.inactive.bg_stroke = Stroke::new(1.0, t.border);
    widgets.hovered.bg_fill = t.hover;
    widgets.hovered.bg_stroke = Stroke::new(1.0, t.border_strong);
    widgets.active.bg_fill = t.accent;
}

fn section_title(ui: &mut Ui, t: &Theme, title: &str) {
    ui.label(
        RichText::new(title)
            .size(10.0)
            .color(t.text_faint)
            .family(egui::FontFamily::Name(theme::FAMILY_SEMIBOLD.into())),
    );
    ui.add_space(3.0);
}

fn offline_pill(ui: &mut Ui, t: &Theme, port: Option<u16>) {
    let resp = egui::Frame::new()
        .fill(t.panel_alt)
        .stroke(Stroke::new(1.0, t.border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(8, 4))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(6.0, 6.0), Sense::hover());
                ui.painter().circle_filled(rect.center(), 3.0, t.success);
                ui.label(RichText::new("Offline").size(10.5).color(t.text_dim));
            });
        })
        .response;
    if let Some(port) = port {
        resp.on_hover_text(format!("Local workspace · control channel on port {port}"));
    } else {
        resp.on_hover_text("Everything stays on this device · no account, cloud or telemetry");
    }
}

fn color_tool(
    ui: &mut Ui,
    t: &Theme,
    icon: Icon,
    hex: &str,
    label: &str,
    tip: Option<&str>,
) -> egui::Response {
    let (rect, mut resp) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
    let hovered = resp.hovered();
    if hovered {
        ui.painter().rect_filled(rect, CornerRadius::same(6), t.hover);
    }
    let icon_rect = egui::Rect::from_min_size(rect.min + vec2(7.0, 5.0), vec2(16.0, 16.0));
    icons::paint_icon(ui.painter(), icon_rect, icon, t.text_dim, 1.4);
    let bar = egui::Rect::from_min_size(pos2(rect.left() + 7.0, rect.bottom() - 8.0), vec2(16.0, 3.0));
    ui.painter().rect_filled(bar, CornerRadius::same(1), theme::color(hex));
    ui.painter().rect_stroke(bar, CornerRadius::same(1), Stroke::new(0.5, t.border_strong), StrokeKind::Inside);
    if hovered {
        if let Some(tip) = tip {
            resp = resp.on_hover_ui(|ui| ui::tooltip(ui, t, tip, None));
        }
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    resp
}

fn color_field(ui: &mut Ui, t: &Theme, app: &mut ChartCraftApp, key: &str, hex: &str) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
        ui.painter().rect_filled(rect, CornerRadius::same(4), theme::color(hex));
        ui.painter().rect_stroke(rect, CornerRadius::same(4), Stroke::new(1.0, t.border_strong), StrokeKind::Inside);
        let mut value = hex.to_string();
        let resp = ui.add(
            TextEdit::singleline(&mut value)
                .font(FontId::monospace(11.0))
                .desired_width(80.0)
                .frame(false),
        );
        if resp.changed() && value.starts_with('#') && (value.len() == 7 || value.len() == 9) {
            let key = key.to_string();
            app.run("shape.update", json!({"ids": app.selection, key: value}));
        }
        if key == "fill" {
            ui.label(RichText::new("solid").size(9.5).color(t.text_faint));
        }
    });
}

fn shape_grid(
    ui: &mut Ui,
    t: &Theme,
    list: &[&chartcraft_core::model::ShapeDef],
    app: &mut ChartCraftApp,
    _width: Option<f32>,
) {
    let per_row = 3;
    let tile_w = ((ui.available_width() - 8.0) / per_row as f32).max(54.0);
    for chunk in list.chunks(per_row) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 3.0);
            for def in chunk {
                if shape_tile(ui, t, def, app, tile_w).clicked() {
                    match def.kind {
                        "sticky" | "sticky_dot" => {
                            app.set_tool(Tool::Sticky);
                        }
                        "line" => {
                            app.connector_arrow = Arrow::None;
                            app.connector_dash = DashStyle::Solid;
                            app.set_tool(Tool::Connector);
                        }
                        "arrow" => {
                            app.connector_arrow = Arrow::Triangle;
                            app.connector_dash = DashStyle::Solid;
                            app.set_tool(Tool::Connector);
                        }
                        "double_arrow" => {
                            app.connector_arrow = Arrow::Triangle;
                            app.connector_start_arrow = Arrow::Triangle;
                            app.set_tool(Tool::Connector);
                        }
                        "dashed_line" => {
                            app.connector_arrow = Arrow::None;
                            app.connector_dash = DashStyle::Dashed;
                            app.set_tool(Tool::Connector);
                        }
                        _ => app.set_tool(Tool::Shape(def.kind.to_string())),
                    }
                    app.set_status(format!("{} · click the canvas to place", def.label));
                }
            }
        });
    }
}

fn shape_tile(
    ui: &mut Ui,
    t: &Theme,
    def: &chartcraft_core::model::ShapeDef,
    _app: &mut ChartCraftApp,
    width: f32,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 52.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(5), t.hover);
    }
    let preview = egui::Rect::from_min_size(pos2(rect.left() + 8.0, rect.top() + 3.0), vec2(rect.width() - 16.0, 32.0));
    crate::canvas::paint_shape_preview(ui.painter(), preview, def.kind, t);
    ui.painter().text(
        pos2(rect.center().x, rect.bottom() - 9.0),
        egui::Align2::CENTER_CENTER,
        truncate(def.label, 14),
        theme::body(9.2),
        t.text_dim,
    );
    resp.on_hover_text(def.label)
}

fn category_header(ui: &mut Ui, t: &Theme, label: &str, count: usize, open: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(4), t.hover);
    }
    let icon_rect = egui::Rect::from_center_size(pos2(rect.left() + 9.0, rect.center().y), vec2(10.0, 10.0));
    icons::paint_icon(
        ui.painter(),
        icon_rect,
        if open { Icon::ChevronDown } else { Icon::ChevronRight },
        t.text_faint,
        1.2,
    );
    ui.painter().text(
        pos2(rect.left() + 20.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        theme::semibold(11.0),
        t.text,
    );
    ui.painter().text(
        pos2(rect.right() - 4.0, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        count.to_string(),
        theme::body(9.5),
        t.text_faint,
    );
    resp
}

fn dash_index(dash: DashStyle) -> usize {
    match dash {
        DashStyle::Solid => 0,
        DashStyle::Dashed => 1,
        DashStyle::Dotted => 2,
    }
}

fn dash_name(index: usize) -> &'static str {
    match index {
        1 => "dashed",
        2 => "dotted",
        _ => "solid",
    }
}

fn arrow_name(arrow: Arrow) -> &'static str {
    match arrow {
        Arrow::None => "none",
        Arrow::Triangle => "triangle",
        Arrow::Open => "open",
        Arrow::Diamond => "diamond",
        Arrow::Circle => "circle",
    }
}

fn fill_json(fill: &Fill) -> serde_json::Value {
    match fill {
        Fill::None => json!({"type": "none"}),
        Fill::Solid { color } => json!({"type": "solid", "color": color}),
        Fill::Gradient { from, to, angle } => {
            json!({"type": "gradient", "from": from, "to": to, "angle": angle})
        }
    }
}

fn truncate(s: &str, n: usize) -> String {
    let mut out: String = s.chars().take(n).collect();
    if s.chars().count() > n {
        out.push('…');
    }
    out
}

fn short_path(path: &str) -> String {
    let p = std::path::Path::new(path);
    p.file_name()
        .and_then(|f| f.to_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| path.to_string())
}

fn title_case(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => format!("{}{}", c.to_uppercase(), chars.as_str()),
        None => String::new(),
    }
}
