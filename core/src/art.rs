//! Scene-aware portrait outfit resolution, ambient tinting, ending cover
//! mapping, and atlas-prefix helpers for Days of the Broken Bridge.

pub const BG_ATLAS_FILE: &str = "backgrounds.atlas.json";
pub const PORTRAITS_ATLAS_FILE: &str = "portraits.atlas.json";
pub const ENDINGS_ATLAS_FILE: &str = "endings.atlas.json";

/// Map numeric expression id to portrait frame suffix.
pub fn expr_suffix(expr: u8) -> &'static str {
    match expr {
        1 => "intense",
        2 => "troubled",
        3 => "nervous",
        4 => "happy",
        _ => "neutral",
    }
}

/// Map active scene background frame to its optional outfit tag.
pub fn scene_outfit(bg: &str) -> &'static str {
    match bg {
        "bg_station_rain" => "rain",
        "bg_canal_night" => "night",
        "bg_fire_archive" => "fire",
        _ => "",
    }
}

/// True when `<portrait>_<outfit>_<expr>` exists in `portraits.atlas`.
pub fn has_outfit_frame(portrait: &str, outfit: &str, expr: u8) -> bool {
    if expr != 0 {
        return false;
    }
    matches!(
        (portrait, outfit),
        ("yusuf", "rain")
            | ("yusuf", "night")
            | ("yusuf", "fire")
            | ("kamal", "rain")
            | ("mansour", "rain")
            | ("rustum", "rain")
            | ("salem", "rain")
            | ("hassan", "night")
    )
}

/// Resolve the portrait atlas frame for `(portrait, bg, expr)`.
///
/// Priority:
/// 1. `<portrait>_<outfit>_<expr>` when present in the atlas.
/// 2. `<portrait>_<expr>` (default outfit), so non-neutral emotions (`1..=4`)
///    are never masked by a neutral-only outfit variant.
pub fn resolve_portrait_frame(portrait: &str, bg: &str, expr: u8) -> String {
    let suffix = expr_suffix(expr);
    let outfit = scene_outfit(bg);
    if !outfit.is_empty() && has_outfit_frame(portrait, outfit, expr) {
        return format!("{portrait}_{outfit}_{suffix}");
    }
    format!("{portrait}_{suffix}")
}

/// Subtle per-scene ambient RGB tint applied to active dialogue portraits.
pub fn scene_portrait_tint(bg: &str) -> [f32; 3] {
    match bg {
        "bg_station_rain" => [0.91, 0.94, 0.99],
        "bg_canal_night" => [0.86, 0.89, 0.98],
        "bg_fire_archive" => [1.00, 0.92, 0.82],
        "bg_water_tower" => [1.00, 0.95, 0.88],
        _ => [1.0, 1.0, 1.0],
    }
}

/// Map 1-based ending number to its frame name in `endings.atlas.json`.
pub fn ending_cover_frame(ending_num: u8) -> &'static str {
    match ending_num.clamp(1, 6) {
        1 => "ending_01",
        2 => "ending_02",
        3 => "ending_03",
        4 => "ending_04",
        5 => "ending_05",
        _ => "ending_06",
    }
}

/// Build an atlas path preserving whatever prefix (`""`, `"../"`, etc.)
/// precedes `"assets/"` on the current entity sprite.
pub fn atlas_with_prefix(current_atlas: &str, filename: &str) -> String {
    let prefix = match current_atlas.find("assets/") {
        Some(idx) => &current_atlas[..idx],
        None => "",
    };
    format!("{prefix}assets/atlases/{filename}")
}
