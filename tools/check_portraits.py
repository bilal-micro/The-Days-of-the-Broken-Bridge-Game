#!/usr/bin/env python3
"""Automated portrait integrity guard for Days of the Broken Bridge.

Fails (exit 1) if any processed portrait PNG in assets/processed/portraits/ has:
  - enclosed interior transparent holes (> 0 px)
  - disconnected stray opaque islands (> 0 islands outside primary silhouette)
  - semi-transparent fringe pixels (0 < alpha < 255)
  - mismatched dimensions across expressions of the same character
"""
from __future__ import annotations

from collections import deque
from pathlib import Path
import sys

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
PORTRAITS_DIR = ROOT / "assets" / "processed" / "portraits"


def audit_portrait(path: Path) -> tuple[tuple[int, int], int, int, int]:
    """Return ((w, h), interior_holes, stray_islands, semi_transparent_px)."""
    im = Image.open(path).convert("RGBA")
    w, h = im.size
    px = im.load()

    semi = sum(1 for y in range(h) for x in range(w) if 0 < px[x, y][3] < 255)

    # Exterior transparent mask (4-connected BFS from TOP/LEFT/RIGHT edges only).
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

    holes = sum(1 for y in range(h) for x in range(w) if px[x, y][3] == 0 and not ext[y][x])

    # Connected components of opaque pixels.
    vis = [[False] * w for _ in range(h)]
    comp_count = 0
    for y in range(h):
        for x in range(w):
            if px[x, y][3] > 0 and not vis[y][x]:
                comp_count += 1
                cq: deque[tuple[int, int]] = deque([(x, y)])
                vis[y][x] = True
                while cq:
                    cx, cy = cq.popleft()
                    for nx, ny in ((cx - 1, cy), (cx + 1, cy), (cx, cy - 1), (cx, cy + 1)):
                        if 0 <= nx < w and 0 <= ny < h and not vis[ny][nx] and px[nx, ny][3] > 0:
                            vis[ny][nx] = True
                            cq.append((nx, ny))
    islands = max(0, comp_count - 1)
    return (w, h), holes, islands, semi


def main() -> int:
    paths = sorted(PORTRAITS_DIR.glob("*.png"))
    if not paths:
        print(f"ERROR: no portraits found in {PORTRAITS_DIR}", file=sys.stderr)
        return 1
    required = {
        f"{char}_{expr}"
        for char in ("amina", "hassan", "kamal", "mansour", "rustum", "salem", "tariq", "yusuf")
        for expr in ("neutral", "intense", "troubled", "nervous", "happy")
    }
    present = {p.stem for p in paths}
    missing = sorted(required - present)
    if missing:
        print(f"ERROR: missing base portraits: {', '.join(missing)}", file=sys.stderr)
        return 1

    dims_by_char: dict[str, set[tuple[int, int]]] = {}
    errors: list[str] = []

    print(f"{'File':24s} {'Size':9s} {'Holes':>6s} {'Islands':>7s} {'Semi':>5s} Status")
    for p in paths:
        char = p.stem.split("_", 1)[0]
        size, holes, islands, semi = audit_portrait(p)
        dims_by_char.setdefault(char, set()).add(size)
        ok = (holes == 0 and islands == 0 and semi == 0)
        status = "OK" if ok else "FAIL"
        print(f"{p.name:24s} {size[0]:3d}x{size[1]:<5d} {holes:6d} {islands:7d} {semi:5d} {status}")
        if not ok:
            errors.append(f"{p.name}: holes={holes}, islands={islands}, semi={semi}")

    for char, sizes in sorted(dims_by_char.items()):
        if len(sizes) > 1:
            errors.append(f"{char}: mismatched expression dimensions {sorted(sizes)}")

    if errors:
        print("\nPORTRAIT INTEGRITY CHECK FAILED:", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    print(f"\nAll {len(paths)} portraits passed integrity checks.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
