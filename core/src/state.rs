//! Deterministic narrative state, meter clamping and ending resolution.
use serde::{Deserialize, Serialize};

use crate::generated::story_shaped as story;

pub const METER_MIN: i8 = -10;
pub const METER_MAX: i8 = 10;
pub const TRUST_MIN: i8 = -5;
pub const TRUST_MAX: i8 = 10;
pub const MAX_JOURNAL: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Title,
    Game,
    Journal,
    About,
    Ending,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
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
    pub fn normalized(&self, axis: u8) -> f32 {
        ((self.value(axis) as f32) + 10.0) / 20.0
    }

    pub fn all_at_least(&self, v: i8) -> bool {
        self.justice_vs_ego >= v
            && self.insight_vs_illusion >= v
            && self.boundaries_vs_intrusion >= v
            && self.human_vs_ideology >= v
    }

    pub fn all_at_most(&self, v: i8) -> bool {
        self.justice_vs_ego <= v
            && self.insight_vs_illusion <= v
            && self.boundaries_vs_intrusion <= v
            && self.human_vs_ideology <= v
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trust {
    pub kamal: i8,
    pub mansour: i8,
}

/// Complete run state, persisted as a versioned envelope.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GameState {
    pub scene: u8,
    pub beat: u8,
    #[serde(skip)]
    pub max_beat_reached: usize,
    pub meters: Meters,
    pub trust: Trust,
    pub ruler: u8,
    pub tariq: u8,
    pub flags: u16,
    pub journal: Vec<u8>,
    pub threshold_mask: u8,
    pub history: Vec<u16>,
    pub unlocked_endings: u8,
    pub muted: bool,
}

impl Default for GameState {
    fn default() -> Self {
        Self::new_run(0, false)
    }
}

impl GameState {
    pub fn new_run(unlocked_endings: u8, muted: bool) -> Self {
        Self {
            scene: 0,
            beat: 0,
            max_beat_reached: 0,
            meters: Meters::default(),
            trust: Trust::default(),
            ruler: 0,
            tariq: 0,
            flags: 0,
            journal: Vec::new(),
            threshold_mask: 0,
            history: Vec::new(),
            unlocked_endings,
            muted,
        }
    }

    pub fn reset_run(&mut self) {
        let unlocked = self.unlocked_endings;
        let muted = self.muted;
        *self = Self::new_run(unlocked, muted);
    }

    pub fn flag(&self, bit: u16) -> bool {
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
        self.flags = (self.flags | fx.set_flags) & !fx.clear_flags;
    }

    pub fn push_journal(&mut self, id: u8) {
        if id == 0 || self.journal.last() == Some(&id) {
            return;
        }
        if self.journal.len() >= MAX_JOURNAL {
            self.journal.remove(0);
        }
        self.journal.push(id);
    }

    /// Apply a choice atomically: effects, journal entry, threshold reflections.
    pub fn apply_choice(&mut self, choice: &story::ChoiceDef) {
        self.apply_effects(&choice.effects);
        self.push_journal(choice.journal);
        for _ in 0..story::THRESHOLDS.len() {
            let Some((bit, journal)) = story::threshold_journal(self, self.threshold_mask) else {
                break;
            };
            self.threshold_mask |= bit;
            self.push_journal(journal);
        }
    }

    pub fn record_choice(&mut self, scene: u8, choice: u8) {
        self.history
            .push(((scene as u16) << 4) | (choice as u16 & 0x0f));
        if self.history.len() > 32 {
            self.history.remove(0);
        }
    }

    /// Ending resolution priority: 06 -> escape 04 -> secret 05 -> 01 -> 02 ->
    /// 03 -> insight 04 -> all-negative 05 -> 05 fallback.
    pub fn resolve_ending(&self) -> u8 {
        let m = &self.meters;
        if m.all_at_least(4)
            && self.flag(story::FLAG_SAVED_PEOPLE_FIRE)
            && !self.flag(story::FLAG_OPENED_AMINA)
        {
            return 6;
        }
        if self.flag(story::FLAG_ESCAPE_NIGHT) {
            return 4;
        }
        if self.flag(story::FLAG_TOOK_CAIRO_DEAL) {
            return 5;
        }
        if self.trust.kamal >= 6 && m.human_vs_ideology <= -4 {
            return 1;
        }
        if self.trust.mansour >= 6 && m.boundaries_vs_intrusion <= -4 {
            return 2;
        }
        if m.justice_vs_ego <= -5
            && (!self.flag(story::FLAG_SAVED_PEOPLE_FIRE)
                || self.flag(story::FLAG_VENGEFUL_TESTIMONY))
        {
            return 3;
        }
        if m.insight_vs_illusion <= -4 {
            return 4;
        }
        if m.all_at_most(-2) {
            return 5;
        }
        5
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
