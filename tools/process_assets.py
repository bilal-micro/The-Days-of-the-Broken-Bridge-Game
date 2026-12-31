#!/usr/bin/env python3
"""Deterministic Stardew Valley 16-bit pixel-art processing pipeline.

Reads raw assets from assets/raw/{backgrounds,portraits}, snaps them onto exact
integer pixel grids with zero dithering, upscales cleanly with Image.NEAREST so
edges remain razor-sharp even under bilinear GPU sampling, writes deterministic
PNGs under assets/processed/, and optionally invokes `mp bake atlas`.

Exact integer grids:
  backgrounds: 180x400 -> Image.NEAREST x2 -> 360x800 RGB
  portraits:    64x64  -> Image.NEAREST x4 -> 256x256 RGBA
"""
from __future__ import annotations

import argparse
from collections import Counter
import math
import random
import shutil
import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageEnhance, ImageOps

ROOT = Path(__file__).resolve().parent.parent
RAW_BG = ROOT / "assets" / "raw" / "backgrounds"
RAW_PORTRAIT = ROOT / "assets" / "raw" / "portraits"
OUT_BG = ROOT / "assets" / "processed" / "backgrounds"
OUT_PORTRAIT = ROOT / "assets" / "processed" / "portraits"
ATLAS_DIR = ROOT / "assets" / "atlases"

BG_GRID = (180, 400)
BG_SIZE = (360, 800)  # exact x2 integer upscale; drawn at 3x -> 1080x2400

PORTRAIT_GRID = (64, 64)
PORTRAIT_SIZE = (256, 256)  # exact x4 integer upscale; square Stardew bust

# Native bespoke Stardew backgrounds that already carry their final palette.
NATIVE_STARDEW_BGS = {"bg_clinic"}

# Per-scene 1960s Warm Rural Egypt Stardew palettes for legacy background plates.
# Replaces dark horror green with cozy, clearly readable Stardew color ramps.
BG_PALETTES: dict[str, list[tuple[float, tuple[int, int, int]]]] = {
    "bg_station_rain": [
        (0.00, (34, 42, 62)),
        (0.28, (58, 72, 98)),
        (0.55, (104, 114, 134)),
        (0.78, (186, 152, 108)),
        (1.00, (244, 218, 162)),
    ],
    "bg_audit_office": [
        (0.00, (54, 36, 26)),
        (0.30, (108, 74, 48)),
        (0.58, (168, 126, 82)),
        (0.82, (216, 184, 132)),
        (1.00, (246, 232, 198)),
    ],
    "bg_mail_room": [
        (0.00, (58, 34, 28)),
        (0.28, (118, 68, 46)),
        (0.56, (182, 122, 74)),
        (0.82, (226, 180, 120)),
        (1.00, (250, 228, 182)),
    ],
    "bg_water_tower": [
        (0.00, (52, 34, 50)),
        (0.28, (112, 66, 68)),
        (0.56, (186, 114, 72)),
        (0.80, (232, 164, 96)),
        (1.00, (252, 220, 154)),
    ],
    "bg_courtyard": [
        (0.00, (74, 48, 34)),
        (0.28, (134, 92, 62)),
        (0.55, (188, 144, 96)),
        (0.80, (226, 194, 144)),
        (1.00, (248, 234, 200)),
    ],
    "bg_director_office": [
        (0.00, (48, 32, 24)),
        (0.30, (98, 66, 44)),
        (0.58, (156, 118, 78)),
        (0.82, (206, 174, 124)),
        (1.00, (242, 224, 184)),
    ],
    "bg_locomotive_shed": [
        (0.00, (48, 42, 44)),
        (0.30, (92, 78, 68)),
        (0.58, (152, 124, 92)),
        (0.82, (208, 176, 124)),
        (1.00, (246, 224, 174)),
    ],
    "bg_canal_night": [
        (0.00, (26, 34, 60)),
        (0.30, (48, 64, 102)),
        (0.58, (86, 108, 146)),
        (0.82, (150, 170, 198)),
        (1.00, (226, 232, 240)),
    ],
    "bg_fire_archive": [
        (0.00, (46, 24, 28)),
        (0.28, (118, 44, 34)),
        (0.55, (188, 86, 44)),
        (0.80, (236, 150, 66)),
        (1.00, (254, 224, 146)),
    ],
}


def _sample_ramp(t: float, stops: list[tuple[float, tuple[int, int, int]]]) -> tuple[int, int, int]:
    x = max(0.0, min(1.0, t))
    for i in range(len(stops) - 1):
        a_pos, a_col = stops[i]
        b_pos, b_col = stops[i + 1]
        if a_pos <= x <= b_pos:
            u = 0.0 if b_pos == a_pos else (x - a_pos) / (b_pos - a_pos)
            u = u * u * (3.0 - 2.0 * u)
            return (
                int(round(a_col[0] + (b_col[0] - a_col[0]) * u)),
                int(round(a_col[1] + (b_col[1] - a_col[1]) * u)),
                int(round(a_col[2] + (b_col[2] - a_col[2]) * u)),
            )
    return stops[-1][1]


def _regrade_stardew_bg(small: Image.Image, stem: str) -> Image.Image:
    """Lift dark legacy plates into a cozy, readable 1960s Egypt Stardew palette."""
    stops = BG_PALETTES[stem]
    # Auto-contrast + gamma lift so dark horror corridors become bright & readable.
    gray = ImageOps.autocontrast(small.convert("L"), cutoff=2)
    lut = [_sample_ramp((i / 255.0) ** 0.78, stops) for i in range(256)]
    w, h = gray.size
    gpx = gray.load()
    out = Image.new("RGB", (w, h))
    opx = out.load()
    for y in range(h):
        for x in range(w):
            opx[x, y] = lut[gpx[x, y]]

    # Subtle cozy atmospheric accents (kerosene glow / stars / rain / embers).
    if stem == "bg_station_rain":
        # Warm lantern pool upper-center + gentle pixel rain streaks
        rng = random.Random(1966)
        for y in range(h):
            for x in range(w):
                d = math.hypot((x - w * 0.50) / (w * 0.42), (y - h * 0.34) / (h * 0.24))
                glow = max(0.0, 1.0 - d) ** 2.0
                if glow > 0.04:
                    r, g, b = opx[x, y]
                    opx[x, y] = (
                        min(255, int(r + 68 * glow)),
                        min(255, int(g + 44 * glow)),
                        min(255, int(b + 12 * glow)),
                    )
        for _ in range(85):
            rx = rng.randint(4, w - 5)
            ry = rng.randint(4, h - 14)
            length = rng.randint(4, 9)
            for k in range(length):
                nx, ny = rx - (k // 3), ry + k
                if 0 <= nx < w and 0 <= ny < h:
                    r, g, b = opx[nx, ny]
                    opx[nx, ny] = (min(255, r + 34), min(255, g + 38), min(255, b + 46))
    elif stem == "bg_canal_night":
        # Crisp twinkling pixel stars in the upper sky
        rng = random.Random(1967)
        for _ in range(42):
            sx = rng.randint(4, w - 5)
            sy = rng.randint(6, int(h * 0.38))
            opx[sx, sy] = (242, 240, 224)
    elif stem in {"bg_audit_office", "bg_mail_room", "bg_director_office", "bg_water_tower"}:
        # Warm amber lamp / golden sunset window glow
        cx = 0.68 if stem in {"bg_audit_office", "bg_water_tower"} else 0.50
        cy = 0.30
        for y in range(h):
            for x in range(w):
                d = math.hypot((x - w * cx) / (w * 0.48), (y - h * cy) / (h * 0.26))
                glow = max(0.0, 1.0 - d) ** 2.2
                if glow > 0.05:
                    r, g, b = opx[x, y]
                    opx[x, y] = (
                        min(255, int(r + 48 * glow)),
                        min(255, int(g + 32 * glow)),
                        min(255, int(b + 10 * glow)),
                    )
    elif stem == "bg_fire_archive":
        # Cozy dramatic pixel embers rising
        rng = random.Random(1968)
        for _ in range(60):
            ex = rng.randint(6, w - 7)
            ey = rng.randint(20, h - 20)
            opx[ex, ey] = (254, 212, 112)
            if ey + 1 < h:
                opx[ex, ey + 1] = (232, 114, 52)

    return out


def _quantize_no_dither(rgb: Image.Image, colors: int = 48) -> Image.Image:
    """Clean, zero-dither palette quantization for cohesive pixel color bands."""
    pal = rgb.quantize(colors=colors, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
    return pal.convert("RGB")


def _strip_uniform_bg(im: Image.Image, tolerance: int = 44) -> Image.Image:
    """If a portrait lacks real transparency, flood-fill remove its border color."""
    rgba = im.convert("RGBA")
    w, h = rgba.size
    px = rgba.load()

    alpha_vals = rgba.getchannel("A")
    lo, _hi = alpha_vals.getextrema()
    if lo < 240:
        for y in range(h):
            for x in range(w):
                r, g, b, a = px[x, y]
                px[x, y] = (r, g, b, 255 if a >= 128 else 0)
        return rgba

    # Sample TOP and upper LEFT/RIGHT border pixels (avoid shoulders along bottom edge).
    border_samples = []
    step_x = max(1, w // 32)
    step_y = max(1, h // 32)
    for x in range(0, w, step_x):
        border_samples.append(px[x, 0][:3])
    for y in range(0, int(h * 0.65), step_y):
        border_samples.append(px[0, y][:3])
        border_samples.append(px[w - 1, y][:3])

    def bucket(c: tuple[int, int, int]) -> tuple[int, int, int]:
        return (c[0] // 12 * 12, c[1] // 12 * 12, c[2] // 12 * 12)

    dom_bucket, count = Counter(bucket(c) for c in border_samples).most_common(1)[0]
    if count < len(border_samples) * 0.35:
        return rgba

    matching = [c for c in border_samples if bucket(c) == dom_bucket]
    bg_r = sum(c[0] for c in matching) / len(matching)
    bg_g = sum(c[1] for c in matching) / len(matching)
    bg_b = sum(c[2] for c in matching) / len(matching)
    tol_sq = tolerance * tolerance

    def is_bg(c: tuple[int, int, int, int]) -> bool:
        dr = c[0] - bg_r
        dg = c[1] - bg_g
        db = c[2] - bg_b
        return (dr * dr + dg * dg + db * db) <= tol_sq

    visited = [[False] * w for _ in range(h)]
    stack: list[tuple[int, int]] = []
    for x in range(w):
        for y in (0, h - 1):
            if is_bg(px[x, y]):
                visited[y][x] = True
                stack.append((x, y))
    for y in range(h):
        for x in (0, w - 1):
            if not visited[y][x] and is_bg(px[x, y]):
                visited[y][x] = True
                stack.append((x, y))

    while stack:
        cx, cy = stack.pop()
        r, g, b, _ = px[cx, cy]
        px[cx, cy] = (r, g, b, 0)
        for nx, ny in ((cx - 1, cy), (cx + 1, cy), (cx, cy - 1), (cx, cy + 1)):
            if 0 <= nx < w and 0 <= ny < h and not visited[ny][nx]:
                if is_bg(px[nx, ny]):
                    visited[ny][nx] = True
                    stack.append((nx, ny))
    return rgba


def process_background(src: Path, dst: Path, colors: int = 56) -> None:
    im = Image.open(src).convert("RGB")
    w, h = im.size
    target_ratio = BG_GRID[0] / BG_GRID[1]
    cur_ratio = w / h
    if cur_ratio > target_ratio:
        new_w = int(round(h * target_ratio))
        left = (w - new_w) // 2
        im = im.crop((left, 0, left + new_w, h))
    else:
        new_h = int(round(w / target_ratio))
        top = (h - new_h) // 2
        im = im.crop((0, top, w, top + new_h))
    # Snap onto exact 180x400 pixel grid.
    small = im.resize(BG_GRID, Image.Resampling.BOX)
    if src.stem not in NATIVE_STARDEW_BGS and src.stem in BG_PALETTES:
        small = _regrade_stardew_bg(small, src.stem)
        if colors > 0:
            small = _quantize_no_dither(small, colors=32)
    elif colors > 0:
        small = _quantize_no_dither(small, colors=colors)
    out = small.resize(BG_SIZE, Image.Resampling.NEAREST)
    dst.parent.mkdir(parents=True, exist_ok=True)
    out.save(dst, format="PNG", optimize=True)


def process_portrait(src: Path, dst: Path, colors: int = 40) -> None:
    rgba = _strip_uniform_bg(Image.open(src))
    alpha = rgba.getchannel("A")
    bbox = alpha.getbbox() or (0, 0, rgba.width, rgba.height)
    cropped = rgba.crop(bbox)

    inner_w = PORTRAIT_GRID[0] - 4
    inner_h = PORTRAIT_GRID[1] - 2
    scale = min(inner_w / cropped.width, inner_h / cropped.height)
    nw = max(1, int(round(cropped.width * scale)))
    nh = max(1, int(round(cropped.height * scale)))

    # Separate RGB and Alpha using NEAREST so crisp outlines and eye highlights stay razor sharp.
    rgb_small = cropped.convert("RGB").resize((nw, nh), Image.Resampling.NEAREST)
    a_small = cropped.getchannel("A").resize((nw, nh), Image.Resampling.NEAREST)

    if colors > 0:
        rgb_small = _quantize_no_dither(rgb_small, colors=colors)

    grid = Image.new("RGBA", PORTRAIT_GRID, (0, 0, 0, 0))
    px_rgb = rgb_small.load()
    px_a = a_small.load()
    px_out = grid.load()
    ox = (PORTRAIT_GRID[0] - nw) // 2
    oy = PORTRAIT_GRID[1] - nh
    for y in range(nh):
        for x in range(nw):
            if px_a[x, y] >= 128:
                r, g, b = px_rgb[x, y]
                px_out[ox + x, oy + y] = (r, g, b, 255)

    out = grid.resize(PORTRAIT_SIZE, Image.Resampling.NEAREST)
    dst.parent.mkdir(parents=True, exist_ok=True)
    out.save(dst, format="PNG", optimize=True)


def bake_atlases(mp: str) -> None:
    ATLAS_DIR.mkdir(parents=True, exist_ok=True)
    atlases = [("backgrounds", OUT_BG, "2048"), ("portraits", OUT_PORTRAIT, "1536")]
    for name, src_dir, max_size in atlases:
        cmd = [
            mp, "bake", "atlas", str(src_dir),
            "--out", str(ATLAS_DIR / name),
            "--max-size", max_size, "--padding", "2", "--extrude", "1", "--json",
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
    ap.add_argument("--pilot", action="store_true", help="process only pilot assets (amina_neutral + bg_clinic)")
    ap.add_argument("--no-quantize", action="store_true", help="skip zero-dither palette quantization")
    args = ap.parse_args()
    bg_colors = 0 if args.no_quantize else 56
    p_colors = 0 if args.no_quantize else 40

    if not args.skip_process:
        if args.pilot:
            p_src = RAW_PORTRAIT / "amina_neutral.png"
            bg_candidates = sorted(RAW_BG.glob("bg_clinic.*"))
            if not p_src.exists() or not bg_candidates:
                raise SystemExit("pilot assets missing: expected amina_neutral.png and bg_clinic.*")
            process_portrait(p_src, OUT_PORTRAIT / "amina_neutral.png", colors=p_colors)
            process_background(bg_candidates[0], OUT_BG / "bg_clinic.png", colors=bg_colors)
            print(f"processed pilot: {p_src.name} -> 256x256, {bg_candidates[0].name} -> 360x800")
            return 0

        bgs = sorted(RAW_BG.glob("*"))
        if len(bgs) != 10:
            raise SystemExit(f"expected 10 raw backgrounds, found {len(bgs)}")
        for src in bgs:
            process_background(src, OUT_BG / f"{src.stem}.png", colors=bg_colors)
        portraits = sorted(RAW_PORTRAIT.glob("*.png"))
        if len(portraits) != 24:
            raise SystemExit(f"expected 24 raw portraits (8x3), found {len(portraits)}")
        for src in portraits:
            process_portrait(src, OUT_PORTRAIT / f"{src.stem}.png", colors=p_colors)
        print(f"processed {len(bgs)} backgrounds + {len(portraits)} portraits")
    if args.bake:
        mp = shutil.which("mp") or str(Path.home() / ".cargo" / "bin" / "mp")
        bake_atlases(mp)
    return 0


if __name__ == "__main__":
    sys.exit(main())
