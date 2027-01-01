use crate::generated::story_shaped as story;
use crate::state::GameState;
use crate::story_engine::{self, Flow};

#[test]
fn no_broken_references_and_timeout_outcomes_resolve() {
    let notes_len = story::CHARACTER_NOTES.len();
    assert_eq!(story::MOTIVE_REFLECTIONS.len(), 18);
    for motive in 1..=3u8 {
        for ending in 1..=6u8 {
            assert!(!story::motive_reflection(motive, ending).is_empty());
        }
    }
    let known_flags_mask: u32 = (1 << 25) - 1;
    let mut timed_scenes = 0usize;
    for scene in story::SCENES.iter() {
        if let Some(timer) = scene.timer {
            timed_scenes += 1;
            assert!(timer.seconds >= 10);
            assert!(timer.warning_seconds > 0 && timer.warning_seconds < timer.seconds);
            assert!(!timer.label.is_empty());
            assert!(timer.outcome.journal != 0);
            assert!(story::journal_entry(timer.outcome.journal).is_some());
            assert_eq!(
                timer.outcome.effects.set_flags & !known_flags_mask,
                0,
                "unknown timeout set flag in {}",
                scene.id
            );
            assert_eq!(
                timer.outcome.effects.clear_flags & !known_flags_mask,
                0,
                "unknown timeout clear flag in {}",
                scene.id
            );
            for &(npc, note) in timer.outcome.char_updates {
                assert!(npc < 7);
                assert!(note > 0 && (note as usize) <= notes_len);
            }
            for axis in 0..4u8 {
                let delta = match axis {
                    0 => timer.outcome.effects.justice,
                    1 => timer.outcome.effects.insight,
                    2 => timer.outcome.effects.boundaries,
                    _ => timer.outcome.effects.human,
                };
                if delta != 0 {
                    assert!(
                        story::AXIS_REASONS.iter().any(|r| {
                            r.scene_id == scene.id
                                && !r.is_alt
                                && r.choice == story::CHOICE_TIMEOUT
                                && r.axis == axis
                                && r.delta == delta
                                && !r.text.is_empty()
                        }),
                        "missing timeout axis reason {} axis {}",
                        scene.id,
                        axis
                    );
                }
            }
        }
        for ch in scene.choices.iter() {
            if ch.journal != 0 {
                assert!(story::journal_entry(ch.journal).is_some());
            }
            for &jid in &ch.journal_by_motive {
                if jid != 0 {
                    assert!(story::journal_entry(jid).is_some());
                }
            }
            for &(npc, note) in ch.char_updates {
                assert!(npc < 7);
                assert!(note > 0 && (note as usize) <= notes_len);
            }
        }
        if let Some(alt) = scene.alt {
            assert!(alt.beats.iter().all(|b| !b.variant.is_empty()));
        }
    }
    assert_eq!(
        timed_scenes, 5,
        "exactly five base crisis scenes carry timers"
    );
    // Timeout journal entries carry meaningful headers and text.
    for id in 1..=(story::JOURNALS.len() as u8) {
        let j = story::journal_entry(id).unwrap();
        assert!(!j.header.is_empty());
        assert!(!j.text.is_empty());
    }
}

#[test]
fn all_variants_handled_and_no_contradictory_double_beats() {
    let handled = [
        "any",
        "ruler_kamal",
        "ruler_mansour",
        "ruler_council",
        "ruler_rustum",
        "ruler_other",
        "not_ruler_kamal",
        "not_ruler_mansour",
        "tariq_zealot",
        "tariq_spy",
        "tariq_principled",
        "tariq_other",
        "prev_0",
        "prev_1",
        "prev_2",
        "prev_3",
        "flag_took_deal",
        "flag_took_cairo_deal",
        "flag_no_deal",
        "flag_opened_amina",
        "flag_closed_amina",
        "flag_s07_workshop",
        "flag_s13_clinic",
        "flag_s14_strike",
        "flag_s16_prevented",
        "flag_not_s16_prevented",
        "flag_salem_arrested",
        "flag_salem_free",
        "flag_saved_fire",
        "flag_saved_actual_fire",
        "flag_files_fire",
        "trust_kamal_high",
        "trust_mansour_high",
        "motive_family",
        "motive_honor",
        "motive_peace",
        "flag_rustum_alerted",
        "flag_knows_secret_cache",
        "flag_clinic_delayed",
        "flag_official_charge_filed",
        "flag_shared_own_ration",
        "flag_council_guarded_privileges",
        "flag_evidence_fragile",
        "flag_kept_ledger_sheet",
        "flag_not_rustum_alerted",
        "flag_not_knows_secret_cache",
        "flag_not_clinic_delayed",
        "flag_not_official_charge_filed",
        "flag_not_shared_own_ration",
        "flag_not_evidence_fragile",
        "flag_timed_out_s02",
        "flag_timed_out_s04",
        "flag_timed_out_s06",
        "flag_timed_out_s15",
        "flag_timed_out_s16",
    ];
    for scene in story::SCENES.iter() {
        for b in scene.beats {
            assert!(
                handled.contains(&b.variant),
                "unhandled variant {} in {}",
                b.variant,
                scene.id
            );
            assert!(!b.variant.is_empty());
        }
        if let Some(alt) = scene.alt {
            for b in alt.beats {
                assert!(
                    handled.contains(&b.variant),
                    "unhandled variant {} in {}.alt",
                    b.variant,
                    scene.id
                );
            }
        }
    }

    // CHOICE_TIMEOUT suppresses prev_0..prev_3 variants.
    let mut st = GameState::new_run(0, false);
    st.scene = 5;
    st.record_timeout(4);
    for v in ["prev_0", "prev_1", "prev_2", "prev_3"] {
        assert!(!story::scene_variant_matches_state(v, &st), "{v}");
    }

    // Scene 05: prev_1 and timeout_s04 are mutually exclusive.
    let mut s05_choice = GameState::new_run(0, false);
    s05_choice.scene = 5;
    s05_choice.record_choice(4, 1);
    s05_choice.flags |= story::FLAG_CLINIC_DELAYED;
    let mut s05_timeout = GameState::new_run(0, false);
    s05_timeout.scene = 5;
    s05_timeout.record_timeout(4);
    s05_timeout.flags |= story::FLAG_TIMED_OUT_S04;
    assert!(story::scene_variant_matches_state("prev_1", &s05_choice));
    assert!(!story::scene_variant_matches_state(
        "flag_timed_out_s04",
        &s05_choice
    ));
    assert!(story::scene_variant_matches_state(
        "flag_timed_out_s04",
        &s05_timeout
    ));
    assert!(!story::scene_variant_matches_state("prev_1", &s05_timeout));

    // Scene 17/19: saved fire, files fire, s16_prevented and timeout_s16 are mutually exclusive.
    let variants = [
        "flag_saved_actual_fire",
        "flag_files_fire",
        "flag_timed_out_s16",
    ];
    let mut states = Vec::new();
    let mut saved = GameState::new_run(0, false);
    saved.scene = 17;
    saved.flags = story::FLAG_SAVED_PEOPLE_FIRE;
    states.push(saved);
    let mut files = GameState::new_run(0, false);
    files.scene = 17;
    states.push(files);
    let mut timeout = GameState::new_run(0, false);
    timeout.scene = 17;
    timeout.flags = story::FLAG_TIMED_OUT_S16;
    states.push(timeout);
    let mut prevented = GameState::new_run(0, false);
    prevented.scene = 17;
    prevented.flags = story::FLAG_SAVED_PEOPLE_FIRE | story::FLAG_S16_PREVENTED;
    states.push(prevented);
    for st in &states {
        let matches = variants
            .iter()
            .filter(|v| story::scene_variant_matches_state(v, st))
            .count();
        assert!(
            matches <= 1,
            "contradictory fire beats matched {matches} times"
        );
    }

    // Scene 19 timeout_s15 / timeout_s16 are mutually exclusive with fire outcomes.
    let mut s19_timeout = GameState::new_run(0, false);
    s19_timeout.scene = 19;
    s19_timeout.flags = story::FLAG_TIMED_OUT_S15 | story::FLAG_TIMED_OUT_S16;
    assert!(story::scene_variant_matches_state(
        "flag_timed_out_s15",
        &s19_timeout
    ));
    assert!(story::scene_variant_matches_state(
        "flag_timed_out_s16",
        &s19_timeout
    ));
    assert!(!story::scene_variant_matches_state(
        "flag_saved_actual_fire",
        &s19_timeout
    ));
    assert!(!story::scene_variant_matches_state(
        "flag_files_fire",
        &s19_timeout
    ));
}

fn play_path_with_timeouts(picks: &[usize; 21], timed: &[usize]) -> (GameState, u8) {
    let mut state = GameState::new_run(0, false);
    let mut ending = 0u8;
    let mut idx = 0usize;
    while idx < story::TOTAL_SCENES {
        if timed.contains(&idx) {
            let scene = story_engine::current_scene(&state);
            assert!(scene.timer.is_some(), "scene index {idx} must be timed");
            match story_engine::apply_timeout(&mut state).flow {
                Flow::NextScene => {
                    assert_eq!(state.scene as usize, idx + 1);
                    idx += 1;
                    continue;
                }
                Flow::Ending(n) => {
                    ending = n;
                    break;
                }
                Flow::Stay => panic!("timeout stayed at scene index {idx}"),
            }
        }
        match story_engine::choose(&mut state, picks[idx]) {
            Flow::NextScene => {
                assert_eq!(state.scene as usize, idx + 1, "scene advance at {idx}");
                idx += 1;
            }
            Flow::Ending(n) => {
                let early_boat_exit = idx == 15 && n == 4 && state.flag(story::FLAG_ESCAPE_NIGHT);
                assert!(
                    idx == story::TOTAL_SCENES - 1 || early_boat_exit,
                    "ending at unexpected idx {idx}"
                );
                ending = n;
                break;
            }
            Flow::Stay => panic!("choice {} not visible at scene index {idx}", picks[idx]),
        }
    }
    (state, ending)
}

#[test]
fn six_endings_reachable_with_all_motives_and_timeouts() {
    let cases: [(&str, &str, u8, [usize; 21]); 18] = [
        (
            "family",
            "ending_01",
            1,
            [
                0, 2, 2, 1, 1, 1, 0, 0, 1, 2, 2, 0, 0, 2, 0, 0, 0, 1, 0, 0, 0,
            ],
        ),
        (
            "family",
            "ending_02",
            2,
            [
                0, 1, 0, 0, 2, 2, 2, 1, 2, 2, 1, 2, 1, 1, 0, 0, 1, 0, 0, 0, 0,
            ],
        ),
        (
            "family",
            "ending_03",
            3,
            [
                0, 1, 0, 0, 0, 2, 2, 2, 1, 2, 1, 0, 1, 0, 1, 0, 1, 1, 1, 2, 0,
            ],
        ),
        (
            "family",
            "ending_04",
            4,
            [
                0, 2, 1, 0, 1, 1, 2, 1, 0, 1, 1, 1, 0, 0, 1, 0, 1, 0, 1, 1, 0,
            ],
        ),
        (
            "family",
            "ending_05",
            5,
            [
                0, 1, 1, 2, 1, 0, 2, 1, 2, 0, 3, 0, 2, 1, 2, 0, 0, 0, 0, 2, 0,
            ],
        ),
        (
            "family",
            "ending_06",
            6,
            [
                0, 1, 2, 0, 1, 1, 2, 1, 2, 1, 0, 0, 2, 1, 2, 0, 0, 0, 0, 0, 0,
            ],
        ),
        (
            "honor",
            "ending_01",
            1,
            [
                1, 0, 0, 0, 2, 1, 1, 1, 1, 1, 2, 0, 2, 2, 2, 0, 0, 1, 1, 0, 0,
            ],
        ),
        (
            "honor",
            "ending_02",
            2,
            [
                1, 2, 2, 2, 2, 1, 1, 2, 2, 2, 1, 2, 1, 0, 2, 0, 1, 1, 0, 2, 0,
            ],
        ),
        (
            "honor",
            "ending_03",
            3,
            [
                1, 1, 2, 2, 2, 0, 1, 0, 2, 2, 0, 1, 1, 2, 2, 0, 0, 0, 1, 2, 0,
            ],
        ),
        (
            "honor",
            "ending_04",
            4,
            [
                1, 0, 2, 2, 1, 1, 2, 1, 2, 1, 0, 1, 1, 0, 2, 0, 1, 0, 1, 1, 0,
            ],
        ),
        (
            "honor",
            "ending_05",
            5,
            [
                1, 0, 0, 0, 1, 1, 1, 2, 1, 0, 2, 1, 0, 2, 1, 0, 0, 0, 0, 1, 0,
            ],
        ),
        (
            "honor",
            "ending_06",
            6,
            [
                1, 2, 1, 2, 2, 2, 1, 1, 2, 1, 0, 2, 2, 2, 2, 0, 1, 0, 1, 0, 0,
            ],
        ),
        (
            "peace",
            "ending_01",
            1,
            [
                2, 0, 2, 1, 2, 0, 1, 1, 2, 1, 2, 1, 2, 0, 2, 0, 1, 1, 0, 1, 0,
            ],
        ),
        (
            "peace",
            "ending_02",
            2,
            [
                2, 2, 1, 2, 0, 0, 0, 2, 0, 2, 0, 1, 2, 2, 0, 0, 0, 0, 1, 1, 0,
            ],
        ),
        (
            "peace",
            "ending_03",
            3,
            [
                2, 2, 2, 0, 2, 1, 0, 0, 2, 1, 2, 2, 0, 0, 2, 0, 0, 0, 0, 2, 0,
            ],
        ),
        (
            "peace",
            "ending_04",
            4,
            [
                2, 1, 1, 0, 1, 1, 0, 1, 2, 1, 0, 1, 1, 1, 2, 0, 0, 0, 1, 2, 0,
            ],
        ),
        (
            "peace",
            "ending_05",
            5,
            [
                2, 0, 0, 2, 1, 0, 0, 0, 2, 0, 0, 2, 1, 0, 0, 0, 0, 0, 0, 2, 0,
            ],
        ),
        (
            "peace",
            "ending_06",
            6,
            [
                2, 2, 2, 2, 2, 2, 2, 0, 1, 1, 1, 1, 2, 2, 2, 0, 1, 0, 1, 0, 0,
            ],
        ),
    ];
    for (motive, name, expected, picks) in cases {
        let (state, ending) = play_path_with_timeouts(&picks, &[]);
        assert_eq!(state.motive, story::motive_index(motive), "{motive}/{name}");
        assert_eq!(ending, expected, "{motive}/{name}");
    }

    // Timeout on each individual crisis scene reaches a valid ending cleanly.
    let base_picks = cases[0].3;
    for timed in [2usize, 4, 6, 15, 16] {
        let (state, ending) = play_path_with_timeouts(&base_picks, &[timed]);
        assert!(
            (1..=6).contains(&ending),
            "timeout scene {timed} ending {ending}"
        );
        let bit = match timed {
            2 => story::FLAG_TIMED_OUT_S02,
            4 => story::FLAG_TIMED_OUT_S04,
            6 => story::FLAG_TIMED_OUT_S06,
            15 => story::FLAG_TIMED_OUT_S15,
            _ => story::FLAG_TIMED_OUT_S16,
        };
        assert!(state.flag(bit), "timeout flag missing for scene {timed}");
    }

    // Timing out on all five crisis scenes still resolves a valid ending.
    let (all_state, all_ending) = play_path_with_timeouts(&base_picks, &[2, 4, 6, 15, 16]);
    assert!((1..=6).contains(&all_ending));
    let all_bits = story::FLAG_TIMED_OUT_S02
        | story::FLAG_TIMED_OUT_S04
        | story::FLAG_TIMED_OUT_S06
        | story::FLAG_TIMED_OUT_S15
        | story::FLAG_TIMED_OUT_S16;
    assert_eq!(all_state.flags & all_bits, all_bits);
}

#[test]
fn narrative_cohesion_backstory_order_and_first_person_dialogue() {
    let raw = include_str!("../../data/story_source.json");
    let src: serde_json::Value = serde_json::from_str(raw).expect("story source JSON");
    let scenes = src["scenes"].as_array().unwrap();

    // scene_00 establishes the sick mother / family stakes before choice selection.
    let s0 = scenes.iter().find(|s| s["id"] == "scene_00").unwrap();
    let s0_text: String = s0["beats"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["text"].as_str().unwrap_or(""))
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        s0_text.contains("أمي المريضة") && s0_text.contains("العائل الوحيد"),
        "scene_00 must establish sick mother/family stakes before motive choice"
    );

    // scene_01 does not repeat the cold open or bridge collapse.
    let s1 = scenes.iter().find(|s| s["id"] == "scene_01").unwrap();
    let s1_beats = s1["beats"].as_array().unwrap();
    assert!(
        !s1_beats[0]["text"]
            .as_str()
            .unwrap()
            .starts_with("خريف 1966"),
        "scene_01 must not repeat scene_00's cold open"
    );
    let collapse_count = s1_beats
        .iter()
        .filter(|b| b["text"].as_str().unwrap().contains("الجسر الحديدي الوحيد"))
        .count();
    assert_eq!(collapse_count, 1, "scene_01 must collapse the bridge once");

    // Zero 3rd-person narrator text ("يضع رستم" / "يرفع رستم") inside speaker: "rustum" beats.
    for scene in scenes {
        for b in scene["beats"].as_array().unwrap() {
            if b["speaker"].as_str() == Some("rustum") {
                let text = b["text"].as_str().unwrap();
                assert!(
                    !text.contains("يضع رستم") && !text.contains("يرفع رستم"),
                    "3rd-person narrator text inside rustum dialogue in {}",
                    scene["id"].as_str().unwrap()
                );
            }
            if b["speaker"].as_str() == Some("hassan") {
                let text = b["text"].as_str().unwrap();
                assert!(
                    !text.contains("يقف الشيخ حسن"),
                    "3rd-person narrator text inside hassan dialogue in {}",
                    scene["id"].as_str().unwrap()
                );
            }
        }
    }

    // scene_15 introduces the boat/canal BEFORE any motive_* beat mentions it.
    let s15 = scenes.iter().find(|s| s["id"] == "scene_15").unwrap();
    let s15_beats = s15["beats"].as_array().unwrap();
    let boat_idx = s15_beats
        .iter()
        .position(|b| {
            let t = b["text"].as_str().unwrap();
            t.contains("عند الترعة") && t.contains("بقارب صغير")
        })
        .expect("scene_15 must introduce canal and boat");
    let first_motive_idx = s15_beats
        .iter()
        .position(|b| b["variant"].as_str().unwrap().starts_with("motive_"))
        .expect("scene_15 must have motive beats");
    assert!(
        boat_idx < first_motive_idx,
        "scene_15 must introduce boat ({boat_idx}) before motive beats ({first_motive_idx})"
    );
}

#[test]
fn crisis_timer_visuals_shrink_shift_and_reset_on_choice_and_timeout() {
    use crate::runtime::Runtime;
    use crate::world;
    use mp_runtime::prelude::*;

    fn build_app() -> GameApp {
        let scene: mp_schema::Scene =
            serde_json::from_str(include_str!("../../main.scene.json")).expect("valid scene");
        GameApp::from_scene(scene, 42).expect("build app")
    }
    fn advance_to_choices(rt: &mut Runtime, app: &mut GameApp) {
        let mut guard = 0;
        while !rt.choices_visible() && guard < 200 {
            rt.beat_next(app);
            rt.tick(app);
            guard += 1;
        }
        assert!(rt.choices_visible(), "choices never became visible");
        rt.tick(app);
    }
    fn runtime_on_scene_two() -> (GameApp, Runtime) {
        let mut app = build_app();
        let mut rt = Runtime::new(&mut app);
        rt.start_new_game(&mut app);
        advance_to_choices(&mut rt, &mut app);
        rt.choose_visible(&mut app, 0);
        advance_to_choices(&mut rt, &mut app);
        rt.choose_visible(&mut app, 0);
        advance_to_choices(&mut rt, &mut app);
        assert_eq!(rt.state.scene, 2);
        (app, rt)
    }
    fn fill_state(app: &GameApp) -> (f32, [f32; 4]) {
        let fill = app
            .world()
            .get::<&ShapeSdf>(StableId::new(world::ENTITY_TIMER_FILL))
            .unwrap();
        (fill.size[0], fill.fill)
    }
    fn scrim_state(app: &GameApp) -> ([f32; 4], [f32; 4], f32) {
        let scrim = app
            .world()
            .get::<&ShapeSdf>(StableId::new(world::ENTITY_MOOD_SCRIM))
            .unwrap();
        (scrim.fill, scrim.border, scrim.border_width)
    }
    fn assert_baseline(app: &GameApp, ctx: &str) {
        let (_, fill_col) = fill_state(app);
        assert_eq!(fill_col[3], 0.0, "{ctx}: timer fill must hide");
        let (scrim_fill, scrim_border, scrim_width) = scrim_state(app);
        assert_eq!(scrim_fill[3], 0.0, "{ctx}: scrim center alpha must reset");
        assert_eq!(scrim_border[3], 0.0, "{ctx}: scrim edge alpha must reset");
        assert_eq!(scrim_width, 0.0, "{ctx}: scrim border width must reset");
        let bg = app
            .world()
            .get::<&SpriteRenderer>(StableId::new(world::ENTITY_BG))
            .unwrap();
        assert_eq!(bg.color, [1.0, 1.0, 1.0, 1.0], "{ctx}: BG tint must reset");
        let bg_tr = app
            .world()
            .get::<&Transform>(StableId::new(world::ENTITY_BG))
            .unwrap();
        let bg_base = crate::layout::metrics(app).bg_base;
        assert_eq!((bg_tr.x, bg_tr.y), bg_base, "{ctx}: shake must reset");
        let portrait = app
            .world()
            .get::<&SpriteRenderer>(StableId::new(world::ENTITY_PORTRAIT))
            .unwrap();
        assert_eq!(
            [portrait.color[0], portrait.color[1], portrait.color[2]],
            [1.0, 1.0, 1.0],
            "{ctx}: portrait tint must reset"
        );
    }

    // Choice-selection transition out of the timed scene resets all tension.
    let (mut app, mut rt) = runtime_on_scene_two();
    assert!(rt.timer.is_active());
    let mid_ticks =
        (story::SCENES[2].timer.expect("scene_02 timer").seconds as usize * 60 / 4).max(60);
    for _ in 0..mid_ticks {
        rt.tick(&mut app);
    }
    assert!(rt.timer.urgency() > 0.2, "timer must advance mid-countdown");
    let (mid_fill, mid_col) = fill_state(&app);
    let (mid_sf, mid_sb, mid_sw) = scrim_state(&app);
    assert!(mid_fill > 0.0 && mid_col[3] > 0.0);
    assert!(mid_sf[3] > 0.0 && mid_sb[3] > 0.0 && mid_sw == 220.0);
    rt.choose_visible(&mut app, 0);
    rt.tick(&mut app);
    assert_eq!(rt.state.scene, 3, "choice must advance to untimed scene_03");
    for _ in 0..(crate::timer::RECOVERY_TICKS + 4) {
        rt.tick(&mut app);
    }
    assert_eq!(rt.timer.urgency(), 0.0);
    assert_baseline(&app, "after choice");

    // Timeout commit also resets all tension on untimed scene_03.
    let (mut app, mut rt) = runtime_on_scene_two();
    rt.tick(&mut app);
    assert!(rt.timer.is_active());
    let (width_0, col_0) = fill_state(&app);
    let (fill_0, border_0, _) = scrim_state(&app);
    let ratio_0 = col_0[0] / col_0[1].max(1e-4);
    let mut prev_width = width_0;
    let mut prev_u = rt.timer.urgency();
    let mut prev_fill = fill_0[3];
    let mut prev_border = border_0[3];

    let timer_total = story::SCENES[2].timer.expect("scene_02 timer").seconds as usize;
    let steps = timer_total.saturating_sub(2);
    for step in 1..=steps {
        for _ in 0..60 {
            rt.tick(&mut app);
        }
        let (w, col) = fill_state(&app);
        let (sf, sb, sw) = scrim_state(&app);
        assert!(
            w < prev_width,
            "timer fill width must shrink monotonically at step {step}: {w} >= {prev_width}"
        );
        assert!(col[3] > 0.0, "timer fill must stay visible at step {step}");
        let u = rt.timer.urgency();
        assert!(u > prev_u, "urgency must increase at step {step}");
        assert_eq!(sw, 220.0, "scrim border width must stay active");
        assert!(
            sf[3] > 0.0 && sb[3] > 0.0,
            "scrim tint must be visible at step {step}"
        );
        // Pulses add a bounded decaying component inside each stage; the
        // underlying stage tension must never fall below the pre-step level.
        assert!(
            sf[3] >= prev_fill - 0.12,
            "scrim center alpha collapsed at step {step}"
        );
        assert!(
            sb[3] >= prev_border - 0.22,
            "scrim edge alpha collapsed at step {step}"
        );
        prev_width = w;
        prev_u = u;
        prev_fill = sf[3];
        prev_border = sb[3];
    }
    let (width_end, col_end) = fill_state(&app);
    let (fill_end, border_end, _) = scrim_state(&app);
    assert!(
        width_end < width_0 * 0.35,
        "bar must visibly shrink over time"
    );
    assert!(
        col_end[0] / col_end[1].max(1e-4) > ratio_0 + 0.5,
        "timer color must shift toward crimson"
    );
    assert!(col_end[1] < col_0[1] - 0.1 && col_end[2] < col_0[2] - 0.03);
    assert!(
        fill_end[3] > fill_0[3] && border_end[3] > border_0[3],
        "scrim alpha must intensify as urgency grows"
    );

    let mut guard = 0;
    while rt.state.scene == 2 && guard < timer_total * 60 + 200 {
        rt.tick(&mut app);
        guard += 1;
    }
    assert_eq!(
        rt.state.scene, 3,
        "timeout must advance to untimed scene_03"
    );
    for _ in 0..5 {
        rt.tick(&mut app);
    }
    assert_eq!(rt.timer.urgency(), 0.0);
    assert_eq!(rt.timer.flash_alpha(), 0.0);
    assert_baseline(&app, "after timeout");
}
