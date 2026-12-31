//! Pure narrative flow helpers shared by the runtime and unit tests.
use crate::generated::story_shaped as story;
use crate::state::GameState;

pub const MAX_FILTER_BEATS: usize = 16;
pub const MAX_VISIBLE_CHOICES: usize = 4;

#[derive(Clone, Copy)]
pub struct ActiveScene {
    pub title: &'static str,
    pub day: u8,
    pub act: u8,
    pub bg: &'static str,
    pub location: &'static str,
    pub ending_trigger: bool,
    pub beats: &'static [story::BeatDef],
    pub choices: &'static [story::ChoiceDef],
    pub is_alt: bool,
    pub timer: Option<&'static story::TimerDef>,
}

/// Conditional alternate event selector driven by prior player decisions.
pub fn use_alt_branch(scene_idx: usize, state: &GameState) -> bool {
    match scene_idx {
        // Day 8 (Scene 07): Workshop Meeting if rejected Mansour & kept S03 letters sealed
        7 => state.trust.mansour < 0 && !state.flag(story::FLAG_OPENED_LETTER_S03),
        // Day 15 (Scene 13): Clinic Medicine Crisis if protected mail & balanced council
        13 => state.meters.boundaries_vs_intrusion >= 2 && state.ruler == 3,
        // Day 16 (Scene 14): Workers' Strike if balanced council
        14 => state.ruler == 3,
        // Day 19 (Scene 16): Prevented Sabotage if transparent & principled station
        16 => {
            state.ruler == 3
                && !state.flag(story::FLAG_TOOK_CAIRO_DEAL)
                && state.meters.justice_vs_ego >= 2
                && state.meters.boundaries_vs_intrusion >= 2
        }
        _ => false,
    }
}

pub fn current_scene(state: &GameState) -> ActiveScene {
    let idx = (state.scene as usize).min(story::TOTAL_SCENES - 1);
    let base = &story::SCENES[idx];
    if use_alt_branch(idx, state)
        && let Some(alt) = base.alt
    {
        return ActiveScene {
            title: alt.title,
            day: base.day,
            act: base.act,
            bg: alt.bg,
            location: alt.location,
            ending_trigger: base.ending_trigger,
            beats: alt.beats,
            choices: alt.choices,
            is_alt: true,
            timer: None,
        };
    }
    ActiveScene {
        title: base.title,
        day: base.day,
        act: base.act,
        bg: base.bg,
        location: base.location,
        ending_trigger: base.ending_trigger,
        beats: base.beats,
        choices: base.choices,
        is_alt: false,
        timer: base.timer,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct BeatFilter {
    pub indices: [u8; MAX_FILTER_BEATS],
    pub len: usize,
}

impl BeatFilter {
    #[cfg(test)]
    pub fn new(scene: &story::SceneDef, ruler: u8, tariq: u8) -> Self {
        let mut indices = [0u8; MAX_FILTER_BEATS];
        let mut len = 0usize;
        for (i, beat) in scene.beats.iter().enumerate() {
            if len >= MAX_FILTER_BEATS {
                break;
            }
            if story::scene_variant_matches(beat.variant, ruler, tariq) {
                indices[len] = i as u8;
                len += 1;
            }
        }
        Self { indices, len }
    }

    pub fn for_beats(beats: &[story::BeatDef], state: &GameState) -> Self {
        let mut indices = [0u8; MAX_FILTER_BEATS];
        let mut len = 0usize;
        for (i, beat) in beats.iter().enumerate() {
            if len >= MAX_FILTER_BEATS {
                break;
            }
            if story::scene_variant_matches_state(beat.variant, state) {
                indices[len] = i as u8;
                len += 1;
            }
        }
        Self { indices, len }
    }

    #[cfg(test)]
    pub fn beat<'a>(&self, scene: &'a story::SceneDef, pos: usize) -> Option<&'a story::BeatDef> {
        if pos >= self.len {
            return None;
        }
        scene.beats.get(self.indices[pos] as usize)
    }

    pub fn beat_from<'a>(
        &self,
        beats: &'a [story::BeatDef],
        pos: usize,
    ) -> Option<&'a story::BeatDef> {
        if pos >= self.len {
            return None;
        }
        beats.get(self.indices[pos] as usize)
    }

    pub fn len(&self) -> usize {
        self.len
    }
}

/// Map visible choice slot -> original authored choice index.
pub fn visible_choices(
    choices: &[story::ChoiceDef],
    state: &GameState,
) -> [Option<usize>; MAX_VISIBLE_CHOICES] {
    let mut out = [None; MAX_VISIBLE_CHOICES];
    let mut slot = 0usize;
    for (i, choice) in choices.iter().enumerate() {
        if slot >= MAX_VISIBLE_CHOICES {
            break;
        }
        if choice.requires_took_deal && !state.flag(story::FLAG_TOOK_CAIRO_DEAL) {
            continue;
        }
        if choice.requires_motive != 0 && state.motive != choice.requires_motive {
            continue;
        }
        out[slot] = Some(i);
        slot += 1;
    }
    out
}

#[cfg(test)]
pub fn visible_choice_count(choices: &[story::ChoiceDef], state: &GameState) -> usize {
    visible_choices(choices, state).iter().flatten().count()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flow {
    Stay,
    NextScene,
    Ending(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChoiceOutcome {
    pub flow: Flow,
    pub journal_added: u8,
    pub updated_npcs_mask: u8,
}

/// Resolve a visible choice slot (0-based among currently shown choices).
#[cfg(test)]
pub fn choose(state: &mut GameState, choice_pos: usize) -> Flow {
    choose_with_outcome(state, choice_pos).flow
}

/// Resolve a visible choice slot and report actual journal entries and NPCs updated.
pub fn choose_with_outcome(state: &mut GameState, choice_pos: usize) -> ChoiceOutcome {
    let stay = ChoiceOutcome {
        flow: Flow::Stay,
        journal_added: 0,
        updated_npcs_mask: 0,
    };
    let scene_idx = state.scene as usize;
    if scene_idx >= story::TOTAL_SCENES {
        return stay;
    }
    let scene = current_scene(state);
    let visible = visible_choices(scene.choices, state);
    let Some(Some(orig)) = visible.get(choice_pos).copied() else {
        return stay;
    };
    let Some(choice) = scene.choices.get(orig) else {
        return stay;
    };
    let mansour_idx = story::CHARACTER_DOSSIER
        .iter()
        .position(|c| c.id == "mansour");
    let prev_chars = state.character_updates;
    state.record_choice(scene_idx as u8, orig as u8);
    let journal_added = state.apply_choice_with_counts(choice);
    // In Scene 13 (main branch), cn_mansour_s13_press only applies when Mansour actually rules.
    if scene_idx == 13
        && !scene.is_alt
        && state.ruler != 2
        && let Some(i) = mansour_idx
    {
        state.character_updates[i] = prev_chars[i];
    }
    let mut updated_npcs_mask = 0u8;
    for (i, (&after, &before)) in state
        .character_updates
        .iter()
        .zip(prev_chars.iter())
        .enumerate()
    {
        if after != before && i < 7 {
            updated_npcs_mask |= 1 << i;
        }
    }
    state.unread_persons_mask |= updated_npcs_mask;
    if scene_idx == 16 && scene.is_alt {
        state.flags |= story::FLAG_SAVED_PEOPLE_FIRE | story::FLAG_S16_PREVENTED;
    }
    // Immediate early exit when the player boards the night boat at Scene 15.
    if scene_idx == 15 && state.flag(story::FLAG_ESCAPE_NIGHT) {
        state.unlocked_endings |= 1 << 3;
        return ChoiceOutcome {
            flow: Flow::Ending(4),
            journal_added,
            updated_npcs_mask,
        };
    }
    if scene.ending_trigger || scene_idx + 1 >= story::TOTAL_SCENES {
        let ending = state.resolve_ending();
        state.unlocked_endings |= 1 << (ending - 1);
        return ChoiceOutcome {
            flow: Flow::Ending(ending),
            journal_added,
            updated_npcs_mask,
        };
    }
    state.scene = (scene_idx + 1) as u8;
    state.sync_scene_meta();
    state.beat = 0;
    state.max_beat_reached = 0;
    ChoiceOutcome {
        flow: Flow::NextScene,
        journal_added,
        updated_npcs_mask,
    }
}

/// Resolve a crisis timeout on the active timed scene and advance.
pub fn apply_timeout(state: &mut GameState) -> ChoiceOutcome {
    let stay = ChoiceOutcome {
        flow: Flow::Stay,
        journal_added: 0,
        updated_npcs_mask: 0,
    };
    let scene_idx = state.scene as usize;
    if scene_idx >= story::TOTAL_SCENES || state.epilogue_ending != 0 {
        return stay;
    }
    let scene = current_scene(state);
    let Some(timer) = scene.timer else {
        return stay;
    };
    let prev_chars = state.character_updates;
    state.record_timeout(scene_idx as u8);
    let journal_added = state.apply_timeout_with_counts(&timer.outcome);
    let mut updated_npcs_mask = 0u8;
    for (i, (&after, &before)) in state
        .character_updates
        .iter()
        .zip(prev_chars.iter())
        .enumerate()
    {
        if after != before && i < 7 {
            updated_npcs_mask |= 1 << i;
        }
    }
    state.unread_persons_mask |= updated_npcs_mask;
    if scene.ending_trigger || scene_idx + 1 >= story::TOTAL_SCENES {
        let ending = state.resolve_ending();
        state.unlocked_endings |= 1 << (ending - 1);
        return ChoiceOutcome {
            flow: Flow::Ending(ending),
            journal_added,
            updated_npcs_mask,
        };
    }
    state.scene = (scene_idx + 1) as u8;
    state.sync_scene_meta();
    state.beat = 0;
    state.max_beat_reached = 0;
    ChoiceOutcome {
        flow: Flow::NextScene,
        journal_added,
        updated_npcs_mask,
    }
}

pub fn ending_def(number: u8) -> &'static story::EndingDef {
    let idx = (number.clamp(1, 6) - 1) as usize;
    &story::ENDINGS[idx]
}

pub const EPILOGUE_BEATS: usize = 3;
pub const MAX_PARAGRAPHS: usize = 3;

#[derive(Clone, Copy)]
pub struct BeatView {
    pub speaker_label: &'static str,
    pub portrait: &'static str,
    pub expr: u8,
    pub paragraphs: [&'static str; MAX_PARAGRAPHS],
    pub para_count: usize,
}

impl BeatView {
    pub fn paragraphs(&self) -> &[&'static str] {
        &self.paragraphs[..self.para_count]
    }

    pub fn total_chars(&self) -> usize {
        self.paragraphs().iter().map(|p| p.chars().count()).sum()
    }
}

pub fn epilogue_beat(ending_num: u8, beat_idx: usize, state: &GameState) -> BeatView {
    let ending = ending_def(ending_num);
    let mut paragraphs = [""; MAX_PARAGRAPHS];
    let beats = if ending_num == 4
        && state.flag(story::FLAG_ESCAPE_NIGHT)
        && !ending.epilogue_early_beats.is_empty()
    {
        ending.epilogue_early_beats
    } else {
        ending.epilogue_beats
    };
    if let Some(b) = beats.get(beat_idx)
        && beat_idx < 2
    {
        paragraphs[0] = b.text;
        let speaker_label = if b.speaker.is_empty() {
            ending.title
        } else {
            story::character_name(b.speaker)
        };
        return BeatView {
            speaker_label,
            portrait: b.portrait,
            expr: b.expr,
            paragraphs,
            para_count: 1,
        };
    }
    let tariq_idx = (state.tariq as usize).min(4);
    let salem_idx = usize::from(state.flag(story::FLAG_SALEM_ARRESTED));
    let amina_idx = usize::from(state.flag(story::FLAG_OPENED_AMINA));
    paragraphs[0] = story::EPILOGUE_TARIQ[tariq_idx];
    paragraphs[1] = story::EPILOGUE_SALEM[salem_idx];
    paragraphs[2] = story::EPILOGUE_AMINA[amina_idx];
    BeatView {
        speaker_label: ending.title,
        portrait: "",
        expr: 0,
        paragraphs,
        para_count: 3,
    }
}

pub fn active_beat(state: &GameState, filter: &BeatFilter, beat_idx: usize) -> Option<BeatView> {
    if state.epilogue_ending != 0 {
        return Some(epilogue_beat(state.epilogue_ending, beat_idx, state));
    }
    let scene = current_scene(state);
    let b = filter.beat_from(scene.beats, beat_idx)?;
    let mut paragraphs = [""; MAX_PARAGRAPHS];
    paragraphs[0] = b.text;
    let speaker_label = if b.speaker.is_empty() {
        scene.title
    } else {
        story::character_name(b.speaker)
    };
    Some(BeatView {
        speaker_label,
        portrait: b.portrait,
        expr: b.expr,
        paragraphs,
        para_count: 1,
    })
}

/// 0 = negative pole (<= -2), 1 = balanced (-1..=1), 2 = positive pole (>= 2).
pub fn axis_outcome_kind(val: i8) -> u8 {
    if val >= 2 {
        2
    } else if val <= -2 {
        0
    } else {
        1
    }
}

pub fn axis_state_label(axis: u8, val: i8) -> &'static str {
    let idx = (axis as usize).min(3);
    match axis_outcome_kind(val) {
        2 => story::AXIS_STATE_POS[idx],
        0 => story::AXIS_STATE_NEG[idx],
        _ => story::AXIS_STATE_MID[idx],
    }
}

pub(crate) fn scene_was_alt(state: &GameState, scene: u8) -> bool {
    match scene {
        7 => state.flag(story::FLAG_S07_WORKSHOP),
        13 => state.flag(story::FLAG_S13_CLINIC),
        14 => state.flag(story::FLAG_S14_STRIKE),
        16 => state.flag(story::FLAG_S16_PREVENTED),
        _ => false,
    }
}

/// Build a concise logical-order shaped Arabic explanation naming up to 2 actual
/// recorded decisions from `state.history` that drove this axis's outcome.
pub fn axis_explanation(state: &GameState, axis: u8) -> String {
    let mut matched: Vec<(u8, &'static story::AxisReasonDef)> = Vec::new();
    for &entry in state.history.iter().rev() {
        let scene = (entry >> 4) as u8;
        let choice = (entry & 0x0f) as u8;
        let is_alt = scene_was_alt(state, scene);
        if matched.iter().any(|(s, _)| *s == scene) {
            continue;
        }
        let Some(scene_def) = story::SCENES.get(scene as usize) else {
            continue;
        };
        if let Some(reason) = story::AXIS_REASONS.iter().find(|r| {
            r.scene_id == scene_def.id && r.is_alt == is_alt && r.choice == choice && r.axis == axis
        }) {
            matched.push((scene, reason));
        }
    }

    if matched.is_empty() {
        return story::UI_AXIS_REASON_FALLBACK.to_owned();
    }

    let val = state.meters.value(axis);
    let mut chosen: Vec<(u8, &'static story::AxisReasonDef)> = Vec::with_capacity(2);
    match axis_outcome_kind(val) {
        2 => {
            let mut pos: Vec<_> = matched
                .iter()
                .copied()
                .filter(|(_, r)| r.delta > 0)
                .collect();
            pos.sort_by(|(sa, a), (sb, b)| b.delta.cmp(&a.delta).then(sb.cmp(sa)));
            for item in pos.into_iter().take(2) {
                chosen.push(item);
            }
        }
        0 => {
            let mut neg: Vec<_> = matched
                .iter()
                .copied()
                .filter(|(_, r)| r.delta < 0)
                .collect();
            neg.sort_by(|(sa, a), (sb, b)| a.delta.cmp(&b.delta).then(sb.cmp(sa)));
            for item in neg.into_iter().take(2) {
                chosen.push(item);
            }
        }
        _ => {
            let mut pos: Vec<_> = matched
                .iter()
                .copied()
                .filter(|(_, r)| r.delta > 0)
                .collect();
            let mut neg: Vec<_> = matched
                .iter()
                .copied()
                .filter(|(_, r)| r.delta < 0)
                .collect();
            pos.sort_by(|(sa, a), (sb, b)| b.delta.cmp(&a.delta).then(sb.cmp(sa)));
            neg.sort_by(|(sa, a), (sb, b)| a.delta.cmp(&b.delta).then(sb.cmp(sa)));
            if let Some(p) = pos.first() {
                chosen.push(*p);
            }
            if let Some(n) = neg.first() {
                chosen.push(*n);
            }
        }
    }

    if chosen.len() < 2 {
        let mut rest: Vec<_> = matched
            .iter()
            .copied()
            .filter(|(s, _)| !chosen.iter().any(|(cs, _)| cs == s))
            .collect();
        rest.sort_by(|(sa, a), (sb, b)| b.delta.abs().cmp(&a.delta.abs()).then(sb.cmp(sa)));
        for item in rest {
            if chosen.len() >= 2 {
                break;
            }
            chosen.push(item);
        }
    }

    // Use isolated Presentation Form-B waw (U+FEED) so every glyph exists in the baked MSDF font.
    match chosen.len() {
        1 => format!("{} {}.", story::UI_AXIS_REASON_PREFIX, chosen[0].1.text),
        _ => format!(
            "{} {}\u{060C} \u{FEED}{}.",
            story::UI_AXIS_REASON_PREFIX,
            chosen[0].1.text,
            chosen[1].1.text
        ),
    }
}
