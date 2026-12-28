//! Generated Android cdylib entry. Game logic lives in `days-of-the-broken-bridge-core`.

pub use days_of_the_broken_bridge_core::DaysOfTheBrokenBridge;

#[cfg(target_os = "android")]
mp_player_host::android_entry!(DaysOfTheBrokenBridge);
