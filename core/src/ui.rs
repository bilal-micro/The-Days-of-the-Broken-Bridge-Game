//! Name-addressed UI synchronization for the authored MainPalace scene tree.
use mp_runtime::prelude::*;
use mp_schema::WidgetDef;

use crate::generated::story_shaped as story;
use crate::runtime::Runtime;
use crate::state::{EndingModalState, Screen};
use crate::story_engine;
use crate::world::{self, EndingModalRenderData};

const SCREENS: [(&str, Screen); 6] = [
    ("title_screen", Screen::Title),
    ("game_screen", Screen::Game),
    ("journal_screen", Screen::Journal),
    ("dossier_screen", Screen::Dossier),
    ("about_screen", Screen::About),
    ("settings_screen", Screen::Settings),
];

const ENDING_SLOT_NAMES: [&str; 6] = [
    "ending_slot_1",
    "ending_slot_2",
    "ending_slot_3",
    "ending_slot_4",
    "ending_slot_5",
    "ending_slot_6",
];

const TRACKED: [&str; 45] = [
    "start_btn",
    "continue_btn",
    "endings_btn",
    "settings_btn",
    "footer_btn",
    "font_inc_btn",
    "font_dec_btn",
    "timer_toggle_btn",
    "exit_btn",
    "characters_btn",
    "journal_btn",
    "mute_btn",
    "settings_mute_btn",
    "settings_close_btn",
    "settings_ambience_dec_btn",
    "settings_ambience_inc_btn",
    "settings_sfx_dec_btn",
    "settings_sfx_inc_btn",
    "beat_prev_btn",
    "beat_next_btn",
    "choice_1",
    "choice_2",
    "choice_3",
    "choice_4",
    "journal_prev_btn",
    "journal_next_btn",
    "journal_close_btn",
    "dossier_prev_btn",
    "dossier_next_btn",
    "dossier_close_btn",
    "about_close_btn",
    "ending_slot_1",
    "ending_slot_2",
    "ending_slot_3",
    "ending_slot_4",
    "ending_slot_5",
    "ending_slot_6",
    "endings_close_btn",
    "ending_modal_down_btn",
    "ending_modal_up_btn",
    "ending_modal_close_btn",
    "ending_prev_btn",
    "ending_next_btn",
    "ending_restart_btn",
    "ending_title_btn",
];

const CHOICE_NAMES: [&str; 4] = ["choice_1", "choice_2", "choice_3", "choice_4"];

/// Maps stable widget ids (stateful pre-order) back to authored names.
pub struct UiMap {
    pub pairs: Vec<(&'static str, u16)>,
}

impl UiMap {
    pub fn build(app: &GameApp) -> Self {
        let mut found: Vec<(String, u16)> = Vec::new();
        if let Some(ui) = &app.scene().ui {
            let mut next = 0u16;
            walk(&ui.root, &mut next, &mut found);
        }
        let mut pairs = Vec::new();
        for name in TRACKED {
            if let Some((_, id)) = found.iter().find(|(n, _)| n == name) {
                pairs.push((name, *id));
            }
        }
        Self { pairs }
    }
}

fn push_widget(name: Option<&str>, next: &mut u16, out: &mut Vec<(String, u16)>) {
    if let Some(name) = name {
        out.push((name.to_owned(), *next));
    }
    *next = next.saturating_add(1);
}

fn walk(def: &WidgetDef, next: &mut u16, out: &mut Vec<(String, u16)>) {
    match def {
        WidgetDef::Stack(s) => {
            if s.fill.is_some() {
                push_widget(s.name.as_deref(), next, out);
            }
            for child in &s.children {
                walk(child, next, out);
            }
        }
        WidgetDef::GridLayout(g) => {
            if g.fill.is_some() {
                push_widget(g.name.as_deref(), next, out);
            }
            for child in &g.children {
                walk(child, next, out);
            }
        }
        WidgetDef::Text(_) => {}
        WidgetDef::Button(b) => push_widget(b.name.as_deref(), next, out),
        WidgetDef::Toggle(t) => push_widget(t.name.as_deref(), next, out),
        WidgetDef::Slider(s) => push_widget(s.name.as_deref(), next, out),
        WidgetDef::Scroll(s) => {
            push_widget(s.name.as_deref(), next, out);
            for child in &s.children {
                walk(child, next, out);
            }
        }
        WidgetDef::Image(i) => push_widget(i.name.as_deref(), next, out),
        WidgetDef::Modal(m) => {
            push_widget(m.name.as_deref(), next, out);
            for child in &m.children {
                walk(child, next, out);
            }
        }
        WidgetDef::ProgressBar(p) | WidgetDef::Gauge(p) => {
            push_widget(p.name.as_deref(), next, out)
        }
        WidgetDef::Badge(b) => push_widget(b.name.as_deref(), next, out),
        WidgetDef::RadialDial(r) => push_widget(r.name.as_deref(), next, out),
    }
}

/// Queue every UI write needed by the current runtime state.
pub fn sync(app: &mut GameApp, rt: &Runtime) {
    world::set_title_visible(app, rt.screen == Screen::Title);
    for (name, screen) in SCREENS {
        app.ui_set_visible(name, screen == rt.screen);
    }
    let in_endings_gallery =
        rt.screen == Screen::Endings && rt.ending_modal == EndingModalState::Closed;
    let in_ending_modal =
        rt.screen == Screen::Endings && rt.ending_modal != EndingModalState::Closed;
    app.ui_set_visible("endings_screen", in_endings_gallery);
    app.ui_set_visible("ending_modal_screen", in_ending_modal);
    app.ui_set_visible("ending_screen", rt.screen == Screen::Ending);
    if !in_ending_modal {
        world::hide_ending_modal_portrait(app);
    }

    match rt.screen {
        Screen::Title => {
            world::hide_notify(app);
            world::set_journal_visible(app, false);
            app.ui_set_disabled("continue_btn", !rt.has_save);
            app.ui_set_disabled("footer_btn", false);
            app.ui_set_disabled("endings_btn", false);
            app.ui_set_disabled("settings_btn", false);
        }
        Screen::Game => sync_game(app, rt),
        Screen::Journal => {
            world::hide_notify(app);
            sync_journal(app, rt);
        }
        Screen::Dossier => {
            world::hide_notify(app);
            sync_dossier(app, rt);
        }
        Screen::About => {
            world::hide_notify(app);
            world::apply_about_page(app, rt.font_scale_pct);
        }
        Screen::Settings => {
            world::hide_notify(app);
            sync_settings(app, rt);
        }
        Screen::Endings => {
            world::hide_notify(app);
            sync_endings(app, rt);
        }
        Screen::Ending => {
            world::hide_notify(app);
            sync_ending(app, rt);
        }
    }
}

fn sync_settings(app: &mut GameApp, rt: &Runtime) {
    app.ui_set_label(
        "settings_ambience_val",
        story::volume_pct_label(rt.ambience_volume_pct),
    );
    app.ui_set_label(
        "settings_sfx_val",
        story::volume_pct_label(rt.sfx_volume_pct),
    );
    app.ui_set_disabled("settings_ambience_dec_btn", rt.ambience_volume_pct == 0);
    app.ui_set_disabled("settings_ambience_inc_btn", rt.ambience_volume_pct >= 100);
    app.ui_set_disabled("settings_sfx_dec_btn", rt.sfx_volume_pct == 0);
    app.ui_set_disabled("settings_sfx_inc_btn", rt.sfx_volume_pct >= 100);
    app.ui_set_label(
        "font_size_label",
        story::font_scale_label(rt.font_scale_pct),
    );
    let min_scale = crate::storage::FONT_SCALES[0];
    let max_scale = crate::storage::FONT_SCALES[crate::storage::FONT_SCALES.len() - 1];
    app.ui_set_disabled("font_dec_btn", rt.font_scale_pct <= min_scale);
    app.ui_set_disabled("font_inc_btn", rt.font_scale_pct >= max_scale);
    app.ui_set_label(
        "settings_mute_btn",
        if rt.state.muted {
            story::UI_SETTINGS_MUTE_OFF
        } else {
            story::UI_SETTINGS_MUTE_ON
        },
    );
    app.ui_set_label(
        "timer_toggle_btn",
        if rt.state.crisis_timer_enabled {
            story::UI_TIMER_TOGGLE_ON
        } else {
            story::UI_TIMER_TOGGLE_OFF
        },
    );
    app.ui_set_disabled("settings_close_btn", false);
}

fn sync_endings(app: &mut GameApp, rt: &Runtime) {
    if rt.ending_modal == EndingModalState::Closed {
        world::clear_notebook_for_gallery(app);
        for (i, slot_name) in ENDING_SLOT_NAMES.iter().enumerate() {
            let def = &story::ENDINGS[i];
            let label = if rt.is_ending_unlocked(def.id) {
                def.title
            } else {
                story::UI_LOCKED_ENDING_MASK
            };
            app.ui_set_label(slot_name, label);
            app.ui_set_disabled(slot_name, false);
        }
        return;
    }

    let Some(cache) = rt.modal_cache.as_ref() else {
        world::clear_notebook_for_gallery(app);
        return;
    };

    let render = EndingModalRenderData {
        is_locked: cache.is_locked,
        show_portrait_box: cache.show_portrait_box,
        cover_frame: if cache.is_locked {
            None
        } else {
            cache.cover_frame
        },
        portrait: if cache.is_locked {
            None
        } else {
            cache.portrait
        },
        title_lines: &cache.title_lines,
        timestamp_lines: &cache.timestamp_lines,
        body_lines: &cache.body_lines,
        scroll_line: cache.scroll_line,
        visible_rows: cache.visible_rows,
    };
    world::apply_ending_modal(app, &render, rt.font_scale_pct);

    let max_scroll = cache.body_lines.len().saturating_sub(cache.visible_rows);
    app.ui_set_disabled("ending_modal_up_btn", cache.scroll_line == 0);
    app.ui_set_disabled("ending_modal_down_btn", cache.scroll_line >= max_scroll);

    if cache.is_locked {
        app.ui_set_label("ending_modal_scroll_label", story::UI_LOCKED_ENDING_MASK);
    } else {
        let vis = cache.visible_rows.max(1);
        let total_pages = cache.body_lines.len().div_ceil(vis).max(1);
        let cur_page = if cache.scroll_line >= max_scroll && max_scroll > 0 {
            total_pages
        } else {
            (cache.scroll_line / vis) + 1
        }
        .min(total_pages);
        let page_lbl = story::journal_page_label(cur_page, total_pages);
        if page_lbl.is_empty() {
            let fallback = format!("{total_pages} : {cur_page}");
            app.ui_set_label("ending_modal_scroll_label", &fallback);
        } else {
            app.ui_set_label("ending_modal_scroll_label", page_lbl);
        }
    }
}

fn sync_game(app: &mut GameApp, rt: &Runtime) {
    let unread_p = rt.state.unread_persons_count();
    let chars_label = if unread_p > 0 {
        format!("{unread_p} :{}", story::UI_CHARACTERS_BTN)
    } else {
        story::UI_CHARACTERS_BTN.to_owned()
    };
    app.ui_set_label("characters_btn", &chars_label);
    let unread_j = rt.state.unread_journal;
    let journal_label = if unread_j > 0 {
        format!("{unread_j} :{}", story::UI_JOURNAL_BTN)
    } else {
        story::UI_JOURNAL_BTN.to_owned()
    };
    app.ui_set_label("journal_btn", &journal_label);
    world::apply_notify_toast(
        app,
        rt.notify_journal_count,
        rt.notify_persons_mask,
        rt.font_scale_pct,
        rt.notify_alpha(),
    );
    let in_epilogue = rt.in_epilogue();
    app.ui_set_label(
        "mute_btn",
        if rt.state.muted {
            story::UI_MUTE_OFF
        } else {
            story::UI_MUTE_ON
        },
    );
    let total_beats = rt.active_beat_count().max(1);
    let beat_idx = (rt.state.beat as usize).min(total_beats - 1);
    let last_beat = total_beats - 1;
    let show = rt.choices_visible();
    let choices_unlocked = rt.state.max_beat_reached >= last_beat;

    let counter = format!(
        "{total_beats} {} {}",
        story::UI_BEAT_COUNTER_WORD,
        beat_idx + 1
    );
    app.ui_set_label("beat_counter_label", &counter);
    app.ui_set_disabled("beat_prev_btn", beat_idx == 0);
    let next_label = if !show && beat_idx < last_beat && choices_unlocked && !in_epilogue {
        story::UI_BEAT_CHOICES
    } else {
        story::UI_BEAT_NEXT
    };
    app.ui_set_label("beat_next_btn", next_label);
    app.ui_set_disabled("beat_next_btn", show);
    app.ui_set_visible("choices_hint_wrap", show);

    if in_epilogue {
        app.ui_set_visible("timer_wrap", false);
        let ending = story_engine::ending_def(rt.state.epilogue_ending);
        app.ui_set_label("day_label", story::UI_EPILOGUE_LABEL);
        app.ui_set_label("act_label", ending.title);
        app.ui_set_label("location_label", ending.epilogue_location);
        if show {
            app.ui_set_label("choices_hint", story::UI_EPILOGUE_HINT);
        }
        for (i, name) in CHOICE_NAMES.iter().enumerate() {
            if show && i == 0 {
                app.ui_set_visible(name, true);
                app.ui_set_disabled(name, false);
                app.ui_set_label(name, story::UI_EPILOGUE_BTN);
            } else {
                app.ui_set_visible(name, false);
            }
        }
        return;
    }

    let scene = story_engine::current_scene(&rt.state);
    let day_idx = (scene.day as usize).clamp(1, 21) - 1;
    let act_idx = (scene.act as usize).clamp(1, 4) - 1;
    app.ui_set_label("day_label", story::DAY_LABELS[day_idx]);
    app.ui_set_label("act_label", story::ACT_NAMES[act_idx]);
    app.ui_set_label("location_label", scene.location);
    if show {
        app.ui_set_label(
            "choices_hint",
            if scene.ending_trigger {
                story::UI_ENDING_CHOOSE
            } else {
                story::UI_HINT_CHOOSE
            },
        );
    }
    let visible = story_engine::visible_choices(scene.choices, &rt.state);
    let timer_expired = rt.timer.is_expired();
    for (i, name) in CHOICE_NAMES.iter().enumerate() {
        let label = if show {
            visible[i]
                .and_then(|orig| scene.choices.get(orig))
                .map(|c| c.label)
        } else {
            None
        };
        match label {
            Some(label) => {
                app.ui_set_visible(name, true);
                app.ui_set_disabled(name, timer_expired);
                app.ui_set_label(name, label);
            }
            None => {
                app.ui_set_visible(name, false);
            }
        }
    }
    let timer_show = rt.timer_visible();
    app.ui_set_visible("timer_wrap", timer_show);
    if let Some(def) = scene.timer {
        app.ui_set_label(
            "timer_label",
            if timer_expired {
                story::UI_TIMER_EXPIRED_HINT
            } else {
                def.label
            },
        );
        app.ui_set_label(
            "timer_seconds_label",
            story::timer_seconds_label(rt.timer.remaining_secs_ceil()),
        );
    }
}

fn sync_journal(app: &mut GameApp, rt: &Runtime) {
    let total_pages = rt
        .state
        .journal
        .len()
        .div_ceil(world::JOURNAL_PER_PAGE)
        .max(1);
    let page = rt.journal_page.min(total_pages - 1);
    world::apply_journal_page(
        app,
        &rt.state.journal,
        page,
        rt.font_scale_pct,
        story::UI_JOURNAL_EMPTY,
        rt.journal_fresh_count,
    );
    app.ui_set_label(
        "journal_page_label",
        story::journal_page_label(page + 1, total_pages),
    );
    app.ui_set_disabled("journal_prev_btn", page == 0);
    app.ui_set_disabled("journal_next_btn", page + 1 >= total_pages);
}

fn sync_dossier(app: &mut GameApp, rt: &Runtime) {
    let per_page = crate::layout::metrics(app).dossier_per_page(rt.font_scale_pct);
    let total_pages = story::DOSSIER_COUNT.div_ceil(per_page) + 1;
    let page = rt.dossier_page.min(total_pages - 1);
    world::apply_dossier_page(
        app,
        &rt.state.character_updates,
        rt.state.motive,
        page,
        rt.font_scale_pct,
        rt.dossier_fresh_mask,
    );
    app.ui_set_label(
        "dossier_page_label",
        story::journal_page_label(page + 1, total_pages),
    );
    app.ui_set_disabled("dossier_prev_btn", page == 0);
    app.ui_set_disabled("dossier_next_btn", page + 1 >= total_pages);
}

fn sync_ending(app: &mut GameApp, rt: &Runtime) {
    let page = (rt.ending_page as usize).min(3);
    app.ui_set_label("ending_page_label", story::journal_page_label(page + 1, 4));
    app.ui_set_disabled("ending_prev_btn", page == 0);
    app.ui_set_disabled("ending_next_btn", page >= 3);
    match page {
        1 => {
            app.ui_set_label("ending_title", story::UI_ENDING_MOTIVE_TITLE);
            world::apply_ending_motive_page(app, &rt.state, rt.ending, rt.font_scale_pct);
        }
        2 => {
            app.ui_set_label("ending_title", story::UI_ENDING_ANALYSIS_TITLE);
            world::apply_ending_analysis_page(app, &rt.state, rt.font_scale_pct);
        }
        3 => {
            app.ui_set_label("ending_title", story::UI_ENDING_GLOSSARY_TITLE);
            world::apply_ending_glossary_page(app, rt.font_scale_pct);
        }
        _ => {
            let ending = story_engine::ending_def(rt.ending);
            app.ui_set_label("ending_title", ending.title);
            world::apply_ending_summary_page(
                app,
                rt.ending,
                rt.state.tariq,
                rt.state.unlocked_count(),
                rt.font_scale_pct,
            );
        }
    }
}
