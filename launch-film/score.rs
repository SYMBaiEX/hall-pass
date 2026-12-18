// Orbit. 120 BPM, nineteen bars, original instruments. Offline stereo synth.
use std::f32::consts::TAU;
const RATE: usize = 48000;
fn sin(x: f32) -> f32 {
    (x * TAU).sin()
}
fn hz(m: i32) -> f32 {
    440. * 2f32.powf((m - 69) as f32 / 12.)
}
struct Song(Vec<[f32; 2]>);
impl Song {
    fn add(&mut self, at: f32, len: f32, pan: f32, gain: f32, mut f: impl FnMut(f32) -> f32) {
        let start = (at * RATE as f32) as usize;
        let n = (len * RATE as f32) as usize;
        for (i, p) in self.0.iter_mut().skip(start).take(n).enumerate() {
            let t = i as f32 / RATE as f32;
            let x = f(t) * gain * ((len - t) * 80.).min(1.);
            p[0] += x * (1. - pan).sqrt();
            p[1] += x * (1. + pan).sqrt();
        }
    }
    fn bell(&mut self, at: f32, n: i32, vol: f32, pan: f32) {
        let w = hz(n);
        self.add(at, 2.65, pan, vol, |t| {
            let a = (t * 240.).min(1.);
            a * ((sin(w * t + 0.15 * sin(2.01 * w * t) * (-12. * t).exp())
                + 0.48 * sin(w * t * 1.002))
                * 0.69
                * (-2.85 * t).exp()
                + 0.34 * sin(3.02 * w * t) * (-8.2 * t).exp()
                + 0.18 * sin(w * 5.09 * t) * (-16. * t).exp())
        });
    }
}
pub fn compose() {
    let mut song = Song(vec![[0.; 2]; 38 * RATE]);
    let mut seed = 1712u32;
    let mut noise = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed as i32 as f32) / 2147483648.
    };
    // Dadd9 / Bm7 / Gmaj9 / Asus4, with a short Em lift into the coda.
    let chords = [
        [38, 57, 62, 66, 76],
        [35, 57, 62, 66, 73],
        [31, 54, 59, 62, 69],
        [33, 55, 59, 64, 74],
        [40, 55, 59, 62, 69],
    ];
    for (bar, idx) in [0, 1, 2, 3, 1, 3, 0, 1, 2, 0, 4, 3, 1, 2, 3, 0, 2, 3, 0]
        .into_iter()
        .enumerate()
    {
        let t = 2. * bar as f32;
        let chord = chords[idx];
        let strong = (2..12).contains(&bar) || (14..17).contains(&bar);
        for j in 1..5 {
            let w = hz(chord[j]);
            song.add(t, 2.9, (j as f32 - 2.5) * 0.4, 0.038, |x| {
                let a = (x * 4.).min(1.) * (-0.56 * x).exp() * ((2.9 - x) * 1.5).min(1.);
                a * (sin(w * x) + 0.6 * sin(w * 1.004 * x) + 0.27 * sin(w * 1.997 * x))
                    * (0.8 - 0.2 * sin(2. * x + 0.21))
            });
        }
        for off in [0., 0.75, 1.25, 1.75] {
            if !strong && off > 0. {
                continue;
            }
            let w = hz(chord[0]) * if off == 1.75 { 2. } else { 1. };
            song.add(t + off, if strong { 0.52 } else { 1.75 }, 0., 0.19, |x| {
                (x * 42.).min(1.) * (-2.4 * x).exp() * (sin(x * w) + 0.3 * sin(x * w * 2.))
            });
        }
        for (j, k) in [1, 2, 3, 4, 2, 3, 4, 3].into_iter().enumerate() {
            if !strong && j % 3 != 0 {
                continue;
            }
            song.bell(
                t + j as f32 * 0.25,
                chord[k] + if j % 3 == 0 { 12 } else { 0 },
                if j % 3 == 0 { 0.075 } else { 0.043 },
                (j as f32 - 4.) * 0.16,
            );
        }
        if strong || bar == 0 || bar == 18 {
            for off in [0., 0.75, 1., 1.625] {
                if off > 0.
                    && (!strong || off == 0.75 && bar % 2 == 0 || off == 1.625 && bar % 4 != 3)
                {
                    continue;
                }
                song.add(t + off, 0.47, 0., 0.39, |x| {
                    sin(49. * x + 2.91 * (1. - (-58. * x).exp())) * (-9. * x).exp()
                });
            }
        }
        if strong {
            for j in 0..16 {
                let mut prev = 0.;
                song.add(
                    t + j as f32 * 0.125,
                    0.13,
                    if j % 2 == 0 { 0.37 } else { -0.4 },
                    if j % 4 == 2 { 0.057 } else { 0.021 },
                    |x| {
                        let s = noise();
                        let v = s - prev;
                        prev = s;
                        v * (-x * 51.).exp()
                    },
                );
            }
            for off in [0.5, 1.5] {
                song.add(t + off, 0.24, 0., 0.14, |x| {
                    ((-16. * x).exp() * noise() + 0.7 * sin(199. * x) * (-27. * x).exp())
                        * (0.75 + 0.25 * sin(82. * x))
                });
            }
        }
    }
    for (start, notes) in [
        (0., [81, 78, 74, 76]),
        (4., [78, 81, 83, 86]),
        (8., [86, 85, 81, 78]),
        (12., [74, 81, 78, 76]),
        (18., [81, 78, 74, 81]),
        (24., [78, 74, 71, 69]),
        (28., [76, 81, 83, 85]),
        (30., [86, 81, 78, 76]),
        (34., [69, 73, 76, 81]),
    ] {
        for (n, note) in notes.into_iter().enumerate() {
            song.bell(start + [0., 0.375, 0.75, 1.5][n], note, 0.118, 0.11)
        }
    }
    for t in [4., 8., 12., 18., 24., 30., 34., 36.] {
        let mut low = 0.;
        song.add(t - 0.68, 1.55, 0., 0.122, |x| {
            low += 0.2 * (noise() - low);
            low * (-(x - 0.66).abs() * 5.).exp()
        });
    }
    song.bell(36., 86, 0.19, 0.);
    // Asymmetric echoes and a final soft knee.
    let mut out = hound::WavWriter::create(
        "media/Orbit.wav",
        hound::WavSpec {
            channels: 2,
            sample_rate: RATE as u32,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        },
    )
    .unwrap();
    for i in 0..song.0.len() {
        let fade = ((song.0.len() - i) as f32 / (RATE as f32 * 1.38)).min(1.);
        for ch in 0..2 {
            for (d, a) in [(18000, 0.143), (12421, 0.093), (2377 + ch * 119, 0.066)] {
                if i >= d {
                    song.0[i][ch] += song.0[i - d][1 - ch] * a
                }
            }
            out.write_sample((29400. * (1.45 * song.0[i][ch]).tanh() * fade) as i16)
                .unwrap();
        }
    }
    out.finalize().unwrap();
}
