//! Deterministic versioned persistence for the active run and meta progress.
use mp_runtime::prelude::*;
use serde::{Deserialize, Serialize};

use crate::state::GameState;

pub const KEY_SAVE: &str = "am_save";
pub const KEY_META: &str = "am_meta";
pub const SAVE_VERSION: u32 = 1;
pub const META_VERSION: u32 = 1;
pub const FONT_SCALES: [u8; 4] = [85, 100, 115, 130];
pub const DEFAULT_FONT_SCALE: u8 = 100;

fn default_font_scale() -> u8 {
    DEFAULT_FONT_SCALE
}

pub fn normalize_font_scale(pct: u8) -> u8 {
    let raw = if pct == 0 { DEFAULT_FONT_SCALE } else { pct };
    FONT_SCALES
        .into_iter()
        .min_by_key(|&step| step.abs_diff(raw))
        .unwrap_or(DEFAULT_FONT_SCALE)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MetaState {
    pub unlocked_endings: u8,
    pub muted: bool,
    #[serde(default = "default_font_scale")]
    pub font_scale_pct: u8,
    #[serde(default = "crate::state::default_true")]
    pub crisis_timer_enabled: bool,
}

impl Default for MetaState {
    fn default() -> Self {
        Self {
            unlocked_endings: 0,
            muted: false,
            font_scale_pct: DEFAULT_FONT_SCALE,
            crisis_timer_enabled: true,
        }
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
    app.storage()
        .load_versioned::<MetaState>(KEY_META, META_VERSION)
        .unwrap_or_default()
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
    let Ok(bytes) = VersionedSave::new(META_VERSION, meta).to_bytes() else {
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
