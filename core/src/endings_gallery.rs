//! Ending modal body composition for unlocked extras and locked hints.
use crate::generated::story_shaped as story;
use crate::rtl;
use crate::state::masked_qmark_count;
use crate::storage::EndingReachRecord;
use crate::world;

/// Append unlocked motives (when recorded) and the unlocked badge to a modal body.
pub fn append_unlocked_extras(
    body_lines: &mut Vec<String>,
    record: &EndingReachRecord,
    body_size: f32,
) {
    let mask = record.reached_motives & 0b111;
    if mask != 0 {
        body_lines.push(String::new());
        body_lines.extend(rtl::wrap_rtl_for_width(
            story::UI_ENDING_MOTIVES_LABEL_LOGICAL,
            world::NOTEBOOK_MAX_WIDTH,
            body_size,
        ));
        for idx in 0..3u8 {
            if mask & (1 << idx) == 0 {
                continue;
            }
            if let Some(def) = story::motive_def(idx + 1) {
                let line = format!("«{}»", def.title_logical);
                body_lines.extend(rtl::wrap_rtl_for_width(
                    &line,
                    world::NOTEBOOK_MAX_WIDTH,
                    body_size,
                ));
            }
        }
    }
    body_lines.push(String::new());
    body_lines.extend(rtl::wrap_rtl_for_width(
        story::UI_ENDING_UNLOCKED_BADGE_LOGICAL,
        world::NOTEBOOK_MAX_WIDTH,
        body_size,
    ));
}

/// Build the locked-ending modal body: locked badge, atmospheric hint, and masked qmarks.
pub fn locked_body_lines(def: &story::EndingDef, body_size: f32) -> Vec<String> {
    let mut body_lines = rtl::wrap_rtl_for_width(
        story::UI_ENDING_LOCKED_BADGE_LOGICAL,
        world::NOTEBOOK_MAX_WIDTH,
        body_size,
    );
    body_lines.push(String::new());
    body_lines.extend(rtl::wrap_rtl_for_width(
        story::UI_ENDING_LOCKED_HINT_LABEL_LOGICAL,
        world::NOTEBOOK_MAX_WIDTH,
        body_size,
    ));
    body_lines.extend(rtl::wrap_rtl_for_width(
        def.hint_logical,
        world::NOTEBOOK_MAX_WIDTH,
        body_size,
    ));
    body_lines.push(String::new());
    let body_q = masked_qmark_count(def.id, "body", def.reference_recap_chars);
    body_lines.extend(rtl::wrap_qmarks_for_width(
        body_q,
        world::NOTEBOOK_MAX_WIDTH,
        body_size,
    ));
    body_lines
}
