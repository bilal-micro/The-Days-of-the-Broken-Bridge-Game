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
OUT_ROOT = ROOT / "main.scene.json"
OUT_SCENES = ROOT / "scenes" / "main.scene.json"

# Stardew Valley warm parchment & aged-wood palette (1960s rural Egypt)
WOOD_DARK = [0.3608, 0.2275, 0.1294, 1.0]       # #5C3A21 aged walnut frame
WOOD_TRIM = [0.6510, 0.4863, 0.3216, 1.0]       # #A67C52 inner wood-gold double trim
WOOD_BG = [0.1686, 0.1059, 0.0667, 1.0]         # #2B1B11 deep wood backing
PARCHMENT = [0.9490, 0.9059, 0.8078, 1.0]       # #F2E7CE warm light parchment
PARCHMENT_BTN = [0.9176, 0.8549, 0.7216, 1.0]   # #EADAB8 warm toasted parchment button
PARCHMENT_PRESS = [0.8196, 0.7137, 0.5294, 1.0] # #D1B687 pressed wood-tan
PARCHMENT_DIS = [0.8353, 0.7882, 0.6980, 1.0]   # #D5C9B2 disabled parchment
INK_BROWN = [0.1333, 0.0863, 0.0549, 1.0]       # #22160E deep espresso ink (>14:1 on parchment)
INK_DISABLED = [0.4784, 0.3843, 0.2902, 1.0]    # #7A624A muted warm ink
BRICK = [0.5490, 0.1529, 0.1176, 1.0]           # #8C271E deep brick-red speaker/accent
SCRIM_WARM = [0.1176, 0.0824, 0.0627, 0.65]     # #1E1510 warm dusk scrim

# Shared Title-card geometry so title_card and title_card_bg never drift.
TITLE_CARD_W = 968
TITLE_CARD_PAD = [34, 34, 34, 44]  # [left, top, right, bottom]
TITLE_CARD_GAP = 18
TITLE_SUBTITLE_H = 56
TITLE_HEADING_H = 144
TITLE_RULE_H = 5
TITLE_TAGLINE_H = 68
TITLE_CARD_H = (
    TITLE_SUBTITLE_H
    + TITLE_HEADING_H
    + TITLE_RULE_H
    + TITLE_TAGLINE_H
    + 3 * TITLE_CARD_GAP
    + TITLE_CARD_PAD[1]
    + TITLE_CARD_PAD[3]
)
TITLE_CARD_TOP = 150
TITLE_CARD_CENTER_Y = TITLE_CARD_TOP + TITLE_CARD_H / 2.0
TITLE_BRIDGE_GAP_H = 512
TITLE_BTN_H = 184
TITLE_SCREEN_GAP = 18

# Shared gameplay-screen vertical rhythm (must sum strictly to CANVAS_H = 2400).
TOP_BAR_H = 180
DIALOGUE_SPACER_H = 1306
DIALOGUE_NAV_H = 80
DIALOGUE_NAV_TOP_Y = TOP_BAR_H + DIALOGUE_SPACER_H  # 1486
DIALOGUE_NAV_BOTTOM_Y = DIALOGUE_NAV_TOP_Y + DIALOGUE_NAV_H  # 1566
DIALOGUE_CARD_TOP = 1050
DIALOGUE_CARD_BOTTOM = 1602
DIALOGUE_CARD_H = DIALOGUE_CARD_BOTTOM - DIALOGUE_CARD_TOP  # 552
DIALOGUE_CARD_CENTER_Y = (DIALOGUE_CARD_TOP + DIALOGUE_CARD_BOTTOM) / 2.0  # 1326
NAV_TO_TIMER_SPACER_H = 50
TIMER_ROW_H = 52
TIMER_BAR_SPACER_H = 36
TIMER_TRACK_Y = 1686.0
CHOICES_WRAP_H = 648
BOTTOM_SPACER_H = 48
CHOICE_H = 126
CHOICE_GAP = 14
CHOICES_HINT_H = 64
CHOICE_Y = [1857, 1997, 2137, 2277]

# Shared modal notebook frame geometry (top border sits clear below header rule).
JOURNAL_FRAME_TOP = 228.0
JOURNAL_FRAME_H = 1764.0
JOURNAL_FRAME_CENTER_Y = JOURNAL_FRAME_TOP + JOURNAL_FRAME_H / 2.0  # 1110.0
MODAL_PADDING_TOP = 74
ENDING_PADDING_TOP = 48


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


def build_scene(b: dict, asset_prefix: str) -> dict:
    ui = b["ui"]
    sc0 = b["scenes"][0]
    font_path = f"{asset_prefix}assets/fonts/arabic_main.msdf.json"
    bg_atlas = f"{asset_prefix}assets/atlases/backgrounds.atlas.json"
    portrait_atlas = f"{asset_prefix}assets/atlases/portraits.atlas.json"

    # ---- Title screen ----
    title_rule_row = stack([
        stack([], width=340, height=TITLE_RULE_H),
        rule("title_rule", 220, TITLE_RULE_H),
        stack([], width=340, height=TITLE_RULE_H),
    ], direction="row", width=900, height=TITLE_RULE_H, gap=0)
    title_card = stack([
        txt(ui["subtitle"], 30, 900, TITLE_SUBTITLE_H),
        txt(ui["title"], 66, 900, TITLE_HEADING_H),
        title_rule_row,
        txt(ui["tagline"], 32, 900, TITLE_TAGLINE_H),
    ], width=TITLE_CARD_W, padding=TITLE_CARD_PAD, gap=TITLE_CARD_GAP, name="title_card")

    footer_subtitle = stack([
        txt(ui["footer"], 30, 912, 56),
    ], width=968, height=76, padding=[28, 10, 28, 10],
        fill=[PARCHMENT[0], PARCHMENT[1], PARCHMENT[2], 0.90],
        corner_radius=14, border=WOOD_DARK, border_width=3, name="footer_card")

    title_screen = stack([
        title_card,
        stack([], height=TITLE_BRIDGE_GAP_H, width=968),
        button("start_btn", ui["start"], 968, TITLE_BTN_H),
        button("continue_btn", ui["continue"], 968, TITLE_BTN_H, disabled=False),
        button("endings_btn", ui["endings_btn"], 968, TITLE_BTN_H),
        button("footer_btn", ui["about"], 968, TITLE_BTN_H),
        button("settings_btn", ui["settings_btn"], 968, TITLE_BTN_H),
        stack([], height=28, width=968),
        footer_subtitle,
    ], width=1080, height=2400, padding=[56, TITLE_CARD_TOP, 56, 64],
        gap=TITLE_SCREEN_GAP, name="title_screen")

    # ---- Gameplay screen ----
    top_row = stack([
        button("exit_btn", ui["exit_btn"], 234, 76),
        button("characters_btn", ui["characters_btn"], 266, 76),
        button("journal_btn", ui["journal_btn"], 244, 76),
        button("mute_btn", ui["mute_on"], 232, 76),
    ], direction="row", width=1024, height=76, gap=16)
    meta_row = stack([
        txt(sc0["location"], 24, 370, 48, name="location_label"),
        txt(b["act_names"][0], 24, 400, 48, name="act_label"),
        txt(b["day_labels"][0], 26, 230, 48, name="day_label"),
    ], direction="row", width=1024, height=48, gap=12)
    top_bar = stack([
        top_row,
        meta_row,
    ], width=1080, height=164, padding=[28, 18, 28, 14], gap=8,
        fill=[PARCHMENT[0], PARCHMENT[1], PARCHMENT[2], 0.97],
        border=WOOD_DARK, border_width=5,
        shadow_offset=[0, 4], shadow_feather=12, shadow_strength=0.30, name="top_bar")

    choices_hint_wrap = stack([
        txt(ui["hint_choose"], 32, 952, 46, name="choices_hint"),
    ], width=1000, height=62, padding=[24, 8, 24, 8],
        fill=[PARCHMENT[0], PARCHMENT[1], PARCHMENT[2], 0.95],
        corner_radius=14, border=WOOD_DARK, border_width=3, name="choices_hint_wrap")

    choices_wrap = stack([
        choices_hint_wrap,
        button("choice_1", "", 1000, 130),
        button("choice_2", "", 1000, 130),
        button("choice_3", "", 1000, 130),
        button("choice_4", "", 1000, 130),
    ], width=1080, height=682, padding=[40, 14, 40, 14], gap=16, name="choices_wrap")

    timer_seconds_labels = b.get("timer_seconds_labels") or ["16 " + ui["timer_seconds_suffix"]]
    timer_wrap = stack([
        stack([], width=200, height=40),
        txt(b.get("timer_default_label", ui["timer_expired_hint"]), 26, 480, 40, name="timer_label"),
        txt(timer_seconds_labels[16], 26, 200, 40, name="timer_seconds_label"),
    ], direction="row", width=1000, height=48, padding=[40, 4, 40, 4], gap=20,
        fill=[PARCHMENT[0], PARCHMENT[1], PARCHMENT[2], 0.95],
        corner_radius=12, border=WOOD_DARK, border_width=3, name="timer_wrap")
    timer_row = stack([
        timer_wrap,
    ], direction="row", width=1080, height=48, padding=[40, 0, 40, 0], gap=0, name="timer_row")

    dialogue_nav_row = stack([
        button("beat_next_btn", ui["beat_next"], 250, 68),
        txt("", 28, 404, 68, name="beat_counter_label"),
        button("beat_prev_btn", ui["beat_prev"], 250, 68),
    ], direction="row", width=1080, height=68, padding=[72, 0, 72, 0], gap=16, name="dialogue_nav_row")

    game_screen = stack([
        top_bar,
        stack([], height=1318, width=1080),
        dialogue_nav_row,
        stack([], height=26, width=1080),
        timer_row,
        stack([], height=26, width=1080, name="timer_bar_spacer"),
        choices_wrap,
        stack([], height=68, width=1080),
    ], width=1080, height=2400, padding=[0, 0, 0, 0], gap=0, name="game_screen")

    # ---- Journal screen ----
    journal_rule_row = stack([
        stack([], width=392, height=5),
        rule("journal_rule", 200, 5),
        stack([], width=392, height=5),
    ], direction="row", width=984, height=5, gap=0)
    journal_nav_row = stack([
        button("journal_next_btn", ui["journal_next"], 300, 88, disabled=False),
        txt("", 30, 352, 88, name="journal_page_label"),
        button("journal_prev_btn", ui["journal_prev"], 300, 88, disabled=False),
    ], direction="row", width=984, height=88, gap=16)
    journal_screen = stack([
        txt(ui["journal_title"], 50, 984, 76),
        journal_rule_row,
        stack([], width=984, height=1816),
        journal_nav_row,
        button("journal_close_btn", ui["journal_close"], 984, 104),
    ], width=1080, height=2400, padding=[48, 88, 48, 64], gap=16, name="journal_screen")

    # ---- Dossier screen (reuses world-space parchment notebook frame) ----
    dossier_rule_row = stack([
        stack([], width=392, height=5),
        rule("dossier_rule", 200, 5),
        stack([], width=392, height=5),
    ], direction="row", width=984, height=5, gap=0)
    dossier_nav_row = stack([
        button("dossier_next_btn", ui["dossier_next"], 300, 88, disabled=False),
        txt("", 30, 352, 88, name="dossier_page_label"),
        button("dossier_prev_btn", ui["dossier_prev"], 300, 88, disabled=False),
    ], direction="row", width=984, height=88, gap=16)
    dossier_screen = stack([
        txt(ui["dossier_title"], 50, 984, 76),
        dossier_rule_row,
        stack([], width=984, height=1816),
        dossier_nav_row,
        button("dossier_close_btn", ui["dossier_close"], 984, 104),
    ], width=1080, height=2400, padding=[48, 88, 48, 64], gap=16, name="dossier_screen")

    # ---- About screen (reuses world-space parchment notebook frame) ----
    about_rule_row = stack([
        stack([], width=392, height=5),
        rule("about_rule", 200, 5),
        stack([], width=392, height=5),
    ], direction="row", width=984, height=5, gap=0)
    about_screen = stack([
        txt(ui["about_title"], 50, 984, 76),
        about_rule_row,
        stack([], width=984, height=1816),
        button("about_close_btn", ui["about_close"], 984, 104),
    ], width=1080, height=2400, padding=[48, 88, 48, 64], gap=16, name="about_screen")

    # ---- Settings screen (audio levels, mute, crisis timer) ----
    settings_rule_row = stack([
        stack([], width=392, height=5),
        rule("settings_rule", 200, 5),
        stack([], width=392, height=5),
    ], direction="row", width=984, height=5, gap=0)

    def settings_stepper_row(inc_name, dec_name, val_box_name, val_name, initial_text):
        val_box = stack([
            txt(initial_text, 42, 472, 112, name=val_name),
        ], width=512, height=112, padding=[20, 0, 20, 0],
            fill=[PARCHMENT[0], PARCHMENT[1], PARCHMENT[2], 0.93],
            corner_radius=14, border=WOOD_DARK, border_width=4, name=val_box_name)
        return stack([
            button(inc_name, ui["settings_inc"], 220, 112),
            val_box,
            button(dec_name, ui["settings_dec"], 220, 112),
        ], direction="row", width=984, height=112, gap=16)

    settings_screen = stack([
        txt(ui["settings_title"], 50, 984, 76),
        settings_rule_row,
        stack([], width=984, height=100),
        txt(ui["settings_ambience_label"], 38, 984, 60),
        settings_stepper_row(
            "settings_ambience_inc_btn",
            "settings_ambience_dec_btn",
            None,
            "settings_ambience_val",
            b["volume_labels"]["80"],
        ),
        stack([], width=984, height=20),
        txt(ui["settings_sfx_label"], 38, 984, 60),
        settings_stepper_row(
            "settings_sfx_inc_btn",
            "settings_sfx_dec_btn",
            None,
            "settings_sfx_val",
            b["volume_labels"]["90"],
        ),
        stack([], width=984, height=20),
        txt(ui["font_size_label"], 38, 984, 60),
        settings_stepper_row(
            "font_inc_btn",
            "font_dec_btn",
            "font_size_wrap",
            "font_size_label",
            b["font_scale_labels"]["100"],
        ),
        stack([], width=984, height=60),
        button("settings_mute_btn", ui["settings_mute_on"], 984, 132),
        stack([], width=984, height=12),
        button("timer_toggle_btn", ui["timer_toggle_on"], 984, 132),
        stack([], width=984, height=20),
        button("settings_close_btn", ui["settings_close"], 984, 112),
    ], width=1080, height=2400, padding=[48, 88, 48, 64], gap=16, name="settings_screen")

    # ---- Ending screen (3 unified pages: summary / analysis / glossary) ----
    ending_rule_row = stack([
        stack([], width=392, height=5),
        rule("ending_rule", 200, 5),
        stack([], width=392, height=5),
    ], direction="row", width=984, height=5, gap=0)
    ending_header = stack([
        txt(ui["ending_kicker"], 28, 984, 42),
        txt("", 50, 984, 76, name="ending_title"),
        ending_rule_row,
    ], width=984, gap=8, name="ending_header")
    ending_page_nav_row = stack([
        button("ending_next_btn", ui["ending_next"], 300, 88, disabled=False),
        txt("", 30, 352, 88, name="ending_page_label"),
        button("ending_prev_btn", ui["ending_prev"], 300, 88, disabled=False),
    ], direction="row", width=984, height=88, gap=16)
    ending_nav_row = stack([
        button("ending_title_btn", ui["to_title"], 484, 88),
        button("ending_restart_btn", ui["restart"], 484, 88),
    ], direction="row", width=984, height=88, gap=16)
    ending_screen = stack([
        ending_header,
        stack([], width=984, height=1810),
        ending_page_nav_row,
        ending_nav_row,
    ], width=1080, height=2400, padding=[48, 52, 48, 64], gap=16, name="ending_screen")

    # ---- Endings gallery screen (6 fixed canonical slots, exact ؟؟؟ when locked) ----
    endings_rule_row = stack([
        stack([], width=392, height=5),
        rule("endings_rule", 200, 5),
        stack([], width=392, height=5),
    ], direction="row", width=984, height=5, gap=0)
    endings_slots_col = stack([
        button(f"ending_slot_{i}", "؟؟؟", 936, 250) for i in range(1, 7)
    ], direction="column", width=984, padding=[24, 0, 24, 0], gap=24, name="endings_slots_col")
    endings_screen = stack([
        txt(ui["endings_title"], 50, 984, 76),
        endings_rule_row,
        stack([], width=984, height=76),
        endings_slots_col,
        stack([], width=984, height=88),
        button("endings_close_btn", ui["endings_close"], 984, 104),
    ], width=1080, height=2400, padding=[48, 88, 48, 64], gap=16, name="endings_screen")

    # ---- Ending detail / locked modal screen (scroll + close over world parchment) ----
    ending_modal_rule_row = stack([
        stack([], width=392, height=5),
        rule("ending_modal_rule", 200, 5),
        stack([], width=392, height=5),
    ], direction="row", width=984, height=5, gap=0)
    ending_modal_nav_row = stack([
        button("ending_modal_down_btn", ui["ending_modal_down"], 300, 88, disabled=False),
        txt("", 30, 352, 88, name="ending_modal_scroll_label"),
        button("ending_modal_up_btn", ui["ending_modal_up"], 300, 88, disabled=False),
    ], direction="row", width=984, height=88, gap=16)
    ending_modal_screen = stack([
        txt(ui["endings_title"], 50, 984, 76),
        ending_modal_rule_row,
        stack([], width=984, height=1816),
        ending_modal_nav_row,
        button("ending_modal_close_btn", ui["ending_modal_close"], 984, 104),
    ], width=1080, height=2400, padding=[48, 88, 48, 64], gap=16, name="ending_modal_screen")

    ui_doc = {
        "theme": {
            "bg": PARCHMENT,
            "surface": PARCHMENT_BTN,
            "surface_pressed": PARCHMENT_PRESS,
            "surface_disabled": PARCHMENT_DIS,
            "text": INK_BROWN,
            "text_disabled": INK_DISABLED,
            "accent": BRICK,
            "border": WOOD_DARK,
            "scrim": SCRIM_WARM,
            "corner_radius": 14,
            "border_width": 5,
            "spacing": 10,
            "font_size": 46,
            "font_scale": 1.0,
            "shadow_feather": 10,
        },
        "root": stack([
            title_screen,
            game_screen,
            journal_screen,
            dossier_screen,
            about_screen,
            settings_screen,
            endings_screen,
            ending_modal_screen,
            ending_screen,
        ], width=1080, height=2400, padding=[0, 0, 0, 0], gap=0),
    }

    # ---- World entities ----
    text_entities = [
        entity(20, "font_probe", {
            "ScreenSpace": {},
            "Transform": {"x": 0.0, "y": 0.0},
            "TextMsdf": {"font": font_path, "text": ".", "size": 24.0, "color": [0.0, 0.0, 0.0, 0.0],
                         "z_layer": 0.0, "align": "left"},
        }),
        entity(30, "speaker_txt", {
            "ScreenSpace": {},
            "Transform": {"x": 992.0, "y": 1108.0},
            "TextMsdf": {"font": font_path, "text": ".", "size": 38.0,
                         "color": [BRICK[0], BRICK[1], BRICK[2], 0.0],
                         "z_layer": 9.0, "align": "right"},
        }),
        entity(37, "hint_txt", {
            "ScreenSpace": {},
            "Transform": {"x": 540.0, "y": 1536.0},
            "TextMsdf": {"font": font_path, "text": ".", "size": 28.0,
                         "color": [WOOD_DARK[0], WOOD_DARK[1], WOOD_DARK[2], 0.0],
                         "z_layer": 9.0, "align": "center"},
        }),
    ]
    for i in range(6):
        text_entities.append(entity(31 + i, f"line_{i + 1}", {
            "ScreenSpace": {},
            "Transform": {"x": 992.0, "y": 1166.0 + i * 62.0},
            "TextMsdf": {"font": font_path, "text": ".", "size": 48.0,
                         "color": [INK_BROWN[0], INK_BROWN[1], INK_BROWN[2], 0.0],
                         "z_layer": 9.0, "align": "right"},
        }))

    # World-space Journal parchment notebook frame & right-aligned RTL entries
    journal_entities = [
        entity(50, "journal_outer_bg", {
            "ScreenSpace": {},
            "Transform": {"x": 540.0, "y": 1200.0},
            "ShapeSdf": {"shape": "rounded_rect", "size": [1080.0, 2400.0],
                         "corner_radius": 0.0,
                         "fill": [PARCHMENT[0], PARCHMENT[1], PARCHMENT[2], 0.0],
                         "border": [WOOD_DARK[0], WOOD_DARK[1], WOOD_DARK[2], 0.0],
                         "border_width": 6.0, "z_layer": 14.0},
        }),
        entity(51, "journal_frame", {
            "ScreenSpace": {},
            "Transform": {"x": 540.0, "y": 1110.0},
            "ShapeSdf": {"shape": "rounded_rect", "size": [984.0, 1780.0],
                         "corner_radius": 18.0,
                         "fill": [PARCHMENT_BTN[0], PARCHMENT_BTN[1], PARCHMENT_BTN[2], 0.0],
                         "border": [WOOD_DARK[0], WOOD_DARK[1], WOOD_DARK[2], 0.0],
                         "border_width": 5.0,
                         "shadow_feather": 16.0, "shadow_offset": [0.0, 6.0],
                         "shadow_strength": 0.0, "z_layer": 14.5},
        }),
        entity(52, "journal_frame_inner", {
            "ScreenSpace": {},
            "Transform": {"x": 540.0, "y": 1110.0},
            "ShapeSdf": {"shape": "rounded_rect", "size": [960.0, 1756.0],
                         "corner_radius": 12.0,
                         "fill": [0.0, 0.0, 0.0, 0.0],
                         "border": [WOOD_TRIM[0], WOOD_TRIM[1], WOOD_TRIM[2], 0.0],
                         "border_width": 2.5, "z_layer": 14.8},
        }),
    ]
    for i in range(3):
        journal_entities.append(entity(53 + i, f"journal_div_{i + 1}", {
            "ScreenSpace": {},
            "Transform": {"x": 540.0, "y": 500.0 + i * 380.0},
            "ShapeSdf": {"shape": "rounded_rect", "size": [888.0, 2.0],
                         "corner_radius": 1.0,
                         "fill": [WOOD_TRIM[0], WOOD_TRIM[1], WOOD_TRIM[2], 0.0],
                         "border": [0.0, 0.0, 0.0, 0.0], "border_width": 0.0,
                         "z_layer": 16.0},
        }))
    for i in range(4):
        journal_entities.append(entity(60 + i, f"journal_hdr_{i + 1}", {
            "ScreenSpace": {},
            "Transform": {"x": 980.0, "y": 296.0 + i * 380.0},
            "TextMsdf": {"font": font_path, "text": ".", "size": 36.0,
                         "color": [BRICK[0], BRICK[1], BRICK[2], 0.0],
                         "z_layer": 18.0, "align": "right"},
        }))
    for i in range(12):
        journal_entities.append(entity(64 + i, f"journal_body_{i + 1}", {
            "ScreenSpace": {},
            "Transform": {"x": 980.0, "y": 350.0 + i * 56.0},
            "TextMsdf": {"font": font_path, "text": ".", "size": 38.0,
                         "color": [INK_BROWN[0], INK_BROWN[1], INK_BROWN[2], 0.0],
                         "z_layer": 18.0, "align": "right"},
        }))
    # Ending Page 2 dynamic state badges + bipolar center-origin meter bars
    for i in range(4):
        by = 268.0 + i * 422.0
        journal_entities.append(entity(76 + i, f"axis_state_{i + 1}", {
            "ScreenSpace": {},
            "Transform": {"x": 100.0, "y": by + 42.0},
            "TextMsdf": {"font": font_path, "text": ".", "size": 28.0,
                         "color": [WOOD_DARK[0], WOOD_DARK[1], WOOD_DARK[2], 0.0],
                         "z_layer": 18.0, "align": "left"},
        }))
        journal_entities.append(entity(80 + i, f"axis_track_{i + 1}", {
            "ScreenSpace": {},
            "Transform": {"x": 540.0, "y": by + 122.0},
            "ShapeSdf": {"shape": "rounded_rect", "size": [880.0, 22.0],
                         "corner_radius": 11.0,
                         "fill": [PARCHMENT_DIS[0], PARCHMENT_DIS[1], PARCHMENT_DIS[2], 0.0],
                         "border": [WOOD_DARK[0], WOOD_DARK[1], WOOD_DARK[2], 0.0],
                         "border_width": 2.5, "z_layer": 16.2},
        }))
        journal_entities.append(entity(84 + i, f"axis_fill_{i + 1}", {
            "ScreenSpace": {},
            "Transform": {"x": 540.0, "y": by + 122.0},
            "ShapeSdf": {"shape": "rounded_rect", "size": [22.0, 22.0],
                         "corner_radius": 11.0,
                         "fill": [BRICK[0], BRICK[1], BRICK[2], 0.0],
                         "border": [0.0, 0.0, 0.0, 0.0], "border_width": 0.0,
                         "z_layer": 16.6},
        }))
        journal_entities.append(entity(88 + i, f"axis_tick_{i + 1}", {
            "ScreenSpace": {},
            "Transform": {"x": 540.0, "y": by + 122.0},
            "ShapeSdf": {"shape": "rounded_rect", "size": [4.0, 38.0],
                         "corner_radius": 2.0,
                         "fill": [WOOD_DARK[0], WOOD_DARK[1], WOOD_DARK[2], 0.0],
                         "border": [0.0, 0.0, 0.0, 0.0], "border_width": 0.0,
                         "z_layer": 17.0},
        }))

    # Transient parchment toast banner below top_bar (y=186..386, clear of portraits at y>=447)
    notify_entities = [
        entity(92, "notify_bg", {
            "ScreenSpace": {},
            "Transform": {"x": 540.0, "y": 236.0},
            "ShapeSdf": {"shape": "rounded_rect", "size": [960.0, 88.0],
                         "corner_radius": 16.0,
                         "fill": [PARCHMENT[0], PARCHMENT[1], PARCHMENT[2], 0.0],
                         "border": [WOOD_DARK[0], WOOD_DARK[1], WOOD_DARK[2], 0.0],
                         "border_width": 4.0,
                         "shadow_feather": 14.0, "shadow_offset": [0.0, 5.0],
                         "shadow_strength": 0.0, "z_layer": 20.0},
        }),
        entity(93, "notify_accent", {
            "ScreenSpace": {},
            "Transform": {"x": 1004.0, "y": 236.0},
            "ShapeSdf": {"shape": "rounded_rect", "size": [8.0, 56.0],
                         "corner_radius": 4.0,
                         "fill": [BRICK[0], BRICK[1], BRICK[2], 0.0],
                         "border": [0.0, 0.0, 0.0, 0.0], "border_width": 0.0,
                         "z_layer": 21.0},
        }),
    ]
    for i in range(3):
        notify_entities.append(entity(94 + i, f"notify_line_{i + 1}", {
            "ScreenSpace": {},
            "Transform": {"x": 982.0, "y": 236.0 + i * 38.0},
            "TextMsdf": {"font": font_path, "text": ".", "size": 30.0 if i == 0 else 28.0,
                         "color": [BRICK[0], BRICK[1], BRICK[2], 0.0] if i == 0 else [INK_BROWN[0], INK_BROWN[1], INK_BROWN[2], 0.0],
                         "z_layer": 22.0, "align": "right"},
        }))

    timer_entities = [
        entity(97, "timer_bar_track", {
            "ScreenSpace": {},
            "Transform": {"x": 540.0, "y": 1637.0},
            "ShapeSdf": {"shape": "rounded_rect", "size": [880.0, 14.0],
                         "corner_radius": 7.0,
                         "fill": [0.24, 0.15, 0.09, 0.0],
                         "border": [0.36, 0.23, 0.13, 0.0],
                         "border_width": 2.0, "z_layer": 10.0},
        }),
        entity(98, "timer_bar_fill", {
            "ScreenSpace": {},
            "Transform": {"x": 540.0, "y": 1637.0},
            "ShapeSdf": {"shape": "rounded_rect", "size": [8.0, 8.0],
                         "corner_radius": 4.0,
                         "fill": [0.784, 0.608, 0.329, 0.0],
                         "border": [0.0, 0.0, 0.0, 0.0], "border_width": 0.0,
                         "z_layer": 10.5},
        }),
    ]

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
                "SpriteRenderer": {"atlas": bg_atlas, "frame": "bg_station_rain",
                                   "color": [1.0, 1.0, 1.0, 1.0], "z_layer": -10.0},
            }),
            entity(11, "portrait", {
                "ScreenSpace": {},
                "Transform": {"x": 540.0, "y": 735.0, "scale_x": 2.25, "scale_y": 2.25},
                "SpriteRenderer": {"atlas": portrait_atlas, "frame": "yusuf_neutral",
                                   "color": [1.0, 1.0, 1.0, 0.0], "z_layer": 3.0},
            }),
            entity(99, "modal_portrait", {
                "ScreenSpace": {},
                "Transform": {"x": 200.0, "y": 360.0, "scale_x": 0.72, "scale_y": 0.72},
                "SpriteRenderer": {"atlas": portrait_atlas, "frame": "yusuf_neutral",
                                   "color": [1.0, 1.0, 1.0, 0.0], "z_layer": 18.5},
            }),
            entity(12, "mood_scrim", {
                "ScreenSpace": {},
                "Transform": {"x": 540.0, "y": 1200.0},
                "ShapeSdf": {"shape": "rounded_rect", "size": [1080.0, 2400.0],
                             "corner_radius": 0.0, "fill": [0.0, 0.0, 0.0, 0.0],
                             "border": [0.0, 0.0, 0.0, 0.0], "border_width": 0.0,
                             "z_layer": 4.5},
                "Material2d": {
                    "shader": f"{asset_prefix}assets/shaders/tension_vignette.wgsl",
                    "params": [0.0] * 16,
                },
            }),
            entity(16, "title_card_bg", {
                "ScreenSpace": {},
                "Transform": {"x": 540.0, "y": TITLE_CARD_CENTER_Y},
                "ShapeSdf": {"shape": "rounded_rect", "size": [float(TITLE_CARD_W), float(TITLE_CARD_H)],
                             "corner_radius": 18.0,
                             "fill": [PARCHMENT[0], PARCHMENT[1], PARCHMENT[2], 0.93],
                             "border": [WOOD_DARK[0], WOOD_DARK[1], WOOD_DARK[2], 1.0],
                             "border_width": 5.0,
                             "shadow_feather": 16.0, "shadow_offset": [0.0, 6.0],
                             "shadow_strength": 0.35, "z_layer": 2.0},
            }),
            entity(13, "dialogue_card", {
                "ScreenSpace": {},
                "Transform": {"x": 540.0, "y": 1310.0},
                "ShapeSdf": {"shape": "rounded_rect", "size": [1000.0, 520.0],
                             "corner_radius": 20.0,
                             "fill": [PARCHMENT[0], PARCHMENT[1], PARCHMENT[2], 0.0],
                             "border": [WOOD_DARK[0], WOOD_DARK[1], WOOD_DARK[2], 0.0],
                             "border_width": 8.0,
                             "shadow_feather": 20.0, "shadow_offset": [0.0, 8.0],
                             "shadow_strength": 0.0, "z_layer": 6.0},
            }),
            entity(15, "dialogue_card_inner", {
                "ScreenSpace": {},
                "Transform": {"x": 540.0, "y": 1310.0},
                "ShapeSdf": {"shape": "rounded_rect", "size": [976.0, 496.0],
                             "corner_radius": 14.0,
                             "fill": [0.0, 0.0, 0.0, 0.0],
                             "border": [WOOD_TRIM[0], WOOD_TRIM[1], WOOD_TRIM[2], 0.0],
                             "border_width": 2.5,
                             "z_layer": 6.5},
            }),
            entity(14, "card_accent", {
                "ScreenSpace": {},
                "Transform": {"x": 922.0, "y": 1128.0},
                "ShapeSdf": {"shape": "rounded_rect", "size": [140.0, 5.0],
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
        ] + text_entities + journal_entities + notify_entities + timer_entities,
        "ui": ui_doc,
        "tweens": [],
        "transitions": [],
        "particle_emitters": [],
    }
    return scene


def build():
    b = json.loads(BAKED.read_text(encoding="utf-8"))
    for out_path, prefix in [(OUT_ROOT, ""), (OUT_SCENES, "../")]:
        scene = build_scene(b, prefix)
        out_path.parent.mkdir(parents=True, exist_ok=True)
        out_path.write_text(json.dumps(scene, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
        print(f"wrote {out_path} ({out_path.stat().st_size} B)")


if __name__ == "__main__":
    build()
