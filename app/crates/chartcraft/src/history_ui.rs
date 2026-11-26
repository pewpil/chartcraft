//! Local version-history window.
//!
//! The window itself is read-only: it lists snapshots from the core history
//! module and returns the user's intent as a [`HistoryAction`]. The editor
//! performs the actual save, restore or prune, which keeps document ownership
//! in one place and lets the caller mark the board dirty or push an undo entry.
//!
//! Call [`history_window`] once per frame while the window is open:
//!
//! ```ignore
//! if let Some(action) = crate::history_ui::history_window(
//!     ctx,
//!     &self.doc,
//!     self.path.as_deref(),
//!     &self.history_dir,
//!     &mut self.history_open,
//! ) {
//!     match action {
//!         HistoryAction::SaveSnapshot { label } => { /* history::save_snapshot */ }
//!         HistoryAction::Restore { id } => { /* load, replace doc, mark dirty */ }
//!         HistoryAction::Prune { keep } => { /* history::prune */ }
//!     }
//! }
//! ```
//!
//! Form state (the label, selected snapshot, cached list and prune count) lives
//! in egui's temporary data store, so the caller only owns the open flag and
//! the board document. The snapshot list is refreshed when the window opens,
//! when the history directory changes, and after save/prune actions.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use egui::{
    pos2, vec2, Align, Align2, Color32, CornerRadius, CursorIcon, Layout, Margin, Rect, RichText,
    Sense, Stroke, StrokeKind, Ui,
};
use chartcraft_core::history::{self, HistoryEntry};
use chartcraft_core::model::Document;

use crate::icons::{self, Icon};
use crate::theme::{self, Theme, ThemeMode};
use crate::ui;

const WINDOW_WIDTH: f32 = 760.0;

/// What the user asked the history window to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HistoryAction {
    /// Save the current document with a user-supplied label.
    SaveSnapshot { label: String },
    /// Restore the snapshot with this [`HistoryEntry::id`].
    Restore { id: String },
    /// Keep only the newest `keep` snapshots.
    Prune { keep: usize },
}

#[derive(Clone, Debug)]
struct HistoryUiState {
    label: String,
    keep: usize,
    selected: Option<String>,
    entries: Vec<HistoryEntry>,
    dir: String,
    was_open: bool,
    needs_refresh: bool,
}

impl Default for HistoryUiState {
    fn default() -> Self {
        Self {
            label: "Manual save".into(),
            keep: 20,
            selected: None,
            entries: Vec::new(),
            dir: String::new(),
            was_open: false,
            needs_refresh: false,
        }
    }
}

/// Show the version-history window.
///
/// * `doc` is only read to show the current board title and size.
/// * `board_path` personalises the subtitle; `None` means an unsaved board.
/// * `history_dir` is the directory containing this board's snapshots.
/// * `open` is cleared by the close button or Escape.
///
/// Returns `None` while the window is closed or when it is simply being
/// inspected. Restoring is never performed here: the caller receives
/// [`HistoryAction::Restore`] and decides how to replace the document.
pub fn history_window(
    ctx: &egui::Context,
    doc: &Document,
    board_path: Option<&Path>,
    history_dir: &Path,
    open: &mut bool,
) -> Option<HistoryAction> {
    let state_id = egui::Id::new("chartcraft-history-window-state");
    if !*open {
        ctx.data_mut(|data| {
            data.get_temp_mut_or_default::<HistoryUiState>(state_id)
                .was_open = false;
        });
        return None;
    }

    let mut state = ctx.data_mut(|data| {
        data.get_temp_mut_or_default::<HistoryUiState>(state_id)
            .clone()
    });

    let t = palette(ctx);
    let dir_key = history_dir.to_string_lossy().into_owned();
    let just_opened = !state.was_open;
    state.was_open = true;
    if just_opened || state.dir != dir_key {
        state.dir = dir_key;
        state.selected = None;
        state.needs_refresh = true;
    }
    if state.needs_refresh {
        state.entries = history::list_snapshots(history_dir);
        state.needs_refresh = false;
        if let Some(selected) = state.selected.as_deref() {
            if !state.entries.iter().any(|entry| entry.id == selected) {
                state.selected = None;
            }
        }
    }

    let mut close = false;
    let mut action: Option<HistoryAction> = None;
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        close = true;
    }

    let screen = ctx.screen_rect();
    let width = WINDOW_WIDTH.min((screen.width() - 40.0).max(420.0));
    let list_height = (screen.height() - 460.0).clamp(150.0, 330.0);

    dim(ctx, &t, "chartcraft-history-dim");
    egui::Window::new("Version history")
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
            header(ui, &t, board_path, &mut close);
            save_section(ui, &t, doc, &mut state, &mut action);
            snapshots_section(ui, &t, &mut state, list_height, &mut action);
            restore_footer(ui, &t, &mut state, &mut action);
            prune_footer(ui, &t, &mut state, &mut action);
        });

    ctx.request_repaint_after(std::time::Duration::from_secs(30));

    if close {
        *open = false;
        state.was_open = false;
    } else {
        state.was_open = true;
    }
    if matches!(
        action,
        Some(HistoryAction::SaveSnapshot { .. } | HistoryAction::Prune { .. })
    ) {
        state.needs_refresh = true;
    }

    ctx.data_mut(|data| {
        *data.get_temp_mut_or_default::<HistoryUiState>(state_id) = state;
    });

    if close {
        None
    } else {
        action
    }
}

// ---------------------------------------------------------------------------
// Window chrome
// ---------------------------------------------------------------------------

fn palette(ctx: &egui::Context) -> Theme {
    let mode = if ctx.style().visuals.dark_mode {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    Theme::for_mode(mode)
}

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

fn header(ui: &mut Ui, t: &Theme, board_path: Option<&Path>, close: &mut bool) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = vec2(2.0, 1.0);
            ui.label(
                RichText::new("Version history")
                    .font(theme::semibold(18.0))
                    .color(t.text),
            );
            let board_name = board_path
                .and_then(|path| path.file_name())
                .map(|name| name.to_string_lossy().into_owned());
            let subtitle = match &board_name {
                Some(name) => format!("Local snapshots for {name}"),
                None => "Local snapshots for this unsaved board".to_string(),
            };
            let response = ui.label(RichText::new(subtitle).size(11.0).color(t.text_dim));
            if let Some(path) = board_path {
                let _ = response.on_hover_text(path.display().to_string());
            }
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
// Save
// ---------------------------------------------------------------------------

fn save_section(
    ui: &mut Ui,
    t: &Theme,
    doc: &Document,
    state: &mut HistoryUiState,
    action: &mut Option<HistoryAction>,
) {
    section_header(ui, t, "SAVE A SNAPSHOT");
    card(ui, t, |ui| {
        let title = if doc.title.trim().is_empty() {
            "Untitled board".to_string()
        } else {
            doc.title.clone()
        };
        let pages = doc.pages.len();
        let nodes: usize = doc.pages.iter().map(|page| page.nodes.len()).sum();
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = vec2(2.0, 1.0);
                ui.label(
                    RichText::new(title)
                        .font(theme::semibold(13.0))
                        .color(t.text),
                );
                ui.label(
                    RichText::new(format!(
                        "{} page{} · {} node{} · snapshots stay on this device",
                        pages,
                        plural(pages),
                        nodes,
                        plural(nodes)
                    ))
                    .size(10.0)
                    .color(t.text_faint),
                );
            });
        });
        ui.add_space(4.0);
        ui.label(
            RichText::new("SNAPSHOT LABEL")
                .size(9.5)
                .color(t.text_faint)
                .family(egui::FontFamily::Name(theme::FAMILY_SEMIBOLD.into())),
        );
        ui.horizontal(|ui| {
            let button_width = 132.0;
            let field_width = (ui.available_width() - button_width - 8.0).max(140.0);
            let response = ui.add_sized(
                [field_width, 32.0],
                egui::TextEdit::singleline(&mut state.label)
                    .hint_text("What changed? (optional)")
                    .text_color(t.text),
            );
            let enter = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let clicked = ui::primary_button(ui, t, "Save snapshot").clicked();
            if enter || clicked {
                *action = Some(HistoryAction::SaveSnapshot {
                    label: state.label.trim().to_string(),
                });
            }
        });
    });
    ui.add_space(4.0);
}

// ---------------------------------------------------------------------------
// Snapshot list
// ---------------------------------------------------------------------------

fn snapshots_section(
    ui: &mut Ui,
    t: &Theme,
    state: &mut HistoryUiState,
    list_height: f32,
    action: &mut Option<HistoryAction>,
) {
    ui.horizontal(|ui| {
        section_header(ui, t, "SNAPSHOTS");
        ui.label(
            RichText::new(format!("{}", state.entries.len()))
                .size(9.5)
                .color(t.text_faint),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui::icon_button_sized(
                ui,
                t,
                Icon::Refresh,
                "Refresh snapshots",
                None,
                false,
                true,
                26.0,
                1.3,
            )
            .clicked()
            {
                state.needs_refresh = true;
            }
        });
    });

    card(ui, t, |ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 2.0);
        if state.entries.is_empty() {
            empty_state(
                ui,
                t,
                Icon::Save,
                "No snapshots yet",
                "Save a snapshot to keep a restore point for this board.",
            );
        } else {
            let mut clicked: Option<String> = None;
            let mut restored: Option<String> = None;
            egui::ScrollArea::vertical()
                .id_salt("history-snapshots-scroll")
                .max_height(list_height)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    for entry in &state.entries {
                        let selected = state.selected.as_deref() == Some(entry.id.as_str());
                        let response = snapshot_row(ui, t, entry, selected);
                        if response.double_clicked() {
                            restored = Some(entry.id.clone());
                        } else if response.clicked() {
                            clicked = Some(entry.id.clone());
                        }
                    }
                });
            if let Some(id) = restored {
                state.selected = Some(id.clone());
                *action = Some(HistoryAction::Restore { id });
            } else if let Some(id) = clicked {
                state.selected = Some(id);
            }
        }
    });
}

fn snapshot_row(ui: &mut Ui, t: &Theme, entry: &HistoryEntry, selected: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::click());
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

    let icon_rect = Rect::from_min_size(pos2(rect.left() + 12.0, rect.top() + 18.0), vec2(20.0, 20.0));
    icons::paint_icon(
        ui.painter(),
        icon_rect,
        Icon::Save,
        if selected { t.accent } else { t.text_dim },
        1.35,
    );

    let left = rect.left() + 42.0;
    let label = if entry.label.trim().is_empty() {
        "Snapshot"
    } else {
        entry.label.trim()
    };
    let title = if entry.title.trim().is_empty() {
        "Untitled board"
    } else {
        entry.title.trim()
    };
    ui.painter().text(
        pos2(left, rect.top() + 17.0),
        Align2::LEFT_CENTER,
        shorten(label, 42),
        theme::medium(12.5),
        if selected { t.accent_text } else { t.text },
    );
    ui.painter().text(
        pos2(left, rect.top() + 34.0),
        Align2::LEFT_CENTER,
        shorten(title, 52),
        theme::body(10.0),
        t.text_dim,
    );

    let file_name = entry
        .path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "snapshot".to_string());
    ui.painter().text(
        pos2(rect.right() - 12.0, rect.top() + 17.0),
        Align2::RIGHT_CENTER,
        relative_time_ms(entry.saved_at_ms),
        theme::body(9.5),
        t.text_faint,
    );
    ui.painter().text(
        pos2(rect.right() - 12.0, rect.top() + 34.0),
        Align2::RIGHT_CENTER,
        shorten(&file_name, 30),
        theme::body(9.0),
        t.text_faint,
    );

    response
        .on_hover_ui(|ui| {
            ui.set_max_width(460.0);
            ui.label(
                RichText::new(label)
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
// Restore and prune
// ---------------------------------------------------------------------------

fn restore_footer(
    ui: &mut Ui,
    t: &Theme,
    state: &mut HistoryUiState,
    action: &mut Option<HistoryAction>,
) {
    ui.add_space(2.0);
    divider(ui, t);
    ui.add_space(2.0);

    let selected = state
        .selected
        .as_deref()
        .and_then(|id| state.entries.iter().find(|entry| entry.id == id).cloned());

    ui.horizontal(|ui| {
        match &selected {
            Some(entry) => {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing = vec2(2.0, 1.0);
                    ui.label(
                        RichText::new(format!("Selected: {}", shorten(&entry.label, 34)))
                            .size(11.0)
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
                    RichText::new("Select a snapshot to restore it over this board.")
                        .size(11.0)
                        .color(t.text_dim),
                );
            }
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let response = action_button(ui, t, "Restore selected", selected.is_some());
            if response.clicked() {
                if let Some(entry) = &selected {
                    *action = Some(HistoryAction::Restore {
                        id: entry.id.clone(),
                    });
                }
            }
        });
    });
}

fn prune_footer(
    ui: &mut Ui,
    t: &Theme,
    state: &mut HistoryUiState,
    action: &mut Option<HistoryAction>,
) {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new("Keep newest").size(10.5).color(t.text_dim));
        ui.add(
            egui::DragValue::new(&mut state.keep)
                .range(0..=9999)
                .speed(0.2),
        );
        ui.label(
            RichText::new(format!(
                "of {} snapshot{}",
                state.entries.len(),
                plural(state.entries.len())
            ))
            .size(10.5)
            .color(t.text_faint),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let enabled = state.entries.len() > state.keep;
            let response = ui
                .add_enabled_ui(enabled, |ui| ui::secondary_button(ui, t, "Prune older"))
                .inner;
            if response.clicked() {
                *action = Some(HistoryAction::Prune { keep: state.keep });
            }
        });
    });
    ui.label(
        RichText::new("Pruning permanently removes old snapshots from this device.")
            .size(9.5)
            .color(t.text_faint),
    );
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

fn relative_time_ms(saved_at_ms: u64) -> String {
    if saved_at_ms == 0 {
        return "unknown time".into();
    }
    let seconds = now_ms().saturating_sub(saved_at_ms) / 1_000;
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
