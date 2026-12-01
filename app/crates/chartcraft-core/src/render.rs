//! SVG and PNG rendering.
//!
//! The canvas draws with egui for speed, while exports go through this module.
//! Both use the same shape outlines from [`crate::geometry`], so exported boards
//! keep the layout and styling of the editor.

use crate::color;
use crate::geometry::{
    self, PartGeom, PartRole, RoutePath, ShapeGeometry,
};
use crate::model::{
    Connector, Document, Endpoint, Fill, Node, NodeKind, Page, Point, Rect, Style,
};

const FONT_REGULAR: &[u8] = include_bytes!("../../../assets/fonts/NotoSans-Regular.ttf");
const FONT_MEDIUM: &[u8] = include_bytes!("../../../assets/fonts/NotoSans-Medium.ttf");
const FONT_SEMIBOLD: &[u8] = include_bytes!("../../../assets/fonts/NotoSans-SemiBold.ttf");
const FONT_BOLD: &[u8] = include_bytes!("../../../assets/fonts/NotoSans-Bold.ttf");
const FONT_ITALIC: &[u8] = include_bytes!("../../../assets/fonts/NotoSans-Italic.ttf");

#[derive(Clone, Debug)]
pub struct ExportOptions {
    pub page: usize,
    pub padding: f64,
    pub scale: f64,
    pub background: bool,
}

impl Default for ExportOptions {
    fn default() -> Self {
        Self {
            page: 0,
            padding: 48.0,
            scale: 2.0,
            background: true,
        }
    }
}

pub fn page_bounds(page: &Page, padding: f64) -> Rect {
    let mut rect: Option<Rect> = None;
    for node in page.visible_nodes() {
        let b = node.rotated_bounds();
        rect = Some(rect.map(|r| r.union(b)).unwrap_or(b));
    }
    for conn in &page.connectors {
        if conn.hidden {
            continue;
        }
        let route = geometry::connector_route(page, conn);
        for p in route.sample(16) {
            let b = Rect::new(p.x, p.y, 0.0, 0.0);
            rect = Some(rect.map(|r| r.union(b)).unwrap_or(b));
        }
    }
    match rect {
        Some(r) if r.w > 0.5 || r.h > 0.5 => r.expand(padding),
        _ => Rect::new(0.0, 0.0, 960.0, 640.0),
    }
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn fmt(n: f64) -> String {
    if (n - n.round()).abs() < 0.001 {
        format!("{}", n.round() as i64)
    } else {
        format!("{n:.2}")
    }
}

fn dash_array(dash: crate::model::DashStyle, width: f64) -> String {
    match dash {
        crate::model::DashStyle::Solid => "none".into(),
        crate::model::DashStyle::Dashed => format!("{},{}", fmt(width * 4.0), fmt(width * 3.0)),
        crate::model::DashStyle::Dotted => format!("{},{}", fmt(width * 0.1), fmt(width * 2.5)),
    }
}

fn svg_paint_defs(id: &str, fill: &Fill) -> Option<String> {
    match fill {
        Fill::Gradient { from, to, angle } => {
            let a = angle.to_radians();
            let x1 = 0.5 - a.cos() * 0.5;
            let y1 = 0.5 - a.sin() * 0.5;
            let x2 = 0.5 + a.cos() * 0.5;
            let y2 = 0.5 + a.sin() * 0.5;
            Some(format!(
                r##"<linearGradient id="fill-{id}" x1="{}" y1="{}" x2="{}" y2="{}"><stop offset="0" stop-color="{}"/><stop offset="1" stop-color="{}"/></linearGradient>"##,
                fmt(x1), fmt(y1), fmt(x2), fmt(y2), esc(from), esc(to)
            ))
        }
        _ => None,
    }
}

fn fill_attr(id: &str, fill: &Fill) -> String {
    match fill {
        Fill::None => "none".into(),
        Fill::Solid { color } => esc(color),
        Fill::Gradient { .. } => format!("url(#fill-{id})"),
    }
}

fn wrap_text(text: &str, max_width: f64, font_size: f64) -> Vec<String> {
    if max_width <= 2.0 {
        return text.lines().map(|s| s.to_string()).collect();
    }
    let approx_char = (font_size * 0.53).max(1.0);
    let max_chars = (max_width / approx_char).floor().max(2.0) as usize;
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        if paragraph.is_empty() {
            lines.push(String::new());
            continue;
        }
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let candidate = if line.is_empty() {
                word.to_string()
            } else {
                format!("{line} {word}")
            };
            if candidate.chars().count() > max_chars && !line.is_empty() {
                lines.push(line);
                line = word.to_string();
            } else {
                line = candidate;
            }
        }
        if !line.is_empty() {
            lines.push(line);
        }
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn text_svg(style: &Style, text: &str, rect: Rect, anchor: &str, valign_override: Option<&str>, color_override: Option<&str>) -> String {
    if text.trim().is_empty() || rect.w <= 1.0 {
        return String::new();
    }
    let fsize = style.font_size.max(4.0);
    let lh = fsize * style.line_height.max(1.0);
    let lines = wrap_text(text, rect.w, fsize);
    let total = lh * lines.len() as f64;
    let start_center = match valign_override.unwrap_or(match style.valign {
        crate::model::VAlign::Top => "top",
        crate::model::VAlign::Middle => "middle",
        crate::model::VAlign::Bottom => "bottom",
    }) {
        "top" => rect.y + lh / 2.0,
        "bottom" => rect.bottom() - total + lh / 2.0,
        _ => rect.y + (rect.h - total) / 2.0 + lh / 2.0,
    };
    let x = match anchor {
        "start" => rect.x,
        "end" => rect.right(),
        _ => rect.center().x,
    };
    let weight = if style.bold { "600" } else { "400" };
    let italic = if style.italic { "italic" } else { "normal" };
    let decoration = if style.underline {
        " text-decoration=\"underline\""
    } else {
        ""
    };
    let fill = color_override.unwrap_or(&style.text_color);
    let mut out = format!(
        r##"<text x="{}" y="{}" font-family="{}" font-size="{}" font-weight="{}" font-style="{}" fill="{}" text-anchor="{}" dominant-baseline="middle"{} xml:space="preserve">"##,
        fmt(x),
        fmt(start_center),
        esc(&style.font_family),
        fmt(fsize),
        weight,
        italic,
        esc(fill),
        anchor,
        decoration
    );
    for (i, line) in lines.iter().enumerate() {
        if i > 0 {
            out.push_str(&format!(r##"<tspan x="{}" dy="{}">"##, fmt(x), fmt(lh)));
        } else {
            out.push_str("<tspan>");
        }
        out.push_str(&esc(line));
        out.push_str("</tspan>");
    }
    out.push_str("</text>");
    out
}

fn part_svg(id: &str, style: &Style, fill: &Fill, part: &geometry::ShapePart) -> String {
    let (fill_value, stroke_value, width, dash) = match part.role {
        PartRole::Main => (
            fill_attr(id, fill),
            style.stroke.clone(),
            style.stroke_width,
            dash_array(style.stroke_dash, style.stroke_width.max(1.0)),
        ),
        PartRole::Detail => (
            "none".to_string(),
            style.stroke.clone(),
            style.stroke_width,
            dash_array(style.stroke_dash, style.stroke_width.max(1.0)),
        ),
        PartRole::FillOnly => (fill_attr(id, fill), "none".to_string(), 0.0, "none".into()),
        PartRole::Tint => (
            color::mix_hex(&style.stroke, "#ffffff", 0.9),
            "none".to_string(),
            0.0,
            "none".into(),
        ),
        PartRole::Accent => (esc(&style.stroke), "none".to_string(), 0.0, "none".into()),
        PartRole::Translucent => (
            color::with_alpha(&fill.primary(), 0.34),
            "none".to_string(),
            0.0,
            "none".into(),
        ),
    };
    let attrs = format!(
        r##"fill="{}" stroke="{}" stroke-width="{}" stroke-dasharray="{}" stroke-linecap="round" stroke-linejoin="round""##,
        fill_value,
        esc(&stroke_value),
        fmt(width),
        dash
    );
    match &part.geom {
        PartGeom::Rect { rect, radius } => format!(
            r##"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" {} />"##,
            fmt(rect.x),
            fmt(rect.y),
            fmt(rect.w),
            fmt(rect.h),
            fmt(radius.min(rect.w.min(rect.h) / 2.0)),
            attrs
        ),
        PartGeom::Ellipse { rect } => format!(
            r##"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" {} />"##,
            fmt(rect.center().x),
            fmt(rect.center().y),
            fmt(rect.w / 2.0),
            fmt(rect.h / 2.0),
            attrs
        ),
        PartGeom::Polygon { points } => {
            let pts = points
                .iter()
                .map(|p| format!("{},{}", fmt(p.x), fmt(p.y)))
                .collect::<Vec<_>>()
                .join(" ");
            format!(r##"<polygon points="{}" {} />"##, pts, attrs)
        }
        PartGeom::Polyline { points } => {
            let pts = points
                .iter()
                .map(|p| format!("{},{}", fmt(p.x), fmt(p.y)))
                .collect::<Vec<_>>()
                .join(" ");
            format!(r##"<polyline points="{}" {} />"##, pts, attrs)
        }
    }
}

fn shape_svg(node: &Node, page: &Page, defs: &mut String) -> String {
    let geom = geometry::shape_geometry(
        node.shape_kind().unwrap_or("rectangle"),
        node.rect(),
        &node.style,
    );
    if let Some(def) = svg_paint_defs(&node.id, &node.style.fill) {
        defs.push_str(&def);
    }
    let mut body = String::new();
    for part in &geom.parts {
        body.push_str(&part_svg(&node.id, &node.style, &node.style.fill, part));
    }

    // Text inside the shape.
    if let (Some(tr), false) = (geom.text_rect, node.text.trim().is_empty()) {
        let anchor = match node.style.align {
            crate::model::TextAlign::Left => "start",
            crate::model::TextAlign::Center => "middle",
            crate::model::TextAlign::Right => "end",
        };
        body.push_str(&text_svg(&node.style, &node.text, tr, anchor, None, None));
    }

    let transform = if node.rotation.abs() > 0.01 {
        format!(
            r##" transform="rotate({} {} {})""##,
            fmt(node.rotation),
            fmt(node.center().x),
            fmt(node.center().y)
        )
    } else {
        String::new()
    };
    let filter = if node.style.shadow {
        r##" filter="url(#shadow)""##
    } else {
        ""
    };
    let opacity = if node.style.opacity < 0.999 {
        format!(r##" opacity="{}""##, fmt(node.style.opacity))
    } else {
        String::new()
    };
    let _ = page;
    format!(r##"<g{transform}{filter}{opacity}>{body}</g>"##)
}

fn node_svg(node: &Node, page: &Page, defs: &mut String) -> String {
    match &node.kind {
        NodeKind::Shape { .. } | NodeKind::Sticky => shape_svg(node, page, defs),
        NodeKind::Frame => {
            let geom = geometry::shape_geometry("frame", node.rect(), &node.style);
            let mut body = String::new();
            for part in &geom.parts {
                body.push_str(&part_svg(&node.id, &node.style, &node.style.fill, part));
            }
            // Frame labels sit just above the top-left corner.
            if !node.text.trim().is_empty() {
                let label_rect = Rect::new(node.x + 4.0, node.y - node.style.font_size - 8.0, node.w - 8.0, node.style.font_size + 6.0);
                body.push_str(&text_svg(&node.style, &node.text, label_rect, "start", Some("bottom"), None));
            }
            format!(r##"<g>{body}</g>"##)
        }
        NodeKind::Text => {
            let anchor = match node.style.align {
                crate::model::TextAlign::Left => "start",
                crate::model::TextAlign::Center => "middle",
                crate::model::TextAlign::Right => "end",
            };
            let body = text_svg(&node.style, &node.text, node.rect(), anchor, None, None);
            format!(r##"<g>{body}</g>"##)
        }
        NodeKind::Image { data, .. } => {
            if data.is_empty() {
                return String::new();
            }
            let href = if data.starts_with("data:") {
                data.clone()
            } else {
                format!("data:image/png;base64,{data}")
            };
            format!(
                r##"<image x="{}" y="{}" width="{}" height="{}" preserveAspectRatio="xMidYMid meet" href="{}" />"##,
                fmt(node.x), fmt(node.y), fmt(node.w), fmt(node.h), esc(&href)
            )
        }
        NodeKind::Freehand { points, pen_width } => {
            if points.len() < 2 {
                return String::new();
            }
            let pts = points
                .iter()
                .map(|[px, py]| {
                    format!(
                        "{},{}",
                        fmt(node.x + px * node.w),
                        fmt(node.y + py * node.h)
                    )
                })
                .collect::<Vec<_>>()
                .join(" ");
            format!(
                r##"<polyline points="{}" fill="none" stroke="{}" stroke-width="{}" stroke-linecap="round" stroke-linejoin="round" />"##,
                pts,
                esc(&node.style.stroke),
                fmt(*pen_width)
            )
        }
    }
}

fn connector_svg(page: &Page, conn: &Connector) -> String {
    let route = geometry::connector_route(page, conn);
    let dash = dash_array(conn.dash, conn.stroke_width.max(1.0));
    let mut body = String::new();
    match &route {
        RoutePath::Polyline(points) => {
            let pts = points
                .iter()
                .map(|p| format!("{},{}", fmt(p.x), fmt(p.y)))
                .collect::<Vec<_>>()
                .join(" ");
            body.push_str(&format!(
                r##"<polyline points="{}" fill="none" stroke="{}" stroke-width="{}" stroke-dasharray="{}" stroke-linecap="round" stroke-linejoin="round"/>"##,
                pts,
                esc(&conn.stroke),
                fmt(conn.stroke_width),
                dash
            ));
        }
        RoutePath::Cubic(c) => {
            body.push_str(&format!(
                r##"<path d="M {} {} C {} {} {} {} {} {}" fill="none" stroke="{}" stroke-width="{}" stroke-dasharray="{}" stroke-linecap="round"/>"##,
                fmt(c[0].x), fmt(c[0].y),
                fmt(c[1].x), fmt(c[1].y),
                fmt(c[2].x), fmt(c[2].y),
                fmt(c[3].x), fmt(c[3].y),
                esc(&conn.stroke),
                fmt(conn.stroke_width),
                dash
            ));
        }
    }

    let start_dir = route.direction_at_start();
    let end_dir = route.direction_at_end();
    let start = route.start();
    let end = route.end();
    body.push_str(&arrow_svg(conn, conn.start_arrow, start, start_dir, true));
    body.push_str(&arrow_svg(conn, conn.end_arrow, end, end_dir, false));

    if !conn.label.trim().is_empty() {
        let mid = route.label_position();
        let fs = 11.0;
        let lines = wrap_text(&conn.label, 180.0, fs);
        let w = lines
            .iter()
            .map(|l| l.chars().count() as f64 * fs * 0.54)
            .fold(0.0, f64::max)
            + 14.0;
        let h = lines.len() as f64 * fs * 1.25 + 6.0;
        body.push_str(&format!(
            r##"<rect x="{}" y="{}" width="{}" height="{}" rx="4" fill="#ffffff" fill-opacity="0.92" stroke="{}" stroke-width="0.8"/>"##,
            fmt(mid.x - w / 2.0),
            fmt(mid.y - h / 2.0),
            fmt(w),
            fmt(h),
            esc(&color::mix_hex(&conn.stroke, "#ffffff", 0.72))
        ));
        for (i, line) in lines.iter().enumerate() {
            let y = mid.y - h / 2.0 + 3.0 + fs * 0.8 + i as f64 * fs * 1.25;
            body.push_str(&format!(
                r##"<text x="{}" y="{}" font-family="Noto Sans" font-size="{}" fill="{}" text-anchor="middle">{}</text>"##,
                fmt(mid.x),
                fmt(y),
                fmt(fs),
                esc(&conn.stroke),
                esc(line)
            ));
        }
    }
    format!(r##"<g>{body}</g>"##)
}

fn arrow_svg(conn: &Connector, arrow: crate::model::Arrow, tip: Point, dir: Point, start: bool) -> String {
    use crate::model::Arrow;
    let size = (conn.stroke_width * 7.0).max(7.0);
    let w = (conn.stroke_width * 4.5).max(5.0);
    match arrow {
        Arrow::None => String::new(),
        Arrow::Triangle => {
            let pts = geometry::arrow_polygon(tip, dir, size, w * 2.0);
            polygon_svg(&pts, &conn.stroke)
        }
        Arrow::Open => {
            let d = dir.normalized();
            let back = tip.sub(d.scale(size));
            let n = Point::new(-d.y, d.x).scale(w);
            format!(
                r##"<polyline points="{},{} {},{} {},{}" fill="none" stroke="{}" stroke-width="{}" stroke-linecap="round" stroke-linejoin="round"/>"##,
                fmt(tip.x),
                fmt(tip.y),
                fmt(back.x + n.x),
                fmt(back.y + n.y),
                fmt(back.x - n.x),
                fmt(back.y - n.y),
                esc(&conn.stroke),
                fmt(conn.stroke_width)
            )
        }
        Arrow::Diamond => {
            let pts = geometry::diamond_polygon(tip, dir, size * 1.4, w * 2.0);
            polygon_svg(&pts, &conn.stroke)
        }
        Arrow::Circle => {
            let (c, r) = geometry::circle_arrow(tip, dir, size * 0.7);
            format!(
                r##"<circle cx="{}" cy="{}" r="{}" fill="{}" />"##,
                fmt(c.x),
                fmt(c.y),
                fmt(r),
                esc(&conn.stroke)
            )
        }
    }
}

fn polygon_svg(points: &[Point], fill: &str) -> String {
    let pts = points
        .iter()
        .map(|p| format!("{},{}", fmt(p.x), fmt(p.y)))
        .collect::<Vec<_>>()
        .join(" ");
    format!(r##"<polygon points="{}" fill="{}"/>"##, pts, esc(fill))
}

pub fn render_svg(doc: &Document, options: &ExportOptions) -> Result<String, String> {
    let page = doc
        .pages
        .get(options.page)
        .or_else(|| doc.pages.first())
        .ok_or_else(|| "the board has no pages".to_string())?;
    let bounds = page_bounds(page, options.padding);
    let scale = options.scale.clamp(0.1, 8.0);
    let width = (bounds.w * scale).max(1.0);
    let height = (bounds.h * scale).max(1.0);

    let mut defs = String::new();
    defs.push_str(
        r##"<filter id="shadow" x="-20%" y="-20%" width="140%" height="150%"><feDropShadow dx="0" dy="2" stdDeviation="3" flood-color="#282c33" flood-opacity="0.18"/></filter>"##,
    );

    let mut body = String::new();
    if options.background {
        body.push_str(&format!(
            r##"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/>"##,
            fmt(bounds.x),
            fmt(bounds.y),
            fmt(bounds.w),
            fmt(bounds.h),
            esc(&page.background)
        ));
    }

    let visible_layers: Vec<&str> = page
        .layers
        .iter()
        .filter(|l| l.visible)
        .map(|l| l.id.as_str())
        .collect();
    let node_visible = |n: &Node| !n.hidden && visible_layers.iter().any(|l| *l == n.layer);

    let order = page.z_order();
    // Background groups (frames, swimlanes, containers) first, then the
    // connectors, then the content that sits on top of them.
    for id in order.iter().copied() {
        if let Some(node) = page.node(id) {
            if node_visible(node) && node.is_container() {
                body.push_str(&node_svg(node, page, &mut defs));
            }
        }
    }
    for conn in &page.connectors {
        if conn.hidden || !visible_layers.iter().any(|l| *l == conn.layer) {
            continue;
        }
        body.push_str(&connector_svg(page, conn));
    }
    for id in order.iter().copied() {
        if let Some(node) = page.node(id) {
            if node_visible(node) && !node.is_container() {
                body.push_str(&node_svg(node, page, &mut defs));
            }
        }
    }

    let svg = format!(
        r##"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{}" height="{}" viewBox="{} {} {} {}">
<title>{}</title>
<desc>{} · page {}</desc>
<defs>{}</defs>
{}
</svg>"##,
        fmt(width),
        fmt(height),
        fmt(bounds.x),
        fmt(bounds.y),
        fmt(bounds.w),
        fmt(bounds.h),
        esc(&doc.title),
        esc(&doc.title),
        esc(&page.name),
        defs,
        body
    );
    Ok(svg)
}

pub fn render_png(doc: &Document, options: &ExportOptions) -> Result<Vec<u8>, String> {
    let page = doc
        .pages
        .get(options.page)
        .or_else(|| doc.pages.first())
        .ok_or_else(|| "the board has no pages".to_string())?;
    let bounds = page_bounds(page, options.padding);
    let scale = options.scale.clamp(0.1, 8.0);
    let mut px_w = (bounds.w * scale).round().max(1.0) as u32;
    let mut px_h = (bounds.h * scale).round().max(1.0) as u32;
    let max_dim = 16_384u32;
    if px_w > max_dim || px_h > max_dim {
        let f = (max_dim as f64 / px_w.max(px_h) as f64).min(1.0);
        px_w = ((px_w as f64) * f).max(1.0) as u32;
        px_h = ((px_h as f64) * f).max(1.0) as u32;
    }

    let mut opts = resvg::usvg::Options::default();
    opts.font_family = "Noto Sans".to_string();
    opts.font_size = 14.0;
    {
        let db = opts.fontdb_mut();
        db.load_font_data(FONT_REGULAR.to_vec());
        db.load_font_data(FONT_MEDIUM.to_vec());
        db.load_font_data(FONT_SEMIBOLD.to_vec());
        db.load_font_data(FONT_BOLD.to_vec());
        db.load_font_data(FONT_ITALIC.to_vec());
    }
    // Render the SVG at its natural export size; we use a viewBox transform below.
    let mut svg_options = options.clone();
    svg_options.page = options.page;
    svg_options.padding = options.padding;
    svg_options.scale = scale;
    let svg = render_svg(doc, &svg_options)?;
    let tree = resvg::usvg::Tree::from_str(&svg, &opts)
        .map_err(|e| format!("could not render board: {e}"))?;

    let mut pixmap = tiny_skia::Pixmap::new(px_w, px_h)
        .ok_or_else(|| "export image is too large".to_string())?;
    let size = tree.size();
    let sx = px_w as f32 / size.width();
    let sy = px_h as f32 / size.height();
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(sx, sy),
        &mut pixmap.as_mut(),
    );
    let mut out = Vec::new();
    let encoder = image::codecs::png::PngEncoder::new(&mut out);
    image::ImageEncoder::write_image(
        encoder,
        pixmap.data(),
        px_w,
        px_h,
        image::ExtendedColorType::Rgba8,
    )
    .map_err(|e| format!("could not encode PNG: {e}"))?;
    Ok(out)
}

pub fn export_file(
    doc: &Document,
    path: &std::path::Path,
    format: &str,
    options: &ExportOptions,
) -> Result<(), String> {
    match format.to_ascii_lowercase().as_str() {
        "svg" => {
            let svg = render_svg(doc, options)?;
            if let Some(parent) = path.parent() {
                if !parent.as_os_str().is_empty() {
                    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(path, svg).map_err(|e| e.to_string())
        }
        "png" => {
            let png = render_png(doc, options)?;
            if let Some(parent) = path.parent() {
                if !parent.as_os_str().is_empty() {
                    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(path, png).map_err(|e| e.to_string())
        }
        other => Err(format!("unsupported export format '{other}' (use png or svg)")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn database_svg(stroke_width: f64, dash: &str) -> String {
        let mut doc = Document::new("Line weight test");
        crate::commands::execute(
            &mut doc,
            "shape.add",
            &serde_json::json!({
                "id": "db",
                "kind": "database",
                "x": 40.0,
                "y": 40.0,
                "w": 160.0,
                "h": 200.0,
                "text": "Data",
                "fill": "#ffffff",
                "stroke": "#20242b",
                "stroke_width": stroke_width,
                "stroke_dash": dash
            }),
        )
        .expect("add database");
        render_svg(&doc, &ExportOptions::default()).expect("render svg")
    }

    fn attribute_values<'a>(svg: &'a str, name: &str) -> Vec<&'a str> {
        let prefix = format!("{name}=\"");
        svg.match_indices(&prefix)
            .map(|(start, _)| {
                let rest = &svg[start + prefix.len()..];
                rest.split('"').next().unwrap_or_default()
            })
            .collect()
    }

    #[test]
    fn every_database_stroke_uses_the_authored_weight() {
        let svg = database_svg(5.0, "solid");
        let widths: Vec<&str> = attribute_values(&svg, "stroke-width")
            .into_iter()
            .filter(|width| *width != "0")
            .collect();
        assert_eq!(widths.len(), 2, "the cap and the side/bottom outline are stroked");
        assert!(
            widths.iter().all(|width| *width == "5"),
            "all database strokes should be 5 px, got {widths:?}"
        );
    }

    #[test]
    fn every_database_stroke_uses_the_authored_dash_style() {
        let svg = database_svg(5.0, "dashed");
        let dashes: Vec<&str> = attribute_values(&svg, "stroke-dasharray")
            .into_iter()
            .filter(|dash| *dash != "none")
            .collect();
        assert_eq!(dashes.len(), 2, "the cap and the side/bottom outline are stroked");
        assert!(
            dashes.iter().all(|dash| *dash == "20,15"),
            "all database strokes should be dashed, got {dashes:?}"
        );
    }
}
