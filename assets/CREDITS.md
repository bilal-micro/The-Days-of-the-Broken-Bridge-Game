# Asset Credits & Licenses

All assets in this project are stored locally in the repository (zero runtime external
URLs) and processed deterministically by `tools/process_assets.py` onto exact integer
pixel grids (`64×64 → 256×256` RGBA for portraits, `180×400 → 360×800` RGB for
backgrounds) with `Image.NEAREST` upscaling.

## Character Portraits (24 files: 8 characters × 3 expressions)

- **Style:** Bespoke 16-bit Stardew Valley-style square dialogue busts (1960s rural Egypt).
- **Generation:** Created specifically for *Days of the Broken Bridge* (`assets/raw/portraits/*`),
  replacing all prior third-party Broadside 2037 sprites.

## Atmospheric Backgrounds (10 files)

- **`bg_clinic`:** Bespoke 16-bit Stardew Valley-style pixel art created specifically for
  *Days of the Broken Bridge* (`assets/raw/backgrounds/bg_clinic.jpg`).
- **Remaining 9 backgrounds (`bg_station_rain`, `bg_audit_office`, `bg_mail_room`,
  `bg_water_tower`, `bg_courtyard`, `bg_director_office`, `bg_locomotive_shed`,
  `bg_canal_night`, `bg_fire_archive`):** Base plates derived from *Horror Interior
  Backgrounds Free CC0* by The Outlander (CC0 1.0 Universal), heavily regraded and
  pixel-gridded into cozy 1960s Warm Rural Egypt Stardew Valley palettes with per-scene
  atmospheric lighting in `tools/process_assets.py` (ready for drop-in replacement once
  bespoke plates are added to `NATIVE_STARDEW_BGS`).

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
