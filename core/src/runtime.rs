//! Fixed-tick runtime controller: input, narrative flow, saves and UI sync.
use mp_runtime::prelude::*;

use crate::audio::{Ambience, Cue};
use crate::generated::story_shaped as story;
use crate::state::{GameState, Screen};
use crate::storage::{self, MetaState};
use crate::story_engine::{self, BeatFilter, Flow};
use crate::tension;
use crate::timer::{CrisisTimer, TimerEvent};
use crate::ui::UiMap;
use crate::world;

pub const REVEAL_SPEED: usize = 2;
pub const NOTIFY_TICKS: u16 = 270;
pub const NOTIFY_FADE_TICKS: u16 = 36;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Start,
    Continue,
    AboutOpen,
    AboutClose,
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
    applied_mute: Option<bool>,
    last_timer_sec: u8,
    last_timer_visible: bool,
}

impl Runtime {
    pub fn new(app: &mut GameApp) -> Self {
        let map = UiMap::build(app);
        storage::request_initial(app);
        let state = GameState::new_run(0, false);
        let beats = BeatFilter::for_beats(story::SCENES[0].beats, &state);
        Self {
            screen: Screen::Title,
            state,
            beats,
            timer: CrisisTimer::new(),
            has_save: false,
            font_scale_pct: storage::DEFAULT_FONT_SCALE,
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
            applied_mute: None,
            last_timer_sec: 255,
            last_timer_visible: false,
        }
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

    fn meta(&self) -> MetaState {
        MetaState {
            unlocked_endings: self.state.unlocked_endings,
            muted: self.state.muted,
            font_scale_pct: self.font_scale_pct,
            crisis_timer_enabled: self.state.crisis_timer_enabled,
        }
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

    fn finish_epilogue(&mut self, app: &mut GameApp) {
        let number = self.state.epilogue_ending.max(self.ending).clamp(1, 6);
        self.ending = number;
        self.timer.cancel_instant();
        tension::apply_visual_tension(app, &self.timer);
        self.ending_page = 0;
        self.state.epilogue_ending = 0;
        self.state.unlocked_endings |= 1 << (number - 1);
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

    fn perform(&mut self, action: Action, app: &mut GameApp) {
        match action {
            Action::Start => {
                if self.screen == Screen::Title {
                    self.start_new_game(app);
                }
            }
            Action::Continue => {
                if self.screen == Screen::Title && self.has_save {
                    self.continue_game(app);
                }
            }
            Action::AboutOpen => {
                if self.screen == Screen::Title {
                    self.foreground = Screen::Title;
                    self.screen = Screen::About;
                    world::set_title_visible(app, false);
                    world::set_journal_visible(app, true);
                    self.audio.cue(app, Cue::Page, self.state.muted);
                    self.ui_dirty = true;
                }
            }
            Action::AboutClose => {
                if self.screen == Screen::About {
                    self.screen = self.foreground;
                    world::set_journal_visible(app, false);
                    self.audio.cue(app, Cue::Advance, self.state.muted);
                    self.ui_dirty = true;
                }
            }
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
                    let per_page = world::dossier_per_page(self.font_scale_pct);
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
                storage::persist_meta(app, &self.meta());
                if self.has_save {
                    storage::persist_save(app, &self.state);
                }
                self.audio.cue(app, Cue::Tap, self.state.muted);
                self.ui_dirty = true;
            }
            Action::FontDec | Action::FontInc => {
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
                    storage::persist_meta(app, &self.meta());
                    self.audio.cue(app, Cue::Tap, self.state.muted);
                    self.ui_dirty = true;
                }
            }
            Action::ToggleTimer => {
                if matches!(self.screen, Screen::Title | Screen::Game) {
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
            "about_btn" => Some(Action::AboutOpen),
            "about_close_btn" => Some(Action::AboutClose),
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
                self.perform(action, app);
                clicked = true;
            }
        }
        clicked
    }

    fn absorb_storage(&mut self, app: &mut GameApp) {
        let mut drained = 0u32;
        while app.take_storage_reply().is_some() {
            drained += 1;
        }
        if drained > 0 {
            let meta = storage::load_meta(app);
            self.state.unlocked_endings |= meta.unlocked_endings;
            if !self.run_started && !self.meta_loaded {
                self.state.muted = meta.muted;
                self.state.crisis_timer_enabled = meta.crisis_timer_enabled;
                self.font_scale_pct = storage::normalize_font_scale(meta.font_scale_pct);
                world::apply_font_scale(app, self.font_scale_pct);
                self.meta_loaded = true;
            }
            if !self.run_started && !self.save_loaded {
                let present = storage::load_save(app).is_some();
                if present {
                    self.has_save = true;
                    self.save_loaded = true;
                }
            }
            self.ui_dirty = true;
        }
        // Fallback if host pre-populated storage directly before any reply arrives.
        if !self.save_loaded && !self.run_started && storage::load_save(app).is_some() {
            self.has_save = true;
            self.save_loaded = true;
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
        self.absorb_storage(app);
        let clicked = self.handle_clicks(app);
        let mut tapped = false;
        if !clicked && self.screen == Screen::Game {
            for touch in app.touch_events() {
                let in_chrome = touch.y <= 164.0 || (1476.0..=1560.0).contains(&touch.y);
                if matches!(touch.phase, TouchPhase::Up) && !in_chrome {
                    tapped = true;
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
        if self.applied_mute != Some(self.state.muted) {
            crate::audio::set_muted(app, self.state.muted);
            self.applied_mute = Some(self.state.muted);
        }
        if !self.state.muted {
            self.audio.tick(app, false);
        }
        if self.ui_dirty {
            crate::ui::sync(app, self);
            self.ui_dirty = false;
        }
    }
}
