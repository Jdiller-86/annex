//! Every sound is synthesized here from oscillators and filtered noise.
//! The game writes a few levels and cues. The audio callback owns the voices
//! and never waits for the game.
use std::sync::{
    Arc,
    atomic::{AtomicU32, Ordering::Relaxed},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Click,
    Build,
    Zone,
    Clear,
    Error,
    Milestone,
    Warning,
}
const CUES: [Cue; 7] = [
    Cue::Click,
    Cue::Build,
    Cue::Zone,
    Cue::Clear,
    Cue::Error,
    Cue::Milestone,
    Cue::Warning,
];

/// Continuous levels from zero to one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Scene {
    pub music: f32,
    pub effects: f32,
    pub ambience: f32,
    /// Street noise near the camera.
    pub city: f32,
    /// Open country and height.
    pub wind: f32,
    pub rain: f32,
    pub night: f32,
}

#[derive(Default)]
struct Shared {
    levels: [AtomicU32; 7],
    // A counter per cue. The callback plays whatever it has not heard yet.
    cues: [AtomicU32; 7],
}

pub struct Sound {
    shared: Arc<Shared>,
    #[cfg(any(windows, target_os = "macos"))]
    _stream: Option<cpal::Stream>,
}
impl Default for Sound {
    /// Silent. Captures, tests and benchmarks never open a device.
    fn default() -> Self {
        Self {
            shared: Default::default(),
            #[cfg(any(windows, target_os = "macos"))]
            _stream: None,
        }
    }
}

impl Sound {
    pub fn play(&self, cue: Cue) {
        self.shared.cues[cue as usize].fetch_add(1, Relaxed);
    }
    pub fn set(&self, s: Scene) {
        let values = [
            s.music, s.effects, s.ambience, s.city, s.wind, s.rain, s.night,
        ];
        for (level, value) in self.shared.levels.iter().zip(values) {
            level.store(value.clamp(0., 1.).to_bits(), Relaxed);
        }
    }

    #[cfg(any(windows, target_os = "macos"))]
    pub fn open() -> Self {
        use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
        let shared = Arc::<Shared>::default();
        let stream = (|| {
            let device = cpal::default_host().default_output_device()?;
            let supported = device.default_output_config().ok()?;
            if supported.sample_format() != cpal::SampleFormat::F32 {
                return None;
            }
            let config = supported.config();
            let channels = config.channels as usize;
            let mut synth = Synth::new(shared.clone(), config.sample_rate as f32);
            let stream = device
                .build_output_stream(
                    config,
                    move |out: &mut [f32], _: &cpal::OutputCallbackInfo| {
                        for frame in out.chunks_mut(channels) {
                            let [l, r] = synth.next();
                            for (i, sample) in frame.iter_mut().enumerate() {
                                *sample = match (channels, i) {
                                    (1, _) => 0.5 * (l + r),
                                    (_, 0) => l,
                                    (_, 1) => r,
                                    _ => 0.,
                                };
                            }
                        }
                    },
                    |error| eprintln!("Audio: {error}"),
                    None,
                )
                .ok()?;
            stream.play().ok()?;
            Some(stream)
        })();
        if stream.is_none() {
            eprintln!("No audio output. Playing silently.");
        }
        Self {
            shared,
            _stream: stream,
        }
    }
    /// The Linux package has no audio library dependency.
    #[cfg(not(any(windows, target_os = "macos")))]
    pub fn open() -> Self {
        Self::default()
    }
}

#[derive(Clone, Copy)]
struct Voice {
    freq: f32,
    gain: f32,
    delay: f32,
    attack: f32,
    decay: f32,
    pan: f32,
    noise: f32,
    music: bool,
    age: f32,
    phase: f32,
}

struct Synth {
    shared: Arc<Shared>,
    dt: f32,
    seed: u32,
    heard: [u32; 7],
    levels: [f32; 7],
    voices: Vec<Voice>,
    low: [[f32; 2]; 4],
    gust: f32,
    clock: f32,
    chord: usize,
    next_note: f32,
    chirp: f32,
    echo: Vec<[f32; 2]>,
    cursor: usize,
}

// A slow progression in D major. Each chord offers a few open voicings.
const CHORDS: [[f32; 5]; 6] = [
    [73.42, 146.83, 220.00, 293.66, 369.99],
    [98.00, 146.83, 246.94, 293.66, 440.00],
    [61.74, 123.47, 220.00, 293.66, 369.99],
    [82.41, 164.81, 246.94, 293.66, 392.00],
    [98.00, 196.00, 246.94, 369.99, 493.88],
    [110.00, 164.81, 220.00, 277.18, 440.00],
];

impl Synth {
    fn new(shared: Arc<Shared>, rate: f32) -> Self {
        Self {
            heard: std::array::from_fn(|i| shared.cues[i].load(Relaxed)),
            shared,
            dt: 1. / rate.max(8000.),
            seed: 0x9e37_79b9,
            levels: [0.; 7],
            voices: Vec::with_capacity(64),
            low: [[0.; 2]; 4],
            gust: 0.,
            clock: 0.,
            chord: 0,
            next_note: 2.,
            chirp: 0.,
            echo: vec![[0.; 2]; (rate * 0.43) as usize + 1],
            cursor: 0,
        }
    }
    fn random(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as f32 / u32::MAX as f32
    }
    fn voice(&mut self, freq: f32, gain: f32, delay: f32, attack: f32, decay: f32) -> &mut Voice {
        // Drop the oldest voice instead of allocating in the callback.
        if self.voices.len() == 64 {
            self.voices.remove(0);
        }
        self.voices.push(Voice {
            freq,
            gain,
            delay,
            attack,
            decay,
            pan: 0.5,
            noise: 0.,
            music: false,
            age: 0.,
            phase: 0.,
        });
        self.voices.last_mut().unwrap()
    }
    fn cue(&mut self, cue: Cue) {
        match cue {
            Cue::Click => {
                self.voice(880., 0.05, 0., 0.001, 0.028);
            }
            Cue::Build => {
                self.voice(92., 0.30, 0., 0.003, 0.11);
                self.voice(900., 0.09, 0., 0.001, 0.05).noise = 1.;
                self.voice(440., 0.05, 0.07, 0.004, 0.16);
            }
            Cue::Zone => {
                for (i, f) in [392., 493.88].into_iter().enumerate() {
                    self.voice(f, 0.07, i as f32 * 0.06, 0.004, 0.14);
                }
            }
            Cue::Clear => {
                self.voice(70., 0.26, 0., 0.003, 0.16);
                self.voice(400., 0.16, 0., 0.002, 0.19).noise = 1.;
            }
            Cue::Error => {
                self.voice(174.6, 0.10, 0., 0.006, 0.10);
                self.voice(146.8, 0.10, 0.10, 0.006, 0.14);
            }
            Cue::Milestone => {
                for (i, f) in [293.66, 369.99, 440., 587.33, 739.99]
                    .into_iter()
                    .enumerate()
                {
                    self.voice(f, 0.12, i as f32 * 0.11, 0.008, 0.95);
                }
            }
            Cue::Warning => {
                self.voice(329.6, 0.12, 0., 0.01, 0.35);
                self.voice(261.6, 0.12, 0.22, 0.01, 0.55);
            }
        }
    }
    fn compose(&mut self) {
        // Sparse plucks over a held chord, with rests between phrases.
        let chord = CHORDS[self.chord % CHORDS.len()];
        if self.random() < 0.24 {
            self.chord += 1 + (self.random() * 2.) as usize;
            let chord = CHORDS[self.chord % CHORDS.len()];
            for (i, f) in chord.into_iter().take(3).enumerate() {
                let v = self.voice(f, 0.050 / (1. + i as f32 * 0.4), 0., 2.6, 5.2);
                v.pan = 0.32 + 0.18 * i as f32;
                v.music = true;
            }
            self.next_note = 2.2 + self.random() * 2.6;
        } else {
            let pick = 2 + (self.random() * 3.) as usize;
            let octave = if self.random() > 0.72 { 2. } else { 1. };
            let gain = 0.030 + 0.022 * self.random();
            let pan = 0.25 + self.random() * 0.5;
            let v = self.voice(chord[pick.min(4)] * octave, gain, 0., 0.012, 1.9);
            v.pan = pan;
            v.music = true;
            self.next_note = [0.62, 1.24, 1.86, 3.1][(self.random() * 3.99) as usize];
        }
    }
    fn next(&mut self) -> [f32; 2] {
        let dt = self.dt;
        for i in 0..7 {
            let target = f32::from_bits(self.shared.levels[i].load(Relaxed));
            self.levels[i] += (target - self.levels[i]) * dt * 2.2;
        }
        let [music, effects, ambience, city, wind, rain, night] = self.levels;
        for cue in CUES {
            let n = self.shared.cues[cue as usize].load(Relaxed);
            if n != self.heard[cue as usize] {
                self.heard[cue as usize] = n;
                if effects > 0.001 {
                    self.cue(cue);
                }
            }
        }
        self.clock += dt;
        if self.clock > 4096. {
            self.clock -= 4096.;
        }
        self.next_note -= dt;
        if self.next_note <= 0. {
            if music > 0.01 {
                self.compose();
            } else {
                self.next_note = 1.;
            }
        }
        // Brown rumble, a breathing band of wind and bright rain.
        let mut out = [0.; 2];
        self.gust += (self.random() - 0.5 - self.gust * 0.00004) * dt.sqrt() * 0.05;
        self.gust = self.gust.clamp(-1., 1.);
        for (side, sample) in out.iter_mut().enumerate() {
            let n = self.random() * 2. - 1.;
            let mut pass = |i: usize, hz: f32| {
                let k = (hz * std::f32::consts::TAU * dt).min(0.9);
                self.low[i][side] += (n - self.low[i][side]) * k;
                self.low[i][side]
            };
            let rumble = pass(0, 95.) * 4.2;
            let hum = pass(1, 420.) - pass(0, 95.);
            let body = pass(2, 900.);
            let bright = n - pass(3, 5200.);
            *sample += ambience
                * (city * (rumble * 0.10 + hum * 0.16)
                    + wind * body * (0.10 + 0.05 * self.gust)
                    + rain * (bright * 0.055 + body * 0.12));
        }
        // Crickets on clear country nights.
        self.chirp = (self.chirp + dt) % 1.35;
        if night > 0.01 && self.chirp < 0.32 {
            let pulse = ((self.chirp * 28.).fract() - 0.5).abs() * 2.;
            let tone = (self.clock * 4150. * std::f32::consts::TAU).sin();
            let level = tone * pulse * pulse * night * ambience * 0.010;
            out[0] += level;
            out[1] += level * 0.55;
        }
        let mut i = 0;
        let mut send = [0.; 2];
        while i < self.voices.len() {
            let noise = self.random() * 2. - 1.;
            let v = &mut self.voices[i];
            if v.delay > 0. {
                v.delay -= dt;
                i += 1;
                continue;
            }
            v.age += dt;
            let fall = (-(v.age - v.attack).max(0.) / v.decay * 2.6).exp();
            if v.age > v.attack && fall < 0.0012 {
                self.voices.swap_remove(i);
                continue;
            }
            v.phase = (v.phase + v.freq * dt).fract();
            let turn = v.phase * std::f32::consts::TAU;
            let tone = turn.sin() + 0.22 * (turn * 2.).sin() * fall + 0.07 * (turn * 3.).sin();
            let level =
                (v.age / v.attack).min(1.) * fall * v.gain * if v.music { music } else { effects };
            let s = (tone + (noise - tone) * v.noise) * level;
            let stereo = [s * (1. - v.pan) * 1.4, s * v.pan * 1.4];
            for k in 0..2 {
                out[k] += stereo[k];
                send[k] += stereo[k] * if v.music { 0.5 } else { 0.16 };
            }
            i += 1;
        }
        let tail = self.echo[self.cursor];
        // Cross the sides on every repeat for a wider room.
        self.echo[self.cursor] = [send[0] + tail[1] * 0.46, send[1] + tail[0] * 0.46];
        self.cursor = (self.cursor + 1) % self.echo.len();
        std::array::from_fn(|k| (out[k] + tail[k] * 0.55).tanh())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(sound: &Sound, seconds: f32) -> Vec<[f32; 2]> {
        let mut synth = Synth::new(sound.shared.clone(), 48_000.);
        synth.heard = [0; 7];
        (0..(seconds * 48_000.) as usize)
            .map(|_| synth.next())
            .collect()
    }
    fn rms(x: &[[f32; 2]]) -> f32 {
        (x.iter().map(|s| s[0] * s[0] + s[1] * s[1]).sum::<f32>() / x.len() as f32).sqrt()
    }

    #[test]
    fn silence_is_silent_and_a_full_mix_never_clips_or_drifts() {
        let sound = Sound::default();
        assert_eq!(rms(&render(&sound, 1.)), 0.);
        sound.set(Scene {
            music: 1.,
            effects: 1.,
            ambience: 1.,
            city: 1.,
            wind: 1.,
            rain: 1.,
            night: 1.,
        });
        for cue in CUES {
            sound.play(cue);
        }
        let mix = render(&sound, 20.);
        assert!(mix.iter().flatten().all(|v| v.is_finite() && v.abs() < 0.9));
        let level = rms(&mix[48_000 * 4..]);
        assert!((0.01..0.35).contains(&level), "{level}");
        let mean = mix.iter().map(|s| s[0]).sum::<f32>() / mix.len() as f32;
        assert!(mean.abs() < 0.01, "{mean}");
    }

    #[test]
    fn each_cue_is_heard_once_and_ends() {
        for cue in CUES {
            let sound = Sound::default();
            sound.set(Scene {
                effects: 1.,
                ..Default::default()
            });
            let mut synth = Synth::new(sound.shared.clone(), 48_000.);
            synth.levels[1] = 1.;
            sound.play(cue);
            let samples: Vec<_> = (0..48_000 * 6).map(|_| synth.next()).collect();
            assert!(rms(&samples[..12_000]) > 0.002, "{cue:?}");
            assert!(rms(&samples[48_000 * 5..]) < 0.0005, "{cue:?}");
        }
    }
}
