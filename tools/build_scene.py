#!/usr/bin/env python3
"""Generate scenes/main.scene.json from data/baked.json (shaped strings).

Styled in Stardew Valley's warm parchment & aged-wood aesthetic while keeping
the exact Arabic RTL layout, widget names, entity IDs, and arabic_main font.
"""
from __future__ import annotations

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BAKED = ROOT / "data" / "baked.json"
OUT = ROOT / "scenes" / "main.scene.json"

# Stardew Valley warm parchment & aged-wood palette (1960s rural Egypt)
WOOD_DARK = [0.3569, 0.2196, 0.1255, 1.0]       # #5B3820 aged walnut frame
WOOD_BG = [0.1686, 0.1059, 0.0667, 1.0]         # #2B1B11 deep wood backing
PARCHMENT = [0.9529, 0.9020, 0.7882, 1.0]       # #F3E6C9 warm cream parchment
PARCHMENT_BTN = [0.9098, 0.8353, 0.6784, 1.0]   # #E8D5AD toasted parchment button
PARCHMENT_PRESS = [0.8196, 0.7137, 0.5294, 1.0] # #D1B687 pressed wood-tan
PARCHMENT_DIS = [0.8353, 0.7882, 0.6980, 1.0]   # #D5C9B2 disabled parchment
INK_BROWN = [0.1843, 0.1137, 0.0667, 1.0]       # #2F1D11 espresso ink (>12:1 on parchment)
INK_DISABLED = [0.5451, 0.4510, 0.3490, 1.0]    # #8B7359 muted ink
BRICK = [0.6196, 0.2314, 0.2000, 1.0]           # #9E3B33 brick-red accent
SCRIM_WARM = [0.1412, 0.0863, 0.0510, 0.62]     # warm dusk scrim

FONT = "../assets/fonts/arabic_main.msdf.json"
BG_ATLAS = "../assets/atlases/backgrounds.atlas.json"
PORTRAIT_ATLAS = "../assets/atlases/portraits.atlas.json"


def txt(text, size, width, height, name=None):
    d = {"type": "text", "text": text, "size": size, "width": width, "height": height}
    if name:
        d["name"] = name
    return d


def stack(children, direction="column", width=None, height=None, padding=None, gap=0,
          fill=None, corner_radius=None, border=None, border_width=None,
          shadow_offset=None, shadow_feather=None, shadow_strength=None, name=None):
    d = {"type": "stack", "direction": direction, "gap": gap, "children": children}
    if width is not None:
        d["width"] = width
    if height is not None:
        d["height"] = height
    if padding is not None:
        d["padding"] = padding
    if fill is not None:
        d["fill"] = fill
    if corner_radius is not None:
        d["corner_radius"] = corner_radius
    if border is not None:
        d["border"] = border
    if border_width is not None:
        d["border_width"] = border_width
    if shadow_offset is not None:
        d["shadow_offset"] = shadow_offset
    if shadow_feather is not None:
        d["shadow_feather"] = shadow_feather
    if shadow_strength is not None:
        d["shadow_strength"] = shadow_strength
    if name:
        d["name"] = name
    return d


def rule(name, width=210, height=5):
    return stack([], width=width, height=height, fill=BRICK, corner_radius=2, name=name)


def button(name, label, width=1000, height=116, disabled=False):
    return {
        "type": "button",
        "name": name,
        "label": label,
        "width": width,
        "height": height,
        "disabled": disabled,
    }


def progress(name, value=0.5):
    return {
        "type": "progress_bar",
        "name": name,
        "value": value,
        "min": 0.0,
        "max": 1.0,
        "show_value": False,
        "width": 424,
        "height": 28,
    }


def entity(eid, name, components):
    return {"id": eid, "name": name, "components": components}


def build():
    b = json.loads(BAKED.read_text(encoding="utf-8"))
    ui = b["ui"]
    sc0 = b["scenes"][0]

    # ---- Title screen ----
    title_card = stack([
        txt(ui["subtitle"], 28, 900, 52),
        txt(ui["title"], 64, 900, 140),
        rule("title_rule", 220, 5),
        txt(ui["tagline"], 30, 900, 56),
    ], width=968, padding=[34, 28, 34, 28], gap=14,
        fill=[PARCHMENT[0], PARCHMENT[1], PARCHMENT[2], 0.93],
        corner_radius=18, border=WOOD_DARK, border_width=5,
        shadow_offset=[0, 6], shadow_feather=16, shadow_strength=0.35)

    footer_card = stack([
        txt(ui["footer"], 26, 900, 44),
        txt(ui["title_hint"], 23, 900, 40),
    ], width=968, padding=[28, 16, 28, 16], gap=6,
        fill=[PARCHMENT[0], PARCHMENT[1], PARCHMENT[2], 0.90],
        corner_radius=14, border=WOOD_DARK, border_width=3)

    title_screen = stack([
        title_card,
        stack([], height=660, width=968),
        button("start_btn", ui["start"], 968, 128),
        button("continue_btn", ui["continue"], 968, 116, disabled=True),
        button("about_btn", ui["about"], 968, 116),
        stack([], height=320, width=968),
        footer_card,
    ], width=1080, height=2400, padding=[56, 180, 56, 64], gap=18, name="title_screen")

    # ---- Gameplay screen ----
    top_row = stack([
        txt(b["day_labels"][0], 30, 300, 60, name="day_label"),
        txt(b["act_names"][0], 24, 314, 60, name="act_label"),
        button("journal_btn", ui["journal_btn"], 172, 72),
        button("mute_btn", ui["mute_on"], 116, 72),
    ], direction="row", width=1016, height=76, gap=12)
    top_bar = stack([
        top_row,
        txt(sc0["location"], 25, 1016, 42, name="location_label"),
    ], width=1080, height=156, padding=[32, 22, 32, 10], gap=6,
        fill=[PARCHMENT[0], PARCHMENT[1], PARCHMENT[2], 0.94],
        border=WOOD_DARK, border_width=4, name="top_bar")

    choices_wrap = stack([
        txt(ui["hint_choose"], 26, 1000, 44, name="choices_hint"),
        button("choice_1", "", 1000, 118),
        button("choice_2", "", 1000, 118),
        button("choice_3", "", 1000, 118),
        button("choice_4", "", 1000, 118),
    ], width=1080, height=700, padding=[40, 18, 40, 0], gap=16, name="choices_wrap")

    game_screen = stack([
        top_bar,
        stack([], height=1454, width=1080),
        choices_wrap,
        stack([], height=90, width=1080),
    ], width=1080, height=2400, padding=[0, 0, 0, 0], gap=0, name="game_screen")

    # ---- Journal screen ----
    jr_children = [txt("", 29, 960, 46, name=f"jr_{i}") for i in range(1, 33)]
    journal_scroll = {
        "type": "scroll",
        "name": "journal_scroll",
        "width": 984,
        "height": 1900,
        "max_offset": 600,
        "children": [stack(jr_children, width=960, gap=0)],
    }
    journal_screen = stack([
        txt(ui["journal_title"], 46, 984, 76),
        rule("journal_rule", 200, 5),
        journal_scroll,
        button("journal_close_btn", ui["journal_close"], 984, 104),
    ], width=1080, height=2400, padding=[48, 96, 48, 72], gap=14,
        fill=[PARCHMENT[0], PARCHMENT[1], PARCHMENT[2], 0.96],
        border=WOOD_DARK, border_width=6, name="journal_screen")

    # ---- About screen ----
    about_children = [
        txt(ui["about_title"], 50, 968, 84),
        rule("about_rule", 200, 5),
        stack([], height=40, width=968),
    ]
    for i in range(15):
        line = b["about_lines"][i] if i < len(b["about_lines"]) else ""
        about_children.append(txt(line, 28, 968, 52))
    about_children.append(button("about_close_btn", ui["about_close"], 968, 104))
    about_screen = stack(about_children, width=1080, height=2400,
                         padding=[56, 200, 56, 90], gap=16,
                         fill=[PARCHMENT[0], PARCHMENT[1], PARCHMENT[2], 0.96],
                         border=WOOD_DARK, border_width=6, name="about_screen")

    # ---- Ending screen ----
    ending_children = [
        txt(ui["ending_kicker"], 27, 988, 44),
        txt("", 50, 988, 88, name="ending_title"),
        rule("ending_rule", 200, 5),
    ]
    for i in range(1, 13):
        ending_children.append(txt("", 30, 988, 54, name=f"ending_{i}"))
    ending_children.append(txt(ui["ending_tariq_label"], 26, 988, 42))
    ending_children.append(txt("", 28, 988, 50, name="ending_tariq_1"))
    ending_children.append(txt("", 28, 988, 50, name="ending_tariq_2"))
    for i in range(4):
        row = stack([
            txt(b["axes"][i]["label"], 27, 548, 64),
            progress(f"axis_{i + 1}_bar"),
        ], direction="row", width=988, height=78, gap=16)
        ending_children.append(row)
    ending_children.append(txt(b["progress"][0], 28, 988, 50, name="ending_progress"))
    ending_children.append(stack([], height=30, width=988))
    ending_children.append(button("ending_restart_btn", ui["restart"], 988, 104))
    ending_children.append(button("ending_title_btn", ui["to_title"], 988, 96))
    ending_screen = stack(ending_children, width=1080, height=2400,
                          padding=[46, 150, 46, 70], gap=14,
                          fill=[PARCHMENT[0], PARCHMENT[1], PARCHMENT[2], 0.94],
                          border=WOOD_DARK, border_width=6, name="ending_screen")

    ui_doc = {
        "theme": {
            "bg": WOOD_BG,
            "surface": PARCHMENT_BTN,
            "surface_pressed": PARCHMENT_PRESS,
            "surface_disabled": PARCHMENT_DIS,
            "text": INK_BROWN,
            "text_disabled": INK_DISABLED,
            "accent": BRICK,
            "border": WOOD_DARK,
            "scrim": SCRIM_WARM,
            "corner_radius": 14,
            "border_width": 4,
            "spacing": 10,
            "font_size": 33,
            "font_scale": 1.0,
            "shadow_feather": 10,
        },
        "root": stack([
            title_screen,
            game_screen,
            journal_screen,
            about_screen,
            ending_screen,
        ], width=1080, height=2400, padding=[0, 0, 0, 0], gap=0),
    }

    # ---- World entities ----
    text_entities = [
        entity(20, "font_probe", {
            "ScreenSpace": {},
            "Transform": {"x": 0.0, "y": 0.0},
            "TextMsdf": {"font": FONT, "text": ".", "size": 24.0, "color": [0.0, 0.0, 0.0, 0.0],
                         "z_layer": 0.0, "align": "left"},
        }),
        entity(30, "speaker_txt", {
            "ScreenSpace": {},
            "Transform": {"x": 1006.0, "y": 1146.0},
            "TextMsdf": {"font": FONT, "text": ".", "size": 30.0,
                         "color": [BRICK[0], BRICK[1], BRICK[2], 0.0],
                         "z_layer": 9.0, "align": "right"},
        }),
        entity(37, "hint_txt", {
            "ScreenSpace": {},
            "Transform": {"x": 540.0, "y": 1542.0},
            "TextMsdf": {"font": FONT, "text": ".", "size": 23.0,
                         "color": [INK_DISABLED[0], INK_DISABLED[1], INK_DISABLED[2], 0.0],
                         "z_layer": 9.0, "align": "center"},
        }),
    ]
    for i in range(6):
        text_entities.append(entity(31 + i, f"line_{i + 1}", {
            "ScreenSpace": {},
            "Transform": {"x": 1006.0, "y": 1210.0 + i * 60.0},
            "TextMsdf": {"font": FONT, "text": ".", "size": 33.0,
                         "color": [INK_BROWN[0], INK_BROWN[1], INK_BROWN[2], 0.0],
                         "z_layer": 9.0, "align": "right"},
        }))

    scene = {
        "version": 1,
        "name": "Days of the Broken Bridge",
        "demo_motion": False,
        "canvas": {"width": 1080, "height": 2400, "background": WOOD_BG},
        "root_entities": [
            entity(1, "camera", {
                "Transform": {"x": 540.0, "y": 1200.0},
                "Camera2D": {"x": 540.0, "y": 1200.0, "zoom": 1.0},
            }),
            entity(10, "bg", {
                "ScreenSpace": {},
                "Transform": {"x": 540.0, "y": 1200.0, "scale_x": 3.0, "scale_y": 3.0},
                "SpriteRenderer": {"atlas": BG_ATLAS, "frame": "bg_station_rain",
                                   "color": [1.0, 1.0, 1.0, 1.0], "z_layer": -10.0},
            }),
            entity(11, "portrait", {
                "ScreenSpace": {},
                "Transform": {"x": 540.0, "y": 760.0, "scale_x": 2.25, "scale_y": 2.25},
                "SpriteRenderer": {"atlas": PORTRAIT_ATLAS, "frame": "yusuf_neutral",
                                   "color": [1.0, 1.0, 1.0, 0.0], "z_layer": 3.0},
            }),
            entity(12, "mood_scrim", {
                "ScreenSpace": {},
                "Transform": {"x": 540.0, "y": 1200.0},
                "ShapeSdf": {"shape": "rounded_rect", "size": [1080.0, 2400.0],
                             "corner_radius": 0.0, "fill": [0.10, 0.06, 0.03, 0.06],
                             "border": [0.0, 0.0, 0.0, 0.0], "border_width": 0.0,
                             "z_layer": 1.0},
            }),
            entity(13, "dialogue_card", {
                "ScreenSpace": {},
                "Transform": {"x": 540.0, "y": 1330.0},
                "ShapeSdf": {"shape": "rounded_rect", "size": [1000.0, 480.0],
                             "corner_radius": 20.0,
                             "fill": [PARCHMENT[0], PARCHMENT[1], PARCHMENT[2], 0.0],
                             "border": [WOOD_DARK[0], WOOD_DARK[1], WOOD_DARK[2], 0.0],
                             "border_width": 6.0,
                             "shadow_feather": 20.0, "shadow_offset": [0.0, 8.0],
                             "shadow_strength": 0.0, "z_layer": 6.0},
            }),
            entity(14, "card_accent", {
                "ScreenSpace": {},
                "Transform": {"x": 946.0, "y": 1108.0},
                "ShapeSdf": {"shape": "rounded_rect", "size": [120.0, 5.0],
                             "corner_radius": 2.0,
                             "fill": [BRICK[0], BRICK[1], BRICK[2], 0.0],
                             "border": [0.0, 0.0, 0.0, 0.0], "border_width": 0.0,
                             "z_layer": 8.0},
            }),
            entity(40, "fade", {
                "ScreenSpace": {},
                "Transform": {"x": 540.0, "y": 1200.0},
                "ShapeSdf": {"shape": "rounded_rect", "size": [1080.0, 2400.0],
                             "corner_radius": 0.0, "fill": [0.12, 0.08, 0.05, 0.0],
                             "border": [0.0, 0.0, 0.0, 0.0], "border_width": 0.0,
                             "z_layer": 30.0},
            }),
        ] + text_entities,
        "ui": ui_doc,
        "tweens": [],
        "transitions": [],
        "particle_emitters": [],
    }
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(scene, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print(f"wrote {OUT} ({OUT.stat().st_size} B)")


if __name__ == "__main__":
    build()
