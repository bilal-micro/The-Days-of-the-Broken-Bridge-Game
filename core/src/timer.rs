//! Deterministic 60 Hz Crisis Timer state machine for timed decision scenes.
use crate::generated::story_shaped as story;

pub const DT: f32 = 1.0 / 60.0;
pub const TICK_PERIOD: u16 = 60;
pub const URGENT_PERIOD: u16 = 30;
pub const EXPIRED_TICKS: u16 = 36;
pub const RECOVERY_TICKS: u16 = 24;
pub const FLASH_PEAK: f32 = 0.35;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TensionStage {
    Calm,
    Mounting,
    Escalating,
    Critical,
    Expired,
    Recovering,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimerEvent {
    None,
    Tick,
    UrgentTick,
    Expired,
    CommitTimeout,
}

pub struct CrisisTimer {
    profile: story::TensionProfile,
    total: f32,
    remaining: f32,
    warning: u8,
    active: bool,
    recovering: bool,
    recovery_t: u16,
    recovery_start: f32,
    expired: bool,
    expired_ticks: u16,
    stage: TensionStage,
    stage_ticks: u16,
    anim_tick: u32,
    armed_scene: Option<u8>,
}

impl Default for CrisisTimer {
    fn default() -> Self {
        Self::new()
    }
}

impl CrisisTimer {
    pub fn new() -> Self {
        Self {
            profile: story::TensionProfile::Amber,
            total: 0.0,
            remaining: 0.0,
            warning: 6,
            active: false,
            recovering: false,
            recovery_t: 0,
            recovery_start: 0.0,
            expired: false,
            expired_ticks: 0,
            stage: TensionStage::Calm,
            stage_ticks: 0,
            anim_tick: 0,
            armed_scene: None,
        }
    }

    pub fn arm(&mut self, scene: u8, def: &'static story::TimerDef) {
        self.profile = def.tension_profile;
        self.total = def.seconds.max(1) as f32;
        self.remaining = self.total;
        self.warning = def.warning_seconds;
        self.active = true;
        self.recovering = false;
        self.recovery_t = 0;
        self.recovery_start = 0.0;
        self.expired = false;
        self.expired_ticks = 0;
        self.stage = TensionStage::Calm;
        self.stage_ticks = 0;
        self.anim_tick = 0;
        self.armed_scene = Some(scene);
    }

    #[allow(dead_code)]
    pub fn armed_scene(&self) -> Option<u8> {
        self.armed_scene
    }

    pub fn is_armed_for(&self, scene: u8) -> bool {
        self.armed_scene == Some(scene) && (self.active || self.expired)
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn is_expired(&self) -> bool {
        self.expired
    }

    pub fn is_recovering(&self) -> bool {
        self.recovering
    }

    #[allow(dead_code)]
    pub fn is_calm(&self) -> bool {
        !self.active && !self.expired && !self.recovering && self.urgency() <= 0.0001
    }

    pub fn profile(&self) -> story::TensionProfile {
        self.profile
    }

    #[allow(dead_code)]
    pub fn stage(&self) -> TensionStage {
        self.stage
    }

    pub fn remaining(&self) -> f32 {
        self.remaining
    }

    pub fn total(&self) -> f32 {
        self.total
    }

    pub fn remaining_secs_ceil(&self) -> u8 {
        if self.expired || self.recovering {
            return 0;
        }
        if self.active {
            (self.remaining.ceil() as u8).min(self.total.max(0.0) as u8)
        } else {
            0
        }
    }

    pub fn begin_recovery(&mut self) {
        if !self.active && !self.expired && !self.recovering {
            return;
        }
        let start = self.urgency();
        self.active = false;
        self.expired = false;
        self.expired_ticks = 0;
        self.recovering = start > 0.0001;
        self.recovery_t = 0;
        self.recovery_start = start;
        self.armed_scene = None;
        self.stage = if self.recovering {
            TensionStage::Recovering
        } else {
            TensionStage::Calm
        };
    }

    pub fn cancel_instant(&mut self) {
        self.total = 0.0;
        self.remaining = 0.0;
        self.active = false;
        self.recovering = false;
        self.recovery_t = 0;
        self.recovery_start = 0.0;
        self.expired = false;
        self.expired_ticks = 0;
        self.stage = TensionStage::Calm;
        self.stage_ticks = 0;
        self.anim_tick = 0;
        self.armed_scene = None;
    }

    pub fn step(&mut self, enabled: bool, can_tick: bool, paused: bool) -> TimerEvent {
        if !enabled {
            if self.active || self.recovering || self.expired || self.urgency() > 0.0 {
                self.cancel_instant();
            }
            return TimerEvent::None;
        }
        if paused {
            return TimerEvent::None;
        }
        if self.recovering {
            self.anim_tick = self.anim_tick.wrapping_add(1);
            self.recovery_t = self.recovery_t.saturating_add(1);
            if self.recovery_t >= RECOVERY_TICKS {
                self.recovering = false;
                self.recovery_t = 0;
                self.recovery_start = 0.0;
                self.stage = TensionStage::Calm;
            } else {
                self.stage = TensionStage::Recovering;
            }
            return TimerEvent::None;
        }
        if !can_tick {
            return TimerEvent::None;
        }
        self.anim_tick = self.anim_tick.wrapping_add(1);

        if self.expired {
            self.expired_ticks = self.expired_ticks.saturating_add(1);
            if self.expired_ticks >= EXPIRED_TICKS {
                self.expired_ticks = EXPIRED_TICKS;
                return TimerEvent::CommitTimeout;
            }
            return TimerEvent::None;
        }

        if !self.active {
            return TimerEvent::None;
        }

        self.remaining = (self.remaining - DT).max(0.0);
        if self.remaining <= 0.0 {
            self.remaining = 0.0;
            self.expired = true;
            self.expired_ticks = 0;
            self.stage = TensionStage::Expired;
            self.stage_ticks = 0;
            return TimerEvent::Expired;
        }

        let u = self.urgency();
        let next = if u <= 0.0001 {
            TensionStage::Calm
        } else if self.remaining <= self.warning as f32 {
            TensionStage::Critical
        } else if u >= 0.5 {
            TensionStage::Escalating
        } else {
            TensionStage::Mounting
        };
        if next != self.stage {
            self.stage = next;
            self.stage_ticks = 0;
        } else {
            self.stage_ticks = self.stage_ticks.saturating_add(1);
        }
        match self.stage {
            TensionStage::Critical
                if self.stage_ticks > 0 && self.stage_ticks.is_multiple_of(URGENT_PERIOD) =>
            {
                return TimerEvent::UrgentTick;
            }
            TensionStage::Mounting | TensionStage::Escalating
                if self.stage_ticks > 0 && self.stage_ticks.is_multiple_of(TICK_PERIOD) =>
            {
                return TimerEvent::Tick;
            }
            _ => {}
        }
        TimerEvent::None
    }

    /// Current visual tension 0..=1 (1.0 during expiration, eases to 0 on recovery).
    pub fn urgency(&self) -> f32 {
        if self.recovering {
            let t = (self.recovery_t as f32 / RECOVERY_TICKS as f32).clamp(0.0, 1.0);
            let k = 1.0 - (1.0 - t).powi(2);
            return (self.recovery_start * (1.0 - k)).clamp(0.0, 1.0);
        }
        if self.expired {
            return 1.0;
        }
        if self.active && self.total > 0.0 {
            return (1.0 - self.remaining / self.total).clamp(0.0, 1.0);
        }
        0.0
    }

    /// Sharp-attack exponential-decay pulse synced to the current stage cadence.
    pub fn pulse(&self) -> f32 {
        match self.stage {
            TensionStage::Critical => {
                let phase = (self.stage_ticks % URGENT_PERIOD) as f32 / URGENT_PERIOD as f32;
                (1.0 - phase).powi(3)
            }
            TensionStage::Escalating => {
                let phase = (self.stage_ticks % TICK_PERIOD) as f32 / TICK_PERIOD as f32;
                0.5 * (1.0 - phase).powi(2)
            }
            TensionStage::Mounting => {
                let phase = (self.stage_ticks % TICK_PERIOD) as f32 / TICK_PERIOD as f32;
                0.25 * (1.0 - phase).powi(2)
            }
            TensionStage::Expired => 1.0,
            _ => 0.0,
        }
    }

    /// Deterministic micro-shake (<=2px critical, <=4px expiration jolt).
    pub fn shake_offset(&self) -> (f32, f32) {
        let t = self.anim_tick as f32;
        match self.stage {
            TensionStage::Critical => {
                let amp = 2.0 * self.pulse();
                (amp * (t * 1.7).sin(), amp * (t * 2.3).cos())
            }
            TensionStage::Expired => {
                let decay = (1.0 - self.expired_ticks as f32 / 15.0).clamp(0.0, 1.0);
                let amp = 4.0 * decay;
                (amp * (t * 2.9).sin(), amp * (t * 3.7).cos())
            }
            _ => (0.0, 0.0),
        }
    }

    pub fn flash_alpha(&self) -> f32 {
        if self.expired {
            let rem = 1.0 - (self.expired_ticks as f32 / EXPIRED_TICKS as f32).clamp(0.0, 1.0);
            FLASH_PEAK * rem
        } else {
            0.0
        }
    }
}
