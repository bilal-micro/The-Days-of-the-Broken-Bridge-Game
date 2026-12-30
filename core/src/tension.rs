//! Dynamic visual tension: vignette/color grade, background/portrait dimming,
//! timer bar animation and damped micro-shake driven by the CrisisTimer.
use mp_runtime::prelude::*;
use mp_schema::SpriteRenderer;

use crate::generated::story_shaped as story;
use crate::timer::CrisisTimer;
use crate::world;

const BG_BASE: (f32, f32) = (540.0, 1200.0);
const PORTRAIT_BASE: (f32, f32) = (540.0, 735.0);
const TIMER_TRACK_X: f32 = 540.0;
const TIMER_TRACK_Y: f32 = 1637.0;
const TIMER_TRACK_W: f32 = 880.0;
const TIMER_FILL_MAX_W: f32 = TIMER_TRACK_W - 6.0;
const TIMER_FILL_H: f32 = 8.0;

fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn profile_colors(p: story::TensionProfile) -> ([f32; 3], [f32; 3], [f32; 3]) {
    match p {
        story::TensionProfile::Amber => {
            ([0.28, 0.16, 0.08], [0.48, 0.12, 0.12], [0.55, 0.06, 0.06])
        }
        story::TensionProfile::Fire => ([0.32, 0.14, 0.05], [0.58, 0.16, 0.04], [0.72, 0.10, 0.04]),
    }
}

fn bar_color(u: f32, p: story::TensionProfile, pulse: f32) -> [f32; 3] {
    let brass = [0.784, 0.608, 0.329];
    let mid = match p {
        story::TensionProfile::Amber => [0.86, 0.46, 0.16],
        story::TensionProfile::Fire => [0.95, 0.42, 0.10],
    };
    let crimson = [0.788, 0.2, 0.2];
    let c = if u < 0.5 {
        lerp3(brass, mid, u / 0.5)
    } else {
        lerp3(mid, crimson, (u - 0.5) / 0.5)
    };
    let boost = 1.0 + 0.18 * pulse.clamp(0.0, 1.0);
    [
        (c[0] * boost).clamp(0.0, 1.0),
        (c[1] * boost).clamp(0.0, 1.0),
        (c[2] * boost).clamp(0.0, 1.0),
    ]
}

fn set_transform_xy(app: &mut GameApp, id: u64, x: f32, y: f32) {
    if let Ok(mut tr) = app.world_mut().get::<&mut Transform>(StableId::new(id)) {
        tr.x = x;
        tr.y = y;
    }
}

fn apply_mood_scrim(app: &mut GameApp, timer: &CrisisTimer) {
    let u = timer.urgency();
    let flash = timer.flash_alpha();
    if u <= 0.0001 && flash <= 0.0001 {
        if app
            .entity_material(StableId::new(world::ENTITY_MOOD_SCRIM))
            .is_some()
        {
            app.set_material_params(StableId::new(world::ENTITY_MOOD_SCRIM), [0.0; 16]);
            return;
        }
        if let Ok(mut shape) = app
            .world_mut()
            .get::<&mut ShapeSdf>(StableId::new(world::ENTITY_MOOD_SCRIM))
        {
            shape.fill = [0.0, 0.0, 0.0, 0.0];
            shape.border = [0.0, 0.0, 0.0, 0.0];
            shape.border_width = 0.0;
        }
        return;
    }
    let pulse = timer.pulse();
    let (stage1, stage2, flash_col) = profile_colors(timer.profile());
    let tint = lerp3(stage1, stage2, smooth((u - 0.35) / 0.55));
    let inner = 0.35 - 0.25 * u;
    let outer = 0.95 - 0.15 * u;
    let edge_alpha = 0.55 * u + 0.20 * pulse * if u > 0.5 { 1.0 } else { 0.0 };
    let center_alpha = 0.16 * u + 0.08 * pulse;
    let params = [
        tint[0],
        tint[1],
        tint[2],
        1.0,
        inner,
        outer,
        edge_alpha.clamp(0.0, 1.0),
        center_alpha.clamp(0.0, 1.0),
        flash_col[0],
        flash_col[1],
        flash_col[2],
        flash.clamp(0.0, 1.0),
        pulse.clamp(0.0, 1.0),
        0.0,
        0.0,
        0.0,
    ];
    if app
        .entity_material(StableId::new(world::ENTITY_MOOD_SCRIM))
        .is_some()
    {
        app.set_material_params(StableId::new(world::ENTITY_MOOD_SCRIM), params);
        return;
    }
    if let Ok(mut shape) = app
        .world_mut()
        .get::<&mut ShapeSdf>(StableId::new(world::ENTITY_MOOD_SCRIM))
    {
        shape.fill = [
            tint[0],
            tint[1],
            tint[2],
            (center_alpha + flash).clamp(0.0, 1.0),
        ];
        shape.border = [tint[0], tint[1], tint[2], edge_alpha.clamp(0.0, 1.0)];
        shape.border_width = 220.0;
    }
}

fn apply_timer_bar(app: &mut GameApp, timer: &CrisisTimer, shake: (f32, f32)) {
    let visible = timer.is_active() || timer.is_expired() || timer.is_recovering();
    let fade = if !visible {
        0.0
    } else if timer.is_recovering() {
        timer.urgency()
    } else {
        1.0
    };
    let (ox, oy) = shake;

    if let Ok(mut track) = app
        .world_mut()
        .get::<&mut ShapeSdf>(StableId::new(world::ENTITY_TIMER_TRACK))
    {
        track.fill = [0.24, 0.15, 0.09, 0.78 * fade];
        track.border = [0.36, 0.23, 0.13, 0.90 * fade];
    }
    set_transform_xy(
        app,
        world::ENTITY_TIMER_TRACK,
        TIMER_TRACK_X + ox,
        TIMER_TRACK_Y + oy,
    );

    let fraction = if timer.is_active() && !timer.is_expired() && timer.total() > 0.0 {
        (timer.remaining() / timer.total()).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let width = TIMER_FILL_MAX_W * fraction;
    let color = bar_color(timer.urgency(), timer.profile(), timer.pulse());
    let fill_alpha = if width >= 1.0 { fade } else { 0.0 };
    if let Ok(mut fill) = app
        .world_mut()
        .get::<&mut ShapeSdf>(StableId::new(world::ENTITY_TIMER_FILL))
    {
        fill.size = [width.max(1.0), TIMER_FILL_H];
        fill.fill = [color[0], color[1], color[2], fill_alpha];
        fill.border = [0.0, 0.0, 0.0, 0.0];
    }
    // Keep fill symmetrically centered inside the track around TIMER_TRACK_X.
    set_transform_xy(
        app,
        world::ENTITY_TIMER_FILL,
        TIMER_TRACK_X + ox,
        TIMER_TRACK_Y + oy,
    );
}

/// Apply the current timer-driven visual tension to the world entities.
pub fn apply_visual_tension(app: &mut GameApp, timer: &CrisisTimer) {
    let u = timer.urgency();
    let is_baseline = u <= 0.0001 && timer.flash_alpha() <= 0.0001;
    let shake = if is_baseline {
        (0.0, 0.0)
    } else {
        timer.shake_offset()
    };
    let (ox, oy) = shake;

    let bg_color = if is_baseline {
        [1.0, 1.0, 1.0, 1.0]
    } else {
        let dim = 1.0 - 0.15 * u;
        [
            dim.clamp(0.0, 1.0),
            (dim * (1.0 - 0.02 * u)).clamp(0.0, 1.0),
            (dim * (1.0 - 0.05 * u)).clamp(0.0, 1.0),
            1.0,
        ]
    };
    if let Ok(mut bg) = app
        .world_mut()
        .get::<&mut SpriteRenderer>(StableId::new(world::ENTITY_BG))
    {
        bg.color = bg_color;
    }
    set_transform_xy(app, world::ENTITY_BG, BG_BASE.0 + ox, BG_BASE.1 + oy);

    let portrait_alpha = app
        .world()
        .get::<&SpriteRenderer>(StableId::new(world::ENTITY_PORTRAIT))
        .map(|sp| sp.color[3])
        .unwrap_or(0.0);
    let portrait_color = if is_baseline {
        [1.0, 1.0, 1.0, portrait_alpha]
    } else {
        let p_dim = 1.0 - 0.10 * u;
        [
            p_dim.clamp(0.0, 1.0),
            (p_dim * (1.0 - 0.02 * u)).clamp(0.0, 1.0),
            (p_dim * (1.0 - 0.05 * u)).clamp(0.0, 1.0),
            portrait_alpha,
        ]
    };
    if let Ok(mut portrait) = app
        .world_mut()
        .get::<&mut SpriteRenderer>(StableId::new(world::ENTITY_PORTRAIT))
    {
        portrait.color = portrait_color;
    }
    set_transform_xy(
        app,
        world::ENTITY_PORTRAIT,
        PORTRAIT_BASE.0 + ox,
        PORTRAIT_BASE.1 + oy,
    );

    apply_mood_scrim(app, timer);
    apply_timer_bar(app, timer, shake);
}
