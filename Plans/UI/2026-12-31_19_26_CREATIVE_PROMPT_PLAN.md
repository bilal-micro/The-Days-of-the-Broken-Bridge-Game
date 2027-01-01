# Creative Handoff Plan — Extra Emotions (`متوتر` / `راضي`) + Scene Outfits + 7 Remaining Portraits

## (a) Goal, Brand DNA & UI Context
- **Project:** *Days of the Broken Bridge* (`أيام الجسر المقطوع`) — 1080×2400 vertical portrait Arabic visual novel set in Autumn 1966 rural Upper Egypt.
- **Art Style Anchor:** Match each character's existing crisp `1024×1024` `*_neutral.png` in `assets/raw/portraits/`.
- **Strict Technical Rules:**
  - Exact `1:1` square (`1024×1024` RGB PNG) on a **flat solid light sage-green background** (matching `*_neutral.png`) so `tools/process_assets.py`'s top/left/right border-seeded flood-fill cleanly strips the background with zero interior holes.
  - Zero text, zero numbers, zero UI frames, zero drop shadows on the background.
  - After saving to `assets/raw/portraits/`, run `python3 tools/process_assets.py --bake && python3 tools/check_portraits.py`.
  - Note: Once portrait count exceeds 24, raise `portraits` atlas `--max-size` from `1536` to `2048` in `tools/process_assets.py`.

## (b) Visual Asset Contract Table

### Part 1 — 7 Remaining Crushed `256×256` Portraits (Priority 1)
| Asset ID | UI Drop-In Path | Reference Anchor | Expression |
| :--- | :--- | :--- | :--- |
| `hassan_intense` | `assets/raw/portraits/hassan_intense.png` | `hassan_neutral.png` | Stern/intense, furrowed white brows, piercing gaze, firm mouth |
| `mansour_troubled` | `assets/raw/portraits/mansour_troubled.png` | `mansour_neutral.png` | Worried/anxious, lifted inner brows, shadowed eyes, tense downturned mouth |
| `rustum_intense` | `assets/raw/portraits/rustum_intense.png` | `rustum_neutral.png` | Angry/intense, heavy lowered brows, scowl, firm downturned mouth |
| `rustum_troubled` | `assets/raw/portraits/rustum_troubled.png` | `rustum_neutral.png` | Weary/guilty, lifted inner brows, downcast eyes, somber mouth |
| `salem_intense` | `assets/raw/portraits/salem_intense.png` | `salem_neutral.png` | Serious/determined, sharp furrowed brows, unwavering eyes, flat firm mouth |
| `tariq_intense` | `assets/raw/portraits/tariq_intense.png` | `tariq_neutral.png` | Determined/gritty (replaces mottled eaten-shirt raw copy) |
| `tariq_troubled` | `assets/raw/portraits/tariq_troubled.png` | `tariq_neutral.png` | Nervous/distressed (replaces mottled eaten-shirt raw copy) |

### Part 2 — Exact 5-Expression Set per Character (`طبيعي`, `غاضب`, `حزين`, `متوتر`, `سعيد`)
- **طبيعي (`_neutral`):** Already 8/8 crisp `1024×1024`.
- **غاضب (`_intense`):** Have 4/8 (`amina`, `kamal`, `mansour`, `yusuf`); **need 4** (`hassan`, `rustum`, `salem`, `tariq`).
- **حزين (`_troubled`):** Have 5/8 (`amina`, `hassan`, `kamal`, `salem`, `yusuf`); **need 3** (`mansour`, `rustum`, `tariq`).
- **متوتر (`_nervous`):** **Need all 8** (`amina`, `hassan`, `kamal`, `mansour`, `rustum`, `salem`, `tariq`, `yusuf`).
- **سعيد (`_happy`):** **Need all 8** (`amina`, `hassan`, `kamal`, `mansour`, `rustum`, `salem`, `tariq`, `yusuf`).

| Character | `nervous` (`متوتر`) | `happy` (`سعيد`) | Visual Cue Summary |
| :--- | :--- | :--- | :--- |
| `amina` | `assets/raw/portraits/amina_nervous.png` | `assets/raw/portraits/amina_happy.png` | `nervous`: wide darting eyes, raised tense brows, tight uneasy mouth. `happy`: bright warm smile, relaxed brows, joyful calm eyes. |
| `hassan` | `assets/raw/portraits/hassan_nervous.png` | `assets/raw/portraits/hassan_happy.png` | `nervous`: uneasy side-glance, tense raised inner brows, tight lips in beard. `happy`: warm joyful smile, crinkled eye corners, lifted brows. |
| `kamal` | `assets/raw/portraits/kamal_nervous.png` | `assets/raw/portraits/kamal_happy.png` | `nervous`: slightly widened eyes behind glasses, pinched anxious brows, tight mouth. `happy`: bright friendly smile, softened brows behind glasses. |
| `mansour` | `assets/raw/portraits/mansour_nervous.png` | `assets/raw/portraits/mansour_happy.png` | `nervous`: guarded side-glance, taut furrowed brow, compressed lips. `happy`: warm genuine smile, relaxed brow. |
| `rustum` | `assets/raw/portraits/rustum_nervous.png` | `assets/raw/portraits/rustum_happy.png` | `nervous`: shifting wary eyes, tense brows, stiff jaw. `happy`: hearty rare warm smile, relaxed brows. |
| `salem` | `assets/raw/portraits/salem_nervous.png` | `assets/raw/portraits/salem_happy.png` | `nervous`: tense wide eyes, drawn-up brows, uneasy tight lips. `happy`: broad honest warm smile, crinkled eyes. |
| `tariq` | `assets/raw/portraits/tariq_nervous.png` | `assets/raw/portraits/tariq_happy.png` | `nervous`: startled wide eyes, high arched inner brows, small grimace. `happy`: bright cheerful smile, sparkling relaxed eyes. |
| `yusuf` | `assets/raw/portraits/yusuf_nervous.png` | `assets/raw/portraits/yusuf_happy.png` | `nervous`: alert darting eyes, pinched brows, tense flat mouth. `happy`: warm genuine smile, relaxed happy gaze. |

### Part 3 — Scene-Matched Outfit Variants (Grounded in `data/story_source.json`)
Only the `(character, bg)` pairs that **actually occur** in the story need outfit variants:

| Character | Scene Background(s) | Outfit Tag | Drop-In Filename Pattern | Outfit Description |
| :--- | :--- | :--- | :--- | :--- |
| `yusuf` | `bg_station_rain` | `rain` | `yusuf_rain_<expr>.png` | Dark damp wool trench coat / raised collar + light rain droplets on shoulders over his shirt |
| `yusuf` | `bg_canal_night` | `night` | `yusuf_night_<expr>.png` | Heavy wool overcoat + dark patterned Egyptian scarf wrapped at neck (cool moonlit tone) |
| `yusuf` | `bg_fire_archive` | `fire` | `yusuf_fire_<expr>.png` | Jacket collar darkened with soot/ash dust, warm amber firelight rim highlights |
| `kamal` | `bg_station_rain` | `rain` | `kamal_rain_<expr>.png` | Dark waterproof raincoat over his collared shirt (instead of clinic lab coat) |
| `mansour` | `bg_station_rain` | `rain` | `mansour_rain_<expr>.png` | Heavy wool overcoat over his brown suit & maroon tie, damp shoulders |
| `rustum` | `bg_station_rain` | `rain` | `rustum_rain_<expr>.png` | Dark weathered rain overcoat over his tan jacket |
| `salem` | `bg_station_rain` | `rain` | `salem_rain_<expr>.png` | Heavy oilskin rain jacket over his khaki shirt/overalls |
| `hassan` | `bg_canal_night` | `night` | `hassan_night_<expr>.png` | Heavy dark wool cloak/shawl draped over his shoulders & brown robe |

*(Note: `amina` only appears in `bg_clinic`, and `tariq` only appears in `bg_mail_room` — their default outfits already match their scenes!)*

### Part 4 — 6 Unique Ending Cover Illustrations (`ending_01` – `ending_06`)
Style: 9:16 vertical portrait 16-bit Stardew Valley-style pixel art matching `bg_clinic.jpg` & the 9 bespoke backgrounds. Strictly zero text, zero numbers, zero UI borders.

| Asset ID | Drop-In Path | Arabic Title | Cover Scene Brief |
| :--- | :--- | :--- | :--- |
| `ending_01` | `assets/raw/endings/ending_01.png` | رؤوف علوان الجديد | Spacious dark-wood Cairo office at dusk; sleek desk with blank brass plaque, leather chair, tall window overlooking rainy dark city lights; faint cold reflection/silhouette of a stern man in the window glass (`yusuf` becoming `rustum`). |
| `ending_02` | `assets/raw/endings/ending_02.png` | عباس في البرج العاجي | Cold blue-grey dawn on the empty railway tracks; lone shadowed figure in overcoat standing between steel rails surrounded by swirling torn blank envelopes & scattered letters in the mist; dim lonely station lantern behind. |
| `ending_03` | `assets/raw/endings/ending_03.png` | الطلقة الطائشة | Dramatic smoky night outside the burning locomotive shed; fallen broken wooden crates, smoldering embers, cracked glass lantern lying beside spilled blank ledger pages on wet soot-stained brick floor, deep crimson-orange firelight against dark shadows. |
| `ending_04` | `assets/raw/endings/ending_04.png` | المحطة القادمة | Quiet melancholy seaside room/balcony in Alexandria at twilight overlooking a dark blue Mediterranean horizon; lone small wooden desk with a stopped brass pocket watch and a packed worn leather suitcase beside the open window. |
| `ending_05` | `assets/raw/endings/ending_05.png` | الدَّين المؤجَّل | Hushed misty morning at the edge of the repaired stone canal bridge; a neatly folded gray wool overcoat and a closed leather notebook resting silently on the stone parapet, calm pale-blue water and rising morning fog beneath. |
| `ending_06` | `assets/raw/endings/ending_06.png` | الميزان المستقيم | Warm golden-orange sunset beneath the sandstone railway water tower; two silhouettes/figures peacefully sharing tea on the stone terrace, a gleaming repaired brass pocket watch catching the last golden sunbeam, soft peaceful horizon over date palms. |

**Current Asset Status (as of 2027-01-01 15:02):**
- **Part 1 (Base 24 portraits):** ✅ 24/24 complete, baked & verified (`0` holes, `0` islands, `0` semi-transparent pixels).
- **Part 2 (`nervous` + `happy` extras):** ✅ 16/16 complete & staged in `assets/raw/portraits_extra/` (40/40 total emotions done!).
- **Part 3 (Scene outfits):** 2/8 complete (`yusuf_night_neutral`, `yusuf_fire_neutral`); 6 remaining (`yusuf_rain_neutral`, `{kamal,mansour,rustum,salem}_rain_neutral`, `hassan_night_neutral`).
- **Part 4 (Main 6 ending covers):** 4/6 complete (`ending_01`, `ending_02`, `ending_04`, `ending_06`); 2 remaining (`ending_03`, `ending_05`).

## (c) Acceptance Criteria
1. All images are `1024×1024` RGB PNG on a flat solid sage-green background matching `*_neutral.png`.
2. Zero text, zero numbers, zero UI frames, zero cropped heads.
3. Passing `python3 tools/check_portraits.py` after `python3 tools/process_assets.py --bake`: `0` holes, `0` stray islands, `0` semi-transparent fringe pixels, uniform dimensions per character.

## Ready-to-Use Creative Chat Prompt
```text
Generate the following 1:1 square (1024x1024) 16-bit Stardew Valley-style pixel-art portrait edits for "Days of the Broken Bridge" (1960s rural Egypt), keeping each character's face, hair, framing, pixel density, warm dark-brown outlines, and flat solid light sage-green background 100% identical to their existing `assets/raw/portraits/<char>_neutral.png`:

1. Finish the 7 missing/crushed emotions (save as `assets/raw/portraits/<id>.png`):
   - hassan_intense, mansour_troubled, rustum_intense, rustum_troubled, salem_intense, tariq_intense, tariq_troubled
2. Generate 16 new emotions (`nervous` = متوتر, `content` = راضي) for all 8 characters (amina, hassan, kamal, mansour, rustum, salem, tariq, yusuf):
   - `<char>_nervous.png`: tense/anxious eyes, lifted pinched brows, tight uneasy mouth.
   - `<char>_content.png`: calm relaxed brows, warm gentle smile, satisfied eyes.
3. Generate key scene outfit variants (starting with `neutral`, then expressions as needed):
   - yusuf_rain_neutral.png (dark damp trench coat, raised collar, light rain drops on shoulders)
   - yusuf_night_neutral.png (heavy overcoat + dark wool scarf at neck)
   - yusuf_fire_neutral.png (soot-dusted jacket collar, warm amber firelight rim)
   - kamal_rain_neutral.png (dark raincoat over shirt instead of white lab coat)
   - mansour_rain_neutral.png (heavy wool overcoat over brown suit)
   - rustum_rain_neutral.png (dark weathered raincoat over tan jacket)
   - salem_rain_neutral.png (heavy oilskin rain jacket over overalls)
   - hassan_night_neutral.png (dark wool shawl/cloak draped over shoulders)

After saving all PNGs into `assets/raw/portraits/`, run:
`python3 tools/process_assets.py --bake && python3 tools/check_portraits.py`
```
