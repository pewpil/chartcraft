//! ChartCraft document model.
//!
//! Every board is a plain JSON document made of pages, layers, nodes and
//! connectors. The model is deliberately UI-free so the GUI, the CLI and the
//! MCP server can share it.

use crate::data::{ConditionalRule, DataBinding, DataTable};
use crate::facilitation::FacilitationState;
use serde::{Deserialize, Serialize};

pub const FORMAT_VERSION: u32 = 1;
pub const DEFAULT_FONT: &str = "Noto Sans";

// Product palette.
pub const INK: &str = "#282c33";
pub const TEXT: &str = "#3a414a";
pub const MUTED: &str = "#5d646f";
pub const BORDER: &str = "#dfe3e8";
pub const CANVAS: &str = "#fafbfc";
pub const INDIGO: &str = "#4f4fe0";
pub const LAVENDER: &str = "#dedeff";
pub const TEAL: &str = "#b8f5ed";
pub const ORANGE: &str = "#ffca73";
pub const PINK: &str = "#ffd6e8";
pub const LIME: &str = "#b1f57f";
pub const SKY: &str = "#cfe4ff";
pub const YELLOW: &str = "#fff3d9";
pub const RED: &str = "#ff8f8f";

/// Seconds since the Unix epoch.
pub fn now_ts() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// Document
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Document {
    #[serde(default = "default_format")]
    pub format: String,
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub title: String,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub pages: Vec<Page>,
    #[serde(default)]
    pub active_page: usize,
    #[serde(default = "default_one")]
    pub next_id: u64,
    #[serde(default)]
    pub created_at: i64,
    #[serde(default)]
    pub updated_at: i64,
    #[serde(default = "default_app")]
    pub app: String,
    #[serde(default)]
    pub facilitation: FacilitationState,
    #[serde(default)]
    pub data_tables: Vec<DataTable>,
    #[serde(default)]
    pub conditional_rules: Vec<ConditionalRule>,
}

fn default_format() -> String {
    "chartcraft".to_string()
}
fn default_version() -> u32 {
    FORMAT_VERSION
}
fn default_theme() -> String {
    "light".to_string()
}
fn default_one() -> u64 {
    1
}
fn default_app() -> String {
    "ChartCraft".to_string()
}

impl Default for Document {
    fn default() -> Self {
        Self::new("Untitled board")
    }
}

impl Document {
    pub fn new(title: impl Into<String>) -> Self {
        let mut doc = Self {
            format: default_format(),
            version: FORMAT_VERSION,
            title: title.into(),
            theme: "light".to_string(),
            description: String::new(),
            pages: Vec::new(),
            active_page: 0,
            next_id: 1,
            created_at: now_ts(),
            updated_at: now_ts(),
            app: default_app(),
            facilitation: FacilitationState::default(),
            data_tables: Vec::new(),
            conditional_rules: Vec::new(),
        };
        doc.add_page("Page 1");
        doc
    }

    /// Allocate a stable id such as `n12`, `c3`, `p2` or `l4`.
    pub fn alloc_id(&mut self, prefix: &str) -> String {
        let id = format!("{prefix}{}", self.next_id);
        self.next_id += 1;
        id
    }

    pub fn touch(&mut self) {
        self.updated_at = now_ts();
    }

    pub fn page(&self, index: usize) -> Option<&Page> {
        self.pages.get(index)
    }

    pub fn page_mut(&mut self, index: usize) -> Option<&mut Page> {
        self.pages.get_mut(index)
    }

    pub fn active_page(&self) -> Option<&Page> {
        self.pages.get(self.active_page)
    }

    pub fn active_page_mut(&mut self) -> Option<&mut Page> {
        let i = self.active_page;
        self.pages.get_mut(i)
    }

    /// The active page, falling back to the first page.
    pub fn page_or_first(&self) -> &Page {
        self.pages
            .get(self.active_page)
            .or_else(|| self.pages.first())
            .expect("a document always has a page")
    }

    pub fn page_or_first_mut(&mut self) -> &mut Page {
        if self.active_page >= self.pages.len() {
            self.active_page = 0;
        }
        let index = if self.pages.get(self.active_page).is_some() {
            self.active_page
        } else {
            0
        };
        &mut self.pages[index]
    }

    pub fn add_page(&mut self, name: impl Into<String>) -> String {
        let pid = self.alloc_id("p");
        let lid = self.alloc_id("l");
        let page = Page {
            id: pid.clone(),
            name: name.into(),
            layers: vec![Layer::new(lid, "Layer 1")],
            nodes: Vec::new(),
            connectors: Vec::new(),
            comments: Vec::new(),
            background: "#ffffff".to_string(),
            grid: true,
            grid_size: 20.0,
        };
        self.pages.push(page);
        self.touch();
        pid
    }

    pub fn remove_page(&mut self, index: usize) -> Result<(), String> {
        if self.pages.len() <= 1 {
            return Err("a board must keep at least one page".into());
        }
        if index >= self.pages.len() {
            return Err(format!("page index {index} is out of range"));
        }
        self.pages.remove(index);
        if index < self.active_page {
            self.active_page -= 1;
        } else if self.active_page >= self.pages.len() {
            self.active_page = self.pages.len() - 1;
        }
        self.touch();
        Ok(())
    }

    pub fn duplicate_page(&mut self, index: usize) -> Result<String, String> {
        let mut page = self
            .pages
            .get(index)
            .ok_or_else(|| format!("page index {index} is out of range"))?
            .clone();
        let pid = self.alloc_id("p");
        page.id = pid.clone();
        page.name = format!("{} copy", page.name);
        // Give every object in the copied page a fresh id and remap connectors.
        let mut map = std::collections::HashMap::new();
        for layer in &mut page.layers {
            let id = self.alloc_id("l");
            map.insert(layer.id.clone(), id.clone());
            layer.id = id;
        }
        for node in &mut page.nodes {
            let id = self.alloc_id("n");
            map.insert(node.id.clone(), id.clone());
            node.id = id;
            if let Some(layer) = map.get(&node.layer) {
                node.layer = layer.clone();
            }
        }
        for conn in &mut page.connectors {
            let id = self.alloc_id("c");
            map.insert(conn.id.clone(), id.clone());
            conn.id = id;
            if let Some(layer) = map.get(&conn.layer) {
                conn.layer = layer.clone();
            }
            if let Endpoint::Attached { node, .. } = &mut conn.from {
                if let Some(new) = map.get(node) {
                    *node = new.clone();
                }
            }
            if let Endpoint::Attached { node, .. } = &mut conn.to {
                if let Some(new) = map.get(node) {
                    *node = new.clone();
                }
            }
        }
        for comment in &mut page.comments {
            let id = self.alloc_id("m");
            comment.id = id;
        }
        self.pages.insert(index + 1, page);
        self.active_page = index + 1;
        self.touch();
        Ok(pid)
    }

    pub fn move_page(&mut self, from: usize, to: usize) -> Result<(), String> {
        if from >= self.pages.len() || to >= self.pages.len() {
            return Err("page index out of range".into());
        }
        let page = self.pages.remove(from);
        self.pages.insert(to, page);
        self.active_page = to;
        self.touch();
        Ok(())
    }

    pub fn node(&self, id: &str) -> Option<&Node> {
        self.pages
            .iter()
            .find_map(|p| p.nodes.iter().find(|n| n.id == id))
    }

    pub fn node_mut(&mut self, id: &str) -> Option<&mut Node> {
        self.pages
            .iter_mut()
            .find_map(|p| p.nodes.iter_mut().find(|n| n.id == id))
    }

    pub fn node_location(&self, id: &str) -> Option<(usize, usize)> {
        for (pi, page) in self.pages.iter().enumerate() {
            if let Some(ni) = page.nodes.iter().position(|n| n.id == id) {
                return Some((pi, ni));
            }
        }
        None
    }

    pub fn connector_location(&self, id: &str) -> Option<(usize, usize)> {
        for (pi, page) in self.pages.iter().enumerate() {
            if let Some(ci) = page.connectors.iter().position(|c| c.id == id) {
                return Some((pi, ci));
            }
        }
        None
    }

    pub fn bounds(&self, page: usize) -> Option<Rect> {
        self.pages.get(page).and_then(|p| p.bounds())
    }

    pub fn all_node_ids(&self, page: usize) -> Vec<String> {
        self.pages
            .get(page)
            .map(|p| p.nodes.iter().map(|n| n.id.clone()).collect())
            .unwrap_or_default()
    }
}

// ---------------------------------------------------------------------------
// Page, layer, comment
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Page {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub layers: Vec<Layer>,
    #[serde(default)]
    pub nodes: Vec<Node>,
    #[serde(default)]
    pub connectors: Vec<Connector>,
    #[serde(default)]
    pub comments: Vec<Comment>,
    #[serde(default = "default_page_bg")]
    pub background: String,
    #[serde(default = "default_true")]
    pub grid: bool,
    #[serde(default = "default_grid_size")]
    pub grid_size: f64,
}

fn default_page_bg() -> String {
    "#ffffff".to_string()
}
fn default_true() -> bool {
    true
}
fn default_grid_size() -> f64 {
    20.0
}

impl Page {
    pub fn layer(&self, id: &str) -> Option<&Layer> {
        self.layers.iter().find(|l| l.id == id)
    }

    pub fn layer_mut(&mut self, id: &str) -> Option<&mut Layer> {
        self.layers.iter_mut().find(|l| l.id == id)
    }

    pub fn first_layer_id(&self) -> String {
        self.layers
            .first()
            .map(|l| l.id.clone())
            .unwrap_or_else(|| "l1".into())
    }

    pub fn node(&self, id: &str) -> Option<&Node> {
        self.nodes.iter().find(|n| n.id == id)
    }

    pub fn node_mut(&mut self, id: &str) -> Option<&mut Node> {
        self.nodes.iter_mut().find(|n| n.id == id)
    }

    pub fn connector(&self, id: &str) -> Option<&Connector> {
        self.connectors.iter().find(|c| c.id == id)
    }

    pub fn connector_mut(&mut self, id: &str) -> Option<&mut Connector> {
        self.connectors.iter_mut().find(|c| c.id == id)
    }

    pub fn add_node(&mut self, node: Node) -> String {
        let id = node.id.clone();
        self.nodes.push(node);
        id
    }

    pub fn visible_nodes(&self) -> impl Iterator<Item = &Node> {
        let visible_layers: Vec<&str> = self
            .layers
            .iter()
            .filter(|l| l.visible)
            .map(|l| l.id.as_str())
            .collect();
        self.nodes
            .iter()
            .filter(move |n| !n.hidden && visible_layers.iter().any(|l| *l == n.layer))
    }

    pub fn bounds(&self) -> Option<Rect> {
        let mut it = self.visible_nodes();
        let first = it.next()?;
        let mut r = first.rotated_bounds();
        for n in it {
            r = r.union(n.rotated_bounds());
        }
        Some(r)
    }

    /// All objects on the page, topmost last, sorted by layer order.
    pub fn z_order(&self) -> Vec<&str> {
        let mut out = Vec::new();
        for layer in &self.layers {
            for node in self.nodes.iter().filter(|n| n.layer == layer.id) {
                out.push(node.id.as_str());
            }
        }
        for node in &self.nodes {
            if !self.layers.iter().any(|l| l.id == node.layer) {
                out.push(node.id.as_str());
            }
        }
        out
    }

    pub fn hidden_layers(&self) -> Vec<String> {
        self.layers
            .iter()
            .filter(|l| !l.visible)
            .map(|l| l.id.clone())
            .collect()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Layer {
    pub id: String,
    pub name: String,
    #[serde(default = "default_true")]
    pub visible: bool,
    #[serde(default)]
    pub locked: bool,
}

impl Layer {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            visible: true,
            locked: false,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Comment {
    pub id: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default)]
    pub node: Option<String>,
    #[serde(default)]
    pub resolved: bool,
    #[serde(default)]
    pub created_at: i64,
}

// ---------------------------------------------------------------------------
// Node
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Node {
    pub id: String,
    #[serde(flatten)]
    pub kind: NodeKind,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    #[serde(default)]
    pub rotation: f64,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub style: Style,
    #[serde(default = "default_layer_ref")]
    pub layer: String,
    #[serde(default)]
    pub group: Option<String>,
    #[serde(default)]
    pub locked: bool,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub link: String,
    #[serde(default)]
    pub data: Option<DataBinding>,
}

fn default_layer_ref() -> String {
    "l1".to_string()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum NodeKind {
    Shape {
        #[serde(default = "default_shape")]
        shape: String,
    },
    Text,
    Sticky,
    Frame,
    Image {
        /// A `data:image/...;base64,...` URL, so boards remain self-contained.
        #[serde(default)]
        data: String,
        #[serde(default)]
        fit: String,
    },
    Freehand {
        /// Normalised points (0..1) inside the node rectangle.
        #[serde(default)]
        points: Vec<[f64; 2]>,
        #[serde(default = "default_pen_width")]
        pen_width: f64,
    },
}

fn default_shape() -> String {
    "rectangle".to_string()
}
fn default_pen_width() -> f64 {
    2.0
}

impl Node {
    pub fn new(
        id: impl Into<String>,
        kind: NodeKind,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
    ) -> Self {
        Self {
            id: id.into(),
            kind,
            x,
            y,
            w,
            h,
            rotation: 0.0,
            text: String::new(),
            name: String::new(),
            style: Style::default(),
            layer: default_layer_ref(),
            group: None,
            locked: false,
            hidden: false,
            link: String::new(),
            data: None,
        }
    }

    pub fn shape(
        id: impl Into<String>,
        shape: impl Into<String>,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
    ) -> Self {
        let shape = shape.into();
        let style = Style::for_shape(&shape);
        let mut n = Self::new(id, NodeKind::Shape { shape }, x, y, w, h);
        n.style = style;
        n
    }

    pub fn text(
        id: impl Into<String>,
        text: impl Into<String>,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
    ) -> Self {
        let mut n = Self::new(id, NodeKind::Text, x, y, w, h);
        n.text = text.into();
        n.style = Style::for_text();
        n
    }

    pub fn sticky(
        id: impl Into<String>,
        text: impl Into<String>,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        color: impl Into<String>,
    ) -> Self {
        let mut n = Self::new(id, NodeKind::Sticky, x, y, w, h);
        n.text = text.into();
        n.style = Style::for_sticky();
        n.style.fill = Fill::solid(color);
        n
    }

    pub fn frame(
        id: impl Into<String>,
        text: impl Into<String>,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
    ) -> Self {
        let mut n = Self::new(id, NodeKind::Frame, x, y, w, h);
        n.text = text.into();
        n.style = Style::for_frame();
        n
    }

    pub fn image(
        id: impl Into<String>,
        data: impl Into<String>,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
    ) -> Self {
        let mut n = Self::new(
            id,
            NodeKind::Image {
                data: data.into(),
                fit: "contain".into(),
            },
            x,
            y,
            w,
            h,
        );
        n.style = Style::for_image();
        n
    }

    pub fn rect(&self) -> Rect {
        Rect::new(self.x, self.y, self.w, self.h)
    }

    pub fn center(&self) -> Point {
        self.rect().center()
    }

    /// Bounds after rotation, used for view fitting and marquee selection.
    pub fn rotated_bounds(&self) -> Rect {
        if self.rotation.abs() < 0.01 {
            return self.rect();
        }
        let c = self.center();
        let pts = self.rect().corners().map(|p| rotate_point(p, c, self.rotation));
        Rect::from_points(&pts)
    }

    pub fn shape_kind(&self) -> Option<&str> {
        match &self.kind {
            NodeKind::Shape { shape } => Some(shape.as_str()),
            _ => None,
        }
    }

    pub fn kind_name(&self) -> &'static str {
        match self.kind {
            NodeKind::Shape { .. } => "shape",
            NodeKind::Text => "text",
            NodeKind::Sticky => "sticky",
            NodeKind::Frame => "frame",
            NodeKind::Image { .. } => "image",
            NodeKind::Freehand { .. } => "freehand",
        }
    }

    pub fn is_decoration(&self) -> bool {
        matches!(self.kind, NodeKind::Frame)
    }

    /// True for objects that sit behind connectors and other content.
    pub fn is_container(&self) -> bool {
        match &self.kind {
            NodeKind::Frame => true,
            NodeKind::Shape { shape } => matches!(
                shape.as_str(),
                "container" | "swimlane" | "pool" | "frame"
            ),
            _ => false,
        }
    }

    pub fn contains(&self, p: Point) -> bool {
        let c = self.center();
        let local = rotate_point(p, c, -self.rotation);
        self.rect().contains(local)
    }

    pub fn anchor_point(&self, anchor: Anchor, towards: Option<Point>) -> Point {
        let r = self.rect();
        let side = match anchor {
            Anchor::Auto => {
                let c = r.center();
                let t = towards.unwrap_or(c);
                let dx = t.x - c.x;
                let dy = t.y - c.y;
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
            other => other,
        };
        let p = match side {
            Anchor::Top => Point::new(r.center().x, r.y),
            Anchor::Right => Point::new(r.right(), r.center().y),
            Anchor::Bottom => Point::new(r.center().x, r.bottom()),
            Anchor::Left => Point::new(r.x, r.center().y),
            Anchor::Auto => r.center(),
        };
        if self.rotation.abs() > 0.01 {
            rotate_point(p, r.center(), self.rotation)
        } else {
            p
        }
    }

    pub fn set_text_style(&mut self, f: impl FnOnce(&mut Style)) {
        f(&mut self.style);
    }

    /// Human-friendly description for the inspector and CLI inspect output.
    pub fn describe(&self) -> String {
        match &self.kind {
            NodeKind::Shape { shape } => format!("{shape} \"{}\"", truncate(&self.text, 32)),
            NodeKind::Text => format!("text \"{}\"", truncate(&self.text, 40)),
            NodeKind::Sticky => format!("sticky note \"{}\"", truncate(&self.text, 32)),
            NodeKind::Frame => format!("frame \"{}\"", truncate(&self.text, 40)),
            NodeKind::Image { .. } => format!("image \"{}\"", truncate(&self.name, 40)),
            NodeKind::Freehand { points, .. } => format!("freehand ({} points)", points.len()),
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

// ---------------------------------------------------------------------------
// Style
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Style {
    #[serde(default)]
    pub fill: Fill,
    #[serde(default = "default_stroke")]
    pub stroke: String,
    #[serde(default = "default_stroke_width")]
    pub stroke_width: f64,
    #[serde(default)]
    pub stroke_dash: DashStyle,
    #[serde(default)]
    pub radius: f64,
    #[serde(default = "default_opacity")]
    pub opacity: f64,
    #[serde(default)]
    pub shadow: bool,
    #[serde(default = "default_font")]
    pub font_family: String,
    #[serde(default = "default_font_size")]
    pub font_size: f64,
    #[serde(default)]
    pub bold: bool,
    #[serde(default)]
    pub italic: bool,
    #[serde(default)]
    pub underline: bool,
    #[serde(default)]
    pub align: TextAlign,
    #[serde(default)]
    pub valign: VAlign,
    #[serde(default = "default_text_color")]
    pub text_color: String,
    #[serde(default = "default_line_height")]
    pub line_height: f64,
}

fn default_stroke() -> String {
    "#3a414a".into()
}
fn default_stroke_width() -> f64 {
    1.5
}
fn default_opacity() -> f64 {
    1.0
}
fn default_font_size() -> f64 {
    14.0
}
fn default_font() -> String {
    DEFAULT_FONT.to_string()
}
fn default_text_color() -> String {
    "#282c33".into()
}
fn default_line_height() -> f64 {
    1.3
}

impl Default for Style {
    fn default() -> Self {
        Self {
            fill: Fill::solid("#ffffff"),
            stroke: default_stroke(),
            stroke_width: 1.5,
            stroke_dash: DashStyle::Solid,
            radius: 0.0,
            opacity: 1.0,
            shadow: false,
            font_family: DEFAULT_FONT.into(),
            font_size: 14.0,
            bold: false,
            italic: false,
            underline: false,
            align: TextAlign::Center,
            valign: VAlign::Middle,
            text_color: default_text_color(),
            line_height: 1.3,
        }
    }
}

impl Style {
    pub fn for_shape(shape: &str) -> Self {
        let mut s = Self::default();
        match shape {
            "rounded_rectangle" | "container" | "card" | "wire_window" | "wire_phone"
            | "wire_image" | "wire_card" | "net_cloud" | "org_person" | "mind_root"
            | "mind_branch" | "uml_package" | "uml_component" | "uml_note" => {
                s.radius = 10.0;
            }
            "circle" | "ellipse" | "venn_circle" | "uml_use_case" | "connector_circle" => {
                s.radius = 999.0;
            }
            "terminator" | "start_end" => {
                s.radius = 999.0;
                s.fill = Fill::solid("#f2f2ff");
            }
            "sticky" => {
                s.radius = 6.0;
                s.shadow = true;
                s.fill = Fill::solid(YELLOW);
            }
            "frame" => {
                s.radius = 8.0;
                s.fill = Fill::None;
                s.stroke = "#ced4db".into();
                s.stroke_dash = DashStyle::Dashed;
                s.align = TextAlign::Left;
                s.font_size = 13.0;
                s.text_color = MUTED.into();
            }
            "text" => return Self::for_text(),
            "uml_actor" | "c4_person" => {
                s.fill = Fill::None;
                s.stroke = "#3a414a".into();
            }
            _ => {}
        }
        s
    }

    pub fn for_text() -> Self {
        Self {
            fill: Fill::None,
            stroke: "#00000000".into(),
            stroke_width: 0.0,
            radius: 0.0,
            shadow: false,
            font_family: DEFAULT_FONT.into(),
            font_size: 16.0,
            align: TextAlign::Left,
            valign: VAlign::Top,
            text_color: INK.into(),
            ..Self::default()
        }
    }

    pub fn for_sticky() -> Self {
        Self {
            fill: Fill::solid(YELLOW),
            stroke: "#00000000".into(),
            stroke_width: 0.0,
            radius: 4.0,
            shadow: true,
            font_size: 14.0,
            align: TextAlign::Left,
            valign: VAlign::Top,
            text_color: INK.into(),
            ..Self::default()
        }
    }

    pub fn for_frame() -> Self {
        let mut s = Self::for_shape("frame");
        s.fill = Fill::None;
        s
    }

    pub fn for_image() -> Self {
        Self {
            fill: Fill::None,
            stroke: "#00000000".into(),
            stroke_width: 0.0,
            ..Self::default()
        }
    }

    pub fn alpha(&self) -> f64 {
        self.opacity.clamp(0.0, 1.0)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Fill {
    None,
    Solid {
        #[serde(default = "default_white")]
        color: String,
    },
    Gradient {
        #[serde(default = "default_white")]
        from: String,
        #[serde(default = "default_lavender")]
        to: String,
        #[serde(default)]
        angle: f64,
    },
}

fn default_white() -> String {
    "#ffffff".into()
}
fn default_lavender() -> String {
    LAVENDER.into()
}

impl Default for Fill {
    fn default() -> Self {
        Fill::Solid {
            color: default_white(),
        }
    }
}

impl Fill {
    pub fn solid(color: impl Into<String>) -> Self {
        Fill::Solid {
            color: color.into(),
        }
    }

    pub fn color_at(&self, t: f64) -> String {
        match self {
            Fill::None => "#00000000".into(),
            Fill::Solid { color } => color.clone(),
            Fill::Gradient { from, to, .. } => {
                crate::color::mix_hex(from, to, t.clamp(0.0, 1.0))
            }
        }
    }

    pub fn primary(&self) -> String {
        match self {
            Fill::None => "#00000000".into(),
            Fill::Solid { color } => color.clone(),
            Fill::Gradient { from, .. } => from.clone(),
        }
    }

    pub fn is_none(&self) -> bool {
        matches!(self, Fill::None)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DashStyle {
    #[default]
    Solid,
    Dashed,
    Dotted,
}

impl DashStyle {
    pub fn label(self) -> &'static str {
        match self {
            DashStyle::Solid => "Solid",
            DashStyle::Dashed => "Dashed",
            DashStyle::Dotted => "Dotted",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

impl TextAlign {
    pub fn label(self) -> &'static str {
        match self {
            TextAlign::Left => "Left",
            TextAlign::Center => "Center",
            TextAlign::Right => "Right",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VAlign {
    Top,
    #[default]
    Middle,
    Bottom,
}

// ---------------------------------------------------------------------------
// Connector
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Connector {
    pub id: String,
    #[serde(default)]
    pub from: Endpoint,
    #[serde(default)]
    pub to: Endpoint,
    #[serde(default)]
    pub routing: Routing,
    #[serde(default)]
    pub stroke: String,
    #[serde(default = "default_conn_width")]
    pub stroke_width: f64,
    #[serde(default)]
    pub dash: DashStyle,
    #[serde(default)]
    pub start_arrow: Arrow,
    #[serde(default = "default_end_arrow")]
    pub end_arrow: Arrow,
    #[serde(default)]
    pub label: String,
    #[serde(default = "default_layer_ref")]
    pub layer: String,
    #[serde(default)]
    pub locked: bool,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub curvature: f64,
}

fn default_conn_width() -> f64 {
    1.5
}
fn default_end_arrow() -> Arrow {
    Arrow::Triangle
}

impl Connector {
    pub fn new(
        id: impl Into<String>,
        from: Endpoint,
        to: Endpoint,
        layer: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            from,
            to,
            routing: Routing::Straight,
            stroke: TEXT.into(),
            stroke_width: 1.5,
            dash: DashStyle::Solid,
            start_arrow: Arrow::None,
            end_arrow: Arrow::Triangle,
            label: String::new(),
            layer: layer.into(),
            locked: false,
            hidden: false,
            curvature: 0.0,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Endpoint {
    #[default]
    None,
    Attached {
        node: String,
        #[serde(default)]
        side: Anchor,
    },
    Point {
        x: f64,
        y: f64,
    },
}

impl Endpoint {
    pub fn node(&self) -> Option<&str> {
        match self {
            Endpoint::Attached { node, .. } => Some(node),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Anchor {
    #[default]
    Auto,
    Top,
    Right,
    Bottom,
    Left,
}

impl Anchor {
    pub fn label(self) -> &'static str {
        match self {
            Anchor::Auto => "Auto",
            Anchor::Top => "Top",
            Anchor::Right => "Right",
            Anchor::Bottom => "Bottom",
            Anchor::Left => "Left",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Routing {
    #[default]
    Straight,
    Elbow,
    Curved,
}

impl Routing {
    pub fn label(self) -> &'static str {
        match self {
            Routing::Straight => "Straight",
            Routing::Elbow => "Elbow",
            Routing::Curved => "Curved",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Arrow {
    #[default]
    None,
    Triangle,
    Open,
    Diamond,
    Circle,
}

impl Arrow {
    pub fn label(self) -> &'static str {
        match self {
            Arrow::None => "None",
            Arrow::Triangle => "Arrow",
            Arrow::Open => "Open arrow",
            Arrow::Diamond => "Diamond",
            Arrow::Circle => "Circle",
        }
    }
}

// ---------------------------------------------------------------------------
// Geometry
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn add(self, other: Point) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }

    pub fn sub(self, other: Point) -> Self {
        Self::new(self.x - other.x, self.y - other.y)
    }

    pub fn scale(self, s: f64) -> Self {
        Self::new(self.x * s, self.y * s)
    }

    pub fn len(self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    pub fn distance(self, other: Point) -> f64 {
        self.sub(other).len()
    }

    pub fn normalized(self) -> Self {
        let l = self.len();
        if l < 0.0001 {
            Self::new(0.0, 0.0)
        } else {
            self.scale(1.0 / l)
        }
    }

    pub fn lerp(self, other: Point, t: f64) -> Self {
        Self::new(
            self.x + (other.x - self.x) * t,
            self.y + (other.y - self.y) * t,
        )
    }

    pub fn rotate_around(self, center: Point, degrees: f64) -> Self {
        rotate_point(self, center, degrees)
    }
}

pub fn rotate_point(p: Point, center: Point, degrees: f64) -> Point {
    let rad = degrees.to_radians();
    let (s, c) = rad.sin_cos();
    let dx = p.x - center.x;
    let dy = p.y - center.y;
    Point::new(
        center.x + dx * c - dy * s,
        center.y + dx * s + dy * c,
    )
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub const fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self { x, y, w, h }
    }

    pub fn right(&self) -> f64 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f64 {
        self.y + self.h
    }
    pub fn center(&self) -> Point {
        Point::new(self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
    pub fn contains(&self, p: Point) -> bool {
        p.x >= self.x && p.x <= self.right() && p.y >= self.y && p.y <= self.bottom()
    }
    pub fn intersects(&self, other: Rect) -> bool {
        self.x < other.right()
            && self.right() > other.x
            && self.y < other.bottom()
            && self.bottom() > other.y
    }
    pub fn union(&self, other: Rect) -> Rect {
        let x = self.x.min(other.x);
        let y = self.y.min(other.y);
        let r = self.right().max(other.right());
        let b = self.bottom().max(other.bottom());
        Rect::new(x, y, r - x, b - y)
    }
    pub fn expand(&self, amount: f64) -> Rect {
        Rect::new(
            self.x - amount,
            self.y - amount,
            self.w + amount * 2.0,
            self.h + amount * 2.0,
        )
    }
    pub fn inset(&self, amount: f64) -> Rect {
        self.expand(-amount)
    }
    pub fn corners(&self) -> [Point; 4] {
        [
            Point::new(self.x, self.y),
            Point::new(self.right(), self.y),
            Point::new(self.right(), self.bottom()),
            Point::new(self.x, self.bottom()),
        ]
    }
    pub fn from_points(points: &[Point]) -> Rect {
        let mut min_x = f64::INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        for p in points {
            min_x = min_x.min(p.x);
            min_y = min_y.min(p.y);
            max_x = max_x.max(p.x);
            max_y = max_y.max(p.y);
        }
        if !min_x.is_finite() {
            return Rect::default();
        }
        Rect::new(min_x, min_y, max_x - min_x, max_y - min_y)
    }
    pub fn center_distance(&self, other: Rect) -> f64 {
        self.center().distance(other.center())
    }
}

// ---------------------------------------------------------------------------
// Shape metadata
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct ShapeDef {
    pub kind: &'static str,
    pub label: &'static str,
    pub category: &'static str,
    pub w: f64,
    pub h: f64,
}

pub const SHAPE_CATEGORIES: &[(&str, &str)] = &[
    ("basic", "Basic shapes"),
    ("flowchart", "Flowchart"),
    ("uml", "UML"),
    ("er", "ER diagrams"),
    ("org", "Org charts"),
    ("mindmap", "Mind maps"),
    ("wireframe", "Wireframes"),
    ("floorplan", "Floor plans"),
    ("network", "Network"),
    ("venn", "Venn diagrams"),
    ("containers", "Containers"),
    ("sticky", "Sticky notes"),
    ("lines", "Lines & arrows"),
];

pub const SHAPES: &[ShapeDef] = &[
    // Basic
    ShapeDef { kind: "rectangle", label: "Rectangle", category: "basic", w: 160.0, h: 90.0 },
    ShapeDef { kind: "rounded_rectangle", label: "Rounded", category: "basic", w: 160.0, h: 90.0 },
    ShapeDef { kind: "ellipse", label: "Ellipse", category: "basic", w: 150.0, h: 100.0 },
    ShapeDef { kind: "circle", label: "Circle", category: "basic", w: 110.0, h: 110.0 },
    ShapeDef { kind: "diamond", label: "Diamond", category: "basic", w: 150.0, h: 110.0 },
    ShapeDef { kind: "triangle", label: "Triangle", category: "basic", w: 130.0, h: 110.0 },
    ShapeDef { kind: "right_triangle", label: "Right triangle", category: "basic", w: 130.0, h: 110.0 },
    ShapeDef { kind: "parallelogram", label: "Parallelogram", category: "basic", w: 160.0, h: 90.0 },
    ShapeDef { kind: "trapezoid", label: "Trapezoid", category: "basic", w: 160.0, h: 90.0 },
    ShapeDef { kind: "pentagon", label: "Pentagon", category: "basic", w: 120.0, h: 120.0 },
    ShapeDef { kind: "hexagon", label: "Hexagon", category: "basic", w: 150.0, h: 100.0 },
    ShapeDef { kind: "octagon", label: "Octagon", category: "basic", w: 120.0, h: 120.0 },
    ShapeDef { kind: "star", label: "Star", category: "basic", w: 120.0, h: 120.0 },
    ShapeDef { kind: "cross", label: "Cross", category: "basic", w: 120.0, h: 120.0 },
    ShapeDef { kind: "arrow_right", label: "Arrow", category: "basic", w: 160.0, h: 90.0 },
    ShapeDef { kind: "cylinder", label: "Cylinder", category: "basic", w: 120.0, h: 120.0 },
    ShapeDef { kind: "cloud", label: "Cloud", category: "basic", w: 160.0, h: 100.0 },
    ShapeDef { kind: "document", label: "Document", category: "basic", w: 150.0, h: 100.0 },
    // Flowchart
    ShapeDef { kind: "terminator", label: "Terminator", category: "flowchart", w: 160.0, h: 70.0 },
    ShapeDef { kind: "process", label: "Process", category: "flowchart", w: 160.0, h: 90.0 },
    ShapeDef { kind: "decision", label: "Decision", category: "flowchart", w: 160.0, h: 110.0 },
    ShapeDef { kind: "data", label: "Data", category: "flowchart", w: 160.0, h: 90.0 },
    ShapeDef { kind: "predefined_process", label: "Predefined", category: "flowchart", w: 160.0, h: 90.0 },
    ShapeDef { kind: "manual_input", label: "Manual input", category: "flowchart", w: 160.0, h: 90.0 },
    ShapeDef { kind: "preparation", label: "Preparation", category: "flowchart", w: 160.0, h: 90.0 },
    ShapeDef { kind: "connector_circle", label: "On-page ref", category: "flowchart", w: 70.0, h: 70.0 },
    ShapeDef { kind: "off_page_connector", label: "Off-page", category: "flowchart", w: 90.0, h: 90.0 },
    ShapeDef { kind: "delay", label: "Delay", category: "flowchart", w: 140.0, h: 80.0 },
    ShapeDef { kind: "display", label: "Display", category: "flowchart", w: 150.0, h: 90.0 },
    ShapeDef { kind: "merge", label: "Merge", category: "flowchart", w: 140.0, h: 90.0 },
    ShapeDef { kind: "database", label: "Database", category: "flowchart", w: 110.0, h: 120.0 },
    ShapeDef { kind: "stored_data", label: "Stored data", category: "flowchart", w: 150.0, h: 90.0 },
    // UML
    ShapeDef { kind: "uml_class", label: "Class", category: "uml", w: 200.0, h: 140.0 },
    ShapeDef { kind: "uml_interface", label: "Interface", category: "uml", w: 200.0, h: 120.0 },
    ShapeDef { kind: "uml_actor", label: "Actor", category: "uml", w: 80.0, h: 130.0 },
    ShapeDef { kind: "uml_use_case", label: "Use case", category: "uml", w: 170.0, h: 90.0 },
    ShapeDef { kind: "uml_note", label: "Note", category: "uml", w: 160.0, h: 100.0 },
    ShapeDef { kind: "uml_package", label: "Package", category: "uml", w: 170.0, h: 110.0 },
    ShapeDef { kind: "uml_component", label: "Component", category: "uml", w: 170.0, h: 100.0 },
    ShapeDef { kind: "uml_state", label: "State", category: "uml", w: 150.0, h: 80.0 },
    // ER
    ShapeDef { kind: "er_entity", label: "Entity", category: "er", w: 190.0, h: 130.0 },
    ShapeDef { kind: "er_weak_entity", label: "Weak entity", category: "er", w: 190.0, h: 130.0 },
    ShapeDef { kind: "er_relationship", label: "Relationship", category: "er", w: 160.0, h: 100.0 },
    ShapeDef { kind: "er_attribute", label: "Attribute", category: "er", w: 140.0, h: 70.0 },
    // Org
    ShapeDef { kind: "org_person", label: "Person", category: "org", w: 170.0, h: 100.0 },
    ShapeDef { kind: "org_role", label: "Role", category: "org", w: 170.0, h: 80.0 },
    ShapeDef { kind: "org_department", label: "Department", category: "org", w: 180.0, h: 70.0 },
    // Mind map
    ShapeDef { kind: "mind_root", label: "Central idea", category: "mindmap", w: 180.0, h: 80.0 },
    ShapeDef { kind: "mind_branch", label: "Branch", category: "mindmap", w: 150.0, h: 60.0 },
    ShapeDef { kind: "mind_leaf", label: "Leaf", category: "mindmap", w: 130.0, h: 48.0 },
    // Wireframe
    ShapeDef { kind: "wire_window", label: "Window", category: "wireframe", w: 260.0, h: 180.0 },
    ShapeDef { kind: "wire_phone", label: "Phone", category: "wireframe", w: 150.0, h: 280.0 },
    ShapeDef { kind: "wire_button", label: "Button", category: "wireframe", w: 130.0, h: 44.0 },
    ShapeDef { kind: "wire_input", label: "Input", category: "wireframe", w: 200.0, h: 44.0 },
    ShapeDef { kind: "wire_textarea", label: "Text area", category: "wireframe", w: 220.0, h: 110.0 },
    ShapeDef { kind: "wire_checkbox", label: "Checkbox", category: "wireframe", w: 160.0, h: 32.0 },
    ShapeDef { kind: "wire_radio", label: "Radio", category: "wireframe", w: 160.0, h: 32.0 },
    ShapeDef { kind: "wire_dropdown", label: "Dropdown", category: "wireframe", w: 200.0, h: 44.0 },
    ShapeDef { kind: "wire_image", label: "Image", category: "wireframe", w: 200.0, h: 140.0 },
    ShapeDef { kind: "wire_nav", label: "Nav bar", category: "wireframe", w: 300.0, h: 50.0 },
    ShapeDef { kind: "wire_card", label: "Card", category: "wireframe", w: 220.0, h: 150.0 },
    // Floor plan
    ShapeDef { kind: "floor_room", label: "Room", category: "floorplan", w: 260.0, h: 190.0 },
    ShapeDef { kind: "floor_door", label: "Door", category: "floorplan", w: 70.0, h: 12.0 },
    ShapeDef { kind: "floor_window", label: "Window", category: "floorplan", w: 100.0, h: 12.0 },
    ShapeDef { kind: "floor_stairs", label: "Stairs", category: "floorplan", w: 100.0, h: 150.0 },
    ShapeDef { kind: "floor_table", label: "Table", category: "floorplan", w: 120.0, h: 80.0 },
    ShapeDef { kind: "floor_desk", label: "Desk", category: "floorplan", w: 140.0, h: 70.0 },
    ShapeDef { kind: "floor_plant", label: "Plant", category: "floorplan", w: 50.0, h: 50.0 },
    // Network
    ShapeDef { kind: "net_server", label: "Server", category: "network", w: 110.0, h: 140.0 },
    ShapeDef { kind: "net_router", label: "Router", category: "network", w: 130.0, h: 80.0 },
    ShapeDef { kind: "net_cloud", label: "Cloud", category: "network", w: 160.0, h: 100.0 },
    ShapeDef { kind: "net_database", label: "Database", category: "network", w: 110.0, h: 120.0 },
    ShapeDef { kind: "net_laptop", label: "Laptop", category: "network", w: 150.0, h: 100.0 },
    ShapeDef { kind: "net_firewall", label: "Firewall", category: "network", w: 140.0, h: 100.0 },
    ShapeDef { kind: "net_switch", label: "Switch", category: "network", w: 150.0, h: 70.0 },
    ShapeDef { kind: "net_user", label: "User", category: "network", w: 100.0, h: 120.0 },
    ShapeDef { kind: "net_printer", label: "Printer", category: "network", w: 120.0, h: 100.0 },
    // Venn
    ShapeDef { kind: "venn_circle", label: "Circle", category: "venn", w: 220.0, h: 220.0 },
    ShapeDef { kind: "venn_two", label: "Two sets", category: "venn", w: 320.0, h: 220.0 },
    ShapeDef { kind: "venn_three", label: "Three sets", category: "venn", w: 380.0, h: 300.0 },
    // Containers
    ShapeDef { kind: "container", label: "Container", category: "containers", w: 300.0, h: 200.0 },
    ShapeDef { kind: "swimlane", label: "Swimlane", category: "containers", w: 420.0, h: 180.0 },
    ShapeDef { kind: "pool", label: "Pool", category: "containers", w: 480.0, h: 300.0 },
    ShapeDef { kind: "card", label: "Card", category: "containers", w: 240.0, h: 160.0 },
    ShapeDef { kind: "frame", label: "Frame", category: "containers", w: 420.0, h: 300.0 },
    // Sticky notes
    ShapeDef { kind: "sticky", label: "Sticky note", category: "sticky", w: 170.0, h: 170.0 },
    ShapeDef { kind: "sticky_dot", label: "Dot vote", category: "sticky", w: 40.0, h: 40.0 },
    // Lines & arrows
    ShapeDef { kind: "line", label: "Line", category: "lines", w: 160.0, h: 80.0 },
    ShapeDef { kind: "arrow", label: "Arrow", category: "lines", w: 160.0, h: 80.0 },
    ShapeDef { kind: "double_arrow", label: "Double arrow", category: "lines", w: 160.0, h: 80.0 },
    ShapeDef { kind: "dashed_line", label: "Dashed line", category: "lines", w: 160.0, h: 80.0 },
];

pub fn shape_def(kind: &str) -> Option<&'static ShapeDef> {
    SHAPES.iter().find(|s| s.kind == kind)
}

pub fn shapes_in(category: &str) -> Vec<&'static ShapeDef> {
    SHAPES.iter().filter(|s| s.category == category).collect()
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_document_has_one_page_and_layer() {
        let doc = Document::new("Test");
        assert_eq!(doc.pages.len(), 1);
        assert_eq!(doc.pages[0].layers.len(), 1);
        assert_eq!(doc.page_or_first().name, "Page 1");
    }

    #[test]
    fn duplicate_page_remaps_connector_endpoints() {
        let mut doc = Document::new("Test");
        let lid = doc.active_page().unwrap().first_layer_id();
        let n1 = doc.alloc_id("n");
        let n2 = doc.alloc_id("n");
        let c1 = doc.alloc_id("c");
        let page = doc.active_page_mut().unwrap();
        page.add_node(Node::shape(n1.clone(), "rectangle", 0.0, 0.0, 100.0, 50.0));
        page.add_node(Node::shape(n2.clone(), "rectangle", 200.0, 0.0, 100.0, 50.0));
        page.connectors.push(Connector::new(
            c1,
            Endpoint::Attached { node: n1, side: Anchor::Right },
            Endpoint::Attached { node: n2, side: Anchor::Left },
            lid,
        ));
        doc.duplicate_page(0).unwrap();
        let copy = &doc.pages[1];
        assert_eq!(copy.connectors.len(), 1);
        assert_eq!(copy.nodes.len(), 2);
        let endpoint = copy.connectors[0].from.node().unwrap();
        assert!(copy.nodes.iter().any(|n| n.id == endpoint));
    }
}
