//! Fixed-tick runtime controller: input, narrative flow, saves and UI sync.
use std::collections::BTreeMap;

use mp_runtime::prelude::*;

use crate::HostClockFn;
use crate::audio::{Ambience, Cue};
use crate::endings_gallery;
use crate::generated::story_shaped as story;
use crate::rtl;
use crate::settings;
use crate::state::{
    self, AboutReturnTarget, EndingModalState, GameState, Screen, masked_qmark_count,
};
use crate::storage::{self, EndingReachRecord, MetaState};
use crate::story_engine::{self, BeatFilter, Flow};
use crate::tension;
use crate::timer::{CrisisTimer, TimerEvent};
use crate::ui::UiMap;
use crate::world;

pub const REVEAL_SPEED: usize = 2;
pub const NOTIFY_TICKS: u16 = 270;
pub const NOTIFY_FADE_TICKS: u16 = 36;

#[derive(Clone, Debug)]
pub struct ModalCache {
    pub slot_idx: usize,
    pub is_locked: bool,
    pub show_portrait_box: bool,
    pub portrait: Option<(&'static str, u8)>,
    pub title_lines: Vec<String>,
    pub timestamp_lines: Vec<String>,
    pub body_lines: Vec<String>,
    pub scroll_line: usize,
    pub visible_rows: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Start,
    Continue,
    FooterAboutOpen,
    AboutClose,
    SettingsOpen,
    SettingsClose,
    AmbienceDec,
    AmbienceInc,
    SfxDec,
    SfxInc,
    EndingsOpen,
    EndingsClose,
    EndingSlot(usize),
    EndingModalScrollUp,
    EndingModalScrollDown,
    EndingModalClose,
    JournalOpen,
    JournalClose,
    JournalPrev,
    JournalNext,
    DossierOpen,
    DossierClose,
    DossierPrev,
    DossierNext,
    Mute,
    FontDec,
    FontInc,
    ToggleTimer,
    ExitToTitle,
    BeatPrev,
    BeatNext,
    Choice(usize),
    EndingPrev,
    EndingNext,
    Restart,
    ToTitle,
}

pub struct Runtime {
    pub screen: Screen,
    pub state: GameState,
    pub beats: BeatFilter,
    pub timer: CrisisTimer,
    pub has_save: bool,
    pub font_scale_pct: u8,
    pub ambience_volume_pct: u8,
    pub sfx_volume_pct: u8,
    pub ending: u8,
    pub ending_page: u8,
    pub journal_page: usize,
    pub dossier_page: usize,
    pub notify_ticks: u16,
    pub notify_journal_count: u8,
    pub notify_persons_mask: u8,
    pub journal_fresh_count: usize,
    pub dossier_fresh_mask: u8,
    pub ui_dirty: bool,
    pub intro_seen: bool,
    pub about_return_target: AboutReturnTarget,
    pub ending_modal: EndingModalState,
    pub reached_endings: BTreeMap<String, EndingReachRecord>,
    pub modal_cache: Option<ModalCache>,
    widget_ids: Vec<(&'static str, u16)>,
    reveal_ticks: u16,
    reveal_done: bool,
    dialogue_dirty: bool,
    fade_ticks: u16,
    fade_len: u16,
    fade_active: bool,
    meta_loaded: bool,
    save_loaded: bool,
    run_started: bool,
    foreground: Screen,
    audio: Ambience,
    applied_audio: Option<(bool, u8, u8)>,
    last_timer_sec: u8,
    last_timer_visible: bool,
    modal_drag_active: bool,
    modal_drag_last_y: f32,
    modal_drag_accum: f32,
    clock_fn: HostClockFn,
    layout: &'static crate::layout::LayoutMetrics,
}

fn default_clock_fn() -> Option<(i64, Option<i32>)> {
    crate::host_clock_now()
}

impl Runtime {
    pub fn new(app: &mut GameApp) -> Self {
        let map = UiMap::build(app);
        let layout = crate::layout::metrics(app);
        storage::request_initial(app);
        let state = GameState::new_run(0, false);
        let beats = BeatFilter::for_beats(story::SCENES[0].beats, &state);
        let mut rt = Self {
            screen: Screen::Title,
            state,
            beats,
            timer: CrisisTimer::new(),
            has_save: false,
            font_scale_pct: storage::DEFAULT_FONT_SCALE,
            ambience_volume_pct: settings::DEFAULT_AMBIENCE_VOLUME_PCT,
            sfx_volume_pct: settings::DEFAULT_SFX_VOLUME_PCT,
            ending: 0,
            ending_page: 0,
            journal_page: 0,
            dossier_page: 0,
            notify_ticks: 0,
            notify_journal_count: 0,
            notify_persons_mask: 0,
            journal_fresh_count: 0,
            dossier_fresh_mask: 0,
            ui_dirty: true,
            intro_seen: false,
            about_return_target: AboutReturnTarget::MainMenu,
            ending_modal: EndingModalState::Closed,
            reached_endings: BTreeMap::new(),
            modal_cache: None,
            widget_ids: map.pairs,
            reveal_ticks: 0,
            reveal_done: true,
            dialogue_dirty: false,
            fade_ticks: 0,
            fade_len: 0,
            fade_active: false,
            meta_loaded: false,
            save_loaded: false,
            run_started: false,
            foreground: Screen::Game,
            audio: Ambience::for_title(),
            applied_audio: None,
            last_timer_sec: 255,
            last_timer_visible: false,
            modal_drag_active: false,
            modal_drag_last_y: 0.0,
            modal_drag_accum: 0.0,
            clock_fn: default_clock_fn,
            layout,
        };
        rt.absorb_storage(app);
        rt
    }

    #[cfg(test)]
    pub fn set_clock_fn(&mut self, clock: HostClockFn) {
        self.clock_fn = clock;
    }

    pub fn is_ending_unlocked(&self, ending_id: &str) -> bool {
        self.reached_endings.contains_key(ending_id)
    }

    pub fn in_epilogue(&self) -> bool {
        self.state.epilogue_ending != 0
    }

    pub fn active_beat_count(&self) -> usize {
        if self.in_epilogue() {
            story_engine::EPILOGUE_BEATS
        } else {
            self.beats.len()
        }
    }

    pub fn choices_visible(&self) -> bool {
        let total = self.active_beat_count();
        self.screen == Screen::Game
            && self.reveal_done
            && total > 0
            && (self.state.beat as usize) + 1 >= total
    }

    pub fn timer_visible(&self) -> bool {
        if self.screen != Screen::Game || self.in_epilogue() {
            return false;
        }
        if !self.state.crisis_timer_enabled || !self.choices_visible() {
            return false;
        }
        let scene = story_engine::current_scene(&self.state);
        scene.timer.is_some() && (self.timer.is_active() || self.timer.is_expired())
    }

    #[cfg(test)]
    pub fn reveal_done(&self) -> bool {
        self.reveal_done
    }

    pub fn notify_alpha(&self) -> f32 {
        if self.notify_ticks == 0 {
            0.0
        } else if self.notify_ticks <= NOTIFY_FADE_TICKS {
            self.notify_ticks as f32 / NOTIFY_FADE_TICKS as f32
        } else {
            1.0
        }
    }

    fn trigger_notify(&mut self, journal_added: u8, persons_mask: u8) {
        let mask = persons_mask & 0x7f;
        if journal_added == 0 && mask == 0 {
            return;
        }
        self.notify_journal_count = journal_added;
        self.notify_persons_mask = mask;
        self.notify_ticks = NOTIFY_TICKS;
    }

    fn clear_notify(&mut self, app: &mut GameApp) {
        self.notify_ticks = 0;
        self.notify_journal_count = 0;
        self.notify_persons_mask = 0;
        world::hide_notify(app);
    }

    fn mark_beat_reached(&mut self) -> bool {
        let before = self.state.max_beat_reached;
        self.state.max_beat_reached = self.state.max_beat_reached.max(self.state.beat as usize);
        self.state.max_beat_reached != before
    }

    pub fn meta(&self) -> MetaState {
        let mut meta = MetaState {
            unlocked_endings: self.state.unlocked_endings,
            muted: self.state.muted,
            font_scale_pct: self.font_scale_pct,
            crisis_timer_enabled: self.state.crisis_timer_enabled,
            intro_seen: self.intro_seen,
            reached_endings: self.reached_endings.clone(),
            ambience_volume_pct: self.ambience_volume_pct,
            sfx_volume_pct: self.sfx_volume_pct,
        };
        meta.sanitize();
        meta
    }

    fn sync_audio_settings(&mut self, app: &mut GameApp) {
        let applied = (
            self.state.muted,
            self.ambience_volume_pct,
            self.sfx_volume_pct,
        );
        crate::audio::apply_settings(app, applied.0, applied.1, applied.2);
        self.applied_audio = Some(applied);
    }

    fn sync_unlocked_bitmask(&mut self) {
        let mut mask = 0u8;
        for (i, def) in story::ENDINGS.iter().enumerate() {
            if self.reached_endings.contains_key(def.id) {
                mask |= 1 << i;
            }
        }
        self.state.unlocked_endings = mask;
    }

    fn save_active_run(&mut self, app: &mut GameApp) {
        self.state.sync_scene_meta();
        self.has_save = true;
        storage::persist_save(app, &self.state);
    }

    fn begin_fade(&mut self, ticks: u16) {
        self.fade_ticks = ticks;
        self.fade_len = ticks.max(1);
        self.fade_active = ticks > 0;
    }

    fn rebuild_beats(&mut self) {
        if self.in_epilogue() {
            self.state.beat = self
                .state
                .beat
                .min((story_engine::EPILOGUE_BEATS - 1) as u8);
            return;
        }
        let scene = story_engine::current_scene(&self.state);
        self.beats = BeatFilter::for_beats(scene.beats, &self.state);
        if self.state.beat as usize >= self.beats.len() {
            self.state.beat = self.beats.len().saturating_sub(1) as u8;
        }
    }

    fn enter_beat(&mut self, app: &mut GameApp, instant: bool) {
        let Some(view) =
            story_engine::active_beat(&self.state, &self.beats, self.state.beat as usize)
        else {
            return;
        };
        world::set_dialogue_visible(app, true);
        world::show_portrait(app, view.portrait, view.expr);
        world::apply_font_scale(app, self.font_scale_pct);
        let total = view.total_chars();
        self.reveal_ticks = 0;
        self.reveal_done = instant || total == 0;
        if self.reveal_done {
            self.mark_beat_reached();
        }
        self.dialogue_dirty = true;
        self.ui_dirty = true;
    }

    pub fn beat_prev(&mut self, app: &mut GameApp) {
        if self.screen != Screen::Game || self.state.beat == 0 {
            return;
        }
        self.state.beat -= 1;
        self.enter_beat(app, true);
        self.save_active_run(app);
        self.audio.cue(app, Cue::Advance, self.state.muted);
    }

    pub fn beat_next(&mut self, app: &mut GameApp) {
        if self.screen != Screen::Game {
            return;
        }
        if !self.reveal_done {
            self.reveal_done = true;
            self.mark_beat_reached();
            self.save_active_run(app);
            self.dialogue_dirty = true;
            self.ui_dirty = true;
            self.audio.cue(app, Cue::Advance, self.state.muted);
        } else if (self.state.beat as usize) + 1 < self.active_beat_count() {
            self.state.beat += 1;
            let already_seen = (self.state.beat as usize) <= self.state.max_beat_reached;
            self.enter_beat(app, already_seen);
            self.save_active_run(app);
            self.audio.cue(app, Cue::Advance, self.state.muted);
        }
    }

    pub fn start_new_game(&mut self, app: &mut GameApp) {
        self.run_started = true;
        self.ending_modal = EndingModalState::Closed;
        self.modal_cache = None;
        self.state.reset_run();
        self.timer.cancel_instant();
        tension::apply_visual_tension(app, &self.timer);
        self.last_timer_sec = 255;
        self.last_timer_visible = false;
        self.journal_fresh_count = 0;
        self.dossier_fresh_mask = 0;
        self.clear_notify(app);
        self.state.sync_scene_meta();
        self.screen = Screen::Game;
        self.state.scene = 0;
        self.state.beat = 0;
        self.state.sync_scene_meta();
        self.rebuild_beats();
        let scene = story_engine::current_scene(&self.state);
        world::set_journal_visible(app, false);
        world::set_bg(app, scene.bg);
        self.enter_beat(app, false);
        self.audio.for_scene(0);
        self.audio.cue(app, Cue::Page, self.state.muted);
        self.save_active_run(app);
        storage::persist_meta(app, &self.meta());
        self.begin_fade(34);
        self.ui_dirty = true;
    }

    pub fn continue_game(&mut self, app: &mut GameApp) -> bool {
        let Some(saved) = storage::load_save(app) else {
            self.has_save = false;
            self.ui_dirty = true;
            return false;
        };
        let unlocked = self.state.unlocked_endings;
        let muted = self.state.muted;
        self.state = saved;
        self.state.unlocked_endings |= unlocked;
        self.state.muted = muted;
        self.state.sync_scene_meta();
        self.timer.cancel_instant();
        tension::apply_visual_tension(app, &self.timer);
        self.last_timer_sec = 255;
        self.last_timer_visible = false;
        self.run_started = true;
        self.has_save = true;
        self.ending_modal = EndingModalState::Closed;
        self.modal_cache = None;
        self.journal_fresh_count = 0;
        self.dossier_fresh_mask = 0;
        self.clear_notify(app);
        self.screen = Screen::Game;
        world::set_journal_visible(app, false);
        self.rebuild_beats();
        if self.in_epilogue() {
            self.ending = self.state.epilogue_ending;
            world::set_bg(app, story_engine::ending_def(self.ending).epilogue_bg);
            self.audio.for_ending();
        } else {
            let scene = story_engine::current_scene(&self.state);
            world::set_bg(app, scene.bg);
            self.audio.for_scene(self.state.scene as usize);
        }
        self.enter_beat(app, true);
        self.begin_fade(26);
        self.ui_dirty = true;
        true
    }

    pub fn exit_to_title(&mut self, app: &mut GameApp) {
        if self.screen != Screen::Game {
            return;
        }
        self.save_active_run(app);
        self.audio.cue(app, Cue::Advance, self.state.muted);
        self.show_title(app);
    }

    fn show_title(&mut self, app: &mut GameApp) {
        self.screen = Screen::Title;
        self.ending_modal = EndingModalState::Closed;
        self.modal_cache = None;
        self.modal_drag_active = false;
        self.timer.cancel_instant();
        tension::apply_visual_tension(app, &self.timer);
        self.last_timer_sec = 255;
        self.last_timer_visible = false;
        self.ending_page = 0;
        self.journal_fresh_count = 0;
        self.dossier_fresh_mask = 0;
        self.clear_notify(app);
        world::set_journal_visible(app, false);
        world::set_bg(app, "bg_station_rain");
        world::show_portrait(app, "", 0);
        world::set_dialogue_visible(app, false);
        self.audio.for_ending();
        self.begin_fade(24);
        self.ui_dirty = true;
    }

    pub fn start_epilogue(&mut self, app: &mut GameApp, number: u8) {
        self.ending = number;
        self.timer.cancel_instant();
        tension::apply_visual_tension(app, &self.timer);
        self.state.epilogue_ending = number;
        self.state.beat = 0;
        self.state.max_beat_reached = 0;
        self.screen = Screen::Game;
        world::set_bg(app, story_engine::ending_def(number).epilogue_bg);
        self.enter_beat(app, false);
        self.audio.for_ending();
        self.audio.cue(app, Cue::Page, self.state.muted);
        self.begin_fade(34);
        self.save_active_run(app);
        self.ui_dirty = true;
    }

    fn commit_ending_to_meta(&mut self, number: u8) {
        let def = story_engine::ending_def(number);
        let scene_idx = (self.state.scene as usize).min(story::TOTAL_SCENES - 1);
        let scene_def = &story::SCENES[scene_idx];
        let reached_day = u32::from(scene_def.day.max(self.state.day)).max(1);
        let reached_chapter = u32::from(scene_def.act).clamp(1, 4);

        if let Some(existing) = self.reached_endings.get_mut(def.id) {
            existing.reach_count = existing.reach_count.saturating_add(1);
            existing.reached_motives |= settings::motive_bit(self.state.motive);
        } else {
            let clock = (self.clock_fn)();
            let (reached_at_unix, reached_tz_offset_min) = match clock {
                Some((unix, tz)) => (Some(unix), tz),
                None => (None, None),
            };
            self.reached_endings.insert(
                def.id.to_owned(),
                EndingReachRecord {
                    reached_at_unix,
                    reached_tz_offset_min,
                    reached_day,
                    reached_chapter,
                    key_choices: state::extract_key_choices(&self.state),
                    final_axes: state::build_final_axes_map(&self.state.meters),
                    reach_count: 1,
                    reached_motives: settings::motive_bit(self.state.motive),
                },
            );
        }
        self.intro_seen = true;
        self.sync_unlocked_bitmask();
    }

    #[cfg(test)]
    pub fn test_commit_ending(&mut self, app: &mut GameApp, number: u8) {
        self.commit_ending_to_meta(number);
        storage::persist_meta(app, &self.meta());
    }

    fn finish_epilogue(&mut self, app: &mut GameApp) {
        let number = self.state.epilogue_ending.max(self.ending).clamp(1, 6);
        self.ending = number;
        self.timer.cancel_instant();
        tension::apply_visual_tension(app, &self.timer);
        self.ending_page = 0;
        self.state.epilogue_ending = 0;
        self.commit_ending_to_meta(number);
        self.screen = Screen::Ending;
        self.journal_fresh_count = 0;
        self.dossier_fresh_mask = 0;
        self.clear_notify(app);
        world::set_journal_visible(app, false);
        world::set_bg(app, story_engine::ending_def(number).bg);
        world::show_portrait(app, "", 0);
        world::set_dialogue_visible(app, false);
        self.has_save = false;
        storage::clear_save(app);
        storage::persist_meta(app, &self.meta());
        self.audio.for_ending();
        self.audio.cue(app, Cue::Page, self.state.muted);
        self.begin_fade(36);
        self.ui_dirty = true;
    }

    pub fn choose_visible(&mut self, app: &mut GameApp, pos: usize) {
        if !self.choices_visible() || self.timer.is_expired() {
            return;
        }
        if self.in_epilogue() {
            if pos == 0 {
                self.audio.cue(app, Cue::Choose, self.state.muted);
                self.finish_epilogue(app);
            }
            return;
        }
        self.audio.cue(app, Cue::Choose, self.state.muted);
        let outcome = story_engine::choose_with_outcome(&mut self.state, pos);
        if outcome.flow != Flow::Stay {
            self.timer.begin_recovery();
        }
        match outcome.flow {
            Flow::NextScene => {
                self.trigger_notify(outcome.journal_added, outcome.updated_npcs_mask);
                self.rebuild_beats();
                let scene = story_engine::current_scene(&self.state);
                world::set_bg(app, scene.bg);
                self.enter_beat(app, false);
                self.audio.for_scene(self.state.scene as usize);
                self.audio.cue(app, Cue::Page, self.state.muted);
                self.begin_fade(30);
                self.save_active_run(app);
                self.ui_dirty = true;
            }
            Flow::Ending(number) => {
                self.trigger_notify(outcome.journal_added, outcome.updated_npcs_mask);
                self.start_epilogue(app, number);
            }
            Flow::Stay => {}
        }
    }

    fn commit_timeout(&mut self, app: &mut GameApp) {
        let outcome = story_engine::apply_timeout(&mut self.state);
        match outcome.flow {
            Flow::NextScene => {
                self.trigger_notify(outcome.journal_added, outcome.updated_npcs_mask);
                self.rebuild_beats();
                let scene = story_engine::current_scene(&self.state);
                world::set_bg(app, scene.bg);
                self.enter_beat(app, false);
                self.audio.for_scene(self.state.scene as usize);
                self.audio.cue(app, Cue::Page, self.state.muted);
                self.begin_fade(30);
                self.save_active_run(app);
                self.ui_dirty = true;
            }
            Flow::Ending(number) => {
                self.trigger_notify(outcome.journal_added, outcome.updated_npcs_mask);
                self.start_epilogue(app, number);
            }
            Flow::Stay => {}
        }
        self.timer.cancel_instant();
        tension::apply_visual_tension(app, &self.timer);
        self.last_timer_sec = 255;
        self.last_timer_visible = false;
        self.ui_dirty = true;
    }

    pub fn open_dossier(&mut self, app: &mut GameApp) {
        if self.screen == Screen::Game {
            self.foreground = Screen::Game;
            self.screen = Screen::Dossier;
            self.dossier_page = 0;
            self.dossier_fresh_mask = self.state.unread_persons_mask;
            if self.state.unread_persons_mask != 0 {
                self.state.unread_persons_mask = 0;
                self.save_active_run(app);
            }
            self.clear_notify(app);
            world::set_dialogue_visible(app, false);
            world::set_journal_visible(app, true);
            self.audio.cue(app, Cue::Page, self.state.muted);
            self.ui_dirty = true;
        }
    }

    pub fn close_dossier(&mut self, app: &mut GameApp) {
        if self.screen == Screen::Dossier {
            self.dossier_fresh_mask = 0;
            self.screen = self.foreground;
            world::set_journal_visible(app, false);
            world::set_dialogue_visible(app, true);
            self.dialogue_dirty = true;
            self.audio.cue(app, Cue::Advance, self.state.muted);
            self.ui_dirty = true;
        }
    }

    fn open_about(&mut self, app: &mut GameApp) {
        self.foreground = Screen::Title;
        self.screen = Screen::About;
        world::set_title_visible(app, false);
        world::set_journal_visible(app, true);
        self.audio.cue(app, Cue::Page, self.state.muted);
        self.ui_dirty = true;
    }

    fn close_about(&mut self, app: &mut GameApp) {
        if self.screen != Screen::About {
            return;
        }
        match self.about_return_target {
            AboutReturnTarget::StartNewGame => {
                self.intro_seen = true;
                storage::persist_meta(app, &self.meta());
                self.about_return_target = AboutReturnTarget::MainMenu;
                self.start_new_game(app);
            }
            AboutReturnTarget::MainMenu => {
                self.screen = Screen::Title;
                world::set_journal_visible(app, false);
                self.audio.cue(app, Cue::Advance, self.state.muted);
                self.ui_dirty = true;
            }
        }
    }

    fn open_settings(&mut self, app: &mut GameApp) {
        if self.screen != Screen::Title {
            return;
        }
        self.foreground = Screen::Title;
        self.screen = Screen::Settings;
        world::set_title_visible(app, false);
        world::set_journal_visible(app, true);
        self.audio.cue(app, Cue::Page, self.state.muted);
        self.ui_dirty = true;
    }

    fn close_settings(&mut self, app: &mut GameApp) {
        if self.screen != Screen::Settings {
            return;
        }
        self.screen = Screen::Title;
        world::set_journal_visible(app, false);
        self.audio.cue(app, Cue::Advance, self.state.muted);
        self.ui_dirty = true;
    }

    fn open_endings_gallery(&mut self, app: &mut GameApp) {
        if self.screen != Screen::Title {
            return;
        }
        self.foreground = Screen::Title;
        self.screen = Screen::Endings;
        self.ending_modal = EndingModalState::Closed;
        self.modal_cache = None;
        self.modal_drag_active = false;
        world::set_title_visible(app, false);
        world::set_journal_visible(app, true);
        self.audio.cue(app, Cue::Page, self.state.muted);
        self.ui_dirty = true;
    }

    fn close_endings_gallery(&mut self, app: &mut GameApp) {
        if self.screen != Screen::Endings {
            return;
        }
        self.ending_modal = EndingModalState::Closed;
        self.modal_cache = None;
        self.modal_drag_active = false;
        self.screen = Screen::Title;
        world::set_journal_visible(app, false);
        self.audio.cue(app, Cue::Advance, self.state.muted);
        self.ui_dirty = true;
    }

    fn open_ending_modal(&mut self, app: &mut GameApp, slot_idx: usize) {
        if self.screen != Screen::Endings || slot_idx >= story::ENDINGS.len() {
            return;
        }
        let cache = self.build_modal_cache(slot_idx);
        self.ending_modal = if cache.is_locked {
            EndingModalState::Locked(slot_idx)
        } else {
            EndingModalState::Unlocked(slot_idx)
        };
        self.modal_cache = Some(cache);
        self.modal_drag_active = false;
        self.modal_drag_accum = 0.0;
        self.audio.cue(app, Cue::Page, self.state.muted);
        self.ui_dirty = true;
    }

    fn close_ending_modal(&mut self, app: &mut GameApp) {
        if self.screen != Screen::Endings || self.ending_modal == EndingModalState::Closed {
            return;
        }
        self.ending_modal = EndingModalState::Closed;
        self.modal_cache = None;
        self.modal_drag_active = false;
        self.modal_drag_accum = 0.0;
        world::hide_ending_modal_portrait(app);
        self.audio.cue(app, Cue::Advance, self.state.muted);
        self.ui_dirty = true;
    }

    fn scroll_ending_modal(&mut self, delta_lines: isize) {
        let Some(cache) = self.modal_cache.as_mut() else {
            return;
        };
        let max_scroll = cache.body_lines.len().saturating_sub(cache.visible_rows);
        let next = if delta_lines < 0 {
            cache.scroll_line.saturating_sub(delta_lines.unsigned_abs())
        } else {
            cache
                .scroll_line
                .saturating_add(delta_lines as usize)
                .min(max_scroll)
        };
        if next != cache.scroll_line {
            cache.scroll_line = next;
            self.ui_dirty = true;
        }
    }

    fn build_modal_cache(&self, slot_idx: usize) -> ModalCache {
        let def = &story::ENDINGS[slot_idx];
        let m = self.layout;
        let s = (self.font_scale_pct.clamp(85, 130) as f32) / 100.0;
        let title_size = m.modal_title_base_size * s;
        let ts_size = m.modal_ts_base_size * s;
        let body_size = m.modal_body_base_size * s;
        let visible_rows = m.modal_visible_rows;

        if let Some(record) = self.reached_endings.get(def.id) {
            let has_portrait = !def.portrait.is_empty();
            let portrait = has_portrait.then_some((def.portrait, def.portrait_expr));
            let header_max_w = if has_portrait {
                m.modal_portrait_inner_w
            } else {
                m.notebook_max_width
            };
            let title_lines = rtl::wrap_rtl_for_width(def.title_logical, header_max_w, title_size);

            // Records saved without `reached_tz_offset_min` (`None`) render explicitly as UTC (`offset = 0`).
            let ts_logical = if let Some(unix_secs) = record.reached_at_unix {
                let (year, month, day, hour, minute) = state::format_unix_timestamp_utc_or_offset(
                    unix_secs,
                    record.reached_tz_offset_min,
                );
                format!(
                    "{} {year:04}.{month:02}.{day:02}\u{060C} {hour:02}:{minute:02}",
                    story::UI_MODAL_REACHED_AT_LOGICAL
                )
            } else if record.reached_day > 0 || record.reached_chapter > 0 {
                format!(
                    "{} {} \u{060C} {} {}",
                    story::UI_MODAL_DAY_PREFIX_LOGICAL,
                    record.reached_day,
                    story::UI_MODAL_CHAPTER_PREFIX_LOGICAL,
                    record.reached_chapter
                )
            } else {
                story::UI_MODAL_REACHED_GENERIC_LOGICAL.to_owned()
            };
            let timestamp_lines = rtl::wrap_rtl_for_width(&ts_logical, header_max_w, ts_size);

            let mut body_lines = Vec::new();
            if record.reached_day > 0 || record.reached_chapter > 0 {
                let journey_line = format!(
                    "{} {} \u{060C} {} {}",
                    story::UI_MODAL_DAY_PREFIX_LOGICAL,
                    record.reached_day,
                    story::UI_MODAL_CHAPTER_PREFIX_LOGICAL,
                    record.reached_chapter
                );
                body_lines.extend(rtl::wrap_rtl_for_width(
                    &journey_line,
                    m.notebook_max_width,
                    body_size,
                ));
            }
            if record.reach_count > 1 {
                let count_line = format!(
                    "{} {}",
                    story::UI_MODAL_REACH_COUNT_PREFIX_LOGICAL,
                    record.reach_count
                );
                body_lines.extend(rtl::wrap_rtl_for_width(
                    &count_line,
                    m.notebook_max_width,
                    body_size,
                ));
            }
            for para in def.body_logical {
                body_lines.extend(rtl::wrap_rtl_for_width(
                    para,
                    m.notebook_max_width,
                    body_size,
                ));
            }

            body_lines.push(String::new());
            body_lines.extend(rtl::wrap_rtl_for_width(
                story::UI_MODAL_CHOICES_HDR_LOGICAL,
                m.notebook_max_width,
                body_size,
            ));
            let mut rendered_choice = false;
            for cid in &record.key_choices {
                if let Some(lbl) = story::choice_label_logical(cid) {
                    let bullet = format!("«{lbl}»");
                    body_lines.extend(rtl::wrap_rtl_for_width(
                        &bullet,
                        m.notebook_max_width,
                        body_size,
                    ));
                    rendered_choice = true;
                }
            }
            if !rendered_choice {
                body_lines.extend(rtl::wrap_rtl_for_width(
                    story::UI_MODAL_NO_CHOICES_LOGICAL,
                    m.notebook_max_width,
                    body_size,
                ));
            }

            if !record.final_axes.is_empty() {
                body_lines.push(String::new());
                body_lines.extend(rtl::wrap_rtl_for_width(
                    story::UI_MODAL_AXES_HDR_LOGICAL,
                    m.notebook_max_width,
                    body_size,
                ));
                for axis in 0..4u8 {
                    let key = state::canonical_axis_key(axis);
                    if let Some(&raw_val) = record.final_axes.get(key) {
                        let clamped = raw_val.clamp(-10, 10) as i8;
                        let state_lbl = match story_engine::axis_outcome_kind(clamped) {
                            2 => story::AXIS_STATE_POS_LOGICAL[axis as usize],
                            0 => story::AXIS_STATE_NEG_LOGICAL[axis as usize],
                            _ => story::AXIS_STATE_MID_LOGICAL[axis as usize],
                        };
                        let axis_line = format!(
                            "{}: {} «{}»",
                            story::AXIS_LABELS_LOGICAL[axis as usize],
                            state_lbl,
                            clamped.unsigned_abs()
                        );
                        body_lines.extend(rtl::wrap_rtl_for_width(
                            &axis_line,
                            m.notebook_max_width,
                            body_size,
                        ));
                    }
                }
            }

            endings_gallery::append_unlocked_extras(
                &mut body_lines,
                record,
                body_size,
                m.notebook_max_width,
            );

            ModalCache {
                slot_idx,
                is_locked: false,
                show_portrait_box: has_portrait,
                portrait,
                title_lines,
                timestamp_lines,
                body_lines,
                scroll_line: 0,
                visible_rows,
            }
        } else {
            let title_q = masked_qmark_count(def.id, "title", def.title.chars().count());
            let title_lines =
                rtl::wrap_qmarks_for_width(title_q, m.modal_portrait_inner_w, title_size);
            let ts_q = masked_qmark_count(def.id, "timestamp", 31);
            let timestamp_lines =
                rtl::wrap_qmarks_for_width(ts_q, m.modal_portrait_inner_w, ts_size);
            let body_lines =
                endings_gallery::locked_body_lines(def, body_size, m.notebook_max_width);
            ModalCache {
                slot_idx,
                is_locked: true,
                show_portrait_box: true,
                portrait: None,
                title_lines,
                timestamp_lines,
                body_lines,
                scroll_line: 0,
                visible_rows,
            }
        }
    }

    pub fn handle_back_press(&mut self, app: &mut GameApp) -> bool {
        if self.screen == Screen::Endings && self.ending_modal != EndingModalState::Closed {
            self.close_ending_modal(app);
            return true;
        }
        match self.screen {
            Screen::Endings => {
                self.close_endings_gallery(app);
                true
            }
            Screen::About => {
                self.close_about(app);
                true
            }
            Screen::Settings => {
                self.close_settings(app);
                true
            }
            Screen::Journal => {
                self.perform(Action::JournalClose, app);
                true
            }
            Screen::Dossier => {
                self.close_dossier(app);
                true
            }
            _ => false,
        }
    }

    fn perform(&mut self, action: Action, app: &mut GameApp) {
        match action {
            Action::Start => {
                if self.screen == Screen::Title {
                    if !self.intro_seen {
                        self.about_return_target = AboutReturnTarget::StartNewGame;
                        self.open_about(app);
                    } else {
                        self.start_new_game(app);
                    }
                }
            }
            Action::Continue => {
                if self.screen == Screen::Title && self.has_save {
                    self.continue_game(app);
                }
            }
            Action::FooterAboutOpen => {
                if self.screen == Screen::Title {
                    self.about_return_target = AboutReturnTarget::MainMenu;
                    self.open_about(app);
                }
            }
            Action::AboutClose => self.close_about(app),
            Action::SettingsOpen => self.open_settings(app),
            Action::SettingsClose => self.close_settings(app),
            Action::AmbienceDec | Action::AmbienceInc => {
                if self.screen == Screen::Settings {
                    let next = settings::step_volume_pct(
                        self.ambience_volume_pct,
                        action == Action::AmbienceInc,
                    );
                    if next != self.ambience_volume_pct {
                        self.ambience_volume_pct = next;
                        self.sync_audio_settings(app);
                        storage::persist_meta(app, &self.meta());
                        self.audio.cue(app, Cue::Tap, self.state.muted);
                        self.ui_dirty = true;
                    }
                }
            }
            Action::SfxDec | Action::SfxInc => {
                if self.screen == Screen::Settings {
                    let next =
                        settings::step_volume_pct(self.sfx_volume_pct, action == Action::SfxInc);
                    if next != self.sfx_volume_pct {
                        self.sfx_volume_pct = next;
                        self.sync_audio_settings(app);
                        storage::persist_meta(app, &self.meta());
                        self.audio.cue(app, Cue::Tap, self.state.muted);
                        self.ui_dirty = true;
                    }
                }
            }
            Action::EndingsOpen => self.open_endings_gallery(app),
            Action::EndingsClose => self.close_endings_gallery(app),
            Action::EndingSlot(idx) => self.open_ending_modal(app, idx),
            Action::EndingModalScrollUp => {
                if self.screen == Screen::Endings && self.ending_modal != EndingModalState::Closed {
                    let step = self
                        .modal_cache
                        .as_ref()
                        .map(|c| (c.visible_rows / 2).max(1) as isize)
                        .unwrap_or(6);
                    self.scroll_ending_modal(-step);
                    self.audio.cue(app, Cue::Page, self.state.muted);
                }
            }
            Action::EndingModalScrollDown => {
                if self.screen == Screen::Endings && self.ending_modal != EndingModalState::Closed {
                    let step = self
                        .modal_cache
                        .as_ref()
                        .map(|c| (c.visible_rows / 2).max(1) as isize)
                        .unwrap_or(6);
                    self.scroll_ending_modal(step);
                    self.audio.cue(app, Cue::Page, self.state.muted);
                }
            }
            Action::EndingModalClose => self.close_ending_modal(app),
            Action::JournalOpen => {
                if self.screen == Screen::Game {
                    self.foreground = Screen::Game;
                    self.screen = Screen::Journal;
                    self.journal_page = 0;
                    self.journal_fresh_count = self
                        .state
                        .journal
                        .len()
                        .min(self.state.unread_journal as usize);
                    if self.state.unread_journal != 0 {
                        self.state.unread_journal = 0;
                        self.save_active_run(app);
                    }
                    self.clear_notify(app);
                    world::set_dialogue_visible(app, false);
                    world::set_journal_visible(app, true);
                    self.audio.cue(app, Cue::Page, self.state.muted);
                    self.ui_dirty = true;
                }
            }
            Action::JournalClose => {
                if self.screen == Screen::Journal {
                    self.journal_fresh_count = 0;
                    self.screen = self.foreground;
                    world::set_journal_visible(app, false);
                    world::set_dialogue_visible(app, true);
                    self.dialogue_dirty = true;
                    self.audio.cue(app, Cue::Advance, self.state.muted);
                    self.ui_dirty = true;
                }
            }
            Action::JournalPrev => {
                if self.screen == Screen::Journal && self.journal_page > 0 {
                    self.journal_page -= 1;
                    self.audio.cue(app, Cue::Page, self.state.muted);
                    self.ui_dirty = true;
                }
            }
            Action::JournalNext => {
                if self.screen == Screen::Journal {
                    let total = self
                        .state
                        .journal
                        .len()
                        .div_ceil(world::JOURNAL_PER_PAGE)
                        .max(1);
                    if self.journal_page + 1 < total {
                        self.journal_page += 1;
                        self.audio.cue(app, Cue::Page, self.state.muted);
                        self.ui_dirty = true;
                    }
                }
            }
            Action::DossierOpen => self.open_dossier(app),
            Action::DossierClose => self.close_dossier(app),
            Action::DossierPrev => {
                if self.screen == Screen::Dossier && self.dossier_page > 0 {
                    self.dossier_page -= 1;
                    self.audio.cue(app, Cue::Page, self.state.muted);
                    self.ui_dirty = true;
                }
            }
            Action::DossierNext => {
                if self.screen == Screen::Dossier {
                    let per_page = self.layout.dossier_per_page(self.font_scale_pct);
                    let total = story::DOSSIER_COUNT.div_ceil(per_page) + 1;
                    if self.dossier_page + 1 < total {
                        self.dossier_page += 1;
                        self.audio.cue(app, Cue::Page, self.state.muted);
                        self.ui_dirty = true;
                    }
                }
            }
            Action::Mute => {
                self.state.muted = !self.state.muted;
                self.sync_audio_settings(app);
                storage::persist_meta(app, &self.meta());
                if self.has_save {
                    storage::persist_save(app, &self.state);
                }
                self.audio.cue(app, Cue::Tap, self.state.muted);
                self.ui_dirty = true;
            }
            Action::FontDec | Action::FontInc => {
                if self.screen == Screen::Settings {
                    let idx = storage::FONT_SCALES
                        .iter()
                        .position(|&v| v == self.font_scale_pct)
                        .unwrap_or(1);
                    let next_idx = if action == Action::FontDec {
                        idx.saturating_sub(1)
                    } else {
                        (idx + 1).min(storage::FONT_SCALES.len() - 1)
                    };
                    if next_idx != idx {
                        self.font_scale_pct = storage::FONT_SCALES[next_idx];
                        self.dossier_page = 0;
                        self.dialogue_dirty = true;
                        world::apply_font_scale(app, self.font_scale_pct);
                        if let Some(prev) = self.modal_cache.take() {
                            let mut rebuilt = self.build_modal_cache(prev.slot_idx);
                            let max_scroll = rebuilt
                                .body_lines
                                .len()
                                .saturating_sub(rebuilt.visible_rows);
                            rebuilt.scroll_line = prev.scroll_line.min(max_scroll);
                            self.modal_cache = Some(rebuilt);
                        }
                        storage::persist_meta(app, &self.meta());
                        self.audio.cue(app, Cue::Tap, self.state.muted);
                        self.ui_dirty = true;
                    }
                }
            }
            Action::ToggleTimer => {
                if matches!(self.screen, Screen::Title | Screen::Game | Screen::Settings) {
                    self.state.crisis_timer_enabled = !self.state.crisis_timer_enabled;
                    if !self.state.crisis_timer_enabled {
                        self.timer.cancel_instant();
                        tension::apply_visual_tension(app, &self.timer);
                        self.last_timer_sec = 255;
                        self.last_timer_visible = false;
                    }
                    storage::persist_meta(app, &self.meta());
                    if self.has_save {
                        storage::persist_save(app, &self.state);
                    }
                    self.audio.cue(app, Cue::Tap, self.state.muted);
                    self.ui_dirty = true;
                }
            }
            Action::ExitToTitle => {
                if self.screen == Screen::Game {
                    self.exit_to_title(app);
                }
            }
            Action::BeatPrev => self.beat_prev(app),
            Action::BeatNext => self.beat_next(app),
            Action::Choice(index) => {
                if self.screen == Screen::Game {
                    self.choose_visible(app, index);
                }
            }
            Action::EndingPrev => {
                if self.screen == Screen::Ending && self.ending_page > 0 {
                    self.ending_page -= 1;
                    self.audio.cue(app, Cue::Page, self.state.muted);
                    self.ui_dirty = true;
                }
            }
            Action::EndingNext => {
                if self.screen == Screen::Ending && self.ending_page < 3 {
                    self.ending_page += 1;
                    self.audio.cue(app, Cue::Page, self.state.muted);
                    self.ui_dirty = true;
                }
            }
            Action::Restart => {
                if self.screen == Screen::Ending {
                    self.ending_page = 0;
                    self.start_new_game(app);
                }
            }
            Action::ToTitle => {
                if self.screen == Screen::Ending {
                    self.show_title(app);
                }
            }
        }
    }

    fn action_for(&self, name: &str) -> Option<Action> {
        match name {
            "start_btn" => Some(Action::Start),
            "continue_btn" => Some(Action::Continue),
            "footer_btn" => Some(Action::FooterAboutOpen),
            "about_close_btn" => Some(Action::AboutClose),
            "settings_btn" => Some(Action::SettingsOpen),
            "settings_close_btn" => Some(Action::SettingsClose),
            "settings_ambience_dec_btn" => Some(Action::AmbienceDec),
            "settings_ambience_inc_btn" => Some(Action::AmbienceInc),
            "settings_sfx_dec_btn" => Some(Action::SfxDec),
            "settings_sfx_inc_btn" => Some(Action::SfxInc),
            "settings_mute_btn" => Some(Action::Mute),
            "endings_btn" => Some(Action::EndingsOpen),
            "endings_close_btn" => Some(Action::EndingsClose),
            "ending_slot_1" => Some(Action::EndingSlot(0)),
            "ending_slot_2" => Some(Action::EndingSlot(1)),
            "ending_slot_3" => Some(Action::EndingSlot(2)),
            "ending_slot_4" => Some(Action::EndingSlot(3)),
            "ending_slot_5" => Some(Action::EndingSlot(4)),
            "ending_slot_6" => Some(Action::EndingSlot(5)),
            "ending_modal_up_btn" => Some(Action::EndingModalScrollUp),
            "ending_modal_down_btn" => Some(Action::EndingModalScrollDown),
            "ending_modal_close_btn" => Some(Action::EndingModalClose),
            "characters_btn" => Some(Action::DossierOpen),
            "exit_btn" => Some(Action::ExitToTitle),
            "dossier_close_btn" => Some(Action::DossierClose),
            "dossier_prev_btn" => Some(Action::DossierPrev),
            "dossier_next_btn" => Some(Action::DossierNext),
            "journal_btn" => Some(Action::JournalOpen),
            "journal_close_btn" => Some(Action::JournalClose),
            "journal_prev_btn" => Some(Action::JournalPrev),
            "journal_next_btn" => Some(Action::JournalNext),
            "mute_btn" => Some(Action::Mute),
            "font_dec_btn" => Some(Action::FontDec),
            "font_inc_btn" => Some(Action::FontInc),
            "timer_toggle_btn" => Some(Action::ToggleTimer),
            "beat_prev_btn" => Some(Action::BeatPrev),
            "beat_next_btn" => Some(Action::BeatNext),
            "choice_1" => Some(Action::Choice(0)),
            "choice_2" => Some(Action::Choice(1)),
            "choice_3" => Some(Action::Choice(2)),
            "choice_4" => Some(Action::Choice(3)),
            "ending_prev_btn" => Some(Action::EndingPrev),
            "ending_next_btn" => Some(Action::EndingNext),
            "ending_restart_btn" => Some(Action::Restart),
            "ending_title_btn" => Some(Action::ToTitle),
            _ => None,
        }
    }

    fn handle_clicks(&mut self, app: &mut GameApp) -> bool {
        let mut ids = [0u16; 8];
        let mut count = 0usize;
        for ev in app.ui_events() {
            if let WidgetEvent::Click { widget } = *ev
                && count < ids.len()
            {
                ids[count] = widget;
                count += 1;
            }
        }
        let mut clicked = false;
        for &widget in &ids[..count] {
            let name = self
                .widget_ids
                .iter()
                .find(|(_, id)| *id == widget)
                .map(|(name, _)| *name);
            if let Some(name) = name
                && let Some(action) = self.action_for(name)
            {
                let screen_before = self.screen;
                let modal_before = self.ending_modal;
                self.perform(action, app);
                clicked = true;
                if self.screen != screen_before || self.ending_modal != modal_before {
                    break;
                }
            }
        }
        clicked
    }

    fn absorb_storage(&mut self, app: &mut GameApp) {
        let mut drained = 0u32;
        while app.take_storage_reply().is_some() {
            drained += 1;
        }
        let has_prepopulated_meta =
            !self.meta_loaded && !self.run_started && app.storage().read(storage::KEY_META).is_ok();
        let has_prepopulated_save =
            !self.save_loaded && !self.run_started && app.storage().read(storage::KEY_SAVE).is_ok();

        if drained > 0 || has_prepopulated_meta || has_prepopulated_save {
            let meta = storage::load_meta(app);
            let mut reconciled_meta_dirty = false;
            for (id, rec) in &meta.reached_endings {
                self.reached_endings
                    .entry(id.clone())
                    .or_insert_with(|| rec.clone());
            }
            self.sync_unlocked_bitmask();
            self.state.unlocked_endings |= meta.unlocked_endings;
            if !self.run_started && !self.meta_loaded {
                self.state.muted = meta.muted;
                self.state.crisis_timer_enabled = meta.crisis_timer_enabled;
                self.font_scale_pct = storage::normalize_font_scale(meta.font_scale_pct);
                self.ambience_volume_pct = meta.ambience_volume_pct;
                self.sfx_volume_pct = meta.sfx_volume_pct;
                self.intro_seen |= meta.intro_seen;
                world::apply_font_scale(app, self.font_scale_pct);
                self.meta_loaded = true;
            }
            if !self.run_started
                && !self.save_loaded
                && let Some(saved) = storage::load_save(app)
            {
                self.has_save = true;
                self.save_loaded = true;
                if !self.intro_seen {
                    self.intro_seen = true;
                    reconciled_meta_dirty = true;
                }
                if saved.epilogue_ending != 0
                    && (saved.beat as usize) + 1 >= story_engine::EPILOGUE_BEATS
                {
                    let def = story_engine::ending_def(saved.epilogue_ending);
                    if !self.reached_endings.contains_key(def.id) {
                        let scene_idx = (saved.scene as usize).min(story::TOTAL_SCENES - 1);
                        let scene_def = &story::SCENES[scene_idx];
                        let reached_day = u32::from(scene_def.day.max(saved.day)).max(1);
                        let reached_chapter = u32::from(scene_def.act).clamp(1, 4);
                        self.reached_endings.insert(
                            def.id.to_owned(),
                            EndingReachRecord {
                                reached_at_unix: None,
                                reached_tz_offset_min: None,
                                reached_day,
                                reached_chapter,
                                key_choices: state::extract_key_choices(&saved),
                                final_axes: state::build_final_axes_map(&saved.meters),
                                reach_count: 1,
                                reached_motives: settings::motive_bit(saved.motive),
                            },
                        );
                        reconciled_meta_dirty = true;
                    }
                }
                for (i, def) in story::ENDINGS.iter().enumerate() {
                    if (saved.unlocked_endings & (1 << i)) != 0
                        && !self.reached_endings.contains_key(def.id)
                    {
                        self.reached_endings
                            .insert(def.id.to_owned(), EndingReachRecord::default());
                        reconciled_meta_dirty = true;
                    }
                }
                self.sync_unlocked_bitmask();
            }
            if reconciled_meta_dirty {
                storage::persist_meta(app, &self.meta());
            }
            self.ui_dirty = true;
        }
    }

    fn update_game(&mut self, app: &mut GameApp, tapped: bool) {
        if tapped {
            self.beat_next(app);
        }
        let Some(view) =
            story_engine::active_beat(&self.state, &self.beats, self.state.beat as usize)
        else {
            return;
        };
        let total = view.total_chars();
        if !self.reveal_done {
            self.reveal_ticks = self.reveal_ticks.saturating_add(1);
            if self.reveal_ticks.is_multiple_of(3) {
                self.audio.cue(app, Cue::TypeBlip, self.state.muted);
            }
            if (self.reveal_ticks as usize) * REVEAL_SPEED >= total {
                self.reveal_done = true;
                if self.mark_beat_reached() {
                    self.save_active_run(app);
                }
                self.ui_dirty = true;
            }
            self.dialogue_dirty = true;
        }
        if self.dialogue_dirty {
            let budget = if self.reveal_done {
                None
            } else {
                Some((self.reveal_ticks as usize) * REVEAL_SPEED)
            };
            world::apply_dialogue(
                app,
                view.speaker_label,
                view.paragraphs(),
                self.font_scale_pct,
                budget,
                "",
            );
            self.dialogue_dirty = false;
        }
    }

    fn update_fade(&mut self, app: &mut GameApp) {
        if self.fade_ticks > 0 {
            self.fade_ticks -= 1;
            let t = self.fade_ticks as f32 / self.fade_len as f32;
            world::fade_overlay(app, 0.82 * t);
        } else if self.fade_active {
            self.fade_active = false;
            world::fade_overlay(app, 0.0);
        }
    }

    fn update_timer(&mut self, app: &mut GameApp) -> TimerEvent {
        let enabled = self.state.crisis_timer_enabled;
        let in_game = self.screen == Screen::Game && !self.in_epilogue();
        let can_tick = in_game && self.choices_visible();
        let paused = !in_game;
        if in_game {
            let scene = story_engine::current_scene(&self.state);
            let scene_idx = self.state.scene;
            if let Some(def) = scene.timer {
                if can_tick && enabled && !self.timer.is_armed_for(scene_idx) {
                    self.timer.arm(scene_idx, def);
                }
            } else if !self.timer.is_recovering()
                && (self.timer.is_active()
                    || self.timer.is_expired()
                    || self.timer.urgency() > 0.0
                    || self.timer.flash_alpha() > 0.0)
            {
                self.timer.cancel_instant();
            }
        }
        let ev = self.timer.step(enabled, can_tick, paused);
        match ev {
            TimerEvent::Tick => self.audio.cue(app, Cue::WatchTick, self.state.muted),
            TimerEvent::UrgentTick => {
                self.audio.cue(app, Cue::WatchTickUrgent, self.state.muted);
                self.audio.cue(app, Cue::WatchHeartbeat, self.state.muted);
                self.ui_dirty = true;
            }
            TimerEvent::Expired => {
                self.audio.cue(app, Cue::WatchTimeout, self.state.muted);
                self.ui_dirty = true;
            }
            TimerEvent::CommitTimeout => self.commit_timeout(app),
            TimerEvent::None => {}
        }
        let visible = self.timer_visible();
        let sec = self.timer.remaining_secs_ceil();
        if visible != self.last_timer_visible || sec != self.last_timer_sec {
            self.last_timer_visible = visible;
            self.last_timer_sec = sec;
            self.ui_dirty = true;
        }
        ev
    }

    fn update_notify(&mut self, app: &mut GameApp) {
        if self.screen != Screen::Game || self.notify_ticks == 0 {
            return;
        }
        self.notify_ticks -= 1;
        if self.notify_ticks == 0 {
            self.clear_notify(app);
        } else if self.notify_ticks <= NOTIFY_FADE_TICKS {
            world::apply_notify_toast(
                app,
                self.notify_journal_count,
                self.notify_persons_mask,
                self.font_scale_pct,
                self.notify_alpha(),
            );
        }
    }

    pub fn tick(&mut self, app: &mut GameApp) {
        let active_layout = crate::layout::metrics(app);
        if !std::ptr::eq(self.layout, active_layout) {
            self.layout = active_layout;
            self.widget_ids = UiMap::build(app).pairs;
            self.ui_dirty = true;
        }
        self.absorb_storage(app);
        let back = app.consume_back_press() || app.is_key_just_pressed("Escape");
        let mut back_consumed = false;
        if back {
            back_consumed = self.handle_back_press(app);
        }
        let clicked = if !back_consumed {
            self.handle_clicks(app)
        } else {
            false
        };
        let mut tapped = false;
        if !back_consumed && !clicked {
            if self.screen == Screen::Endings && self.ending_modal != EndingModalState::Closed {
                let modal_body_bottom_y = self.layout.modal_body_bottom_y;
                for touch in app.touch_events() {
                    match touch.phase {
                        TouchPhase::Down => {
                            if touch.y <= modal_body_bottom_y {
                                self.modal_drag_active = true;
                                self.modal_drag_last_y = touch.y;
                                self.modal_drag_accum = 0.0;
                            }
                        }
                        TouchPhase::Move => {
                            if self.modal_drag_active {
                                let dy = touch.y - self.modal_drag_last_y;
                                self.modal_drag_last_y = touch.y;
                                self.modal_drag_accum += dy;
                                let step_px = 68.0;
                                while self.modal_drag_accum <= -step_px {
                                    self.modal_drag_accum += step_px;
                                    self.scroll_ending_modal(1);
                                }
                                while self.modal_drag_accum >= step_px {
                                    self.modal_drag_accum -= step_px;
                                    self.scroll_ending_modal(-1);
                                }
                            }
                        }
                        TouchPhase::Up | TouchPhase::Cancel => {
                            self.modal_drag_active = false;
                            self.modal_drag_accum = 0.0;
                        }
                    }
                }
            } else if self.screen == Screen::Game {
                let m = self.layout;
                for touch in app.touch_events() {
                    let in_chrome = touch.y <= m.top_bar_bottom_y
                        || (m.dialogue_nav_top_y..=m.dialogue_nav_bottom_y).contains(&touch.y);
                    if matches!(touch.phase, TouchPhase::Up) && !in_chrome {
                        tapped = true;
                    }
                }
            }
        }
        if self.screen == Screen::Game {
            self.update_game(app, tapped);
        }
        let _ = self.update_timer(app);
        tension::apply_visual_tension(app, &self.timer);
        self.update_fade(app);
        self.update_notify(app);
        app.set_capture_escape(matches!(
            self.screen,
            Screen::About | Screen::Settings | Screen::Endings | Screen::Journal | Screen::Dossier
        ));
        let wanted_audio = (
            self.state.muted,
            self.ambience_volume_pct,
            self.sfx_volume_pct,
        );
        if self.applied_audio != Some(wanted_audio) {
            crate::audio::apply_settings(app, wanted_audio.0, wanted_audio.1, wanted_audio.2);
            self.applied_audio = Some(wanted_audio);
        }
        if !self.state.muted && self.ambience_volume_pct > 0 {
            self.audio.tick(app, false);
        }
        if self.ui_dirty {
            crate::ui::sync(app, self);
            self.ui_dirty = false;
        }
    }
}
