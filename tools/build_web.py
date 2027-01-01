#!/usr/bin/env python3
"""Build the web bundle, prune unused runtime assets, and inject a loading UI.

Usage:
  python3 tools/build_web.py              # build + prune + inject
  python3 tools/build_web.py --skip-build # prune + inject existing dist/web
"""

from __future__ import annotations

import argparse
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DIST_WEB = ROOT / "dist" / "web"
BACKDROP = "#2b1b11"
DEFAULT_DESIGN_W = 1080
DEFAULT_DESIGN_H = 2400
LANDSCAPE_DESIGN_W = 1920
LANDSCAPE_DESIGN_H = 1080
LANDSCAPE_THRESHOLD = 1.15
DESKTOP_SCENE = "main_desktop.scene.json"
DESKTOP_MANIFEST = "mp_web_desktop.json"
ASSET_PREFIX = "assets/"
ASSET_REF_RE = re.compile(r"(?:assets/[A-Za-z0-9_./-]+)")


def find_mp() -> str:
    mp = shutil.which("mp")
    if mp:
        return mp
    candidate = Path.home() / ".cargo" / "bin" / "mp"
    if candidate.exists():
        return str(candidate)
    raise SystemExit("error: `mp` CLI not found (install MindPalace or add ~/.cargo/bin to PATH)")


def run_build() -> None:
    mp = find_mp()
    print(f"[build_web] running: {mp} build web --release --out dist/web --json")
    proc = subprocess.run(
        [mp, "build", "web", "--release", "--out", "dist/web", "--json"],
        cwd=ROOT,
        text=True,
        capture_output=True,
    )
    sys.stdout.write(proc.stdout)
    if proc.returncode != 0:
        sys.stderr.write(proc.stderr)
        raise SystemExit(f"error: mp build web failed with exit code {proc.returncode}")
    (DIST_WEB / ".nojekyll").touch()


def collect_strings(node, out: set[str]) -> None:
    if isinstance(node, dict):
        for value in node.values():
            collect_strings(value, out)
    elif isinstance(node, list):
        for item in node:
            collect_strings(item, out)
    elif isinstance(node, str):
        out.add(node)


def add_sidecar_images(asset: str, keep: set[str]) -> None:
    path = DIST_WEB / asset
    if not path.is_file():
        return
    if asset.endswith(".atlas.json") or asset.endswith(".msdf.json"):
        try:
            meta = json.loads(path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            return
        image = meta.get("image")
        if isinstance(image, str) and image:
            rel = Path(asset).parent / image
            keep.add(rel.as_posix())


def scene_asset_list(scene_rel: str) -> list[str]:
    scene_path = DIST_WEB / scene_rel
    if not scene_path.is_file():
        raise SystemExit(f"error: scene file missing from web build: {scene_rel!r}")

    scene = json.loads(scene_path.read_text(encoding="utf-8"))
    strings: set[str] = set()
    collect_strings(scene, strings)

    keep: set[str] = set()
    for value in strings:
        if ASSET_REF_RE.fullmatch(value):
            keep.add(value)
        else:
            for match in ASSET_REF_RE.findall(value):
                keep.add(match)

    for asset in list(keep):
        add_sidecar_images(asset, keep)

    missing = sorted(asset for asset in keep if not (DIST_WEB / asset).is_file())
    if missing:
        raise SystemExit(
            f"error: runtime assets referenced by {scene_rel} are missing from build:\n  "
            + "\n  ".join(missing)
        )
    return sorted(asset for asset in keep if asset.startswith(ASSET_PREFIX))


def runtime_keep_list(manifest: dict) -> list[str]:
    scene_rel = manifest.get("scene")
    if not isinstance(scene_rel, str) or not (DIST_WEB / scene_rel).is_file():
        raise SystemExit(f"error: scene file missing from web build: {scene_rel!r}")
    assets = set(scene_asset_list(scene_rel))
    # Dynamic ending covers atlas is swapped onto ENTITY_BG / ENTITY_MODAL_PORTRAIT at runtime.
    endings_atlas = "assets/atlases/endings.atlas.json"
    if (DIST_WEB / endings_atlas).is_file():
        assets.add(endings_atlas)
        add_sidecar_images(endings_atlas, assets)
    return [scene_rel, *sorted(a for a in assets if a.startswith(ASSET_PREFIX))]


def prune_unused_assets(keep: list[str]) -> tuple[int, int]:
    keep_set = set(keep)
    assets_root = DIST_WEB / "assets"
    removed_files = 0
    removed_bytes = 0
    if assets_root.is_dir():
        for path in sorted(assets_root.rglob("*"), reverse=True):
            if path.is_file():
                rel = path.relative_to(DIST_WEB).as_posix()
                if rel not in keep_set:
                    removed_bytes += path.stat().st_size
                    path.unlink()
                    removed_files += 1
            elif path.is_dir():
                try:
                    path.rmdir()
                except OSError:
                    pass
    return removed_files, removed_bytes


def rewrite_manifest(assets: list[str]) -> None:
    manifest_path = DIST_WEB / "mp_web.json"
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    portrait_scene = manifest.get("scene", "main.scene.json")
    manifest["assets"] = [portrait_scene, *assets]
    manifest_path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    desktop = dict(manifest)
    desktop["scene"] = DESKTOP_SCENE
    desktop["assets"] = [DESKTOP_SCENE, *assets]
    (DIST_WEB / DESKTOP_MANIFEST).write_text(
        json.dumps(desktop, indent=2) + "\n", encoding="utf-8"
    )


LOADING_HTML = """<div id="mp-loading" role="status" aria-live="polite">
  <div class="mp-loading-title">أيام الجسر المقطوع</div>
  <div class="mp-loading-sub">Days of the Broken Bridge</div>
  <div class="mp-loading-bar"><div id="mp-loading-fill"></div></div>
  <div id="mp-loading-text">جارٍ التحميل…</div>
</div>
<style id="mp-loading-style">
html, body, #mindpalace-canvas { background: #2b1b11 !important; }
#mp-loading {
  position: fixed; inset: 0; z-index: 2147483646; display: flex; flex-direction: column;
  align-items: center; justify-content: center; gap: 14px; padding: 24px;
  background: radial-gradient(circle at 50% 40%, #3A2618 0%, #2B1B11 70%);
  color: #F0C674; text-align: center; font-family: system-ui, -apple-system, "Segoe UI", Tahoma, sans-serif;
  transition: opacity 0.35s ease;
}
#mp-loading.mp-hidden { opacity: 0; pointer-events: none; }
.mp-loading-title { font-size: clamp(28px, 7vw, 52px); font-weight: 800; letter-spacing: 0.5px; }
.mp-loading-sub { font-size: clamp(13px, 2.6vw, 18px); color: #C8B48A; letter-spacing: 2px; text-transform: uppercase; }
.mp-loading-bar { width: min(360px, 80vw); height: 10px; border-radius: 5px; background: #2E3344; overflow: hidden; border: 1px solid #3B4155; }
#mp-loading-fill { height: 100%; width: 0%; border-radius: 5px; background: linear-gradient(90deg, #C8943E, #F0C674); transition: width 0.2s ease; }
#mp-loading-text { font-size: 14px; color: #A8A296; min-height: 20px; }
</style>
"""


def read_design_size(scene_rel: str, fallback: tuple[int, int]) -> tuple[int, int]:
    width, height = fallback
    for scene_path in (DIST_WEB / scene_rel, ROOT / scene_rel):
        try:
            scene = json.loads(scene_path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            continue
        canvas = scene.get("canvas") if isinstance(scene, dict) else None
        if isinstance(canvas, dict):
            raw_w = canvas.get("width")
            raw_h = canvas.get("height")
            if isinstance(raw_w, (int, float)) and raw_w > 0:
                width = int(raw_w)
            if isinstance(raw_h, (int, float)) and raw_h > 0:
                height = int(raw_h)
            break
    return width, height


def build_head_meta() -> str:
    return (
        '<meta name="viewport" content="width=device-width, initial-scale=1.0, '
        'maximum-scale=1.0, user-scalable=no, viewport-fit=cover">\n'
        f'<meta name="theme-color" content="{BACKDROP}">\n'
        '<meta name="mobile-web-app-capable" content="yes">\n'
        '<meta name="apple-mobile-web-app-capable" content="yes">\n'
        '<meta name="apple-mobile-web-app-status-bar-style" content="black-translucent">\n'
        '<link rel="manifest" href="./manifest.webmanifest">'
    )


def build_viewport_style(design_w: int, design_h: int) -> str:
    return f"""<style id="mp-viewport-style">
html, body {{
  margin: 0;
  width: 100%;
  width: 100dvw;
  height: 100%;
  height: 100dvh;
  overflow: hidden;
  overscroll-behavior: none;
  touch-action: none;
  background: {BACKDROP};
}}
body {{
  box-sizing: border-box;
  padding: env(safe-area-inset-top) env(safe-area-inset-right) env(safe-area-inset-bottom) env(safe-area-inset-left);
  display: flex;
  align-items: center;
  justify-content: center;
}}
#mp-stage {{
  position: relative;
  width: 100%;
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  box-sizing: border-box;
}}
#mindpalace-canvas {{
  display: block;
  max-width: 100%;
  max-height: 100%;
  width: auto;
  height: auto;
  aspect-ratio: {design_w} / {design_h};
  touch-action: none;
  background: {BACKDROP};
}}
</style>"""


def patch_head(html: str, design_w: int, design_h: int) -> str:
    for pattern in (
        r'<meta\s+name="theme-color"[^>]*>\n?',
        r'<meta\s+name="mobile-web-app-capable"[^>]*>\n?',
        r'<meta\s+name="apple-mobile-web-app-capable"[^>]*>\n?',
        r'<meta\s+name="apple-mobile-web-app-status-bar-style"[^>]*>\n?',
        r'<link\s+rel="manifest"[^>]*>\n?',
        r'<style id="mp-viewport-style">.*?</style>\n?',
    ):
        html = re.sub(pattern, "", html, flags=re.IGNORECASE | re.DOTALL)

    head_meta = build_head_meta()
    viewport_re = re.compile(r'<meta\s+name="viewport"[^>]*>', re.IGNORECASE)
    if viewport_re.search(html):
        html = viewport_re.sub(head_meta, html, count=1)
    elif "</head>" in html:
        html = html.replace("</head>", head_meta + "\n</head>", 1)
    else:
        raise SystemExit("error: generated index.html is missing </head>")

    head_end = html.find("</head>")
    head_part = html[:head_end]
    style_matches = list(
        re.finditer(r'<style(?![^>]*\bid=)[^>]*>.*?</style>', head_part, flags=re.DOTALL | re.IGNORECASE)
    )
    insert_at = style_matches[-1].end() if style_matches else head_end
    viewport_style = build_viewport_style(design_w, design_h)
    html = html[:insert_at] + "\n" + viewport_style + html[insert_at:]
    return html


def wrap_canvas(html: str) -> str:
    html = re.sub(
        r'<div id="mp-stage">\s*(<canvas\b[^>]*></canvas>)\s*</div>',
        r"\1",
        html,
        count=1,
        flags=re.DOTALL,
    )
    canvas_match = re.search(r'<canvas\b[^>]*id="mindpalace-canvas"[^>]*>\s*</canvas>', html)
    if not canvas_match:
        raise SystemExit('error: generated index.html is missing <canvas id="mindpalace-canvas">')
    canvas_tag = canvas_match.group(0)
    wrapped = '<div id="mp-stage">\n' + canvas_tag + '\n</div>'
    return html[:canvas_match.start()] + wrapped + html[canvas_match.end():]


def build_viewport_sync_script(
    portrait_w: int, portrait_h: int, landscape_w: int, landscape_h: int
) -> str:
    return f"""<script id="mp-viewport-sync">
(function () {{
  var PORTRAIT_W = {portrait_w};
  var PORTRAIT_H = {portrait_h};
  var LANDSCAPE_W = {landscape_w};
  var LANDSCAPE_H = {landscape_h};
  var stage = document.getElementById("mp-stage");
  var canvas = document.getElementById("mindpalace-canvas");
  if (!stage || !canvas) return;

  // Lock the canonical aspect ratio once at page boot so browser resizes never stretch the canvas.
  var boot_vv = window.visualViewport;
  var boot_vw = window.innerWidth || (boot_vv ? boot_vv.width : PORTRAIT_W);
  var boot_vh = window.innerHeight || (boot_vv ? boot_vv.height : PORTRAIT_H);
  var IS_LANDSCAPE = boot_vh > 0 && (boot_vw / boot_vh) >= {LANDSCAPE_THRESHOLD};
  var DESIGN_W = IS_LANDSCAPE ? LANDSCAPE_W : PORTRAIT_W;
  var DESIGN_H = IS_LANDSCAPE ? LANDSCAPE_H : PORTRAIT_H;
  window.__mpIsLandscape = IS_LANDSCAPE;
  window.__mpDesignW = DESIGN_W;
  window.__mpDesignH = DESIGN_H;
  canvas.style.aspectRatio = DESIGN_W + " / " + DESIGN_H;

  function fit() {{
    var vv = window.visualViewport;
    var vw = vv ? Math.min(window.innerWidth, vv.width) : window.innerWidth;
    var vh = vv ? Math.min(window.innerHeight, vv.height) : window.innerHeight;
    var body = document.body;
    if (body) {{
      body.style.width = vw + "px";
      body.style.height = vh + "px";
    }}
    var cs = body ? window.getComputedStyle(body) : null;
    var padX = cs ? (parseFloat(cs.paddingLeft) || 0) + (parseFloat(cs.paddingRight) || 0) : 0;
    var padY = cs ? (parseFloat(cs.paddingTop) || 0) + (parseFloat(cs.paddingBottom) || 0) : 0;
    var availW = Math.max(1, vw - padX);
    var availH = Math.max(1, vh - padY);
    stage.style.width = availW + "px";
    stage.style.height = availH + "px";
    var scale = Math.min(availW / DESIGN_W, availH / DESIGN_H);
    var cssW = Math.max(1, Math.floor(DESIGN_W * scale));
    var cssH = Math.max(1, Math.floor(DESIGN_H * scale));
    canvas.style.width = cssW + "px";
    canvas.style.height = cssH + "px";
  }}

  var rafId = 0;
  function scheduleFit() {{
    if (rafId) cancelAnimationFrame(rafId);
    rafId = requestAnimationFrame(function () {{ rafId = 0; fit(); }});
  }}

  fit();
  window.addEventListener("resize", scheduleFit, {{ passive: true }});
  window.addEventListener("orientationchange", function () {{
    scheduleFit();
    setTimeout(fit, 150);
  }}, {{ passive: true }});
  window.addEventListener("pageshow", scheduleFit, {{ passive: true }});
  if (window.visualViewport) {{
    window.visualViewport.addEventListener("resize", scheduleFit, {{ passive: true }});
    window.visualViewport.addEventListener("scroll", scheduleFit, {{ passive: true }});
  }}
}})();
</script>"""


def write_manifest() -> None:
    manifest = {
        "name": "أيام الجسر المقطوع — Days of the Broken Bridge",
        "short_name": "الجسر المقطوع",
        "start_url": "./",
        "scope": "./",
        "display": "standalone",
        "orientation": "portrait",
        "background_color": BACKDROP,
        "theme_color": BACKDROP,
    }
    (DIST_WEB / "manifest.webmanifest").write_text(
        json.dumps(manifest, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )


def build_boot_script(assets: list[str], entry_js: str) -> str:
    assets_json = json.dumps(assets, ensure_ascii=False)
    entry_json = json.dumps(entry_js)
    return f"""<script id="mp-boot-preload">
(function () {{
  var ASSETS = {assets_json};
  var overlay = document.getElementById("mp-loading");
  var fill = document.getElementById("mp-loading-fill");
  var text = document.getElementById("mp-loading-text");
  var loadedFiles = 0, loadedBytes = 0, totalBytes = 0;
  var modulePromise = import({entry_json});
  modulePromise.catch(function () {{}});
  window.__mpModulePromise = modulePromise;

  function update() {{
    var pct;
    if (totalBytes > 0) {{
      pct = Math.min(99, Math.floor((loadedBytes / totalBytes) * 100));
    }} else {{
      pct = Math.floor((loadedFiles / Math.max(1, ASSETS.length)) * 100);
    }}
    if (fill) fill.style.width = pct + "%";
    if (text) {{
      var mb = (loadedBytes / 1048576).toFixed(1);
      text.textContent = "جارٍ التحميل… " + loadedFiles + "/" + ASSETS.length + " (" + mb + " MB)";
    }}
  }}

  function fetchAsset(path) {{
    return fetch(path).then(function (res) {{
      if (!res.ok) throw new Error("HTTP " + res.status + " for " + path);
      var len = Number(res.headers.get("content-length") || "0");
      if (len > 0) totalBytes += len;
      if (res.body && res.body.getReader) {{
        var reader = res.body.getReader();
        function pump() {{
          return reader.read().then(function (chunk) {{
            if (chunk.done) return;
            loadedBytes += chunk.value ? chunk.value.byteLength : 0;
            update();
            return pump();
          }});
        }}
        return pump();
      }}
      return res.arrayBuffer().then(function (buf) {{
        loadedBytes += buf.byteLength;
        update();
      }});
    }}).then(function () {{
      loadedFiles += 1;
      update();
    }});
  }}

  window.__mpPreload = Promise.allSettled(ASSETS.map(fetchAsset)).then(function (results) {{
    var failed = results.filter(function (r) {{ return r.status === "rejected"; }});
    if (failed.length > 0) {{
      console.warn("[mp] preload issues:", failed.length);
    }}
    if (fill) fill.style.width = "100%";
    if (text) text.textContent = "جارٍ تهيئة المحرك…";
  }});

  function hideOverlay(immediate) {{
    if (!overlay) return;
    if (immediate) {{
      overlay.remove();
      return;
    }}
    overlay.classList.add("mp-hidden");
    setTimeout(function () {{ if (overlay) overlay.remove(); }}, 450);
  }}
  function checkState() {{
    var state = document.documentElement.getAttribute("data-mp-state");
    if (state === "ready") hideOverlay(false);
    else if (state === "error") hideOverlay(true);
  }}
  new MutationObserver(checkState).observe(document.documentElement, {{
    attributes: true,
    attributeFilter: ["data-mp-state"]
  }});
  checkState();
  update();
}})();
</script>
"""


def inject_loading_ui(keep: list[str]) -> None:
    index_path = DIST_WEB / "index.html"
    html = index_path.read_text(encoding="utf-8")
    if 'id="mp-loading"' in html:
        html = re.sub(r'\n*<div id="mp-loading".*?</style>[ \t]*\n*', "", html, flags=re.DOTALL)
        html = re.sub(r'\n*<script id="mp-boot-preload">.*?</script>[ \t]*\n*', "", html, flags=re.DOTALL)
        html = re.sub(
            r"const __mpModPromise = window\.__mpModulePromise \|\| import\((['\"][^'\"]+\.js['\"])\);\n"
            r"const mod = await __mpModPromise;\n"
            r"await \(window\.__mpPreload \|\| Promise\.resolve\(\)\);",
            r"const mod = await import(\1);",
            html,
        )
    html = re.sub(r'\n*<script id="mp-viewport-sync">.*?</script>[ \t]*\n*', "", html, flags=re.DOTALL)

    design_w, design_h = read_design_size("main.scene.json", (DEFAULT_DESIGN_W, DEFAULT_DESIGN_H))
    landscape_w, landscape_h = read_design_size(
        DESKTOP_SCENE, (LANDSCAPE_DESIGN_W, LANDSCAPE_DESIGN_H)
    )
    html = patch_head(html, design_w, design_h)
    html = wrap_canvas(html)

    assets = [asset for asset in keep if asset.startswith(ASSET_PREFIX)]
    import_match = re.search(r"import\((['\"])([^'\"]+\.js)\1\)", html)
    entry_js = import_match.group(2) if import_match else "days_of_the_broken_bridge.js"

    html = html.replace("<body>", "<body>\n" + LOADING_HTML, 1)
    if "</body>" not in html:
        raise SystemExit("error: generated index.html is missing </body>")
    html = re.sub(r'[ \t]*\n*</body>', "\n</body>", html, count=1)
    html = html.replace(
        "</body>",
        build_boot_script(assets, entry_js).rstrip("\n")
        + "\n"
        + build_viewport_sync_script(design_w, design_h, landscape_w, landscape_h)
        + "\n</body>",
        1,
    )

    import_pattern = re.compile(r"const mod = await import\((['\"])[^'\"]+\.js\1\);")
    if import_pattern.search(html):
        html = import_pattern.sub(
            "const __mpModPromise = window.__mpModulePromise || import("
            + json.dumps(entry_js)
            + ");\nconst mod = await __mpModPromise;\n"
            "await (window.__mpPreload || Promise.resolve());",
            html,
            count=1,
        )
    else:
        print("[build_web] warning: could not patch module import to await preload", file=sys.stderr)

    index_path.write_text(html, encoding="utf-8")


def main() -> int:
    ap = argparse.ArgumentParser(description="Build/prune/inject the MindPalace web bundle")
    ap.add_argument("--skip-build", action="store_true", help="reuse existing dist/web output")
    args = ap.parse_args()

    if not args.skip_build:
        run_build()
    if not (DIST_WEB / "mp_web.json").is_file():
        raise SystemExit(f"error: {DIST_WEB / 'mp_web.json'} not found; run without --skip-build")

    manifest = json.loads((DIST_WEB / "mp_web.json").read_text(encoding="utf-8"))
    before_count = len(manifest.get("assets", []))
    desktop_source = ROOT / DESKTOP_SCENE
    if not desktop_source.is_file():
        raise SystemExit(f"error: {desktop_source} not found; run python3 tools/build_scene.py")
    shutil.copy2(desktop_source, DIST_WEB / DESKTOP_SCENE)
    portrait_assets = scene_asset_list(manifest.get("scene", "main.scene.json"))
    desktop_assets = scene_asset_list(DESKTOP_SCENE)
    shared = set(portrait_assets) | set(desktop_assets)
    # Dynamic ending covers atlas is swapped onto ENTITY_BG / ENTITY_MODAL_PORTRAIT at runtime.
    endings_atlas = "assets/atlases/endings.atlas.json"
    if (DIST_WEB / endings_atlas).is_file():
        shared.add(endings_atlas)
        add_sidecar_images(endings_atlas, shared)
    assets = sorted(a for a in shared if a.startswith(ASSET_PREFIX))
    keep = ["main.scene.json", DESKTOP_SCENE, *assets]
    removed_files, removed_bytes = prune_unused_assets(keep)
    rewrite_manifest(assets)
    write_manifest()
    inject_loading_ui(assets)

    print(f"[build_web] manifest assets: {before_count} -> {len(assets)} shared")
    print(f"[build_web] pruned files: {removed_files} ({removed_bytes / 1048576:.2f} MB)")
    print("[build_web] kept assets:")
    for asset in keep:
        size = (DIST_WEB / asset).stat().st_size
        print(f"  - {asset} ({size} bytes)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
