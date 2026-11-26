//! Floating Data window: import tables, bind shapes to rows, edit conditional
//! formatting and generate org charts or process chains.
//!
//! The window is non-modal so shapes can still be selected on the canvas while
//! it is open. It never edits the document directly. Every action is returned
//! as a command for the editor to dispatch through
//! [`chartcraft_core::commands::execute`], which keeps undo/redo, dirty state
//! and change notifications in one place.
//!
//! # Entry points
//!
//! ```ignore
//! // Let the window derive the light/dark palette from the egui context.
//! if let Some((command, args)) = crate::data_ui::data_window(
//!     ctx,
//!     &mut self.doc,
//!     &self.selection,
//!     &mut self.data_open,
//! ) {
//!     self.run(&command, args);
//! }
//!
//! // Or pass the editor's current theme explicitly.
//! let action = crate::data_ui::data_window_themed(
//!     ctx,
//!     &self.theme(),
//!     &mut self.doc,
//!     &self.selection,
//!     &mut self.data_open,
//! );
//! ```
//!
//! Transient form state (the import draft, selected table/row, rule draft and
//! column choices) lives in egui's temporary data store. The editor only needs
//! the `data_open` flag; tab and form state survive closing and reopening the
//! window for the lifetime of the app.
//!
//! # Commands returned
//!
//! | Command | Arguments |
//! | --- | --- |
//! | `data.import_csv` / `data.import_json` | `text` or `path`, optional `name` |
//! | `data.delete` | `table` (id) |
//! | `data.bind` | `id` (shape), `table` (id), `row` (row id) |
//! | `data.unbind` | `ids` (shape ids) |
//! | `data.conditional.add` | `field`, `operator`, `value`, `target`, `color` |
//! | `data.conditional.remove` | `id` (rule id) |
//! | `data.apply` | none |
//! | `data.org_chart` | `table`, `id_field`, `label_field`, `parent_field`, `page` |
//! | `data.process` | `table`, `id_field`, `label_field`, `next_field`, `page` |
//!
//! Only one command is returned per frame. If several selected shapes exist,
//! the bind action uses the first selected shape; the other shapes can be
//! bound by selecting them and pressing Bind again.

use serde_json::{json, Map, Value};

use egui::{
    pos2, vec2, Align, CornerRadius, Label, Layout, Margin, RichText, Sense, Stroke, Ui,
};
use chartcraft_core::data::{
    generate_org_chart, generate_process, ConditionalOperator, ConditionalRule, DataRow, DataTable,
    FormatTarget,
};
use chartcraft_core::model::{Document, Node};

use crate::icons::{self, Icon};
use crate::theme::{self, Theme, ThemeMode};
use crate::ui;

const STATE_ID: &str = "chartcraft-data-window-state";
const WINDOW_WIDTH: f32 = 700.0;
const MIN_WINDOW_WIDTH: f32 = 560.0;
const MAX_WINDOW_WIDTH: f32 = 900.0;
const GRID_HEIGHT: f32 = 230.0;
const GRID_MAX_ROWS: usize = 60;
const GRID_MAX_COLS: usize = 7;
const GRID_CELL_W: f32 = 116.0;
const ROW_ID_W: f32 = 52.0;

/// Show the Data window, deriving the palette from the egui context.
///
/// Returns the command the editor should run, or `None` while the window is
/// closed or when no action was taken. The document is only read.
pub fn data_window(
    ctx: &egui::Context,
    doc: &mut Document,
    selected: &[String],
    open: &mut bool,
) -> Option<(String, Value)> {
    let theme = palette(ctx);
    data_window_themed(ctx, &theme, doc, selected, open)
}

/// Show the Data window with an explicit palette.
///
/// The window is non-modal and keeps form state in egui's temporary data store.
/// `selected` is the canvas selection; only the first selected node is used for
/// binding. `open` is cleared by the window's close button.
pub fn data_window_themed(
    ctx: &egui::Context,
    theme: &Theme,
    doc: &mut Document,
    selected: &[String],
    open: &mut bool,
) -> Option<(String, Value)> {
    if !*open {
        return None;
    }

    let t = *theme;
    let state_id = egui::Id::new(STATE_ID);
    let mut state = ctx.data_mut(|data| {
        data.get_temp_mut_or_default::<DataUiState>(state_id)
            .clone()
    });

    initialize_state(&mut state, doc);
    ensure_table_selection(&mut state, doc);
    ensure_generate_draft(&mut state, doc);

    let mut command: Option<(String, Value)> = None;
    let mut close = false;
    let screen = ctx.screen_rect();
    let width = WINDOW_WIDTH.min((screen.width() - 48.0).max(MIN_WINDOW_WIDTH));
    let body_height = (screen.height() - 290.0).clamp(220.0, 560.0);
    let default_pos = pos2(
        (screen.center().x - width / 2.0).max(screen.left() + 16.0),
        screen.top() + 84.0,
    );

    egui::Window::new("Data")
        .id(egui::Id::new("chartcraft-data-window"))
        .title_bar(false)
        .resizable(true)
        .movable(true)
        .collapsible(false)
        .default_width(width)
        .min_width(MIN_WINDOW_WIDTH)
        .max_width(MAX_WINDOW_WIDTH)
        .default_pos(default_pos)
        .frame(
            egui::Frame::new()
                .fill(t.panel)
                .stroke(Stroke::new(1.0_f32, t.border))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(Margin::same(14)),
        )
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 7.0);
            close = window_header(ui, &t, doc.data_tables.len());

            let tab_index = state.tab.index();
            let chosen = ui::segmented(
                ui,
                &t,
                ["Import", "Tables", "Rules", "Generate"],
                tab_index,
            );
            if chosen != tab_index {
                state.tab = DataTab::from_index(chosen);
                state.feedback = None;
            }
            ui.add_space(4.0);

            // Keep feedback above the scroll area so it stays visible after
            // the user has scrolled down to a generate or bind button.
            if let Some(feedback) = state.feedback.clone() {
                notice(ui, &t, &feedback.text, feedback.error);
                ui.add_space(2.0);
            }

            egui::ScrollArea::vertical()
                .id_salt("chartcraft-data-window-scroll")
                .max_height(body_height)
                .auto_shrink([false, true])
                .show(ui, |ui| match state.tab {
                    DataTab::Import => import_tab(ui, &t, &mut state, &mut command),
                    DataTab::Tables => {
                        tables_tab(ui, &t, doc, selected, &mut state, &mut command)
                    }
                    DataTab::Rules => rules_tab(ui, &t, doc, &mut state, &mut command),
                    DataTab::Generate => {
                        generate_tab(ui, &t, doc, &mut state, &mut command)
                    }
                });
        });

    ctx.data_mut(|data| {
        *data.get_temp_mut_or_default::<DataUiState>(state_id) = state;
    });

    if close {
        *open = false;
    }
    command
}

fn palette(ctx: &egui::Context) -> Theme {
    let mode = if ctx.style().visuals.dark_mode {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    Theme::for_mode(mode)
}

// ---------------------------------------------------------------------------
// Local UI state
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum DataTab {
    #[default]
    Import,
    Tables,
    Rules,
    Generate,
}

impl DataTab {
    fn index(self) -> usize {
        match self {
            DataTab::Import => 0,
            DataTab::Tables => 1,
            DataTab::Rules => 2,
            DataTab::Generate => 3,
        }
    }

    fn from_index(index: usize) -> Self {
        match index {
            1 => DataTab::Tables,
            2 => DataTab::Rules,
            3 => DataTab::Generate,
            _ => DataTab::Import,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum ImportFormat {
    #[default]
    Csv,
    Json,
}

impl ImportFormat {
    fn command(self) -> &'static str {
        match self {
            ImportFormat::Csv => "data.import_csv",
            ImportFormat::Json => "data.import_json",
        }
    }
}

#[derive(Clone, Debug)]
struct ImportDraft {
    format: ImportFormat,
    name: String,
    text: String,
    path: String,
    preview: Option<std::sync::Arc<DataTable>>,
    error: Option<String>,
}

impl Default for ImportDraft {
    fn default() -> Self {
        Self {
            format: ImportFormat::Csv,
            name: String::new(),
            text: String::new(),
            path: String::new(),
            preview: None,
            error: None,
        }
    }
}

impl ImportDraft {
    /// Parse the pasted text or the file at `path` and cache the preview.
    ///
    /// Returns `true` when the data parsed. File errors and parse errors are
    /// stored in `error` for the window to show.
    fn refresh_preview(&mut self) -> bool {
        self.error = None;
        let text = if !self.text.trim().is_empty() {
            self.text.clone()
        } else if !self.path.trim().is_empty() {
            let path = self.path.trim();
            match std::fs::read_to_string(path) {
                Ok(text) => text,
                Err(error) => {
                    self.preview = None;
                    self.error = Some(format!("Couldn't read {path}: {error}"));
                    return false;
                }
            }
        } else {
            self.preview = None;
            self.error = Some("Paste CSV/JSON text or enter a file path first.".into());
            return false;
        };

        let parsed = match self.format {
            ImportFormat::Csv => chartcraft_core::data::parse_csv(&text),
            ImportFormat::Json => chartcraft_core::data::parse_json(&text),
        };
        match parsed {
            Ok(table) => {
                self.preview = Some(std::sync::Arc::new(table));
                true
            }
            Err(error) => {
                self.preview = None;
                self.error = Some(error);
                false
            }
        }
    }
}

#[derive(Clone, Debug)]
struct RuleDraft {
    field: String,
    operator: ConditionalOperator,
    value: String,
    target: FormatTarget,
    color: String,
}

impl Default for RuleDraft {
    fn default() -> Self {
        Self {
            field: String::new(),
            operator: ConditionalOperator::Eq,
            value: String::new(),
            target: FormatTarget::Fill,
            color: "#ffd6e8".into(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum GenerateMode {
    #[default]
    OrgChart,
    Process,
}

#[derive(Clone, Debug, Default)]
struct GenerateDraft {
    mode: GenerateMode,
    table_id: String,
    id_field: String,
    label_field: String,
    parent_field: String,
    next_field: String,
}

#[derive(Clone, Debug)]
struct Feedback {
    text: String,
    error: bool,
}

impl Feedback {
    fn info(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            error: false,
        }
    }

    fn error(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            error: true,
        }
    }
}

#[derive(Clone, Debug)]
struct DataUiState {
    initialized: bool,
    tab: DataTab,
    selected_table: Option<String>,
    selected_row: Option<String>,
    import: ImportDraft,
    rule: RuleDraft,
    generate: GenerateDraft,
    confirm_delete: Option<String>,
    pick_last_table: bool,
    feedback: Option<Feedback>,
}

impl Default for DataUiState {
    fn default() -> Self {
        Self {
            initialized: false,
            tab: DataTab::Import,
            selected_table: None,
            selected_row: None,
            import: ImportDraft::default(),
            rule: RuleDraft::default(),
            generate: GenerateDraft::default(),
            confirm_delete: None,
            pick_last_table: false,
            feedback: None,
        }
    }
}

fn initialize_state(state: &mut DataUiState, doc: &Document) {
    if !state.initialized {
        state.initialized = true;
        state.tab = if doc.data_tables.is_empty() {
            DataTab::Import
        } else {
            DataTab::Tables
        };
        state.selected_table = doc.data_tables.first().map(|table| table.id.clone());
        state.generate.table_id = doc
            .data_tables
            .first()
            .map(|table| table.id.clone())
            .unwrap_or_default();
    }

    if state.pick_last_table {
        if let Some(table) = doc.data_tables.last() {
            state.selected_table = Some(table.id.clone());
            state.generate.table_id = table.id.clone();
            state.selected_row = None;
            state.tab = DataTab::Tables;
            reset_generate_fields(&mut state.generate, table);
        }
        state.pick_last_table = false;
    }
}

fn ensure_table_selection(state: &mut DataUiState, doc: &Document) {
    if let Some(id) = state.selected_table.as_deref() {
        if doc.data_tables.iter().any(|table| table.id == id) {
            return;
        }
    }
    state.selected_table = doc.data_tables.first().map(|table| table.id.clone());
    state.selected_row = None;
}

fn ensure_generate_draft(state: &mut DataUiState, doc: &Document) {
    let Some(table) = doc
        .data_tables
        .iter()
        .find(|table| table.id == state.generate.table_id)
        .or_else(|| doc.data_tables.first())
    else {
        state.generate.table_id.clear();
        return;
    };

    if state.generate.table_id != table.id {
        state.generate.table_id = table.id.clone();
        reset_generate_fields(&mut state.generate, table);
        return;
    }

    let missing_field = !table
        .columns
        .iter()
        .any(|column| column.key == state.generate.id_field)
        || !table
            .columns
            .iter()
            .any(|column| column.key == state.generate.label_field)
        || !table
            .columns
            .iter()
            .any(|column| column.key == state.generate.parent_field)
        || !table
            .columns
            .iter()
            .any(|column| column.key == state.generate.next_field);
    if missing_field {
        reset_generate_fields(&mut state.generate, table);
    }
}

fn reset_generate_fields(draft: &mut GenerateDraft, table: &DataTable) {
    draft.id_field = default_field(
        table,
        &["id", "key", "row_id", "employee_id", "node_id"],
        0,
    );
    let label_fallback = if table.columns.len() > 1 { 1 } else { 0 };
    draft.label_field = default_field(
        table,
        &["name", "label", "title", "step", "task", "person"],
        label_fallback,
    );
    draft.parent_field = default_field(
        table,
        &["reports_to", "manager", "manager_id", "parent", "parent_id"],
        0,
    );
    draft.next_field = default_field(
        table,
        &["next", "next_step", "successor", "next_id"],
        0,
    );
}

fn default_field(table: &DataTable, candidates: &[&str], fallback: usize) -> String {
    for candidate in candidates {
        if let Some(column) = table
            .columns
            .iter()
            .find(|column| column.key.eq_ignore_ascii_case(candidate))
        {
            return column.key.clone();
        }
    }
    table
        .columns
        .get(fallback)
        .map(|column| column.key.clone())
        .unwrap_or_default()
}

// ---------------------------------------------------------------------------
// Window chrome
// ---------------------------------------------------------------------------

fn window_header(ui: &mut Ui, t: &Theme, tables: usize) -> bool {
    let mut close = false;
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = vec2(2.0, 1.0);
            ui.label(
                RichText::new("Data")
                    .font(theme::semibold(18.0))
                    .color(t.text),
            );
            ui.label(
                RichText::new("Tables, shape bindings, rules and generated diagrams.")
                    .size(10.5)
                    .color(t.text_dim),
            );
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui::close_button(ui, t) {
                close = true;
            }
            ui::small_pill(
                ui,
                t,
                &format!("{} TABLE{}", tables, if tables == 1 { "" } else { "S" }),
                t.accent,
            );
        });
    });
    ui.add_space(4.0);
    divider(ui, t);
    ui.add_space(2.0);
    close
}

fn divider(ui: &mut Ui, t: &Theme) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().line_segment(
        [
            pos2(rect.left(), rect.center().y),
            pos2(rect.right(), rect.center().y),
        ],
        Stroke::new(1.0_f32, t.border),
    );
}

fn section_header(ui: &mut Ui, t: &Theme, title: &str) {
    ui::sidebar_section(ui, t, title);
    ui.add_space(2.0);
}

fn card<R>(ui: &mut Ui, t: &Theme, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(t.panel_alt)
        .stroke(Stroke::new(1.0_f32, t.border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(10, 9))
        .show(ui, add)
        .inner
}

fn field_label(ui: &mut Ui, t: &Theme, text: &str) {
    ui.label(RichText::new(text).size(9.5).color(t.text_faint));
    ui.add_space(1.0);
}

fn notice(ui: &mut Ui, t: &Theme, text: &str, error: bool) {
    let color = if error { t.danger } else { t.success };
    egui::Frame::new()
        .fill(color.gamma_multiply(0.10))
        .stroke(Stroke::new(1.0_f32, color.gamma_multiply(0.35)))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(9, 6))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
                ui.painter().circle_filled(rect.center(), 3.5, color);
                ui.label(RichText::new(text).size(10.5).color(color));
            });
        });
}

fn empty_state(ui: &mut Ui, t: &Theme, icon: Icon, title: &str, body: &str) {
    ui.horizontal(|ui| {
        let (icon_rect, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
        icons::paint_icon(ui.painter(), icon_rect, icon, t.text_faint, 1.3);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = vec2(2.0, 1.0);
            ui.label(
                RichText::new(title)
                    .font(theme::semibold(11.5))
                    .color(t.text_dim),
            );
            ui.label(RichText::new(body).size(10.5).color(t.text_faint));
        });
    });
}

fn text_field(
    ui: &mut Ui,
    t: &Theme,
    value: &mut String,
    hint: &str,
    width: f32,
) -> egui::Response {
    let width = if width.is_finite() {
        width.max(80.0)
    } else {
        ui.available_width()
    };
    egui::Frame::new()
        .fill(t.panel)
        .stroke(Stroke::new(1.0_f32, t.border))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(8, 4))
        .show(ui, |ui| {
            ui.add_sized(
                vec2((width - 16.0).max(64.0), 22.0),
                egui::TextEdit::singleline(value)
                    .frame(false)
                    .hint_text(hint)
                    .text_color(t.text)
                    .desired_width(f32::INFINITY),
            )
        })
        .inner
}

fn text_area(
    ui: &mut Ui,
    t: &Theme,
    value: &mut String,
    hint: &str,
    rows: usize,
) -> egui::Response {
    egui::Frame::new()
        .fill(t.panel)
        .stroke(Stroke::new(1.0_f32, t.border))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(8, 6))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(
                egui::TextEdit::multiline(value)
                    .frame(false)
                    .hint_text(hint)
                    .code_editor()
                    .desired_rows(rows)
                    .desired_width(f32::INFINITY),
            )
        })
        .inner
}

// ---------------------------------------------------------------------------
// Import tab
// ---------------------------------------------------------------------------

fn import_tab(
    ui: &mut Ui,
    t: &Theme,
    state: &mut DataUiState,
    command: &mut Option<(String, Value)>,
) {
    section_header(ui, t, "IMPORT A TABLE");
    card(ui, t, |ui| {
        let format_index = match state.import.format {
            ImportFormat::Csv => 0,
            ImportFormat::Json => 1,
        };
        let chosen = ui::segmented(ui, t, ["CSV", "JSON"], format_index);
        if chosen != format_index {
            state.import.format = if chosen == 0 {
                ImportFormat::Csv
            } else {
                ImportFormat::Json
            };
            state.import.preview = None;
            state.import.error = None;
        }

        ui.add_space(4.0);
        field_label(ui, t, "TABLE NAME");
        text_field(
            ui,
            t,
            &mut state.import.name,
            "Optional, e.g. Teams",
            ui.available_width(),
        );

        ui.add_space(4.0);
        field_label(ui, t, "PASTE DATA");
        text_area(
            ui,
            t,
            &mut state.import.text,
            "Paste CSV or a JSON array of objects here…",
            6,
        );

        ui.add_space(4.0);
        field_label(ui, t, "OR READ A FILE");
        text_field(
            ui,
            t,
            &mut state.import.path,
            "Path to a .csv or .json file",
            ui.available_width(),
        );
        ui.label(
            RichText::new("Pasted text takes priority when both are filled in.")
                .size(9.5)
                .color(t.text_faint),
        );

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui::secondary_button(ui, t, "Preview").clicked() {
                state.import.refresh_preview();
            }
            if ui::primary_button(ui, t, "Import").clicked() {
                if state.import.refresh_preview() {
                    if let Some(args) = import_args(&state.import) {
                        set_command(command, state.import.format.command(), args);
                        state.feedback = Some(Feedback::info(
                            "Import requested. The table will appear under Tables.",
                        ));
                        state.tab = DataTab::Tables;
                        state.pick_last_table = true;
                    }
                }
            }
            if ui::secondary_button(ui, t, "Clear").clicked() {
                state.import = ImportDraft::default();
            }
        });

        if let Some(error) = state.import.error.clone() {
            ui.add_space(4.0);
            notice(ui, t, &error, true);
        }
    });

    let Some(preview) = state.import.preview.clone() else {
        return;
    };

    ui.add_space(8.0);
    section_header(ui, t, "PREVIEW");
    card(ui, t, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Parsed table")
                    .font(theme::semibold(12.0))
                    .color(t.text),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!(
                        "{} columns · {} rows",
                        preview.columns.len(),
                        preview.rows.len()
                    ))
                    .size(10.0)
                    .color(t.text_faint),
                );
            });
        });
        if preview.columns.is_empty() {
            empty_state(
                ui,
                t,
                Icon::Grid,
                "No columns found",
                "Check the header row of the data.",
            );
        } else {
            let _ = table_grid(ui, t, &preview, None, false, 6, 6, "import-preview");
            if preview.rows.len() > 6 || preview.columns.len() > 6 {
                ui.label(
                    RichText::new("Preview is limited to the first 6 rows and columns.")
                        .size(9.5)
                        .color(t.text_faint),
                );
            }
        }
    });
}

fn import_args(draft: &ImportDraft) -> Option<Value> {
    let mut args = Map::new();
    if !draft.text.trim().is_empty() {
        args.insert("text".into(), Value::String(draft.text.clone()));
    } else if !draft.path.trim().is_empty() {
        args.insert(
            "path".into(),
            Value::String(draft.path.trim().to_string()),
        );
    } else {
        return None;
    }
    let name = draft.name.trim();
    if !name.is_empty() {
        args.insert("name".into(), Value::String(name.to_string()));
    }
    Some(Value::Object(args))
}

// ---------------------------------------------------------------------------
// Tables and bindings
// ---------------------------------------------------------------------------

fn tables_tab(
    ui: &mut Ui,
    t: &Theme,
    doc: &Document,
    selected: &[String],
    state: &mut DataUiState,
    command: &mut Option<(String, Value)>,
) {
    section_header(ui, t, "TABLES");
    if doc.data_tables.is_empty() {
        card(ui, t, |ui| {
            empty_state(
                ui,
                t,
                Icon::Grid,
                "No tables yet",
                "Import CSV or JSON to link shapes to rows.",
            );
            if ui::secondary_button(ui, t, "Import a table").clicked() {
                state.tab = DataTab::Import;
            }
        });
        return;
    }

    let mut choose: Option<String> = None;
    let mut delete: Option<String> = None;
    card(ui, t, |ui| {
        for table in &doc.data_tables {
            let is_selected = state.selected_table.as_deref() == Some(table.id.as_str());
            let armed = state.confirm_delete.as_deref() == Some(table.id.as_str());
            ui.horizontal(|ui| {
                let width = (ui.available_width() - 34.0).max(120.0);
                let name = if table.name.trim().is_empty() {
                    "Untitled table"
                } else {
                    table.name.trim()
                };
                let button = egui::Button::selectable(
                    is_selected,
                    RichText::new(name).size(12.0).color(if is_selected {
                        t.accent_text
                    } else {
                        t.text
                    }),
                )
                .truncate()
                .min_size(vec2(width, 28.0));
                let response = ui.add(button);
                if response.clicked() {
                    choose = Some(table.id.clone());
                }
                let _ = response.on_hover_text(format!(
                    "{} · {} columns · {} rows",
                    table.id,
                    table.columns.len(),
                    table.rows.len()
                ));
                if armed {
                    let confirm = ui.add(
                        egui::Button::new(
                            RichText::new("Delete?").size(10.0).color(t.danger),
                        )
                        .frame(false),
                    );
                    if confirm.clicked() {
                        delete = Some(table.id.clone());
                    }
                } else if ui::icon_button_sized(
                    ui,
                    t,
                    Icon::Trash,
                    "Delete table",
                    None,
                    false,
                    true,
                    24.0,
                    1.3,
                )
                .clicked()
                {
                    state.confirm_delete = Some(table.id.clone());
                }
            });
            ui.horizontal(|ui| {
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!(
                        "{} cols · {} rows · {}",
                        table.columns.len(),
                        table.rows.len(),
                        table.id
                    ))
                    .size(9.5)
                    .color(t.text_faint),
                );
            });
            ui.add_space(2.0);
        }
    });

    if let Some(id) = choose {
        state.confirm_delete = None;
        if state.selected_table.as_deref() != Some(id.as_str()) {
            state.selected_table = Some(id.clone());
            state.selected_row = None;
            if let Some(table) = doc.data_tables.iter().find(|table| table.id == id) {
                state.generate.table_id = table.id.clone();
                reset_generate_fields(&mut state.generate, table);
            }
        }
    }

    if let Some(id) = delete {
        set_command(command, "data.delete", json!({"table": id}));
        state.confirm_delete = None;
        state.feedback = Some(Feedback::info("Delete requested."));
        if state.selected_table.as_deref() == Some(id.as_str()) {
            state.selected_table = None;
            state.selected_row = None;
        }
        if state.generate.table_id == id {
            state.generate.table_id.clear();
        }
    }

    let table = state
        .selected_table
        .as_deref()
        .and_then(|id| doc.data_tables.iter().find(|table| table.id == id))
        .or_else(|| doc.data_tables.first());
    let Some(table) = table else {
        return;
    };
    if state.selected_table.as_deref() != Some(table.id.as_str()) {
        state.selected_table = Some(table.id.clone());
    }

    ui.add_space(8.0);
    table_detail(ui, t, doc, selected, table, state, command);
}

fn table_detail(
    ui: &mut Ui,
    t: &Theme,
    doc: &Document,
    selected: &[String],
    table: &DataTable,
    state: &mut DataUiState,
    command: &mut Option<(String, Value)>,
) {
    section_header(ui, t, "SELECTED SHAPE");
    selected_shape_card(ui, t, doc, selected, state, command);

    ui.add_space(6.0);
    section_header(ui, t, "TABLE ROWS");
    card(ui, t, |ui| {
        ui.horizontal(|ui| {
            let name = if table.name.trim().is_empty() {
                "Untitled table"
            } else {
                table.name.trim()
            };
            ui.label(
                RichText::new(name)
                    .font(theme::semibold(12.0))
                    .color(t.text),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!(
                        "{} columns · {} rows",
                        table.columns.len(),
                        table.rows.len()
                    ))
                    .size(10.0)
                    .color(t.text_faint),
                );
            });
        });

        if state
            .selected_row
            .as_deref()
            .is_some_and(|row_id| table.row(row_id).is_none())
        {
            state.selected_row = None;
        }
        if state.selected_row.is_none() {
            if let Some(node) = selected.first().and_then(|id| doc.node(id)) {
                if let Some(binding) = &node.data {
                    if binding.table_id == table.id && table.row(&binding.row_id).is_some() {
                        state.selected_row = Some(binding.row_id.clone());
                    }
                }
            }
        }

        ui.add_space(4.0);
        if table.rows.is_empty() {
            empty_state(
                ui,
                t,
                Icon::Grid,
                "No rows",
                "This table has headers but no data rows.",
            );
            return;
        }

        if let Some(clicked) = table_grid(
            ui,
            t,
            table,
            state.selected_row.as_deref(),
            true,
            GRID_MAX_ROWS,
            GRID_MAX_COLS,
            "selected-table",
        ) {
            state.selected_row = Some(clicked);
        }

        let shown_rows = table.rows.len().min(GRID_MAX_ROWS);
        let shown_cols = table.columns.len().min(GRID_MAX_COLS);
        if shown_rows < table.rows.len() || shown_cols < table.columns.len() {
            ui.label(
                RichText::new(format!(
                    "Showing the first {shown_rows} rows and {shown_cols} columns."
                ))
                .size(9.5)
                .color(t.text_faint),
            );
        }

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            match state
                .selected_row
                .as_deref()
                .and_then(|row_id| table.row(row_id))
            {
                Some(row) => {
                    ui.label(
                        RichText::new(format!("Selected {}", row.id))
                            .size(10.5)
                            .color(t.text_dim),
                    );
                }
                None => {
                    ui.label(
                        RichText::new("Click a row to select it.")
                            .size(10.5)
                            .color(t.text_faint),
                    );
                }
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let node_ready = selected
                    .first()
                    .and_then(|id| doc.node(id))
                    .is_some();
                let row_ready = state
                    .selected_row
                    .as_deref()
                    .and_then(|row_id| table.row(row_id))
                    .is_some();
                let enabled = node_ready && row_ready;
                let label = if selected.len() > 1 {
                    "Bind first shape"
                } else {
                    "Bind selected shape"
                };
                let clicked = ui
                    .add_enabled_ui(enabled, |ui| ui::primary_button(ui, t, label))
                    .inner
                    .clicked();
                if clicked {
                    if let (Some(node_id), Some(row_id)) =
                        (selected.first(), state.selected_row.clone())
                    {
                        set_command(
                            command,
                            "data.bind",
                            json!({
                                "id": node_id,
                                "table": table.id.clone(),
                                "row": row_id,
                            }),
                        );
                        state.feedback = Some(Feedback::info("Binding requested."));
                    }
                }
            });
        });
    });
}

fn selected_shape_card(
    ui: &mut Ui,
    t: &Theme,
    doc: &Document,
    selected: &[String],
    state: &mut DataUiState,
    command: &mut Option<(String, Value)>,
) {
    card(ui, t, |ui| {
        let Some(node) = selected.first().and_then(|id| doc.node(id)) else {
            empty_state(
                ui,
                t,
                Icon::MousePointer,
                "No shape selected",
                "Select a shape on the canvas, then choose a row below.",
            );
            return;
        };

        ui.horizontal(|ui| {
            let (icon_rect, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
            icons::paint_icon(ui.painter(), icon_rect, Icon::Shape, t.accent, 1.4);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = vec2(2.0, 1.0);
                ui.label(
                    RichText::new(node_label(node))
                        .font(theme::semibold(12.0))
                        .color(t.text),
                );
                ui.label(
                    RichText::new(node.id.as_str())
                        .size(9.5)
                        .color(t.text_faint)
                        .monospace(),
                );
            });
            if node.data.is_some() {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui::small_pill(ui, t, "BOUND", t.success);
                });
            }
        });

        ui.add_space(4.0);
        match &node.data {
            Some(binding) => {
                let table = doc
                    .data_tables
                    .iter()
                    .find(|table| table.id == binding.table_id);
                let table_name = table
                    .map(|table| table.name.clone())
                    .filter(|name| !name.trim().is_empty())
                    .unwrap_or_else(|| binding.table_id.clone());
                ui.label(
                    RichText::new(format!(
                        "Bound to {table_name} · row {}",
                        binding.row_id
                    ))
                    .size(11.0)
                    .color(t.text_dim),
                );
                if let Some(table) = table {
                    if let Some(row) = table.row(&binding.row_id) {
                        ui.label(
                            RichText::new(row_preview(table, row))
                                .size(10.0)
                                .color(t.text_faint),
                        );
                    }
                }
                if ui::secondary_button(ui, t, "Unbind").clicked() {
                    set_command(command, "data.unbind", json!({"ids": selected}));
                    state.feedback = Some(Feedback::info("Unbind requested."));
                }
            }
            None => {
                ui.label(
                    RichText::new("Not bound to a table row.")
                        .size(11.0)
                        .color(t.text_faint),
                );
            }
        }

        if selected.len() > 1 {
            ui.label(
                RichText::new(format!(
                    "{} shapes selected — binding uses the first one.",
                    selected.len()
                ))
                .size(9.5)
                .color(t.warning),
            );
        }
    });
}

fn node_label(node: &Node) -> String {
    let text = node.text.trim();
    if !text.is_empty() {
        shorten(text.lines().next().unwrap_or(text), 32)
    } else if !node.name.trim().is_empty() {
        shorten(&node.name, 32)
    } else {
        node.id.clone()
    }
}

fn row_preview(table: &DataTable, row: &DataRow) -> String {
    let mut parts = Vec::new();
    for column in table.columns.iter().take(3) {
        if let Some(value) = row.values.get(&column.key) {
            if !value.trim().is_empty() {
                parts.push(format!("{}: {}", column.label, shorten(value, 18)));
            }
        }
    }
    if parts.is_empty() {
        row.id.clone()
    } else {
        parts.join(" · ")
    }
}

// ---------------------------------------------------------------------------
// Table grid
// ---------------------------------------------------------------------------

fn table_grid(
    ui: &mut Ui,
    t: &Theme,
    table: &DataTable,
    selected_row: Option<&str>,
    selectable: bool,
    max_rows: usize,
    max_cols: usize,
    salt: &str,
) -> Option<String> {
    if table.columns.is_empty() {
        ui.label(
            RichText::new("No columns to show.")
                .size(10.5)
                .color(t.text_faint),
        );
        return None;
    }

    let columns: Vec<_> = table.columns.iter().take(max_cols).collect();
    let grid_id = format!("data-grid-{salt}-{}", table.id);
    let mut clicked = None;

    egui::ScrollArea::both()
        .id_salt(grid_id.clone())
        .max_height(GRID_HEIGHT)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            egui::Grid::new(format!("{grid_id}-innergrid"))
                .num_columns(columns.len() + 1)
                .spacing(vec2(8.0, 3.0))
                .striped(true)
                .show(ui, |ui| {
                    ui.add_sized(
                        vec2(ROW_ID_W, 18.0),
                        Label::new(RichText::new("ROW").size(9.0).color(t.text_faint)),
                    )
                    .on_hover_text("Row id");
                    for column in &columns {
                        ui.add_sized(
                            vec2(GRID_CELL_W, 18.0),
                            Label::new(
                                RichText::new(&column.label)
                                    .size(9.0)
                                    .color(t.text_faint),
                            )
                            .truncate(),
                        )
                        .on_hover_text(format!("{} · {}", column.key, column.kind.label()));
                    }
                    ui.end_row();

                    for row in table.rows.iter().take(max_rows) {
                        let is_selected = selected_row == Some(row.id.as_str());
                        let row_text = RichText::new(row.id.as_str()).size(9.5).color(
                            if is_selected {
                                t.accent_text
                            } else {
                                t.text_dim
                            },
                        );
                        let row_response = if selectable {
                            ui.add_sized(
                                vec2(ROW_ID_W, 20.0),
                                egui::Button::selectable(is_selected, row_text),
                            )
                        } else {
                            ui.add_sized(vec2(ROW_ID_W, 20.0), Label::new(row_text))
                        };
                        if row_response.clicked() {
                            clicked = Some(row.id.clone());
                        }

                        for column in &columns {
                            let value = row
                                .values
                                .get(&column.key)
                                .map(String::as_str)
                                .unwrap_or("");
                            let response = ui.add_sized(
                                vec2(GRID_CELL_W, 20.0),
                                Label::new(RichText::new(value).size(10.5).color(t.text))
                                    .truncate()
                                    .sense(if selectable {
                                        Sense::click()
                                    } else {
                                        Sense::hover()
                                    }),
                            );
                            let response = if value.chars().count() > 22 {
                                response.on_hover_text(value)
                            } else {
                                response
                            };
                            if response.clicked() {
                                clicked = Some(row.id.clone());
                            }
                        }
                        ui.end_row();
                    }
                });
        });

    clicked
}

// ---------------------------------------------------------------------------
// Conditional formatting
// ---------------------------------------------------------------------------

fn rules_tab(
    ui: &mut Ui,
    t: &Theme,
    doc: &Document,
    state: &mut DataUiState,
    command: &mut Option<(String, Value)>,
) {
    let fields = field_keys(doc, state.selected_table.as_deref());
    if !fields.is_empty() && !fields.iter().any(|field| field == &state.rule.field) {
        state.rule.field = fields[0].clone();
    }

    section_header(ui, t, "NEW RULE");
    card(ui, t, |ui| {
        if fields.is_empty() {
            empty_state(
                ui,
                t,
                Icon::Grid,
                "No fields available",
                "Import a table first, then choose one of its columns.",
            );
            return;
        }

        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                field_label(ui, t, "FIELD");
                field_combo(
                    ui,
                    t,
                    "data-rule-field",
                    &fields,
                    &mut state.rule.field,
                    190.0,
                );
            });
            ui.vertical(|ui| {
                field_label(ui, t, "OPERATOR");
                operator_combo(ui, t, &mut state.rule.operator, 150.0);
            });
        });

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                field_label(ui, t, "VALUE");
                if matches!(
                    state.rule.operator,
                    ConditionalOperator::Empty | ConditionalOperator::NotEmpty
                ) {
                    ui.label(
                        RichText::new("Not used by this operator.")
                            .size(10.0)
                            .color(t.text_faint),
                    );
                } else {
                    text_field(
                        ui,
                        t,
                        &mut state.rule.value,
                        "Compare with…",
                        260.0,
                    );
                }
            });
            ui.vertical(|ui| {
                field_label(ui, t, "TARGET");
                target_combo(ui, t, &mut state.rule.target, 120.0);
            });
        });

        ui.add_space(4.0);
        field_label(ui, t, "COLOUR");
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("●")
                    .size(16.0)
                    .color(theme::color(&state.rule.color)),
            );
            text_field(ui, t, &mut state.rule.color, "#ffd6e8", 100.0);
            ui.label(
                RichText::new("Fill, stroke or text colour.")
                    .size(9.5)
                    .color(t.text_faint),
            );
        });
        if let Some(hex) =
            ui::color_row(ui, t, chartcraft_core::color::PALETTE, &state.rule.color, 17.0)
        {
            state.rule.color = hex;
        }

        ui.add_space(5.0);
        let enabled = !state.rule.field.trim().is_empty();
        let clicked = ui
            .add_enabled_ui(enabled, |ui| ui::primary_button(ui, t, "Add rule"))
            .inner
            .clicked();
        if clicked {
            let value = if matches!(
                state.rule.operator,
                ConditionalOperator::Empty | ConditionalOperator::NotEmpty
            ) {
                String::new()
            } else {
                state.rule.value.clone()
            };
            set_command(
                command,
                "data.conditional.add",
                json!({
                    "field": state.rule.field.clone(),
                    "operator": state.rule.operator.key(),
                    "value": value,
                    "target": state.rule.target.key(),
                    "color": state.rule.color.clone(),
                }),
            );
            state.feedback = Some(Feedback::info("Conditional rule requested."));
        }
    });

    ui.add_space(8.0);
    section_header(
        ui,
        t,
        &format!("RULES · {}", doc.conditional_rules.len()),
    );
    if doc.conditional_rules.is_empty() {
        card(ui, t, |ui| {
            empty_state(
                ui,
                t,
                Icon::Fill,
                "No rules yet",
                "Add a rule above to colour data-bound shapes automatically.",
            );
        });
        return;
    }

    let mut remove: Option<String> = None;
    card(ui, t, |ui| {
        for (index, rule) in doc.conditional_rules.iter().enumerate() {
            if index > 0 {
                ui.add_space(2.0);
            }
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("●")
                        .size(13.0)
                        .color(theme::color(&rule.color)),
                );
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing = vec2(1.0, 1.0);
                    ui.label(
                        RichText::new(rule_description(rule))
                            .size(11.0)
                            .color(t.text),
                    );
                    ui.label(
                        RichText::new(format!(
                            "{} · {} · {}",
                            rule.target.label(),
                            rule.color,
                            rule.id
                        ))
                        .size(9.5)
                        .color(t.text_faint),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui::icon_button_sized(
                        ui,
                        t,
                        Icon::Trash,
                        "Delete rule",
                        None,
                        false,
                        true,
                        22.0,
                        1.2,
                    )
                    .clicked()
                    {
                        remove = Some(rule.id.clone());
                    }
                });
            });
        }
    });

    if let Some(id) = remove {
        set_command(command, "data.conditional.remove", json!({"id": id}));
        state.feedback = Some(Feedback::info("Rule removal requested."));
    }

    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let clicked = ui
            .add_enabled_ui(
                !doc.conditional_rules.is_empty(),
                |ui| ui::primary_button(ui, t, "Apply rules"),
            )
            .inner
            .clicked();
        if clicked {
            set_command(command, "data.apply", json!({}));
            state.feedback = Some(Feedback::info(
                "Applying rules to data-bound shapes on the board.",
            ));
        }
        ui.label(
            RichText::new("Formats every data-bound shape on the board.")
                .size(9.5)
                .color(t.text_faint),
        );
    });
}

fn field_keys(doc: &Document, selected_table: Option<&str>) -> Vec<String> {
    let mut keys = Vec::new();
    if let Some(table) = selected_table
        .and_then(|id| doc.data_tables.iter().find(|table| table.id == id))
    {
        push_fields(table, &mut keys);
    }
    for table in &doc.data_tables {
        push_fields(table, &mut keys);
    }
    keys
}

fn push_fields(table: &DataTable, keys: &mut Vec<String>) {
    for column in &table.columns {
        if !keys.contains(&column.key) {
            keys.push(column.key.clone());
        }
    }
}

fn rule_description(rule: &ConditionalRule) -> String {
    match rule.operator {
        ConditionalOperator::Empty | ConditionalOperator::NotEmpty => {
            format!("{} {}", rule.field, rule.operator.label())
        }
        _ => format!(
            "{} {} \"{}\"",
            rule.field,
            rule.operator.label(),
            shorten(&rule.value, 24)
        ),
    }
}

fn field_combo(
    ui: &mut Ui,
    t: &Theme,
    id: &str,
    choices: &[String],
    value: &mut String,
    width: f32,
) {
    let selected = if value.trim().is_empty() {
        "Choose field".to_string()
    } else {
        value.clone()
    };
    egui::ComboBox::from_id_salt(id)
        .selected_text(RichText::new(selected).size(11.0).color(t.text))
        .width(width)
        .show_ui(ui, |ui| {
            for choice in choices {
                if ui
                    .selectable_label(value.as_str() == choice, RichText::new(choice).size(11.0))
                    .clicked()
                {
                    *value = choice.clone();
                }
            }
        });
}

fn operator_combo(
    ui: &mut Ui,
    t: &Theme,
    value: &mut ConditionalOperator,
    width: f32,
) {
    egui::ComboBox::from_id_salt("data-rule-operator")
        .selected_text(RichText::new(value.label()).size(11.0).color(t.text))
        .width(width)
        .show_ui(ui, |ui| {
            for operator in ConditionalOperator::ALL {
                if ui
                    .selectable_label(*value == *operator, operator.label())
                    .clicked()
                {
                    *value = *operator;
                }
            }
        });
}

fn target_combo(ui: &mut Ui, t: &Theme, value: &mut FormatTarget, width: f32) {
    egui::ComboBox::from_id_salt("data-rule-target")
        .selected_text(RichText::new(value.label()).size(11.0).color(t.text))
        .width(width)
        .show_ui(ui, |ui| {
            for target in FormatTarget::ALL {
                if ui
                    .selectable_label(*value == *target, target.label())
                    .clicked()
                {
                    *value = *target;
                }
            }
        });
}

// ---------------------------------------------------------------------------
// Generate tab
// ---------------------------------------------------------------------------

fn generate_tab(
    ui: &mut Ui,
    t: &Theme,
    doc: &Document,
    state: &mut DataUiState,
    command: &mut Option<(String, Value)>,
) {
    section_header(ui, t, "GENERATE FROM A TABLE");
    if doc.data_tables.is_empty() {
        card(ui, t, |ui| {
            empty_state(
                ui,
                t,
                Icon::Grid,
                "No tables yet",
                "Import a table to build an org chart or process chain.",
            );
            if ui::secondary_button(ui, t, "Import a table").clicked() {
                state.tab = DataTab::Import;
            }
        });
        return;
    }

    ensure_generate_draft(state, doc);
    let Some(table) = doc
        .data_tables
        .iter()
        .find(|table| table.id == state.generate.table_id)
        .or_else(|| doc.data_tables.first())
    else {
        return;
    };

    let mut choose_table: Option<String> = None;
    card(ui, t, |ui| {
        field_label(ui, t, "TABLE");
        let selected_name = doc
            .data_tables
            .iter()
            .find(|candidate| candidate.id == table.id)
            .map(|candidate| {
                if candidate.name.trim().is_empty() {
                    candidate.id.clone()
                } else {
                    candidate.name.clone()
                }
            })
            .unwrap_or_else(|| table.id.clone());
        egui::ComboBox::from_id_salt("data-generate-table")
            .selected_text(RichText::new(selected_name).size(11.0).color(t.text))
            .width(240.0)
            .show_ui(ui, |ui| {
                for candidate in &doc.data_tables {
                    let name = if candidate.name.trim().is_empty() {
                        candidate.id.clone()
                    } else {
                        candidate.name.clone()
                    };
                    if ui
                        .selectable_label(candidate.id == table.id, name)
                        .clicked()
                    {
                        choose_table = Some(candidate.id.clone());
                    }
                }
            });

        ui.add_space(4.0);
        let mode_index = match state.generate.mode {
            GenerateMode::OrgChart => 0,
            GenerateMode::Process => 1,
        };
        let chosen = ui::segmented(ui, t, ["Org chart", "Process"], mode_index);
        if chosen != mode_index {
            state.generate.mode = if chosen == 0 {
                GenerateMode::OrgChart
            } else {
                GenerateMode::Process
            };
        }

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                field_label(ui, t, "ID COLUMN");
                column_combo(
                    ui,
                    t,
                    "data-generate-id",
                    table,
                    &mut state.generate.id_field,
                    190.0,
                );
            });
            ui.vertical(|ui| {
                field_label(ui, t, "LABEL COLUMN");
                column_combo(
                    ui,
                    t,
                    "data-generate-label",
                    table,
                    &mut state.generate.label_field,
                    190.0,
                );
            });
        });

        ui.add_space(4.0);
        match state.generate.mode {
            GenerateMode::OrgChart => {
                field_label(ui, t, "PARENT COLUMN");
                column_combo(
                    ui,
                    t,
                    "data-generate-parent",
                    table,
                    &mut state.generate.parent_field,
                    240.0,
                );
                ui.label(
                    RichText::new(
                        "An empty parent cell marks a root. Cycles are rejected.",
                    )
                    .size(9.5)
                    .color(t.text_faint),
                );
            }
            GenerateMode::Process => {
                field_label(ui, t, "NEXT COLUMN");
                column_combo(
                    ui,
                    t,
                    "data-generate-next",
                    table,
                    &mut state.generate.next_field,
                    240.0,
                );
                ui.label(
                    RichText::new(
                        "An empty next cell ends a chain. Fan-in and cycles are rejected.",
                    )
                    .size(9.5)
                    .color(t.text_faint),
                );
            }
        }

        let page_name = doc
            .pages
            .get(doc.active_page)
            .map(|page| page.name.clone())
            .unwrap_or_else(|| format!("page {}", doc.active_page + 1));
        ui.add_space(2.0);
        ui.label(
            RichText::new(format!(
                "Adds shapes and connectors to \"{page_name}\" and keeps the table linked."
            ))
            .size(9.5)
            .color(t.text_faint),
        );

        ui.add_space(5.0);
        let label = match state.generate.mode {
            GenerateMode::OrgChart => "Generate org chart",
            GenerateMode::Process => "Generate process",
        };
        if ui::primary_button(ui, t, label).clicked() {
            let id_field = state.generate.id_field.clone();
            let label_field = state.generate.label_field.clone();
            let parent_field = state.generate.parent_field.clone();
            let next_field = state.generate.next_field.clone();
            let generated = match state.generate.mode {
                GenerateMode::OrgChart => {
                    generate_org_chart(table, &id_field, &label_field, &parent_field)
                }
                GenerateMode::Process => {
                    generate_process(table, &id_field, &label_field, &next_field)
                }
            };
            match generated {
                Ok(diagram) => {
                    let (name, args) = match state.generate.mode {
                        GenerateMode::OrgChart => (
                            "data.org_chart",
                            json!({
                                "table": table.id.clone(),
                                "id_field": id_field,
                                "label_field": label_field,
                                "parent_field": parent_field,
                                "page": doc.active_page,
                            }),
                        ),
                        GenerateMode::Process => (
                            "data.process",
                            json!({
                                "table": table.id.clone(),
                                "id_field": id_field,
                                "label_field": label_field,
                                "next_field": next_field,
                                "page": doc.active_page,
                            }),
                        ),
                    };
                    set_command(command, name, args);
                    state.feedback = Some(Feedback::info(format!(
                        "{} ready: {} nodes and {} connectors.",
                        diagram.title,
                        diagram.nodes.len(),
                        diagram.connectors.len()
                    )));
                }
                Err(error) => {
                    state.feedback = Some(Feedback::error(error));
                }
            }
        }
    });

    if let Some(id) = choose_table {
        state.generate.table_id = id.clone();
        state.selected_table = Some(id.clone());
        state.selected_row = None;
        if let Some(table) = doc.data_tables.iter().find(|table| table.id == id) {
            reset_generate_fields(&mut state.generate, table);
        }
    }
}

fn column_combo(
    ui: &mut Ui,
    t: &Theme,
    id: &str,
    table: &DataTable,
    value: &mut String,
    width: f32,
) {
    let selected = table
        .columns
        .iter()
        .find(|column| column.key.as_str() == value.as_str())
        .map(|column| {
            if column.label == column.key {
                column.key.clone()
            } else {
                format!("{} ({})", column.label, column.key)
            }
        })
        .unwrap_or_else(|| {
            if value.trim().is_empty() {
                "Choose column".to_string()
            } else {
                value.clone()
            }
        });
    egui::ComboBox::from_id_salt(id)
        .selected_text(RichText::new(selected).size(11.0).color(t.text))
        .width(width)
        .show_ui(ui, |ui| {
            for column in &table.columns {
                let text = if column.label == column.key {
                    column.key.clone()
                } else {
                    format!("{}  ·  {}", column.label, column.key)
                };
                if ui
                    .selectable_label(value.as_str() == column.key.as_str(), RichText::new(text).size(11.0))
                    .clicked()
                {
                    *value = column.key.clone();
                }
            }
        });
}

// ---------------------------------------------------------------------------
// Small helpers
// ---------------------------------------------------------------------------

fn set_command(
    command: &mut Option<(String, Value)>,
    name: &str,
    args: Value,
) {
    if command.is_none() {
        *command = Some((name.to_string(), args));
    }
}

fn shorten(text: &str, max_chars: usize) -> String {
    let text = text.trim();
    let mut out: String = text.chars().take(max_chars).collect();
    if text.chars().count() > max_chars {
        out.push('…');
    }
    out
}
