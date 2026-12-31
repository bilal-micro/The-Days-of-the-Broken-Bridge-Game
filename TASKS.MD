# Engineering Worklog — Days of the Broken Bridge (HCG-XII Edition)

> **Spoiler-Free Policy:** This document strictly adheres to the repository's spoiler-free rule. It contains **no** real ending titles, **no** unlock formulas or axis thresholds, **no** character-to-ending pairings, and **no** late-game plot details.
>
> **Audience:** Written for the upstream repository owner (`bilal-micro/The-Days-of-the-Broken-Bridge-Game`) to provide a complete, strictly chronological, verifiable record of every discovery, architectural decision, file change, dead end, test result, and deliverable from initial inspection of upstream `master` (`bc4928a`) through the `v0.2.0` release on `feat/endings-gallery`.

---

## 1. Context

Starting from upstream `master` (`bc4928a27c42f1c575d28c828233bee58baa7670`, `v0.1.0`), the engagement evolved chronologically across six engineering phases on branch `feat/endings-gallery`:

1. **Main Menu Restructuring & Endings Gallery (Initial Feature Request):**
   - Convert the static Main Menu bottom footer strip into an interactive button opening the existing `عن القصة` (About) screen while keeping line 1 verbatim (`واحد وعشرون يوماً... وست نهايات`) and replacing line 2 (`اضغط على بدء الرحلة لبدء الحكاية`) with an actionable prompt (initially `اضغط هنا لرؤية القصة`, later shortened to `«القصة»`).
   - Add a persistent first-run intro intercept gated by `intro_seen: bool` in `am_meta` (not by checking whether `am_save` exists): the first press of `بدء الرحلة` opens `عن القصة`, and closing it sets `intro_seen = true`, flushes `am_meta`, and starts the new journey; subsequent presses start immediately even when no `am_save` exists.
   - Replace row 3 (`عن القصة`) on the Main Menu with **`النهايات`**, preserving row position, size, styling, and keeping `استكمال الرحلة`, `مؤقت الأزمات: مفعل`, and the four font-scale controls untouched.
   - Build a new 6-slot **`النهايات`** gallery screen in canonical order: unlocked (genuinely reached) endings show their real Arabic title; locked, unreached, or merely near-missed endings show **exact `؟؟؟`** (3 Arabic question marks, never randomized on the outer screen).
   - Build an **Unlocked Ending Modal** showing: (1) real Arabic ending title, (2) host wall-clock date/time reached (injected strictly outside the 60 Hz deterministic simulation, falling back gracefully to in-game journey day/chapter when unavailable), (3) optional character portrait beside the title *only* when linked in story data (cleanly omitted with full-width header otherwise), and (4) a reach recap (`reached_day`, `reached_chapter`, canonical `key_choices` resolved to Arabic labels at render time, and the final 4 psychological/moral axes) with zero spoilers for other endings.
   - Build a **Locked Ending Modal** matching the unlocked modal layout where **every content element is strictly Arabic question marks (`؟`, U+061F)**: deterministic expanded `؟` counts for title, timestamp, and scrollable body calculated via portable **FNV-1a 64-bit** (`[1.40, 2.20]` multiplier, strictly longer than the real text length), plus an always-present square `؟` portrait placeholder box so locked modals never leak whether an ending has an associated character.
2. **Packaging, Web Build, 4-Scale Visual Verification, and Strict `intro_seen` Lock-Down:**
   - Produce installable Android APKs/AAB (with debug signing since no release keystore exists in the repo), install `wasm32-unknown-unknown` and compile/verify the `dist/web` WebAssembly bundle in a headless browser, capture and manually inspect screenshots across all 4 font scales (`85%`, `100%`, `115%`, `130%`), lock down `intro_seen` so **only** the first press of `بدء الرحلة` consumes `intro_seen` (opening `عن القصة` from the footer never consumes it), commit cleanly, and export a git diff + format-patch bundle.
3. **Local Timezone Offset & Linux Desktop AppImage:**
   - Capture the host's local UTC offset on Desktop/Android and the browser's UTC offset on Web (`reached_tz_offset_min`), render unlocked modal timestamps in local time (e.g. Cairo `+02:00`), define an explicit display policy for legacy records saved without an offset, add `+02:00` unit tests, and build/verify the Linux `x86_64` AppImage.
4. **Main Menu Footer Copy Refinement:**
   - Shorten the footer button's second-line label from `اضغط هنا لرؤية القصة` to exactly **`القصة`**, keep line 1 (`واحد وعشرون يوماً... وست نهايات`), touch bounds, and behavior identical, re-verify legibility at `85%`, `100%`, and `130%`, and rebuild the AppImage and web bundle.
5. **Cross-Target Build & Live Hardware Testing (AppImage, Web, Android):**
   - Build and verify Linux AppImage, Web bundle, and Android APK/AAB, including live deployment and interactive touch/cold-relaunch testing on a connected Android 12 phone (`RMX2163`, `arm64-v8a`, `Africa/Cairo`). During live testing, caught and fixed a real Android scene-path packaging bug in `mp_host.json`.
6. **Custom 16-Bit Icon Pack, Edition README, and GitHub Publishing (`v0.2.0`):**
   - Design a spoiler-free 16-bit icon suite matching the parchment/wood visual palette (`1024×1024` master, Android adaptive foreground wired via `mindpalace.toml` without touching `android/`, desktop PNGs `16`–`512`, and Windows `.ico`), write a spoiler-free edition `README.md`, configure remote `origin-hcg`, push `main` and `feat/endings-gallery` without force-pushing, open PR #1, and publish GitHub Release `v0.2.0` with all binary artifacts and `SHA256SUMS.txt`.

Hard engineering constraints enforced throughout:
- **Deterministic 60 Hz Core:** Never call `SystemTime` or OS RNG inside `core/` simulation logic.
- **No Engine or `android/` Edits:** Never modify MindPalace engine sources or manually edit files under `android/` (`git diff --stat -- android/` remained empty at every commit).
- **Regenerate, Never Hand-Edit Generated Files:** All scene JSONs, `story_shaped.rs`, `baked.json`, atlases, and replays are produced exclusively by pipeline scripts.

---

## 2. Discovery Phase

### 2.1 Documentation & Source Files Read

Before modifying any file, the following documentation, project configs, source files, replays, and engine sources were inspected:

- **MindPalace Skill & Project Docs:**
  - `.agents/skills/mindpalace/SKILL.md`
  - `.agents/skills/mindpalace/references/rust-api.md`
  - `.agents/skills/mindpalace/references/scene-and-ui.md`
  - `docs/PROJECT_CONTEXT.md`
  - `docs/context/02_story_and_state_engine.md`
  - `docs/context/03_arabic_rtl_and_ui.md`
  - `docs/context/05_pipeline_testing_and_builds.md`
- **Workspace & Platform Configs:**
  - `Cargo.toml`, `core/Cargo.toml`, `host/Cargo.toml`, `.cargo/config.toml`, `mindpalace.toml`, `mp_host.json` (later inspected during Android debugging), `entry.rs`, `host/src/main.rs`
- **Core Game Crates & Tests:**
  - `core/src/lib.rs`, `core/src/runtime.rs`, `core/src/state.rs`, `core/src/story_engine.rs`, `core/src/storage.rs`, `core/src/rtl.rs`, `core/src/ui.rs`, `core/src/world.rs`, `core/src/tests.rs`, `core/src/crisis_runtime_tests.rs`
- **Data, Pipeline Tools, and Replays:**
  - `data/story_source.json`, `tools/shape_story.py`, `tools/build_scene.py`, `tools/make_replays.py`, `tools/chars_used.txt`, `tools/package_release.py`
  - `tests/replays/start.json`, `tests/replays/ui_about.json`, `tests/replays/verify_shots.json`
- **Engine Sources Read (Read-Only):**
  - `crates/mp_schema/src/widgets.rs`
  - `crates/mp_runtime/src/ui/{widgets,build,set}.rs`
  - `crates/mp_render_2d/src/font.rs`
  - `crates/mp_tools/src/snap_matrix.rs`
  - `crates/mp_android/src/android.rs` (inspected during live phone Back-button testing)

### 2.2 Baseline `am_meta` Schema Found on Upstream `master`

In `master:core/src/storage.rs`, persistent meta storage used `KEY_META = "am_meta"` wrapped in MindPalace's `VersionedSave` with `META_VERSION = 1`:

```rust
pub const KEY_SAVE: &str = "am_save";
pub const KEY_META: &str = "am_meta";
pub const SAVE_VERSION: u32 = 1;
pub const META_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MetaState {
    pub unlocked_endings: u8,
    pub muted: bool,
    pub font_scale_pct: u8,
    pub crisis_timer_enabled: bool,
}
```

Key observations from the baseline schema:
- Unlocked endings were tracked solely as a 6-bit bitmask (`unlocked_endings: u8`) without per-ending timestamps, reach counts, journey day/chapter, key choices, or final axes.
- No `intro_seen` boolean existed.
- `Runtime::finish_epilogue` was the single terminal point where an ending bit was set (`self.state.unlocked_endings |= 1 << (number - 1)`); intermediate scene branches never touched `unlocked_endings`.

### 2.3 Hard Engine, UI, and MSDF Limits Discovered

Inspecting MindPalace's schema, runtime, renderer, and snap matrix revealed six constraints that directly shaped our architecture:

1. **UI Label Byte Cap (`MAX_UI_LABEL_BYTES = 96`):** Defined in `mp_schema/src/widgets.rs`. `tools/shape_story.py` enforces `MAX_BYTES = 94` for headroom. Combining footer line 1 + newline + original line 2 produced **131 shaped UTF-8 bytes**, making a single two-line UI button impossible under MindPalace's schema.
2. **UI Widget & Node Caps:** `MAX_UI_WIDGETS = 256`, `MAX_UI_TEXTS = 128`, `MAX_UI_NAMED_NODES = 256`, `MAX_UI_NODES = 4096`. After adding the endings gallery and modal chrome, `main.scene.json` sits cleanly at **132 UI widgets** (38 buttons, 71 stacks, 23 texts).
3. **Minimum Touch Target (`MIN_TOUCH_DP = 48.0`):** Enforced by `mp check` / `mp snap --matrix` (`mp_tools/src/snap_matrix.rs`) across 4 device aspect profiles. At the game's `1080×2400` design canvas scaled onto a `1080×1920` profile, buttons must be at least `~180 px` tall (`184 px` matches the rest of the Main Menu buttons).
4. **Scene Root Entity Budget (`64` entities):** Upstream `main.scene.json` had **63** world/screen-space entities. Adding one dedicated modal portrait entity (`ENTITY_MODAL_PORTRAIT`, id `99`) brought the scene to **64 entities** (`mp validate` and `mp check` pass with 0 budget warnings). Rather than adding dozens of new entities for the modal, the modal reuses the existing parchment notebook entities (`ENTITY_JOURNAL_HDRS`, `ENTITY_JOURNAL_DIVS`, `ENTITY_JOURNAL_BODIES`, `ENTITY_AXIS_TRACKS[0]`, `ENTITY_AXIS_STATES`).
5. **Large Text Buffer / Virtualization:** Pushing ~5,600–8,800 masked `؟` glyphs into a single label or rebuilding them every 60 Hz tick was rejected to respect UI caps and keep zero per-tick allocations. Instead, `Runtime::build_modal_cache` computes and wraps lines **once on modal open**, and `world::apply_ending_modal` slices a 12-row sliding window onto `ENTITY_JOURNAL_BODIES`.
6. **MSDF Atlas Coverage & GPOS Limitation:**
   - `tools/chars_used.txt` holds **385 bytes** (**139** unique characters reported by `shape_story.py`), corresponding to **140** baked glyph entries in `assets/fonts/arabic_main.msdf.json`.
   - The baked atlas includes `؟` (U+061F), Arabic presentation forms, ASCII digits `0`–`9`, `.`, `:`, `،`, `«`, `»`, etc., **but omits `-`, `+`, `/`, and Latin letters** (`U`, `T`, `C`).
   - `mp_render_2d` does not apply OpenType GPOS mark-to-base offsets, so `arabic_reshaper` strips tanween diacritics (`U+064B`) in rendered glyphs (existing upstream behavior) while `data/story_source.json` preserves `"واحد وعشرون يوماً... وست نهايات"` verbatim.
   - Consequently, runtime-formatted timestamps (`YYYY.MM.DD، HH:MM`), page numbers, and axis magnitudes (`«abs»`) strictly use glyphs already baked in the MSDF atlas so zero tofu appears and the font atlas did not need to be re-rasterized.

### 2.4 Toolchain Cloned & Installed Locally

The development host initially lacked an up-to-date MindPalace engine checkout and several target toolchains:

- **MindPalace Engine & `mp` CLI:** The pre-installed `~/.cargo/bin/mp` binary was stale (skill pack v14) and rejected `mp capabilities` and `mp build web`. We cloned `https://github.com/AhmedAlDiab/MindPalace-The-Open-Game-Engine` (shallow clone, commit `3b97f1c5686ae97baa8904962f5af5aea46bc97c`) into `../.cache/mindpalace/engine` (matching the relative path declared in `Cargo.toml`) and built `mp` (`v0.21.0`, skill pack v34) in release mode, prepending `../.cache/mindpalace/engine/target/release` ahead of `~/.cargo/bin` in `PATH`.
- **ALSA / pkg-config Environment Override:** Upstream `.cargo/config.toml` contained hardcoded `/home/belal/...` paths for ALSA sysroot/pkg-config, which broke local Linux host compilation. Rather than editing `.cargo/config.toml`, all local Cargo commands overrode `PKG_CONFIG_PATH="/usr/lib64/pkgconfig:/usr/lib/x86_64-linux-gnu/pkgconfig"`, `PKG_CONFIG_SYSROOT_DIR=""`, and `LIBRARY_PATH=""`.
- **WebAssembly Toolchain:** Installed Rust target `wasm32-unknown-unknown` via `rustup target add wasm32-unknown-unknown` and `wasm-bindgen-cli` pinned to `0.2.130` (matching `Cargo.toml`'s `wasm-bindgen = "=0.2.130"`).
- **Python Pipeline Dependencies:** Executed pipeline scripts using `uv run --offline --with ...` (`arabic-reshaper`, `python-bidi`, `fonttools`, `Pillow`) without modifying system Python packages.
- **Linux AppImage Packager:** Downloaded `linuxdeploy-x86_64.AppImage`, `linuxdeploy-plugin-appimage`, and pre-cached the AppImage runtime binary `/home/hcg-xii/.cache/tauri/runtime-x86_64` (`944,632` bytes) via `curl -4 -fSL --retry 3` so `tools/package_release.py --target linux` runs deterministically offline via `LDAI_RUNTIME_FILE`.
- **Android SDK/NDK:** Already present in the environment (`~/Android/Sdk`, NDK `28.2.13676358`, `aarch64-linux-android` and `x86_64-linux-android` Rust targets, `adb`, `apksigner`).

---

## 3. File-by-File Changes (Before, After, and Rationale)

Every non-generated source, pipeline, and config file changed between upstream `master` (`bc4928a`) and `HEAD` (`1e2632a`, prior to this `WORKLOG.md` commit) is documented below.

### 3.1 `core/src/storage.rs`
- **Before:** Stored `META_VERSION = 1` with `MetaState { unlocked_endings: u8, muted: bool, font_scale_pct: u8, crisis_timer_enabled: bool }`. Loaded and saved `VersionedSave` v1 directly without migration.
- **After:**
  - Bumped `META_VERSION` to `2` (`LEGACY_META_VERSION = 1`).
  - Added `EndingReachRecord` (`reached_at_unix: Option<i64>`, `reached_tz_offset_min: Option<i32>`, `reached_day: u32`, `reached_chapter: u32`, `key_choices: Vec<String>`, `final_axes: BTreeMap<String, i32>`, `reach_count: u32` defaulting to `1`) and `MAX_KEY_CHOICES = 24`.
  - Extended `MetaState` with `intro_seen: bool` and `reached_endings: BTreeMap<String, EndingReachRecord>` while preserving all v1 fields (`unlocked_endings`, `muted`, `font_scale_pct`, `crisis_timer_enabled`).
  - Added `MetaState::sanitize()` to normalize `font_scale_pct`, backfill `reached_endings` from any set bits in `unlocked_endings`, clamp `reach_count >= 1`, deduplicate and cap `key_choices` at 24, resynchronize `unlocked_endings` strictly for the 6 canonical IDs, and set `intro_seen = true` if `reached_endings` is non-empty.
  - Added `LegacyMetaV1` (`From<LegacyMetaV1> for MetaState`) supporting both legacy `unlocked_endings` bitmasks and optional legacy `discovered_endings: Vec<String>` lists, falling back cleanly inside `load_meta()`.
  - `persist_meta()` sanitizes a clone, encodes `VersionedSave::new(META_VERSION, &clean)`, writes to in-memory storage, queues `StorageRequest::Save`, and calls `flush(app)` immediately.
- **Why:** Using a sorted `BTreeMap` keyed by canonical ending IDs (never Arabic titles) guarantees deterministic serialization across platforms, survives future story copy edits, tolerates unknown legacy IDs without crashing or rendering extra UI slots, and keeps `VersionedSave` backwards-compatible for existing v0.1.0 players.

### 3.2 `core/src/lib.rs`
- **Before:** Registered `DaysOfTheBrokenBridge` with `register()` and `audio_bank()`, holding a thread-local `Runtime`. No host clock hook and no `on_back_press` implementation.
- **After:**
  - Exported `pub type HostClockFn = fn() -> Option<(i64, Option<i32>)>;`, `static HOST_CLOCK: RwLock<Option<HostClockFn>>`, `pub fn set_host_clock(clock: Option<HostClockFn>)`, and crate-internal `host_clock_now()`.
  - Implemented `GamePlugin::on_back_press(&self, app: &mut GameApp) -> bool`, delegating to `Runtime::handle_back_press(app)`, consuming the back press, and immediately syncing UI when handled.
- **Why:** Keeps `std::time::SystemTime` completely out of `core/`. Host/platform entry points opt in by registering a function pointer; headless `sim`, `snap`, and tests leave it as `None` (or inject a deterministic stub in unit tests).

### 3.3 `core/src/state.rs`
- **Before:** Defined `Screen` with 6 variants (`Title`, `Game`, `Journal`, `Dossier`, `About`, `Ending`), `Meters`, and `GameState`.
- **After:**
  - Added `Screen::Endings`, `AboutReturnTarget { MainMenu, StartNewGame }`, and `EndingModalState { Closed, Unlocked(usize), Locked(usize) }`.
  - Added portable **FNV-1a 64-bit** `masked_qmark_count(ending_id, field_tag, real_len) -> usize`: hashes `ending_id + ":" + field_tag + ":" + real_len.to_le_bytes()`, computes an integer multiplier in `140..=220` (`pct = 140 + (hash % 81)`), and returns `(base * pct).div_ceil(100).max(base + 1)` with `base = real_len.max(8)`.
  - Added pure-integer civil calendar conversion `format_unix_timestamp_utc_or_offset(unix_secs: i64, tz_offset_min: Option<i32>) -> (i32, u32, u32, u32, u32)` using Howard Hinnant's civil-from-days algorithm (zero external date/time crate dependencies).
  - Added `canonical_axis_key(u8)`, `build_final_axes_map(&Meters)`, `extract_key_choices(&GameState)` (resolving packed `(scene << 4) | choice` history entries into canonical `"<scene_id>:<idx>"`, `"<scene_id>.alt:<idx>"`, or `"<scene_id>:timeout"` strings), and test helper `ending_slot_by_id`.
- **Why:** `DefaultHasher` is randomized per process and unsuitable for deterministic builds; portable FNV-1a 64-bit guarantees identical masked lengths on Linux, Windows, Android, and WebAssembly. Pure integer calendar math avoids pulling `chrono` or `time` into the WASM and Android binaries.

### 3.4 `core/src/story_engine.rs`
- **Before:** `fn scene_was_alt(state: &GameState, scene: u8) -> bool` was private.
- **After:** Widened visibility to `pub(crate) fn scene_was_alt(...)`. Audited all branch evaluation paths to verify that intermediate scene choices never unlock endings.
- **Why:** `state::extract_key_choices` needs `scene_was_alt` so alternate scene variants record distinct canonical choice keys (`<scene_id>.alt:<choice>`) that resolve back to the exact Arabic choice text taken during the run.

### 3.5 `core/src/runtime.rs`
- **Before:** Managed title, gameplay, journal, dossier, about, and post-epilogue ending screens. `about_btn` opened About directly and always returned to `Screen::Title`. `start_btn` started gameplay immediately. `finish_epilogue` only set a bit in `state.unlocked_endings`.
- **After:**
  - Added `ModalCache` (holding pre-wrapped `title_lines`, `timestamp_lines`, `body_lines`, `is_locked`, `show_portrait_box`, `portrait`, `scroll_line`, `visible_rows`) and runtime fields `intro_seen`, `about_return_target`, `ending_modal`, `reached_endings`, `modal_cache`, vertical drag-scroll tracking (`modal_drag_active`, `modal_drag_last_y`, `modal_drag_accum`), and injectable `clock_fn: HostClockFn`.
  - Replaced `Action::AboutOpen` with `Action::FooterAboutOpen`, `Action::EndingsOpen`, `Action::EndingsClose`, `Action::EndingSlot(usize)`, `Action::EndingModalScrollUp`, `Action::EndingModalScrollDown`, and `Action::EndingModalClose`.
  - **Strict first-time `intro_seen` gate:**
    - `Action::Start` checks `!self.intro_seen`: if `false`, sets `about_return_target = AboutReturnTarget::StartNewGame` and calls `open_about(app)`; if `true`, calls `start_new_game(app)` directly even without an `am_save`.
    - `Action::FooterAboutOpen` sets `about_return_target = AboutReturnTarget::MainMenu` and calls `open_about(app)`.
    - `close_about(app)` sets `self.intro_seen = true`, calls `storage::persist_meta(app, &self.meta())`, and starts the new journey **only** when `about_return_target == AboutReturnTarget::StartNewGame`; when `MainMenu`, it returns to `Screen::Title` without starting a run and without consuming `intro_seen`.
  - **Single terminal ending commit (`commit_ending_to_meta`):** Called exclusively from `finish_epilogue` (and test helper `test_commit_ending`). On first reach of an ending ID, queries `(self.clock_fn)()`, records `reached_at_unix`, `reached_tz_offset_min`, `reached_day`, `reached_chapter`, `key_choices`, `final_axes`, `reach_count = 1`, sets `intro_seen = true`, syncs the legacy bitmask, and flushes `am_meta` immediately. On repeat reaches of the same ending, preserves all first-reach metadata and increments `reach_count`.
  - **Startup reconciliation (`absorb_storage`):** Merges loaded `am_meta`, sets `intro_seen = true` if an active `am_save` exists, reconciles any `am_save` already parked on its completed final epilogue beat once into `reached_endings` (with `reached_at_unix: None`), reconciles any legacy bitmask bits, and flushes `am_meta` immediately if dirty.
  - **Gallery & Modal Navigation (`open/close_endings_gallery`, `open/close_ending_modal`, `scroll_ending_modal`, `build_modal_cache`):** Computes `ModalCache` once on open; supports button scroll (`أعلى`/`أسفل`, stepping half a page) and vertical touch drag scrolling (`step_px = 68.0` for `y <= 1980.0`).
  - **Back/Escape Stack & Click-Through Guard:** `handle_back_press` unwinds Ending Modal -> Endings Gallery -> Title (and About / Journal / Dossier). `tick()` checks `app.consume_back_press() || app.is_key_just_pressed("Escape")`, calls `app.set_capture_escape(...)` on overlay screens, breaks out of `handle_clicks` immediately whenever a click changes `self.screen` or `self.ending_modal` (preventing click-through onto newly revealed buttons), and routes upper-footer taps (`y >= 1970.0` on `Screen::Title`) to `Action::FooterAboutOpen`.
- **Why:** Centralizes all state transitions inside the deterministic 60 Hz controller, caches expensive wrapping/masking on modal open so per-tick work is zero, and enforces single-source-of-truth anti-spoiler boundaries.

### 3.6 `core/src/ui.rs`
- **Before:** Tracked 27 widgets (including `about_btn`) across 5 screens plus `ending_screen`.
- **After:**
  - Expanded `TRACKED` from 27 to 38 widgets: replaced `about_btn` with `endings_btn` and `footer_btn`, and added `ending_slot_1..6`, `endings_close_btn`, `ending_modal_down_btn`, `ending_modal_up_btn`, and `ending_modal_close_btn`.
  - Split `Screen::Endings` visibility cleanly between `endings_screen` (when `ending_modal == Closed`) and `ending_modal_screen` (when open), explicitly calling `world::hide_ending_modal_portrait(app)` whenever the modal is not active.
  - On `Screen::Title`, ensures `footer_btn` and `endings_btn` remain enabled even when `continue_btn` is disabled (no `am_save`).
  - Added `sync_endings`:
    - Outer gallery: assigns `def.title` if `rt.is_ending_unlocked(def.id)`, otherwise `story::UI_LOCKED_ENDING_MASK` (`"؟؟؟"`).
    - Modal: passes `EndingModalRenderData` to `world::apply_ending_modal`, explicitly forcing `portrait: None` whenever `cache.is_locked` is `true`, updates scroll button disabled states, and sets `ending_modal_scroll_label` to `"؟؟؟"` when locked (never leaking total line/page counts of real content) or localized page numbers when unlocked.
- **Why:** Enforces strict anti-spoiler gating right at the UI projection boundary so locked views never receive real titles, portrait frames, or real page counts.

### 3.7 `core/src/world.rs`
- **Before:** Managed 63 world/screen-space entities including dialogue, background, gameplay portrait, notebook headers/bodies/dividers, and ending axis analysis bars (`ENTITY_AXIS_TRACKS`, `ENTITY_AXIS_STATES`).
- **After:**
  - Added `ENTITY_MODAL_PORTRAIT: u64 = 99`, modal font base sizes (`MODAL_BODY_BASE_SIZE = 34.0`, `MODAL_TITLE_BASE_SIZE = 36.0`, `MODAL_TS_BASE_SIZE = 24.0`), and `MODAL_PORTRAIT_INNER_W = 640.0`.
  - Added `hide_ending_modal_portrait(app)` (clears `sprite.frame` and zeroes alpha) and `clear_notebook_for_gallery(app)`.
  - Updated `hide_axis_analysis(app)` to reset `TextAlign::Left` on `ENTITY_AXIS_STATES` and restore default bar geometry on `ENTITY_AXIS_TRACKS[0]` after modal use.
  - Added `apply_ending_modal(app, &EndingModalRenderData, font_scale_pct)`:
    - When `show_portrait_box` is `true`, repositions `ENTITY_AXIS_TRACKS[0]` as a `200×200` parchment frame with aged-wood border at `(200.0, 360.0)`.
    - If `is_locked`, draws four centered lines of `"؟؟؟؟؟"` across `ENTITY_AXIS_STATES` inside the `200×200` box and leaves `ENTITY_MODAL_PORTRAIT` cleared and transparent.
    - If unlocked with a character portrait, loads `<portrait>_<expr>` into `ENTITY_MODAL_PORTRAIT` at full alpha.
    - If unlocked without a portrait (`show_portrait_box == false`), leaves the box hidden so `title_lines` and `timestamp_lines` span full `NOTEBOOK_MAX_WIDTH`.
    - Renders up to 2 title lines (`ENTITY_JOURNAL_HDRS[0..2]`), up to 2 timestamp lines (`ENTITY_JOURNAL_HDRS[2..4]`), horizontal divider (`ENTITY_JOURNAL_DIVS[0]`), and a 12-row sliding window of `body_lines` starting at `scroll_line` across `ENTITY_JOURNAL_BODIES`.
- **Why:** Reusing the existing notebook and axis entities kept total scene entities at 64, guaranteed identical parchment/wood aesthetic consistency, and allowed virtualized scrolling of thousands of `؟` glyphs with zero runtime allocations.

### 3.8 `core/src/rtl.rs`
- **Before:** `reorder_rtl_line` kept contiguous ASCII alphanumeric runs in LTR order, but reversed punctuation between digits—meaning `"2026.12.31"` or `"01:15"` would have been reordered backwards into `"31.12.2026"` / `"15:01"`.
- **After:**
  - Extended `reorder_rtl_line` so `.`, `:`, `/`, and `-` flanked by ASCII alphanumerics stay attached to the LTR alphanumeric run (`2026.12.31`, `01:15` stay intact while surrounding Arabic words flow RTL).
  - Added `wrap_qmarks_for_width(count, max_inner_width_px, font_size_px) -> Vec<String>`, partitioning exact `count` Arabic question marks (`؟`) into width-safe lines measured via `story::glyph_advance('؟', font_size_px)`.
- **Why:** Preserves readable ISO-like dates and 24-hour times inside RTL Arabic sentences and guarantees that wrapped locked-modal strings sum to the exact FNV-1a character count across all 4 font scales.

### 3.9 `host/src/main.rs` & `host/Cargo.toml`
- **Before:** Simply forwarded CLI arguments (or default `preview` args) straight to `mp_runner::host::run_with_args::<DaysOfTheBrokenBridge>`. No `libc` dependency and no tests.
- **After:**
  - Added `[target.'cfg(unix)'.dependencies] libc = "0.2"` in `host/Cargo.toml` and bumped version to `0.2.0`.
  - Added `local_tz_offset_min(unix_secs: i64) -> Option<i32>` using `libc::localtime_r` (`tm.tm_gmtoff / 60`, clamped to `-720..=840`) on Unix and Windows `GetTimeZoneInformation` FFI (`-(bias + extra_bias)`) on Windows (`cfg(windows)`).
  - Added `desktop_wall_clock() -> Option<(i64, Option<i32>)>` combining `SystemTime::now()` with `local_tz_offset_min`.
  - Calls `set_host_clock(Some(desktop_wall_clock))` **only** when launched with no arguments (default interactive AppImage/desktop launch) or with `preview`; calls `set_host_clock(None)` for `sim`, `snap`, and all other CLI subcommands.
  - Added unit test `desktop_wall_clock_reports_unix_seconds_and_host_tz_offset`.
- **Why:** Ensures interactive desktop players record local wall-clock reach timestamps while `mp sim` / `mp snap` / `mp check` remain 100% deterministic.

### 3.10 `entry.rs`, `Cargo.toml`, and `core/Cargo.toml`
- **Before:** `entry.rs` invoked `mp_player_host::android_entry!(DaysOfTheBrokenBridge)` and `mp_web::start_2d(DaysOfTheBrokenBridge)` directly without any clock registration. Workspace crates were version `0.1.0`.
- **After:**
  - Added `libc = "0.2"` under `[target.'cfg(target_os = "android")'.dependencies]` in root `Cargo.toml`, and bumped workspace crate versions (`Cargo.toml`, `core/Cargo.toml`, `host/Cargo.toml`) to `0.2.0`.
  - **Android (`entry.rs`):** Wrapped `DaysOfTheBrokenBridge` in `android_clock_bridge::AndroidDaysOfTheBrokenBridge`, which registers `android_wall_clock` (`SystemTime::now()` + `libc::localtime_r` offset) inside `GamePlugin::register` and forwards `audio_bank` and `on_back_press`.
  - **WebAssembly (`entry.rs`):** Added `wasm_clock_bridge` binding JS `Date`, `getTime()`, and `getTimezoneOffset()` via `wasm_bindgen`, converting JS minutes-west into east-of-UTC minutes (`-(tz_west.round() as i32)` validated in `-720..=840`), and registered it in `start()` before `mp_web::start_2d`.
- **Why:** Achieves the Primary host-provided wall-clock + local timezone strategy across all three platforms (Desktop, Android, and Web) with zero engine modifications and zero heavy date crates.

### 3.11 `tools/build_scene.py`
- **Before:** Main menu had `about_btn` in row 3 and a static two-line `footer_card` at the bottom. Only 6 UI screens existed (`title`, `game`, `journal`, `dossier`, `about`, `ending`) and 63 world entities.
- **After:**
  - Replaced row 3 `about_btn` with `endings_btn` (`ui["endings_btn"]`, `968×184`).
  - Converted the bottom footer into `footer_group`: a compact line-1 pill (`footer_card`, `968×62`, `ui["footer"]`) above a full-width `968×184` `footer_btn` (`ui["title_hint"]`), shrinking the spacer above it from `100` to `18` so everything fits cleanly inside `1080×2400`.
  - Added `endings_screen`: title (`ui["endings_title"]`), crimson divider, 6 vertical `ending_slot_1..6` buttons (`936×250`, default label `"؟؟؟"`), and `endings_close_btn` (`984×104`).
  - Added `ending_modal_screen`: title, divider, `1816 px` open viewport over the world parchment frame, navigation row (`ending_modal_down_btn`, `ending_modal_scroll_label`, `ending_modal_up_btn`), and `ending_modal_close_btn` (`984×104`).
  - Added world entity `99` (`modal_portrait`) positioned at `(200.0, 360.0)` with `scale_x = 0.72, scale_y = 0.72`, `z_layer = 18.5`, starting transparent (`alpha = 0.0`).
- **Why:** Satisfies MindPalace's `MAX_UI_LABEL_BYTES = 96` and `48dp` matrix touch-target gates without double borders, and keeps both `main.scene.json` and `scenes/main.scene.json` generated in lockstep.

### 3.12 `tools/shape_story.py`
- **Before:** Hardcoded `FONT_PATH` to `/usr/share/fonts/truetype/noto/NotoNaskhArabic-Regular.ttf`. Did not emit endings-gallery UI constants, logical-order titles/choices/axis states, ending portrait metadata, or reference recap char counts.
- **After:**
  - Added `_FONT_CANDIDATES` fallback (system Debian/Ubuntu path -> repo `assets/fonts/arabic_main.ttf` -> Fedora `/usr/share/fonts/google-noto-vf/NotoNaskhArabic[wght].ttf`) plus a guard in `build_subset_font` so `arabic_main.ttf` does not overwrite itself when selected as source.
  - Emitted single-line visual constants (`UI_ENDINGS_BTN`, `UI_ENDINGS_TITLE`, `UI_ENDINGS_CLOSE`, `UI_ENDING_MODAL_CLOSE`, `UI_ENDING_MODAL_UP`, `UI_ENDING_MODAL_DOWN`, `UI_LOCKED_ENDING_MASK = "؟؟؟"`) and logical-order modal constants (`UI_MODAL_*_LOGICAL`).
  - Extended `EndingDef` with `title_logical`, `portrait` (derived from the first epilogue beat containing a `portrait` in `story_source.json`, or `""` when unlinked), `portrait_expr`, and `reference_recap_chars` (sum of character counts of that ending's body, epilogue beats, and commentary — used strictly as input length to FNV-1a when masked).
  - Emitted `AXIS_STATE_{NEG,MID,POS}_LOGICAL`, `ChoiceDef.label_logical`, and lookup function `choice_label_logical(choice_id: &str) -> Option<&'static str>`.
  - Added the new `endings_*` / `ending_modal_*` keys to `data/baked.json`.
- **Why:** Keeps all Arabic shaping at build time (zero runtime shaping libraries) while enabling dynamic width-aware wrapping of unlocked modal titles, choices, and axes at any of the 4 font scales.

### 3.13 `data/story_source.json`
- **Before:** `meta.title_hint` was `"اضغط على بدء الرحلة لبدء الحكاية"`. No `endings_*` or `ending_modal_*` UI copy existed.
- **After:** Kept `meta.footer` verbatim (`"واحد وعشرون يوماً... وست نهايات"`). Updated `meta.title_hint` first to `"اضغط هنا لرؤية القصة"` and subsequently to `"القصة"` per follow-up requirement. Added spoiler-free Arabic UI copy for `endings_btn`, `endings_title`, `endings_close`, `ending_modal_close`, `ending_modal_up`, `ending_modal_down`, `ending_modal_reached_at`, `ending_modal_reached_generic`, `ending_modal_day_prefix`, `ending_modal_chapter_prefix`, `ending_modal_reach_count_prefix`, `ending_modal_choices_hdr`, `ending_modal_axes_hdr`, `ending_modal_timeout_choice`, and `ending_modal_no_choices`.
- **Why:** Single source of truth for all Arabic copy fed through `tools/shape_story.py`.

### 3.14 `tools/make_replays.py` & `tests/replays/*`
- **Before:** `START_XY = (540, 1295)`, `CHOICE_Y = [1682, 1874, 2066, 2258]`, and `build_replay()` tapped `start_btn` once at tick 5 and immediately entered gameplay. `ui_about.json` tapped row 3 (`y = 1693`).
- **After:**
  - Updated `START_XY = (540, 1019)` and `CHOICE_Y = [1807, 1953, 2099, 2245]` to match current widget geometry, and added `ABOUT_CLOSE_XY = (540, 2085)` at tick 15 so fresh-profile replays dismiss the first-time `عن القصة` intercept cleanly before gameplay.
  - Regenerated `tests/replays/ending_01.json` through `ending_06.json`, `tests/replays/manifest.json`, and updated `start.json`, `advance_scene1.json`, `ui_journal.json`, `verify_shots.json`, and `ui_about.json` (tapping `footer_btn` at `y = 2131`).
- **Why:** Keeps all 11 deterministic replay scripts and the shot manifest aligned with the new Main Menu coordinates and the first-time `intro_seen` flow.

### 3.15 `core/src/tests.rs`
- **Before:** Contained 40 unit/integration tests covering narrative reachability, crisis timers, serialization, and RTL wrapping.
- **After:** Added 9 spoiler-free tests (bringing `core` to **49 tests**, plus 1 in `host` = **50 total**):
  1. `footer_copy_and_click_opens_about_and_returns_to_title_without_starting_game` (verifies Order A: footer first does not consume `intro_seen`, then first Start intercepts, then Start without save skips About).
  2. `first_time_start_gate_intro_seen_false_and_true_without_save` (verifies Order B: Start first consumes `intro_seen` via Back press, then footer returns to Title without starting a run, then Start without save skips About).
  3. `row3_endings_gallery_and_back_navigation_preserve_existing_controls`
  4. `outer_endings_grid_exact_three_qmarks_and_no_midgame_unlocks`
  5. `unlocked_modal_timestamp_fallback_optional_portrait_and_reach_summary` (covers first-reach preservation, `reach_count` increment, `None` clock fallback, persistence across New Game, portrait presence vs clean omission, and zero other-ending titles leaked).
  6. `locked_modal_total_qmark_masking_fnv1a_and_anti_spoiler_gating` (verifies FNV-1a determinism, 4,000-char vector in `5600..=8800`, strict non-fixed variance across all 6 slots, all-`؟` fields, always-shown portrait box with hidden sprite, `"؟؟؟"` scroll label, and scrolling).
  7. `meta_v1_migration_unknown_ids_and_completed_save_reconciliation`
  8. `rtl_reorder_preserves_dates_and_times` (including `wrap_qmarks_for_width` across `85%`, `100%`, `115%`, `130%`).
  9. `unlocked_modal_cairo_plus_two_local_time_and_utc_no_offset_policy` (verifies `1_798_672_500` = `2026-12-30T23:15:00Z` renders as `2026.12.31` / `01:15` for `+02:00` and explicitly as UTC `2026.12.30` / `23:15` when offset is `None`).
- **Why:** Locks down every behavioral invariant and anti-spoiler rule in fast, deterministic `cargo test` runs.

### 3.16 `mp_host.json`
- **Before:** `{"scene": "main.scene.json", "seed": 42}`.
- **After:** `{"scene": "scenes/main.scene.json", "seed": 42}` (commit `dd2a2bc`).
- **Why:** `android/app/build.gradle.kts` (`SyncGameAssetsTask`) bundles `scenes/main.scene.json` (which uses `../assets/` relative paths) inside the APK's `assets/` directory, never root `main.scene.json`. On live Android hardware, `"main.scene.json"` caused `mp_player_host` to fall back to the engine's built-in fallback scene. Desktop `mp_runner` and `mp check` read `mindpalace.toml` (`main_scene = "main.scene.json"`), so updating `mp_host.json` fixed Android without affecting Desktop or Web.

### 3.17 Icon Suite, Release Packaging, Configs & Docs
- **`tools/build_icons.py` (new):** Deterministically composes the bespoke 16-bit station/broken-bridge emblem (`assets/icons/icon_emblem_1024.png`) into:
  - `assets/icons/icon_1024.png` (`1024×1024`, rounded aged-wood double bezel, crimson accent bar, parchment plaque with Noto Naskh Arabic `أيام الجسر`, transparent outside bezel).
  - `assets/icons/android_foreground.png` (`1024×1024`, master scaled to `676×676` inside Android's 66% adaptive safe zone over `#2B1B11` walnut fill).
  - `packaging/icons/days-of-the-broken-bridge-{16,32,48,64,128,256,512}.png` and `packaging/icons/days-of-the-broken-bridge.ico` (`16`–`256`).
- **`mindpalace.toml`:** Bumped `[game] version = "0.2.0"`, `[android] version_code = 2`, `version_name = "0.2.0"`, enabled `icon_foreground = "assets/icons/android_foreground.png"` and `icon_background = "#2B1B11"` (so `mp build android` syncs Android mipmap/adaptive icons automatically without manual `android/` edits), and added `[web] exclude_assets = ["assets/icons/*"]` to keep icon PNGs out of `dist/web/`.
- **`tools/package_release.py`:** Pointed `ICON_SOURCE` at `assets/icons/icon_1024.png` with fallback to the Android `mipmap-xxhdpi/ic_launcher.png`.
- **`.gitignore`:** Added `.mp/`, `__pycache__/`, `*.py[cod]`, `*.p12`, and `*.pem`; preserved git tracking of `dist/web/` (matching upstream commit `5411ab5`) while keeping `dist/release/` ignored.
- **`assets/CREDITS.md` & `README.md`:** Documented the new icon suite in `assets/CREDITS.md` and wrote a comprehensive, strictly spoiler-free Arabic/English edition `README.md` covering features, downloads, builds, validation suite, project tree, and credits/licenses.

### 3.18 Regenerated Artifacts (Never Hand-Edited)
- `main.scene.json` and `scenes/main.scene.json` (by `tools/build_scene.py`)
- `data/baked.json` and `core/src/generated/story_shaped.rs` (by `tools/shape_story.py`)
- `assets/processed/{backgrounds,portraits}/*.png` and `assets/atlases/{backgrounds,portraits}.atlas.{json,rgba}` (by `tools/process_assets.py --bake`)
- `tests/replays/*` (by `tools/make_replays.py`)
- `dist/web/*` (84 files, by `mp build web --release --out dist/web --json`)
- `Cargo.lock` (updated for `libc` and local engine workspace resolution)
- **`android/`:** Confirmed `git diff --stat -- android/` is completely empty. (Note: `mp build android` temporarily syncs generated launcher resources into `android/` during builds; `git checkout -- android/` was run afterward to keep the repo's `android/` tree clean, matching the hard constraint not to commit manual `android/` edits.)

---

## 4. Problems Hit, Dead Ends, and Solutions

Documented chronologically so the upstream developer does not repeat any dead end:

1. **Stale Global `mp` Binary (`~/.cargo/bin/mp`, skill pack v14):**
   - *Symptom:* Rejected `mp capabilities --json` and `mp build web`.
   - *Fix:* Cloned MindPalace engine (`3b97f1c5686ae97baa8904962f5af5aea46bc97c`) into `../.cache/mindpalace/engine`, compiled release `mp` (`v0.21.0`, pack v34), and prepended its `target/release` to `PATH`.
2. **Hardcoded `/home/belal/...` ALSA Paths in `.cargo/config.toml`:**
   - *Symptom:* Local `cargo build` / `cargo test` for `days-of-the-broken-bridge-host` failed looking for missing sysroot ALSA headers/libs.
   - *Fix:* Overrode `PKG_CONFIG_PATH`, `PKG_CONFIG_SYSROOT_DIR=""`, and `LIBRARY_PATH=""` in the shell environment instead of modifying `.cargo/config.toml`.
3. **Single Two-Line Footer Button Rejected (`MAX_UI_LABEL_BYTES = 96` & `48dp` Gate):**
   - *Dead End:* Placing both footer lines inside one UI button exceeded `MAX_UI_LABEL_BYTES = 96` (`131` shaped UTF-8 bytes) and created ugly nested borders when wrapped inside `footer_card`; a compact button failed `mp check`'s `48dp` matrix gate (`< 180 px`).
   - *Fix:* Split the footer into a clean line-1 parchment pill (`footer_card`, `968×62`) above a full-width `968×184` `footer_btn`, and added touch fallback (`y >= 1970.0`) in `Runtime::tick` so tapping either the upper pill or the lower button opens `عن القصة`.
4. **Single-Entity ~7,000-Char Masked `؟` Text Rejected:**
   - *Dead End:* Dumping ~5,600–8,800 `؟` glyphs into one `TextMsdf` entity or rebuilding strings every 60 Hz frame risked glyph/quad limits and per-tick heap allocations.
   - *Fix:* Cached wrapped lines once on modal open inside `ModalCache` and rendered a virtualized 12-row window over the existing `ENTITY_JOURNAL_BODIES` entities with button and vertical-drag scrolling.
5. **Missing Punctuation & Latin Glyphs in Baked MSDF Atlas (`arabic_main.msdf.json`):**
   - *Symptom:* The 140-glyph atlas lacks `-`, `+`, `/`, and Latin characters (`U`, `T`, `C`), and `mp_render_2d` lacks GPOS mark-to-base positioning for tanween.
   - *Fix:* Formatted timestamps with baked glyphs (`YYYY.MM.DD، HH:MM`), axis magnitudes with guillemets (`«abs»`), and kept `arabic_reshaper`'s existing harakat-stripping pipeline intact while preserving tanween verbatim in `data/story_source.json`.
6. **`intro_seen` Footer Consumption Reversed:**
   - *Dead End:* The first pass flipped `intro_seen = true` when closing `عن القصة` opened from the footer strip (so users wouldn't see it twice).
   - *Fix:* Follow-up requirement locked down strict semantics: **only** the first press of `بدء الرحلة` consumes `intro_seen`; footer About never consumes `intro_seen`. Updated `Runtime::close_about` and added Order A and Order B tests in `core/src/tests.rs`.
7. **Sandbox / Offline Environment Constraints:**
   - *Symptom:* `uv run` tried DNS resolution to PyPI inside the sandbox; `git commit` / `mp build android` failed on read-only `.git/index.lock` and `~/.gradle/*.lck` inside the sandbox.
   - *Fix:* Ran Python tools via `uv run --offline --with ...`, kept read-only checks/builds sandboxed, and ran only git mutations and Gradle builds unsandboxed.
8. **`appimagetool` Runtime Download Timeout:**
   - *Symptom:* `linuxdeploy-plugin-appimage` hung for >2 minutes and failed trying to download `runtime-x86_64` from GitHub.
   - *Fix:* Downloaded `runtime-x86_64` (`944,632` B) once into `~/.cache/tauri/runtime-x86_64` via `curl -4 -fSL --retry 3` and passed `LDAI_RUNTIME_FILE=/home/hcg-xii/.cache/tauri/runtime-x86_64` to `tools/package_release.py --target linux`, enabling fast, offline AppImage builds.
9. **Headless Web Browser Harness (`page.evaluate` Disallowed) & Hex Seed Typo:**
   - *Symptom:* The browser subagent's sandbox disallowed `page.evaluate` / direct `localStorage` injection, and an initial scratch `serve_web.py` helper had a `686f` vs `8f` byte typo in the hex-encoded v2 `am_meta` seed payload (caught immediately by a decode verification script before running the browser).
   - *Fix:* Served `dist/web/` from a temporary scratch HTTP server (`serve_web.py`, never touching `dist/web/`) providing same-origin `/_test_clear.html` and `/_test_seed_meta.html` routes with `Cache-Control: no-store`, and resized the viewport explicitly to `540×1200` (9:20 portrait) to exercise all flows including unlocked Cairo `+02:00` modals.
10. **Live KDE Wayland Synthetic Input Gap:**
    - *Symptom:* On this KDE Wayland desktop (`DISPLAY` unset, no `xdotool`/`ydotool`/`wtype`), programmatic mouse-clicking through 21 scenes inside the live AppImage window was not possible.
    - *Fix:* Verified the real AppImage window launch on Wayland/Vulkan via `spectacle` capture, ran all 5 packaged screens via `AppImage snap` from `/tmp`, and verified live host clock + Cairo `+02:00` modal formatting via unit tests in `host` and `core`.
11. **`adb` Signature Mismatch (`INSTALL_FAILED_UPDATE_INCOMPATIBLE`):**
    - *Symptom:* Connected phone `RMX2163` (`XGLNT4M74L59H6VC`) already had an upstream Chrome-downloaded `v0.1.0` APK signed with a different certificate (`8f7990a5`) than the local debug key (`CN=Android Debug`).
    - *Fix:* Obtained explicit user confirmation, ran `adb uninstall com.mindpalace.days_of_the_broken_bridge`, and cleanly installed the debug-signed `arm64-v8a` APK.
12. **Critical Live Android Bug Caught — `APK asset not found: main.scene.json`:**
    - *Symptom:* Launching the newly installed APK on `RMX2163` displayed the engine's built-in fallback scene instead of the Arabic game; `logcat` reported `APK asset not found: main.scene.json; drawing the built-in fallback scene`.
    - *Root Cause:* `android/app/build.gradle.kts` (`SyncGameAssetsTask`) copies `scenes/main.scene.json` into APK assets (with `../assets/` paths), not root `main.scene.json`, while `mp_host.json` still said `"scene": "main.scene.json"`.
    - *Fix:* Changed `mp_host.json` to `"scene": "scenes/main.scene.json"` (commit `dd2a2bc`), rebuilt, reinstalled, and verified full Arabic Vulkan UI rendering on the phone.
13. **ColorOS `pm clear` `SecurityException`:**
    - *Symptom:* `adb shell pm clear com.mindpalace.days_of_the_broken_bridge` threw a ColorOS security exception for non-root ADB on `RMX2163`.
    - *Fix:* Used `adb uninstall` + `adb install` whenever a clean storage reset was needed.
14. **Android 12 (API 31) `GameActivity` Synthetic/Gesture Back Limitation:**
    - *Symptom:* Neither `adb shell input keyevent 4` nor synthetic edge-swipe gestures invoked `MainActivity.onBackPressed()` on `RMX2163`.
    - *Root Cause:* Inspected `../.cache/mindpalace/engine/crates/mp_android/src/android.rs` (lines 244–348): the engine's `input_events_iter()` loop only processes `InputEvent::MotionEvent` and does not forward `GameActivity` key events to `on_back_press`. Because engine sources and `android/` cannot be modified here, we verified all 11 screens cleanly via on-screen `إغلاق`/`رجوع` buttons and logged this as an upstream engine gap.
15. **Android `< 5,000,000` Byte Base `size_gate` (Exit Code 4):**
    - *Symptom:* `mp build android --release --apk --aab --allow-debug-signing --json` exited with code `4` after succeeding on compilation, `16kb` (`0x4000`) ELF alignment, `zipalign`, and `apksigner` v2 verification.
    - *Root Cause:* Pre-existing upstream base-template ceiling (`5,000,000` B); `android/app/build.gradle.kts` (`syncGameAssets`) packages raw `.jpg` backgrounds alongside baked atlases, yielding `7.76 MB` (`v0.1.0`) / `8.60 MB` (`v0.2.0` with adaptive icon). Matches upstream `tools/package_release.py --allow-over-size-gate`.
16. **`origin-hcg` Unrelated Remote Initial Commit & Transient DNS Blip:**
    - *Symptom:* Target repo `HCG-XI/The-Days-of-the-Broken-Bridge---HCG-XII-Edition` already had an initial commit `5a11df26c4` (`LICENSE` + stub `README.md`) unrelated to upstream `master` (`bc4928a`); the first push of `feat/endings-gallery` also hit a transient DNS drop.
    - *Fix:* Merged upstream `master` into `main` with `--allow-unrelated-histories` preserving Apache-2.0 `LICENSE` + upstream `README.md` (`7f68b44`, zero force-push), pushed `main`, and retried `git push -u origin-hcg feat/endings-gallery`, yielding a clean `MERGEABLE` PR #1.

---

## 5. The Timezone Decision

### Architecture: Persistence Boundary Only

The 60 Hz core simulation (`core/`) never imports `std::time::SystemTime` or queries OS timezones. Instead:
- `core/src/lib.rs` defines `pub type HostClockFn = fn() -> Option<(i64, Option<i32>)>;` returning `(unix_seconds_utc, optional_local_tz_offset_minutes_east_of_utc)`.
- `Runtime::commit_ending_to_meta` invokes `(self.clock_fn)()` **only** at the single terminal ending-commit boundary on a player's **first** reach of an ending.
- The returned values are stored strictly inside `am_meta` (`EndingReachRecord.reached_at_unix` and `EndingReachRecord.reached_tz_offset_min`), never inside `GameState` (`am_save`), branching rules, RNG, or tick state.

### Per-Platform Offset Capture

| Platform | Entry File | Wall-Clock Source | Local UTC Offset Source | Range Validation |
| :--- | :--- | :--- | :--- | :--- |
| **Desktop (Unix/Linux/macOS)** | `host/src/main.rs` | `SystemTime::now()` | `libc::localtime_r(&t, &mut tm)` -> `tm.tm_gmtoff / 60` | `-720..=840` min |
| **Desktop (Windows)** | `host/src/main.rs` | `SystemTime::now()` | Win32 `GetTimeZoneInformation` FFI -> `-(bias + extra_bias)` | `-720..=840` min |
| **Android** | `entry.rs` | `SystemTime::now()` | `libc::localtime_r(&t, &mut tm)` -> `tm.tm_gmtoff / 60` | `-720..=840` min |
| **Web (WASM)** | `entry.rs` | JS `new Date().getTime() / 1000` | `-Math.round(new Date().getTimezoneOffset())` (negates minutes-west to minutes-east) | `-720..=840` min |
| **Headless `sim` / `snap` / `check` / Replays** | `host/src/main.rs` | `set_host_clock(None)` | `None` | Deterministic (`None`) |

### Policy for Records Saved Without an Offset (`reached_tz_offset_min: None`)

In `Runtime::build_modal_cache` (`core/src/runtime.rs`):
1. **`reached_at_unix: Some(u)`, `reached_tz_offset_min: Some(offset_min)`:** Formats local civil date/time by adding `offset_min * 60` seconds before calendar decomposition (e.g. `1_798_672_500` = `2026-12-30T23:15:00Z` with Cairo `+120` renders as `تاريخ الوصول: 2026.12.31، 01:15`).
2. **`reached_at_unix: Some(u)`, `reached_tz_offset_min: None`:** Explicitly renders in **UTC (`offset = 0`)** using the same format (`تاريخ الوصول: 2026.12.30، 23:15`). Note: no `"UTC"` or `"+02:00"` text suffix is appended because Latin letters and `+`/`-` are not in the baked 140-glyph MSDF atlas.
3. **`reached_at_unix: None` (headless sims, replays, or unavailable host clock):** Gracefully falls back to in-game journey day and chapter (`اليوم X ، الفصل Y`) when `reached_day > 0 || reached_chapter > 0`, or to the neutral label `تم الوصول إلى هذه النهاية` for migrated v1 bitmask records where day/chapter are `0` (never fabricating a fake date).

---

## 6. Verification

### 6.1 Story, Scene, Icon & Asset Pipeline

All pipeline steps were re-run cleanly after the final code/asset edits:
- `uv run --offline --with arabic-reshaper --with python-bidi --with fonttools python3 tools/shape_story.py` -> **PASS** (`21` scenes, `106` journal entries, `139` unique chars)
- `python3 tools/build_scene.py` -> **PASS** (`main.scene.json` & `scenes/main.scene.json` synced; `64` entities)
- `uv run --offline --with pillow python3 tools/process_assets.py --bake` -> **PASS**
- `uv run --offline --with pillow --with arabic-reshaper --with python-bidi python3 tools/build_icons.py` -> **PASS** (`assets/icons/` + `packaging/icons/`)
- `python3 tools/make_replays.py` -> **PASS**
- `uv run --offline --with arabic-reshaper --with python-bidi --with fonttools python3 tools/shape_story.py --verify-only` -> **PASS**

### 6.2 Rust Workspace & Cross-Target Compilation

- `cargo fmt --all -- --check` -> **PASS** (exit `0`)
- `cargo clippy --workspace --all-targets -- -D warnings` -> **PASS** (exit `0`, `0` warnings)
- `cargo test --workspace` -> **PASS** (**`49` core + `1` host = `50 passed; 0 failed`**)
- `cargo check --workspace` -> **PASS** (exit `0`)
- `cargo check --target wasm32-unknown-unknown --lib` -> **PASS** (exit `0`)
- `cargo check --target aarch64-linux-android --lib` -> **PASS** (exit `0`, NDK `28.2.13676358`)

### 6.3 MindPalace CLI Suite (`mp` v0.21.0)

Verified on `HEAD` (`1e2632a`):
- `mp capabilities --json` -> **PASS** (`cli_version: "0.21.0"`)
- `mp validate . --json` -> **PASS** (`ok: true`, `entities: 64`, `canvas: 1080x2400`, `rev: "e240637f667cebb5"`)
- `mp map . --json` -> **PASS** (`ok: true`, `entities: 64`, `ui_widgets: 132` [`38` buttons, `71` stacks, `23` texts], `rust_files: 17`, `rust_symbols: 698`)
- `mp sim . --ticks 600 --seed 42 --json` -> **PASS** (`ok: true`, `entities: 64`, `state_hash: "106878adce17536a"`)
- `mp check . --json` -> **PASS** (`ok: true`, `ui_problems: 0`, all 8 stages `true`):
  - `fmt`: `ok: true`
  - `clippy`: `ok: true`
  - `test`: `ok: true`
  - `validate`: `ok: true` (`entities: 64`)
  - `sim`: `ok: true` (`seed: 42`, `tick: 600`, `state_hash: "106878adce17536a"`)
  - `snap`: `ok: true` (`tick: 600`, `state_hash: "db0dc76eed207bc6"`, `distinct_colours: 4096`, `non_background_pixels: 2592000`, `ui_problems: 0`)
  - `matrix`: `ok: true` (`profile_count: 4`, `violation_count: 0`)
  - `budget`: `ok: true` (`allocations: 0`, `batch_count: 0`, `draw_calls: 0`)
- Standalone `mp snap --scene main.scene.json --json --out frame.png` (default tick) -> **PASS** (`ok: true`, `state_hash: "9b6b87c45048fc72"`, `ui_problems: 0`; temporary `frame.png` removed afterward).

### 6.4 Deterministic Replay Verification (on `HEAD` `1e2632a`, `seed = 42`)

| Replay Script | Ticks | Result | Verified `state_hash` |
| :--- | ---: | :---: | :--- |
| `tests/replays/start.json` | 60 | PASS | `2ca82fad6c8f52c5` |
| `tests/replays/ui_about.json` | 30 | PASS | `b842bab4ce7b0676` |
| `tests/replays/advance_scene1.json` | 300 | PASS | `7cd93893bf08e3c1` |
| `tests/replays/ui_journal.json` | 700 | PASS | `6b5f647b4dfaf52d` |
| `tests/replays/ending_01.json` | 6900 | PASS | `94aa1d87ee851934` |
| `tests/replays/ending_02.json` | 6840 | PASS | `57adbe6aaf3c93de` |
| `tests/replays/ending_03.json` | 6760 | PASS | `23ca76210dda0aca` |
| `tests/replays/ending_04.json` | 6800 | PASS | `076093ac96b5c586` |
| `tests/replays/ending_05.json` | 6980 | PASS | `d9e9574c222e1090` |
| `tests/replays/ending_06.json` | 6790 | PASS | `2d51df514b69500d` |

*(Note: `tests/replays/verify_shots.json` is a `mp snap --shots` manifest, not a `mp sim --input` script; its shot ticks match `tests/replays/manifest.json` verbatim.)*

### 6.5 Four-Font-Scale Visual Screenshot Matrix (`85%`, `100%`, `115%`, `130%`)

22 screenshots were captured into `dist/release/screenshots/font_scales/` (gitignored) and manually inspected via `read_file` for glyph clarity, RTL ordering, clipping, overlaps, portrait omission, and zero locked spoilers (`ui_problems: 0` on all 22):

- **Main Menu (`menu_{85,100,115,130}.png`):** Confirmed row 3 `النهايات`, disabled `استكمال الرحلة`, untouched timer/font rows, intact footer line 1 (`واحد وعشرون يوماً... وست نهايات`), and clean footer button. *(Honesty note: `menu_85.png`, `menu_100.png`, and `menu_130.png` were recaptured after commit `76096cf` shortened the button to `«القصة»`; `menu_115.png` still shows the earlier `اضغط هنا لرؤية القصة` snapshot from before `76096cf`.)*
- **About (`about_{85,100,115,130}.png`):** Clean parchment framing and readable Arabic text at all 4 scales.
- **Endings Gallery 0/6 (`endings_0of6_{85,100,115,130}.png`):** All 6 slots display exact `؟؟؟` with zero clipping.
- **Locked Modal (`locked_modal_{85,100,115,130}.png`):** Square `؟` portrait placeholder box, expanded `؟` title/timestamp/body lines, `؟؟؟` page indicator, `أسفل`/`أعلى`/`إغلاق` controls, zero spoilers.
- **Unlocked Modal (`unlocked_modal_{85,100,115,130}.png` + `unlocked_noportrait_{100,130}.png`):** Real title, timestamp/day header, character portrait shown only when linked and cleanly omitted (full-width title) when unlinked, choices and 4 axes wrapped cleanly without overlap.

### 6.6 Platform Build & Live Runtime Checks

- **Linux Desktop AppImage:**
  - Built via `tools/package_release.py --target linux` with cached `LDAI_RUNTIME_FILE`.
  - Live GUI execution verified on KDE Wayland/Vulkan (`51427b4` build captured with `spectacle`), plus all 5 packaged screens (`menu_100`, `about_100`, `endings_0of6_100`, `locked_modal_100`, `unlocked_modal_100`) verified via `APPIMAGE_EXTRACT_AND_RUN=1 ... snap` from `/tmp` (`ui.problem_count: 0`).
  - Final `v0.2.0` AppImage (`4,844,024` B, with new `icon_1024.png` embedded) passed headless `snap` from `/tmp` (`ok: true`, `ui.problem_count: 0`).
- **WebAssembly (`dist/web/`):**
  - `mp build web --release --out dist/web --json` -> **PASS** (`84` files, `days_of_the_broken_bridge_bg.wasm`: `3,458,385` B raw / `1,796,755` B gzipped, `days_of_the_broken_bridge.js`: `140,205` B, `wasm-bindgen 0.2.130`).
  - Live headless Chromium verification at `540×1200` on `http://127.0.0.1:8765/` confirmed Main Menu (`«القصة»`), footer -> About -> Main Menu (`intro_seen` preserved `false`), first Start -> About -> Gameplay (`intro_seen` persisted `true`), post-reload Start skipping About, `0/6` gallery (`؟؟؟`), Locked Modal, and seeded `1/6` Unlocked Modal displaying Cairo `+02:00` local time.
- **Android (`arm64-v8a` / `x86_64` APKs & AAB + Live Hardware):**
  - `mp build android --release --apk --aab --allow-debug-signing --json` passed Rust cross-compilation (`arm64-v8a` + `x86_64`), Gradle `:app:verifyApk`, `16kb` (`0x4000`) ELF alignment, `zipalign`, and `apksigner verify` (v2 scheme, `CN=Android Debug`), exiting `4` solely on the pre-existing `< 5,000,000` B `size_gate`.
  - Live hardware test on connected `RMX2163` (`XGLNT4M74L59H6VC`, Android 12 API 31, `arm64-v8a`, `1080×2400`, `Mali-G76 MC4` Vulkan, `Africa/Cairo`) on commit `dd2a2bc` across 12 `screencap` captures verified: Main Menu (`«القصة»`), footer -> About -> Main Menu (`استكمال الرحلة` still disabled), `النهايات` `0/6` (`؟؟؟`), Locked Modal, first `بدء الرحلة` -> About -> Gameplay, `am force-stop` cold relaunch (`استكمال الرحلة` enabled), second `بدء الرحلة` skipping About straight into Gameplay, and clean `logcat` (`storage probe ok`, zero panics/crashes/ANRs).

---

## 7. Deliverables

### 7.1 Repository, Branches, PR & Release URLs

- **Upstream Remote (`origin`):** `https://github.com/bilal-micro/The-Days-of-the-Broken-Bridge-Game` (untouched; `master` at `bc4928a27c42f1c575d28c828233bee58baa7670`)
- **Test Edition Remote (`origin-hcg`):** `https://github.com/HCG-XI/The-Days-of-the-Broken-Bridge---HCG-XII-Edition`
- **Branches Pushed (zero force-pushes):**
  - `main`: `7f68b44e8a18511352a662d6925954c3ecb6086` (`chore: import upstream v0.1.0 baseline into main`, merging `bc4928a` onto initial commit `5a11df26c4`)
  - `feat/endings-gallery`: `https://github.com/HCG-XI/The-Days-of-the-Broken-Bridge---HCG-XII-Edition/tree/feat/endings-gallery`
- **Pull Request #1:** `https://github.com/HCG-XI/The-Days-of-the-Broken-Bridge---HCG-XII-Edition/pull/1` (`feat/endings-gallery` -> `main`, `OPEN`, `MERGEABLE`)
- **GitHub Release `v0.2.0`:** `https://github.com/HCG-XI/The-Days-of-the-Broken-Bridge---HCG-XII-Edition/releases/tag/v0.2.0` (tag `v0.2.0` -> `1e2632abecb064bdee374515dd247be757f93557`)

### 7.2 Commit History on `feat/endings-gallery` (`master..1e2632a`)

| # | Full Commit Hash | Short | Subject |
| :-: | :--- | :--- | :--- |
| 1 | `ffb43d8ca03aa4a9f6813be9bef431dfb5915db3` | `ffb43d8` | `feat(ui,core): add endings gallery, masked modals, and host-clock timestamps` |
| 2 | `12105af33ff9861ce16e9af234223fc1bd87ea58` | `12105af` | `chore(assets): regenerate scene, shaped story data, atlases, and replays` |
| 3 | `fd31429aae28b1077c639a04f94ae81756219363` | `fd31429` | `chore(web): rebuild dist/web bundle for wasm32` |
| 4 | `9d21cb5622635164b37b4e39dbb433d909912a4b` | `9d21cb5` | `feat(clock): capture host and browser local UTC offset for reached endings` |
| 5 | `51427b4efc0374ae63ffe719807ab9f0a2bb7186` | `51427b4` | `chore(web): rebuild dist/web with browser timezone offset` |
| 6 | `76096cf2d67c03957102f7c861936f11482c9d24` | `76096cf` | `chore(ui): shorten main menu footer button label` |
| 7 | `dd2a2bceaa25442fee9f8da0fdb65a0bc415b0ea` | `dd2a2bc` | `fix(android): point mp_host.json at packaged scenes/main.scene.json` |
| 8 | `1e2632abecb064bdee374515dd247be757f93557` | `1e2632a` | `feat(release): add game icon pack, v0.2.0 metadata, and edition README` |

*(Followed immediately on `feat/endings-gallery` by the documentation commit adding this `WORKLOG.md` and linking it from `README.md`.)*

### 7.3 `v0.2.0` Binary Release Artifacts (Local `dist/release/` & GitHub Release `v0.2.0`)

| Artifact Path (under `dist/release/`) | Size (Bytes) | SHA-256 |
| :--- | ---: | :--- |
| `Days_of_the_Broken_Bridge-0.2.0-x86_64.AppImage` | `4,844,024` | `3281531391e51c562c10141c6042c0491d0d2772fd5549de0db1cc529361e953` |
| `Days_of_the_Broken_Bridge-0.2.0-arm64-v8a-debug-signed.apk` | `8,598,742` | `73796e5026b5873f8bee97a3e666a8bebd192214688b79b0c11a8021e28f897d` |
| `Days_of_the_Broken_Bridge-0.2.0-x86_64-debug-signed.apk` | `9,411,059` | `a3227d87ef9fbd37892c8630749cd4ee24612b5de3858ea5291f9731ccdf923f` |
| `Days_of_the_Broken_Bridge-0.2.0-release-debug-signed.aab` | `8,943,491` | `371879f8c7154a3613b754e4c79a85d2e6ee924aad063909ba44b2846629ae9e` |
| `Days_of_the_Broken_Bridge-0.2.0-web.zip` | `15,587,783` | `982ad7fc663cf4aebdebdb85c576edb4df08740406b14ed3e35025c4b77fccbe` |
| `SHA256SUMS.txt` | `590` | `8a3c9100df02e38b9e5eb3bf5d4e826a8a17554cb843bd4e4aa7580422f559ca` |

### 7.4 Local Diff & Format-Patch Bundle (gitignored in `dist/release/`)

> **Coverage Note:** The local diff and patch files currently on disk in `dist/release/` were exported at commit `dd2a2bc` (commits `0001`–`0007`: all gameplay, UI, timezone, web, and Android `mp_host.json` changes, prior to commit `1e2632a` which added the icon pack, `v0.2.0` metadata, and edition `README.md`, and prior to this `WORKLOG.md` commit). See Section 8 for generating a fresh patch series through `HEAD`.

| File Path | Size (Bytes) | SHA-256 |
| :--- | ---: | :--- |
| `dist/release/feat-endings-gallery.diff` | `55,230,831` | `5c07351c07f9f99c6529cb598f887e9c02488b9d4a59337ca1ebc6bcf052f0c3` |
| `dist/release/patches/0001-feat-ui-core-add-endings-gallery-masked-modals-and-h.patch` | `112,071` | `91cf5c32bc5c9bcfaa12d6f4730c63117a007bbcdafdc6f4868820379dc80608` |
| `dist/release/patches/0002-chore-assets-regenerate-scene-shaped-story-data-atla.patch` | `5,017,994` | `b53db07b479be8dc04eb6d044cb863b9fb32e96fe71d0397e09947880aa03b71` |
| `dist/release/patches/0003-chore-web-rebuild-dist-web-bundle-for-wasm32.patch` | `50,102,266` | `b879dadfcc8ee9884025909b1fa73f225f205af76a70d1f17e488affcd98e780` |
| `dist/release/patches/0004-feat-clock-capture-host-and-browser-local-UTC-offset.patch` | `11,928` | `cedbde6135fe1ec35fb2e6fb047e39008974f047b57232638bfb51631731bc9d` |
| `dist/release/patches/0005-chore-web-rebuild-dist-web-with-browser-timezone-off.patch` | `884,929` | `14f08321cf57afacb9da030ce958fff63edf54048c94d3ad5f47d02a1dccbcc4` |
| `dist/release/patches/0006-chore-ui-shorten-main-menu-footer-button-label.patch` | `5,127` | `69dc635ccbe97827a5edaaa066066aa74f6e7ec81dfa801e986c62c27dbc5330` |
| `dist/release/patches/0007-fix-android-point-mp_host.json-at-packaged-scenes-ma.patch` | `539` | `df671d86147c473c87fa42cf360f6fe02e6c4f412e43f45531f5a96291b246f7` |

### 7.5 Tracked Web Bundle, Icon Suite & Documentation

- **Web Bundle (`dist/web/`):** `84` tracked files (`days_of_the_broken_bridge_bg.wasm`: `3,458,385` B; `days_of_the_broken_bridge.js`: `140,205` B; offline `index.html`, scenes, atlases, shaders, font).
- **Icon Assets (committed in `1e2632a`):**
  - `assets/icons/icon_emblem_1024.png` (`sha256: bff54005700989831a7ee209cf231641593a61dddaf60b1741233cab696efd65`)
  - `assets/icons/icon_1024.png` (`sha256: d0cb2159920554b163f9bae2b84e36098691700f86dcfe0515ea948e5cc7730c`)
  - `assets/icons/android_foreground.png` (`sha256: caa969b26d2a3fb444f0484c8b1f94dff1a5ada66b41dc77a839ea15d0f361ef`)
  - `packaging/icons/days-of-the-broken-bridge-{16,32,48,64,128,256,512}.png` and `packaging/icons/days-of-the-broken-bridge.ico` (`sha256: 202b72b922218ecac2d4e810c6eef4ccd5857348e57952f73c8c45c70ea0373d`)
- **Documentation:** `README.md` (edition README) and `WORKLOG.md` (this file).

---

## 8. Diff vs upstream

If you are working in a fresh clone of the original upstream repository (`bilal-micro/The-Days-of-the-Broken-Bridge-Game` at `master` = `bc4928a`) and want to reproduce this exact state cleanly:

### Option A — Fetch the Branch Directly (Fastest & Exact)

```bash
git remote add hcg https://github.com/HCG-XI/The-Days-of-the-Broken-Bridge---HCG-XII-Edition.git
git fetch hcg feat/endings-gallery

# Full edition state (gameplay + clock + Android fix + icons + v0.2.0 README + WORKLOG):
git checkout -b feat/endings-gallery hcg/feat/endings-gallery

# Or cherry-pick ONLY the code/asset/fix commits (skipping HCG-XII branding/README):
git checkout -b feat/endings-gallery master
git cherry-pick ffb43d8..dd2a2bc
```

### Option B — Apply Patch Series & Regenerate Generated Files

To generate a fresh patch series covering every commit up to `HEAD` (or apply the 7 code/asset patches from `dist/release/patches/`):

```bash
# 1. Apply patches cleanly on top of upstream master (bc4928a)
git checkout -b feat/endings-gallery master
git am /path/to/patches/*.patch
# (Or apply the binary unified diff: git apply --binary feat-endings-gallery.diff)

# 2. Regenerate all derived artifacts from source
python3 tools/shape_story.py \
  && python3 tools/build_scene.py \
  && python3 tools/process_assets.py --bake \
  && python3 tools/build_icons.py \
  && python3 tools/make_replays.py

# 3. Rebuild WebAssembly bundle (requires wasm32-unknown-unknown + wasm-bindgen-cli 0.2.130)
mp build web --release --out dist/web --json

# 4. Run the complete verification suite
python3 tools/shape_story.py --verify-only
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo check --workspace
mp capabilities --json
mp validate . --json
mp map . --json
mp check . --json
mp sim . --ticks 600 --seed 42 --json
mp snap --scene main.scene.json --json --out frame.png && rm -f frame.png
```

---

## 9. Known Gaps and Risks

Stated explicitly with zero smoothing over:

1. **Android Release Signing:** No production release keystore (`android/keystore.properties` or `MP_KEYSTORE_*`) exists in the repository. All `v0.2.0` APKs and the AAB were built with `--allow-debug-signing` (`CN=Android Debug`). Before uploading to Google Play or distributing production Android builds, sign with the upstream release keystore.
2. **Android 5 MB Base `size_gate`:** `mp build android` exits with code `4` on MindPalace's `< 5,000,000` B base-template `size_gate` (`v0.2.0` `arm64-v8a` APK is `8,598,742` B). This is inherited from upstream `v0.1.0` (`7.76 MB`), largely because `android/app/build.gradle.kts` (`syncGameAssets`) packages raw `.jpg` files alongside baked atlases. Resolving it requires editing `android/app/build.gradle.kts` (intentionally left untouched here).
3. **Android 12 (API 31) `GameActivity` Hardware/Gesture Back Button:** On the live `RMX2163` test phone, neither `adb shell input keyevent 4` nor synthetic edge-swipe gestures reached `MainActivity.onBackPressed()` / `GamePlugin::on_back_press`. Inspection showed `mp_android/src/android.rs` only handles `InputEvent::MotionEvent` in `input_events_iter()`. All screens dismiss cleanly via on-screen `إغلاق`/`رجوع` buttons, and Desktop `Escape` + `core` unit tests verify `handle_back_press`, but Android system Back requires an upstream MindPalace engine fix.
4. **Hardware & Platform Verification Boundaries:**
   - **Android `v0.2.0` APK:** Live phone testing on `RMX2163` ran on commit `dd2a2bc` (immediately prior to `1e2632a`, which added the icon pack, version bump, and README). The `v0.2.0` APK was verified by build, `16kb`, `zipalign`, `apksigner`, and resource inspection, but was not re-installed on the phone after `1e2632a`.
   - **Linux `v0.2.0` AppImage:** Live KDE Wayland window launch (`spectacle`) was verified on `51427b4`; the `v0.2.0` AppImage passed headless `snap` from `/tmp` (`ui.problem_count: 0`). End-to-end 21-day manual clicking inside the Wayland window was not automated due to lack of a Wayland input injector.
   - **Windows Desktop:** `GetTimeZoneInformation` FFI in `host/src/main.rs` and Windows `.exe`/NSIS packaging were not compiled or executed on this Linux machine (only Unix/Android/WASM targets were compiled here).
   - **Physical Browser Audio Autoplay:** Headless Chromium verified rendering, navigation, and `localStorage` persistence; physical browser WebAudio autoplay gating was not tested interactively.
5. **Local `dist/release/` Snapshot Discrepancies:**
   - Local gitignored `dist/release/feat-endings-gallery.diff` and `dist/release/patches/0001..0007` snapshot `master..dd2a2bc` (before commit `1e2632a` and before this `WORKLOG.md`).
   - Local gitignored `dist/release/screenshots/font_scales/menu_115.png` predates commit `76096cf` (`menu_85.png`, `menu_100.png`, and `menu_130.png` were recaptured after `«القصة»`).
6. **Pre-Existing Untracked Workspace Files:** `ENDINGS_GALLERY_PLAN.md` and `Text File.txt` existed untracked at the workspace root prior to our commits and were intentionally left untracked and excluded from git history.
7. **Decisions Left for the Upstream Developer:**
   - **Branding & Scope:** Whether to merge all commits (including `1e2632a`'s `HCG-XII Edition` README and icon pack) or cherry-pick only the gameplay/UI/clock/Android-fix commits (`ffb43d8..dd2a2bc`).
   - **`dist/web/` Git Tracking:** Whether to continue tracking `dist/web/` in git (matching upstream `5411ab5`, which adds ~50 MB to patch diffs) or build it strictly in CI/releases.
   - **MSDF Timezone Suffixes:** Whether to keep timestamps as clean `YYYY.MM.DD، HH:MM` (zero atlas rebake) or add `-`, `+`, and `UTC` glyphs to `tools/chars_used.txt` and rebake the MSDF atlas to show explicit `+02:00` / `UTC` badges.
   - **Records Without Offset (`reached_tz_offset_min: None`):** Currently rendered explicitly as UTC (`offset = 0`); upstream can switch that branch in `core/src/runtime.rs` to show in-game journey day/chapter if preferred.