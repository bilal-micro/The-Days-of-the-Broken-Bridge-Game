# Logic Prompt Plan — Wire All 48 Portraits (`nervous`/`happy` + Scene Outfits) & 6 Ending Covers

## (a) Goal & UI Context
All art assets are **100% generated, visually inspected, and staged** on disk for *Days of the Broken Bridge* (`أيام الجسر المقطوع`). This plan wires:
1. **16 new emotion portraits** (`assets/raw/portraits_extra/*_{nervous,happy}.png`) for all 8 characters (`طبيعي`=0, `غاضب`=1, `حزين`=2, `متوتر`=3, `سعيد`=4).
2. **8 scene-outfit neutral variants** (`assets/raw/portraits_extra/{yusuf_rain,yusuf_night,yusuf_fire,kamal_rain,mansour_rain,rustum_rain,salem_rain,hassan_night}_neutral.png`).
3. **6 unique 9:16 ending cover illustrations** (`assets/raw/endings/ending_01.jpg` – `ending_06.jpg`).

> Note: Previously drafted `content` (`راضي`) was replaced per user direction with the exact 5-emotion set: `neutral` (`طبيعي`), `intense` (`غاضب`), `troubled` (`حزين`), `nervous` (`متوتر`), `happy` (`سعيد`).

## (b) Exact Asset Inventory Already on Disk
- **`assets/raw/backgrounds/` (10 files):** Already processed & baked into `assets/atlases/backgrounds.atlas.{json,rgba}`.
- **`assets/raw/portraits/` (24 files):** Already processed (`128×128 BOX → 256×256 RGBA`, zero holes/islands/semi-transparent pixels) & baked into `assets/atlases/portraits.atlas.{json,rgba}` (`neutral`, `intense`, `troubled` × 8).
- **`assets/raw/portraits_extra/` (24 files, all `1024×1024` RGB PNG on matching flat sage-green backgrounds):**
  - `nervous` (8): `amina_nervous.png`, `hassan_nervous.png`, `kamal_nervous.png`, `mansour_nervous.png`, `rustum_nervous.png`, `salem_nervous.png`, `tariq_nervous.png`, `yusuf_nervous.png`
  - `happy` (8): `amina_happy.png`, `hassan_happy.png`, `kamal_happy.png`, `mansour_happy.png`, `rustum_happy.png`, `salem_happy.png`, `tariq_happy.png`, `yusuf_happy.png`
  - Scene outfits (8): `yusuf_rain_neutral.png`, `yusuf_night_neutral.png`, `yusuf_fire_neutral.png`, `kamal_rain_neutral.png`, `mansour_rain_neutral.png`, `rustum_rain_neutral.png`, `salem_rain_neutral.png`, `hassan_night_neutral.png`
- **`assets/raw/endings/` (6 files, 9:16 portrait JPEG):**
  - `ending_01.jpg` (*رؤوف علوان الجديد*)
  - `ending_02.jpg` (*عباس في البرج العاجي*)
  - `ending_03.jpg` (*الطلقة الطائشة*)
  - `ending_04.jpg` (*المحطة القادمة*)
  - `ending_05.jpg` (*الدَّين المؤجَّل*)
  - `ending_06.jpg` (*الميزان المستقيم*)

## (c) Exact Technical Requirements

### 1. Expression Enum Extension (`tools/shape_story.py` & `data/story_source.json`)
- Extend `expr_ids` and `expr_ids_ep` in `tools/shape_story.py`:
  ```python
  expr_ids = {"neutral": 0, "intense": 1, "troubled": 2, "nervous": 3, "happy": 4}
  ```
- Keep backward compatibility with existing `0/1/2` values; regenerate `core/src/generated/story_shaped.rs` via `python3 tools/shape_story.py`.
- Audit/tag beats in `data/story_source.json` where `"expr": "nervous"` or `"expr": "happy"` fits naturally (and verify zero invalid expressions).

### 2. Asset Pipeline & Atlas Packing (`tools/process_assets.py` & `tools/check_portraits.py`)
- Move (or ingest directly from) the 24 PNGs in `assets/raw/portraits_extra/` into `assets/raw/portraits/` (and remove empty `portraits_extra/` once merged).
- Replace the hardcoded `if len(portraits) != 24:` check in `tools/process_assets.py` with validation that:
  - All 8 characters have their 5 base expressions (`neutral`, `intense`, `troubled`, `nervous`, `happy` = **40** sprites).
  - Optional `<char>_<outfit>_<expr>.png` variants (**8** sprites currently, total **48**) are processed identically via border-seeded flood-fill (`128×128 BOX → 256×256 RGBA`, hole fill, bottom-span seal, stray island cleanup).
- Increase `portraits` atlas `--max-size` from `"1536"` to `"2048"` (or split into `portraits` + `portraits_outfits` if needed so occupancy stays valid with `0` OOB/duplicate rects).
- Add processing for `assets/raw/endings/ending_01..06.jpg` onto the same `180×400 BOX → 360×800 RGB` grid (`assets/processed/endings/ending_01..06.png`) and bake them into either:
  - a dedicated `assets/atlases/endings.atlas.{json,rgba}` (`--max-size 2048`), OR
  - the `backgrounds` atlas (verify atlas size budget: 10 bgs + 6 endings = 16 × `360×800` fits cleanly inside `2048×2048`? Calculate first: `16 * 360 * 800 = 4.6M px` > `4.19M px`, so a **dedicated `endings.atlas`** is required!).
- Update `tools/check_portraits.py` to validate all 48 processed portraits (`0` holes, `0` stray islands, `0` semi-transparent fringe pixels, uniform dimensions per character).

### 3. Scene-Aware Outfit Resolution (`core/src/world.rs` / `core/src/ui.rs`)
- Map active scene background (`bg_*`) to an optional outfit tag:
  - `bg_station_rain` → `"rain"` (`yusuf`, `kamal`, `mansour`, `rustum`, `salem`)
  - `bg_canal_night` → `"night"` (`yusuf`, `hassan`)
  - `bg_fire_archive` → `"fire"` (`yusuf`)
  - all other backgrounds → `""` (default outfit)
- Deterministic frame fallback for `(portrait, outfit, expr)`:
  1. Prefer `<portrait>_<outfit>_<expr>` if present in the atlas.
  2. For neutral or when only neutral outfit exists, prefer `<portrait>_<outfit>_neutral` **only if `expr == 0`** (or keep expression priority `<portrait>_<expr>` when `expr != 0` so dramatic emotions are never lost!).
  3. Fall back to `<portrait>_<expr>` (default outfit).
- Optional polish: apply subtle per-scene ambient portrait tint (`bg_station_rain` cool slate, `bg_canal_night` deep indigo, `bg_fire_archive` warm amber, `bg_water_tower` golden peach).

### 4. Ending Cover Wiring (`tools/build_scene.py`, `core/src/world.rs`, `core/src/ui.rs`)
- Wire `assets/atlases/endings.atlas.json` into the scene (`tools/build_scene.py` + `core/src/world.rs`).
- Display the matching `ending_01..06` cover illustration:
  1. On the **Ending screen / epilogue backdrop** (replacing the reused `bg_*` background once the ending is reached).
  2. In the **Endings Gallery modal** for unlocked endings (keep locked endings masked/darkened as `؟؟؟`).
- Note: also fix the 2 pre-existing unrelated unit test mismatches if still present (`font_scale_controls_clamp_persist_and_scale_dialogue_text` and `footer_copy_and_click_opens_about_and_returns_to_title_without_starting_game`), or leave untouched if intentional.

## (d) Acceptance Criteria
1. All 48 portraits (`40` emotions + `8` outfits) are processed into `assets/processed/portraits/` and pass `python3 tools/check_portraits.py` (`0` holes, `0` islands, `0` semi-transparent fringe, uniform sizes).
2. All 6 ending covers are processed into `assets/processed/endings/` and baked into `assets/atlases/endings.atlas.{json,rgba}` (`0` duplicate/OOB rects).
3. `python3 tools/shape_story.py && python3 tools/build_scene.py && python3 tools/process_assets.py --bake && python3 tools/check_portraits.py` all exit `0`.
4. `mp validate . --json`, `mp check . --no-audio --json`, and unit tests covering `expr` 3 (`nervous`), `expr` 4 (`happy`), outfit fallback, and ending cover selection pass.
5. `mp build web --release --out dist/web --json` succeeds and `assets/CREDITS.md` + `docs/context/04_audio_and_assets.md` document the updated 48 portraits + 6 ending covers.

## Ready-to-Use Logic Chat Prompt
```text
Wire all newly generated art assets in Days of the Broken Bridge following `Plans/UI/2026-12-31_19_26_LOGIC_PROMPT_PLAN.md`:

Assets already on disk:
- `assets/raw/portraits/` (24 base emotions: neutral/intense/troubled x 8)
- `assets/raw/portraits_extra/` (24 PNGs: 8x `*_nervous.png`, 8x `*_happy.png`, and 8x scene outfits: `yusuf_{rain,night,fire}_neutral.png`, `{kamal,mansour,rustum,salem}_rain_neutral.png`, `hassan_night_neutral.png`)
- `assets/raw/endings/` (6 ending covers: `ending_01.jpg` .. `ending_06.jpg`)

Tasks:
1. Move/merge the 24 PNGs from `assets/raw/portraits_extra/` into `assets/raw/portraits/`.
2. Update `tools/shape_story.py` (`expr_ids` / `expr_ids_ep`) to: `{"neutral": 0, "intense": 1, "troubled": 2, "nervous": 3, "happy": 4}` and regenerate `core/src/generated/story_shaped.rs`. Tag suitable story beats in `data/story_source.json` with `nervous`/`happy` where appropriate.
3. Update `tools/process_assets.py`:
   - Accept all 48 portraits (40 required base emotions + optional `<char>_<outfit>_<expr>.png` variants) and raise `portraits` atlas `--max-size` to `2048`.
   - Process `assets/raw/endings/ending_01..06.jpg` (`180x400 BOX -> 360x800 RGB`) into `assets/processed/endings/` and bake a dedicated `assets/atlases/endings.atlas.{json,rgba}` (`--max-size 2048`, since 10 bgs + 6 endings exceeds a single 2048x2048 sheet).
4. Wire scene-aware outfit lookup in `core/src/world.rs` / `core/src/ui.rs` (`bg_station_rain` -> `rain`, `bg_canal_night` -> `night`, `bg_fire_archive` -> `fire`), preserving expressions when `expr != 0` (`<char>_<outfit>_<expr>` -> `<char>_<expr>`), plus unit tests.
5. Wire `endings.atlas.json` into `tools/build_scene.py`, the ending/epilogue backdrop, and unlocked Endings Gallery cards (keeping locked endings masked).
6. Update `assets/CREDITS.md` and `docs/context/04_audio_and_assets.md`, then run:
   `python3 tools/shape_story.py && python3 tools/build_scene.py && python3 tools/process_assets.py --bake && python3 tools/check_portraits.py && mp validate . --json && mp check . --no-audio --json`
   and rebuild `dist/web/` with `mp build web --release --out dist/web --json`.
```
