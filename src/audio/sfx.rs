//! Procedural sound effects: every sound is synthesised on the fly (a few
//! damped partials and filtered noise), so there are no sample files, and
//! each hit sounds a little different.

use super::out::Output;
use super::pack::{Clip, Cue};

const RATE: u32 = 44_100;
/// Sounds started in the last `WINDOW` seconds are counted against `MAX_VOICES`.
const WINDOW: f64 = 0.12;
const MAX_VOICES: usize = 6;

/// What made the sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sound {
    /// Two objects hitting. `size` is the larger one's size (px), `hard`
    /// 0 (soft, dull) ‥ 1 (bouncy, ringing).
    Hit {
        size: f32,
        hard: f32,
    },
    /// Something breaking.
    Shatter,
    /// Bomb tool.
    Boom,
    /// A shape spawned.
    Pop,
    /// A link or glue joint made.
    Snap,
    /// Grains poured.
    Pour,
    /// The knife slicing something.
    Slice,
    /// Something catching fire.
    Ignite,
    /// Wood crackling in a fire.
    Crackle,
    /// A fire put out by water.
    Hiss,
    /// A thruster's roar (played over and over while it works).
    Thrust,
    /// A cannon shot.
    Shot,
    /// Thunder after a lightning strike.
    Thunder,
    /// Sonic: jump, spin-dash rev, dash, skid, spring and ring.
    Jump,
    Rev,
    Dash,
    Skid,
    Spring,
    Ring,
    /// Game mode: Sonic hurt, his rings scattering, a star post, the boss hit.
    Hurt,
    Scatter,
    Post,
    Clang,
    /// Air running low underwater, and a breath from a bubble.
    Chime,
    Gulp,
    /// Turning super, and a giant ring's warp to a special stage.
    Transform,
    Warp,
    /// Special stage: a blue sphere caught, a bumper.
    Sphere,
    Bumper,
    /// A burst of broken static (Sonic.exe teleporting, appearing).
    Static,
    /// A low, slow laugh made of falling formant-like pulses.
    Laugh,
    /// The owner's cat, as on their site: a square wave up and down.
    Meow,
    /// Challenge solved.
    Win,
}

pub struct Sfx {
    out: Output,
    started: Vec<f64>,
    seed: u32,
}

/// The player's sounds are recorded loud: they play a little softer than
/// the game's own at the same volume.
const PACK_GAIN: f32 = 0.7;

impl Sfx {
    pub fn new() -> Option<Self> {
        Some(Sfx { out: Output::new()?, started: vec![], seed: 0x9e37_79b9 })
    }

    /// One of the Sonic game's sounds: the player's file for it (`clip`),
    /// else the game's own (some have none: silent).
    pub fn play_cue(&mut self, now: f64, cue: Cue, clip: Option<&Clip>, volume: f32, pan: f32, pitch: f32) {
        match clip {
            Some(clip) => {
                self.started.retain(|t| now - *t < WINDOW);
                if volume < 0.01 || self.started.len() >= MAX_VOICES {
                    return;
                }
                self.started.push(now);
                self.play_clip(clip, volume * PACK_GAIN, pan, pitch);
            }
            None => {
                if let Some(sound) = cue.fallback() {
                    self.play(now, sound, volume, pan, pitch);
                }
            }
        }
    }

    /// A recorded sound at `volume`, panned by `pan`, its pitch (and pace)
    /// scaled by `pitch`.
    pub fn play_clip(&mut self, clip: &Clip, volume: f32, pan: f32, pitch: f32) {
        let a = (pan.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
        // Centred, both sides at the volume (equal power, scaled back up).
        let (l, r) = (a.cos() * volume * std::f32::consts::SQRT_2, a.sin() * volume * std::f32::consts::SQRT_2);
        let samples: Vec<f32> = clip
            .samples
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|&[a, b]| [(a * l).clamp(-1.0, 1.0), (b * r).clamp(-1.0, 1.0)])
            .collect();
        let rate = (clip.rate as f32 * pitch.clamp(0.25, 4.0)) as u32;
        self.out.play(samples, 2, rate.max(1000));
    }

    /// Play `sound` at `volume` (0‥1), panned by `pan` (-1 left ‥ 1 right),
    /// with its pitch scaled by `pitch` (slow motion plays lower).
    pub fn play(&mut self, now: f64, sound: Sound, volume: f32, pan: f32, pitch: f32) {
        self.started.retain(|t| now - *t < WINDOW);
        let urgent = matches!(sound, Sound::Win | Sound::Boom | Sound::Shatter | Sound::Thunder);
        if volume < 0.01 || (!urgent && self.started.len() >= MAX_VOICES) {
            return;
        }
        self.started.push(now);
        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let mono = synth(sound, pitch, self.seed);
        self.out.play(stereo(&mono, volume, pan), 2, RATE);
    }
}

/// Equal-power pan, gain and a soft limiter.
fn stereo(mono: &[f32], volume: f32, pan: f32) -> Vec<f32> {
    let a = (pan.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
    let (l, r) = (a.cos() * volume, a.sin() * volume);
    mono.iter().flat_map(|&s| [(s * l).tanh(), (s * r).tanh()]).collect()
}

/// Tiny deterministic noise source.
struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (self.next() * 0.5 + 0.5) * (hi - lo)
    }
}

/// A damped sine: frequency (Hz), amplitude, decay time (s), start (s).
struct Partial(f32, f32, f32, f32);

fn add_partials(out: &mut [f32], partials: &[Partial]) {
    let dt = 1.0 / RATE as f32;
    for &Partial(f, amp, decay, start) in partials {
        let first = (start * RATE as f32) as usize;
        let len = ((decay * 6.0) * RATE as f32) as usize;
        for (k, s) in out.iter_mut().skip(first).take(len).enumerate() {
            let t = k as f32 * dt;
            *s += (std::f32::consts::TAU * f * t).sin() * amp * (-t / decay).exp();
        }
    }
}

/// Noise through a one-pole low-pass whose cutoff (Hz) follows `cutoff(t)`,
/// shaped by `env(t)`.
fn add_noise(out: &mut [f32], noise: &mut Noise, cutoff: impl Fn(f32) -> f32, env: impl Fn(f32) -> f32) {
    let dt = 1.0 / RATE as f32;
    let mut y = 0.0;
    for (k, s) in out.iter_mut().enumerate() {
        let t = k as f32 * dt;
        let a = 1.0 - (-std::f32::consts::TAU * cutoff(t) * dt).exp();
        y += (noise.next() - y) * a;
        *s += y * env(t);
    }
}

pub fn synth(sound: Sound, pitch: f32, seed: u32) -> Vec<f32> {
    let mut n = Noise(seed | 1);
    let secs = |s: f32| vec![0.0; (s * RATE as f32) as usize];
    let p = pitch.clamp(0.2, 2.0);
    match sound {
        Sound::Hit { size, hard } => {
            let hard = hard.clamp(0.0, 1.0);
            // Bigger objects ring lower; each hit is detuned a little.
            let f0 = (5200.0 / size.max(8.0).sqrt()).clamp(90.0, 1400.0) * n.range(0.9, 1.1) * p;
            let ring = 0.03 + hard * 0.16;
            let mut out = secs(ring * 5.0 + 0.03);
            add_partials(
                &mut out,
                &[
                    Partial(f0, 0.55, ring, 0.0),
                    Partial(f0 * 2.76, 0.3 * hard + 0.05, ring * 0.5, 0.0),
                    Partial(f0 * 5.40, 0.18 * hard, ring * 0.3, 0.0),
                ],
            );
            // The knock itself: a burst of darker noise for soft hits.
            let click = 900.0 + hard * 5000.0;
            add_noise(&mut out, &mut n, |_| click * p, |t| 0.9 * (-t / 0.006).exp());
            out
        }
        Sound::Shatter => {
            let mut out = secs(0.9);
            add_noise(&mut out, &mut n, |_| 7000.0, |t| 0.7 * (-t / 0.04).exp());
            let mut partials = vec![];
            for _ in 0..14 {
                let f = n.range(2200.0, 7500.0) * p;
                partials.push(Partial(f, n.range(0.05, 0.14), n.range(0.05, 0.18), n.range(0.0, 0.25)));
            }
            add_partials(&mut out, &partials);
            out
        }
        Sound::Boom => {
            let mut out = secs(1.4);
            add_noise(
                &mut out,
                &mut n,
                |t| (1400.0 * (-t / 0.12).exp() + 90.0) * p,
                |t| 1.8 * (t / 0.004).min(1.0) * (-t / 0.35).exp(),
            );
            // A falling sub thump.
            let dt = 1.0 / RATE as f32;
            let mut phase = 0.0;
            for (k, s) in out.iter_mut().enumerate() {
                let t = k as f32 * dt;
                phase += std::f32::consts::TAU * (35.0 + 70.0 * (-t / 0.08).exp()) * p * dt;
                *s += phase.sin() * 0.9 * (-t / 0.3).exp();
            }
            out
        }
        Sound::Pop => {
            let mut out = secs(0.09);
            let dt = 1.0 / RATE as f32;
            let base = n.range(380.0, 520.0) * p;
            let mut phase = 0.0;
            for (k, s) in out.iter_mut().enumerate() {
                let t = k as f32 * dt;
                phase += std::f32::consts::TAU * base * (1.0 + t * 25.0) * dt;
                *s = phase.sin() * 0.35 * (t / 0.002).min(1.0) * (-t / 0.025).exp();
            }
            out
        }
        Sound::Snap => {
            let mut out = secs(0.12);
            add_partials(&mut out, &[Partial(1650.0 * p, 0.25, 0.012, 0.0), Partial(2480.0 * p, 0.15, 0.02, 0.018)]);
            add_noise(&mut out, &mut n, |_| 4000.0, |t| 0.4 * (-t / 0.003).exp());
            out
        }
        Sound::Pour => {
            let mut out = secs(0.18);
            add_noise(
                &mut out,
                &mut n,
                |_| 2500.0 * p,
                |t| 0.18 * (t / 0.03).min(1.0) * ((0.18 - t) / 0.06).clamp(0.0, 1.0),
            );
            out
        }
        Sound::Slice => {
            // A quick swish: noise sweeping down from very high.
            let mut out = secs(0.22);
            add_noise(
                &mut out,
                &mut n,
                |t| (9000.0 * (-t / 0.05).exp() + 900.0) * p,
                |t| 0.9 * (t / 0.01).min(1.0) * (-t / 0.05).exp(),
            );
            out
        }
        Sound::Ignite => {
            // A soft whoosh: low noise swelling then dying away.
            let mut out = secs(0.5);
            add_noise(
                &mut out,
                &mut n,
                |t| (600.0 + 2200.0 * (t / 0.12).min(1.0)) * p,
                |t| 0.9 * (t / 0.08).min(1.0) * (-t / 0.12).exp(),
            );
            out
        }
        Sound::Crackle => {
            // A few sharp pops at random moments.
            let mut out = secs(0.3);
            let pops = 3 + (n.next().abs() * 4.0) as usize;
            for _ in 0..pops {
                let at = n.range(0.0, 0.2);
                let f = n.range(1800.0, 4200.0) * p;
                add_partials(&mut out, &[Partial(f, n.range(0.12, 0.3), 0.004, at)]);
            }
            add_noise(&mut out, &mut n, |_| 3000.0, |t| 0.25 * (-t / 0.01).exp());
            out
        }
        Sound::Hiss => {
            let mut out = secs(0.7);
            add_noise(&mut out, &mut n, |_| 9000.0 * p, |t| 0.55 * (t / 0.02).min(1.0) * (-t / 0.14).exp());
            out
        }
        Sound::Thrust => {
            let mut out = secs(0.3);
            add_noise(
                &mut out,
                &mut n,
                |_| 700.0 * p,
                |t| 0.6 * (t / 0.03).min(1.0) * ((0.3 - t) / 0.08).clamp(0.0, 1.0),
            );
            out
        }
        Sound::Shot => {
            let mut out = secs(0.45);
            add_noise(&mut out, &mut n, |t| (3000.0 * (-t / 0.03).exp() + 200.0) * p, |t| 1.1 * (-t / 0.06).exp());
            let dt = 1.0 / RATE as f32;
            let mut phase = 0.0;
            for (k, s) in out.iter_mut().enumerate() {
                let t = k as f32 * dt;
                phase += std::f32::consts::TAU * (60.0 + 120.0 * (-t / 0.04).exp()) * p * dt;
                *s += phase.sin() * 0.7 * (-t / 0.08).exp();
            }
            out
        }
        Sound::Thunder => {
            // A sharp crack, then a long low rumble rolling in waves.
            let mut out = secs(1.9);
            add_noise(
                &mut out,
                &mut n,
                |t| (5000.0 * (-t / 0.03).exp() + 120.0) * p,
                |t| {
                    let roll = 0.75 + 0.25 * (t * 9.0).sin();
                    1.3 * (t / 0.003).min(1.0)
                        * ((-t / 0.05).exp() * 0.8 + 0.6 * (-t / 0.55).exp() * roll)
                        * ((1.9 - t) / 0.4).clamp(0.0, 1.0)
                },
            );
            out
        }
        Sound::Jump => {
            // A quick upward chirp.
            let mut out = secs(0.2);
            let dt = 1.0 / RATE as f32;
            let mut phase = 0.0;
            for (k, s) in out.iter_mut().enumerate() {
                let t = k as f32 * dt;
                phase += std::f32::consts::TAU * (420.0 + 2600.0 * t) * p * dt;
                let sq = if phase.sin() > 0.0 { 1.0 } else { -1.0 };
                *s = (sq * 0.12 + phase.sin() * 0.15) * (t / 0.005).min(1.0) * ((0.2 - t) / 0.08).clamp(0.0, 1.0);
            }
            out
        }
        Sound::Rev => {
            // A revving whirr rising in pitch.
            let mut out = secs(0.3);
            add_noise(
                &mut out,
                &mut n,
                |t| (900.0 + 5000.0 * t) * p,
                |t| 0.5 * (t / 0.02).min(1.0) * ((0.3 - t) / 0.1).clamp(0.0, 1.0),
            );
            let dt = 1.0 / RATE as f32;
            let mut phase = 0.0;
            for (k, s) in out.iter_mut().enumerate() {
                let t = k as f32 * dt;
                phase += std::f32::consts::TAU * (300.0 + 900.0 * t / 0.3) * p * dt;
                *s += phase.sin() * 0.12 * ((0.3 - t) / 0.1).clamp(0.0, 1.0);
            }
            out
        }
        Sound::Dash => {
            let mut out = secs(0.45);
            add_noise(
                &mut out,
                &mut n,
                |t| (7000.0 * (-t / 0.12).exp() + 500.0) * p,
                |t| 0.9 * (t / 0.01).min(1.0) * (-t / 0.15).exp(),
            );
            out
        }
        Sound::Skid => {
            let mut out = secs(0.35);
            add_noise(
                &mut out,
                &mut n,
                |_| 2400.0 * p,
                |t| 0.35 * (t / 0.02).min(1.0) * ((0.35 - t) / 0.12).clamp(0.0, 1.0),
            );
            out
        }
        Sound::Spring => {
            // A boing: a tone sliding up with a wobble.
            let mut out = secs(0.4);
            let dt = 1.0 / RATE as f32;
            let mut phase = 0.0;
            for (k, s) in out.iter_mut().enumerate() {
                let t = k as f32 * dt;
                let f = (180.0 + 700.0 * (t / 0.15).min(1.0)) * (1.0 + 0.06 * (t * 60.0).sin()) * p;
                phase += std::f32::consts::TAU * f * dt;
                *s = phase.sin() * 0.4 * (t / 0.004).min(1.0) * (-t / 0.14).exp();
            }
            out
        }
        Sound::Ring => {
            // Two bright bell notes.
            let mut out = secs(0.6);
            add_partials(
                &mut out,
                &[
                    Partial(1568.0 * p, 0.22, 0.12, 0.0),
                    Partial(3136.0 * p, 0.06, 0.08, 0.0),
                    Partial(2093.0 * p, 0.24, 0.22, 0.07),
                    Partial(4186.0 * p, 0.06, 0.12, 0.07),
                ],
            );
            out
        }
        Sound::Hurt => {
            // A falling buzz.
            let mut out = secs(0.45);
            let dt = 1.0 / RATE as f32;
            let mut phase = 0.0;
            for (k, s) in out.iter_mut().enumerate() {
                let t = k as f32 * dt;
                phase += std::f32::consts::TAU * (520.0 - 600.0 * t) * p * dt;
                let saw = (phase / std::f32::consts::TAU).fract() * 2.0 - 1.0;
                *s = saw * 0.22 * (t / 0.005).min(1.0) * ((0.45 - t) / 0.15).clamp(0.0, 1.0);
            }
            out
        }
        Sound::Scatter => {
            // Rings spilling: a quick cascade of bell notes.
            let mut out = secs(0.9);
            let notes: Vec<Partial> = (0..8)
                .map(|i| {
                    let f = (2400.0 - i as f32 * 110.0 + n.range(-60.0, 60.0)) * p;
                    Partial(f, 0.14, 0.09, i as f32 * 0.045)
                })
                .collect();
            add_partials(&mut out, &notes);
            out
        }
        Sound::Post => {
            // A star post: a rising ding-ding.
            let mut out = secs(0.7);
            add_partials(
                &mut out,
                &[
                    Partial(1318.5 * p, 0.25, 0.1, 0.0),
                    Partial(1975.5 * p, 0.25, 0.2, 0.08),
                    Partial(3951.0 * p, 0.05, 0.1, 0.08),
                ],
            );
            out
        }
        Sound::Clang => {
            // Metal struck: inharmonic partials and a click.
            let mut out = secs(0.9);
            add_partials(
                &mut out,
                &[
                    Partial(310.0 * p, 0.3, 0.14, 0.0),
                    Partial(687.0 * p, 0.2, 0.1, 0.0),
                    Partial(1123.0 * p, 0.15, 0.07, 0.0),
                    Partial(1789.0 * p, 0.08, 0.05, 0.0),
                ],
            );
            add_noise(&mut out, &mut n, |_| 6000.0 * p, |t| 0.6 * (-t / 0.01).exp());
            out
        }
        Sound::Chime => {
            // Two low bells, the second higher.
            let mut out = secs(0.9);
            add_partials(
                &mut out,
                &[
                    Partial(659.3 * p, 0.25, 0.12, 0.0),
                    Partial(1318.5 * p, 0.06, 0.08, 0.0),
                    Partial(880.0 * p, 0.25, 0.18, 0.14),
                    Partial(1760.0 * p, 0.06, 0.1, 0.14),
                ],
            );
            out
        }
        Sound::Gulp => {
            // A bubble's rising blip, twice.
            let mut out = secs(0.32);
            let dt = 1.0 / RATE as f32;
            let mut phase = 0.0;
            for (k, s) in out.iter_mut().enumerate() {
                let t = k as f32 * dt;
                let local = t % 0.14;
                phase += std::f32::consts::TAU * (260.0 + 2600.0 * local) * p * dt;
                let env = if t < 0.28 { (local / 0.004).min(1.0) * (-local / 0.05).exp() } else { 0.0 };
                *s = phase.sin() * 0.35 * env;
            }
            out
        }
        Sound::Transform => {
            // A rising shimmer of bells over a swelling hiss.
            let mut out = secs(1.4);
            let mut partials = vec![];
            for i in 0..12 {
                let f = 392.0 * 2f32.powf(i as f32 * 2.0 / 12.0) * p;
                let at = i as f32 * 0.05;
                partials.push(Partial(f, 0.12, 0.25, at));
                partials.push(Partial(f * 2.0, 0.04, 0.15, at));
            }
            add_partials(&mut out, &partials);
            add_noise(
                &mut out,
                &mut n,
                |t| (2000.0 + 6000.0 * t) * p,
                |t| 0.25 * (t / 0.6).min(1.0) * (-t / 0.3).exp(),
            );
            out
        }
        Sound::Warp => {
            // A deep whoosh sweeping up.
            let mut out = secs(1.2);
            let dt = 1.0 / RATE as f32;
            let mut phase = 0.0;
            for (k, s) in out.iter_mut().enumerate() {
                let t = k as f32 * dt;
                phase += std::f32::consts::TAU * (110.0 * 2f32.powf(t * 3.0)) * p * dt;
                *s = (phase.sin() + 0.3 * (phase * 3.0).sin())
                    * 0.25
                    * (t / 0.05).min(1.0)
                    * ((1.2 - t) / 0.4).clamp(0.0, 1.0);
            }
            add_noise(
                &mut out,
                &mut n,
                |t| (500.0 + 5000.0 * t) * p,
                |t| 0.4 * (t / 0.2).min(1.0) * ((1.2 - t) / 0.5).clamp(0.0, 1.0),
            );
            out
        }
        Sound::Sphere => {
            // A short square blip.
            let mut out = secs(0.12);
            let dt = 1.0 / RATE as f32;
            for (k, s) in out.iter_mut().enumerate() {
                let t = k as f32 * dt;
                let f = if t < 0.04 { 988.0 } else { 1319.0 } * p;
                let sq = if (t * f).fract() < 0.5 { 1.0 } else { -1.0 };
                *s = sq * 0.12 * (t / 0.002).min(1.0) * ((0.12 - t) / 0.03).clamp(0.0, 1.0);
            }
            out
        }
        Sound::Bumper => {
            // A springy boing.
            let mut out = secs(0.4);
            let dt = 1.0 / RATE as f32;
            let mut phase = 0.0;
            for (k, s) in out.iter_mut().enumerate() {
                let t = k as f32 * dt;
                phase += std::f32::consts::TAU * (300.0 + 180.0 * (t * 40.0).sin() * (-t / 0.15).exp()) * p * dt;
                *s = phase.sin() * 0.35 * (t / 0.003).min(1.0) * (-t / 0.1).exp();
            }
            out
        }
        Sound::Static => {
            // Noise chopped into steps, held and dropped like a broken signal.
            let mut out = secs(0.35);
            let mut held = 0.0;
            let step = (RATE as f32 / 1800.0 / p) as usize;
            for (k, s) in out.iter_mut().enumerate() {
                if k % step.max(1) == 0 {
                    held = n.next();
                }
                let t = k as f32 / RATE as f32;
                let gate = if (t * 37.0).fract() < 0.7 { 1.0 } else { 0.2 };
                *s = held * 0.3 * gate * (t / 0.005).min(1.0) * ((0.35 - t) / 0.08).clamp(0.0, 1.0);
            }
            out
        }
        Sound::Laugh => {
            // "Ha… ha… ha…": breathy pulses falling in pitch.
            let mut out = secs(1.4);
            let dt = 1.0 / RATE as f32;
            let mut phase = 0.0;
            for (k, s) in out.iter_mut().enumerate() {
                let t = k as f32 * dt;
                let beat = (t / 0.28).fract();
                let f = (150.0 - t * 40.0) * p;
                phase += std::f32::consts::TAU * f * dt;
                let voice = phase.sin() + 0.5 * (phase * 2.0).sin() + 0.25 * (phase * 3.0).sin();
                let env = (beat / 0.03).min(1.0) * (-beat / 0.12).exp() * ((1.4 - t) / 0.3).clamp(0.0, 1.0);
                *s = voice * 0.25 * env + n.next() * 0.08 * env;
            }
            out
        }
        Sound::Meow => {
            // The site's notes: 520 Hz up to 880 (0.12 s), down to 380
            // (0.42 s); in quickly, out slowly.
            let mut out = secs(0.45);
            let dt = 1.0 / RATE as f32;
            let mut phase = 0.0f32;
            for (k, s) in out.iter_mut().enumerate() {
                let t = k as f32 * dt;
                let f = if t < 0.12 {
                    520.0 + 360.0 * t / 0.12
                } else {
                    880.0 * (380.0f32 / 880.0).powf(((t - 0.12) / 0.3).min(1.0))
                };
                phase = (phase + f * p * dt).fract();
                let quiet = 0.0001f32 / 0.12;
                let env = if t < 0.03 { quiet.powf(1.0 - t / 0.03) } else { quiet.powf((t - 0.03) / 0.42) };
                *s = if phase < 0.5 { 0.12 } else { -0.12 } * env;
            }
            out
        }
        Sound::Win => {
            let mut out = secs(1.6);
            // C major arpeggio of soft bells.
            for (i, semis) in [0.0f32, 4.0, 7.0, 12.0].iter().enumerate() {
                let f = 523.25 * 2f32.powf(semis / 12.0) * p;
                let at = i as f32 * 0.09;
                add_partials(
                    &mut out,
                    &[Partial(f, 0.28, 0.45, at), Partial(f * 2.0, 0.09, 0.25, at), Partial(f * 3.0, 0.04, 0.12, at)],
                );
            }
            out
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Sound; 34] = [
        Sound::Hit { size: 80.0, hard: 0.2 },
        Sound::Hit { size: 20.0, hard: 1.0 },
        Sound::Shatter,
        Sound::Boom,
        Sound::Pop,
        Sound::Snap,
        Sound::Pour,
        Sound::Slice,
        Sound::Ignite,
        Sound::Crackle,
        Sound::Hiss,
        Sound::Thrust,
        Sound::Shot,
        Sound::Thunder,
        Sound::Jump,
        Sound::Rev,
        Sound::Dash,
        Sound::Skid,
        Sound::Spring,
        Sound::Ring,
        Sound::Hurt,
        Sound::Scatter,
        Sound::Post,
        Sound::Clang,
        Sound::Chime,
        Sound::Gulp,
        Sound::Transform,
        Sound::Warp,
        Sound::Sphere,
        Sound::Bumper,
        Sound::Static,
        Sound::Laugh,
        Sound::Meow,
        Sound::Win,
    ];

    #[test]
    fn sounds_are_short_audible_and_finite() {
        for s in ALL {
            let v = synth(s, 1.0, 7);
            assert!(!v.is_empty() && v.len() < RATE as usize * 2, "{s:?} length {}", v.len());
            assert!(v.iter().all(|x| x.is_finite()), "{s:?}");
            let peak = v.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!(peak > 0.05, "{s:?} is silent ({peak})");
            // Fades out instead of clicking off.
            let tail = v[v.len() - 32..].iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!(tail < 0.05, "{s:?} ends abruptly ({tail})");
        }
    }

    #[test]
    fn stereo_output_is_limited() {
        let v = stereo(&synth(Sound::Boom, 1.0, 3), 1.0, -1.0);
        assert!(v.iter().all(|x| x.abs() <= 1.0));
        // Hard left: the right channel is (nearly) silent.
        let right = v.iter().skip(1).step_by(2).fold(0.0f32, |m, x| m.max(x.abs()));
        assert!(right < 1e-3);
    }
}
