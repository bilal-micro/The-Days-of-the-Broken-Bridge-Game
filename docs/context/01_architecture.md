# 01 — المعمارية العامة وطبقات التشغيل

## 1. نظرة معمارية

صُمّم مشروع **«أيام الجسر المقطوع»** بفصلٍ صارم بين:
- **طبقة الإعداد والبناء (Offline Python Pipeline):** مسؤولة عن تشكيل العربية، والتحقق من حدود النصوص، وتوليد جداول Rust الساكنة والمشهد والأطالس وملفات إعادة التشغيل.
- **نواة اللعبة الحتمية (`core/`):** مكتبة Rust مستقلة (`rlib`) لا تعرف شيئاً عن المنصة، ولا تستخدم ساعة النظام أو أي عشوائية خارجية، وتتفاعل مع المحرك فقط عبر `mp_runtime::prelude::*`.
- **أغلفة التشغيل (Targets):**
  - `host/` لتشغيل اللعبة على سطح المكتب.
  - `entry.rs` (`cdylib`) لتشغيل اللعبة على **Android** عبر `mp_player_host::android_entry!` وعلى **WebAssembly** عبر `mp_web::start_2d`.
  - `android/` غلاف Gradle مُدار بواسطة MindPalace (لا يُعدَّل يدوياً).

---

## 2. هيكل Cargo Workspace

يعرّف ملف `Cargo.toml` مساحة عمل مستقلة (`[workspace]`) تضم عضوين:

1. **`core` (`days-of-the-broken-bridge-core`):**
   - تعتمد على `mp_runtime` و`mp_schema` و`serde` و`serde_json`.
   - تحتوي على جميع الأنظمة السردية والمرئية والصوتية والتخزين والاختبارات.
2. **`host` (`days-of-the-broken-bridge-host`):**
   - ثنائي تنفيذي باسم `days-of-the-broken-bridge`.
   - يحتوي فقط على `host/src/main.rs` الذي يستدعي:
     ```rust
     mp_runner::host::run::<DaysOfTheBrokenBridge>()
     ```
3. **الحزمة الجذرية (`days-of-the-broken-bridge`):**
   - تبني **`cdylib` فقط** (للحفاظ على فعالية `lto = "fat"` وتقليص حجم APK النهائي بما يقارب 750 KB كما يوضح تعليق `Cargo.toml`).
   - تدعم ميزات اختيارية مطابقة لإعدادات `mindpalace.toml` (`monetization-admob`, `monetization-levelplay`, `billing-googleplay`, `play-games`) وجميعها معطلة افتراضياً (`ads = false`, `billing = false`, `play_games = false`).

---

## 3. تسجيل الإضافة ودورة الحياة (`core/src/lib.rs`)

تنفّذ البنية `DaysOfTheBrokenBridge` السمة `GamePlugin`:

1. **`register(&self, app: &mut GameApp)`:**
   - تخفي طبقات الحوار والإشعار والبورتريه وطبقة التلاشي فوراً حتى تكون لقطة النبضة صفر (`tick-0`) نظيفة على شاشة الغلاف.
   - تنشئ مثيل `Runtime::new(app)` (يبني `UiMap` ويطلب قراءة التخزين الأولي `storage::request_initial`).
   - تجري مزامنة مبدئية للواجهة (`ui::sync(app, &rt)`).
   - تخزن `Runtime` داخل `thread_local!` (`RefCell<Option<Runtime>>`).
   - تسجّل النظام الثابت `runtime_tick` في المرحلة `FixedStage::Update`.
2. **`audio_bank(&self)`:** تعيد `ClipBank::new()` فارغاً لأن جميع الأصوات والموسيقى تُولَّد برمجياً عبر `mp_audio` دون ملفات صوتية مسجلة.

---

## 4. دورة التحديث الحتمية `60 Hz` (`Runtime::tick`)

في كل نبضة زمنية ثابتة (`core/src/runtime.rs`)، تُنفَّذ الخطوات بالترتيب التالي:

1. **`absorb_storage(app)`:** تصريف ردود التخزين غير المتزامنة وتحميل `MetaState` والتحقق من وجود حفظ نشط (`am_save`) قبل بدء الجولة.
2. **`handle_clicks(app)`:** قراءة أحداث النقر من `app.ui_events()`، ومطابقة معرّف العنصر مع اسم الواجهة عبر `widget_ids`، وتحويلها إلى `Action` ثم تنفيذ `perform`.
3. **اللمس داخل شاشة اللعب:** إذا لم يحدث نقر على زر، تُلتقط أحداث `TouchPhase::Up` خارج منطقتي الشريط العلوي (`y <= 164.0`) والشريط السفلي (`1476.0..=1560.0`) لتقديم النص أو الانتقال للنبضة التالية.
4. **`update_game(app, tapped)`:** تقدم تأثير الكتابة الحرفية (`REVEAL_SPEED = 2` حرف/نبضة)، وتشغّل نغمة الكتابة كل 3 نبضات، وعند اكتمال النبضة تسجل الوصول إليها وتحفظ التقدم، ثم تستدعي `world::apply_dialogue` عند تغيّر النص فقط (`dialogue_dirty`).
5. **`update_fade(app)`:** تحدّث شفافية طبقة الانتقال (`ENTITY_FADE`) بشكل خطي نحو الصفر.
6. **`update_notify(app)`:** تدير عدّاد الإشعار المنبثق (`NOTIFY_TICKS = 270` نبضة ≈ 4.5 ثانية) مع تلاشٍ تدريجي في آخر `NOTIFY_FADE_TICKS = 36` نبضة.
7. **الصوت:** تطبق حالة الكتم فقط عند تغيّرها (`applied_mute`)، وتشغّل `audio.tick` عند عدم الكتم.
8. **الواجهة:** تستدعي `ui::sync(app, self)` فقط عندما تكون الراية `ui_dirty` مرفوعة لتجنب العمل الزائد.

---

## 5. إعدادات المنصات والأداء

- **ملف `mindpalace.toml`:** `min_sdk = 27`, `target_sdk = 36`, `version_code = 1`, `orientation = "portrait"`, `default_seed = 42`.
- **ملف `.cargo/config.toml`:** يضبط أعلام الربط لأهداف Android (`aarch64-linux-android`, `x86_64-linux-android`) لمحاذاة صفحات `16 KB` (`max-page-size=16384`) وحذف الكود الميت (`--gc-sections`).
- **بنية الإطلاق (`[profile.release]`):** `opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = "symbols"`, مع استثناء `glam` و`mindpalace-audio` بـ `opt-level = 3`.
- **الويب (`dist/web/mp_web.json`):** حزمة جاهزة تحوي `days_of_the_broken_bridge_bg.wasm` و`main.scene.json` وجميع الأصول المحلية.

---

## 6. قيود الحتمية والممارسات الآمنة

- ممنوع استخدام `std::time` أو ساعة الجدار أو مولّدات العشوائية المعتمدة على نظام التشغيل.
- ممنوع تعديل مجلد `android/` أو ملفات محرك MindPalace مباشرة.
- أي تعديل في `data/story_source.json` يتطلب إعادة تشغيل خط البناء الموضح في [05_pipeline_testing_and_builds.md](05_pipeline_testing_and_builds.md) لأن النصوص الساكنة في `core/src/generated/story_shaped.rs` هي مصدر الحقيقة وقت التشغيل.
