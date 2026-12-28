# Days of the Broken Bridge

MindPalace: deterministic 60 Hz, strict JSON scenes.

## Hard rules

- Call `mp capabilities --json` first for CLI. Luau `mp.*`: rust-api.md.
- Rust: `mp_runtime::prelude::*`; never edit `android/` or engine sources.
- Loop: `mp map --json` → `mp check --json` → `mp sim --json` → `mp snap --json`.
- Read snap `ui` diagnostics first; no wall clock/OS entropy.

## Commands

- `mp capabilities --json` / `mp help search "<phrase>" --json`
- Pipeline: `python3 tools/shape_story.py && python3 tools/build_scene.py && python3 tools/process_assets.py --bake && python3 tools/make_replays.py`
- `mp validate|map|check <dir> --json`
- `mp sim <dir> --ticks 600 --seed 42 [--expect <hash>] --json`
- `mp scene set|patch <file> ... --expect-rev <r> --dry-run --json` / `undo`
- `mp doctor <dir> --api-diff --json`
- `mp snap --scene main.scene.json --json --out frame.png`
- `mp build android --release --apk --aab --json`

Tasks: `.agents/skills/mindpalace/SKILL.md`.
Snapshot schema: https://mindpalace.dev/schemas/v1/snapshot.json
