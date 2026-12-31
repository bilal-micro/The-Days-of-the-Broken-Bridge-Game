//! User audio settings helpers and ending motive bitmasks.

pub const VOL_STEP: u8 = 10;
pub const DEFAULT_AMBIENCE_VOLUME_PCT: u8 = 80;
pub const DEFAULT_SFX_VOLUME_PCT: u8 = 90;

pub fn clamp_volume_pct(pct: u8) -> u8 {
    pct.min(100)
}

/// Step a volume percentage by one on-grid `VOL_STEP` increment.
/// Off-grid values (e.g. from a corrupted save) move to the next clean multiple.
pub fn step_volume_pct(current: u8, increase: bool) -> u8 {
    let cur = clamp_volume_pct(current);
    if increase {
        if cur.is_multiple_of(VOL_STEP) {
            (cur + VOL_STEP).min(100)
        } else {
            ((cur / VOL_STEP) + 1) * VOL_STEP
        }
    } else if cur.is_multiple_of(VOL_STEP) {
        cur.saturating_sub(VOL_STEP)
    } else {
        (cur / VOL_STEP) * VOL_STEP
    }
}

pub fn volume_to_gain(pct: u8) -> f32 {
    f32::from(clamp_volume_pct(pct)) / 100.0
}

pub fn motive_bit(motive: u8) -> u8 {
    match motive {
        1..=3 => 1 << (motive - 1),
        _ => 0,
    }
}
