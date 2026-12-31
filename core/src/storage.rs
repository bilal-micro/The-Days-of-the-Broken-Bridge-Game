//! Deterministic versioned persistence for the active run and meta progress.
use std::collections::BTreeMap;

use mp_runtime::prelude::*;
use serde::{Deserialize, Serialize};

use crate::generated::story_shaped as story;
use crate::settings;
use crate::state::GameState;

pub const KEY_SAVE: &str = "am_save";
pub const KEY_META: &str = "am_meta";
pub const SAVE_VERSION: u32 = 1;
pub const LEGACY_META_VERSION: u32 = 1;
pub const META_VERSION: u32 = 2;
pub const FONT_SCALES: [u8; 4] = [85, 100, 115, 130];
pub const DEFAULT_FONT_SCALE: u8 = 100;
pub const MAX_KEY_CHOICES: usize = 24;

fn default_font_scale() -> u8 {
    DEFAULT_FONT_SCALE
}

fn default_one() -> u32 {
    1
}

fn default_ambience_volume_pct() -> u8 {
    settings::DEFAULT_AMBIENCE_VOLUME_PCT
}

fn default_sfx_volume_pct() -> u8 {
    settings::DEFAULT_SFX_VOLUME_PCT
}

pub fn normalize_font_scale(pct: u8) -> u8 {
    let raw = if pct == 0 { DEFAULT_FONT_SCALE } else { pct };
    FONT_SCALES
        .into_iter()
        .min_by_key(|&step| step.abs_diff(raw))
        .unwrap_or(DEFAULT_FONT_SCALE)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct EndingReachRecord {
    /// First-reach host wall-clock timestamp (Unix seconds, UTC).
    /// None during headless sims, replays, or when host wall-clock is unavailable.
    #[serde(default)]
    pub reached_at_unix: Option<i64>,
    /// Optional host local timezone offset in minutes captured at reach time.
    #[serde(default)]
    pub reached_tz_offset_min: Option<i32>,
    /// In-game journey day reached (1..=21, or 0 for migrated ID-only records).
    #[serde(default)]
    pub reached_day: u32,
    /// In-game chapter reached (1..=4, or 0 for migrated ID-only records).
    #[serde(default)]
    pub reached_chapter: u32,
    /// Canonical choice IDs of pivotal decisions made during the reaching run.
    #[serde(default)]
    pub key_choices: Vec<String>,
    /// Snapshot of the 4 hidden psychological/moral axes at ending resolution.
    #[serde(default)]
    pub final_axes: BTreeMap<String, i32>,
    /// Number of times this ending was genuinely reached (>= 1).
    #[serde(default = "default_one")]
    pub reach_count: u32,
    /// Bitmask of foundational motives that reached this ending (bits 0..=2).
    #[serde(default)]
    pub reached_motives: u8,
}

impl Default for EndingReachRecord {
    fn default() -> Self {
        Self {
            reached_at_unix: None,
            reached_tz_offset_min: None,
            reached_day: 0,
            reached_chapter: 0,
            key_choices: Vec::new(),
            final_axes: BTreeMap::new(),
            reach_count: 1,
            reached_motives: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MetaState {
    pub unlocked_endings: u8,
    pub muted: bool,
    #[serde(default = "default_font_scale")]
    pub font_scale_pct: u8,
    #[serde(default = "crate::state::default_true")]
    pub crisis_timer_enabled: bool,
    #[serde(default)]
    pub intro_seen: bool,
    #[serde(default)]
    pub reached_endings: BTreeMap<String, EndingReachRecord>,
    #[serde(default = "default_ambience_volume_pct")]
    pub ambience_volume_pct: u8,
    #[serde(default = "default_sfx_volume_pct")]
    pub sfx_volume_pct: u8,
}

impl Default for MetaState {
    fn default() -> Self {
        Self {
            unlocked_endings: 0,
            muted: false,
            font_scale_pct: DEFAULT_FONT_SCALE,
            crisis_timer_enabled: true,
            intro_seen: false,
            reached_endings: BTreeMap::new(),
            ambience_volume_pct: settings::DEFAULT_AMBIENCE_VOLUME_PCT,
            sfx_volume_pct: settings::DEFAULT_SFX_VOLUME_PCT,
        }
    }
}

impl MetaState {
    /// Normalize font scale, deduplicate bounded key choices, reconcile legacy bitmask
    /// entries, and keep `unlocked_endings` synchronized with known canonical ending IDs.
    pub fn sanitize(&mut self) {
        self.font_scale_pct = normalize_font_scale(self.font_scale_pct);
        self.ambience_volume_pct = settings::clamp_volume_pct(self.ambience_volume_pct);
        self.sfx_volume_pct = settings::clamp_volume_pct(self.sfx_volume_pct);

        for (i, def) in story::ENDINGS.iter().enumerate() {
            if (self.unlocked_endings & (1 << i)) != 0 && !self.reached_endings.contains_key(def.id)
            {
                self.reached_endings
                    .insert(def.id.to_owned(), EndingReachRecord::default());
            }
        }

        for rec in self.reached_endings.values_mut() {
            rec.reach_count = rec.reach_count.max(1);
            rec.reached_motives &= 0b111;
            let mut deduped = Vec::with_capacity(rec.key_choices.len().min(MAX_KEY_CHOICES));
            for id in &rec.key_choices {
                if !id.is_empty() && !deduped.contains(id) {
                    deduped.push(id.clone());
                    if deduped.len() >= MAX_KEY_CHOICES {
                        break;
                    }
                }
            }
            rec.key_choices = deduped;
        }

        let mut mask = 0u8;
        for (i, def) in story::ENDINGS.iter().enumerate() {
            if self.reached_endings.contains_key(def.id) {
                mask |= 1 << i;
            }
        }
        self.unlocked_endings = mask;
        if !self.reached_endings.is_empty() {
            self.intro_seen = true;
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
struct LegacyMetaV1 {
    unlocked_endings: u8,
    muted: bool,
    font_scale_pct: u8,
    #[serde(default = "crate::state::default_true")]
    crisis_timer_enabled: bool,
    intro_seen: Option<bool>,
    discovered_endings: Vec<String>,
}

impl From<LegacyMetaV1> for MetaState {
    fn from(legacy: LegacyMetaV1) -> Self {
        let mut reached_endings = BTreeMap::new();
        for (i, def) in story::ENDINGS.iter().enumerate() {
            if (legacy.unlocked_endings & (1 << i)) != 0 {
                reached_endings.insert(def.id.to_owned(), EndingReachRecord::default());
            }
        }
        for id in legacy.discovered_endings {
            if !id.is_empty() {
                reached_endings.entry(id).or_default();
            }
        }
        let mut meta = Self {
            unlocked_endings: legacy.unlocked_endings,
            muted: legacy.muted,
            font_scale_pct: normalize_font_scale(legacy.font_scale_pct),
            crisis_timer_enabled: legacy.crisis_timer_enabled,
            intro_seen: legacy.intro_seen.unwrap_or(!reached_endings.is_empty()),
            reached_endings,
            ..MetaState::default()
        };
        meta.sanitize();
        meta
    }
}

/// Queue reads for both persistent slots; safe to call before any reply exists.
pub fn request_initial(app: &mut GameApp) {
    let _ = app.request_storage(StorageRequest::Read {
        key: KEY_META.to_owned(),
    });
    let _ = app.request_storage(StorageRequest::Read {
        key: KEY_SAVE.to_owned(),
    });
}

pub fn load_meta(app: &GameApp) -> MetaState {
    let mut meta = app
        .storage()
        .load_versioned::<MetaState>(KEY_META, META_VERSION)
        .or_else(|_| {
            app.storage()
                .load_versioned::<LegacyMetaV1>(KEY_META, LEGACY_META_VERSION)
                .map(MetaState::from)
        })
        .unwrap_or_default();
    meta.sanitize();
    meta
}

pub fn load_save(app: &GameApp) -> Option<GameState> {
    let mut state = app
        .storage()
        .load_versioned::<GameState>(KEY_SAVE, SAVE_VERSION)
        .ok()?;
    if !state.reconcile_after_load() {
        return None;
    }
    Some(state)
}

pub fn flush(app: &mut GameApp) {
    let _ = app.request_storage(StorageRequest::Flush);
}

pub fn persist_meta(app: &mut GameApp, meta: &MetaState) {
    let mut clean = meta.clone();
    clean.sanitize();
    let Ok(bytes) = VersionedSave::new(META_VERSION, &clean).to_bytes() else {
        return;
    };
    let _ = app.storage_mut().set(KEY_META, &bytes);
    let _ = app.request_storage(StorageRequest::Save {
        key: KEY_META.to_owned(),
        value: bytes,
    });
    flush(app);
}

pub fn persist_save(app: &mut GameApp, state: &GameState) {
    let mut normalized = state.clone();
    normalized.sync_scene_meta();
    let Ok(bytes) = VersionedSave::new(SAVE_VERSION, &normalized).to_bytes() else {
        return;
    };
    let _ = app.storage_mut().set(KEY_SAVE, &bytes);
    let _ = app.request_storage(StorageRequest::Save {
        key: KEY_SAVE.to_owned(),
        value: bytes,
    });
    flush(app);
}

pub fn clear_save(app: &mut GameApp) {
    let _ = app.storage_mut().remove(KEY_SAVE);
    let _ = app.request_storage(StorageRequest::Delete {
        key: KEY_SAVE.to_owned(),
    });
    flush(app);
}

#[cfg(test)]
pub fn encode_save(state: &GameState) -> Result<Vec<u8>, SaveError> {
    VersionedSave::new(SAVE_VERSION, state).to_bytes()
}

#[cfg(test)]
pub fn decode_save(bytes: &[u8]) -> Result<GameState, SaveError> {
    let mut state = VersionedSave::<GameState>::from_bytes_expecting(bytes, SAVE_VERSION)?;
    state.reconcile_after_load();
    Ok(state)
}
