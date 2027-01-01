# Design System — Days of the Broken Bridge (أيام الجسر المقطوع)

Source of truth for the game's UI/UX, visual tokens, typography, RTL behavior, and MindPalace UI limits. Scene markup lives in `tools/build_scene.py`; runtime sync lives in `core/src/ui.rs`; baked shaped strings live in `data/story_source.json` -> `tools/shape_story.py`.

## 1. Product, Personas & Daily Context

| Persona | Role & Goals | Technical Proficiency | Routine & Context | Derived UX Decisions |
| --- | --- | --- | --- | --- |
| **Arabic Narrative Player** (primary) | Read interactive Arabic fiction comfortably on phone or desktop; make moral choices; track journal/characters/endings. | Low–Moderate | Portrait phone (`1080×2400` logical), one-handed, dim indoor/evening light; occasional desktop letterboxed session. Long text passages, intermittent reading breaks. | Large warm parchment contrast, full-width tap targets (`>= 44px`), short chrome, RTL-first pre-shaped Arabic, persistent font-scale control, non-punishing revisit flow. |
| **Returning Completionist** | Resume a saved run, track discovered endings/motives/axes, replay for other endings. | Moderate | Short sessions checking endings gallery, dossier, journal, and settings; often on phone. | Endings gallery shows lock mask `؟؟؟` until discovered, timestamps/choices/motives on unlock, chapter/glossary navigation without losing place. |
| **Accessibility / Low-Vision Reader** | Increase story text size (`85%–130%`) without layout overflow or clipped lines. | Low–Moderate | Mobile portrait; needs larger dialogue/journal text, calm reading pacing (crisis timer off). | Settings exposes font scale + crisis timer toggle; world-space text rewraps per scale; crisis timer can be disabled for calm reading. |

## 2. Brand Direction & Imagery

- **Mood:** 1960s rural Egyptian station in the rain — warm parchment paper, aged walnut wood, deep espresso ink, brick-red accent (`#8C271E`).
- **Imagery:** Pixel-art backgrounds (`bg_station_rain`, `bg_clinic`, etc.) and 24 character portraits from `assets/atlases/`; title screen leaves the rainy station/bridge art unobstructed in the middle. No external/hotlinked imagery at runtime.
- **Aspect & canvas:** Dual authored layouts sharing one runtime/story engine:
  - **Portrait (`1080 × 2400`)**: mobile and Android (`mp_host.json` → `scenes/main.scene.json`). Background grid `360×800` drawn at `3×`; portraits `256×256` at `2.25×`.
  - **Landscape (`1920 × 1080`)**: widescreen web (`vw / vh >= 1.15`, manifest locked at boot) and native desktop. Two-column RTL frame: `920px` left visual stage (cover-cropped background ~`2.6×`, portrait `2.25×`, left-framed mood scrim) + `1000px` right reading/decision parchment panel backed by an opaque z-layered `ENTITY_JOURNAL_BG` mask. No extra root entities (`64 / 64` cap preserved).
- **No dry text-only pages:** Title card + showcase bridge art + parchment buttons; notebook pages use real parchment frame, dividers, header rules, and live text rendered over the station art.

## 3. Color & Surface Tokens (60/30/10)

| Token | Value | Usage |
| --- | --- | --- |
| `--bg-wood-deep` | `#2B1B11` (`0.1686,0.1059,0.0667`) | Canvas background behind story art |
| `--surface-parchment` | `#F2E7CE` (`0.9490,0.9059,0.8078`) | Cards, dialogue/notebook parchment (93%–97% alpha over art) |
| `--surface-button` | `#EADAB8` (`0.9176,0.8549,0.7216`) | Primary warm button/notebook surface |
| `--surface-pressed` | `#D1B687` (`0.8196,0.7137,0.5294`) | Pressed/active warm wood-tan |
| `--surface-disabled` | `#D5C9B2` (`0.8353,0.7882,0.6980`) | Disabled controls |
| `--border-walnut` | `#5C3A21` (`0.3608,0.2275,0.1294`) | Outer frames, button borders, cards |
| `--border-wood-trim` | `#A67C52` (`0.6510,0.4863,0.3216`) | Inner double trim, notebook dividers |
| `--text-espresso` | `#22160E` (`0.1333,0.0863,0.0549`) | Primary ink on parchment (>14:1 contrast) |
| `--text-disabled` | `#7A624A` (`0.4784,0.3843,0.2902`) | Disabled labels |
| `--accent-brick` | `#8C271E` (`0.5490,0.1529,0.1176`) | Rule dividers, speaker name, active accent, title underline |
| `--scrim-warm` | `#1E1510` @ 65% | Warm dusk scrim behind modals/overlays |
| `--status-positive` | `#295E38` | Positive axis/ending state (world-space) |

- Use `60%` neutral parchment/wood surfaces, `30%` secondary surfaces/borders/text hierarchy, `10%` brick accent + semantic states.
- Never place brick accent on non-interactive headings without purpose; keep all text on parchment high contrast. No dark-mode toggle exists in this game; the visual identity is warm parchment fixed theme.
- Shapes use `corner_radius` `12–20` on cards/buttons; `border_width` `3–8`; subtle warm shadow (`offset [0,4–8]`, `feather 12–20`, `strength 0.30–0.35`).

## 4. Typography, i18n & RTL Rules

- **Font:** Noto Naskh Arabic (subset, OFL-1.1) baked into `assets/fonts/arabic_main.msdf.json` (142 glyphs). All UI strings are pre-shaped Arabic Presentation Forms-B + BiDi ordered offline in `tools/shape_story.py` (zero runtime shaping).
- **Zero hardcoded Arabic** in `core/src/*.rs` (enforced by test `runtime_sources_have_zero_arabic_literals`); copy lives in `data/story_source.json`.
- **Logical vs shaped strings:** dynamic runtime concatenations (timestamps, progress counters, paragraph wraps) use `*_LOGICAL` strings and `core/src/rtl.rs` (`reorder_rtl_line`); static baked labels are shaped once.
- **Size scale (logical px on 1080-wide canvas):**
  - Screen titles `50` / height `76` (Settings, Journal, Endings).
  - Section labels `38` / height `60` (Ambience, SFX, Font size headers).
  - Title card heading `66`, subtitle `30`, tagline `32`.
  - Body/world text: dialogue `46–48 × scale`, journal `38 × scale`, dossier `36 × scale`, ending summary `38 × scale`, glossary/about `34 × scale`; modal title `36 × scale`, body `34 × scale`, timestamp `24 × scale`.
  - UI buttons: baked `ui.theme.font_size = 46` via MindPalace label rendering (`>= 46px` logical at base, auto-shrink only beyond available width).
  - Tiny metadata (timestamps, footer card): `24–30px` logical inside dedicated boxes; never below readable floor for primary reading text.
- **Landscape 1080p typography (1:1 on 1080p monitors):** UI button/theme font `26px`; HUD/meta and timer labels `20–22px`; dialogue speaker `24px`, dialogue lines `26–28px`; notebook headers `26px`, notebook bodies `22–24px`; modal titles `28px`. Six-line dialogue at `130%` remains clear above the docked dialogue nav row inside the `920×404` card.
- **RTL conventions:** Authored column order is top-to-bottom; stepper rows use `+` (increment) on the visual left and `−` (decrement) on the visual right to mirror Arabic reading direction (Ambience, SFX, Font Size all match). Page navigation rows use Next on visual left, Prev on visual right; labels are authored pre-shaped. Numbers stay LTR inside shaped labels (`100%`).
- **Interpolation:** UI progress uses `{{n}}` template in `story_source.json`; runtime formats with `format!`/lookup tables (`volume_pct_label`, `font_scale_label`, `timer_seconds_label`). No string concatenation of raw Arabic.

## 5. Layout, Safe Areas & Responsive Rules

- **Mobile `<768px`:** Portrait `1080×2400` logical frame fills screen; touch targets `>= 180px` logical height for title main buttons (passes `mp snap --matrix` `48dp` phone_9_16 gate; 184px used), `>= 44px` logical minimum elsewhere where feasible; main content avoids top 164px game chrome and bottom safe margins.
- **Desktop `>=1024px` / landscape web:** `1920×1080` two-column RTL scene (`main_desktop.scene.json`): Title/Gameplay render a `1000px` reading panel on the right and a `920px` living visual stage on the left; Journal/Dossier/About/Settings/Endings/Ending Report render in a centered `1560×920` parchment notebook frame; Endings gallery uses a `3×2` grid. Web selects `mp_web_desktop.json` when `vw/vh >= 1.15` at page boot and locks its aspect ratio for the session; native desktop host boots the desktop scene directly. Android remains strictly portrait.
- **Crisis timer durations:** Five base crisis scenes use `32 / 30 / 28 / 26 / 24` seconds with a `6s` critical warning window; runtime labels cover `0..=35` seconds.
- **Title Screen (current):** padding `[56,150,56,64]`, gap `18`. Title card (`968` wide, `405` tall) at `y=150..555`, derived from shared `TITLE_CARD_*` constants and mirrored into `title_card_bg` entity (`y=352.5`, size `[968,405]`). Bridge showcase spacer `512px`. Five main buttons (`184px` tall, gap `18`): `start_btn` (center y≈1195), `continue_btn` (1397), `endings_btn` (1599), `footer_btn` (`عن القصة`, 1801), `settings_btn` (2003). `footer_card` (`76px` tall, `y=2159..2235`) sits below all buttons; no font controls on Title.
- **Settings Screen:** Over world notebook frame; `settings_screen` padding `[48,88,48,64]`. Three uniform stepper rows (`220 / 512 / 220` wide, `112` tall, gap `16`): Ambience, SFX, Font Size (`font_inc_btn`, `font_size_wrap`/`font_size_label` percentage, `font_dec_btn`). Font Size has a symmetric `"حجم الخط"` header label above it. Below: mute toggle, crisis timer toggle, close button.
- **Game Screen (portrait):** top bar `164px` (4 buttons row `234/266/244/232` at baked 46px to fit `الشخصيات: 7` badge), dialogue card center `y=1310`, choices block `y~1807..2311`. Chooser rows full-width `1000×130`.
- **Game Screen (landscape):** right panel top bar `128px` (`920px` inner row + metadata), dialogue card `920×404` centered at `(1420, 342)` with nav row at `y=466..518`, timer label row `y=556..596` + centered bar `y=618`, choices panel `y=640..1048` (hint `40px` + four `920×84` buttons, `8px` gaps).
- **Other screens:** Journal/Dossier/About/Endings/Ending screen share the world-space parchment notebook frame (`journal_frame` `984×1780` center y=1110, inner `960×1756`). Screen UI padding `[48,88,48,64]`, gap `16`, 16:9-safe full-width buttons.

## 6. Motion & Interaction

- **Tier B (all screens — high-velocity narrative UI):** No scroll-reveal `opacity: 0` traps, no theatrical delays. Deterministic 60 Hz tick; immediate button press feedback via MindPalace button states; fade transitions (`26–34` ticks) between game/title; typewriter dialogue reveal (`2` chars/tick) with instant tap-to-complete; toast fade for notifications; crisis timer bar subtle pulse/flash only when timer active. All layout/spacing changes avoid reflow thrash; no hover-only critical actions (touch-first).
- **States:** Buttons must expose enabled/disabled visuals (e.g., `continue_btn` disabled without save; `font_inc_btn` disabled at 130%, `font_dec_btn` at 85%; volume buttons at 0%/100%; page prev/next at bounds; locked ending slots still tappable to show locked modal).

## 7. Primitives, States & Client Resilience

- **Widget primitives:** MindPalace UI `stack` (column/row), `text`, `button`, `progress_bar`; named widgets resolved via `core/src/ui.rs` `UiMap`. Parchment panels are `stack` with `fill` + border + corner radius + shadow. Rules are thin `stack` bars.
- **World-space rendering:** `TextMsdf` entities for dialogue/notebook/modal/notifications with runtime wrapping (`core/src/rtl.rs`) and font-scale application (`world::apply_font_scale`); `ShapeSdf` for cards/frames/axis bars/timer bar; `SpriteRenderer` for portraits/backgrounds.
- **5 states:**
  1. **Loading:** Not applicable at screen level (local assets preloaded before boot); MindPalace handles asset boot.
  2. **Empty:** Journal empty state `story::UI_JOURNAL_EMPTY`; no-save title disables `continue_btn`.
  3. **Error/fallback:** Missing save falls back to disabled continue; locked endings show masked `؟؟؟` and hint; missing portrait hides portrait box cleanly; corrupted/off-grid settings values normalize (`normalize_font_scale`, `step_volume_pct`) and persist sanitized meta.
  4. **Populated:** Full journal/dossier/ending pages with page numbers, dividers, axis bars; all values right-aligned within notebook safe text width (`880px`, `x=980`).
  5. **Interactive:** Distinct disabled/hover/active/submitting states; back press/Escape unwinds modal -> endings -> title -> about/journal/dossier/settings; checkboxes not used.
- **Data resilience:** Null/empty strings render nothing or safe placeholder; long Arabic lines wrap at `NOTEBOOK_MAX_WIDTH`/dialogue width and truncate only at engine 96 B label cap for shaped UI labels; text measured glyph advances from baked MSDF metrics; `100+` item lists aren't used in UI (journal is 106 entries paged 4 per page); `tabular-nums` not needed for Arabic-Indic free numerals (Latin digits baked).
- **Accessibility & settings persistence:** Versioned meta storage (`am_meta`) preserves sound levels, mute, crisis timer enabled, font scale, intro seen, reached endings; backward-compatible defaults for legacy saves.
- **Performance:** UI widget count stays within engine caps (`<=256` widgets, `<=128` text nodes, `<=64` root entities — currently 64/64 entities; do NOT add new root entities without removing one). Scene generated from `tools/build_scene.py`; avoid per-frame allocation churn; UI sync only on `ui_dirty` changes.

## 8. Known Engine Constraint (MindPalace v0.21.0)

- **UI font scaling capped by engine:** `UiMutations` lacks `ui_set_font_scale` / `ui_set_font_size`; `ButtonDef` has no per-button font size. `state.font_scale_pct` (`85%–130%`) scales all world-space `TextMsdf` entities, while UI widget buttons use baked `ui.theme.font_size = 46`. Settings shows the live percentage for story text. See `ENGINE_GAPS.md` G23 and `Plans/UI/2026-12-31_18_46_TODO_PLAN.md`.
