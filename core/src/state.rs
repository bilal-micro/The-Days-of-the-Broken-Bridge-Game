//! Deterministic narrative state, meter clamping and ending resolution.
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::generated::story_shaped as story;

pub const METER_MIN: i8 = -10;
pub const METER_MAX: i8 = 10;
pub const TRUST_MIN: i8 = -5;
pub const TRUST_MAX: i8 = 10;
pub const MAX_JOURNAL: usize = 32;

pub fn default_true() -> bool {
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Title,
    Game,
    Journal,
    Dossier,
    About,
    Settings,
    Endings,
    Ending,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AboutReturnTarget {
    MainMenu,
    StartNewGame,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndingModalState {
    Closed,
    Unlocked(usize),
    Locked(usize),
}

/// Portable FNV-1a 64-bit deterministic expanded `U+061F` count in `[1.40, 2.20]`.
pub fn masked_qmark_count(ending_id: &str, field_tag: &str, real_len: usize) -> usize {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in ending_id
        .as_bytes()
        .iter()
        .chain(b":")
        .chain(field_tag.as_bytes())
        .chain(b":")
        .chain(&(real_len as u64).to_le_bytes())
    {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    let pct = 140 + (hash % 81) as usize;
    let base = real_len.max(8);
    let expanded = (base.saturating_mul(pct)).div_ceil(100);
    expanded.max(base + 1)
}

/// Convert Unix epoch seconds (with optional timezone offset in minutes) into
/// `(year, month, day, hour, minute)` using integer calendar arithmetic.
pub fn format_unix_timestamp_utc_or_offset(
    unix_secs: i64,
    tz_offset_min: Option<i32>,
) -> (i32, u32, u32, u32, u32) {
    let offset_secs = i64::from(tz_offset_min.unwrap_or(0)) * 60;
    let adjusted = unix_secs.saturating_add(offset_secs);
    let days = adjusted.div_euclid(86_400);
    let rem = adjusted.rem_euclid(86_400) as u32;
    let hour = rem / 3600;
    let minute = (rem % 3600) / 60;

    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    let year = (y + if m <= 2 { 1 } else { 0 }) as i32;
    (year, m, d, hour, minute)
}

#[cfg(test)]
pub fn ending_slot_by_id(id: &str) -> Option<usize> {
    story::ENDINGS.iter().position(|e| e.id == id)
}

pub fn canonical_axis_key(axis: u8) -> &'static str {
    match axis {
        0 => "justice_vs_ego",
        1 => "insight_vs_illusion",
        2 => "boundaries_vs_intrusion",
        _ => "human_vs_ideology",
    }
}

pub fn build_final_axes_map(meters: &Meters) -> BTreeMap<String, i32> {
    let mut map = BTreeMap::new();
    for axis in 0..4u8 {
        map.insert(
            canonical_axis_key(axis).to_owned(),
            i32::from(meters.value(axis)),
        );
    }
    map
}

pub fn extract_key_choices(state: &GameState) -> Vec<String> {
    let mut out = Vec::new();
    for &entry in &state.history {
        let scene_idx = (entry >> 4) as u8;
        let choice = (entry & 0x0f) as u8;
        let Some(scene_def) = story::SCENES.get(scene_idx as usize) else {
            continue;
        };
        let key = if choice == story::CHOICE_TIMEOUT {
            format!("{}:timeout", scene_def.id)
        } else if crate::story_engine::scene_was_alt(state, scene_idx) {
            format!("{}.alt:{choice}", scene_def.id)
        } else {
            format!("{}:{choice}", scene_def.id)
        };
        if !out.contains(&key) {
            out.push(key);
            if out.len() >= crate::storage::MAX_KEY_CHOICES {
                break;
            }
        }
    }
    out
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Meters {
    pub justice_vs_ego: i8,
    pub insight_vs_illusion: i8,
    pub boundaries_vs_intrusion: i8,
    pub human_vs_ideology: i8,
}

impl Meters {
    pub fn add(&mut self, justice: i8, insight: i8, boundaries: i8, human: i8) {
        self.justice_vs_ego = (self.justice_vs_ego + justice).clamp(METER_MIN, METER_MAX);
        self.insight_vs_illusion = (self.insight_vs_illusion + insight).clamp(METER_MIN, METER_MAX);
        self.boundaries_vs_intrusion =
            (self.boundaries_vs_intrusion + boundaries).clamp(METER_MIN, METER_MAX);
        self.human_vs_ideology = (self.human_vs_ideology + human).clamp(METER_MIN, METER_MAX);
    }

    pub fn value(&self, axis: u8) -> i8 {
        match axis {
            0 => self.justice_vs_ego,
            1 => self.insight_vs_illusion,
            2 => self.boundaries_vs_intrusion,
            _ => self.human_vs_ideology,
        }
    }

    /// Map [-10, +10] to a 0..=1 fill fraction for the ending balance chart.
    #[cfg(test)]
    pub fn normalized(&self, axis: u8) -> f32 {
        ((self.value(axis) as f32) + 10.0) / 20.0
    }

    pub fn all_at_least(&self, v: i8) -> bool {
        self.justice_vs_ego >= v
            && self.insight_vs_illusion >= v
            && self.boundaries_vs_intrusion >= v
            && self.human_vs_ideology >= v
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Trust {
    pub kamal: i8,
    pub mansour: i8,
}

/// Complete run state, persisted as a versioned envelope.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GameState {
    pub scene: u8,
    pub current_scene_id: String,
    pub day: u8,
    pub beat: u8,
    pub max_beat_reached: usize,
    pub meters: Meters,
    pub trust: Trust,
    pub ruler: u8,
    pub tariq: u8,
    pub motive: u8,
    pub flags: u32,
    pub journal: Vec<u8>,
    pub character_updates: [u8; 7],
    pub unread_journal: u8,
    pub unread_persons_mask: u8,
    pub threshold_mask: u8,
    pub history: Vec<u16>,
    pub unlocked_endings: u8,
    pub muted: bool,
    pub epilogue_ending: u8,
    #[serde(default = "default_true")]
    pub crisis_timer_enabled: bool,
}

impl Default for GameState {
    fn default() -> Self {
        Self::new_run(0, false)
    }
}

impl GameState {
    pub fn new_run(unlocked_endings: u8, muted: bool) -> Self {
        let mut s = Self {
            scene: 0,
            current_scene_id: String::new(),
            day: 1,
            beat: 0,
            max_beat_reached: 0,
            meters: Meters::default(),
            trust: Trust::default(),
            ruler: 0,
            tariq: 0,
            motive: 0,
            flags: 0,
            journal: Vec::new(),
            character_updates: [0; 7],
            unread_journal: 0,
            unread_persons_mask: 0,
            threshold_mask: 0,
            history: Vec::new(),
            unlocked_endings,
            muted,
            epilogue_ending: 0,
            crisis_timer_enabled: true,
        };
        s.sync_scene_meta();
        s
    }

    pub fn sync_scene_meta(&mut self) {
        let idx = (self.scene as usize).min(story::TOTAL_SCENES - 1);
        self.scene = idx as u8;
        let sc = &story::SCENES[idx];
        self.current_scene_id = sc.id.to_owned();
        self.day = sc.day;
    }

    pub fn reconcile_after_load(&mut self) -> bool {
        if self.scene == 0 {
            if !self.current_scene_id.is_empty()
                && let Some(idx) = story::scene_index(&self.current_scene_id)
            {
                self.scene = idx as u8;
            }
        } else if !self.current_scene_id.is_empty()
            && self.current_scene_id != story::SCENES[0].id
            && let Some(idx) = story::scene_index(&self.current_scene_id)
        {
            self.scene = idx as u8;
        }
        if (self.scene as usize) >= story::TOTAL_SCENES {
            return false;
        }
        if self.epilogue_ending > 6 {
            self.epilogue_ending = 0;
        }
        self.unread_journal = self.unread_journal.min(self.journal.len() as u8);
        self.unread_persons_mask &= 0x7f;
        self.sync_scene_meta();
        true
    }

    pub fn unread_persons_count(&self) -> u8 {
        (self.unread_persons_mask & 0x7f).count_ones() as u8
    }

    pub fn reset_run(&mut self) {
        let unlocked = self.unlocked_endings;
        let muted = self.muted;
        let timer = self.crisis_timer_enabled;
        *self = Self::new_run(unlocked, muted);
        self.crisis_timer_enabled = timer;
    }

    pub fn flag(&self, bit: u32) -> bool {
        self.flags & bit != 0
    }

    pub fn apply_effects(&mut self, fx: &story::Effects) {
        self.meters
            .add(fx.justice, fx.insight, fx.boundaries, fx.human);
        self.trust.kamal = (self.trust.kamal + fx.kamal).clamp(TRUST_MIN, TRUST_MAX);
        self.trust.mansour = (self.trust.mansour + fx.mansour).clamp(TRUST_MIN, TRUST_MAX);
        if fx.ruler != 0 {
            self.ruler = fx.ruler;
        }
        if fx.tariq != 0 {
            self.tariq = fx.tariq;
        }
        if fx.motive != 0 {
            self.motive = fx.motive;
        }
        self.flags = (self.flags | fx.set_flags) & !fx.clear_flags;
    }

    #[cfg(test)]
    pub fn push_journal(&mut self, id: u8) {
        let _ = self.push_journal_tracked(id);
    }

    pub fn push_journal_tracked(&mut self, id: u8) -> bool {
        if id == 0 || self.journal.last() == Some(&id) {
            return false;
        }
        if self.journal.len() >= MAX_JOURNAL {
            self.journal.remove(0);
        }
        self.journal.push(id);
        self.unread_journal = self.unread_journal.saturating_add(1).min(MAX_JOURNAL as u8);
        true
    }

    /// Apply a choice atomically: effects, journal entry, character updates, threshold reflections.
    #[cfg(test)]
    pub fn apply_choice(&mut self, choice: &story::ChoiceDef) {
        let _ = self.apply_choice_with_counts(choice);
    }

    /// Apply a choice and return how many new journal entries were appended.
    pub fn apply_choice_with_counts(&mut self, choice: &story::ChoiceDef) -> u8 {
        self.apply_effects(&choice.effects);
        let motive_key = choice
            .journal_by_motive
            .get(self.motive as usize)
            .copied()
            .unwrap_or(0);
        let journal_id = if motive_key != 0 {
            motive_key
        } else {
            choice.journal
        };
        let mut added = u8::from(self.push_journal_tracked(journal_id));
        for &(npc_idx, note_id) in choice.char_updates {
            if let Some(slot) = self.character_updates.get_mut(npc_idx as usize) {
                *slot = note_id;
            }
        }
        for _ in 0..story::THRESHOLDS.len() {
            let Some((bit, journal)) = story::threshold_journal(self, self.threshold_mask) else {
                break;
            };
            self.threshold_mask |= bit;
            added = added.saturating_add(u8::from(self.push_journal_tracked(journal)));
        }
        added
    }

    pub fn record_choice(&mut self, scene: u8, choice: u8) {
        self.history
            .push(((scene as u16) << 4) | (choice as u16 & 0x0f));
        if self.history.len() > 32 {
            self.history.remove(0);
        }
    }

    pub fn record_timeout(&mut self, scene: u8) {
        self.history
            .push(((scene as u16) << 4) | (story::CHOICE_TIMEOUT as u16));
        if self.history.len() > 32 {
            self.history.remove(0);
        }
    }

    /// Apply a timeout outcome atomically: effects, journal entry, character updates, thresholds.
    pub fn apply_timeout_with_counts(&mut self, outcome: &story::TimeoutOutcomeDef) -> u8 {
        self.apply_effects(&outcome.effects);
        let mut added = u8::from(self.push_journal_tracked(outcome.journal));
        for &(npc_idx, note_id) in outcome.char_updates {
            if let Some(slot) = self.character_updates.get_mut(npc_idx as usize) {
                *slot = note_id;
            }
        }
        for _ in 0..story::THRESHOLDS.len() {
            let Some((bit, journal)) = story::threshold_journal(self, self.threshold_mask) else {
                break;
            };
            self.threshold_mask |= bit;
            added = added.saturating_add(u8::from(self.push_journal_tracked(journal)));
        }
        added
    }

    pub fn meters_sum(&self) -> i32 {
        (self.meters.justice_vs_ego as i32)
            + (self.meters.insight_vs_illusion as i32)
            + (self.meters.boundaries_vs_intrusion as i32)
            + (self.meters.human_vs_ideology as i32)
    }

    /// Dominant-profile ending scoring:
    /// 1. Ending 6 (Rare True Ending)
    /// 2. Ending 5 (Collapse / Compromise — no longer a blind catch-all)
    /// 3. Highest-scoring archetype among Endings 1, 2, 3, 4.
    pub fn resolve_ending(&self) -> u8 {
        let m = &self.meters;
        let sum = self.meters_sum();
        let took_deal = self.flag(story::FLAG_TOOK_CAIRO_DEAL);
        let saved_fire = self.flag(story::FLAG_SAVED_PEOPLE_FIRE);
        let opened_amina = self.flag(story::FLAG_OPENED_AMINA);
        let escape_night = self.flag(story::FLAG_ESCAPE_NIGHT);
        let honest = self.flag(story::FLAG_HONEST_TESTIMONY);
        let vengeful = self.flag(story::FLAG_VENGEFUL_TESTIMONY);
        let protective = !honest && !vengeful;

        if !took_deal && m.all_at_least(2) && sum >= 10 && saved_fire && !opened_amina && honest {
            return 6;
        }

        let s1 = (self.trust.kamal as i32) * 2 - (m.human_vs_ideology as i32)
            + if self.ruler == 1 { 4 } else { 0 }
            + if protective { 3 } else { 0 };
        let s2 = (self.trust.mansour as i32) * 2 - (m.boundaries_vs_intrusion as i32)
            + if self.ruler == 2 { 4 } else { 0 }
            + if opened_amina { 3 } else { 0 };
        let s3 = -(m.justice_vs_ego as i32) * 2
            + if vengeful { 4 } else { 0 }
            + if !saved_fire { 4 } else { 0 };
        let s4 = -(m.insight_vs_illusion as i32) * 2
            + if escape_night { 8 } else { 0 }
            + if self.ruler == 3 && sum < 10 { 2 } else { 0 };

        let max_score = s1.max(s2).max(s3).max(s4);
        if took_deal
            || self.ruler == 4
            || (sum <= -4 && max_score < 6)
            || (protective && sum <= -4 && max_score < 8)
        {
            return 5;
        }

        let candidates = [(1u8, s1), (2u8, s2), (3u8, s3), (4u8, s4)];
        let mut best_id = if escape_night { 4u8 } else { 1u8 };
        let mut best_score = if escape_night { s4 } else { s1 };
        for (id, score) in candidates {
            if score > best_score {
                best_id = id;
                best_score = score;
            }
        }
        best_id
    }

    #[cfg(test)]
    pub fn ending_unlocked(&self, number: u8) -> bool {
        (1..=6).contains(&number) && (self.unlocked_endings & (1 << (number - 1))) != 0
    }

    pub fn unlocked_count(&self) -> u8 {
        self.unlocked_endings.count_ones() as u8
    }
}

#[cfg(test)]
mod internal_tests {
    use super::*;

    #[test]
    fn meters_and_trust_clamp() {
        let mut s = GameState::default();
        let fx = story::Effects {
            justice: 99,
            insight: -99,
            boundaries: 12,
            human: -30,
            kamal: 99,
            mansour: -99,
            ruler: 0,
            tariq: 0,
            motive: 0,
            set_flags: 0,
            clear_flags: 0,
        };
        s.apply_effects(&fx);
        assert_eq!(s.meters.justice_vs_ego, 10);
        assert_eq!(s.meters.insight_vs_illusion, -10);
        assert_eq!(s.meters.boundaries_vs_intrusion, 10);
        assert_eq!(s.meters.human_vs_ideology, -10);
        assert_eq!(s.trust.kamal, 10);
        assert_eq!(s.trust.mansour, -5);
    }
}
