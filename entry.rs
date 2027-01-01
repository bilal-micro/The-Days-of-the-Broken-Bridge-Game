//! Compiled cdylib entry: Android player host and browser WebAssembly start.

pub use days_of_the_broken_bridge_core::DaysOfTheBrokenBridge;

#[cfg(target_os = "android")]
mod android_clock_bridge {
    use std::sync::Arc;

    use days_of_the_broken_bridge_core::{DaysOfTheBrokenBridge, set_host_clock};
    use mp_runtime::prelude::*;

    #[cfg(unix)]
    fn local_tz_offset_min(unix_secs: i64) -> Option<i32> {
        let t = libc::time_t::try_from(unix_secs).ok()?;
        let mut tm = std::mem::MaybeUninit::<libc::tm>::uninit();
        // SAFETY: `t` points to a valid `time_t` and `tm` is writable for `localtime_r`.
        let ptr = unsafe { libc::localtime_r(&t, tm.as_mut_ptr()) };
        if ptr.is_null() {
            return None;
        }
        // SAFETY: `localtime_r` returned non-null, so `tm` is initialized.
        let tm = unsafe { tm.assume_init() };
        let mins = i32::try_from(tm.tm_gmtoff / 60).ok()?;
        (-720..=840).contains(&mins).then_some(mins)
    }

    fn android_wall_clock() -> Option<(i64, Option<i32>)> {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()?
            .as_secs();
        let unix_secs = i64::try_from(secs).ok()?;
        Some((unix_secs, local_tz_offset_min(unix_secs)))
    }

    #[derive(Default)]
    pub struct AndroidDaysOfTheBrokenBridge;

    impl GamePlugin for AndroidDaysOfTheBrokenBridge {
        fn register(&self, app: &mut GameApp) {
            set_host_clock(Some(android_wall_clock));
            DaysOfTheBrokenBridge.register(app);
        }

        fn audio_bank(&self) -> Option<Arc<ClipBank>> {
            DaysOfTheBrokenBridge.audio_bank()
        }

        fn on_back_press(&self, app: &mut GameApp) -> bool {
            DaysOfTheBrokenBridge.on_back_press(app)
        }
    }
}

#[cfg(target_os = "android")]
mp_player_host::android_entry!(android_clock_bridge::AndroidDaysOfTheBrokenBridge);

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
mod wasm_clock_bridge {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = Date)]
        type JsDate;

        #[wasm_bindgen(constructor, js_class = "Date")]
        fn new() -> JsDate;

        #[wasm_bindgen(method, js_name = getTime)]
        fn get_time(this: &JsDate) -> f64;

        #[wasm_bindgen(method, js_name = getTimezoneOffset)]
        fn get_timezone_offset(this: &JsDate) -> f64;
    }

    pub fn wasm_wall_clock() -> Option<(i64, Option<i32>)> {
        let now = JsDate::new();
        let ms = now.get_time();
        if !ms.is_finite() || ms < 0.0 {
            return None;
        }
        let tz_west = now.get_timezone_offset();
        let tz_east_min = if tz_west.is_finite() {
            let mins = -(tz_west.round() as i32);
            (-720..=840).contains(&mins).then_some(mins)
        } else {
            None
        };
        Some(((ms / 1000.0) as i64, tz_east_min))
    }
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
fn viewport_is_landscape() -> bool {
    let global = js_sys::global();
    let width = js_sys::Reflect::get(&global, &wasm_bindgen::JsValue::from_str("innerWidth"))
        .ok()
        .and_then(|value| value.as_f64())
        .unwrap_or(0.0);
    let height = js_sys::Reflect::get(&global, &wasm_bindgen::JsValue::from_str("innerHeight"))
        .ok()
        .and_then(|value| value.as_f64())
        .unwrap_or(0.0);
    width > 0.0 && height > 0.0 && (width / height) >= 1.15
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() -> Result<(), wasm_bindgen::JsValue> {
    days_of_the_broken_bridge_core::set_host_clock(Some(wasm_clock_bridge::wasm_wall_clock));
    let mut options = mp_web::WebOptions::default();
    if viewport_is_landscape() {
        options.manifest_path = "mp_web_desktop.json".to_owned();
    }
    mp_web::start_2d_with_options(DaysOfTheBrokenBridge, options)
}
