//! A handful of imaginary vowels. Excite a short, continuously moving vocal tract
//! with a soft glottal pulse and little puffs of air.
use std::f32::consts::{PI, TAU};

pub const RATE: u32 = 24_000;
const SR: f32 = RATE as f32;

fn ramp(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub fn envelope(t: f32) -> f32 {
    ramp(t / 0.17) * ramp((1. - t) / 0.32)
}

#[derive(Default)]
struct Vowel {
    last: f32,
    old: f32,
    radius: f32,
    pole: f32,
}

impl Vowel {
    fn band(width: f32) -> Self {
        Self {
            radius: (-PI * width / SR).exp(),
            ..Self::default()
        }
    }

    fn tune(&mut self, hz: f32) {
        self.pole = 2. * self.radius * (TAU * hz / SR).cos();
    }

    fn filter(&mut self, input: f32) -> f32 {
        let damp = self.radius * self.radius;
        let out = input * (1. + damp - self.pole) + self.pole * self.last - damp * self.old;
        self.old = self.last;
        self.last = out;
        out
    }
}

// Resonance and breath follow the vowel. The same articulation envelope
// opens the jaw on the display clock and fades the PCM at both ends.
pub fn syllable(
    character: u8,
    seed: u32,
    round: f32,
    length_ms: u32,
    pitch: f32,
    inflection: f32,
) -> Vec<i16> {
    // Pitch in Hz, resonator scale, breath level, pitch motion, glottal closure.
    let (base, size, breath, arc, closing) = match character {
        1 => (382., 1.31, 0.32, 0.23, 0.154),
        2 => (426., 1.42, 0.46, 0.32, 0.211),
        3 => (255., 1.09, 0.10, 0.08, 0.088),
        4 => (213., 1.04, 0.46, 0.24, 0.19),
        5 => (321., 1.21, 0.25, 0.24, 0.15),
        _ => (346., 1.29, 0.43, 0.27, 0.158),
    };
    let mut state = seed.wrapping_add((character as u32).wrapping_mul(0x17c2_d413)) ^ 0x6f24_7309;
    let mut noise = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state as i32 as f32 / 2147483648.
    };
    let drift = noise();
    let bend = noise();
    let closing = closing + 0.02 * noise();
    let open = (noise() + 1.) * 0.5;
    let cv = (seed ^ (seed >> 15) ^ character as u32) % 7;
    let (consonant, start, air, hushed) = match cv {
        0 => ((360., 1000.), 0.08, 0.14, 0.0), // m
        1 => ((320., 2450.), 0.07, 0.1, 0.0),  // y
        2 => ((420., 1800.), 0.17, 1.4, 0.09), // t
        3 => ((440., 1100.), 0.12, 0.8, 0.02), // b
        4 => ((320., 1550.), 0.08, 1.0, 0.0),  // h
        5 => ((320., 2200.), 0.22, 1.2, 0.14), // sh
        _ => ((380., 1800.), 0.09, 0.15, 0.0), // l
    };
    let round = round.clamp(0., 1.);
    let f1 = (315. + open * 550.) * (1. - 0.24 * round);
    let f2 = (2520. - 850. * open) * (1. - round) + (820. + 250. * open) * round;
    let tail = match seed % 5 {
        0 => (345., 1030.),
        1 => (395., 2410.),
        2 => (675., 1540.),
        _ => (f1, f2),
    };
    let robot = character == 3;
    let fundamental = base * pitch.clamp(0.6, 1.55) * (1. + 0.034 * noise());
    let mut phase = 0.;
    let mut b1 = Vowel::band(190.);
    let mut b2 = Vowel::band(284.);
    let mut b3 = Vowel::band(430.);
    let mut hiss = Vowel::band(1600.);
    hiss.tune(3700.);
    b3.tune((3080. - 220. * round) * size);
    let count = length_ms.clamp(55, 240) * RATE / 1000;
    let mut out = Vec::with_capacity(count as usize);
    let mut energy = 0_f32;
    let mut peak = 0_f32;
    let mut flutter = 0.;
    let mut previous = 0.;
    for i in 0..count {
        let t = i as f32 / (count - 1) as f32;
        let release = ramp((t - start) / 0.29);
        let close = ramp((t - 0.34) / 0.59);
        // Retune every 2/3 ms as the sound moves through three mouth shapes.
        if i % 16 == 0 {
            let morph = |x, y, z| (x * (1. - release) + y * (release - close) + z * close) * size;
            b1.tune(morph(consonant.0, f1, tail.0));
            b2.tune(morph(consonant.1, f2, tail.1));
        }
        let contour = if robot {
            let step = if t < 0.21 {
                -0.11
            } else if t < 0.59 {
                0.
            } else {
                inflection + 0.05 * bend
            };
            1. + step
        } else {
            1. + arc
                * (0.90 * drift * (t - 0.5) + bend * 0.46 * close
                    - 0.84 * (1. - release)
                    - 0.23 * close)
                + inflection * close
        };
        phase += fundamental * contour.clamp(0.54, 1.62) * (1. + flutter) / SR;
        if phase >= 1. {
            phase -= 1.;
            flutter = if robot { 0. } else { noise() * 0.015 };
        }
        let pulse = if phase < 0.47 {
            (PI * phase / 0.47).sin()
        } else if phase < 0.47 + closing {
            -0.47 / closing * (PI * (phase - 0.47) / closing).sin()
        } else {
            0.
        };
        let wind = noise();
        let puff = ramp(t / 0.06) * ramp((start + 0.12 - t) / 0.14);
        let vowel = ramp((t - start * 0.74) / 0.12);
        let breathy = breath * wind * (0.6 + phase);
        let excitation = vowel * (pulse + breathy) + air * wind * puff;
        let sound = b3.filter(b2.filter(b1.filter(excitation)));
        let tongue = hushed * hiss.filter(wind - previous) * puff;
        previous = wind;
        let body = 1.05 * (TAU * phase).sin() * vowel;
        let sample = (sound + tongue + body) * envelope(t);
        energy += sample * sample;
        peak = peak.max(sample.abs());
        out.push(sample);
    }
    let gain = (2040. / (energy / count as f32).sqrt().max(0.1)).min(11200. / peak.max(0.1));
    out.into_iter().map(|v| (gain * v) as i16).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six_distinct_repeatable_voices() {
        let mut voices = std::collections::HashSet::new();
        for id in 0..6 {
            let note = syllable(id, 42, 0.4, 90, 1., 0.);
            assert_eq!(note, syllable(id, 42, 0.4, 90, 1., 0.));
            assert_ne!(note, syllable(id, 43, 0.4, 90, 1., 0.));
            assert!(voices.insert(note));
        }
    }

    #[test]
    fn isolated_syllables_are_bounded_and_fade_to_silence() {
        for id in 0..6 {
            for seed in [0, 1, 42, u32::MAX] {
                for (round, duration, pitch) in [(0., 55, 0.7), (0.5, 100, 1.), (1., 155, 1.4)] {
                    let note = syllable(id, seed, round, duration, pitch, 0.);
                    assert_eq!(note.len(), (duration * RATE / 1000) as usize);
                    assert_eq!(note.first(), Some(&0));
                    assert_eq!(note.last(), Some(&0));
                    let peak = note.iter().map(|v| v.unsigned_abs()).max().unwrap();
                    assert!((1000..16000).contains(&peak), "{id} peaked at {peak}");
                }
            }
        }
    }
}
