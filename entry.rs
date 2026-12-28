//! Compiled cdylib entry: Android player host and browser WebAssembly start.

pub use days_of_the_broken_bridge_core::DaysOfTheBrokenBridge;

#[cfg(target_os = "android")]
mp_player_host::android_entry!(DaysOfTheBrokenBridge);

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() -> Result<(), wasm_bindgen::JsValue> {
    mp_web::start_2d(DaysOfTheBrokenBridge)
}
