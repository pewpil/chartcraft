//! Extra shape geometry for the additional shape libraries.
//!
//! [`crate::geometry::shape_geometry`] covers the original shape table. This
//! module supplies the visual vocabulary for the BPMN, DFDR, enterprise,
//! cloud, journey, swimlane, planning, strategy, sequence, C4, rack, UI and
//! floor-plan entries declared in `shapes_extra.rs`.
//!
//! The public entry point is [`shape_geometry_extra`]. It returns `None` for
//! every kind that the original geometry already handles, so a caller can try
//! this module first (or last) without changing existing shapes. Unlisted
//! kinds get a conservative family fallback, or a plain rectangle when they
//! have no recognised prefix. The helper methods on [`ShapeGeometry`] are
//! private, so this file builds the public [`ShapePart`] values directly with
//! a small set of local helpers.

use crate::geometry::{PartGeom, PartRole, ShapeGeometry, ShapePart};
use crate::model::{Point, Rect, Style};

// ---------------------------------------------------------------------------
// Local geometry helpers
// ---------------------------------------------------------------------------

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y)
}

fn part(g: &mut ShapeGeometry, role: PartRole, geom: PartGeom) {
    g.parts.push(ShapePart { role, geom });
}

fn rect_part(g: &mut ShapeGeometry, role: PartRole, rect: Rect, radius: f64) {
    part(
        g,
        role,
        PartGeom::Rect {
            rect,
            radius: radius.max(0.0).min(rect.w.min(rect.h) / 2.0),
        },
    );
}

fn ellipse_part(g: &mut ShapeGeometry, role: PartRole, rect: Rect) {
    part(g, role, PartGeom::Ellipse { rect });
}

fn polygon_part(g: &mut ShapeGeometry, role: PartRole, points: Vec<Point>) {
    if points.len() >= 3 {
        part(g, role, PartGeom::Polygon { points });
    }
}

fn polyline_part(g: &mut ShapeGeometry, role: PartRole, points: Vec<Point>) {
    if points.len() >= 2 {
        part(g, role, PartGeom::Polyline { points });
    }
}

fn line_part(g: &mut ShapeGeometry, role: PartRole, a: Point, b: Point) {
    polyline_part(g, role, vec![a, b]);
}

fn norm_points(r: Rect, pts: &[(f64, f64)]) -> Vec<Point> {
    pts.iter()
        .map(|(x, y)| p(r.x + r.w * x, r.y + r.h * y))
        .collect()
}

fn arc_points(
    center: Point,
    rx: f64,
    ry: f64,
    start: f64,
    end: f64,
    count: usize,
) -> Vec<Point> {
    (0..=count)
        .map(|i| {
            let t = start + (end - start) * i as f64 / count.max(1) as f64;
            p(center.x + rx * t.cos(), center.y + ry * t.sin())
        })
        .collect()
}

fn circle_rect(r: Rect) -> Rect {
    let d = r.w.min(r.h).max(0.0);
    Rect::new(
        r.center().x - d / 2.0,
        r.center().y - d / 2.0,
        d,
        d,
    )
}

fn pad_rect(r: Rect, amount: f64) -> Rect {
    let amount = amount.max(0.0);
    let px = amount.min((r.w / 2.0).max(0.0));
    let py = amount.min((r.h / 2.0).max(0.0));
    Rect::new(
        r.x + px,
        r.y + py,
        (r.w - px * 2.0).max(0.0),
        (r.h - py * 2.0).max(0.0),
    )
}

fn inset_rect(r: Rect, amount: f64) -> Rect {
    pad_rect(r, amount)
}

/// A text area with separate top and bottom margins.
fn text_region(r: Rect, top: f64, bottom: f64, pad: f64) -> Rect {
    let top = top.clamp(0.0, r.h);
    let bottom = bottom.clamp(0.0, (r.h - top).max(0.0));
    pad_rect(
        Rect::new(r.x, r.y + top, r.w, (r.h - top - bottom).max(0.0)),
        pad,
    )
}

fn text_below_header(r: Rect, header: f64, pad: f64) -> Rect {
    text_region(r, header, 8.0, pad)
}

fn clamp_rect(inner: Rect, outer: Rect) -> Rect {
    let x = inner.x.clamp(outer.x, outer.right());
    let y = inner.y.clamp(outer.y, outer.bottom());
    let right = inner.right().clamp(outer.x, outer.right());
    let bottom = inner.bottom().clamp(outer.y, outer.bottom());
    Rect::new(x, y, (right - x).max(0.0), (bottom - y).max(0.0))
}

/// A corner radius that respects the style but keeps a sensible minimum for
/// cards and controls. `base` is used when the document style has no radius.
fn radius(style: &Style, r: Rect, base: f64, cap: f64) -> f64 {
    style
        .radius
        .max(base)
        .min(cap)
        .min(r.w.min(r.h) / 2.0)
        .max(0.0)
}

fn arrow_head(tip: Point, dir: Point, length: f64, width: f64) -> Vec<Point> {
    let d = dir.normalized();
    let back = tip.sub(d.scale(length.max(0.0)));
    let n = p(-d.y, d.x).scale(width.max(0.0) / 2.0);
    vec![tip, back.add(n), back.sub(n)]
}

fn arrow_line(g: &mut ShapeGeometry, from: Point, to: Point, filled: bool) {
    line_part(g, PartRole::Detail, from, to);
    let dir = to.sub(from).normalized();
    if filled {
        polygon_part(g, PartRole::Accent, arrow_head(to, dir, 10.0, 7.0));
    } else {
        let back = to.sub(dir.scale(9.0));
        let n = p(-dir.y, dir.x).scale(3.5);
        polyline_part(
            g,
            PartRole::Detail,
            vec![back.add(n), to, back.sub(n)],
        );
    }
}

fn dashed_horizontal(g: &mut ShapeGeometry, x1: f64, x2: f64, y: f64) {
    let dash = 7.0;
    let gap = 5.0;
    let mut x = x1.min(x2);
    let end = x1.max(x2);
    while x < end {
        let next = (x + dash).min(end);
        line_part(g, PartRole::Detail, p(x, y), p(next, y));
        x += dash + gap;
    }
}

fn dashed_vertical(g: &mut ShapeGeometry, x: f64, y1: f64, y2: f64) {
    let dash = 8.0;
    let gap = 6.0;
    let mut y = y1.min(y2);
    let end = y1.max(y2);
    while y < end {
        let next = (y + dash).min(end);
        line_part(g, PartRole::Detail, p(x, y), p(x, next));
        y += dash + gap;
    }
}

fn tint_header(g: &mut ShapeGeometry, r: Rect, height: f64) -> f64 {
    let h = height.clamp(0.0, r.h);
    if h > 0.0 {
        rect_part(g, PartRole::Tint, Rect::new(r.x, r.y, r.w, h), 0.0);
        line_part(
            g,
            PartRole::Detail,
            p(r.x, r.y + h),
            p(r.right(), r.y + h),
        );
    }
    h
}

fn warning_triangle(g: &mut ShapeGeometry, center: Point, size: f64) {
    let s = size.max(4.0);
    polygon_part(
        g,
        PartRole::Detail,
        vec![
            p(center.x, center.y - s),
            p(center.x + s * 0.95, center.y + s * 0.8),
            p(center.x - s * 0.95, center.y + s * 0.8),
        ],
    );
    line_part(
        g,
        PartRole::Detail,
        p(center.x, center.y - s * 0.35),
        p(center.x, center.y + s * 0.25),
    );
}

fn chevron(g: &mut ShapeGeometry, center: Point, size: f64, role: PartRole) {
    polyline_part(
        g,
        role,
        vec![
            p(center.x - size, center.y - size),
            p(center.x, center.y),
            p(center.x - size, center.y + size),
        ],
    );
}

#[derive(Clone, Copy)]
enum Icon {
    Grid,
    Window,
    Gear,
    Bars,
    Node,
    Bolt,
    Globe,
    Queue,
    Arrow,
    Stack,
}

fn draw_header_icon(g: &mut ShapeGeometry, r: Rect, header: f64, icon: Icon) {
    if header < 10.0 {
        return;
    }
    let d = (header * 0.38).min(14.0).max(5.0);
    let cx = r.x + 10.0 + d / 2.0;
    let cy = r.y + header / 2.0;
    match icon {
        Icon::Grid => {
            let q = d * 0.32;
            for (dx, dy) in [(-q, -q), (q, -q), (-q, q), (q, q)] {
                ellipse_part(
                    g,
                    PartRole::Accent,
                    Rect::new(cx + dx - q * 0.7, cy + dy - q * 0.7, q * 1.4, q * 1.4),
                );
            }
        }
        Icon::Window => {
            rect_part(
                g,
                PartRole::Detail,
                Rect::new(cx - d, cy - d * 0.7, d * 2.0, d * 1.4),
                2.0,
            );
            line_part(
                g,
                PartRole::Detail,
                p(cx - d, cy - d * 0.2),
                p(cx + d, cy - d * 0.2),
            );
            for i in 0..3 {
                ellipse_part(
                    g,
                    PartRole::Accent,
                    Rect::new(cx - d + 2.0 + i as f64 * 3.0, cy - d * 0.6, 2.0, 2.0),
                );
            }
        }
        Icon::Gear => {
            ellipse_part(
                g,
                PartRole::Detail,
                Rect::new(cx - d * 0.55, cy - d * 0.55, d * 1.1, d * 1.1),
            );
            for i in 0..4 {
                let a = std::f64::consts::FRAC_PI_4 + i as f64 * std::f64::consts::FRAC_PI_2;
                let inner = p(cx + a.cos() * d * 0.62, cy + a.sin() * d * 0.62);
                let outer = p(cx + a.cos() * d, cy + a.sin() * d);
                line_part(g, PartRole::Detail, inner, outer);
            }
        }
        Icon::Bars => {
            for i in 0..3 {
                let y = cy - d * 0.55 + i as f64 * d * 0.55;
                line_part(
                    g,
                    PartRole::Detail,
                    p(cx - d, y),
                    p(cx + d * (0.35 + i as f64 * 0.25), y),
                );
            }
        }
        Icon::Node => {
            rect_part(
                g,
                PartRole::Detail,
                Rect::new(cx - d * 0.75, cy - d * 0.6, d * 1.5, d * 1.2),
                2.0,
            );
            for i in 0..2 {
                line_part(
                    g,
                    PartRole::Detail,
                    p(cx - d * 0.45, cy - d * 0.2 + i as f64 * d * 0.4),
                    p(cx + d * 0.45, cy - d * 0.2 + i as f64 * d * 0.4),
                );
            }
            ellipse_part(
                g,
                PartRole::Accent,
                Rect::new(cx - d * 0.8, cy - d * 0.75, 2.5, 2.5),
            );
        }
        Icon::Bolt => {
            polygon_part(
                g,
                PartRole::Detail,
                vec![
                    p(cx - d * 0.15, cy - d),
                    p(cx - d * 0.65, cy + d * 0.05),
                    p(cx - d * 0.08, cy + d * 0.05),
                    p(cx - d * 0.35, cy + d),
                    p(cx + d * 0.7, cy - d * 0.25),
                    p(cx + d * 0.12, cy - d * 0.25),
                ],
            );
        }
        Icon::Globe => {
            ellipse_part(
                g,
                PartRole::Detail,
                Rect::new(cx - d, cy - d * 0.75, d * 2.0, d * 1.5),
            );
            line_part(
                g,
                PartRole::Detail,
                p(cx - d, cy),
                p(cx + d, cy),
            );
            line_part(
                g,
                PartRole::Detail,
                p(cx, cy - d * 0.75),
                p(cx, cy + d * 0.75),
            );
        }
        Icon::Queue => {
            for i in 0..3 {
                let x = cx - d * 0.75 + i as f64 * d * 0.65;
                line_part(
                    g,
                    PartRole::Detail,
                    p(x, cy - d * 0.65),
                    p(x, cy + d * 0.65),
                );
            }
            chevron(
                g,
                p(cx + d * 0.9, cy),
                d * 0.35,
                PartRole::Detail,
            );
        }
        Icon::Arrow => {
            line_part(
                g,
                PartRole::Detail,
                p(cx - d, cy),
                p(cx + d * 0.6, cy),
            );
            polygon_part(
                g,
                PartRole::Accent,
                arrow_head(p(cx + d, cy), p(1.0, 0.0), d * 0.8, d * 0.7),
            );
        }
        Icon::Stack => {
            for i in 0..3 {
                let y = cy - d * 0.55 + i as f64 * d * 0.5;
                rect_part(
                    g,
                    PartRole::Detail,
                    Rect::new(cx - d * 0.8, y, d * 1.6, d * 0.35),
                    1.0,
                );
            }
        }
    }
}

/// A rounded card with a tinted header band, a small icon and body text.
fn service_card(
    g: &mut ShapeGeometry,
    r: Rect,
    style: &Style,
    header: f64,
    icon: Icon,
) -> Rect {
    let rad = radius(style, r, 10.0, 18.0);
    rect_part(g, PartRole::Main, r, rad);
    let h = tint_header(g, r, header.min(r.h * 0.55));
    draw_header_icon(g, r, h, icon);
    text_below_header(r, h, 8.0)
}

/// A data-store cylinder. Returns the usable text rectangle.
fn cylinder(g: &mut ShapeGeometry, r: Rect, style: &Style) -> Rect {
    let _ = style;
    let ry = (r.h * 0.14).min(22.0).max(0.0);
    let bottom = p(r.center().x, r.bottom() - ry);
    // Fill the body separately so its straight top edge is never stroked
    // across the smooth cap.
    let mut body = vec![p(r.x, r.y + ry), p(r.right(), r.y + ry)];
    body.extend(arc_points(
        bottom,
        r.w / 2.0,
        ry,
        0.0,
        std::f64::consts::PI,
        18,
    ));
    polygon_part(g, PartRole::FillOnly, body);
    ellipse_part(
        g,
        PartRole::Main,
        Rect::new(r.x, r.y, r.w, ry * 2.0),
    );
    let mut outline = vec![p(r.x, r.y + ry), p(r.x, r.bottom() - ry)];
    outline.extend(arc_points(
        bottom,
        r.w / 2.0,
        ry,
        std::f64::consts::PI,
        0.0,
        18,
    ));
    outline.push(p(r.right(), r.y + ry));
    polyline_part(g, PartRole::Detail, outline);
    // Two rings make the database read as a stack of discs.
    for f in [0.38, 0.62] {
        let y = r.y + r.h * f;
        let arc = arc_points(p(r.x + r.w / 2.0, y), r.w / 2.0, ry * 0.7, 0.0, std::f64::consts::PI, 14);
        polyline_part(g, PartRole::Detail, arc);
    }
    text_region(r, ry * 2.0 + 6.0, 10.0, 8.0)
}

fn shield_points(r: Rect) -> Vec<Point> {
    norm_points(
        r,
        &[
            (0.5, 0.0),
            (0.94, 0.14),
            (0.88, 0.62),
            (0.5, 1.0),
            (0.12, 0.62),
            (0.06, 0.14),
        ],
    )
}

fn spark(g: &mut ShapeGeometry, center: Point, size: f64) {
    let s = size.max(4.0);
    polygon_part(
        g,
        PartRole::Accent,
        vec![
            p(center.x, center.y - s),
            p(center.x + s * 0.24, center.y - s * 0.24),
            p(center.x + s, center.y),
            p(center.x + s * 0.24, center.y + s * 0.24),
            p(center.x, center.y + s),
            p(center.x - s * 0.24, center.y + s * 0.24),
            p(center.x - s, center.y),
            p(center.x - s * 0.24, center.y - s * 0.24),
        ],
    );
}

// ---------------------------------------------------------------------------
// Public entry point
// ---------------------------------------------------------------------------

/// Geometry for the extra shape libraries.
///
/// Returns `None` when `kind` belongs to the original shape table, so callers
/// can fall back to [`crate::geometry::shape_geometry`] without changing the
/// rendering of existing boards. Unknown kinds that share a known prefix get a
/// conservative family fallback; anything else gets a plain rectangle.
pub fn shape_geometry_extra(kind: &str, r: Rect, style: &Style) -> Option<ShapeGeometry> {
    if handled_by_core(kind) {
        return None;
    }

    let mut g = ShapeGeometry::default();
    let mut text: Option<Rect>;

    match kind {
        // -------------------------------------------------------------------
        // BPMN 2.0
        // -------------------------------------------------------------------
        "bpmn_start_event" | "bpmn_intermediate_event" | "bpmn_end_event" => {
            let c = circle_rect(r);
            ellipse_part(&mut g, PartRole::Main, c);
            match kind {
                "bpmn_start_event" => {
                    ellipse_part(&mut g, PartRole::Detail, inset_rect(c, c.w * 0.07));
                }
                "bpmn_intermediate_event" => {
                    ellipse_part(&mut g, PartRole::Detail, inset_rect(c, c.w * 0.09));
                    ellipse_part(&mut g, PartRole::Detail, inset_rect(c, c.w * 0.17));
                }
                _ => {
                    ellipse_part(&mut g, PartRole::Detail, inset_rect(c, c.w * 0.09));
                    ellipse_part(
                        &mut g,
                        PartRole::Accent,
                        Rect::new(
                            c.center().x - c.w * 0.08,
                            c.center().y - c.w * 0.08,
                            c.w * 0.16,
                            c.w * 0.16,
                        ),
                    );
                }
            }
            text = Some(text_region(c, c.h * 0.60, c.h * 0.06, 2.0));
        }
        "bpmn_task" | "bpmn_user_task" | "bpmn_service_task" | "bpmn_script_task" => {
            let rad = radius(style, r, 10.0, 16.0);
            rect_part(&mut g, PartRole::Main, r, rad);
            let d = r.w.min(r.h) * 0.20;
            let icon = Rect::new(r.x + 12.0, r.y + 10.0, d, d);
            match kind {
                "bpmn_user_task" => {
                    ellipse_part(
                        &mut g,
                        PartRole::Detail,
                        Rect::new(
                            icon.center().x - d * 0.26,
                            icon.y,
                            d * 0.52,
                            d * 0.52,
                        ),
                    );
                    polyline_part(
                        &mut g,
                        PartRole::Detail,
                        vec![
                            p(icon.x + d * 0.12, icon.bottom()),
                            p(icon.x + d * 0.20, icon.y + d * 0.62),
                            p(icon.x + d * 0.80, icon.y + d * 0.62),
                            p(icon.x + d * 0.88, icon.bottom()),
                        ],
                    );
                }
                "bpmn_service_task" => {
                    ellipse_part(
                        &mut g,
                        PartRole::Detail,
                        inset_rect(icon, d * 0.24),
                    );
                    for i in 0..4 {
                        let a = i as f64 * std::f64::consts::FRAC_PI_2;
                        line_part(
                            &mut g,
                            PartRole::Detail,
                            p(
                                icon.center().x + a.cos() * d * 0.30,
                                icon.center().y + a.sin() * d * 0.30,
                            ),
                            p(
                                icon.center().x + a.cos() * d * 0.48,
                                icon.center().y + a.sin() * d * 0.48,
                            ),
                        );
                    }
                }
                "bpmn_script_task" => {
                    let fold = d * 0.28;
                    rect_part(
                        &mut g,
                        PartRole::Detail,
                        Rect::new(icon.x, icon.y, d * 0.78, d),
                        1.0,
                    );
                    polyline_part(
                        &mut g,
                        PartRole::Detail,
                        vec![
                            p(icon.x + d * 0.78 - fold, icon.y),
                            p(icon.x + d * 0.78, icon.y + fold),
                            p(icon.x + d * 0.78 - fold, icon.y + fold),
                        ],
                    );
                }
                _ => {}
            }
            text = if kind == "bpmn_task" {
                Some(pad_rect(r, 10.0))
            } else {
                Some(text_region(r, 28.0, 8.0, 8.0))
            };
        }
        "bpmn_exclusive_gateway"
        | "bpmn_parallel_gateway"
        | "bpmn_inclusive_gateway" => {
            let c = r.center();
            polygon_part(
                &mut g,
                PartRole::Main,
                vec![
                    p(c.x, r.y),
                    p(r.right(), c.y),
                    p(c.x, r.bottom()),
                    p(r.x, c.y),
                ],
            );
            let s = r.w.min(r.h) * 0.16;
            match kind {
                "bpmn_exclusive_gateway" => {
                    line_part(
                        &mut g,
                        PartRole::Detail,
                        p(c.x - s, c.y - s),
                        p(c.x + s, c.y + s),
                    );
                    line_part(
                        &mut g,
                        PartRole::Detail,
                        p(c.x + s, c.y - s),
                        p(c.x - s, c.y + s),
                    );
                }
                "bpmn_parallel_gateway" => {
                    line_part(
                        &mut g,
                        PartRole::Detail,
                        p(c.x - s, c.y),
                        p(c.x + s, c.y),
                    );
                    line_part(
                        &mut g,
                        PartRole::Detail,
                        p(c.x, c.y - s),
                        p(c.x, c.y + s),
                    );
                }
                _ => {
                    ellipse_part(
                        &mut g,
                        PartRole::Detail,
                        Rect::new(c.x - s * 0.8, c.y - s * 0.8, s * 1.6, s * 1.6),
                    );
                }
            }
            text = Some(text_region(r, r.h * 0.58, r.h * 0.06, 2.0));
        }
        "bpmn_sequence_flow" | "bpmn_message_flow" => {
            let y = r.center().y;
            let x1 = r.x + 6.0;
            let x2 = r.right() - 12.0;
            if kind == "bpmn_message_flow" {
                dashed_horizontal(&mut g, x1, x2, y);
                ellipse_part(
                    &mut g,
                    PartRole::Detail,
                    Rect::new(x1 - 3.0, y - 3.0, 6.0, 6.0),
                );
                let back = x2 - 8.0;
                polyline_part(
                    &mut g,
                    PartRole::Detail,
                    vec![p(back, y - 5.0), p(x2, y), p(back, y + 5.0)],
                );
            } else {
                line_part(&mut g, PartRole::Detail, p(x1, y), p(x2 - 2.0, y));
                polygon_part(
                    &mut g,
                    PartRole::Accent,
                    arrow_head(p(x2, y), p(1.0, 0.0), 10.0, 7.0),
                );
            }
            text = Some(text_region(r, 0.0, r.h * 0.50, 4.0));
        }

        // -------------------------------------------------------------------
        // Data-flow diagrams
        // -------------------------------------------------------------------
        "dfd_external_entity" => {
            rect_part(&mut g, PartRole::Main, r, 0.0);
            rect_part(&mut g, PartRole::Detail, inset_rect(r, 4.0), 0.0);
            text = Some(pad_rect(r, 10.0));
        }
        "dfd_process" => {
            ellipse_part(&mut g, PartRole::Main, r);
            ellipse_part(&mut g, PartRole::Detail, inset_rect(r, r.w.min(r.h) * 0.06));
            text = Some(pad_rect(r, 14.0));
        }
        "dfd_data_store" => {
            let band = (r.h * 0.34).min(26.0);
            rect_part(
                &mut g,
                PartRole::Tint,
                Rect::new(r.x, r.y, r.w, band),
                0.0,
            );
            polyline_part(
                &mut g,
                PartRole::Detail,
                vec![
                    p(r.right(), r.y),
                    p(r.x, r.y),
                    p(r.x, r.bottom()),
                    p(r.right(), r.bottom()),
                ],
            );
            line_part(
                &mut g,
                PartRole::Detail,
                p(r.x, r.y + band),
                p(r.right(), r.y + band),
            );
            rect_part(
                &mut g,
                PartRole::Accent,
                Rect::new(r.x, r.y, 4.0, band),
                0.0,
            );
            text = Some(text_below_header(r, band, 8.0));
        }
        "dfd_data_flow" => {
            let y = r.center().y;
            arrow_line(
                &mut g,
                p(r.x + 6.0, y),
                p(r.right() - 8.0, y),
                false,
            );
            text = Some(text_region(r, 0.0, r.h * 0.50, 4.0));
        }

        // -------------------------------------------------------------------
        // Enterprise architecture
        // -------------------------------------------------------------------
        "ea_capability" => {
            text = Some(service_card(&mut g, r, style, 26.0, Icon::Grid));
        }
        "ea_value_stream" => {
            let tr = service_card(&mut g, r, style, 26.0, Icon::Arrow);
            let y = r.bottom() - 14.0;
            chevron(
                &mut g,
                p(r.right() - 18.0, y),
                6.0,
                PartRole::Detail,
            );
            text = Some(tr);
        }
        "ea_application" => {
            text = Some(service_card(&mut g, r, style, 26.0, Icon::Window));
        }
        "ea_business_service" => {
            text = Some(service_card(&mut g, r, style, 26.0, Icon::Gear));
        }
        "ea_data_entity" => {
            text = Some(service_card(&mut g, r, style, 26.0, Icon::Bars));
        }
        "ea_technology" => {
            text = Some(service_card(&mut g, r, style, 26.0, Icon::Node));
        }

        // -------------------------------------------------------------------
        // Cloud architecture
        // -------------------------------------------------------------------
        "cloud_compute" => {
            text = Some(service_card(&mut g, r, style, 28.0, Icon::Node));
        }
        "cloud_storage" => {
            let top = Rect::new(
                r.x + 6.0,
                r.y + 4.0,
                (r.w - 12.0).max(0.0),
                (r.h * 0.22).min(24.0),
            );
            let top_center = top.center().y;
            // Keep the bucket fill off the stroked path so its straight top
            // edge cannot cut across the ellipse.
            polygon_part(
                &mut g,
                PartRole::FillOnly,
                vec![
                    p(r.x + 6.0, top_center),
                    p(r.right() - 6.0, top_center),
                    p(r.right() - 14.0, r.bottom() - 6.0),
                    p(r.x + 14.0, r.bottom() - 6.0),
                ],
            );
            ellipse_part(&mut g, PartRole::Detail, top);
            let body = vec![
                p(r.x + 6.0, top_center),
                p(r.x + 14.0, r.bottom() - 6.0),
                p(r.right() - 14.0, r.bottom() - 6.0),
                p(r.right() - 6.0, top_center),
            ];
            polyline_part(&mut g, PartRole::Detail, body);
            let mid = r.y + r.h * 0.54;
            line_part(
                &mut g,
                PartRole::Detail,
                p(r.x + 10.0, mid),
                p(r.right() - 10.0, mid),
            );
            text = Some(text_region(r, top.h + 10.0, 10.0, 8.0));
        }
        "cloud_database" => {
            text = Some(cylinder(&mut g, r, style));
        }
        "cloud_network" | "cloud_region" => {
            let rad = radius(style, r, 12.0, 18.0);
            rect_part(&mut g, PartRole::Translucent, r, rad);
            rect_part(
                &mut g,
                PartRole::Detail,
                inset_rect(r, if kind == "cloud_region" { 8.0 } else { 5.0 }),
                (rad - 5.0).max(0.0),
            );
            let header = if kind == "cloud_region" { 32.0 } else { 28.0 };
            let h = tint_header(&mut g, r, header);
            draw_header_icon(&mut g, r, h, Icon::Globe);
            if kind == "cloud_region" {
                // An inner boundary makes a region / VPC read as a container
                // inside a larger cloud scope.
                rect_part(
                    &mut g,
                    PartRole::Detail,
                    inset_rect(r, 18.0),
                    rad,
                );
            }
            text = Some(text_below_header(r, h, 10.0));
        }
        "cloud_security" => {
            let shield = shield_points(r);
            polygon_part(&mut g, PartRole::Main, shield.clone());
            let inner = shield_points(inset_rect(r, r.w.min(r.h) * 0.10));
            polyline_part(
                &mut g,
                PartRole::Detail,
                {
                    let mut pts = inner;
                    if let Some(first) = pts.first().copied() {
                        pts.push(first);
                    }
                    pts
                },
            );
            let c = r.center();
            ellipse_part(
                &mut g,
                PartRole::Detail,
                Rect::new(c.x - r.w * 0.08, c.y - r.h * 0.04, r.w * 0.16, r.h * 0.16),
            );
            text = Some(text_region(r, r.h * 0.55, r.h * 0.14, 10.0));
        }
        "cloud_container" => {
            text = Some(service_card(&mut g, r, style, 26.0, Icon::Window));
        }
        "cloud_serverless" => {
            text = Some(service_card(&mut g, r, style, 26.0, Icon::Bolt));
        }
        "cloud_cdn" => {
            text = Some(service_card(&mut g, r, style, 28.0, Icon::Globe));
        }
        "cloud_queue" => {
            let h = 26.0_f64.min(r.h * 0.45);
            rect_part(
                &mut g,
                PartRole::Main,
                r,
                radius(style, r, 8.0, 14.0),
            );
            let hh = tint_header(&mut g, r, h);
            draw_header_icon(&mut g, r, hh, Icon::Queue);
            for i in 0..3 {
                let x = r.x + 14.0 + i as f64 * 8.0;
                line_part(
                    &mut g,
                    PartRole::Detail,
                    p(x, r.y + hh + 8.0),
                    p(x, r.bottom() - 20.0),
                );
            }
            chevron(
                &mut g,
                p(r.right() - 16.0, r.y + hh + (r.h - hh) * 0.40),
                6.0,
                PartRole::Detail,
            );
            text = Some(text_below_header(r, hh, 8.0));
        }
        "cloud_load_balancer" => {
            let h = 24.0_f64.min(r.h * 0.4);
            rect_part(
                &mut g,
                PartRole::Main,
                r,
                radius(style, r, 8.0, 14.0),
            );
            let hh = tint_header(&mut g, r, h);
            draw_header_icon(&mut g, r, hh, Icon::Arrow);
            let cx = r.center().x;
            let top = r.y + hh + 8.0;
            let bot = r.bottom() - 20.0;
            let stem = p(cx, top);
            line_part(
                &mut g,
                PartRole::Detail,
                stem,
                p(cx, (top + bot) / 2.0),
            );
            for y in [top, (top + bot) / 2.0, bot] {
                line_part(
                    &mut g,
                    PartRole::Detail,
                    p(cx, (top + bot) / 2.0),
                    p(r.right() - 18.0, y),
                );
                ellipse_part(
                    &mut g,
                    PartRole::Accent,
                    Rect::new(r.right() - 20.0, y - 2.0, 4.0, 4.0),
                );
            }
            text = Some(text_below_header(r, hh, 8.0));
        }

        // -------------------------------------------------------------------
        // User journeys
        // -------------------------------------------------------------------
        "journey_persona" => {
            let rad = radius(style, r, 12.0, 20.0);
            rect_part(&mut g, PartRole::Main, r, rad);
            let header = (r.h * 0.28).clamp(52.0, 82.0).min(r.h * 0.55);
            let h = tint_header(&mut g, r, header);
            let d = (header * 0.55).min(r.w * 0.24).max(20.0);
            let avatar = Rect::new(
                r.x + 16.0,
                r.y + (h - d) / 2.0,
                d,
                d,
            );
            ellipse_part(&mut g, PartRole::Tint, avatar);
            ellipse_part(&mut g, PartRole::Detail, avatar);
            ellipse_part(
                &mut g,
                PartRole::Detail,
                Rect::new(
                    avatar.center().x - d * 0.16,
                    avatar.y + d * 0.18,
                    d * 0.32,
                    d * 0.32,
                ),
            );
            polyline_part(
                &mut g,
                PartRole::Detail,
                vec![
                    p(avatar.x + d * 0.20, avatar.bottom() - d * 0.12),
                    p(avatar.x + d * 0.30, avatar.y + d * 0.60),
                    p(avatar.x + d * 0.70, avatar.y + d * 0.60),
                    p(avatar.x + d * 0.80, avatar.bottom() - d * 0.12),
                ],
            );
            text = Some(text_below_header(r, h, 10.0));
        }
        "journey_stage" => {
            rect_part(
                &mut g,
                PartRole::Main,
                r,
                radius(style, r, 6.0, 12.0),
            );
            let h = tint_header(&mut g, r, 30.0_f64.min(r.h * 0.5));
            chevron(
                &mut g,
                p(r.x + 18.0, r.y + h / 2.0),
                6.0,
                PartRole::Detail,
            );
            line_part(
                &mut g,
                PartRole::Detail,
                p(r.x + 8.0, r.bottom() - 6.0),
                p(r.right() - 8.0, r.bottom() - 6.0),
            );
            text = Some(text_below_header(r, h, 8.0));
        }
        "journey_touchpoint" => {
            let h = 22.0_f64.min(r.h * 0.4);
            rect_part(
                &mut g,
                PartRole::Main,
                r,
                radius(style, r, 8.0, 14.0),
            );
            let hh = tint_header(&mut g, r, h);
            ellipse_part(
                &mut g,
                PartRole::Accent,
                Rect::new(r.x + 10.0, r.y + hh / 2.0 - 4.0, 8.0, 8.0),
            );
            text = Some(text_below_header(r, hh, 8.0));
        }
        "journey_emotion" => {
            ellipse_part(&mut g, PartRole::Main, r);
            ellipse_part(&mut g, PartRole::Detail, inset_rect(r, 6.0));
            let c = r.center();
            let eye = (r.w.min(r.h) * 0.06).max(2.0);
            for dx in [-r.w * 0.12, r.w * 0.12] {
                ellipse_part(
                    &mut g,
                    PartRole::Accent,
                    Rect::new(c.x + dx - eye / 2.0, c.y - r.h * 0.14, eye, eye),
                );
            }
            let smile = arc_points(
                p(c.x, c.y + r.h * 0.02),
                r.w * 0.16,
                r.h * 0.10,
                0.12 * std::f64::consts::PI,
                0.88 * std::f64::consts::PI,
                12,
            );
            polyline_part(&mut g, PartRole::Detail, smile);
            text = Some(text_region(r, r.h * 0.66, r.h * 0.06, 4.0));
        }
        "journey_pain_point" => {
            let rad = radius(style, r, 6.0, 12.0);
            rect_part(&mut g, PartRole::Main, r, rad);
            let fold = 16.0_f64.min(r.w.min(r.h) * 0.20);
            polyline_part(
                &mut g,
                PartRole::Detail,
                vec![
                    p(r.right() - fold, r.bottom()),
                    p(r.right(), r.bottom() - fold),
                ],
            );
            warning_triangle(
                &mut g,
                p(r.x + 20.0, r.y + 20.0),
                9.0_f64.min(r.w.min(r.h) * 0.12),
            );
            text = Some(text_region(r, 30.0, 8.0, 8.0));
        }
        "journey_opportunity" => {
            let rad = radius(style, r, 8.0, 14.0);
            rect_part(&mut g, PartRole::Main, r, rad);
            let h = tint_header(&mut g, r, 24.0_f64.min(r.h * 0.4));
            spark(&mut g, p(r.x + 20.0, r.y + h / 2.0), 7.0);
            text = Some(text_below_header(r, h, 8.0));
        }

        // -------------------------------------------------------------------
        // Swimlanes
        // -------------------------------------------------------------------
        "swimlane_lane" => {
            rect_part(&mut g, PartRole::Main, r, 0.0);
            let h = tint_header(&mut g, r, 32.0_f64.min(r.h * 0.4));
            text = Some(text_below_header(r, h, 8.0));
        }
        "swimlane_pool" => {
            rect_part(&mut g, PartRole::Main, r, 0.0);
            let band = 40.0_f64.min(r.w * 0.30);
            rect_part(
                &mut g,
                PartRole::Tint,
                Rect::new(r.x, r.y, band, r.h),
                0.0,
            );
            line_part(
                &mut g,
                PartRole::Detail,
                p(r.x + band, r.y),
                p(r.x + band, r.bottom()),
            );
            text = Some(text_region(r, 0.0, 8.0, 8.0));
            text = text.map(|t| {
                Rect::new(
                    (r.x + band + 8.0).max(t.x),
                    t.y,
                    (t.right() - (r.x + band + 8.0)).max(0.0),
                    t.h,
                )
            });
        }
        "swimlane_phase" => {
            rect_part(&mut g, PartRole::Main, r, 0.0);
            let h = tint_header(&mut g, r, 26.0_f64.min(r.h * 0.5));
            chevron(
                &mut g,
                p(r.x + 18.0, r.y + h / 2.0),
                5.0,
                PartRole::Detail,
            );
            text = Some(text_below_header(r, h, 8.0));
        }

        // -------------------------------------------------------------------
        // Gantt / planning
        // -------------------------------------------------------------------
        "gantt_task" => {
            let rad = radius(style, r, r.h.min(8.0).max(2.0), r.h / 2.0);
            rect_part(&mut g, PartRole::Main, r, rad);
            rect_part(
                &mut g,
                PartRole::Accent,
                Rect::new(r.x, r.y, (r.w * 0.08).min(10.0), r.h),
                rad,
            );
            let done = r.x + r.w * 0.66;
            line_part(
                &mut g,
                PartRole::Detail,
                p(done, r.y + 3.0),
                p(done, r.bottom() - 3.0),
            );
            text = Some(pad_rect(r, 8.0));
        }
        "gantt_milestone" => {
            let c = r.center();
            polygon_part(
                &mut g,
                PartRole::Main,
                vec![
                    p(c.x, r.y),
                    p(r.right(), c.y),
                    p(c.x, r.bottom()),
                    p(r.x, c.y),
                ],
            );
            polygon_part(
                &mut g,
                PartRole::Detail,
                vec![
                    p(c.x, r.y + r.h * 0.14),
                    p(r.right() - r.w * 0.14, c.y),
                    p(c.x, r.bottom() - r.h * 0.14),
                    p(r.x + r.w * 0.14, c.y),
                ],
            );
            text = None;
        }
        "gantt_dependency" => {
            let a = p(r.x + 4.0, r.y + r.h * 0.24);
            let b = p(r.center().x, r.y + r.h * 0.24);
            let c = p(r.center().x, r.bottom() - r.h * 0.24);
            let d = p(r.right() - 10.0, r.bottom() - r.h * 0.24);
            polyline_part(&mut g, PartRole::Detail, vec![a, b, c, d]);
            polygon_part(
                &mut g,
                PartRole::Accent,
                arrow_head(d, p(1.0, 0.0), 10.0, 7.0),
            );
            text = None;
        }

        // -------------------------------------------------------------------
        // Strategy
        // -------------------------------------------------------------------
        "strategy_bmc_block" => {
            rect_part(
                &mut g,
                PartRole::Main,
                r,
                radius(style, r, 0.0, 4.0),
            );
            let h = tint_header(&mut g, r, 28.0_f64.min(r.h * 0.35));
            line_part(
                &mut g,
                PartRole::Detail,
                p(r.x + 10.0, r.bottom() - 10.0),
                p(r.right() - 10.0, r.bottom() - 10.0),
            );
            text = Some(text_below_header(r, h, 8.0));
        }
        "strategy_decision" => {
            let c = r.center();
            polygon_part(
                &mut g,
                PartRole::Main,
                vec![
                    p(c.x, r.y),
                    p(r.right(), c.y),
                    p(c.x, r.bottom()),
                    p(r.x, c.y),
                ],
            );
            polygon_part(
                &mut g,
                PartRole::Detail,
                vec![
                    p(c.x, r.y + r.h * 0.12),
                    p(r.right() - r.w * 0.12, c.y),
                    p(c.x, r.bottom() - r.h * 0.12),
                    p(r.x + r.w * 0.12, c.y),
                ],
            );
            text = Some(pad_rect(r, 14.0));
        }
        "strategy_okr" => {
            let rad = radius(style, r, 8.0, 14.0);
            rect_part(&mut g, PartRole::Main, r, rad);
            let h = tint_header(&mut g, r, 28.0_f64.min(r.h * 0.35));
            let track = Rect::new(
                r.x + 12.0,
                r.bottom() - 16.0,
                (r.w - 24.0).max(0.0),
                6.0,
            );
            rect_part(&mut g, PartRole::Detail, track, 3.0);
            rect_part(
                &mut g,
                PartRole::Accent,
                Rect::new(track.x, track.y, track.w * 0.64, track.h),
                3.0,
            );
            text = Some(text_region(r, h, 26.0, 8.0));
        }
        "strategy_risk" => {
            let rad = radius(style, r, 8.0, 14.0);
            rect_part(&mut g, PartRole::Main, r, rad);
            let h = tint_header(&mut g, r, 30.0_f64.min(r.h * 0.4));
            warning_triangle(
                &mut g,
                p(r.right() - 24.0, r.y + h / 2.0),
                8.0_f64.min(h * 0.30),
            );
            text = Some(text_below_header(r, h, 8.0));
        }

        // -------------------------------------------------------------------
        // Wireframe / UI kit
        // -------------------------------------------------------------------
        "ui_button" => {
            rect_part(
                &mut g,
                PartRole::Main,
                r,
                radius(style, r, r.h / 2.0, r.h / 2.0),
            );
            text = Some(pad_rect(r, 10.0));
        }
        "ui_input" => {
            rect_part(
                &mut g,
                PartRole::Main,
                r,
                radius(style, r, 4.0, 8.0),
            );
            line_part(
                &mut g,
                PartRole::Detail,
                p(r.x + 10.0, r.y + 10.0),
                p(r.x + 10.0, r.bottom() - 10.0),
            );
            text = Some(text_region(r, 0.0, 0.0, 12.0));
            text = text.map(|t| {
                Rect::new(
                    (r.x + 20.0).max(t.x),
                    t.y,
                    (t.right() - (r.x + 20.0)).max(0.0),
                    t.h,
                )
            });
        }
        "ui_card" => {
            let rad = radius(style, r, 10.0, 18.0);
            rect_part(&mut g, PartRole::Main, r, rad);
            let h = tint_header(&mut g, r, (r.h * 0.36).min(64.0));
            ellipse_part(
                &mut g,
                PartRole::Accent,
                Rect::new(
                    r.x + 14.0,
                    r.y + h / 2.0 - 10.0,
                    20.0_f64.min(h * 0.6),
                    20.0_f64.min(h * 0.6),
                ),
            );
            text = Some(text_below_header(r, h, 10.0));
        }
        "ui_nav_bar" => {
            rect_part(&mut g, PartRole::Main, r, 0.0);
            line_part(
                &mut g,
                PartRole::Detail,
                p(r.x, r.bottom() - 1.0),
                p(r.right(), r.bottom() - 1.0),
            );
            ellipse_part(
                &mut g,
                PartRole::Accent,
                Rect::new(r.x + 14.0, r.center().y - 7.0, 14.0, 14.0),
            );
            for i in 0..3 {
                let x = r.right() - 28.0 - i as f64 * 42.0;
                line_part(
                    &mut g,
                    PartRole::Detail,
                    p(x - 14.0, r.center().y),
                    p(x, r.center().y),
                );
            }
            text = Some(Rect::new(
                r.x + 36.0,
                r.y + 8.0,
                (r.w * 0.55).max(0.0),
                (r.h - 16.0).max(0.0),
            ));
        }
        "ui_modal" => {
            let rad = radius(style, r, 10.0, 18.0);
            rect_part(&mut g, PartRole::Main, r, rad);
            let h = tint_header(&mut g, r, 38.0_f64.min(r.h * 0.25));
            let footer = 44.0_f64.min(r.h * 0.25);
            line_part(
                &mut g,
                PartRole::Detail,
                p(r.x, r.bottom() - footer),
                p(r.right(), r.bottom() - footer),
            );
            let close = p(r.right() - 18.0, r.y + h / 2.0);
            line_part(
                &mut g,
                PartRole::Detail,
                p(close.x - 5.0, close.y - 5.0),
                p(close.x + 5.0, close.y + 5.0),
            );
            line_part(
                &mut g,
                PartRole::Detail,
                p(close.x + 5.0, close.y - 5.0),
                p(close.x - 5.0, close.y + 5.0),
            );
            let btn_y = r.bottom() - footer + 10.0;
            let btn_h = (footer - 20.0).max(12.0);
            rect_part(
                &mut g,
                PartRole::Detail,
                Rect::new(r.right() - 82.0, btn_y, 62.0, btn_h),
                4.0,
            );
            rect_part(
                &mut g,
                PartRole::Accent,
                Rect::new(r.right() - 152.0, btn_y, 62.0, btn_h),
                4.0,
            );
            text = Some(text_region(r, h, footer, 10.0));
        }
        "ui_table" => {
            let rad = radius(style, r, 4.0, 8.0);
            rect_part(&mut g, PartRole::Main, r, rad);
            let h = tint_header(&mut g, r, 30.0_f64.min(r.h * 0.30));
            let rows = 4;
            for i in 1..rows {
                let y = r.y + h + (r.h - h) * i as f64 / rows as f64;
                line_part(
                    &mut g,
                    PartRole::Detail,
                    p(r.x, y),
                    p(r.right(), y),
                );
            }
            for f in [0.42, 0.68] {
                let x = r.x + r.w * f;
                line_part(
                    &mut g,
                    PartRole::Detail,
                    p(x, r.y),
                    p(x, r.bottom()),
                );
            }
            text = Some(text_region(r, 0.0, r.h - h, 6.0));
        }
        "ui_chart" => {
            let rad = radius(style, r, 6.0, 12.0);
            rect_part(&mut g, PartRole::Main, r, rad);
            let h = tint_header(&mut g, r, 22.0_f64.min(r.h * 0.22));
            let left = r.x + 30.0;
            let bottom = r.bottom() - 16.0;
            polyline_part(
                &mut g,
                PartRole::Detail,
                vec![p(left, r.y + h + 6.0), p(left, bottom), p(r.right() - 12.0, bottom)],
            );
            let plot_w = (r.right() - 18.0 - left).max(20.0);
            let plot_h = (bottom - (r.y + h + 10.0)).max(10.0);
            for (i, f) in [0.35, 0.55, 0.78, 0.62].iter().enumerate() {
                let bar_w = plot_w / 7.0;
                let x = left + 8.0 + i as f64 * bar_w * 1.7;
                let bh = plot_h * f;
                rect_part(
                    &mut g,
                    PartRole::Accent,
                    Rect::new(x, bottom - bh, bar_w, bh),
                    2.0,
                );
            }
            polyline_part(
                &mut g,
                PartRole::Detail,
                vec![
                    p(left + 4.0, bottom - plot_h * 0.34),
                    p(left + plot_w * 0.30, bottom - plot_h * 0.58),
                    p(left + plot_w * 0.55, bottom - plot_h * 0.46),
                    p(left + plot_w * 0.80, bottom - plot_h * 0.74),
                    p(r.right() - 14.0, bottom - plot_h * 0.64),
                ],
            );
            text = Some(text_region(r, 0.0, r.h - h, 6.0));
        }
        "ui_search" => {
            let rad = radius(style, r, r.h / 2.0, r.h / 2.0);
            rect_part(&mut g, PartRole::Main, r, rad);
            let c = p(r.x + 20.0, r.center().y);
            let d = (r.h * 0.34).min(14.0).max(8.0);
            ellipse_part(
                &mut g,
                PartRole::Detail,
                Rect::new(c.x - d / 2.0, c.y - d / 2.0, d, d),
            );
            line_part(
                &mut g,
                PartRole::Detail,
                p(c.x + d * 0.32, c.y + d * 0.32),
                p(c.x + d * 0.78, c.y + d * 0.78),
            );
            text = Some(text_region(r, 0.0, 0.0, 12.0));
            text = text.map(|t| {
                Rect::new(
                    (r.x + 34.0).max(t.x),
                    t.y,
                    (t.right() - (r.x + 34.0)).max(0.0),
                    t.h,
                )
            });
        }
        "ui_tabs" => {
            rect_part(
                &mut g,
                PartRole::Main,
                r,
                radius(style, r, 4.0, 8.0),
            );
            let active_w = r.w * 0.32;
            rect_part(
                &mut g,
                PartRole::Tint,
                Rect::new(r.x + 2.0, r.y + 2.0, (active_w - 4.0).max(0.0), (r.h - 4.0).max(0.0)),
                3.0,
            );
            line_part(
                &mut g,
                PartRole::Detail,
                p(r.x, r.bottom() - 1.0),
                p(r.right(), r.bottom() - 1.0),
            );
            line_part(
                &mut g,
                PartRole::Detail,
                p(r.x + active_w, r.y),
                p(r.x + active_w, r.bottom()),
            );
            line_part(
                &mut g,
                PartRole::Detail,
                p(r.x + 8.0, r.bottom() - 3.0),
                p(r.x + active_w - 8.0, r.bottom() - 3.0),
            );
            for i in 0..2 {
                let x = r.x + active_w + 30.0 + i as f64 * 44.0;
                line_part(
                    &mut g,
                    PartRole::Detail,
                    p(x - 12.0, r.center().y),
                    p(x, r.center().y),
                );
            }
            text = Some(Rect::new(
                r.x + 8.0,
                r.y + 6.0,
                (active_w - 16.0).max(0.0),
                (r.h - 12.0).max(0.0),
            ));
        }
        "ui_breadcrumb" => {
            rect_part(&mut g, PartRole::Translucent, r, 4.0);
            let cy = r.center().y;
            for f in [0.72, 0.86] {
                chevron(
                    &mut g,
                    p(r.x + r.w * f, cy),
                    5.0,
                    PartRole::Detail,
                );
            }
            rect_part(
                &mut g,
                PartRole::Accent,
                Rect::new(r.x + r.w * 0.70, r.bottom() - 5.0, r.w * 0.22, 2.0),
                1.0,
            );
            text = Some(Rect::new(
                r.x + 6.0,
                r.y + 4.0,
                (r.w * 0.64).max(0.0),
                (r.h - 8.0).max(0.0),
            ));
        }
        "ui_avatar" => {
            let c = circle_rect(r);
            ellipse_part(&mut g, PartRole::Main, c);
            ellipse_part(&mut g, PartRole::Tint, inset_rect(c, c.w * 0.08));
            ellipse_part(
                &mut g,
                PartRole::Detail,
                Rect::new(
                    c.center().x - c.w * 0.10,
                    c.y + c.h * 0.20,
                    c.w * 0.20,
                    c.w * 0.20,
                ),
            );
            let body = arc_points(
                p(c.center().x, c.y + c.h * 0.55),
                c.w * 0.24,
                c.h * 0.18,
                std::f64::consts::PI,
                2.0 * std::f64::consts::PI,
                14,
            );
            polyline_part(&mut g, PartRole::Detail, body);
            text = None;
        }
        "ui_toggle" => {
            let rad = r.h / 2.0;
            rect_part(&mut g, PartRole::Main, r, rad);
            let knob = Rect::new(
                r.right() - r.h + 3.0,
                r.y + 3.0,
                (r.h - 6.0).max(2.0),
                (r.h - 6.0).max(2.0),
            );
            ellipse_part(&mut g, PartRole::Accent, knob);
            text = None;
        }
        "ui_progress" => {
            let rad = r.h / 2.0;
            rect_part(&mut g, PartRole::Main, r, rad);
            rect_part(
                &mut g,
                PartRole::Accent,
                Rect::new(r.x, r.y, r.w * 0.64, r.h),
                rad,
            );
            text = None;
        }
        "ui_toast" => {
            let rad = radius(style, r, 6.0, 12.0);
            rect_part(&mut g, PartRole::Main, r, rad);
            rect_part(
                &mut g,
                PartRole::Accent,
                Rect::new(r.x, r.y, 5.0, r.h),
                rad,
            );
            let close = p(r.right() - 16.0, r.y + 16.0);
            line_part(
                &mut g,
                PartRole::Detail,
                p(close.x - 4.0, close.y - 4.0),
                p(close.x + 4.0, close.y + 4.0),
            );
            line_part(
                &mut g,
                PartRole::Detail,
                p(close.x + 4.0, close.y - 4.0),
                p(close.x - 4.0, close.y + 4.0),
            );
            text = Some(text_region(r, 0.0, 0.0, 14.0));
            text = text.map(|t| {
                Rect::new(
                    (r.x + 16.0).max(t.x),
                    t.y,
                    (t.right() - (r.x + 16.0) - 18.0).max(0.0),
                    t.h,
                )
            });
        }
        "ui_footer" => {
            rect_part(&mut g, PartRole::Main, r, 0.0);
            line_part(
                &mut g,
                PartRole::Detail,
                p(r.x, r.y + 1.0),
                p(r.right(), r.y + 1.0),
            );
            for i in 0..3 {
                let x = r.right() - 26.0 - i as f64 * 34.0;
                line_part(
                    &mut g,
                    PartRole::Detail,
                    p(x - 10.0, r.center().y + 6.0),
                    p(x, r.center().y + 6.0),
                );
            }
            for i in 0..3 {
                ellipse_part(
                    &mut g,
                    PartRole::Accent,
                    Rect::new(r.x + 14.0 + i as f64 * 12.0, r.center().y - 4.0, 6.0, 6.0),
                );
            }
            text = Some(Rect::new(
                r.x + 14.0,
                r.y + 10.0,
                (r.w * 0.54).max(0.0),
                (r.h - 20.0).max(0.0),
            ));
        }

        // -------------------------------------------------------------------
        // Floor-plan extras
        // -------------------------------------------------------------------
        "floor_elevator" => {
            rect_part(&mut g, PartRole::Main, r, 0.0);
            let h = tint_header(&mut g, r, 20.0_f64.min(r.h * 0.30));
            let doors = Rect::new(
                r.x + 8.0,
                r.y + h + 6.0,
                (r.w - 16.0).max(0.0),
                (r.h - h - 12.0).max(0.0),
            );
            rect_part(&mut g, PartRole::Detail, doors, 0.0);
            line_part(
                &mut g,
                PartRole::Detail,
                p(doors.center().x, doors.y),
                p(doors.center().x, doors.bottom()),
            );
            for dx in [-0.30, 0.30] {
                line_part(
                    &mut g,
                    PartRole::Detail,
                    p(doors.center().x + doors.w * dx, doors.center().y - 5.0),
                    p(doors.center().x + doors.w * dx, doors.center().y + 5.0),
                );
            }
            text = Some(text_region(r, 0.0, r.h - h, 4.0));
        }
        "floor_couch" => {
            let rad = radius(style, r, 8.0, 16.0);
            rect_part(&mut g, PartRole::Main, r, rad);
            let back = (r.h * 0.32).min(28.0);
            rect_part(
                &mut g,
                PartRole::Tint,
                Rect::new(r.x + 4.0, r.y + 4.0, (r.w - 8.0).max(0.0), back),
                4.0,
            );
            line_part(
                &mut g,
                PartRole::Detail,
                p(r.x + 10.0, r.y + back + 6.0),
                p(r.right() - 10.0, r.y + back + 6.0),
            );
            line_part(
                &mut g,
                PartRole::Detail,
                p(r.center().x, r.y + back + 6.0),
                p(r.center().x, r.bottom() - 10.0),
            );
            for f in [0.06, 0.94] {
                rect_part(
                    &mut g,
                    PartRole::Detail,
                    Rect::new(
                        r.x + r.w * f - 4.0,
                        r.y + back + 2.0,
                        8.0,
                        (r.h - back - 10.0).max(0.0),
                    ),
                    3.0,
                );
            }
            text = Some(text_region(r, back + 10.0, 10.0, 8.0));
        }

        // -------------------------------------------------------------------
        // UML extras
        // -------------------------------------------------------------------
        "uml_action" => {
            rect_part(
                &mut g,
                PartRole::Main,
                r,
                radius(style, r, 10.0, 18.0),
            );
            text = Some(pad_rect(r, 10.0));
        }
        "uml_activation" => {
            rect_part(&mut g, PartRole::Main, r, 0.0);
            rect_part(&mut g, PartRole::Detail, inset_rect(r, 2.0), 0.0);
            text = None;
        }
        "uml_initial_node" => {
            let c = circle_rect(r);
            ellipse_part(&mut g, PartRole::Main, c);
            ellipse_part(&mut g, PartRole::Accent, inset_rect(c, c.w * 0.10));
            text = None;
        }
        "uml_final_node" => {
            let c = circle_rect(r);
            ellipse_part(&mut g, PartRole::Main, c);
            ellipse_part(&mut g, PartRole::Accent, inset_rect(c, c.w * 0.10));
            ellipse_part(&mut g, PartRole::Main, inset_rect(c, c.w * 0.30));
            text = None;
        }
        "uml_fork" | "uml_join" => {
            rect_part(&mut g, PartRole::Main, r, 0.0);
            text = None;
        }
        "uml_deployment_node" => {
            let d = (r.w.min(r.h) * 0.16).clamp(8.0, 20.0);
            let front = Rect::new(r.x, r.y + d, (r.w - d).max(0.0), (r.h - d).max(0.0));
            rect_part(&mut g, PartRole::Main, front, 0.0);
            polygon_part(
                &mut g,
                PartRole::Tint,
                vec![
                    p(r.x, r.y + d),
                    p(r.x + d, r.y),
                    p(r.right(), r.y),
                    p(r.right() - d, r.y + d),
                ],
            );
            polygon_part(
                &mut g,
                PartRole::Tint,
                vec![
                    p(r.right() - d, r.y + d),
                    p(r.right(), r.y),
                    p(r.right(), r.bottom() - d),
                    p(r.right() - d, r.bottom()),
                ],
            );
            polyline_part(
                &mut g,
                PartRole::Detail,
                vec![
                    p(r.x + d, r.y),
                    p(r.right() - d, r.y),
                    p(r.right(), r.y + d),
                ],
            );
            polyline_part(
                &mut g,
                PartRole::Detail,
                vec![
                    p(r.right() - d, r.y + d),
                    p(r.right() - d, r.bottom()),
                    p(r.right(), r.bottom() - d),
                ],
            );
            text = Some(pad_rect(front, 10.0));
        }
        "uml_artifact" => {
            let fold = (r.w.min(r.h) * 0.20).min(24.0);
            polygon_part(
                &mut g,
                PartRole::Main,
                vec![
                    p(r.x, r.y),
                    p(r.right() - fold, r.y),
                    p(r.right(), r.y + fold),
                    p(r.right(), r.bottom()),
                    p(r.x, r.bottom()),
                ],
            );
            polyline_part(
                &mut g,
                PartRole::Detail,
                vec![
                    p(r.right() - fold, r.y),
                    p(r.right() - fold, r.y + fold),
                    p(r.right(), r.y + fold),
                ],
            );
            text = Some(text_region(r, fold + 2.0, 10.0, 10.0));
        }
        "uml_object" => {
            rect_part(&mut g, PartRole::Main, r, 0.0);
            let h = tint_header(&mut g, r, 26.0_f64.min(r.h * 0.4));
            line_part(
                &mut g,
                PartRole::Detail,
                p(r.x, r.bottom() - r.h * 0.34),
                p(r.right(), r.bottom() - r.h * 0.34),
            );
            text = Some(text_region(r, 0.0, r.h - h, 6.0));
        }

        // -------------------------------------------------------------------
        // Sequence diagrams
        // -------------------------------------------------------------------
        "seq_actor" => {
            let cx = r.center().x;
            let label_h = 20.0_f64.min(r.h * 0.30);
            let label_top = r.bottom() - label_h;
            let d = (r.w.min(r.h) * 0.28).clamp(9.0, 20.0);
            let head = Rect::new(cx - d / 2.0, r.y + 6.0, d, d);
            ellipse_part(&mut g, PartRole::Detail, head);
            let shoulders = head.bottom();
            let feet = (label_top - 4.0).max(shoulders + 4.0);
            let body_bottom = (shoulders + (feet - shoulders) * 0.58).min(feet - 2.0);
            line_part(
                &mut g,
                PartRole::Detail,
                p(cx, shoulders),
                p(cx, body_bottom),
            );
            let arm_y = shoulders + (body_bottom - shoulders) * 0.38;
            line_part(
                &mut g,
                PartRole::Detail,
                p(cx - r.w * 0.26, arm_y),
                p(cx + r.w * 0.26, arm_y),
            );
            line_part(
                &mut g,
                PartRole::Detail,
                p(cx, body_bottom),
                p(cx - r.w * 0.22, feet),
            );
            line_part(
                &mut g,
                PartRole::Detail,
                p(cx, body_bottom),
                p(cx + r.w * 0.22, feet),
            );
            rect_part(
                &mut g,
                PartRole::Tint,
                Rect::new(r.x, label_top, r.w, label_h),
                3.0,
            );
            text = Some(Rect::new(
                r.x + 4.0,
                label_top + 2.0,
                (r.w - 8.0).max(1.0),
                (label_h - 4.0).max(1.0),
            ));
        }
        "seq_lifeline" => {
            let box_h = 20.0_f64.min(r.h * 0.30);
            let label_box = Rect::new(r.x, r.y, r.w, box_h);
            rect_part(&mut g, PartRole::Tint, label_box, 2.0);
            rect_part(&mut g, PartRole::Detail, label_box, 2.0);
            dashed_vertical(
                &mut g,
                r.center().x,
                r.y + box_h + 3.0,
                r.bottom() - 4.0,
            );
            text = None;
        }
        "seq_message" => {
            let y = r.center().y;
            arrow_line(
                &mut g,
                p(r.x + 6.0, y),
                p(r.right() - 8.0, y),
                true,
            );
            text = Some(text_region(r, 0.0, r.h * 0.50, 4.0));
        }

        // -------------------------------------------------------------------
        // C4 model
        // -------------------------------------------------------------------
        "c4_person" => {
            let cx = r.center().x;
            let d = (r.w.min(r.h) * 0.36).clamp(18.0, 42.0);
            let head = Rect::new(cx - d / 2.0, r.y + 8.0, d, d);
            ellipse_part(&mut g, PartRole::Tint, head);
            ellipse_part(&mut g, PartRole::Detail, head);
            let body_top = head.bottom();
            let body_bottom = r.y + r.h * 0.70;
            let sw = (r.w * 0.48).max(d * 1.3).min(r.w - 20.0);
            let body = vec![
                p(cx - sw / 2.0, body_bottom),
                p(cx - sw * 0.30, body_top + 8.0),
                p(cx - sw * 0.12, body_top),
                p(cx + sw * 0.12, body_top),
                p(cx + sw * 0.30, body_top + 8.0),
                p(cx + sw / 2.0, body_bottom),
            ];
            polygon_part(&mut g, PartRole::Tint, body.clone());
            let mut outline = body;
            if let Some(first) = outline.first().copied() {
                outline.push(first);
            }
            polyline_part(&mut g, PartRole::Detail, outline);
            text = Some(text_region(r, r.h * 0.72, 0.0, 4.0));
        }
        "c4_system" => {
            let rad = radius(style, r, 8.0, 14.0);
            rect_part(&mut g, PartRole::Main, r, rad);
            rect_part(&mut g, PartRole::Detail, inset_rect(r, 5.0), rad);
            let h = tint_header(&mut g, r, 40.0_f64.min(r.h * 0.32));
            draw_header_icon(&mut g, r, h, Icon::Stack);
            text = Some(text_below_header(r, h, 10.0));
        }
        "c4_container" => {
            text = Some(service_card(&mut g, r, style, 32.0, Icon::Stack));
        }
        "c4_component" => {
            let h = 28.0_f64.min(r.h * 0.36);
            rect_part(
                &mut g,
                PartRole::Main,
                r,
                radius(style, r, 8.0, 14.0),
            );
            let hh = tint_header(&mut g, r, h);
            // The two small tabs are the conventional UML component mark.
            rect_part(
                &mut g,
                PartRole::Tint,
                Rect::new(r.x - 3.0, r.y + 8.0, 12.0, 7.0),
                2.0,
            );
            rect_part(
                &mut g,
                PartRole::Tint,
                Rect::new(r.x - 3.0, r.y + 18.0, 12.0, 7.0),
                2.0,
            );
            draw_header_icon(&mut g, r, hh, Icon::Window);
            text = Some(text_below_header(r, hh, 8.0));
        }

        // -------------------------------------------------------------------
        // Rack and network extras
        // -------------------------------------------------------------------
        "net_rack" => {
            let rad = radius(style, r, 4.0, 10.0);
            rect_part(&mut g, PartRole::Main, r, rad);
            rect_part(&mut g, PartRole::Detail, inset_rect(r, 8.0), rad);
            let top = r.y + 30.0;
            let bottom = r.bottom() - 10.0;
            let units = (((bottom - top) / 30.0).floor() as usize).clamp(3, 12);
            let unit_h = ((bottom - top) / units as f64).max(4.0);
            for i in 0..units {
                let y = top + i as f64 * unit_h;
                rect_part(
                    &mut g,
                    PartRole::Detail,
                    Rect::new(r.x + 16.0, y, (r.w - 32.0).max(0.0), (unit_h - 3.0).max(0.0)),
                    2.0,
                );
                for x in [r.x + 11.0, r.right() - 11.0] {
                    ellipse_part(
                        &mut g,
                        PartRole::Accent,
                        Rect::new(x - 2.0, y + unit_h / 2.0 - 2.0, 4.0, 4.0),
                    );
                }
            }
            text = Some(text_region(r, 0.0, r.h - 24.0, 6.0));
        }
        "net_patch_panel" => {
            let rad = radius(style, r, 3.0, 6.0);
            rect_part(&mut g, PartRole::Main, r, rad);
            let cols = 8;
            let rows = 2;
            let left = r.x + 14.0;
            let right = r.right() - 14.0;
            let top = r.y + 8.0;
            let bottom = r.bottom() - 8.0;
            for row in 0..rows {
                for col in 0..cols {
                    let x = left + (right - left) * col as f64 / (cols - 1) as f64;
                    let y = top + (bottom - top) * row as f64 / (rows - 1) as f64;
                    ellipse_part(
                        &mut g,
                        PartRole::Accent,
                        Rect::new(x - 2.0, y - 2.0, 4.0, 4.0),
                    );
                }
            }
            text = None;
        }
        "net_pdu" => {
            let rad = radius(style, r, 3.0, 6.0);
            rect_part(&mut g, PartRole::Main, r, rad);
            let cols = 2;
            let rows = 3;
            let left = r.x + 14.0;
            let right = r.right() - 14.0;
            let top = r.y + 10.0;
            let bottom = r.bottom() - 24.0;
            for row in 0..rows {
                for col in 0..cols {
                    let x = left + (right - left) * col as f64 / (cols - 1) as f64;
                    let y = top + (bottom - top) * row as f64 / (rows - 1) as f64;
                    rect_part(
                        &mut g,
                        PartRole::Detail,
                        Rect::new(x - 5.0, y - 4.0, 10.0, 8.0),
                        1.0,
                    );
                }
            }
            ellipse_part(
                &mut g,
                PartRole::Accent,
                Rect::new(r.right() - 18.0, r.y + 6.0, 6.0, 6.0),
            );
            text = Some(text_region(r, r.h - 18.0, 0.0, 4.0));
        }
        "net_load_balancer" => {
            let h = 24.0_f64.min(r.h * 0.4);
            rect_part(
                &mut g,
                PartRole::Main,
                r,
                radius(style, r, 8.0, 14.0),
            );
            let hh = tint_header(&mut g, r, h);
            draw_header_icon(&mut g, r, hh, Icon::Arrow);
            let cx = r.center().x;
            let top = r.y + hh + 8.0;
            let bot = r.bottom() - 20.0;
            let mid = (top + bot) / 2.0;
            line_part(
                &mut g,
                PartRole::Detail,
                p(cx, top),
                p(cx, mid),
            );
            for y in [top, mid, bot] {
                line_part(
                    &mut g,
                    PartRole::Detail,
                    p(cx, mid),
                    p(r.right() - 18.0, y),
                );
                ellipse_part(
                    &mut g,
                    PartRole::Accent,
                    Rect::new(r.right() - 20.0, y - 2.0, 4.0, 4.0),
                );
            }
            text = Some(text_below_header(r, hh, 8.0));
        }

        // -------------------------------------------------------------------
        // Prefix fallbacks
        // -------------------------------------------------------------------
        _ => {
            return family_fallback(kind, r, style);
        }
    }

    g.text_rect = text.map(|t| clamp_rect(t, r));
    Some(g)
}

// ---------------------------------------------------------------------------
// Core deferral and family fallbacks
// ---------------------------------------------------------------------------

/// Kinds handled by the original geometry table. `shape_def` catches the whole
/// published core shape list; the extra matches are aliases that
/// `shape_geometry` also understands but that are not separately published.
fn handled_by_core(kind: &str) -> bool {
    crate::model::shape_def(kind).is_some()
        || matches!(
            kind,
            "start_end" | "subprocess" | "check" | "note" | "decision_round"
        )
}

/// Unknown extra kinds with a recognisable family prefix still get usable
/// geometry. The alias is always one of the explicitly supported extra kinds.
fn family_fallback(kind: &str, r: Rect, style: &Style) -> Option<ShapeGeometry> {
    let alias = if kind.starts_with("bpmn_") {
        if kind.contains("gateway") {
            "bpmn_exclusive_gateway"
        } else if kind.contains("event") {
            "bpmn_intermediate_event"
        } else if kind.contains("flow") {
            "bpmn_sequence_flow"
        } else {
            "bpmn_task"
        }
    } else if kind.starts_with("dfd_") {
        if kind.contains("process") {
            "dfd_process"
        } else if kind.contains("store") || kind.contains("data_store") {
            "dfd_data_store"
        } else if kind.contains("flow") {
            "dfd_data_flow"
        } else {
            "dfd_external_entity"
        }
    } else if kind.starts_with("ea_") {
        "ea_capability"
    } else if kind.starts_with("cloud_") {
        if kind.contains("storage") || kind.contains("object") {
            "cloud_storage"
        } else if kind.contains("database") || kind.contains("data") {
            "cloud_database"
        } else if kind.contains("queue") {
            "cloud_queue"
        } else if kind.contains("security") || kind.contains("shield") {
            "cloud_security"
        } else if kind.contains("region") || kind.contains("vpc") {
            "cloud_region"
        } else if kind.contains("network") {
            "cloud_network"
        } else if kind.contains("container") {
            "cloud_container"
        } else if kind.contains("serverless") || kind.contains("function") {
            "cloud_serverless"
        } else if kind.contains("cdn") {
            "cloud_cdn"
        } else if kind.contains("balancer") {
            "cloud_load_balancer"
        } else {
            "cloud_compute"
        }
    } else if kind.starts_with("journey_") {
        if kind.contains("persona") {
            "journey_persona"
        } else if kind.contains("stage") {
            "journey_stage"
        } else if kind.contains("emotion") {
            "journey_emotion"
        } else if kind.contains("pain") {
            "journey_pain_point"
        } else if kind.contains("opportunity") {
            "journey_opportunity"
        } else {
            "journey_touchpoint"
        }
    } else if kind.starts_with("gantt_") {
        if kind.contains("milestone") {
            "gantt_milestone"
        } else if kind.contains("dependency") || kind.contains("link") {
            "gantt_dependency"
        } else {
            "gantt_task"
        }
    } else if kind.starts_with("strategy_") {
        if kind.contains("decision") {
            "strategy_decision"
        } else if kind.contains("okr") || kind.contains("objective") {
            "strategy_okr"
        } else if kind.contains("risk") {
            "strategy_risk"
        } else {
            "strategy_bmc_block"
        }
    } else if kind.starts_with("swimlane_") {
        if kind.contains("pool") {
            "swimlane_pool"
        } else if kind.contains("phase") {
            "swimlane_phase"
        } else {
            "swimlane_lane"
        }
    } else if kind.starts_with("rack_") {
        if kind.contains("patch") {
            "net_patch_panel"
        } else if kind.contains("pdu") {
            "net_pdu"
        } else {
            "net_rack"
        }
    } else if kind.starts_with("net_") {
        if kind.contains("patch") {
            "net_patch_panel"
        } else if kind.contains("pdu") {
            "net_pdu"
        } else if kind.contains("rack") {
            "net_rack"
        } else {
            "net_load_balancer"
        }
    } else if kind.starts_with("seq_") {
        if kind.contains("lifeline") || kind.contains("life") {
            "seq_lifeline"
        } else if kind.contains("actor") {
            "seq_actor"
        } else {
            "seq_message"
        }
    } else if kind.starts_with("c4_") {
        if kind.contains("person") {
            "c4_person"
        } else if kind.contains("container") {
            "c4_container"
        } else if kind.contains("component") {
            "c4_component"
        } else {
            "c4_system"
        }
    } else if kind.starts_with("uml_") {
        "uml_action"
    } else if kind.starts_with("ui_") || kind.starts_with("wire_") {
        "ui_card"
    } else if kind.starts_with("floor_") {
        // The published floor extras are explicit above. An unknown floor
        // symbol is still more useful as a generic room outline than nothing.
        let mut g = ShapeGeometry::default();
        rect_part(&mut g, PartRole::Main, r, 0.0);
        rect_part(&mut g, PartRole::Detail, inset_rect(r, 4.0), 0.0);
        g.text_rect = Some(clamp_rect(pad_rect(r, 10.0), r));
        return Some(g);
    } else {
        // No family prefix: keep the same conservative rectangle as the
        // original geometry's default arm.
        let mut g = ShapeGeometry::default();
        rect_part(
            &mut g,
            PartRole::Main,
            r,
            radius(style, r, 0.0, 4.0),
        );
        g.text_rect = Some(clamp_rect(pad_rect(r, 10.0), r));
        return Some(g);
    };

    shape_geometry_extra(alias, r, style)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn rect() -> Rect {
        Rect::new(10.0, 20.0, 180.0, 120.0)
    }

    #[test]
    fn core_kinds_defer_to_the_original_geometry() {
        for kind in [
            "rectangle",
            "process",
            "uml_class",
            "wire_button",
            "container",
            "start_end",
            "subprocess",
            "check",
            "note",
        ] {
            assert!(
                shape_geometry_extra(kind, rect(), &Style::default()).is_none(),
                "{kind} should be handled by geometry.rs"
            );
        }
    }

    #[test]
    fn every_declared_extra_kind_gets_geometry() {
        let kinds = [
            "bpmn_start_event",
            "bpmn_intermediate_event",
            "bpmn_end_event",
            "bpmn_task",
            "bpmn_user_task",
            "bpmn_service_task",
            "bpmn_script_task",
            "bpmn_exclusive_gateway",
            "bpmn_parallel_gateway",
            "bpmn_inclusive_gateway",
            "bpmn_sequence_flow",
            "bpmn_message_flow",
            "dfd_external_entity",
            "dfd_process",
            "dfd_data_store",
            "dfd_data_flow",
            "ea_capability",
            "ea_value_stream",
            "ea_application",
            "ea_business_service",
            "ea_data_entity",
            "ea_technology",
            "cloud_compute",
            "cloud_storage",
            "cloud_database",
            "cloud_network",
            "cloud_region",
            "cloud_security",
            "cloud_container",
            "cloud_serverless",
            "cloud_load_balancer",
            "cloud_queue",
            "cloud_cdn",
            "journey_persona",
            "journey_stage",
            "journey_touchpoint",
            "journey_emotion",
            "journey_pain_point",
            "journey_opportunity",
            "swimlane_lane",
            "swimlane_pool",
            "swimlane_phase",
            "gantt_task",
            "gantt_milestone",
            "gantt_dependency",
            "strategy_bmc_block",
            "strategy_decision",
            "strategy_okr",
            "strategy_risk",
            "ui_button",
            "ui_input",
            "ui_card",
            "ui_nav_bar",
            "ui_modal",
            "ui_table",
            "ui_chart",
            "ui_search",
            "ui_tabs",
            "ui_breadcrumb",
            "ui_avatar",
            "ui_toggle",
            "ui_progress",
            "ui_toast",
            "ui_footer",
            "floor_elevator",
            "floor_couch",
            "uml_activation",
            "uml_initial_node",
            "uml_final_node",
            "uml_action",
            "uml_fork",
            "uml_join",
            "uml_deployment_node",
            "uml_artifact",
            "uml_object",
            "net_load_balancer",
            "net_rack",
            "net_patch_panel",
            "net_pdu",
            "seq_actor",
            "seq_lifeline",
            "seq_message",
            "c4_person",
            "c4_system",
            "c4_container",
            "c4_component",
        ];
        let outer = rect();
        for kind in kinds {
            let geometry = shape_geometry_extra(kind, outer, &Style::default())
                .unwrap_or_else(|| panic!("missing geometry for {kind}"));
            assert!(!geometry.parts.is_empty(), "no parts for {kind}");
            if let Some(tr) = geometry.text_rect {
                assert!(
                    tr.x >= outer.x - 0.01
                        && tr.y >= outer.y - 0.01
                        && tr.right() <= outer.right() + 0.01
                        && tr.bottom() <= outer.bottom() + 0.01,
                    "text rect escaped the shape for {kind}: {tr:?}"
                );
            }
            for part in &geometry.parts {
                match &part.geom {
                    PartGeom::Rect { rect, .. } | PartGeom::Ellipse { rect } => {
                        assert!(
                            rect.x.is_finite()
                                && rect.y.is_finite()
                                && rect.w.is_finite()
                                && rect.h.is_finite(),
                            "non-finite rect for {kind}"
                        );
                    }
                    PartGeom::Polygon { points } | PartGeom::Polyline { points } => {
                        assert!(
                            points.iter().all(|p| p.x.is_finite() && p.y.is_finite()),
                            "non-finite point for {kind}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn unknown_and_prefixed_kinds_behave_predictably() {
        assert!(shape_geometry_extra("not_a_real_shape", rect(), &Style::default()).is_some());
        assert!(shape_geometry_extra("bpmn_new_gateway", rect(), &Style::default()).is_some());
        assert!(shape_geometry_extra("cloud_new_service", rect(), &Style::default()).is_some());
        assert!(shape_geometry_extra("ui_new_control", rect(), &Style::default()).is_some());
    }
}
