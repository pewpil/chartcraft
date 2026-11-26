//! Hand-drawn line icons in the ArtCraft style: 1.5 px strokes, rounded caps,
//! simple geometric silhouettes. No icon font is required.

use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Shape, Stroke, StrokeKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Undo,
    Redo,
    Select,
    Hand,
    Shape,
    Connector,
    Text,
    Sticky,
    Frame,
    Pen,
    Image,
    Fill,
    Line,
    ZoomIn,
    ZoomOut,
    Fit,
    Grid,
    Rulers,
    Comment,
    Present,
    Export,
    ChevronDown,
    ChevronLeft,
    ChevronRight,
    Plus,
    Minus,
    Close,
    Search,
    Layers,
    Page,
    Eye,
    EyeOff,
    Lock,
    Unlock,
    Trash,
    Duplicate,
    More,
    Check,
    Share,
    Cloud,
    Template,
    Home,
    Save,
    Folder,
    ArrowUp,
    ArrowDown,
    Play,
    Sun,
    Moon,
    AlignLeft,
    AlignCenterH,
    AlignRight,
    AlignTop,
    AlignCenterV,
    AlignBottom,
    DistributeH,
    DistributeV,
    BringFront,
    SendBack,
    Group,
    Ungroup,
    Bold,
    Italic,
    Underline,
    Link,
    Settings,
    Refresh,
    Warning,
    MousePointer,
    Expand,
    PanelLeft,
    PanelRight,
}

pub fn paint_icon(painter: &Painter, rect: Rect, icon: Icon, color: Color32, width: f32) {
    let w = width.max(1.0);
    let stroke = Stroke::new(w, color);
    let thin = Stroke::new((w * 0.75).max(0.8), color);
    let p = |x: f32, y: f32| pos2(rect.left() + x * rect.width(), rect.top() + y * rect.height());
    let r = |x: f32, y: f32, ww: f32, hh: f32| {
        Rect::from_min_size(p(x, y), vec2(ww * rect.width(), hh * rect.height()))
    };
    let line = |a: (f32, f32), b: (f32, f32), s: Stroke| {
        painter.line_segment([p(a.0, a.1), p(b.0, b.1)], s);
    };
    let poly = |pts: &[(f32, f32)], closed: bool| {
        let points: Vec<Pos2> = pts.iter().map(|(x, y)| p(*x, *y)).collect();
        painter.add(Shape::line(points, stroke));
        let _ = closed;
    };
    let tri = |a: (f32, f32), b: (f32, f32), c: (f32, f32), fill: Color32| {
        painter.add(Shape::convex_polygon(
            vec![p(a.0, a.1), p(b.0, b.1), p(c.0, c.1)],
            fill,
            Stroke::NONE,
        ));
    };
    let circle = |cx: f32, cy: f32, radius: f32, s: Stroke| {
        painter.circle_stroke(p(cx, cy), radius * rect.width().min(rect.height()), s);
    };
    let dot = |cx: f32, cy: f32, radius: f32, fill: Color32| {
        painter.circle_filled(p(cx, cy), radius * rect.width().min(rect.height()), fill);
    };

    match icon {
        Icon::Undo => {
            poly(&[(0.72, 0.22), (0.38, 0.22), (0.20, 0.40), (0.38, 0.58), (0.72, 0.58)], false);
            line((0.72, 0.58), (0.82, 0.74), stroke);
            tri((0.72, 0.22), (0.60, 0.29), (0.60, 0.15), color);
        }
        Icon::Redo => {
            poly(&[(0.28, 0.22), (0.62, 0.22), (0.80, 0.40), (0.62, 0.58), (0.28, 0.58)], false);
            line((0.28, 0.58), (0.18, 0.74), stroke);
            tri((0.28, 0.22), (0.40, 0.29), (0.40, 0.15), color);
        }
        Icon::Select | Icon::MousePointer => {
            painter.add(Shape::convex_polygon(
                vec![p(0.22, 0.10), p(0.22, 0.78), p(0.40, 0.62), p(0.53, 0.88), p(0.64, 0.82), p(0.51, 0.57), p(0.76, 0.54)],
                Color32::TRANSPARENT,
                stroke,
            ));
            line((0.22, 0.10), (0.22, 0.78), stroke);
        }
        Icon::Hand => {
            line((0.30, 0.44), (0.30, 0.18), thin);
            line((0.42, 0.40), (0.42, 0.12), thin);
            line((0.54, 0.42), (0.54, 0.16), thin);
            line((0.66, 0.46), (0.66, 0.24), thin);
            poly(&[(0.30, 0.44), (0.24, 0.58), (0.34, 0.84), (0.58, 0.88), (0.74, 0.68), (0.70, 0.44)], false);
        }
        Icon::Shape => {
            painter.rect_stroke(r(0.10, 0.14, 0.56, 0.56), CornerRadius::same(2), stroke, StrokeKind::Inside);
            painter.rect_filled(r(0.10, 0.14, 0.12, 0.12), 1.0, Color32::TRANSPARENT);
            painter.circle_stroke(p(0.66, 0.66), 0.24 * rect.width().min(rect.height()), stroke);
        }
        Icon::Connector => {
            poly(&[(0.08, 0.78), (0.40, 0.78), (0.40, 0.30), (0.80, 0.30)], false);
            tri((0.82, 0.30), (0.66, 0.22), (0.66, 0.38), color);
            dot(0.10, 0.78, 0.06, color);
        }
        Icon::Text => {
            line((0.22, 0.20), (0.78, 0.20), stroke);
            line((0.50, 0.20), (0.50, 0.82), stroke);
            line((0.34, 0.82), (0.66, 0.82), stroke);
        }
        Icon::Sticky => {
            painter.add(Shape::convex_polygon(
                vec![p(0.14, 0.12), p(0.74, 0.12), p(0.86, 0.24), p(0.86, 0.86), p(0.14, 0.86)],
                Color32::TRANSPARENT,
                stroke,
            ));
            poly(&[(0.74, 0.12), (0.74, 0.26), (0.86, 0.26)], false);
        }
        Icon::Frame => {
            line((0.10, 0.28), (0.10, 0.10), stroke);
            line((0.10, 0.10), (0.30, 0.10), stroke);
            line((0.90, 0.28), (0.90, 0.10), stroke);
            line((0.90, 0.10), (0.70, 0.10), stroke);
            line((0.10, 0.72), (0.10, 0.90), stroke);
            line((0.10, 0.90), (0.30, 0.90), stroke);
            line((0.90, 0.72), (0.90, 0.90), stroke);
            line((0.90, 0.90), (0.70, 0.90), stroke);
        }
        Icon::Pen => {
            poly(&[(0.16, 0.84), (0.26, 0.58), (0.68, 0.16), (0.84, 0.32), (0.42, 0.74), (0.16, 0.84)], false);
            line((0.60, 0.24), (0.76, 0.40), thin);
        }
        Icon::Image => {
            painter.rect_stroke(r(0.12, 0.18, 0.76, 0.64), CornerRadius::same(2), stroke, StrokeKind::Inside);
            circle(0.34, 0.38, 0.08, thin);
            poly(&[(0.16, 0.76), (0.42, 0.48), (0.58, 0.64), (0.70, 0.52), (0.86, 0.72)], false);
        }
        Icon::Fill => {
            poly(&[(0.18, 0.48), (0.48, 0.18), (0.76, 0.46), (0.46, 0.76), (0.18, 0.48)], false);
            line((0.64, 0.18), (0.78, 0.10), thin);
            painter.add(Shape::convex_polygon(
                vec![p(0.80, 0.62), p(0.90, 0.78), p(0.80, 0.84), p(0.70, 0.78)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Line => {
            line((0.14, 0.80), (0.82, 0.20), Stroke::new(w * 2.0, color));
            line((0.14, 0.88), (0.82, 0.28), thin);
        }
        Icon::ZoomIn | Icon::ZoomOut => {
            circle(0.44, 0.42, 0.26, stroke);
            line((0.64, 0.62), (0.86, 0.84), stroke);
            line((0.32, 0.42), (0.56, 0.42), thin);
            if icon == Icon::ZoomIn {
                line((0.44, 0.30), (0.44, 0.54), thin);
            }
        }
        Icon::Fit | Icon::Expand => {
            line((0.12, 0.32), (0.12, 0.12), stroke);
            line((0.12, 0.12), (0.32, 0.12), stroke);
            line((0.88, 0.32), (0.88, 0.12), stroke);
            line((0.88, 0.12), (0.68, 0.12), stroke);
            line((0.12, 0.68), (0.12, 0.88), stroke);
            line((0.12, 0.88), (0.32, 0.88), stroke);
            line((0.88, 0.68), (0.88, 0.88), stroke);
            line((0.88, 0.88), (0.68, 0.88), stroke);
        }
        Icon::Grid => {
            for i in 0..4 {
                let t = 0.12 + i as f32 * 0.253;
                line((t, 0.10), (t, 0.90), thin);
                line((0.10, t), (0.90, t), thin);
            }
        }
        Icon::Rulers => {
            painter.rect_stroke(r(0.08, 0.24, 0.84, 0.20), CornerRadius::same(1), stroke, StrokeKind::Inside);
            painter.rect_stroke(r(0.24, 0.08, 0.20, 0.84), CornerRadius::same(1), stroke, StrokeKind::Inside);
            for i in 0..5 {
                let x = 0.20 + i as f32 * 0.15;
                line((x, 0.24), (x, 0.34), thin);
                let y = 0.20 + i as f32 * 0.15;
                line((0.24, y), (0.34, y), thin);
            }
        }
        Icon::Comment => {
            painter.rect_stroke(r(0.10, 0.14, 0.80, 0.56), CornerRadius::same(5), stroke, StrokeKind::Inside);
            poly(&[(0.28, 0.70), (0.26, 0.86), (0.44, 0.70)], false);
            dot(0.32, 0.42, 0.035, color);
            dot(0.50, 0.42, 0.035, color);
            dot(0.68, 0.42, 0.035, color);
        }
        Icon::Present | Icon::Play => {
            painter.rect_stroke(r(0.12, 0.16, 0.76, 0.58), CornerRadius::same(3), stroke, StrokeKind::Inside);
            tri((0.44, 0.32), (0.44, 0.58), (0.62, 0.45), color);
            line((0.38, 0.82), (0.62, 0.82), thin);
            line((0.50, 0.74), (0.50, 0.82), thin);
        }
        Icon::Export => {
            line((0.50, 0.10), (0.50, 0.60), stroke);
            poly(&[(0.34, 0.28), (0.50, 0.12), (0.66, 0.28)], false);
            poly(&[(0.16, 0.58), (0.16, 0.86), (0.84, 0.86), (0.84, 0.58)], false);
        }
        Icon::ChevronDown => poly(&[(0.26, 0.38), (0.50, 0.62), (0.74, 0.38)], false),
        Icon::ChevronLeft => poly(&[(0.62, 0.24), (0.38, 0.50), (0.62, 0.76)], false),
        Icon::ChevronRight => poly(&[(0.38, 0.24), (0.62, 0.50), (0.38, 0.76)], false),
        Icon::Plus => {
            line((0.50, 0.18), (0.50, 0.82), stroke);
            line((0.18, 0.50), (0.82, 0.50), stroke);
        }
        Icon::Minus => line((0.18, 0.50), (0.82, 0.50), stroke),
        Icon::Close => {
            line((0.24, 0.24), (0.76, 0.76), stroke);
            line((0.76, 0.24), (0.24, 0.76), stroke);
        }
        Icon::Search => {
            circle(0.44, 0.42, 0.26, stroke);
            line((0.64, 0.62), (0.86, 0.84), stroke);
        }
        Icon::Layers => {
            poly(&[(0.50, 0.10), (0.88, 0.30), (0.50, 0.50), (0.12, 0.30), (0.50, 0.10)], false);
            poly(&[(0.12, 0.50), (0.50, 0.70), (0.88, 0.50)], false);
            poly(&[(0.12, 0.70), (0.50, 0.90), (0.88, 0.70)], false);
        }
        Icon::Page => {
            painter.add(Shape::convex_polygon(
                vec![p(0.22, 0.08), p(0.66, 0.08), p(0.80, 0.22), p(0.80, 0.92), p(0.22, 0.92)],
                Color32::TRANSPARENT,
                stroke,
            ));
            poly(&[(0.66, 0.08), (0.66, 0.24), (0.80, 0.24)], false);
            line((0.34, 0.46), (0.68, 0.46), thin);
            line((0.34, 0.60), (0.68, 0.60), thin);
            line((0.34, 0.74), (0.56, 0.74), thin);
        }
        Icon::Eye | Icon::EyeOff => {
            painter.add(Shape::convex_polygon(
                vec![p(0.08, 0.50), p(0.30, 0.26), p(0.70, 0.26), p(0.92, 0.50), p(0.70, 0.74), p(0.30, 0.74)],
                Color32::TRANSPARENT,
                stroke,
            ));
            circle(0.50, 0.50, 0.10, stroke);
            if icon == Icon::EyeOff {
                line((0.16, 0.16), (0.84, 0.84), stroke);
            }
        }
        Icon::Lock | Icon::Unlock => {
            painter.rect_stroke(r(0.24, 0.44, 0.52, 0.42), CornerRadius::same(3), stroke, StrokeKind::Inside);
            if icon == Icon::Lock {
                painter.add(Shape::line(
                    vec![p(0.34, 0.44), p(0.34, 0.30), p(0.50, 0.20), p(0.66, 0.30), p(0.66, 0.44)],
                    stroke,
                ));
            } else {
                painter.add(Shape::line(
                    vec![p(0.34, 0.44), p(0.34, 0.30), p(0.50, 0.20), p(0.66, 0.30)],
                    stroke,
                ));
            }
            dot(0.50, 0.62, 0.045, color);
        }
        Icon::Trash => {
            line((0.20, 0.24), (0.80, 0.24), stroke);
            poly(&[(0.30, 0.24), (0.34, 0.88), (0.66, 0.88), (0.70, 0.24)], false);
            line((0.40, 0.16), (0.60, 0.16), thin);
            line((0.44, 0.38), (0.44, 0.76), thin);
            line((0.56, 0.38), (0.56, 0.76), thin);
        }
        Icon::Duplicate => {
            painter.rect_stroke(r(0.10, 0.10, 0.54, 0.54), CornerRadius::same(3), stroke, StrokeKind::Inside);
            painter.rect_stroke(r(0.36, 0.36, 0.54, 0.54), CornerRadius::same(3), thin, StrokeKind::Inside);
        }
        Icon::More => {
            dot(0.24, 0.50, 0.055, color);
            dot(0.50, 0.50, 0.055, color);
            dot(0.76, 0.50, 0.055, color);
        }
        Icon::Check => poly(&[(0.18, 0.54), (0.42, 0.78), (0.84, 0.26)], false),
        Icon::Share | Icon::Link => {
            dot(0.24, 0.50, 0.10, Color32::TRANSPARENT);
            dot(0.76, 0.24, 0.10, Color32::TRANSPARENT);
            dot(0.76, 0.76, 0.10, Color32::TRANSPARENT);
            circle(0.24, 0.50, 0.10, stroke);
            circle(0.76, 0.24, 0.10, stroke);
            circle(0.76, 0.76, 0.10, stroke);
            line((0.33, 0.45), (0.67, 0.29), thin);
            line((0.33, 0.55), (0.67, 0.71), thin);
        }
        Icon::Cloud => {
            painter.add(Shape::line(
                vec![
                    p(0.24, 0.70), p(0.16, 0.56), p(0.24, 0.40), p(0.40, 0.36),
                    p(0.48, 0.22), p(0.68, 0.24), p(0.76, 0.38), p(0.88, 0.46),
                    p(0.86, 0.64), p(0.72, 0.72), p(0.24, 0.70),
                ],
                stroke,
            ));
        }
        Icon::Template => {
            for (x, y) in [(0.12, 0.12), (0.54, 0.12), (0.12, 0.54), (0.54, 0.54)] {
                painter.rect_stroke(r(x, y, 0.30, 0.30), CornerRadius::same(2), thin, StrokeKind::Inside);
            }
            painter.rect_filled(r(0.54, 0.54, 0.30, 0.30), 2.0, Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 60));
        }
        Icon::Home => {
            poly(&[(0.12, 0.48), (0.50, 0.14), (0.88, 0.48)], false);
            poly(&[(0.22, 0.42), (0.22, 0.86), (0.78, 0.86), (0.78, 0.42)], false);
            painter.rect_stroke(r(0.42, 0.60, 0.16, 0.26), CornerRadius::same(1), thin, StrokeKind::Inside);
        }
        Icon::Save => {
            painter.add(Shape::convex_polygon(
                vec![p(0.16, 0.12), p(0.72, 0.12), p(0.86, 0.26), p(0.86, 0.88), p(0.16, 0.88)],
                Color32::TRANSPARENT,
                stroke,
            ));
            painter.rect_stroke(r(0.30, 0.12, 0.36, 0.24), CornerRadius::same(1), thin, StrokeKind::Inside);
            painter.rect_stroke(r(0.28, 0.54, 0.44, 0.34), CornerRadius::same(1), thin, StrokeKind::Inside);
        }
        Icon::Folder => {
            poly(&[(0.10, 0.30), (0.40, 0.30), (0.48, 0.40), (0.90, 0.40), (0.90, 0.84), (0.10, 0.84), (0.10, 0.30)], false);
        }
        Icon::ArrowUp => {
            line((0.50, 0.82), (0.50, 0.18), stroke);
            poly(&[(0.30, 0.38), (0.50, 0.18), (0.70, 0.38)], false);
        }
        Icon::ArrowDown => {
            line((0.50, 0.18), (0.50, 0.82), stroke);
            poly(&[(0.30, 0.62), (0.50, 0.82), (0.70, 0.62)], false);
        }
        Icon::Sun => {
            circle(0.50, 0.50, 0.18, stroke);
            for i in 0..8 {
                let angle = i as f32 * std::f32::consts::TAU / 8.0;
                let a = (0.50 + angle.cos() * 0.30, 0.50 + angle.sin() * 0.30);
                let b = (0.50 + angle.cos() * 0.40, 0.50 + angle.sin() * 0.40);
                line(a, b, thin);
            }
        }
        Icon::Moon => {
            painter.add(Shape::line(
                vec![p(0.66, 0.14), p(0.48, 0.22), p(0.40, 0.40), p(0.44, 0.62), p(0.60, 0.78), p(0.78, 0.80)],
                stroke,
            ));
            painter.add(Shape::line(
                vec![p(0.66, 0.14), p(0.76, 0.28), p(0.76, 0.48), p(0.70, 0.64), p(0.58, 0.76)],
                stroke,
            ));
        }
        Icon::AlignLeft | Icon::AlignCenterH | Icon::AlignRight => {
            let x = match icon {
                Icon::AlignLeft => 0.16,
                Icon::AlignCenterH => 0.50,
                _ => 0.84,
            };
            line((x, 0.12), (x, 0.88), stroke);
            let (a, b, c) = if icon == Icon::AlignRight {
                (0.36, 0.36, 0.20)
            } else if icon == Icon::AlignCenterH {
                (0.28, 0.28, 0.18)
            } else {
                (0.22, 0.34, 0.18)
            };
            painter.rect_filled(r(x.min(0.70), 0.26, a, 0.12), 1.0, color);
            painter.rect_filled(r(if icon == Icon::AlignRight { 0.50 } else { 0.22 }, 0.46, b, 0.12), 1.0, color);
            painter.rect_filled(r(if icon == Icon::AlignRight { 0.60 } else { 0.22 }, 0.66, c, 0.12), 1.0, color);
        }
        Icon::AlignTop | Icon::AlignCenterV | Icon::AlignBottom => {
            let y = match icon {
                Icon::AlignTop => 0.16,
                Icon::AlignCenterV => 0.50,
                _ => 0.84,
            };
            line((0.12, y), (0.88, y), stroke);
            let h = if icon == Icon::AlignBottom { 0.26 } else { 0.20 };
            let top = if icon == Icon::AlignBottom { 0.56 } else if icon == Icon::AlignCenterV { 0.38 } else { 0.22 };
            painter.rect_filled(r(0.26, top, 0.12, h), 1.0, color);
            painter.rect_filled(r(0.46, top, 0.12, h.max(0.14)), 1.0, color);
            painter.rect_filled(r(0.66, top, 0.12, h * 0.7), 1.0, color);
        }
        Icon::DistributeH | Icon::DistributeV => {
            if icon == Icon::DistributeH {
                line((0.12, 0.14), (0.12, 0.86), thin);
                line((0.88, 0.14), (0.88, 0.86), thin);
                painter.rect_filled(r(0.36, 0.28, 0.12, 0.44), 1.0, color);
                painter.rect_filled(r(0.55, 0.28, 0.12, 0.44), 1.0, color);
            } else {
                line((0.14, 0.12), (0.86, 0.12), thin);
                line((0.14, 0.88), (0.86, 0.88), thin);
                painter.rect_filled(r(0.28, 0.36, 0.44, 0.12), 1.0, color);
                painter.rect_filled(r(0.28, 0.55, 0.44, 0.12), 1.0, color);
            }
        }
        Icon::BringFront | Icon::SendBack => {
            let filled = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 70);
            if icon == Icon::BringFront {
                painter.rect_stroke(r(0.14, 0.30, 0.46, 0.46), CornerRadius::same(2), thin, StrokeKind::Inside);
                painter.rect_filled(r(0.40, 0.16, 0.46, 0.46), 2.0, filled);
                painter.rect_stroke(r(0.40, 0.16, 0.46, 0.46), CornerRadius::same(2), stroke, StrokeKind::Inside);
            } else {
                painter.rect_filled(r(0.14, 0.30, 0.46, 0.46), 2.0, filled);
                painter.rect_stroke(r(0.14, 0.30, 0.46, 0.46), CornerRadius::same(2), stroke, StrokeKind::Inside);
                painter.rect_stroke(r(0.40, 0.16, 0.46, 0.46), CornerRadius::same(2), thin, StrokeKind::Inside);
            }
        }
        Icon::Group | Icon::Ungroup => {
            painter.rect_stroke(r(0.10, 0.10, 0.80, 0.80), CornerRadius::same(2), thin, StrokeKind::Inside);
            painter.rect_stroke(r(0.22, 0.22, 0.25, 0.25), CornerRadius::same(1), stroke, StrokeKind::Inside);
            painter.rect_stroke(r(0.53, 0.53, 0.25, 0.25), CornerRadius::same(1), stroke, StrokeKind::Inside);
            if icon == Icon::Ungroup {
                line((0.30, 0.82), (0.82, 0.30), thin);
            }
        }
        Icon::Bold => {
            painter.text(p(0.50, 0.50), Align2::CENTER_CENTER, "B", FontId::proportional(rect.height() * 0.72), color);
        }
        Icon::Italic => {
            painter.text(p(0.50, 0.50), Align2::CENTER_CENTER, "I", FontId::proportional(rect.height() * 0.72), color);
        }
        Icon::Underline => {
            painter.text(p(0.50, 0.40), Align2::CENTER_CENTER, "U", FontId::proportional(rect.height() * 0.66), color);
            line((0.26, 0.84), (0.74, 0.84), thin);
        }
        Icon::Settings => {
            circle(0.50, 0.50, 0.24, stroke);
            circle(0.50, 0.50, 0.09, stroke);
            for i in 0..8 {
                let angle = i as f32 * std::f32::consts::TAU / 8.0;
                let a = (0.50 + angle.cos() * 0.32, 0.50 + angle.sin() * 0.32);
                let b = (0.50 + angle.cos() * 0.44, 0.50 + angle.sin() * 0.44);
                line(a, b, thin);
            }
        }
        Icon::Refresh => {
            painter.add(Shape::line(
                vec![p(0.20, 0.50), p(0.28, 0.28), p(0.50, 0.18), p(0.72, 0.28), p(0.80, 0.50)],
                stroke,
            ));
            tri((0.80, 0.50), (0.72, 0.40), (0.86, 0.38), color);
            painter.add(Shape::line(
                vec![p(0.80, 0.56), p(0.72, 0.76), p(0.50, 0.86), p(0.28, 0.76), p(0.20, 0.56)],
                stroke,
            ));
        }
        Icon::Warning => {
            tri((0.50, 0.14), (0.90, 0.84), (0.10, 0.84), Color32::TRANSPARENT);
            line((0.50, 0.36), (0.50, 0.62), stroke);
            dot(0.50, 0.74, 0.04, color);
        }
        Icon::PanelLeft | Icon::PanelRight => {
            painter.rect_stroke(r(0.12, 0.18, 0.76, 0.64), CornerRadius::same(2), stroke, StrokeKind::Inside);
            let x = if icon == Icon::PanelLeft { 0.16 } else { 0.62 };
            line((x, 0.18), (x, 0.82), thin);
            painter.rect_filled(r(x, 0.18, 0.26, 0.64), 0.0, Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 30));
        }
    }
}
