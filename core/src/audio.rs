//! Soft procedural background music (3 crossfaded moods) and a single subtle
//! Stardew-style dialogue typing blip via MindPalace's zero-alloc synth.
//!
//! No character voices, TTS, or recorded voice clips are used or loaded.
use mp_runtime::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MusicMood {
    Calm,
    Tension,
    Climax,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    TypeBlip,
    Advance,
    Choose,
    Page,
    Tap,
    WatchTick,
    WatchTickUrgent,
    WatchHeartbeat,
    WatchTimeout,
}

pub struct Ambience {
    current: MusicMood,
    target: MusicMood,
    crossfade: f32, // 0.0 = current, 1.0 = target
    tick: u32,
    phrase_step: usize,
}

pub fn set_muted(app: &mut GameApp, muted: bool) {
    if let Some(audio) = app.audio_mut() {
        let _ = audio.set_master_gain(if muted { 0.0 } else { 0.65 });
    }
}

fn emit_music(
    app: &mut GameApp,
    waveform: Waveform,
    f0: f32,
    duration: f32,
    gain: f32,
    adsr: Adsr,
) {
    if gain <= 0.0005 {
        return;
    }
    let Some(audio) = app.audio_mut() else {
        return;
    };
    let note = SynthNote::new(waveform, f0, duration, gain).with_adsr(adsr);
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
    let Some(audio) = app.audio_mut() else {
        return;
    };
    let note = SynthNote::new(waveform, f0, duration, gain)
        .with_slide(f1)
        .with_adsr(adsr);
    let _ = audio.play_note(note, AudioBus::Sfx);
}

const PAD_ENV: Adsr = Adsr {
    attack_s: 0.45,
    decay_s: 0.35,
    sustain: 0.42,
    release_s: 1.4,
};
const PLUCK_ENV: Adsr = Adsr {
    attack_s: 0.035,
    decay_s: 0.28,
    sustain: 0.14,
    release_s: 0.85,
};
const BLIP_ENV: Adsr = Adsr {
    attack_s: 0.006,
    decay_s: 0.022,
    sustain: 0.05,
    release_s: 0.03,
};
const CLICK_ENV: Adsr = Adsr {
    attack_s: 0.006,
    decay_s: 0.03,
    sustain: 0.1,
    release_s: 0.07,
};
const STAMP_ENV: Adsr = Adsr {
    attack_s: 0.004,
    decay_s: 0.05,
    sustain: 0.06,
    release_s: 0.14,
};

// Slow, contemplative, non-vocal acoustic phrasing (0.0 = rest / breathing room).
// D minor / Hijaz-touched nostalgic intervals suited for 1960s rural Egypt.
const CALM_MELODY: [f32; 8] = [293.66, 0.0, 349.23, 0.0, 329.63, 293.66, 0.0, 261.63];
const CALM_BASS: [f32; 4] = [146.83, 0.0, 110.00, 0.0];

const TENSION_MELODY: [f32; 8] = [220.00, 0.0, 233.08, 0.0, 207.65, 0.0, 196.00, 0.0];
const TENSION_BASS: [f32; 4] = [110.00, 0.0, 103.83, 0.0];

const CLIMAX_MELODY: [f32; 8] = [293.66, 0.0, 311.13, 293.66, 0.0, 233.08, 220.00, 0.0];
const CLIMAX_BASS: [f32; 4] = [146.83, 110.00, 116.54, 0.0];

fn mood_for_scene(scene_idx: usize) -> MusicMood {
    match scene_idx {
        0..=6 | 19.. => MusicMood::Calm,
        16 | 18 => MusicMood::Climax,
        _ => MusicMood::Tension,
    }
}

impl Ambience {
    pub fn for_title() -> Self {
        Self {
            current: MusicMood::Calm,
            target: MusicMood::Calm,
            crossfade: 1.0,
            tick: 0,
            phrase_step: 0,
        }
    }

    pub fn for_scene(&mut self, scene_idx: usize) {
        self.transition_to(mood_for_scene(scene_idx));
    }

    pub fn for_ending(&mut self) {
        self.transition_to(MusicMood::Calm);
    }

    pub fn transition_to(&mut self, next: MusicMood) {
        if next != self.target {
            if self.crossfade >= 0.5 {
                self.current = self.target;
            }
            self.target = next;
            self.crossfade = 0.0;
        }
    }

    pub fn cue(&mut self, app: &mut GameApp, cue: Cue, muted: bool) {
        if muted {
            return;
        }
        match cue {
            // Single ultra-subtle Stardew-style dialogue blip (same for every speaker).
            Cue::TypeBlip => cue_emit(app, Waveform::Sine, 410.0, 385.0, 0.032, 0.012, BLIP_ENV),
            Cue::Advance => cue_emit(
                app,
                Waveform::Triangle,
                460.0,
                390.0,
                0.04,
                0.018,
                CLICK_ENV,
            ),
            Cue::Choose => cue_emit(
                app,
                Waveform::Triangle,
                165.0,
                110.0,
                0.11,
                0.045,
                STAMP_ENV,
            ),
            Cue::Page => cue_emit(
                app,
                Waveform::Triangle,
                330.0,
                290.0,
                0.07,
                0.016,
                CLICK_ENV,
            ),
            Cue::Tap => cue_emit(app, Waveform::Sine, 520.0, 490.0, 0.028, 0.014, CLICK_ENV),
            Cue::WatchTick => cue_emit(
                app,
                Waveform::Triangle,
                1450.0,
                1180.0,
                0.02,
                0.018,
                CLICK_ENV,
            ),
            Cue::WatchTickUrgent => cue_emit(
                app,
                Waveform::Triangle,
                1980.0,
                1560.0,
                0.024,
                0.032,
                STAMP_ENV,
            ),
            Cue::WatchHeartbeat => {
                cue_emit(app, Waveform::Sine, 72.0, 54.0, 0.13, 0.055, STAMP_ENV)
            }
            Cue::WatchTimeout => cue_emit(app, Waveform::Sine, 196.0, 128.0, 0.38, 0.07, PAD_ENV),
        }
    }

    fn play_mood_step(&self, app: &mut GameApp, mood: MusicMood, weight: f32) {
        if weight <= 0.02 {
            return;
        }
        let step = self.phrase_step;
        let (mel, bass, mel_gain, bass_gain, dur) = match mood {
            MusicMood::Calm => (
                CALM_MELODY[step % CALM_MELODY.len()],
                CALM_BASS[(step / 2) % CALM_BASS.len()],
                0.022,
                0.018,
                1.65,
            ),
            MusicMood::Tension => (
                TENSION_MELODY[step % TENSION_MELODY.len()],
                TENSION_BASS[(step / 2) % TENSION_BASS.len()],
                0.018,
                0.020,
                1.9,
            ),
            MusicMood::Climax => (
                CLIMAX_MELODY[step % CLIMAX_MELODY.len()],
                CLIMAX_BASS[(step / 2) % CLIMAX_BASS.len()],
                0.024,
                0.022,
                1.45,
            ),
        };
        if step.is_multiple_of(2) && bass > 0.0 {
            emit_music(
                app,
                Waveform::Sine,
                bass,
                dur * 1.9,
                bass_gain * weight,
                PAD_ENV,
            );
        }
        if mel > 0.0 {
            emit_music(
                app,
                Waveform::Triangle,
                mel,
                dur,
                mel_gain * weight,
                PLUCK_ENV,
            );
        }
    }

    pub fn tick(&mut self, app: &mut GameApp, muted: bool) {
        if muted {
            return;
        }
        self.tick = self.tick.wrapping_add(1);

        // Smooth ~2.0s crossfade at 60 Hz when switching between moods.
        if self.crossfade < 1.0 {
            self.crossfade = (self.crossfade + (1.0 / 120.0)).min(1.0);
            if self.crossfade >= 1.0 {
                self.current = self.target;
            }
        }

        // Slow contemplative beat (every ~1.5s = 90 ticks) with built-in rests.
        if self.tick == 1 || self.tick.is_multiple_of(90) {
            if self.current == self.target {
                self.play_mood_step(app, self.target, 1.0);
            } else {
                self.play_mood_step(app, self.current, 1.0 - self.crossfade);
                self.play_mood_step(app, self.target, self.crossfade);
            }
            self.phrase_step = self.phrase_step.wrapping_add(1);
        }
    }
}
