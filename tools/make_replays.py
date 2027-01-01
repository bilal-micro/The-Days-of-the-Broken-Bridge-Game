#!/usr/bin/env python3
"""Generate deterministic full-playthrough replay fixtures for all 6 endings.

Each fixture taps the visible choice slots and the advance area at exact
ticks derived from the shaped line lengths (typewriter speed 2 chars/tick),
so `mp sim --input tests/replays/ending_XX.json` exercises the real runtime,
screens, journal and ending resolution deterministically.
"""
from __future__ import annotations

import argparse
import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BAKED = json.loads((ROOT / "data" / "baked.json").read_text(encoding="utf-8"))
SOURCE = json.loads((ROOT / "data" / "story_source.json").read_text(encoding="utf-8"))

FLAGS = {
    "opened_amina_letter": 1 << 0,
    "took_cairo_deal": 1 << 1,
    "salem_arrested": 1 << 2,
    "saved_people_in_fire": 1 << 3,
    "escape_night": 1 << 4,
    "honest_testimony": 1 << 5,
    "vengeful_testimony": 1 << 6,
    "opened_letter_s03": 1 << 7,
    "s13_clinic": 1 << 8,
    "s14_strike": 1 << 9,
    "s16_prevented": 1 << 10,
    "s07_workshop": 1 << 11,
    "rustum_alerted": 1 << 12,
    "knows_secret_cache": 1 << 13,
    "clinic_delayed": 1 << 14,
    "official_charge_filed": 1 << 15,
    "shared_own_ration": 1 << 16,
    "council_guarded_privileges": 1 << 17,
    "evidence_fragile": 1 << 18,
    "kept_ledger_sheet": 1 << 19,
    "timed_out_s02": 1 << 20,
    "timed_out_s04": 1 << 21,
    "timed_out_s06": 1 << 22,
    "timed_out_s15": 1 << 23,
    "timed_out_s16": 1 << 24,
}
RULER = {"": 0, "kamal_committee": 1, "mansour_shadow": 2, "balanced_council": 3, "rustum_retained": 4}
TARIQ = {"": 0, "zealot": 1, "spy": 2, "principled": 3, "broken": 4}
MOTIVE = {"": 0, "family": 1, "honor": 2, "peace": 3}

PATHS = {
    "ending_06": [0, 1, 2, 0, 1, 1, 2, 1, 2, 1, 0, 0, 2, 1, 2, 0, 0, 0, 0, 0, 0],
    "ending_01": [0, 2, 2, 1, 1, 1, 0, 0, 1, 2, 2, 0, 0, 2, 0, 0, 0, 1, 0, 0, 0],
    "ending_02": [0, 1, 0, 0, 2, 2, 2, 1, 2, 2, 1, 2, 1, 1, 0, 0, 1, 0, 0, 0, 0],
    "ending_03": [0, 1, 0, 0, 0, 2, 2, 2, 1, 2, 1, 0, 1, 0, 1, 0, 1, 1, 1, 2, 0],
    "ending_04": [0, 2, 1, 0, 1, 1, 2, 1, 0, 1, 1, 1, 0, 0, 1, 0, 1, 0, 1, 1, 0],
    "ending_05": [0, 1, 1, 2, 1, 0, 2, 1, 2, 0, 3, 0, 2, 1, 2, 0, 0, 0, 0, 2, 0],
}

LAYOUTS = {
    "portrait": {
        "choice_y": [1857, 1997, 2137, 2277],
        "advance_xy": (540, 700),
        "start_xy": (540, 1195),
        "about_close_xy": (540, 2071),
        "choice_x": 540,
    },
    "landscape": {
        "choice_y": [730, 822, 914, 1006],
        "advance_xy": (1420, 300),
        "start_xy": (1420, 502),
        "about_close_xy": (960, 950),
        "choice_x": 1420,
    },
}
REVEAL_SPEED = 2


def flag(flags: int, name: str) -> bool:
    return bool(flags & FLAGS[name])


def use_alt_branch(scene_idx: int, st: dict) -> bool:
    if scene_idx == 7:
        return st["mansour"] < 0 and not flag(st["flags"], "opened_letter_s03")
    if scene_idx == 13:
        return st["boundaries"] >= 2 and st["ruler"] == 3
    if scene_idx == 14:
        return st["ruler"] == 3
    if scene_idx == 16:
        return (
            st["ruler"] == 3
            and not flag(st["flags"], "took_cairo_deal")
            and st["justice"] >= 2
            and st["boundaries"] >= 2
        )
    return False


def variant_matches(scene_idx: int, variant: str, st: dict) -> bool:
    ruler = st["ruler"]
    tariq = st["tariq"]
    flags = st["flags"]
    last_choice = st["last_choice"]
    kamal = st["kamal"]
    mansour = st["mansour"]
    motive = st["motive"]
    if variant == "any":
        return True
    if variant == "ruler_kamal":
        return ruler == 1
    if variant == "ruler_mansour":
        return ruler == 2
    if variant == "ruler_council":
        return ruler == 3
    if variant == "ruler_rustum":
        return ruler == 4
    if variant == "ruler_other":
        return ruler not in (1, 2)
    if variant == "not_ruler_kamal":
        return ruler != 1
    if variant == "not_ruler_mansour":
        return ruler != 2
    if variant == "tariq_zealot":
        return tariq == 1
    if variant == "tariq_spy":
        return tariq == 2
    if variant == "tariq_principled":
        return tariq == 3
    if variant == "tariq_other":
        return tariq in (0, 4)
    if variant.startswith("prev_"):
        if scene_idx == 8 and flag(flags, "s07_workshop"):
            return False
        return last_choice == int(variant.removeprefix("prev_"))
    if variant in ("flag_took_deal", "flag_took_cairo_deal"):
        return flag(flags, "took_cairo_deal")
    if variant == "flag_no_deal":
        return not flag(flags, "took_cairo_deal")
    if variant == "flag_opened_amina":
        return flag(flags, "opened_amina_letter") and not flag(flags, "s13_clinic")
    if variant == "flag_closed_amina":
        return not flag(flags, "opened_amina_letter") and not flag(flags, "s13_clinic")
    if variant == "flag_s07_workshop":
        return flag(flags, "s07_workshop")
    if variant == "flag_s13_clinic":
        return flag(flags, "s13_clinic")
    if variant == "flag_s14_strike":
        return flag(flags, "s14_strike")
    if variant == "flag_s16_prevented":
        return flag(flags, "s16_prevented")
    if variant == "flag_not_s16_prevented":
        return not flag(flags, "s16_prevented")
    if variant == "flag_salem_arrested":
        return flag(flags, "salem_arrested") and not flag(flags, "s14_strike")
    if variant == "flag_salem_free":
        return not flag(flags, "salem_arrested") and not flag(flags, "s14_strike")
    if variant == "flag_saved_fire":
        return flag(flags, "saved_people_in_fire")
    if variant == "flag_saved_actual_fire":
        return (
            flag(flags, "saved_people_in_fire")
            and not flag(flags, "s16_prevented")
            and not flag(flags, "timed_out_s16")
        )
    if variant == "flag_files_fire":
        return (
            not flag(flags, "saved_people_in_fire")
            and not flag(flags, "s16_prevented")
            and not flag(flags, "timed_out_s16")
        )
    if variant == "trust_kamal_high":
        return kamal >= mansour and kamal > 0
    if variant == "trust_mansour_high":
        return mansour > kamal and mansour > 0
    if variant == "motive_family":
        return motive == 1
    if variant == "motive_honor":
        return motive == 2
    if variant == "motive_peace":
        return motive == 3
    if variant.startswith("flag_not_"):
        return not flag(flags, variant.removeprefix("flag_not_"))
    if variant.startswith("not_flag_"):
        return not flag(flags, variant.removeprefix("not_flag_"))
    if variant.startswith("flag_"):
        return flag(flags, variant.removeprefix("flag_"))
    raise SystemExit(f"unhandled variant {variant!r}")


def requires_ok(req: str, st: dict) -> bool:
    if not req:
        return True
    if req == "took_cairo_deal":
        return flag(st["flags"], "took_cairo_deal")
    if req.startswith("motive_"):
        return st["motive"] == MOTIVE[req.removeprefix("motive_")]
    raise SystemExit(f"unknown requires {req!r}")


def tap(events, tick, x, y):
    events.append({"tick": tick, "x": float(x), "y": float(y), "phase": "down"})
    events.append({"tick": tick + 2, "x": float(x), "y": float(y), "phase": "up"})
    return tick + 2


def build_replay(picks, layout="portrait", stop_after_scene=None):
    coords = LAYOUTS[layout]
    choice_y = coords["choice_y"]
    advance_xy = coords["advance_xy"]
    start_xy = coords["start_xy"]
    about_close_xy = coords["about_close_xy"]
    choice_x = coords["choice_x"]
    events = []
    tap(events, 5, *start_xy)  # opens first-time intro (About) when intro_seen == false
    enter_tick = tap(events, 15, *about_close_xy)  # closes About, persists intro_seen, starts game
    st = {
        "justice": 0, "insight": 0, "boundaries": 0, "human": 0,
        "kamal": 0, "mansour": 0, "ruler": 0, "tariq": 0, "motive": 0,
        "flags": 0, "last_choice": None,
    }
    ending_determined = None

    for scene_idx, baked_scene in enumerate(BAKED["scenes"]):
        src_scene = SOURCE["scenes"][scene_idx]
        assert baked_scene["id"] == src_scene["id"]
        alt = use_alt_branch(scene_idx, st) and "alt" in baked_scene
        active_baked = baked_scene["alt"] if alt else baked_scene
        active_src = src_scene["alt"] if alt else src_scene
        beats = [
            b for b in active_baked["beats"]
            if variant_matches(scene_idx, b["variant"], st)
        ]
        pick = picks[scene_idx]
        for bi, beat in enumerate(beats):
            total = sum(len(line) for line in beat["lines"])
            reveal_ticks = math.ceil(total / REVEAL_SPEED)
            tap_tick = enter_tick + reveal_ticks + 8
            if bi < len(beats) - 1:
                enter_tick = tap(events, tap_tick, *advance_xy)
            else:
                tap(events, tap_tick, *advance_xy)
                visible_pairs = [
                    (orig_i, c) for orig_i, c in enumerate(active_src["choices"])
                    if requires_ok(c.get("requires", ""), st)
                ]
                assert pick < len(visible_pairs), (
                    f"scene {scene_idx} ({src_scene['id']}): pick {pick} of {len(visible_pairs)}"
                )
                click_tick = tap_tick + 10
                click_up_tick = tap(events, click_tick, choice_x, choice_y[pick])
                orig_idx, chosen = visible_pairs[pick]
                st["last_choice"] = orig_idx
                fx = chosen["effects"]
                st["justice"] = max(-10, min(10, st["justice"] + fx.get("justice", 0)))
                st["insight"] = max(-10, min(10, st["insight"] + fx.get("insight", 0)))
                st["boundaries"] = max(-10, min(10, st["boundaries"] + fx.get("boundaries", 0)))
                st["human"] = max(-10, min(10, st["human"] + fx.get("human", 0)))
                st["kamal"] = max(-5, min(10, st["kamal"] + fx.get("kamal", 0)))
                st["mansour"] = max(-5, min(10, st["mansour"] + fx.get("mansour", 0)))
                if fx.get("ruler"):
                    st["ruler"] = RULER[fx["ruler"]]
                if fx.get("tariq"):
                    st["tariq"] = TARIQ[fx["tariq"]]
                if fx.get("motive"):
                    st["motive"] = MOTIVE[fx["motive"]]
                for fl in fx.get("set", []):
                    st["flags"] |= FLAGS[fl]
                for fl in fx.get("clear", []):
                    st["flags"] &= ~FLAGS[fl]
                if scene_idx == 16 and alt:
                    st["flags"] |= FLAGS["saved_people_in_fire"] | FLAGS["s16_prevented"]
                if stop_after_scene is not None and scene_idx >= stop_after_scene:
                    ending_determined = click_up_tick + 80
                    break
                if scene_idx == 15 and flag(st["flags"], "escape_night"):
                    ending_determined = click_up_tick + 60
                    break
                if active_baked.get("ending_trigger"):
                    ending_determined = click_up_tick + 60
                enter_tick = click_up_tick
        if ending_determined is not None:
            break

    assert ending_determined is not None
    return {"events": events}, ending_determined


def main():
    ap = argparse.ArgumentParser(description="Generate deterministic MindPalace replay fixtures")
    ap.add_argument("--layout", choices=["portrait", "landscape"], default="portrait")
    args = ap.parse_args()
    out_dir = ROOT / "tests" / "replays"
    out_dir.mkdir(parents=True, exist_ok=True)
    manifest = {}
    if args.layout == "portrait":
        for name, picks in PATHS.items():
            events, end_tick = build_replay(picks, "portrait")
            (out_dir / f"{name}.json").write_text(
                json.dumps(events, indent=1) + "\n", encoding="utf-8"
            )
            manifest[name] = {"end_tick": end_tick, "events": len(events["events"])}
            print(name, "end_tick", end_tick, "events", len(events["events"]))

    picks = PATHS["ending_06"]
    events, end_tick = build_replay(picks, "landscape", stop_after_scene=2)
    (out_dir / "desktop_smoke.json").write_text(
        json.dumps(events, indent=1) + "\n", encoding="utf-8"
    )
    print("desktop_smoke", "end_tick", end_tick, "events", len(events["events"]))
    if args.layout == "portrait":
        manifest["desktop_smoke"] = {"end_tick": end_tick, "events": len(events["events"])}
        (out_dir / "manifest.json").write_text(
            json.dumps(manifest, indent=1) + "\n", encoding="utf-8"
        )


if __name__ == "__main__":
    main()
