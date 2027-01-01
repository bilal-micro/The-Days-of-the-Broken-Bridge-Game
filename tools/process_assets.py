#!/usr/bin/env python3
"""Deterministic Stardew Valley 16-bit pixel-art processing pipeline.

Reads raw assets from assets/raw/{backgrounds,portraits}, snaps them onto exact
integer pixel grids with zero dithering, upscales cleanly with Image.NEAREST so
edges remain razor-sharp even under bilinear GPU sampling, writes deterministic
PNGs under assets/processed/, and optionally invokes `mp bake atlas`.

Exact integer grids:
  backgrounds: 180x400 -> Image.NEAREST x2 -> 360x800 RGB
  portraits:   128x128 -> Image.NEAREST x2 -> 256x256 RGBA
"""
from __future__ import annotations

import argparse
from collections import Counter, deque
import shutil
import subprocess
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
RAW_BG = ROOT / "assets" / "raw" / "backgrounds"
RAW_PORTRAIT = ROOT / "assets" / "raw" / "portraits"
RAW_ENDINGS = ROOT / "assets" / "raw" / "endings"
OUT_BG = ROOT / "assets" / "processed" / "backgrounds"
OUT_PORTRAIT = ROOT / "assets" / "processed" / "portraits"
OUT_ENDINGS = ROOT / "assets" / "processed" / "endings"
ATLAS_DIR = ROOT / "assets" / "atlases"

CHARACTERS = ("amina", "hassan", "kamal", "mansour", "rustum", "salem", "tariq", "yusuf")
BASE_EXPRS = ("neutral", "intense", "troubled", "nervous", "happy")

BG_GRID = (180, 400)
BG_SIZE = (360, 800)  # exact x2 integer upscale; drawn at 3x -> 1080x2400

PORTRAIT_GRID = (128, 128)
PORTRAIT_SIZE = (256, 256)  # exact x2 integer upscale; crisp Stardew bust

# All 10 backgrounds are native bespoke Stardew Valley-style plates carrying their final palette.
NATIVE_STARDEW_BGS = {
    "bg_audit_office",
    "bg_canal_night",
    "bg_clinic",
    "bg_courtyard",
    "bg_director_office",
    "bg_fire_archive",
    "bg_locomotive_shed",
    "bg_mail_room",
    "bg_station_rain",
    "bg_water_tower",
}


def _quantize_no_dither(rgb: Image.Image, colors: int = 48) -> Image.Image:
    """Clean, zero-dither palette quantization for cohesive pixel color bands."""
    pal = rgb.quantize(colors=colors, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
    return pal.convert("RGB")


def _exterior_transparent_mask(px, w: int, h: int) -> list[list[bool]]:
    """4-connected BFS mask of transparent pixels reachable from TOP/LEFT/RIGHT edges only.

    Never seeds from the bottom edge so shirts/coats meeting y=h-1 cannot be eaten upward.
    """
    ext = [[False] * w for _ in range(h)]
    q: deque[tuple[int, int]] = deque()
    for x in range(w):
        if px[x, 0][3] == 0 and not ext[0][x]:
            ext[0][x] = True
            q.append((x, 0))
    for y in range(h):
        for x in (0, w - 1):
            if px[x, y][3] == 0 and not ext[y][x]:
                ext[y][x] = True
                q.append((x, y))
    while q:
        cx, cy = q.popleft()
        for nx, ny in ((cx - 1, cy), (cx + 1, cy), (cx, cy - 1), (cx, cy + 1)):
            if 0 <= nx < w and 0 <= ny < h and not ext[ny][nx] and px[nx, ny][3] == 0:
                ext[ny][nx] = True
                q.append((nx, ny))
    return ext


def _remove_stray_islands(rgba: Image.Image) -> Image.Image:
    """Keep only the primary connected opaque silhouette; erase stray floating specks."""
    w, h = rgba.size
    px = rgba.load()
    vis = [[False] * w for _ in range(h)]
    best_comp: list[tuple[int, int]] = []
    for y in range(h):
        for x in range(w):
            if px[x, y][3] > 0 and not vis[y][x]:
                comp: list[tuple[int, int]] = []
                q: deque[tuple[int, int]] = deque([(x, y)])
                vis[y][x] = True
                while q:
                    cx, cy = q.popleft()
                    comp.append((cx, cy))
                    for nx, ny in ((cx - 1, cy), (cx + 1, cy), (cx, cy - 1), (cx, cy + 1)):
                        if 0 <= nx < w and 0 <= ny < h and not vis[ny][nx] and px[nx, ny][3] > 0:
                            vis[ny][nx] = True
                            q.append((nx, ny))
                if len(comp) > len(best_comp):
                    best_comp = comp
    keep = [[False] * w for _ in range(h)]
    for cx, cy in best_comp:
        keep[cy][cx] = True
    for y in range(h):
        for x in range(w):
            if px[x, y][3] > 0 and not keep[y][x]:
                px[x, y] = (0, 0, 0, 0)
    return rgba


def _fill_interior_holes(rgba: Image.Image, seal_bottom_span: bool = True) -> Image.Image:
    """Restore any enclosed transparent holes (and bottom torso notches) to solid alpha=255."""
    w, h = rgba.size
    px = rgba.load()

    # Optional: seal concave bottom-edge torso notches between the leftmost & rightmost bottom opaque px.
    if seal_bottom_span:
        xs = [x for x in range(w) if px[x, h - 1][3] > 0]
        if len(xs) >= 2:
            lo, hi = xs[0], xs[-1]
            # Seed temporary opaque barrier along bottom span so interior BFS seals notches.
            barrier = [(x, h - 1) for x in range(lo, hi + 1) if px[x, h - 1][3] == 0]
            for bx, by in barrier:
                px[bx, by] = (0, 0, 0, 255)
            ext = _exterior_transparent_mask(px, w, h)
            for bx, by in barrier:
                px[bx, by] = (0, 0, 0, 0)
        else:
            ext = _exterior_transparent_mask(px, w, h)
    else:
        ext = _exterior_transparent_mask(px, w, h)

    holes: set[tuple[int, int]] = set()
    for y in range(h):
        for x in range(w):
            if px[x, y][3] == 0 and not ext[y][x]:
                holes.add((x, y))

    if not holes:
        return rgba

    # If a hole pixel still carries real non-black RGB, restore alpha directly; otherwise inpaint iteratively.
    to_inpaint: set[tuple[int, int]] = set()
    for hx, hy in holes:
        r, g, b, _ = px[hx, hy]
        if (r, g, b) != (0, 0, 0):
            px[hx, hy] = (r, g, b, 255)
        else:
            to_inpaint.add((hx, hy))

    # Iterative boundary-inward neighbor median/mean fill so clothing colors propagate seamlessly.
    while to_inpaint:
        filled_now: list[tuple[int, int, tuple[int, int, int, int]]] = []
        for hx, hy in to_inpaint:
            nbs = []
            for nx, ny in ((hx - 1, hy), (hx + 1, hy), (hx, hy - 1), (hx, hy + 1)):
                if 0 <= nx < w and 0 <= ny < h and px[nx, ny][3] == 255:
                    nbs.append(px[nx, ny][:3])
            if nbs:
                n = len(nbs)
                r = sum(c[0] for c in nbs) // n
                g = sum(c[1] for c in nbs) // n
                b = sum(c[2] for c in nbs) // n
                filled_now.append((hx, hy, (r, g, b, 255)))
        if not filled_now:
            break
        for hx, hy, col in filled_now:
            px[hx, hy] = col
            to_inpaint.discard((hx, hy))
    return rgba


def _strip_uniform_bg(im: Image.Image, tolerance: int = 36) -> Image.Image:
    """Border-seeded flood-fill from TOP/LEFT/RIGHT edges ONLY + hole fill + speck cleanup."""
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
        rgba = _remove_stray_islands(rgba)
        return _fill_interior_holes(rgba, seal_bottom_span=True)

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

    # Seed 4-connected BFS ONLY from TOP, LEFT, and RIGHT borders (never bottom edge!).
    visited = [[False] * w for _ in range(h)]
    q: deque[tuple[int, int]] = deque()
    for x in range(w):
        if is_bg(px[x, 0]):
            visited[0][x] = True
            q.append((x, 0))
    for y in range(h):
        for x in (0, w - 1):
            if not visited[y][x] and is_bg(px[x, y]):
                visited[y][x] = True
                q.append((x, y))

    while q:
        cx, cy = q.popleft()
        r, g, b, _ = px[cx, cy]
        px[cx, cy] = (r, g, b, 0)
        for nx, ny in ((cx - 1, cy), (cx + 1, cy), (cx, cy - 1), (cx, cy + 1)):
            if 0 <= nx < w and 0 <= ny < h and not visited[ny][nx]:
                if is_bg(px[nx, ny]):
                    visited[ny][nx] = True
                    q.append((nx, ny))

    rgba = _remove_stray_islands(rgba)
    return _fill_interior_holes(rgba, seal_bottom_span=True)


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
    if colors > 0:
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

    # Downsample RGB and Alpha with BOX so crisp eyes, glasses, mustaches, and expressions survive intact.
    rgb_small = cropped.convert("RGB").resize((nw, nh), Image.Resampling.BOX)
    a_small = cropped.getchannel("A").resize((nw, nh), Image.Resampling.BOX)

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

    grid = _remove_stray_islands(grid)
    grid = _fill_interior_holes(grid, seal_bottom_span=True)
    out = grid.resize(PORTRAIT_SIZE, Image.Resampling.NEAREST)
    dst.parent.mkdir(parents=True, exist_ok=True)
    out.save(dst, format="PNG", optimize=True)


def bake_atlases(mp: str) -> None:
    ATLAS_DIR.mkdir(parents=True, exist_ok=True)
    atlases = [
        ("backgrounds", OUT_BG, "2048"),
        ("portraits", OUT_PORTRAIT, "2048"),
        ("endings", OUT_ENDINGS, "2048"),
    ]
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
        stem_set = {p.stem for p in portraits}
        missing = [
            f"{char}_{expr}"
            for char in CHARACTERS
            for expr in BASE_EXPRS
            if f"{char}_{expr}" not in stem_set
        ]
        if missing:
            raise SystemExit(f"missing required base portraits ({len(missing)}): {', '.join(missing)}")
        for src in portraits:
            parts = src.stem.split("_")
            if len(parts) not in (2, 3) or parts[0] not in CHARACTERS or parts[-1] not in BASE_EXPRS:
                raise SystemExit(f"unexpected portrait filename format: {src.name}")
            process_portrait(src, OUT_PORTRAIT / f"{src.stem}.png", colors=p_colors)
        endings = sorted(RAW_ENDINGS.glob("ending_*.jpg")) + sorted(RAW_ENDINGS.glob("ending_*.png"))
        endings = sorted({p.stem: p for p in endings}.values(), key=lambda p: p.stem)
        if len(endings) != 6:
            raise SystemExit(f"expected 6 raw ending covers (ending_01..06), found {len(endings)}")
        for src in endings:
            process_background(src, OUT_ENDINGS / f"{src.stem}.png", colors=bg_colors)
        print(f"processed {len(bgs)} backgrounds + {len(portraits)} portraits + {len(endings)} ending covers")
    if args.bake:
        mp = shutil.which("mp") or str(Path.home() / ".cargo" / "bin" / "mp")
        bake_atlases(mp)
    return 0


if __name__ == "__main__":
    sys.exit(main())
