//! Procedural ambient soundscapes and UI cues via MindPalace's zero-alloc synth.
use mp_runtime::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AmbienceKind {
    Rain,
    Indoor,
    Telegraph,
    Clock,
    Wind,
    Fire,
    Drone,
    Steam,
    Arrival,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Advance,
    Choose,
    Page,
    Tap,
}

pub struct Ambience {
    kind: AmbienceKind,
    tick: u32,
    intro_pending: bool,
}

pub fn set_muted(app: &mut GameApp, muted: bool) {
    if let Some(audio) = app.audio_mut() {
        let _ = audio.set_master_gain(if muted { 0.0 } else { 0.9 });
    }
}

fn emit(
    app: &mut GameApp,
    waveform: Waveform,
    f0: f32,
    f1: f32,
    duration: f32,
    gain: f32,
    adsr: Adsr,
) {
    let Some(audio) = app.audio_mut() else { return };
    let note = SynthNote::new(waveform, f0, duration, gain)
        .with_slide(f1)
        .with_adsr(adsr);
    let _ = audio.play_note(note, AudioBus::Music);
}

fn cue_emit(
    app: &mut GameApp,
    waveform: Waveform,
    f0: f32,
    f1: f32,
    duration: f32,
    gain: f32,
    adsr: Adsr,
) {
    let Some(audio) = app.audio_mut() else { return };
    let note = SynthNote::new(waveform, f0, duration, gain)
        .with_slide(f1)
        .with_adsr(adsr);
    let _ = audio.play_note(note, AudioBus::Sfx);
}

const SOFT: Adsr = Adsr {
    attack_s: 0.02,
    decay_s: 0.12,
    sustain: 0.35,
    release_s: 0.35,
};
const CLICK: Adsr = Adsr {
    attack_s: 0.004,
    decay_s: 0.03,
    sustain: 0.15,
    release_s: 0.06,
};
const STAMP: Adsr = Adsr {
    attack_s: 0.002,
    decay_s: 0.05,
    sustain: 0.05,
    release_s: 0.12,
};

impl Ambience {
    pub fn for_title() -> Self {
        Self {
            kind: AmbienceKind::Drone,
            tick: 0,
            intro_pending: true,
        }
    }

    pub fn for_scene(scene_idx: usize) -> Self {
        let kind = match scene_idx {
            0 => AmbienceKind::Rain,
            1 => AmbienceKind::Indoor,
            2 => AmbienceKind::Telegraph,
            3 => AmbienceKind::Clock,
            4 => AmbienceKind::Clock,
            5 => AmbienceKind::Wind,
            6 => AmbienceKind::Telegraph,
            7 => AmbienceKind::Wind,
            8 => AmbienceKind::Clock,
            9 => AmbienceKind::Wind,
            10 => AmbienceKind::Clock,
            11 => AmbienceKind::Telegraph,
            12 => AmbienceKind::Clock,
            13 => AmbienceKind::Wind,
            14 => AmbienceKind::Steam,
            15 => AmbienceKind::Fire,
            16 => AmbienceKind::Wind,
            17 => AmbienceKind::Fire,
            18 => AmbienceKind::Arrival,
            _ => AmbienceKind::Drone,
        };
        Self {
            kind,
            tick: 0,
            intro_pending: scene_idx == 0 || scene_idx == 18,
        }
    }

    pub fn for_ending(_ending: u8) -> Self {
        Self {
            kind: AmbienceKind::Drone,
            tick: 0,
            intro_pending: true,
        }
    }

    pub fn cue(&mut self, app: &mut GameApp, cue: Cue, muted: bool) {
        if muted {
            return;
        }
        match cue {
            Cue::Advance => cue_emit(app, Waveform::Triangle, 520.0, 430.0, 0.045, 0.025, CLICK),
            Cue::Choose => {
                cue_emit(app, Waveform::Triangle, 140.0, 90.0, 0.12, 0.10, STAMP);
                cue_emit(app, Waveform::Noise, 600.0, 300.0, 0.09, 0.035, CLICK);
            }
            Cue::Page => cue_emit(app, Waveform::Noise, 900.0, 420.0, 0.14, 0.03, CLICK),
            Cue::Tap => cue_emit(app, Waveform::Sine, 660.0, 620.0, 0.03, 0.02, CLICK),
        }
    }

    pub fn tick(&mut self, app: &mut GameApp, muted: bool) {
        if muted {
            return;
        }
        self.tick = self.tick.wrapping_add(1);
        let t = self.tick;
        if self.intro_pending {
            self.intro_pending = false;
            match self.kind {
                AmbienceKind::Rain | AmbienceKind::Arrival => {
                    emit(app, Waveform::Sine, 480.0, 300.0, 1.9, 0.075, SOFT);
                }
                AmbienceKind::Drone => {
                    emit(app, Waveform::Sine, 98.0, 98.0, 4.0, 0.035, SOFT);
                }
                AmbienceKind::Fire => {
                    emit(app, Waveform::Noise, 240.0, 120.0, 1.4, 0.04, SOFT);
                }
                _ => {}
            }
        }
        match self.kind {
            AmbienceKind::Rain => {
                if t % 48 == 0 {
                    emit(app, Waveform::Noise, 420.0, 260.0, 0.5, 0.012, SOFT);
                }
                if t % 180 == 30 {
                    emit(app, Waveform::Sine, 210.0, 190.0, 2.4, 0.018, SOFT);
                }
            }
            AmbienceKind::Indoor | AmbienceKind::Clock => {
                if t % 90 == 0 {
                    emit(app, Waveform::Triangle, 880.0, 820.0, 0.035, 0.028, CLICK);
                }
            }
            AmbienceKind::Telegraph => {
                if t % 90 == 0 {
                    emit(app, Waveform::Triangle, 860.0, 820.0, 0.035, 0.022, CLICK);
                }
                if t % 240 == 40 {
                    emit(app, Waveform::Square, 920.0, 920.0, 0.045, 0.022, CLICK);
                    emit(app, Waveform::Square, 1240.0, 1240.0, 0.035, 0.018, CLICK);
                    emit(app, Waveform::Square, 920.0, 920.0, 0.055, 0.02, CLICK);
                }
            }
            AmbienceKind::Wind => {
                if t % 130 == 10 {
                    emit(app, Waveform::Noise, 190.0, 140.0, 1.8, 0.024, SOFT);
                }
            }
            AmbienceKind::Fire => {
                if t % 18 == 0 {
                    emit(app, Waveform::Noise, 340.0, 180.0, 0.12, 0.035, CLICK);
                }
                if t % 75 == 20 {
                    emit(app, Waveform::Sine, 104.0, 96.0, 0.9, 0.022, SOFT);
                }
            }
            AmbienceKind::Drone => {
                if t % 210 == 0 {
                    emit(app, Waveform::Sine, 98.0, 98.0, 4.0, 0.032, SOFT);
                }
                if t % 420 == 120 {
                    emit(app, Waveform::Sine, 146.8, 146.8, 3.2, 0.018, SOFT);
                }
            }
            AmbienceKind::Steam => {
                if t % 150 == 20 {
                    emit(app, Waveform::Noise, 180.0, 130.0, 1.4, 0.02, SOFT);
                }
                if t % 200 == 60 {
                    emit(app, Waveform::Sine, 320.0, 270.0, 0.8, 0.025, SOFT);
                }
            }
            AmbienceKind::Arrival => {
                if t % 600 == 60 {
                    emit(app, Waveform::Sine, 480.0, 310.0, 1.8, 0.07, SOFT);
                }
                if t % 140 == 10 {
                    emit(app, Waveform::Noise, 180.0, 140.0, 1.5, 0.02, SOFT);
                }
            }
        }
    }
}
