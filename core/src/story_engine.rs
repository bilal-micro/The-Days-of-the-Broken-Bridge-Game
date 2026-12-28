//! Pure narrative flow helpers shared by the runtime and unit tests.
use crate::generated::story_shaped as story;
use crate::state::GameState;

pub const MAX_FILTER_BEATS: usize = 16;
pub const MAX_VISIBLE_CHOICES: usize = 4;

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

    pub fn for_state(scene: &story::SceneDef, state: &GameState) -> Self {
        let mut indices = [0u8; MAX_FILTER_BEATS];
        let mut len = 0usize;
        for (i, beat) in scene.beats.iter().enumerate() {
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

    pub fn beat<'a>(&self, scene: &'a story::SceneDef, pos: usize) -> Option<&'a story::BeatDef> {
        if pos >= self.len {
            return None;
        }
        scene.beats.get(self.indices[pos] as usize)
    }

    pub fn len(&self) -> usize {
        self.len
    }
}

/// Map visible choice slot -> original authored choice index.
pub fn visible_choices(
    scene: &story::SceneDef,
    state: &GameState,
) -> [Option<usize>; MAX_VISIBLE_CHOICES] {
    let mut out = [None; MAX_VISIBLE_CHOICES];
    let mut slot = 0usize;
    for (i, choice) in scene.choices.iter().enumerate() {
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
pub fn visible_choice_count(scene: &story::SceneDef, state: &GameState) -> usize {
    visible_choices(scene, state).iter().flatten().count()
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
    let Some(scene) = story::SCENES.get(scene_idx) else {
        return Flow::Stay;
    };
    let visible = visible_choices(scene, state);
    let Some(Some(orig)) = visible.get(choice_pos).copied() else {
        return Flow::Stay;
    };
    let Some(choice) = scene.choices.get(orig) else {
        return Flow::Stay;
    };
    state.record_choice(scene_idx as u8, orig as u8);
    state.apply_choice(choice);
    if scene.ending_trigger || scene_idx + 1 >= story::TOTAL_SCENES {
        let ending = state.resolve_ending();
        state.unlocked_endings |= 1 << (ending - 1);
        return Flow::Ending(ending);
    }
    state.scene = (scene_idx + 1) as u8;
    state.beat = 0;
    state.max_beat_reached = 0;
    Flow::NextScene
}

pub fn current_scene(state: &GameState) -> &'static story::SceneDef {
    let idx = (state.scene as usize).min(story::TOTAL_SCENES - 1);
    &story::SCENES[idx]
}

pub fn ending_def(number: u8) -> &'static story::EndingDef {
    let idx = (number.clamp(1, 6) - 1) as usize;
    &story::ENDINGS[idx]
}
