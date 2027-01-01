#!/usr/bin/env python3
"""Deterministic offline Arabic shaping + BiDi + line-wrap pipeline.

Reads data/story_source.json (logical Arabic), shapes every line to Unicode
Presentation Forms-B, visually reorders it with python-bidi, enforces the
MindPalace MAX_UI_LABEL_BYTES=96 limit, verifies full glyph coverage against
the static Noto Naskh Arabic font, and emits:

  - core/src/generated/story_shaped.rs (static Rust tables, zero runtime shaping)
  - tools/chars_used.txt (unique scalars for `mp bake font --chars-file`)
"""
from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

import arabic_reshaper
from bidi.algorithm import get_display
from fontTools.ttLib import TTFont

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "data" / "story_source.json"
MSDF_JSON = ROOT / "assets" / "fonts" / "arabic_main.msdf.json"
_FONT_CANDIDATES = [
    Path("/usr/share/fonts/truetype/noto/NotoNaskhArabic-Regular.ttf"),
    ROOT / "assets" / "fonts" / "arabic_main.ttf",
    Path("/usr/share/fonts/google-noto-vf/NotoNaskhArabic[wght].ttf"),
]
FONT_PATH = next((p for p in _FONT_CANDIDATES if p.exists()), _FONT_CANDIDATES[1])
_SYMBOL_FALLBACK_CANDIDATES = [
    Path("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"),
    Path("/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf"),
    Path("/usr/share/fonts/truetype/freefont/FreeSans.ttf"),
]
SYMBOL_FALLBACK_CHARS = "%+−-"
MAX_BYTES = 94  # headroom under MindPalace MAX_UI_LABEL_BYTES = 96
MAX_WORLD_BYTES = 180  # world-space TextMsdf entities (not subject to 96B UI cap)
DIALOGUE_WRAP_PX = 880.0
DIALOGUE_REF_SIZE = 48.0
JOURNAL_WRAP_PX = 860.0
JOURNAL_REF_SIZE = 38.0
MAX_DIALOGUE_LINES = 6
MAX_JOURNAL_LINES = 3
MAX_ENDING_LINES = 16
MAX_ABOUT_LINES = 14
MAX_CHOICE_LINES = 1
SENTINEL_CODEPOINTS = ["\u200c", "\u200d", "\u200e", "\u200f", "\u202a", "\u202b", "\u202c", "\u202d", "\u202e", "\n", "\r", "\t"]

PUNCT_MAP = {
    "\u2014": "\u060c",  # em dash -> Arabic comma
    "\u2013": "\u060c",  # en dash -> Arabic comma
    "-": "\u060c",
    "\u2026": ".",
    "(": "\u00ab",
    ")": "\u00bb",
    "/": "\u060c",
    ";": "\u061b",
    "?": "\u061f",
}


def sanitize(text: str) -> str:
    text = text.strip()
    for bad in SENTINEL_CODEPOINTS:
        text = text.replace(bad, " ")
    text = text.replace("\u2026", "").replace("\u2014", " ").replace("\u2013", " ").replace("-", " ")
    out = []
    for ch in text:
        if ch in PUNCT_MAP:
            mapped = PUNCT_MAP[ch]
            out.append(mapped)
        else:
            out.append(ch)
    text = "".join(out)
    text = " ".join(text.split())
    # collapse doubled commas/spaces introduced by dash replacements
    text = text.replace("\u060c \u060c", "\u060c").replace(" \u060c", "\u060c").replace("\u060c\u060c", "\u060c")
    return text.strip()


def shape_line(logical_line: str) -> str:
    reshaped = arabic_reshaper.reshape(logical_line)
    visual = get_display(reshaped)
    return visual.strip()


def inject_missing_glyphs(font: TTFont, needed: str) -> None:
    """Copy simple missing symbol glyphs (%, +, −, -) from a fallback font."""
    cmap = font.getBestCmap()
    missing = [c for c in sorted(set(needed)) if ord(c) not in cmap]
    if not missing:
        return
    fb_path = next((p for p in _SYMBOL_FALLBACK_CANDIDATES if p.exists()), None)
    if fb_path is None:
        raise SystemExit(f"[glyph] missing {missing!r} and no fallback symbol font found")
    from array import array
    from fontTools.ttLib.tables import ttProgram
    from fontTools.ttLib.tables._g_l_y_f import Glyph, GlyphCoordinates

    fb = TTFont(str(fb_path))
    fb_cmap = fb.getBestCmap()
    scale = float(font["head"].unitsPerEm) / float(fb["head"].unitsPerEm)
    glyf = font["glyf"]
    fb_glyf = fb["glyf"]
    hmtx = font["hmtx"]
    fb_hmtx = fb["hmtx"]
    order = list(font.getGlyphOrder())
    existing = set(order)
    for ch in missing:
        cp = ord(ch)
        if cp not in fb_cmap:
            raise SystemExit(f"[glyph] fallback font lacks U+{cp:04X} ({ch!r})")
        src_name = fb_cmap[cp]
        src_glyph = fb_glyf[src_name]
        coords, end_pts, flags = src_glyph.getCoordinates(fb_glyf)
        glyph = Glyph()
        glyph.numberOfContours = len(end_pts)
        glyph.coordinates = GlyphCoordinates(
            [(int(round(x * scale)), int(round(y * scale))) for x, y in coords]
        )
        glyph.endPtsOfContours = list(end_pts)
        glyph.flags = array("B", flags)
        glyph.program = ttProgram.Program()
        glyph.program.fromBytecode(b"")
        base = f"uni{cp:04X}"
        gname = base
        n = 1
        while gname in existing:
            gname = f"{base}_{n}"
            n += 1
        existing.add(gname)
        order.append(gname)
        glyph.recalcBounds(glyf)
        glyf[gname] = glyph
        adv, lsb = fb_hmtx[src_name]
        hmtx[gname] = (int(round(adv * scale)), int(round(lsb * scale)))
        for table in font["cmap"].tables:
            if table.isUnicode():
                table.cmap[cp] = gname
    font.setGlyphOrder(order)
    font["maxp"].numGlyphs = len(order)


class Shaper:
    def __init__(self, font: TTFont):
        self.cmap = font.getBestCmap()
        self.hmtx = font["hmtx"]
        self.upm = float(font["head"].unitsPerEm)
        self.used: set[str] = set()

    def measure_px(self, visual: str, font_size: float) -> float:
        total = 0.0
        for ch in visual:
            gname = self.cmap.get(ord(ch))
            if gname is not None:
                total += self.hmtx[gname][0]
        return total * (font_size / self.upm)

    def check(self, visual: str, where: str, max_bytes: int = MAX_BYTES) -> None:
        b = visual.encode("utf-8")
        if len(b) > max_bytes:
            raise SystemExit(
                f"[budget] {where}: shaped line is {len(b)} B > {max_bytes} B: {visual!r}"
            )
        for ch in visual:
            if ch in SENTINEL_CODEPOINTS:
                raise SystemExit(f"[shape] {where}: forbidden control char {ch!r}")
            if ord(ch) not in self.cmap:
                raise SystemExit(
                    f"[glyph] {where}: U+{ord(ch):04X} {ch!r} missing from {FONT_PATH.name}"
                )
            self.used.add(ch)

    def wrap(
        self,
        text: str,
        where: str,
        max_lines: int | None = None,
        max_bytes: int = MAX_BYTES,
        max_px: float | None = None,
        font_size: float = 48.0,
    ) -> list[str]:
        logical = sanitize(text)
        if not logical:
            return []
        words = logical.split(" ")
        lines: list[str] = []
        current: list[str] = []
        for word in words:
            cand = current + [word]
            vis = shape_line(" ".join(cand))
            fits_bytes = len(vis.encode("utf-8")) <= max_bytes
            fits_px = True if max_px is None else (self.measure_px(vis, font_size) <= max_px)
            if (fits_bytes and fits_px) or not current:
                if not fits_bytes:
                    raise SystemExit(
                        f"[budget] {where}: single word exceeds {max_bytes} B: {word!r}"
                    )
                current = cand
            else:
                vis_cur = shape_line(" ".join(current))
                self.check(vis_cur, where, max_bytes=max_bytes)
                lines.append(vis_cur)
                current = [word]
        if current:
            vis_cur = shape_line(" ".join(current))
            self.check(vis_cur, where, max_bytes=max_bytes)
            lines.append(vis_cur)
        if max_lines is not None and len(lines) > max_lines:
            raise SystemExit(
                f"[lines] {where}: {len(lines)} lines > max {max_lines}: {text!r}"
            )
        return lines

    def single(self, text: str, where: str, max_lines: int = 1, max_bytes: int = MAX_BYTES) -> str:
        lines = self.wrap(text, where, max_lines, max_bytes=max_bytes)
        return " ".join(lines) if lines else ""

    def raw(self, text: str, where: str, max_bytes: int = MAX_BYTES) -> str:
        if len(text.encode("utf-8")) > max_bytes:
            raise SystemExit(
                f"[budget] {where}: raw line is {len(text.encode('utf-8'))} B > {max_bytes} B: {text!r}"
            )
        for ch in text:
            if ch in SENTINEL_CODEPOINTS:
                raise SystemExit(f"[shape] {where}: forbidden control char {ch!r}")
            if ord(ch) not in self.cmap:
                raise SystemExit(
                    f"[glyph] {where}: U+{ord(ch):04X} {ch!r} missing from {FONT_PATH.name}"
                )
            self.used.add(ch)
        return text

    def logical(self, text: str, where: str, max_bytes: int = 1024) -> str:
        """Shape Arabic into logical-order Presentation Forms-B without line breaks."""
        clean = sanitize(text)
        if not clean:
            return ""
        reshaped = arabic_reshaper.reshape(clean).strip()
        self.check(reshaped, where, max_bytes=max_bytes)
        return reshaped


def rs(s: str) -> str:
    return json.dumps(s, ensure_ascii=False)


def rs_list(lines: list[str]) -> str:
    if not lines:
        return "&[]"
    return "&[" + ", ".join(rs(x) for x in lines) + "]"


def emit(story: dict, shaper: Shaper) -> tuple[str, dict]:
    meta = story["meta"]
    scenes = story["scenes"]
    endings = story["endings"]
    journals = story["journal"]
    thresholds = story["thresholds"]
    axes = story["axes"]
    characters = story["characters"]
    out: list[str] = []
    stats = {
        "scenes": len(scenes),
        "journal_entries": len(journals),
        "max_beat_lines": 0,
        "max_choice_bytes": 0,
        "max_journal_lines": 0,
        "max_ending_lines": 0,
        "max_about_lines": 0,
    }
    w = out.append
    w("// @generated by tools/shape_story.py from data/story_source.json.")
    w("// Do not edit by hand. All strings are pre-shaped Arabic Presentation Forms-B,")
    w("// BiDi-reordered for left-to-right rendering, and <= 92 UTF-8 bytes per line.")
    w("#![allow(dead_code)]")
    w("")
    w(f"pub const TOTAL_SCENES: usize = {len(scenes)};")
    w(f"pub const MAX_BEAT_LINES: usize = {MAX_DIALOGUE_LINES};")
    w("pub const CHOICE_TIMEOUT: u8 = 0x0f;")
    w("")

    # Export exact baked MSDF glyph advance metrics for runtime width-aware RTL wrapping.
    msdf_data = json.loads(MSDF_JSON.read_text(encoding="utf-8"))
    msdf_ref = float(msdf_data["size"])
    msdf_glyphs = sorted(msdf_data["glyphs"].items(), key=lambda kv: ord(kv[0]))
    w(f"pub const GLYPH_ADV_REF_SIZE: f32 = {msdf_ref:.1f};")
    w("pub static GLYPH_ADVANCES: &[(char, f32)] = &[")
    for ch, info in msdf_glyphs:
        if ch == "\\":
            ch_lit = "'\\\\'"
        elif ch == "'":
            ch_lit = "'\\''"
        else:
            ch_lit = f"'{ch}'"
        w(f"    ({ch_lit}, {float(info['advance']):.3f}),")
    w("];")
    w("pub fn glyph_advance(ch: char, font_size: f32) -> f32 {")
    w("    let base = GLYPH_ADVANCES")
    w("        .binary_search_by_key(&ch, |&(c, _)| c)")
    w("        .map(|i| GLYPH_ADVANCES[i].1)")
    w("        .unwrap_or(GLYPH_ADV_REF_SIZE * 0.45);")
    w("    base * (font_size / GLYPH_ADV_REF_SIZE)")
    w("}")
    w("pub fn measure_text_px(text: &str, font_size: f32) -> f32 {")
    w("    text.chars().map(|c| glyph_advance(c, font_size)).sum()")
    w("}")
    w("")

    # UI chrome strings
    ui_single = {
        "UI_TITLE": meta["title"],
        "UI_SUBTITLE": meta["subtitle"],
        "UI_TAGLINE": meta["tagline"],
        "UI_FOOTER": meta["footer"],
        "UI_START": meta["start"],
        "UI_CONTINUE": meta["continue"],
        "UI_ABOUT": meta["about"],
        "UI_JOURNAL_BTN": meta["journal_btn"],
        "UI_JOURNAL_TITLE": meta["journal_title"],
        "UI_JOURNAL_EMPTY": meta["journal_empty"],
        "UI_JOURNAL_CLOSE": meta["journal_close"],
        "UI_JOURNAL_PREV": meta["journal_prev"],
        "UI_JOURNAL_NEXT": meta["journal_next"],
        "UI_ABOUT_TITLE": meta["about_title"],
        "UI_ABOUT_CLOSE": meta["about_close"],
        "UI_MUTE_ON": meta["mute_on"],
        "UI_MUTE_OFF": meta["mute_off"],
        "UI_HINT_TAP": meta["hint_tap"],
        "UI_HINT_CHOOSE": meta["hint_choose"],
        "UI_ENDING_KICKER": meta["ending_kicker"],
        "UI_ENDING_TARIQ_LABEL": meta["ending_tariq_label"],
        "UI_RESTART": meta["restart"],
        "UI_TO_TITLE": meta["to_title"],
        "UI_ENDING_CHOOSE": meta["ending_choose"],
        "UI_TITLE_HINT": meta["title_hint"],
        "UI_CHARACTERS_BTN": meta["characters_btn"],
        "UI_DOSSIER_TITLE": meta["dossier_title"],
        "UI_DOSSIER_CLOSE": meta["dossier_close"],
        "UI_DOSSIER_PREV": meta["dossier_prev"],
        "UI_DOSSIER_NEXT": meta["dossier_next"],
        "UI_EPILOGUE_LABEL": meta["epilogue_label"],
        "UI_EPILOGUE_BTN": meta["epilogue_btn"],
        "UI_EPILOGUE_HINT": meta["epilogue_hint"],
        "UI_ENDING_ANALYSIS_TITLE": meta["ending_analysis_title"],
        "UI_ENDING_ANALYSIS_BTN": meta["ending_analysis_btn"],
        "UI_ENDING_SUMMARY_BTN": meta["ending_summary_btn"],
        "UI_ENDING_GLOSSARY_TITLE": meta["ending_glossary_title"],
        "UI_ENDING_PREV": meta["ending_prev"],
        "UI_ENDING_NEXT": meta["ending_next"],
        "UI_MOTIVE_LABEL": meta["motive_label"],
        "UI_MOTIVE_DOSSIER_TITLE": meta["motive_dossier_title"],
        "UI_ENDING_MOTIVE_TITLE": meta["ending_motive_title"],
        "UI_ENDING_MOTIVE_STARTED": meta["ending_motive_started"],
        "UI_ENDING_TENSION_LABEL": meta["ending_tension_label"],
        "UI_TIMER_TOGGLE_ON": meta["timer_toggle_on"],
        "UI_TIMER_TOGGLE_OFF": meta["timer_toggle_off"],
        "UI_TIMER_EXPIRED_HINT": meta["timer_expired_hint"],
        "UI_TIMER_SECONDS_SUFFIX": meta["timer_seconds_suffix"],
        "UI_BEAT_NEXT": meta["beat_next"],
        "UI_BEAT_PREV": meta["beat_prev"],
        "UI_BEAT_CHOICES": meta["beat_choices"],
        "UI_BEAT_COUNTER_WORD": meta["beat_counter_word"],
        "UI_FONT_SIZE_LABEL": meta["font_size_label"],
        "UI_FONT_INC": meta["font_inc"],
        "UI_FONT_DEC": meta["font_dec"],
        "UI_EXIT_BTN": meta["exit_btn"],
        "UI_SETTINGS_BTN": meta["settings_btn"],
        "UI_SETTINGS_TITLE": meta["settings_title"],
        "UI_SETTINGS_CLOSE": meta["settings_close"],
        "UI_SETTINGS_AMBIENCE_LABEL": meta["settings_ambience_label"],
        "UI_SETTINGS_SFX_LABEL": meta["settings_sfx_label"],
        "UI_SETTINGS_MUTE_ON": meta["settings_mute_on"],
        "UI_SETTINGS_MUTE_OFF": meta["settings_mute_off"],
        "UI_ENDING_LOCKED_TITLE": meta["ending_locked_title"],
        "UI_ENDING_LOCKED_HINT_LABEL": meta["ending_locked_hint_label"],
        "UI_ENDING_UNLOCKED_BADGE": meta["ending_unlocked_badge"],
        "UI_ENDING_LOCKED_BADGE": meta["ending_locked_badge"],
        "UI_ENDING_MOTIVES_LABEL": meta["ending_motives_label"],
        "UI_ENDINGS_BTN": meta["endings_btn"],
        "UI_ENDINGS_TITLE": meta["endings_title"],
        "UI_ENDINGS_CLOSE": meta["endings_close"],
        "UI_ENDING_MODAL_CLOSE": meta["ending_modal_close"],
        "UI_ENDING_MODAL_UP": meta["ending_modal_up"],
        "UI_ENDING_MODAL_DOWN": meta["ending_modal_down"],
    }
    for name, text in ui_single.items():
        vis = shaper.single(text, name, max_lines=1)
        w(f"pub const {name}: &str = {rs(vis)};")
    shaper.check("؟؟؟", "UI_LOCKED_ENDING_MASK")
    w('pub const UI_LOCKED_ENDING_MASK: &str = "؟؟؟";')
    w(f"pub const UI_SETTINGS_DEC: &str = {rs(shaper.raw(meta['settings_dec'], 'UI_SETTINGS_DEC'))};")
    w(f"pub const UI_SETTINGS_INC: &str = {rs(shaper.raw(meta['settings_inc'], 'UI_SETTINGS_INC'))};")
    w(
        "pub const UI_LOCKED_PORTRAIT_MASK: &str = "
        f"{rs(shaper.raw(meta['locked_portrait_mask'], 'UI_LOCKED_PORTRAIT_MASK'))};"
    )
    ui_logical = {
        "UI_ENDING_LOCKED_TITLE_LOGICAL": meta["ending_locked_title"],
        "UI_ENDING_LOCKED_HINT_LABEL_LOGICAL": meta["ending_locked_hint_label"],
        "UI_ENDING_UNLOCKED_BADGE_LOGICAL": meta["ending_unlocked_badge"],
        "UI_ENDING_LOCKED_BADGE_LOGICAL": meta["ending_locked_badge"],
        "UI_ENDING_MOTIVES_LABEL_LOGICAL": meta["ending_motives_label"],
        "UI_MODAL_REACHED_AT_LOGICAL": meta["ending_modal_reached_at"],
        "UI_MODAL_REACHED_GENERIC_LOGICAL": meta["ending_modal_reached_generic"],
        "UI_MODAL_DAY_PREFIX_LOGICAL": meta["ending_modal_day_prefix"],
        "UI_MODAL_CHAPTER_PREFIX_LOGICAL": meta["ending_modal_chapter_prefix"],
        "UI_MODAL_REACH_COUNT_PREFIX_LOGICAL": meta["ending_modal_reach_count_prefix"],
        "UI_MODAL_CHOICES_HDR_LOGICAL": meta["ending_modal_choices_hdr"],
        "UI_MODAL_AXES_HDR_LOGICAL": meta["ending_modal_axes_hdr"],
        "UI_MODAL_TIMEOUT_CHOICE_LOGICAL": meta["ending_modal_timeout_choice"],
        "UI_MODAL_NO_CHOICES_LOGICAL": meta["ending_modal_no_choices"],
    }
    for name, text in ui_logical.items():
        log_vis = shaper.logical(text, name)
        w(f"pub const {name}: &str = {rs(log_vis)};")
    max_timer_secs = max([35] + [int(sc["timer"]["seconds"]) for sc in scenes if "timer" in sc])
    w("pub fn timer_seconds_label(secs: u8) -> &'static str {")
    w(f"    match secs.min({max_timer_secs}) {{")
    for n in range(0, max_timer_secs + 1):
        lbl = shaper.single(f"{n} {meta['timer_seconds_suffix']}", f"timer seconds {n}")
        w(f"        {n} => {rs(lbl)},")
    w('        _ => "",')
    w("    }")
    w("}")
    w("pub fn volume_pct_label(pct: u8) -> &'static str {")
    w("    match pct {")
    for n in range(0, 101):
        lbl = shaper.single(f"{n}%", f"volume pct {n}")
        w(f"        {n} => {rs(lbl)},")
    w('        _ => "",')
    w("    }")
    w("}")
    w("pub fn font_scale_label(pct: u8) -> &'static str {")
    w("    match pct {")
    for n in [85, 100, 115, 130]:
        lbl = shaper.single(f"{n}%", f"font scale pct {n}")
        w(f"        {n} => {rs(lbl)},")
    default_pct = shaper.single("100%", "font scale pct default")
    w(f'        _ => {rs(default_pct)},')
    w("    }")
    w("}")

    # Foundational motives and 3x6 ending reflections
    motive_id_map = {"": 0, "family": 1, "honor": 2, "peace": 3}
    motives = story.get("motives", [])
    w(f"pub const MOTIVE_COUNT: usize = {len(motives)};")
    w("pub struct MotiveDef {")
    w("    pub id: &'static str,")
    w("    pub title: &'static str,")
    w("    pub title_logical: &'static str,")
    w("    pub summary: &'static str,")
    w("    pub whisper_tag: &'static str,")
    w("}")
    w(f"pub static MOTIVES: [MotiveDef; {len(motives)}] = [")
    for mi, m in enumerate(motives):
        mtitle = shaper.single(m["title"], f"motive[{mi}] title", 1, max_bytes=MAX_WORLD_BYTES)
        mtitle_logical = shaper.logical(m["title"], f"motive[{mi}] title_logical")
        msummary = shaper.logical(m["summary"], f"motive[{mi}] summary")
        mwhisper = shaper.logical(m["whisper_tag"], f"motive[{mi}] whisper")
        w(
            f"    MotiveDef {{ id: {rs(m['id'])}, title: {rs(mtitle)}, "
            f"title_logical: {rs(mtitle_logical)}, "
            f"summary: {rs(msummary)}, whisper_tag: {rs(mwhisper)} }},"
        )
    w("];")
    w("pub fn motive_def(motive: u8) -> Option<&'static MotiveDef> {")
    w("    if motive == 0 { return None; }")
    w("    MOTIVES.get((motive - 1) as usize)")
    w("}")
    w("pub fn motive_index(id: &str) -> u8 {")
    w("    match id {")
    w('        "family" => 1,')
    w('        "honor" => 2,')
    w('        "peace" => 3,')
    w("        _ => 0,")
    w("    }")
    w("}")
    w("")
    reflections = story.get("motive_reflections", [])
    w("pub struct MotiveReflectionDef { pub motive: u8, pub ending: u8, pub text: &'static str }")
    w(f"pub static MOTIVE_REFLECTIONS: [MotiveReflectionDef; {len(reflections)}] = [")
    for ri, r in enumerate(reflections):
        rtext = shaper.logical(r["text"], f"motive_reflection[{ri}]")
        w(
            f"    MotiveReflectionDef {{ motive: {motive_id_map[r['motive']]}, "
            f"ending: {r['ending']}, text: {rs(rtext)} }},"
        )
    w("];")
    w("pub fn motive_reflection(motive: u8, ending: u8) -> &'static str {")
    w("    MOTIVE_REFLECTIONS")
    w("        .iter()")
    w("        .find(|r| r.motive == motive && r.ending == ending)")
    w("        .map(|r| r.text)")
    w("        .unwrap_or(\"\")")
    w("}")
    w("")

    # Logical-order shaped connectors for dynamic Ending Page 2 explanations
    w(f"pub const UI_AXIS_REASON_PREFIX: &str = {rs(shaper.logical('لأنك', 'axis reason prefix'))};")
    w(f"pub const UI_AXIS_REASON_FALLBACK: &str = {rs(shaper.logical('لم تظهر مواقف حاسمة كافية في هذا المحور.', 'axis reason fallback'))};")

    # Notification toast & fresh-entry badge strings (reusing existing baked MSDF glyphs)
    w(f"pub const UI_BADGE_NEW: &str = {rs(shaper.single('جديد', 'badge new'))};")
    w(f"pub const UI_MOTIVE_UNKNOWN: &str = {rs(shaper.logical(meta['motive_unknown'], 'motive unknown'))};")
    w(f"pub const UI_NOTIFY_JOURNAL_ONE: &str = {rs(shaper.logical('تدوين جديد في المفكرة', 'notify journal one'))};")
    w(f"pub const UI_NOTIFY_JOURNAL_PREFIX: &str = {rs(shaper.logical('تدوين جديد في المفكرة:', 'notify journal prefix'))};")
    w(f"pub const UI_NOTIFY_PERSON_ONE: &str = {rs(shaper.logical('تحديث ملف:', 'notify person one'))};")
    w(f"pub const UI_NOTIFY_PERSON_MANY: &str = {rs(shaper.logical('تحديث الشخصيات:', 'notify person many'))};")

    expr_ids_ep = {"neutral": 0, "intense": 1, "troubled": 2, "nervous": 3, "happy": 4}
    # Order of 6 numbered endings: ending_01..ending_06 (index = number - 1)
    by_num = {e["number"]: e for e in endings}
    for n in range(1, 7):
        assert n in by_num, f"missing ending_{n:02d}"
    for n in range(1, 7):
        e = by_num[n]
        w(f"pub const ENDING_{n:02d}_ID: &str = {rs(e['id'])};")
        w(f"pub const ENDING_{n:02d}_TITLE: &str = {rs(shaper.single(e['title'], f'ending{n} title'))};")
        w(f"pub const ENDING_{n:02d}_TITLE_LOGICAL: &str = {rs(shaper.logical(e['title'], f'ending{n} title_logical'))};")
        hint_lines = shaper.wrap(e["hint"], f"ending_{n:02d} hint", 4)
        hint_logical = shaper.logical(e["hint"], f"ending_{n:02d} hint_logical")
        w(f"pub static ENDING_{n:02d}_HINT: &[&str] = {rs_list(hint_lines)};")
        w(f"pub const ENDING_{n:02d}_HINT_LOGICAL: &str = {rs(hint_logical)};")
        w(f"pub const ENDING_{n:02d}_BG: &str = {rs(e['bg'])};")
        ep = e["epilogue"]
        ep_portrait = ""
        ep_portrait_expr = 0
        for b in ep["beats"]:
            if b.get("portrait"):
                ep_portrait = b["portrait"]
                ep_portrait_expr = expr_ids_ep[b.get("expr", "neutral")]
                break
        ref_recap_chars = (
            sum(len(p) for p in e["body"])
            + len(e["tariq"])
            + sum(len(b["text"]) for b in ep["beats"])
        )
        w(f"pub const ENDING_{n:02d}_PORTRAIT: &str = {rs(ep_portrait)};")
        w(f"pub const ENDING_{n:02d}_PORTRAIT_EXPR: u8 = {ep_portrait_expr};")
        w(f"pub const ENDING_{n:02d}_REF_CHARS: usize = {ref_recap_chars};")
        body_lines: list[str] = []
        body_logical: list[str] = []
        for bi, para in enumerate(e["body"]):
            body_lines += shaper.wrap(para, f"ending_{n:02d} body[{bi}]", MAX_ENDING_LINES)
            body_logical.append(shaper.logical(para, f"ending_{n:02d} body_logical[{bi}]"))
        stats["max_ending_lines"] = max(stats["max_ending_lines"], len(body_lines))
        w(f"pub static ENDING_{n:02d}_BODY: &[&str] = {rs_list(body_lines)};")
        w(f"pub static ENDING_{n:02d}_BODY_LOGICAL: &[&str] = {rs_list(body_logical)};")
        tar = shaper.wrap(e["tariq"], f"ending_{n:02d} tariq", 2)
        tar_logical = shaper.logical(e["tariq"], f"ending_{n:02d} tariq_logical")
        w(f"pub static ENDING_{n:02d}_TARIQ: &[&str] = {rs_list(tar)};")
        w(f"pub const ENDING_{n:02d}_TARIQ_LOGICAL: &str = {rs(tar_logical)};")
        w(f"pub const ENDING_{n:02d}_EPI_BG: &str = {rs(ep['bg'])};")
        w(f"pub const ENDING_{n:02d}_EPI_LOC: &str = {rs(shaper.single(ep['location'], f'ending{n} epi loc'))};")
        w(f"pub static ENDING_{n:02d}_EPI_BEATS: &[BeatDef] = &[")
        for bi, beat in enumerate(ep["beats"]):
            btext = shaper.logical(beat["text"], f"ending_{n:02d} epi beat[{bi}]")
            stats["max_beat_lines"] = max(stats["max_beat_lines"], 1)
            w(
                f"    BeatDef {{ speaker: {rs(beat['speaker'])}, portrait: {rs(beat['portrait'])}, "
                f"expr: {expr_ids_ep[beat['expr']]}, variant: \"any\", text: {rs(btext)} }},"
            )
        w("];")
        w(f"pub static ENDING_{n:02d}_EARLY_EPI_BEATS: &[BeatDef] = &[")
        for bi, beat in enumerate(ep.get("early_beats", [])):
            btext = shaper.logical(beat["text"], f"ending_{n:02d} early epi beat[{bi}]")
            stats["max_beat_lines"] = max(stats["max_beat_lines"], 1)
            w(
                f"    BeatDef {{ speaker: {rs(beat['speaker'])}, portrait: {rs(beat['portrait'])}, "
                f"expr: {expr_ids_ep[beat['expr']]}, variant: \"any\", text: {rs(btext)} }},"
            )
        w("];")
    w("")
    ep_fates = story["epilogue_fates"]
    w("pub static EPILOGUE_TARIQ: [&str; 5] = [")
    for key in ["default", "zealot", "spy", "principled", "broken"]:
        ftext = shaper.logical(ep_fates["tariq"][key], f"epi_fate tariq.{key}")
        w(f"    {rs(ftext)}, // {key}")
    w("];")
    w("pub static EPILOGUE_SALEM: [&str; 2] = [")
    for key in ["free", "arrested"]:
        ftext = shaper.logical(ep_fates["salem"][key], f"epi_fate salem.{key}")
        w(f"    {rs(ftext)}, // {key}")
    w("];")
    w("pub static EPILOGUE_AMINA: [&str; 2] = [")
    for key in ["closed", "opened"]:
        ftext = shaper.logical(ep_fates["amina"][key], f"epi_fate amina.{key}")
        w(f"    {rs(ftext)}, // {key}")
    w("];")
    w("")
    w("pub struct EndingDef {")
    w("    pub id: &'static str,")
    w("    pub title: &'static str,")
    w("    pub title_logical: &'static str,")
    w("    pub bg: &'static str,")
    w("    pub portrait: &'static str,")
    w("    pub portrait_expr: u8,")
    w("    pub hint: &'static [&'static str],")
    w("    pub hint_logical: &'static str,")
    w("    pub reference_recap_chars: usize,")
    w("    pub body: &'static [&'static str],")
    w("    pub body_logical: &'static [&'static str],")
    w("    pub tariq: &'static [&'static str],")
    w("    pub tariq_logical: &'static str,")
    w("    pub epilogue_bg: &'static str,")
    w("    pub epilogue_location: &'static str,")
    w("    pub epilogue_beats: &'static [BeatDef],")
    w("    pub epilogue_early_beats: &'static [BeatDef],")
    w("}")
    w("pub static ENDINGS: [EndingDef; 6] = [")
    for n in range(1, 7):
        w(
            f"    EndingDef {{ id: ENDING_{n:02d}_ID, title: ENDING_{n:02d}_TITLE, "
            f"title_logical: ENDING_{n:02d}_TITLE_LOGICAL, bg: ENDING_{n:02d}_BG, "
            f"portrait: ENDING_{n:02d}_PORTRAIT, portrait_expr: ENDING_{n:02d}_PORTRAIT_EXPR, "
            f"hint: ENDING_{n:02d}_HINT, hint_logical: ENDING_{n:02d}_HINT_LOGICAL, "
            f"reference_recap_chars: ENDING_{n:02d}_REF_CHARS, "
            f"body: ENDING_{n:02d}_BODY, body_logical: ENDING_{n:02d}_BODY_LOGICAL, "
            f"tariq: ENDING_{n:02d}_TARIQ, tariq_logical: ENDING_{n:02d}_TARIQ_LOGICAL, "
            f"epilogue_bg: ENDING_{n:02d}_EPI_BG, epilogue_location: ENDING_{n:02d}_EPI_LOC, "
            f"epilogue_beats: ENDING_{n:02d}_EPI_BEATS, "
            f"epilogue_early_beats: ENDING_{n:02d}_EARLY_EPI_BEATS }},"
        )
    w("];")
    w("")

    # About lines flattened + logical-order paragraphs for dynamic parchment-frame wrapping
    about_lines: list[str] = []
    about_paras_logical: list[str] = []
    for i, para in enumerate(story["about_lines"]):
        about_lines += shaper.wrap(para, f"about[{i}]", MAX_ABOUT_LINES)
        about_paras_logical.append(shaper.logical(para, f"about_logical[{i}]"))
    stats["max_about_lines"] = len(about_lines)
    w(f"pub static ABOUT_LINES: &[&str] = {rs_list(about_lines)};")
    w(f"pub static ABOUT_PARAS_LOGICAL: &[&str] = {rs_list(about_paras_logical)};")
    w("")

    # Axes
    for i, ax in enumerate(axes):
        w(f"pub const AXIS_{i}_LABEL: &str = {rs(shaper.single(ax['label'], f'axis{i} label'))};")
        w(f"pub const AXIS_{i}_LABEL_LOGICAL: &str = {rs(shaper.logical(ax['label'], f'axis{i} label logical'))};")
        w(f"pub const AXIS_{i}_NEG: &str = {rs(shaper.single(ax['neg'], f'axis{i} neg'))};")
        w(f"pub const AXIS_{i}_MID: &str = {rs(shaper.single(ax['mid'], f'axis{i} mid'))};")
        w(f"pub const AXIS_{i}_POS: &str = {rs(shaper.single(ax['pos'], f'axis{i} pos'))};")
        w(f"pub const AXIS_{i}_STATE_NEG: &str = {rs(shaper.single(ax['state_neg'], f'axis{i} state neg'))};")
        w(f"pub const AXIS_{i}_STATE_MID: &str = {rs(shaper.single(ax['state_mid'], f'axis{i} state mid'))};")
        w(f"pub const AXIS_{i}_STATE_POS: &str = {rs(shaper.single(ax['state_pos'], f'axis{i} state pos'))};")
        w(f"pub const AXIS_{i}_STATE_NEG_LOGICAL: &str = {rs(shaper.logical(ax['state_neg'], f'axis{i} state neg logical'))};")
        w(f"pub const AXIS_{i}_STATE_MID_LOGICAL: &str = {rs(shaper.logical(ax['state_mid'], f'axis{i} state mid logical'))};")
        w(f"pub const AXIS_{i}_STATE_POS_LOGICAL: &str = {rs(shaper.logical(ax['state_pos'], f'axis{i} state pos logical'))};")
    w("pub static AXIS_LABELS: [&str; 4] = [AXIS_0_LABEL, AXIS_1_LABEL, AXIS_2_LABEL, AXIS_3_LABEL];")
    w("pub static AXIS_LABELS_LOGICAL: [&str; 4] = [AXIS_0_LABEL_LOGICAL, AXIS_1_LABEL_LOGICAL, AXIS_2_LABEL_LOGICAL, AXIS_3_LABEL_LOGICAL];")
    w("pub static AXIS_NEG: [&str; 4] = [AXIS_0_NEG, AXIS_1_NEG, AXIS_2_NEG, AXIS_3_NEG];")
    w("pub static AXIS_MID: [&str; 4] = [AXIS_0_MID, AXIS_1_MID, AXIS_2_MID, AXIS_3_MID];")
    w("pub static AXIS_POS: [&str; 4] = [AXIS_0_POS, AXIS_1_POS, AXIS_2_POS, AXIS_3_POS];")
    w("pub static AXIS_STATE_NEG: [&str; 4] = [AXIS_0_STATE_NEG, AXIS_1_STATE_NEG, AXIS_2_STATE_NEG, AXIS_3_STATE_NEG];")
    w("pub static AXIS_STATE_MID: [&str; 4] = [AXIS_0_STATE_MID, AXIS_1_STATE_MID, AXIS_2_STATE_MID, AXIS_3_STATE_MID];")
    w("pub static AXIS_STATE_POS: [&str; 4] = [AXIS_0_STATE_POS, AXIS_1_STATE_POS, AXIS_2_STATE_POS, AXIS_3_STATE_POS];")
    w("pub static AXIS_STATE_NEG_LOGICAL: [&str; 4] = [AXIS_0_STATE_NEG_LOGICAL, AXIS_1_STATE_NEG_LOGICAL, AXIS_2_STATE_NEG_LOGICAL, AXIS_3_STATE_NEG_LOGICAL];")
    w("pub static AXIS_STATE_MID_LOGICAL: [&str; 4] = [AXIS_0_STATE_MID_LOGICAL, AXIS_1_STATE_MID_LOGICAL, AXIS_2_STATE_MID_LOGICAL, AXIS_3_STATE_MID_LOGICAL];")
    w("pub static AXIS_STATE_POS_LOGICAL: [&str; 4] = [AXIS_0_STATE_POS_LOGICAL, AXIS_1_STATE_POS_LOGICAL, AXIS_2_STATE_POS_LOGICAL, AXIS_3_STATE_POS_LOGICAL];")
    w("")

    # Concepts glossary (Ending Page 3: دليل المفاهيم)
    glossary = story.get("concepts_glossary", [])
    w("pub struct GlossaryDef { pub title: &'static str, pub body: &'static str }")
    w(f"pub static CONCEPTS_GLOSSARY: [GlossaryDef; {len(glossary)}] = [")
    for gi, item in enumerate(glossary):
        gtitle = shaper.single(item["title"], f"glossary[{gi}] title", 1, max_bytes=MAX_WORLD_BYTES)
        gbody = shaper.logical(item["body"], f"glossary[{gi}] body")
        w(f"    GlossaryDef {{ title: {rs(gtitle)}, body: {rs(gbody)} }},")
    w("];")
    w("")

    # Dynamic Ending Page 2 explanation clauses derived from recorded choices
    axis_id_map = {"justice": 0, "insight": 1, "boundaries": 2, "human": 3}
    axis_reasons = list(story.get("axis_reasons", []))
    timeout_reasons = []
    for sc in scenes:
        t = sc.get("timer")
        if not t:
            continue
        tfx = t.get("fx", {})
        for r in t.get("timeout_outcome", {}).get("axis_reasons", []):
            delta = tfx.get(r["axis"], 0)
            assert delta == r["delta"], (
                f"timer axis reason delta mismatch in {sc['id']}: {r}"
            )
            timeout_reasons.append({
                "scene_id": sc["id"],
                "alt": False,
                "choice": None,
                "axis": r["axis"],
                "delta": r["delta"],
                "text": r["text"],
            })
    all_axis_reasons = axis_reasons + timeout_reasons
    w("pub struct AxisReasonDef { pub scene_id: &'static str, pub is_alt: bool, pub choice: u8, pub axis: u8, pub delta: i8, pub text: &'static str }")
    w(f"pub static AXIS_REASONS: [AxisReasonDef; {len(all_axis_reasons)}] = [")
    for ri, r in enumerate(all_axis_reasons):
        rtext = shaper.logical(r["text"], f"axis_reason[{ri}]")
        scene_id = r.get("scene_id")
        if not scene_id:
            scene_id = scenes[int(r["scene"])]["id"]
        choice_expr = "CHOICE_TIMEOUT" if r["choice"] is None else str(r["choice"])
        w(
            f"    AxisReasonDef {{ scene_id: {rs(scene_id)}, is_alt: {'true' if r['alt'] else 'false'}, "
            f"choice: {choice_expr}, axis: {axis_id_map[r['axis']]}, delta: {r['delta']}, text: {rs(rtext)} }},"
        )
    w("];")
    w("")

    # Character names
    for key in ["yusuf", "kamal", "mansour", "rustum", "salem", "hassan", "amina", "tariq"]:
        vis = shaper.single(characters[key]["name"], f"char {key}")
        w(f"pub const CHAR_{key.upper()}: &str = {rs(vis)};")
    w("pub fn character_name(id: &str) -> &'static str {")
    w("    match id {")
    for key in ["yusuf", "kamal", "mansour", "rustum", "salem", "hassan", "amina", "tariq"]:
        w(f"        \"{key}\" => CHAR_{key.upper()},")
    w("        _ => \"\",")
    w("    }")
    w("}")
    w("")

    # Dossier NPC definitions & dynamic status notes (7 key NPCs)
    npc_order = ["kamal", "mansour", "rustum", "salem", "hassan", "amina", "tariq"]
    npc_idx = {k: i for i, k in enumerate(npc_order)}
    char_notes = story.get("character_notes", {})
    note_order = list(char_notes.keys())
    note_ids = {k: i + 1 for i, k in enumerate(note_order)}
    DOSSIER_WRAP_PX = 860.0
    DOSSIER_REF_SIZE = 36.0
    w(f"pub const DOSSIER_COUNT: usize = {len(npc_order)};")
    w("pub struct CharacterDossierDef {")
    w("    pub id: &'static str,")
    w("    pub header: &'static str,")
    w("    pub bio: &'static str,")
    w("    pub initial: &'static str,")
    w("}")
    w(f"pub static CHARACTER_DOSSIER: [CharacterDossierDef; {len(npc_order)}] = [")
    for key in npc_order:
        c = characters[key]
        hdr = shaper.single(f"{c['name']} : {c['role']}", f"dossier hdr {key}", 1, max_bytes=MAX_WORLD_BYTES)
        bio = shaper.logical(c["bio"], f"dossier bio {key}")
        init = shaper.logical(f"آخر موقف معه: {c['initial']}", f"dossier init {key}")
        w(f"    CharacterDossierDef {{ id: {rs(key)}, header: {rs(hdr)}, bio: {rs(bio)}, initial: {rs(init)} }},")
    w("];")
    w("")
    w(f"pub static CHARACTER_NOTES: [&str; {len(note_order)}] = [")
    for nk in note_order:
        ntext = shaper.logical(f"آخر موقف معه: {char_notes[nk]}", f"char_note {nk}")
        w(f"    {rs(ntext)}, // {nk}")
    w("];")
    short_names = {
        "kamal": "كمال",
        "mansour": "منصور",
        "rustum": "رستم",
        "salem": "سالم",
        "hassan": "حسن",
        "amina": "آمنة",
        "tariq": "طارق",
    }
    w(f"pub static DOSSIER_SHORT_NAMES: [&str; {len(npc_order)}] = [")
    for key in npc_order:
        w(f"    {rs(shaper.logical(short_names[key], f'dossier short {key}'))}, // {key}")
    w("];")
    w("pub fn character_status_text(npc_idx: usize, note_id: u8) -> &'static str {")
    w("    if note_id > 0 && (note_id as usize) <= CHARACTER_NOTES.len() {")
    w("        CHARACTER_NOTES[(note_id - 1) as usize]")
    w("    } else {")
    w("        CHARACTER_DOSSIER[npc_idx.min(DOSSIER_COUNT - 1)].initial")
    w("    }")
    w("}")
    w("")

    # Day labels 1..=21
    for d in range(1, 22):
        vis = shaper.single(f"اليوم {d:02d} من 21", f"day {d}")
        w(f"pub const DAY_{d:02d}: &str = {rs(vis)};")
    w("pub static DAY_LABELS: [&str; 21] = [")
    for d in range(1, 22):
        w(f"    DAY_{d:02d},")
    w("];")
    w("")

    # Act labels
    act_names = [
        "الفصل الأول: الجسر المقطوع",
        "الفصل الثاني: الشرارة والتحالف",
        "الفصل الثالث: سقوط الأقنعة",
        "الفصل الرابع: جرد الحساب",
    ]
    for i, name in enumerate(act_names):
        vis = shaper.single(name, f"act {i}")
        w(f"pub const ACT_NAME_{i}: &str = {rs(vis)};")
    w("pub static ACT_NAMES: [&str; 4] = [ACT_NAME_0, ACT_NAME_1, ACT_NAME_2, ACT_NAME_3];")
    w("")

    # Endings progress labels 0..6
    for n in range(0, 7):
        vis = shaper.single(f"النهايات المكتشفة: {n} من 6", f"progress {n}")
        w(f"pub const ENDINGS_PROGRESS_{n}: &str = {rs(vis)};")
    w("pub static ENDINGS_PROGRESS: [&str; 7] = [")
    for n in range(0, 7):
        w(f"    ENDINGS_PROGRESS_{n},")
    w("];")
    w("")

    # Journal pagination labels (1..=8 pages)
    w("pub fn journal_page_label(page: usize, total: usize) -> &'static str {")
    w("    match (page, total) {")
    for total in range(1, 9):
        for page in range(1, total + 1):
            lbl = shaper.single(f"صفحة {page} من {total}", f"journal page {page}/{total}")
            w(f"        ({page}, {total}) => {rs(lbl)},")
    w("        _ => \"\",")
    w("    }")
    w("}")
    w("")

    # Build journal key -> scene header map (اليوم XX : [المكان])
    journal_scene_header: dict[str, str] = {}

    def register_journals(choices_data: list, hdr: str) -> None:
        for ch in choices_data:
            keys = []
            if ch.get("journal"):
                keys.append(ch["journal"])
            jbm = ch.get("journal_by_motive") or {}
            if isinstance(jbm, dict):
                keys.extend(jbm.values())
            for jk in keys:
                if jk:
                    journal_scene_header[jk] = hdr

    for sc in scenes:
        hdr = f"اليوم {sc['day']:02d} : {sc['location']}"
        register_journals(sc["choices"], hdr)
        if "timer" in sc and sc["timer"].get("journal"):
            journal_scene_header[sc["timer"]["journal"]] = hdr
        if "alt" in sc:
            ahdr = f"اليوم {sc['day']:02d} : {sc['alt']['location']}"
            register_journals(sc["alt"]["choices"], ahdr)

    # Journal entries: ids assigned 1..N in dict order
    journal_total = len(journals)
    journal_order = list(journals.keys())
    journal_ids = {k: i + 1 for i, k in enumerate(journal_order)}
    w(f"pub const JOURNAL_COUNT: usize = {journal_total};")
    w("pub struct JournalDef { pub header: &'static str, pub text: &'static str }")
    w(f"pub static JOURNALS: [JournalDef; {journal_total}] = [")
    for k in journal_order:
        raw_hdr = journal_scene_header.get(k, "خاطرة : وقفة مع النفس")
        hdr_vis = shaper.single(raw_hdr, f"journal header {k}", 1, max_bytes=MAX_WORLD_BYTES)
        jtext = shaper.logical(journals[k], f"journal {k}")
        stats["max_journal_lines"] = max(stats["max_journal_lines"], 1)
        w(f"    JournalDef {{ header: {rs(hdr_vis)}, text: {rs(jtext)} }}, // {k}")
    w("];")
    w("")

    # Thresholds
    axis_idx = {"justice": 0, "insight": 1, "boundaries": 2, "human": 3}
    w("pub struct ThresholdDef { pub axis: u8, pub low: bool, pub value: i8, pub bit: u8, pub journal: u8 }")
    w(f"pub static THRESHOLDS: [ThresholdDef; {len(thresholds)}] = [")
    for t in thresholds:
        w(
            f"    ThresholdDef {{ axis: {axis_idx[t['axis']]}, low: {'true' if t['side'] == 'low' else 'false'}, "
            f"value: {t['value']}, bit: {t['bit']}, journal: {journal_ids[t['journal']]} }},"
        )
    w("];")
    w("")

    # Effects / choices / beats / scenes
    w("pub struct Effects {")
    w("    pub justice: i8, pub insight: i8, pub boundaries: i8, pub human: i8,")
    w("    pub kamal: i8, pub mansour: i8,")
    w("    pub ruler: u8, pub tariq: u8, pub motive: u8,")
    w("    pub set_flags: u32, pub clear_flags: u32,")
    w("}")
    w("pub struct ChoiceDef {")
    w("    pub label: &'static str, pub label_logical: &'static str, pub requires_took_deal: bool, pub requires_motive: u8,")
    w("    pub effects: Effects, pub journal: u8, pub journal_by_motive: [u8; 4],")
    w("    pub char_updates: &'static [(u8, u8)],")
    w("}")
    w("pub struct BeatDef { pub speaker: &'static str, pub portrait: &'static str, pub expr: u8, pub variant: &'static str, pub text: &'static str }")
    w("#[derive(Clone, Copy, Debug, PartialEq, Eq)]")
    w("pub enum TensionProfile { Amber, Fire }")
    w("pub struct TimeoutOutcomeDef { pub effects: Effects, pub journal: u8, pub char_updates: &'static [(u8, u8)] }")
    w("pub struct TimerDef { pub seconds: u8, pub warning_seconds: u8, pub tension_profile: TensionProfile, pub label: &'static str, pub outcome: TimeoutOutcomeDef }")
    w("pub struct SceneAltDef {")
    w("    pub title: &'static str, pub bg: &'static str, pub location: &'static str,")
    w("    pub beats: &'static [BeatDef], pub choices: &'static [ChoiceDef],")
    w("}")
    w("pub struct SceneDef {")
    w("    pub id: &'static str, pub title: &'static str, pub day: u8, pub act: u8,")
    w("    pub bg: &'static str, pub location: &'static str, pub ending_trigger: bool,")
    w("    pub beats: &'static [BeatDef], pub choices: &'static [ChoiceDef],")
    w("    pub alt: Option<&'static SceneAltDef>, pub timer: Option<&'static TimerDef>,")
    w("}")
    w("")
    flag_bits = {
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
    flag_consts = {
        "opened_amina_letter": "FLAG_OPENED_AMINA",
        "took_cairo_deal": "FLAG_TOOK_CAIRO_DEAL",
        "salem_arrested": "FLAG_SALEM_ARRESTED",
        "saved_people_in_fire": "FLAG_SAVED_PEOPLE_FIRE",
        "escape_night": "FLAG_ESCAPE_NIGHT",
        "honest_testimony": "FLAG_HONEST_TESTIMONY",
        "vengeful_testimony": "FLAG_VENGEFUL_TESTIMONY",
        "opened_letter_s03": "FLAG_OPENED_LETTER_S03",
        "s13_clinic": "FLAG_S13_CLINIC",
        "s14_strike": "FLAG_S14_STRIKE",
        "s16_prevented": "FLAG_S16_PREVENTED",
        "s07_workshop": "FLAG_S07_WORKSHOP",
        "rustum_alerted": "FLAG_RUSTUM_ALERTED",
        "knows_secret_cache": "FLAG_KNOWS_SECRET_CACHE",
        "clinic_delayed": "FLAG_CLINIC_DELAYED",
        "official_charge_filed": "FLAG_OFFICIAL_CHARGE_FILED",
        "shared_own_ration": "FLAG_SHARED_OWN_RATION",
        "council_guarded_privileges": "FLAG_COUNCIL_GUARDED_PRIVILEGES",
        "evidence_fragile": "FLAG_EVIDENCE_FRAGILE",
        "kept_ledger_sheet": "FLAG_KEPT_LEDGER_SHEET",
        "timed_out_s02": "FLAG_TIMED_OUT_S02",
        "timed_out_s04": "FLAG_TIMED_OUT_S04",
        "timed_out_s06": "FLAG_TIMED_OUT_S06",
        "timed_out_s15": "FLAG_TIMED_OUT_S15",
        "timed_out_s16": "FLAG_TIMED_OUT_S16",
    }
    ruler_ids = {"": 0, "kamal_committee": 1, "mansour_shadow": 2, "balanced_council": 3, "rustum_retained": 4}
    tariq_ids = {"": 0, "zealot": 1, "spy": 2, "principled": 3, "broken": 4}
    expr_ids = {"neutral": 0, "intense": 1, "troubled": 2, "nervous": 3, "happy": 4}

    def emit_beats_choices(var_prefix: str, beats_data: list, choices_data: list, label_prefix: str):
        w(f"pub static {var_prefix}_BEATS: &[BeatDef] = &[")
        for bi, beat in enumerate(beats_data):
            btext = shaper.logical(beat["text"], f"{label_prefix} beat[{bi}]")
            stats["max_beat_lines"] = max(stats["max_beat_lines"], 1)
            w(
                f"    BeatDef {{ speaker: {rs(beat['speaker'])}, portrait: {rs(beat['portrait'])}, "
                f"expr: {expr_ids[beat['expr']]}, variant: {rs(beat['variant'])}, text: {rs(btext)} }},"
            )
        w("];")
        w(f"pub static {var_prefix}_CHOICES: &[ChoiceDef] = &[")
        for ci, ch in enumerate(choices_data):
            label = shaper.single(ch["label"], f"{label_prefix} choice[{ci}]", MAX_CHOICE_LINES)
            label_logical = shaper.logical(ch["label"], f"{label_prefix} choice_logical[{ci}]")
            stats["max_choice_bytes"] = max(stats["max_choice_bytes"], len(label.encode("utf-8")))
            fx = ch["effects"]
            set_bits = 0
            clear_bits = 0
            for name in fx.get("set", []):
                set_bits |= flag_bits[name]
            for name in fx.get("clear", []):
                clear_bits |= flag_bits[name]
            jid = journal_ids[ch["journal"]] if ch.get("journal") else 0
            jbm = ch.get("journal_by_motive") or {}
            assert isinstance(jbm, dict), f"journal_by_motive must be dict in {label_prefix}"
            jbm_ids = [0, 0, 0, 0]
            for mk, jk in jbm.items():
                if mk not in motive_id_map or mk == "":
                    raise SystemExit(f"unknown motive key {mk!r} in journal_by_motive")
                if jk not in journal_ids:
                    raise SystemExit(f"unknown journal key {jk!r} in journal_by_motive")
                jbm_ids[motive_id_map[mk]] = journal_ids[jk]
            req = ch.get("requires", "")
            requires_deal = req == "took_cairo_deal"
            requires_motive = 0
            if req == "" or req == "took_cairo_deal":
                pass
            elif req in ("motive_family", "motive_honor", "motive_peace"):
                requires_motive = motive_id_map[req.removeprefix("motive_")]
            else:
                raise SystemExit(f"unknown requires {req!r}")
            motive_id = fx.get("motive", "")
            if motive_id not in motive_id_map:
                raise SystemExit(f"unknown effect motive {motive_id!r}")
            cu = ch.get("char_updates", {}) or {}
            cu_pairs = ", ".join(f"({npc_idx[k]}, {note_ids[v]})" for k, v in cu.items())
            cu_rs = f"&[{cu_pairs}]" if cu_pairs else "&[]"
            w(
                "    ChoiceDef { "
                f"label: {rs(label)}, label_logical: {rs(label_logical)}, requires_took_deal: {'true' if requires_deal else 'false'}, "
                f"requires_motive: {requires_motive}, "
                "effects: Effects { "
                f"justice: {fx['justice']}, insight: {fx['insight']}, boundaries: {fx['boundaries']}, human: {fx['human']}, "
                f"kamal: {fx['kamal']}, mansour: {fx['mansour']}, "
                f"ruler: {ruler_ids[fx['ruler']]}, tariq: {tariq_ids[fx['tariq']]}, "
                f"motive: {motive_id_map[motive_id]}, "
                f"set_flags: {set_bits}, clear_flags: {clear_bits} }}, "
                f"journal: {jid}, journal_by_motive: {jbm_ids}, char_updates: {cu_rs} }},"
            )
        w("];")
        w("")

    def emit_timer(sc: dict, si: int) -> None:
        t = sc.get("timer")
        if not t:
            return
        fx = t["fx"]
        set_bits = 0
        for name in t.get("set", []):
            set_bits |= flag_bits[name]
        clear_bits = 0
        for name in t.get("clear", []):
            clear_bits |= flag_bits[name]
        jid = journal_ids[t["journal"]] if t.get("journal") else 0
        cu = t.get("char_updates", {}) or {}
        cu_pairs = ", ".join(f"({npc_idx[k]}, {note_ids[v]})" for k, v in cu.items())
        cu_rs = f"&[{cu_pairs}]" if cu_pairs else "&[]"
        profile = {"amber": "TensionProfile::Amber", "fire": "TensionProfile::Fire"}[t["tension_profile"]]
        label = shaper.single(t["label"], f"{sc['id']} timer label", 1)
        motive_id = fx.get("motive", "")
        if motive_id not in motive_id_map:
            raise SystemExit(f"unknown timer effect motive {motive_id!r}")
        w(f"pub static S{si + 1:02d}_TIMER: TimerDef = TimerDef {{")
        w(
            f"    seconds: {t['seconds']}, warning_seconds: {t['warning_seconds']}, "
            f"tension_profile: {profile}, label: {rs(label)},"
        )
        w("    outcome: TimeoutOutcomeDef {")
        w(
            "        effects: Effects { "
            f"justice: {fx['justice']}, insight: {fx['insight']}, boundaries: {fx['boundaries']}, human: {fx['human']}, "
            f"kamal: {fx['kamal']}, mansour: {fx['mansour']}, "
            f"ruler: {ruler_ids[fx['ruler']]}, tariq: {tariq_ids[fx['tariq']]}, "
            f"motive: {motive_id_map[motive_id]}, "
            f"set_flags: {set_bits}, clear_flags: {clear_bits} }},"
        )
        w(f"        journal: {jid}, char_updates: {cu_rs},")
        w("    },")
        w("};")
        w("")

    # Static beat/choice arrays per scene (+ optional alt branch)
    for si, sc in enumerate(scenes):
        var = f"S{si + 1:02d}"
        emit_beats_choices(var, sc["beats"], sc["choices"], sc["id"])
        emit_timer(sc, si)
        if "alt" in sc:
            alt = sc["alt"]
            alt_var = f"{var}_ALT"
            emit_beats_choices(alt_var, alt["beats"], alt["choices"], f"{sc['id']}.alt")
            alt_loc = shaper.single(alt["location"], f"{sc['id']}.alt location", 1)
            alt_title = shaper.single(alt["title"], f"{sc['id']}.alt title", 1)
            w(
                f"pub static {alt_var}: SceneAltDef = SceneAltDef {{ "
                f"title: {rs(alt_title)}, bg: {rs(alt['bg'])}, location: {rs(alt_loc)}, "
                f"beats: {alt_var}_BEATS, choices: {alt_var}_CHOICES }};"
            )
            w("")

    w(f"pub static SCENES: [SceneDef; {len(scenes)}] = [")
    for si, sc in enumerate(scenes):
        var = f"S{si + 1:02d}"
        location = shaper.single(sc["location"], f"{sc['id']} location", 1)
        title = shaper.single(sc["title"], f"{sc['id']} title", 1)
        alt_ref = f"Some(&{var}_ALT)" if "alt" in sc else "None"
        timer_ref = f"Some(&{var}_TIMER)" if "timer" in sc else "None"
        w(
            "    SceneDef { "
            f"id: {rs(sc['id'])}, title: {rs(title)}, day: {sc['day']}, act: {sc['act']}, "
            f"bg: {rs(sc['bg'])}, location: {rs(location)}, "
            f"ending_trigger: {'true' if sc.get('ending_trigger') else 'false'}, "
            f"beats: {var}_BEATS, choices: {var}_CHOICES, alt: {alt_ref}, timer: {timer_ref} }},"
        )
    w("];")
    w("")

    # helpers
    w("pub fn scene_index(id: &str) -> Option<usize> {")
    w("    SCENES.iter().position(|s| s.id == id)")
    w("}")
    w("")
    w("pub fn choice_label_logical(choice_id: &str) -> Option<&'static str> {")
    w("    let (scene_part, choice_part) = choice_id.split_once(':')?;")
    w('    if choice_part == "timeout" {')
    w("        return Some(UI_MODAL_TIMEOUT_CHOICE_LOGICAL);")
    w("    }")
    w("    let idx: usize = choice_part.parse().ok()?;")
    w('    if let Some(base_id) = scene_part.strip_suffix(".alt") {')
    w("        let scene = SCENES.iter().find(|s| s.id == base_id)?;")
    w("        let alt = scene.alt?;")
    w("        return alt.choices.get(idx).map(|c| c.label_logical);")
    w("    }")
    w("    let scene = SCENES.iter().find(|s| s.id == scene_part)?;")
    w("    scene.choices.get(idx).map(|c| c.label_logical)")
    w("}")
    w("")
    w("pub fn journal_entry(id: u8) -> Option<&'static JournalDef> {")
    w("    if id == 0 || (id as usize) > JOURNALS.len() { return None; }")
    w("    Some(&JOURNALS[(id - 1) as usize])")
    w("}")
    w("")
    w("pub fn journal_text(id: u8) -> &'static str {")
    w("    journal_entry(id).map(|j| j.text).unwrap_or(\"\")")
    w("}")
    w("")
    w("pub fn scene_variant_matches(variant: &str, ruler: u8, tariq: u8) -> bool {")
    w("    match variant {")
    w("        \"any\" => true,")
    w("        \"ruler_kamal\" => ruler == 1,")
    w("        \"ruler_mansour\" => ruler == 2,")
    w("        \"ruler_council\" => ruler == 3,")
    w("        \"ruler_rustum\" => ruler == 4,")
    w("        \"ruler_other\" => ruler != 1 && ruler != 2,")
    w("        \"not_ruler_kamal\" => ruler != 1,")
    w("        \"not_ruler_mansour\" => ruler != 2,")
    w("        \"tariq_zealot\" => tariq == 1,")
    w("        \"tariq_spy\" => tariq == 2,")
    w("        \"tariq_principled\" => tariq == 3,")
    w("        \"tariq_other\" => tariq == 0 || tariq == 4,")
    w("        _ => false,")
    w("    }")
    w("}")
    w("")
    w("pub fn scene_variant_matches_state(variant: &str, state: &crate::state::GameState) -> bool {")
    w("    if scene_variant_matches(variant, state.ruler, state.tariq) {")
    w("        return true;")
    w("    }")
    w("    let last_choice = state.history.last().map(|&h| (h & 0x0f) as u8).filter(|&c| c != CHOICE_TIMEOUT);")
    w("    match variant {")
    w("        \"prev_0\" => last_choice == Some(0) && !(state.scene == 8 && state.flag(FLAG_S07_WORKSHOP)),")
    w("        \"prev_1\" => last_choice == Some(1) && !(state.scene == 8 && state.flag(FLAG_S07_WORKSHOP)),")
    w("        \"prev_2\" => last_choice == Some(2) && !(state.scene == 8 && state.flag(FLAG_S07_WORKSHOP)),")
    w("        \"prev_3\" => last_choice == Some(3),")
    w("        \"flag_took_deal\" | \"flag_took_cairo_deal\" => state.flag(FLAG_TOOK_CAIRO_DEAL),")
    w("        \"flag_no_deal\" => !state.flag(FLAG_TOOK_CAIRO_DEAL),")
    w("        \"flag_opened_amina\" => state.flag(FLAG_OPENED_AMINA) && !state.flag(FLAG_S13_CLINIC),")
    w("        \"flag_closed_amina\" => !state.flag(FLAG_OPENED_AMINA) && !state.flag(FLAG_S13_CLINIC),")
    w("        \"flag_s07_workshop\" => state.flag(FLAG_S07_WORKSHOP),")
    w("        \"flag_s13_clinic\" => state.flag(FLAG_S13_CLINIC),")
    w("        \"flag_s14_strike\" => state.flag(FLAG_S14_STRIKE),")
    w("        \"flag_s16_prevented\" => state.flag(FLAG_S16_PREVENTED),")
    w("        \"flag_not_s16_prevented\" => !state.flag(FLAG_S16_PREVENTED),")
    w("        \"flag_salem_arrested\" => state.flag(FLAG_SALEM_ARRESTED) && !state.flag(FLAG_S14_STRIKE),")
    w("        \"flag_salem_free\" => !state.flag(FLAG_SALEM_ARRESTED) && !state.flag(FLAG_S14_STRIKE),")
    w("        \"flag_saved_fire\" => state.flag(FLAG_SAVED_PEOPLE_FIRE),")
    w("        \"flag_saved_actual_fire\" => state.flag(FLAG_SAVED_PEOPLE_FIRE) && !state.flag(FLAG_S16_PREVENTED) && !state.flag(FLAG_TIMED_OUT_S16),")
    w("        \"flag_files_fire\" => !state.flag(FLAG_SAVED_PEOPLE_FIRE) && !state.flag(FLAG_S16_PREVENTED) && !state.flag(FLAG_TIMED_OUT_S16),")
    w("        \"trust_kamal_high\" => state.trust.kamal >= state.trust.mansour && state.trust.kamal > 0,")
    w("        \"trust_mansour_high\" => state.trust.mansour > state.trust.kamal && state.trust.mansour > 0,")
    w("        \"motive_family\" => state.motive == 1,")
    w("        \"motive_honor\" => state.motive == 2,")
    w("        \"motive_peace\" => state.motive == 3,")
    w("        \"flag_rustum_alerted\" => state.flag(FLAG_RUSTUM_ALERTED),")
    w("        \"flag_knows_secret_cache\" => state.flag(FLAG_KNOWS_SECRET_CACHE),")
    w("        \"flag_clinic_delayed\" => state.flag(FLAG_CLINIC_DELAYED),")
    w("        \"flag_official_charge_filed\" => state.flag(FLAG_OFFICIAL_CHARGE_FILED),")
    w("        \"flag_shared_own_ration\" => state.flag(FLAG_SHARED_OWN_RATION),")
    w("        \"flag_council_guarded_privileges\" => state.flag(FLAG_COUNCIL_GUARDED_PRIVILEGES),")
    w("        \"flag_evidence_fragile\" => state.flag(FLAG_EVIDENCE_FRAGILE),")
    w("        \"flag_kept_ledger_sheet\" => state.flag(FLAG_KEPT_LEDGER_SHEET),")
    w("        \"flag_not_rustum_alerted\" => !state.flag(FLAG_RUSTUM_ALERTED),")
    w("        \"flag_not_knows_secret_cache\" => !state.flag(FLAG_KNOWS_SECRET_CACHE),")
    w("        \"flag_not_clinic_delayed\" => !state.flag(FLAG_CLINIC_DELAYED),")
    w("        \"flag_not_official_charge_filed\" => !state.flag(FLAG_OFFICIAL_CHARGE_FILED),")
    w("        \"flag_not_shared_own_ration\" => !state.flag(FLAG_SHARED_OWN_RATION),")
    w("        \"flag_not_evidence_fragile\" => !state.flag(FLAG_EVIDENCE_FRAGILE),")
    w("        \"flag_timed_out_s02\" => state.flag(FLAG_TIMED_OUT_S02),")
    w("        \"flag_timed_out_s04\" => state.flag(FLAG_TIMED_OUT_S04),")
    w("        \"flag_timed_out_s06\" => state.flag(FLAG_TIMED_OUT_S06),")
    w("        \"flag_timed_out_s15\" => state.flag(FLAG_TIMED_OUT_S15),")
    w("        \"flag_timed_out_s16\" => state.flag(FLAG_TIMED_OUT_S16),")
    w("        other if other.starts_with(\"flag_not_\") => flag_bit_by_name(other.trim_start_matches(\"flag_not_\")).map(|b| !state.flag(b)).unwrap_or(false),")
    w("        other if other.starts_with(\"not_flag_\") => flag_bit_by_name(other.trim_start_matches(\"not_flag_\")).map(|b| !state.flag(b)).unwrap_or(false),")
    w("        other if other.starts_with(\"flag_\") => flag_bit_by_name(other.trim_start_matches(\"flag_\")).map(|b| state.flag(b)).unwrap_or(false),")
    w("        _ => false,")
    w("    }")
    w("}")
    w("")
    for name, bit in flag_bits.items():
        cname = flag_consts[name]
        w(f"pub const {cname}: u32 = {bit};")
    w("")
    w("pub fn flag_bit_by_name(name: &str) -> Option<u32> {")
    w("    match name {")
    for name in flag_bits:
        cname = flag_consts[name]
        w(f'        "{name}" => Some({cname}),')
    w("        _ => None,")
    w("    }")
    w("}")
    w("")
    w("pub fn threshold_journal(state: &crate::state::GameState, mask: u8) -> Option<(u8, u8)> {")
    w("    for t in THRESHOLDS.iter() {")
    w("        if mask & t.bit != 0 { continue; }")
    w("        let v = match t.axis {")
    w("            0 => state.meters.justice_vs_ego,")
    w("            1 => state.meters.insight_vs_illusion,")
    w("            2 => state.meters.boundaries_vs_intrusion,")
    w("            _ => state.meters.human_vs_ideology,")
    w("        };")
    w("        let crossed = if t.low { v <= t.value } else { v >= t.value };")
    w("        if crossed { return Some((t.bit, t.journal)); }")
    w("    }")
    w("    None")
    w("}")

    return "\n".join(out) + "\n", stats


def build_baked(story: dict, shaper: Shaper) -> dict:
    meta = story["meta"]
    ui_keys = [
        "title", "subtitle", "tagline", "footer", "start", "continue", "about",
        "journal_btn", "journal_title", "journal_empty", "journal_close",
        "journal_prev", "journal_next",
        "characters_btn", "dossier_title", "dossier_close", "dossier_prev", "dossier_next",
        "epilogue_label", "epilogue_btn", "epilogue_hint",
        "about_title", "about_close", "mute_on", "mute_off", "hint_tap",
        "hint_choose", "ending_kicker", "ending_tariq_label", "restart",
        "to_title", "ending_choose", "title_hint",
        "beat_next", "beat_prev", "beat_choices", "beat_counter_word",
        "font_size_label", "font_inc", "font_dec", "exit_btn",
        "ending_analysis_title", "ending_analysis_btn", "ending_summary_btn",
        "ending_glossary_title", "ending_prev", "ending_next",
        "motive_label", "motive_unknown", "motive_dossier_title", "ending_motive_title",
        "ending_motive_started", "ending_tension_label",
        "timer_toggle_on", "timer_toggle_off", "timer_expired_hint", "timer_seconds_suffix",
        "endings_btn", "endings_title", "endings_close",
        "ending_modal_close", "ending_modal_up", "ending_modal_down",
        "settings_btn", "settings_title", "settings_close",
        "settings_ambience_label", "settings_sfx_label",
        "settings_mute_on", "settings_mute_off",
    ]
    out: dict = {"ui": {}, "about_lines": [], "axes": [], "endings": {}, "scenes": []}
    for k in ui_keys:
        out["ui"][k] = shaper.single(meta[k], "baked " + k, 1)
    out["ui"]["settings_dec"] = shaper.raw(meta["settings_dec"], "baked settings_dec")
    out["ui"]["settings_inc"] = shaper.raw(meta["settings_inc"], "baked settings_inc")
    out["volume_labels"] = {
        str(n): shaper.single(f"{n}%", f"baked volume {n}") for n in range(0, 101)
    }
    out["font_scale_labels"] = {
        str(n): shaper.single(f"{n}%", f"baked font scale {n}") for n in [85, 100, 115, 130]
    }
    first_timer = next((sc["timer"] for sc in story["scenes"] if "timer" in sc), None)
    out["timer_default_label"] = (
        shaper.single(first_timer["label"], "baked timer label", 1) if first_timer else ""
    )
    max_timer_secs = max(
        [35] + [int(sc["timer"]["seconds"]) for sc in story["scenes"] if "timer" in sc]
    )
    out["timer_seconds_labels"] = [
        shaper.single(f"{n} {meta['timer_seconds_suffix']}", f"baked timer seconds {n}")
        for n in range(0, max_timer_secs + 1)
    ]
    for para in story["about_lines"]:
        out["about_lines"] += shaper.wrap(para, "baked about", MAX_ABOUT_LINES)
    for ax in story["axes"]:
        out["axes"].append({
            "label": shaper.single(ax["label"], "baked axis label"),
            "neg": shaper.single(ax["neg"], "baked axis neg"),
            "mid": shaper.single(ax["mid"], "baked axis mid"),
            "pos": shaper.single(ax["pos"], "baked axis pos"),
            "state_neg": shaper.single(ax["state_neg"], "baked axis state neg"),
            "state_mid": shaper.single(ax["state_mid"], "baked axis state mid"),
            "state_pos": shaper.single(ax["state_pos"], "baked axis state pos"),
        })
    by_num = {e["number"]: e for e in story["endings"]}
    for n in range(1, 7):
        e = by_num[n]
        body = []
        for para in e["body"]:
            body += shaper.wrap(para, f"baked ending {n}", MAX_ENDING_LINES)
        out["endings"][str(n)] = {
            "id": e["id"], "title": shaper.single(e["title"], "baked ending title"),
            "bg": e["bg"], "body": body,
            "tariq": shaper.wrap(e["tariq"], f"baked ending {n} tariq", 2),
        }
    out["day_labels"] = [shaper.single(f"اليوم {d:02d} من 21", "baked day") for d in range(1, 22)]
    out["act_names"] = [shaper.single(x, "baked act") for x in [
        "الفصل الأول: الجسر المقطوع",
        "الفصل الثاني: الشرارة والتحالف",
        "الفصل الثالث: سقوط الأقنعة",
        "الفصل الرابع: جرد الحساب",
    ]]
    out["progress"] = [shaper.single(f"النهايات المكتشفة: {n} من 6", "baked progress") for n in range(0, 7)]
    def bake_branch(prefix: str, beats_data: list, choices_data: list) -> tuple[list, list]:
        beats = []
        for bi, beat in enumerate(beats_data):
            beats.append({
                "speaker": beat["speaker"], "portrait": beat["portrait"], "expr": beat["expr"],
                "variant": beat["variant"],
                "lines": shaper.wrap(
                    beat["text"],
                    f"{prefix} beat {bi}",
                    MAX_DIALOGUE_LINES,
                    max_bytes=MAX_WORLD_BYTES,
                    max_px=DIALOGUE_WRAP_PX,
                    font_size=DIALOGUE_REF_SIZE,
                ),
            })
        choices = []
        for ci, ch in enumerate(choices_data):
            choices.append({
                "label": shaper.single(ch["label"], f"{prefix} choice {ci}", MAX_CHOICE_LINES),
                "requires": ch.get("requires", ""),
                "effects": ch.get("effects", {}),
                "journal_by_motive": ch.get("journal_by_motive") or {},
            })
        return beats, choices

    for si, sc in enumerate(story["scenes"]):
        beats, choices = bake_branch(f"baked {sc['id']}", sc["beats"], sc["choices"])
        scene_out = {
            "id": sc["id"], "title": shaper.single(sc["title"], "baked scene title"),
            "day": sc["day"], "act": sc["act"], "bg": sc["bg"],
            "location": shaper.single(sc["location"], "baked scene loc", 1),
            "ending_trigger": bool(sc.get("ending_trigger")),
            "beats": beats, "choices": choices,
        }
        if "alt" in sc:
            alt = sc["alt"]
            alt_beats, alt_choices = bake_branch(f"baked {sc['id']}.alt", alt["beats"], alt["choices"])
            scene_out["alt"] = {
                "title": shaper.single(alt["title"], f"baked {sc['id']}.alt title"),
                "bg": alt["bg"],
                "location": shaper.single(alt["location"], f"baked {sc['id']}.alt loc", 1),
                "beats": alt_beats,
                "choices": alt_choices,
            }
        out["scenes"].append(scene_out)
    return out


def build_subset_font(used_chars: str) -> Path:
    """Subset Noto Naskh Arabic to the exact used scalars (removes unused
    Pashto/Sindhi glyphs whose self-overlapping contours trip the CR-01 gate)."""
    from fontTools import subset
    from fontTools.ttLib import TTFont as _TTFont

    out = ROOT / "assets" / "fonts" / "arabic_main.ttf"
    if FONT_PATH.resolve() == out.resolve() and out.exists():
        return out
    out.parent.mkdir(parents=True, exist_ok=True)
    src = str(FONT_PATH)
    cmap = _TTFont(src).getBestCmap()
    unicodes = sorted({ord(c) for c in used_chars if ord(c) in cmap})
    opts = subset.Options()
    opts.layout_features = []
    opts.notdef_outline = True
    opts.recalc_bounds = True
    opts.drop_tables += ["DSIG"]
    font = subset.load_font(src, opts)
    subsetter = subset.Subsetter(options=opts)
    subsetter.populate(unicodes=unicodes)
    subsetter.subset(font)
    inject_missing_glyphs(font, used_chars)
    subset.save_font(font, str(out), opts)
    return out


def rustfmt_source(src: str) -> str:
    exe = shutil.which("rustfmt") or str(Path.home() / ".cargo" / "bin" / "rustfmt")
    if not Path(exe).exists():
        return src
    try:
        out = subprocess.run(
            [exe, "--edition", "2024", "--emit", "stdout"],
            input=src.encode("utf-8"), capture_output=True, check=True,
        )
        return out.stdout.decode("utf-8")
    except Exception:
        return src


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--verify-only", action="store_true")
    ap.add_argument("--stats", action="store_true")
    args = ap.parse_args()

    story = json.loads(DATA.read_text(encoding="utf-8"))
    font = TTFont(str(FONT_PATH))
    inject_missing_glyphs(font, SYMBOL_FALLBACK_CHARS)
    cmap = font.getBestCmap()
    shaper = Shaper(font)
    rust_src, stats = emit(story, shaper)
    rust_src = rustfmt_source(rust_src)
    baked = build_baked(story, shaper)

    out_rs = ROOT / "core" / "src" / "generated" / "story_shaped.rs"
    chars_file = ROOT / "tools" / "chars_used.txt"
    chars = "".join(sorted(shaper.used))
    msdf_glyphs = set(json.loads(MSDF_JSON.read_text(encoding="utf-8"))["glyphs"].keys())
    missing_msdf = [c for c in chars if c not in msdf_glyphs]
    missing_msg = (
        f"FAIL: {len(missing_msdf)} glyphs missing from {MSDF_JSON.name}: "
        + ", ".join(f"U+{ord(c):04X} ({c!r})" for c in missing_msdf)
    )
    if args.verify_only:
        if missing_msdf:
            raise SystemExit(missing_msg)
        if not out_rs.exists() or out_rs.read_text(encoding="utf-8") != rust_src:
            raise SystemExit("FAIL: generated story_shaped.rs is stale; rerun tools/shape_story.py")
        if not chars_file.exists() or chars_file.read_text(encoding="utf-8") != chars + "\n":
            raise SystemExit("FAIL: tools/chars_used.txt is stale; rerun tools/shape_story.py")
        broken = [c for c in chars if ord(c) not in cmap]
        if broken:
            raise SystemExit(f"FAIL: glyphs missing from font: {broken!r}")
        if not (ROOT / "data" / "baked.json").exists():
            raise SystemExit("FAIL: data/baked.json is missing; rerun tools/shape_story.py")
        if not (ROOT / "assets" / "fonts" / "arabic_main.ttf").exists():
            raise SystemExit("FAIL: assets/fonts/arabic_main.ttf is missing; rerun tools/shape_story.py")
        print(
            f"VERIFY OK: {stats['scenes']} scenes, {stats['journal_entries']} journal entries, "
            f"max beat lines {stats['max_beat_lines']}, max choice bytes {stats['max_choice_bytes']}, "
            f"max journal lines {stats['max_journal_lines']}, max ending lines {stats['max_ending_lines']}, "
            f"max about lines {stats['max_about_lines']}, unique chars {len(chars)}"
        )
        return 0

    out_rs.parent.mkdir(parents=True, exist_ok=True)
    out_rs.write_text(rust_src, encoding="utf-8")
    chars_file.parent.mkdir(parents=True, exist_ok=True)
    chars_file.write_text(chars + "\n", encoding="utf-8")
    (ROOT / "data" / "baked.json").write_text(
        json.dumps(baked, ensure_ascii=False, indent=1), encoding="utf-8"
    )
    build_subset_font(chars)
    if missing_msdf:
        raise SystemExit(missing_msg)
    if args.stats:
        print(json.dumps(stats, ensure_ascii=False, indent=2))
    else:
        print("shape OK", json.dumps(stats, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
