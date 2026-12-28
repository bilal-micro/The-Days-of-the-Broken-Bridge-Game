//! World-space rendering sync: background, portrait, dialogue card and the
//! typewriter reveal for right-aligned shaped Arabic lines.
use mp_runtime::prelude::*;
use mp_schema::SpriteRenderer;

pub const ENTITY_BG: u64 = 10;
pub const ENTITY_PORTRAIT: u64 = 11;
pub const ENTITY_CARD: u64 = 13;
pub const ENTITY_ACCENT: u64 = 14;
pub const ENTITY_CARD_INNER: u64 = 15;
pub const ENTITY_SPEAKER: u64 = 30;
pub const ENTITY_LINES: [u64; 6] = [31, 32, 33, 34, 35, 36];
pub const ENTITY_HINT: u64 = 37;
pub const ENTITY_FADE: u64 = 40;

const COL_INK: [f32; 4] = [0.1333, 0.0863, 0.0549, 1.0]; // #22160E deep espresso ink
const COL_SPEAKER: [f32; 4] = [0.5490, 0.1529, 0.1176, 1.0]; // #8C271E deep brick red
const COL_MUTED: [f32; 4] = [0.3608, 0.2275, 0.1294, 0.95]; // #5C3A21 aged walnut
const COL_EMPTY: [f32; 4] = [0.0, 0.0, 0.0, 0.0];
const COL_PLACEHOLDER: [f32; 4] = [0.1333, 0.0863, 0.0549, 0.0];

pub fn set_bg(app: &mut GameApp, frame: &str) {
    if let Ok(mut sprite) = app
        .world_mut()
        .get::<&mut SpriteRenderer>(StableId::new(ENTITY_BG))
    {
        sprite.frame.clear();
        sprite.frame.push_str(frame);
    }
}

pub fn show_portrait(app: &mut GameApp, portrait: &str, expr: u8) {
    if let Ok(mut sprite) = app
        .world_mut()
        .get::<&mut SpriteRenderer>(StableId::new(ENTITY_PORTRAIT))
    {
        if portrait.is_empty() {
            sprite.color = [1.0, 1.0, 1.0, 0.0];
            return;
        }
        let suffix = match expr {
            1 => "intense",
            2 => "troubled",
            _ => "neutral",
        };
        sprite.frame.clear();
        sprite.frame.push_str(portrait);
        sprite.frame.push('_');
        sprite.frame.push_str(suffix);
        sprite.color = [1.0, 1.0, 1.0, 1.0];
    }
}

fn set_shape_alpha(app: &mut GameApp, id: u64, visible: bool) {
    if let Ok(mut shape) = app.world_mut().get::<&mut ShapeSdf>(StableId::new(id)) {
        // Card base fill alpha 0.95, border 1.0, accent 0.95.
        match id {
            ENTITY_CARD => {
                shape.fill[3] = if visible { 0.96 } else { 0.0 };
                shape.border[3] = if visible { 1.0 } else { 0.0 };
                shape.shadow_strength = if visible { 0.35 } else { 0.0 };
            }
            ENTITY_CARD_INNER => {
                shape.border[3] = if visible { 0.85 } else { 0.0 };
            }
            ENTITY_ACCENT => {
                shape.fill[3] = if visible { 0.95 } else { 0.0 };
            }
            _ => {}
        }
    }
}

pub fn set_dialogue_visible(app: &mut GameApp, visible: bool) {
    set_shape_alpha(app, ENTITY_CARD, visible);
    set_shape_alpha(app, ENTITY_CARD_INNER, visible);
    set_shape_alpha(app, ENTITY_ACCENT, visible);
    if !visible {
        set_text(app, ENTITY_SPEAKER, ".", COL_EMPTY);
        for id in ENTITY_LINES {
            set_text(app, id, ".", COL_EMPTY);
        }
        set_text(app, ENTITY_HINT, ".", COL_EMPTY);
    }
}

fn set_text(app: &mut GameApp, id: u64, text: &str, color: [f32; 4]) {
    if let Ok(mut t) = app.world_mut().get::<&mut TextMsdf>(StableId::new(id)) {
        t.text.clear();
        t.text.push_str(if text.is_empty() { "." } else { text });
        t.color = color;
    }
}

fn suffix_chars(s: &str, n: usize) -> &str {
    if n == 0 {
        return "";
    }
    let total = s.chars().count();
    if n >= total {
        return s;
    }
    let start = total - n;
    s.char_indices()
        .nth(start)
        .map(|(idx, _)| &s[idx..])
        .unwrap_or("")
}

/// Write speaker, up to six dialogue lines and the tap/choice hint.
/// `budget: None` shows the full lines; `Some(n)` reveals the first `n`
/// spoken characters (suffix of each visual-order line, preserving the
/// right-aligned edge as the Arabic text grows right-to-left).
pub fn apply_dialogue(
    app: &mut GameApp,
    speaker: &str,
    lines: &[&str],
    budget: Option<usize>,
    hint: &str,
) {
    set_text(
        app,
        ENTITY_SPEAKER,
        if speaker.is_empty() { "." } else { speaker },
        if speaker.is_empty() {
            COL_EMPTY
        } else {
            COL_SPEAKER
        },
    );
    let mut remaining = budget;
    for (i, entity_id) in ENTITY_LINES.iter().enumerate() {
        let line = lines.get(i).copied().unwrap_or("");
        if line.is_empty() {
            set_text(app, *entity_id, ".", COL_PLACEHOLDER);
            continue;
        }
        let shown = match remaining {
            None => line,
            Some(rem) => {
                let n = line.chars().count();
                if rem >= n {
                    remaining = Some(rem - n);
                    line
                } else {
                    remaining = Some(0);
                    suffix_chars(line, rem)
                }
            }
        };
        if shown.is_empty() {
            set_text(app, *entity_id, ".", COL_PLACEHOLDER);
        } else {
            set_text(app, *entity_id, shown, COL_INK);
        }
    }
    if hint.is_empty() {
        set_text(app, ENTITY_HINT, ".", COL_EMPTY);
    } else {
        set_text(app, ENTITY_HINT, hint, COL_MUTED);
    }
}

pub fn fade_overlay(app: &mut GameApp, alpha: f32) {
    if let Ok(mut shape) = app
        .world_mut()
        .get::<&mut ShapeSdf>(StableId::new(ENTITY_FADE))
    {
        shape.fill[3] = alpha.clamp(0.0, 1.0);
    }
}
