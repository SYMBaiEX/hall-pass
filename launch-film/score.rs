// Between Classes • D major • 24 bars at 96 bpm, two bars per scene.
// All WAVs are individual dry notes. See music/README.md for provenance.
use std::f32::consts::PI;
const SR: usize = 44100;
const BEAT: f32 = 0.625;
type Pair = [f32; 2];

fn pitch(key: i32) -> f32 {
    440. * 2f32.powf((key - 69) as f32 / 12.)
}

struct Take {
    key: i32,
    rate: f32,
    audio: Vec<Pair>,
}
fn load(key: i32, name: String) -> Take {
    let mut wav = hound::WavReader::open(format!("music/{name}.wav")).unwrap();
    let spec = wav.spec();
    let n = spec.channels as usize;
    let mut audio: Vec<Pair> = wav
        .samples::<i32>()
        .map(|x| x.unwrap() as f32)
        .collect::<Vec<_>>()
        .chunks(n)
        .map(|v| [v[0], v[n - 1]])
        .collect();
    // Normalize by strongest 100 ms, keeping the natural differences in attack.
    let rms = audio
        .chunks(spec.sample_rate as usize / 10)
        .take(36)
        .map(|buf| {
            (buf.iter().flatten().map(|x| x * x).sum::<f32>() / (buf.len() * 2) as f32).sqrt()
        })
        .fold(1., f32::max);
    for x in audio.iter_mut().flatten() {
        *x /= rms;
    }
    Take {
        key,
        rate: spec.sample_rate as f32 / SR as f32,
        audio,
    }
}
struct Section(Vec<Take>, f32);
fn section(register: &[(i32, &str)], pan: f32, name: impl Fn(&str) -> String) -> Section {
    Section(
        register.iter().map(|&(k, n)| load(k, name(n))).collect(),
        pan,
    )
}
struct Stage {
    mix: Vec<Pair>,
    seed: u32,
}
impl Stage {
    fn dice(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        self.seed as i32 as f32 / 2147483648.
    }
    fn play(&mut self, inst: &Section, beat: f32, key: i32, duration: f32, strength: f32) {
        let src = inst.0.iter().min_by_key(|s| (s.key - key).abs()).unwrap();
        let rate = src.rate * 2f32.powf((key as f32 - src.key as f32 + self.dice() * 0.025) / 12.);
        let offset = ((beat * BEAT + self.dice() * 0.012) * SR as f32) as usize;
        let amp = strength * (1. + self.dice() * 0.06);
        let pan = inst.1 + self.dice() * 0.042;
        let len = duration * BEAT;
        let release = (len * 0.36).min(0.44);
        for (i, dst) in self
            .mix
            .iter_mut()
            .skip(offset)
            .take((len * SR as f32) as usize)
            .enumerate()
        {
            let t = i as f32 / SR as f32;
            let u = i as f32 * rate;
            let k = u as usize;
            if k + 1 >= src.audio.len() {
                break;
            }
            let v = amp * (t * 700.).min(1.) * ((len - t) / release).min(1.);
            for c in 0..2 {
                let a = src.audio[k][c];
                let b = src.audio[k + 1][c];
                dst[c] += (a + (b - a) * u.fract()) * v * (1. + pan * (2. * c as f32 - 1.)).sqrt();
            }
        }
    }
    // Soft felt kick and a short brushed backbeat. The high end rolls away
    // quickly so the piano hammers and spoken consonants stay intelligible.
    fn pulse(&mut self, beat: f32, velocity: f32, brush: bool) {
        let start = (beat * BEAT * SR as f32) as usize;
        let mut noise = 0.;
        for i in 0..SR / 2 {
            let t = i as f32 / SR as f32;
            noise += 0.22 * (self.dice() - noise);
            let tone = if brush {
                (0.28 * (2. * PI * 187. * t).sin() + noise) * (-26. * t).exp()
            } else {
                let phase = 58. * t + 1.35 * (1. - (-66. * t).exp());
                ((2. * PI * phase).sin() + 0.19 * (4. * PI * phase).sin()) * (-13. * t).exp()
            };
            for x in &mut self.mix[start + i] {
                *x += tone * velocity * (t * 480.).min(1.);
            }
        }
    }
    fn air(&mut self, at: f32, len: f32, gain: f32, cut: f32) {
        let mut lp = 0.;
        for i in 0..(len * SR as f32) as usize {
            let t = i as f32 / SR as f32 / len;
            lp += cut * (self.dice() - lp);
            let x = lp * (PI * t).sin().powi(2) * gain;
            let p = &mut self.mix[(at * SR as f32) as usize + i];
            p[0] += x * (1.35 - t * 0.7);
            p[1] += x * (0.65 + t * 0.7);
        }
    }

    // The ring and logo share a glass voice. A slightly split fundamental
    // beats as the higher modes die away, leaving a warm octave underneath.
    fn glass(&mut self, at: f32, key: i32, gain: f32, pan: f32) {
        let rate = 2. * PI * pitch(key);
        let left = gain * (1. - pan).sqrt();
        let right = gain * (1. + pan).sqrt();
        let start = (at * SR as f32) as usize;
        for i in 0..(SR * 3 / 2) {
            let t = i as f32 / SR as f32;
            let phase = rate * t;
            let body = (0.73 * phase.sin() + 0.20 * (phase * 1.0027).sin()) * (-4.2 * t).exp();
            let warmth = 0.29 * (phase * 0.5).sin() * (-6.3 * t).exp();
            let strike = 0.15 * (phase * 2.69).sin() * (-11. * t).exp()
                + 0.06 * (phase * 4.3).sin() * (-18. * t).exp();
            let x = (body + warmth + strike) * (t * 330.).min(1.) * ((1.5 - t) * 20.).min(1.);
            self.mix[start + i][0] += x * left;
            self.mix[start + i][1] += x * right;
        }
    }

    // Two overlapping bowed tones travel with the rim of the halo.
    // The upper harmonic opens late as the camera passes through it.
    fn halo(&mut self, at: f32, len: f32, notes: [i32; 2], gain: f32) {
        self.air(at, len, gain * 2.8, 0.105);
        let [low, high] = notes.map(pitch);
        let start = (at * SR as f32) as usize;
        for i in 0..(len * SR as f32) as usize {
            let t = i as f32 / SR as f32;
            let u = t / len;
            let phase = 2. * PI * t;
            let warm = (phase * low).sin() + 0.28 * (phase * (low + 1.5)).sin();
            let rim = (phase * high).sin() + 0.25 * (phase * high * 2.).sin();
            let amp = gain * (PI * u).sin().powi(2);
            self.mix[start + i][0] += amp * (warm * 0.55 + u * rim * 1.7);
            self.mix[start + i][1] += amp * (warm + u * rim);
        }
    }

    // The small wooden key has a short noisy attack and two resonances.
    fn touch(&mut self, at: f32, hz: f32, gain: f32) {
        let start = (at * SR as f32) as usize;
        let mut felt = 0.;
        for i in 0..SR / 8 {
            let t = i as f32 / SR as f32;
            felt += 0.53 * (self.dice() - felt);
            let phase = 2. * PI * hz * t;
            let shell = 0.62 * phase.sin() * (-101. * t).exp()
                + 0.35 * (phase * 2.36).sin() * (-210. * t).exp();
            let x = gain * (t * 2100.).min(1.) * (shell + felt * (-260. * t).exp());
            self.mix[start + i][0] += x * 1.1;
            self.mix[start + i][1] += x * 0.9;
        }
    }
    fn write_master(self) {
        // Early reflections, diffusion in two coupled rooms and a slow bus compressor.
        let mut room = vec![[0.; 2]; self.mix.len()];
        let mut tail = [[0.; 2]; 6];
        let mut power = 0.;
        let mut wav = hound::WavWriter::create(
            "media/Orbit.wav",
            hound::WavSpec {
                channels: 2,
                sample_rate: SR as u32,
                bits_per_sample: 16,
                sample_format: hound::SampleFormat::Int,
            },
        )
        .unwrap();
        for i in 0..self.mix.len() {
            let mut pair = self.mix[i];
            for c in 0..2 {
                for (j, d) in [1243, 1987, 2729, 3259, 4481, 5189].iter().enumerate() {
                    let delay = *d + c * (j * 42 + 101);
                    if i >= delay {
                        let x = self.mix[i - delay][1 - c] + room[i - delay][1 - c] * 1.3;
                        tail[j][c] += 0.33 * (x - tail[j][c]);
                        room[i][c] += tail[j][c] * [0.098, -0.078, 0.081, 0.085, -0.071, 0.072][j];
                    }
                }
                pair[c] += room[i][c];
            }
            let level = 0.5 * (pair[0].powi(2) + pair[1].powi(2));
            power += (level - power) * if level > power { 0.00052 } else { 0.000083 };
            let t = i as f32 / SR as f32;
            // Ride the room return along with the dry notes. Ramps straddle
            // the three gaps in the read, avoiding word-by-word pumping.
            let ramp = |a: f32, b: f32| {
                let u = ((t - a) / (b - a)).clamp(0., 1.);
                u * u * (3. - 2. * u)
            };
            let opening = 1. - ramp(0., 0.75);
            let bloom = ramp(27.22, 27.78) - ramp(28.12, 28.78);
            let relay = ramp(52.05, 52.69) - 0.55 * ramp(54.26, 55.) - 0.45 * ramp(55.58, 56.08);
            let resolve = ramp(57.58, 58.39);
            let ride = 0.083 + 0.031 * opening + 0.121 * bloom + 0.118 * relay + 0.131 * resolve;
            let gain = ride / (0.49 + power).powf(0.31);
            for x in pair {
                let y = x * gain;
                let knee = if y.abs() < 0.55 {
                    y
                } else {
                    y.signum() * (0.55 + 0.252 * ((y.abs() - 0.55) / 0.252).tanh())
                };
                let end = 1. - ramp(58.89, 60.);
                wav.write_sample((32767. * knee * end) as i16).unwrap();
            }
        }
        wav.finalize().unwrap();
    }
}
pub fn compose() {
    let piano = section(
        &[
            (48, "C3"),
            (55, "G3"),
            (60, "C4"),
            (67, "G4"),
            (72, "C5"),
            (79, "G5"),
        ],
        -0.06,
        |n| format!("UR1_{n}_mf_RR1"),
    );
    let cello_keys = [(36, "C1"), (43, "G1"), (50, "D2"), (57, "A2"), (64, "E3")];
    let bass = section(&cello_keys, 0.14, |n| format!("pizzT_{n}_v1_RR1"));
    let cello = section(&cello_keys[..4], 0.2, |n| format!("susvib_{n}_v1_1"));
    let keys = [
        (57, "A2"),
        (62, "D3"),
        (69, "A3"),
        (72, "C4"),
        (79, "G4"),
        (83, "B4"),
    ];
    let pizz = section(&keys, -0.29, |n| format!("VlnEns_Pizz_{n}_v1_rr1"));
    let vln = section(&keys[..5], -0.22, |n| format!("VlnEns_susVib_{n}_v1"));
    let flute = section(&[(69, "A3"), (76, "E4")], 0.3, |n| {
        format!("LDFlute_susvib_{n}_v1_1")
    });
    let drum = Section(vec![load(36, "BDrumNewhit_v3_rr2_Sum".into())], 0.);
    let tap = Section(vec![load(60, "Conga-Tap1_v1_rr1_Sum".into())], 0.3);
    let wood = Section(vec![load(45, "LogDrumLo_MedM_v2_rr2_Sum".into())], 0.14);
    let mut s = Stage {
        mix: vec![[0.; 2]; 60 * SR],
        seed: 463,
    };
    // Bass, two left-hand notes, right-hand shell. Keep the high A in
    // each change of the opening phrase.
    let d9 = [38, 50, 57, 64, 66, 69];
    let df = [42, 50, 57, 62, 66, 69];
    let g9 = [43, 50, 55, 59, 62, 69];
    let bm = [35, 47, 54, 62, 66, 69];
    let a = [45, 52, 57, 61, 64, 69];
    let as4 = [45, 52, 57, 62, 64, 69];
    let em = [40, 47, 55, 59, 62, 66];
    let da = [45, 50, 57, 62, 66, 69];
    let chart = [
        d9, g9, df, a, bm, g9, em, as4, df, g9, a, d9, g9, df, em, a, bm, da, g9, df, em, as4, g9,
        d9,
    ];

    // Piano sings the A–B–F♯ figure. Leave a question over the suspended
    // dominant for the crew to answer at the very end.
    let tune: [&[(u8, i32)]; 24] = [
        &[(0, 69), (3, 71), (4, 66), (7, 64)],
        &[(0, 62), (5, 67), (6, 71)],
        &[(0, 69), (3, 66), (6, 62)],
        &[(1, 64), (4, 61)],
        &[(0, 62), (2, 66), (3, 69)],
        &[(3, 71), (5, 69)],
        &[(0, 67), (3, 66), (6, 64)],
        &[(1, 62), (4, 61)],
        &[(0, 66), (3, 69), (4, 74)],
        &[(0, 71), (3, 69), (6, 67)],
        &[(0, 64), (4, 69)],
        &[(1, 76), (3, 78), (4, 74), (6, 69)],
        &[(0, 71), (5, 69)],
        &[(0, 66), (3, 64), (4, 62)],
        &[(0, 59), (3, 62), (6, 66)],
        &[(0, 64), (3, 61), (6, 64)],
        &[(0, 66), (3, 69), (4, 71), (6, 69)],
        &[(3, 66), (4, 64)],
        &[(0, 62), (3, 67), (6, 71)],
        &[(0, 69), (4, 66)],
        &[(0, 67), (3, 71), (5, 74), (6, 76)],
        &[(0, 81), (3, 78), (4, 76), (6, 69)],
        &[(0, 71), (2, 74), (4, 67)],
        &[(2, 69), (3, 71), (4, 74)],
    ];
    for (i, ch) in chart.into_iter().enumerate() {
        let t = 4. * i as f32;
        let played = |e: u8| t + e as f32 * 0.5 + if e % 2 == 1 { 0.036 } else { 0. };
        let pocket = matches!(i, 2..=5 | 8..=9 | 12..=20);
        let full = matches!(i, 11 | 20 | 21 | 23);
        for (j, &(e, n)) in tune[i].iter().enumerate() {
            let at = played(e);
            let interval = tune[i].get(j + 1).map_or(2., |p| played(p.0) - at);
            let vel = match i {
                4 | 18 => 0.50,
                5 | 19 => 0.39,
                _ if full || i == 0 => 0.79,
                _ => 0.60,
            };
            let accent = if j == 0 || e == 3 { 1. } else { 0.82 };
            let inst = match i {
                4 | 18 => &pizz,
                5 | 19 => &flute,
                _ => &piano,
            };
            let tail = if i == 5 || i == 19 { 0.18 } else { 0.77 };
            s.play(inst, at, n, interval + tail, vel * accent);
            if full && j == 0 {
                s.play(&vln, at - 0.28, n - 12, 3.85, 0.29);
            }
        }
        // Broken, slightly rolled chords on the offbeats. Hold the low note,
        // moving each new treble attack away from the downbeat of the tune.
        s.play(&piano, t + 0.015, ch[1], 3.84, 0.46);
        s.play(&piano, t + 0.038, ch[2], 2.75, 0.32);
        s.play(&piano, t + 0.069, ch[3], 2.38, 0.33);
        if pocket {
            for (e, k, vel) in [
                (1, 4, 0.24),
                (3, 2, 0.34),
                (5, 3, 0.28),
                (6, 4, 0.26),
                (7, 2, 0.18),
            ] {
                s.play(&piano, played(e), ch[k], 1.31, vel);
            }
            // Off-beat strings open out into a wider answering figure for
            // the walkthrough. Lift the upper part before the next bar.
            for (e, k) in [(1, 3), (3, 4), (5, 3), (7, 5)] {
                if i >= 12 || e == 3 || e == 5 {
                    s.play(
                        &pizz,
                        played(e) + 0.015,
                        ch[k],
                        0.83,
                        if e == 3 { 0.32 } else { 0.22 },
                    );
                }
            }
        }
        if i == 0 || i == 23 {
            s.play(&piano, t, ch[0], 4.5, 0.58);
        }
        if !matches!(i, 0 | 4 | 5 | 6 | 10) {
            s.play(&cello, t - 0.21, ch[0], 4.84, 0.42);
            s.play(&vln, t - 0.4, ch[4], 4.97, if full { 0.32 } else { 0.21 });
        }
        if i > 0 {
            s.play(&bass, t, ch[0], 2.05, 0.74);
        }
        if pocket || i == 1 || i == 7 {
            s.play(&bass, played(3), ch[1], 0.89, 0.34);
            s.play(&bass, played(4), ch[0], 1.47, 0.48);
            if i % 2 == 1 {
                s.play(&bass, played(7), ch[2], 0.74, 0.31);
            }
        }

        if pocket {
            s.pulse(t, 1.16, false);
            s.pulse(played(if i % 2 == 0 { 5 } else { 4 }), 0.88, false);
            if matches!(i, 8 | 13 | 15 | 17 | 20) {
                s.pulse(played(3), 0.57, false);
            }
            for at in [t + 1.025, t + 3.018] {
                s.pulse(at, 0.79, true);
                s.play(&tap, at + 0.01, 57, 0.45, 0.11);
                s.play(&wood, at, 49, 0.55, 0.14);
            }
            if i >= 12 {
                for e in [1, 3, 5, 7] {
                    s.play(&tap, played(e), 63, 0.22, if e == 5 { 0.09 } else { 0.06 });
                }
            }
        } else if matches!(i, 1 | 7 | 10 | 11 | 21 | 22 | 23) {
            s.play(&drum, t, 37, 2.06, 0.35);
        }
    }
    // Companion reply, then a sync ping.
    for (t, n) in [(14.94, 64), (15.21, 67), (40.08, 66), (40.34, 69)] {
        s.play(&pizz, t / BEAT, n, 1.24, 0.37);
    }
    // A little air into the two reveals. Keep the other cuts dry.
    s.air(26.54, 1.88, 0.38, 0.063);
    s.air(50.86, 1.65, 0.30, 0.057);
    for (j, n) in [52, 57, 61, 64, 69, 73].into_iter().enumerate() {
        s.play(&piano, 42.40 + j as f32 * 0.25, n, 1.31, 0.32);
    }
    for (j, n) in [50, 57, 62, 66, 69, 74].into_iter().enumerate() {
        s.play(&piano, 44. + j as f32 * 0.068, n, 3.5, 0.46);
    }
    s.play(&flute, 44.17, 74, 2.81, 0.39);
    s.play(&pizz, 46.52, 78, 1.15, 0.33);
    s.play(&pizz, 47.03, 76, 0.94, 0.29);

    // The spark moves across the players, then the opening signature
    // returns over D as the wordmark settles.
    for (t, n) in [
        (82.51, 74),
        (83., 76),
        (84., 81),
        (85.54, 78),
        (86., 76),
        (87., 69),
    ] {
        s.play(&pizz, t, n, 1.12, 0.44);
    }
    s.play(&flute, 83.74, 76, 2.12, 0.31);
    s.play(&flute, 86.06, 69, 1.75, 0.28);
    s.play(&piano, 86.1, 62, 1.86, 0.41);
    s.play(&pizz, 93.04, 69, 1.2, 0.32);
    s.play(&pizz, 93.54, 71, 1.2, 0.32);
    for (j, n) in [38, 50, 57, 62, 66, 69].into_iter().enumerate() {
        s.play(&piano, 93.94 + j as f32 * 0.033, n, 2.68, 0.38);
    }

    // Picture cues use absolute seconds. Let the hammers breathe between
    // the lesson click, the 15° keystroke and the opening of the petals.
    s.glass(0.31, 81, 0.23, 0.40);
    s.glass(0.625, 86, 0.24, 0.34);
    s.glass(1.25, 90, 0.28, 0.26);
    s.touch(1.78, 915., 0.52);
    s.halo(3.55, 1.93, [74, 81], 0.34);
    s.glass(4.07, 79, 0.40, 0.33);
    s.glass(4.375, 83, 0.54, 0.08);
    s.glass(4.69, 86, 0.65, -0.22);
    s.glass(5., 81, 0.65, -0.38);
    for (at, gain) in [
        (9.12, 0.95),
        (10.70, 0.66),
        (16.93, 0.63),
        (25.20, 0.66),
        (26.55, 0.78),
        (34.54, 0.55),
        (38.11, 0.54),
        (40.36, 0.68),
        (43.57, 0.54),
    ] {
        s.touch(at, 790., gain);
        s.touch(at + 0.064, 1060., gain * 0.56);
    }
    s.touch(25.51, 616., 1.06);
    s.touch(25.576, 883., 0.58);
    s.glass(28.125, 81, 0.31, -0.38);
    s.glass(28.445, 86, 0.32, 0.38);
    s.glass(28.75, 90, 0.22, 0.05);
    s.glass(40.65, 81, 0.18, 0.32);
    s.glass(42.0, 86, 0.23, -0.14);

    // Wisp releases the spark. Center it, then score the three planes
    // of the monogram in the same A–B–D figure as the piano's final bar.
    s.halo(52.50, 1.88, [76, 81], 0.23);
    s.glass(52.50, 88, 0.34, 0.46);
    s.glass(53.75, 76, 0.40, 0.);
    s.glass(54.375, 81, 0.69, 0.);
    s.glass(55., 83, 0.71, -0.38);
    s.glass(55.625, 86, 0.83, 0.38);
    s.write_master();
}
