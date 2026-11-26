//! Facilitation tools: timers, dot votes, polls and a board lock.
//!
//! Like the rest of the model this module is UI-free. State is plain data and
//! time is passed in as milliseconds, so the GUI, the CLI, the MCP server and
//! tests all observe the same behaviour. [`FacilitationState`] is designed to
//! be embedded in a [`crate::model::Document`] field and every field has a
//! serde default, keeping older documents loadable.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The default countdown length used by new boards (five minutes).
pub const DEFAULT_TIMER_SECS: u64 = 300;

/// A countdown timer with pause and resume support.
///
/// While the timer runs, [`TimerState::remaining_secs`] is the remaining time
/// at the instant the current running segment started. That makes
/// [`TimerState::remaining`] a pure function of `now_ms` and the start instant,
/// so a pause/resume cycle never accumulates rounding drift.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimerState {
    /// The configured countdown length in seconds.
    #[serde(default = "default_timer_duration")]
    pub duration_secs: u64,
    /// Seconds left when the current running segment started, or when paused.
    #[serde(default = "default_timer_duration")]
    pub remaining_secs: u64,
    /// Whether the countdown is currently advancing.
    #[serde(default)]
    pub running: bool,
    /// Wall-clock time in milliseconds when the current segment started.
    #[serde(default)]
    pub started_at_ms: Option<u64>,
}

fn default_timer_duration() -> u64 {
    DEFAULT_TIMER_SECS
}

impl Default for TimerState {
    fn default() -> Self {
        Self::new(DEFAULT_TIMER_SECS)
    }
}

impl TimerState {
    /// A paused timer with the given duration.
    pub fn new(duration_secs: u64) -> Self {
        Self {
            duration_secs,
            remaining_secs: duration_secs,
            running: false,
            started_at_ms: None,
        }
    }

    /// Change the duration and reset the timer to a paused, full state.
    pub fn set_duration(&mut self, duration_secs: u64) {
        self.duration_secs = duration_secs;
        self.remaining_secs = duration_secs;
        self.running = false;
        self.started_at_ms = None;
    }

    /// Start or resume the countdown at `now_ms`.
    ///
    /// Calling `start` on an already running timer is a no-op. Starting a
    /// timer that has already finished restarts it from the full duration.
    pub fn start(&mut self, now_ms: u64) {
        if self.running && !self.is_finished(now_ms) {
            return;
        }
        let remaining = self.remaining(now_ms);
        // A finished timer restarts; a paused timer resumes from its snapshot.
        self.remaining_secs = if remaining == 0 {
            self.duration_secs
        } else {
            remaining
        };
        self.running = true;
        self.started_at_ms = Some(now_ms);
    }

    /// Pause at `now_ms`, folding the elapsed part of the segment into the
    /// stored remaining seconds.
    pub fn pause(&mut self, now_ms: u64) {
        if !self.running {
            return;
        }
        self.remaining_secs = self.remaining(now_ms);
        self.running = false;
        self.started_at_ms = None;
    }

    /// Stop the timer and restore the full duration.
    pub fn reset(&mut self) {
        self.remaining_secs = self.duration_secs;
        self.running = false;
        self.started_at_ms = None;
    }

    /// Whole seconds left at `now_ms`.
    pub fn remaining(&self, now_ms: u64) -> u64 {
        if !self.running {
            return self.remaining_secs;
        }
        let Some(started_at) = self.started_at_ms else {
            return self.remaining_secs;
        };
        let elapsed_secs = now_ms.saturating_sub(started_at) / 1000;
        self.remaining_secs.saturating_sub(elapsed_secs)
    }

    /// True once the countdown has reached zero.
    pub fn is_finished(&self, now_ms: u64) -> bool {
        self.remaining(now_ms) == 0
    }

    /// Seconds elapsed at `now_ms`, capped at the configured duration.
    pub fn elapsed(&self, now_ms: u64) -> u64 {
        self.duration_secs
            .saturating_sub(self.remaining(now_ms))
    }

    /// `MM:SS` label for a facilitator countdown. Hours are folded into
    /// minutes, so 3600 seconds reads `60:00`.
    pub fn formatted(&self, now_ms: u64) -> String {
        let secs = self.remaining(now_ms);
        format!("{:02}:{:02}", secs / 60, secs % 60)
    }
}

/// A simple per-id vote tally, used for dot voting.
///
/// The id is normally the object or option being voted on. Entries are
/// removed when their count reaches zero, and [`VoteTally::leader`] breaks
/// ties by the map's deterministic (lexicographic) order.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoteTally {
    #[serde(default)]
    pub counts: BTreeMap<String, u32>,
}

impl VoteTally {
    pub fn new() -> Self {
        Self::default()
    }

    /// Cast one vote for `id`.
    pub fn vote(&mut self, id: impl Into<String>) {
        let count = self.counts.entry(id.into()).or_insert(0);
        *count = count.saturating_add(1);
    }

    /// Remove one vote for `id`. Unknown ids and zero counts are ignored.
    pub fn unvote(&mut self, id: &str) {
        if let Some(count) = self.counts.get_mut(id) {
            *count = count.saturating_sub(1);
            if *count == 0 {
                self.counts.remove(id);
            }
        }
    }

    /// Number of votes for one id.
    pub fn count(&self, id: &str) -> u32 {
        self.counts.get(id).copied().unwrap_or(0)
    }

    /// Sum of every vote.
    pub fn total(&self) -> u32 {
        self.counts
            .values()
            .fold(0u32, |total, count| total.saturating_add(*count))
    }

    /// Highest-voted id and its count, or `None` when nobody has voted.
    pub fn leader(&self) -> Option<(String, u32)> {
        let mut best: Option<(&String, u32)> = None;
        for (id, count) in &self.counts {
            if *count > 0
                && best
                    .as_ref()
                    .map(|(_, best_count)| *count > *best_count)
                    .unwrap_or(true)
            {
                best = Some((id, *count));
            }
        }
        best.map(|(id, count)| (id.clone(), count))
    }

    /// Positive tallies sorted from most to least voted.
    pub fn ranked(&self) -> Vec<(String, u32)> {
        let mut out: Vec<(String, u32)> = self
            .counts
            .iter()
            .filter(|(_, count)| **count > 0)
            .map(|(id, count)| (id.clone(), *count))
            .collect();
        out.sort_by(|a, b| b.1.cmp(&a.1));
        out
    }

    /// Remove every vote.
    pub fn clear(&mut self) {
        self.counts.clear();
    }
}

/// One answer in a [`Poll`].
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PollOption {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub votes: u32,
}

impl PollOption {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            votes: 0,
        }
    }
}

/// A single-choice facilitator poll.
///
/// A poll stays editable until [`Poll::close`] is called; votes are added to
/// the chosen option's counter. [`Poll::results`] returns every option sorted
/// by votes, and [`Poll::winner`] returns the leading option with at least one
/// vote (first created wins a tie).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Poll {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub question: String,
    #[serde(default)]
    pub options: Vec<PollOption>,
    #[serde(default)]
    pub closed: bool,
}

impl Poll {
    /// An open poll with no options. Add options with [`Poll::add_option`].
    pub fn new(id: impl Into<String>, question: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            question: question.into(),
            options: Vec::new(),
            closed: false,
        }
    }

    /// An open poll built from `(option_id, label)` pairs.
    pub fn create<I, K, V>(
        id: impl Into<String>,
        question: impl Into<String>,
        options: I,
    ) -> Self
    where
        I: IntoIterator<Item = (K, V)>,
        K: Into<String>,
        V: Into<String>,
    {
        Self {
            id: id.into(),
            question: question.into(),
            options: options
                .into_iter()
                .map(|(id, label)| PollOption::new(id, label))
                .collect(),
            closed: false,
        }
    }

    /// Append an option with zero votes. The caller is responsible for unique
    /// option ids.
    pub fn add_option(
        &mut self,
        id: impl Into<String>,
        label: impl Into<String>,
    ) -> &mut PollOption {
        self.options.push(PollOption::new(id, label));
        self.options
            .last_mut()
            .expect("the option was just pushed")
    }

    /// The option with `id`, if it exists.
    pub fn option(&self, id: &str) -> Option<&PollOption> {
        self.options.iter().find(|option| option.id == id)
    }

    /// Cast one vote for an option.
    ///
    /// Fails when the poll is closed or the option id is unknown, so callers
    /// can surface a useful message in the UI or MCP response.
    pub fn vote(&mut self, option_id: &str) -> Result<(), String> {
        if self.closed {
            return Err("poll is closed".into());
        }
        let option = self
            .options
            .iter_mut()
            .find(|option| option.id == option_id)
            .ok_or_else(|| format!("poll option \"{option_id}\" does not exist"))?;
        option.votes = option.votes.saturating_add(1);
        Ok(())
    }

    /// Close voting. The poll's existing results are preserved.
    pub fn close(&mut self) {
        self.closed = true;
    }

    /// Re-open a closed poll for another round of voting.
    pub fn reopen(&mut self) {
        self.closed = false;
    }

    /// Sum of all option votes.
    pub fn total_votes(&self) -> u32 {
        self.options
            .iter()
            .fold(0u32, |total, option| total.saturating_add(option.votes))
    }

    /// Every option sorted from most to least votes. Options with equal votes
    /// keep their creation order, which also makes the tie-break explicit.
    pub fn results(&self) -> Vec<PollOption> {
        let mut out = self.options.clone();
        out.sort_by(|a, b| b.votes.cmp(&a.votes));
        out
    }

    /// The highest-voted option, if at least one vote has been cast.
    pub fn winner(&self) -> Option<&PollOption> {
        let mut best: Option<&PollOption> = None;
        for option in &self.options {
            if option.votes > 0
                && best
                    .map(|current| option.votes > current.votes)
                    .unwrap_or(true)
            {
                best = Some(option);
            }
        }
        best
    }
}

/// All facilitator state for one board: countdown, dot votes, the active poll
/// and whether the board is locked against edits.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FacilitationState {
    #[serde(default)]
    pub timer: TimerState,
    #[serde(default)]
    pub votes: VoteTally,
    #[serde(default)]
    pub poll: Option<Poll>,
    #[serde(default)]
    pub board_locked: bool,
}

impl FacilitationState {
    pub fn new() -> Self {
        Self::default()
    }

    // -- Timer ---------------------------------------------------------------

    pub fn start_timer(&mut self, now_ms: u64) {
        self.timer.start(now_ms);
    }

    pub fn pause_timer(&mut self, now_ms: u64) {
        self.timer.pause(now_ms);
    }

    pub fn reset_timer(&mut self) {
        self.timer.reset();
    }

    pub fn timer_remaining(&self, now_ms: u64) -> u64 {
        self.timer.remaining(now_ms)
    }

    pub fn timer_finished(&self, now_ms: u64) -> bool {
        self.timer.is_finished(now_ms)
    }

    // -- Dot votes -----------------------------------------------------------

    pub fn cast_vote(&mut self, id: impl Into<String>) {
        self.votes.vote(id);
    }

    pub fn remove_vote(&mut self, id: &str) {
        self.votes.unvote(id);
    }

    pub fn clear_votes(&mut self) {
        self.votes.clear();
    }

    pub fn vote_leader(&self) -> Option<(String, u32)> {
        self.votes.leader()
    }

    // -- Poll ----------------------------------------------------------------

    /// Replace the current poll with a new one built from `(id, label)` pairs.
    pub fn create_poll<I, K, V>(
        &mut self,
        id: impl Into<String>,
        question: impl Into<String>,
        options: I,
    ) -> &mut Poll
    where
        I: IntoIterator<Item = (K, V)>,
        K: Into<String>,
        V: Into<String>,
    {
        self.poll = Some(Poll::create(id, question, options));
        self.poll.as_mut().expect("the poll was just set")
    }

    /// Remove the current poll.
    pub fn clear_poll(&mut self) {
        self.poll = None;
    }

    /// Close the current poll, if there is one.
    pub fn close_poll(&mut self) {
        if let Some(poll) = &mut self.poll {
            poll.close();
        }
    }

    /// Cast a vote in the current poll.
    pub fn cast_poll_vote(&mut self, option_id: &str) -> Result<(), String> {
        let poll = self
            .poll
            .as_mut()
            .ok_or_else(|| "there is no active poll".to_string())?;
        poll.vote(option_id)
    }

    pub fn poll_results(&self) -> Vec<PollOption> {
        self.poll
            .as_ref()
            .map(Poll::results)
            .unwrap_or_default()
    }

    pub fn poll_winner(&self) -> Option<&PollOption> {
        self.poll.as_ref().and_then(Poll::winner)
    }

    // -- Board lock ----------------------------------------------------------

    pub fn lock_board(&mut self) {
        self.board_locked = true;
    }

    pub fn unlock_board(&mut self) {
        self.board_locked = false;
    }

    /// Flip the lock and return the new state.
    pub fn toggle_board_lock(&mut self) -> bool {
        self.board_locked = !self.board_locked;
        self.board_locked
    }

    pub fn is_board_locked(&self) -> bool {
        self.board_locked
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timer_counts_down_and_restarts_after_finishing() {
        let mut timer = TimerState::new(60);
        assert!(!timer.running);
        assert_eq!(timer.remaining(0), 60);
        assert!(!timer.is_finished(0));

        timer.start(1_000);
        assert!(timer.running);
        assert_eq!(timer.remaining(1_000), 60);
        assert_eq!(timer.remaining(11_000), 50);
        assert_eq!(timer.formatted(11_000), "00:50");

        assert!(timer.is_finished(61_000));
        assert_eq!(timer.remaining(90_000), 0);

        timer.start(100_000);
        assert!(timer.running);
        assert_eq!(timer.remaining(100_000), 60);
        assert_eq!(timer.remaining(159_999), 1);
        assert!(timer.is_finished(160_000));
    }

    #[test]
    fn timer_pause_and_resume_do_not_drift() {
        let mut timer = TimerState::new(120);
        timer.start(1_000);
        assert_eq!(timer.remaining(11_000), 110);

        timer.pause(11_500);
        assert!(!timer.running);
        assert_eq!(timer.started_at_ms, None);
        assert_eq!(timer.remaining_secs, 110);
        // A paused timer ignores the clock entirely.
        assert_eq!(timer.remaining(10_000_000), 110);

        timer.start(20_000);
        assert_eq!(timer.started_at_ms, Some(20_000));
        assert_eq!(timer.remaining(20_000), 110);
        assert_eq!(timer.remaining(21_000), 109);
        assert_eq!(timer.remaining(130_000), 0);

        // The second segment resumed from the paused snapshot, not from the
        // original start instant.
        assert_eq!(timer.elapsed(130_000), 120);
    }

    #[test]
    fn timer_reset_restores_full_duration_and_stops() {
        let mut timer = TimerState::new(45);
        timer.start(0);
        timer.pause(10_000);
        assert_eq!(timer.remaining_secs, 35);

        timer.reset();
        assert!(!timer.running);
        assert_eq!(timer.started_at_ms, None);
        assert_eq!(timer.remaining_secs, 45);
        assert_eq!(timer.remaining(500_000), 45);

        timer.set_duration(90);
        assert_eq!(timer.duration_secs, 90);
        assert_eq!(timer.remaining_secs, 90);
    }

    #[test]
    fn vote_tally_counts_unvotes_and_clears() {
        let mut tally = VoteTally::new();
        assert_eq!(tally.total(), 0);
        assert_eq!(tally.leader(), None);

        tally.vote("sticky-1");
        tally.vote("sticky-1");
        tally.vote("sticky-2");
        assert_eq!(tally.total(), 3);
        assert_eq!(tally.count("sticky-1"), 2);
        assert_eq!(tally.leader(), Some(("sticky-1".into(), 2)));
        assert_eq!(
            tally.ranked(),
            vec![("sticky-1".into(), 2), ("sticky-2".into(), 1)]
        );

        tally.unvote("sticky-1");
        tally.unvote("sticky-1");
        assert_eq!(tally.count("sticky-1"), 0);
        assert!(!tally.counts.contains_key("sticky-1"));
        assert_eq!(tally.leader(), Some(("sticky-2".into(), 1)));

        // Unvoting an unknown or empty id is harmless.
        tally.unvote("sticky-1");
        tally.unvote("missing");
        assert_eq!(tally.total(), 1);

        tally.clear();
        assert_eq!(tally.total(), 0);
        assert_eq!(tally.leader(), None);
        assert!(tally.counts.is_empty());
    }

    #[test]
    fn vote_tally_ties_are_deterministic() {
        let mut tally = VoteTally::new();
        tally.vote("b");
        tally.vote("a");
        // BTreeMap order means the alphabetically first id wins a tie.
        assert_eq!(tally.leader(), Some(("a".into(), 1)));
    }

    #[test]
    fn poll_voting_results_and_closing() {
        let mut poll = Poll::create(
            "poll-1",
            "Ship the prototype?",
            vec![("yes", "Yes"), ("no", "No"), ("later", "Later")],
        );
        assert!(!poll.closed);
        assert_eq!(poll.total_votes(), 0);
        assert!(poll.winner().is_none());

        poll.vote("yes").unwrap();
        poll.vote("yes").unwrap();
        poll.vote("no").unwrap();
        assert_eq!(poll.total_votes(), 3);
        assert_eq!(poll.winner().unwrap().id, "yes");

        let results = poll.results();
        let ids: Vec<&str> = results.iter().map(|option| option.id.as_str()).collect();
        assert_eq!(ids, vec!["yes", "no", "later"]);
        assert_eq!(results[0].votes, 2);
        assert_eq!(results[1].votes, 1);
        assert_eq!(results[2].votes, 0);

        assert!(poll.vote("missing").is_err());
        poll.close();
        assert!(poll.closed);
        assert!(poll.vote("yes").is_err());
        assert_eq!(poll.winner().unwrap().id, "yes");

        poll.reopen();
        poll.vote("no").unwrap();
        assert_eq!(poll.total_votes(), 4);
    }

    #[test]
    fn poll_ties_follow_option_creation_order() {
        let mut poll = Poll::create("p", "Pick", vec![("first", "First"), ("second", "Second")]);
        poll.vote("second").unwrap();
        poll.vote("first").unwrap();
        assert_eq!(poll.winner().unwrap().id, "first");
        assert_eq!(poll.results()[0].id, "first");
    }

    #[test]
    fn poll_can_be_built_incrementally() {
        let mut poll = Poll::new("p", "Question");
        poll.add_option("a", "A");
        poll.add_option("b", "B");
        poll.vote("b").unwrap();
        assert_eq!(poll.winner().unwrap().label, "B");
    }

    #[test]
    fn facilitation_state_timer_poll_and_board_lock() {
        let mut state = FacilitationState::default();
        assert!(!state.is_board_locked());
        assert_eq!(state.timer.duration_secs, DEFAULT_TIMER_SECS);
        assert!(state.poll.is_none());

        state.start_timer(0);
        assert_eq!(state.timer_remaining(5_000), DEFAULT_TIMER_SECS - 5);
        state.pause_timer(5_000);
        assert!(!state.timer.running);

        state.lock_board();
        assert!(state.is_board_locked());
        assert!(state.board_locked);
        state.unlock_board();
        assert!(!state.is_board_locked());
        assert!(state.toggle_board_lock());
        assert!(state.is_board_locked());
        assert!(!state.toggle_board_lock());
        assert!(!state.is_board_locked());

        let poll = state.create_poll("poll-1", "Lunch?", vec![("a", "Tacos"), ("b", "Pizza")]);
        assert_eq!(poll.id, "poll-1");
        state.cast_poll_vote("a").unwrap();
        assert_eq!(state.poll_winner().unwrap().id, "a");
        state.close_poll();
        assert!(state.poll.as_ref().unwrap().closed);
        assert!(state.cast_poll_vote("a").is_err());

        state.clear_poll();
        assert!(state.poll.is_none());
        assert!(state.poll_results().is_empty());
        assert!(state.poll_winner().is_none());
    }

    #[test]
    fn facilitation_state_serde_defaults_fill_missing_fields() {
        let state: FacilitationState =
            serde_json::from_str(r#"{"board_locked":true}"#).unwrap();
        assert!(state.board_locked);
        assert_eq!(state.timer.duration_secs, DEFAULT_TIMER_SECS);
        assert_eq!(state.timer.remaining_secs, DEFAULT_TIMER_SECS);
        assert!(state.votes.counts.is_empty());
        assert!(state.poll.is_none());

        let encoded = serde_json::to_string(&state).unwrap();
        let decoded: FacilitationState = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, state);
    }

    #[test]
    fn timer_state_serde_defaults() {
        let timer: TimerState = serde_json::from_str(r#"{"running":true}"#).unwrap();
        assert!(timer.running);
        assert_eq!(timer.duration_secs, DEFAULT_TIMER_SECS);
        assert_eq!(timer.remaining_secs, DEFAULT_TIMER_SECS);
        assert_eq!(timer.started_at_ms, None);
    }
}
