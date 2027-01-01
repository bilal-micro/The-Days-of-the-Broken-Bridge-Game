use mp_runtime::prelude::*;
use mp_schema::SpriteRenderer;

use crate::generated::story_shaped as story;
use crate::state::Screen;
use crate::storage;
use crate::tension;
use crate::timer::{CrisisTimer, EXPIRED_TICKS, RECOVERY_TICKS, TensionStage, TimerEvent};
use crate::world;

fn scene() -> mp_schema::Scene {
    serde_json::from_str(include_str!("../../main.scene.json")).expect("valid scene")
}

fn advance_to_choices(rt: &mut crate::runtime::Runtime, app: &mut GameApp) {
    let mut guard = 0;
    while !rt.choices_visible() && guard < 200 {
        rt.beat_next(app);
        rt.tick(app);
        guard += 1;
    }
    assert!(rt.choices_visible(), "choices never became visible");
    rt.tick(app);
}

fn runtime_on_scene_two() -> (GameApp, crate::runtime::Runtime) {
    let mut app = GameApp::from_scene(scene(), 42).expect("build app");
    let mut rt = crate::runtime::Runtime::new(&mut app);
    rt.start_new_game(&mut app);
    advance_to_choices(&mut rt, &mut app);
    rt.choose_visible(&mut app, 0);
    advance_to_choices(&mut rt, &mut app);
    rt.choose_visible(&mut app, 0);
    advance_to_choices(&mut rt, &mut app);
    assert_eq!(rt.state.scene, 2);
    (app, rt)
}

#[test]
fn part_a_regression_assertions() {
    let raw = include_str!("../../data/story_source.json");
    let src: serde_json::Value = serde_json::from_str(raw).expect("story source JSON");
    assert_eq!(
        src["about_lines"][3].as_str().unwrap(),
        "مشهد تمهيدي وعشرون مشهداً وأربعة فصول وست نهايات. كل قرار يترك أثراً حقيقياً في أهل المحطة وفي مفكرتك."
    );
    let scenes = src["scenes"].as_array().unwrap();
    assert_eq!(scenes[0]["id"].as_str(), Some("scene_00"));
    for b in scenes[0]["beats"].as_array().unwrap() {
        let v = b["variant"].as_str().unwrap();
        assert!(
            !v.starts_with("motive_"),
            "scene_00 still has motive beat {v}"
        );
    }
    for b in scenes[1]["beats"].as_array().unwrap() {
        let t = b["text"].as_str().unwrap();
        assert!(
            !t.starts_with("اسمي يوسف، تسعة وعشرون"),
            "scene_01 duplicate self-intro remains"
        );
    }
    for scene in scenes {
        for b in scene["beats"].as_array().unwrap() {
            assert!(
                !b["text"].as_str().unwrap().contains("همس داخلي"),
                "literal whisper prefix remains in {}",
                scene["id"].as_str().unwrap()
            );
        }
        if let Some(alt) = scene.get("alt") {
            for b in alt["beats"].as_array().unwrap() {
                assert!(!b["text"].as_str().unwrap().contains("همس داخلي"));
            }
        }
    }
    assert!(!raw.contains("أمي؛ عدتُ نفسي"));
    assert!(raw.contains("وجه أمي لا يفارقني"));
    assert!(!raw.contains("لا يُهزم أحدك"));
    assert!(raw.contains("صرتَ لا يهزمك أحد"));
    assert!(!raw.contains("سجناك"));
    assert!(raw.contains("سجنك"));
    assert!(!raw.contains("لكنهن يعنيان"));
    assert!(raw.contains("لكنهما يعنيان"));
    assert!(raw.contains("إنساناً يختنق وحده."));
    assert!(raw.contains("إيصالات التوريد المختومة التي تُبرّئ العمال"));
    assert!(!raw.contains("flag_clinic_delayed"));

    // Flag naming unified to flag_took_cairo_deal.
    let scene10 = scenes.iter().find(|s| s["id"] == "scene_10").unwrap();
    assert_eq!(
        scene10["beats"][0]["variant"].as_str(),
        Some("flag_took_cairo_deal")
    );
    let scene15 = scenes.iter().find(|s| s["id"] == "scene_15").unwrap();
    assert!(
        scene15["beats"]
            .as_array()
            .unwrap()
            .iter()
            .any(|b| b["variant"] == "flag_took_cairo_deal")
    );

    // Delayed clinic outcome note assigned on scene_04 choice 1.
    let scene04 = scenes.iter().find(|s| s["id"] == "scene_04").unwrap();
    assert_eq!(
        scene04["choices"][1]["char_updates"]["amina"].as_str(),
        Some("cn_amina_s4_delayed")
    );
    assert!(src["character_notes"].get("cn_amina_s4_delayed").is_some());
    assert!(src["character_notes"].get("cn_hassan_s15_freeze").is_some());
    assert!(src["character_notes"].get("cn_tariq_s16_freeze").is_some());

    // Five base crisis scenes carry timers; scene_16 alt does not.
    for sid in ["scene_02", "scene_04", "scene_06", "scene_15", "scene_16"] {
        let s = scenes.iter().find(|s| s["id"] == sid).unwrap();
        assert!(s.get("timer").is_some(), "{sid} missing timer");
    }
    let scene16 = scenes.iter().find(|s| s["id"] == "scene_16").unwrap();
    assert!(scene16["alt"].get("timer").is_none());

    // Standardized axis_reasons wording.
    let reasons = src["axis_reasons"].as_array().unwrap();
    assert_eq!(
        reasons[18]["text"].as_str(),
        Some("تركت الدواء يتأخر عن الطفل بسبب المماطلة الرسمية")
    );
}

#[test]
fn crisis_timer_stages_ticks_expiry_recovery_and_pause() {
    let def = story::SCENES[2].timer.expect("scene_02 timer");
    let total = def.seconds as f32;
    let mut t = CrisisTimer::new();
    assert_eq!(t.step(true, true, false), TimerEvent::None);
    t.arm(2, def);
    assert_eq!(t.armed_scene(), Some(2));
    assert!(t.is_armed_for(2));
    assert_eq!(t.remaining_secs_ceil(), def.seconds);
    assert_eq!(t.urgency(), 0.0);

    // Reveal / earlier beats: cannot tick -> frozen and calm.
    for _ in 0..120 {
        assert_eq!(t.step(true, false, false), TimerEvent::None);
    }
    assert_eq!(t.remaining(), total);
    assert_eq!(t.urgency(), 0.0);

    // Quiet reading mode cancels immediately.
    let mut q = CrisisTimer::new();
    q.arm(2, def);
    q.step(false, true, false);
    assert!(!q.is_active());
    assert_eq!(q.urgency(), 0.0);
    assert_eq!(q.armed_scene(), None);

    // Pause freezes remaining time.
    let mut p = CrisisTimer::new();
    p.arm(2, def);
    for _ in 0..60 {
        p.step(true, true, false);
    }
    let held = p.remaining();
    assert!(held < total);
    for _ in 0..120 {
        assert_eq!(p.step(true, true, true), TimerEvent::None);
    }
    assert_eq!(p.remaining(), held);

    let mut ticks = 0;
    let mut urgent = 0;
    let mut critical_seen = false;
    let mut expired_seen = false;
    let mut committed = false;
    for _ in 0..(def.seconds as usize * 60 + 40) {
        match t.step(true, true, false) {
            TimerEvent::Tick => ticks += 1,
            TimerEvent::UrgentTick => {
                urgent += 1;
                assert_eq!(t.stage(), TensionStage::Critical);
                critical_seen = true;
            }
            TimerEvent::Expired => {
                expired_seen = true;
                assert_eq!(t.stage(), TensionStage::Expired);
                assert!(t.flash_alpha() > 0.0);
                assert_eq!(t.remaining_secs_ceil(), 0);
            }
            TimerEvent::CommitTimeout => {
                committed = true;
                break;
            }
            TimerEvent::None => {}
        }
    }
    assert!(ticks >= 1, "expected at least one 1s watch tick");
    assert!(critical_seen, "expected critical stage");
    assert!(urgent >= 1, "expected urgent 0.5s ticks");
    assert!(expired_seen, "expected expiration event");
    assert!(committed, "expected commit timeout after 0.6s");

    // Recovery eases back to 0 over 0.40s.
    t.begin_recovery();
    assert!(t.urgency() > 0.9);
    let start = t.urgency();
    let mut last = start;
    for _ in 0..RECOVERY_TICKS {
        t.step(true, true, false);
        assert!(t.urgency() <= last + 1e-6);
        last = t.urgency();
    }
    assert_eq!(t.urgency(), 0.0);
    assert!(t.is_calm());
    assert_eq!(t.stage(), TensionStage::Calm);

    // Cancel instant returns everything to zero.
    let mut c = CrisisTimer::new();
    c.arm(2, def);
    for _ in 0..300 {
        c.step(true, true, false);
    }
    c.cancel_instant();
    assert_eq!(c.urgency(), 0.0);
    assert!(!c.is_active());
    assert!(!c.is_expired());
    assert!(!c.is_recovering());
    assert_eq!(c.remaining(), 0.0);
}

#[test]
fn runtime_timer_fairness_lockout_pause_quiet_mode_and_save_reset() {
    // Fairness: timer only starts when choices are visible on a timed base scene.
    let (mut app, mut rt) = runtime_on_scene_two();
    assert!(rt.timer.is_active());
    assert_eq!(rt.timer.armed_scene(), Some(2));
    assert!(rt.timer_visible());
    let total = story::SCENES[2].timer.expect("scene_02 timer").seconds as f32;
    let remaining_start = rt.timer.remaining();
    assert!(remaining_start > total - 0.5 && remaining_start <= total);

    // Overlay pause: Journal/Dossier freezes remaining time.
    rt.open_dossier(&mut app);
    let before_pause = rt.timer.remaining();
    for _ in 0..60 {
        rt.tick(&mut app);
    }
    assert_eq!(rt.timer.remaining(), before_pause);
    rt.close_dossier(&mut app);
    rt.tick(&mut app);
    assert!(rt.timer.remaining() < before_pause);

    // Beat back-navigation pauses and resumes without resetting to full duration.
    for _ in 0..120 {
        rt.tick(&mut app);
    }
    let before_back = rt.timer.remaining();
    assert!(before_back < total - 0.5);
    rt.beat_prev(&mut app);
    assert!(!rt.choices_visible());
    for _ in 0..120 {
        rt.tick(&mut app);
    }
    assert_eq!(rt.timer.remaining(), before_back);
    rt.beat_next(&mut app);
    assert!(rt.choices_visible());
    rt.tick(&mut app);
    let after_return = rt.timer.remaining();
    assert!(after_return <= before_back + 1e-3);
    assert!(
        after_return < total - 0.5,
        "timer must not reset on back-navigation"
    );

    // Quiet Reading Mode cancels instantly and re-enables from full duration.
    rt.state.crisis_timer_enabled = false;
    rt.tick(&mut app);
    assert_eq!(rt.timer.urgency(), 0.0);
    assert!(!rt.timer.is_active());
    assert!(!rt.timer_visible());
    rt.state.crisis_timer_enabled = true;
    rt.tick(&mut app);
    assert!(rt.timer.is_active());
    assert!(
        rt.timer.remaining() > total - 0.5,
        "re-enable arms from full duration"
    );

    // Expiration lockout: late choice click ignored, then commit advances once.
    for _ in 0..(total as usize * 60 + 2) {
        rt.tick(&mut app);
    }
    assert!(rt.timer.is_expired());
    assert_eq!(rt.state.scene, 2);
    let scene_before = rt.state.scene;
    let meters_before = rt.state.meters;
    let flags_before = rt.state.flags;
    rt.choose_visible(&mut app, 0);
    assert_eq!(rt.state.scene, scene_before);
    assert_eq!(rt.state.meters, meters_before);
    assert_eq!(rt.state.flags, flags_before);

    for _ in 0..EXPIRED_TICKS {
        rt.tick(&mut app);
    }
    assert_eq!(rt.state.scene, 3, "timeout commits and advances once");
    assert!(rt.state.flag(story::FLAG_TIMED_OUT_S02));
    assert!(rt.state.flag(story::FLAG_RUSTUM_ALERTED));
    assert_eq!(
        rt.state.history.last().map(|&h| (h & 0x0f) as u8),
        Some(story::CHOICE_TIMEOUT)
    );
    assert_eq!(rt.state.meters.insight_vs_illusion, 0);
    assert_eq!(rt.state.meters.human_vs_ideology, 2);

    // Save/load mid-choice resets timer to full duration.
    let (mut app2, mut rt2) = runtime_on_scene_two();
    for _ in 0..240 {
        rt2.tick(&mut app2);
    }
    assert!(rt2.timer.remaining() < total - 3.5);
    storage::persist_save(&mut app2, &rt2.state);
    let mut rt3 = crate::runtime::Runtime::new(&mut app2);
    assert!(rt3.continue_game(&mut app2));
    assert_eq!(rt3.screen, Screen::Game);
    assert_eq!(rt3.state.scene, 2);
    rt3.tick(&mut app2);
    assert!(rt3.timer.is_active());
    assert!(
        rt3.timer.remaining() > total - 0.5,
        "continue_game must reset crisis timer to full duration"
    );
}

#[test]
fn tension_visuals_track_timer_and_restore_baseline() {
    let mut app = GameApp::from_scene(scene(), 42).expect("build app");
    let def = story::SCENES[2].timer.expect("scene_02 timer");
    let mut timer = CrisisTimer::new();

    let bg_color = |app: &GameApp| {
        let bg = app
            .world()
            .get::<&SpriteRenderer>(StableId::new(world::ENTITY_BG))
            .unwrap();
        bg.color
    };
    let bg_xy = |app: &GameApp| {
        let tr = app
            .world()
            .get::<&Transform>(StableId::new(world::ENTITY_BG))
            .unwrap();
        (tr.x, tr.y)
    };
    let line_x = |app: &GameApp| {
        let tr = app
            .world()
            .get::<&Transform>(StableId::new(world::ENTITY_LINES[0]))
            .unwrap();
        tr.x
    };
    let fill_state = |app: &GameApp| {
        let fill = app
            .world()
            .get::<&ShapeSdf>(StableId::new(world::ENTITY_TIMER_FILL))
            .unwrap();
        (fill.fill, fill.size)
    };
    let fade_alpha = |app: &GameApp| {
        let fade = app
            .world()
            .get::<&ShapeSdf>(StableId::new(world::ENTITY_FADE))
            .unwrap();
        fade.fill[3]
    };

    let scrim_state = |app: &GameApp| {
        let scrim = app
            .world()
            .get::<&ShapeSdf>(StableId::new(world::ENTITY_MOOD_SCRIM))
            .unwrap();
        (scrim.fill, scrim.border, scrim.border_width)
    };

    // Calm baseline.
    tension::apply_visual_tension(&mut app, &timer);
    assert_eq!(bg_color(&app), [1.0, 1.0, 1.0, 1.0]);
    let (fill, border, border_width) = scrim_state(&app);
    assert_eq!(fill[3], 0.0);
    assert_eq!(border[3], 0.0);
    assert_eq!(border_width, 0.0);

    // Mounting stage dims background, fades in vignette and shrinks timer bar.
    timer.arm(2, def);
    for _ in 0..120 {
        timer.step(true, true, false);
    }
    tension::apply_visual_tension(&mut app, &timer);
    assert!(
        bg_color(&app)[0] < 1.0,
        "background must dim during countdown"
    );
    let (fill, border, border_width) = scrim_state(&app);
    assert!(border[3] > 0.0 || fill[3] > 0.0);
    assert_eq!(border_width, 220.0);
    let (fill_col, fill_size) = fill_state(&app);
    assert!(fill_col[3] > 0.0);
    assert!(fill_size[0] < 880.0 && fill_size[0] > 0.0);
    // Dialogue text entities never receive micro-shake.
    assert_eq!(line_x(&app), world::DIALOGUE_TEXT_X);

    // Critical stage: micro-shake on BG/portrait/timer entities only.
    let mut guard = 0;
    while timer.stage() != TensionStage::Critical && guard < (def.seconds as usize) * 60 + 200 {
        timer.step(true, true, false);
        guard += 1;
    }
    assert_eq!(timer.stage(), TensionStage::Critical);
    let mut shook = false;
    for _ in 0..8 {
        timer.step(true, true, false);
        tension::apply_visual_tension(&mut app, &timer);
        let (x, y) = bg_xy(&app);
        if (x - 540.0).abs() > 0.01 || (y - 1200.0).abs() > 0.01 {
            shook = true;
        }
        assert_eq!(line_x(&app), world::DIALOGUE_TEXT_X);
    }
    assert!(shook, "critical stage must micro-shake BG");

    // Expiration: crimson flash lives on mood scrim, never ENTITY_FADE.
    while !timer.is_expired() {
        timer.step(true, true, false);
    }
    tension::apply_visual_tension(&mut app, &timer);
    let (fill, border, _) = scrim_state(&app);
    assert!(
        fill[3] > 0.3 && border[3] > 0.0,
        "expiration flash must brighten the mood scrim fill"
    );
    assert_eq!(
        fade_alpha(&app),
        0.0,
        "ENTITY_FADE stays dedicated to transitions"
    );

    // Recovery restores exact baseline colors, transforms and overlays.
    timer.begin_recovery();
    for _ in 0..RECOVERY_TICKS {
        timer.step(true, true, false);
    }
    tension::apply_visual_tension(&mut app, &timer);
    assert_eq!(bg_color(&app), [1.0, 1.0, 1.0, 1.0]);
    assert_eq!(bg_xy(&app), (540.0, 1200.0));
    let (fill, border, border_width) = scrim_state(&app);
    assert_eq!(fill[3], 0.0);
    assert_eq!(border[3], 0.0);
    assert_eq!(border_width, 0.0);
    assert_eq!(fill_state(&app).0[3], 0.0);
}

#[test]
fn timeout_advancing_to_untimed_scene_resets_tension_baseline() {
    let (mut app, mut rt) = runtime_on_scene_two();
    let total = story::SCENES[2].timer.expect("scene_02 timer").seconds as usize;
    let mut ticks = 0;
    while rt.state.scene == 2 && ticks < total * 60 + 120 {
        rt.tick(&mut app);
        ticks += 1;
    }
    assert_eq!(rt.state.scene, 3, "timeout must advance to scene_03");
    assert_eq!(rt.timer.urgency(), 0.0);
    assert_eq!(rt.timer.flash_alpha(), 0.0);
    assert!(!rt.timer.is_active());
    assert!(!rt.timer.is_expired());
    assert!(!rt.timer.is_recovering());

    // Verify scene_03 remains 100% untinted across ticks while beats are untimed.
    for _ in 0..30 {
        rt.tick(&mut app);
    }
    let bg_color = app
        .world()
        .get::<&SpriteRenderer>(StableId::new(world::ENTITY_BG))
        .unwrap()
        .color;
    let bg_tr = app
        .world()
        .get::<&Transform>(StableId::new(world::ENTITY_BG))
        .unwrap();
    let portrait_color = app
        .world()
        .get::<&SpriteRenderer>(StableId::new(world::ENTITY_PORTRAIT))
        .unwrap()
        .color;
    let scrim = app
        .world()
        .get::<&ShapeSdf>(StableId::new(world::ENTITY_MOOD_SCRIM))
        .expect("mood scrim shape");
    assert_eq!(bg_color, [1.0, 1.0, 1.0, 1.0]);
    assert_eq!((bg_tr.x, bg_tr.y), (540.0, 1200.0));
    assert_eq!(
        [portrait_color[0], portrait_color[1], portrait_color[2]],
        [1.0, 1.0, 1.0]
    );
    assert_eq!(scrim.fill[3], 0.0, "center flash/tint alpha must be 0");
    assert_eq!(scrim.border[3], 0.0, "edge scrim alpha must be 0");
    assert_eq!(
        scrim.border_width, 0.0,
        "scrim border width must reset to 0"
    );

    // Recovery also converges to calm even while choices_visible() is false.
    let mut rec_timer = CrisisTimer::new();
    rec_timer.arm(2, story::SCENES[2].timer.expect("scene_02 timer"));
    for _ in 0..((total * 60 * 3) / 5).max(60) {
        rec_timer.step(true, true, false);
    }
    assert!(rec_timer.urgency() > 0.4);
    rec_timer.begin_recovery();
    for _ in 0..RECOVERY_TICKS {
        rec_timer.step(true, false, false);
    }
    assert_eq!(rec_timer.urgency(), 0.0);
    assert!(rec_timer.is_calm());

    // Timer bar track and fill stay horizontally centered in the active layout,
    // clear below the dialogue nav row.
    let m = crate::layout::metrics(&app);
    let track_tr = app
        .world()
        .get::<&Transform>(StableId::new(world::ENTITY_TIMER_TRACK))
        .unwrap();
    let fill_tr = app
        .world()
        .get::<&Transform>(StableId::new(world::ENTITY_TIMER_FILL))
        .unwrap();
    let track_shape = app
        .world()
        .get::<&ShapeSdf>(StableId::new(world::ENTITY_TIMER_TRACK))
        .unwrap();
    let fill_shape = app
        .world()
        .get::<&ShapeSdf>(StableId::new(world::ENTITY_TIMER_FILL))
        .unwrap();
    assert_eq!(track_tr.x, m.timer_track_x);
    assert_eq!(fill_tr.x, m.timer_track_x);
    assert_eq!(track_tr.y, m.timer_track_y);
    assert_eq!(fill_tr.y, m.timer_track_y);
    assert_eq!(track_shape.size, [m.timer_track_w, 18.0]);
    assert_eq!(fill_shape.size[1], m.timer_fill_h);
    assert_eq!(m.top_bar_bottom_y, 180.0);
    assert_eq!(m.dialogue_nav_top_y, 1486.0);
    assert_eq!(m.dialogue_nav_bottom_y, 1566.0);
    assert_eq!(m.notify_card_top, 198.0);
    assert!(
        track_tr.y - track_shape.size[1] * 0.5 > m.dialogue_nav_bottom_y,
        "timer bar must sit clear below dialogue nav row"
    );
    assert_eq!(world::TOP_BAR_BOTTOM_Y, 180.0);
    assert_eq!(world::DIALOGUE_NAV_TOP_Y, 1486.0);
    assert_eq!(world::DIALOGUE_NAV_BOTTOM_Y, 1566.0);
    assert_eq!(world::NOTIFY_CARD_TOP, 198.0);
}
