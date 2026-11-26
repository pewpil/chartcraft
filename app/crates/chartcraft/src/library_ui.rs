//! Local board-library window.
//!
//! [`library_window`] scans a folder with
//! [`chartcraft_core::library::scan`], filters the cached index with
//! [`chartcraft_core::library::search`] and returns the path the user chose.
//! The window is read-only: opening the board, updating recents and replacing
//! the current document all belong to the main session.
//!
//! Call it once per frame while the library is open:
//!
//! ```ignore
//! if let Some(path) = crate::library_ui::library_window(
//!     ctx,
//!     &self.library_root,
//!     &mut self.library_open,
//! ) {
//!     self.open_path(path);
//! }
//! ```
//!
//! Search text, the browsable folder field, the cached board list and the
//! selected row live in egui's temporary data store. Closing and reopening the
//! window resets the search and returns to the root folder supplied by the
//! caller.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use egui::{
    pos2, vec2, Align, Align2, Color32, CornerRadius, CursorIcon, Layout, Margin, Rect, RichText,
    Sense, Stroke, StrokeKind, Ui,
};
use chartcraft_core::library::{self, BoardEntry};

use crate::icons::{self, Icon};
use crate::theme::{self, Theme, ThemeMode};
use crate::ui;

const WINDOW_WIDTH: f32 = 820.0;

#[derive(Clone, Debug, Default)]
struct LibraryUiState {
    query: String,
    folder: String,
    root: String,
    scanned_folder: String,
    entries: Vec<BoardEntry>,
    selected: Option<PathBuf>,
    was_open: bool,
    needs_scan: bool,
    error: Option<String>,
}

/// Show the local board library.
///
/// `root` is the folder used when the window opens and whenever it changes
/// while open. The folder field lets the user scan a different directory
/// without closing the window. The returned path is the board the user chose;
/// `None` means the window was closed or no choice was made yet.
pub fn library_window(ctx: &egui::Context, root: &Path, open: &mut bool) -> Option<PathBuf> {
    let state_id = egui::Id::new("chartcraft-library-window-state");
    if !*open {
        ctx.data_mut(|data| {
            data.get_temp_mut_or_default::<LibraryUiState>(state_id)
                .was_open = false;
        });
        return None;
    }

    let mut state = ctx.data_mut(|data| {
        data.get_temp_mut_or_default::<LibraryUiState>(state_id)
            .clone()
    });

    let t = palette(ctx);
    let root_key = root.to_string_lossy().into_owned();
    if !state.was_open {
        state.root = root_key.clone();
        state.folder = root_key.clone();
        state.query.clear();
        state.selected = None;
        state.needs_scan = true;
        state.was_open = true;
    } else if state.root != root_key {
        state.root = root_key.clone();
        state.folder = root_key;
        state.query.clear();
        state.selected = None;
        state.needs_scan = true;
    }
    if state.needs_scan {
        rescan(&mut state);
    }

    let mut close = false;
    let mut chosen: Option<PathBuf> = None;
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        close = true;
    }

    let screen = ctx.screen_rect();
    let width = WINDOW_WIDTH.min((screen.width() - 40.0).max(460.0));
    let list_height = (screen.height() - 480.0).clamp(160.0, 380.0);

    dim(ctx, &t, "chartcraft-library-dim");
    egui::Window::new("Board library")
        .title_bar(false)
        .resizable(false)
        .collapsible(false)
        .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
        .default_width(width)
        .min_width(width)
        .max_width(width)
        .frame(
            egui::Frame::new()
                .fill(t.panel)
                .stroke(Stroke::new(1.0_f32, t.border))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(Margin::same(16)),
        )
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 7.0);
            header(ui, &t, &mut close);
            folder_toolbar(ui, &t, &mut state);

            if let Some(error) = state.error.clone() {
                warning_note(ui, &t, &error);
            }

            search_toolbar(ui, &t, &mut state);

            // `search` returns owned entries, so the list can be drawn while
            // selection state is updated after each row.
            let visible = library::search(&state.entries, &state.query);
            if let Some(selected) = &state.selected {
                if !visible.iter().any(|entry| &entry.path == selected) {
                    state.selected = None;
                }
            }
            boards_section(
                ui,
                &t,
                &mut state,
                &visible,
                list_height,
                &mut chosen,
            );
            open_footer(ui, &t, &mut state, &mut chosen);
        });

    ctx.request_repaint_after(std::time::Duration::from_secs(30));

    if state.needs_scan {
        rescan(&mut state);
    }
    if close {
        chosen = None;
    }
    if close || chosen.is_some() {
        *open = false;
        state.was_open = false;
    } else {
        state.was_open = true;
    }

    ctx.data_mut(|data| {
        *data.get_temp_mut_or_default::<LibraryUiState>(state_id) = state;
    });

    chosen
}

// ---------------------------------------------------------------------------
// Scan and palette
// ---------------------------------------------------------------------------

fn palette(ctx: &egui::Context) -> Theme {
    let mode = if ctx.style().visuals.dark_mode {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    Theme::for_mode(mode)
}

fn rescan(state: &mut LibraryUiState) {
    state.needs_scan = false;
    let folder = state.folder.trim().to_string();
    state.folder = folder.clone();

    if folder.is_empty() {
        state.entries.clear();
        state.scanned_folder.clear();
        state.selected = None;
        state.error = Some("Choose a folder to scan.".into());
        return;
    }

    let path = Path::new(&folder);
    if !path.is_dir() {
        state.entries.clear();
        state.scanned_folder = folder.clone();
        state.selected = None;
        state.error = Some(format!("{folder} is not a folder."));
        return;
    }

    state.entries = library::scan(path);
    state.scanned_folder = folder;
    state.error = None;
    if let Some(selected) = &state.selected {
        if !state.entries.iter().any(|entry| &entry.path == selected) {
            state.selected = None;
        }
    }
}

// ---------------------------------------------------------------------------
// Window chrome
// ---------------------------------------------------------------------------

fn dim(ctx: &egui::Context, t: &Theme, id: &str) {
    let screen = ctx.screen_rect();
    ctx.layer_painter(egui::LayerId::new(
        egui::Order::Middle,
        egui::Id::new(id),
    ))
    .rect_filled(
        screen,
        CornerRadius::ZERO,
        Color32::from_black_alpha(if t.dark { 160 } else { 80 }),
    );
}

fn header(ui: &mut Ui, t: &Theme, close: &mut bool) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = vec2(2.0, 1.0);
            ui.label(
                RichText::new("Board library")
                    .font(theme::semibold(18.0))
                    .color(t.text),
            );
            ui.label(
                RichText::new("Search every .chartcraft board in a local folder.")
                    .size(11.0)
                    .color(t.text_dim),
            );
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui::close_button(ui, t) {
                *close = true;
            }
            ui::small_pill(ui, t, "LOCAL", t.success);
        });
    });
    ui.add_space(2.0);
    divider(ui, t);
    ui.add_space(2.0);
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

fn card<R>(ui: &mut Ui, t: &Theme, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(t.panel_alt)
        .stroke(Stroke::new(1.0_f32, t.border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, add)
        .inner
}

fn section_header(ui: &mut Ui, t: &Theme, title: &str) {
    ui::sidebar_section(ui, t, title);
    ui.add_space(1.0);
}

// ---------------------------------------------------------------------------
// Folder and search
// ---------------------------------------------------------------------------

fn folder_toolbar(ui: &mut Ui, t: &Theme, state: &mut LibraryUiState) {
    card(ui, t, |ui| {
        ui.horizontal(|ui| {
            let (icon_rect, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
            icons::paint_icon(ui.painter(), icon_rect, Icon::Folder, t.text_dim, 1.3);

            let scan_width = 76.0;
            let field_width = (ui.available_width() - scan_width - 8.0).max(180.0);
            let response = ui.add_sized(
                [field_width, 30.0],
                egui::TextEdit::singleline(&mut state.folder)
                    .hint_text("Folder containing .chartcraft boards")
                    .text_color(t.text),
            );
            let enter = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let clicked = ui::secondary_button(ui, t, "Scan").clicked();
            if enter || clicked {
                state.needs_scan = true;
            }
        });

        if state.needs_scan {
            ui.label(RichText::new("Scanning this folder…").size(9.5).color(t.text_faint));
        } else if state.folder.trim() != state.scanned_folder.as_str() {
            ui.label(
                RichText::new("Folder changed — press Scan to index it.")
                    .size(9.5)
                    .color(t.text_faint),
            );
        } else if state.error.is_none() {
            ui.label(
                RichText::new(format!(
                    "{} board{} indexed",
                    state.entries.len(),
                    plural(state.entries.len())
                ))
                .size(9.5)
                .color(t.text_faint),
            );
        }
    });
    ui.add_space(2.0);
}

fn search_toolbar(ui: &mut Ui, t: &Theme, state: &mut LibraryUiState) {
    ui.horizontal(|ui| {
        let clear_width = if state.query.is_empty() { 0.0 } else { 34.0 };
        let width = (ui.available_width() - clear_width - 10.0).max(180.0);
        search_field(ui, t, &mut state.query, width);
        if !state.query.is_empty()
            && ui::icon_button_sized(
                ui,
                t,
                Icon::Close,
                "Clear search",
                None,
                false,
                true,
                24.0,
                1.3,
            )
            .clicked()
        {
            state.query.clear();
        }
    });
}

fn search_field(ui: &mut Ui, t: &Theme, value: &mut String, width: f32) -> egui::Response {
    egui::Frame::new()
        .fill(t.panel)
        .stroke(Stroke::new(1.0_f32, t.border))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(8, 4))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (icon_rect, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                icons::paint_icon(ui.painter(), icon_rect, Icon::Search, t.text_faint, 1.25);
                ui.add_sized(
                    [(width - 30.0).max(80.0), 22.0],
                    egui::TextEdit::singleline(value)
                        .frame(false)
                        .hint_text("Search by title, description or path")
                        .font(theme::body(11.5))
                        .text_color(t.text)
                        .desired_width(f32::INFINITY),
                )
            })
            .inner
        })
        .inner
}

fn warning_note(ui: &mut Ui, t: &Theme, text: &str) {
    egui::Frame::new()
        .fill(t.warning.gamma_multiply(0.10))
        .stroke(Stroke::new(1.0_f32, t.warning.gamma_multiply(0.35)))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(8, 6))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (icon_rect, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                icons::paint_icon(ui.painter(), icon_rect, Icon::Warning, t.warning, 1.3);
                ui.label(RichText::new(text).size(10.5).color(t.warning));
            });
        });
}

// ---------------------------------------------------------------------------
// Board list
// ---------------------------------------------------------------------------

fn boards_section(
    ui: &mut Ui,
    t: &Theme,
    state: &mut LibraryUiState,
    visible: &[BoardEntry],
    list_height: f32,
    chosen: &mut Option<PathBuf>,
) {
    ui.horizontal(|ui| {
        section_header(ui, t, "BOARDS");
        let count = if state.query.trim().is_empty() {
            format!(
                "{} board{}",
                state.entries.len(),
                plural(state.entries.len())
            )
        } else {
            format!("{} of {} boards", visible.len(), state.entries.len())
        };
        ui.label(RichText::new(count).size(9.5).color(t.text_faint));
    });

    card(ui, t, |ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 2.0);
        if state.error.is_some() {
            empty_state(
                ui,
                t,
                Icon::Warning,
                "No folder indexed",
                "Fix the folder above and press Scan.",
            );
        } else if state.entries.is_empty() {
            empty_state(
                ui,
                t,
                Icon::Folder,
                "No boards found",
                "Save a .chartcraft board in this folder, or scan another folder.",
            );
        } else if visible.is_empty() {
            empty_state(
                ui,
                t,
                Icon::Search,
                "No matches",
                "Try a different title, description or path.",
            );
        } else {
            let mut clicked: Option<PathBuf> = None;
            let mut opened: Option<PathBuf> = None;
            egui::ScrollArea::vertical()
                .id_salt("library-boards-scroll")
                .max_height(list_height)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    for entry in visible {
                        let selected = state.selected.as_ref() == Some(&entry.path);
                        let response = board_row(ui, t, entry, selected);
                        if response.double_clicked() {
                            opened = Some(entry.path.clone());
                        } else if response.clicked() {
                            clicked = Some(entry.path.clone());
                        }
                    }
                });
            if let Some(path) = opened {
                state.selected = Some(path.clone());
                *chosen = Some(path);
            } else if let Some(path) = clicked {
                state.selected = Some(path);
            }
        }
    });
}

fn board_row(ui: &mut Ui, t: &Theme, entry: &BoardEntry, selected: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 64.0), Sense::click());
    if selected {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(7), t.accent_soft);
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(7),
            Stroke::new(1.0_f32, t.accent.gamma_multiply(0.45)),
            StrokeKind::Inside,
        );
    } else if response.hovered() {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(7), t.hover);
    }

    let icon_rect = Rect::from_min_size(pos2(rect.left() + 12.0, rect.top() + 22.0), vec2(20.0, 20.0));
    icons::paint_icon(
        ui.painter(),
        icon_rect,
        Icon::Page,
        if selected { t.accent } else { t.text_dim },
        1.35,
    );

    let left = rect.left() + 42.0;
    ui.painter().text(
        pos2(left, rect.top() + 14.0),
        Align2::LEFT_CENTER,
        shorten(&entry.title, 54),
        theme::medium(12.5),
        if selected { t.accent_text } else { t.text },
    );
    ui.painter().text(
        pos2(left, rect.top() + 31.0),
        Align2::LEFT_CENTER,
        shorten(&entry.path.to_string_lossy(), 64),
        theme::body(9.5),
        t.text_faint,
    );
    if !entry.description.trim().is_empty() {
        ui.painter().text(
            pos2(left, rect.top() + 48.0),
            Align2::LEFT_CENTER,
            shorten(&entry.description, 58),
            theme::body(9.0),
            t.text_dim,
        );
    }

    let pages = entry.page_count;
    let nodes = entry.node_count;
    ui.painter().text(
        pos2(rect.right() - 12.0, rect.top() + 14.0),
        Align2::RIGHT_CENTER,
        relative_time_ms(entry.modified_ms),
        theme::body(9.5),
        t.text_faint,
    );
    ui.painter().text(
        pos2(rect.right() - 12.0, rect.top() + 31.0),
        Align2::RIGHT_CENTER,
        format!(
            "{} page{} · {} node{}",
            pages,
            plural(pages),
            nodes,
            plural(nodes)
        ),
        theme::body(9.0),
        t.text_faint,
    );

    response
        .on_hover_ui(|ui| {
            ui.set_max_width(520.0);
            ui.label(
                RichText::new(entry.title.trim())
                    .font(theme::semibold(12.0))
                    .color(t.text),
            );
            if !entry.description.trim().is_empty() {
                ui.label(
                    RichText::new(entry.description.trim())
                        .size(10.5)
                        .color(t.text_dim),
                );
            }
            ui.label(
                RichText::new(entry.path.display().to_string())
                    .size(9.5)
                    .monospace()
                    .color(t.text_faint),
            );
        })
        .on_hover_cursor(CursorIcon::PointingHand)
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

// ---------------------------------------------------------------------------
// Open
// ---------------------------------------------------------------------------

fn open_footer(
    ui: &mut Ui,
    t: &Theme,
    state: &mut LibraryUiState,
    chosen: &mut Option<PathBuf>,
) {
    ui.add_space(2.0);
    divider(ui, t);
    ui.add_space(2.0);

    let selected = state
        .selected
        .as_ref()
        .and_then(|path| library::find_by_path(&state.entries, path).cloned());

    ui.horizontal(|ui| {
        match &selected {
            Some(entry) => {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing = vec2(2.0, 1.0);
                    ui.label(
                        RichText::new(shorten(&entry.title, 44))
                            .font(theme::medium(12.0))
                            .color(t.text),
                    );
                    ui.label(
                        RichText::new(entry.path.display().to_string())
                            .size(9.5)
                            .color(t.text_faint),
                    );
                });
            }
            None => {
                ui.label(
                    RichText::new("Select a board to open it in the workspace.")
                        .size(11.0)
                        .color(t.text_dim),
                );
            }
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let response = action_button(ui, t, "Open board", selected.is_some());
            if response.clicked() {
                if let Some(entry) = &selected {
                    *chosen = Some(entry.path.clone());
                }
            }
        });
    });
}

// ---------------------------------------------------------------------------
// Small helpers
// ---------------------------------------------------------------------------

fn action_button(ui: &mut Ui, t: &Theme, label: &str, enabled: bool) -> egui::Response {
    if enabled {
        ui::primary_button(ui, t, label)
    } else {
        let button = egui::Button::new(RichText::new(label).size(13.0).color(t.text_faint))
            .fill(t.panel_alt)
            .stroke(Stroke::new(1.0_f32, t.border))
            .corner_radius(CornerRadius::same(6))
            .min_size(vec2(0.0, 32.0));
        ui.add_enabled(false, button)
    }
}

fn plural(n: usize) -> &'static str {
    if n == 1 {
        ""
    } else {
        "s"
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

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis().min(u64::MAX as u128) as u64)
        .unwrap_or(0)
}

fn relative_time_ms(modified_ms: u64) -> String {
    if modified_ms == 0 {
        return "unknown time".into();
    }
    let seconds = now_ms().saturating_sub(modified_ms) / 1_000;
    if seconds < 45 {
        "just now".into()
    } else if seconds < 3_600 {
        format!("{} min ago", (seconds / 60).max(1))
    } else if seconds < 86_400 {
        format!("{} hr ago", seconds / 3_600)
    } else if seconds < 86_400 * 7 {
        let days = seconds / 86_400;
        format!("{days} day{} ago", plural(days as usize))
    } else if seconds < 86_400 * 30 {
        let weeks = seconds / (86_400 * 7);
        format!("{weeks} week{} ago", plural(weeks as usize))
    } else if seconds < 86_400 * 365 {
        let months = seconds / (86_400 * 30);
        format!("{months} month{} ago", plural(months as usize))
    } else {
        let years = seconds / (86_400 * 365);
        format!("{years} yr ago")
    }
}
