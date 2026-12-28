#!/usr/bin/env python3
"""Generate deterministic full-playthrough replay fixtures for all 6 endings.

Each fixture taps the visible choice slots and the advance area at exact
ticks derived from the shaped line lengths (typewriter speed 2 chars/tick),
so `mp sim --input tests/replays/ending_XX.json` exercises the real runtime,
screens, journal and ending resolution deterministically.
"""
from __future__ import annotations

import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BAKED = json.loads((ROOT / "data" / "baked.json").read_text(encoding="utf-8"))
SOURCE = json.loads((ROOT / "data" / "story_source.json").read_text(encoding="utf-8"))

FLAGS = {
    "opened_amina_letter": 1,
    "took_cairo_deal": 2,
    "salem_arrested": 4,
    "saved_people_in_fire": 8,
    "escape_night": 16,
    "honest_testimony": 32,
    "vengeful_testimony": 64,
}
RULER = {"": 0, "kamal_committee": 1, "mansour_shadow": 2, "balanced_council": 3, "rustum_retained": 4}
TARIQ = {"": 0, "zealot": 1, "spy": 2, "principled": 3, "broken": 4}

PATHS = {
    "ending_06": [2, 2, 2, 2, 2, 1, 1, 1, 2, 2, 1, 0, 1, 0, 1, 0, 1, 1, 2, 0],
    "ending_01": [0, 0, 0, 0, 0, 0, 2, 0, 1, 0, 0, 0, 0, 2, 1, 1, 0, 1, 0, 0],
    "ending_02": [1, 0, 0, 1, 0, 2, 0, 2, 1, 1, 0, 0, 0, 2, 1, 1, 1, 0, 0, 0],
    "ending_03": [2, 0, 2, 0, 2, 0, 2, 1, 1, 2, 0, 2, 2, 2, 1, 1, 1, 1, 1, 0],
    "ending_04": [0, 0, 0, 0, 2, 0, 1, 2, 2, 2, 1, 2, 2, 1, 0, 1, 1, 1, 2, 0],
    "ending_05": [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0],
}

CHOICE_Y = [1682, 1874, 2066, 2258]
ADVANCE_XY = (540, 700)
START_XY = (540, 1295)
REVEAL_SPEED = 2


def variant_matches(variant, ruler, tariq, last_choice, flags, kamal, mansour):
    base = {
        "any": True,
        "ruler_kamal": ruler == 1,
        "ruler_mansour": ruler == 2,
        "ruler_council": ruler in (3, 4),
        "ruler_other": ruler not in (1, 2),
        "not_ruler_kamal": ruler != 1,
        "not_ruler_mansour": ruler != 2,
        "tariq_zealot": tariq == 1,
        "tariq_spy": tariq == 2,
        "tariq_principled": tariq == 3,
        "tariq_other": tariq in (0, 4),
        "prev_0": last_choice == 0,
        "prev_1": last_choice == 1,
        "prev_2": last_choice == 2,
        "prev_3": last_choice == 3,
        "flag_took_deal": bool(flags & FLAGS["took_cairo_deal"]),
        "flag_no_deal": not bool(flags & FLAGS["took_cairo_deal"]),
        "flag_opened_amina": bool(flags & FLAGS["opened_amina_letter"]),
        "flag_closed_amina": not bool(flags & FLAGS["opened_amina_letter"]),
        "flag_salem_arrested": bool(flags & FLAGS["salem_arrested"]),
        "flag_salem_free": not bool(flags & FLAGS["salem_arrested"]),
        "flag_saved_fire": bool(flags & FLAGS["saved_people_in_fire"]),
        "flag_files_fire": not bool(flags & FLAGS["saved_people_in_fire"]),
        "trust_kamal_high": kamal >= mansour and kamal > 0,
        "trust_mansour_high": mansour > kamal and mansour > 0,
    }
    return base[variant]


def tap(events, tick, x, y):
    events.append({"tick": tick, "x": float(x), "y": float(y), "phase": "down"})
    events.append({"tick": tick + 2, "x": float(x), "y": float(y), "phase": "up"})
    return tick + 2


def build_replay(picks):
    events = []
    enter_tick = tap(events, 5, *START_XY)  # start_new_game at tick 7
    ruler = 0
    tariq = 0
    flags = 0
    kamal = 0
    mansour = 0
    last_choice = None
    ending_determined = None
    click_up_tick = enter_tick

    for scene_idx, scene in enumerate(BAKED["scenes"]):
        src_scene = SOURCE["scenes"][scene_idx]
        beats = [
            b for b in scene["beats"]
            if variant_matches(b["variant"], ruler, tariq, last_choice, flags, kamal, mansour)
        ]
        pick = picks[scene_idx]
        # Walk every beat: tap once when its reveal is complete.
        for bi, beat in enumerate(beats):
            total = sum(len(line) for line in beat["lines"])
            reveal_ticks = math.ceil(total / REVEAL_SPEED)
            tap_tick = enter_tick + reveal_ticks + 8
            if bi < len(beats) - 1:
                enter_tick = tap(events, tap_tick, *ADVANCE_XY)
            else:
                # Last beat: reveal finishes (tap is harmless/ensures done), then choice.
                tap(events, tap_tick, *ADVANCE_XY)
                visible_pairs = [
                    (orig_i, c) for orig_i, c in enumerate(src_scene["choices"])
                    if c.get("requires", "") != "took_cairo_deal" or (flags & FLAGS["took_cairo_deal"])
                ]
                assert pick < len(visible_pairs), f"scene {scene_idx + 1}: pick {pick} of {len(visible_pairs)}"
                click_tick = tap_tick + 10
                click_up_tick = tap(events, click_tick, 540, CHOICE_Y[pick])
                orig_idx, chosen = visible_pairs[pick]
                last_choice = orig_idx
                fx = chosen["effects"]
                kamal = max(-5, min(10, kamal + fx.get("kamal", 0)))
                mansour = max(-5, min(10, mansour + fx.get("mansour", 0)))
                for fl in fx.get("set", []):
                    flags |= FLAGS[fl]
                for fl in fx.get("clear", []):
                    flags &= ~FLAGS[fl]
                if fx.get("ruler"):
                    ruler = RULER[fx["ruler"]]
                if fx.get("tariq"):
                    tariq = TARIQ[fx["tariq"]]
                if scene.get("ending_trigger"):
                    ending_determined = click_up_tick + 60
                enter_tick = click_up_tick

    assert ending_determined is not None
    return {"events": events}, ending_determined


def main():
    out_dir = ROOT / "tests" / "replays"
    out_dir.mkdir(parents=True, exist_ok=True)
    manifest = {}
    for name, picks in PATHS.items():
        events, end_tick = build_replay(picks)
        (out_dir / f"{name}.json").write_text(json.dumps(events, indent=1) + "\n", encoding="utf-8")
        manifest[name] = {"end_tick": end_tick, "events": len(events["events"])}
        print(name, "end_tick", end_tick, "events", len(events["events"]))
    (out_dir / "manifest.json").write_text(json.dumps(manifest, indent=1) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
