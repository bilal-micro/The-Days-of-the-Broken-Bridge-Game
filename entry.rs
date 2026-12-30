//! Compiled cdylib entry: Android player host and browser WebAssembly start.

pub use days_of_the_broken_bridge_core::DaysOfTheBrokenBridge;

#[cfg(target_os = "android")]
mod android_clock_bridge {
    use std::sync::Arc;

    use days_of_the_broken_bridge_core::{DaysOfTheBrokenBridge, set_host_clock};
    use mp_runtime::prelude::*;

    fn android_wall_clock() -> Option<(i64, Option<i32>)> {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()?
            .as_secs();
        i64::try_from(secs).ok().map(|s| (s, None))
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
        #[wasm_bindgen(js_namespace = Date, js_name = now)]
        fn js_date_now() -> f64;
    }

    pub fn wasm_wall_clock() -> Option<(i64, Option<i32>)> {
        let ms = js_date_now();
        if !ms.is_finite() || ms < 0.0 {
            return None;
        }
        Some(((ms / 1000.0) as i64, None))
    }
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() -> Result<(), wasm_bindgen::JsValue> {
    days_of_the_broken_bridge_core::set_host_clock(Some(wasm_clock_bridge::wasm_wall_clock));
    mp_web::start_2d(DaysOfTheBrokenBridge)
}
