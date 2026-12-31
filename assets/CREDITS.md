# Asset Credits & Licenses

All assets in this project are stored locally in the repository (zero runtime external
URLs) and processed deterministically by `tools/process_assets.py` onto exact integer
pixel grids (`128×128 → 256×256` RGBA for portraits, `180×400 → 360×800` RGB for
backgrounds) with `Image.NEAREST` upscaling.

## Character Portraits (24 files: 8 characters × 3 expressions)

- **Style:** Bespoke 16-bit Stardew Valley-style square dialogue busts (1960s rural Egypt).
- **Generation:** Created specifically for *Days of the Broken Bridge* (`assets/raw/portraits/*`),
  replacing all prior third-party Broadside 2037 sprites.

## Atmospheric Backgrounds (10 files)

- **Style:** Bespoke 16-bit Stardew Valley-style pixel art (1960s rural Upper Egypt).
- **Generation:** All 10 backgrounds (`bg_audit_office`, `bg_canal_night`, `bg_clinic`,
  `bg_courtyard`, `bg_director_office`, `bg_fire_archive`, `bg_locomotive_shed`,
  `bg_mail_room`, `bg_station_rain`, `bg_water_tower`) were created specifically for
  *Days of the Broken Bridge* (`assets/raw/backgrounds/*.jpg`) and listed in
  `NATIVE_STARDEW_BGS` in `tools/process_assets.py`, replacing all prior CC0 *Horror
  Interior Backgrounds* base plates.

## Font

- **Font:** Noto Naskh Arabic (static Regular), subset to the exact shaped glyph set used by
  the game by `tools/shape_story.py`.
- **Author:** Google / The Noto Project Authors
- **License:** SIL Open Font License 1.1 (OFL-1.1).

## Procedural Audio

- All background music (3 soft crossfaded contemplative moods: Calm, Tension, Climax) and
  the single subtle dialogue typing blip are synthesized at runtime via MindPalace's
  zero-allocation `mp_audio` synth (`core/src/audio.rs`). No character voices, TTS, or
  third-party audio clips are used.
