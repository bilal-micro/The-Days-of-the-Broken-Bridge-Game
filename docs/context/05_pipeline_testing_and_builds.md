# 05 — خط البناء والاختبارات والبناء للمنصات

## 1. خط البناء الكامل (بالترتيب الإلزامي)

عند تعديل أي نص في `data/story_source.json` أو أي أصل خام في `assets/raw/`، نفّذ السلسلة التالية بالترتيب:

```bash
python3 tools/shape_story.py \
  && python3 tools/build_scene.py \
  && python3 tools/process_assets.py --bake \
  && python3 tools/make_replays.py
```

### وظيفة كل مرحلة
1. **`tools/shape_story.py`:** يشكّل النصوص العربية، ويتحقق من حدود البايتات وتغطية الخط، ويكتب `core/src/generated/story_shaped.rs` و`data/baked.json` و`tools/chars_used.txt` و`assets/fonts/arabic_main.ttf`.
   - يدعم `--verify-only` للتحقق من الحداثة دون كتابة، و`--stats` لطباعة الإحصاءات.
2. **`tools/build_scene.py`:** يقرأ `data/baked.json` ويبني `main.scene.json` و`scenes/main.scene.json`.
3. **`tools/process_assets.py --bake`:** يعالج الخلفيات والبورتريهات ويحزم ويفحص الأطالس عبر `mp bake atlas`.
4. **`tools/make_replays.py`:** يحسب نبضات النقر الدقيقة من أطوال الأسطر وسرعة الكتابة (`REVEAL_SPEED = 2`) ويولّد ملفات إعادة التشغيل الحتمية لجميع النهايات الست في `tests/replays/ending_01.json..ending_06.json` بالإضافة إلى `tests/replays/manifest.json`.

---

## 2. حلقة التحقق بأداة `mp` (MindPalace CLI)

```bash
# 1. استكشاف قدرات الـ CLI
mp capabilities --json

# 2. التحقق البنيوي والمخططي
mp validate . --json
mp map . --json
mp check . --json

# 3. محاكاة حتمية (600 نبضة بالبذرة 42)
mp sim . --ticks 600 --seed 42 --json

# 4. التقاط لقطة مرجعية لفحص الواجهة
mp snap --scene main.scene.json --json --out frame.png

# 5. تشخيص توافق الـ API مع المحرك
mp doctor . --api-diff --json
```

> عند البحث عن خيارات أو أوامر أخرى في CLI استخدم `mp help search "<phrase>" --json`.

---

## 3. اختبارات الوحدة (`core/src/tests.rs`)

تغطي حزمة الاختبارات (`28` اختباراً فعلياً) الجوانب الهندسية والحتمية كافة، وتشغّل عبر:

```bash
cargo test -p days-of-the-broken-bridge-core
```

**أبرز ما تتحقق منه الاختبارات (دون كشف تفاصيل القصة):**
- قابلية الوصول إلى جميع النهايات الست وتوازن توزيعها عبر `200` جولة عشوائية مبذورة.
- عمل الفروع البديلة المشروطة وتبديل الخلفيات واستمرارية الحالة بين المشاهد.
- عدم تجاوز النصوص لحد `MAX_UI_LABEL_BYTES = 96` وتناسب الالتفاف الديناميكي عند أكبر حجم خط (`130%`).
- سلامة حدود الكيانات وميزانيات المشهد والواجهة (`main.scene.json`).
- دورة الحفظ والاسترجاع (`am_save` و`am_meta`) واستكمال المشهد والنبضة بدقة.
- نظام التنقل بين النبضات، وإغلاق الاختيارات قبل انتهاء القراءة، ومراحل الخاتمة الثلاث.
- نظام المفكرة وملف الشخصيات والعتبات التأملية والعدّادات والإشعارات المنبثقة (Toast).
- تكبير وتصغير الخط (`85/100/115/130%`) وتطابق صفحات تقرير النهاية الثلاث مع التاريخ الفعلي.

---

## 4. إعادات التشغيل الحتمية (`tests/replays/`)

يتضمن المجلد:
- `ending_01.json` إلى `ending_06.json`: مسارات لعب كاملة من شاشة الغلاف حتى النهاية، تُولّد بـ `tools/make_replays.py`.
- `manifest.json`: عدد الأحداث ونبضة النهاية لكل مسار.
- `start.json`, `advance_scene1.json`, `ui_about.json`, `ui_journal.json`, `verify_shots.json`: سيناريوهات سريعة لفحص الشاشات والتقاط الصور.

يمكن تمرير أي ملف إعادة تشغيل إلى `mp sim . --input tests/replays/<name>.json --seed 42 --json` للتحقق من عدم تغيّر السلوك الحتمي.

---

## 5. بناء النسخ النهائية

### أ. سطح المكتب (Desktop Host)
```bash
cargo run -p days-of-the-broken-bridge-host
```

### ب. Android (Release APK + AAB)
```bash
mp build android --release --apk --aab --json
```
- يضبط `Cargo.toml` ملف الإطلاق بـ `lto = "fat"` و`opt-level = "z"` و`strip = "symbols"` للبقاء تحت سقف حجم APK الأساسي (`< 5,000,000 B`).
- يضبط `.cargo/config.toml` محاذاة صفحات الذاكرة على `16 KB` لمعماريّتَي `aarch64-linux-android` و`x86_64-linux-android`.
- **تنبيه أمني:** لا يُحفظ ملف توقيع `android/keystore.properties` أو أي ملفات `*.jks` / `*.keystore` داخل Git (مستبعدة عبر `.gitignore`).

### ج. الويب (WebAssembly)
توجد المخرجات المعبأة في `dist/web/`:
- `days_of_the_broken_bridge_bg.wasm` و`days_of_the_broken_bridge.js`
- `index.html` و`mp_web.json`
- `main.scene.json` ومجلد `assets/` كامل (خط MSDF وأطالس وأصول معالَجة)

---

## 6. ملاحظات صيانة سريعة

- احتفظ بنسخ `main.scene.json` و`scenes/main.scene.json` متزامنتين دائماً (يتولى `tools/build_scene.py` كتابتهما معاً).
- عند تعديل `tools/shape_story.py` أو إضافة محارف عربية جديدة، أعد خبز خط `arabic_main.msdf.*` إن أبلغ التحقق عن محرف مفقود.
- لا تُجرِ تعديلات يدوية على `core/src/generated/story_shaped.rs` أو `data/baked.json`؛ عدّل المصدر `data/story_source.json` ثم أعد التوليد.
