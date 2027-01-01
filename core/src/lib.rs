//! Days of the Broken Bridge.
//!
//! A deterministic 1960s Egyptian realist interactive narrative built on
//! MindPalace Engine. All Arabic strings are pre-shaped at build time and
//! rendered through a single baked MSDF font.
mod art;
mod audio;
mod endings_gallery;
mod generated;
mod layout;
mod rtl;
mod runtime;
mod settings;
mod state;
mod storage;
mod story_engine;
mod tension;
mod timer;
mod ui;
mod world;

#[cfg(test)]
mod art_tests;
#[cfg(test)]
mod crisis_runtime_tests;
#[cfg(test)]
mod crisis_tests;
#[cfg(test)]
mod tests;

use std::cell::RefCell;
use std::sync::RwLock;

use mp_runtime::prelude::*;

use runtime::Runtime;

/// Optional host-provided wall-clock callback returning `(unix_seconds, optional_tz_offset_minutes)`.
/// Invoked strictly at the persistence boundary when committing a reached ending to `am_meta`.
pub type HostClockFn = fn() -> Option<(i64, Option<i32>)>;

static HOST_CLOCK: RwLock<Option<HostClockFn>> = RwLock::new(None);

/// Register or clear the host wall-clock provider outside the deterministic 60 Hz tick.
pub fn set_host_clock(clock: Option<HostClockFn>) {
    if let Ok(mut guard) = HOST_CLOCK.write() {
        *guard = clock;
    }
}

pub(crate) fn host_clock_now() -> Option<(i64, Option<i32>)> {
    HOST_CLOCK.read().ok().and_then(|g| *g).and_then(|f| f())
}

thread_local! {
    static RUNTIME: RefCell<Option<Runtime>> = const { RefCell::new(None) };
}

#[derive(Default)]
pub struct DaysOfTheBrokenBridge;

impl GamePlugin for DaysOfTheBrokenBridge {
    fn register(&self, app: &mut GameApp) {
        // The authored scene opens on the title screen: hide gameplay world
        // layers immediately so tick-0 snapshots are already clean.
        world::set_dialogue_visible(app, false);
        world::hide_notify(app);
        world::show_portrait(app, "", 0);
        world::fade_overlay(app, 0.0);

        let mut rt = Runtime::new(app);
        ui::sync(app, &rt);
        rt.ui_dirty = false;
        RUNTIME.with(|cell| {
            *cell.borrow_mut() = Some(rt);
        });
        app.add_fixed_system(FixedStage::Update, runtime_tick);
    }

    fn audio_bank(&self) -> Option<Arc<ClipBank>> {
        Some(ClipBank::new().into_shared())
    }

    fn on_back_press(&self, app: &mut GameApp) -> bool {
        RUNTIME.with(|cell| {
            if let Some(rt) = cell.borrow_mut().as_mut()
                && rt.handle_back_press(app)
            {
                app.consume_back_press();
                ui::sync(app, rt);
                rt.ui_dirty = false;
                return true;
            }
            false
        })
    }
}

fn runtime_tick(app: &mut GameApp) {
    RUNTIME.with(|cell| {
        if let Some(rt) = cell.borrow_mut().as_mut() {
            rt.tick(app);
        }
    });
}
