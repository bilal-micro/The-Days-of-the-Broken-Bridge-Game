# Creative Handoff Plan — 9 Bespoke 16-Bit Pixel-Art Backgrounds (*Days of the Broken Bridge*)

## (a) Goal, Brand DNA & UI Context
- **Project:** *Days of the Broken Bridge* (`أيام الجسر المقطوع`) — MindPalace 1080×2400 vertical portrait Arabic visual novel set in Autumn 1966 rural Upper Egypt (Wadi El-Malh Railway Station).
- **Goal:** Replace the remaining 9 CC0 Horror Interior base-plate backgrounds in `assets/raw/backgrounds/` with bespoke 16-bit Stardew Valley-style pixel art matching the existing bespoke anchor `assets/raw/backgrounds/bg_clinic.jpg`.
- **Style Anchor:** `assets/raw/backgrounds/bg_clinic.jpg` — warm 16-bit Stardew Valley-style pixel art, crisp dark-brown hand-pixeled outlines, cozy warm 1960s rural Egyptian plaster/wood/terracotta/brass palette, slight top-down three-quarter interior/environment perspective, zero photorealism, zero blur, zero text/letters/UI/characters.
- **Framing & Safe Zones (1080×2400 Canvas):**
  - **Upper 55%:** Primary architectural & storytelling focal area (always visible above the parchment dialogue card).
  - **Lower 45%:** Calm, grounded floor / platform / tracks / water / courtyard pavers (sits behind the dialogue card `y=1040..1580` and choice buttons `y=1600..2260`).
- **Directionality:** RTL Arabic UI overlay; backgrounds must contain **zero text, zero signs with letters, and zero human characters**.

## (b) Exact Visual Asset Contract Table

| Asset ID | UI Drop-In Path (Frontend / Game) | Creative Export Staging Path | Story Location(s) | Aspect Ratio & Processed Grid | Archetype & Composition | Subject, Domain Context & Lighting | Text Rule | Surface & Contrast Context |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `bg_station_rain` | `assets/raw/backgrounds/bg_station_rain.png` | `marketing/assets/ui_handoff/bg_station_rain.png` | رصيف محطة وادي الملح | 9:16–9:20 portrait (`180×400 -> 360×800`) | 16-bit Stardew exterior platform | 1966 Egyptian railway platform in gentle autumn evening rain; timber/iron canopy, ochre mudbrick ticket wall, warm glowing brass station lantern, wooden bench, wet flagstones & steel rails | Strictly text-free | Dusk indigo sky + warm amber lantern pool |
| `bg_audit_office` | `assets/raw/backgrounds/bg_audit_office.png` | `marketing/assets/ui_handoff/bg_audit_office.png` | مكتب الجرد / غرفة الفرز | 9:16–9:20 portrait (`180×400 -> 360×800`) | 16-bit Stardew room interior | Timber ceiling beams, warm plaster walls with exposed brick, tall wooden ledger shelves stacked with bound books & folders, clerk desk with brass lamp/inkwell/stamp, sunlit shuttered window, terracotta tiles + reed mat | Strictly text-free | Warm morning sunbeams, cozy sepia/ochre |
| `bg_mail_room` | `assets/raw/backgrounds/bg_mail_room.png` | `marketing/assets/ui_handoff/bg_mail_room.png` | ممر البريد | 9:16–9:20 portrait (`180×400 -> 360×800`) | 16-bit Stardew room interior | Wooden pigeonhole mail sorting rack filled with envelopes & twine parcels, sorting counter with brass balance postal scale & sealing wax, hanging amber lamp, leather mailbags, terracotta tiles | Strictly text-free | Warm amber pendant glow, terracotta & wood |
| `bg_water_tower` | `assets/raw/backgrounds/bg_water_tower.png` | `marketing/assets/ui_handoff/bg_water_tower.png` | غرفة الشيخ حسن / برج المياه | 9:16–9:20 portrait (`180×400 -> 360×800`) | 16-bit Stardew exterior terrace | Golden-orange & violet-peach sunset over desert hills & date palms; sandstone/iron railway water tower with wooden ladder; stone balcony terrace with wooden table, brass tea kettle & lit kerosene lantern | Strictly text-free | Golden sunset rim light, warm sandstone |
| `bg_courtyard` | `assets/raw/backgrounds/bg_courtyard.png` | `marketing/assets/ui_handoff/bg_courtyard.png` | فناء المحطة / المبنى الرئيسي | 9:16–9:20 portrait (`180×400 -> 360×800`) | 16-bit Stardew exterior courtyard | Sunlit ochre mudbrick main station building with arched wooden doorway & louvered shutters, tall date palm tree casting dappled shade, wooden supply crates, terracotta zeer water jar, sandy stone pavers | Strictly text-free | Bright warm afternoon sunlight & soft shadows |
| `bg_director_office` | `assets/raw/backgrounds/bg_director_office.png` | `marketing/assets/ui_handoff/bg_director_office.png` | مكتب المأمور / مكتب الإدارة | 9:16–9:20 portrait (`180×400 -> 360×800`) | 16-bit Stardew room interior | Dark timber ceiling beams, dark-wood wainscoting, heavy mahogany desk with brass-and-green-glass banker's lamp & official folders, abstract framed route map, wall key rack, tall curtained window, patterned rug on terracotta tiles | Strictly text-free | Warm late-afternoon light, rich wood & brass |
| `bg_locomotive_shed` | `assets/raw/backgrounds/bg_locomotive_shed.png` | `marketing/assets/ui_handoff/bg_locomotive_shed.png` | مخزن التموين / ورشة القاطرات | 9:16–9:20 portrait (`180×400 -> 360×800`) | 16-bit Stardew industrial interior | Vaulted brick-and-timber workshop with roof trusses & warm hanging bulbs, vintage dark-iron steam locomotive front on steel rails, wooden tool workbench, stacked wooden supply crates & burlap sacks | Strictly text-free | Warm industrial amber pools on brick/iron |
| `bg_canal_night` | `assets/raw/backgrounds/bg_canal_night.png` | `marketing/assets/ui_handoff/bg_canal_night.png` | شاطئ الترعة / رصيف وادي الملح | 9:16–9:20 portrait (`180×400 -> 360×800`) | 16-bit Stardew night exterior | Deep indigo starry sky with crescent moon, date palm silhouettes on far bank, weathered stone-and-timber broken bridge piers in calm canal water, wooden post with glowing kerosene lantern on near earthen bank | Strictly text-free | Deep indigo moonlight + warm amber reflection |
| `bg_fire_archive` | `assets/raw/backgrounds/bg_fire_archive.png` | `marketing/assets/ui_handoff/bg_fire_archive.png` | الأرشيف والعيادة (حريق) | 9:16–9:20 portrait (`180×400 -> 360×800`) | 16-bit Stardew dramatic interior | Timber-beamed archive room with wooden shelves of paper folders catching vivid 16-bit orange-amber-crimson pixel flames, curling smoke, rising glowing embers, overturned chair, firelit terracotta floor | Strictly text-free | Vivid warm orange/gold firelight, high readability |

## (c) Creative Quality & Drop-In Sync Acceptance Criteria
1. **Exact Style Parity:** Every image matches `assets/raw/backgrounds/bg_clinic.jpg` in 16-bit Stardew Valley pixel density, warm dark-brown outlines, and cozy 1960s rural Egypt architecture.
2. **Zero Text & Zero Characters:** No readable Arabic/Latin letters, no numbers on signs/maps, no human figures, no UI borders.
3. **Clean Drop-In & Pipeline Sync:** After generating the 9 PNGs into `marketing/assets/ui_handoff/`, run:
   ```bash
   rm -f assets/raw/backgrounds/bg_{station_rain,audit_office,mail_room,water_tower,courtyard,director_office,locomotive_shed,canal_night,fire_archive}.jpg && cp marketing/assets/ui_handoff/bg_*.png assets/raw/backgrounds/ && python3 tools/process_assets.py --bake
   ```
   (Ensure all 9 stems are added to `NATIVE_STARDEW_BGS` in `tools/process_assets.py` so their bespoke palettes are preserved.)

## Ready-to-Use Creative Chat Prompt
```text
Generate 9 bespoke 16-bit Stardew Valley-style vertical portrait (9:16) pixel-art backgrounds for the 1960s rural Egypt visual novel "Days of the Broken Bridge", matching the exact art style, warm hand-pixeled outlines, cozy 16-bit detail, and slight top-down three-quarter perspective of `assets/raw/backgrounds/bg_clinic.jpg`.

Strict rules for ALL 9 images:
- Aspect ratio: 9:16 tall portrait.
- Style: Authentic 16-bit Stardew Valley pixel art (crisp outlines, warm cohesive palettes, zero photorealism, zero blur).
- Composition: Upper 55% carries the architectural/storytelling focal scene; lower 45% is clean grounded floor/platform/water/courtyard for UI overlay.
- Strictly NO text, NO letters/numbers, NO human characters, NO UI frames.

Save each PNG to `marketing/assets/ui_handoff/<id>.png`:
1. `bg_station_rain.png`: Autumn 1966 Egyptian railway platform in gentle evening rain, timber/iron canopy, ochre mudbrick wall with shuttered ticket window, warm glowing brass lantern, wooden bench, wet flagstones & steel tracks, dusk blue-indigo sky.
2. `bg_audit_office.png`: 1960s railway audit office, exposed timber ceiling beams, warm cream plaster walls with brick patches, tall wooden shelves packed with bound ledgers & folders, clerk desk with brass lamp/inkwell/stamp, sunlit shuttered window, terracotta tiles & woven reed mat.
3. `bg_mail_room.png`: 1960s station mail sorting room, tall wooden pigeonhole cubbies filled with envelopes & twine parcels, wooden counter with brass balance postal scale, hanging amber lamp, leather mailbags, terracotta tiles.
4. `bg_water_tower.png`: 1960s rural Egyptian railway water tower & signalman's stone balcony terrace at golden-orange sunset, silhouetted date palms & desert horizon, sandstone/iron water tank with ladder, wooden table with brass tea kettle & lit kerosene lantern.
5. `bg_courtyard.png`: Sunlit 1960s station courtyard in warm afternoon light, ochre mudbrick main building with arched doorway & louvered shutters, tall date palm casting dappled shade, wooden crates, terracotta zeer jar, sandy stone pavers.
6. `bg_director_office.png`: 1960s station director's office, dark timber beams, dark-wood wainscoting, heavy mahogany desk with brass-and-green-glass banker's lamp & official folders, abstract framed route map, wall key rack, curtained shuttered window, patterned rug on terracotta tiles.
7. `bg_locomotive_shed.png`: 1960s brick locomotive workshop & supply depot, exposed timber roof trusses, hanging warm bulbs, vintage dark-iron steam locomotive front on steel rails, wooden tool workbench, stacked wooden crates & burlap sacks.
8. `bg_canal_night.png`: 1960s rural Egyptian irrigation canal bank at night, deep indigo starry sky with crescent moon reflected in calm water, palm silhouettes, weathered stone-and-timber broken bridge piers, glowing kerosene lantern on wooden post.
9. `bg_fire_archive.png`: 1960s railway archive room during a dramatic fire, timber ceiling beams, wooden archive shelves of paper files catching vivid 16-bit orange-amber-crimson pixel flames, curling smoke, rising embers, overturned chair, firelit terracotta tiles.
```
