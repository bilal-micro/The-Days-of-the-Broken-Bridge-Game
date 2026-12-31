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


def runtime_keep_list(manifest: dict) -> list[str]:
    scene_rel = manifest.get("scene")
    if not isinstance(scene_rel, str) or not (DIST_WEB / scene_rel).is_file():
        raise SystemExit(f"error: scene file missing from web build: {scene_rel!r}")

    scene = json.loads((DIST_WEB / scene_rel).read_text(encoding="utf-8"))
    strings: set[str] = set()
    collect_strings(scene, strings)

    keep: set[str] = {scene_rel}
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
        raise SystemExit("error: runtime assets referenced by scene are missing from build:\n  " + "\n  ".join(missing))

    for asset in keep:
        if asset.startswith(ASSET_PREFIX) and not (DIST_WEB / asset).is_file():
            raise SystemExit(f"error: asset listed in manifest does not exist: {asset}")

    ordered = sorted(asset for asset in keep if asset.startswith(ASSET_PREFIX))
    return [scene_rel, *ordered]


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


def rewrite_manifest(keep: list[str]) -> None:
    manifest_path = DIST_WEB / "mp_web.json"
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    manifest["assets"] = keep
    manifest_path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")


LOADING_HTML = """<div id="mp-loading" role="status" aria-live="polite">
  <div class="mp-loading-title">أيام الجسر المقطوع</div>
  <div class="mp-loading-sub">Days of the Broken Bridge</div>
  <div class="mp-loading-bar"><div id="mp-loading-fill"></div></div>
  <div id="mp-loading-text">جارٍ التحميل…</div>
</div>
<style id="mp-loading-style">
html, body, #mindpalace-canvas { background: #1B1E28 !important; }
#mp-loading {
  position: fixed; inset: 0; z-index: 2147483646; display: flex; flex-direction: column;
  align-items: center; justify-content: center; gap: 14px; padding: 24px;
  background: radial-gradient(circle at 50% 40%, #262B3A 0%, #1B1E28 70%);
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
        html = re.sub(r'<div id="mp-loading".*?</style>\n?', "", html, flags=re.DOTALL)
        html = re.sub(r'<script id="mp-boot-preload">.*?</script>\n?', "", html, flags=re.DOTALL)
        html = re.sub(
            r"const __mpModPromise = window\.__mpModulePromise \|\| import\((['\"][^'\"]+\.js['\"])\);\n"
            r"const mod = await __mpModPromise;\n"
            r"await \(window\.__mpPreload \|\| Promise\.resolve\(\)\);",
            r"const mod = await import(\1);",
            html,
        )

    assets = [asset for asset in keep if asset != "main.scene.json"]
    import_match = re.search(r"import\((['\"])([^'\"]+\.js)\1\)", html)
    entry_js = import_match.group(2) if import_match else "days_of_the_broken_bridge.js"

    html = html.replace("<body>", "<body>\n" + LOADING_HTML, 1)
    if "</body>" not in html:
        raise SystemExit("error: generated index.html is missing </body>")
    html = html.replace("</body>", build_boot_script(assets, entry_js) + "</body>", 1)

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
    keep = runtime_keep_list(manifest)
    removed_files, removed_bytes = prune_unused_assets(keep)
    rewrite_manifest(keep)
    inject_loading_ui(keep)

    print(f"[build_web] manifest assets: {before_count} -> {len(keep)}")
    print(f"[build_web] pruned files: {removed_files} ({removed_bytes / 1048576:.2f} MB)")
    print("[build_web] kept assets:")
    for asset in keep:
        size = (DIST_WEB / asset).stat().st_size
        print(f"  - {asset} ({size} bytes)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
