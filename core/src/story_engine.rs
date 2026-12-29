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
}

/// Conditional alternate event selector driven by prior player decisions.
pub fn use_alt_branch(scene_idx: usize, state: &GameState) -> bool {
    match scene_idx {
        // Day 8 (Scene 07): Workshop Meeting if rejected Mansour & kept S03 letters sealed
        6 => state.trust.mansour < 0 && !state.flag(story::FLAG_OPENED_LETTER_S03),
        // Day 15 (Scene 13): Clinic Medicine Crisis if protected mail & balanced council
        12 => state.meters.boundaries_vs_intrusion >= 2 && state.ruler == 3,
        // Day 16 (Scene 14): Workers' Strike if balanced council
        13 => state.ruler == 3,
        // Day 19 (Scene 16): Prevented Sabotage if transparent & principled station
        15 => {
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

/// Resolve a visible choice slot (0-based among currently shown choices).
pub fn choose(state: &mut GameState, choice_pos: usize) -> Flow {
    let scene_idx = state.scene as usize;
    if scene_idx >= story::TOTAL_SCENES {
        return Flow::Stay;
    }
    let scene = current_scene(state);
    let visible = visible_choices(scene.choices, state);
    let Some(Some(orig)) = visible.get(choice_pos).copied() else {
        return Flow::Stay;
    };
    let Some(choice) = scene.choices.get(orig) else {
        return Flow::Stay;
    };
    let mansour_idx = story::CHARACTER_DOSSIER
        .iter()
        .position(|c| c.id == "mansour");
    let prev_mansour_note = mansour_idx.map(|i| state.character_updates[i]);
    state.record_choice(scene_idx as u8, orig as u8);
    state.apply_choice(choice);
    // In Scene 13 (main branch), cn_mansour_s13_press only applies when Mansour actually rules.
    if scene_idx == 12
        && !scene.is_alt
        && state.ruler != 2
        && let (Some(i), Some(prev)) = (mansour_idx, prev_mansour_note)
    {
        state.character_updates[i] = prev;
    }
    if scene_idx == 15 && scene.is_alt {
        state.flags |= story::FLAG_SAVED_PEOPLE_FIRE | story::FLAG_S16_PREVENTED;
    }
    if scene.ending_trigger || scene_idx + 1 >= story::TOTAL_SCENES {
        let ending = state.resolve_ending();
        state.unlocked_endings |= 1 << (ending - 1);
        return Flow::Ending(ending);
    }
    state.scene = (scene_idx + 1) as u8;
    state.sync_scene_meta();
    state.beat = 0;
    state.max_beat_reached = 0;
    Flow::NextScene
}

pub fn ending_def(number: u8) -> &'static story::EndingDef {
    let idx = (number.clamp(1, 6) - 1) as usize;
    &story::ENDINGS[idx]
}

pub const EPILOGUE_BEATS: usize = 3;

#[derive(Clone, Copy)]
pub struct BeatView {
    pub speaker_label: &'static str,
    pub portrait: &'static str,
    pub expr: u8,
    pub lines: [&'static str; story::MAX_BEAT_LINES],
    pub line_count: usize,
}

impl BeatView {
    pub fn lines(&self) -> &[&'static str] {
        &self.lines[..self.line_count]
    }

    pub fn total_chars(&self) -> usize {
        self.lines().iter().map(|line| line.chars().count()).sum()
    }
}

pub fn epilogue_beat(ending_num: u8, beat_idx: usize, state: &GameState) -> BeatView {
    let ending = ending_def(ending_num);
    let mut lines = [""; story::MAX_BEAT_LINES];
    let mut count = 0usize;
    if let Some(b) = ending.epilogue_beats.get(beat_idx)
        && beat_idx < 2
    {
        for &l in b.lines.iter().take(story::MAX_BEAT_LINES) {
            lines[count] = l;
            count += 1;
        }
        let speaker_label = if b.speaker.is_empty() {
            ending.title
        } else {
            story::character_name(b.speaker)
        };
        return BeatView {
            speaker_label,
            portrait: b.portrait,
            expr: b.expr,
            lines,
            line_count: count,
        };
    }
    let tariq_idx = (state.tariq as usize).min(4);
    let salem_idx = usize::from(state.flag(story::FLAG_SALEM_ARRESTED));
    let amina_idx = usize::from(state.flag(story::FLAG_OPENED_AMINA));
    for part in [
        story::EPILOGUE_TARIQ[tariq_idx],
        story::EPILOGUE_SALEM[salem_idx],
        story::EPILOGUE_AMINA[amina_idx],
    ] {
        for &l in part {
            if count < story::MAX_BEAT_LINES {
                lines[count] = l;
                count += 1;
            }
        }
    }
    BeatView {
        speaker_label: ending.title,
        portrait: "",
        expr: 0,
        lines,
        line_count: count,
    }
}

pub fn active_beat(state: &GameState, filter: &BeatFilter, beat_idx: usize) -> Option<BeatView> {
    if state.epilogue_ending != 0 {
        return Some(epilogue_beat(state.epilogue_ending, beat_idx, state));
    }
    let scene = current_scene(state);
    let b = filter.beat_from(scene.beats, beat_idx)?;
    let mut lines = [""; story::MAX_BEAT_LINES];
    let mut count = 0usize;
    for &l in b.lines.iter().take(story::MAX_BEAT_LINES) {
        lines[count] = l;
        count += 1;
    }
    let speaker_label = if b.speaker.is_empty() {
        scene.title
    } else {
        story::character_name(b.speaker)
    };
    Some(BeatView {
        speaker_label,
        portrait: b.portrait,
        expr: b.expr,
        lines,
        line_count: count,
    })
}
