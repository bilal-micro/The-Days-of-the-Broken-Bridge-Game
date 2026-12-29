# الدليل المرجعي لسياق المشروع — «أيام الجسر المقطوع»

> وثيقة مرجعية شاملة للمهندسين ونماذج الذكاء الاصطناعي، مبنية بالكامل على الكود الفعلي في المستودع، **ودون أي حرق للقصة**.  
> **اسم اللعبة / القصة:** «أيام الجسر المقطوع» (*Days of the Broken Bridge*)  
> **المعرّف:** `com.mindpalace.days_of_the_broken_bridge` — **الإصدار:** `0.1.0`

---

## 1. النظرة التنفيذية

**«أيام الجسر المقطوع»** لعبة سرد تفاعلي نفسي وأخلاقي تدور في **محطة وادي الملح** خلال **خريف 1966**، حيث ينقطع ستون شخصاً عن العالم لمدة 21 يوماً بعد تدمير سيل عنيف للجسر الحديدي الوحيد، ويعيش اللاعب التجربة عبر شخصية **يوسف المنياوي**.

من الناحية الهندسية، بُنيت اللعبة كإضافة **حتمية تماماً** (`60 Hz`) على محرك **MindPalace** بلغة **Rust**، مع خط معالجة مسبق (Offline) بالبايثون يتولى تشكيل النصوص العربية وترتيبها ثنائي الاتجاه (BiDi) وتوليد جداول Rust الساكنة والمشهد والأطالس وملفات إعادة التشغيل الحتمية.

---

## 2. أرقام ومؤشرات موثقة من المستودع

| البند | القيمة الموثقة | المصدر |
|---|---|---|
| تردد المحاكاة الحتمية | `60 Hz` (`FixedStage::Update`) | `core/src/lib.rs`, `AGENTS.md` |
| البذرة الافتراضية (`seed`) | `42` | `mindpalace.toml`, `mp_host.json` |
| اتجاه العرض | عمودي (`portrait`) | `mindpalace.toml` |
| عدد المشاهد الأساسية | `20` مشهداً (`TOTAL_SCENES`) | `core/src/generated/story_shaped.rs` |
| المشاهد ذات الفروع البديلة | `4` مشاهد مشروطة | `core/src/story_engine.rs`, `data/story_source.json` |
| عدد الفصول | `4` فصول (`acts: [1, 2, 3, 4]`) | `data/story_source.json` |
| عدد النهايات | `6` نهايات | `core/src/state.rs`, `data/story_source.json` |
| عدد المحاور النفسية/الأخلاقية | `4` محاور (`-10..=+10`) | `core/src/state.rs`, `data/story_source.json` |
| عدد الشخصيات (البورتريهات) | `8` شخصيات × `3` تعبيرات = `24` بورتريهاً | `assets/processed/portraits/`, `data/story_source.json` |
| ملف الشخصيات القابل للتحديث | `7` شخصيات غير البطل (`DOSSIER_COUNT = 7`) | `core/src/generated/story_shaped.rs` |
| مدخلات المفكرة / الملاحظات | `74` مدخل مفكرة، `72` ملاحظة شخصية، `8` عتبات تأملية | `data/story_source.json` |
| عدد الخلفيات | `10` خلفيات (`360×800` RGB) | `assets/processed/backgrounds/` |
| أسباب التحليل الديناميكي | `121` سبباً (`axis_reasons`) | `data/story_source.json` |
| مقاييس الخط المدعومة | `[85, 100, 115, 130]`% | `core/src/storage.rs` |
| سقف طول تسميات الواجهة | `96` بايت (حد الأمان الفعلي `94` بايت) | `tools/shape_story.py` |
| عدد اختبارات الوحدة | `28` دالة اختبار (`#[test]`) داخل `core/src/tests.rs` | `core/src/tests.rs` |
| ملفات إعادة التشغيل الحتمية | `6` مسارات نهايات + `4` سيناريوهات واجهة سريعة + `manifest.json` و`verify_shots.json` | `tests/replays/` |

> ملاحظة: تحوي دالة `core/src/tests.rs` كذلك دالتين مساعدتين (`scene` و`play_path`) ليصبح مجموع الدوال المعرّفة على المستوى الأعلى `30` دالة (منها `28` اختباراً فعلياً).

---

## 3. المكدس التقني وهيكل الوحدات

| المجلد / الملف | الدور الأساسي | نقطة الدخول / الرموز الرئيسية |
|---|---|---|
| `Cargo.toml` | Rust Workspace (`core`, `host`) + حزمة `cdylib` مضبوطة للحجم (`lto = "fat"`, `opt-level = "z"`) | `days-of-the-broken-bridge` |
| `entry.rs` | نقطة دخول مكتبة Android و WebAssembly | `DaysOfTheBrokenBridge`, `start()` |
| `host/src/main.rs` | مشغل سطح المكتب المحلي | `main()` → `mp_runner::host::run` |
| `core/src/lib.rs` | إضافة اللعبة المسجلة في `GameApp` | `DaysOfTheBrokenBridge`, `runtime_tick` |
| `core/src/runtime.rs` | متحكم التحديث الحتمي والمدخلات والإشعارات والحفظ | `Runtime`, `Action`, `REVEAL_SPEED` |
| `core/src/state.rs` | الحالة الكاملة والمحاور والثقة والأعلام وحسم النهايات | `Screen`, `Meters`, `Trust`, `GameState` |
| `core/src/story_engine.rs` | اختيار الفروع البديلة، تصفية النبضات، تنفيذ الاختيارات | `ActiveScene`, `BeatFilter`, `Flow`, `choose_with_outcome` |
| `core/src/storage.rs` | التخزين ذو الإصدارات (`am_save`, `am_meta`) | `MetaState`, `persist_save`, `persist_meta` |
| `core/src/rtl.rs` | ترتيب الأسطر العربية ثنائياً والالتفاف حسب العرض | `reorder_rtl_line`, `wrap_rtl_for_width` |
| `core/src/ui.rs` | خريطة أسماء العناصر ومزامنة الشاشات الست | `UiMap`, `sync`, `SCREENS`, `TRACKED` |
| `core/src/world.rs` | مزامنة الكيانات العالمية والبطاقات وتكشف النص | `ENTITY_*`, `apply_dialogue`, `show_portrait` |
| `core/src/audio.rs` | الموسيقى التوليدية (3 حالات) والمؤثرات الصوتية | `MusicMood`, `Cue`, `Ambience` |
| `core/src/generated/` | جداول Rust الساكنة المولّدة آلياً (صفر تشكيل وقت التشغيل) | `story_shaped` |
| `tools/shape_story.py` | تشكيل العربية + BiDi + التحقق من الميزانية + قص الخط | `Shaper`, `emit`, `build_baked`, `build_subset_font` |
| `tools/build_scene.py` | توليد `main.scene.json` و`scenes/main.scene.json` | `build_scene`, `build` |
| `tools/process_assets.py` | المعالجة البكسلية الحتمية وحزم الأطالس | `process_background`, `process_portrait`, `bake_atlases` |
| `tools/make_replays.py` | توليد إعادات تشغيل حتمية لجميع المسارات | `build_replay`, `main` |

---

## 4. فهرس الوثائق التفصيلية

1. **[01_architecture.md](context/01_architecture.md)** — المعمارية العامة، هيكل Workspace، نقاط الدخول عبر المنصات، ودورة `runtime_tick`.
2. **[02_story_and_state_engine.md](context/02_story_and_state_engine.md)** — الشاشات الست، المحاور الأربعة، نظام الثقة، التفرعات المشروطة، المفكرة، ملف الشخصيات، ونظام الحفظ ذو الإصدارات (بدون حرق).
3. **[03_arabic_rtl_and_ui.md](context/03_arabic_rtl_and_ui.md)** — معالجة العربية المسبقة، حد البايتات، الالتفاف الديناميكي، خريطة `UiMap`، كيانات العالم، والهوية البصرية.
4. **[04_audio_and_assets.md](context/04_audio_and_assets.md)** — الصوت التوليدي، حالات المزاج الموسيقي، خط معالجة الأصول والخطوط، والأطالس.
5. **[05_pipeline_testing_and_builds.md](context/05_pipeline_testing_and_builds.md)** — أوامر البناء والتحقق، اختبارات الوحدة، إعادات التشغيل الحتمية، وبناء Android وWeb.

---

## 5. فهرس المخططات البصرية (Excalidraw v2)

راجع [docs/flows/README.md](flows/README.md) لتفاصيل الفتح والرموز المغطاة:

- `docs/flows/01_system_architecture.excalidraw` — المعمارية الكلية للنظام والمنصات.
- `docs/flows/02_runtime_tick_lifecycle.excalidraw` — دورة حياة `runtime_tick` الحتمية عند `60 Hz`.
- `docs/flows/03_state_and_storage_flow.excalidraw` — تدفق الحالة والتنقل بين الشاشات والحفظ.
- `docs/flows/04_arabic_build_pipeline.excalidraw` — خط معالجة النصوص العربية وبناء المشهد والأصول.
- `docs/flows/05_audio_and_ui_sync.excalidraw` — مزامنة الواجهة والعالم والصوت التوليدي.
