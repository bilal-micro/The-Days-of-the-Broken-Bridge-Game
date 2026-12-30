//! «أيام الجسر المقطوع» — Days of the Broken Bridge.
//!
//! A deterministic 1960s Egyptian realist interactive narrative built on
//! MindPalace Engine. All Arabic strings are pre-shaped at build time and
//! rendered through a single baked MSDF font.
mod audio;
mod generated;
mod rtl;
mod runtime;
mod state;
mod storage;
mod story_engine;
mod tension;
mod timer;
mod ui;
mod world;

#[cfg(test)]
mod crisis_runtime_tests;
#[cfg(test)]
mod crisis_tests;
#[cfg(test)]
mod tests;

use std::cell::RefCell;

use mp_runtime::prelude::*;

use runtime::Runtime;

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
}

fn runtime_tick(app: &mut GameApp) {
    RUNTIME.with(|cell| {
        if let Some(rt) = cell.borrow_mut().as_mut() {
            rt.tick(app);
        }
    });
}
