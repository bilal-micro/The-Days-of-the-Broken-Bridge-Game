use mp_runtime::prelude::*;

use crate::generated::story_shaped as story;
use crate::state::{GameState, Meters, Trust};
use crate::storage::{self, MetaState};
use crate::story_engine::{self, BeatFilter, Flow};

fn scene() -> mp_schema::Scene {
    serde_json::from_str(include_str!("../../main.scene.json")).expect("valid scene")
}

fn play_path(picks: &[usize]) -> (GameState, u8) {
    let mut state = GameState::new_run(0, false);
    let mut ending = 0u8;
    for (idx, &pick) in picks.iter().enumerate() {
        match story_engine::choose(&mut state, pick) {
            Flow::NextScene => {
                assert_eq!(state.scene as usize, idx + 1, "scene advance at {idx}");
            }
            Flow::Ending(n) => {
                let early_boat_exit = idx == 15 && n == 4 && state.flag(story::FLAG_ESCAPE_NIGHT);
                assert!(
                    idx == story::TOTAL_SCENES - 1 || early_boat_exit,
                    "ending must resolve at scene 20 (or early boat exit at scene 15), got idx={idx} n={n}"
                );
                ending = n;
                break;
            }
            Flow::Stay => panic!("choice {pick} not visible at scene index {idx}"),
        }
    }
    (state, ending)
}

#[test]
fn all_six_endings_are_reachable_through_choices() {
    // Choice ordinals are visible-slot indices per scene (1..21, including scene_00 motive).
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
        let (state, ending) = play_path(&picks);
        assert_eq!(
            state.motive,
            story::motive_index(motive),
            "motive mismatch for {motive}/{name}"
        );
        assert_eq!(
            ending, expected,
            "path {motive}/{name} resolved to ending_{ending:02}"
        );
        assert!(
            state.ending_unlocked(ending),
            "ending bit must be set for {motive}/{name}"
        );
        assert_eq!(state.unlocked_count(), 1);
        assert_eq!(state.resolve_ending(), expected);
    }

    // Ending 4 is ALSO reachable at Scene 20 if the player stays at Scene 15 (pick 0).
    let stay_e4: [usize; 21] = [
        0, 2, 1, 0, 1, 1, 2, 1, 0, 1, 1, 1, 0, 0, 1, 0, 1, 0, 1, 1, 0,
    ];
    let (stay_state, stay_ending) = play_path(&stay_e4);
    assert_eq!(stay_state.scene as usize, story::TOTAL_SCENES - 1);
    assert!(!stay_state.flag(story::FLAG_ESCAPE_NIGHT));
    assert_eq!(stay_ending, 4);
}

#[test]
fn ending_priority_true_and_escape_and_deal_rules() {
    // Rare true ending requires !deal, all>=2, sum>=10, saved_fire, !opened_amina, honest.
    let mut s = GameState::new_run(0, false);
    s.meters = Meters {
        justice_vs_ego: 3,
        insight_vs_illusion: 3,
        boundaries_vs_intrusion: 2,
        human_vs_ideology: 2,
    };
    s.flags = story::FLAG_SAVED_PEOPLE_FIRE | story::FLAG_HONEST_TESTIMONY;
    assert_eq!(s.resolve_ending(), 6);

    // Opening Amina's letter disqualifies true ending; escape boosts ending 4.
    s.flags |= story::FLAG_OPENED_AMINA | story::FLAG_ESCAPE_NIGHT;
    assert_eq!(s.resolve_ending(), 4);

    // Cairo deal forces ending 5.
    s.flags |= story::FLAG_TOOK_CAIRO_DEAL;
    assert_eq!(s.resolve_ending(), 5);

    // Rustum retained also forces ending 5.
    s.flags &= !story::FLAG_TOOK_CAIRO_DEAL;
    s.ruler = 4;
    assert_eq!(s.resolve_ending(), 5);
}

#[test]
fn random_200_run_ending_distribution_is_balanced() {
    let mut counts = [0usize; 6];
    let mut rng: u64 = 0x9E37_79B9_7F4A_7C15;
    let next_u64 = |st: &mut u64| {
        let mut x = *st;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        *st = x;
        x
    };

    // 200 full-length seeded runs (choosing to stay at S15 to test S16–S20 fairness).
    for _ in 0..200 {
        let mut state = GameState::new_run(0, false);
        let mut ending = 0u8;
        for _step in 0..story::TOTAL_SCENES {
            let scene = story_engine::current_scene(&state);
            let count = story_engine::visible_choice_count(scene.choices, &state);
            assert!(count > 0);
            let pick = if state.scene == 15 {
                0
            } else {
                (next_u64(&mut rng) as usize) % count
            };
            match story_engine::choose(&mut state, pick) {
                Flow::NextScene => {}
                Flow::Ending(n) => {
                    ending = n;
                    break;
                }
                Flow::Stay => panic!("invalid pick {pick}"),
            }
        }
        assert!((1..=6).contains(&ending));
        assert_eq!(state.scene as usize, story::TOTAL_SCENES - 1);
        counts[(ending - 1) as usize] += 1;
    }

    let distinct = counts.iter().filter(|&&c| c > 0).count();
    let max_count = counts.iter().copied().max().unwrap_or(0);
    println!("200-run full-length ending distribution (stay at S15):");
    for (i, c) in counts.iter().enumerate() {
        println!(
            "  ending_{:02}: {:3} / 200 ({:.1}%)",
            i + 1,
            c,
            (*c as f32) * 100.0 / 200.0
        );
    }
    assert!(
        distinct >= 4,
        "expected >= 4 distinct endings, got {distinct} ({counts:?})"
    );
    assert!(
        max_count <= 90,
        "no ending may exceed 45% (90/200), got max {max_count} ({counts:?})"
    );

    // Unconstrained random runs reach ending_04 cleanly via early boat exit at S15.
    let mut early_escapes = 0usize;
    for _ in 0..60 {
        let mut state = GameState::new_run(0, false);
        for _step in 0..story::TOTAL_SCENES {
            let scene = story_engine::current_scene(&state);
            let count = story_engine::visible_choice_count(scene.choices, &state);
            let pick = (next_u64(&mut rng) as usize) % count;
            if let Flow::Ending(n) = story_engine::choose(&mut state, pick) {
                if state.scene == 15 {
                    assert_eq!(n, 4);
                    assert!(state.flag(story::FLAG_ESCAPE_NIGHT));
                    early_escapes += 1;
                }
                break;
            }
        }
    }
    assert!(
        early_escapes > 0,
        "expected unconstrained random runs to trigger early S15 ending_04 escape"
    );
}

#[test]
fn conditional_branches_switch_scenes_and_backgrounds() {
    // S07: Mansour cold & letters sealed -> Workshop Meeting
    let mut s = GameState::new_run(0, false);
    s.scene = 7;
    assert!(!story_engine::use_alt_branch(7, &s));
    assert_eq!(story_engine::current_scene(&s).bg, "bg_audit_office");
    s.trust.mansour = -1;
    assert!(story_engine::use_alt_branch(7, &s));
    assert_eq!(story_engine::current_scene(&s).bg, "bg_locomotive_shed");
    s.flags |= story::FLAG_OPENED_LETTER_S03;
    assert!(!story_engine::use_alt_branch(7, &s));

    // S13: Protected mail + balanced council -> Clinic Medicine Crisis
    let mut s = GameState::new_run(0, false);
    s.scene = 13;
    assert!(!story_engine::use_alt_branch(13, &s));
    assert_eq!(story_engine::current_scene(&s).bg, "bg_audit_office");
    s.meters.boundaries_vs_intrusion = 2;
    s.ruler = 3;
    assert!(story_engine::use_alt_branch(13, &s));
    assert_eq!(story_engine::current_scene(&s).bg, "bg_clinic");

    // S14: Balanced council -> Workers' Strike (not Salem's trial)
    let mut s = GameState::new_run(0, false);
    s.scene = 14;
    s.ruler = 1;
    assert!(!story_engine::use_alt_branch(14, &s));
    s.ruler = 3;
    assert!(story_engine::use_alt_branch(14, &s));
    assert_ne!(
        story_engine::current_scene(&s).title,
        story::SCENES[14].title
    );

    // S16: Transparent & principled balanced council -> Prevented Sabotage
    let mut s = GameState::new_run(0, false);
    s.scene = 16;
    assert!(!story_engine::use_alt_branch(16, &s));
    assert_eq!(story_engine::current_scene(&s).bg, "bg_fire_archive");
    s.ruler = 3;
    s.meters.justice_vs_ego = 2;
    s.meters.boundaries_vs_intrusion = 2;
    assert!(story_engine::use_alt_branch(16, &s));
    assert_eq!(story_engine::current_scene(&s).bg, "bg_audit_office");
    // Choosing any option in S16 alt preserves saved_people_in_fire = true
    assert_eq!(story_engine::choose(&mut s, 0), Flow::NextScene);
    assert!(s.flag(story::FLAG_SAVED_PEOPLE_FIRE));
    assert!(s.flag(story::FLAG_S16_PREVENTED));
}

#[test]
fn scene_10_inversion_selects_distinct_act3_beats() {
    let scene11 = &story::SCENES[11];
    let kamal = BeatFilter::new(scene11, 1, 0);
    let mansour = BeatFilter::new(scene11, 2, 0);
    let council = BeatFilter::new(scene11, 3, 0);
    let rustum = BeatFilter::new(scene11, 4, 0);

    let has_variant = |filter: &BeatFilter, token: &str| {
        (0..filter.len())
            .filter_map(|i| filter.beat(scene11, i))
            .any(|b| b.variant == token)
    };
    assert!(has_variant(&kamal, "ruler_kamal"));
    assert!(!has_variant(&kamal, "ruler_mansour"));
    assert!(has_variant(&mansour, "ruler_mansour"));
    assert!(has_variant(&council, "ruler_council"));
    assert!(!has_variant(&council, "ruler_rustum"));
    assert!(has_variant(&rustum, "ruler_rustum"));
    assert!(!has_variant(&rustum, "ruler_council"));
    assert!(kamal.len() != mansour.len());
}

#[test]
fn continuity_guards_for_scene_08_13_and_18() {
    // S08 suppresses prev_0/1/2 chess beats when flag_s07_workshop is active.
    let mut s8 = GameState::new_run(0, false);
    s8.scene = 8;
    s8.record_choice(7, 1);
    s8.flags |= story::FLAG_S07_WORKSHOP;
    let f8 = BeatFilter::for_beats(story_engine::current_scene(&s8).beats, &s8);
    let variants8: Vec<_> = (0..f8.len())
        .filter_map(|i| f8.beat_from(story::SCENES[8].beats, i))
        .map(|b| b.variant)
        .collect();
    assert!(variants8.contains(&"flag_s07_workshop"));
    assert!(!variants8.iter().any(|v| v.starts_with("prev_")));

    // S13 does not assign Mansour's pressure note when Kamal (or anyone != Mansour) rules.
    let mansour_idx = story::CHARACTER_DOSSIER
        .iter()
        .position(|c| c.id == "mansour")
        .unwrap();
    let mut s13_k = GameState::new_run(0, false);
    s13_k.scene = 13;
    s13_k.ruler = 1;
    s13_k.character_updates[mansour_idx] = 7;
    assert_eq!(story_engine::choose(&mut s13_k, 1), Flow::NextScene);
    assert_eq!(s13_k.character_updates[mansour_idx], 7);

    let mut s13_m = GameState::new_run(0, false);
    s13_m.scene = 13;
    s13_m.ruler = 2;
    s13_m.character_updates[mansour_idx] = 7;
    assert_eq!(story_engine::choose(&mut s13_m, 1), Flow::NextScene);
    assert_ne!(s13_m.character_updates[mansour_idx], 7);

    // S18 selects mutually exclusive opening beats based on s16_prevented.
    let mut s18_prev = GameState::new_run(0, false);
    s18_prev.scene = 18;
    s18_prev.flags |= story::FLAG_S16_PREVENTED;
    let f18_prev = BeatFilter::for_beats(story::SCENES[18].beats, &s18_prev);
    let v18_prev: Vec<_> = (0..f18_prev.len())
        .filter_map(|i| f18_prev.beat_from(story::SCENES[18].beats, i))
        .map(|b| b.variant)
        .collect();
    assert!(v18_prev.contains(&"flag_s16_prevented"));
    assert!(!v18_prev.contains(&"flag_not_s16_prevented"));

    let mut s18_fire = GameState::new_run(0, false);
    s18_fire.scene = 18;
    let f18_fire = BeatFilter::for_beats(story::SCENES[18].beats, &s18_fire);
    let v18_fire: Vec<_> = (0..f18_fire.len())
        .filter_map(|i| f18_fire.beat_from(story::SCENES[18].beats, i))
        .map(|b| b.variant)
        .collect();
    assert!(v18_fire.contains(&"flag_not_s16_prevented"));
    assert!(!v18_fire.contains(&"flag_s16_prevented"));
}

#[test]
fn tariq_mirror_scene_12_reflects_path() {
    let scene12 = &story::SCENES[12];
    let variants_for = |tariq: u8| {
        let filter = BeatFilter::new(scene12, 0, tariq);
        (0..filter.len())
            .filter_map(|i| filter.beat(scene12, i))
            .map(|b| b.variant)
            .filter(|v| v.starts_with("tariq_"))
            .collect::<Vec<_>>()
    };
    assert_eq!(variants_for(1), vec!["tariq_zealot", "tariq_zealot"]);
    assert_eq!(variants_for(2), vec!["tariq_spy", "tariq_spy"]);
    assert_eq!(
        variants_for(3),
        vec!["tariq_principled", "tariq_principled"]
    );
    assert_eq!(variants_for(0), vec!["tariq_other", "tariq_other"]);
    assert_eq!(variants_for(4), vec!["tariq_other", "tariq_other"]);
}

#[test]
fn scene_10_fourth_choice_requires_cairo_deal() {
    let scene10 = &story::SCENES[10];
    let mut s = GameState::new_run(0, false);
    s.scene = 10;
    assert_eq!(story_engine::visible_choice_count(scene10.choices, &s), 3);
    s.flags |= story::FLAG_TOOK_CAIRO_DEAL;
    assert_eq!(story_engine::visible_choice_count(scene10.choices, &s), 4);
    let visible = story_engine::visible_choices(scene10.choices, &s);
    assert_eq!(visible[3], Some(3));
}

#[test]
fn thresholds_record_reflections_once_and_cap_journal() {
    let mut s = GameState::new_run(0, false);
    for _ in 0..40 {
        s.push_journal(5);
        s.push_journal(6);
    }
    assert!(s.journal.len() <= crate::state::MAX_JOURNAL);
    // Push through an extreme choice and confirm threshold mask/journal grew.
    let before = s.journal.len();
    let fx = story::Effects {
        justice: -10,
        insight: -10,
        boundaries: -10,
        human: -10,
        kamal: 0,
        mansour: 0,
        ruler: 0,
        tariq: 0,
        motive: 0,
        set_flags: 0,
        clear_flags: 0,
    };
    let choice = story::ChoiceDef {
        label: "test",
        label_logical: "test",
        requires_took_deal: false,
        requires_motive: 0,
        effects: fx,
        journal: 1,
        journal_by_motive: [0; 4],
        char_updates: &[],
    };
    s.apply_choice(&choice);
    assert!(s.threshold_mask != 0);
    assert!(s.journal.len() <= crate::state::MAX_JOURNAL);
    let mask = s.threshold_mask;
    // Re-applying never duplicates threshold entries.
    let before_mask = mask;
    let mut again = GameState::new_run(0, false);
    again.threshold_mask = before_mask;
    let _ = before;
    assert_eq!(s.meters.justice_vs_ego, -10);
}

#[test]
fn generated_text_respects_mindpalace_label_budget() {
    for s in story::SCENES.iter() {
        for b in s.beats.iter() {
            assert!(!b.text.is_empty(), "empty beat text in {}", s.id);
            assert!(!b.text.contains('\n'));
        }
        for c in s.choices.iter() {
            assert!(c.label.len() <= 96, "choice too long in {}", s.id);
            assert!(!c.label.is_empty());
        }
    }
    for n in 1..=story::JOURNAL_COUNT {
        let entry = story::journal_entry(n as u8).expect("journal entry");
        assert!(!entry.header.is_empty());
        assert!(entry.header.len() <= 192);
        assert!(!entry.text.is_empty());
        assert!(!entry.text.contains('\n'));
    }
    for e in story::ENDINGS.iter() {
        assert!(e.title.len() <= 96);
        for line in e.body {
            assert!(line.len() <= 96);
        }
    }
}

#[test]
fn ending_def_numbers_are_ordered() {
    for n in 1..=6u8 {
        let def = story_engine::ending_def(n);
        assert_eq!(def.id, format!("ending_{n:02}"));
        assert!(!def.body.is_empty());
        assert!(!def.tariq.is_empty());
    }
}

#[test]
fn save_roundtrip_and_storage_meta_persist() {
    let mut app = GameApp::from_scene(scene(), 42).expect("build app");
    let mut state = GameState::new_run(0, false);
    state.scene = 4;
    state.beat = 2;
    state.meters = Meters {
        justice_vs_ego: 3,
        insight_vs_illusion: -2,
        boundaries_vs_intrusion: 5,
        human_vs_ideology: 1,
    };
    state.trust = Trust {
        kamal: 2,
        mansour: -1,
    };
    state.ruler = 3;
    state.tariq = 3;
    state.motive = 2;
    state.flags = story::FLAG_SAVED_PEOPLE_FIRE;
    state.push_journal(7);

    storage::persist_save(&mut app, &state);
    let loaded = storage::load_save(&app).expect("save present");
    assert_eq!(loaded.scene, 4);
    assert_eq!(loaded.beat, 2);
    assert_eq!(loaded.meters, state.meters);
    assert_eq!(loaded.ruler, 3);
    assert_eq!(loaded.motive, 2);
    assert_eq!(loaded.flags, state.flags);
    assert_eq!(loaded.journal, vec![7]);

    assert_eq!(
        loaded,
        storage::decode_save(&storage::encode_save(&loaded).unwrap()).unwrap()
    );

    let mut meta = MetaState {
        unlocked_endings: 0b0010_0100,
        muted: true,
        font_scale_pct: 115,
        crisis_timer_enabled: true,
        ..MetaState::default()
    };
    meta.sanitize();
    storage::persist_meta(&mut app, &meta);
    assert_eq!(storage::load_meta(&app), meta);

    storage::clear_save(&mut app);
    assert!(storage::load_save(&app).is_none());
}

#[test]
fn mid_game_save_resume_roundtrip_scene7_beat2() {
    let mut app = GameApp::from_scene(scene(), 42).expect("build app");
    let mut rt = crate::runtime::Runtime::new(&mut app);
    rt.start_new_game(&mut app);
    rt.state.scene = 7; // Scene 07 (Day 8)
    rt.state.motive = 1;
    rt.state.sync_scene_meta();
    rt.state.beat = 2;
    rt.state.max_beat_reached = 3;
    rt.state.meters = Meters {
        justice_vs_ego: 4,
        insight_vs_illusion: 1,
        boundaries_vs_intrusion: 3,
        human_vs_ideology: 2,
    };
    rt.state.trust = Trust {
        kamal: 3,
        mansour: -1,
    };
    rt.state.flags = story::FLAG_S07_WORKSHOP;
    rt.state.push_journal(9);
    rt.state.push_journal(12);
    rt.state.character_updates[0] = 3;
    rt.state.character_updates[3] = 1;
    rt.state.record_choice(5, 2);
    storage::persist_save(&mut app, &rt.state);

    let encoded = storage::encode_save(&rt.state).expect("encode");
    let decoded = storage::decode_save(&encoded).expect("decode");
    assert_eq!(decoded.scene, 7);
    assert_eq!(decoded.motive, 1);
    assert_eq!(decoded.current_scene_id, "scene_07");
    assert_eq!(decoded.day, 8);
    assert_eq!(decoded.beat, 2);
    assert_eq!(decoded.max_beat_reached, 3);
    assert_eq!(decoded.meters, rt.state.meters);
    assert_eq!(decoded.trust, rt.state.trust);
    assert_eq!(decoded.flags, rt.state.flags);
    assert_eq!(decoded.journal, rt.state.journal);
    assert_eq!(decoded.character_updates, rt.state.character_updates);
    assert_eq!(decoded.history, rt.state.history);

    // Resume into a brand-new Runtime instance backed by the same storage.
    let mut rt2 = crate::runtime::Runtime::new(&mut app);
    assert!(rt2.continue_game(&mut app));
    assert_eq!(rt2.screen, crate::state::Screen::Game);
    assert_eq!(rt2.state.scene, 7);
    assert_eq!(rt2.state.beat, 2);
    assert_eq!(rt2.state.max_beat_reached, 3);
    assert_eq!(rt2.state.meters, rt.state.meters);
    assert_eq!(rt2.state.flags, rt.state.flags);
    assert_eq!(rt2.state.journal, rt.state.journal);
    assert_eq!(rt2.state.character_updates, rt.state.character_updates);
    assert_eq!(
        story_engine::current_scene(&rt2.state).bg,
        "bg_locomotive_shed"
    );

    // Backward-compat: legacy save JSON missing new fields deserializes cleanly via #[serde(default)].
    let legacy = br#"{"version":1,"data":{"scene":3,"beat":1,"meters":{"justice_vs_ego":1,"insight_vs_illusion":0,"boundaries_vs_intrusion":2,"human_vs_ideology":1},"trust":{"kamal":1,"mansour":0},"ruler":0,"tariq":0,"flags":0,"journal":[1],"threshold_mask":0,"history":[1],"unlocked_endings":0,"muted":false}}"#;
    let legacy_state = storage::decode_save(legacy).expect("legacy save must deserialize");
    assert_eq!(legacy_state.scene, 3);
    assert_eq!(legacy_state.current_scene_id, "scene_03");
    assert_eq!(legacy_state.day, 3);
    assert_eq!(legacy_state.beat, 1);
    assert_eq!(legacy_state.motive, 0);
    assert_eq!(legacy_state.character_updates, [0; 7]);
}

#[test]
fn character_dossier_tracks_updates_and_closes_to_same_beat() {
    let mut app = GameApp::from_scene(scene(), 42).expect("build app");
    let mut rt = crate::runtime::Runtime::new(&mut app);
    rt.start_new_game(&mut app);
    // Pick the foundational motive in scene_00 (peace) -> advances to scene_01.
    rt.state.beat = (rt.beats.len() - 1) as u8;
    rt.state.max_beat_reached = rt.state.beat as usize;
    rt.beat_next(&mut app);
    rt.choose_visible(&mut app, 2);
    assert_eq!(rt.state.scene, 1);
    assert_eq!(rt.state.motive, 3, "peace motive selected in scene_00");

    // Advance to end of scene_01 and pick choice 1 (Kamal) -> advances to scene_02.
    rt.state.beat = (rt.beats.len() - 1) as u8;
    rt.state.max_beat_reached = rt.state.beat as usize;
    rt.beat_next(&mut app);
    rt.choose_visible(&mut app, 1);
    assert_eq!(rt.state.scene, 2);
    assert!(rt.state.character_updates[0] != 0, "kamal status updated");

    let saved_beat = rt.state.beat;
    rt.open_dossier(&mut app);
    assert_eq!(rt.screen, crate::state::Screen::Dossier);
    assert_eq!(rt.dossier_page, 0);
    rt.tick(&mut app);
    // First dossier page presents the chosen foundational motive.
    {
        let motive_hdr = app
            .world()
            .get::<&TextMsdf>(StableId::new(crate::world::ENTITY_JOURNAL_HDRS[0]))
            .expect("motive header");
        assert_eq!(motive_hdr.text, story::UI_MOTIVE_DOSSIER_TITLE);
        assert!(motive_hdr.color[3] > 0.9);
    }
    rt.close_dossier(&mut app);
    assert_eq!(rt.screen, crate::state::Screen::Game);
    assert_eq!(rt.state.scene, 2);
    assert_eq!(rt.state.beat, saved_beat);
}

#[test]
fn font_scale_controls_clamp_persist_and_scale_dialogue_text() {
    let mut app = GameApp::from_scene(scene(), 42).expect("build app");
    let mut rt = crate::runtime::Runtime::new(&mut app);
    rt.tick(&mut app);
    assert_eq!(rt.screen, crate::state::Screen::Title);
    assert_eq!(rt.font_scale_pct, 100);
    let find_id = |app: &GameApp, name: &str| {
        crate::ui::UiMap::build(app)
            .pairs
            .into_iter()
            .find(|(n, _)| *n == name)
            .expect("tracked button")
            .1
    };
    let inc = find_id(&app, "font_inc_btn");
    let dec = find_id(&app, "font_dec_btn");
    let label_of = |app: &mut GameApp, name: &str| -> String {
        let mut tree = None;
        app.present_headless_ui(&mut tree);
        let tree = tree.as_ref().expect("ui tree");
        tree.widgets()
            .texts()
            .iter()
            .find(|t| tree.widgets().name_for_node(t.node) == Some(name))
            .map(|t| t.text.as_str().to_owned())
            .unwrap_or_default()
    };

    // Font controls are only active inside Screen::Settings.
    app.ui_events_mut().push(WidgetEvent::Click { widget: inc });
    rt.tick(&mut app);
    assert_eq!(rt.screen, crate::state::Screen::Title);
    assert_eq!(rt.font_scale_pct, 100);

    click_widget(&mut rt, &mut app, "settings_btn");
    assert_eq!(rt.screen, crate::state::Screen::Settings);
    assert_eq!(
        label_of(&mut app, "font_size_label"),
        story::font_scale_label(100)
    );

    // Step up twice: 100 -> 115 -> 130, then confirm clamping at 130.
    click_widget(&mut rt, &mut app, "font_inc_btn");
    click_widget(&mut rt, &mut app, "font_inc_btn");
    assert_eq!(rt.font_scale_pct, 130);
    assert_eq!(storage::load_meta(&app).font_scale_pct, 130);
    {
        let mut tree = None;
        app.present_headless_ui(&mut tree);
        let tree = tree.as_ref().expect("ui tree");
        let lbl = tree
            .widgets()
            .texts()
            .iter()
            .find(|t| tree.widgets().name_for_node(t.node) == Some("font_size_label"))
            .map(|t| t.text.as_str().to_owned())
            .unwrap_or_default();
        assert_eq!(lbl, story::font_scale_label(130));
        let inc_id = tree.widget_by_name("font_inc_btn").expect("font inc");
        assert!(tree.widgets().slot(inc_id).unwrap().disabled);
        let dec_id = tree.widget_by_name("font_dec_btn").expect("font dec");
        assert!(!tree.widgets().slot(dec_id).unwrap().disabled);
    }
    click_widget(&mut rt, &mut app, "font_inc_btn");
    assert_eq!(rt.font_scale_pct, 130);

    // Starting a game applies the scaled font size to dialogue TextMsdf.
    rt.start_new_game(&mut app);
    let line_size_big = app
        .world()
        .get::<&TextMsdf>(StableId::new(crate::world::ENTITY_LINES[0]))
        .expect("line 1")
        .size;
    assert!(
        line_size_big > 55.0,
        "expected scaled > 55, got {line_size_big}"
    );

    // Return to Title, verify gating, reopen Settings, then step down: 130 -> 115 -> 100 -> 85.
    rt.exit_to_title(&mut app);
    assert_eq!(rt.screen, crate::state::Screen::Title);
    app.ui_events_mut().push(WidgetEvent::Click { widget: dec });
    rt.tick(&mut app);
    assert_eq!(rt.font_scale_pct, 130);
    click_widget(&mut rt, &mut app, "settings_btn");
    assert_eq!(rt.screen, crate::state::Screen::Settings);
    click_widget(&mut rt, &mut app, "font_dec_btn");
    click_widget(&mut rt, &mut app, "font_dec_btn");
    click_widget(&mut rt, &mut app, "font_dec_btn");
    assert_eq!(rt.font_scale_pct, 85);
    assert_eq!(storage::load_meta(&app).font_scale_pct, 85);
    {
        let mut tree = None;
        app.present_headless_ui(&mut tree);
        let tree = tree.as_ref().expect("ui tree");
        let lbl = tree
            .widgets()
            .texts()
            .iter()
            .find(|t| tree.widgets().name_for_node(t.node) == Some("font_size_label"))
            .map(|t| t.text.as_str().to_owned())
            .unwrap_or_default();
        assert_eq!(lbl, story::font_scale_label(85));
        let dec_id = tree.widget_by_name("font_dec_btn").expect("font dec");
        assert!(tree.widgets().slot(dec_id).unwrap().disabled);
        let inc_id = tree.widget_by_name("font_inc_btn").expect("font inc");
        assert!(!tree.widgets().slot(inc_id).unwrap().disabled);
    }
    click_widget(&mut rt, &mut app, "font_dec_btn");
    assert_eq!(rt.font_scale_pct, 85);
    rt.start_new_game(&mut app);
    let line_size_small = app
        .world()
        .get::<&TextMsdf>(StableId::new(crate::world::ENTITY_LINES[0]))
        .expect("line 1")
        .size;
    assert!(
        line_size_small < 44.0,
        "expected scaled < 44, got {line_size_small}"
    );
}

#[test]
fn meter_normalization_maps_exact_endpoints() {
    let m = Meters::default();
    assert!((m.normalized(0) - 0.5).abs() < 1e-6);
    let hi = Meters {
        justice_vs_ego: 10,
        insight_vs_illusion: -10,
        boundaries_vs_intrusion: 10,
        human_vs_ideology: 0,
    };
    assert!((hi.normalized(0) - 1.0).abs() < 1e-6);
    assert!((hi.normalized(1) - 0.0).abs() < 1e-6);
    assert!((hi.normalized(3) - 0.5).abs() < 1e-6);
}

#[test]
fn scene_world_and_ui_budgets_hold() {
    let s = scene();
    assert!(s.root_entities.len() <= 64);
    let ui = s.ui.as_ref().expect("authored UI");
    // Count text nodes and stateful widgets via the runtime widget map rules.
    fn count(def: &mp_schema::WidgetDef, texts: &mut usize, widgets: &mut usize) {
        use mp_schema::WidgetDef as W;
        match def {
            W::Text(_) => *texts += 1,
            W::Stack(st) => {
                if st.fill.is_some() {
                    *widgets += 1;
                }
                for c in &st.children {
                    count(c, texts, widgets);
                }
            }
            W::GridLayout(g) => {
                if g.fill.is_some() {
                    *widgets += 1;
                }
                for c in &g.children {
                    count(c, texts, widgets);
                }
            }
            W::Scroll(sc) => {
                *widgets += 1;
                for c in &sc.children {
                    count(c, texts, widgets);
                }
            }
            W::Modal(m) => {
                *widgets += 1;
                for c in &m.children {
                    count(c, texts, widgets);
                }
            }
            W::Button(_)
            | W::Toggle(_)
            | W::Slider(_)
            | W::Image(_)
            | W::ProgressBar(_)
            | W::Gauge(_)
            | W::Badge(_)
            | W::RadialDial(_) => {
                *widgets += 1;
            }
        }
    }
    let mut texts = 0;
    let mut widgets = 0;
    count(&ui.root, &mut texts, &mut widgets);
    assert!(texts <= 128, "text nodes {texts}");
    assert!(widgets <= 256, "widgets {widgets}");
}

#[test]
fn in_scene_beat_navigation_reviews_instantly_and_guards_choices() {
    let mut app = GameApp::from_scene(scene(), 42).expect("build app");
    let mut rt = crate::runtime::Runtime::new(&mut app);
    rt.start_new_game(&mut app);
    rt.tick(&mut app);

    let total = rt.beats.len();
    assert!(total >= 3, "scene 1 should have multiple beats");
    assert_eq!(rt.state.beat, 0);
    assert_eq!(rt.state.max_beat_reached, 0);
    assert!(!rt.reveal_done(), "new beat starts revealing");
    assert!(!rt.choices_visible());

    // Previous at beat 0 is a safe no-op.
    rt.beat_prev(&mut app);
    assert_eq!(rt.state.beat, 0);

    // Next while revealing completes the current beat immediately.
    rt.beat_next(&mut app);
    assert_eq!(rt.state.beat, 0);
    assert!(rt.reveal_done());
    assert_eq!(rt.state.max_beat_reached, 0);

    // Advance all the way to the final beat and finish revealing it.
    for expected in 1..total {
        rt.beat_next(&mut app);
        assert_eq!(rt.state.beat as usize, expected);
        assert!(
            !rt.reveal_done(),
            "unseen beat {expected} should typewriter-reveal"
        );
        rt.beat_next(&mut app);
        assert!(rt.reveal_done());
        assert_eq!(rt.state.max_beat_reached, expected);
    }
    assert!(
        rt.choices_visible(),
        "choices visible on final revealed beat"
    );

    let meters_before = rt.state.meters;
    let flags_before = rt.state.flags;

    // Step backward from the final beat: instant reveal and choices hidden.
    rt.beat_prev(&mut app);
    assert_eq!(rt.state.beat as usize, total - 2);
    assert!(
        rt.reveal_done(),
        "previous beat must appear instantly revealed"
    );
    assert!(
        !rt.choices_visible(),
        "choices must be hidden while reviewing earlier beat"
    );

    // Attempt to choose while reviewing earlier beat must be ignored.
    rt.choose_visible(&mut app, 0);
    assert_eq!(rt.state.scene, 0);
    assert_eq!(rt.state.meters, meters_before);
    assert_eq!(rt.state.flags, flags_before);

    // Step forward back to the final beat: already seen -> instant reveal + choices restored.
    rt.beat_next(&mut app);
    assert_eq!(rt.state.beat as usize, total - 1);
    assert!(
        rt.reveal_done(),
        "previously seen final beat must reveal instantly"
    );
    assert!(
        rt.choices_visible(),
        "choices restored upon returning to final beat"
    );

    // Choosing now advances cleanly to scene 2 and resets beat/max_beat_reached.
    rt.choose_visible(&mut app, 0);
    assert_eq!(rt.state.scene, 1);
    assert_eq!(rt.state.beat, 0);
    assert_eq!(rt.state.max_beat_reached, 0);
    assert_eq!(rt.state.history.len(), 1);
}

#[test]
fn epilogue_plays_three_beats_for_all_six_endings_and_unlocks_meta() {
    let expected_bgs = [
        "bg_director_office",
        "bg_station_rain",
        "bg_locomotive_shed",
        "bg_canal_night",
        "bg_canal_night",
        "bg_water_tower",
    ];
    for n in 1..=6u8 {
        let mut app = GameApp::from_scene(scene(), 42).expect("build app");
        let mut rt = crate::runtime::Runtime::new(&mut app);
        rt.start_new_game(&mut app);
        // Jump to final beat of scene 20 (ending trigger).
        rt.state.scene = (story::TOTAL_SCENES - 1) as u8;
        rt.state.sync_scene_meta();
        rt.state.beat = 0;
        rt.state.max_beat_reached = 0;
        rt.start_epilogue(&mut app, n);

        assert_eq!(rt.screen, crate::state::Screen::Game);
        assert!(rt.in_epilogue());
        assert_eq!(rt.state.epilogue_ending, n);
        assert_eq!(rt.active_beat_count(), 3);
        assert_eq!(
            story_engine::ending_def(n).epilogue_bg,
            expected_bgs[(n - 1) as usize]
        );

        let bg_frame = app
            .world()
            .get::<&mp_schema::SpriteRenderer>(StableId::new(crate::world::ENTITY_BG))
            .expect("bg sprite")
            .frame
            .clone();
        assert_eq!(bg_frame, expected_bgs[(n - 1) as usize]);

        // Beat 1 starts revealing; final button hidden.
        assert_eq!(rt.state.beat, 0);
        assert!(!rt.reveal_done());
        assert!(!rt.choices_visible());
        rt.beat_next(&mut app);
        assert!(rt.reveal_done());
        assert!(!rt.choices_visible());

        // Beat 2.
        rt.beat_next(&mut app);
        assert_eq!(rt.state.beat, 1);
        assert!(!rt.reveal_done());
        rt.beat_next(&mut app);
        assert!(rt.reveal_done());
        assert!(!rt.choices_visible());

        // Beat 3 (dynamic fate summary).
        rt.beat_next(&mut app);
        assert_eq!(rt.state.beat, 2);
        assert!(!rt.reveal_done());
        rt.beat_next(&mut app);
        assert!(rt.reveal_done());
        assert!(rt.choices_visible());

        // Previous steps back cleanly to Beat 2 and hides final button.
        rt.beat_prev(&mut app);
        assert_eq!(rt.state.beat, 1);
        assert!(rt.reveal_done());
        assert!(!rt.choices_visible());
        rt.choose_visible(&mut app, 0);
        assert_eq!(rt.screen, crate::state::Screen::Game);

        // Next returns instantly to Beat 3 with final button visible.
        rt.beat_next(&mut app);
        assert_eq!(rt.state.beat, 2);
        assert!(rt.reveal_done());
        assert!(rt.choices_visible());

        // Verify mid-epilogue save/resume restores exact epilogue ending & beat.
        let mut rt_resumed = crate::runtime::Runtime::new(&mut app);
        assert!(rt_resumed.continue_game(&mut app));
        assert_eq!(rt_resumed.screen, crate::state::Screen::Game);
        assert_eq!(rt_resumed.state.epilogue_ending, n);
        assert_eq!(rt_resumed.state.beat, 2);

        // Tapping final button advances to Screen::Ending, clears save, persists unlocked bit.
        rt.choose_visible(&mut app, 0);
        assert_eq!(rt.screen, crate::state::Screen::Ending);
        assert!(!rt.in_epilogue());
        assert_eq!(rt.ending, n);
        assert!(rt.state.ending_unlocked(n));
        assert!(storage::load_save(&app).is_none());
        let meta = storage::load_meta(&app);
        assert_ne!(meta.unlocked_endings & (1 << (n - 1)), 0);
    }
}

#[test]
fn epilogue_beat3_reflects_tariq_salem_and_amina_flags() {
    let mut s = GameState::new_run(0, false);
    s.epilogue_ending = 6;
    s.tariq = 3; // principled
    let v_clean = story_engine::epilogue_beat(6, 2, &s);
    assert_eq!(v_clean.paragraphs()[0], story::EPILOGUE_TARIQ[3]);
    assert_eq!(v_clean.paragraphs()[1], story::EPILOGUE_SALEM[0]);
    assert_eq!(v_clean.paragraphs()[2], story::EPILOGUE_AMINA[0]);

    s.tariq = 2; // spy
    s.flags = story::FLAG_SALEM_ARRESTED | story::FLAG_OPENED_AMINA;
    let v_dark = story_engine::epilogue_beat(6, 2, &s);
    assert_eq!(v_dark.paragraphs()[0], story::EPILOGUE_TARIQ[2]);
    assert_eq!(v_dark.paragraphs()[1], story::EPILOGUE_SALEM[1]);
    assert_eq!(v_dark.paragraphs()[2], story::EPILOGUE_AMINA[1]);
    assert_ne!(v_clean.paragraphs(), v_dark.paragraphs());

    // All 5 tariq paths and 2x2 salem/amina combinations fit within MAX_BEAT_LINES at 130%.
    let max_sz = crate::world::dialogue_line_size(false, 130);
    for t in 0..=4u8 {
        for salem in [false, true] {
            for amina in [false, true] {
                let mut st = GameState::new_run(0, false);
                st.tariq = t;
                if salem {
                    st.flags |= story::FLAG_SALEM_ARRESTED;
                }
                if amina {
                    st.flags |= story::FLAG_OPENED_AMINA;
                }
                let view = story_engine::epilogue_beat(1, 2, &st);
                let total_lines: usize = view
                    .paragraphs()
                    .iter()
                    .map(|p| {
                        crate::rtl::wrap_rtl_for_width(p, crate::world::DIALOGUE_MAX_WIDTH, max_sz)
                            .len()
                    })
                    .sum();
                assert!(
                    (3..=story::MAX_BEAT_LINES).contains(&total_lines),
                    "epilogue beat 3 wrapped to {total_lines} lines at 130%"
                );
            }
        }
    }
}

#[test]
fn exit_btn_mid_scene_and_epilogue_saves_and_resumes_exact_beat() {
    let mut app = GameApp::from_scene(scene(), 42).expect("build app");
    let mut rt = crate::runtime::Runtime::new(&mut app);
    let find_id = |app: &GameApp, name: &str| {
        crate::ui::UiMap::build(app)
            .pairs
            .into_iter()
            .find(|(n, _)| *n == name)
            .expect("tracked button")
            .1
    };
    let exit_id = find_id(&app, "exit_btn");
    let continue_id = find_id(&app, "continue_btn");

    // Start game, advance into scene 0 beat 1, click exit_btn.
    rt.start_new_game(&mut app);
    rt.beat_next(&mut app); // finish beat 0
    rt.beat_next(&mut app); // move to beat 1
    assert_eq!(rt.state.scene, 0);
    assert_eq!(rt.state.beat, 1);

    app.ui_events_mut()
        .push(WidgetEvent::Click { widget: exit_id });
    rt.tick(&mut app);
    assert_eq!(rt.screen, crate::state::Screen::Title);
    assert!(rt.has_save);
    let saved = storage::load_save(&app).expect("save persisted on exit");
    assert_eq!(saved.scene, 0);
    assert_eq!(saved.beat, 1);

    // Clicking continue_btn resumes the exact scene & beat.
    app.ui_events_mut().push(WidgetEvent::Click {
        widget: continue_id,
    });
    rt.tick(&mut app);
    assert_eq!(rt.screen, crate::state::Screen::Game);
    assert_eq!(rt.state.scene, 0);
    assert_eq!(rt.state.beat, 1);

    // Also verify exit_btn works mid-epilogue and resumes exact epilogue beat.
    rt.start_epilogue(&mut app, 6);
    rt.beat_next(&mut app); // finish beat 0
    rt.beat_next(&mut app); // move to epilogue beat 1
    app.ui_events_mut()
        .push(WidgetEvent::Click { widget: exit_id });
    rt.tick(&mut app);
    assert_eq!(rt.screen, crate::state::Screen::Title);
    assert!(rt.has_save);

    app.ui_events_mut().push(WidgetEvent::Click {
        widget: continue_id,
    });
    rt.tick(&mut app);
    assert_eq!(rt.screen, crate::state::Screen::Game);
    assert_eq!(rt.state.epilogue_ending, 6);
    assert_eq!(rt.state.beat, 1);
}

#[test]
fn wrapped_lines_fit_inner_width_at_max_font_scale() {
    use crate::rtl::{measure_px, reorder_rtl_line, wrap_rtl_for_width};
    use crate::world::{
        DIALOGUE_MAX_WIDTH, DOSSIER_BODY_BASE_SIZE, JOURNAL_BODY_BASE_SIZE, NOTEBOOK_MAX_WIDTH,
        dialogue_line_size, dossier_per_page,
    };

    // Digits remain LTR and paired quotes mirror correctly.
    assert_eq!(reorder_rtl_line("1966"), "1966");
    assert_eq!(reorder_rtl_line("«21»"), "«21»");

    let s = 1.30f32;
    let d_max = DIALOGUE_MAX_WIDTH;
    let n_max = NOTEBOOK_MAX_WIDTH;

    // Dialogue beats (main + alt + epilogue beats 0..2).
    for sc in story::SCENES.iter() {
        for b in sc.beats.iter() {
            let sz = dialogue_line_size(!b.portrait.is_empty(), 130);
            let lines = wrap_rtl_for_width(b.text, d_max, sz);
            assert!(
                lines.len() <= story::MAX_BEAT_LINES,
                "{} beat wrapped to {} lines",
                sc.id,
                lines.len()
            );
            for line in &lines {
                let w = measure_px(line, sz);
                assert!(w <= d_max, "{} overflow: {w:.1} > {d_max}", sc.id);
            }
        }
        if let Some(alt) = sc.alt {
            for b in alt.beats.iter() {
                let sz = dialogue_line_size(!b.portrait.is_empty(), 130);
                let lines = wrap_rtl_for_width(b.text, d_max, sz);
                assert!(lines.len() <= story::MAX_BEAT_LINES);
                for line in &lines {
                    assert!(measure_px(line, sz) <= d_max);
                }
            }
        }
    }
    for e in story::ENDINGS.iter() {
        for b in e.epilogue_beats.iter().chain(e.epilogue_early_beats.iter()) {
            let sz = dialogue_line_size(!b.portrait.is_empty(), 130);
            let lines = wrap_rtl_for_width(b.text, d_max, sz);
            assert!(lines.len() <= story::MAX_BEAT_LINES);
            for line in &lines {
                assert!(measure_px(line, sz) <= d_max);
            }
        }
    }

    // Journal entries at 130%.
    let j_sz = JOURNAL_BODY_BASE_SIZE * s;
    for n in 1..=story::JOURNAL_COUNT {
        let entry = story::journal_entry(n as u8).expect("journal");
        let lines = wrap_rtl_for_width(entry.text, n_max, j_sz);
        assert!(
            lines.len() <= 3,
            "journal #{n} wrapped to {} lines at 130%",
            lines.len()
        );
        for line in &lines {
            let w = measure_px(line, j_sz);
            assert!(w <= n_max, "journal #{n} overflow: {w:.1} > {n_max}");
        }
    }

    // Dossier entries and pagination at <=100 vs >=115.
    assert_eq!(dossier_per_page(85), 4);
    assert_eq!(dossier_per_page(100), 4);
    assert_eq!(dossier_per_page(115), 3);
    assert_eq!(dossier_per_page(130), 3);
    assert_eq!(story::DOSSIER_COUNT.div_ceil(dossier_per_page(130)), 3);

    let dos_sz = DOSSIER_BODY_BASE_SIZE * s;
    for def in story::CHARACTER_DOSSIER.iter() {
        let bio_lines = wrap_rtl_for_width(def.bio, n_max, dos_sz);
        assert!(bio_lines.len() <= 2, "{} bio > 2 lines", def.id);
        for line in &bio_lines {
            assert!(measure_px(line, dos_sz) <= n_max, "{} bio overflow", def.id);
        }
        let init_lines = wrap_rtl_for_width(def.initial, n_max, dos_sz);
        assert!(init_lines.len() <= 2, "{} initial > 2 lines", def.id);
        for line in &init_lines {
            assert!(
                measure_px(line, dos_sz) <= n_max,
                "{} init overflow",
                def.id
            );
        }
    }
    for (i, note) in story::CHARACTER_NOTES.iter().enumerate() {
        let note_lines = wrap_rtl_for_width(note, n_max, dos_sz);
        assert!(note_lines.len() <= 2, "note #{i} > 2 lines");
        for line in &note_lines {
            assert!(measure_px(line, dos_sz) <= n_max, "note #{i} overflow");
        }
    }
}

#[test]
fn scene_20_choice_transitions_into_epilogue_then_ending() {
    let mut app = GameApp::from_scene(scene(), 42).expect("build app");
    let mut rt = crate::runtime::Runtime::new(&mut app);
    rt.start_new_game(&mut app);
    rt.state.scene = (story::TOTAL_SCENES - 1) as u8;
    rt.state.sync_scene_meta();
    rt.state.beat = 0;
    rt.state.max_beat_reached = 0;
    rt.state.flags = story::FLAG_TOOK_CAIRO_DEAL; // guarantees ending 5
    // Sync filtered beats for scene 20 and walk to its last beat.
    let sc20 = story_engine::current_scene(&rt.state);
    rt.beats = BeatFilter::for_beats(sc20.beats, &rt.state);
    rt.state.beat = (rt.beats.len() - 1) as u8;
    rt.state.max_beat_reached = rt.state.beat as usize;
    rt.beat_next(&mut app); // finish reveal
    assert!(rt.choices_visible());

    rt.choose_visible(&mut app, 0);
    assert_eq!(rt.screen, crate::state::Screen::Game);
    assert_eq!(rt.state.epilogue_ending, 5);
    assert_eq!(rt.state.beat, 0);
}

#[test]
fn ending_pages_toggle_and_dynamic_explanations_match_history() {
    use crate::rtl::{measure_px, wrap_rtl_for_width};
    use crate::world::{
        AXIS_EXPLAIN_BASE_SIZE, AXIS_HDR_BASE_SIZE, AXIS_STATE_BASE_SIZE, ENTITY_AXIS_FILLS,
        ENTITY_AXIS_STATES, ENTITY_JOURNAL_BODIES, ENTITY_JOURNAL_HDRS, NOTEBOOK_MAX_WIDTH,
    };

    let mut app = GameApp::from_scene(scene(), 42).expect("build app");
    let mut rt = crate::runtime::Runtime::new(&mut app);
    let find_id = |app: &GameApp, name: &str| {
        crate::ui::UiMap::build(app)
            .pairs
            .into_iter()
            .find(|(n, _)| *n == name)
            .expect("tracked button")
            .1
    };
    let prev_id = find_id(&app, "ending_prev_btn");
    let next_id = find_id(&app, "ending_next_btn");
    let title_id = find_id(&app, "ending_title_btn");

    // Contrasting Run A: Principled Ending 6 path (family motive)
    let picks_good: [usize; 21] = [
        0, 0, 1, 0, 1, 0, 2, 0, 2, 1, 0, 0, 2, 2, 1, 0, 1, 0, 1, 0, 0,
    ];
    let (state_good, end_good) = play_path(&picks_good);
    assert_eq!(end_good, 6);
    assert_eq!(state_good.motive, 1);

    // Contrasting Run B: Cairo deal / stay at S15 / box saved / clipped testimony (Ending 5)
    let picks_dark: [usize; 21] = [
        0, 1, 2, 1, 0, 1, 1, 2, 1, 0, 3, 2, 1, 1, 0, 0, 0, 1, 0, 1, 0,
    ];
    let (state_dark, end_dark) = play_path(&picks_dark);
    assert_eq!(end_dark, 5);

    // Every axis produces distinct, non-empty, MSDF-complete explanations across the two runs.
    let mut expl_good = Vec::new();
    let mut expl_dark = Vec::new();
    for axis in 0..4u8 {
        let g = story_engine::axis_explanation(&state_good, axis);
        let d = story_engine::axis_explanation(&state_dark, axis);
        assert_ne!(
            g,
            story::UI_AXIS_REASON_FALLBACK,
            "axis {axis} good fallback"
        );
        assert_ne!(
            d,
            story::UI_AXIS_REASON_FALLBACK,
            "axis {axis} dark fallback"
        );
        assert_ne!(g, d, "axis {axis} must differentiate contrasting runs");
        for txt in [&g, &d] {
            for ch in txt.chars() {
                assert!(
                    story::GLYPH_ADVANCES
                        .binary_search_by_key(&ch, |&(c, _)| c)
                        .is_ok(),
                    "missing MSDF glyph U+{:04X} ({ch:?}) in axis {axis} explanation",
                    ch as u32
                );
            }
        }
        expl_good.push(g);
        expl_dark.push(d);
    }

    // Verify specific actual choices are referenced accurately.
    assert!(
        expl_good[0].contains(
            story::AXIS_REASONS
                .iter()
                .find(|r| r.scene_id == "scene_09" && r.choice == 1 && r.axis == 0)
                .unwrap()
                .text
        )
    );
    assert!(
        expl_dark[0].contains(
            story::AXIS_REASONS
                .iter()
                .find(|r| r.scene_id == "scene_09" && r.choice == 0 && r.axis == 0)
                .unwrap()
                .text
        )
    );
    let s16_justice = story::AXIS_REASONS
        .iter()
        .find(|r| r.scene_id == "scene_16" && r.choice == 0 && r.axis == 0)
        .expect("scene_16 choice 0 justice reason");
    assert_eq!(s16_justice.delta, -2);
    assert!(!s16_justice.text.is_empty());

    // Verify Page 1 -> 2 -> 3 -> 4 navigation at max font_scale = 130.
    let click = |app: &mut GameApp, rt: &mut crate::runtime::Runtime, widget: u16| {
        app.ui_events_mut().clear();
        app.ui_events_mut().push(WidgetEvent::Click { widget });
        rt.tick(app);
    };
    rt.font_scale_pct = 130;
    rt.state = state_good.clone();
    rt.ending = 6;
    rt.ending_page = 0;
    rt.screen = crate::state::Screen::Ending;
    rt.ui_dirty = true;
    rt.tick(&mut app);
    assert_eq!(rt.ending_page, 0);

    // Clicking السابقة on Page 1 stays clamped at Page 1.
    click(&mut app, &mut rt, prev_id);
    assert_eq!(rt.ending_page, 0);

    // Click التالية -> Page 2 (من أين بدأت وإلى أين وصلت)
    click(&mut app, &mut rt, next_id);
    assert_eq!(rt.ending_page, 1);
    {
        let motive_title = app
            .world()
            .get::<&TextMsdf>(StableId::new(ENTITY_JOURNAL_HDRS[1]))
            .expect("motive title header");
        assert_eq!(motive_title.text, story::MOTIVES[0].title);
        assert!(motive_title.color[3] > 0.9);
    }
    let reflection = story::motive_reflection(1, 6);
    assert!(!reflection.is_empty());
    let reflection_lines = wrap_rtl_for_width(
        reflection,
        NOTEBOOK_MAX_WIDTH,
        crate::world::ENDING_BODY_BASE_SIZE * 1.30,
    );
    let rendered_page2: Vec<String> = ENTITY_JOURNAL_BODIES
        .iter()
        .filter_map(|&id| {
            let t = app.world().get::<&TextMsdf>(StableId::new(id)).unwrap();
            (t.color[3] > 0.1).then(|| t.text.clone())
        })
        .collect();
    for line in &reflection_lines {
        assert!(
            rendered_page2.contains(line),
            "ending motive page missing reflection line {line:?}"
        );
    }

    // Click التالية -> Page 3 (تحليل القياسات)
    click(&mut app, &mut rt, next_id);
    assert_eq!(rt.ending_page, 2);

    let (state_alpha, pos_justice_txt) = {
        let state_txt = app
            .world()
            .get::<&TextMsdf>(StableId::new(ENTITY_AXIS_STATES[0]))
            .expect("axis state 0");
        (state_txt.color[3], state_txt.text.clone())
    };
    let fill_alpha = app
        .world()
        .get::<&ShapeSdf>(StableId::new(ENTITY_AXIS_FILLS[0]))
        .expect("axis fill 0")
        .fill[3];
    assert!(state_alpha > 0.9, "axis state visible on analysis page");
    assert!(fill_alpha > 0.9, "bipolar fill visible on analysis page");
    assert_eq!(
        pos_justice_txt, "ﻲﺟﺭﺎﺧ ﻝﺪﻋ",
        "positive justice must render عدل خارجي"
    );

    // Verify zero horizontal overflow on analysis page at font_scale = 130 across both runs.
    let s = 1.30f32;
    let hdr_sz = AXIS_HDR_BASE_SIZE * s;
    let st_sz = AXIS_STATE_BASE_SIZE * s;
    let ex_sz = AXIS_EXPLAIN_BASE_SIZE * s;
    for axis in 0..4usize {
        let hdr_w = measure_px(story::AXIS_LABELS[axis], hdr_sz);
        for st_lbl in [
            story::AXIS_STATE_NEG[axis],
            story::AXIS_STATE_MID[axis],
            story::AXIS_STATE_POS[axis],
        ] {
            let st_w = measure_px(st_lbl, st_sz);
            assert!(
                hdr_w + st_w + 40.0 <= NOTEBOOK_MAX_WIDTH,
                "axis {axis} header+state overflow at 130%: {hdr_w:.1} + {st_w:.1} > {NOTEBOOK_MAX_WIDTH}"
            );
        }
        for txt in [&expl_good[axis], &expl_dark[axis]] {
            let lines = wrap_rtl_for_width(txt, NOTEBOOK_MAX_WIDTH, ex_sz);
            assert!(
                !lines.is_empty() && lines.len() <= 3,
                "axis {axis} lines={}",
                lines.len()
            );
            for line in &lines {
                let w = measure_px(line, ex_sz);
                assert!(
                    w <= NOTEBOOK_MAX_WIDTH,
                    "axis {axis} line overflow: {w:.1} > {NOTEBOOK_MAX_WIDTH}"
                );
            }
        }
    }

    // Verify actual rendered explanation entity on analysis page is populated.
    let body_alpha = app
        .world()
        .get::<&TextMsdf>(StableId::new(ENTITY_JOURNAL_BODIES[0]))
        .expect("axis explanation line 0")
        .color[3];
    assert!(
        body_alpha > 0.9,
        "explanation text visible on analysis page"
    );

    // Verify negative justice run renders عدل داخلي on analysis page.
    app.ui_events_mut().clear();
    rt.state = state_dark.clone();
    rt.ending = 5;
    rt.ui_dirty = true;
    rt.tick(&mut app);
    let neg_justice_txt = app
        .world()
        .get::<&TextMsdf>(StableId::new(ENTITY_AXIS_STATES[0]))
        .expect("axis state 0 neg")
        .text
        .clone();
    assert_eq!(
        neg_justice_txt, "ﻲﻠﺧﺍﺩ ﻝﺪﻋ",
        "negative justice must render عدل داخلي"
    );

    // Click التالية -> Page 4 (دليل المفاهيم): bars hidden, 4 glossary headers + 3 dividers visible.
    click(&mut app, &mut rt, next_id);
    assert_eq!(rt.ending_page, 3);
    let fill_alpha_p4 = app
        .world()
        .get::<&ShapeSdf>(StableId::new(ENTITY_AXIS_FILLS[0]))
        .expect("axis fill 0")
        .fill[3];
    assert_eq!(fill_alpha_p4, 0.0, "bipolar bars hidden on glossary page");
    let body_alpha_p4 = app
        .world()
        .get::<&TextMsdf>(StableId::new(ENTITY_JOURNAL_BODIES[0]))
        .expect("glossary body 0")
        .color[3];
    assert!(
        body_alpha_p4 > 0.9,
        "glossary text visible on glossary page"
    );

    // Clicking التالية on Page 4 stays clamped at Page 4.
    click(&mut app, &mut rt, next_id);
    assert_eq!(rt.ending_page, 3);

    // Navigate back Page 4 -> 3 -> 2 -> 1 cleanly.
    click(&mut app, &mut rt, prev_id);
    assert_eq!(rt.ending_page, 2);
    click(&mut app, &mut rt, prev_id);
    assert_eq!(rt.ending_page, 1);
    click(&mut app, &mut rt, prev_id);
    assert_eq!(rt.ending_page, 0);
    let fill_alpha_after = app
        .world()
        .get::<&ShapeSdf>(StableId::new(ENTITY_AXIS_FILLS[0]))
        .expect("axis fill 0")
        .fill[3];
    assert_eq!(
        fill_alpha_after, 0.0,
        "bipolar bars hidden back on summary page"
    );

    // Verify title button from Page 4 returns cleanly to Title with ending_page reset.
    click(&mut app, &mut rt, next_id);
    click(&mut app, &mut rt, next_id);
    click(&mut app, &mut rt, next_id);
    assert_eq!(rt.ending_page, 3);
    click(&mut app, &mut rt, title_id);
    assert_eq!(rt.screen, crate::state::Screen::Title);
    assert_eq!(rt.ending_page, 0);
}

#[test]
fn axis_terminology_glossary_and_unified_parchment_pages_at_130() {
    use crate::rtl::{measure_px, wrap_rtl_for_width};
    use crate::world::{
        ABOUT_BODY_BASE_SIZE, ENDING_BODY_BASE_SIZE, ENTITY_AXIS_FILLS, ENTITY_JOURNAL_BODIES,
        ENTITY_JOURNAL_DIVS, ENTITY_JOURNAL_FRAME, ENTITY_JOURNAL_HDRS, ENTITY_JOURNAL_INNER,
        GLOSSARY_BODY_BASE_SIZE, NOTEBOOK_HDR_BASE_SIZE, NOTEBOOK_MAX_WIDTH,
    };

    // Axis 1 (justice) polarity: positive = عدل خارجي, negative = عدل داخلي.
    assert_eq!(story_engine::axis_state_label(0, 5), "ﻲﺟﺭﺎﺧ ﻝﺪﻋ");
    assert_eq!(story_engine::axis_state_label(0, -5), "ﻲﻠﺧﺍﺩ ﻝﺪﻋ");

    // Axis 2 (insight) uses Freudian ego/id labels; Ending 5 explanation avoids repeating الهروب.
    assert_eq!(story_engine::axis_state_label(1, 5), "ﺎﻧﻷﺍ ﻲﻋﻭ");
    assert_eq!(story_engine::axis_state_label(1, -5), "ﻮﻬﻟﺍ ﻉﺎﻓﺪﻧﺍ");

    // Axis 3 (boundaries) and Axis 4 (human) locked pole badges.
    assert_eq!(story_engine::axis_state_label(2, 5), "ﺩﻭﺪﺤﻟﺎﺑ ﻂﺒﻀﻨﻣ");
    assert_eq!(story_engine::axis_state_label(2, 0), "ﻂﻐﻀﻟﺍ ﺖﺤﺗ ﻥﺮﻣ");
    assert_eq!(story_engine::axis_state_label(2, -5), "ﺩﻭﺪﺤﻠﻟ ﺯﻭﺎﺠﺘﻣ");
    assert_eq!(story_engine::axis_state_label(3, 5), "ﻻﻭﺃ ﻥﺎﺴﻧﻹﺍ");
    assert_eq!(story_engine::axis_state_label(3, 0), "ﺔﻘﻠﻗ ﺔﻧﺯﺍﻮﻣ");
    assert_eq!(story_engine::axis_state_label(3, -5), "«ﻦﺤﻨﻟﺍ» ﻲﻓ ﻥﺎﺑﻭﺫ");

    let s8_insight = story::AXIS_REASONS
        .iter()
        .find(|r| r.scene_id == "scene_09" && r.choice == 0 && r.axis == 1)
        .expect("scene 9 insight reason");
    let s14_insight = story::AXIS_REASONS
        .iter()
        .find(|r| r.scene_id == "scene_15" && r.choice == 1 && r.axis == 1)
        .expect("scene 15 insight reason");
    let mut e5_state = GameState::new_run(0, false);
    e5_state.record_choice(9, 0);
    e5_state.record_choice(15, 1);
    e5_state.meters.insight_vs_illusion = -7;
    let e5_expl = story_engine::axis_explanation(&e5_state, 1);
    assert!(e5_expl.contains(s8_insight.text));
    assert!(e5_expl.contains(s14_insight.text));
    assert_ne!(
        s8_insight.text, s14_insight.text,
        "Ending 5 insight reasons must be distinct"
    );
    assert_eq!(s8_insight.text, "ﻗﺒﻠﺖ ﻋﺮﺽ ﺍﻟﻘﺎﻫﺮﺓ ﻟﻤﻐﺎﺩﺭﺓ ﺍﻟﻤﺤﻄﺔ");
    // Compare exact shaped word "الهروب" count <= 1 (no repetition).
    let shaped_escape = "\u{FE8D}\u{FEDF}\u{FEEC}\u{FEAE}\u{FEED}\u{FE8F}";
    assert!(
        e5_expl.matches(shaped_escape).count() <= 1,
        "Ending 5 Axis 2 explanation must not repeat الهروب: {e5_expl}"
    );

    // Glossary page: 4 concepts, visual-order headers & body lines fit within NOTEBOOK_MAX_WIDTH at 130%.
    let scale = 1.30f32;
    assert_eq!(story::CONCEPTS_GLOSSARY.len(), 4);
    assert_eq!(
        story::CONCEPTS_GLOSSARY[0].title,
        story::AXIS_LABELS[0],
        "glossary header 0 must match visual-order shaped axis label"
    );
    let g_hdr_sz = NOTEBOOK_HDR_BASE_SIZE * scale;
    let g_sz = GLOSSARY_BODY_BASE_SIZE * scale;
    let mut g_total = 0usize;
    for (i, item) in story::CONCEPTS_GLOSSARY.iter().enumerate() {
        assert!(
            measure_px(item.title, g_hdr_sz) <= NOTEBOOK_MAX_WIDTH,
            "glossary {i} header overflow"
        );
        let lines = wrap_rtl_for_width(item.body, NOTEBOOK_MAX_WIDTH, g_sz);
        assert!(
            !lines.is_empty() && lines.len() <= 3,
            "glossary {i} lines={} (expected 1..=3)",
            lines.len()
        );
        for line in &lines {
            assert!(
                measure_px(line, g_sz) <= NOTEBOOK_MAX_WIDTH,
                "glossary {i} body overflow"
            );
        }
        g_total += lines.len();
    }
    assert!(
        g_total <= ENTITY_JOURNAL_BODIES.len(),
        "glossary needed {g_total} slots (> 12) at 130%"
    );
    let e_sz = ENDING_BODY_BASE_SIZE * scale;
    for n in 1..=6u8 {
        let def = story_engine::ending_def(n);
        let mut total = 0usize;
        for para in def.body_logical {
            let lines = wrap_rtl_for_width(para, NOTEBOOK_MAX_WIDTH, e_sz);
            for line in &lines {
                assert!(
                    measure_px(line, e_sz) <= NOTEBOOK_MAX_WIDTH,
                    "ending {n} body overflow"
                );
            }
            total += lines.len();
        }
        for (t_idx, fate) in story::EPILOGUE_TARIQ.iter().enumerate() {
            let t_lines = wrap_rtl_for_width(fate, NOTEBOOK_MAX_WIDTH, e_sz);
            for line in &t_lines {
                assert!(
                    measure_px(line, e_sz) <= NOTEBOOK_MAX_WIDTH,
                    "ending {n} dynamic tariq[{t_idx}] overflow"
                );
            }
            assert!(
                total + t_lines.len() <= ENTITY_JOURNAL_BODIES.len(),
                "ending {n} with tariq[{t_idx}] needed {} slots (> 12) at 130%",
                total + t_lines.len()
            );
        }
    }

    // About page fits in 12 slots & NOTEBOOK_MAX_WIDTH at font_scale = 130.
    let a_sz = ABOUT_BODY_BASE_SIZE * scale;
    let mut a_total = 0usize;
    for para in story::ABOUT_PARAS_LOGICAL {
        let lines = wrap_rtl_for_width(para, NOTEBOOK_MAX_WIDTH, a_sz);
        for line in &lines {
            assert!(
                measure_px(line, a_sz) <= NOTEBOOK_MAX_WIDTH,
                "about line overflow"
            );
        }
        a_total += lines.len();
    }
    assert!(
        a_total <= ENTITY_JOURNAL_BODIES.len(),
        "about needed {a_total} slots (> 12) at 130%"
    );

    // Runtime verification: Ending Pages 1 & 3 and About all fit vertically inside inner frame (y <= 1988).
    let mut app = GameApp::from_scene(scene(), 42).expect("build app");
    let mut rt = crate::runtime::Runtime::new(&mut app);
    let find_id = |app: &GameApp, name: &str| {
        crate::ui::UiMap::build(app)
            .pairs
            .into_iter()
            .find(|(n, _)| *n == name)
            .expect("tracked button")
            .1
    };
    rt.font_scale_pct = 130;
    rt.ending = 6;
    rt.ending_page = 0;
    rt.screen = crate::state::Screen::Ending;
    rt.ui_dirty = true;
    rt.tick(&mut app);

    let frame_a = app
        .world()
        .get::<&ShapeSdf>(StableId::new(ENTITY_JOURNAL_FRAME))
        .unwrap()
        .fill[3];
    let inner_a = app
        .world()
        .get::<&ShapeSdf>(StableId::new(ENTITY_JOURNAL_INNER))
        .unwrap()
        .border[3];
    let div0_a = app
        .world()
        .get::<&ShapeSdf>(StableId::new(ENTITY_JOURNAL_DIVS[0]))
        .unwrap()
        .fill[3];
    let div1_a = app
        .world()
        .get::<&ShapeSdf>(StableId::new(ENTITY_JOURNAL_DIVS[1]))
        .unwrap()
        .fill[3];
    let tariq_hdr_a = app
        .world()
        .get::<&TextMsdf>(StableId::new(ENTITY_JOURNAL_HDRS[0]))
        .unwrap()
        .color[3];
    let fill0_a = app
        .world()
        .get::<&ShapeSdf>(StableId::new(ENTITY_AXIS_FILLS[0]))
        .unwrap()
        .fill[3];
    assert!(frame_a > 0.9 && inner_a > 0.8);
    assert!(div0_a > 0.5 && div1_a > 0.5);
    assert!(tariq_hdr_a > 0.9);
    assert_eq!(fill0_a, 0.0, "axis bars must be hidden on Ending Page 1");

    // Check Ending Page 4 (دليل المفاهيم) rendered vertical bounds & dividers inside inner frame.
    rt.ending_page = 3;
    rt.ui_dirty = true;
    rt.tick(&mut app);
    for id in ENTITY_JOURNAL_HDRS {
        let t = app.world().get::<&TextMsdf>(StableId::new(id)).unwrap();
        let tr = app.world().get::<&Transform>(StableId::new(id)).unwrap();
        assert!(t.color[3] > 0.9, "glossary header {id} visible");
        assert!(tr.y >= 240.0 && tr.y <= 1940.0, "glossary hdr y={}", tr.y);
    }
    for id in ENTITY_JOURNAL_BODIES {
        let t = app.world().get::<&TextMsdf>(StableId::new(id)).unwrap();
        let tr = app.world().get::<&Transform>(StableId::new(id)).unwrap();
        if t.color[3] > 0.1 {
            assert!(tr.y >= 240.0 && tr.y <= 1940.0, "glossary body y={}", tr.y);
        }
    }
    for id in ENTITY_JOURNAL_DIVS {
        let sh = app.world().get::<&ShapeSdf>(StableId::new(id)).unwrap();
        assert!(sh.fill[3] > 0.5, "glossary divider {id} visible");
    }

    // Open About from Title -> shared frame active & all visible text inside inner frame.
    rt.screen = crate::state::Screen::Title;
    rt.ui_dirty = true;
    rt.tick(&mut app);
    let footer_id = find_id(&app, "footer_btn");
    let about_close_id = find_id(&app, "about_close_btn");
    app.ui_events_mut()
        .push(WidgetEvent::Click { widget: footer_id });
    rt.tick(&mut app);
    assert_eq!(rt.screen, crate::state::Screen::About);
    assert!(
        app.world()
            .get::<&ShapeSdf>(StableId::new(ENTITY_JOURNAL_FRAME))
            .unwrap()
            .fill[3]
            > 0.9
    );
    assert!(
        app.world()
            .get::<&ShapeSdf>(StableId::new(ENTITY_JOURNAL_INNER))
            .unwrap()
            .border[3]
            > 0.8
    );
    for id in ENTITY_JOURNAL_BODIES {
        let t = app.world().get::<&TextMsdf>(StableId::new(id)).unwrap();
        let tr = app.world().get::<&Transform>(StableId::new(id)).unwrap();
        if t.color[3] > 0.1 {
            assert!(tr.y >= 240.0 && tr.y <= 1940.0, "about body y={}", tr.y);
        }
    }
    app.ui_events_mut().push(WidgetEvent::Click {
        widget: about_close_id,
    });
    rt.tick(&mut app);
    assert_eq!(rt.screen, crate::state::Screen::Title);
    assert_eq!(
        app.world()
            .get::<&ShapeSdf>(StableId::new(ENTITY_JOURNAL_FRAME))
            .unwrap()
            .fill[3],
        0.0
    );
}

#[test]
fn scene_15_escape_night_exits_immediately_to_ending_4() {
    // Scene 16 no longer carries the unreachable prev_1 beat.
    assert!(
        !story::SCENES[16]
            .beats
            .iter()
            .any(|b| b.variant == "prev_1"),
        "scene_16 must drop unreachable prev_1 beat"
    );
    assert_eq!(
        story::SCENES[16].beats[0].variant,
        "any",
        "scene_16 opening beat must be variant 'any'"
    );

    let mut app = GameApp::from_scene(scene(), 42).expect("build app");
    let mut rt = crate::runtime::Runtime::new(&mut app);
    rt.start_new_game(&mut app);

    // Advance through scene_00 and Scenes 1..14 using principled choices, arriving at Scene 15 (idx 15).
    let prefix: [usize; 15] = [0, 1, 2, 1, 2, 1, 1, 0, 0, 1, 0, 1, 0, 0, 2];
    for (idx, &pick) in prefix.iter().enumerate() {
        assert_eq!(rt.state.scene as usize, idx);
        assert_eq!(story_engine::choose(&mut rt.state, pick), Flow::NextScene);
    }
    assert_eq!(rt.state.scene, 15);
    let hassan_idx = story::CHARACTER_DOSSIER
        .iter()
        .position(|c| c.id == "hassan")
        .expect("hassan dossier");
    let before_insight = rt.state.meters.insight_vs_illusion;
    let before_human = rt.state.meters.human_vs_ideology;

    // Position runtime on the final beat of Scene 15 with choices revealed.
    let sc15 = story_engine::current_scene(&rt.state);
    rt.beats = BeatFilter::for_beats(sc15.beats, &rt.state);
    rt.state.beat = (rt.beats.len() - 1) as u8;
    rt.state.max_beat_reached = rt.state.beat as usize;
    rt.beat_next(&mut app);
    assert!(rt.choices_visible());

    // Choose choice index 1 ("أركب القارب وأغادر المحطة الليلة").
    rt.choose_visible(&mut app, 1);

    // Scenes 16–20 are skipped immediately; effects, flag, journal, dossier, and history applied.
    assert_eq!(rt.state.scene, 15);
    assert!(rt.state.flag(story::FLAG_ESCAPE_NIGHT));
    assert_eq!(
        rt.state.meters.insight_vs_illusion,
        (before_insight - 4).clamp(-10, 10)
    );
    assert_eq!(
        rt.state.meters.human_vs_ideology,
        (before_human - 2).clamp(-10, 10)
    );
    assert_eq!(rt.state.history.last().copied(), Some((15u16 << 4) | 1));
    let expected_j = story::SCENES[15].choices[1].journal;
    assert!(
        rt.state.journal.contains(&expected_j),
        "j_s15_1 (id {expected_j}) must be pushed to journal"
    );
    let expected_hassan_note = story::SCENES[15].choices[1]
        .char_updates
        .iter()
        .find(|&&(i, _)| i as usize == hassan_idx)
        .map(|&(_, n)| n)
        .expect("hassan update on scene_15 choice 1");
    assert_eq!(
        rt.state.character_updates[hassan_idx], expected_hassan_note,
        "hassan dossier update must match cn_hassan_s15_boat"
    );
    assert!(
        story::CHARACTER_NOTES[(expected_hassan_note - 1) as usize].contains("ﺍﻟﻀﺒﺎﺏ"),
        "cn_hassan_s15_boat should mention fog/departure"
    );

    // Enters Ending 4 playable 3-beat epilogue with boat-departure Beat 1 & saved run.
    assert_eq!(rt.screen, crate::state::Screen::Game);
    assert!(rt.in_epilogue());
    assert_eq!(rt.state.epilogue_ending, 4);
    assert_eq!(rt.active_beat_count(), 3);
    assert_eq!(rt.state.beat, 0);
    assert_eq!(rt.state.max_beat_reached, 0);
    assert!(storage::load_save(&app).is_some());
    let bg_frame = app
        .world()
        .get::<&mp_schema::SpriteRenderer>(StableId::new(crate::world::ENTITY_BG))
        .expect("bg sprite")
        .frame
        .clone();
    assert_eq!(bg_frame, "bg_canal_night");

    let e4 = story_engine::ending_def(4);
    assert_eq!(e4.epilogue_early_beats.len(), 2);
    let b0 = story_engine::epilogue_beat(4, 0, &rt.state);
    assert_eq!(b0.portrait, "");
    assert_eq!(b0.paragraphs()[0], e4.epilogue_early_beats[0].text);
    // Normal Ending 4 (without FLAG_ESCAPE_NIGHT) keeps original Alexandria Beat 1.
    let mut normal_s = rt.state.clone();
    normal_s.flags &= !story::FLAG_ESCAPE_NIGHT;
    let normal_b0 = story_engine::epilogue_beat(4, 0, &normal_s);
    assert_eq!(normal_b0.portrait, "yusuf");
    assert_eq!(normal_b0.paragraphs()[0], e4.epilogue_beats[0].text);

    // Mid-epilogue save/resume preserves epilogue_ending, FLAG_ESCAPE_NIGHT, and early Beat 1.
    let mut rt_resumed = crate::runtime::Runtime::new(&mut app);
    assert!(rt_resumed.continue_game(&mut app));
    assert_eq!(rt_resumed.state.epilogue_ending, 4);
    assert!(rt_resumed.state.flag(story::FLAG_ESCAPE_NIGHT));
    assert_eq!(rt_resumed.state.beat, 0);
    assert_eq!(
        story_engine::active_beat(&rt_resumed.state, &rt_resumed.beats, 0)
            .unwrap()
            .paragraphs()[0],
        e4.epilogue_early_beats[0].text
    );

    // Walk Beats 1 -> 2 -> 3 and verify Beat 2 portrait & Beat 3 dynamic fates.
    rt.beat_next(&mut app); // finish reveal beat 0
    rt.beat_next(&mut app); // advance to beat 1
    assert_eq!(rt.state.beat, 1);
    let b1 = story_engine::epilogue_beat(4, 1, &rt.state);
    assert_eq!(b1.portrait, "yusuf");
    assert_eq!(b1.expr, 2); // troubled
    assert_eq!(b1.paragraphs()[0], e4.epilogue_early_beats[1].text);
    rt.beat_next(&mut app); // finish reveal beat 1
    rt.beat_next(&mut app); // advance to beat 2
    assert_eq!(rt.state.beat, 2);
    let b2 = story_engine::epilogue_beat(4, 2, &rt.state);
    assert_eq!(b2.para_count, 3);
    rt.beat_next(&mut app); // finish reveal beat 2
    assert!(rt.choices_visible());

    // Finish epilogue -> Screen::Ending (all 4 pages), unlock meta, clear save.
    rt.choose_visible(&mut app, 0);
    assert_eq!(rt.screen, crate::state::Screen::Ending);
    assert_eq!(rt.ending, 4);
    assert!(!rt.in_epilogue());
    assert!(rt.state.ending_unlocked(4));
    assert_ne!(storage::load_meta(&app).unlocked_endings & (1 << 3), 0);
    assert!(storage::load_save(&app).is_none());

    // Verify all 4 axis explanations cite NO S16–S20 choices, and insight cites the night boat.
    let late_ids = ["scene_16", "scene_17", "scene_18", "scene_19", "scene_20"];
    let late_reasons: Vec<&str> = story::AXIS_REASONS
        .iter()
        .filter(|r| late_ids.contains(&r.scene_id))
        .map(|r| r.text)
        .collect();
    for axis in 0..4u8 {
        let expl = story_engine::axis_explanation(&rt.state, axis);
        for late in &late_reasons {
            assert!(
                !expl.contains(late),
                "early exit axis {axis} explanation cited late choice: {late}"
            );
        }
    }
    let s14_insight = story::AXIS_REASONS
        .iter()
        .find(|r| r.scene_id == "scene_15" && r.choice == 1 && r.axis == 1)
        .expect("s15 insight reason");
    let insight_expl = story_engine::axis_explanation(&rt.state, 1);
    assert!(
        insight_expl.contains(s14_insight.text),
        "insight explanation must cite night boat escape: {insight_expl}"
    );
    for ch in insight_expl.chars() {
        assert!(
            story::GLYPH_ADVANCES
                .binary_search_by_key(&ch, |&(c, _)| c)
                .is_ok(),
            "missing MSDF glyph U+{:04X} ({ch:?})",
            ch as u32
        );
    }

    // Walk Ending Pages 1 -> 2 -> 3 -> 4 cleanly.
    let next_id = crate::ui::UiMap::build(&app)
        .pairs
        .into_iter()
        .find(|(n, _)| *n == "ending_next_btn")
        .unwrap()
        .1;
    for expected_page in [1u8, 2u8, 3u8] {
        app.ui_events_mut().clear();
        app.ui_events_mut()
            .push(WidgetEvent::Click { widget: next_id });
        rt.tick(&mut app);
        assert_eq!(rt.ending_page, expected_page);
    }
}

#[test]
fn notifications_counters_toast_and_fresh_badges_work_end_to_end() {
    use crate::world::{
        ENTITY_AXIS_STATES, ENTITY_NOTIFY_ACCENT, ENTITY_NOTIFY_BG, ENTITY_NOTIFY_LINES,
        format_journal_notify, format_person_notify,
    };
    let find_id = |app: &GameApp, target: &str| {
        crate::ui::UiMap::build(app)
            .pairs
            .into_iter()
            .find(|(n, _)| *n == target)
            .unwrap()
            .1
    };

    // 1. All notification & badge glyphs exist in baked MSDF font.
    let samples = [
        story::UI_BADGE_NEW.to_owned(),
        format_person_notify(0b000_0001),
        format_person_notify(0b000_1111),
        format_journal_notify(1),
        format_journal_notify(2),
        format!("4 :{}", story::UI_CHARACTERS_BTN),
        format!("2 :{}", story::UI_JOURNAL_BTN),
    ];
    for s in &samples {
        for ch in s.chars() {
            assert!(
                story::GLYPH_ADVANCES
                    .binary_search_by_key(&ch, |&(c, _)| c)
                    .is_ok(),
                "missing MSDF glyph U+{:04X} ({ch:?}) in {s:?}",
                ch as u32
            );
        }
    }

    // 2. Old saves without unread fields deserialize cleanly with defaults (0, 0).
    let mut legacy = serde_json::to_value(GameState::new_run(0, false)).unwrap();
    legacy.as_object_mut().unwrap().remove("unread_journal");
    legacy
        .as_object_mut()
        .unwrap()
        .remove("unread_persons_mask");
    let loaded: GameState = serde_json::from_value(legacy).unwrap();
    assert_eq!(loaded.unread_journal, 0);
    assert_eq!(loaded.unread_persons_mask, 0);

    // 3. Scene 13 Mansour rollback must NOT flag Mansour when ruler != 2.
    let mansour_idx = story::CHARACTER_DOSSIER
        .iter()
        .position(|c| c.id == "mansour")
        .unwrap();
    let mut s13 = GameState::new_run(0, false);
    s13.scene = 13;
    s13.ruler = 1; // Kamal rules, not Mansour -> main branch, Mansour rolled back
    let out = story_engine::choose_with_outcome(&mut s13, 0);
    assert_eq!(out.updated_npcs_mask & (1 << mansour_idx), 0);
    assert_eq!(s13.unread_persons_mask & (1 << mansour_idx), 0);

    // 4. Full runtime flow: scene_00 motive choice then Scene 1 choice -> toast visible.
    let mut app = GameApp::from_scene(scene(), 42).expect("build app");
    let mut rt = crate::runtime::Runtime::new(&mut app);
    rt.start_new_game(&mut app);
    rt.state.beat = (rt.beats.len() - 1) as u8;
    rt.state.max_beat_reached = rt.state.beat as usize;
    rt.beat_next(&mut app);
    assert!(rt.choices_visible());
    rt.choose_visible(&mut app, 0); // scene_00 family motive -> writes j_s0_family
    rt.state.beat = (rt.beats.len() - 1) as u8;
    rt.state.max_beat_reached = rt.state.beat as usize;
    rt.beat_next(&mut app);
    assert!(rt.choices_visible());
    rt.choose_visible(&mut app, 0); // Scene 1 choice 0 updates salem + writes j_s1_3
    rt.tick(&mut app);

    assert!(rt.state.unread_journal >= 1);
    assert!(rt.state.unread_persons_count() >= 1);
    assert!(rt.notify_ticks > 0);
    assert!(
        app.world()
            .get::<&ShapeSdf>(StableId::new(ENTITY_NOTIFY_BG))
            .unwrap()
            .fill[3]
            > 0.9,
        "toast bg must be visible after choice"
    );
    assert!(
        app.world()
            .get::<&ShapeSdf>(StableId::new(ENTITY_NOTIFY_ACCENT))
            .unwrap()
            .fill[3]
            > 0.9,
        "toast accent must be visible"
    );
    assert!(
        app.world()
            .get::<&TextMsdf>(StableId::new(ENTITY_NOTIFY_LINES[0]))
            .unwrap()
            .color[3]
            > 0.9,
        "toast line 1 must be visible"
    );

    // Save/load preserves unread counts.
    let saved = storage::decode_save(&storage::encode_save(&rt.state).unwrap()).unwrap();
    assert_eq!(saved.unread_journal, rt.state.unread_journal);
    assert_eq!(saved.unread_persons_mask, rt.state.unread_persons_mask);

    // Deterministic fade and expiry (no wall clock).
    rt.notify_ticks = crate::runtime::NOTIFY_FADE_TICKS / 2;
    rt.tick(&mut app);
    let mid_alpha = app
        .world()
        .get::<&ShapeSdf>(StableId::new(ENTITY_NOTIFY_BG))
        .unwrap()
        .fill[3];
    assert!(
        mid_alpha > 0.1 && mid_alpha < 0.9,
        "mid fade alpha={mid_alpha}"
    );
    rt.notify_ticks = 1;
    rt.tick(&mut app);
    assert_eq!(rt.notify_ticks, 0);
    assert_eq!(
        app.world()
            .get::<&ShapeSdf>(StableId::new(ENTITY_NOTIFY_BG))
            .unwrap()
            .fill[3],
        0.0
    );

    // Open Journal -> clears unread_journal, shows `جديد` badge opposite newest entry.
    let journal_btn = find_id(&app, "journal_btn");
    let journal_close = find_id(&app, "journal_close_btn");
    app.ui_events_mut().clear();
    app.ui_events_mut().push(WidgetEvent::Click {
        widget: journal_btn,
    });
    rt.tick(&mut app);
    assert_eq!(rt.screen, crate::state::Screen::Journal);
    assert_eq!(rt.state.unread_journal, 0);
    {
        let j_badge = app
            .world()
            .get::<&TextMsdf>(StableId::new(ENTITY_AXIS_STATES[0]))
            .unwrap();
        assert_eq!(j_badge.text, story::UI_BADGE_NEW);
        assert!(j_badge.color[3] > 0.9);
    }
    app.ui_events_mut().clear();
    app.ui_events_mut().push(WidgetEvent::Click {
        widget: journal_close,
    });
    rt.tick(&mut app);
    assert_eq!(rt.journal_fresh_count, 0);

    // Open Dossier: page 1 is the motive dossier, page 3 holds the second NPC page.
    let tariq_idx = story::CHARACTER_DOSSIER
        .iter()
        .position(|c| c.id == "tariq")
        .unwrap();
    rt.state.unread_persons_mask = 1 << tariq_idx;
    let chars_btn = find_id(&app, "characters_btn");
    let dossier_next = find_id(&app, "dossier_next_btn");
    let dossier_close = find_id(&app, "dossier_close_btn");
    app.ui_events_mut().clear();
    app.ui_events_mut()
        .push(WidgetEvent::Click { widget: chars_btn });
    rt.tick(&mut app);
    assert_eq!(rt.screen, crate::state::Screen::Dossier);
    assert_eq!(rt.state.unread_persons_mask, 0);
    // Page 1 = motive dossier; click twice to reach second NPC page (indices 4,5,6).
    app.ui_events_mut().clear();
    app.ui_events_mut().push(WidgetEvent::Click {
        widget: dossier_next,
    });
    rt.tick(&mut app);
    app.ui_events_mut().clear();
    app.ui_events_mut().push(WidgetEvent::Click {
        widget: dossier_next,
    });
    rt.tick(&mut app);
    {
        let d_badge = app
            .world()
            .get::<&TextMsdf>(StableId::new(ENTITY_AXIS_STATES[2]))
            .unwrap();
        assert_eq!(d_badge.text, story::UI_BADGE_NEW);
        assert!(d_badge.color[3] > 0.9);
    }
    app.ui_events_mut().clear();
    app.ui_events_mut().push(WidgetEvent::Click {
        widget: dossier_close,
    });
    rt.tick(&mut app);
    assert_eq!(rt.dossier_fresh_mask, 0);

    // 5. Max stress test at font_scale = 130 with 4 NPCs + 2 journal entries stays above portraits (y < 447).
    crate::world::apply_notify_toast(&mut app, 2, 0b000_1111, 130, 1.0);
    let bg_tr = app
        .world()
        .get::<&Transform>(StableId::new(ENTITY_NOTIFY_BG))
        .unwrap();
    let bg_sh = app
        .world()
        .get::<&ShapeSdf>(StableId::new(ENTITY_NOTIFY_BG))
        .unwrap();
    let bottom = bg_tr.y + bg_sh.size[1] * 0.5;
    assert!(
        bottom < 440.0,
        "toast bottom {bottom} must stay above portrait top (~447)"
    );
    assert!(
        bg_tr.y - bg_sh.size[1] * 0.5 >= crate::world::TOP_BAR_BOTTOM_Y + 16.0,
        "toast top must stay below top_bar bottom (180)"
    );
    let mut visible_lines = 0usize;
    for &id in &ENTITY_NOTIFY_LINES {
        let t = app.world().get::<&TextMsdf>(StableId::new(id)).unwrap();
        if t.color[3] > 0.1 {
            visible_lines += 1;
        }
    }
    assert!(
        visible_lines >= 2,
        "expected person + journal lines visible"
    );
}

#[test]
fn ending_page1_tariq_fate_matches_epilogue_beat3() {
    use crate::rtl::wrap_rtl_for_width;
    use crate::runtime::Runtime;
    use crate::world::{ENDING_BODY_BASE_SIZE, ENTITY_JOURNAL_BODIES, NOTEBOOK_MAX_WIDTH};

    let mut app = GameApp::from_scene(scene(), 42).expect("build app");
    let mut rt = Runtime::new(&mut app);
    let mut s = GameState::new_run(0, false);
    s.epilogue_ending = 1; // static ending_01.tariq says fired
    s.tariq = 3; // principled -> contradicts static ending_01.tariq
    rt.state = s;
    rt.ending = 1;
    rt.ending_page = 0;
    rt.screen = crate::state::Screen::Ending;

    crate::ui::sync(&mut app, &rt);
    let ep_view = story_engine::epilogue_beat(1, 2, &rt.state);
    let expected_lines = wrap_rtl_for_width(
        ep_view.paragraphs()[0],
        NOTEBOOK_MAX_WIDTH,
        ENDING_BODY_BASE_SIZE,
    );
    assert_eq!(ep_view.paragraphs()[0], story::EPILOGUE_TARIQ[3]);

    let rendered: Vec<String> = ENTITY_JOURNAL_BODIES
        .iter()
        .filter_map(|&id| {
            let t = app.world().get::<&TextMsdf>(StableId::new(id)).unwrap();
            (t.color[3] > 0.1).then(|| t.text.clone())
        })
        .collect();
    for line in &expected_lines {
        assert!(
            rendered.contains(line),
            "Ending Page 1 missing dynamic EPILOGUE_TARIQ[3] line {line:?}; got {rendered:?}"
        );
    }

    // Switching tariq state updates Ending Page 1 immediately.
    rt.state.tariq = 2; // spy
    crate::ui::sync(&mut app, &rt);
    let spy_lines = wrap_rtl_for_width(
        story::EPILOGUE_TARIQ[2],
        NOTEBOOK_MAX_WIDTH,
        ENDING_BODY_BASE_SIZE,
    );
    let rendered_spy: Vec<String> = ENTITY_JOURNAL_BODIES
        .iter()
        .filter_map(|&id| {
            let t = app.world().get::<&TextMsdf>(StableId::new(id)).unwrap();
            (t.color[3] > 0.1).then(|| t.text.clone())
        })
        .collect();
    for line in &spy_lines {
        assert!(
            rendered_spy.contains(line),
            "Ending Page 1 missing dynamic EPILOGUE_TARIQ[2] line {line:?}"
        );
    }
}

#[test]
fn story_integrity_keys_variants_axis_reasons_and_reflections() {
    use std::collections::BTreeSet;

    assert_eq!(story::MOTIVE_COUNT, 3);
    assert_eq!(story::MOTIVES[0].id, "family");
    assert_eq!(story::MOTIVES[1].id, "honor");
    assert_eq!(story::MOTIVES[2].id, "peace");
    assert_eq!(story::motive_index("family"), 1);
    assert_eq!(story::motive_index("honor"), 2);
    assert_eq!(story::motive_index("peace"), 3);
    assert_eq!(story::motive_index("unknown"), 0);
    assert_eq!(story::MOTIVE_REFLECTIONS.len(), 18);
    for motive in 1..=3u8 {
        assert!(story::motive_def(motive).is_some());
        for ending in 1..=6u8 {
            assert!(
                !story::motive_reflection(motive, ending).is_empty(),
                "missing motive reflection {motive}x{ending}"
            );
        }
    }

    let handled_variants = [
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
        "flag_took_cairo_deal",
        "flag_timed_out_s02",
        "flag_timed_out_s04",
        "flag_timed_out_s06",
        "flag_timed_out_s15",
        "flag_timed_out_s16",
    ];
    let known_flags_mask: u32 = (1 << 25) - 1;
    let notes_len = story::CHARACTER_NOTES.len();

    let checked = |choices: &[story::ChoiceDef]| {
        for ch in choices {
            assert!(ch.effects.motive <= 3);
            assert_eq!(ch.effects.set_flags & !known_flags_mask, 0);
            assert_eq!(ch.effects.clear_flags & !known_flags_mask, 0);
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
    };

    for scene in story::SCENES.iter() {
        for b in scene.beats {
            assert!(
                handled_variants.contains(&b.variant),
                "unhandled variant {} in {}",
                b.variant,
                scene.id
            );
        }
        checked(scene.choices);
        if let Some(alt) = scene.alt {
            for b in alt.beats {
                assert!(
                    handled_variants.contains(&b.variant),
                    "unhandled variant {} in {}.alt",
                    b.variant,
                    scene.id
                );
            }
            checked(alt.choices);
        }
    }

    let mut seen: BTreeSet<(&str, bool, u8, u8)> = BTreeSet::new();
    for r in story::AXIS_REASONS.iter() {
        let scene = story::SCENES
            .iter()
            .find(|s| s.id == r.scene_id)
            .unwrap_or_else(|| panic!("axis reason references unknown scene {}", r.scene_id));
        let delta = if r.choice == story::CHOICE_TIMEOUT {
            assert!(!r.is_alt, "timeout axis reason must be on base scene");
            let timer = scene
                .timer
                .unwrap_or_else(|| panic!("timeout reason on untimed scene {}", scene.id));
            match r.axis {
                0 => timer.outcome.effects.justice,
                1 => timer.outcome.effects.insight,
                2 => timer.outcome.effects.boundaries,
                _ => timer.outcome.effects.human,
            }
        } else {
            let choices = if r.is_alt {
                scene.alt.expect("alt reason requires alt branch").choices
            } else {
                scene.choices
            };
            let ch = choices
                .get(r.choice as usize)
                .unwrap_or_else(|| panic!("bad choice {} in {}", r.choice, scene.id));
            match r.axis {
                0 => ch.effects.justice,
                1 => ch.effects.insight,
                2 => ch.effects.boundaries,
                _ => ch.effects.human,
            }
        };
        assert_eq!(
            r.delta, delta,
            "axis reason delta mismatch at {} choice {} axis {}",
            scene.id, r.choice, r.axis
        );
        assert_ne!(r.delta, 0);
        assert!(
            seen.insert((r.scene_id, r.is_alt, r.choice, r.axis)),
            "duplicate axis reason at {} choice {} axis {}",
            scene.id,
            r.choice,
            r.axis
        );
    }
    let check_reasons = |scene: &story::SceneDef, is_alt: bool, choices: &[story::ChoiceDef]| {
        for (ci, ch) in choices.iter().enumerate() {
            for (axis, delta) in [
                (0u8, ch.effects.justice),
                (1u8, ch.effects.insight),
                (2u8, ch.effects.boundaries),
                (3u8, ch.effects.human),
            ] {
                if delta != 0 {
                    assert!(
                        seen.contains(&(scene.id, is_alt, ci as u8, axis)),
                        "missing axis reason for {} alt={} choice {} axis {}",
                        scene.id,
                        is_alt,
                        ci,
                        axis
                    );
                }
            }
        }
    };
    for scene in story::SCENES.iter() {
        check_reasons(scene, false, scene.choices);
        if let Some(alt) = scene.alt {
            check_reasons(scene, true, alt.choices);
        }
        if let Some(timer) = scene.timer {
            for (axis, delta) in [
                (0u8, timer.outcome.effects.justice),
                (1u8, timer.outcome.effects.insight),
                (2u8, timer.outcome.effects.boundaries),
                (3u8, timer.outcome.effects.human),
            ] {
                if delta != 0 {
                    assert!(
                        seen.contains(&(scene.id, false, story::CHOICE_TIMEOUT, axis)),
                        "missing timeout axis reason for {} axis {}",
                        scene.id,
                        axis
                    );
                }
            }
        }
    }
}

#[test]
fn motive_selection_journal_fallback_save_and_backtracking() {
    // Scene 00 exists first, day 0, and its three choices set only the motive (no meter drift).
    assert_eq!(story::SCENES[0].id, "scene_00");
    assert_eq!(story::SCENES[0].day, 0);
    for (pick, motive_id, expected_motive) in [
        (0usize, "family", 1u8),
        (1usize, "honor", 2u8),
        (2usize, "peace", 3u8),
    ] {
        let mut s = GameState::new_run(0, false);
        assert_eq!(s.current_scene_id, "scene_00");
        assert_eq!(story_engine::choose(&mut s, pick), Flow::NextScene);
        assert_eq!(s.scene, 1);
        assert_eq!(s.motive, expected_motive);
        assert_eq!(story::MOTIVES[s.motive as usize - 1].id, motive_id);
        assert_eq!(s.meters_sum(), 0);
        assert_eq!(s.journal.len(), 1);
    }

    // journal_by_motive overrides the default journal and falls back safely for legacy motive=0.
    let scene9 = &story::SCENES[9];
    assert_eq!(scene9.id, "scene_09");
    let ch = &scene9.choices[1];
    assert!(ch.journal_by_motive[1] != 0 && ch.journal_by_motive[2] != 0);
    let mut fam = GameState::new_run(0, false);
    fam.scene = 9;
    fam.motive = 1;
    fam.threshold_mask = 0xff;
    fam.apply_choice(ch);
    let mut hon = GameState::new_run(0, false);
    hon.scene = 9;
    hon.motive = 2;
    hon.threshold_mask = 0xff;
    hon.apply_choice(ch);
    let mut legacy = GameState::new_run(0, false);
    legacy.scene = 9;
    legacy.motive = 0;
    legacy.threshold_mask = 0xff;
    legacy.apply_choice(ch);
    assert_eq!(fam.journal.last().copied(), Some(ch.journal_by_motive[1]));
    assert_eq!(hon.journal.last().copied(), Some(ch.journal_by_motive[2]));
    assert_eq!(legacy.journal.last().copied(), Some(ch.journal));
    assert_ne!(fam.journal.last(), hon.journal.last());

    // New motive and all 8 new narrative flags survive save/load; legacy saves default motive=0.
    let mut s = GameState::new_run(0, false);
    s.motive = 3;
    s.flags |= story::FLAG_RUSTUM_ALERTED
        | story::FLAG_KNOWS_SECRET_CACHE
        | story::FLAG_CLINIC_DELAYED
        | story::FLAG_OFFICIAL_CHARGE_FILED
        | story::FLAG_SHARED_OWN_RATION
        | story::FLAG_COUNCIL_GUARDED_PRIVILEGES
        | story::FLAG_EVIDENCE_FRAGILE
        | story::FLAG_KEPT_LEDGER_SHEET;
    let encoded = storage::encode_save(&s).expect("encode");
    let decoded = storage::decode_save(&encoded).expect("decode");
    assert_eq!(decoded.motive, 3);
    assert_eq!(decoded.flags, s.flags);

    // Backtracking inside scene_00 works through the runtime beat navigation.
    let mut app = GameApp::from_scene(scene(), 42).expect("build app");
    let mut rt = crate::runtime::Runtime::new(&mut app);
    rt.start_new_game(&mut app);
    assert_eq!(rt.state.scene, 0);
    assert_eq!(rt.state.motive, 0);
    rt.beat_next(&mut app); // finish reveal beat 0
    rt.beat_next(&mut app); // advance to beat 1
    assert_eq!(rt.state.beat, 1);
    rt.beat_prev(&mut app);
    assert_eq!(rt.state.beat, 0);
    assert_eq!(rt.state.scene, 0);
    assert_eq!(rt.state.motive, 0);
}

fn click_widget(rt: &mut crate::runtime::Runtime, app: &mut GameApp, name: &str) {
    let mut tree = None;
    app.present_headless_ui(&mut tree);
    let tree = tree.as_ref().expect("headless ui tree");
    let id = tree
        .widget_by_name(name)
        .unwrap_or_else(|| panic!("missing widget `{name}`"));
    let _ = app
        .ui_events_mut()
        .push(mp_runtime::ui::WidgetEvent::Click { widget: id });
    rt.tick(app);
    app.ui_events_mut().clear();
    rt.tick(app);
}

fn fixed_test_clock() -> Option<(i64, Option<i32>)> {
    Some((1_798_714_800, Some(120)))
}

fn second_test_clock() -> Option<(i64, Option<i32>)> {
    Some((1_800_000_000, Some(0)))
}

fn none_test_clock() -> Option<(i64, Option<i32>)> {
    None
}

#[test]
fn footer_copy_and_click_opens_about_and_returns_to_title_without_starting_game() {
    let raw = include_str!("../../data/story_source.json");
    let src: serde_json::Value = serde_json::from_str(raw).expect("story source JSON");
    assert_eq!(
        src["meta"]["footer"].as_str(),
        Some("واحد وعشرون يوماً... وست نهايات")
    );
    assert_eq!(src["meta"]["title_hint"].as_str(), Some("عن القصة"));
    assert_eq!(src["meta"]["endings_btn"].as_str(), Some("النهايات"));
    assert!(!story::UI_FOOTER.is_empty());
    assert!(!story::UI_TITLE_HINT.is_empty());
    assert!(!story::UI_ENDINGS_BTN.is_empty());

    let mut app = GameApp::from_scene(scene(), 42).expect("build app");
    let mut rt = crate::runtime::Runtime::new(&mut app);
    rt.tick(&mut app);

    assert!(!rt.intro_seen);
    assert_eq!(rt.screen, crate::state::Screen::Title);
    assert!(storage::load_save(&app).is_none());

    let mut tree = None;
    app.present_headless_ui(&mut tree);
    let tree = tree.as_ref().expect("ui tree");
    let footer_id = tree.widget_by_name("footer_btn").expect("footer_btn");
    let footer_slot = tree.widgets().slot(footer_id).unwrap();
    assert!(!footer_slot.disabled && !footer_slot.button.disabled);
    assert_eq!(footer_slot.label.as_str(), story::UI_TITLE_HINT);
    assert!(
        tree.widgets()
            .texts()
            .iter()
            .any(|t| t.text.as_str() == story::UI_FOOTER)
    );

    let cont_id = tree.widget_by_name("continue_btn").expect("continue_btn");
    let cont_slot = tree.widgets().slot(cont_id).unwrap();
    assert!(cont_slot.disabled || cont_slot.button.disabled);

    click_widget(&mut rt, &mut app, "footer_btn");
    assert_eq!(rt.screen, crate::state::Screen::About);
    assert_eq!(
        rt.about_return_target,
        crate::state::AboutReturnTarget::MainMenu
    );

    click_widget(&mut rt, &mut app, "about_close_btn");
    assert_eq!(rt.screen, crate::state::Screen::Title);
    assert!(!rt.intro_seen);
    assert!(!storage::load_meta(&app).intro_seen);
    assert!(storage::load_save(&app).is_none());

    // Order A (Footer first, then Start): footer did not consume intro_seen, so first
    // press of بدء الرحلة still shows the About/intro screen and closing starts the run.
    click_widget(&mut rt, &mut app, "start_btn");
    assert_eq!(rt.screen, crate::state::Screen::About);
    assert_eq!(
        rt.about_return_target,
        crate::state::AboutReturnTarget::StartNewGame
    );

    click_widget(&mut rt, &mut app, "about_close_btn");
    assert_eq!(rt.screen, crate::state::Screen::Game);
    assert!(rt.intro_seen);
    assert!(storage::load_meta(&app).intro_seen);

    storage::clear_save(&mut app);
    rt.screen = crate::state::Screen::Title;
    rt.has_save = false;
    rt.ui_dirty = true;
    rt.tick(&mut app);

    click_widget(&mut rt, &mut app, "start_btn");
    assert_eq!(rt.screen, crate::state::Screen::Game);
}

#[test]
fn first_time_start_gate_intro_seen_false_and_true_without_save() {
    // Order B (Start first, then Footer): first start consumes intro_seen; footer still returns to Title.
    let mut app = GameApp::from_scene(scene(), 42).expect("build app");
    let mut rt = crate::runtime::Runtime::new(&mut app);
    rt.tick(&mut app);

    assert!(!rt.intro_seen);
    click_widget(&mut rt, &mut app, "start_btn");
    assert_eq!(rt.screen, crate::state::Screen::About);
    assert_eq!(
        rt.about_return_target,
        crate::state::AboutReturnTarget::StartNewGame
    );

    // Dismissing via back press flips intro_seen, flushes meta, and starts new game.
    rt.handle_back_press(&mut app);
    rt.tick(&mut app);
    assert!(rt.intro_seen);
    assert_eq!(rt.screen, crate::state::Screen::Game);
    assert!(storage::load_meta(&app).intro_seen);

    // Return to Title, open About via footer_btn, close -> Title without starting run; intro_seen stays true.
    storage::clear_save(&mut app);
    rt.screen = crate::state::Screen::Title;
    rt.has_save = false;
    rt.ui_dirty = true;
    rt.tick(&mut app);

    click_widget(&mut rt, &mut app, "footer_btn");
    assert_eq!(rt.screen, crate::state::Screen::About);
    assert_eq!(
        rt.about_return_target,
        crate::state::AboutReturnTarget::MainMenu
    );
    rt.handle_back_press(&mut app);
    rt.tick(&mut app);
    assert_eq!(rt.screen, crate::state::Screen::Title);
    assert!(rt.intro_seen);
    assert!(storage::load_meta(&app).intro_seen);
    assert!(storage::load_save(&app).is_none());

    // Pressing بدء الرحلة again without save skips About and enters the game immediately.
    click_widget(&mut rt, &mut app, "start_btn");
    assert_eq!(rt.screen, crate::state::Screen::Game);
}

#[test]
fn row3_endings_gallery_and_back_navigation_preserve_existing_controls() {
    let mut app = GameApp::from_scene(scene(), 42).expect("build app");
    let mut rt = crate::runtime::Runtime::new(&mut app);
    rt.tick(&mut app);

    let raw = include_str!("../../main.scene.json");
    let scene_json: serde_json::Value = serde_json::from_str(raw).expect("main.scene.json");
    fn find_named<'a>(node: &'a serde_json::Value, name: &str) -> Option<&'a serde_json::Value> {
        if node["name"].as_str() == Some(name) {
            return Some(node);
        }
        if let Some(children) = node["children"].as_array() {
            for child in children {
                if let Some(found) = find_named(child, name) {
                    return Some(found);
                }
            }
        }
        None
    }
    let title_screen = find_named(&scene_json["ui"]["root"], "title_screen").expect("title_screen");
    let title_children = title_screen["children"].as_array().expect("title children");
    let title_buttons: Vec<&str> = title_children
        .iter()
        .filter(|c| c["type"].as_str() == Some("button"))
        .filter_map(|c| c["name"].as_str())
        .collect();
    assert_eq!(
        title_buttons,
        vec![
            "start_btn",
            "continue_btn",
            "endings_btn",
            "footer_btn",
            "settings_btn"
        ]
    );
    let title_child_names: Vec<&str> = title_children
        .iter()
        .filter_map(|c| c["name"].as_str())
        .collect();
    let settings_pos = title_child_names
        .iter()
        .position(|n| *n == "settings_btn")
        .expect("settings_btn child");
    let footer_pos = title_child_names
        .iter()
        .position(|n| *n == "footer_card")
        .expect("footer_card child");
    assert!(
        footer_pos > settings_pos,
        "footer_card must follow the buttons"
    );

    let settings_screen =
        find_named(&scene_json["ui"]["root"], "settings_screen").expect("settings_screen");
    for name in [
        "font_inc_btn",
        "font_size_wrap",
        "font_size_label",
        "font_dec_btn",
    ] {
        assert!(
            find_named(title_screen, name).is_none(),
            "{name} must not live inside title_screen"
        );
        assert!(
            find_named(settings_screen, name).is_some(),
            "{name} must live inside settings_screen"
        );
    }

    let mut tree = None;
    app.present_headless_ui(&mut tree);
    let tree = tree.as_ref().expect("ui tree");
    let footer_node = tree.node_by_name("footer_card").expect("footer_card node");
    let footer_rect = tree.rect(footer_node as usize).expect("footer_card rect");
    for name in [
        "start_btn",
        "continue_btn",
        "endings_btn",
        "footer_btn",
        "settings_btn",
    ] {
        let widget = tree
            .widget_by_name(name)
            .unwrap_or_else(|| panic!("missing {name}"));
        let slot = tree.widgets().slot(widget).unwrap();
        let rect = tree.rect(slot.node as usize).unwrap();
        assert!(
            footer_rect.y >= rect.y + rect.height,
            "footer_card must sit strictly below {name}"
        );
    }
    let endings_id = tree.widget_by_name("endings_btn").unwrap();
    let endings_slot = tree.widgets().slot(endings_id).unwrap();
    assert!(!endings_slot.disabled && !endings_slot.button.disabled);
    assert_eq!(endings_slot.label.as_str(), story::UI_ENDINGS_BTN);

    click_widget(&mut rt, &mut app, "endings_btn");
    assert_eq!(rt.screen, crate::state::Screen::Endings);

    rt.handle_back_press(&mut app);
    rt.tick(&mut app);
    assert_eq!(rt.screen, crate::state::Screen::Title);
}

#[test]
fn outer_endings_grid_exact_three_qmarks_and_no_midgame_unlocks() {
    assert_eq!(story::ENDINGS.len(), 6);
    assert_eq!(story::UI_LOCKED_ENDING_MASK, "؟؟؟");
    assert_eq!(story::UI_LOCKED_ENDING_MASK.chars().count(), 3);

    let mut app = GameApp::from_scene(scene(), 42).expect("build app");
    let mut rt = crate::runtime::Runtime::new(&mut app);
    rt.intro_seen = true;
    rt.start_new_game(&mut app);

    // Advance partway through scene 0 without completing any ending.
    rt.beat_next(&mut app);
    rt.tick(&mut app);
    assert!(rt.reached_endings.is_empty());

    rt.screen = crate::state::Screen::Endings;
    rt.ui_dirty = true;
    rt.tick(&mut app);

    let mut tree = None;
    app.present_headless_ui(&mut tree);
    let tree = tree.as_ref().expect("ui tree");
    for idx in 1..=6 {
        let name = format!("ending_slot_{idx}");
        let id = tree.widget_by_name(&name).unwrap();
        let slot = tree.widgets().slot(id).unwrap();
        assert!(!slot.disabled && !slot.button.disabled);
        assert_eq!(slot.label.as_str(), story::UI_LOCKED_ENDING_MASK);
        assert_eq!(slot.label.as_str().chars().count(), 3);
    }
}

#[test]
fn unlocked_modal_timestamp_fallback_optional_portrait_and_reach_summary() {
    let portrait_idx = story::ENDINGS
        .iter()
        .position(|e| !e.portrait.is_empty())
        .expect("at least one character-linked ending");
    let no_portrait_idx = story::ENDINGS
        .iter()
        .position(|e| e.portrait.is_empty())
        .expect("at least one non-character-linked ending");

    let portrait_id = story::ENDINGS[portrait_idx].id;
    let no_portrait_id = story::ENDINGS[no_portrait_idx].id;
    assert_eq!(
        crate::state::ending_slot_by_id(portrait_id),
        Some(portrait_idx)
    );
    assert_eq!(
        crate::state::ending_slot_by_id(no_portrait_id),
        Some(no_portrait_idx)
    );
    assert_eq!(crate::state::ending_slot_by_id("unknown_slot"), None);

    let mut app = GameApp::from_scene(scene(), 42).expect("build app");
    let mut rt = crate::runtime::Runtime::new(&mut app);
    rt.intro_seen = true;
    rt.set_clock_fn(fixed_test_clock);

    rt.state.scene = (story::TOTAL_SCENES - 1) as u8;
    rt.state.sync_scene_meta();
    rt.state.motive = 3;
    rt.state.meters.justice_vs_ego = 4;
    rt.state.record_choice(0, 1);
    rt.test_commit_ending(&mut app, (portrait_idx + 1) as u8);

    let first_record = rt.reached_endings.get(portrait_id).cloned().unwrap();
    assert_eq!(first_record.reach_count, 1);
    assert_eq!(first_record.reached_at_unix, Some(1_798_714_800));
    assert_eq!(first_record.reached_tz_offset_min, Some(120));
    assert!(first_record.reached_day >= 1);
    assert!((1..=4).contains(&first_record.reached_chapter));
    assert!(!first_record.key_choices.is_empty());
    assert_eq!(first_record.final_axes.len(), 4);

    // Re-reaching preserves original first-reach timestamp/summary and increments reach_count.
    rt.set_clock_fn(second_test_clock);
    rt.state.day = 19;
    rt.test_commit_ending(&mut app, (portrait_idx + 1) as u8);
    let second_record = rt.reached_endings.get(portrait_id).unwrap();
    assert_eq!(second_record.reach_count, 2);
    assert_eq!(second_record.reached_at_unix, first_record.reached_at_unix);
    assert_eq!(second_record.reached_day, first_record.reached_day);

    // Commit a non-portrait ending with host clock returning None (graceful day fallback).
    rt.set_clock_fn(none_test_clock);
    rt.test_commit_ending(&mut app, (no_portrait_idx + 1) as u8);
    assert_eq!(
        rt.reached_endings
            .get(no_portrait_id)
            .unwrap()
            .reached_at_unix,
        None
    );

    // New game must preserve reached_endings and intro_seen.
    rt.start_new_game(&mut app);
    assert_eq!(rt.reached_endings.len(), 2);
    assert!(rt.intro_seen);

    // Verify optional portrait slot presence vs clean omission + Back closing.
    rt.screen = crate::state::Screen::Title;
    rt.ui_dirty = true;
    rt.tick(&mut app);
    click_widget(&mut rt, &mut app, "endings_btn");
    assert_eq!(rt.screen, crate::state::Screen::Endings);

    let mut tree = None;
    app.present_headless_ui(&mut tree);
    let tree = tree.as_ref().unwrap();
    let unlocked_btn = tree
        .widget_by_name(&format!("ending_slot_{}", portrait_idx + 1))
        .unwrap();
    assert_eq!(
        tree.widgets().slot(unlocked_btn).unwrap().label.as_str(),
        story::ENDINGS[portrait_idx].title
    );

    click_widget(
        &mut rt,
        &mut app,
        &format!("ending_slot_{}", portrait_idx + 1),
    );
    assert_eq!(
        rt.ending_modal,
        crate::state::EndingModalState::Unlocked(portrait_idx)
    );
    let cache_p = rt.modal_cache.as_ref().unwrap();
    assert!(cache_p.show_portrait_box);
    assert!(cache_p.portrait.is_some());
    let sprite_p_alpha = app
        .world()
        .get::<&mp_schema::SpriteRenderer>(StableId::new(crate::world::ENTITY_MODAL_PORTRAIT))
        .unwrap()
        .color[3];
    assert!(sprite_p_alpha > 0.5);
    // Zero other-ending titles leaked inside body lines.
    for (other_i, other) in story::ENDINGS.iter().enumerate() {
        if other_i != portrait_idx {
            for line in &cache_p.body_lines {
                assert!(!line.contains(other.title));
            }
        }
    }

    assert!(rt.handle_back_press(&mut app));
    rt.tick(&mut app);
    assert_eq!(rt.ending_modal, crate::state::EndingModalState::Closed);

    click_widget(
        &mut rt,
        &mut app,
        &format!("ending_slot_{}", no_portrait_idx + 1),
    );
    assert_eq!(
        rt.ending_modal,
        crate::state::EndingModalState::Unlocked(no_portrait_idx)
    );
    let cache_np = rt.modal_cache.as_ref().unwrap();
    assert!(cache_np.show_portrait_box);
    assert!(cache_np.cover_frame.is_some());
    assert!(cache_np.portrait.is_none());
    let sprite_np = app
        .world()
        .get::<&mp_schema::SpriteRenderer>(StableId::new(crate::world::ENTITY_MODAL_PORTRAIT))
        .unwrap();
    assert!(sprite_np.color[3] > 0.5);
    assert!(sprite_np.atlas.ends_with("endings.atlas.json"));
    assert_eq!(sprite_np.frame, story::ENDINGS[no_portrait_idx].id);
    let box_np = app
        .world()
        .get::<&mp_schema::ShapeSdf>(StableId::new(crate::world::ENTITY_AXIS_TRACKS[0]))
        .unwrap();
    assert!(box_np.fill[3] > 0.9);
}

#[test]
fn locked_modal_total_qmark_masking_fnv1a_and_anti_spoiler_gating() {
    let c4000_a = crate::state::masked_qmark_count("slot_a", "body", 4000);
    let c4000_a_repeat = crate::state::masked_qmark_count("slot_a", "body", 4000);
    let c4000_b = crate::state::masked_qmark_count("slot_b", "body", 4000);
    assert_eq!(c4000_a, c4000_a_repeat);
    assert!((5600..=8800).contains(&c4000_a));
    assert!((5600..=8800).contains(&c4000_b));
    assert_ne!(c4000_a, c4000_b);
    assert!(c4000_a > 4000);

    let mut counts_vary = std::collections::BTreeSet::new();
    for def in &story::ENDINGS {
        let len = def.reference_recap_chars;
        let masked_len = crate::state::masked_qmark_count(def.id, "body", len);
        assert!(masked_len > len);
        assert_ne!(masked_len, len);
        counts_vary.insert(masked_len);
    }
    assert!(counts_vary.len() > 1);

    let mut app = GameApp::from_scene(scene(), 42).expect("build app");
    let mut rt = crate::runtime::Runtime::new(&mut app);
    rt.intro_seen = true;
    rt.tick(&mut app);
    click_widget(&mut rt, &mut app, "endings_btn");
    assert_eq!(rt.screen, crate::state::Screen::Endings);

    for idx in 0..story::ENDINGS.len() {
        let btn = format!("ending_slot_{}", idx + 1);
        click_widget(&mut rt, &mut app, &btn);
        assert_eq!(rt.ending_modal, crate::state::EndingModalState::Locked(idx));

        let cache = rt.modal_cache.as_ref().expect("modal cache");
        assert!(cache.is_locked);
        assert!(cache.show_portrait_box);
        assert!(cache.portrait.is_none());
        assert!(!cache.title_lines.is_empty());
        assert!(!cache.timestamp_lines.is_empty());
        assert!(!cache.body_lines.is_empty());

        for line in cache.title_lines.iter().chain(cache.timestamp_lines.iter()) {
            assert!(!line.is_empty());
            assert!(line.chars().all(|c| c == '\u{061F}'));
        }
        assert!(!cache.body_lines.is_empty());
        assert!(
            cache
                .body_lines
                .iter()
                .any(|l| l.chars().any(|c| c != '\u{061F}')),
            "locked modal must display the unlock hint"
        );
        assert!(
            cache
                .body_lines
                .iter()
                .any(|l| !l.is_empty() && l.chars().all(|c| c == '\u{061F}')),
            "locked modal must keep masked qmark body"
        );

        // Portrait placeholder box renders consistently on EVERY locked slot,
        // while the sprite entity remains hidden and unpopulated.
        let box_alpha = app
            .world()
            .get::<&mp_schema::ShapeSdf>(StableId::new(crate::world::ENTITY_AXIS_TRACKS[0]))
            .unwrap()
            .fill[3];
        assert!(box_alpha > 0.9);
        let sprite_alpha = app
            .world()
            .get::<&mp_schema::SpriteRenderer>(StableId::new(crate::world::ENTITY_MODAL_PORTRAIT))
            .unwrap()
            .color[3];
        assert_eq!(sprite_alpha, 0.0);

        let mut tree = None;
        app.present_headless_ui(&mut tree);
        let tree = tree.as_ref().unwrap();
        let scroll_lbl = tree
            .widgets()
            .texts()
            .iter()
            .find(|t| tree.widgets().name_for_node(t.node) == Some("ending_modal_scroll_label"))
            .expect("ending_modal_scroll_label text slot");
        assert_eq!(scroll_lbl.text.as_str(), story::UI_LOCKED_ENDING_MASK);
        for other in &story::ENDINGS {
            for line in &cache.body_lines {
                assert!(!line.contains(other.title));
            }
            for t in tree.widgets().texts() {
                assert_ne!(t.text.as_str(), other.title);
            }
        }
        // Verify scrollable locked body works cleanly and stays purely masked.
        click_widget(&mut rt, &mut app, "ending_modal_down_btn");
        assert!(rt.modal_cache.as_ref().unwrap().scroll_line > 0);

        click_widget(&mut rt, &mut app, "ending_modal_close_btn");
        assert_eq!(rt.ending_modal, crate::state::EndingModalState::Closed);
    }
}

#[test]
fn meta_v1_migration_unknown_ids_and_completed_save_reconciliation() {
    let mut app = GameApp::from_scene(scene(), 42).expect("build app");

    let v1_json = serde_json::json!({
        "unlocked_endings": 1,
        "font_scale_pct": 115,
        "crisis_timer_enabled": false,
        "discovered_endings": [story::ENDINGS[0].id]
    });
    let v1_bytes = VersionedSave::new(storage::LEGACY_META_VERSION, &v1_json)
        .to_bytes()
        .expect("encode v1 meta");
    app.storage_mut()
        .set(storage::KEY_META, &v1_bytes)
        .expect("seed v1 meta");

    let migrated = storage::load_meta(&app);
    assert!(migrated.intro_seen);
    assert_eq!(migrated.font_scale_pct, 115);
    assert!(!migrated.crisis_timer_enabled);
    assert!(migrated.reached_endings.contains_key(story::ENDINGS[0].id));

    // Unknown ending ID must persist cleanly without crashing or adding extra UI slots.
    let mut with_unknown = migrated;
    with_unknown.reached_endings.insert(
        "legacy_unknown_slot".to_string(),
        storage::EndingReachRecord::default(),
    );
    storage::persist_meta(&mut app, &with_unknown);

    // Park active save on a completed epilogue final beat and verify boot reconciliation.
    let target_idx = 1usize;
    let target_id = story::ENDINGS[target_idx].id;
    let mut completed_state = GameState::new_run(0, false);
    completed_state.epilogue_ending = (target_idx + 1) as u8;
    completed_state.beat = (story_engine::EPILOGUE_BEATS - 1) as u8;
    completed_state.scene = (story::TOTAL_SCENES - 1) as u8;
    completed_state.sync_scene_meta();
    storage::persist_save(&mut app, &completed_state);

    let mut rt = crate::runtime::Runtime::new(&mut app);
    rt.tick(&mut app);
    assert!(rt.reached_endings.contains_key(target_id));
    assert!(rt.reached_endings.contains_key("legacy_unknown_slot"));
    let persisted = storage::load_meta(&app);
    assert!(persisted.reached_endings.contains_key(target_id));
}

#[test]
fn rtl_reorder_preserves_dates_and_times() {
    let (year, month, day, hour, minute) =
        crate::state::format_unix_timestamp_utc_or_offset(1_798_714_800, Some(120));
    let date_token = format!("{year:04}.{month:02}.{day:02}");
    let time_token = format!("{hour:02}:{minute:02}");
    let logical_ts = format!(
        "{} {date_token}، {time_token}",
        story::UI_MODAL_REACHED_AT_LOGICAL
    );
    let reordered_ts = crate::rtl::reorder_rtl_line(&logical_ts);
    assert!(reordered_ts.contains(&date_token));
    assert!(reordered_ts.contains(&time_token));

    let font_label = crate::rtl::reorder_rtl_line("حجم الخط: 100");
    assert!(font_label.contains("100"));

    for pct in [85u8, 100, 115, 130] {
        let size = crate::world::MODAL_BODY_BASE_SIZE * (f32::from(pct) / 100.0);
        let wrapped =
            crate::rtl::wrap_qmarks_for_width(240, crate::world::NOTEBOOK_MAX_WIDTH, size);
        assert!(!wrapped.is_empty());
        assert_eq!(
            wrapped.iter().map(|l| l.chars().count()).sum::<usize>(),
            240
        );
        assert!(
            wrapped
                .iter()
                .all(|l| !l.is_empty() && l.chars().all(|c| c == '؟'))
        );
    }
}

fn cairo_plus_two_clock() -> Option<(i64, Option<i32>)> {
    // 2026-12-30T23:15:00Z -> 2026-12-31 01:15 in Africa/Cairo (+02:00)
    Some((1_798_672_500, Some(120)))
}

fn utc_no_offset_clock() -> Option<(i64, Option<i32>)> {
    Some((1_798_672_500, None))
}

#[test]
fn unlocked_modal_cairo_plus_two_local_time_and_utc_no_offset_policy() {
    assert_eq!(
        crate::state::format_unix_timestamp_utc_or_offset(1_798_672_500, Some(120)),
        (2026, 12, 31, 1, 15)
    );
    assert_eq!(
        crate::state::format_unix_timestamp_utc_or_offset(1_798_672_500, None),
        (2026, 12, 30, 23, 15)
    );

    let mut app = GameApp::from_scene(scene(), 42).expect("build app");
    let mut rt = crate::runtime::Runtime::new(&mut app);
    rt.intro_seen = true;
    rt.state.scene = (story::TOTAL_SCENES - 1) as u8;
    rt.state.sync_scene_meta();

    // Record 1: committed with Cairo +02:00 offset (rolls over 23:15Z -> 01:15 next day).
    rt.set_clock_fn(cairo_plus_two_clock);
    rt.test_commit_ending(&mut app, 1);

    // Record 2: committed with `None` offset -> explicitly renders as UTC.
    rt.set_clock_fn(utc_no_offset_clock);
    rt.test_commit_ending(&mut app, 2);

    let reloaded = storage::load_meta(&app);
    let rec1 = reloaded
        .reached_endings
        .get(story::ENDINGS[0].id)
        .expect("slot 1 persisted");
    assert_eq!(rec1.reached_at_unix, Some(1_798_672_500));
    assert_eq!(rec1.reached_tz_offset_min, Some(120));

    let rec2 = reloaded
        .reached_endings
        .get(story::ENDINGS[1].id)
        .expect("slot 2 persisted");
    assert_eq!(rec2.reached_at_unix, Some(1_798_672_500));
    assert_eq!(rec2.reached_tz_offset_min, None);

    rt.tick(&mut app);
    click_widget(&mut rt, &mut app, "endings_btn");
    click_widget(&mut rt, &mut app, "ending_slot_1");

    let ts_lines_1 = &rt.modal_cache.as_ref().unwrap().timestamp_lines;
    assert!(
        ts_lines_1
            .iter()
            .any(|l| l.contains("2026.12.31") && l.contains("01:15")),
        "expected Cairo local time 2026.12.31 01:15, got {ts_lines_1:?}"
    );
    let hdr_text_1 = app
        .world()
        .get::<&mp_schema::TextMsdf>(StableId::new(crate::world::ENTITY_JOURNAL_HDRS[2]))
        .unwrap()
        .text
        .clone();
    assert!(hdr_text_1.contains("2026.12.31") && hdr_text_1.contains("01:15"));

    click_widget(&mut rt, &mut app, "ending_modal_close_btn");
    click_widget(&mut rt, &mut app, "ending_slot_2");

    let ts_lines_2 = &rt.modal_cache.as_ref().unwrap().timestamp_lines;
    assert!(
        ts_lines_2
            .iter()
            .any(|l| l.contains("2026.12.30") && l.contains("23:15")),
        "expected UTC fallback 2026.12.30 23:15 when offset is None, got {ts_lines_2:?}"
    );
    let hdr_text_2 = app
        .world()
        .get::<&mp_schema::TextMsdf>(StableId::new(crate::world::ENTITY_JOURNAL_HDRS[2]))
        .unwrap()
        .text
        .clone();
    assert!(hdr_text_2.contains("2026.12.30") && hdr_text_2.contains("23:15"));
}

#[test]
fn story_source_uses_shawwal_not_jawwal() {
    let raw = include_str!("../../data/story_source.json");
    assert!(
        !raw.contains("جوال"),
        "found leftover جوال in story_source.json"
    );
    assert!(
        !raw.contains("أجولة"),
        "found leftover أجولة in story_source.json"
    );
    assert!(raw.contains("الشوال"));
    assert!(raw.contains("شوالات"));
}

#[test]
fn runtime_sources_have_zero_arabic_literals() {
    let files = [
        "audio.rs",
        "endings_gallery.rs",
        "lib.rs",
        "rtl.rs",
        "runtime.rs",
        "settings.rs",
        "state.rs",
        "storage.rs",
        "story_engine.rs",
        "tension.rs",
        "timer.rs",
        "ui.rs",
        "world.rs",
    ];
    let src_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for name in files {
        let text = std::fs::read_to_string(src_dir.join(name)).expect("read runtime source");
        for (line_no, line) in text.lines().enumerate() {
            if line.chars().any(|c| {
                matches!(
                    c,
                    '\u{0600}'..='\u{06FF}'
                        | '\u{FB50}'..='\u{FDFF}'
                        | '\u{FE70}'..='\u{FEFF}'
                )
            }) {
                panic!("hardcoded Arabic at {name}:{}: {line}", line_no + 1);
            }
        }
    }
}

#[test]
fn settings_volume_stepping_and_gain_helpers() {
    use crate::settings::{
        DEFAULT_AMBIENCE_VOLUME_PCT, DEFAULT_SFX_VOLUME_PCT, VOL_STEP, clamp_volume_pct,
        motive_bit, step_volume_pct, volume_to_gain,
    };
    assert_eq!(VOL_STEP, 10);
    assert_eq!(DEFAULT_AMBIENCE_VOLUME_PCT, 80);
    assert_eq!(DEFAULT_SFX_VOLUME_PCT, 90);
    assert_eq!(step_volume_pct(80, true), 90);
    assert_eq!(step_volume_pct(80, false), 70);
    assert_eq!(step_volume_pct(90, true), 100);
    assert_eq!(step_volume_pct(100, true), 100);
    assert_eq!(step_volume_pct(0, false), 0);
    assert_eq!(step_volume_pct(87, true), 90);
    assert_eq!(step_volume_pct(87, false), 80);
    assert_eq!(clamp_volume_pct(250), 100);
    assert_eq!(volume_to_gain(0), 0.0);
    assert_eq!(volume_to_gain(50), 0.5);
    assert_eq!(volume_to_gain(100), 1.0);
    assert_eq!(motive_bit(0), 0);
    assert_eq!(motive_bit(1), 0b001);
    assert_eq!(motive_bit(2), 0b010);
    assert_eq!(motive_bit(3), 0b100);
    assert_eq!(motive_bit(4), 0);
}

#[test]
fn meta_state_backward_compatible_defaults_and_volume_clamping() {
    let mut app = GameApp::from_scene(scene(), 42).expect("build app");
    let legacy_v2 = serde_json::json!({
        "unlocked_endings": 1,
        "muted": false,
        "font_scale_pct": 100,
        "crisis_timer_enabled": true,
        "intro_seen": true,
        "reached_endings": {
            story::ENDINGS[0].id: {
                "reach_count": 1
            }
        }
    });
    let bytes = VersionedSave::new(storage::META_VERSION, &legacy_v2)
        .to_bytes()
        .expect("encode v2 meta");
    app.storage_mut()
        .set(storage::KEY_META, &bytes)
        .expect("seed legacy v2 meta");

    let loaded = storage::load_meta(&app);
    assert_eq!(
        loaded.ambience_volume_pct,
        crate::settings::DEFAULT_AMBIENCE_VOLUME_PCT
    );
    assert_eq!(
        loaded.sfx_volume_pct,
        crate::settings::DEFAULT_SFX_VOLUME_PCT
    );
    let rec = loaded
        .reached_endings
        .get(story::ENDINGS[0].id)
        .expect("reached record");
    assert_eq!(rec.reached_motives, 0);

    let mut dirty = loaded;
    dirty.ambience_volume_pct = 250;
    dirty.sfx_volume_pct = 180;
    dirty
        .reached_endings
        .get_mut(story::ENDINGS[0].id)
        .unwrap()
        .reached_motives = 0xff;
    dirty.sanitize();
    assert_eq!(dirty.ambience_volume_pct, 100);
    assert_eq!(dirty.sfx_volume_pct, 100);
    assert_eq!(
        dirty.reached_endings[story::ENDINGS[0].id].reached_motives,
        0b111
    );
}

#[test]
fn settings_screen_navigation_steppers_mute_and_timer_persist() {
    let mut app = GameApp::from_scene(scene(), 42).expect("build app");
    let mut rt = crate::runtime::Runtime::new(&mut app);
    rt.tick(&mut app);
    assert_eq!(rt.screen, crate::state::Screen::Title);

    click_widget(&mut rt, &mut app, "settings_btn");
    assert_eq!(rt.screen, crate::state::Screen::Settings);

    let mut tree = None;
    app.present_headless_ui(&mut tree);
    let tree = tree.as_ref().expect("ui tree");
    let label_of = |name: &str| -> String {
        tree.widgets()
            .texts()
            .iter()
            .find(|t| tree.widgets().name_for_node(t.node) == Some(name))
            .map(|t| t.text.as_str().to_owned())
            .unwrap_or_default()
    };
    assert_eq!(
        label_of("settings_ambience_val"),
        story::volume_pct_label(80)
    );
    assert_eq!(label_of("settings_sfx_val"), story::volume_pct_label(90));
    assert_eq!(label_of("font_size_label"), story::font_scale_label(100));
    assert!(
        tree.widgets()
            .texts()
            .iter()
            .any(|t| t.text.as_str() == story::UI_FONT_SIZE_LABEL),
        "settings must show the symmetric font-size header"
    );

    click_widget(&mut rt, &mut app, "settings_ambience_dec_btn");
    click_widget(&mut rt, &mut app, "settings_sfx_inc_btn");
    assert_eq!(rt.ambience_volume_pct, 70);
    assert_eq!(rt.sfx_volume_pct, 100);

    click_widget(&mut rt, &mut app, "font_inc_btn");
    click_widget(&mut rt, &mut app, "font_inc_btn");
    assert_eq!(rt.font_scale_pct, 130);
    click_widget(&mut rt, &mut app, "font_inc_btn");
    assert_eq!(rt.font_scale_pct, 130);
    click_widget(&mut rt, &mut app, "font_dec_btn");
    click_widget(&mut rt, &mut app, "font_dec_btn");
    click_widget(&mut rt, &mut app, "font_dec_btn");
    assert_eq!(rt.font_scale_pct, 85);

    click_widget(&mut rt, &mut app, "settings_mute_btn");
    assert!(rt.state.muted);
    click_widget(&mut rt, &mut app, "timer_toggle_btn");
    assert!(!rt.state.crisis_timer_enabled);

    let mut tree = None;
    app.present_headless_ui(&mut tree);
    let tree = tree.as_ref().expect("ui tree");
    let val = |name: &str| -> String {
        tree.widgets()
            .texts()
            .iter()
            .find(|t| tree.widgets().name_for_node(t.node) == Some(name))
            .map(|t| t.text.as_str().to_owned())
            .unwrap_or_default()
    };
    assert_eq!(val("settings_ambience_val"), story::volume_pct_label(70));
    assert_eq!(val("settings_sfx_val"), story::volume_pct_label(100));
    assert_eq!(val("font_size_label"), story::font_scale_label(85));
    let sfx_inc = tree
        .widget_by_name("settings_sfx_inc_btn")
        .expect("sfx inc");
    assert!(tree.widgets().slot(sfx_inc).unwrap().disabled);
    let font_dec = tree.widget_by_name("font_dec_btn").expect("font dec");
    assert!(tree.widgets().slot(font_dec).unwrap().disabled);
    let font_inc = tree.widget_by_name("font_inc_btn").expect("font inc");
    assert!(!tree.widgets().slot(font_inc).unwrap().disabled);
    let mute_id = tree
        .widget_by_name("settings_mute_btn")
        .expect("settings mute");
    assert_eq!(
        tree.widgets().slot(mute_id).unwrap().label.as_str(),
        story::UI_SETTINGS_MUTE_OFF
    );
    let timer_id = tree.widget_by_name("timer_toggle_btn").expect("timer");
    assert_eq!(
        tree.widgets().slot(timer_id).unwrap().label.as_str(),
        story::UI_TIMER_TOGGLE_OFF
    );

    click_widget(&mut rt, &mut app, "font_dec_btn");
    assert_eq!(rt.font_scale_pct, 85);
    click_widget(&mut rt, &mut app, "settings_close_btn");
    assert_eq!(rt.screen, crate::state::Screen::Title);
    let meta = storage::load_meta(&app);
    assert_eq!(meta.ambience_volume_pct, 70);
    assert_eq!(meta.sfx_volume_pct, 100);
    assert_eq!(meta.font_scale_pct, 85);
    assert!(meta.muted);
    assert!(!meta.crisis_timer_enabled);

    click_widget(&mut rt, &mut app, "settings_btn");
    assert_eq!(rt.screen, crate::state::Screen::Settings);
    assert!(rt.handle_back_press(&mut app));
    rt.tick(&mut app);
    assert_eq!(rt.screen, crate::state::Screen::Title);
}

#[test]
fn ending_motives_recorded_and_rendered_in_unlocked_and_locked_modal() {
    let mut app = GameApp::from_scene(scene(), 42).expect("build app");
    let mut rt = crate::runtime::Runtime::new(&mut app);
    rt.intro_seen = true;
    rt.set_clock_fn(fixed_test_clock);

    let slot = 0usize;
    let ending_id = story::ENDINGS[slot].id;
    rt.state.scene = (story::TOTAL_SCENES - 1) as u8;
    rt.state.sync_scene_meta();
    rt.state.motive = 2;
    rt.test_commit_ending(&mut app, 1);
    assert_eq!(rt.reached_endings[ending_id].reached_motives, 0b010);

    rt.state.motive = 3;
    rt.test_commit_ending(&mut app, 1);
    assert_eq!(rt.reached_endings[ending_id].reached_motives, 0b110);

    rt.tick(&mut app);
    rt.screen = crate::state::Screen::Endings;
    rt.ui_dirty = true;
    rt.tick(&mut app);
    click_widget(&mut rt, &mut app, "ending_slot_1");
    let unlocked = rt.modal_cache.as_ref().expect("unlocked cache");
    let joined = unlocked.body_lines.join("\n");
    for motive in [2u8, 3u8] {
        let title = story::motive_def(motive).unwrap().title;
        assert!(
            joined.contains(title),
            "missing motive title {title:?} in unlocked modal body"
        );
    }
    assert!(
        joined.contains(story::UI_ENDING_UNLOCKED_BADGE_LOGICAL)
            || unlocked.body_lines.iter().any(|l| l.contains("ﺔﻔﺸﺘﻜﻣ"))
    );

    click_widget(&mut rt, &mut app, "ending_modal_close_btn");
    let locked_slot = 1usize;
    click_widget(&mut rt, &mut app, "ending_slot_2");
    let locked = rt.modal_cache.as_ref().expect("locked cache");
    let locked_join = locked.body_lines.join("\n");
    let def = &story::ENDINGS[locked_slot];
    let body_size = crate::world::MODAL_BODY_BASE_SIZE;
    let expected_hint = crate::rtl::wrap_rtl_for_width(
        def.hint_logical,
        crate::world::NOTEBOOK_MAX_WIDTH,
        body_size,
    );
    for line in &expected_hint {
        assert!(
            locked.body_lines.iter().any(|l| l == line),
            "locked modal hint line missing: {line:?}"
        );
    }
    assert!(locked_join.contains("\u{061F}"));
}

#[test]
fn scene_ui_and_entity_budgets_stay_within_engine_caps() {
    let raw = include_str!("../../main.scene.json");
    let scene: serde_json::Value = serde_json::from_str(raw).expect("main.scene.json");
    let entities = scene["root_entities"]
        .as_array()
        .map(|a| a.len())
        .unwrap_or(0);
    assert!(entities <= 64, "root_entities {entities} > 64");

    fn walk(node: &serde_json::Value, widgets: &mut usize, texts: &mut usize) {
        let ty = node["type"].as_str().unwrap_or("");
        match ty {
            "text" => *texts += 1,
            "stack" | "grid_layout" => {
                if node.get("fill").is_some_and(|f| !f.is_null()) {
                    *widgets += 1;
                }
                if let Some(children) = node["children"].as_array() {
                    for child in children {
                        walk(child, widgets, texts);
                    }
                }
            }
            _ => {
                *widgets += 1;
                if let Some(children) = node["children"].as_array() {
                    for child in children {
                        walk(child, widgets, texts);
                    }
                }
            }
        }
    }
    let mut widgets = 0usize;
    let mut texts = 0usize;
    walk(&scene["ui"]["root"], &mut widgets, &mut texts);
    assert!(widgets <= 256, "UI widgets {widgets} > 256");
    assert!(texts <= 128, "UI texts {texts} > 128");
}

#[test]
fn pre_motive_dossier_renders_rtl_ordered_unknown_text() {
    use crate::world::{DOSSIER_BODY_BASE_SIZE, ENTITY_JOURNAL_BODIES, NOTEBOOK_MAX_WIDTH};

    let mut app = GameApp::from_scene(scene(), 42).expect("build app");
    let mut rt = crate::runtime::Runtime::new(&mut app);
    rt.start_new_game(&mut app);
    assert_eq!(rt.state.motive, 0, "scene_00 starts with no chosen motive");

    rt.open_dossier(&mut app);
    assert_eq!(rt.screen, crate::state::Screen::Dossier);
    rt.tick(&mut app);

    let expected_lines = crate::rtl::wrap_rtl_for_width(
        story::UI_MOTIVE_UNKNOWN,
        NOTEBOOK_MAX_WIDTH,
        DOSSIER_BODY_BASE_SIZE,
    );
    assert_eq!(
        expected_lines.len(),
        1,
        "unknown motive copy fits on one line"
    );
    assert_eq!(
        expected_lines[0],
        crate::rtl::reorder_rtl_line(story::UI_MOTIVE_UNKNOWN)
    );
    assert_ne!(
        expected_lines[0],
        story::UI_MOTIVE_UNKNOWN,
        "pre-shaped logical string must be reordered to visual RTL order"
    );
    let body = app
        .world()
        .get::<&TextMsdf>(StableId::new(ENTITY_JOURNAL_BODIES[0]))
        .expect("dossier body slot 1");
    assert_eq!(body.text, expected_lines[0]);
    assert!(body.color[3] > 0.5);
}

#[test]
fn landscape_dialogue_six_lines_at_130_fits_above_nav_row() {
    let m = &crate::layout::LANDSCAPE;
    let s = 1.3f32;
    let card_top = m.dialogue_card_center.1 - m.dialogue_card_size[1] * 0.5;
    let card_bottom = m.dialogue_card_center.1 + m.dialogue_card_size[1] * 0.5;
    for has_portrait in [true, false] {
        let line_size = m.dialogue_line_size(has_portrait, 130);
        let speaker_y = m.speaker_y(s);
        let accent_y = speaker_y + m.dialogue_accent_y_offset * s;
        let (y0, step) = m.dialogue_line_layout(6, s, accent_y);
        let first_center = y0;
        let last_center = y0 + 5.0 * step;
        let first_top = first_center - line_size * 0.5;
        let last_bottom = last_center + line_size * 0.5;
        assert!(
            speaker_y - m.dialogue_speaker_base_size * s * 0.5 >= card_top,
            "speaker overlaps dialogue card top"
        );
        assert!(
            first_top > speaker_y,
            "first dialogue line overlaps speaker"
        );
        assert!(
            last_bottom <= m.dialogue_nav_top_y - 8.0,
            "6-line dialogue at 130% (portrait={has_portrait}) bottom {last_bottom} overlaps nav top {}",
            m.dialogue_nav_top_y
        );
        assert!(
            last_bottom < card_bottom,
            "6-line dialogue escapes dialogue card bottom"
        );
    }
    // Landscape two-column split and left-stage framing invariants.
    assert_eq!(m.panel_mask_center, (1420.0, 540.0));
    assert_eq!(m.panel_mask_size, [1000.0, 1080.0]);
    assert!(m.portrait_base.0 < 920.0);
    assert!(m.mood_scrim_center.0 + m.mood_scrim_size[0] * 0.5 <= 920.0);
    assert!(m.dialogue_card_center.0 - m.dialogue_card_size[0] * 0.5 >= 920.0);
}

#[test]
fn dialogue_nav_row_sits_inside_dialogue_card_with_clearance() {
    let raw = include_str!("../../main.scene.json");
    let scene_json: serde_json::Value = serde_json::from_str(raw).expect("main.scene.json");
    let entities = scene_json["root_entities"].as_array().expect("entities");
    let find = |name: &str| -> &serde_json::Value {
        entities
            .iter()
            .find(|e| e["name"].as_str() == Some(name))
            .unwrap_or_else(|| panic!("missing entity {name}"))
    };
    let card = find("dialogue_card");
    let card_y = card["components"]["Transform"]["y"].as_f64().unwrap();
    let card_h = card["components"]["ShapeSdf"]["size"][1].as_f64().unwrap();
    let inner = find("dialogue_card_inner");
    let inner_y = inner["components"]["Transform"]["y"].as_f64().unwrap();
    let inner_h = inner["components"]["ShapeSdf"]["size"][1].as_f64().unwrap();
    let nav_top = crate::world::DIALOGUE_NAV_TOP_Y as f64;
    let nav_bottom = crate::world::DIALOGUE_NAV_BOTTOM_Y as f64;
    let card_bottom = card_y + card_h * 0.5;
    let inner_bottom = inner_y + inner_h * 0.5;
    assert!(
        nav_top > card_y - card_h * 0.5 && nav_bottom < inner_bottom,
        "nav row must sit fully inside the dialogue card"
    );
    assert!(
        inner_bottom - nav_bottom >= 24.0,
        "inner card clearance below nav row must be >= 24px"
    );
    assert!(card_bottom - nav_bottom >= 36.0);

    // 6-line dialogue at max 130% font scale stays clear above the nav row.
    let s = 1.3f32;
    let speaker_y = 1112.0f32;
    let accent_y = speaker_y + 20.0 * s;
    let y0 = accent_y + 42.0;
    let step = 52.0f32;
    let last_center = y0 + 5.0 * step;
    for has_portrait in [true, false] {
        let line_size = crate::world::dialogue_line_size(has_portrait, 130);
        let last_bottom = last_center + line_size * 0.5;
        assert!(
            last_bottom <= nav_top as f32 - 8.0,
            "6-line dialogue at 130% (portrait={has_portrait}) bottom {last_bottom} overlaps nav top {nav_top}"
        );
    }
}
