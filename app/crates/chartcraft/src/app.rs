//! Application state and the editor shell.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use egui::{
    pos2, vec2, Align, Color32, CornerRadius, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke,
    Ui, Vec2,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use chartcraft_core::model::{
    now_ts, Anchor, Arrow, Connector, Document, Endpoint, Node, Page, Point, Rect as WRect,
    Routing, Style, TextAlign,
};
use chartcraft_core::render::ExportOptions;
use chartcraft_core::{commands, io, templates};

use crate::control::{self, ControlJob};
use crate::dialogs::ExportDialog;
use crate::icons::{self, Icon};
use crate::theme::{self, Theme, ThemeMode};
use crate::ui;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Welcome,
    Editor,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tool {
    Select,
    Pan,
    Shape(String),
    Connector,
    Text,
    Sticky,
    Frame,
    Pen,
    Image,
}

impl Tool {
    pub fn label(&self) -> &'static str {
        match self {
            Tool::Select => "Select",
            Tool::Pan => "Pan",
            Tool::Shape(_) => "Shape",
            Tool::Connector => "Connector",
            Tool::Text => "Text",
            Tool::Sticky => "Sticky note",
            Tool::Frame => "Frame",
            Tool::Pen => "Freehand",
            Tool::Image => "Image",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RightTab {
    Format,
    Pages,
    Comments,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatTab {
    Fill,
    Line,
    Text,
    Arrange,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handle {
    N,
    Ne,
    E,
    Se,
    S,
    Sw,
    W,
    Nw,
    Rotate,
}

#[derive(Clone, Debug)]
pub enum Drag {
    Pan {
        start: Pos2,
        pan: Vec2,
    },
    Move {
        start: Pos2,
        originals: Vec<(String, f64, f64)>,
        start_bounds: WRect,
    },
    Resize {
        handle: Handle,
        start: Pos2,
        start_rect: WRect,
        originals: Vec<(String, WRect)>,
    },
    Rotate {
        center: Pos2,
        start_angle: f32,
        original: f64,
        id: String,
    },
    Marquee {
        start: Pos2,
        additive: bool,
    },
    Connector {
        from: Option<String>,
        start: Pos2,
        from_side: Anchor,
    },
    DrawShape {
        kind: String,
        start: Pos2,
    },
    Frame {
        start: Pos2,
    },
    Freehand {
        points: Vec<Pos2>,
    },
}

#[derive(Clone, Debug)]
pub struct Guide {
    pub x: Option<f64>,
    pub y: Option<f64>,
}

#[derive(Clone, Debug)]
pub struct TextEditor {
    pub node: String,
    pub text: String,
    pub focus: bool,
    pub original: String,
}

#[derive(Clone, Debug)]
pub struct TemplateModal {
    pub category: String,
    pub search: String,
    pub previews: HashMap<String, Document>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Recent {
    pub path: String,
    pub title: String,
    pub opened_at: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "default_theme_name")]
    pub theme: String,
    #[serde(default)]
    pub recent: Vec<Recent>,
    #[serde(default = "default_true")]
    pub show_welcome: bool,
    #[serde(default = "default_left")]
    pub left_width: f32,
    #[serde(default = "default_right")]
    pub right_width: f32,
    #[serde(default)]
    pub last_folder: String,
    #[serde(default = "default_true")]
    pub show_grid: bool,
    #[serde(default = "default_true")]
    pub show_rulers: bool,
    #[serde(default = "default_true")]
    pub snap: bool,
}

fn default_theme_name() -> String {
    "light".into()
}
fn default_true() -> bool {
    true
}
fn default_left() -> f32 {
    248.0
}
fn default_right() -> f32 {
    300.0
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: default_theme_name(),
            recent: Vec::new(),
            show_welcome: true,
            left_width: default_left(),
            right_width: 300.0,
            last_folder: String::new(),
            show_grid: true,
            show_rulers: true,
            snap: true,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Startup {
    pub path: Option<PathBuf>,
    pub screenshot: Option<PathBuf>,
    pub control: Option<u16>,
    pub theme: Option<String>,
    pub template: Option<String>,
    pub sample: bool,
}

impl Default for Startup {
    fn default() -> Self {
        Self {
            path: None,
            screenshot: None,
            control: None,
            theme: None,
            template: None,
            sample: false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct ScreenshotJob {
    pub path: PathBuf,
    pub frame: u32,
    pub requested: bool,
    pub saved: bool,
}

pub struct ChartCraftApp {
    pub doc: Document,
    pub path: Option<PathBuf>,
    pub screen: Screen,
    pub theme_mode: ThemeMode,
    pub settings: Settings,
    pub startup: Startup,

    pub view_pan: Vec2,
    pub view_zoom: f32,
    pub needs_fit: bool,
    pub show_grid: bool,
    pub show_rulers: bool,
    pub snap: bool,
    pub guides: Vec<Guide>,

    pub tool: Tool,
    pub selection: Vec<String>,
    pub selected_connectors: Vec<String>,
    pub hover: Option<String>,
    pub drag: Option<Drag>,
    pub editing: Option<TextEditor>,
    pub clipboard: Vec<Node>,

    pub show_left: bool,
    pub show_right: bool,
    pub left_width: f32,
    pub right_width: f32,
    pub right_tab: RightTab,
    pub format_tab: FormatTab,
    pub shape_search: String,
    pub open_categories: HashMap<String, bool>,

    pub undo_stack: Vec<Document>,
    pub redo_stack: Vec<Document>,
    pub dirty: bool,
    pub status: String,
    pub toast: Option<(String, Instant)>,
    pub last_title: String,
    pub last_autosave: Instant,
    pub last_save: Option<Instant>,

    pub template_modal: Option<TemplateModal>,
    pub welcome_category: String,
    pub welcome_previews: HashMap<String, Document>,
    pub shortcuts_open: bool,
    pub about_open: bool,
    pub export_dialog: Option<ExportDialog>,
    pub share_open: bool,
    pub facilitation_open: bool,
    pub history_open: bool,
    pub library_open: bool,
    pub data_open: bool,
    pub rename_page: Option<(usize, String)>,
    pub rename_layer: Option<(String, String)>,
    pub comment_draft: String,

    pub presenting: bool,
    pub pre_present: Option<(bool, bool, bool, bool)>,

    pub textures: HashMap<String, egui::TextureHandle>,
    pub screenshot: Option<ScreenshotJob>,
    pub frame_counter: u64,
    pub control_rx: Option<Receiver<ControlJob>>,
    pub control_port: Option<u16>,
    pub theme_applied: Option<ThemeMode>,
    pub sticky_color: String,
    pub connector_routing: Routing,
    pub connector_arrow: Arrow,
    pub connector_start_arrow: Arrow,
    pub connector_dash: chartcraft_core::model::DashStyle,
    pub last_pointer_world: Point,
    pub last_pointer_screen: Pos2,
    pub context_menu_world: Point,
    pub last_screen_rect: Option<Rect>,
}

impl ChartCraftApp {
    pub fn new(cc: &eframe::CreationContext<'_>, startup: Startup) -> Self {
        Self::new_with_ctx(&cc.egui_ctx, startup)
    }

    /// Build the app against a bare egui context. The manual `--screenshot`
    /// renderer uses this so a check never needs to open a real window.
    pub fn new_with_ctx(ctx: &egui::Context, mut startup: Startup) -> Self {
        let settings = load_settings();
        let theme_mode = match startup.theme.as_deref() {
            Some("dark") => ThemeMode::Dark,
            Some("light") => ThemeMode::Light,
            _ => match settings.theme.as_str() {
                "dark" => ThemeMode::Dark,
                _ => ThemeMode::Light,
            },
        };
        let mut doc;
        let mut path = None;
        let mut screen = Screen::Welcome;
        let force_welcome = std::env::var("CHARTCRAFT_WELCOME").is_ok();
        let force_gallery = std::env::var("CHARTCRAFT_GALLERY").is_ok();
        if startup.screenshot.is_some()
            && startup.path.is_none()
            && startup.template.is_none()
            && !force_welcome
            && !force_gallery
        {
            screen = Screen::Editor;
            startup.sample = true;
        }
        if let Some(p) = &startup.path {
            match io::load(p) {
                Ok(d) => {
                    doc = d;
                    path = Some(p.clone());
                    screen = Screen::Editor;
                }
                Err(e) => {
                    doc = templates::sample_document();
                    startup.sample = true;
                    let _ = e;
                }
            }
        } else if let Some(template) = &startup.template {
            doc = templates::template_document(template);
            screen = Screen::Editor;
        } else {
            doc = templates::sample_document();
        }
        if startup.sample && !force_welcome && !force_gallery {
            doc = templates::sample_document();
            if startup.screenshot.is_none() && startup.path.is_none() {
                screen = Screen::Editor;
            }
        }
        let mut mode = theme_mode;
        if startup.theme.is_none() {
            match doc.theme.as_str() {
                "dark" => mode = ThemeMode::Dark,
                "light" => mode = ThemeMode::Light,
                _ => {}
            }
        }
        if startup.screenshot.is_some() && startup.theme.is_none() {
            mode = ThemeMode::Light;
            startup.theme = Some("light".into());
        }
        let theme = Theme::for_mode(mode);
        theme.apply(ctx);

        let left_width = settings.left_width.clamp(208.0, 360.0);
        let right_width = settings.right_width.clamp(248.0, 380.0);
        let mut categories = HashMap::new();
        for (key, _) in chartcraft_core::shapes_extra::all_shape_categories() {
            categories.insert((*key).to_string(), true);
        }
        let mut app = Self {
            doc,
            path,
            screen,
            theme_mode: mode,
            settings,
            startup: startup.clone(),
            view_pan: Vec2::ZERO,
            view_zoom: 0.9,
            needs_fit: true,
            show_grid: true,
            show_rulers: true,
            snap: true,
            guides: Vec::new(),
            tool: Tool::Select,
            selection: Vec::new(),
            selected_connectors: Vec::new(),
            hover: None,
            drag: None,
            editing: None,
            clipboard: Vec::new(),
            show_left: true,
            show_right: true,
            left_width,
            right_width,
            right_tab: RightTab::Format,
            format_tab: FormatTab::Fill,
            shape_search: String::new(),
            open_categories: categories,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            dirty: false,
            status: "All changes saved locally".into(),
            toast: None,
            last_title: String::new(),
            last_autosave: Instant::now(),
            last_save: None,
            template_modal: None,
            welcome_category: "All templates".into(),
            welcome_previews: HashMap::new(),
            shortcuts_open: false,
            about_open: false,
            export_dialog: None,
            share_open: false,
            facilitation_open: false,
            history_open: false,
            library_open: false,
            data_open: false,
            rename_page: None,
            rename_layer: None,
            comment_draft: String::new(),
            presenting: false,
            pre_present: None,
            textures: HashMap::new(),
            screenshot: startup.screenshot.map(|p| ScreenshotJob {
                path: p,
                frame: 0,
                requested: false,
                saved: false,
            }),
            frame_counter: 0,
            control_rx: None,
            control_port: startup.control,
            theme_applied: Some(mode),
            sticky_color: "#ffd6e8".into(),
            connector_routing: Routing::Straight,
            connector_arrow: Arrow::Triangle,
            connector_start_arrow: Arrow::None,
            connector_dash: chartcraft_core::model::DashStyle::Solid,
            last_pointer_world: Point::new(0.0, 0.0),
            last_pointer_screen: Pos2::ZERO,
            context_menu_world: Point::new(0.0, 0.0),
            last_screen_rect: None,
        };
        if let Some(port) = startup.control {
            match control::start(port) {
                Ok(rx) => {
                    app.control_rx = Some(rx);
                    app.control_port = Some(port);
                }
                Err(e) => app.toast(format!("Control channel unavailable: {e}")),
            }
        }
        if let Some(p) = app.path.clone() {
            let title = app.doc.title.clone();
            app.add_recent(&p, &title);
        }
        if app.screen == Screen::Welcome {
            app.build_welcome_previews();
        }
        if app.startup.screenshot.is_some() && !force_welcome && !force_gallery {
            // A good-looking default for the captured window.
            app.screen = Screen::Editor;
            app.show_left = true;
            app.show_right = true;
            app.right_tab = RightTab::Format;
            app.format_tab = FormatTab::Fill;
            app.selection = app
                .doc
                .pages
                .first()
                .and_then(|p| p.nodes.iter().find(|n| n.text == "Sign up").map(|n| n.id.clone()))
                .into_iter()
                .collect();
            if let Some(id) = app.selection.first() {
                if let Some((pi, _)) = app.doc.node_location(id) {
                    app.doc.active_page = pi;
                }
            }
            app.dirty = false;
            app.status = "Sample board · local draft".into();
        }
        if force_gallery {
            app.screen = Screen::Editor;
            app.open_template_modal();
        }
        if force_welcome {
            app.screen = Screen::Welcome;
        }
        app
    }

    // -----------------------------------------------------------------------
    // Theme, settings and status
    // -----------------------------------------------------------------------

    pub fn theme(&self) -> Theme {
        Theme::for_mode(self.theme_mode)
    }

    pub fn toast(&mut self, message: impl Into<String>) {
        self.toast = Some((message.into(), Instant::now()));
    }

    pub fn set_status(&mut self, message: impl Into<String>) {
        self.status = message.into();
    }

    pub fn toggle_theme(&mut self) {
        let mode = match self.theme_mode {
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::Light,
        };
        self.set_theme_mode(mode);
    }

    pub fn set_theme_mode(&mut self, mode: ThemeMode) {
        if self.theme_mode == mode {
            return;
        }
        self.theme_mode = mode;
        self.doc.theme = match mode {
            ThemeMode::Light => "light".into(),
            ThemeMode::Dark => "dark".into(),
        };
        self.settings.theme = self.doc.theme.clone();
        self.mark_dirty();
        save_settings(&self.settings);
        self.theme_applied = None;
    }

    pub fn add_recent(&mut self, path: &PathBuf, title: &str) {
        let key = path.to_string_lossy().to_string();
        self.settings.recent.retain(|r| r.path != key);
        self.settings.recent.insert(
            0,
            Recent {
                path: key,
                title: title.to_string(),
                opened_at: now_ts(),
            },
        );
        self.settings.recent.truncate(8);
        save_settings(&self.settings);
    }

    // -----------------------------------------------------------------------
    // Undo / redo / commands
    // -----------------------------------------------------------------------

    pub fn push_undo(&mut self) {
        self.undo_stack.push(self.doc.clone());
        if self.undo_stack.len() > 80 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    pub fn undo(&mut self) {
        if let Some(previous) = self.undo_stack.pop() {
            self.redo_stack.push(self.doc.clone());
            self.doc = previous;
            self.after_change();
            self.toast("Undo");
        }
    }

    pub fn redo(&mut self) {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(self.doc.clone());
            self.doc = next;
            self.after_change();
            self.toast("Redo");
        }
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
        self.status = "Unsaved changes".into();
    }

    pub fn after_change(&mut self) {
        self.dirty = true;
        self.status = "Unsaved changes".into();
        self.sync_selection();
        if self.editing.is_some() {
            if let Some(editor) = &self.editing {
                if self.doc.node(&editor.node).is_none() {
                    self.editing = None;
                }
            }
        }
    }

    pub fn sync_selection(&mut self) {
        self.selection.retain(|id| self.doc.node(id).is_some());
        let page = self.doc.page_or_first();
        self.selected_connectors
            .retain(|id| page.connectors.iter().any(|c| &c.id == id));
        if self.doc.active_page >= self.doc.pages.len() {
            self.doc.active_page = 0;
        }
    }

    pub fn run(&mut self, command: &str, args: Value) -> Option<Value> {
        // Browsing pages and views is not an edit: it must not create an undo
        // entry or mark the board dirty.
        let view_only = matches!(command, "page.select");
        if !view_only {
            self.push_undo();
        }
        match commands::execute(&mut self.doc, command, &args) {
            Ok(value) => {
                if !view_only {
                    self.after_change();
                }
                let id = value
                    .get("id")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());
                if let Some(id) = id {
                    if self.doc.node(&id).is_some() {
                        self.selection = vec![id];
                        self.selected_connectors.clear();
                    } else if self.doc.connector_location(&id).is_some() {
                        self.selected_connectors = vec![id];
                        self.selection.clear();
                    }
                }
                Some(value)
            }
            Err(e) => {
                if !view_only {
                    self.undo_stack.pop();
                }
                self.toast(e);
                None
            }
        }
    }

    /// Apply a command without adding another undo entry. Used by sliders and
    /// text fields that already pushed one when their interaction started.
    pub fn execute_no_undo(&mut self, command: &str, args: Value) -> bool {
        match commands::execute(&mut self.doc, command, &args) {
            Ok(_) => {
                self.after_change();
                true
            }
            Err(e) => {
                self.toast(e);
                false
            }
        }
    }

    pub fn delete_selection(&mut self) {
        if !self.selection.is_empty() {
            self.run("shape.delete", json!({"ids": self.selection}));
            self.selection.clear();
        }
        if !self.selected_connectors.is_empty() {
            self.run(
                "connector.delete",
                json!({"ids": self.selected_connectors}),
            );
            self.selected_connectors.clear();
        }
    }

    pub fn copy_selection(&mut self) {
        let page = self.doc.page_or_first();
        self.clipboard = self
            .selection
            .iter()
            .filter_map(|id| page.node(id).cloned())
            .collect();
        if !self.clipboard.is_empty() {
            self.toast(format!("Copied {} object{}", self.clipboard.len(), plural(self.clipboard.len())));
        }
    }

    pub fn cut_selection(&mut self) {
        self.copy_selection();
        self.delete_selection();
    }

    pub fn paste_clipboard(&mut self) {
        if self.clipboard.is_empty() {
            return;
        }
        self.push_undo();
        let mut new_ids = Vec::new();
        for node in self.clipboard.clone() {
            let id = self.doc.alloc_id("n");
            let mut copy = node;
            copy.id = id.clone();
            copy.x += 24.0;
            copy.y += 24.0;
            copy.group = None;
            let page = self.doc.active_page.min(self.doc.pages.len() - 1);
            if let Some(layer) = self.doc.pages[page].layers.first() {
                copy.layer = layer.id.clone();
            }
            self.doc.pages[page].nodes.push(copy);
            new_ids.push(id);
        }
        self.selection = new_ids;
        self.selected_connectors.clear();
        self.after_change();
        self.toast("Pasted");
    }

    pub fn duplicate_selection(&mut self) {
        if self.selection.is_empty() {
            return;
        }
        self.run("shape.duplicate", json!({"ids": self.selection}));
    }

    pub fn select_all(&mut self) {
        self.selection = self.doc.all_node_ids(self.doc.active_page);
        self.selected_connectors.clear();
    }

    pub fn group_selection(&mut self) {
        if self.selection.len() < 2 {
            return;
        }
        let ids = commands::expand_groups(self.doc.page_or_first(), &self.selection);
        self.run("shape.group", json!({"ids": ids}));
        self.toast("Grouped");
    }

    pub fn ungroup_selection(&mut self) {
        let ids = commands::expand_groups(self.doc.page_or_first(), &self.selection);
        self.run("shape.ungroup", json!({"ids": ids}));
        self.toast("Ungrouped");
    }

    pub fn toggle_lock(&mut self) {
        let locked = self
            .selection
            .first()
            .and_then(|id| self.doc.node(id))
            .map(|n| !n.locked)
            .unwrap_or(true);
        self.run("shape.lock", json!({"ids": self.selection, "locked": locked}));
    }

    pub fn toggle_hide(&mut self) {
        let hidden = self
            .selection
            .first()
            .and_then(|id| self.doc.node(id))
            .map(|n| !n.hidden)
            .unwrap_or(true);
        self.run("shape.hide", json!({"ids": self.selection, "hidden": hidden}));
    }

    // -----------------------------------------------------------------------
    // Files
    // -----------------------------------------------------------------------

    pub fn recent_files(&self) -> &[Recent] {
        &self.settings.recent
    }

    pub fn new_blank(&mut self) {
        self.doc = Document::new("Untitled board");
        self.path = None;
        self.screen = Screen::Editor;
        self.selection.clear();
        self.selected_connectors.clear();
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.editing = None;
        self.dirty = false;
        self.status = "New board".into();
        self.needs_fit = true;
        self.toast("New blank board");
    }

    pub fn open_template(&mut self, id: &str) {
        let def = templates::template_def(id);
        let fresh_board = self.screen == Screen::Welcome
            || (self.doc.pages.len() == 1 && self.doc.pages[0].nodes.is_empty());
        if fresh_board {
            self.doc = templates::template_document(id);
            self.path = None;
            self.screen = Screen::Editor;
            self.selection.clear();
            self.selected_connectors.clear();
            self.undo_stack.clear();
            self.redo_stack.clear();
            self.editing = None;
            self.dirty = true;
            self.needs_fit = true;
            self.right_tab = RightTab::Format;
            self.format_tab = FormatTab::Fill;
        } else {
            // Welcome says opening a template adds it as a new page; keep the
            // current board intact and let the command registry do the edit.
            self.screen = Screen::Editor;
            let _ = self.run(
                "template.apply",
                serde_json::json!({"template": id, "new_page": true}),
            );
            self.needs_fit = true;
            self.right_tab = RightTab::Format;
            self.format_tab = FormatTab::Fill;
        }
        self.toast(format!(
            "Opened {}",
            def.map(|d| d.name).unwrap_or("template")
        ));
    }

    pub fn open_sample(&mut self) {
        self.doc = templates::sample_document();
        self.path = None;
        self.screen = Screen::Editor;
        self.selection.clear();
        self.selected_connectors.clear();
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.dirty = false;
        self.needs_fit = true;
        self.right_tab = RightTab::Format;
        self.format_tab = FormatTab::Fill;
    }

    pub fn open_path(&mut self, path: PathBuf) {
        match io::load(&path) {
            Ok(doc) => {
                self.doc = doc;
                self.path = Some(path.clone());
                self.screen = Screen::Editor;
                self.selection.clear();
                self.selected_connectors.clear();
                self.undo_stack.clear();
                self.redo_stack.clear();
                self.editing = None;
                self.dirty = false;
                self.needs_fit = true;
                self.right_tab = RightTab::Format;
                self.format_tab = FormatTab::Fill;
                let title = self.doc.title.clone();
                self.add_recent(&path, &title);
                if let Some(folder) = path.parent() {
                    self.settings.last_folder = folder.to_string_lossy().to_string();
                }
                save_settings(&self.settings);
                self.toast(format!("Opened {}", path.file_name().and_then(|f| f.to_str()).unwrap_or("board")));
            }
            Err(e) => self.toast(e),
        }
    }

    /// Where this board's local version snapshots live.
    pub fn history_dir(&self) -> PathBuf {
        let stem = self
            .path
            .as_ref()
            .and_then(|p| p.file_stem())
            .and_then(|s| s.to_str())
            .unwrap_or("unsaved");
        if let Some(path) = &self.path {
            path.parent()
                .unwrap_or_else(|| std::path::Path::new("."))
                .join(".chartcraft-history")
                .join(stem)
        } else {
            data_dir().join("history").join(stem)
        }
    }

    /// Where the board library starts scanning: the last opened folder, else home.
    pub fn library_root(&self) -> PathBuf {
        if !self.settings.last_folder.is_empty() {
            PathBuf::from(&self.settings.last_folder)
        } else {
            dirs::home_dir().unwrap_or_else(data_dir)
        }
    }

    fn apply_history_action(&mut self, action: crate::history_ui::HistoryAction, dir: &std::path::Path) {
        use crate::history_ui::HistoryAction;
        match action {
            HistoryAction::SaveSnapshot { label } => {
                match chartcraft_core::history::save_snapshot(&self.doc, dir, &label, now_ms()) {
                    Ok(entry) => self.toast(format!("Saved snapshot {}", entry.label)),
                    Err(e) => self.toast(e),
                }
            }
            HistoryAction::Restore { id } => {
                let entries = chartcraft_core::history::list_snapshots(dir);
                let Some(entry) = entries.iter().find(|entry| entry.id == id) else {
                    self.toast("That snapshot is no longer available");
                    return;
                };
                match chartcraft_core::history::load_snapshot(entry) {
                    Ok(doc) => {
                        self.push_undo();
                        self.doc = doc;
                        self.selection.clear();
                        self.selected_connectors.clear();
                        self.editing = None;
                        self.dirty = true;
                        self.needs_fit = true;
                        self.toast(format!("Restored {}", entry.label));
                    }
                    Err(e) => self.toast(e),
                }
            }
            HistoryAction::Prune { keep } => {
                match chartcraft_core::history::prune(dir, keep) {
                    Ok(removed) => self.toast(format!("Pruned {removed} snapshot{}", plural(removed))),
                    Err(e) => self.toast(e),
                }
            }
        }
    }

    pub fn open_dialog(&mut self) {
        let mut dialog = rfd::FileDialog::new()
            .add_filter("ChartCraft board", &["chartcraft"])
            .set_title("Open a ChartCraft board");
        if !self.settings.last_folder.is_empty() {
            dialog = dialog.set_directory(&self.settings.last_folder);
        }
        if let Some(path) = dialog.pick_file() {
            self.open_path(path);
        }
    }

    pub fn save(&mut self) {
        match self.path.clone() {
            Some(path) => self.save_to(path),
            None => self.save_as(),
        }
    }

    pub fn save_as(&mut self) {
        let mut dialog = rfd::FileDialog::new()
            .add_filter("ChartCraft board", &["chartcraft"])
            .set_title("Save board as")
            .set_file_name(format!("{}.chartcraft", safe_name(&self.doc.title)));
        if !self.settings.last_folder.is_empty() {
            dialog = dialog.set_directory(&self.settings.last_folder);
        }
        if let Some(path) = dialog.save_file() {
            let path = if path.extension().is_none() {
                path.with_extension("chartcraft")
            } else {
                path
            };
            self.save_to(path);
        }
    }

    pub fn save_to(&mut self, path: PathBuf) {
        self.doc.touch();
        match io::save(&self.doc, &path) {
            Ok(()) => {
                self.path = Some(path.clone());
                self.dirty = false;
                self.last_save = Some(Instant::now());
                self.status = format!(
                    "Saved locally · {}",
                    path.file_name().and_then(|f| f.to_str()).unwrap_or("board")
                );
                let title = self.doc.title.clone();
                self.add_recent(&path, &title);
                if let Some(folder) = path.parent() {
                    self.settings.last_folder = folder.to_string_lossy().to_string();
                }
                save_settings(&self.settings);
                self.toast("Saved to this device");
            }
            Err(e) => self.toast(e),
        }
    }

    pub fn autosave(&mut self) {
        if !self.dirty {
            return;
        }
        let target = match &self.path {
            Some(path) => {
                let mut p = path.clone();
                let ext = p
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("chartcraft");
                p.set_extension(format!("{ext}.autosave"));
                p
            }
            None => {
                let dir = data_dir().join("autosave");
                let _ = std::fs::create_dir_all(&dir);
                dir.join("recovery.chartcraft")
            }
        };
        if io::save(&self.doc, &target).is_ok() {
            self.last_autosave = Instant::now();
            self.status = "Autosaved locally".into();
        }
    }

    pub fn open_export(&mut self) {
        self.export_dialog = Some(ExportDialog::new(self));
    }

    pub fn export_now(&mut self, format: &str) {
        let mut dialog = rfd::FileDialog::new()
            .set_title("Export board")
            .set_file_name(format!("{}.{}", safe_name(&self.doc.title), format))
            .add_filter(format.to_uppercase(), &[format]);
        if !self.settings.last_folder.is_empty() {
            dialog = dialog.set_directory(&self.settings.last_folder);
        }
        if let Some(path) = dialog.save_file() {
            let options = ExportOptions {
                page: self.doc.active_page,
                padding: 48.0,
                scale: 2.0,
                background: true,
            };
            match chartcraft_core::render::export_file(&self.doc, &path, format, &options) {
                Ok(()) => {
                    if let Some(folder) = path.parent() {
                        self.settings.last_folder = folder.to_string_lossy().to_string();
                    }
                    save_settings(&self.settings);
                    self.toast(format!("Exported {}", path.file_name().and_then(|f| f.to_str()).unwrap_or(format)));
                }
                Err(e) => self.toast(e),
            }
        }
    }

    pub fn import_image(&mut self) {
        let mut dialog = rfd::FileDialog::new()
            .add_filter("Images", &["png", "jpg", "jpeg", "gif", "webp"])
            .set_title("Insert an image");
        if !self.settings.last_folder.is_empty() {
            dialog = dialog.set_directory(&self.settings.last_folder);
        }
        if let Some(path) = dialog.pick_file() {
            let (w, h) = image::image_dimensions(&path).unwrap_or((320, 200));
            let scale = (360.0 / w.max(1) as f64).min(260.0 / h.max(1) as f64).min(1.0);
            let w = (w as f64 * scale).max(80.0);
            let h = (h as f64 * scale).max(60.0);
            let x = self.view_pan.x as f64;
            let _ = x;
            self.run(
                "image.add",
                json!({
                    "path": path.to_string_lossy(),
                    "x": 200.0,
                    "y": 160.0,
                    "w": w,
                    "h": h,
                    "name": path.file_name().and_then(|f| f.to_str()).unwrap_or("image")
                }),
            );
            self.tool = Tool::Select;
        }
    }

    pub fn fit_view(&mut self, canvas: Rect) {
        let page = self.doc.page_or_first();
        let bounds = page.bounds().unwrap_or(WRect::new(0.0, 0.0, 1000.0, 700.0));
        if bounds.w < 1.0 || bounds.h < 1.0 {
            self.view_zoom = 1.0;
            self.view_pan = Vec2::ZERO;
            return;
        }
        let pad = 56.0;
        let avail = vec2(
            (canvas.width() - pad * 2.0).max(40.0),
            (canvas.height() - pad * 2.0).max(40.0),
        );
        let zoom = (avail.x / bounds.w as f32)
            .min(avail.y / bounds.h as f32)
            .clamp(0.08, 2.5);
        self.view_zoom = zoom;
        let center_world = bounds.center();
        let center_screen = canvas.center();
        self.view_pan = center_screen - canvas.min
            - vec2(center_world.x as f32 * zoom, center_world.y as f32 * zoom);
        self.needs_fit = false;
    }

    pub fn world_to_screen(&self, canvas: Rect, p: Point) -> Pos2 {
        canvas.min
            + self.view_pan
            + vec2(p.x as f32 * self.view_zoom, p.y as f32 * self.view_zoom)
    }

    pub fn screen_to_world(&self, canvas: Rect, p: Pos2) -> Point {
        let local = p - canvas.min - self.view_pan;
        Point::new(
            (local.x / self.view_zoom) as f64,
            (local.y / self.view_zoom) as f64,
        )
    }

    pub fn selection_bounds(&self) -> Option<WRect> {
        commands::selection_rect(self.doc.page_or_first(), &self.selection)
    }

    // -----------------------------------------------------------------------
    // Selection helpers
    // -----------------------------------------------------------------------

    pub fn selected_nodes(&self) -> Vec<&Node> {
        let page = self.doc.page_or_first();
        self.selection
            .iter()
            .filter_map(|id| page.node(id))
            .collect()
    }

    pub fn selected_connectors(&self) -> Vec<&Connector> {
        let page = self.doc.page_or_first();
        self.selected_connectors
            .iter()
            .filter_map(|id| page.connector(id))
            .collect()
    }

    pub fn primary_selected_node(&self) -> Option<&Node> {
        self.selection
            .first()
            .and_then(|id| self.doc.node(id))
    }

    pub fn set_tool(&mut self, tool: Tool) {
        if self.editing.is_some() {
            self.commit_text();
        }
        self.tool = tool;
    }

    pub fn begin_text_edit(&mut self, node_id: &str) {
        if let Some(node) = self.doc.node(node_id) {
            if node.locked {
                self.toast("This object is locked");
                return;
            }
            let text = node.text.clone();
            self.selection = vec![node_id.to_string()];
            self.selected_connectors.clear();
            self.editing = Some(TextEditor {
                node: node_id.to_string(),
                text: text.clone(),
                focus: true,
                original: text,
            });
        }
    }

    pub fn commit_text(&mut self) {
        if let Some(editor) = self.editing.take() {
            if editor.text != editor.original {
                self.run(
                    "shape.update",
                    json!({"id": editor.node, "text": editor.text}),
                );
            }
        }
    }

    pub fn cancel_text(&mut self) {
        self.editing = None;
    }

    pub fn start_presentation(&mut self, ctx: &egui::Context) {
        if self.presenting {
            return;
        }
        self.commit_text();
        self.presenting = true;
        self.pre_present = Some((self.show_left, self.show_right, self.show_grid, self.show_rulers));
        self.show_left = false;
        self.show_right = false;
        self.show_grid = false;
        self.show_rulers = false;
        self.selection.clear();
        self.selected_connectors.clear();
        self.needs_fit = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
    }

    pub fn end_presentation(&mut self, ctx: &egui::Context) {
        if !self.presenting {
            return;
        }
        self.presenting = false;
        if let Some((l, r, g, ru)) = self.pre_present.take() {
            self.show_left = l;
            self.show_right = r;
            self.show_grid = g;
            self.show_rulers = ru;
        }
        self.needs_fit = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
    }

    pub fn open_template_modal(&mut self) {
        self.template_modal = Some(TemplateModal {
            category: "All templates".into(),
            search: String::new(),
            previews: HashMap::new(),
        });
    }

    pub fn build_welcome_previews(&mut self) {
        if !self.welcome_previews.is_empty() {
            return;
        }
        for def in templates::all_templates().into_iter().take(9) {
            self.welcome_previews
                .insert(def.id.to_string(), templates::template_document(def.id));
        }
    }

    pub fn preview_doc(&mut self, id: &str) -> Option<&Document> {
        if !self.welcome_previews.contains_key(id) {
            let doc = templates::template_document(id);
            self.welcome_previews.insert(id.to_string(), doc);
        }
        self.welcome_previews.get(id)
    }

    // -----------------------------------------------------------------------
    // Control channel
    // -----------------------------------------------------------------------

    fn process_control(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.control_rx else {
            return;
        };
        let jobs: Vec<ControlJob> = std::iter::from_fn(|| rx.try_recv().ok()).collect();
        for job in jobs {
            let command = job
                .request
                .get("command")
                .or_else(|| job.request.get("name"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let args = job
                .request
                .get("args")
                .cloned()
                .unwrap_or_else(|| json!({}));
            let response = if command == "ping" {
                json!({"ok": true, "pong": true})
            } else if command.is_empty() {
                json!({"ok": false, "error": "expected {\"command\":\"...\",\"args\":{...}}"})
            } else {
                match commands::execute(&mut self.doc, &command, &args) {
                    Ok(value) => {
                        self.after_change();
                        if let Some(path) = &self.path {
                            let _ = io::save(&self.doc, path);
                        }
                        json!({"ok": true, "result": value})
                    }
                    Err(e) => json!({"ok": false, "error": e}),
                }
            };
            let _ = job.reply.send(response);
            ctx.request_repaint();
        }
    }

    // -----------------------------------------------------------------------
    // Frame
    // -----------------------------------------------------------------------

    fn screenshot_tick(&mut self, ctx: &egui::Context) {
        // Look for the captured frame first.
        let mut image = None;
        ctx.input(|i| {
            for event in &i.events {
                if let egui::Event::Screenshot { image: shot, .. } = event {
                    image = Some((**shot).clone());
                }
            }
        });
        if let Some(image) = image {
            if let Some(job) = &self.screenshot {
                let path = job.path.clone();
                if let Some(parent) = path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let width = image.size[0] as u32;
                let height = image.size[1] as u32;
                let mut bytes = Vec::with_capacity((width as usize * height as usize) * 4);
                for px in &image.pixels {
                    bytes.extend_from_slice(&[px.r(), px.g(), px.b(), 255]);
                }
                let saved = image::save_buffer(&path, &bytes, width, height, image::ColorType::Rgba8);
                match saved {
                    Ok(()) => {
                        eprintln!("Screenshot saved to {}", path.display());
                        std::process::exit(0);
                    }
                    Err(err) => {
                        eprintln!("Could not save screenshot: {err}");
                        std::process::exit(1);
                    }
                }
            }
        }

        let Some(job) = &mut self.screenshot else { return };
        ctx.request_repaint();
        job.frame += 1;
        if job.frame >= 30 && (!job.requested || job.frame % 30 == 0) {
            job.requested = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
        }
        if job.frame > 240 {
            eprintln!("Screenshot request timed out");
            std::process::exit(1);
        }
    }

    fn update_window_title(&mut self, ctx: &egui::Context) {
        let title = format!(
            "ChartCraft — {}{}",
            if self.doc.title.is_empty() {
                "Untitled board"
            } else {
                &self.doc.title
            },
            if self.dirty { " ·" } else { "" }
        );
        if title != self.last_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.last_title = title;
        }
    }

    fn autosave_tick(&mut self) {
        if self.last_autosave.elapsed() > Duration::from_secs(20) {
            self.autosave();
        }
    }

    pub fn draw_toast(&mut self, ctx: &egui::Context) {
        let Some((message, started)) = &self.toast else {
            return;
        };
        let elapsed = started.elapsed().as_secs_f32();
        if elapsed > 4.0 {
            self.toast = None;
            return;
        }
        let alpha = if elapsed > 3.2 {
            ((4.0 - elapsed) / 0.8).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let t = self.theme();
        egui::Area::new(egui::Id::new("toast"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::CENTER_BOTTOM, vec2(0.0, -52.0))
            .show(ctx, |ui| {
                let frame = egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(
                        t.text.r(),
                        t.text.g(),
                        t.text.b(),
                        (230.0 * alpha) as u8,
                    ))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(14, 8));
                frame.show(ui, |ui| {
                    ui.label(
                        RichText::new(message)
                            .size(12.5)
                            .color(Color32::from_rgba_unmultiplied(255, 255, 255, (255.0 * alpha) as u8)),
                    );
                });
            });
        ctx.request_repaint_after(Duration::from_millis(80));
    }

    pub fn draw_modals(&mut self, ctx: &egui::Context) {
        if self.rename_page.is_some() || self.rename_layer.is_some() {
            crate::dialogs::rename_modal(self, ctx);
        }
        if self.shortcuts_open {
            crate::dialogs::shortcuts_modal(self, ctx);
        }
        if self.about_open {
            crate::dialogs::about_modal(self, ctx);
        }
        if self.export_dialog.is_some() {
            crate::dialogs::export_modal(self, ctx);
        }
        if self.share_open {
            crate::dialogs::share_modal(self, ctx);
        }
        if self.history_open {
            let dir = self.history_dir();
            let path = self.path.clone();
            if let Some(action) = crate::history_ui::history_window(
                ctx,
                &self.doc,
                path.as_deref(),
                &dir,
                &mut self.history_open,
            ) {
                self.apply_history_action(action, &dir);
            }
        }
        if self.library_open {
            let root = self.library_root();
            if let Some(path) = crate::library_ui::library_window(ctx, &root, &mut self.library_open) {
                self.open_path(path);
            }
        }
        if self.template_modal.is_some() {
            crate::welcome::template_gallery(self, ctx);
        }
    }

    pub fn editor_ui(&mut self, ctx: &egui::Context) {
        let t = self.theme();
        if self.theme_applied != Some(self.theme_mode) {
            t.apply(ctx);
            self.theme_applied = Some(self.theme_mode);
        }
        if self.presenting {
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(Color32::from_rgb(0x11, 0x13, 0x17)))
                .show(ctx, |ui| {
                    let rect = ui.max_rect();
                    self.present_canvas(ui, rect);
                });
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.end_presentation(ctx);
            }
            if ctx.input(|i| i.key_pressed(egui::Key::ArrowRight)) {
                if self.doc.active_page + 1 < self.doc.pages.len() {
                    self.doc.active_page += 1;
                    self.needs_fit = true;
                }
            }
            if ctx.input(|i| i.key_pressed(egui::Key::ArrowLeft)) {
                self.doc.active_page = self.doc.active_page.saturating_sub(1);
                self.needs_fit = true;
            }
            return;
        }

        egui::TopBottomPanel::top("menubar")
            .exact_height(40.0)
            .frame(
                egui::Frame::new()
                    .fill(t.panel)
                    .inner_margin(egui::Margin::symmetric(12, 4)),
            )
            .show(ctx, |ui| {
                self.menu_bar(ui);
                let rect = ui.max_rect();
                ui.painter().line_segment(
                    [pos2(rect.left(), rect.bottom()), pos2(rect.right(), rect.bottom())],
                    Stroke::new(1.0, t.border),
                );
            });

        egui::TopBottomPanel::top("toolbar")
            .exact_height(46.0)
            .frame(
                egui::Frame::new()
                    .fill(t.panel)
                    .inner_margin(egui::Margin::symmetric(10, 6)),
            )
            .show(ctx, |ui| {
                self.toolbar(ui);
                let rect = ui.max_rect();
                ui.painter().line_segment(
                    [pos2(rect.left(), rect.bottom()), pos2(rect.right(), rect.bottom())],
                    Stroke::new(1.0, t.border),
                );
            });

        egui::TopBottomPanel::bottom("statusbar")
            .exact_height(24.0)
            .frame(
                egui::Frame::new()
                    .fill(t.panel_alt)
                    .inner_margin(egui::Margin::symmetric(12, 2)),
            )
            .show(ctx, |ui| {
                self.status_bar(ui);
                let rect = ui.max_rect();
                ui.painter().line_segment(
                    [pos2(rect.left(), rect.top()), pos2(rect.right(), rect.top())],
                    Stroke::new(1.0, t.border),
                );
            });

        if self.show_left {
            egui::SidePanel::left("shape-library")
                .resizable(false)
                .exact_width(self.left_width)
                .frame(
                    egui::Frame::new()
                        .fill(t.panel)
                        .inner_margin(egui::Margin::symmetric(12, 10)),
                )
                .show(ctx, |ui| {
                    self.left_panel(ui);
                    let rect = ui.max_rect();
                    ui.painter().line_segment(
                        [pos2(rect.right(), rect.top()), pos2(rect.right(), rect.bottom())],
                        Stroke::new(1.0, t.border),
                    );
                });
        }
        if self.show_right {
            egui::SidePanel::right("format-panel")
                .resizable(false)
                .exact_width(self.right_width)
                .frame(
                    egui::Frame::new()
                        .fill(t.panel)
                        .inner_margin(egui::Margin::symmetric(14, 10)),
                )
                .show(ctx, |ui| {
                    self.right_panel(ui);
                    let rect = ui.max_rect();
                    ui.painter().line_segment(
                        [pos2(rect.left(), rect.top()), pos2(rect.left(), rect.bottom())],
                        Stroke::new(1.0, t.border),
                    );
                });
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(t.canvas))
            .show(ctx, |ui| {
                let full = ui.max_rect();
                let page_bar_rect =
                    Rect::from_min_max(pos2(full.left(), full.bottom() - 32.0), full.max);
                let canvas_rect =
                    Rect::from_min_max(full.min, pos2(full.right(), full.bottom() - 32.0));
                let page_bar_ui = ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(page_bar_rect)
                        .layout(Layout::left_to_right(Align::Center)),
                    |ui| self.page_bar(ui),
                );
                let _ = page_bar_ui;
                self.canvas(ui, canvas_rect);
            });

        let selected = self.selection.clone();
        crate::facilitation_ui::facilitation_window(
            ctx,
            &t,
            &mut self.doc.facilitation,
            &selected,
            &mut self.facilitation_open,
        );
        if let Some((command, args)) =
            crate::data_ui::data_window(ctx, &mut self.doc, &selected, &mut self.data_open)
        {
            self.run(&command, args);
        }

        if !self.editing.is_some() {
            self.keyboard(ctx);
        }
        self.update_window_title(ctx);
    }

    pub fn update_impl(&mut self, ctx: &egui::Context) {
        self.frame_counter += 1;
        if self.screenshot.is_some() {
            let screen = ctx.screen_rect();
            if self.last_screen_rect != Some(screen) {
                self.last_screen_rect = Some(screen);
                self.needs_fit = true;
            }
        }
        self.process_control(ctx);
        if self.screen == Screen::Welcome {
            crate::welcome::welcome_screen(self, ctx);
        } else {
            self.editor_ui(ctx);
        }
        self.draw_modals(ctx);
        self.draw_toast(ctx);
        self.autosave_tick();
        self.screenshot_tick(ctx);
    }

    fn keyboard(&mut self, ctx: &egui::Context) {
        if ctx.wants_keyboard_input() {
            return;
        }
        if self.doc.facilitation.board_locked {
            return;
        }
        let modifiers = ctx.input(|i| i.modifiers);
        let ctrl = modifiers.command || modifiers.ctrl;
        let shift = modifiers.shift;
        if ctrl {
            if ctx.input(|i| i.key_pressed(egui::Key::Z)) {
                if shift {
                    self.redo();
                } else {
                    self.undo();
                }
            }
            if ctx.input(|i| i.key_pressed(egui::Key::Y)) {
                self.redo();
            }
            if ctx.input(|i| i.key_pressed(egui::Key::S)) {
                if shift {
                    self.save_as();
                } else {
                    self.save();
                }
            }
            if ctx.input(|i| i.key_pressed(egui::Key::O)) {
                self.open_dialog();
            }
            if ctx.input(|i| i.key_pressed(egui::Key::N)) {
                self.new_blank();
            }
            if ctx.input(|i| i.key_pressed(egui::Key::A)) {
                self.select_all();
            }
            if ctx.input(|i| i.key_pressed(egui::Key::C)) {
                self.copy_selection();
            }
            if ctx.input(|i| i.key_pressed(egui::Key::X)) {
                self.cut_selection();
            }
            if ctx.input(|i| i.key_pressed(egui::Key::V)) {
                self.paste_clipboard();
            }
            if ctx.input(|i| i.key_pressed(egui::Key::D)) {
                self.duplicate_selection();
            }
            if ctx.input(|i| i.key_pressed(egui::Key::G)) {
                if shift {
                    self.ungroup_selection();
                } else {
                    self.group_selection();
                }
            }
            if ctx.input(|i| i.key_pressed(egui::Key::E)) && shift {
                self.open_export();
            }
            if ctx.input(|i| i.key_pressed(egui::Key::Equals) || i.key_pressed(egui::Key::Plus)) {
                self.view_zoom = (self.view_zoom * 1.15).min(8.0);
            }
            if ctx.input(|i| i.key_pressed(egui::Key::Minus)) {
                self.view_zoom = (self.view_zoom / 1.15).max(0.05);
            }
            if ctx.input(|i| i.key_pressed(egui::Key::Num0)) {
                self.view_zoom = 1.0;
            }
            return;
        }
        if !self.selection.is_empty() {
            if ctx.input(|i| i.key_pressed(egui::Key::CloseBracket)) {
                self.run("shape.order", json!({"ids": self.selection, "mode": "front"}));
            }
            if ctx.input(|i| i.key_pressed(egui::Key::OpenBracket)) {
                self.run("shape.order", json!({"ids": self.selection, "mode": "back"}));
            }
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Questionmark)) {
            self.shortcuts_open = true;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace)) {
            self.delete_selection();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.selection.clear();
            self.selected_connectors.clear();
            self.tool = Tool::Select;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::F2)) {
            if let Some(id) = self.selection.first().cloned() {
                self.begin_text_edit(&id);
            }
        }
        if ctx.input(|i| i.key_pressed(egui::Key::V)) {
            self.set_tool(Tool::Select);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::H)) {
            self.set_tool(Tool::Pan);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::R)) {
            self.set_tool(Tool::Shape("rectangle".into()));
        }
        if ctx.input(|i| i.key_pressed(egui::Key::L)) {
            self.set_tool(Tool::Connector);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::T)) {
            self.set_tool(Tool::Text);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::S)) {
            self.set_tool(Tool::Sticky);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::F)) {
            self.set_tool(Tool::Frame);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::P)) {
            self.set_tool(Tool::Pen);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::F5)) {
            self.start_presentation(ctx);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::ArrowLeft)) {
            self.nudge(-1.0, 0.0);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::ArrowRight)) {
            self.nudge(1.0, 0.0);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
            self.nudge(0.0, -1.0);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
            self.nudge(0.0, 1.0);
        }
    }

    fn nudge(&mut self, dx: f64, dy: f64) {
        if self.selection.is_empty() {
            return;
        }
        let step = if self.snap { 1.0 } else { 1.0 };
        let ids = commands::expand_groups(self.doc.page_or_first(), &self.selection);
        self.run(
            "shape.move",
            json!({"ids": ids, "dx": dx * step, "dy": dy * step}),
        );
    }
}

impl eframe::App for ChartCraftApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.update_impl(ctx);
    }
}

// ---------------------------------------------------------------------------
// Shared helpers
// ---------------------------------------------------------------------------

pub fn plural(n: usize) -> &'static str {
    if n == 1 {
        ""
    } else {
        "s"
    }
}

pub fn safe_name(title: &str) -> String {
    let mut out: String = title
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' {
                c
            } else {
                '-'
            }
        })
        .collect();
    out = out.trim().replace(' ', "-");
    if out.is_empty() {
        "chartcraft-board".into()
    } else {
        out
    }
}

pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn data_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("chartcraft")
}

pub fn settings_path() -> PathBuf {
    data_dir().join("settings.json")
}

pub fn load_settings() -> Settings {
    let path = settings_path();
    std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str::<Settings>(&s).ok())
        .unwrap_or_default()
}

pub fn save_settings(settings: &Settings) {
    let path = settings_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(settings) {
        let _ = std::fs::write(path, json);
    }
}

pub fn recent_time(ts: i64) -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(ts);
    let diff = (now - ts).max(0);
    if diff < 60 {
        "just now".into()
    } else if diff < 3600 {
        format!("{} min ago", diff / 60)
    } else if diff < 86400 {
        format!("{} hr ago", diff / 3600)
    } else if diff < 86400 * 7 {
        format!("{} days ago", diff / 86400)
    } else {
        format!("{} weeks ago", diff / (86400 * 7))
    }
}
