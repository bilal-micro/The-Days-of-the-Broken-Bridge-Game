# فهرس مخططات المعمارية والتدفق (Excalidraw v2)

تضم هذه المجموعة **5 مخططات معمارية وتنفيذية** بصيغة **Excalidraw v2** تشرح بنية لعبة **«أيام الجسر المقطوع»** (*Days of the Broken Bridge*) بالكامل **ودون أي حرق للقصة**.

---

## كيفية فتح المخططات

- **عبر الويب:** افتح [excalidraw.com](https://excalidraw.com) ثم اسحب أي ملف `.excalidraw` إلى اللوحة (أو استخدم **Open**).
- **داخل VS Code:** ثبّت إضافة **Excalidraw** (`pomdtr.excalidraw-editor`) وافتح الملفات مباشرة لعرضها وتعديلها.

---

## قائمة المخططات والرموز المصدرية المغطاة

| الملف | الغرض | أبرز الملفات والرموز المصدرية |
|---|---|---|
| [01_system_architecture.excalidraw](01_system_architecture.excalidraw) | المعمارية الكلية للنظام وطبقات التشغيل عبر المنصات (سطح المكتب، Android، WebAssembly) وعلاقتها بنواة Rust وخط البناء المسبق. | `Cargo.toml`, `entry.rs`, `host/src/main.rs`, `core/src/lib.rs` (`DaysOfTheBrokenBridge`), `core/src/runtime.rs` (`Runtime`), `mindpalace.toml`, `dist/web/` |
| [02_runtime_tick_lifecycle.excalidraw](02_runtime_tick_lifecycle.excalidraw) | دورة حياة التحديث الحتمية عند `60 Hz`: استقبال التخزين، معالجة النقرات واللمس، الكتابة الحرفية، التلاشي، الإشعارات، الصوت، ومزامنة الواجهة. | `core/src/lib.rs` (`runtime_tick`), `core/src/runtime.rs` (`tick`, `absorb_storage`, `handle_clicks`, `update_game`, `update_fade`, `update_notify`), `core/src/ui.rs` (`sync`) |
| [03_state_and_storage_flow.excalidraw](03_state_and_storage_flow.excalidraw) | التنقل بين الشاشات الست، تدفق تحديث `GameState` عبر محرك السرد (بشكل مجرد بلا حرق)، ونظام الحفظ ذي الإصدارات (`am_save` و`am_meta`). | `core/src/state.rs` (`Screen`, `Meters`, `Trust`, `GameState`), `core/src/story_engine.rs` (`choose_with_outcome`, `use_alt_branch`), `core/src/storage.rs` (`MetaState`, `persist_save`, `persist_meta`) |
| [04_arabic_build_pipeline.excalidraw](04_arabic_build_pipeline.excalidraw) | خط البناء المسبق (Offline) بالبايثون: تشكيل العربية وBiDi وفحص الميزانية، توليد المشهد، معالجة الأصول والأطالس، وإعادات التشغيل الحتمية. | `data/story_source.json`, `tools/shape_story.py`, `tools/build_scene.py`, `tools/process_assets.py`, `tools/make_replays.py`, `main.scene.json`, `assets/atlases/*`, `tests/replays/*` |
| [05_audio_and_ui_sync.excalidraw](05_audio_and_ui_sync.excalidraw) | كيفية مزامنة الواجهة (`UiMap`) وعرض النصوص العربية الديناميكي (RTL) وكيانات العالم (`StableId`) مع الصوت التوليدي (`Ambience`). | `core/src/ui.rs` (`UiMap`, `sync`), `core/src/rtl.rs` (`wrap_rtl_for_width`, `reorder_rtl_line`), `core/src/world.rs` (`ENTITY_*`, `apply_dialogue`), `core/src/audio.rs` (`Ambience`, `MusicMood`, `Cue`) |
