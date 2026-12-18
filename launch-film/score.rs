// The Missing Petal • G major • 24 bars, 96 bpm. Each beat lasts 625 ms.
// All WAVs are individual dry notes. See music/README.md for provenance.
use std::f32::consts::PI;
const SR: usize = 44100;
const BEAT: f32 = 0.625;
type Pair = [f32; 2];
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
    // A soft grain over the paper and a rush of air as the petal opens.
    fn air(&mut self, at: f32, len: f32, gain: f32, cut: f32) {
        let mut lp = 0.;
        let mut last = 0.;
        for i in 0..(len * SR as f32) as usize {
            let t = i as f32 / SR as f32 / len;
            lp += cut * (self.dice() - lp);
            let mut sample = lp;
            if cut > 0.5 {
                sample -= last;
                last = lp;
            }
            let x = sample * (PI * t).sin().powi(2) * gain * (1. + 0.11 * (t * 61.).sin());
            let p = &mut self.mix[(at * SR as f32) as usize + i];
            p[0] += x * (1.35 - t * 0.7);
            p[1] += x * (0.65 + t * 0.7);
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
            let gain = 0.233 / (0.49 + power).powf(0.31);
            for x in pair {
                let y = x * gain;
                let knee = if y.abs() < 0.55 {
                    y
                } else {
                    y.signum() * (0.55 + 0.252 * ((y.abs() - 0.55) / 0.252).tanh())
                };
                let end = ((self.mix.len() - i) as f32 / (SR as f32 * 1.47)).min(1.);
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
    let stick = Section(vec![load(60, "Claves1_Hit_v1_rr1_Sum".into())], -0.35);
    let log = Section(vec![load(45, "LogDrumLo_MedM_v2_rr2_Sum".into())], 0.1);
    let mut s = Stage {
        mix: vec![[0.; 2]; 60 * SR],
        seed: 463,
    };
    // Voicings from the bottom up. Hold the ninth over the last tonic.
    let g = [43, 50, 59, 62, 67];
    let c = [36, 48, 55, 64, 71];
    let em = [40, 47, 55, 64, 67];
    let d = [38, 50, 57, 62, 66];
    let am = [45, 52, 60, 64, 67];
    let gb = [47, 50, 59, 62, 67];
    let df = [42, 50, 57, 62, 66];
    let ds = [38, 50, 57, 62, 67];
    let chart = [
        g, c, em, ds, am, gb, c, d, em, df, c, g, gb, am, c, d, em, gb, c, d, em, d, g, g,
    ];
    // Performed melodic phrases. Eighth-note positions within a measure.
    let phrases: [&[(i32, i32)]; 24] = [
        &[(0, 71), (2, 74), (3, 76), (6, 74)],
        &[(0, 67), (3, 69), (4, 71), (7, 67)],
        &[(0, 71), (2, 74), (3, 76), (5, 79), (6, 78)],
        &[(0, 74), (3, 69)],
        &[(2, 69), (3, 71), (5, 72)],
        &[(0, 71), (4, 67), (5, 69), (7, 71)],
        &[(0, 76), (3, 74), (4, 72), (6, 71)],
        &[(0, 69), (5, 66), (6, 67), (7, 69)],
        &[(0, 71), (3, 74), (4, 76), (7, 74)],
        &[(0, 69), (2, 74), (4, 78), (6, 81)],
        &[(0, 83), (2, 81), (3, 79), (6, 76)],
        &[(0, 74), (3, 71), (6, 67)],
        &[(0, 71), (2, 74), (3, 76), (6, 74)],
        &[(0, 72), (3, 71), (4, 69), (7, 67)],
        &[(0, 64), (2, 67), (3, 71), (5, 72), (6, 76)],
        &[(0, 74), (3, 69), (4, 71), (6, 69)],
        &[(0, 67), (3, 71), (5, 74), (6, 76)],
        &[(0, 74), (4, 71), (5, 69), (6, 67)],
        &[(0, 76), (2, 79), (3, 83), (6, 81)],
        &[(0, 78), (3, 76), (4, 74), (6, 69)],
        &[(0, 71), (2, 74), (3, 76), (5, 79), (6, 83)],
        &[(0, 81), (3, 79), (4, 78), (6, 74)],
        &[(0, 79), (3, 74), (4, 71)],
        &[(0, 67)],
    ];
    for (i, ch) in chart.into_iter().enumerate() {
        let t = i as f32 * 4.;
        let vol = [
            0.76, 0.72, 0.74, 0.56, 0.60, 0.62, 0.71, 0.73, 0.81, 0.91, 1.03, 0.89, 0.83, 0.79,
            0.84, 0.9, 0.82, 0.77, 0.86, 0.95, 1., 0.97, 0.88, 0.46,
        ][i];
        for (index, &(e, n)) in phrases[i].iter().enumerate() {
            let at = t + e as f32 * 0.5 + if e % 2 == 1 { 0.035 } else { 0. };
            let voice = match i {
                4 | 5 => &pizz,
                6 | 7 => &flute,
                _ => &piano,
            };
            let strength = if e == 0 {
                1.0
            } else if e == 3 {
                0.97
            } else {
                0.78
            };
            // Lift the damper before neighboring notes become a cluster.
            let next = phrases[i].get(index + 1).map_or(8, |p| p.0);
            let step = (next - e) as f32 * 0.5;
            let length = match i {
                6 | 7 => (step + 0.19).min(2.35),
                23 => 3.98,
                _ => (step + 0.59).min(2.84),
            };
            s.play(voice, at, n, length, strength * vol);
            if [10, 11, 18, 19, 20, 21, 22].contains(&i) && e == 0 {
                s.play(&vln, at - 0.41, n, 4.75, 0.42 * vol);
            }
            if (12..18).contains(&i) && e % 2 == 0 {
                s.play(&pizz, at, n - 12, 1.25, 0.29 * vol);
            }
        }
        if i == 23 {
            break;
        }
        if i == 0 {
            s.play(&piano, t, ch[0], 4.46, 0.51 * vol);
        }
        s.play(&piano, t + 0.025, ch[1], 3.75, 0.57 * vol);
        s.play(&piano, t + 0.065, ch[2], 3.15, 0.39 * vol);
        if ![3, 4, 5, 9, 21].contains(&i) {
            for (beat, k) in [(0.55, 3), (1.51, 2), (2.05, 1), (2.56, 3), (3.53, 2)] {
                s.play(
                    &piano,
                    t + beat,
                    ch[k],
                    1.93,
                    if beat < 2. { 0.34 * vol } else { 0.28 * vol },
                );
            }
        }
        if i >= 1 && i != 4 {
            s.play(&cello, t - 0.28, ch[0], 4.96, 0.53 * vol);
            if i != 3 {
                s.play(&vln, t - 0.71, ch[3], 5.27, 0.35 * vol);
            }
        }
        if (2..22).contains(&i) && i != 3 {
            s.play(&bass, t, ch[0], 1.72, 0.71 * vol);
            s.play(&bass, t + 2.02, ch[1], 1.43, 0.43 * vol);
            if i >= 8 && i != 21 {
                for (e, k) in [(1, 2), (3, 3), (4, 2), (7, 4)] {
                    s.play(&pizz, t + e as f32 * 0.5 + 0.035, ch[k], 1., 0.31 * vol);
                }
            }
        }
        if (8..22).contains(&i) {
            s.play(&drum, t, 36, 1.7, 0.46 * vol);
            if i != 10 && i != 21 {
                for beat in [1.03, 3.02] {
                    s.play(&tap, t + beat, 60, 0.45, 0.105 * vol);
                    s.play(&log, t + beat + 0.013, 51, 0.66, 0.17 * vol);
                }
                for j in 0..8 {
                    s.air(
                        (t + j as f32 * 0.5) * BEAT,
                        0.107,
                        if j % 2 == 1 { 0.062 } else { 0.031 },
                        0.72,
                    );
                }
                if i % 2 == 1 {
                    s.play(&stick, t + 3.57, 57, 0.43, 0.082);
                }
            }
        }
    }
    // Sweeps of graphite, then a cascade of harmonic overtones at the reveal.
    for at in [0.11, 0.63, 1.22, 1.72, 2.44, 2.91, 3.62, 4.33] {
        s.air(at, 0.46, 0.036, 0.74);
    }
    for at in [4.97, 9.81, 14.92, 19.96, 24.96, 30., 45., 54.96] {
        s.air(
            at - 0.68,
            1.34,
            if at == 24.96 { 0.55 } else { 0.24 },
            0.047,
        );
    }
    for (i, n) in [50, 57, 62, 66, 69, 74, 78, 81].into_iter().enumerate() {
        s.play(&piano, 38.41 + i as f32 * 0.19, n, 1.8, 0.32);
    }
    for (t, n, len) in [
        (41., 79, 1.5),
        (42.5, 76, 1.6),
        (44., 74, 3.1),
        (67., 71, 1.25),
        (68., 74, 1.78),
        (70., 69, 1.5),
        (72., 67, 2.1),
        (74., 71, 2.),
        (76., 74, 3.1),
        (80., 76, 2.1),
        (82., 79, 2.),
        (84., 81, 1.7),
        (86., 78, 1.8),
        (88., 79, 3.2),
    ] {
        s.play(&flute, t, n, len, 0.25);
    }
    s.play(&drum, 88., 35, 2.4, 0.32);
    s.play(&piano, 88.15, 69, 3.6, 0.26);
    s.play(&piano, 92.08, 55, 3.83, 0.19);
    s.write_master();
}
