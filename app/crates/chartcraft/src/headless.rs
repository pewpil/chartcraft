//! A small, dependency-light offscreen renderer used by `--screenshot`.
//!
//! Opening a real window during a build check is unreliable: a compositor may
//! place the window on a hidden workspace and stop delivering redraws, leaving
//! a blank capture. Instead we run the same app for 120 egui frames against a
//! bare context and rasterise the final tessellated frame ourselves. The result
//! is the app's picture, produced deterministically and without taking focus.

use crate::app::{ChartCraftApp, Startup};
use crate::theme;
use egui::epaint::{Primitive, TextureId, Vertex};
use egui::{ColorImage, Pos2, Rect, Vec2};
use std::path::Path;

const WIDTH: usize = 1440;
const HEIGHT: usize = 900;

pub fn run(path: &Path, mut startup: Startup) -> Result<(), String> {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(1.0);
    theme::install_fonts(&ctx);
    startup.screenshot = Some(path.to_path_buf());
    if startup.theme.is_none() {
        startup.theme = Some("light".into());
    }
    let mut app = ChartCraftApp::new_with_ctx(&ctx, startup);
    // The normal in-window capture is not needed here; this renderer owns the
    // output. Keep the rest of the startup (sample board, panels) intact.
    app.screenshot = None;
    if let Some(path) = path.parent() {
        let _ = std::fs::create_dir_all(path);
    }

    let mut last_triangles = Vec::new();
    let mut last_ppp = 1.0;
    let mut last_tex: Option<(usize, usize, Vec<[u8; 4]>)> = None;
    for frame in 0..130 {
        let mut input = egui::RawInput::default();
        input.screen_rect = Some(Rect::from_min_size(
            Pos2::ZERO,
            Vec2::new(WIDTH as f32, HEIGHT as f32),
        ));
        input.time = Some(frame as f64 / 60.0);
        input.focused = true;
        input.modifiers = egui::Modifiers::default();
        let output = ctx.run(input, |ctx| {
            app.update_impl(ctx);
        });
        if frame >= 118 {
            last_ppp = output.pixels_per_point;
            let primitives = ctx.tessellate(output.shapes.clone(), last_ppp);
            last_triangles = primitives
                .into_iter()
                .filter_map(|p| match p.primitive {
                    Primitive::Mesh(mesh) => Some((mesh, p.clip_rect)),
                    Primitive::Callback(_) => None,
                })
                .collect();
            let image = ctx.fonts(|f| f.image());
            last_tex = Some(color_image_to_rgba(&image));
        }
    }
    let (tw, th, tex) = last_tex.ok_or_else(|| "no frame was rendered".to_string())?;

    let mut canvas = vec![[250u8, 251, 252, 255]; WIDTH * HEIGHT];
    for (mesh, clip) in last_triangles {
        raster_mesh(&mesh, clip, last_ppp, &tex, tw, th, &mut canvas);
    }

    let mut bytes = Vec::with_capacity(WIDTH * HEIGHT * 4);
    for px in canvas {
        bytes.extend_from_slice(&px);
    }
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    image::save_buffer_with_format(
        path,
        &bytes,
        WIDTH as u32,
        HEIGHT as u32,
        image::ColorType::Rgba8,
        image::ImageFormat::Png,
    )
    .map_err(|e| format!("could not save screenshot: {e}"))?;
    Ok(())
}

fn color_image_to_rgba(image: &ColorImage) -> (usize, usize, Vec<[u8; 4]>) {
    let (w, h) = (image.size[0], image.size[1]);
    let mut out = Vec::with_capacity(w * h);
    for p in &image.pixels {
        out.push([p.r(), p.g(), p.b(), p.a()]);
    }
    (w, h, out)
}

fn raster_mesh(
    mesh: &egui::epaint::Mesh,
    clip: Rect,
    ppp: f32,
    tex: &[[u8; 4]],
    tw: usize,
    th: usize,
    canvas: &mut [[u8; 4]],
) {
    let clip_min_x = (clip.min.x * ppp).floor().max(0.0) as i32;
    let clip_min_y = (clip.min.y * ppp).floor().max(0.0) as i32;
    let clip_max_x = (clip.max.x * ppp).ceil().min(WIDTH as f32) as i32;
    let clip_max_y = (clip.max.y * ppp).ceil().min(HEIGHT as f32) as i32;
    if clip_max_x <= clip_min_x || clip_max_y <= clip_min_y {
        return;
    }
    let use_tex = mesh.texture_id == TextureId::Managed(0) && tw > 0 && th > 0;

    for tri in mesh.indices.chunks_exact(3) {
        let (Some(a), Some(b), Some(c)) = (
            mesh.vertices.get(tri[0] as usize),
            mesh.vertices.get(tri[1] as usize),
            mesh.vertices.get(tri[2] as usize),
        ) else {
            continue;
        };
        raster_triangle(
            a, b, c, use_tex, tex, tw, th, clip_min_x, clip_min_y, clip_max_x, clip_max_y, ppp,
            canvas,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn raster_triangle(
    a: &Vertex,
    b: &Vertex,
    c: &Vertex,
    use_tex: bool,
    tex: &[[u8; 4]],
    tw: usize,
    th: usize,
    clip_min_x: i32,
    clip_min_y: i32,
    clip_max_x: i32,
    clip_max_y: i32,
    ppp: f32,
    canvas: &mut [[u8; 4]],
) {
    let ax = a.pos.x * ppp;
    let ay = a.pos.y * ppp;
    let bx = b.pos.x * ppp;
    let by = b.pos.y * ppp;
    let cx = c.pos.x * ppp;
    let cy = c.pos.y * ppp;
    let area = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
    if area.abs() < 0.0001 {
        return;
    }
    let min_x = ax.min(bx).min(cx).floor() as i32;
    let max_x = ax.max(bx).max(cx).ceil() as i32;
    let min_y = ay.min(by).min(cy).floor() as i32;
    let max_y = ay.max(by).max(cy).ceil() as i32;
    let x0 = min_x.max(clip_min_x).max(0);
    let x1 = max_x.min(clip_max_x).min(WIDTH as i32);
    let y0 = min_y.max(clip_min_y).max(0);
    let y1 = max_y.min(clip_max_y).min(HEIGHT as i32);
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let inv_area = 1.0 / area;
    let ca = a.color.to_array();
    let cb = b.color.to_array();
    let cc = c.color.to_array();

    for y in y0..y1 {
        let py = y as f32 + 0.5;
        for x in x0..x1 {
            let px = x as f32 + 0.5;
            let w0 = ((bx - px) * (cy - py) - (by - py) * (cx - px)) * inv_area;
            let w1 = ((cx - px) * (ay - py) - (cy - py) * (ax - px)) * inv_area;
            let w2 = 1.0 - w0 - w1;
            if w0 < -0.0005 || w1 < -0.0005 || w2 < -0.0005 {
                continue;
            }
            let mut r = ca[0] as f32 * w0 + cb[0] as f32 * w1 + cc[0] as f32 * w2;
            let mut g = ca[1] as f32 * w0 + cb[1] as f32 * w1 + cc[1] as f32 * w2;
            let mut bch = ca[2] as f32 * w0 + cb[2] as f32 * w1 + cc[2] as f32 * w2;
            let mut alpha = ca[3] as f32 * w0 + cb[3] as f32 * w1 + cc[3] as f32 * w2;
            if use_tex {
                let u = (a.uv.x * w0 + b.uv.x * w1 + c.uv.x * w2).clamp(0.0, 1.0);
                let v = (a.uv.y * w0 + b.uv.y * w1 + c.uv.y * w2).clamp(0.0, 1.0);
                let tx = u * (tw.saturating_sub(1)) as f32;
                let ty = v * (th.saturating_sub(1)) as f32;
                let ix = tx.round() as usize;
                let iy = ty.round() as usize;
                if let Some(p) = tex.get(iy.min(th.saturating_sub(1)) * tw + ix.min(tw.saturating_sub(1))) {
                    let ta = p[3] as f32 / 255.0;
                    r *= p[0] as f32 / 255.0;
                    g *= p[1] as f32 / 255.0;
                    bch *= p[2] as f32 / 255.0;
                    alpha *= ta;
                }
            }
            if alpha <= 0.5 {
                continue;
            }
            let idx = y as usize * WIDTH + x as usize;
            let dst = &mut canvas[idx];
            let sa = (alpha / 255.0).clamp(0.0, 1.0);
            let inv = 1.0 - sa;
            // Vertex colours in egui are premultiplied sRGBA; composite over
            // the opaque canvas.
            dst[0] = (r + dst[0] as f32 * inv).round().clamp(0.0, 255.0) as u8;
            dst[1] = (g + dst[1] as f32 * inv).round().clamp(0.0, 255.0) as u8;
            dst[2] = (bch + dst[2] as f32 * inv).round().clamp(0.0, 255.0) as u8;
            dst[3] = 255;
        }
    }
}
