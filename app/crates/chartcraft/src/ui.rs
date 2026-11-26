//! Small UI building blocks shared by the shell, panels and dialogs.

use egui::{
    vec2, Color32, CornerRadius, Rect, Response, RichText, Sense, Stroke, StrokeKind, Ui, Vec2,
    WidgetInfo, WidgetType,
};

use crate::icons::{self, Icon};
use crate::theme::{self, Theme};

pub fn icon_button(
    ui: &mut Ui,
    t: &Theme,
    icon: Icon,
    label: &str,
    shortcut: Option<&str>,
    selected: bool,
    enabled: bool,
) -> Response {
    icon_button_sized(ui, t, icon, label, shortcut, selected, enabled, 30.0, 1.5)
}

pub fn icon_button_sized(
    ui: &mut Ui,
    t: &Theme,
    icon: Icon,
    label: &str,
    shortcut: Option<&str>,
    selected: bool,
    enabled: bool,
    size: f32,
    width: f32,
) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, mut response) = ui.allocate_exact_size(Vec2::splat(size), sense);
    let hovered = response.hovered() && enabled;
    let bg = if selected {
        t.accent_soft
    } else if hovered {
        t.hover
    } else {
        Color32::TRANSPARENT
    };
    if bg != Color32::TRANSPARENT {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(6), bg);
        if selected {
            ui.painter().rect_stroke(
                rect,
                CornerRadius::same(6),
                Stroke::new(1.0, t.accent.gamma_multiply(0.45)),
                StrokeKind::Inside,
            );
        }
    }
    let color = if !enabled {
        t.text_faint.gamma_multiply(0.6)
    } else if selected {
        t.accent
    } else {
        t.text_dim
    };
    icons::paint_icon(
        ui.painter(),
        rect.shrink((size - size * 0.58) / 2.0),
        icon,
        color,
        width,
    );
    if hovered {
        response = response.on_hover_ui(|ui| tooltip(ui, t, label, shortcut));
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, label));
    response
}

pub fn tooltip(ui: &mut Ui, t: &Theme, label: &str, shortcut: Option<&str>) {
    ui.spacing_mut().item_spacing = vec2(6.0, 2.0);
    ui.label(RichText::new(label).size(12.0).color(t.text));
    if let Some(shortcut) = shortcut {
        ui.label(
            RichText::new(shortcut)
                .size(11.0)
                .color(t.text_faint)
                .monospace(),
        );
    }
}

pub fn primary_button(ui: &mut Ui, t: &Theme, label: &str) -> Response {
    let button = egui::Button::new(RichText::new(label).size(13.0).color(Color32::WHITE))
        .fill(t.accent)
        .stroke(Stroke::new(1.0, t.accent))
        .corner_radius(CornerRadius::same(6))
        .min_size(vec2(0.0, 32.0));
    ui.add(button)
}

pub fn secondary_button(ui: &mut Ui, t: &Theme, label: &str) -> Response {
    let button = egui::Button::new(RichText::new(label).size(13.0).color(t.text))
        .fill(t.panel)
        .stroke(Stroke::new(1.0, t.border_strong))
        .corner_radius(CornerRadius::same(6))
        .min_size(vec2(0.0, 32.0));
    ui.add(button)
}

pub fn sidebar_section(ui: &mut Ui, t: &Theme, title: &str) {
    ui.label(
        RichText::new(title)
            .size(11.0)
            .color(t.text_faint)
            .family(egui::FontFamily::Proportional),
    );
}

pub fn swatch(ui: &mut Ui, t: &Theme, color_hex: &str, selected: bool, size: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let c = theme::color(color_hex);
    let radius = CornerRadius::same(4);
    ui.painter().rect_filled(rect, radius, c);
    let border = if selected {
        Stroke::new(2.0, t.accent)
    } else if t.dark {
        Stroke::new(1.0, Color32::from_white_alpha(30))
    } else {
        Stroke::new(1.0, Color32::from_black_alpha(22))
    };
    ui.painter()
        .rect_stroke(rect, radius, border, StrokeKind::Inside);
    if selected {
        let tick = if chartcraft_core::color::luminance(color_hex) > 0.6 {
            t.text
        } else {
            Color32::WHITE
        };
        icons::paint_icon(ui.painter(), rect.shrink(size * 0.24), Icon::Check, tick, 1.8);
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, color_hex));
    response
}

pub fn color_row(ui: &mut Ui, t: &Theme, colors: &[&str], current: &str, cell: f32) -> Option<String> {
    let per_row = ((ui.available_width() + 4.0) / (cell + 4.0)).floor().max(1.0) as usize;
    let mut chosen = None;
    let mut index = 0;
    while index < colors.len() {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
            for color in colors.iter().skip(index).take(per_row) {
                if swatch(ui, t, color, current.eq_ignore_ascii_case(color), cell).clicked() {
                    chosen = Some((*color).to_string());
                }
            }
        });
        index += per_row;
    }
    chosen
}

pub fn labeled_value(ui: &mut Ui, t: &Theme, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(11.0).color(t.text_faint));
        ui.label(RichText::new(value).size(11.0).color(t.text_dim));
    });
}

pub fn segmented<const N: usize>(
    ui: &mut Ui,
    t: &Theme,
    labels: [&str; N],
    selected: usize,
) -> usize {
    let mut out = selected;
    let mut frame = egui::Frame::new()
        .fill(t.panel_alt)
        .stroke(Stroke::new(1.0, t.border))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::same(2));
    frame.show(ui, |ui| {
        ui.spacing_mut().item_spacing = vec2(2.0, 0.0);
        ui.horizontal(|ui| {
            let width = ((ui.available_width() - 4.0) / N as f32).max(20.0);
            for (i, label) in labels.iter().enumerate() {
                let is = i == selected;
                let button = egui::Button::new(
                    RichText::new(*label)
                        .size(11.0)
                        .color(if is { t.accent_text } else { t.text_dim }),
                )
                .fill(if is { t.panel } else { Color32::TRANSPARENT })
                .stroke(if is {
                    Stroke::new(1.0, t.border)
                } else {
                    Stroke::NONE
                })
                .corner_radius(CornerRadius::same(4))
                .min_size(vec2(width, 24.0));
                if ui.add(button).clicked() {
                    out = i;
                }
            }
        });
    });
    out
}

pub fn close_button(ui: &mut Ui, t: &Theme) -> bool {
    icon_button_sized(ui, t, Icon::Close, "Close", None, false, true, 26.0, 1.4).clicked()
}

pub fn divider(ui: &mut Ui, t: &Theme) {
    let (rect, _) = ui.allocate_exact_size(vec2(1.0, 22.0), Sense::hover());
    ui.painter().line_segment(
        [rect.center_top(), rect.center_bottom()],
        Stroke::new(1.0, t.border),
    );
}

pub fn kb(shortcut: &str) -> RichText {
    RichText::new(shortcut).size(10.5).monospace()
}

pub fn icon_text_button(
    ui: &mut Ui,
    t: &Theme,
    icon: Icon,
    label: &str,
    primary: bool,
    tooltip_text: Option<&str>,
) -> Response {
    let font = theme::body(12.5);
    let text_color = if primary { Color32::WHITE } else { t.text };
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, text_color);
    let width = galley.size().x + 44.0;
    let (rect, mut response) = ui.allocate_exact_size(vec2(width, 30.0), Sense::click());
    let hovered = response.hovered();
    let fill = if primary {
        if hovered { t.accent_hover } else { t.accent }
    } else if hovered {
        t.hover
    } else {
        t.panel
    };
    let stroke = if primary {
        Stroke::new(1.0, t.accent)
    } else {
        Stroke::new(1.0, t.border_strong)
    };
    ui.painter().rect_filled(rect, CornerRadius::same(6), fill);
    ui.painter().rect_stroke(rect, CornerRadius::same(6), stroke, StrokeKind::Inside);
    let icon_color = if primary { Color32::WHITE } else { t.text_dim };
    let icon_rect = Rect::from_center_size(
        egui::pos2(rect.left() + 17.0, rect.center().y),
        egui::vec2(14.0, 14.0),
    );
    icons::paint_icon(ui.painter(), icon_rect, icon, icon_color, 1.5);
    ui.painter().galley(
        egui::pos2(rect.left() + 29.0, rect.center().y - galley.size().y / 2.0),
        galley,
        text_color,
    );
    if let Some(tip) = tooltip_text {
        if hovered {
            response = response.on_hover_ui(|ui| tooltip(ui, t, tip, None));
        }
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, label));
    response
}

pub fn small_pill(ui: &mut Ui, t: &Theme, text: &str, color: Color32) {
    let font = theme::semibold(10.0);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, color);
    let (rect, _) = ui.allocate_exact_size(
        vec2(galley.size().x + 14.0, 20.0),
        Sense::hover(),
    );
    ui.painter().rect_filled(rect, CornerRadius::same(10), color.gamma_multiply(0.12));
    ui.painter().galley(
        egui::pos2(rect.left() + 7.0, rect.center().y - galley.size().y / 2.0),
        galley,
        color,
    );
}
