//! Name-addressed UI synchronization for the authored MainPalace scene tree.
use mp_runtime::prelude::*;
use mp_schema::WidgetDef;

use crate::generated::story_shaped as story;
use crate::runtime::Runtime;
use crate::state::Screen;
use crate::story_engine;

const SCREENS: [(&str, Screen); 5] = [
    ("title_screen", Screen::Title),
    ("game_screen", Screen::Game),
    ("journal_screen", Screen::Journal),
    ("about_screen", Screen::About),
    ("ending_screen", Screen::Ending),
];

const TRACKED: [&str; 13] = [
    "start_btn",
    "continue_btn",
    "about_btn",
    "journal_btn",
    "mute_btn",
    "choice_1",
    "choice_2",
    "choice_3",
    "choice_4",
    "journal_close_btn",
    "about_close_btn",
    "ending_restart_btn",
    "ending_title_btn",
];

const CHOICE_NAMES: [&str; 4] = ["choice_1", "choice_2", "choice_3", "choice_4"];

const JOURNAL_SLOTS: [&str; 32] = [
    "jr_1", "jr_2", "jr_3", "jr_4", "jr_5", "jr_6", "jr_7", "jr_8", "jr_9", "jr_10", "jr_11",
    "jr_12", "jr_13", "jr_14", "jr_15", "jr_16", "jr_17", "jr_18", "jr_19", "jr_20", "jr_21",
    "jr_22", "jr_23", "jr_24", "jr_25", "jr_26", "jr_27", "jr_28", "jr_29", "jr_30", "jr_31",
    "jr_32",
];

const ENDING_SLOTS: [&str; 12] = [
    "ending_1",
    "ending_2",
    "ending_3",
    "ending_4",
    "ending_5",
    "ending_6",
    "ending_7",
    "ending_8",
    "ending_9",
    "ending_10",
    "ending_11",
    "ending_12",
];

const AXIS_BARS: [&str; 4] = ["axis_1_bar", "axis_2_bar", "axis_3_bar", "axis_4_bar"];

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
    for (name, screen) in SCREENS {
        app.ui_set_visible(name, screen == rt.screen);
    }
    match rt.screen {
        Screen::Title => {
            app.ui_set_disabled("continue_btn", !rt.has_save);
        }
        Screen::Game => sync_game(app, rt),
        Screen::Journal => sync_journal(app, rt),
        Screen::About => {}
        Screen::Ending => sync_ending(app, rt),
    }
}

fn sync_game(app: &mut GameApp, rt: &Runtime) {
    let scene = story_engine::current_scene(&rt.state);
    let day_idx = (scene.day as usize).clamp(1, 21) - 1;
    let act_idx = (scene.act as usize).clamp(1, 4) - 1;
    app.ui_set_label("day_label", story::DAY_LABELS[day_idx]);
    app.ui_set_label("act_label", story::ACT_NAMES[act_idx]);
    app.ui_set_label("location_label", scene.location);
    app.ui_set_label(
        "mute_btn",
        if rt.state.muted {
            story::UI_MUTE_OFF
        } else {
            story::UI_MUTE_ON
        },
    );

    let show = rt.choices_visible();
    app.ui_set_visible("choices_hint_wrap", show);
    app.ui_set_visible("choices_hint", show);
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
    let visible = story_engine::visible_choices(scene, &rt.state);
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
                app.ui_set_disabled(name, false);
                app.ui_set_label(name, label);
            }
            None => {
                app.ui_set_visible(name, false);
            }
        }
    }
}

fn sync_journal(app: &mut GameApp, rt: &Runtime) {
    let mut slots: Vec<&'static str> = Vec::with_capacity(32);
    let entries: Vec<u8> = rt.state.journal.iter().rev().take(8).copied().collect();
    if entries.is_empty() {
        slots.push(story::UI_JOURNAL_EMPTY);
    } else {
        for (idx, id) in entries.iter().enumerate() {
            slots.extend_from_slice(story::journal_lines(*id));
            if idx + 1 < entries.len() {
                slots.push("");
            }
        }
    }
    for (i, name) in JOURNAL_SLOTS.iter().enumerate() {
        app.ui_set_label(name, slots.get(i).copied().unwrap_or(""));
    }
}

fn sync_ending(app: &mut GameApp, rt: &Runtime) {
    let ending = story_engine::ending_def(rt.ending);
    app.ui_set_label("ending_title", ending.title);
    for (i, name) in ENDING_SLOTS.iter().enumerate() {
        let has = ending.body.get(i).is_some();
        app.ui_set_visible(name, has);
        app.ui_set_label(name, ending.body.get(i).copied().unwrap_or(""));
    }
    for (i, name) in ["ending_tariq_1", "ending_tariq_2"].iter().enumerate() {
        let has = ending.tariq.get(i).is_some();
        app.ui_set_visible(name, has);
        app.ui_set_label(name, ending.tariq.get(i).copied().unwrap_or(""));
    }
    let unlocked = (rt.state.unlocked_count() as usize).min(6);
    app.ui_set_label("ending_progress", story::ENDINGS_PROGRESS[unlocked]);
    for (axis, name) in AXIS_BARS.iter().enumerate() {
        app.ui_set_slider(name, rt.state.meters.normalized(axis as u8));
    }
}
