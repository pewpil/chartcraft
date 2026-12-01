//! Shape outlines and connector routing.
//!
//! Both the egui canvas and the SVG exporter consume these primitives, so a
//! shape looks the same on screen and in an exported board.

use crate::model::{
    rotate_point, Anchor, Connector, Endpoint, Node, Page, Point, Rect, Routing, Style,
};
use crate::shapes_extra::{natural_size, resize_rule, ResizeRule};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartRole {
    /// Filled with the object fill and stroked with its line.
    Main,
    /// Stroke only: dividers, detail lines, glyphs.
    Detail,
    /// Filled with the object fill but never stroked, for shapes whose
    /// fill and outline need to be separate paths.
    FillOnly,
    /// A subtle tint of the line colour, used for header bands.
    Tint,
    /// Filled with the line colour, used for folds and dots.
    Accent,
    /// Semi-transparent fill, used for overlapping Venn sets.
    Translucent,
}

#[derive(Clone, Debug)]
pub enum PartGeom {
    Rect { rect: Rect, radius: f64 },
    Ellipse { rect: Rect },
    Polygon { points: Vec<Point> },
    Polyline { points: Vec<Point> },
}

#[derive(Clone, Debug)]
pub struct ShapePart {
    pub role: PartRole,
    pub geom: PartGeom,
}

#[derive(Clone, Debug, Default)]
pub struct ShapeGeometry {
    pub parts: Vec<ShapePart>,
    pub text_rect: Option<Rect>,
}

impl ShapeGeometry {
    fn main(&mut self, geom: PartGeom) {
        self.parts.push(ShapePart {
            role: PartRole::Main,
            geom,
        });
    }
    fn detail(&mut self, geom: PartGeom) {
        self.parts.push(ShapePart {
            role: PartRole::Detail,
            geom,
        });
    }
    fn fill_only(&mut self, geom: PartGeom) {
        self.parts.push(ShapePart {
            role: PartRole::FillOnly,
            geom,
        });
    }
    fn tint(&mut self, geom: PartGeom) {
        self.parts.push(ShapePart {
            role: PartRole::Tint,
            geom,
        });
    }
    fn accent(&mut self, geom: PartGeom) {
        self.parts.push(ShapePart {
            role: PartRole::Accent,
            geom,
        });
    }
    fn translucent(&mut self, geom: PartGeom) {
        self.parts.push(ShapePart {
            role: PartRole::Translucent,
            geom,
        });
    }
}

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y)
}

fn norm_points(r: Rect, pts: &[(f64, f64)]) -> Vec<Point> {
    pts.iter()
        .map(|(x, y)| p(r.x + r.w * x, r.y + r.h * y))
        .collect()
}

/// Chaikin corner cutting for pleasant organic outlines.
fn smooth(points: &[Point], rounds: usize) -> Vec<Point> {
    let mut pts = points.to_vec();
    for _ in 0..rounds {
        if pts.len() < 3 {
            break;
        }
        let mut out = Vec::with_capacity(pts.len() * 2);
        for i in 0..pts.len() {
            let a = pts[i];
            let b = pts[(i + 1) % pts.len()];
            out.push(a.lerp(b, 0.25));
            out.push(a.lerp(b, 0.75));
        }
        pts = out;
    }
    pts
}

fn ellipse_points(r: Rect, count: usize) -> Vec<Point> {
    let c = r.center();
    let rx = r.w / 2.0;
    let ry = r.h / 2.0;
    (0..count)
        .map(|i| {
            let t = i as f64 / count as f64 * std::f64::consts::TAU;
            p(c.x + rx * t.cos(), c.y + ry * t.sin())
        })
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
            let t = start + (end - start) * i as f64 / count as f64;
            p(center.x + rx * t.cos(), center.y + ry * t.sin())
        })
        .collect()
}

/// Centre a fixed-ratio glyph inside its node box. New placements and resizes
/// keep the node itself proportional; this protects older files and direct
/// document edits from turning a pictorial symbol inside out.
fn fit_intrinsic_rect(kind: &str, r: Rect) -> Rect {
    if r.w <= 0.0 || r.h <= 0.0 {
        return r;
    }
    let Some((natural_w, natural_h)) = natural_size(kind) else {
        return r;
    };
    match resize_rule(kind) {
        ResizeRule::Free => r,
        ResizeRule::Aspect => {
            let aspect = natural_w / natural_h;
            let current = r.w / r.h;
            if (current - aspect).abs() < 1e-6 {
                return r;
            }
            if current > aspect {
                let w = r.h * aspect;
                Rect::new(r.x + (r.w - w) / 2.0, r.y, w, r.h)
            } else {
                let h = r.w / aspect;
                Rect::new(r.x, r.y + (r.h - h) / 2.0, r.w, h)
            }
        }
        ResizeRule::Horizontal => {
            let h = natural_h.min(r.h).max(1.0);
            Rect::new(r.x, r.y + (r.h - h) / 2.0, r.w, h)
        }
        ResizeRule::Vertical => {
            let w = natural_w.min(r.w).max(1.0);
            Rect::new(r.x + (r.w - w) / 2.0, r.y, w, r.h)
        }
    }
}

/// The outline and decorative details for a shape kind.
pub fn shape_geometry(kind: &str, r: Rect, style: &Style) -> ShapeGeometry {
    let r = fit_intrinsic_rect(kind, r);
    let mut g = ShapeGeometry::default();
    let mut text: Option<Rect> = Some(r.inset(10.0));
    let radius = style.radius.max(0.0).min(r.w.min(r.h) / 2.0);

    match kind {
        "rectangle" | "process" => {
            g.main(PartGeom::Rect { rect: r, radius });
        }
        "rounded_rectangle" | "decision_round" => {
            g.main(PartGeom::Rect {
                rect: r,
                radius: radius.max(12.0).min(r.w.min(r.h) / 2.0),
            });
        }
        "ellipse" => {
            g.main(PartGeom::Ellipse { rect: r });
        }
        "circle" | "connector_circle" => {
            let d = r.w.min(r.h);
            let rr = Rect::new(r.center().x - d / 2.0, r.center().y - d / 2.0, d, d);
            g.main(PartGeom::Ellipse { rect: rr });
        }
        "diamond" | "decision" | "er_relationship" => {
            g.main(PartGeom::Polygon {
                points: vec![
                    p(r.center().x, r.y),
                    p(r.right(), r.center().y),
                    p(r.center().x, r.bottom()),
                    p(r.x, r.center().y),
                ],
            });
        }
        "triangle" | "merge" => {
            g.main(PartGeom::Polygon {
                points: vec![p(r.center().x, r.y), p(r.right(), r.bottom()), p(r.x, r.bottom())],
            });
        }
        "right_triangle" => {
            g.main(PartGeom::Polygon {
                points: vec![p(r.x, r.y), p(r.right(), r.bottom()), p(r.x, r.bottom())],
            });
        }
        "parallelogram" | "data" => {
            let shear = (r.w * 0.16).min(r.h * 0.55);
            g.main(PartGeom::Polygon {
                points: vec![
                    p(r.x + shear, r.y),
                    p(r.right(), r.y),
                    p(r.right() - shear, r.bottom()),
                    p(r.x, r.bottom()),
                ],
            });
        }
        "trapezoid" => {
            let inset = r.w * 0.18;
            g.main(PartGeom::Polygon {
                points: vec![
                    p(r.x + inset, r.y),
                    p(r.right() - inset, r.y),
                    p(r.right(), r.bottom()),
                    p(r.x, r.bottom()),
                ],
            });
        }
        "pentagon" => {
            let pts = norm_points(
                r,
                &[(0.5, 0.0), (1.0, 0.36), (0.82, 1.0), (0.18, 1.0), (0.0, 0.36)],
            );
            g.main(PartGeom::Polygon { points: pts });
        }
        "hexagon" | "preparation" => {
            let inset = r.w * 0.18;
            let mid = r.y + r.h / 2.0;
            g.main(PartGeom::Polygon {
                points: vec![
                    p(r.x + inset, r.y),
                    p(r.right() - inset, r.y),
                    p(r.right(), mid),
                    p(r.right() - inset, r.bottom()),
                    p(r.x + inset, r.bottom()),
                    p(r.x, mid),
                ],
            });
        }
        "octagon" => {
            let pts = norm_points(
                r,
                &[
                    (0.3, 0.0),
                    (0.7, 0.0),
                    (1.0, 0.3),
                    (1.0, 0.7),
                    (0.7, 1.0),
                    (0.3, 1.0),
                    (0.0, 0.7),
                    (0.0, 0.3),
                ],
            );
            g.main(PartGeom::Polygon { points: pts });
        }
        "star" => {
            let c = r.center();
            let rx = r.w / 2.0;
            let ry = r.h / 2.0;
            let mut pts = Vec::new();
            for i in 0..10 {
                let angle = -std::f64::consts::PI / 2.0 + i as f64 * std::f64::consts::PI / 5.0;
                let f = if i % 2 == 0 { 1.0 } else { 0.44 };
                pts.push(p(c.x + rx * f * angle.cos(), c.y + ry * f * angle.sin()));
            }
            g.main(PartGeom::Polygon { points: pts });
        }
        "cross" => {
            let pts = norm_points(
                r,
                &[
                    (0.34, 0.0),
                    (0.66, 0.0),
                    (0.66, 0.34),
                    (1.0, 0.34),
                    (1.0, 0.66),
                    (0.66, 0.66),
                    (0.66, 1.0),
                    (0.34, 1.0),
                    (0.34, 0.66),
                    (0.0, 0.66),
                    (0.0, 0.34),
                    (0.34, 0.34),
                ],
            );
            g.main(PartGeom::Polygon { points: pts });
        }
        "arrow_right" => {
            let pts = norm_points(
                r,
                &[
                    (0.0, 0.3),
                    (0.62, 0.3),
                    (0.62, 0.06),
                    (1.0, 0.5),
                    (0.62, 0.94),
                    (0.62, 0.7),
                    (0.0, 0.7),
                ],
            );
            g.main(PartGeom::Polygon { points: pts });
            text = Some(Rect::new(r.x, r.y, r.w * 0.6, r.h));
        }
        "terminator" | "start_end" => {
            g.main(PartGeom::Rect {
                rect: r,
                radius: r.h / 2.0,
            });
        }
        "predefined_process" | "subprocess" => {
            g.main(PartGeom::Rect { rect: r, radius });
            let inset = (r.w * 0.12).min(22.0);
            g.detail(PartGeom::Polyline {
                points: vec![p(r.x + inset, r.y), p(r.x + inset, r.bottom())],
            });
            g.detail(PartGeom::Polyline {
                points: vec![p(r.right() - inset, r.y), p(r.right() - inset, r.bottom())],
            });
            text = Some(Rect::new(r.x + inset + 6.0, r.y + 8.0, r.w - 2.0 * inset - 12.0, r.h - 16.0));
        }
        "manual_input" => {
            let pts = vec![
                p(r.x, r.y + r.h * 0.18),
                p(r.right(), r.y),
                p(r.right(), r.bottom()),
                p(r.x, r.bottom()),
            ];
            g.main(PartGeom::Polygon { points: pts });
        }
        "off_page_connector" => {
            let pts = vec![
                p(r.x, r.y),
                p(r.right(), r.y),
                p(r.right(), r.y + r.h * 0.62),
                p(r.center().x, r.bottom()),
                p(r.x, r.y + r.h * 0.62),
            ];
            g.main(PartGeom::Polygon { points: pts });
        }
        "delay" => {
            let mut pts = vec![p(r.x, r.y), p(r.center().x, r.y)];
            pts.extend(arc_points(
                p(r.center().x, r.center().y),
                r.w / 2.0,
                r.h / 2.0,
                -std::f64::consts::PI / 2.0,
                std::f64::consts::PI / 2.0,
                16,
            ));
            pts.push(p(r.x, r.bottom()));
            g.main(PartGeom::Polygon { points: pts });
        }
        "display" => {
            let pts = vec![
                p(r.x + r.w * 0.16, r.y),
                p(r.right(), r.y),
                p(r.right() - r.w * 0.16, r.y + r.h * 0.5),
                p(r.right(), r.bottom()),
                p(r.x, r.bottom()),
                p(r.x + r.w * 0.16, r.y + r.h * 0.5),
            ];
            g.main(PartGeom::Polygon { points: pts });
        }
        "stored_data" => {
            let rr = Rect::new(r.x + r.w * 0.12, r.y, r.w * 0.88, r.h);
            g.main(PartGeom::Rect { rect: rr, radius });
            g.detail(PartGeom::Polyline {
                points: vec![
                    p(r.x + r.w * 0.12, r.y),
                    p(r.x, r.y + r.h * 0.18),
                    p(r.x, r.bottom() - r.h * 0.18),
                    p(r.x + r.w * 0.12, r.bottom()),
                ],
            });
        }
        "cylinder" | "database" | "net_database" => {
            let ry = (r.h * 0.13).min(22.0);
            let bottom = p(r.center().x, r.bottom() - ry);
            // Fill the body separately so its straight top edge is never
            // stroked across the smooth cap.
            let mut body = vec![p(r.x, r.y + ry), p(r.right(), r.y + ry)];
            body.extend(arc_points(
                bottom,
                r.w / 2.0,
                ry,
                0.0,
                std::f64::consts::PI,
                18,
            ));
            g.fill_only(PartGeom::Polygon { points: body });

            // The cap is the only full ellipse: one smooth fill and stroke.
            g.main(PartGeom::Ellipse {
                rect: Rect::new(r.x, r.y, r.w, ry * 2.0),
            });

            // Sides and the lower rim are an open path, so neither the cap's
            // upper arc nor its front rim is painted twice.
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
            g.detail(PartGeom::Polyline { points: outline });
            text = Some(Rect::new(r.x + 10.0, r.y + ry * 2.0 + 4.0, r.w - 20.0, r.h - ry * 2.0 - 12.0));
        }
        "cloud" | "net_cloud" => {
            let pts = norm_points(
                r,
                &[
                    (0.10, 0.74),
                    (0.03, 0.56),
                    (0.15, 0.42),
                    (0.14, 0.28),
                    (0.30, 0.21),
                    (0.40, 0.07),
                    (0.55, 0.11),
                    (0.68, 0.03),
                    (0.79, 0.17),
                    (0.92, 0.21),
                    (0.94, 0.39),
                    (1.0, 0.55),
                    (0.93, 0.71),
                    (0.79, 0.80),
                    (0.62, 0.86),
                    (0.41, 0.87),
                    (0.23, 0.82),
                ],
            );
            g.main(PartGeom::Polygon {
                points: smooth(&pts, 2),
            });
            text = Some(r.inset(20.0));
        }
        "document" => {
            let mut pts = vec![
                p(r.x, r.y),
                p(r.right(), r.y),
                p(r.right(), r.bottom() - r.h * 0.12),
            ];
            let steps = 14;
            for i in 0..=steps {
                let t = i as f64 / steps as f64;
                let x = r.right() - r.w * t;
                let y = r.bottom() - r.h * 0.12
                    + (t * std::f64::consts::TAU * 1.15).sin() * r.h * 0.07;
                pts.push(p(x, y));
            }
            pts.push(p(r.x, r.bottom() - r.h * 0.02));
            g.main(PartGeom::Polygon { points: pts });
        }
        "uml_class" | "uml_interface" => {
            g.main(PartGeom::Rect { rect: r, radius });
            g.tint(PartGeom::Rect {
                rect: Rect::new(r.x, r.y, r.w, 34.0),
                radius: 0.0,
            });
            g.detail(PartGeom::Polyline {
                points: vec![p(r.x, r.y + 34.0), p(r.right(), r.y + 34.0)],
            });
            g.detail(PartGeom::Polyline {
                points: vec![p(r.x, r.y + r.h * 0.62), p(r.right(), r.y + r.h * 0.62)],
            });
            if kind == "uml_interface" {
                g.detail(PartGeom::Ellipse {
                    rect: Rect::new(r.right() - 18.0, r.y + 8.0, 10.0, 10.0),
                });
            }
            text = Some(Rect::new(r.x + 10.0, r.y + 8.0, r.w - 20.0, r.h - 16.0));
        }
        "uml_actor" | "net_user" => {
            let cx = r.center().x;
            let head_r = (r.w.min(r.h) * 0.16).max(6.0);
            g.detail(PartGeom::Ellipse {
                rect: Rect::new(cx - head_r, r.y + 8.0, head_r * 2.0, head_r * 2.0),
            });
            g.detail(PartGeom::Polyline {
                points: vec![
                    p(cx, r.y + 8.0 + head_r * 2.0),
                    p(cx, r.y + r.h * 0.66),
                ],
            });
            g.detail(PartGeom::Polyline {
                points: vec![
                    p(cx - r.w * 0.3, r.y + r.h * 0.34),
                    p(cx + r.w * 0.3, r.y + r.h * 0.34),
                ],
            });
            g.detail(PartGeom::Polyline {
                points: vec![
                    p(cx, r.y + r.h * 0.66),
                    p(cx - r.w * 0.26, r.bottom() - 16.0),
                ],
            });
            g.detail(PartGeom::Polyline {
                points: vec![
                    p(cx, r.y + r.h * 0.66),
                    p(cx + r.w * 0.26, r.bottom() - 16.0),
                ],
            });
            text = Some(Rect::new(r.x, r.bottom() - 16.0, r.w, 16.0));
        }
        "uml_use_case" | "er_attribute" => {
            g.main(PartGeom::Ellipse { rect: r });
        }
        "uml_note" | "note" => {
            let fold = (r.w.min(r.h) * 0.18).min(22.0);
            g.main(PartGeom::Polygon {
                points: vec![
                    p(r.x, r.y),
                    p(r.right() - fold, r.y),
                    p(r.right(), r.y + fold),
                    p(r.right(), r.bottom()),
                    p(r.x, r.bottom()),
                ],
            });
            g.detail(PartGeom::Polyline {
                points: vec![
                    p(r.right() - fold, r.y),
                    p(r.right() - fold, r.y + fold),
                    p(r.right(), r.y + fold),
                ],
            });
            text = Some(Rect::new(r.x + 10.0, r.y + fold + 2.0, r.w - 20.0, r.h - fold - 12.0));
        }
        "uml_package" => {
            let tab = Rect::new(r.x, r.y, (r.w * 0.42).min(100.0), 24.0);
            g.main(PartGeom::Rect { rect: r, radius });
            g.tint(PartGeom::Rect { rect: tab, radius: 2.0 });
            text = Some(Rect::new(r.x + 10.0, r.y + 30.0, r.w - 20.0, r.h - 40.0));
        }
        "uml_component" => {
            g.main(PartGeom::Rect { rect: r, radius });
            for i in 0..2 {
                let y = r.y + r.h * 0.28 + i as f64 * r.h * 0.3;
                g.tint(PartGeom::Rect {
                    rect: Rect::new(r.x - 8.0, y, 20.0, 12.0),
                    radius: 2.0,
                });
            }
            text = Some(Rect::new(r.x + 18.0, r.y + 8.0, r.w - 28.0, r.h - 16.0));
        }
        "uml_state" => {
            g.main(PartGeom::Rect {
                rect: r,
                radius: radius.max(14.0),
            });
        }
        "er_entity" | "er_weak_entity" => {
            g.main(PartGeom::Rect { rect: r, radius });
            g.tint(PartGeom::Rect {
                rect: Rect::new(r.x, r.y, r.w, 32.0),
                radius: 0.0,
            });
            g.detail(PartGeom::Polyline {
                points: vec![p(r.x, r.y + 32.0), p(r.right(), r.y + 32.0)],
            });
            if kind == "er_weak_entity" {
                g.detail(PartGeom::Rect {
                    rect: r.inset(5.0),
                    radius,
                });
            }
            text = Some(Rect::new(r.x + 10.0, r.y + 6.0, r.w - 20.0, r.h - 12.0));
        }
        "org_person" => {
            g.main(PartGeom::Rect {
                rect: r,
                radius: radius.max(10.0),
            });
            let d = (r.h * 0.42).min(r.w * 0.3);
            let cx = r.x + 12.0 + d / 2.0;
            let cy = r.center().y;
            g.tint(PartGeom::Ellipse {
                rect: Rect::new(cx - d / 2.0, cy - d / 2.0, d, d),
            });
            g.detail(PartGeom::Ellipse {
                rect: Rect::new(cx - d / 2.0, cy - d / 2.0, d, d),
            });
            text = Some(Rect::new(r.x + 20.0 + d, r.y + 10.0, r.w - d - 32.0, r.h - 20.0));
        }
        "org_role" => {
            g.main(PartGeom::Rect {
                rect: r,
                radius: radius.max(8.0),
            });
        }
        "org_department" => {
            g.main(PartGeom::Rect { rect: r, radius });
            g.tint(PartGeom::Rect {
                rect: Rect::new(r.x, r.y, r.w, 22.0),
                radius: 0.0,
            });
            text = Some(Rect::new(r.x + 8.0, r.y + 26.0, r.w - 16.0, r.h - 32.0));
        }
        "mind_root" | "mind_branch" | "mind_leaf" => {
            let rr = if kind == "mind_leaf" {
                radius.max(999.0)
            } else {
                radius.max(16.0)
            };
            g.main(PartGeom::Rect { rect: r, radius: rr.min(r.h / 2.0) });
        }
        "wire_window" => {
            g.main(PartGeom::Rect {
                rect: r,
                radius: radius.max(8.0),
            });
            g.tint(PartGeom::Rect {
                rect: Rect::new(r.x, r.y, r.w, 28.0),
                radius: 0.0,
            });
            for i in 0..3 {
                g.accent(PartGeom::Ellipse {
                    rect: Rect::new(r.x + 10.0 + i as f64 * 12.0, r.y + 10.0, 7.0, 7.0),
                });
            }
            text = Some(Rect::new(r.x + 12.0, r.y + 38.0, r.w - 24.0, r.h - 48.0));
        }
        "wire_phone" => {
            g.main(PartGeom::Rect {
                rect: r,
                radius: radius.max(18.0),
            });
            g.detail(PartGeom::Rect {
                rect: Rect::new(r.center().x - 18.0, r.y + 8.0, 36.0, 5.0),
                radius: 3.0,
            });
            text = Some(Rect::new(r.x + 12.0, r.y + 26.0, r.w - 24.0, r.h - 52.0));
        }
        "wire_button" => {
            g.main(PartGeom::Rect {
                rect: r,
                radius: radius.max(6.0),
            });
        }
        "wire_input" => {
            g.main(PartGeom::Rect { rect: r, radius: radius.max(4.0) });
            text = Some(Rect::new(r.x + 12.0, r.y + 4.0, r.w - 24.0, r.h - 8.0));
        }
        "wire_textarea" => {
            g.main(PartGeom::Rect { rect: r, radius: radius.max(4.0) });
            for i in 0..3 {
                let y = r.y + 18.0 + i as f64 * 18.0;
                g.detail(PartGeom::Polyline {
                    points: vec![p(r.x + 12.0, y), p(r.right() - 12.0 - i as f64 * 24.0, y)],
                });
            }
            text = Some(Rect::new(r.x + 12.0, r.y + 4.0, r.w - 24.0, 16.0));
        }
        "wire_checkbox" | "wire_radio" => {
            if kind == "wire_radio" {
                g.detail(PartGeom::Ellipse {
                    rect: Rect::new(r.x + 2.0, r.center().y - 9.0, 18.0, 18.0),
                });
            } else {
                g.detail(PartGeom::Rect {
                    rect: Rect::new(r.x + 2.0, r.center().y - 9.0, 18.0, 18.0),
                    radius: 3.0,
                });
            }
            text = Some(Rect::new(r.x + 28.0, r.y + 4.0, r.w - 32.0, r.h - 8.0));
        }
        "wire_dropdown" => {
            g.main(PartGeom::Rect { rect: r, radius: radius.max(4.0) });
            let cx = r.right() - 18.0;
            let cy = r.center().y;
            g.detail(PartGeom::Polyline {
                points: vec![p(cx - 5.0, cy - 2.0), p(cx, cy + 3.0), p(cx + 5.0, cy - 2.0)],
            });
            text = Some(Rect::new(r.x + 12.0, r.y + 4.0, r.w - 40.0, r.h - 8.0));
        }
        "wire_image" => {
            g.main(PartGeom::Rect { rect: r, radius: radius.max(4.0) });
            g.detail(PartGeom::Polyline {
                points: vec![
                    p(r.x + 8.0, r.bottom() - 8.0),
                    p(r.x + r.w * 0.36, r.y + r.h * 0.48),
                    p(r.x + r.w * 0.58, r.y + r.h * 0.7),
                    p(r.x + r.w * 0.78, r.y + r.h * 0.42),
                    p(r.right() - 8.0, r.bottom() - 8.0),
                ],
            });
            g.detail(PartGeom::Ellipse {
                rect: Rect::new(r.right() - 42.0, r.y + 12.0, 14.0, 14.0),
            });
        }
        "wire_nav" => {
            g.main(PartGeom::Rect { rect: r, radius: radius.max(2.0) });
            for i in 0..3 {
                let x = r.right() - 20.0 - i as f64 * 34.0;
                g.detail(PartGeom::Polyline {
                    points: vec![p(x - 10.0, r.center().y), p(x, r.center().y)],
                });
            }
            text = Some(Rect::new(r.x + 12.0, r.y + 4.0, r.w - 140.0, r.h - 8.0));
        }
        "wire_card" => {
            g.main(PartGeom::Rect {
                rect: r,
                radius: radius.max(8.0),
            });
            g.tint(PartGeom::Rect {
                rect: Rect::new(r.x, r.y, r.w, r.h * 0.45),
                radius: 0.0,
            });
            g.detail(PartGeom::Polyline {
                points: vec![
                    p(r.x + 12.0, r.y + r.h * 0.58),
                    p(r.right() - 12.0, r.y + r.h * 0.58),
                ],
            });
            text = Some(Rect::new(r.x + 12.0, r.y + r.h * 0.6, r.w - 24.0, r.h * 0.34));
        }
        "floor_room" => {
            g.main(PartGeom::Rect { rect: r, radius: 0.0 });
            g.detail(PartGeom::Rect { rect: r.inset(4.0), radius: 0.0 });
            text = Some(Rect::new(r.x + 12.0, r.y + 10.0, r.w - 24.0, 30.0));
        }
        "floor_door" => {
            g.detail(PartGeom::Polyline {
                points: vec![p(r.x, r.center().y), p(r.right(), r.center().y)],
            });
            g.detail(PartGeom::Polyline {
                points: arc_points(p(r.x, r.center().y), r.w, r.w, 0.0, -std::f64::consts::FRAC_PI_2, 12),
            });
        }
        "floor_window" => {
            g.detail(PartGeom::Rect { rect: r, radius: 0.0 });
            g.detail(PartGeom::Polyline {
                points: vec![p(r.x, r.y + r.h * 0.33), p(r.right(), r.y + r.h * 0.33)],
            });
            g.detail(PartGeom::Polyline {
                points: vec![p(r.x, r.y + r.h * 0.66), p(r.right(), r.y + r.h * 0.66)],
            });
        }
        "floor_stairs" => {
            g.main(PartGeom::Rect { rect: r, radius: 0.0 });
            for i in 1..7 {
                let y = r.y + r.h * i as f64 / 7.0;
                g.detail(PartGeom::Polyline {
                    points: vec![p(r.x, y), p(r.right(), y)],
                });
            }
        }
        "floor_table" | "floor_desk" => {
            g.main(PartGeom::Rect {
                rect: r,
                radius: 6.0,
            });
            g.detail(PartGeom::Polyline {
                points: vec![p(r.center().x, r.y + 8.0), p(r.center().x, r.bottom() - 8.0)],
            });
        }
        "floor_plant" => {
            g.main(PartGeom::Ellipse { rect: r });
            g.detail(PartGeom::Polyline {
                points: vec![p(r.center().x, r.y + r.h * 0.25), p(r.center().x, r.bottom() - 8.0)],
            });
            g.detail(PartGeom::Polyline {
                points: vec![
                    p(r.center().x, r.center().y),
                    p(r.x + 8.0, r.y + r.h * 0.3),
                ],
            });
            g.detail(PartGeom::Polyline {
                points: vec![
                    p(r.center().x, r.center().y + 8.0),
                    p(r.right() - 8.0, r.y + r.h * 0.38),
                ],
            });
        }
        "net_server" => {
            g.main(PartGeom::Rect {
                rect: r,
                radius: radius.max(6.0),
            });
            for i in 0..3 {
                let y = r.y + 18.0 + i as f64 * (r.h * 0.2);
                g.detail(PartGeom::Polyline {
                    points: vec![p(r.x + 12.0, y), p(r.right() - 12.0, y)],
                });
                g.accent(PartGeom::Ellipse {
                    rect: Rect::new(r.x + 12.0, y - 8.0, 5.0, 5.0),
                });
            }
            text = Some(Rect::new(r.x + 8.0, r.bottom() - 30.0, r.w - 16.0, 24.0));
        }
        "net_router" => {
            g.main(PartGeom::Rect {
                rect: Rect::new(r.x, r.center().y - r.h * 0.22, r.w, r.h * 0.48),
                radius: radius.max(8.0),
            });
            for i in 0..4 {
                let x = r.x + 20.0 + i as f64 * (r.w - 40.0) / 3.0;
                g.detail(PartGeom::Polyline {
                    points: vec![
                        p(x, r.center().y - r.h * 0.22),
                        p(x, r.y + 8.0),
                    ],
                });
                g.detail(PartGeom::Polyline {
                    points: vec![
                        p(x - 4.0, r.y + 13.0),
                        p(x, r.y + 8.0),
                        p(x + 4.0, r.y + 13.0),
                    ],
                });
            }
            text = Some(Rect::new(r.x + 8.0, r.center().y - 10.0, r.w - 16.0, 20.0));
        }
        "net_firewall" => {
            g.main(PartGeom::Rect { rect: r, radius: 0.0 });
            let rows = 5;
            for i in 1..rows {
                let y = r.y + r.h * i as f64 / rows as f64;
                g.detail(PartGeom::Polyline {
                    points: vec![p(r.x, y), p(r.right(), y)],
                });
                let offset = if i % 2 == 0 { 0.5 } else { 0.0 };
                for j in 0..3 {
                    let x = r.x + r.w * (offset + j as f64) / 3.0;
                    if x > r.x + 1.0 && x < r.right() - 1.0 {
                        g.detail(PartGeom::Polyline {
                            points: vec![p(x, y - r.h / rows as f64), p(x, y)],
                        });
                    }
                }
            }
        }
        "net_laptop" => {
            let screen = Rect::new(r.x + r.w * 0.1, r.y, r.w * 0.8, r.h * 0.72);
            g.main(PartGeom::Rect { rect: screen, radius: 5.0 });
            let base = Rect::new(r.x, r.y + r.h * 0.72, r.w, r.h * 0.16);
            g.main(PartGeom::Rect { rect: base, radius: 3.0 });
            g.detail(PartGeom::Polyline {
                points: vec![
                    p(r.center().x - 20.0, r.y + r.h * 0.72),
                    p(r.center().x + 20.0, r.y + r.h * 0.72),
                ],
            });
            text = Some(Rect::new(r.x + 10.0, r.y + 10.0, r.w - 20.0, r.h * 0.55));
        }
        "net_switch" => {
            g.main(PartGeom::Rect {
                rect: r,
                radius: radius.max(5.0),
            });
            for i in 0..5 {
                let x = r.x + 18.0 + i as f64 * (r.w - 36.0) / 4.0;
                g.accent(PartGeom::Rect {
                    rect: Rect::new(x - 5.0, r.center().y - 4.0, 10.0, 8.0),
                    radius: 2.0,
                });
            }
            text = Some(Rect::new(r.x + 8.0, r.y + 4.0, r.w - 16.0, 20.0));
        }
        "net_printer" => {
            g.main(PartGeom::Rect {
                rect: Rect::new(r.x, r.y + r.h * 0.3, r.w, r.h * 0.5),
                radius: 4.0,
            });
            g.detail(PartGeom::Rect {
                rect: Rect::new(r.x + r.w * 0.2, r.y, r.w * 0.6, r.h * 0.3),
                radius: 2.0,
            });
            g.accent(PartGeom::Rect {
                rect: Rect::new(r.x + r.w * 0.3, r.bottom() - 16.0, r.w * 0.4, 8.0),
                radius: 1.0,
            });
        }
        "venn_circle" => {
            g.main(PartGeom::Ellipse { rect: r });
        }
        "venn_two" => {
            let d = (r.h).min(r.w * 0.62);
            let r1 = Rect::new(r.x, r.center().y - d / 2.0, d, d);
            let r2 = Rect::new(r.right() - d, r.center().y - d / 2.0, d, d);
            g.translucent(PartGeom::Ellipse { rect: r1 });
            g.translucent(PartGeom::Ellipse { rect: r2 });
            g.detail(PartGeom::Ellipse { rect: r1 });
            g.detail(PartGeom::Ellipse { rect: r2 });
            text = Some(Rect::new(r.center().x - d * 0.2, r.center().y - 24.0, d * 0.4, 48.0));
        }
        "venn_three" => {
            let d = (r.h * 0.66).min(r.w * 0.52);
            let r1 = Rect::new(r.center().x - d / 2.0, r.y, d, d);
            let r2 = Rect::new(r.x, r.bottom() - d, d, d);
            let r3 = Rect::new(r.right() - d, r.bottom() - d, d, d);
            for rr in [r1, r2, r3] {
                g.translucent(PartGeom::Ellipse { rect: rr });
            }
            for rr in [r1, r2, r3] {
                g.detail(PartGeom::Ellipse { rect: rr });
            }
            text = Some(Rect::new(r.center().x - 55.0, r.center().y + d * 0.05, 110.0, 40.0));
        }
        "container" => {
            g.main(PartGeom::Rect { rect: r, radius: radius.max(8.0) });
            text = Some(Rect::new(r.x + 12.0, r.y + 10.0, r.w - 24.0, r.h - 20.0));
        }
        "swimlane" => {
            g.main(PartGeom::Rect { rect: r, radius: 0.0 });
            g.tint(PartGeom::Rect {
                rect: Rect::new(r.x, r.y, r.w, 32.0),
                radius: 0.0,
            });
            g.detail(PartGeom::Polyline {
                points: vec![p(r.x, r.y + 32.0), p(r.right(), r.y + 32.0)],
            });
            text = Some(Rect::new(r.x + 10.0, r.y + 4.0, r.w - 20.0, 24.0));
        }
        "pool" => {
            g.main(PartGeom::Rect { rect: r, radius: 0.0 });
            g.tint(PartGeom::Rect {
                rect: Rect::new(r.x, r.y, 34.0, r.h),
                radius: 0.0,
            });
            g.detail(PartGeom::Polyline {
                points: vec![p(r.x + 34.0, r.y), p(r.x + 34.0, r.bottom())],
            });
            text = Some(Rect::new(r.x + 42.0, r.y + 10.0, r.w - 52.0, r.h - 20.0));
        }
        "card" => {
            g.main(PartGeom::Rect {
                rect: r,
                radius: radius.max(8.0),
            });
            g.tint(PartGeom::Rect {
                rect: Rect::new(r.x, r.y, r.w, r.h * 0.32),
                radius: 0.0,
            });
            g.detail(PartGeom::Polyline {
                points: vec![p(r.x, r.y + r.h * 0.32), p(r.right(), r.y + r.h * 0.32)],
            });
            text = Some(Rect::new(r.x + 12.0, r.y + r.h * 0.35, r.w - 24.0, r.h * 0.58));
        }
        "frame" => {
            g.detail(PartGeom::Rect { rect: r, radius: radius.max(8.0) });
            text = None;
        }
        "sticky" => {
            g.main(PartGeom::Rect {
                rect: r,
                radius: style.radius.max(3.0),
            });
            let fold = 16.0;
            g.detail(PartGeom::Polyline {
                points: vec![
                    p(r.right() - fold, r.bottom()),
                    p(r.right(), r.bottom() - fold),
                ],
            });
            text = Some(Rect::new(r.x + 14.0, r.y + 12.0, r.w - 28.0, r.h - 24.0));
        }
        "sticky_dot" => {
            g.main(PartGeom::Ellipse { rect: r });
        }
        "check" => {
            g.detail(PartGeom::Polyline {
                points: vec![
                    p(r.x + r.w * 0.18, r.y + r.h * 0.52),
                    p(r.x + r.w * 0.42, r.y + r.h * 0.76),
                    p(r.x + r.w * 0.84, r.y + r.h * 0.24),
                ],
            });
            text = None;
        }
        "line" | "arrow" | "double_arrow" | "dashed_line" => {
            let a = p(r.x + 4.0, r.center().y);
            let b = p(r.right() - 4.0, r.center().y);
            g.detail(PartGeom::Polyline { points: vec![a, b] });
            if kind == "arrow" || kind == "double_arrow" {
                let pts = arrow_polygon(b, p(1.0, 0.0), 10.0, 6.0);
                g.accent(PartGeom::Polygon { points: pts.to_vec() });
            }
            if kind == "double_arrow" {
                let pts = arrow_polygon(a, p(-1.0, 0.0), 10.0, 6.0);
                g.accent(PartGeom::Polygon { points: pts.to_vec() });
            }
            text = None;
        }
        _ => {
            if let Some(extra) = crate::geometry_extra::shape_geometry_extra(kind, r, style) {
                return extra;
            }
            g.main(PartGeom::Rect { rect: r, radius });
        }
    }

    g.text_rect = text;
    g
}

pub fn arrow_polygon(tip: Point, dir: Point, length: f64, width: f64) -> [Point; 3] {
    let d = dir.normalized();
    let back = tip.sub(d.scale(length));
    let n = p(-d.y, d.x).scale(width / 2.0);
    [tip, back.add(n), back.sub(n)]
}

pub fn diamond_polygon(tip: Point, dir: Point, length: f64, width: f64) -> [Point; 4] {
    let d = dir.normalized();
    let mid = tip.sub(d.scale(length / 2.0));
    let back = tip.sub(d.scale(length));
    let n = p(-d.y, d.x).scale(width / 2.0);
    [tip, mid.add(n), back, mid.sub(n)]
}

pub fn circle_arrow(tip: Point, dir: Point, radius: f64) -> (Point, f64) {
    let d = dir.normalized();
    (tip.sub(d.scale(radius)), radius)
}

// ---------------------------------------------------------------------------
// Connectors
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub enum RoutePath {
    Polyline(Vec<Point>),
    Cubic([Point; 4]),
}

impl RoutePath {
    pub fn sample(&self, count: usize) -> Vec<Point> {
        match self {
            RoutePath::Polyline(points) => points.clone(),
            RoutePath::Cubic(c) => {
                let mut out = Vec::with_capacity(count + 1);
                for i in 0..=count {
                    let t = i as f64 / count as f64;
                    out.push(cubic_point(c, t));
                }
                out
            }
        }
    }

    pub fn midpoint(&self) -> Point {
        let pts = self.sample(40);
        point_at_fraction(&pts, 0.5)
    }

    pub fn start(&self) -> Point {
        match self {
            RoutePath::Polyline(points) => *points.first().unwrap_or(&Point::default()),
            RoutePath::Cubic(c) => c[0],
        }
    }

    pub fn end(&self) -> Point {
        match self {
            RoutePath::Polyline(points) => *points.last().unwrap_or(&Point::default()),
            RoutePath::Cubic(c) => c[3],
        }
    }

    pub fn direction_at_end(&self) -> Point {
        let pts = self.sample(24);
        if pts.len() < 2 {
            return p(1.0, 0.0);
        }
        pts[pts.len() - 1].sub(pts[pts.len() - 2]).normalized()
    }

    pub fn direction_at_start(&self) -> Point {
        let pts = self.sample(24);
        if pts.len() < 2 {
            return p(1.0, 0.0);
        }
        pts[0].sub(pts[1]).normalized()
    }

    pub fn distance_to(&self, point: Point) -> f64 {
        let pts = self.sample(28);
        pts.windows(2)
            .map(|w| distance_to_segment(point, w[0], w[1]))
            .fold(f64::INFINITY, f64::min)
    }

    /// A nice anchor for a connector label.
    pub fn label_position(&self) -> Point {
        self.midpoint()
    }
}

pub fn cubic_point(c: &[Point; 4], t: f64) -> Point {
    let mt = 1.0 - t;
    c[0].scale(mt * mt * mt)
        .add(c[1].scale(3.0 * mt * mt * t))
        .add(c[2].scale(3.0 * mt * t * t))
        .add(c[3].scale(t * t * t))
}

pub fn point_at_fraction(points: &[Point], frac: f64) -> Point {
    if points.is_empty() {
        return Point::default();
    }
    if points.len() == 1 {
        return points[0];
    }
    let lengths: Vec<f64> = points.windows(2).map(|w| w[0].distance(w[1])).collect();
    let total: f64 = lengths.iter().sum();
    if total <= 0.001 {
        return points[0];
    }
    let target = total * frac.clamp(0.0, 1.0);
    let mut walked = 0.0;
    for (i, len) in lengths.iter().enumerate() {
        if walked + len >= target {
            let t = (target - walked) / len;
            return points[i].lerp(points[i + 1], t);
        }
        walked += len;
    }
    *points.last().unwrap()
}

pub fn distance_to_segment(p: Point, a: Point, b: Point) -> f64 {
    let ab = b.sub(a);
    let len2 = ab.x * ab.x + ab.y * ab.y;
    if len2 < 0.0001 {
        return p.distance(a);
    }
    let t = ((p.x - a.x) * ab.x + (p.y - a.y) * ab.y) / len2;
    let t = t.clamp(0.0, 1.0);
    p.distance(a.add(ab.scale(t)))
}

fn resolve_endpoint(
    page: &Page,
    endpoint: &Endpoint,
    other: Option<Point>,
    fallback: Point,
) -> (Point, Anchor) {
    match endpoint {
        Endpoint::Attached { node, side } => {
            if let Some(n) = page.node(node) {
                let anchor = n.anchor_point(*side, other);
                (anchor, *side)
            } else {
                (fallback, Anchor::Auto)
            }
        }
        Endpoint::Point { x, y } => (p(*x, *y), Anchor::Auto),
        Endpoint::None => (fallback, Anchor::Auto),
    }
}

fn side_dir(side: Anchor) -> Point {
    match side {
        Anchor::Top => p(0.0, -1.0),
        Anchor::Bottom => p(0.0, 1.0),
        Anchor::Left => p(-1.0, 0.0),
        Anchor::Right => p(1.0, 0.0),
        Anchor::Auto => p(1.0, 0.0),
    }
}

fn side_towards(node: &Node, target: Point) -> Anchor {
    let c = node.center();
    let dx = target.x - c.x;
    let dy = target.y - c.y;
    if dx.abs() >= dy.abs() {
        if dx >= 0.0 {
            Anchor::Right
        } else {
            Anchor::Left
        }
    } else if dy >= 0.0 {
        Anchor::Bottom
    } else {
        Anchor::Top
    }
}

/// Route a connector in world space. Attached endpoints follow their shapes.
pub fn connector_route(page: &Page, connector: &Connector) -> RoutePath {
    let from_node = connector.from.node().and_then(|id| page.node(id));
    let to_node = connector.to.node().and_then(|id| page.node(id));
    let from_guess = from_node
        .map(|n| n.center())
        .unwrap_or_else(|| Point::new(0.0, 0.0));
    let to_guess = to_node
        .map(|n| n.center())
        .unwrap_or_else(|| Point::new(240.0, 0.0));

    let (a, mut from_side) = resolve_endpoint(page, &connector.from, Some(to_guess), from_guess);
    let (b, mut to_side) = resolve_endpoint(page, &connector.to, Some(from_guess), to_guess);

    if from_side == Anchor::Auto {
        if let Some(n) = from_node {
            from_side = side_towards(n, b);
        }
    }
    if to_side == Anchor::Auto {
        if let Some(n) = to_node {
            to_side = side_towards(n, a);
        }
    }
    if from_side == Anchor::Auto {
        from_side = Anchor::Right;
    }
    if to_side == Anchor::Auto {
        to_side = Anchor::Left;
    }

    // Re-resolve attached points now that we know which side to leave from.
    let a = match &connector.from {
        Endpoint::Attached { node, side } => {
            let s = if *side == Anchor::Auto { from_side } else { *side };
            page.node(node)
                .map(|n| n.anchor_point(s, Some(b)))
                .unwrap_or(a)
        }
        _ => a,
    };
    let b = match &connector.to {
        Endpoint::Attached { node, side } => {
            let s = if *side == Anchor::Auto { to_side } else { *side };
            page.node(node)
                .map(|n| n.anchor_point(s, Some(a)))
                .unwrap_or(b)
        }
        _ => b,
    };

    match connector.routing {
        Routing::Straight => RoutePath::Polyline(vec![a, b]),
        Routing::Curved => {
            let d1 = side_dir(from_side);
            let d2 = side_dir(to_side);
            let dist = a.distance(b).max(60.0);
            let offset = (dist * (0.34 + connector.curvature.clamp(-0.5, 1.0) * 0.2)).max(36.0);
            RoutePath::Cubic([
                a,
                a.add(d1.scale(offset)),
                b.add(d2.scale(offset)),
                b,
            ])
        }
        Routing::Elbow => {
            let d1 = side_dir(from_side);
            let d2 = side_dir(to_side);
            let stub = 20.0;
            let p1 = a.add(d1.scale(stub));
            let p2 = b.add(d2.scale(stub));
            let mut pts = vec![a, p1];
            let d1h = d1.x.abs() > 0.5;
            let d2h = d2.x.abs() > 0.5;
            if d1h && d2h {
                let mx = (p1.x + p2.x) / 2.0;
                pts.push(p(mx, p1.y));
                pts.push(p(mx, p2.y));
            } else if !d1h && !d2h {
                let my = (p1.y + p2.y) / 2.0;
                pts.push(p(p1.x, my));
                pts.push(p(p2.x, my));
            } else if d1h {
                pts.push(p(p2.x, p1.y));
            } else {
                pts.push(p(p1.x, p2.y));
            }
            pts.push(p2);
            pts.push(b);
            RoutePath::Polyline(simplify(pts))
        }
    }
}

fn simplify(points: Vec<Point>) -> Vec<Point> {
    let mut out: Vec<Point> = Vec::new();
    for p in points {
        if out
            .last()
            .map(|q| q.distance(p) < 0.01)
            .unwrap_or(false)
        {
            continue;
        }
        if out.len() >= 2 {
            let a = out[out.len() - 2];
            let b = out[out.len() - 1];
            let cross = (b.x - a.x) * (p.y - b.y) - (b.y - a.y) * (p.x - b.x);
            if cross.abs() < 0.01 {
                out.pop();
            }
        }
        out.push(p);
    }
    out
}

/// The attachment point used for a connector endpoint, useful for handles.
pub fn connector_endpoints(page: &Page, connector: &Connector) -> (Point, Point) {
    let route = connector_route(page, connector);
    (route.start(), route.end())
}

pub fn endpoint_handle(page: &Page, connector: &Connector, which: EndpointEnd) -> Option<Point> {
    let node_id = match which {
        EndpointEnd::Start => connector.from.node(),
        EndpointEnd::End => connector.to.node(),
    }?;
    let node = page.node(node_id)?;
    let other = match which {
        EndpointEnd::Start => connector.to.node().and_then(|id| page.node(id)).map(|n| n.center()),
        EndpointEnd::End => connector.from.node().and_then(|id| page.node(id)).map(|n| n.center()),
    };
    let side = match which {
        EndpointEnd::Start => match &connector.from {
            Endpoint::Attached { side, .. } => *side,
            _ => Anchor::Auto,
        },
        EndpointEnd::End => match &connector.to {
            Endpoint::Attached { side, .. } => *side,
            _ => Anchor::Auto,
        },
    };
    Some(node.anchor_point(side, other.or_else(|| Some(node.center()))))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndpointEnd {
    Start,
    End,
}

/// Bounding box of a selection of nodes.
pub fn selection_bounds(page: &Page, ids: &[String]) -> Option<Rect> {
    let mut iter = ids.iter().filter_map(|id| page.node(id));
    let first = iter.next()?;
    let mut r = first.rotated_bounds();
    for n in iter {
        r = r.union(n.rotated_bounds());
    }
    Some(r)
}

/// Rotate a point around a bounding box centre (for resize handles on rotated objects).
pub fn unrotate_bounds(node: &Node) -> Rect {
    let r = node.rect();
    if node.rotation.abs() < 0.01 {
        return r;
    }
    let c = r.center();
    let corners = r
        .corners()
        .map(|pt| rotate_point(pt, c, -node.rotation));
    Rect::from_points(&corners)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Style;

    #[test]
    fn fixed_ratio_glyphs_are_centred_inside_extreme_boxes() {
        let r = fit_intrinsic_rect("uml_actor", Rect::new(0.0, 0.0, 800.0, 100.0));
        assert!((r.w / r.h - 80.0 / 130.0).abs() < 1e-9);
        assert!((r.h - 100.0).abs() < 1e-9);
        assert!(r.x > 0.0 && r.right() < 800.0);
    }

    #[test]
    fn parametric_shapes_still_fill_their_box() {
        let r = Rect::new(0.0, 0.0, 800.0, 100.0);
        assert_eq!(fit_intrinsic_rect("rectangle", r), r);
        assert_eq!(
            fit_intrinsic_rect("wire_input", Rect::new(0.0, 0.0, 200.0, 44.0)),
            Rect::new(0.0, 0.0, 200.0, 44.0)
        );
    }

    #[test]
    fn fixed_axis_shapes_keep_their_cross_axis_size() {
        let input = fit_intrinsic_rect("wire_input", Rect::new(0.0, 0.0, 300.0, 200.0));
        assert_eq!(input, Rect::new(0.0, 78.0, 300.0, 44.0));
        let lifeline = fit_intrinsic_rect("seq_lifeline", Rect::new(0.0, 0.0, 200.0, 260.0));
        assert_eq!(lifeline, Rect::new(96.0, 0.0, 8.0, 260.0));
    }

    #[test]
    fn cylinder_strokes_the_cap_and_outer_rim_once() {
        let g = shape_geometry(
            "database",
            Rect::new(0.0, 0.0, 160.0, 200.0),
            &Style::default(),
        );
        let stroked: Vec<&ShapePart> = g
            .parts
            .iter()
            .filter(|part| matches!(part.role, PartRole::Main | PartRole::Detail))
            .collect();
        assert_eq!(stroked.len(), 2, "one cap and one side/bottom outline");
        assert!(matches!(stroked[0].geom, PartGeom::Ellipse { .. }));
        assert!(matches!(stroked[1].geom, PartGeom::Polyline { .. }));
        assert!(
            g.parts.iter().any(|part| part.role == PartRole::FillOnly
                && matches!(part.geom, PartGeom::Polygon { .. })),
            "the body fill must not add a second stroked polygon"
        );
    }

    #[test]
    fn actor_geometry_keeps_arms_below_the_neck_in_a_wide_box() {
        let g = shape_geometry("uml_actor", Rect::new(0.0, 0.0, 800.0, 100.0), &Style::default());
        let head = g.parts.iter().find_map(|part| match &part.geom {
            PartGeom::Ellipse { rect } => Some(*rect),
            _ => None,
        }).expect("actor head");
        let body = g.parts.iter().find_map(|part| match &part.geom {
            PartGeom::Polyline { points } if points.len() == 2 && (points[0].x - points[1].x).abs() < 1.0 => {
                Some((points[0], points[1]))
            }
            _ => None,
        }).expect("actor body");
        assert!(body.0.y >= head.bottom() - 1e-6);
    }
}
