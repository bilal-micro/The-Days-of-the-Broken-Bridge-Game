//! World-space rendering sync: background, portrait, dialogue card and the
//! typewriter reveal for right-aligned shaped Arabic lines.
use mp_runtime::prelude::*;
use mp_schema::SpriteRenderer;

use crate::generated::story_shaped as story;

pub const ENTITY_BG: u64 = 10;
pub const ENTITY_PORTRAIT: u64 = 11;
pub const ENTITY_CARD: u64 = 13;
pub const ENTITY_ACCENT: u64 = 14;
pub const ENTITY_CARD_INNER: u64 = 15;
pub const ENTITY_TITLE_CARD: u64 = 16;
pub const ENTITY_SPEAKER: u64 = 30;
pub const ENTITY_LINES: [u64; 6] = [31, 32, 33, 34, 35, 36];
pub const ENTITY_HINT: u64 = 37;
pub const ENTITY_FADE: u64 = 40;
pub const ENTITY_JOURNAL_BG: u64 = 50;
pub const ENTITY_JOURNAL_FRAME: u64 = 51;
pub const ENTITY_JOURNAL_INNER: u64 = 52;
pub const ENTITY_JOURNAL_DIVS: [u64; 3] = [53, 54, 55];
pub const ENTITY_JOURNAL_HDRS: [u64; 4] = [60, 61, 62, 63];
pub const ENTITY_JOURNAL_BODIES: [u64; 12] = [64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75];
pub const JOURNAL_PER_PAGE: usize = 4;
pub const DOSSIER_PER_PAGE: usize = 4;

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
    let has_portrait = !portrait.is_empty();
    if let Ok(mut sprite) = app
        .world_mut()
        .get::<&mut SpriteRenderer>(StableId::new(ENTITY_PORTRAIT))
    {
        if !has_portrait {
            sprite.color = [1.0, 1.0, 1.0, 0.0];
        } else {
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
    // Expand narration typography across the full inner parchment width when no portrait is shown.
    let line_size = if has_portrait { 46.0 } else { 48.0 };
    let line_x = 996.0;
    let line_step = if has_portrait { 60.0 } else { 62.0 };
    let line_y0 = if has_portrait { 1174.0 } else { 1172.0 };
    for (i, id) in ENTITY_LINES.iter().enumerate() {
        if let Ok(mut t) = app.world_mut().get::<&mut TextMsdf>(StableId::new(*id)) {
            t.size = line_size;
        }
        if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(*id)) {
            tr.x = line_x;
            tr.y = line_y0 + (i as f32) * line_step;
        }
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

pub fn set_title_visible(app: &mut GameApp, visible: bool) {
    if let Ok(mut shape) = app
        .world_mut()
        .get::<&mut ShapeSdf>(StableId::new(ENTITY_TITLE_CARD))
    {
        shape.fill[3] = if visible { 0.93 } else { 0.0 };
        shape.border[3] = if visible { 1.0 } else { 0.0 };
        shape.shadow_strength = if visible { 0.35 } else { 0.0 };
    }
}

pub fn apply_font_scale(app: &mut GameApp, scale_pct: u8) {
    let s = (scale_pct.clamp(85, 130) as f32) / 100.0;
    let has_portrait = app
        .world()
        .get::<&SpriteRenderer>(StableId::new(ENTITY_PORTRAIT))
        .map(|sp| sp.color[3] > 0.0)
        .unwrap_or(false);
    let base_line = if has_portrait { 46.0 } else { 48.0 };
    let base_step = if has_portrait { 60.0 } else { 62.0 };
    let base_y0 = if has_portrait { 1174.0 } else { 1172.0 };
    let step = if s > 1.0 {
        base_step
    } else {
        base_step * s.max(0.88)
    };
    if let Ok(mut t) = app
        .world_mut()
        .get::<&mut TextMsdf>(StableId::new(ENTITY_SPEAKER))
    {
        t.size = 38.0 * s;
    }
    if let Ok(mut t) = app
        .world_mut()
        .get::<&mut TextMsdf>(StableId::new(ENTITY_HINT))
    {
        t.size = 28.0 * s;
    }
    for (i, id) in ENTITY_LINES.iter().enumerate() {
        if let Ok(mut t) = app.world_mut().get::<&mut TextMsdf>(StableId::new(*id)) {
            t.size = base_line * s;
        }
        if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(*id)) {
            tr.y = base_y0 + (i as f32) * step;
        }
    }
    for id in ENTITY_JOURNAL_HDRS {
        if let Ok(mut t) = app.world_mut().get::<&mut TextMsdf>(StableId::new(id)) {
            t.size = 36.0 * s;
        }
    }
    for id in ENTITY_JOURNAL_BODIES {
        if let Ok(mut t) = app.world_mut().get::<&mut TextMsdf>(StableId::new(id)) {
            t.size = 38.0 * s;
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

pub fn set_journal_visible(app: &mut GameApp, visible: bool) {
    if let Ok(mut shape) = app
        .world_mut()
        .get::<&mut ShapeSdf>(StableId::new(ENTITY_JOURNAL_BG))
    {
        shape.fill[3] = if visible { 0.97 } else { 0.0 };
        shape.border[3] = if visible { 1.0 } else { 0.0 };
    }
    if let Ok(mut shape) = app
        .world_mut()
        .get::<&mut ShapeSdf>(StableId::new(ENTITY_JOURNAL_FRAME))
    {
        shape.fill[3] = if visible { 0.96 } else { 0.0 };
        shape.border[3] = if visible { 1.0 } else { 0.0 };
        shape.shadow_strength = if visible { 0.28 } else { 0.0 };
    }
    if let Ok(mut shape) = app
        .world_mut()
        .get::<&mut ShapeSdf>(StableId::new(ENTITY_JOURNAL_INNER))
    {
        shape.border[3] = if visible { 0.85 } else { 0.0 };
    }
    if !visible {
        for id in ENTITY_JOURNAL_DIVS {
            if let Ok(mut shape) = app.world_mut().get::<&mut ShapeSdf>(StableId::new(id)) {
                shape.fill[3] = 0.0;
            }
        }
        for id in ENTITY_JOURNAL_HDRS {
            set_text(app, id, ".", COL_EMPTY);
        }
        for id in ENTITY_JOURNAL_BODIES {
            set_text(app, id, ".", COL_EMPTY);
        }
    }
}

pub fn apply_journal_page(app: &mut GameApp, journal: &[u8], page: usize, empty_text: &str) {
    set_journal_visible(app, true);
    for id in ENTITY_JOURNAL_DIVS {
        if let Ok(mut shape) = app.world_mut().get::<&mut ShapeSdf>(StableId::new(id)) {
            shape.fill[3] = 0.0;
        }
    }
    for id in ENTITY_JOURNAL_HDRS {
        set_text(app, id, ".", COL_EMPTY);
    }
    for id in ENTITY_JOURNAL_BODIES {
        set_text(app, id, ".", COL_EMPTY);
    }

    if journal.is_empty() {
        if let Ok(mut tr) = app
            .world_mut()
            .get::<&mut Transform>(StableId::new(ENTITY_JOURNAL_BODIES[0]))
        {
            tr.x = 984.0;
            tr.y = 330.0;
        }
        set_text(app, ENTITY_JOURNAL_BODIES[0], empty_text, COL_MUTED);
        return;
    }

    // Most recent entries first, paginated 4 per page.
    let start = page * JOURNAL_PER_PAGE;
    let slice: Vec<u8> = journal
        .iter()
        .rev()
        .skip(start)
        .take(JOURNAL_PER_PAGE)
        .copied()
        .collect();

    let mut y = 296.0f32;
    let mut body_slot = 0usize;
    for (idx, id) in slice.iter().enumerate() {
        let Some(entry) = story::journal_entry(*id) else {
            continue;
        };
        let hdr_id = ENTITY_JOURNAL_HDRS[idx];
        if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(hdr_id)) {
            tr.x = 984.0;
            tr.y = y;
        }
        set_text(app, hdr_id, entry.header, COL_SPEAKER);
        y += 54.0;

        for line in entry.lines.iter().take(3) {
            if body_slot >= ENTITY_JOURNAL_BODIES.len() {
                break;
            }
            let bid = ENTITY_JOURNAL_BODIES[body_slot];
            body_slot += 1;
            if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(bid)) {
                tr.x = 984.0;
                tr.y = y;
            }
            set_text(app, bid, line, COL_INK);
            y += 56.0;
        }

        if idx + 1 < slice.len() && idx < ENTITY_JOURNAL_DIVS.len() {
            let div_id = ENTITY_JOURNAL_DIVS[idx];
            if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(div_id)) {
                tr.x = 540.0;
                tr.y = y + 10.0;
            }
            if let Ok(mut shape) = app.world_mut().get::<&mut ShapeSdf>(StableId::new(div_id)) {
                shape.fill[3] = 0.55;
            }
            y += 46.0;
        }
    }
}

/// Render up to 4 NPC dossier cards per page inside the shared parchment frame.
pub fn apply_dossier_page(app: &mut GameApp, updates: &[u8; 7], page: usize) {
    set_journal_visible(app, true);
    for id in ENTITY_JOURNAL_DIVS {
        if let Ok(mut shape) = app.world_mut().get::<&mut ShapeSdf>(StableId::new(id)) {
            shape.fill[3] = 0.0;
        }
    }
    for id in ENTITY_JOURNAL_HDRS {
        set_text(app, id, ".", COL_EMPTY);
    }
    for id in ENTITY_JOURNAL_BODIES {
        set_text(app, id, ".", COL_EMPTY);
    }

    let start = page * DOSSIER_PER_PAGE;
    let end = (start + DOSSIER_PER_PAGE).min(story::DOSSIER_COUNT);
    let mut y = 340.0f32;
    let mut body_slot = 0usize;

    for (card_idx, npc_idx) in (start..end).enumerate() {
        let def = &story::CHARACTER_DOSSIER[npc_idx];
        let hdr_id = ENTITY_JOURNAL_HDRS[card_idx];
        if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(hdr_id)) {
            tr.x = 984.0;
            tr.y = y;
        }
        set_text(app, hdr_id, def.header, COL_SPEAKER);
        y += 74.0;

        for line in def.bio.iter().take(1) {
            if body_slot >= ENTITY_JOURNAL_BODIES.len() {
                break;
            }
            let bid = ENTITY_JOURNAL_BODIES[body_slot];
            body_slot += 1;
            if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(bid)) {
                tr.x = 984.0;
                tr.y = y;
            }
            set_text(app, bid, line, COL_INK);
            y += 70.0;
        }

        let status_lines = story::character_status_lines(npc_idx, updates[npc_idx]);
        for line in status_lines.iter().take(2) {
            if body_slot >= ENTITY_JOURNAL_BODIES.len() {
                break;
            }
            let bid = ENTITY_JOURNAL_BODIES[body_slot];
            body_slot += 1;
            if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(bid)) {
                tr.x = 984.0;
                tr.y = y;
            }
            set_text(app, bid, line, COL_MUTED);
            y += 66.0;
        }

        if npc_idx + 1 < end && card_idx < ENTITY_JOURNAL_DIVS.len() {
            let div_id = ENTITY_JOURNAL_DIVS[card_idx];
            if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(div_id)) {
                tr.x = 540.0;
                tr.y = y + 36.0;
            }
            if let Ok(mut shape) = app.world_mut().get::<&mut ShapeSdf>(StableId::new(div_id)) {
                shape.fill[3] = 0.55;
            }
            y += 126.0;
        }
    }
}
