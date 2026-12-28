#!/usr/bin/env python3
"""Deterministic 1960s Egyptian monochrome / warm-sepia grading pipeline.

Reads raw CC0 plates from assets/raw/{backgrounds,portraits}, regrades them
into one cohesive palette, writes deterministic PNGs under assets/processed/,
and optionally invokes `mp bake atlas` to pack + inspect the sprite atlases.

Palette (sRGB):
  shadows  #121110  ->  mid  #6B5A45  ->  highlights #EAE2D3
  accent   #9E3B33 (faded brick red, used sparingly for embers)
"""
from __future__ import annotations

import argparse
import math
import random
import shutil
import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageEnhance, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
RAW_BG = ROOT / "assets" / "raw" / "backgrounds"
RAW_PORTRAIT = ROOT / "assets" / "raw" / "portraits"
OUT_BG = ROOT / "assets" / "processed" / "backgrounds"
OUT_PORTRAIT = ROOT / "assets" / "processed" / "portraits"
ATLAS_DIR = ROOT / "assets" / "atlases"

BG_SIZE = (360, 800)  # 9:20 portrait canvas ratio; drawn at 3x
PORTRAIT_SIZE = (256, 320)  # drawn at 2x
SEPIA_STOPS = [
    (0.00, (18, 17, 16)),
    (0.22, (42, 37, 32)),
    (0.50, (107, 90, 69)),
    (0.74, (168, 150, 126)),
    (0.90, (214, 202, 180)),
    (1.00, (234, 226, 211)),
]
FIRE_STOPS = [
    (0.00, (18, 12, 10)),
    (0.35, (74, 32, 24)),
    (0.62, (142, 55, 40)),
    (0.82, (196, 114, 58)),
    (1.00, (240, 214, 164)),
]


def tone_curve(lum: float, stops) -> tuple[int, int, int]:
    x = max(0.0, min(1.0, lum))
    for i in range(len(stops) - 1):
        a_pos, a_col = stops[i]
        b_pos, b_col = stops[i + 1]
        if a_pos <= x <= b_pos:
            t = 0.0 if b_pos == a_pos else (x - a_pos) / (b_pos - a_pos)
            t = t * t * (3.0 - 2.0 * t)  # smoothstep
            return (
                int(round(a_col[0] + (b_col[0] - a_col[0]) * t)),
                int(round(a_col[1] + (b_col[1] - a_col[1]) * t)),
                int(round(a_col[2] + (b_col[2] - a_col[2]) * t)),
            )
    return stops[-1][1]


def grade_band(img: Image.Image, stops, contrast: float = 1.12, vignette: float = 0.55,
               grain: float = 0.035, fire: bool = False, seed: int = 7,
               darken: float = 1.0) -> Image.Image:
    """Grade an RGB image to warm-sepia monochrome with vignette + film grain."""
    rgb = img.convert("RGB")
    rgb = ImageEnhance.Contrast(rgb).enhance(contrast)
    gray = rgb.convert("L")
    w, h = gray.size
    px = gray.load()
    out = Image.new("RGB", (w, h))
    opx = out.load()
    # Color lookup cache for speed + determinism.
    lut = [tone_curve(i / 255.0, stops) for i in range(256)]
    cx, cy = (w - 1) * 0.5, (h - 1) * 0.5
    max_d = math.hypot(cx, cy)
    rng = random.Random(seed)
    for y in range(h):
        dy = (y - cy)
        for x in range(w):
            v = px[x, y]
            # Radial vignette (darkens corners).
            d = math.hypot(x - cx, dy) / max_d
            vig = 1.0 - vignette * (d ** 2.2)
            vf = (v / 255.0) * vig * darken
            # Subtle deterministic film grain, strongest in midtones.
            g = (rng.random() - 0.5) * grain * (0.35 + 0.65 * (1.0 - abs(vf - 0.5) * 2.0))
            idx = int(max(0, min(255, round((vf + g) * 255.0))))
            opx[x, y] = lut[idx]
    if fire:
        # Warm ember glow rising from the lower-left + drifting sparks.
        glow = Image.new("RGB", (w, h), (0, 0, 0))
        gp = glow.load()
        frng = random.Random(seed + 91)
        for y in range(h):
            for x in range(w):
                # Hot zone bottom-left and top-right ceiling fire.
                d1 = math.hypot((x - w * 0.25) / (w * 0.75), (y - h * 0.88) / (h * 0.35))
                d2 = math.hypot((x - w * 0.78) / (w * 0.55), (y - h * 0.12) / (h * 0.22))
                heat = max(0.0, 1.0 - d1) ** 1.8 + 0.85 * max(0.0, 1.0 - d2) ** 2.0
                heat = min(1.0, heat)
                if heat > 0.02:
                    r = int(158 * heat + 90 * heat * heat)
                    g = int(59 * heat + 78 * heat * heat)
                    b = int(51 * heat + 14 * heat * heat)
                    gp[x, y] = (min(255, r), min(255, g), min(255, b))
        out = Image.blend(out, Image.blend(out, glow, 0.0), 0.0) if False else _screen_add(out, glow, 0.72)
        spx = out.load()
        for _ in range(140):
            sx = frng.randint(0, w - 1)
            sy = frng.randint(0, h - 1)
            heat = frng.random()
            rad = 1 if heat < 0.7 else 2
            for yy in range(max(0, sy - rad), min(h, sy + rad + 1)):
                for xx in range(max(0, sx - rad), min(w, sx + rad + 1)):
                    c = spx[xx, yy]
                    spx[xx, yy] = (
                        min(255, c[0] + int(60 * heat)),
                        min(255, c[1] + int(42 * heat)),
                        min(255, c[2] + int(18 * heat)),
                    )
    return out


def _screen_add(base: Image.Image, add: Image.Image, strength: float) -> Image.Image:
    bp = base.load()
    ap = add.load()
    w, h = base.size
    out = Image.new("RGB", (w, h))
    op = out.load()
    for y in range(h):
        for x in range(w):
            b = bp[x, y]
            a = ap[x, y]
            op[x, y] = (
                min(255, int(b[0] + a[0] * strength)),
                min(255, int(b[1] + a[1] * strength)),
                min(255, int(b[2] + a[2] * strength)),
            )
    return out


def process_background(src: Path, dst: Path, fire: bool) -> None:
    im = Image.open(src).convert("RGB")
    w, h = im.size
    target_ratio = BG_SIZE[0] / BG_SIZE[1]
    cur_ratio = w / h
    if cur_ratio > target_ratio:
        new_w = int(round(h * target_ratio))
        left = (w - new_w) // 2
        im = im.crop((left, 0, left + new_w, h))
    else:
        new_h = int(round(w / target_ratio))
        top = (h - new_h) // 2
        im = im.crop((0, top, w, top + new_h))
    im = im.resize(BG_SIZE, Image.LANCZOS)
    seed = int.from_bytes(dst.stem.encode("utf-8")[:4].ljust(4, b"_"), "little") & 0xFFFF
    graded = grade_band(
        im,
        FIRE_STOPS if fire else SEPIA_STOPS,
        contrast=1.18 if not fire else 1.10,
        vignette=0.62 if not fire else 0.55,
        grain=0.032,
        fire=fire,
        seed=seed,
    )
    dst.parent.mkdir(parents=True, exist_ok=True)
    graded.save(dst, format="PNG", optimize=True)


def process_portrait(src: Path, dst: Path) -> None:
    im = Image.open(src).convert("RGBA")
    alpha = im.getchannel("A")
    bbox = alpha.getbbox() or (0, 0, im.width, im.height)
    im = im.crop(bbox)
    # Fit subject inside the portrait frame, bottom aligned.
    scale = min(PORTRAIT_SIZE[0] / im.width, PORTRAIT_SIZE[1] / im.height)
    nw = max(1, int(round(im.width * scale)))
    nh = max(1, int(round(im.height * scale)))
    im = im.resize((nw, nh), Image.LANCZOS)
    frame = Image.new("RGBA", PORTRAIT_SIZE, (0, 0, 0, 0))
    x = (PORTRAIT_SIZE[0] - nw) // 2
    y = PORTRAIT_SIZE[1] - nh
    frame.paste(im, (x, y), im)
    rgb = frame.convert("RGB")
    graded = grade_band(rgb, SEPIA_STOPS, contrast=1.34, vignette=0.42, grain=0.028,
                        seed=int.from_bytes(dst.stem.encode("utf-8")[:4].ljust(4, b"_"), "little") & 0xFFFF,
                        darken=0.66)
    # Preserve the sprite's original alpha (slightly softened edge).
    a = frame.getchannel("A")
    graded.putalpha(a)
    dst.parent.mkdir(parents=True, exist_ok=True)
    graded.save(dst, format="PNG", optimize=True)


def bake_atlases(mp: str) -> None:
    ATLAS_DIR.mkdir(parents=True, exist_ok=True)
    for name, src_dir in [("backgrounds", OUT_BG), ("portraits", OUT_PORTRAIT)]:
        cmd = [
            mp, "bake", "atlas", str(src_dir),
            "--out", str(ATLAS_DIR / name),
            "--max-size", "2048", "--padding", "2", "--extrude", "1", "--json",
        ]
        subprocess.run(cmd, cwd=ROOT, check=True)
        inspect = [
            mp, "bake", "atlas", str(ATLAS_DIR / f"{name}.atlas.json"),
            "--inspect", "--max-sprites", "64", "--json",
        ]
        subprocess.run(inspect, cwd=ROOT, check=True)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--bake", action="store_true", help="also pack + inspect atlases with mp")
    ap.add_argument("--skip-process", action="store_true")
    args = ap.parse_args()
    if not args.skip_process:
        bgs = sorted(RAW_BG.glob("*"))
        if len(bgs) != 10:
            raise SystemExit(f"expected 10 raw backgrounds, found {len(bgs)}")
        for src in bgs:
            process_background(src, OUT_BG / f"{src.stem}.png", fire=src.stem == "bg_fire_archive")
        portraits = sorted(RAW_PORTRAIT.glob("*.png"))
        if len(portraits) != 24:
            raise SystemExit(f"expected 24 raw portraits (8x3), found {len(portraits)}")
        for src in portraits:
            process_portrait(src, OUT_PORTRAIT / f"{src.stem}.png")
        print(f"processed {len(bgs)} backgrounds + {len(portraits)} portraits")
    if args.bake:
        mp = shutil.which("mp") or str(Path.home() / ".cargo" / "bin" / "mp")
        bake_atlases(mp)
    return 0


if __name__ == "__main__":
    sys.exit(main())
