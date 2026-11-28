//! ChartCraft visual language: indigo, cool greys and a compact type scale.

use egui::{Color32, CornerRadius, FontFamily, FontId, Stroke};

pub const REGULAR: &[u8] = include_bytes!("../../../assets/fonts/NotoSans-Regular.ttf");
pub const MEDIUM: &[u8] = include_bytes!("../../../assets/fonts/NotoSans-Medium.ttf");
pub const SEMIBOLD: &[u8] = include_bytes!("../../../assets/fonts/NotoSans-SemiBold.ttf");
pub const BOLD: &[u8] = include_bytes!("../../../assets/fonts/NotoSans-Bold.ttf");
pub const ITALIC: &[u8] = include_bytes!("../../../assets/fonts/NotoSans-Italic.ttf");

pub const FAMILY: &str = "chartcraft-body";
pub const FAMILY_MEDIUM: &str = "chartcraft-medium";
pub const FAMILY_SEMIBOLD: &str = "chartcraft-semibold";
pub const FAMILY_BOLD: &str = "chartcraft-bold";
pub const FAMILY_ITALIC: &str = "chartcraft-italic";
pub const FAMILY_MONO: &str = "chartcraft-mono";

pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts
        .font_data
        .insert(FAMILY.into(), std::sync::Arc::new(egui::FontData::from_static(REGULAR)));
    fonts.font_data.insert(
        FAMILY_MEDIUM.into(),
        std::sync::Arc::new(egui::FontData::from_static(MEDIUM)),
    );
    fonts.font_data.insert(
        FAMILY_SEMIBOLD.into(),
        std::sync::Arc::new(egui::FontData::from_static(SEMIBOLD)),
    );
    fonts.font_data.insert(
        FAMILY_BOLD.into(),
        std::sync::Arc::new(egui::FontData::from_static(BOLD)),
    );
    fonts.font_data.insert(
        FAMILY_ITALIC.into(),
        std::sync::Arc::new(egui::FontData::from_static(ITALIC)),
    );
    let mono = egui::FontData::from_static(include_bytes!(
        "../../../assets/fonts/NotoSans-Regular.ttf"
    ));
    fonts
        .font_data
        .insert(FAMILY_MONO.into(), std::sync::Arc::new(mono));

    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, FAMILY.into());
    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .insert(0, FAMILY_MONO.into());
    for name in [
        FAMILY_MEDIUM,
        FAMILY_SEMIBOLD,
        FAMILY_BOLD,
        FAMILY_ITALIC,
    ] {
        fonts
            .families
            .entry(FontFamily::Name(name.into()))
            .or_default()
            .push(name.into());
    }
    ctx.set_fonts(fonts);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub dark: bool,
    pub chrome: Color32,
    pub panel: Color32,
    pub panel_alt: Color32,
    pub canvas: Color32,
    pub page: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub text_faint: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub hover: Color32,
    pub active: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_soft: Color32,
    pub accent_text: Color32,
    pub grid: Color32,
    pub selection: Color32,
    pub guide: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
    pub shadow: Color32,
    pub overlay: Color32,
    pub ruler: Color32,
    pub sticky_shadow: Color32,
}

impl Theme {
    pub fn light() -> Self {
        Self {
            dark: false,
            chrome: Color32::from_rgb(0xf2, 0xf3, 0xf5),
            panel: Color32::from_rgb(0xff, 0xff, 0xff),
            panel_alt: Color32::from_rgb(0xfa, 0xfb, 0xfc),
            canvas: Color32::from_rgb(0xf7, 0xf8, 0xfa),
            page: Color32::from_rgb(0xff, 0xff, 0xff),
            text: Color32::from_rgb(0x28, 0x2c, 0x33),
            text_dim: Color32::from_rgb(0x5d, 0x64, 0x6f),
            text_faint: Color32::from_rgb(0x6f, 0x76, 0x81),
            border: Color32::from_rgb(0xe6, 0xe9, 0xed),
            border_strong: Color32::from_rgb(0xce, 0xd4, 0xdb),
            hover: Color32::from_rgb(0xf2, 0xf3, 0xf5),
            active: Color32::from_rgb(0xf2, 0xf2, 0xff),
            accent: Color32::from_rgb(0x4f, 0x4f, 0xe0),
            accent_hover: Color32::from_rgb(0x3c, 0x41, 0xc2),
            accent_soft: Color32::from_rgb(0xed, 0xed, 0xff),
            accent_text: Color32::from_rgb(0x2f, 0x32, 0x96),
            grid: Color32::from_rgb(0xdd, 0xe1, 0xe6),
            selection: Color32::from_rgb(0x4f, 0x4f, 0xe0),
            guide: Color32::from_rgb(0xbd, 0x00, 0x8d),
            success: Color32::from_rgb(0x00, 0x98, 0x85),
            warning: Color32::from_rgb(0xeb, 0x5a, 0x00),
            danger: Color32::from_rgb(0xc9, 0x0c, 0x0c),
            shadow: Color32::from_rgba_premultiplied(0x28, 0x2c, 0x33, 0x22),
            overlay: Color32::from_rgba_premultiplied(0x28, 0x2c, 0x33, 0x66),
            ruler: Color32::from_rgb(0xfa, 0xfb, 0xfc),
            sticky_shadow: Color32::from_rgba_premultiplied(0x28, 0x2c, 0x33, 0x1c),
        }
    }

    pub fn dark() -> Self {
        Self {
            dark: true,
            chrome: Color32::from_rgb(0x17, 0x1a, 0x1f),
            panel: Color32::from_rgb(0x23, 0x27, 0x2e),
            panel_alt: Color32::from_rgb(0x1f, 0x23, 0x29),
            canvas: Color32::from_rgb(0x17, 0x1a, 0x1f),
            page: Color32::from_rgb(0x20, 0x24, 0x2b),
            text: Color32::from_rgb(0xf2, 0xf3, 0xf5),
            text_dim: Color32::from_rgb(0xa9, 0xaf, 0xb8),
            text_faint: Color32::from_rgb(0x9a, 0xa1, 0xab),
            border: Color32::from_rgb(0x32, 0x38, 0x41),
            border_strong: Color32::from_rgb(0x43, 0x4b, 0x57),
            hover: Color32::from_rgb(0x2b, 0x30, 0x38),
            active: Color32::from_rgb(0x2f, 0x32, 0x46),
            accent: Color32::from_rgb(0x7c, 0x78, 0xff),
            accent_hover: Color32::from_rgb(0x93, 0x91, 0xff),
            accent_soft: Color32::from_rgb(0x2e, 0x30, 0x4a),
            accent_text: Color32::from_rgb(0xde, 0xde, 0xff),
            grid: Color32::from_rgb(0x32, 0x38, 0x41),
            selection: Color32::from_rgb(0x93, 0x91, 0xff),
            guide: Color32::from_rgb(0xff, 0x80, 0xdf),
            success: Color32::from_rgb(0x54, 0xc4, 0x5e),
            warning: Color32::from_rgb(0xff, 0xb0, 0x50),
            danger: Color32::from_rgb(0xff, 0x70, 0x70),
            shadow: Color32::from_rgba_premultiplied(0x00, 0x00, 0x00, 0x66),
            overlay: Color32::from_rgba_premultiplied(0x00, 0x00, 0x00, 0x99),
            ruler: Color32::from_rgb(0x1f, 0x23, 0x29),
            sticky_shadow: Color32::from_rgba_premultiplied(0x00, 0x00, 0x00, 0x55),
        }
    }

    pub fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self::light(),
            ThemeMode::Dark => Self::dark(),
        }
    }

    /// The effective page colour for the current theme.
    ///
    /// A white page is the document default; in dark mode it follows the dark
    /// page colour instead of glowing white. Explicitly chosen colours are
    /// left alone.
    pub fn effective_page_bg(&self, background: &str) -> Color32 {
        let background = background.trim();
        if background.is_empty()
            || (self.dark && background.eq_ignore_ascii_case("#ffffff"))
        {
            self.page
        } else {
            color(background)
        }
    }

    /// The effective page colour as a lowercase hex string.
    pub fn effective_page_bg_hex(&self, background: &str) -> String {
        let background = background.trim();
        if background.is_empty()
            || (self.dark && background.eq_ignore_ascii_case("#ffffff"))
        {
            hex(self.page)
        } else {
            background.to_string()
        }
    }

    pub fn apply(&self, ctx: &egui::Context) {
        let mut visuals = if self.dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        visuals.panel_fill = self.panel;
        visuals.window_fill = self.panel;
        visuals.extreme_bg_color = self.panel_alt;
        visuals.faint_bg_color = self.panel_alt;
        visuals.code_bg_color = self.panel_alt;
        visuals.window_stroke = Stroke::new(1.0, self.border);
        visuals.window_corner_radius = CornerRadius::same(10);
        visuals.menu_corner_radius = CornerRadius::same(8);
        visuals.selection.bg_fill = self.accent_soft;
        visuals.selection.stroke = Stroke::new(1.5, self.accent);
        visuals.hyperlink_color = self.accent;
        visuals.widgets.noninteractive.bg_fill = self.panel;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, self.border);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, self.text);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(6);
        visuals.widgets.inactive.bg_fill = self.panel;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, self.border);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, self.text);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(6);
        visuals.widgets.hovered.bg_fill = self.hover;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, self.border_strong);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, self.text);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(6);
        visuals.widgets.active.bg_fill = self.active;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0, self.accent);
        visuals.widgets.active.fg_stroke = Stroke::new(1.0, self.accent_text);
        visuals.widgets.active.corner_radius = CornerRadius::same(6);
        visuals.widgets.open.bg_fill = self.active;
        visuals.widgets.open.bg_stroke = Stroke::new(1.0, self.border_strong);
        visuals.widgets.open.fg_stroke = Stroke::new(1.0, self.text);
        visuals.widgets.open.corner_radius = CornerRadius::same(6);
        visuals.window_shadow = egui::epaint::Shadow {
            offset: [0, 8],
            blur: 24,
            spread: 0,
            color: self.shadow,
        };
        visuals.popup_shadow = egui::epaint::Shadow {
            offset: [0, 6],
            blur: 18,
            spread: 0,
            color: self.shadow,
        };
        ctx.set_visuals(visuals);

        let mut style = (*ctx.style()).clone();
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
        style.spacing.interact_size = egui::vec2(30.0, 30.0);
        style.spacing.slider_width = 130.0;
        style.spacing.combo_width = 150.0;
        style.spacing.indent = 16.0;
        style.spacing.scroll = egui::style::ScrollStyle::thin();
        style.text_styles = [
            (egui::TextStyle::Heading, FontId::new(24.0, FontFamily::Name(FAMILY_SEMIBOLD.into()))),
            (egui::TextStyle::Body, FontId::new(13.0, FontFamily::Proportional)),
            (egui::TextStyle::Monospace, FontId::new(12.0, FontFamily::Monospace)),
            (egui::TextStyle::Button, FontId::new(13.0, FontFamily::Proportional)),
            (egui::TextStyle::Small, FontId::new(11.0, FontFamily::Proportional)),
        ]
        .into();
        style.animation_time = 0.10;
        ctx.set_style(style);
    }
}

pub fn color(hex: &str) -> Color32 {
    let c = chartcraft_core::color::parse(hex);
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])
}

pub fn hex(c: Color32) -> String {
    chartcraft_core::color::to_hex([c.r(), c.g(), c.b(), c.a()])
}

pub fn body(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}
pub fn medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(FAMILY_MEDIUM.into()))
}
pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(FAMILY_SEMIBOLD.into()))
}
pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(FAMILY_BOLD.into()))
}
pub fn italic(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(FAMILY_ITALIC.into()))
}

pub fn rounded_fill(painter: &egui::Painter, rect: egui::Rect, radius: f32, fill: Color32) {
    painter.rect_filled(rect, CornerRadius::same(radius as u8), fill);
}

pub fn outline(painter: &egui::Painter, rect: egui::Rect, radius: f32, color: Color32, width: f32) {
    painter.rect_stroke(
        rect,
        CornerRadius::same(radius as u8),
        Stroke::new(width, color),
        egui::StrokeKind::Inside,
    );
}

/// A soft drop shadow made from a few translucent rounded rects.
pub fn soft_shadow(
    painter: &egui::Painter,
    rect: egui::Rect,
    radius: f32,
    color: Color32,
    spread: f32,
) {
    for i in (1..=4).rev() {
        let grow = spread * i as f32 / 4.0;
        let alpha = color.a() as f32 / (i as f32 * 2.2);
        let c = Color32::from_rgba_unmultiplied(
            color.r(),
            color.g(),
            color.b(),
            alpha.max(1.0) as u8,
        );
        painter.rect_filled(
            rect.translate(egui::vec2(0.0, grow * 0.35)).expand(grow),
            CornerRadius::same((radius + grow) as u8),
            c,
        );
    }
}

pub fn dashed_stroke(
    painter: &egui::Painter,
    points: &[egui::Pos2],
    closed: bool,
    stroke: Stroke,
    dash: f32,
    gap: f32,
) {
    if points.len() < 2 {
        return;
    }
    let mut pts = points.to_vec();
    if closed {
        if let Some(first) = points.first() {
            pts.push(*first);
        }
    }
    painter.add(egui::Shape::dashed_line(&pts, stroke, dash, gap));
}

pub fn color_f32(hex: &str, opacity: f64) -> (Color32, Color32) {
    let c = color(hex).gamma_multiply(opacity.clamp(0.0, 1.0) as f32);
    (c, c)
}
