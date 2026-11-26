//! Floating facilitator window: countdown timer, dot votes, polls and board
//! lock.
//!
//! The window is deliberately self-contained: call [`facilitation_window`] from
//! the editor once per frame while it is open. Transient form state (the poll
//! draft) lives in egui's temporary data store, so the main app only needs to
//! keep an `open` flag plus the persisted
//! [`chartcraft_core::facilitation::FacilitationState`].
//!
//! ```ignore
//! let t = self.theme();
//! crate::facilitation_ui::facilitation_window(
//!     ctx,
//!     &t,
//!     &mut self.doc.facilitation,
//!     &self.selection,
//!     &mut self.facilitation_open,
//! );
//! ```

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use egui::{
    pos2, vec2, Align, Align2, Color32, CornerRadius, FontId, Layout, Rect, RichText, Sense, Stroke,
    StrokeKind, Ui, WidgetInfo, WidgetType,
};
use chartcraft_core::facilitation::{FacilitationState, Poll, PollOption};

use crate::icons::{self, Icon};
use crate::theme::{self, Theme};
use crate::ui;

const WINDOW_WIDTH: f32 = 372.0;
const POLL_OPTION_MIN: usize = 2;
const POLL_OPTION_MAX: usize = 6;

/// Show the floating facilitator window.
///
/// * `theme` is the app's current [`Theme`] (from `ChartCraftApp::theme()`).
/// * `state` is the persisted facilitation state, usually
///   `&mut self.doc.facilitation`.
/// * `selected` is the current object selection (`&self.selection`); only the
///   ids are needed for dot voting.
/// * `open` controls visibility and is set to `false` by the header close
///   button.
///
/// The window requests a repaint while the timer is running so the countdown
/// advances even when the pointer is idle.
pub fn facilitation_window(
    ctx: &egui::Context,
    theme: &Theme,
    state: &mut FacilitationState,
    selected: &[String],
    open: &mut bool,
) {
    if !*open {
        return;
    }

    let t = *theme;
    let now = now_ms();
    let draft_id = egui::Id::new("chartcraft-facilitation-poll-draft");
    let mut draft =
        ctx.data_mut(|data| data.get_temp_mut_or_default::<PollDraft>(draft_id).clone());
    let mut close = false;

    egui::Window::new("Facilitator")
        .title_bar(false)
        .resizable(false)
        .collapsible(false)
        .default_width(WINDOW_WIDTH)
        .min_width(WINDOW_WIDTH)
        .max_width(WINDOW_WIDTH)
        .default_pos(pos2(
            ctx.screen_rect().right() - (WINDOW_WIDTH + 24.0),
            92.0,
        ))
        .frame(
            egui::Frame::new()
                .fill(t.panel)
                .stroke(Stroke::new(1.0_f32, t.border))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(egui::Margin::same(14)),
        )
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 7.0);
            close = window_header(ui, &t, state);

            let max_height = (ctx.screen_rect().height() - 220.0).max(280.0);
            egui::ScrollArea::vertical()
                .id_salt("facilitator-window-scroll")
                .max_height(max_height)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    timer_section(ui, &t, state, now);
                    ui.add_space(6.0);
                    votes_section(ui, &t, state, selected);
                    ui.add_space(6.0);
                    poll_section(ui, &t, state, &mut draft, now);
                    ui.add_space(6.0);
                    lock_section(ui, &t, state);
                });
        });

    ctx.data_mut(|data| {
        *data.get_temp_mut_or_default::<PollDraft>(draft_id) = draft;
    });

    if state.timer.running && !state.timer.is_finished(now) {
        ctx.request_repaint_after(Duration::from_millis(250));
    }
    if close {
        *open = false;
    }
}

/// Milliseconds since the Unix epoch, matching the core timer API.
fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// Local UI state
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct PollDraft {
    question: String,
    options: Vec<String>,
    error: Option<String>,
}

impl Default for PollDraft {
    fn default() -> Self {
        Self {
            question: String::new(),
            options: vec![String::new(); POLL_OPTION_MIN],
            error: None,
        }
    }
}

impl PollDraft {
    fn reset(&mut self) {
        self.question.clear();
        self.options.clear();
        self.options.resize(POLL_OPTION_MIN, String::new());
        self.error = None;
    }
}

fn create_poll_from_draft(state: &mut FacilitationState, draft: &mut PollDraft, now: u64) {
    let question = draft.question.trim();
    if question.is_empty() {
        draft.error = Some("Add a question first.".into());
        return;
    }
    let labels: Vec<String> = draft
        .options
        .iter()
        .map(|label| label.trim().to_string())
        .filter(|label| !label.is_empty())
        .collect();
    if !(POLL_OPTION_MIN..=POLL_OPTION_MAX).contains(&labels.len()) {
        draft.error = Some("Add at least two options.".into());
        return;
    }

    // The document's id allocator is not available here, so use a timestamped
    // poll id with deterministic option suffixes.
    let poll_id = format!("poll-{now}");
    let options: Vec<(String, String)> = labels
        .into_iter()
        .enumerate()
        .map(|(index, label)| (format!("{poll_id}-o{}", index + 1), label))
        .collect();
    state.create_poll(poll_id, question, options);
    draft.reset();
}

// ---------------------------------------------------------------------------
// Window chrome
// ---------------------------------------------------------------------------

fn window_header(ui: &mut Ui, t: &Theme, state: &FacilitationState) -> bool {
    let mut close = false;
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = vec2(2.0, 1.0);
            ui.label(
                RichText::new("Facilitator")
                    .font(theme::semibold(17.0))
                    .color(t.text),
            );
            ui.label(
                RichText::new("Run a focused session, right on the board.")
                    .size(10.5)
                    .color(t.text_dim),
            );
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui::close_button(ui, t) {
                close = true;
            }
            if state.timer.running {
                ui::small_pill(ui, t, "LIVE", t.success);
            }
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

fn card<R>(ui: &mut Ui, t: &Theme, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(t.panel_alt)
        .stroke(Stroke::new(1.0_f32, t.border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(10, 9))
        .show(ui, add)
        .inner
}

fn section_header(ui: &mut Ui, t: &Theme, title: &str) {
    ui::sidebar_section(ui, t, title);
    ui.add_space(2.0);
}

fn text_input(
    ui: &mut Ui,
    t: &Theme,
    value: &mut String,
    hint: &str,
    width: f32,
    font: FontId,
) -> egui::Response {
    egui::Frame::new()
        .fill(t.panel)
        .stroke(Stroke::new(1.0_f32, t.border))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(8, 4))
        .show(ui, |ui| {
            ui.add_sized(
                vec2(width, 22.0),
                egui::TextEdit::singleline(value)
                    .frame(false)
                    .hint_text(hint)
                    .font(font)
                    .text_color(t.text)
                    .desired_width(f32::INFINITY),
            )
        })
        .inner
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

fn warning_note(ui: &mut Ui, t: &Theme, text: &str) {
    egui::Frame::new()
        .fill(t.warning.gamma_multiply(0.10))
        .stroke(Stroke::new(1.0_f32, t.warning.gamma_multiply(0.35)))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(8, 6))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (icon_rect, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                icons::paint_icon(ui.painter(), icon_rect, Icon::Warning, t.warning, 1.3);
                ui.label(RichText::new(text).size(10.5).color(t.warning));
            });
        });
}

fn shorten(text: &str, max_chars: usize) -> String {
    let mut out: String = text.chars().take(max_chars).collect();
    if text.chars().count() > max_chars {
        out.push('…');
    }
    out
}

// ---------------------------------------------------------------------------
// Timer
// ---------------------------------------------------------------------------

fn timer_section(ui: &mut Ui, t: &Theme, state: &mut FacilitationState, now: u64) {
    section_header(ui, t, "TIMER");
    card(ui, t, |ui| {
        let running = state.timer.running;
        let remaining = state.timer.remaining(now);
        let finished = remaining == 0;
        let status = if finished {
            "Finished"
        } else if running {
            "Running"
        } else if remaining < state.timer.duration_secs {
            "Paused"
        } else {
            "Ready"
        };
        let time_color = if finished {
            t.warning
        } else if running {
            t.accent
        } else {
            t.text
        };

        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = vec2(2.0, 0.0);
                ui.label(
                    RichText::new(state.timer.formatted(now))
                        .font(theme::semibold(32.0))
                        .color(time_color),
                );
                ui.label(RichText::new(status).size(10.5).color(t.text_faint));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let label = if running && !finished {
                    "Pause"
                } else if finished {
                    "Restart"
                } else if remaining < state.timer.duration_secs {
                    "Resume"
                } else {
                    "Start"
                };
                if ui::primary_button(ui, t, label).clicked() {
                    if running && !finished {
                        state.pause_timer(now);
                    } else {
                        state.start_timer(now);
                    }
                }
                if ui::secondary_button(ui, t, "Reset").clicked() {
                    state.reset_timer();
                }
            });
        });

        ui.add_space(6.0);
        let fraction = if state.timer.duration_secs == 0 {
            1.0
        } else {
            1.0 - remaining as f32 / state.timer.duration_secs as f32
        };
        progress_track(
            ui,
            t,
            fraction,
            if finished { t.warning } else { t.accent },
        );
        ui.add_space(6.0);

        let presets = [60u64, 300, 600, 900];
        let current = presets
            .iter()
            .position(|secs| *secs == state.timer.duration_secs)
            .unwrap_or(usize::MAX);
        let chosen = ui::segmented(
            ui,
            t,
            ["1 min", "5 min", "10 min", "15 min"],
            current,
        );
        if chosen < presets.len() && chosen != current {
            state.timer.set_duration(presets[chosen]);
        }
    });
}

fn progress_track(ui: &mut Ui, t: &Theme, fraction: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 5.0), Sense::hover());
    let radius = CornerRadius::same(3);
    ui.painter()
        .rect_filled(rect, radius, t.border.gamma_multiply(0.65));
    let fraction = fraction.clamp(0.0, 1.0);
    if fraction > 0.0 {
        let fill = Rect::from_min_size(rect.min, vec2(rect.width() * fraction, rect.height()));
        ui.painter().rect_filled(fill, radius, color);
    }
}

// ---------------------------------------------------------------------------
// Dot voting
// ---------------------------------------------------------------------------

fn votes_section(ui: &mut Ui, t: &Theme, state: &mut FacilitationState, selected: &[String]) {
    section_header(ui, t, "DOT VOTING");
    card(ui, t, |ui| {
        if selected.is_empty() {
            empty_state(
                ui,
                t,
                Icon::Sticky,
                "Nothing selected",
                "Select one or more shapes or sticky notes on the canvas to vote on them.",
            );
            return;
        }

        let total = state.votes.total();
        let mut add_vote: Option<String> = None;
        let mut remove_vote: Option<String> = None;

        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "{} vote{}",
                    total,
                    if total == 1 { "" } else { "s" }
                ))
                .size(11.0)
                .color(t.text_dim),
            );
            if let Some((id, count)) = state.votes.leader() {
                ui.label(
                    RichText::new(format!("· Leading {} ({count})", short_id(&id)))
                        .size(11.0)
                        .color(t.text_faint),
                );
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if total > 0 {
                    let clear =
                        egui::Button::new(RichText::new("Clear votes").size(10.5).color(t.accent))
                            .frame(false);
                    if ui.add(clear).on_hover_text("Remove every dot vote").clicked() {
                        state.clear_votes();
                    }
                }
            });
        });
        ui.add_space(3.0);

        egui::ScrollArea::vertical()
            .id_salt("facilitator-votes-scroll")
            .max_height(132.0)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                for id in selected {
                    let count = state.votes.count(id);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("#{}", short_id(id)))
                                .font(theme::medium(11.5))
                                .color(t.text),
                        );
                        ui::small_pill(
                            ui,
                            t,
                            &count.to_string(),
                            if count > 0 { t.accent } else { t.text_faint },
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing = vec2(2.0, 0.0);
                            if ui::icon_button_sized(
                                ui,
                                t,
                                Icon::Plus,
                                "Add a vote",
                                None,
                                false,
                                true,
                                22.0,
                                1.3,
                            )
                            .clicked()
                            {
                                add_vote = Some(id.clone());
                            }
                            if ui::icon_button_sized(
                                ui,
                                t,
                                Icon::Minus,
                                "Remove a vote",
                                None,
                                false,
                                count > 0,
                                22.0,
                                1.3,
                            )
                            .clicked()
                            {
                                remove_vote = Some(id.clone());
                            }
                        });
                    });
                }
            });

        if let Some(id) = add_vote {
            state.cast_vote(id);
        }
        if let Some(id) = remove_vote {
            state.remove_vote(&id);
        }
    });
}

fn short_id(id: &str) -> String {
    shorten(id, 16)
}

// ---------------------------------------------------------------------------
// Poll
// ---------------------------------------------------------------------------

fn poll_section(
    ui: &mut Ui,
    t: &Theme,
    state: &mut FacilitationState,
    draft: &mut PollDraft,
    now: u64,
) {
    section_header(ui, t, "POLL");
    if let Some(poll) = state.poll.clone() {
        active_poll(ui, t, state, &poll, draft);
    } else {
        poll_form(ui, t, state, draft, now);
    }
}

fn poll_form(
    ui: &mut Ui,
    t: &Theme,
    state: &mut FacilitationState,
    draft: &mut PollDraft,
    now: u64,
) {
    card(ui, t, |ui| {
        ui.label(
            RichText::new("Ask the room")
                .font(theme::semibold(12.0))
                .color(t.text),
        );
        ui.add_space(4.0);

        let question_width = (ui.available_width() - 16.0).max(80.0);
        let question = text_input(
            ui,
            t,
            &mut draft.question,
            "What should we decide?",
            question_width,
            theme::medium(12.0),
        );
        let submit_with_enter =
            question.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));

        ui.add_space(5.0);
        let option_count = draft.options.len();
        let mut remove_option: Option<usize> = None;
        for index in 0..option_count {
            let has_remove = option_count > POLL_OPTION_MIN;
            ui.horizontal(|ui| {
                let reserved = 16.0 + if has_remove { 22.0 + 8.0 } else { 0.0 };
                let width = (ui.available_width() - reserved).max(60.0);
                text_input(
                    ui,
                    t,
                    &mut draft.options[index],
                    &format!("Option {}", index + 1),
                    width,
                    theme::body(12.0),
                );
                if has_remove
                    && ui::icon_button_sized(
                        ui,
                        t,
                        Icon::Close,
                        "Remove option",
                        None,
                        false,
                        true,
                        22.0,
                        1.2,
                    )
                    .clicked()
                {
                    remove_option = Some(index);
                }
            });
            ui.add_space(2.0);
        }
        if let Some(index) = remove_option {
            draft.options.remove(index);
        }

        let mut add_option = false;
        let mut create_poll = false;
        ui.horizontal(|ui| {
            if draft.options.len() < POLL_OPTION_MAX {
                add_option = ui::icon_text_button(
                    ui,
                    t,
                    Icon::Plus,
                    "Add option",
                    false,
                    Some("Up to six options"),
                )
                .clicked();
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                create_poll = ui::primary_button(ui, t, "Create poll").clicked();
            });
        });
        if add_option {
            draft.options.push(String::new());
        }
        if create_poll || submit_with_enter {
            create_poll_from_draft(state, draft, now);
        }

        if let Some(error) = &draft.error {
            ui.add_space(2.0);
            ui.label(RichText::new(error).size(10.5).color(t.danger));
        }
    });
}

fn active_poll(
    ui: &mut Ui,
    t: &Theme,
    state: &mut FacilitationState,
    poll: &Poll,
    draft: &mut PollDraft,
) {
    card(ui, t, |ui| {
        let total = poll.total_votes();
        let mut vote: Option<String> = None;
        let mut close_poll = false;
        let mut reopen_poll = false;
        let mut clear_poll = false;

        ui.label(
            RichText::new(poll.question.as_str())
                .font(theme::semibold(12.5))
                .color(t.text),
        );
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "{} vote{}",
                    total,
                    if total == 1 { "" } else { "s" }
                ))
                .size(10.5)
                .color(t.text_faint),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if poll.closed {
                    ui::small_pill(ui, t, "CLOSED", t.warning);
                } else {
                    ui::small_pill(ui, t, "OPEN", t.success);
                }
            });
        });
        ui.add_space(6.0);

        for option in &poll.options {
            if poll_option_row(ui, t, option, total, !poll.closed) {
                vote = Some(option.id.clone());
            }
            ui.add_space(2.0);
        }

        ui.add_space(2.0);
        if let Some(winner) = poll.winner() {
            let lead = if poll.closed { "Winner" } else { "Leading" };
            ui.label(
                RichText::new(format!(
                    "{lead}: {} · {} votes",
                    shorten(&winner.label, 30),
                    winner.votes
                ))
                .size(10.5)
                .color(if poll.closed { t.success } else { t.text_dim }),
            );
        } else {
            ui.label(
                RichText::new(if poll.closed {
                    "No votes were cast."
                } else {
                    "No votes yet — click an option to vote."
                })
                .size(10.5)
                .color(t.text_faint),
            );
        }

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if poll.closed {
                reopen_poll = ui::secondary_button(ui, t, "Reopen").clicked();
            } else {
                close_poll = ui::secondary_button(ui, t, "Close poll").clicked();
            }
            let clear =
                egui::Button::new(RichText::new("Clear poll").size(11.5).color(t.danger))
                    .frame(false);
            clear_poll = ui.add(clear).clicked();
        });

        if clear_poll {
            state.clear_poll();
            draft.reset();
        } else {
            if let Some(option_id) = vote {
                if let Err(error) = state.cast_poll_vote(&option_id) {
                    draft.error = Some(error);
                } else {
                    draft.error = None;
                }
            }
            if close_poll {
                state.close_poll();
                draft.error = None;
            }
            if reopen_poll {
                if let Some(poll) = state.poll.as_mut() {
                    poll.reopen();
                }
                draft.error = None;
            }
        }

        if let Some(error) = &draft.error {
            ui.add_space(2.0);
            ui.label(RichText::new(error).size(10.5).color(t.danger));
        }
    });
}

/// One clickable poll option with a proportional result bar.
fn poll_option_row(
    ui: &mut Ui,
    t: &Theme,
    option: &PollOption,
    total: u32,
    interactive: bool,
) -> bool {
    let height = 32.0;
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), height),
        if interactive {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let radius = CornerRadius::same(6);
    let hovered = interactive && response.hovered();
    ui.painter()
        .rect_filled(rect, radius, if hovered { t.hover } else { t.panel });
    ui.painter().rect_stroke(
        rect,
        radius,
        Stroke::new(1.0_f32, if hovered { t.border_strong } else { t.border }),
        StrokeKind::Inside,
    );

    let share = if total == 0 {
        0.0
    } else {
        option.votes as f32 / total as f32
    };
    if share > 0.0 {
        let inner = rect.shrink(1.0);
        let fill = Rect::from_min_size(
            inner.min,
            vec2(inner.width() * share.clamp(0.0, 1.0), inner.height()),
        );
        ui.painter()
            .rect_filled(fill, CornerRadius::same(5), t.accent_soft);
    }

    ui.painter().text(
        pos2(rect.left() + 10.0, rect.center().y),
        Align2::LEFT_CENTER,
        shorten(&option.label, 26),
        theme::medium(12.0),
        if interactive { t.text } else { t.text_dim },
    );
    let tally = if total == 0 {
        option.votes.to_string()
    } else {
        format!("{} · {}%", option.votes, (share * 100.0).round() as u32)
    };
    ui.painter().text(
        pos2(rect.right() - 10.0, rect.center().y),
        Align2::RIGHT_CENTER,
        tally,
        theme::semibold(10.5),
        if interactive { t.accent_text } else { t.text_faint },
    );

    response.widget_info(|| {
        WidgetInfo::labeled(WidgetType::Button, interactive, option.label.clone())
    });
    response.clicked()
}

// ---------------------------------------------------------------------------
// Board lock
// ---------------------------------------------------------------------------

fn lock_section(ui: &mut Ui, t: &Theme, state: &mut FacilitationState) {
    section_header(ui, t, "BOARD ACCESS");
    card(ui, t, |ui| {
        let locked = state.board_locked;
        ui.horizontal(|ui| {
            let (icon_rect, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
            icons::paint_icon(
                ui.painter(),
                icon_rect,
                if locked { Icon::Lock } else { Icon::Unlock },
                if locked { t.warning } else { t.text_dim },
                1.4,
            );
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = vec2(2.0, 1.0);
                ui.label(
                    RichText::new(if locked { "Read-only" } else { "Open for edits" })
                        .font(theme::semibold(12.0))
                        .color(t.text),
                );
                ui.label(
                    RichText::new(if locked {
                        "Unlock to edit the canvas again."
                    } else {
                        "Lock the board when the session moves on."
                    })
                    .size(10.5)
                    .color(t.text_dim),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui::secondary_button(ui, t, if locked { "Unlock" } else { "Lock" }).clicked() {
                    state.toggle_board_lock();
                }
            });
        });

        if locked {
            ui.add_space(5.0);
            warning_note(
                ui,
                t,
                "Canvas edits are disabled for everyone until the board is unlocked.",
            );
        }
    });
}
