//! World-space rendering sync: background, portrait, dialogue card and the
//! typewriter reveal for right-aligned shaped Arabic lines.
#![allow(dead_code)]
use mp_runtime::prelude::*;
use mp_schema::SpriteRenderer;

use crate::art;
use crate::generated::story_shaped as story;
use crate::layout;
use crate::rtl;

pub const ENTITY_BG: u64 = 10;
pub const ENTITY_PORTRAIT: u64 = 11;
pub const ENTITY_MOOD_SCRIM: u64 = 12;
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
pub const ENTITY_AXIS_STATES: [u64; 4] = [76, 77, 78, 79];
pub const ENTITY_AXIS_TRACKS: [u64; 4] = [80, 81, 82, 83];
pub const ENTITY_AXIS_FILLS: [u64; 4] = [84, 85, 86, 87];
pub const ENTITY_AXIS_TICKS: [u64; 4] = [88, 89, 90, 91];
pub const ENTITY_NOTIFY_BG: u64 = 92;
pub const ENTITY_NOTIFY_ACCENT: u64 = 93;
pub const ENTITY_NOTIFY_LINES: [u64; 3] = [94, 95, 96];
pub const ENTITY_TIMER_TRACK: u64 = 97;
pub const ENTITY_TIMER_FILL: u64 = 98;
pub const ENTITY_MODAL_PORTRAIT: u64 = 99;
pub const MODAL_BODY_BASE_SIZE: f32 = 34.0;
pub const MODAL_TITLE_BASE_SIZE: f32 = 36.0;
pub const MODAL_TS_BASE_SIZE: f32 = 24.0;
pub const MODAL_PORTRAIT_INNER_W: f32 = 640.0;
pub const TOP_BAR_BOTTOM_Y: f32 = 180.0;
pub const DIALOGUE_NAV_TOP_Y: f32 = 1486.0;
pub const DIALOGUE_NAV_BOTTOM_Y: f32 = 1566.0;
pub const NOTIFY_CARD_TOP: f32 = TOP_BAR_BOTTOM_Y + 18.0;
pub const NOTIFY_MAX_WIDTH: f32 = 880.0;
pub const NOTIFY_TEXT_X: f32 = 982.0;
pub const NOTIFY_LINE1_BASE_SIZE: f32 = 32.0;
pub const NOTIFY_LINE2_BASE_SIZE: f32 = 30.0;
pub const JOURNAL_PER_PAGE: usize = 4;
pub const DIALOGUE_TEXT_X: f32 = 992.0;
pub const DIALOGUE_MAX_WIDTH: f32 = 896.0;
pub const NOTEBOOK_TEXT_X: f32 = 980.0;
pub const NOTEBOOK_MAX_WIDTH: f32 = 880.0;
pub const JOURNAL_BODY_BASE_SIZE: f32 = 38.0;
pub const DOSSIER_BODY_BASE_SIZE: f32 = 36.0;
pub const ENDING_BODY_BASE_SIZE: f32 = 38.0;
pub const GLOSSARY_BODY_BASE_SIZE: f32 = 34.0;
pub const ABOUT_BODY_BASE_SIZE: f32 = 34.0;
pub const NOTEBOOK_HDR_BASE_SIZE: f32 = 36.0;
pub const AXIS_HDR_BASE_SIZE: f32 = 34.0;
pub const AXIS_STATE_BASE_SIZE: f32 = 28.0;
pub const AXIS_EXPLAIN_BASE_SIZE: f32 = 33.0;

pub fn dossier_per_page(font_scale_pct: u8) -> usize {
    layout::PORTRAIT.dossier_per_page(font_scale_pct)
}

pub fn dialogue_line_size(has_portrait: bool, font_scale_pct: u8) -> f32 {
    layout::PORTRAIT.dialogue_line_size(has_portrait, font_scale_pct)
}

const COL_INK: [f32; 4] = [0.1333, 0.0863, 0.0549, 1.0]; // #22160E deep espresso ink
const COL_SPEAKER: [f32; 4] = [0.5490, 0.1529, 0.1176, 1.0]; // #8C271E deep brick red
const COL_POS: [f32; 4] = [0.1608, 0.3686, 0.2196, 1.0]; // #295E38 deep forest green
const COL_MUTED: [f32; 4] = [0.3608, 0.2275, 0.1294, 0.95]; // #5C3A21 aged walnut
const COL_TRACK_FILL: [f32; 4] = [0.8353, 0.7882, 0.6980, 0.95]; // #D5C9B2 disabled parchment
const COL_WOOD_BORDER: [f32; 4] = [0.3608, 0.2275, 0.1294, 0.92];
const COL_EMPTY: [f32; 4] = [0.0, 0.0, 0.0, 0.0];
const COL_PLACEHOLDER: [f32; 4] = [0.1333, 0.0863, 0.0549, 0.0];

pub fn current_scene_bg(app: &GameApp) -> String {
    app.world()
        .get::<&SpriteRenderer>(StableId::new(ENTITY_BG))
        .ok()
        .filter(|sp| sp.frame.starts_with("bg_"))
        .map(|sp| sp.frame.clone())
        .unwrap_or_default()
}

pub fn set_bg(app: &mut GameApp, frame: &str) {
    if let Ok(mut sprite) = app
        .world_mut()
        .get::<&mut SpriteRenderer>(StableId::new(ENTITY_BG))
    {
        let next_atlas = art::atlas_with_prefix(&sprite.atlas, art::BG_ATLAS_FILE);
        if sprite.atlas != next_atlas {
            sprite.atlas = next_atlas;
        }
        sprite.frame.clear();
        sprite.frame.push_str(frame);
    }
}

pub fn set_ending_bg(app: &mut GameApp, ending_num: u8) {
    if let Ok(mut sprite) = app
        .world_mut()
        .get::<&mut SpriteRenderer>(StableId::new(ENTITY_BG))
    {
        let next_atlas = art::atlas_with_prefix(&sprite.atlas, art::ENDINGS_ATLAS_FILE);
        if sprite.atlas != next_atlas {
            sprite.atlas = next_atlas;
        }
        sprite.frame.clear();
        sprite.frame.push_str(art::ending_cover_frame(ending_num));
    }
}

pub fn show_portrait(app: &mut GameApp, portrait: &str, expr: u8) {
    let has_portrait = !portrait.is_empty();
    let bg = current_scene_bg(app);
    if let Ok(mut sprite) = app
        .world_mut()
        .get::<&mut SpriteRenderer>(StableId::new(ENTITY_PORTRAIT))
    {
        if !has_portrait {
            sprite.color = [1.0, 1.0, 1.0, 0.0];
        } else {
            let resolved = art::resolve_portrait_frame(portrait, &bg, expr);
            let tint = art::scene_portrait_tint(&bg);
            sprite.frame.clear();
            sprite.frame.push_str(&resolved);
            sprite.color = [tint[0], tint[1], tint[2], 1.0];
        }
    }
    // Expand narration typography across the full inner parchment width when no portrait is shown.
    let m = layout::metrics(app);
    let line_size = if has_portrait {
        m.dialogue_line_base_has_portrait
    } else {
        m.dialogue_line_base_no_portrait
    };
    let line_step = if has_portrait {
        m.dialogue_show_step_has_portrait
    } else {
        m.dialogue_show_step_no_portrait
    };
    let line_y0 = if has_portrait {
        m.dialogue_show_y0_has_portrait
    } else {
        m.dialogue_show_y0_no_portrait
    };
    for (i, id) in ENTITY_LINES.iter().enumerate() {
        if let Ok(mut t) = app.world_mut().get::<&mut TextMsdf>(StableId::new(*id)) {
            t.size = line_size;
        }
        if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(*id)) {
            tr.x = m.dialogue_text_x;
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
    let m = layout::metrics(app);
    let base_line = if has_portrait {
        m.dialogue_line_base_has_portrait
    } else {
        m.dialogue_line_base_no_portrait
    };
    let base_step = if has_portrait {
        m.dialogue_font_base_step_has_portrait
    } else {
        m.dialogue_font_base_step_no_portrait
    };
    let base_y0 = if has_portrait {
        m.dialogue_font_base_y0_has_portrait
    } else {
        m.dialogue_font_base_y0_no_portrait
    };
    let step = if s > 1.0 {
        base_step
    } else {
        base_step * s.max(0.88)
    };
    if let Ok(mut t) = app
        .world_mut()
        .get::<&mut TextMsdf>(StableId::new(ENTITY_SPEAKER))
    {
        t.size = m.dialogue_speaker_base_size * s;
    }
    if let Ok(mut t) = app
        .world_mut()
        .get::<&mut TextMsdf>(StableId::new(ENTITY_HINT))
    {
        t.size = m.dialogue_hint_base_size * s;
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
            t.size = m.notebook_hdr_base_size * s;
        }
    }
    for id in ENTITY_JOURNAL_BODIES {
        if let Ok(mut t) = app.world_mut().get::<&mut TextMsdf>(StableId::new(id)) {
            t.size = m.journal_body_base_size * s;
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

/// Write speaker, runtime-wrapped RTL dialogue lines (up to 6) and optional hint.
/// `budget: None` shows the full lines; `Some(n)` reveals the first `n`
/// spoken characters (suffix of each visual-order line, preserving the
/// right-aligned edge as the Arabic text grows right-to-left).
pub fn apply_dialogue(
    app: &mut GameApp,
    speaker: &str,
    paragraphs: &[&str],
    font_scale_pct: u8,
    budget: Option<usize>,
    hint: &str,
) {
    let s = (font_scale_pct.clamp(85, 130) as f32) / 100.0;
    let m = layout::metrics(app);
    let has_portrait = app
        .world()
        .get::<&SpriteRenderer>(StableId::new(ENTITY_PORTRAIT))
        .map(|sp| sp.color[3] > 0.0)
        .unwrap_or(false);
    let line_size = m.dialogue_line_size(has_portrait, font_scale_pct);

    let mut wrapped: Vec<String> = Vec::with_capacity(ENTITY_LINES.len());
    for para in paragraphs {
        wrapped.extend(rtl::wrap_rtl_for_width(
            para,
            m.dialogue_max_width,
            line_size,
        ));
    }
    wrapped.truncate(ENTITY_LINES.len());

    let n_lines = wrapped.len();
    let speaker_y = m.speaker_y(s);
    let accent_y = speaker_y + m.dialogue_accent_y_offset * s;
    let (y0, step) = m.dialogue_line_layout(n_lines, s, accent_y);

    if let Ok(mut tr) = app
        .world_mut()
        .get::<&mut Transform>(StableId::new(ENTITY_SPEAKER))
    {
        tr.x = m.dialogue_text_x;
        tr.y = speaker_y;
    }
    if let Ok(mut tr) = app
        .world_mut()
        .get::<&mut Transform>(StableId::new(ENTITY_ACCENT))
    {
        tr.x = m.dialogue_text_x - m.dialogue_accent_x_offset;
        tr.y = accent_y;
    }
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
        if let Ok(mut t) = app
            .world_mut()
            .get::<&mut TextMsdf>(StableId::new(*entity_id))
        {
            t.size = line_size;
        }
        if let Ok(mut tr) = app
            .world_mut()
            .get::<&mut Transform>(StableId::new(*entity_id))
        {
            tr.x = m.dialogue_text_x;
            tr.y = y0 + (i as f32) * step;
        }
        let line = wrapped.get(i).map(|s| s.as_str()).unwrap_or("");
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

fn hide_axis_analysis(app: &mut GameApp) {
    let m = layout::metrics(app);
    for id in ENTITY_AXIS_STATES {
        if let Ok(mut t) = app.world_mut().get::<&mut TextMsdf>(StableId::new(id)) {
            t.align = TextAlign::Left;
        }
        set_text(app, id, ".", COL_EMPTY);
    }
    for id in ENTITY_AXIS_TRACKS {
        if let Ok(mut shape) = app.world_mut().get::<&mut ShapeSdf>(StableId::new(id)) {
            shape.fill[3] = 0.0;
            shape.border[3] = 0.0;
            shape.size = m.axis_track_size;
            shape.corner_radius = m.axis_track_size[1] * 0.5;
            shape.border_width = 2.5;
            shape.z_layer = 16.2;
        }
    }
    for id in ENTITY_AXIS_FILLS {
        if let Ok(mut shape) = app.world_mut().get::<&mut ShapeSdf>(StableId::new(id)) {
            shape.fill[3] = 0.0;
        }
    }
    for id in ENTITY_AXIS_TICKS {
        if let Ok(mut shape) = app.world_mut().get::<&mut ShapeSdf>(StableId::new(id)) {
            shape.fill[3] = 0.0;
        }
    }
}

pub fn hide_ending_modal_portrait(app: &mut GameApp) {
    if let Ok(mut sprite) = app
        .world_mut()
        .get::<&mut SpriteRenderer>(StableId::new(ENTITY_MODAL_PORTRAIT))
    {
        sprite.frame.clear();
        sprite.color = [1.0, 1.0, 1.0, 0.0];
    }
}

pub fn set_journal_visible(app: &mut GameApp, visible: bool) {
    let m = layout::metrics(app);
    if let Ok(mut shape) = app
        .world_mut()
        .get::<&mut ShapeSdf>(StableId::new(ENTITY_JOURNAL_BG))
    {
        if visible {
            shape.fill[3] = m.modal_outer_alpha;
            shape.border[3] = 1.0;
        } else if m.kind == layout::LayoutKind::Landscape {
            shape.fill[3] = 1.0;
            shape.border[3] = 0.0;
        } else {
            shape.fill[3] = 0.0;
            shape.border[3] = 0.0;
        }
        shape.size = if visible {
            m.modal_outer_size
        } else {
            m.panel_mask_size
        };
        shape.z_layer = if visible {
            m.modal_outer_z
        } else {
            m.panel_mask_z
        };
    }
    if let Ok(mut tr) = app
        .world_mut()
        .get::<&mut Transform>(StableId::new(ENTITY_JOURNAL_BG))
    {
        let (cx, cy) = if visible {
            m.modal_outer_center
        } else {
            m.panel_mask_center
        };
        tr.x = cx;
        tr.y = cy;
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
        hide_axis_analysis(app);
        hide_ending_modal_portrait(app);
    }
}

pub fn apply_journal_page(
    app: &mut GameApp,
    journal: &[u8],
    page: usize,
    font_scale_pct: u8,
    empty_text: &str,
    fresh_count: usize,
) {
    set_journal_visible(app, true);
    hide_axis_analysis(app);
    let m = layout::metrics(app);
    let s = (font_scale_pct.clamp(85, 130) as f32) / 100.0;
    let hdr_size = m.notebook_hdr_base_size * s;
    let body_size = m.journal_body_base_size * s;
    for id in ENTITY_JOURNAL_DIVS {
        if let Ok(mut shape) = app.world_mut().get::<&mut ShapeSdf>(StableId::new(id)) {
            shape.fill[3] = 0.0;
        }
    }
    for id in ENTITY_JOURNAL_HDRS {
        if let Ok(mut t) = app.world_mut().get::<&mut TextMsdf>(StableId::new(id)) {
            t.size = hdr_size;
        }
        set_text(app, id, ".", COL_EMPTY);
    }
    for id in ENTITY_JOURNAL_BODIES {
        if let Ok(mut t) = app.world_mut().get::<&mut TextMsdf>(StableId::new(id)) {
            t.size = body_size;
        }
        set_text(app, id, ".", COL_EMPTY);
    }

    if journal.is_empty() {
        if let Ok(mut tr) = app
            .world_mut()
            .get::<&mut Transform>(StableId::new(ENTITY_JOURNAL_BODIES[0]))
        {
            tr.x = m.notebook_text_x;
            tr.y = m.journal_empty_y;
        }
        set_text(app, ENTITY_JOURNAL_BODIES[0], empty_text, COL_MUTED);
        return;
    }

    // Most recent entries first, paginated 4 per page with width-safe wrapping.
    let start = page * JOURNAL_PER_PAGE;
    let slice: Vec<u8> = journal
        .iter()
        .rev()
        .skip(start)
        .take(JOURNAL_PER_PAGE)
        .copied()
        .collect();

    let hdr_gap = m.journal_hdr_gap.at(s);
    let body_gap = m.journal_body_gap.at(s);

    let mut y = m.journal_start_y;
    let mut body_slot = 0usize;
    for (idx, id) in slice.iter().enumerate() {
        let Some(entry) = story::journal_entry(*id) else {
            continue;
        };
        let hdr_id = ENTITY_JOURNAL_HDRS[idx];
        if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(hdr_id)) {
            tr.x = m.notebook_text_x;
            tr.y = y;
        }
        set_text(app, hdr_id, entry.header, COL_SPEAKER);
        if start + idx < fresh_count && idx < ENTITY_AXIS_STATES.len() {
            let badge_id = ENTITY_AXIS_STATES[idx];
            if let Ok(mut t) = app
                .world_mut()
                .get::<&mut TextMsdf>(StableId::new(badge_id))
            {
                t.size = m.axis_state_base_size * s;
            }
            if let Ok(mut tr) = app
                .world_mut()
                .get::<&mut Transform>(StableId::new(badge_id))
            {
                tr.x = m.axis_state_x;
                tr.y = y;
            }
            set_text(app, badge_id, story::UI_BADGE_NEW, COL_POS);
        }
        y += hdr_gap;

        let lines = rtl::wrap_rtl_for_width(entry.text, m.notebook_max_width, body_size);
        for line in lines.iter().take(3) {
            if body_slot >= ENTITY_JOURNAL_BODIES.len() {
                break;
            }
            let bid = ENTITY_JOURNAL_BODIES[body_slot];
            body_slot += 1;
            if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(bid)) {
                tr.x = m.notebook_text_x;
                tr.y = y;
            }
            set_text(app, bid, line, COL_INK);
            y += body_gap;
        }

        if idx + 1 < slice.len() && idx < ENTITY_JOURNAL_DIVS.len() {
            let div_id = ENTITY_JOURNAL_DIVS[idx];
            if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(div_id)) {
                tr.x = m.axis_bar_center_x;
                tr.y = y + m.journal_div_pad;
            }
            if let Ok(mut shape) = app.world_mut().get::<&mut ShapeSdf>(StableId::new(div_id)) {
                shape.fill[3] = 0.55;
            }
            y += m.journal_after_div;
        }
    }
}

/// Render the foundational motive dossier page shown before NPC cards.
fn apply_motive_dossier_page(app: &mut GameApp, motive: u8, body_size: f32, s: f32) {
    let m = layout::metrics(app);
    let hdr_gap = m.motive_hdr_gap.at(s);
    let body_gap = m.motive_body_gap.at(s);
    let mut y = m.motive_y0;

    if let Ok(mut tr) = app
        .world_mut()
        .get::<&mut Transform>(StableId::new(ENTITY_JOURNAL_HDRS[0]))
    {
        tr.x = m.notebook_text_x;
        tr.y = y;
    }
    set_text(
        app,
        ENTITY_JOURNAL_HDRS[0],
        story::UI_MOTIVE_DOSSIER_TITLE,
        COL_SPEAKER,
    );
    y += hdr_gap + 18.0;

    let Some(def) = story::motive_def(motive) else {
        for (i, line) in
            rtl::wrap_rtl_for_width(story::UI_MOTIVE_UNKNOWN, m.notebook_max_width, body_size)
                .iter()
                .enumerate()
        {
            if i >= ENTITY_JOURNAL_BODIES.len() {
                break;
            }
            let bid = ENTITY_JOURNAL_BODIES[i];
            if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(bid)) {
                tr.x = m.notebook_text_x;
                tr.y = y;
            }
            set_text(app, bid, line, COL_MUTED);
            y += body_gap;
        }
        return;
    };

    if let Ok(mut t) = app
        .world_mut()
        .get::<&mut TextMsdf>(StableId::new(ENTITY_JOURNAL_BODIES[0]))
    {
        t.size = body_size;
    }
    if let Ok(mut tr) = app
        .world_mut()
        .get::<&mut Transform>(StableId::new(ENTITY_JOURNAL_BODIES[0]))
    {
        tr.x = m.notebook_text_x;
        tr.y = y;
    }
    set_text(
        app,
        ENTITY_JOURNAL_BODIES[0],
        story::UI_MOTIVE_LABEL,
        COL_MUTED,
    );
    y += body_gap;

    if let Ok(mut tr) = app
        .world_mut()
        .get::<&mut Transform>(StableId::new(ENTITY_JOURNAL_HDRS[1]))
    {
        tr.x = m.notebook_text_x;
        tr.y = y;
    }
    set_text(app, ENTITY_JOURNAL_HDRS[1], def.title, COL_POS);
    y += hdr_gap + 12.0;

    if let Ok(mut tr) = app
        .world_mut()
        .get::<&mut Transform>(StableId::new(ENTITY_JOURNAL_DIVS[0]))
    {
        tr.x = m.axis_bar_center_x;
        tr.y = y;
    }
    if let Ok(mut shape) = app
        .world_mut()
        .get::<&mut ShapeSdf>(StableId::new(ENTITY_JOURNAL_DIVS[0]))
    {
        shape.fill[3] = 0.75;
    }
    y += 58.0;

    let mut slot = 1usize;
    let summary_lines = rtl::wrap_rtl_for_width(def.summary, m.notebook_max_width, body_size);
    for line in summary_lines.iter().take(5) {
        if slot >= ENTITY_JOURNAL_BODIES.len() {
            break;
        }
        let bid = ENTITY_JOURNAL_BODIES[slot];
        slot += 1;
        if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(bid)) {
            tr.x = m.notebook_text_x;
            tr.y = y;
        }
        set_text(app, bid, line, COL_INK);
        y += body_gap;
    }
    y += 18.0;

    if let Ok(mut tr) = app
        .world_mut()
        .get::<&mut Transform>(StableId::new(ENTITY_JOURNAL_DIVS[1]))
    {
        tr.x = m.axis_bar_center_x;
        tr.y = y;
    }
    if let Ok(mut shape) = app
        .world_mut()
        .get::<&mut ShapeSdf>(StableId::new(ENTITY_JOURNAL_DIVS[1]))
    {
        shape.fill[3] = 0.75;
    }
    y += 62.0;

    let whisper_lines = rtl::wrap_rtl_for_width(def.whisper_tag, m.notebook_max_width, body_size);
    for line in whisper_lines.iter().take(3) {
        if slot >= ENTITY_JOURNAL_BODIES.len() {
            break;
        }
        let bid = ENTITY_JOURNAL_BODIES[slot];
        slot += 1;
        if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(bid)) {
            tr.x = m.notebook_text_x;
            tr.y = y;
        }
        set_text(app, bid, line, COL_SPEAKER);
        y += body_gap;
    }
}

/// Render NPC dossier cards inside the shared parchment frame:
/// page 0 is the foundational motive dossier, then 4 cards/page at <= 100%
/// and 3 cards/page at >= 115%.
pub fn apply_dossier_page(
    app: &mut GameApp,
    updates: &[u8; 7],
    motive: u8,
    page: usize,
    font_scale_pct: u8,
    fresh_mask: u8,
) {
    set_journal_visible(app, true);
    hide_axis_analysis(app);
    let m = layout::metrics(app);
    let per_page = m.dossier_per_page(font_scale_pct);
    let s = (font_scale_pct.clamp(85, 130) as f32) / 100.0;
    let hdr_size = m.notebook_hdr_base_size * s;
    let body_size = m.dossier_body_base_size * s;
    for id in ENTITY_JOURNAL_DIVS {
        if let Ok(mut shape) = app.world_mut().get::<&mut ShapeSdf>(StableId::new(id)) {
            shape.fill[3] = 0.0;
        }
    }
    for id in ENTITY_JOURNAL_HDRS {
        if let Ok(mut t) = app.world_mut().get::<&mut TextMsdf>(StableId::new(id)) {
            t.size = hdr_size;
        }
        set_text(app, id, ".", COL_EMPTY);
    }
    for id in ENTITY_JOURNAL_BODIES {
        if let Ok(mut t) = app.world_mut().get::<&mut TextMsdf>(StableId::new(id)) {
            t.size = body_size;
        }
        set_text(app, id, ".", COL_EMPTY);
    }

    if page == 0 {
        apply_motive_dossier_page(app, motive, body_size, s);
        return;
    }

    let start = (page - 1) * per_page;
    let end = (start + per_page).min(story::DOSSIER_COUNT);
    let (mut y, hdr_gap, body_gap, div_pad, after_div) = if per_page == 3 {
        (
            m.dossier_y0,
            m.dossier_hdr_gap_3,
            m.dossier_body_gap_3,
            m.dossier_div_pad_3,
            m.dossier_after_div_3,
        )
    } else {
        (
            m.dossier_y0,
            m.dossier_hdr_gap_4,
            m.dossier_body_gap_4,
            m.dossier_div_pad_4,
            m.dossier_after_div_4,
        )
    };
    let mut body_slot = 0usize;

    for (card_idx, npc_idx) in (start..end).enumerate() {
        let def = &story::CHARACTER_DOSSIER[npc_idx];
        let hdr_id = ENTITY_JOURNAL_HDRS[card_idx];
        if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(hdr_id)) {
            tr.x = m.notebook_text_x;
            tr.y = y;
        }
        set_text(app, hdr_id, def.header, COL_SPEAKER);
        if (fresh_mask & (1 << npc_idx)) != 0 && card_idx < ENTITY_AXIS_STATES.len() {
            let badge_id = ENTITY_AXIS_STATES[card_idx];
            if let Ok(mut t) = app
                .world_mut()
                .get::<&mut TextMsdf>(StableId::new(badge_id))
            {
                t.size = m.axis_state_base_size * s;
            }
            if let Ok(mut tr) = app
                .world_mut()
                .get::<&mut Transform>(StableId::new(badge_id))
            {
                tr.x = m.axis_state_x;
                tr.y = y;
            }
            set_text(app, badge_id, story::UI_BADGE_NEW, COL_POS);
        }
        y += hdr_gap;

        let bio_lines = rtl::wrap_rtl_for_width(def.bio, m.notebook_max_width, body_size);
        for line in bio_lines.iter().take(2) {
            if body_slot >= ENTITY_JOURNAL_BODIES.len() {
                break;
            }
            let bid = ENTITY_JOURNAL_BODIES[body_slot];
            body_slot += 1;
            if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(bid)) {
                tr.x = m.notebook_text_x;
                tr.y = y;
            }
            set_text(app, bid, line, COL_INK);
            y += body_gap;
        }

        let status_text = story::character_status_text(npc_idx, updates[npc_idx]);
        let status_lines = rtl::wrap_rtl_for_width(status_text, m.notebook_max_width, body_size);
        for line in status_lines.iter().take(2) {
            if body_slot >= ENTITY_JOURNAL_BODIES.len() {
                break;
            }
            let bid = ENTITY_JOURNAL_BODIES[body_slot];
            body_slot += 1;
            if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(bid)) {
                tr.x = m.notebook_text_x;
                tr.y = y;
            }
            set_text(app, bid, line, COL_MUTED);
            y += body_gap;
        }

        if npc_idx + 1 < end && card_idx < ENTITY_JOURNAL_DIVS.len() {
            let div_id = ENTITY_JOURNAL_DIVS[card_idx];
            if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(div_id)) {
                tr.x = m.axis_bar_center_x;
                tr.y = y + div_pad;
            }
            if let Ok(mut shape) = app.world_mut().get::<&mut ShapeSdf>(StableId::new(div_id)) {
                shape.fill[3] = 0.55;
            }
            y += after_div;
        }
    }
}

/// Render the ending motive reflection page.
pub fn apply_ending_motive_page(
    app: &mut GameApp,
    state: &crate::state::GameState,
    ending_num: u8,
    font_scale_pct: u8,
) {
    let m = layout::metrics(app);
    let s = (font_scale_pct.clamp(85, 130) as f32) / 100.0;
    let hdr_size = m.notebook_hdr_base_size * s;
    let body_size = m.ending_body_base_size * s;
    clear_notebook_slots(app, hdr_size, body_size);

    let line_step = m.ending_line_step.at(s);
    let para_gap = m.ending_para_gap.at(s);
    let hdr_gap = m.ending_hdr_gap.at(s);
    let mut y = m.ending_motive_y0;
    let mut body_slot = 0usize;

    if let Ok(mut tr) = app
        .world_mut()
        .get::<&mut Transform>(StableId::new(ENTITY_JOURNAL_HDRS[0]))
    {
        tr.x = m.notebook_text_x;
        tr.y = y;
    }
    set_text(
        app,
        ENTITY_JOURNAL_HDRS[0],
        story::UI_ENDING_MOTIVE_STARTED,
        COL_SPEAKER,
    );
    y += hdr_gap + 22.0;

    let Some(def) = story::motive_def(state.motive) else {
        for line in
            rtl::wrap_rtl_for_width(story::UI_MOTIVE_UNKNOWN, m.notebook_max_width, body_size)
        {
            if body_slot >= ENTITY_JOURNAL_BODIES.len() {
                break;
            }
            let bid = ENTITY_JOURNAL_BODIES[body_slot];
            body_slot += 1;
            if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(bid)) {
                tr.x = m.notebook_text_x;
                tr.y = y;
            }
            set_text(app, bid, &line, COL_MUTED);
            y += line_step;
        }
        return;
    };

    if let Ok(mut tr) = app
        .world_mut()
        .get::<&mut Transform>(StableId::new(ENTITY_JOURNAL_HDRS[1]))
    {
        tr.x = m.notebook_text_x;
        tr.y = y;
    }
    set_text(app, ENTITY_JOURNAL_HDRS[1], def.title, COL_POS);
    y += hdr_gap + 10.0;

    for line in rtl::wrap_rtl_for_width(def.whisper_tag, m.notebook_max_width, body_size)
        .into_iter()
        .take(2)
    {
        if body_slot >= ENTITY_JOURNAL_BODIES.len() {
            break;
        }
        let bid = ENTITY_JOURNAL_BODIES[body_slot];
        body_slot += 1;
        if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(bid)) {
            tr.x = m.notebook_text_x;
            tr.y = y;
        }
        set_text(app, bid, &line, COL_MUTED);
        y += line_step;
    }
    y += para_gap;

    if let Ok(mut tr) = app
        .world_mut()
        .get::<&mut Transform>(StableId::new(ENTITY_JOURNAL_DIVS[0]))
    {
        tr.x = m.axis_bar_center_x;
        tr.y = y;
    }
    if let Ok(mut shape) = app
        .world_mut()
        .get::<&mut ShapeSdf>(StableId::new(ENTITY_JOURNAL_DIVS[0]))
    {
        shape.fill[3] = 0.85;
    }
    y += 74.0;

    if let Ok(mut tr) = app
        .world_mut()
        .get::<&mut Transform>(StableId::new(ENTITY_JOURNAL_HDRS[2]))
    {
        tr.x = m.notebook_text_x;
        tr.y = y;
    }
    set_text(
        app,
        ENTITY_JOURNAL_HDRS[2],
        story::UI_ENDING_TENSION_LABEL,
        COL_SPEAKER,
    );
    y += hdr_gap + 12.0;

    let reflection = story::motive_reflection(state.motive, ending_num);
    for line in rtl::wrap_rtl_for_width(reflection, m.notebook_max_width, body_size)
        .into_iter()
        .take(6)
    {
        if body_slot >= ENTITY_JOURNAL_BODIES.len() {
            break;
        }
        let bid = ENTITY_JOURNAL_BODIES[body_slot];
        body_slot += 1;
        if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(bid)) {
            tr.x = m.notebook_text_x;
            tr.y = y;
        }
        set_text(app, bid, &line, COL_INK);
        y += line_step;
    }
}

/// Render the ending analysis page inside the shared parchment notebook frame:
/// 4 stacked RTL blocks with axis header (right), short outcome badge (left),
/// bipolar center-origin meter bar, and width-wrapped dynamic "why" explanation.
pub fn apply_ending_analysis_page(
    app: &mut GameApp,
    state: &crate::state::GameState,
    font_scale_pct: u8,
) {
    set_journal_visible(app, true);
    let m = layout::metrics(app);
    let s = (font_scale_pct.clamp(85, 130) as f32) / 100.0;
    let hdr_size = m.axis_hdr_base_size * s;
    let state_size = m.axis_state_base_size * s;
    let explain_size = m.axis_explain_base_size * s;
    let line_step = if s > 1.0 {
        m.ending_analysis_line_step_large
    } else {
        m.ending_analysis_line_step_small
    };

    for id in ENTITY_JOURNAL_BODIES {
        if let Ok(mut t) = app.world_mut().get::<&mut TextMsdf>(StableId::new(id)) {
            t.size = explain_size;
        }
        set_text(app, id, ".", COL_EMPTY);
    }

    for i in 0..4usize {
        let block_y = m.ending_analysis_block_y0 + (i as f32) * m.ending_analysis_block_step;
        let val = state.meters.value(i as u8);
        let outcome = crate::story_engine::axis_outcome_kind(val);
        let state_color = match outcome {
            2 => COL_POS,
            0 => COL_SPEAKER,
            _ => COL_MUTED,
        };

        // Top row: Axis name (right) + short outcome state badge (left)
        let hdr_id = ENTITY_JOURNAL_HDRS[i];
        if let Ok(mut t) = app.world_mut().get::<&mut TextMsdf>(StableId::new(hdr_id)) {
            t.size = hdr_size;
        }
        if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(hdr_id)) {
            tr.x = m.notebook_text_x;
            tr.y = block_y + m.ending_analysis_hdr_y_offset;
        }
        set_text(app, hdr_id, story::AXIS_LABELS[i], COL_SPEAKER);

        let st_id = ENTITY_AXIS_STATES[i];
        if let Ok(mut t) = app.world_mut().get::<&mut TextMsdf>(StableId::new(st_id)) {
            t.size = state_size;
        }
        if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(st_id)) {
            tr.x = m.axis_state_x;
            tr.y = block_y + m.ending_analysis_state_y_offset;
        }
        set_text(
            app,
            st_id,
            crate::story_engine::axis_state_label(i as u8, val),
            state_color,
        );

        // Middle row: Bipolar center-origin horizontal meter bar (right = positive, left = negative)
        let bar_y = block_y + m.ending_analysis_bar_y_offset;
        if let Ok(mut tr) = app
            .world_mut()
            .get::<&mut Transform>(StableId::new(ENTITY_AXIS_TRACKS[i]))
        {
            tr.x = m.axis_bar_center_x;
            tr.y = bar_y;
        }
        if let Ok(mut shape) = app
            .world_mut()
            .get::<&mut ShapeSdf>(StableId::new(ENTITY_AXIS_TRACKS[i]))
        {
            shape.size = m.axis_track_size;
            shape.corner_radius = m.axis_track_size[1] * 0.5;
            shape.border_width = 2.5;
            shape.z_layer = 16.2;
            shape.fill = COL_TRACK_FILL;
            shape.border = COL_WOOD_BORDER;
        }

        let half_w = m.axis_bar_half_w;
        let (fill_x, fill_w, fill_col) = if val > 0 {
            let w = (((val as f32) / 10.0) * half_w).max(22.0);
            (m.axis_bar_center_x + w * 0.5, w, COL_POS)
        } else if val < 0 {
            let w = (((-val as f32) / 10.0) * half_w).max(22.0);
            (m.axis_bar_center_x - w * 0.5, w, COL_SPEAKER)
        } else {
            (m.axis_bar_center_x, 22.0, COL_MUTED)
        };
        if let Ok(mut tr) = app
            .world_mut()
            .get::<&mut Transform>(StableId::new(ENTITY_AXIS_FILLS[i]))
        {
            tr.x = fill_x;
            tr.y = bar_y;
        }
        if let Ok(mut shape) = app
            .world_mut()
            .get::<&mut ShapeSdf>(StableId::new(ENTITY_AXIS_FILLS[i]))
        {
            shape.size[0] = fill_w;
            shape.size[1] = m.axis_fill_h;
            shape.fill = fill_col;
        }

        if let Ok(mut tr) = app
            .world_mut()
            .get::<&mut Transform>(StableId::new(ENTITY_AXIS_TICKS[i]))
        {
            tr.x = m.axis_bar_center_x;
            tr.y = bar_y;
        }
        if let Ok(mut shape) = app
            .world_mut()
            .get::<&mut ShapeSdf>(StableId::new(ENTITY_AXIS_TICKS[i]))
        {
            shape.size = m.axis_tick_size;
            shape.fill = COL_WOOD_BORDER;
        }

        // Bottom row: Right-aligned, width-wrapped dynamic explanation (up to 3 slots per axis)
        let explanation = crate::story_engine::axis_explanation(state, i as u8);
        let lines = rtl::wrap_rtl_for_width(&explanation, m.notebook_max_width, explain_size);
        let y0 = block_y + m.ending_analysis_explain_y_offset;
        for (li, line) in lines.iter().take(3).enumerate() {
            let bid = ENTITY_JOURNAL_BODIES[i * 3 + li];
            if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(bid)) {
                tr.x = m.notebook_text_x;
                tr.y = y0 + (li as f32) * line_step;
            }
            set_text(app, bid, line, COL_INK);
        }

        if i < 3 {
            let div_id = ENTITY_JOURNAL_DIVS[i];
            if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(div_id)) {
                tr.x = m.axis_bar_center_x;
                tr.y = block_y + m.ending_analysis_div_offset;
            }
            if let Ok(mut shape) = app.world_mut().get::<&mut ShapeSdf>(StableId::new(div_id)) {
                shape.fill[3] = 0.85;
            }
        }
    }
}

fn clear_notebook_slots(app: &mut GameApp, hdr_size: f32, body_size: f32) {
    set_journal_visible(app, true);
    hide_axis_analysis(app);
    for id in ENTITY_JOURNAL_DIVS {
        if let Ok(mut shape) = app.world_mut().get::<&mut ShapeSdf>(StableId::new(id)) {
            shape.fill[3] = 0.0;
        }
    }
    for id in ENTITY_JOURNAL_HDRS {
        if let Ok(mut t) = app.world_mut().get::<&mut TextMsdf>(StableId::new(id)) {
            t.size = hdr_size;
        }
        set_text(app, id, ".", COL_EMPTY);
    }
    for id in ENTITY_JOURNAL_BODIES {
        if let Ok(mut t) = app.world_mut().get::<&mut TextMsdf>(StableId::new(id)) {
            t.size = body_size;
        }
        set_text(app, id, ".", COL_EMPTY);
    }
}

/// Render the ending summary page inside the shared double-bordered parchment frame:
/// full-width right-aligned RTL ending paragraphs, subtle horizontal divider, brick-red
/// Tariq fate header + fate lines, and bottom-anchored divider + unlocked endings counter.
pub fn apply_ending_summary_page(
    app: &mut GameApp,
    ending_num: u8,
    tariq_state: u8,
    unlocked_count: u8,
    font_scale_pct: u8,
) {
    let m = layout::metrics(app);
    let s = (font_scale_pct.clamp(85, 130) as f32) / 100.0;
    let hdr_size = m.notebook_hdr_base_size * s;
    let body_size = m.ending_body_base_size * s;
    clear_notebook_slots(app, hdr_size, body_size);

    let ending = crate::story_engine::ending_def(ending_num);
    let line_step = m.ending_line_step.at(s);
    let para_gap = m.ending_para_gap.at(s);
    let hdr_gap = m.ending_hdr_gap.at(s);

    let mut y = m.ending_summary_y0;
    let mut slot = 0usize;
    for para in ending.body_logical {
        let lines = rtl::wrap_rtl_for_width(para, m.notebook_max_width, body_size);
        for line in lines {
            if slot >= ENTITY_JOURNAL_BODIES.len() {
                break;
            }
            let bid = ENTITY_JOURNAL_BODIES[slot];
            slot += 1;
            if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(bid)) {
                tr.x = m.notebook_text_x;
                tr.y = y;
            }
            set_text(app, bid, &line, COL_INK);
            y += line_step;
        }
        y += para_gap;
    }

    // Divider 0 separating ending narrative from Tariq's fate.
    let div0_y = y + 14.0;
    if let Ok(mut tr) = app
        .world_mut()
        .get::<&mut Transform>(StableId::new(ENTITY_JOURNAL_DIVS[0]))
    {
        tr.x = m.axis_bar_center_x;
        tr.y = div0_y;
    }
    if let Ok(mut shape) = app
        .world_mut()
        .get::<&mut ShapeSdf>(StableId::new(ENTITY_JOURNAL_DIVS[0]))
    {
        shape.fill[3] = 0.85;
    }

    y = div0_y + 72.0;
    if let Ok(mut tr) = app
        .world_mut()
        .get::<&mut Transform>(StableId::new(ENTITY_JOURNAL_HDRS[0]))
    {
        tr.x = m.notebook_text_x;
        tr.y = y;
    }
    set_text(
        app,
        ENTITY_JOURNAL_HDRS[0],
        story::UI_ENDING_TARIQ_LABEL,
        COL_SPEAKER,
    );
    y += hdr_gap;

    let tariq_fate = story::EPILOGUE_TARIQ[(tariq_state as usize).min(4)];
    for line in rtl::wrap_rtl_for_width(tariq_fate, m.notebook_max_width, body_size) {
        if slot >= ENTITY_JOURNAL_BODIES.len() {
            break;
        }
        let bid = ENTITY_JOURNAL_BODIES[slot];
        slot += 1;
        if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(bid)) {
            tr.x = m.notebook_text_x;
            tr.y = y;
        }
        set_text(app, bid, &line, COL_INK);
        y += line_step;
    }

    // Divider 1 + right-aligned unlocked endings progress anchored cleanly near frame bottom.
    if let Ok(mut tr) = app
        .world_mut()
        .get::<&mut Transform>(StableId::new(ENTITY_JOURNAL_DIVS[1]))
    {
        tr.x = m.axis_bar_center_x;
        tr.y = m.ending_summary_div1_y;
    }
    if let Ok(mut shape) = app
        .world_mut()
        .get::<&mut ShapeSdf>(StableId::new(ENTITY_JOURNAL_DIVS[1]))
    {
        shape.fill[3] = 0.85;
    }
    let prog_size = m.about_body_base_size * s;
    if let Ok(mut t) = app
        .world_mut()
        .get::<&mut TextMsdf>(StableId::new(ENTITY_JOURNAL_HDRS[1]))
    {
        t.size = prog_size;
    }
    if let Ok(mut tr) = app
        .world_mut()
        .get::<&mut Transform>(StableId::new(ENTITY_JOURNAL_HDRS[1]))
    {
        tr.x = m.notebook_text_x;
        tr.y = m.ending_summary_progress_y;
    }
    let unlocked = (unlocked_count as usize).min(6);
    set_text(
        app,
        ENTITY_JOURNAL_HDRS[1],
        story::ENDINGS_PROGRESS[unlocked],
        COL_MUTED,
    );
}

/// Render the ending glossary page inside the shared double-bordered parchment frame:
/// 4 stacked RTL blocks with brick-red concept headers, right-aligned wrapped definitions,
/// and thin horizontal dividers matching the dossier and analysis pages.
pub fn apply_ending_glossary_page(app: &mut GameApp, font_scale_pct: u8) {
    let m = layout::metrics(app);
    let s = (font_scale_pct.clamp(85, 130) as f32) / 100.0;
    let hdr_size = m.notebook_hdr_base_size * s;
    let body_size = m.glossary_body_base_size * s;
    clear_notebook_slots(app, hdr_size, body_size);

    let line_step = m.ending_glossary_line_step.at(s);
    let hdr_gap = m.ending_glossary_hdr_gap.at(s);
    let div_offset = m.ending_glossary_div_offset;

    for (i, item) in story::CONCEPTS_GLOSSARY.iter().take(4).enumerate() {
        let block_y = m.ending_glossary_block_y0 + (i as f32) * m.ending_glossary_block_step;
        let hdr_id = ENTITY_JOURNAL_HDRS[i];
        if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(hdr_id)) {
            tr.x = m.notebook_text_x;
            tr.y = block_y;
        }
        set_text(app, hdr_id, item.title, COL_SPEAKER);

        let lines = rtl::wrap_rtl_for_width(item.body, m.notebook_max_width, body_size);
        let y0 = block_y + hdr_gap;
        for (li, line) in lines.iter().take(3).enumerate() {
            let bid = ENTITY_JOURNAL_BODIES[i * 3 + li];
            if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(bid)) {
                tr.x = m.notebook_text_x;
                tr.y = y0 + (li as f32) * line_step;
            }
            set_text(app, bid, line, COL_INK);
        }

        if i < 3 {
            let div_id = ENTITY_JOURNAL_DIVS[i];
            if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(div_id)) {
                tr.x = m.axis_bar_center_x;
                tr.y = block_y + div_offset;
            }
            if let Ok(mut shape) = app.world_mut().get::<&mut ShapeSdf>(StableId::new(div_id)) {
                shape.fill[3] = 0.85;
            }
        }
    }
}

/// Render the about page inside the shared double-bordered parchment frame:
/// full-width right-aligned RTL paragraphs with a subtle divider before the controls guide.
pub fn apply_about_page(app: &mut GameApp, font_scale_pct: u8) {
    let m = layout::metrics(app);
    let s = (font_scale_pct.clamp(85, 130) as f32) / 100.0;
    let hdr_size = m.notebook_hdr_base_size * s;
    let body_size = m.about_body_base_size * s;
    clear_notebook_slots(app, hdr_size, body_size);

    let line_step = m.about_line_step.at(s);
    let para_gap = m.about_para_gap.at(s);
    let mut y = m.about_y0;
    let mut slot = 0usize;

    for (idx, para) in story::ABOUT_PARAS_LOGICAL.iter().enumerate() {
        if idx == 4 {
            let div_y = y + m.about_div_offset;
            if let Ok(mut tr) = app
                .world_mut()
                .get::<&mut Transform>(StableId::new(ENTITY_JOURNAL_DIVS[0]))
            {
                tr.x = m.axis_bar_center_x;
                tr.y = div_y;
            }
            if let Ok(mut shape) = app
                .world_mut()
                .get::<&mut ShapeSdf>(StableId::new(ENTITY_JOURNAL_DIVS[0]))
            {
                shape.fill[3] = 0.85;
            }
            y = div_y + m.about_after_div;
        }
        let color = if idx == 4 { COL_MUTED } else { COL_INK };
        for line in rtl::wrap_rtl_for_width(para, m.notebook_max_width, body_size) {
            if slot >= ENTITY_JOURNAL_BODIES.len() {
                break;
            }
            let bid = ENTITY_JOURNAL_BODIES[slot];
            slot += 1;
            if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(bid)) {
                tr.x = m.notebook_text_x;
                tr.y = y;
            }
            set_text(app, bid, &line, color);
            y += line_step;
        }
        if idx < 3 {
            y += para_gap;
        }
    }
}

pub fn hide_notify(app: &mut GameApp) {
    if let Ok(mut shape) = app
        .world_mut()
        .get::<&mut ShapeSdf>(StableId::new(ENTITY_NOTIFY_BG))
    {
        shape.fill[3] = 0.0;
        shape.border[3] = 0.0;
        shape.shadow_strength = 0.0;
    }
    if let Ok(mut shape) = app
        .world_mut()
        .get::<&mut ShapeSdf>(StableId::new(ENTITY_NOTIFY_ACCENT))
    {
        shape.fill[3] = 0.0;
    }
    for id in ENTITY_NOTIFY_LINES {
        set_text(app, id, ".", COL_EMPTY);
    }
}

/// Format logical-order Arabic notification text naming every updated person.
pub fn format_person_notify(mask: u8) -> String {
    let mut names = Vec::new();
    for (i, &short_name) in story::DOSSIER_SHORT_NAMES.iter().enumerate() {
        if (mask & (1 << i)) != 0 {
            names.push(short_name);
        }
    }
    match names.len() {
        0 => String::new(),
        1 => format!("{} {}", story::UI_NOTIFY_PERSON_ONE, names[0]),
        _ => format!(
            "{} {}",
            story::UI_NOTIFY_PERSON_MANY,
            names.join("\u{060C} ")
        ),
    }
}

/// Format logical-order Arabic notification text for newly written journal entries.
pub fn format_journal_notify(count: u8) -> String {
    match count {
        0 => String::new(),
        1 => story::UI_NOTIFY_JOURNAL_ONE.to_owned(),
        n => format!("{} {n}", story::UI_NOTIFY_JOURNAL_PREFIX),
    }
}

/// Render the transient Stardew parchment notification banner beneath `top_bar`.
/// Stays strictly above character portrait tops (`y >= 447`) even at `font_scale = 130`.
pub fn apply_notify_toast(
    app: &mut GameApp,
    journal_count: u8,
    persons_mask: u8,
    font_scale_pct: u8,
    alpha: f32,
) {
    let a = alpha.clamp(0.0, 1.0);
    let mask = persons_mask & 0x7f;
    if a <= 0.01 || (journal_count == 0 && mask == 0) {
        hide_notify(app);
        return;
    }
    let m = layout::metrics(app);
    let s = ((font_scale_pct.clamp(85, 130) as f32) / 100.0).min(1.18);
    let size_primary = m.notify_line1_base_size * s;
    let size_secondary = m.notify_line2_base_size * s;

    let mut rows: Vec<(String, [f32; 4], f32)> = Vec::with_capacity(3);
    let person_msg = format_person_notify(mask);
    if !person_msg.is_empty() {
        let max_p = if journal_count > 0 { 2 } else { 3 };
        for line in rtl::wrap_rtl_for_width(&person_msg, m.notify_max_width, size_primary)
            .into_iter()
            .take(max_p)
        {
            rows.push((
                line,
                [
                    COL_SPEAKER[0],
                    COL_SPEAKER[1],
                    COL_SPEAKER[2],
                    COL_SPEAKER[3] * a,
                ],
                size_primary,
            ));
        }
    }
    let journal_msg = format_journal_notify(journal_count);
    if !journal_msg.is_empty() && rows.len() < 3 {
        let base_col = if person_msg.is_empty() {
            COL_SPEAKER
        } else {
            COL_INK
        };
        let sz = if person_msg.is_empty() {
            size_primary
        } else {
            size_secondary
        };
        if let Some(line) = rtl::wrap_rtl_for_width(&journal_msg, m.notify_max_width, sz)
            .into_iter()
            .next()
        {
            rows.push((
                line,
                [base_col[0], base_col[1], base_col[2], base_col[3] * a],
                sz,
            ));
        }
    }
    if rows.is_empty() {
        hide_notify(app);
        return;
    }

    let line_step = match rows.len() {
        1 => 0.0,
        _ => m.notify_line_step.at(s),
    };
    let card_h = m.notify_card_heights[rows.len().saturating_sub(1).min(2)];
    let card_y = m.notify_card_top + card_h * 0.5;
    if let Ok(mut tr) = app
        .world_mut()
        .get::<&mut Transform>(StableId::new(ENTITY_NOTIFY_BG))
    {
        tr.x = m.notify_center_x;
        tr.y = card_y;
    }
    if let Ok(mut shape) = app
        .world_mut()
        .get::<&mut ShapeSdf>(StableId::new(ENTITY_NOTIFY_BG))
    {
        shape.size = [m.notify_card_width, card_h];
        shape.fill[3] = 0.96 * a;
        shape.border[3] = 1.0 * a;
        shape.shadow_strength = 0.28 * a;
    }
    if let Ok(mut tr) = app
        .world_mut()
        .get::<&mut Transform>(StableId::new(ENTITY_NOTIFY_ACCENT))
    {
        tr.x = m.notify_accent_x;
        tr.y = card_y;
    }
    if let Ok(mut shape) = app
        .world_mut()
        .get::<&mut ShapeSdf>(StableId::new(ENTITY_NOTIFY_ACCENT))
    {
        shape.size = [8.0, (card_h - 28.0).max(24.0)];
        shape.fill[3] = 0.95 * a;
    }

    let first_y = match rows.len() {
        1 => card_y - 2.0,
        2 => card_y - line_step * 0.5 - 2.0,
        _ => card_y - line_step - 2.0,
    };
    for (i, &id) in ENTITY_NOTIFY_LINES.iter().enumerate() {
        if let Some((text, color, sz)) = rows.get(i) {
            if let Ok(mut t) = app.world_mut().get::<&mut TextMsdf>(StableId::new(id)) {
                t.size = *sz;
            }
            if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(id)) {
                tr.x = m.notify_text_x;
                tr.y = first_y + (i as f32) * line_step;
            }
            set_text(app, id, text, *color);
        } else {
            set_text(app, id, ".", COL_EMPTY);
        }
    }
}

pub fn clear_notebook_for_gallery(app: &mut GameApp) {
    let m = layout::metrics(app);
    clear_notebook_slots(app, m.notebook_hdr_base_size, m.modal_body_base_size);
    hide_ending_modal_portrait(app);
}

pub fn modal_visible_rows(_font_scale_pct: u8) -> usize {
    layout::PORTRAIT.modal_visible_rows
}

pub struct EndingModalRenderData<'a> {
    pub is_locked: bool,
    pub show_portrait_box: bool,
    pub cover_frame: Option<&'static str>,
    pub portrait: Option<(&'a str, u8)>,
    pub title_lines: &'a [String],
    pub timestamp_lines: &'a [String],
    pub body_lines: &'a [String],
    pub scroll_line: usize,
    pub visible_rows: usize,
}

/// Render the unlocked or masked locked ending modal inside the shared parchment frame.
pub fn apply_ending_modal(app: &mut GameApp, data: &EndingModalRenderData<'_>, font_scale_pct: u8) {
    let m = layout::metrics(app);
    let s = (font_scale_pct.clamp(85, 130) as f32) / 100.0;
    let title_size = m.modal_title_base_size * s;
    let ts_size = m.modal_ts_base_size * s;
    let body_size = m.modal_body_base_size * s;
    clear_notebook_slots(app, title_size, body_size);
    hide_ending_modal_portrait(app);

    if data.show_portrait_box {
        let (box_cx, box_cy) = m.modal_portrait_box_center;
        if let Ok(mut tr) = app
            .world_mut()
            .get::<&mut Transform>(StableId::new(ENTITY_AXIS_TRACKS[0]))
        {
            tr.x = box_cx;
            tr.y = box_cy;
        }
        if let Ok(mut shape) = app
            .world_mut()
            .get::<&mut ShapeSdf>(StableId::new(ENTITY_AXIS_TRACKS[0]))
        {
            shape.size = m.modal_portrait_box_size;
            shape.corner_radius = 12.0;
            shape.border_width = 4.0;
            shape.z_layer = 17.2;
            shape.fill = [0.9490, 0.9059, 0.8078, 1.0];
            shape.border = COL_WOOD_BORDER;
        }
        if data.is_locked {
            for (row_idx, &id) in ENTITY_AXIS_STATES.iter().enumerate() {
                if let Ok(mut t) = app.world_mut().get::<&mut TextMsdf>(StableId::new(id)) {
                    t.size = m.modal_locked_mask_size;
                    t.align = TextAlign::Center;
                }
                if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(id)) {
                    tr.x = m.modal_locked_mask_center_x;
                    tr.y = m.modal_locked_mask_y0 + (row_idx as f32) * m.modal_locked_mask_step;
                }
                set_text(app, id, story::UI_LOCKED_PORTRAIT_MASK, COL_MUTED);
            }
        } else if let Some(cover_frame) = data.cover_frame {
            if let Ok(mut tr) = app
                .world_mut()
                .get::<&mut Transform>(StableId::new(ENTITY_MODAL_PORTRAIT))
            {
                tr.x = m.modal_portrait_sprite_center.0;
                tr.y = m.modal_portrait_sprite_center.1;
                tr.scale_x = m.modal_portrait_sprite_scale;
                tr.scale_y = m.modal_portrait_sprite_scale;
            }
            if let Ok(mut sprite) = app
                .world_mut()
                .get::<&mut SpriteRenderer>(StableId::new(ENTITY_MODAL_PORTRAIT))
            {
                let next_atlas = art::atlas_with_prefix(&sprite.atlas, art::ENDINGS_ATLAS_FILE);
                if sprite.atlas != next_atlas {
                    sprite.atlas = next_atlas;
                }
                sprite.frame.clear();
                sprite.frame.push_str(cover_frame);
                sprite.color = [1.0, 1.0, 1.0, 1.0];
            }
        } else if let Some((portrait, expr)) = data.portrait {
            let suffix = art::expr_suffix(expr);
            if let Ok(mut tr) = app
                .world_mut()
                .get::<&mut Transform>(StableId::new(ENTITY_MODAL_PORTRAIT))
            {
                tr.x = m.modal_portrait_sprite_center.0;
                tr.y = m.modal_portrait_sprite_center.1;
                tr.scale_x = 0.72;
                tr.scale_y = 0.72;
            }
            if let Ok(mut sprite) = app
                .world_mut()
                .get::<&mut SpriteRenderer>(StableId::new(ENTITY_MODAL_PORTRAIT))
            {
                let next_atlas = art::atlas_with_prefix(&sprite.atlas, art::PORTRAITS_ATLAS_FILE);
                if sprite.atlas != next_atlas {
                    sprite.atlas = next_atlas;
                }
                sprite.frame.clear();
                sprite.frame.push_str(portrait);
                sprite.frame.push('_');
                sprite.frame.push_str(suffix);
                sprite.color = [1.0, 1.0, 1.0, 1.0];
            }
        }
    }

    let title_color = if data.is_locked { COL_INK } else { COL_SPEAKER };
    let title_step = m.modal_title_step_base * s.min(1.15);
    for (idx, line) in data.title_lines.iter().take(2).enumerate() {
        let hid = ENTITY_JOURNAL_HDRS[idx];
        if let Ok(mut t) = app.world_mut().get::<&mut TextMsdf>(StableId::new(hid)) {
            t.size = title_size;
        }
        if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(hid)) {
            tr.x = m.notebook_text_x;
            tr.y = m.modal_title_y0 + (idx as f32) * title_step;
        }
        set_text(app, hid, line, title_color);
    }

    let ts_y0 = if data.title_lines.len() > 1 {
        m.modal_ts_y0_double
    } else {
        m.modal_ts_y0_single
    };
    let ts_step = m.modal_ts_step_base * s.min(1.15);
    for (idx, line) in data.timestamp_lines.iter().take(2).enumerate() {
        let hid = ENTITY_JOURNAL_HDRS[2 + idx];
        if let Ok(mut t) = app.world_mut().get::<&mut TextMsdf>(StableId::new(hid)) {
            t.size = ts_size;
        }
        if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(hid)) {
            tr.x = m.notebook_text_x;
            tr.y = ts_y0 + (idx as f32) * ts_step;
        }
        set_text(app, hid, line, COL_MUTED);
    }

    if let Ok(mut tr) = app
        .world_mut()
        .get::<&mut Transform>(StableId::new(ENTITY_JOURNAL_DIVS[0]))
    {
        tr.x = m.axis_bar_center_x;
        tr.y = m.modal_divider_y;
    }
    if let Ok(mut shape) = app
        .world_mut()
        .get::<&mut ShapeSdf>(StableId::new(ENTITY_JOURNAL_DIVS[0]))
    {
        shape.fill[3] = 0.85;
    }

    let line_step = m.modal_line_step.at(s);
    let y0 = m.modal_body_y0;
    let rows = data.visible_rows.min(ENTITY_JOURNAL_BODIES.len());
    for (slot_idx, line) in data
        .body_lines
        .iter()
        .skip(data.scroll_line)
        .take(rows)
        .enumerate()
    {
        let bid = ENTITY_JOURNAL_BODIES[slot_idx];
        if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(bid)) {
            tr.x = m.notebook_text_x;
            tr.y = y0 + (slot_idx as f32) * line_step;
        }
        if line.is_empty() {
            set_text(app, bid, ".", COL_EMPTY);
        } else {
            set_text(app, bid, line, COL_INK);
        }
    }
}
