# MindPalace Engine Gaps & Workarounds

This document catalogs every gap, limitation, and friction point encountered in the **MindPalace Engine** (`mp_runtime` / `mp_host` / `mp build` / asset tooling) while building and shipping this game, together with the exact workaround implemented in this repository.

It exists so maintainers can:

1. Understand why certain non-obvious code, build scripts, or entities exist.
2. Know what can be removed or simplified when upgrading the engine.
3. File precise, evidence-backed upstream engine issues.

| Field | Value |
| :--- | :--- |
| Repo | `/home/belal/AM Game-Orch` |
| Shipped engine version | `mp_runtime v0.21.0` (see `Cargo.lock`) |
| Baseline commit | `e95db5e5e4b8d7d2e81912fde415e642fff83a7a` (`master`) |
| Scope | Engine gaps only; game content/design choices are listed separately at the end |

---

## Summary Matrix

| ID | Area | Engine Gap | Severity | Primary Workaround Location |
| :--- | :--- | :--- | :--- | :--- |
| G01 | Text / BiDi | No runtime Arabic shaping or BiDi reordering | High | `tools/shape_story.py`, `core/src/rtl.rs` |
| G02 | Text / UI | `MAX_UI_LABEL_BYTES = 96` hard cap on UI labels | High | `tools/shape_story.py`, `tools/build_scene.py` |
| G03 | Text | No runtime word wrap or text-width measurement API | High | `core/src/rtl.rs`, `core/src/world.rs` |
| G04 | Font | Glyph self-overlap trips `CR-01` gate; no preload guarantee | Medium | `tools/shape_story.py`, `tools/build_scene.py` |
| G05 | Text | Empty `TextMsdf` strings render stale text | Medium | `core/src/world.rs` |
| G06 | Text | RTL typewriter reveal exposes LTR-stored suffix | Low | `core/src/world.rs` |
| G07 | UI | No name-addressed UI click event API | High | `core/src/ui.rs` |
| G08 | UI | No native scroll container or reusable modal primitive | High | `core/src/world.rs`, `tools/build_scene.py` |
| G09 | UI / Input | No scrollable touch handling for modal content | Medium | `core/src/runtime.rs` |
| G10 | UI / Input | Non-button areas require raw screen-coordinate hit tests | Low | `core/src/runtime.rs` |
| G11 | UI | No centered rule helper, bipolar bar, toast, or timer-bar primitive | Medium | `tools/build_scene.py`, `core/src/world.rs`, `core/src/tension.rs` |
| G12 | Input / Version | `v0.19.0` lacks `v0.21.0` Escape-key capture APIs | Medium | `core/src/runtime.rs`, `Cargo.lock` |
| G13 | Time | No engine wall-clock or local timezone API (under 60 Hz determinism) | Medium | `core/src/lib.rs`, `entry.rs`, `host/src/main.rs`, `core/src/state.rs` |
| G14 | Storage | No synchronous storage-confirmed persistence / legacy migration | Medium | `core/src/storage.rs`, `core/src/runtime.rs` |
| G15 | Web build | `mp build web` bundles unused source assets; boots to black screen | High | `tools/build_web.py` |
| G16 | Web build | Generated `index.html` lacks responsive viewport / safe-area / PWA | Medium | `tools/build_web.py` |
| G17 | Assets | Uncompressed `.rgba` atlas size; bilinear GPU sampling blurs pixel art | Medium | `tools/process_assets.py` |
| G18 | Desktop host | Host binary doesn't default to `preview` with no args | Low | `host/src/main.rs`, `tools/package_release.py` |
| G19 | Packaging | Scene JSON prefix/duplicate path mismatch with `mp_host.json` | Medium | `tools/build_scene.py`, `mp_host.json` |
| G20 | Android | `< 5 MB` base APK gate; `cdylib`-only; debug-sign bypass | High | `Cargo.toml`, `tools/package_release.py` |
| G21 | Packaging | Linux → Windows cross-compile leaks; raw assets staged | Medium | `tools/package_release.py` |
| G22 | Rendering | `Material2d` missing on Web/Android/`mp snap` and ignores `z_layer` on Desktop; `mp_ui` `safe_area` not applied to world entities | Low | `core/src/tension.rs`, `assets/shaders/tension_vignette.wgsl` |
| G23 | UI / Text | `v0.21.0` lacks runtime UI font-scale mutations & per-button `font_size` | Medium | `tools/build_scene.py`, `core/src/{ui,runtime}.rs` |

---

## 1. Arabic Text, BiDi, Font Baking & Measurement

### G01 — No runtime Arabic shaping or BiDi reordering
- **Gap:** The engine renders `TextMsdf` glyphs in stored order and has no Arabic contextual shaping (initial/medial/final/isolated forms) or Unicode BiDi reordering.
- **Impact:** Raw Arabic strings render as disconnected, reversed glyph sequences.
- **Current workaround:**
  - Offline shaping pipeline in `tools/shape_story.py` converts logical Arabic into Unicode Presentation Forms-B and visual order using `arabic_reshaper` + `python-bidi`.
  - Runtime-wrapped dynamic strings keep logical-order shaped text in data and reorder at runtime with `reorder_rtl_line`, including punctuation mirroring (`«»`, `()`, `[]`, `{}` via `mirror_bidi_char`) and LTR numeric-run preservation (`.`, `:`, `/`, `-`).
- **Evidence:**
  - `tools/shape_story.py` — `Shaper`, `shape_story` output tables
  - `core/src/rtl.rs` — `mirror_bidi_char` (L5), `reorder_rtl_line` (L22)
- **Trade-offs / Risks:** Shaped visual strings are not searchable/editable as logical text; every dynamic string must pass through the shaping/reordering pipeline; punctuation edge cases must be regressed manually.
- **Suggested engine fix:** Expose a text-layout mode (`TextDirection::Rtl` + `arabic` shaping) backed by HarfBuzz/rustybuzz in the engine renderer, or expose a text-shaping shim in `mp_runtime` so game code need not ship Presentation-Form strings.

### G02 — `MAX_UI_LABEL_BYTES = 96` hard cap on UI widget labels
- **Gap:** UI widget labels are limited to 96 UTF-8 bytes (engine constant `MAX_UI_LABEL_BYTES = 96`). Arabic characters are 2–3 bytes each and Presentation Forms-B are 2–3 bytes each, so a single shaped Arabic word can consume 10–18 bytes.
- **Impact:** UI labels overflow/truncate or fail validation at build time.
- **Current workaround:**
  - Build pipeline enforces a 94-byte cap (`MAX_BYTES = 94`, 2 bytes headroom) for UI labels and a 180-byte cap (`MAX_WORLD_BYTES = 180`) for world-space `TextMsdf` entities, which are not subject to the 96-byte UI cap.
  - Pre-bakes bounded label tables (e.g., `timer_seconds_labels[0..17]`) and shortens long UI button text (commit `25681ba`).
- **Evidence:**
  - `tools/shape_story.py` L35–L36 (`MAX_BYTES`, `MAX_WORLD_BYTES`), `Shaper.check` / `Shaper.single`
  - `tools/build_scene.py` L196–L203 (UI label assembly)
  - Commit `25681ba` — shortened main menu footer label
- **Trade-offs / Risks:** Constrained Arabic copywriting; UI strings cannot be localized freely without re-baking; validator must be re-run after copy edits.
- **Suggested engine fix:** Raise `MAX_UI_LABEL_BYTES` or size the label buffer by glyph count rather than bytes; validate with a clear error that names the offending widget.

### G03 — No runtime word wrap or text-width measurement API
- **Gap:** Engine provides no glyph advance query and no word-wrapping helper for `TextMsdf`; wrapping cannot be computed at authoring time for dynamic content (e.g., changing dossier bodies).
- **Impact:** Dynamic Arabic/Arabic-mixed dialogue overflows panels; manual line counts drift with font scale and device.
- **Current workaround:**
  - Export exact glyph advance widths from `assets/fonts/arabic_main.msdf.json` into generated Rust (`story::measure_text_px`, `story::glyph_advance`).
  - Runtime wrap via `rtl::wrap_rtl_for_width` / `rtl::wrap_qmarks_for_width`.
  - Dynamically adapt vertical line spacing for 5–6-line dialogue blocks and reduce dossier pagination from 4 → 3 cards per page when `font_scale_pct >= 115`.
- **Evidence:**
  - `core/src/rtl.rs` L54 (`wrap_rtl_for_width`), L89 (`wrap_qmarks_for_width`)
  - `core/src/world.rs` L60–L62 (advance lookups), L248–L280 (dialogue line layout)
  - Commit `ccef97f`
- **Trade-offs / Risks:** Duplicated measurement logic between build tools and runtime; layout heuristics are tuned for this specific font (`arabic_main`) and must be revisited if the font changes.
- **Suggested engine fix:** Expose `TextMsdf` measurement (`measure_text(text, font, size) -> Vec2`) and line-wrapping in `mp_runtime`, ideally aware of BiDi shaping.

### G04 — Font glyph self-overlap trips `CR-01` gate & font preloading probe
- **Gap:** Some Noto Naskh Arabic glyphs have self-overlapping contours that fail the engine `CR-01` glyph validation gate; there is no documented engine API to pin a font as preloaded before the first frame renders.
- **Impact:** Full Noto Naskh font fails asset validation; fonts can unload/fail to appear on first use.
- **Current workaround:**
  - `build_subset_font` subsets Noto Naskh Arabic strictly to scalars in `tools/chars_used.txt` via `fontTools.subset` (dropping unused Pashto/Sindhi glyphs that fail `CR-01`), then verifies every used scalar exists in `arabic_main.msdf.json`.
  - A hidden zero-alpha `font_probe` entity (ID `20`) is added to the scene to keep the font loaded.
- **Evidence:**
  - `tools/shape_story.py` L1208 (`build_subset_font`)
  - `tools/build_scene.py` L372 (`font_probe` entity 20)
- **Trade-offs / Risks:** Font subset is language-locked (Arabic UI only); adding new glyphs requires re-subsetting; hidden probe entity is an implicit engine contract.
- **Suggested engine fix:** Fix contour validation for legitimate self-overlapping glyphs (e.g., nonzero winding check) and add an explicit `preload_font` / `font_manifest` option.

### G05 — Empty `TextMsdf` strings are not cleared reliably
- **Gap:** Assigning an empty string to a `TextMsdf` entity does not reliably hide previously rendered glyphs; the field is retained/re-rendered.
- **Impact:** Cleared labels/dialogue ghost after view transitions.
- **Current workaround:** `world::set_text` substitutes `"."` with fully transparent color (`COL_EMPTY = [0,0,0,0]`) whenever a text entity is cleared or empty.
- **Evidence:**
  - `core/src/world.rs` L75 (`COL_EMPTY`), L215 (`set_text`)
  - `core/src/world.rs` L207–L211, L340, L360, L1636 (call sites)
- **Trade-offs / Risks:** Every text-clear must use the helper; a `"."` null glyph is still laid out (negligible cost); leaks a placeholder character into render output if alpha handling changes.
- **Suggested engine fix:** Treat empty string as "clear glyph buffer" in `TextMsdf`; add an explicit `visible`/`enabled` toggle to text entities.

### G06 — RTL typewriter reveal requires suffix slicing
- **Gap:** Text entities are stored in visual LTR order and right-aligned; prefix slicing would reveal the wrong end of an Arabic line.
- **Impact:** Revealing dialogue from the left edge causes visible text to jump/shift and appear in reverse reading order.
- **Current workaround:** `apply_dialogue` computes reveal progress and uses `suffix_chars(line, rem)` so Arabic text grows smoothly from right to left while the right edge stays fixed.
- **Evidence:**
  - `core/src/world.rs` L223 (`suffix_chars`), L242 (`apply_dialogue`), L294–L327 (reveal logic)
- **Trade-offs / Risks:** Reveal is per-line suffix slicing, so partial ligatures can appear briefly; logic must stay in sync with any future wrapping change.
- **Suggested engine fix:** Add per-character/grapheme reveal or `TextMsdf` clip/range rendering so games don't emulate typewriter effects by string slicing.

---

## 2. UI System, Layout, Modals & Touch Interaction

### G07 — No name-addressed UI click event API
- **Gap:** Runtime click events are exposed by widget index/order, not by stable widget `name`; the engine does not expose its `WidgetDef` traversal result to game code.
- **Impact:** Mapping clicks to game actions requires fragile index bookkeeping; refactoring scene UI silently shifts click targets.
- **Current workaround:** `UiMap::build` manually mirrors the engine's stateful pre-order `WidgetDef` traversal (skipping `Text` and un-filled `Stack`/`GridLayout` nodes) to reconstruct `(&'static str, u16)` mappings for all 38 tracked widgets.
- **Evidence:**
  - `core/src/ui.rs` L75 (`UiMap`), `UiMap::build` / `walk` / `TRACKED` (L74–L143)
- **Trade-offs / Risks:** Hardcoded traversal parity with `mp_runtime`; an engine change to UI tree traversal breaks click handling silently unless `tests` catch it.
- **Suggested engine fix:** Emit `UiEvent { name: &'static str, action: ... }` or provide `app.ui_widget_id(name) -> Option<WidgetId>` from the engine.

### G08 — No native scrollable container or reusable modal component
- **Gap:** Engine UI has no scrollable container, view stack, or modal component; all overlays must be hand-built from scene entities.
- **Impact:** Building 7 distinct information views (Journal, Dossier, About, Ending Summary/Motive/Analysis/Glossary, Endings Detail/Modal) would require 7 parallel entity sets.
- **Current workaround:**
  - One fixed world-space entity pool (`ENTITY_JOURNAL_BG/FRAME/INNER`, 3 dividers, 4 headers, 12 body lines, 4 `ENTITY_AXIS_*` sets, `ENTITY_MODAL_PORTRAIT`) is cleared and repurposed across **7 views**.
  - For the locked/unlocked endings modal, `ENTITY_AXIS_TRACKS[0]` is reshaped at runtime from an `880×22` meter track into a `200×200` portrait box and restored in `hide_axis_analysis`.
- **Evidence:**
  - `core/src/world.rs` L20–L35 (entity pool constants), L355 (`hide_axis_analysis`), L1516 (`apply_ending_modal`)
  - `tools/build_scene.py` L398–L485 (journal entity pool declaration)
- **Trade-offs / Risks:** High coupling between view apply functions and shared entity IDs; geometry mutations must be perfectly symmetric or the next view inherits stale transforms; adding a new view requires careful pool audit.
- **Suggested engine fix:** Add first-class modal/overlay + scroll-view UI primitives (or document entity pooling as an official pattern), and expose entity transform reset/restore APIs.

### G09 — Manual touch-drag scrolling for modal content
- **Gap:** No built-in drag-scroll or scroll view for touch input; no gesture recognizer for vertical pan on content areas.
- **Impact:** Long ending texts cannot be scrolled on mobile without custom input handling.
- **Current workaround:** `Runtime::tick` tracks `TouchPhase::Down` / `Move` / `Up` / `Cancel` above `y <= 1980.0` with a `68.0px` vertical step accumulator that invokes `scroll_ending_modal(±1)`, paired with fallback `ending_modal_up_btn` / `ending_modal_down_btn` buttons.
- **Evidence:**
  - `core/src/runtime.rs` L711 (`scroll_ending_modal`), L1439–L1469 (touch drag state machine), L1157 (button action mapping)
- **Trade-offs / Risks:** Fixed 68px threshold is not density/DPR-aware; drag conflicts with tap-to-advance if click bounds change; no momentum scrolling.
- **Suggested engine fix:** Provide a `ScrollView` UI node or a gesture helper (`TouchScroll` accumulator with DPR-scaled threshold).

### G10 — Raw screen-coordinate hit tests for non-button areas
- **Gap:** No API for hit-testing arbitrary regions/zones; only declared widgets receive click events.
- **Impact:** Full-screen tap-to-advance, title footer shortcuts, and click-outside-to-dismiss overlays need manual coordinate math.
- **Current workaround:** Runtime checks raw `TouchPhase::Up` Y-bands: Title footer tap when `touch.y >= 1970.0`; Gameplay tap-to-advance when not in chrome (`touch.y <= 164.0 || (1476.0..=1560.0)`).
- **Evidence:**
  - `core/src/runtime.rs` L1433–L1438 (title footer), L1470–L1476 (tap-to-advance)
- **Trade-offs / Risks:** Coordinates are tied to the 1080×1920 design space; any layout/scene change requires updating magic numbers.
- **Suggested engine fix:** Add invisible/hit-only UI nodes or a `hit_area(name, rect)` registration API returning named click events.

### G11 — No centered rule helper, bipolar bars, toast, or timer-bar primitives
- **Gap:** `Stack` alignment only aligns children at start; there is no center helper for decorative rules, no bipolar (negative→positive) bar widget, no transient toast primitive, and no engine progress/timer-bar styling hook.
- **Impact:** Most HUD/overlay chrome must be assembled manually from `ShapeSdf` and `TextMsdf` entities, with alpha/geometry synced in Rust every tick.
- **Current workaround:**
  - Horizontal rule accents are centered with flanking empty `stack([], width=...)` spacers.
  - Bipolar ending axis bars, the crisis timer bar, fade overlay, parchment card double-borders, and the transient notification toast banner are hand-built world-space `ShapeSdf` + `TextMsdf` entities with manual alpha/geometry updates (`apply_notify_toast`, `apply_timer_bar`).
- **Evidence:**
  - `tools/build_scene.py` L106–L111 (centered rule spacers), L451–L558 (axis/card entities)
  - `core/src/world.rs` L1368 (`apply_notify_toast`), L1005–L1060 (bipolar bars), L1305–L1458 (overlay chrome)
  - `core/src/tension.rs` (timer bar)
- **Trade-offs / Risks:** Verbose scene JSON; runtime geometry/alpha sync is error-prone; visual changes require touching both tools and Rust.
- **Suggested engine fix:** Add `align: center` on `Stack`, a `ProgressBar`/bipolar bar widget, and a toast/notification primitive with timed fade.

---

## 3. Engine Version Skew & Input API

### G12 — `mp_runtime v0.19.0` lacks `v0.21.0` Escape-key capture APIs
- **Gap:** Locally installed engine is `mp_runtime v0.19.0`; upstream commits/tutorials assume `v0.21.0` APIs (`app.is_key_just_pressed("Escape")`, `app.set_capture_escape(...)`).
- **Impact:** Upstream code does not compile against the installed engine; physical Escape key cannot be captured for closing modals.
- **Current workaround:** Removed `is_key_just_pressed("Escape")` and `set_capture_escape(...)` when adapting upstream commits; keyboard back handling relies on `app.consume_back_press()` and `GamePlugin::on_back_press`, plus on-screen `رجوع`/`إغلاق` buttons. `Cargo.lock` is relocked to `v0.19.0`.
- **Evidence:**
  - `core/src/runtime.rs` L1419 (`consume_back_press`)
  - `EXECUTION_SUMMARY.md` L10, L28
  - Commit `ffc3b2f`
- **Trade-offs / Risks:** Desktop Escape key does not close modals on `v0.19.0`; API surface differs from upstream docs; upgrading requires restoring the removed calls.
- **Suggested engine fix:** Ship the `v0.21.0` input capture APIs in the distributed engine/version matrix, and document a compatibility table in the SDK docs.

---

## 4. Wall Clock, Timezone & Persistence

### G13 — No engine wall-clock or local timezone offset API (while keeping 60 Hz determinism)
- **Gap:** Engine is deterministic and does not expose host wall-clock time or local UTC offset; reading time inside simulation would break replay determinism.
- **Impact:** Endings need "reached at" local timestamps, but engine provides no clock and adding `chrono`/`time` bloats the wasm/Android binary.
- **Current workaround:**
  - Optional `HostClockFn` callback (`fn() -> Option<(i64, Option<i32>)>`) stored in a `RwLock`, invoked strictly at ending-commit persistence time and returning `None` in headless sims/replays.
  - 4 platform bridges: Unix/Android `libc::localtime_r` (`android_wall_clock` in `entry.rs`), Windows `extern "system" GetTimeZoneInformation` FFI in `host/src/main.rs`, Web `wasm_bindgen` `Date::getTime` / `Date::getTimezoneOffset` in `entry.rs`.
  - Pure-integer Gregorian calendar formatting in `format_unix_timestamp_utc_or_offset` (no `chrono`/`time` dependency).
- **Evidence:**
  - `core/src/lib.rs` L34–L46 (`HostClockFn`, `HOST_CLOCK`, `set_host_clock`, `host_now`)
  - `entry.rs` L13–L33 (Android), L68–L77 (Web wasm)
  - `host/src/main.rs` L7 (`local_tz_offset_min`), L60 (`desktop_wall_clock`)
  - `core/src/state.rs` L64 (`format_unix_timestamp_utc_or_offset`)
  - Commit `4041ede`
- **Trade-offs / Risks:** Hand-written calendar formatting and platform FFI must handle timezone transitions/DST edge cases; host clock must never be called from `update()`.
- **Suggested engine fix:** Provide a deterministic-safe host service API (e.g., `app.host_services().wall_clock()` callable outside simulation step, or an official `host_clock` plugin) with timezone support across desktop/web/Android.

### G14 — Async/dual-path storage sync & legacy save migration
- **Gap:** `StorageRequest::Save` / `Flush` is asynchronous, so a save issued at ending time may not be readable until a later frame; there is no automatic schema version migration for stored metadata.
- **Impact:** Immediately reading/reloading saves after write can see stale values; older `LegacyMetaV1` blobs are incompatible with v2 `MetaState`.
- **Current workaround:**
  - Persist writes both synchronously to the in-memory storage map (`app.storage_mut().set(...)`) and asynchronously via `StorageRequest::Save` + `StorageRequest::Flush`.
  - `absorb_storage` checks pre-populated storage before any reply arrives.
  - `load_meta` manually migrates `LegacyMetaV1` → `MetaState` v2.
- **Evidence:**
  - `core/src/storage.rs` L222 (`persist_meta`), L236 (`persist_save`), `LegacyMetaV1`, `request_initial`, `load_meta`
  - `core/src/runtime.rs` L1220 (`absorb_storage`)
- **Trade-offs / Risks:** Dual-write code paths can diverge; sync cache may mask async failures; migrations are manual and must be extended for every schema change.
- **Suggested engine fix:** Expose a synchronous storage backend for small metadata/best-effort caches (or provide `storage().set_and_flush()` and a migration hook on load).

---

## 5. Web Export, Asset Size & Responsive Viewport

### G15 — `mp build web` bundles unused source assets and boots to a black screen
- **Gap:** Web export copies the full asset manifest and raw/source assets into `dist/web`, and the generated HTML has no boot/loading UI; on slow connections the game stays black until every asset finishes loading.
- **Impact:** Bundle includes ~13 MB of unreferenced files; perceived load is a blank black screen; GitHub Pages requires `.nojekyll`.
- **Current workaround:**
  - Post-build wrapper `tools/build_web.py` parses `main.scene.json` and sidecar `.atlas.json`/`.msdf.json` `"image"` fields to compute `runtime_keep_list`, prunes unused assets (72 files, 13.14 MB; manifest `80 → 8` entries), and adds `.nojekyll`.
  - Injects a themed Arabic loading overlay with parallel `fetch` streaming progress and a `MutationObserver` on `data-mp-state` to dismiss when the engine reaches ready state.
- **Evidence:**
  - `tools/build_web.py` L80 (`runtime_keep_list`), L112 (`prune_unused_assets`), L196–L315 (viewport/style), L356 (`build_boot_script`), L445 (`inject_loading_ui`)
  - `Plans/Logic/2026-12-31_13_06_TODO_PLAN.md` (pruning metrics: 72 files / 13.14 MB, manifest 80 → 8)
  - Commit `7b52d7d`
- **Trade-offs / Risks:** `runtime_keep_list` must stay in sync with any new asset reference style; pruning runs as a post-processing step and is easy to bypass; loading overlay relies on undocumented `data-mp-state` DOM attribute.
- **Suggested engine fix:** Make `mp build web` asset-tree-shake by actual references (including sidecars), expose a documented boot lifecycle/loading hook, and emit `.nojekyll` for Pages targets.

### G16 — No responsive viewport, safe-area inset, or PWA manifest support
- **Gap:** Generated `index.html` lacks mobile viewport meta, dynamic viewport units (`100dvh`), safe-area insets, orientation handling, and a web manifest.
- **Impact:** On iOS/Android browsers the canvas is cut off by browser chrome/notches, resizes incorrectly on rotation, and is not installable.
- **Current workaround:** `tools/build_web.py` patches `<meta name="viewport" ... viewport-fit=cover>`, adds mobile/theme meta tags, emits `dist/web/manifest.webmanifest`, wraps `#mindpalace-canvas` in `#mp-stage` using `100dvh` / `aspect-ratio` / `env(safe-area-inset-*)`, and injects `mp-viewport-sync` listening to `window.visualViewport`, `resize`, `orientationchange`, and `pageshow` (design size read from scene JSON).
- **Evidence:**
  - `tools/build_web.py` L165 (`read_design_size`), L184 (`build_head_meta`), L196 (`build_viewport_style`), L239 (`patch_head`), L270 (`wrap_canvas`), L286 (`build_viewport_sync_script`), L339 (`write_manifest`)
  - Commit `e95db5e`
- **Trade-offs / Risks:** DOM post-patching is brittle against template changes; custom viewport script must mirror engine canvas sizing; PWA icons/manifest need regeneration per build.
- **Suggested engine fix:** Add `--target web-pwa` or a `web` template with viewport-fit, safe-area CSS, resize handling, and web manifest generation built in.

### G17 — Large uncompressed `.rgba` atlases & bilinear GPU sampling on pixel art
- **Gap:** MSDF atlases and `.rgba` textures are stored uncompressed, and the GPU samples them bilinearly; pixel-art backgrounds/portraits get blurred or exceed memory budgets.
- **Impact:** Default atlas sizes produce large downloads/memory (backgrounds 2048 ~16 MB, portraits 1536 ~16 MB) and soft pixel-art edges.
- **Current workaround:**
  - Per-atlas `--max-size` tuning in `bake_atlases`: `backgrounds: 2048` (~16 MB) and `portraits: 1536` (~9.4 MB instead of 16 MB).
  - Exact-integer `Image.NEAREST` pre-upscaling (`180×400 → 360×800` backgrounds, `64×64 → 256×256` portraits) so crisp edges survive bilinear GPU sampling.
- **Evidence:**
  - `tools/process_assets.py` L5–L12 (design notes), L33 (`BG_GRID`), L36 (`PORTRAIT_GRID`), L296/L314–L315/L332 (`NEAREST` upscales), L337–L353 (`bake_atlases`, per-atlas max sizes)
- **Trade-offs / Risks:** Pre-upscaled assets increase disk/atlas size; nearest-neighbor upscaling is lossy if later rescaled; per-atlas tuning is manual.
- **Suggested engine fix:** Support compressed texture formats (e.g., KTX2/Basis) or a `filter: nearest` per-texture setting, and auto-tight atlas packing/size reporting.

---

## 6. Packaging, Desktop Host, Android & Shader Fallback

### G18 — Desktop host binary does not default to `preview` with no args
- **Gap:** The `mp_host` desktop binary launched with no arguments does not enter `preview` mode; double-click launches exit or fail to find the scene.
- **Impact:** Users launching the packaged Linux/Windows app from a file manager see no game.
- **Current workaround:** `host/src/main.rs` injects `["preview", "--path", root]` when `args.is_empty()`, and the Linux AppImage `AppRun` wrapper (`package_release.py`) does the same so the extracted/AppImage launch works.
- **Evidence:**
  - `host/src/main.rs` L69–L83 (`main`, `args.is_empty()`)
  - `tools/package_release.py` L101 (`build_linux` / `AppRun`)
  - Commit `dbcc663`
- **Trade-offs / Risks:** Argument injection can mask missing-scene errors; AppImage wrapper must stay in sync with CLI changes.
- **Suggested engine fix:** Make `mp_host` default to previewing `mp_host.json` in its own directory when invoked with no args (and document it).

### G19 — Duplicate scene JSON & `mp_host.json` packaged path mismatch
- **Gap:** Asset prefixes in scene JSON differ between root and packaged layouts; Android packaging expects the scene under `scenes/`, while the host manifest originally pointed at root `main.scene.json`.
- **Impact:** Android bundle failed to load scene/assets; maintaining two scene outputs is required.
- **Current workaround:** `tools/build_scene.py::build` writes two copies: `main.scene.json` (asset prefix `""`) and `scenes/main.scene.json` (asset prefix `"../"`). `mp_host.json` is pointed at `"scenes/main.scene.json"` to match Android packaging layout.
- **Evidence:**
  - `tools/build_scene.py` L649 (`build` dual output)
  - `mp_host.json`
  - Commit `bd9d7d2`
- **Trade-offs / Risks:** Scene JSON duplicated (~same size twice); forgetting to regenerate both copies produces stale runtime data.
- **Suggested engine fix:** Resolve asset paths relative to the scene file location (or let `mp build` rewrite asset prefixes per target), eliminating dual-output hacks.

### G20 — Android `size_gate` (< 5 MB base APK), `cdylib`-only constraint & signing bypass
- **Gap:** Android release flow enforces a `size_gate` under 5 MB base APK, requires the root crate to be `cdylib` only (adding `rlib` disables `lto = "fat"` and adds ~750 KB), and non-production builds require explicit debug-signing.
- **Impact:** Release packaging fails the size gate; default release profile wastes space; local builds must opt in to debug signing.
- **Current workaround:**
  - Root `Cargo.toml` uses `crate-type = ["cdylib"]` only; release profile sets `opt-level = "z"`, `lto = "fat"`, `panic = "abort"`, `strip = "symbols"`.
  - `tools/package_release.py` provides explicit `--allow-debug-signing` and `--allow-over-size-gate` flags and verifies `16kb.passed == true` when bypassing `size_gate`.
- **Evidence:**
  - `Cargo.toml` L24 (`crate-type`), release profile flags (L20–L56)
  - `tools/package_release.py` L298 (`has_release_signing`), L306 (`build_android`), L318–L347 (gate/bypass handling)
- **Trade-offs / Risks:** Bypassing the gate still requires 16 KB page alignment; debug-signed APKs cannot ship; single-crate `cdylib` limits reuse of Rust crates by tests/binaries.
- **Suggested engine fix:** Document the size-gate and 16 KB alignment checks clearly; provide a template `Cargo.toml` with the optimal release profile; allow `cdylib` + `rlib` while preserving LTO (or document why not).

### G21 — Linux → Windows cross-compilation leaks & raw asset staging
- **Gap:** Cross-compiling Windows from Linux leaks host pkg-config/library vars into the build; MSVC STL toolchain compatibility needs modern Clang; raw source assets get staged into desktop release.
- **Impact:** Windows builds fail or link against Linux libs; release packages bloat with unused `.png`/`.ttf`/`.otf`/`.frames.json`.
- **Current workaround:**
  - `package_release.py` strips `PKG_CONFIG_PATH`, `PKG_CONFIG_SYSROOT_DIR`, and `LIBRARY_PATH` to prevent Linux ALSA leakage.
  - Symlinks Android NDK `28.2.13676358` Clang 19+ as `clang-cl` for MSVC STL 14.3 compatibility.
  - `stage_runtime_assets` excludes `.png`/`.ttf`/`.otf`/`.frames.json` when staging desktop release assets.
- **Evidence:**
  - `tools/package_release.py` L248 (`build_windows`, env stripping), L62 (`stage_runtime_assets` exclusions)
  - Commit relates to release packaging plan `2026-12-30_21_19_TODO_PLAN.md`
- **Trade-offs / Risks:** Depends on a specific Android NDK version (`28.2.13676358`) for `clang-cl`; staging exclusion list must be updated whenever new raw asset types are added.
- **Suggested engine fix:** Provide an official cross-compile toolchain container or documented `cargo xwin` setup and a `mp export --stage` command that copies only runtime assets.

### G22 — `Material2d` is not dispatched on all targets and ignores `z_layer` draw order on Desktop
- **Gap:** `Material2d` shaders are only recorded by the desktop host (`material_draw::record_material_quads`), and there they are drawn after `renderer2d.record(...)` — ignoring the entity's `z_layer`. `mp_web`, `mp_android`, and `mp snap` (`HeadlessRenderer`) do not render `Material2d` at all.
- **Impact:** A `Material2d` mood vignette vanished on Web/Android/`mp snap` (where the CPU fallback was skipped whenever `entity_material(...)` was `Some`), and on Desktop the shader tinted over the dialogue card (`z_layer = 6.0`) and timer bar (`z_layer = 10.0`) despite declaring `z_layer = 4.5`.
- **Current workaround:** Entity 12 (`mood_scrim`) no longer carries a `Material2d` component. `tension::apply_mood_scrim` drives its `ShapeSdf` directly (`fill`, `border`, `border_width = 220.0`, baseline reset to zeros) so the vignette/flash renders identically on Desktop, Web, Android, and `mp snap`, and respects `z_layer = 4.5` behind the dialogue card and timer bar. `assets/shaders/tension_vignette.wgsl` is retained for a future engine fix but is unreferenced by the scene.
- **Related `mp_ui` safe-area behavior:** `mp_ui` applies `safe_area.top` padding to the UI root only, not to world-space `ShapeSdf` entities. On notched phones the UI `top_bar` can shift down while world-space overlays (`mood_scrim`, `journal_frame`, `dialogue_card`, `notify_*`) stay at design coordinates; the scene layout now leaves `18px` between `top_bar` and the toast (`NOTIFY_CARD_TOP = 198.0`) and `24px` inner / `36px` outer clearance below `dialogue_nav_row` inside `dialogue_card` to absorb small insets. Large notches (> 24px logical) still require an upstream engine fix to offset world-space entities by `safe_area`.
- **Evidence:**
  - `core/src/tension.rs` (`apply_mood_scrim`)
  - `tools/build_scene.py` (entity 12 `mood_scrim`, `TOP_BAR_H`, `DIALOGUE_CARD_H`)
  - `mp_desktop/src/lib.rs` L1105–L1121 (`record_material_quads` ordering)
  - `assets/shaders/tension_vignette.wgsl`
- **Trade-offs / Risks:** The `ShapeSdf` vignette is a flat 220px border band plus center tint rather than a smooth radial falloff; it costs more overdraw but is backend-agnostic. If `Material2d` lands with proper `z_layer` sorting and cross-backend support, entity 12 can be reverted to the shader.
- **Suggested engine fix:** Dispatch `Material2d` through the layered renderer on every backend (respecting `z_layer`) and expose a capability query (`supports_materials()`), plus offset world-space screen entities by UI `safe_area` insets.

### G23 — `mp_runtime v0.21.0` lacks runtime UI widget font scaling & per-button font size
- **Gap:** `UiMutations` / `UiValue` in `mp_runtime v0.21.0` expose only `ui_set_label`, `ui_set_toggle`, `ui_set_slider`, `ui_set_scroll_offset`, `ui_set_modal_open`, `ui_set_visible`, `ui_set_disabled`, and `ui_set_color`. There is no `ui_set_font_scale` or `ui_set_font_size`. `ButtonDef` in `mp_schema` has no per-button font size, and every UI button renders with `(ui.theme.font_size * ui.theme.font_scale).max(1.0)` through `draw_label(..., wrap: false, ellipsis: true, min_scale: 0.5)`.
- **Impact:** The in-game font-size setting (`85%`–`130%`) scales all world-space `TextMsdf` entities (dialogue, speaker, hints, journal, dossier, about, endings, modal), but UI chrome buttons (title buttons, settings controls, and in-game story choices `choice_1..4`) keep the baked theme size at runtime. Adding four `TextMsdf` overlays for the choice labels would also exceed the engine's `64` `root_entities` cap (`main.scene.json` is already 64/64).
- **Current workaround:** Baked `ui.theme.font_size` was raised from `40` to `46` in `tools/build_scene.py` so UI widgets (including story choices) are crisp by default with zero ellipsis and zero entity hacks. Settings still exposes the percentage stepper for all world-space story text, and the font-size row label updates live. `tools/build_scene.py` keeps all button labels within measured widths; `characters_btn` was widened to fit its unread badge at `46`.
- **Evidence:**
  - `~/.cache/mindpalace/engine/crates/mp_runtime/src/ui/mutations.rs` (`UiValue`, `UiMutations::record`)
  - `~/.cache/mindpalace/engine/crates/mp_schema/src/widgets.rs` (`ButtonDef`)
  - `tools/build_scene.py` (`ui_doc["theme"]["font_size"]`)
  - `core/src/ui.rs` (`sync_settings`)
- **Trade-offs / Risks:** Button/choice text remains fixed while story text scales until the engine exposes a runtime font-scale mutation. Users are not shown a runtime button-size preview; the settings percentage applies to narrative text surfaces.
- **Suggested engine fix:** Add a `ui_set_font_scale` or `ui_set_font_size` mutation (or `UiValue::FontSize`) and/or an optional per-button `font_size` in `ButtonDef`, with the same named-widget resolution as other UI mutations.

---

## Known Non-Gaps / Game-Specific Choices

These are **not** engine limitations; do not "fix" them in the engine:

- **Narrative/motive/dilemma content and story data** (`data/`, `tools/shape_story.py` authored text) — game content decisions.
- **Legacy art palette regrading and quantization** (`tools/process_assets.py`: `_regrade_stardew_bg`, `_strip_uniform_bg`, `_quantize_no_dither`) — deliberate art-direction pipeline for sourced sprites/backgrounds.
- **Disabled Play Games / billing flags** in `mindpalace.toml` — intentional scope choice for this release.
- **`core/src/runtime.rs` (1500 lines) and `core/src/world.rs` (1641 lines) exceeding the 600-line modularity guideline** — tracked as code-organization debt in `Plans/Logic/`, not an engine gap.
- **Spoiler-free copy in `README.md`** — content policy, not an engine constraint.

---

## Maintenance Checklist (when upgrading the engine)

Use this list when bumping `mp_runtime`/`mp_host` beyond `v0.19.0`:

1. **G01 / G03 / G06** — If the engine adds native Arabic shaping/wrapping/reveal, delete Presentation-Forms preprocessing in `tools/shape_story.py` and `core/src/rtl.rs` (keep fallback until engine release is pinned).
2. **G02** — If `MAX_UI_LABEL_BYTES` is raised or replaced, relax `MAX_BYTES = 94` and re-bake UI labels (watch for overflow).
3. **G04** — If `CR-01` validation is fixed upstream, drop `build_subset_font` subsetting and remove the hidden `font_probe` entity (`tools/build_scene.py` entity 20).
4. **G05** — If empty `TextMsdf` strings clear correctly, replace `set_text(..., ".", COL_EMPTY)` calls in `core/src/world.rs` with empty strings and remove `COL_EMPTY`.
5. **G07 / G08 / G10** — Replace `UiMap` manual traversal and raw hit tests with named UI events / modal components when exposed.
6. **G12** — Resolved in `v0.21.0` (`app.is_key_just_pressed("Escape")` + `app.set_capture_escape(...)` restored); keep regression coverage.
6a. **G23** — If runtime UI font scaling lands, remove the baked `font_size = 46` workaround note/comment and wire `font_scale_pct` to UI widgets and choices; then update `ENGINE_GAPS.md`.
7. **G13** — If an official host clock API lands, delete the `RwLock`/`HostClockFn` bridge and platform FFI in `entry.rs` / `host/src/main.rs`.
8. **G14** — If synchronous storage or migration hooks land, collapse the dual-write path in `core/src/storage.rs`.
9. **G15 / G16** — Drop or simplify `tools/build_web.py` post-processing if the engine handles asset pruning, boot UI, viewport/safe-area, and PWA manifest.
10. **G18 / G19** — Revert `host/src/main.rs` arg injection and dual scene output if the engine defaults to preview and resolves assets relative to the scene.
11. **G20 / G21** — Re-evaluate `Cargo.toml` release profile and `package_release.py` workarounds against the new engine packaging flow.
12. **Re-index** — After any code/build edit, run `searcher.remap_files` (or ask for manual `index_project`/`push_vector_db` from the UI Manual Tools panel) to refresh the symbol index.
