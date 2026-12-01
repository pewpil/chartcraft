//! Infinite canvas: painting, hit testing, selection, drawing tools,
//! snapping, rulers and presentation mode.

use std::collections::HashMap;

use egui::{
    pos2, vec2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui,
    Vec2,
};
use base64::Engine;

use chartcraft_core::commands;
use chartcraft_core::geometry::{
    self, arrow_polygon, circle_arrow, connector_route, diamond_polygon, PartGeom, PartRole,
};
use chartcraft_core::model::{
    Anchor, Arrow, Connector, Document, Endpoint, Fill, Node, NodeKind, Page, Point,
    Rect as WRect, Routing, Style, TextAlign, VAlign,
};
use chartcraft_core::shapes_extra::{natural_aspect, resize_rule, ResizeRule};

use crate::app::{Drag, Guide, Handle, ChartCraftApp, TextEditor, Tool};
use crate::icons::{self, Icon};
use crate::theme::{self, Theme};

#[derive(Clone, Copy)]
struct Map {
    canvas: Rect,
    pan: Vec2,
    zoom: f32,
    rotation: f64,
    center: Point,
}

impl Map {
    fn new(app: &ChartCraftApp, canvas: Rect, node: Option<&Node>) -> Self {
        Self {
            canvas,
            pan: app.view_pan,
            zoom: app.view_zoom,
            rotation: node.map(|n| n.rotation).unwrap_or(0.0),
            center: node.map(|n| n.center()).unwrap_or(Point::default()),
        }
    }

    fn p(&self, p: Point) -> Pos2 {
        let p = if self.rotation.abs() > 0.01 {
            p.rotate_around(self.center, self.rotation)
        } else {
            p
        };
        self.canvas.min
            + self.pan
            + vec2(p.x as f32 * self.zoom, p.y as f32 * self.zoom)
    }

    fn rect(&self, r: WRect) -> Rect {
        Rect::from_min_max(self.p(WRec::min(r)), self.p(WRec::max(r)))
    }

    fn len(&self, n: f64) -> f32 {
        (n * self.zoom as f64) as f32
    }
}

// Local aliases so geometry code stays readable.
#[allow(non_snake_case)]
mod WRec {
    use chartcraft_core::model::{Point, Rect};
    pub fn min(r: Rect) -> Point {
        Point::new(r.x, r.y)
    }
    pub fn max(r: Rect) -> Point {
        Point::new(r.right(), r.bottom())
    }
}

impl ChartCraftApp {
    // -----------------------------------------------------------------------
    // Canvas entry point
    // -----------------------------------------------------------------------

    pub fn canvas(&mut self, ui: &mut Ui, total: Rect) {
        let t = self.theme();
        let painter = ui.painter_at(total);
        let page_for_bg = self.doc.page_or_first();
        let bg = t.effective_page_bg(&page_for_bg.background);
        painter.rect_filled(total, CornerRadius::ZERO, bg);

        let inner = if self.show_rulers && !self.presenting {
            Rect::from_min_max(total.min + vec2(18.0, 18.0), total.max)
        } else {
            total
        };
        if inner.width() < 20.0 || inner.height() < 20.0 {
            return;
        }
        if self.needs_fit {
            self.fit_view(inner);
        }

        let response = ui.allocate_rect(inner, Sense::click_and_drag());
        self.handle_zoom_pan(ui, inner, &response);

        // Keep image textures in step with the page.
        self.ensure_textures(ui.ctx());

        let page = self.doc.page_or_first().clone();
        let selected = self.selection.clone();
        let selected_connectors = self.selected_connectors.clone();

        let content_painter = painter.with_clip_rect(inner);
        if self.show_grid && page.grid {
            self.paint_grid(&content_painter, inner, &page, &t);
        }
        self.paint_page(&content_painter, ui.ctx(), inner, &page, &t);

        if !self.presenting {
            self.paint_hover_and_selection(&content_painter, inner, &page, &t, &selected, &selected_connectors);
            self.paint_guides(&content_painter, inner, &t);
            self.paint_comment_pins(&content_painter, inner, &page, &t);
        }

        if self.show_rulers && !self.presenting {
            self.paint_rulers(&painter, total, inner, &t);
        }

        if !self.presenting {
            self.paint_text_editor(ui, inner, &t);
        }

        if self.editing.is_none() {
            self.handle_pointer(ui, inner, &response, &page);
        } else if let Some(editor) = self.editing.clone() {
            // Clicking outside the editor commits it. The click itself is
            // intentionally swallowed so it does not move the object.
            if ui.ctx().input(|i| i.pointer.any_pressed()) {
                let node_rect = self
                    .doc
                    .node(&editor.node)
                    .map(|n| self_node_screen(self, inner, n))
                    .unwrap_or(Rect::NOTHING);
                let pointer = ui.ctx().input(|i| i.pointer.interact_pos()).unwrap_or(Pos2::ZERO);
                if !node_rect.expand(6.0).contains(pointer) {
                    self.commit_text();
                }
            }
        }

        if !self.presenting {
            let ctx = ui.ctx().clone();
            self.canvas_shortcuts(&ctx, inner);
        }

        // Double-click to edit text or create text on empty canvas.
        if self.editing.is_none() && response.double_clicked() && !self.presenting {
            let pointer = ui.ctx().input(|i| i.pointer.interact_pos()).unwrap_or(Pos2::ZERO);
            if let Some(id) = self.hit_node(inner, pointer) {
                self.begin_text_edit(&id);
            } else {
                self.create_text_at(inner, pointer);
            }
        }

        // Right-click menu.
        let pointer = ui.ctx().input(|i| i.pointer.interact_pos()).unwrap_or(Pos2::ZERO);
        if response.secondary_clicked() {
            self.context_menu_world = self.screen_to_world(inner, pointer);
        }
        let world = self.context_menu_world;
        let has_selection = !self.selection.is_empty() || !self.selected_connectors.is_empty();
        let _ = response.context_menu(|ui| {
            ui.set_min_width(190.0);
            if ui.add_enabled(!self.clipboard.is_empty(), egui::Button::new("Paste")).clicked() {
                self.paste_clipboard();
                ui.close();
            }
            if ui.button("Select all").clicked() {
                self.select_all();
                ui.close();
            }
            ui.separator();
            if ui.button("Add sticky note here").clicked() {
                self.run(
                    "sticky.add",
                    serde_json::json!({
                        "text": "New idea",
                        "x": world.x - 85.0,
                        "y": world.y - 85.0,
                        "w": 170.0,
                        "h": 170.0,
                        "color": "#fff3d9"
                    }),
                );
                ui.close();
            }
            if ui.button("Add text here").clicked() {
                self.run(
                    "text.add",
                    serde_json::json!({
                        "text": "Text",
                        "x": world.x,
                        "y": world.y,
                        "w": 260.0,
                        "h": 40.0,
                        "size": 18.0
                    }),
                );
                ui.close();
            }
            if ui.button("Fit to screen").clicked() {
                self.needs_fit = true;
                ui.close();
            }
            if has_selection {
                ui.separator();
                if ui.button("Duplicate").clicked() {
                    self.duplicate_selection();
                    ui.close();
                }
                if ui.button("Delete").clicked() {
                    self.delete_selection();
                    ui.close();
                }
                if self.selection.len() > 1 && ui.button("Group").clicked() {
                    self.group_selection();
                    ui.close();
                }
                ui.separator();
                if ui.button("Bring to front").clicked() {
                    let ids = self.selection.clone();
                    self.run("shape.order", serde_json::json!({"ids": ids, "mode": "front"}));
                    ui.close();
                }
                if ui.button("Send to back").clicked() {
                    let ids = self.selection.clone();
                    self.run("shape.order", serde_json::json!({"ids": ids, "mode": "back"}));
                    ui.close();
                }
            }
        });
    }

    // -----------------------------------------------------------------------
    // Zoom, pan and shortcuts
    // -----------------------------------------------------------------------

    fn handle_zoom_pan(&mut self, ui: &mut Ui, inner: Rect, response: &egui::Response) {
        let ctx = ui.ctx();
        let pointer = ctx.input(|i| i.pointer.interact_pos()).unwrap_or(Pos2::ZERO);
        let over = inner.contains(pointer) && (response.hovered() || self.drag.is_some());
        let (scroll, zoom_delta, ctrl) = ctx.input(|i| {
            (
                i.smooth_scroll_delta,
                i.zoom_delta(),
                i.modifiers.command || i.modifiers.ctrl,
            )
        });
        if over {
            if (zoom_delta - 1.0).abs() > 0.001 {
                self.zoom_at(inner, pointer, zoom_delta);
            } else if scroll != Vec2::ZERO {
                if ctrl {
                    let factor = (scroll.y * 0.0025).exp();
                    self.zoom_at(inner, pointer, factor);
                } else {
                    self.view_pan += scroll;
                }
            }
        }

        let space = ctx.input(|i| i.key_down(egui::Key::Space));
        let middle_pressed = ctx.input(|i| i.pointer.button_pressed(egui::PointerButton::Middle));
        let primary_pressed = ctx.input(|i| i.pointer.button_pressed(egui::PointerButton::Primary));
        if middle_pressed && inner.contains(pointer) {
            self.drag = Some(Drag::Pan {
                start: pointer,
                pan: self.view_pan,
            });
        } else if primary_pressed
            && inner.contains(pointer)
            && response.hovered()
            && (space || self.tool == Tool::Pan)
            && self.editing.is_none()
        {
            self.drag = Some(Drag::Pan {
                start: pointer,
                pan: self.view_pan,
            });
        }

        let middle_released = ctx.input(|i| i.pointer.button_released(egui::PointerButton::Middle));
        if middle_released {
            if matches!(self.drag, Some(Drag::Pan { .. })) {
                self.drag = None;
            }
        }
        let primary_released = ctx.input(|i| i.pointer.button_released(egui::PointerButton::Primary));
        if primary_released && matches!(self.drag, Some(Drag::Pan { .. })) {
            self.drag = None;
        }

        if let Some(Drag::Pan { start, pan }) = &self.drag {
            if ctx.input(|i| i.pointer.button_down(egui::PointerButton::Middle))
                || ctx.input(|i| i.pointer.button_down(egui::PointerButton::Primary))
            {
                self.view_pan = *pan + (pointer - *start);
            }
        }

        // Cursor feedback.
        let (cursor, _) = self.cursor_for(inner, pointer);
        ctx.set_cursor_icon(cursor);
    }

    fn zoom_at(&mut self, inner: Rect, pointer: Pos2, factor: f32) {
        let world = self.screen_to_world(inner, pointer);
        self.view_zoom = (self.view_zoom * factor).clamp(0.05, 8.0);
        self.view_pan = pointer - inner.min
            - vec2(
                world.x as f32 * self.view_zoom,
                world.y as f32 * self.view_zoom,
            );
    }

    fn canvas_shortcuts(&mut self, ctx: &egui::Context, _inner: Rect) {
        if ctx.wants_keyboard_input() {
            return;
        }
        let shift = ctx.input(|i| i.modifiers.shift);
        if shift && ctx.input(|i| i.key_pressed(egui::Key::Num1)) {
            self.needs_fit = true;
        }
    }

    // -----------------------------------------------------------------------
    // Pointer interaction
    // -----------------------------------------------------------------------

    fn handle_pointer(&mut self, ui: &mut Ui, inner: Rect, response: &egui::Response, page: &Page) {
        if self.doc.facilitation.board_locked {
            return;
        }
        let ctx = ui.ctx();
        let space = ctx.input(|i| i.key_down(egui::Key::Space));
        if space || self.tool == Tool::Pan {
            return;
        }
        let pointer = ctx.input(|i| i.pointer.interact_pos()).unwrap_or(Pos2::ZERO);
        let (primary_pressed, primary_released, primary_down) = ctx.input(|i| {
            (
                i.pointer.button_pressed(egui::PointerButton::Primary),
                i.pointer.button_released(egui::PointerButton::Primary),
                i.pointer.button_down(egui::PointerButton::Primary),
            )
        });
        let shift = ctx.input(|i| i.modifiers.shift);

        if primary_pressed && inner.contains(pointer) && response.hovered() {
            self.last_pointer_screen = pointer;
            self.last_pointer_world = self.screen_to_world(inner, pointer);
            self.begin_pointer(inner, pointer, shift, page);
        }

        if let Some(drag) = self.drag.clone() {
            if primary_down {
                self.update_drag(inner, pointer, shift, &drag, page);
            }
        }

        if primary_released {
            if let Some(drag) = self.drag.clone() {
                self.finish_drag(inner, pointer, shift, &drag, page);
            }
            self.drag = None;
            self.guides.clear();
        }

        let (cursor, _) = self.cursor_for(inner, pointer);
        ctx.set_cursor_icon(cursor);
    }

    fn begin_pointer(&mut self, inner: Rect, pointer: Pos2, shift: bool, page: &Page) {
        let world = self.screen_to_world(inner, pointer);
        let selection_locked = self.selection.iter().any(|id| {
            self.doc
                .node(id)
                .map(|node| {
                    node.locked
                        || page
                            .layer(&node.layer)
                            .map(|layer| layer.locked || !layer.visible)
                            .unwrap_or(false)
                })
                .unwrap_or(false)
        });
        // Resize / rotate handles take priority over content, unless the
        // selection is locked (locked objects can still be selected so they
        // can be unlocked again).
        if self.tool == Tool::Select && !selection_locked {
            if let Some(handle) = self.hit_handle(inner, pointer) {
                if handle == Handle::Rotate {
                    if let Some(node) = self.primary_selected_node().cloned() {
                        let center = self.world_to_screen(inner, node.center());
                        let start_angle =
                            (pointer.y - center.y).atan2(pointer.x - center.x);
                        self.push_undo();
                        self.drag = Some(Drag::Rotate {
                            center,
                            start_angle,
                            original: node.rotation,
                            id: node.id,
                        });
                        return;
                    }
                } else if let Some(bounds) = self.selection_bounds() {
                    let ids = commands_expand(self, &self.selection.clone());
                    let originals = ids
                        .iter()
                        .filter_map(|id| self.doc.node(id).map(|n| (id.clone(), n.rect())))
                        .collect();
                    self.push_undo();
                    self.drag = Some(Drag::Resize {
                        handle,
                        start: pointer,
                        start_rect: bounds,
                        originals,
                    });
                    return;
                }
            }
        }

        match self.tool.clone() {
            Tool::Select => {
                if let Some(id) = self.hit_node(inner, pointer) {
                    let group = self
                        .doc
                        .node(&id)
                        .and_then(|n| n.group.clone());
                    if shift {
                        if self.selection.contains(&id) {
                            self.selection.retain(|x| x != &id);
                        } else {
                            self.selection.push(id.clone());
                        }
                    } else if !self.selection.contains(&id) {
                        self.selection = vec![id.clone()];
                    }
                    self.selected_connectors.clear();
                    if let Some(group) = group {
                        let members: Vec<String> = page
                            .nodes
                            .iter()
                            .filter(|n| n.group.as_deref() == Some(group.as_str()))
                            .map(|n| n.id.clone())
                            .collect();
                        for member in members {
                            if !self.selection.contains(&member) {
                                self.selection.push(member);
                            }
                        }
                    }
                    if let Some(node) = self.doc.node(&id) {
                        if !node.locked
                            && !page
                                .layer(&node.layer)
                                .map(|l| l.locked)
                                .unwrap_or(false)
                        {
                            let ids = commands_expand(self, &self.selection.clone());
                            let originals = ids
                                .iter()
                                .filter_map(|id| self.doc.node(id).map(|n| (id.clone(), n.x, n.y)))
                                .collect();
                            let start_bounds = commands::selection_rect(page, &ids)
                                .unwrap_or_else(|| node.rect());
                            self.push_undo();
                            self.drag = Some(Drag::Move {
                                start: pointer,
                                originals,
                                start_bounds,
                            });
                        }
                    }
                } else if let Some(conn) = self.hit_connector(inner, pointer, page) {
                    self.selection.clear();
                    self.selected_connectors = vec![conn];
                    self.right_tab = crate::app::RightTab::Format;
                    self.format_tab = crate::app::FormatTab::Line;
                } else {
                    if !shift {
                        self.selection.clear();
                        self.selected_connectors.clear();
                    }
                    self.drag = Some(Drag::Marquee {
                        start: pointer,
                        additive: shift,
                    });
                }
            }
            Tool::Pan => {
                self.drag = Some(Drag::Pan {
                    start: pointer,
                    pan: self.view_pan,
                });
            }
            Tool::Shape(kind) => {
                self.drag = Some(Drag::DrawShape {
                    kind,
                    start: pointer,
                });
            }
            Tool::Frame => {
                self.drag = Some(Drag::Frame { start: pointer });
            }
            Tool::Connector => {
                if let Some(id) = self.hit_node(inner, pointer) {
                    self.drag = Some(Drag::Connector {
                        from: Some(id),
                        start: pointer,
                        from_side: Anchor::Auto,
                    });
                } else {
                    self.drag = Some(Drag::Connector {
                        from: None,
                        start: pointer,
                        from_side: Anchor::Auto,
                    });
                }
            }
            Tool::Text => {
                self.create_text_at(inner, pointer);
                self.tool = Tool::Select;
            }
            Tool::Sticky => {
                let (w, h) = (170.0, 170.0);
                let result = self.run(
                    "sticky.add",
                    serde_json::json!({
                        "text": "",
                        "x": world.x - w / 2.0,
                        "y": world.y - h / 2.0,
                        "w": w,
                        "h": h,
                        "color": self.sticky_color,
                    }),
                );
                if let Some(v) = result {
                    if let Some(id) = v.get("id").and_then(|x| x.as_str()) {
                        self.begin_text_edit(id);
                    }
                }
                self.tool = Tool::Select;
            }
            Tool::Pen => {
                self.drag = Some(Drag::Freehand {
                    points: vec![pos2(world.x as f32, world.y as f32)],
                });
            }
            Tool::Image => {
                self.import_image();
                self.tool = Tool::Select;
            }
        }
    }

    fn update_drag(
        &mut self,
        inner: Rect,
        pointer: Pos2,
        shift: bool,
        drag: &Drag,
        _page: &Page,
    ) {
        let world = self.screen_to_world(inner, pointer);
        match drag {
            Drag::Pan { .. } => {}
            Drag::Move {
                start,
                originals,
                start_bounds,
            } => {
                let raw = vec2(
                    (world.x - self.screen_to_world(inner, *start).x) as f32,
                    (world.y - self.screen_to_world(inner, *start).y) as f32,
                );
                let (mut dx, mut dy) = (world.x - self.screen_to_world(inner, *start).x,
                                        world.y - self.screen_to_world(inner, *start).y);
                let mut guides = Vec::new();
                if self.snap {
                    let selected: Vec<&str> = originals.iter().map(|(id, _, _)| id.as_str()).collect();
                    let others: Vec<WRect> = self
                        .doc
                        .page_or_first()
                        .nodes
                        .iter()
                        .filter(|n| !n.hidden && !selected.contains(&n.id.as_str()))
                        .map(|n| n.rotated_bounds())
                        .collect();
                    let bounds = *start_bounds;
                    let cur = WRect::new(bounds.x + dx, bounds.y + dy, bounds.w, bounds.h);
                    let threshold = 6.0 / self.view_zoom as f64;
                    let mut best_x: Option<(f64, f64)> = None;
                    let mut best_y: Option<(f64, f64)> = None;
                    let cur_x = [cur.x, cur.center().x, cur.right()];
                    let cur_y = [cur.y, cur.center().y, cur.bottom()];
                    for other in &others {
                        for ox in [other.x, other.center().x, other.right()] {
                            for cx in cur_x {
                                let diff = ox - cx;
                                if diff.abs() <= threshold {
                                    if best_x.map(|(d, _)| diff.abs() < d.abs()).unwrap_or(true) {
                                        best_x = Some((diff, ox));
                                    }
                                }
                            }
                        }
                        for oy in [other.y, other.center().y, other.bottom()] {
                            for cy in cur_y {
                                let diff = oy - cy;
                                if diff.abs() <= threshold {
                                    if best_y.map(|(d, _)| diff.abs() < d.abs()).unwrap_or(true) {
                                        best_y = Some((diff, oy));
                                    }
                                }
                            }
                        }
                    }
                    if let Some((diff, line)) = best_x {
                        dx += diff;
                        guides.push(Guide { x: Some(line), y: None });
                    }
                    if let Some((diff, line)) = best_y {
                        dy += diff;
                        guides.push(Guide { x: None, y: Some(line) });
                    }
                    if best_x.is_none() || best_y.is_none() {
                        let grid = self.doc.page_or_first().grid_size;
                        if self.show_grid {
                            if best_x.is_none() {
                                dx = (cur.x / grid).round() * grid - bounds.x;
                            }
                            if best_y.is_none() {
                                dy = (cur.y / grid).round() * grid - bounds.y;
                            }
                        }
                    }
                }
                let _ = raw;
                self.guides = guides;
                for (id, ox, oy) in originals {
                    if let Some(node) = self.doc.node_mut(id) {
                        node.x = ox + dx;
                        node.y = oy + dy;
                    }
                }
                self.dirty = true;
            }
            Drag::Resize {
                handle,
                start,
                start_rect,
                originals,
            } => {
                let start_world = self.screen_to_world(inner, *start);
                let d = vec2((world.x - start_world.x) as f32, (world.y - start_world.y) as f32);
                let mut r = *start_rect;
                match handle {
                    Handle::N | Handle::Ne | Handle::Nw => {
                        r.y += d.y as f64;
                        r.h -= d.y as f64;
                    }
                    Handle::S | Handle::Se | Handle::Sw => {
                        r.h += d.y as f64;
                    }
                    _ => {}
                }
                match handle {
                    Handle::W | Handle::Nw | Handle::Sw => {
                        r.x += d.x as f64;
                        r.w -= d.x as f64;
                    }
                    Handle::E | Handle::Ne | Handle::Se => {
                        r.w += d.x as f64;
                    }
                    _ => {}
                }
                if r.w < 8.0 {
                    if matches!(handle, Handle::W | Handle::Nw | Handle::Sw) {
                        r.x -= 8.0 - r.w;
                    }
                    r.w = 8.0;
                }
                if r.h < 8.0 {
                    if matches!(handle, Handle::N | Handle::Ne | Handle::Nw) {
                        r.y -= 8.0 - r.h;
                    }
                    r.h = 8.0;
                }
                let single_kind = if originals.len() == 1 {
                    self.doc
                        .node(&originals[0].0)
                        .and_then(|node| node.shape_kind())
                        .map(str::to_string)
                } else {
                    None
                };
                if let Some(kind) = single_kind {
                    let constrained = constrained_single_resize(&kind, *start_rect, r, *handle);
                    if let Some(node) = self.doc.node_mut(&originals[0].0) {
                        node.x = constrained.x;
                        node.y = constrained.y;
                        node.w = constrained.w;
                        node.h = constrained.h;
                    }
                } else {
                    let sx = if start_rect.w > 0.01 { r.w / start_rect.w } else { 1.0 };
                    let sy = if start_rect.h > 0.01 { r.h / start_rect.h } else { 1.0 };
                    for (id, orig) in originals {
                        if let Some(node) = self.doc.node_mut(id) {
                            node.x = r.x + (orig.x - start_rect.x) * sx;
                            node.y = r.y + (orig.y - start_rect.y) * sy;
                            node.w = (orig.w * sx).max(4.0);
                            node.h = (orig.h * sy).max(4.0);
                        }
                    }
                }
                self.dirty = true;
            }
            Drag::Rotate {
                center,
                start_angle,
                original,
                id,
            } => {
                let angle = (pointer.y - center.y).atan2(pointer.x - center.x);
                let mut deg = *original + ((angle - start_angle) as f64).to_degrees();
                if shift {
                    deg = (deg / 15.0).round() * 15.0;
                }
                if let Some(node) = self.doc.node_mut(id) {
                    node.rotation = deg;
                }
                self.dirty = true;
            }
            Drag::Marquee { .. } => {}
            Drag::Connector { .. } => {}
            Drag::DrawShape { .. } | Drag::Frame { .. } => {}
            Drag::Freehand { points } => {
                let mut pts = points.clone();
                let wp = pos2(world.x as f32, world.y as f32);
                if pts.last().map(|p| p.distance(wp) > 1.5).unwrap_or(true) {
                    pts.push(wp);
                }
                self.drag = Some(Drag::Freehand { points: pts });
            }
        }
    }

    fn finish_drag(&mut self, inner: Rect, pointer: Pos2, shift: bool, drag: &Drag, page: &Page) {
        let world = self.screen_to_world(inner, pointer);
        match drag {
            Drag::Marquee { start, additive } => {
                let a = self.screen_to_world(inner, *start);
                let marquee = WRect::new(
                    a.x.min(world.x),
                    a.y.min(world.y),
                    (world.x - a.x).abs(),
                    (world.y - a.y).abs(),
                );
                let mut ids = if *additive {
                    self.selection.clone()
                } else {
                    Vec::new()
                };
                for node in page.nodes.iter().filter(|n| !n.hidden) {
                    if node.rotated_bounds().intersects(marquee) && !ids.contains(&node.id) {
                        ids.push(node.id.clone());
                    }
                }
                self.selection = ids;
                self.selected_connectors.clear();
            }
            Drag::Connector { from, start, from_side } => {
                let target = self.hit_node(inner, pointer);
                let from_node = from.clone();
                if from_node.is_some() && target.as_deref() == from_node.as_deref() {
                    return;
                }
                let mut args = serde_json::json!({
                    "routing": routing_name(self.connector_routing),
                    "stroke": "#3a414a",
                    "width": 1.5,
                    "start_arrow": arrow_name(self.connector_start_arrow),
                    "end_arrow": arrow_name(self.connector_arrow),
                });
                if let Some(id) = &from_node {
                    args["from"] = serde_json::json!(id);
                } else {
                    let start_world = self.screen_to_world(inner, *start);
                    args["from_point"] = serde_json::json!({"x": start_world.x, "y": start_world.y});
                }
                if let Some(id) = &target {
                    args["to"] = serde_json::json!(id);
                } else {
                    args["to_point"] = serde_json::json!({"x": world.x, "y": world.y});
                }
                if from_node.is_some() || target.is_some() {
                    if self.run("connector.add", args).is_some() {
                        self.toast("Connector added");
                    }
                }
                let _ = from_side;
                self.tool = Tool::Select;
            }
            Drag::DrawShape { kind, start } => {
                let a = self.screen_to_world(inner, *start);
                let mut r = WRect::new(
                    a.x.min(world.x),
                    a.y.min(world.y),
                    (world.x - a.x).abs(),
                    (world.y - a.y).abs(),
                );
                if r.w < 12.0 || r.h < 12.0 {
                    let def = chartcraft_core::shapes_extra::shape_def_including_extra(kind);
                    let (w, h) = def.map(|d| (d.w, d.h)).unwrap_or((160.0, 90.0));
                    r = WRect::new(a.x - w / 2.0, a.y - h / 2.0, w, h);
                }
                if let Some(v) = self.run(
                    "shape.add",
                    serde_json::json!({"kind": kind, "x": r.x, "y": r.y, "w": r.w, "h": r.h}),
                ) {
                    let _ = v;
                }
                self.tool = Tool::Select;
            }
            Drag::Frame { start } => {
                let a = self.screen_to_world(inner, *start);
                let mut r = WRect::new(
                    a.x.min(world.x),
                    a.y.min(world.y),
                    (world.x - a.x).abs(),
                    (world.y - a.y).abs(),
                );
                if r.w < 20.0 || r.h < 20.0 {
                    r = WRect::new(a.x, a.y, 420.0, 300.0);
                }
                self.run(
                    "frame.add",
                    serde_json::json!({"text": "Frame", "x": r.x, "y": r.y, "w": r.w, "h": r.h}),
                );
                self.tool = Tool::Select;
            }
            Drag::Freehand { points } => {
                if points.len() >= 2 {
                    let pts: Vec<[f64; 2]> = points.iter().map(|p| [p.x as f64, p.y as f64]).collect();
                    self.run(
                        "freehand.add",
                        serde_json::json!({"points": pts, "stroke": "#3a414a", "width": 2.5}),
                    );
                }
                self.tool = Tool::Select;
            }
            Drag::Move { .. } | Drag::Resize { .. } | Drag::Rotate { .. } | Drag::Pan { .. } => {}
        }
        if !matches!(drag, Drag::Pan { .. } | Drag::Marquee { .. }) {
            self.dirty = true;
        }
        let _ = shift;
    }

    fn create_text_at(&mut self, inner: Rect, pointer: Pos2) {
        let world = self.screen_to_world(inner, pointer);
        if let Some(v) = self.run(
            "text.add",
            serde_json::json!({
                "text": "Text",
                "x": world.x,
                "y": world.y - 12.0,
                "w": 260.0,
                "h": 40.0,
                "size": 18.0,
            }),
        ) {
            if let Some(id) = v.get("id").and_then(|x| x.as_str()) {
                self.begin_text_edit(id);
            }
        }
    }

    // -----------------------------------------------------------------------
    // Hit testing
    // -----------------------------------------------------------------------

    fn hit_node(&self, inner: Rect, screen: Pos2) -> Option<String> {
        let page = self.doc.page_or_first();
        let world = self.screen_to_world(inner, screen);
        let order = page.z_order();
        // Content above containers.
        for id in order.iter().rev() {
            if let Some(node) = page.node(id) {
                if node.hidden || node.is_container() {
                    continue;
                }
                if node.contains(world) {
                    return Some(node.id.clone());
                }
            }
        }
        for id in order.iter().rev() {
            if let Some(node) = page.node(id) {
                if node.hidden {
                    continue;
                }
                if node.contains(world) {
                    return Some(node.id.clone());
                }
            }
        }
        None
    }

    fn hit_connector(&self, inner: Rect, screen: Pos2, page: &Page) -> Option<String> {
        let world = self.screen_to_world(inner, screen);
        let threshold = 7.0 / self.view_zoom as f64;
        let mut best: Option<(f64, String)> = None;
        for conn in &page.connectors {
            if conn.hidden {
                continue;
            }
            let route = connector_route(page, conn);
            let d = route.distance_to(world);
            if d <= threshold && best.as_ref().map(|(bd, _)| d < *bd).unwrap_or(true) {
                best = Some((d, conn.id.clone()));
            }
        }
        best.map(|(_, id)| id)
    }

    fn hit_handle(&self, inner: Rect, pointer: Pos2) -> Option<Handle> {
        let (handles, rotate) = self.handle_positions(inner)?;
        for (handle, pos) in handles {
            if pos.distance(pointer) <= 6.0 {
                return Some(handle);
            }
        }
        if let Some(rotate) = rotate {
            if rotate.distance(pointer) <= 8.0 {
                return Some(Handle::Rotate);
            }
        }
        None
    }

    fn handle_positions(&self, inner: Rect) -> Option<(Vec<(Handle, Pos2)>, Option<Pos2>)> {
        if self.selection.is_empty() {
            return None;
        }
        let node = self.primary_selected_node();
        if let Some(node) = node {
            if self.selection.len() == 1 && node.rotation.abs() > 0.01 {
                let center = self.world_to_screen(inner, node.center());
                let top = self.world_to_screen(
                    inner,
                    Point::new(node.rect().center().x, node.rect().y),
                );
                let dir = (top - center).normalized();
                return Some((Vec::new(), Some(top + dir * 26.0)));
            }
        }
        let bounds = self.selection_bounds()?;
        let r = Rect::from_min_max(
            self.world_to_screen(inner, Point::new(bounds.x, bounds.y)),
            self.world_to_screen(inner, Point::new(bounds.right(), bounds.bottom())),
        );
        let c = r.center();
        let handles = vec![
            (Handle::Nw, r.left_top()),
            (Handle::N, pos2(c.x, r.top())),
            (Handle::Ne, r.right_top()),
            (Handle::E, pos2(r.right(), c.y)),
            (Handle::Se, r.right_bottom()),
            (Handle::S, pos2(c.x, r.bottom())),
            (Handle::Sw, r.left_bottom()),
            (Handle::W, pos2(r.left(), c.y)),
        ];
        Some((handles, Some(pos2(c.x, r.top() - 26.0))))
    }

    fn cursor_for(&self, inner: Rect, pointer: Pos2) -> (egui::CursorIcon, bool) {
        if self.drag.is_some() {
            return match self.drag {
                Some(Drag::Pan { .. }) => (egui::CursorIcon::Grabbing, true),
                Some(Drag::Move { .. }) => (egui::CursorIcon::Move, true),
                Some(Drag::Resize { handle, .. }) => (resize_cursor(handle), true),
                _ => (egui::CursorIcon::Crosshair, true),
            };
        }
        if self.tool == Tool::Pan {
            return (egui::CursorIcon::Grab, true);
        }
        if let Some(handle) = self.hit_handle(inner, pointer) {
            if handle == Handle::Rotate {
                return (egui::CursorIcon::Alias, true);
            }
            return (resize_cursor(handle), true);
        }
        if self.tool == Tool::Text {
            return (egui::CursorIcon::Text, true);
        }
        if matches!(
            self.tool,
            Tool::Connector | Tool::Shape(_) | Tool::Frame | Tool::Pen | Tool::Sticky
        ) {
            return (egui::CursorIcon::Crosshair, true);
        }
        (egui::CursorIcon::Default, false)
    }

    // -----------------------------------------------------------------------
    // Text editor
    // -----------------------------------------------------------------------

    fn paint_text_editor(&mut self, ui: &mut Ui, inner: Rect, t: &Theme) {
        let Some(mut editor) = self.editing.clone() else {
            return;
        };
        let Some(node) = self.doc.node(&editor.node) else {
            self.editing = None;
            return;
        };
        let r = self_node_screen(self, inner, node).expand(2.0);
        let width = r.width().max(120.0);
        let height = r.height().max(36.0);
        let t_clone = *t;
        let mut commit = false;
        let mut cancel = false;
        egui::Area::new(egui::Id::new("text-editor"))
            .order(egui::Order::Foreground)
            .fixed_pos(r.min)
            .show(ui.ctx(), |ui| {
                egui::Frame::new()
                    .fill(if t_clone.dark { t_clone.panel } else { Color32::WHITE })
                    .stroke(Stroke::new(1.5, t_clone.accent))
                    .corner_radius(CornerRadius::same(4))
                    .inner_margin(egui::Margin::same(4))
                    .show(ui, |ui| {
                        ui.set_width(width - 8.0);
                        let size = (node.style.font_size * self.view_zoom as f64)
                            .clamp(9.0, 42.0) as f32;
                        let text_edit = egui::TextEdit::multiline(&mut editor.text)
                            .font(theme::body(size))
                            .text_color(t_clone.text)
                            .frame(false)
                            .desired_width(f32::INFINITY)
                            .desired_rows(1);
                        let resp = ui.add_sized(
                            [width - 12.0, (height - 12.0).max(24.0)],
                            text_edit,
                        );
                        if editor.focus {
                            resp.request_focus();
                            editor.focus = false;
                        }
                        if resp.lost_focus() {
                            commit = true;
                        }
                        ui.label(
                            egui::RichText::new("Esc to finish · Enter for a new line")
                                .size(9.0)
                                .color(t_clone.text_faint),
                        );
                    });
            });
        if ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
            cancel = true;
        }
        if ui
            .ctx()
            .input(|i| i.key_pressed(egui::Key::Enter) && i.modifiers.command)
        {
            commit = true;
        }
        self.editing = Some(editor.clone());
        if cancel {
            self.commit_text();
        } else if commit {
            self.commit_text();
        }
    }

    // -----------------------------------------------------------------------
    // Painting: page, shapes, connectors
    // -----------------------------------------------------------------------

    fn paint_grid(&self, painter: &egui::Painter, inner: Rect, page: &Page, t: &Theme) {
        // Keep the grid in world units; only its on-screen density is adapted.
        let mut world_spacing = page.grid_size.max(4.0);
        let mut screen_spacing = world_spacing * self.view_zoom as f64;
        while screen_spacing < 12.0 {
            world_spacing *= 2.0;
            screen_spacing = world_spacing * self.view_zoom as f64;
        }
        while screen_spacing > 64.0 {
            world_spacing /= 2.0;
            screen_spacing = world_spacing * self.view_zoom as f64;
        }
        let spacing = world_spacing;
        let start = self.screen_to_world(inner, inner.min);
        let end = self.screen_to_world(inner, inner.max);
        let x0 = (start.x / spacing).floor() * spacing;
        let y0 = (start.y / spacing).floor() * spacing;
        let mut x = x0;
        let mut count = 0;
        let color = t.grid;
        while x <= end.x && count < 20000 {
            let sx = self.world_to_screen(inner, Point::new(x, 0.0)).x;
            let mut y = y0;
            while y <= end.y && count < 20000 {
                let sy = self.world_to_screen(inner, Point::new(0.0, y)).y;
                painter.circle_filled(pos2(sx, sy), if self.view_zoom > 1.4 { 1.3 } else { 1.0 }, color);
                y += spacing as f64;
                count += 1;
            }
            x += spacing as f64;
        }
    }

    fn paint_page(
        &mut self,
        painter: &egui::Painter,
        ctx: &egui::Context,
        inner: Rect,
        page: &Page,
        t: &Theme,
    ) {
        let order = page.z_order();
        for id in order.iter().copied() {
            if let Some(node) = page.node(id) {
                if node.hidden || !page.layer(&node.layer).map(|l| l.visible).unwrap_or(true) {
                    continue;
                }
                if node.is_container() {
                    self.paint_node(painter, ctx, inner, page, node, t);
                }
            }
        }
        for conn in &page.connectors {
            if conn.hidden || !page.layer(&conn.layer).map(|l| l.visible).unwrap_or(true) {
                continue;
            }
            paint_connector(painter, inner, page, conn, t, self.view_zoom, self.view_pan, false);
        }
        for id in order.iter().copied() {
            if let Some(node) = page.node(id) {
                if node.hidden || !page.layer(&node.layer).map(|l| l.visible).unwrap_or(true) {
                    continue;
                }
                if !node.is_container() {
                    self.paint_node(painter, ctx, inner, page, node, t);
                }
            }
        }
        for conn in &page.connectors {
            if conn.hidden || !page.layer(&conn.layer).map(|l| l.visible).unwrap_or(true) {
                continue;
            }
            paint_connector(painter, inner, page, conn, t, self.view_zoom, self.view_pan, true);
        }
    }

    fn paint_node(
        &mut self,
        painter: &egui::Painter,
        ctx: &egui::Context,
        inner: Rect,
        page: &Page,
        node: &Node,
        t: &Theme,
    ) {
        let map = Map::new(self, inner, Some(node));
        let sx = map.rect(node.rotated_bounds());
        if !sx.intersects(inner.expand(80.0)) {
            return;
        }
        if node.style.shadow && !node.is_container() {
            theme::soft_shadow(painter, sx, 6.0, t.shadow, 4.0);
        }
        let page_glyph = matches!(node.shape_kind(), Some("seq_actor" | "check"));
        let style = board_shape_style(t, &node.style, page_glyph);
        let opacity = style.opacity.clamp(0.0, 1.0);
        match &node.kind {
            NodeKind::Shape { shape } => {
                let geom = geometry::shape_geometry(shape, node.rect(), &style);
                paint_geometry(painter, &geom, &style, &map, opacity, node.rotation.abs() < 0.01);
                if let Some(text_rect) = geom.text_rect {
                    if !node.text.trim().is_empty() {
                        paint_node_text(painter, ctx, &map, page, node, text_rect, opacity, t);
                    }
                }
                if shape == "frame" {
                    // label above the frame
                    if !node.text.trim().is_empty() {
                        let lr = WRect::new(node.x + 4.0, node.y - style.font_size - 8.0, node.w - 8.0, style.font_size + 6.0);
                        paint_node_text(painter, ctx, &map, page, node, lr, opacity, t);
                    }
                }
            }
            NodeKind::Frame => {
                let geom = geometry::shape_geometry("frame", node.rect(), &style);
                paint_geometry(painter, &geom, &style, &map, opacity, true);
                if !node.text.trim().is_empty() {
                    let lr = WRect::new(node.x + 4.0, node.y - style.font_size - 8.0, node.w - 8.0, style.font_size + 6.0);
                    paint_node_text(painter, ctx, &map, page, node, lr, opacity, t);
                }
            }
            NodeKind::Text => {
                paint_node_text(painter, ctx, &map, page, node, node.rect(), opacity, t);
            }
            NodeKind::Sticky => {
                let geom = geometry::shape_geometry("sticky", node.rect(), &style);
                paint_geometry(painter, &geom, &style, &map, opacity, true);
                if let Some(tr) = geom.text_rect {
                    paint_node_text(painter, ctx, &map, page, node, tr, opacity, t);
                }
            }
            NodeKind::Image { data, .. } => {
                let r = map.rect(node.rect());
                if let Some(texture) = self.textures.get(&node.id) {
                    painter.image(
                        texture.id(),
                        r,
                        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                        Color32::from_white_alpha((opacity * 255.0) as u8),
                    );
                } else {
                    painter.rect_filled(r, CornerRadius::same(6), t.panel_alt);
                    painter.rect_stroke(r, CornerRadius::same(6), Stroke::new(1.0, t.border_strong), StrokeKind::Inside);
                    icons::paint_icon(painter, r.shrink(24.0), Icon::Image, t.text_faint, 1.5);
                    let _ = data;
                }
            }
            NodeKind::Freehand { points, pen_width } => {
                if points.len() >= 2 {
                    let pts: Vec<Pos2> = points
                        .iter()
                        .map(|[x, y]| map.p(Point::new(node.x + x * node.w, node.y + y * node.h)))
                        .collect();
                    painter.add(Shape::line(
                        pts,
                        Stroke::new((*pen_width * self.view_zoom as f64) as f32, theme::color_f32(&style.stroke, opacity).1),
                    ));
                }
            }
        }
    }

    pub fn ensure_textures(&mut self, ctx: &egui::Context) {
        let page = self.doc.page_or_first();
        let nodes: Vec<(String, String)> = page
            .nodes
            .iter()
            .filter_map(|n| match &n.kind {
                NodeKind::Image { data, .. } if !data.is_empty() => Some((n.id.clone(), data.clone())),
                _ => None,
            })
            .collect();
        for (id, data) in nodes {
            if self.textures.contains_key(&id) {
                continue;
            }
            if let Some(texture) = decode_texture(ctx, &id, &data) {
                self.textures.insert(id, texture);
            }
        }
    }

    // -----------------------------------------------------------------------
    // Overlays
    // -----------------------------------------------------------------------

    fn paint_hover_and_selection(
        &mut self,
        painter: &egui::Painter,
        inner: Rect,
        page: &Page,
        t: &Theme,
        selected: &[String],
        selected_connectors: &[String],
    ) {
        let pointer = painter.ctx().input(|i| i.pointer.interact_pos()).unwrap_or(Pos2::ZERO);
        if self.drag.is_none() && page.z_order().iter().any(|id| {
            page.node(id)
                .map(|n| !n.hidden && n.contains(self.screen_to_world(inner, pointer)))
                .unwrap_or(false)
        }) {
            if let Some(id) = self.hit_node(inner, pointer) {
                if !selected.contains(&id) {
                    if let Some(node) = page.node(&id) {
                        let map = Map::new(self, inner, Some(node));
                        let r = map.rect(node.rect());
                        painter.rect_stroke(r, CornerRadius::same(3), Stroke::new(1.0, t.accent.gamma_multiply(0.45)), StrokeKind::Inside);
                    }
                }
            }
        }

        for id in selected {
            if let Some(node) = page.node(id) {
                let map = Map::new(self, inner, Some(node));
                let r = map.rect(node.rect());
                painter.rect_stroke(r, CornerRadius::same(3), Stroke::new(1.2, t.selection), StrokeKind::Inside);
            }
        }
        for id in selected_connectors {
            if let Some(conn) = page.connector(id) {
                let route = connector_route(page, conn);
                let pts: Vec<Pos2> = route.sample(40).iter().map(|p| self.world_to_screen(inner, *p)).collect();
                if pts.len() >= 2 {
                    painter.add(Shape::line(pts.clone(), Stroke::new(6.0, t.accent.gamma_multiply(0.22))));
                    painter.add(Shape::line(pts, Stroke::new(1.6, t.selection)));
                }
                for end in [route.start(), route.end()] {
                    let p = self.world_to_screen(inner, end);
                    painter.circle_filled(p, 4.0, Color32::WHITE);
                    painter.circle_stroke(p, 4.0, Stroke::new(1.5, t.selection));
                }
            }
        }

        if let Some((handles, rotate)) = self.handle_positions(inner) {
            if let Some(rotate) = rotate {
                let bounds = self.selection_bounds();
                if let Some(bounds) = bounds {
                    let top = self.world_to_screen(
                        inner,
                        Point::new(bounds.center().x, bounds.y),
                    );
                    painter.line_segment([top, rotate], Stroke::new(1.0, t.selection));
                    painter.circle_filled(rotate, 5.0, Color32::WHITE);
                    painter.circle_stroke(rotate, 5.0, Stroke::new(1.5, t.selection));
                }
            }
            for (_, pos) in handles {
                let r = Rect::from_center_size(pos, vec2(7.0, 7.0));
                painter.rect_filled(r, CornerRadius::same(1), Color32::WHITE);
                painter.rect_stroke(r, CornerRadius::same(1), Stroke::new(1.3, t.selection), StrokeKind::Inside);
            }
        }

        // Marquee overlay
        if let Some(Drag::Marquee { start, .. }) = &self.drag {
            let r = Rect::from_two_pos(*start, pointer);
            painter.rect_filled(r, CornerRadius::ZERO, t.accent.gamma_multiply(0.08));
            painter.rect_stroke(r, CornerRadius::ZERO, Stroke::new(1.0, t.accent), StrokeKind::Inside);
        }

        if let Some(Drag::Connector { from, start, .. }) = &self.drag {
            let from_point = from
                .as_ref()
                .and_then(|id| page.node(id))
                .map(|n| n.anchor_point(Anchor::Auto, Some(self.screen_to_world(inner, pointer))))
                .unwrap_or_else(|| self.screen_to_world(inner, *start));
            let a = self.world_to_screen(inner, from_point);
            painter.line_segment([a, pointer], Stroke::new(1.5, t.accent));
            painter.circle_filled(pointer, 4.0, t.accent);
            painter.circle_stroke(a, 5.0, Stroke::new(1.5, t.accent));
        }

        // Shape / frame draw previews
        if let Some(drag) = &self.drag {
            let start = match drag {
                Drag::DrawShape { start, .. } | Drag::Frame { start } => Some(*start),
                _ => None,
            };
            if let Some(start) = start {
                let r = Rect::from_two_pos(start, pointer);
                painter.rect_filled(r, CornerRadius::same(3), t.accent_soft.gamma_multiply(0.5));
                painter.rect_stroke(r, CornerRadius::same(3), Stroke::new(1.2, t.accent), StrokeKind::Inside);
            }
        }

        if let Some(Drag::Freehand { points }) = &self.drag {
            if points.len() >= 2 {
                let pts: Vec<Pos2> = points.iter().map(|p| self.world_to_screen(inner, world_pos(*p))).collect();
                painter.add(Shape::line(pts, Stroke::new(2.0, t.text)));
            }
        }
    }

    fn paint_guides(&self, painter: &egui::Painter, inner: Rect, t: &Theme) {
        for guide in &self.guides {
            if let Some(x) = guide.x {
                let sx = self.world_to_screen(inner, Point::new(x, 0.0)).x;
                painter.line_segment(
                    [pos2(sx, inner.top()), pos2(sx, inner.bottom())],
                    Stroke::new(1.0, t.guide),
                );
            }
            if let Some(y) = guide.y {
                let sy = self.world_to_screen(inner, Point::new(0.0, y)).y;
                painter.line_segment(
                    [pos2(inner.left(), sy), pos2(inner.right(), sy)],
                    Stroke::new(1.0, t.guide),
                );
            }
        }
    }

    fn paint_comment_pins(&self, painter: &egui::Painter, inner: Rect, page: &Page, t: &Theme) {
        let mut index = 1;
        for comment in &page.comments {
            let p = self.world_to_screen(inner, Point::new(comment.x, comment.y));
            if !inner.contains(p) {
                continue;
            }
            let color = if comment.resolved { t.text_faint } else { t.warning };
            painter.circle_filled(p, 9.0, color);
            painter.circle_stroke(p, 9.0, Stroke::new(2.0, Color32::WHITE));
            painter.text(
                p,
                egui::Align2::CENTER_CENTER,
                index.to_string(),
                theme::semibold(9.0),
                Color32::WHITE,
            );
            index += 1;
        }
    }

    fn paint_rulers(&self, painter: &egui::Painter, total: Rect, inner: Rect, t: &Theme) {
        let theme = t;
        painter.rect_filled(
            Rect::from_min_max(total.min, pos2(total.right(), inner.top())),
            CornerRadius::ZERO,
            theme.ruler,
        );
        painter.rect_filled(
            Rect::from_min_max(total.min, pos2(inner.left(), total.bottom())),
            CornerRadius::ZERO,
            theme.ruler,
        );
        painter.line_segment(
            [pos2(inner.left(), inner.top()), pos2(total.right(), inner.top())],
            Stroke::new(1.0, theme.border),
        );
        painter.line_segment(
            [pos2(inner.left(), inner.top()), pos2(inner.left(), total.bottom())],
            Stroke::new(1.0, theme.border),
        );
        painter.text(
            pos2(total.left() + 5.0, total.top() + 9.0),
            egui::Align2::LEFT_CENTER,
            "px",
            theme::body(8.0),
            theme.text_faint,
        );
        let step = pick_ruler_step(self.view_zoom);
        let start = self.screen_to_world(inner, inner.min);
        let end = self.screen_to_world(inner, inner.max);
        let mut x = (start.x / step as f64).floor() * step as f64;
        while x <= end.x {
            let sx = self.world_to_screen(inner, Point::new(x, 0.0)).x;
            let major = (x as i64) % (step as i64 * 5) == 0;
            let len = if major { 8.0 } else { 4.0 };
            painter.line_segment(
                [pos2(sx, inner.top()), pos2(sx, inner.top() - len)],
                Stroke::new(1.0, if major { theme.text_faint } else { theme.border_strong }),
            );
            if major {
                painter.text(
                    pos2(sx + 3.0, inner.top() - 9.0),
                    egui::Align2::LEFT_CENTER,
                    format!("{}", x.round() as i64),
                    theme::body(8.0),
                    theme.text_faint,
                );
            }
            x += step as f64;
        }
        let mut y = (start.y / step as f64).floor() * step as f64;
        while y <= end.y {
            let sy = self.world_to_screen(inner, Point::new(0.0, y)).y;
            let major = (y as i64) % (step as i64 * 5) == 0;
            let len = if major { 8.0 } else { 4.0 };
            painter.line_segment(
                [pos2(inner.left(), sy), pos2(inner.left() - len, sy)],
                Stroke::new(1.0, if major { theme.text_faint } else { theme.border_strong }),
            );
            if major {
                painter.text(
                    pos2(inner.left() - 5.0, sy - 3.0),
                    egui::Align2::RIGHT_BOTTOM,
                    format!("{}", y.round() as i64),
                    theme::body(8.0),
                    theme.text_faint,
                );
            }
            y += step as f64;
        }
    }

    // -----------------------------------------------------------------------
    // Presentation
    // -----------------------------------------------------------------------

    pub fn present_canvas(&mut self, ui: &mut Ui, rect: Rect) {
        let t = self.theme();
        let page = self.doc.page_or_first().clone();
        let bounds = page.bounds().unwrap_or(WRect::new(0.0, 0.0, 1000.0, 700.0));
        let pad = 60.0f32;
        let zoom = ((rect.width() - pad * 2.0) / bounds.w as f32)
            .min((rect.height() - pad * 2.0) / bounds.h as f32)
            .clamp(0.05, 4.0);
        let center = bounds.center();
        let pan = rect.center() - rect.min
            - vec2(center.x as f32 * zoom, center.y as f32 * zoom);
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, CornerRadius::ZERO, Color32::from_rgb(0x11, 0x13, 0x17));
        let map = Map {
            canvas: rect,
            pan,
            zoom,
            rotation: 0.0,
            center: Point::default(),
        };
        for id in page.z_order() {
            if let Some(node) = page.node(id) {
                if node.hidden || !page.layer(&node.layer).map(|l| l.visible).unwrap_or(true) {
                    continue;
                }
                if node.is_container() {
                    paint_node_present(&painter, ui.ctx(), &map, &page, node, &t);
                }
            }
        }
        for conn in &page.connectors {
            if conn.hidden {
                continue;
            }
            paint_connector_at(&painter, &map, &page, conn, &t, false);
        }
        for id in page.z_order() {
            if let Some(node) = page.node(id) {
                if node.hidden || !page.layer(&node.layer).map(|l| l.visible).unwrap_or(true) {
                    continue;
                }
                if !node.is_container() {
                    paint_node_present(&painter, ui.ctx(), &map, &page, node, &t);
                }
            }
        }
        let label = format!("{}  ·  {} / {}", page.name, self.doc.active_page + 1, self.doc.pages.len());
        painter.text(
            pos2(rect.center().x, rect.bottom() - 24.0),
            egui::Align2::CENTER_CENTER,
            label,
            theme::body(12.0),
            Color32::from_white_alpha(150),
        );
        if ui.ctx().input(|i| i.pointer.primary_clicked()) {
            if self.doc.active_page + 1 < self.doc.pages.len() {
                self.doc.active_page += 1;
                self.needs_fit = true;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Painting helpers
// ---------------------------------------------------------------------------

fn paint_geometry(
    painter: &egui::Painter,
    geom: &geometry::ShapeGeometry,
    style: &Style,
    map: &Map,
    opacity: f64,
    allow_rect: bool,
) {
    for part in &geom.parts {
        let fill = match part.role {
            PartRole::Main => style.fill.clone(),
            PartRole::Detail => Fill::None,
            PartRole::FillOnly => style.fill.clone(),
            PartRole::Tint => Fill::Solid {
                color: chartcraft_core::color::mix_hex(&style.stroke, "#ffffff", 0.9),
            },
            PartRole::Accent => Fill::Solid {
                color: style.stroke.clone(),
            },
            PartRole::Translucent => Fill::Solid {
                color: chartcraft_core::color::with_alpha(&style.fill.primary(), 0.34),
            },
        };
        let stroke_width = match part.role {
            PartRole::Main | PartRole::Detail => style.stroke_width,
            PartRole::Tint | PartRole::Accent | PartRole::Translucent | PartRole::FillOnly => 0.0,
        };
        let stroke_color = match part.role {
            PartRole::Main | PartRole::Detail => theme::color_f32(&style.stroke, opacity).1,
            _ => Color32::TRANSPARENT,
        };
        let stroke = Stroke::new((stroke_width * map.zoom as f64) as f32, stroke_color);
        let dash = match part.role {
            PartRole::Main | PartRole::Detail => style.stroke_dash,
            _ => chartcraft_core::model::DashStyle::Solid,
        };
        paint_part(
            painter,
            &part.geom,
            &fill,
            stroke,
            dash,
            map,
            opacity,
            allow_rect && map.rotation.abs() < 0.01,
        );
    }
}

fn paint_part(
    painter: &egui::Painter,
    geom: &PartGeom,
    fill: &Fill,
    stroke: Stroke,
    dash: chartcraft_core::model::DashStyle,
    map: &Map,
    opacity: f64,
    allow_rect: bool,
) {
    let fill_color = theme::color_f32(&fill.primary(), opacity).1;
    match geom {
        PartGeom::Rect { rect, radius } => {
            if allow_rect {
                let r = map.rect(*rect);
                if let Fill::Gradient { from, to, angle } = fill {
                    paint_gradient_rect(painter, r, *radius as f32 * map.zoom, from, to, *angle, opacity);
                } else if !fill.is_none() {
                    painter.rect_filled(r, CornerRadius::same((*radius * map.zoom as f64) as u8), fill_color);
                }
                if stroke.width > 0.01 && stroke.color.a() > 0 {
                    if dash == chartcraft_core::model::DashStyle::Solid {
                        // Centre solid outlines like ellipses, polylines and the
                        // SVG export, so changing weight never shifts an edge.
                        painter.rect_stroke(r, CornerRadius::same((*radius * map.zoom as f64) as u8), stroke, StrokeKind::Middle);
                    } else {
                        let pts = rounded_perimeter(*rect, *radius, map);
                        dashed_polyline(painter, &pts, true, stroke, dash);
                    }
                }
            } else {
                let pts = rounded_perimeter(*rect, *radius, map);
                if let Fill::Gradient { from, to, .. } = fill {
                    let mid = chartcraft_core::color::mix_hex(from, to, 0.5);
                    painter.add(Shape::convex_polygon(pts.clone(), theme::color_f32(&mid, opacity).1, Stroke::NONE));
                } else if !fill.is_none() {
                    painter.add(Shape::convex_polygon(pts.clone(), fill_color, Stroke::NONE));
                }
                if stroke.width > 0.01 {
                    if dash == chartcraft_core::model::DashStyle::Solid {
                        painter.add(Shape::line(closed_path(&pts), stroke));
                    } else {
                        dashed_polyline(painter, &pts, true, stroke, dash);
                    }
                }
            }
        }
        PartGeom::Ellipse { rect } => {
            let center = map.p(rect.center());
            let rx = map.len(rect.w / 2.0);
            let ry = map.len(rect.h / 2.0);
            if map.rotation.abs() < 0.01 {
                if let Fill::Gradient { from, to, .. } = fill {
                    let mid = chartcraft_core::color::mix_hex(from, to, 0.5);
                    painter.add(egui::Shape::Ellipse(egui::epaint::EllipseShape {
                        center,
                        radius: vec2(rx, ry),
                        fill: theme::color_f32(&mid, opacity).1,
                        stroke: Stroke::NONE,
                    }));
                } else if !fill.is_none() {
                    painter.add(egui::Shape::Ellipse(egui::epaint::EllipseShape {
                        center,
                        radius: vec2(rx, ry),
                        fill: fill_color,
                        stroke: Stroke::NONE,
                    }));
                }
                if stroke.width > 0.01 {
                    if dash == chartcraft_core::model::DashStyle::Solid {
                        painter.add(egui::Shape::Ellipse(egui::epaint::EllipseShape {
                            center,
                            radius: vec2(rx, ry),
                            fill: Color32::TRANSPARENT,
                            stroke,
                        }));
                    } else {
                        let pts = ellipse_perimeter(*rect, 72, map);
                        dashed_polyline(painter, &pts, true, stroke, dash);
                    }
                }
            } else {
                let pts = ellipse_perimeter(*rect, 72, map);
                if !fill.is_none() {
                    painter.add(Shape::convex_polygon(pts.clone(), fill_color, Stroke::NONE));
                }
                if stroke.width > 0.01 {
                    painter.add(Shape::line(closed_path(&pts), stroke));
                }
            }
        }
        PartGeom::Polygon { points } => {
            let pts: Vec<Pos2> = points.iter().map(|p| map.p(*p)).collect();
            if !fill.is_none() {
                painter.add(Shape::convex_polygon(pts.clone(), fill_color, Stroke::NONE));
            }
            if stroke.width > 0.01 {
                if dash == chartcraft_core::model::DashStyle::Solid {
                    painter.add(Shape::line(closed_path(&pts), stroke));
                } else {
                    dashed_polyline(painter, &pts, true, stroke, dash);
                }
            }
        }
        PartGeom::Polyline { points } => {
            let pts: Vec<Pos2> = points.iter().map(|p| map.p(*p)).collect();
            if stroke.width > 0.01 {
                if dash == chartcraft_core::model::DashStyle::Solid {
                    painter.add(Shape::line(pts, stroke));
                } else {
                    dashed_polyline(painter, &pts, false, stroke, dash);
                }
            }
        }
    }
}

fn paint_gradient_rect(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    from: &str,
    to: &str,
    angle: f64,
    opacity: f64,
) {
    let vertical = ((angle + 45.0).rem_euclid(180.0)) < 90.0;
    let steps = 40;
    let r = radius.max(0.0).min(rect.width().min(rect.height()) / 2.0);
    if vertical {
        for i in 0..steps {
            let t0 = i as f32 / steps as f32;
            let c = theme::color(&chartcraft_core::color::mix_hex(from, to, t0 as f64));
            let c = Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (255.0 * opacity) as u8);
            let y0 = rect.top() + rect.height() * t0;
            let y1 = rect.top() + rect.height() * (i + 1) as f32 / steps as f32;
            let inset = if r > 0.5 {
                let cy = (y0 + y1) / 2.0;
                let dy = (cy - rect.center().y).abs();
                if dy > rect.height() / 2.0 - r {
                    r - (r * r - (dy - (rect.height() / 2.0 - r)).powi(2)).max(0.0).sqrt()
                } else {
                    0.0
                }
            } else {
                0.0
            };
            painter.rect_filled(
                Rect::from_min_max(pos2(rect.left() + inset, y0), pos2(rect.right() - inset, y1)),
                CornerRadius::ZERO,
                c,
            );
        }
    } else {
        for i in 0..steps {
            let t0 = i as f32 / steps as f32;
            let c = theme::color(&chartcraft_core::color::mix_hex(from, to, t0 as f64));
            let c = Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (255.0 * opacity) as u8);
            let x0 = rect.left() + rect.width() * t0;
            let x1 = rect.left() + rect.width() * (i + 1) as f32 / steps as f32;
            let inset = if r > 0.5 {
                let cx = (x0 + x1) / 2.0;
                let dx = (cx - rect.center().x).abs();
                if dx > rect.width() / 2.0 - r {
                    r - (r * r - (dx - (rect.width() / 2.0 - r)).powi(2)).max(0.0).sqrt()
                } else {
                    0.0
                }
            } else {
                0.0
            };
            painter.rect_filled(
                Rect::from_min_max(pos2(x0, rect.top() + inset), pos2(x1, rect.bottom() - inset)),
                CornerRadius::ZERO,
                c,
            );
        }
    }
}

fn rounded_perimeter(rect: WRect, radius: f64, map: &Map) -> Vec<Pos2> {
    let r = radius.min(rect.w.min(rect.h) / 2.0);
    if r < 0.1 {
        return vec![
            map.p(Point::new(rect.x, rect.y)),
            map.p(Point::new(rect.right(), rect.y)),
            map.p(Point::new(rect.right(), rect.bottom())),
            map.p(Point::new(rect.x, rect.bottom())),
        ];
    }
    let mut pts = Vec::new();
    let corners = [
        (rect.x + r, rect.y + r, std::f64::consts::PI, 1.5 * std::f64::consts::PI),
        (rect.right() - r, rect.y + r, 1.5 * std::f64::consts::PI, 2.0 * std::f64::consts::PI),
        (rect.right() - r, rect.bottom() - r, 0.0, 0.5 * std::f64::consts::PI),
        (rect.x + r, rect.bottom() - r, 0.5 * std::f64::consts::PI, std::f64::consts::PI),
    ];
    for (cx, cy, a0, a1) in corners {
        for i in 0..=8 {
            let a = a0 + (a1 - a0) * i as f64 / 8.0;
            pts.push(map.p(Point::new(cx + r * a.cos(), cy + r * a.sin())));
        }
    }
    pts
}

fn ellipse_perimeter(rect: WRect, count: usize, map: &Map) -> Vec<Pos2> {
    (0..count)
        .map(|i| {
            let a = i as f64 / count as f64 * std::f64::consts::TAU;
            map.p(Point::new(
                rect.center().x + rect.w / 2.0 * a.cos(),
                rect.center().y + rect.h / 2.0 * a.sin(),
            ))
        })
        .collect()
}

fn closed_path(points: &[Pos2]) -> Vec<Pos2> {
    if points.len() < 2 {
        return points.to_vec();
    }
    let mut out = points.to_vec();
    if let (Some(a), Some(b)) = (points.first(), points.last()) {
        if a.distance(*b) > 0.1 {
            out.push(*a);
        }
    }
    out
}

fn dashed_polyline(
    painter: &egui::Painter,
    pts: &[Pos2],
    closed: bool,
    stroke: Stroke,
    dash: chartcraft_core::model::DashStyle,
) {
    let w = stroke.width.max(1.0);
    let (d, g) = match dash {
        chartcraft_core::model::DashStyle::Solid => return,
        chartcraft_core::model::DashStyle::Dashed => (w * 4.0, w * 3.0),
        chartcraft_core::model::DashStyle::Dotted => (0.5, w * 2.5),
    };
    let mut list = pts.to_vec();
    if closed {
        list = closed_path(pts);
    }
    if list.len() >= 2 {
        painter.add(Shape::dashed_line(&list, stroke, d, g));
    }
}

/// Dark chrome should not make authored dark text disappear. Text inside a
/// light-filled shape keeps its colour; text sitting directly on the dark
/// canvas is lifted to a neutral light ink.
fn board_text_color(t: &Theme, page: &Page, node: &Node) -> String {
    let style = &node.style;
    if !t.dark {
        return style.text_color.clone();
    }
    if chartcraft_core::color::luminance(&style.text_color) >= 0.55 {
        return style.text_color.clone();
    }
    let own_light_fill = if node.shape_kind() == Some("c4_person") {
        // The person is a glyph with no card fill; its label sits on the page.
        false
    } else {
        match &style.fill {
            Fill::None => false,
            Fill::Solid { color } => chartcraft_core::color::luminance(color) > 0.55,
            Fill::Gradient { from, to, .. } => {
                chartcraft_core::color::luminance(from) > 0.55
                    && chartcraft_core::color::luminance(to) > 0.55
            }
        }
    };
    let light_behind = page.nodes.iter().any(|other| {
        other.id != node.id
            && !other.hidden
            && other.contains(node.center())
            && match &other.style.fill {
                Fill::None => false,
                Fill::Solid { color } => chartcraft_core::color::luminance(color) > 0.62,
                Fill::Gradient { from, to, .. } => {
                    chartcraft_core::color::luminance(from) > 0.62
                        && chartcraft_core::color::luminance(to) > 0.62
                }
            }
    });
    if own_light_fill || light_behind {
        style.text_color.clone()
    } else {
        "#e7eaee".into()
    }
}

fn board_line_color(t: &Theme, hex: &str) -> String {
    if t.dark && chartcraft_core::color::luminance(hex) < 0.45 {
        "#aeb4be".into()
    } else {
        hex.to_string()
    }
}

/// Lift low-contrast line work when it sits directly on the dark canvas.
/// Shapes with a light fill keep their authored dark outlines.
fn board_shape_style(t: &Theme, style: &Style, page_glyph: bool) -> Style {
    let mut out = style.clone();
    if !t.dark {
        return out;
    }
    let light_fill = if page_glyph {
        false
    } else {
        match &style.fill {
            Fill::None => false,
            Fill::Solid { color } => chartcraft_core::color::luminance(color) > 0.55,
            Fill::Gradient { from, to, .. } => {
                chartcraft_core::color::luminance(from) > 0.55
                    && chartcraft_core::color::luminance(to) > 0.55
            }
        }
    };
    if !light_fill && chartcraft_core::color::luminance(&style.stroke) < 0.45 {
        out.stroke = "#aeb4be".into();
    }
    out
}

fn paint_node_text(
    painter: &egui::Painter,
    ctx: &egui::Context,
    map: &Map,
    page: &Page,
    node: &Node,
    text_rect: WRect,
    opacity: f64,
    t: &Theme,
) {
    let text = &node.text;
    if text.trim().is_empty() {
        return;
    }
    let size = (node.style.font_size * map.zoom as f64).clamp(1.0, 200.0) as f32;
    if size < 3.0 {
        return;
    }
    let mut font = if node.style.bold {
        theme::bold(size)
    } else if node.style.italic {
        theme::italic(size)
    } else {
        theme::body(size)
    };
    if node.style.font_family.to_ascii_lowercase().contains("mono") {
        font = FontId::new(size, egui::FontFamily::Monospace);
    }
    let text_hex = board_text_color(t, page, node);
    let color = theme::color_f32(&text_hex, opacity).1;
    let wrap = (text_rect.w * map.zoom as f64) as f32 - 4.0;
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = wrap.max(4.0);
    job.append(
        text,
        0.0,
        egui::TextFormat {
            font_id: font,
            color,
            line_height: Some((node.style.line_height as f32 * size).max(size)),
            underline: if node.style.underline {
                Stroke::new(1.0, color)
            } else {
                Stroke::NONE
            },
            ..Default::default()
        },
    );
    let galley = ctx.fonts(|f| f.layout_job(job));
    let r = map.rect(text_rect);
    let x = match node.style.align {
        TextAlign::Left => r.left(),
        TextAlign::Center => r.center().x - galley.size().x / 2.0,
        TextAlign::Right => r.right() - galley.size().x,
    };
    let y = match node.style.valign {
        VAlign::Top => r.top(),
        VAlign::Middle => r.center().y - galley.size().y / 2.0,
        VAlign::Bottom => r.bottom() - galley.size().y,
    };
    painter.galley(pos2(x, y), galley, color);
}

fn paint_connector(
    painter: &egui::Painter,
    inner: Rect,
    page: &Page,
    conn: &Connector,
    t: &Theme,
    zoom: f32,
    pan: Vec2,
    label: bool,
) {
    let map = Map {
        canvas: inner,
        pan,
        zoom,
        rotation: 0.0,
        center: Point::default(),
    };
    paint_connector_at(painter, &map, page, conn, t, label);
}

fn paint_connector_at(
    painter: &egui::Painter,
    map: &Map,
    page: &Page,
    conn: &Connector,
    t: &Theme,
    label: bool,
) {
    let route = connector_route(page, conn);
    let pts: Vec<Pos2> = route.sample(48).iter().map(|p| map.p(*p)).collect();
    if pts.len() < 2 {
        return;
    }
    let stroke_hex = board_line_color(t, &conn.stroke);
    let stroke = Stroke::new((conn.stroke_width * map.zoom as f64).max(0.8) as f32, theme::color(&stroke_hex));
    if label {
        if !conn.label.trim().is_empty() {
            paint_connector_label(painter, map, page, conn, t);
        }
        return;
    }
    if conn.dash == chartcraft_core::model::DashStyle::Solid {
        painter.add(Shape::line(pts.clone(), stroke));
    } else {
        let (d, g) = match conn.dash {
            chartcraft_core::model::DashStyle::Dashed => (stroke.width * 4.0, stroke.width * 3.0),
            chartcraft_core::model::DashStyle::Dotted => (0.5, stroke.width * 2.5),
            _ => (1.0, 1.0),
        };
        painter.add(Shape::dashed_line(&pts, stroke, d, g));
    }
    // Arrowheads
    let end_dir = route.direction_at_end();
    let start_dir = route.direction_at_start();
    let end = route.end();
    let start = route.start();
    paint_arrow(painter, map, conn, conn.end_arrow, end, end_dir, &stroke);
    paint_arrow(painter, map, conn, conn.start_arrow, start, start_dir, &stroke);
}

fn paint_arrow(
    painter: &egui::Painter,
    map: &Map,
    conn: &Connector,
    arrow: Arrow,
    tip: Point,
    dir: Point,
    stroke: &Stroke,
) {
    let size = (conn.stroke_width * 8.0).max(7.0);
    let width = (conn.stroke_width * 5.0).max(4.5);
    match arrow {
        Arrow::None => {}
        Arrow::Triangle => {
            let pts = arrow_polygon(tip, dir, size, width * 2.0);
            painter.add(Shape::convex_polygon(
                pts.iter().map(|p| map.p(*p)).collect(),
                stroke.color,
                Stroke::NONE,
            ));
        }
        Arrow::Open => {
            let d = dir.normalized();
            let back = tip.sub(d.scale(size));
            let n = Point::new(-d.y, d.x).scale(width);
            painter.add(Shape::line(
                vec![map.p(back.add(n)), map.p(tip), map.p(back.sub(n))],
                *stroke,
            ));
        }
        Arrow::Diamond => {
            let pts = diamond_polygon(tip, dir, size * 1.4, width * 2.0);
            painter.add(Shape::convex_polygon(
                pts.iter().map(|p| map.p(*p)).collect(),
                stroke.color,
                Stroke::NONE,
            ));
        }
        Arrow::Circle => {
            let (c, r) = circle_arrow(tip, dir, size * 0.7);
            painter.circle_filled(map.p(c), (r * map.zoom as f64) as f32, stroke.color);
        }
    }
}

fn paint_connector_label(
    painter: &egui::Painter,
    map: &Map,
    page: &Page,
    conn: &Connector,
    t: &Theme,
) {
    let route = connector_route(page, conn);
    let mid = map.p(route.label_position());
    let size = (11.0 * map.zoom).clamp(8.0, 16.0);
    let label_hex = board_line_color(t, &conn.stroke);
    let galley = painter.ctx().fonts(|f| {
        f.layout(
            conn.label.clone(),
            theme::medium(size),
            theme::color(&label_hex),
            (180.0 * map.zoom).max(40.0),
        )
    });
    let pad = vec2(6.0, 3.0);
    let bg = Rect::from_center_size(mid, galley.size() + pad * 2.0);
    painter.rect_filled(bg, CornerRadius::same(3), if t.dark { t.panel } else { Color32::from_white_alpha(235) });
    painter.rect_stroke(bg, CornerRadius::same(3), Stroke::new(0.8, t.border), StrokeKind::Inside);
    painter.galley(bg.min + pad, galley, theme::color(&label_hex));
}

fn theme_color_opacity(hex: &str, opacity: f64) -> (Color32, Color32) {
    theme::color_f32(hex, opacity)
}

fn paint_node_present(
    painter: &egui::Painter,
    ctx: &egui::Context,
    map: &Map,
    page: &Page,
    node: &Node,
    t: &Theme,
) {
    let page_glyph = matches!(node.shape_kind(), Some("seq_actor" | "check"));
    let style = board_shape_style(t, &node.style, page_glyph);
    if style.shadow {
        theme::soft_shadow(painter, map.rect(node.rotated_bounds()), 6.0, t.shadow, 4.0);
    }
    match &node.kind {
        NodeKind::Shape { shape } => {
            let geom = geometry::shape_geometry(shape, node.rect(), &style);
            paint_geometry(painter, &geom, &style, map, 1.0, true);
            if let Some(tr) = geom.text_rect {
                paint_node_text(painter, ctx, map, page, node, tr, 1.0, t);
            }
        }
        NodeKind::Frame => {
            let geom = geometry::shape_geometry("frame", node.rect(), &style);
            paint_geometry(painter, &geom, &style, map, 1.0, true);
        }
        NodeKind::Text => paint_node_text(painter, ctx, map, page, node, node.rect(), 1.0, t),
        NodeKind::Sticky => {
            let geom = geometry::shape_geometry("sticky", node.rect(), &style);
            paint_geometry(painter, &geom, &style, map, 1.0, true);
            if let Some(tr) = geom.text_rect {
                paint_node_text(painter, ctx, map, page, node, tr, 1.0, t);
            }
        }
        NodeKind::Image { .. } => {
            let r = map.rect(node.rect());
            painter.rect_filled(r, CornerRadius::same(6), t.panel_alt);
            painter.rect_stroke(r, CornerRadius::same(6), Stroke::new(1.0, t.border_strong), StrokeKind::Inside);
            icons::paint_icon(painter, r.shrink(24.0), Icon::Image, t.text_faint, 1.5);
        }
        NodeKind::Freehand { points, pen_width } => {
            let pts: Vec<Pos2> = points
                .iter()
                .map(|[x, y]| map.p(Point::new(node.x + x * node.w, node.y + y * node.h)))
                .collect();
            painter.add(Shape::line(pts, Stroke::new((*pen_width * map.zoom as f64) as f32, theme::color(&style.stroke))));
        }
    }
}

// ---------------------------------------------------------------------------
// Library preview
// ---------------------------------------------------------------------------

pub fn paint_shape_preview(painter: &egui::Painter, rect: Rect, kind: &str, t: &Theme) {
    let style = Style::for_shape(kind);
    let w = 100.0;
    let h = 80.0;
    let world = WRect::new(0.0, 0.0, w, h);
    let geom = geometry::shape_geometry(kind, world, &style);
    let scale = (rect.width() / w as f32).min(rect.height() / h as f32) * 0.92;
    let origin = rect.center() - vec2(w as f32 * scale / 2.0, h as f32 * scale / 2.0);
    let map = Map {
        canvas: Rect::from_min_size(origin, vec2(1.0, 1.0)),
        pan: Vec2::ZERO,
        zoom: scale,
        rotation: 0.0,
        center: Point::default(),
    };
    let fill = if kind.starts_with("sticky") {
        Fill::solid("#ffd6e8")
    } else if matches!(kind, "container" | "frame" | "line" | "arrow" | "double_arrow" | "dashed_line") {
        Fill::None
    } else {
        Fill::solid(if t.dark { "#2b3038" } else { "#f7f8fa" })
    };
    for part in &geom.parts {
        let role_fill = match part.role {
            PartRole::Main => fill.clone(),
            PartRole::Detail => Fill::None,
            PartRole::FillOnly => fill.clone(),
            PartRole::Tint => Fill::solid(chartcraft_core::color::mix_hex(&theme::hex(t.text_dim), "#ffffff", 0.9)),
            PartRole::Accent => Fill::solid(theme::hex(t.text_dim)),
            PartRole::Translucent => Fill::solid(chartcraft_core::color::with_alpha(&fill.primary(), 0.34)),
        };
        let sw = match part.role {
            PartRole::Main => 1.4,
            PartRole::Detail => 1.1,
            _ => 0.0,
        };
        let stroke = Stroke::new(sw, t.text_dim);
        let dash = if matches!(kind, "container" | "frame") {
            chartcraft_core::model::DashStyle::Dashed
        } else {
            chartcraft_core::model::DashStyle::Solid
        };
        paint_part(painter, &part.geom, &role_fill, stroke, dash, &map, 1.0, true);
    }
}

// ---------------------------------------------------------------------------
// Template previews
// ---------------------------------------------------------------------------

pub fn paint_doc_preview(painter: &egui::Painter, rect: Rect, doc: &Document, t: &Theme) {
    let page = doc.page_or_first();
    let bounds = page
        .bounds()
        .unwrap_or(WRect::new(0.0, 0.0, 1000.0, 700.0))
        .expand(20.0);
    let scale = (rect.width() / bounds.w as f32)
        .min(rect.height() / bounds.h as f32)
        .max(0.01);
    let pan = vec2(
        rect.center().x - bounds.center().x as f32 * scale,
        rect.center().y - bounds.center().y as f32 * scale,
    );
    let map = Map {
        canvas: Rect::from_min_size(Pos2::ZERO, vec2(1.0, 1.0)),
        pan,
        zoom: scale,
        rotation: 0.0,
        center: Point::default(),
    };
    let clip = painter.with_clip_rect(rect);
    clip.rect_filled(rect, CornerRadius::same(4), if t.dark { t.panel_alt } else { Color32::WHITE });
    for id in page.z_order() {
        if let Some(node) = page.node(id) {
            if node.is_container() {
                paint_preview_node(&clip, &map, node);
            }
        }
    }
    for conn in &page.connectors {
        if conn.hidden {
            continue;
        }
        let route = connector_route(page, conn);
        let pts: Vec<Pos2> = route.sample(24).iter().map(|p| map.p(*p)).collect();
        if pts.len() >= 2 {
            clip.add(Shape::line(pts, Stroke::new((conn.stroke_width * scale as f64).max(0.6) as f32, t.text_faint)));
        }
    }
    for id in page.z_order() {
        if let Some(node) = page.node(id) {
            if !node.is_container() {
                paint_preview_node(&clip, &map, node);
            }
        }
    }
}

fn paint_preview_node(painter: &egui::Painter, map: &Map, node: &Node) {
    match &node.kind {
        NodeKind::Shape { shape } => {
            let geom = geometry::shape_geometry(shape, node.rect(), &node.style);
            let fill = match &node.style.fill {
                Fill::None => Color32::TRANSPARENT,
                Fill::Solid { color } => theme::color(color),
                Fill::Gradient { from, to, .. } => theme::color(&chartcraft_core::color::mix_hex(from, to, 0.5)),
            };
            let stroke = theme::color(&node.style.stroke);
            for part in &geom.parts {
                let (f, s) = match part.role {
                    PartRole::Main => (fill, Stroke::new(1.0, stroke)),
                    PartRole::Detail => (Color32::TRANSPARENT, Stroke::new(0.8, stroke)),
                    PartRole::FillOnly => (fill, Stroke::NONE),
                    PartRole::Tint => (
                        theme::color(&chartcraft_core::color::mix_hex(&node.style.stroke, "#ffffff", 0.9)),
                        Stroke::NONE,
                    ),
                    PartRole::Accent => (stroke, Stroke::NONE),
                    PartRole::Translucent => (fill.gamma_multiply(0.4), Stroke::NONE),
                };
                match &part.geom {
                    PartGeom::Rect { rect, radius } => {
                        let r = map.rect(*rect);
                        painter.rect_filled(r, CornerRadius::same((*radius * map.zoom as f64).min(6.0) as u8), f);
                        if s.width > 0.0 {
                            painter.rect_stroke(r, CornerRadius::same((*radius * map.zoom as f64).min(6.0) as u8), s, StrokeKind::Inside);
                        }
                    }
                    PartGeom::Ellipse { rect } => {
                        painter.add(egui::Shape::Ellipse(egui::epaint::EllipseShape {
                            center: map.p(rect.center()),
                            radius: vec2(map.len(rect.w / 2.0), map.len(rect.h / 2.0)),
                            fill: f,
                            stroke: s,
                        }));
                    }
                    PartGeom::Polygon { points } => {
                        let pts: Vec<Pos2> = points.iter().map(|p| map.p(*p)).collect();
                        painter.add(Shape::convex_polygon(pts, f, s));
                    }
                    PartGeom::Polyline { points } => {
                        let pts: Vec<Pos2> = points.iter().map(|p| map.p(*p)).collect();
                        painter.add(Shape::line(pts, s));
                    }
                }
            }
            if !node.text.trim().is_empty() {
                // A few tiny bars suggest text at thumbnail size.
                let r = map.rect(geom.text_rect.unwrap_or(node.rect()).inset(8.0));
                let color = theme::color(&node.style.text_color).gamma_multiply(0.55);
                let rows = 2;
                for i in 0..rows {
                    let y = r.top() + r.height() * (0.25 + i as f32 * 0.3);
                    let w = r.width() * (0.8 - i as f32 * 0.25);
                    painter.rect_filled(
                        Rect::from_min_size(pos2(r.center().x - w / 2.0, y), vec2(w, (1.5 * map.zoom as f32).max(1.0))),
                        CornerRadius::same(1),
                        color,
                    );
                }
            }
        }
        NodeKind::Text => {
            let r = map.rect(node.rect());
            let color = theme::color(&node.style.text_color).gamma_multiply(0.7);
            for i in 0..3 {
                let y = r.top() + r.height() * (0.2 + i as f32 * 0.25);
                painter.rect_filled(
                    Rect::from_min_size(pos2(r.left(), y), vec2(r.width() * (0.9 - i as f32 * 0.2), 2.0)),
                    CornerRadius::same(1),
                    color,
                );
            }
        }
        NodeKind::Sticky => {
            let fill = theme::color(&node.style.fill.primary());
            let r = map.rect(node.rect());
            painter.rect_filled(r, CornerRadius::same(2), fill);
            let color = theme::color(&node.style.text_color).gamma_multiply(0.5);
            for i in 0..3 {
                let y = r.top() + r.height() * (0.25 + i as f32 * 0.2);
                painter.rect_filled(
                    Rect::from_min_size(pos2(r.left() + 4.0, y), vec2(r.width() - 8.0 - i as f32 * 6.0, 1.5)),
                    CornerRadius::same(1),
                    color,
                );
            }
        }
        NodeKind::Frame => {
            let r = map.rect(node.rect());
            painter.rect_stroke(
                r,
                CornerRadius::same(2),
                Stroke::new(0.8, theme::color("#ced4db")),
                StrokeKind::Inside,
            );
        }
        NodeKind::Image { .. } => {
            let r = map.rect(node.rect());
            painter.rect_filled(r, CornerRadius::same(3), theme::color("#e6e9ed"));
        }
        NodeKind::Freehand { points, .. } => {
            let pts: Vec<Pos2> = points
                .iter()
                .map(|[x, y]| map.p(Point::new(node.x + x * node.w, node.y + y * node.h)))
                .collect();
            painter.add(Shape::line(pts, Stroke::new(1.0, theme::color(&node.style.stroke))));
        }
    }
}

// ---------------------------------------------------------------------------
// Utilities
// ---------------------------------------------------------------------------

fn decode_texture(ctx: &egui::Context, id: &str, data: &str) -> Option<egui::TextureHandle> {
    let payload = data.split(',').nth(1).unwrap_or(data);
    let bytes = base64::engine::general_purpose::STANDARD.decode(payload).ok()?;
    let img = image::load_from_memory(&bytes).ok()?;
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let color = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], rgba.as_raw());
    Some(ctx.load_texture(format!("board-image-{id}"), color, egui::TextureOptions::LINEAR))
}

fn world_pos(p: Pos2) -> Point {
    Point::new(p.x as f64, p.y as f64)
}

fn self_node_screen(app: &ChartCraftApp, inner: Rect, node: &Node) -> Rect {
    Rect::from_min_max(
        app.world_to_screen(inner, Point::new(node.x, node.y)),
        app.world_to_screen(inner, Point::new(node.x + node.w, node.y + node.h)),
    )
}

fn pick_ruler_step(zoom: f32) -> f64 {
    let candidates = [10.0, 20.0, 25.0, 50.0, 100.0, 200.0, 250.0, 500.0, 1000.0];
    for c in candidates {
        if c as f32 * zoom >= 60.0 {
            return c;
        }
    }
    2000.0
}

/// Place a constrained size against the handle's opposite edge/corner.
fn anchored_resize(start: WRect, handle: Handle, w: f64, h: f64) -> WRect {
    let x = match handle {
        Handle::W | Handle::Nw | Handle::Sw => start.x + start.w - w,
        Handle::E | Handle::Ne | Handle::Se => start.x,
        _ => start.x + (start.w - w) / 2.0,
    };
    let y = match handle {
        Handle::N | Handle::Ne | Handle::Nw => start.y + start.h - h,
        Handle::S | Handle::Se | Handle::Sw => start.y,
        _ => start.y + (start.h - h) / 2.0,
    };
    WRect::new(x, y, w, h)
}

/// Resize one symbol without letting a locked axis distort its drawing.
fn constrained_single_resize(kind: &str, start: WRect, raw: WRect, handle: Handle) -> WRect {
    let rule = resize_rule(kind);
    if rule == ResizeRule::Free {
        return raw;
    }
    let width_scale = if start.w > 0.01 { (raw.w / start.w).max(0.01) } else { 1.0 };
    let height_scale = if start.h > 0.01 { (raw.h / start.h).max(0.01) } else { 1.0 };
    let (w, h) = match rule {
        ResizeRule::Free => return raw,
        ResizeRule::Aspect => {
            let aspect = natural_aspect(kind).unwrap_or_else(|| {
                if start.h > 0.01 { start.w / start.h } else { 1.0 }
            });
            let use_height = matches!(handle, Handle::N | Handle::S)
                || (matches!(
                    handle,
                    Handle::Ne | Handle::Se | Handle::Sw | Handle::Nw
                ) && height_scale > width_scale);
            if use_height {
                let h = (start.h * height_scale).max(4.0);
                (h * aspect, h)
            } else {
                let w = (start.w * width_scale).max(4.0);
                (w, w / aspect)
            }
        }
        ResizeRule::Horizontal => {
            if matches!(handle, Handle::N | Handle::S) {
                return start;
            }
            ((start.w * width_scale).max(4.0), start.h)
        }
        ResizeRule::Vertical => {
            if matches!(handle, Handle::E | Handle::W) {
                return start;
            }
            (start.w, (start.h * height_scale).max(4.0))
        }
    };
    anchored_resize(start, handle, w, h)
}

fn resize_cursor(h: Handle) -> egui::CursorIcon {
    match h {
        Handle::N | Handle::S => egui::CursorIcon::ResizeVertical,
        Handle::E | Handle::W => egui::CursorIcon::ResizeHorizontal,
        Handle::Ne | Handle::Sw => egui::CursorIcon::ResizeNeSw,
        Handle::Nw | Handle::Se => egui::CursorIcon::ResizeNwSe,
        Handle::Rotate => egui::CursorIcon::Alias,
    }
}

fn routing_name(r: Routing) -> &'static str {
    match r {
        Routing::Straight => "straight",
        Routing::Elbow => "elbow",
        Routing::Curved => "curved",
    }
}

fn arrow_name(a: Arrow) -> &'static str {
    match a {
        Arrow::None => "none",
        Arrow::Triangle => "triangle",
        Arrow::Open => "open",
        Arrow::Diamond => "diamond",
        Arrow::Circle => "circle",
    }
}

fn commands_expand(app: &ChartCraftApp, ids: &[String]) -> Vec<String> {
    chartcraft_core::commands::expand_groups(app.doc.page_or_first(), ids)
}
