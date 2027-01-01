# Logic Prompt Plan — Add `nervous` (`متوتر`) & `content` (`راضي`) Expressions + Scene Outfit Resolution

## (a) Goal & UI Context
Extend *Days of the Broken Bridge* to support two new character portrait emotions (`nervous` / `متوتر`, `content` / `راضي`) and scene-aware outfit variants (e.g., `rain`, `night`, `fire`), paired with the visual asset handoff in `Plans/UI/2026-12-31_19_26_CREATIVE_PROMPT_PLAN.md`.

## (b) Exact Technical Requirements

### 1. Expression Enum Extension (`tools/shape_story.py` & `data/story_source.json`)
- Extend `expr_ids` and `expr_ids_ep` in `tools/shape_story.py`:
  ```python
  expr_ids = {"neutral": 0, "intense": 1, "troubled": 2, "nervous": 3, "content": 4}
  ```
- Keep backward compatibility with existing `0/1/2` values; regenerate `core/src/generated/story_shaped.rs` via `python3 tools/shape_story.py`.
- Optionally tag appropriate beats in `data/story_source.json` with `"expr": "nervous"` or `"expr": "content"`.

### 2. Asset Pipeline Scaling (`tools/process_assets.py`)
- Replace the hardcoded `if len(portraits) != 24:` check with validation that all 8 characters have at least their 5 base expressions (`neutral`, `intense`, `troubled`, `nervous`, `content`).
- Increase `portraits` atlas `--max-size` from `"1536"` to `"2048"` (or pack outfits into a separate `portraits_outfits` atlas if total sprites exceed 48) so `mp bake atlas` never overflows.

### 3. Scene-Aware Outfit Resolution (`core/src/world.rs` / `core/src/ui.rs`)
- Map active scene background (`bg_*`) to an optional outfit tag:
  - `bg_station_rain` → `"rain"`
  - `bg_canal_night` → `"night"`
  - `bg_fire_archive` → `"fire"`
  - all other backgrounds → `""` (default outfit)
- When resolving portrait frame name for `(portrait, outfit, expr)`:
  1. Prefer `<portrait>_<outfit>_<expr>` if present in the atlas.
  2. Fall back to `<portrait>_<outfit>_neutral` if only neutral exists for that outfit.
  3. Fall back to `<portrait>_<expr>` (default outfit).
- Optional immediate polish (works even before outfit sprites are generated): apply a subtle per-scene portrait color tint matching ambient lighting (cool slate in `bg_station_rain`, deep indigo in `bg_canal_night`, warm amber in `bg_fire_archive`, golden peach in `bg_water_tower`).

## (c) Acceptance Criteria
1. `python3 tools/shape_story.py && python3 tools/process_assets.py --bake && python3 tools/check_portraits.py` all exit `0`.
2. `mp validate . --json` and `mp check . --no-audio --json` pass (including updated unit tests covering `expr` 3 & 4 and outfit fallback logic).
3. Dialogue scenes in `bg_station_rain`, `bg_canal_night`, and `bg_fire_archive` display the matching outfit sprite when present and seamlessly fall back to the default portrait otherwise.

## Ready-to-Use Logic Chat Prompt
```text
Extend Days of the Broken Bridge to support two new portrait emotions (`nervous` = 3, `content` = 4) and scene-aware outfit variants (`rain` for `bg_station_rain`, `night` for `bg_canal_night`, `fire` for `bg_fire_archive`), following `Plans/UI/2026-12-31_19_26_LOGIC_PROMPT_PLAN.md`:
1. Update `expr_ids` / `expr_ids_ep` in `tools/shape_story.py` to include `nervous: 3` and `content: 4`, and re-run `python3 tools/shape_story.py`.
2. Update `tools/process_assets.py` so it supports >24 portraits (and optional `<char>_<outfit>_<expr>.png` files) and bumps the `portraits` atlas `--max-size` to `2048`.
3. Add deterministic outfit-frame resolution with fallback (`<char>_<outfit>_<expr>` -> `<char>_<expr>`) in `core/src/world.rs` / `core/src/ui.rs`, plus unit tests.
4. Keep `python3 tools/check_portraits.py`, `mp validate . --json`, and `cargo test` green.
```
