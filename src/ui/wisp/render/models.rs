//! Companion geometry in local coordinates. Pose supplies time, gaze and spring lag.
use super::*;
use Mat::*;
const X: V = V(1., 0., 0.);
const Y: V = V(0., 1., 0.);
const Z: V = V(0., 0., 1.);
impl Renderer {
    pub(super) fn model(&mut self, p: Pose) {
        match self.crew.selected {
            Character::Kip => self.pilot(p, false),
            Character::Puff => self.pilot(p, true),
            Character::Luma => self.manta(p),
            Character::Sol => self.sun(p),
            Character::Byte => self.terminal(p),
            Character::Wisp => unreachable!(),
        }
    }
    // A swept tube with a reference axis perpendicular to the path.
    pub(super) fn tube(
        &mut self,
        m: Mat,
        segments: usize,
        axis: V,
        path: impl Fn(f32) -> (V, f32),
    ) {
        // Each cross section shares its tangent and basis. Build them once
        // per ring, keeping the same sampling order and exact vertex math.
        static CIRCLE: LazyLock<[(f32, f32); 11]> =
            LazyLock::new(|| std::array::from_fn(|i| (i as f32 * TAU / 10.).sin_cos()));
        let mut rings: Vec<_> = (0..=segments)
            .map(|i| (path(i as f32 / segments as f32), V::default(), V::default()))
            .collect();
        for j in 0..=segments {
            let (next, _) = rings[(j + 1).min(segments)].0;
            let (prev, _) = rings[j.saturating_sub(1)].0;
            let dir = (next - prev).unit();
            let a = axis.cross(dir).unit();
            rings[j].1 = a;
            rings[j].2 = dir.cross(a);
        }
        let circle = &*CIRCLE;
        self.mesh(11, segments + 1, m, false, |i, j| {
            let ((center, r), a, b) = rings[j];
            let (s, c) = circle[i];
            center + (a * s + b * c) * r
        })
    }
    fn rounded(&mut self, center: V, r: V, power: f32, m: Mat) {
        let soft = |v: f32| v.signum() * v.abs().powf(power);
        let (cols, rows) = if r.0 < 0.08 {
            (10, 6)
        } else if r.0 < 0.24 {
            (18, 12)
        } else {
            (36, 22)
        };
        // The superellipsoid is separable. Evaluate fractional powers once per
        // latitude and longitude, especially for Byte's many small keys.
        let mut lon = [(0., 0.); 37];
        let mut lat = [(0., 0.); 23];
        for (x, v) in lon[..=cols].iter_mut().enumerate() {
            let (a, b) = (x as f32 * TAU / cols as f32 + PI).sin_cos();
            *v = (soft(a) * r.0, soft(b) * r.2);
        }
        for (y, v) in lat[..=rows].iter_mut().enumerate() {
            let (s, c) = (y as f32 * PI / rows as f32 - PI * 0.5).sin_cos();
            *v = (soft(s) * r.1, soft(c));
        }
        self.mesh(cols + 1, rows + 1, m, true, |x, y| {
            let (a, b) = lon[x];
            let (s, c) = lat[y];
            center + V(a * c, s, b * c)
        })
    }
    fn pilot(&mut self, p: Pose, puff: bool) {
        let t = p.phase;
        let head = V(0., if puff { -0.374 } else { -0.302 }, 0.);
        let body = V(0., if puff { 0.165 } else { 0.187 }, 0.) + p.swing * 0.24;
        let breath = (t * 2.8).sin();
        self.pivot(body, 0., -0.09, p.swing.0 * 0.46, |f| {
            if puff {
                f.parka(breath);
            } else {
                f.suit(p);
            }
        });
        self.pivot(
            head,
            p.gaze.1 * -0.094,
            0.164 * p.gaze.0,
            -0.087 * breath,
            |f| f.helmet(p, puff),
        );
        for side in [-1., 1.] {
            let step =
                side * (t * (if puff { 2.28 } else { 2.86 }) + 0.71).sin() * (1. - 0.52 * p.held);
            let hip = body + V(side * if puff { 0.212 } else { 0.122 }, 0.159, 0.);
            let foot =
                body + V(
                    side * if puff { 0.256 } else { 0.168 },
                    0.421 - step * 0.048 + 0.028 * p.held,
                    0.012 + step * (if puff { -0.143 } else { 0.239 }),
                ) + p.swing * 0.46;
            let shell = if puff { Quilt } else { Canvas };
            let leg = |u: f32| hip.mix(foot, u) + V(side * 0.026, -0.045, 0.086) * (PI * u).sin();
            self.tube(shell, 18, X, |u| {
                (leg(u), 0.133 + 0.007 * (u * PI * 6.).sin())
            });
            if !puff {
                self.tube(Primary, 5, X, |u| (leg(0.26 + 0.14 * u), 0.138));
            }
            self.pivot(
                foot,
                if puff {
                    0.12 - step * 0.44
                } else {
                    -0.39 + 0.353 * step
                },
                side * 0.139,
                side * -0.19,
                |f| f.boot(false),
            );
            let wave = side < 0.;
            let beat = (t * 5.32).sin() * (0.5 + 0.5 * (t * 1.473).cos());
            let arm = body
                + V(
                    side * if puff { 0.326 } else { 0.227 },
                    if puff { -0.225 } else { -0.056 },
                    0.042,
                );
            let hand = if wave {
                V(
                    -0.627 + beat * 0.057,
                    -0.222 + 0.054 * breath + 0.257 * p.held,
                    if puff { 0.22 } else { 0.341 },
                ) + p.swing * 0.38
            } else {
                body + V(
                    if puff { 0.716 } else { 0.589 },
                    if puff { -0.075 } else { 0.059 } + 0.079 * breath + 0.149 * p.held,
                    0.146,
                ) + p.swing * 0.48
            };
            let sleeve = |u: f32| arm.mix(hand, u) + V(side * 0.048, 0.071, 0.034) * (PI * u).sin();
            let w = if puff { 0.133 } else { 0.115 };
            self.tube(shell, 32, Z, |u| {
                (
                    sleeve(u * 0.738),
                    w + if puff {
                        0.019 * (u * PI * 3.).sin().abs()
                    } else {
                        0.006 * (u * PI * 4.).sin() + 0.003 * (u * PI * 15.).cos()
                    },
                )
            });
            self.oval(arm, V(w, w, w), shell);
            if puff {
                for k in [0.246, 0.492] {
                    self.tube(Scarf, 4, Z, |u| (sleeve(k + 0.018 * (u - 0.5)), w + 0.003));
                }
            }
            self.oval(
                sleeve(0.766),
                V(w, w, w) * 0.79,
                if puff { Canvas } else { Dark },
            );
            if !puff {
                self.tube(Dark, 6, Z, |u| (sleeve(u * 0.114), 0.123));
            }
            if !wave {
                let patch = sleeve(0.256) + Z * (w + 0.012);
                self.oval(patch, V(0.072, 0.072, 0.021), Dark);
                self.sparkle(patch + Z * 0.023, 0.048, 0.19);
            }
            self.tube(if puff { Canvas } else { Dark }, 9, Z, |u| {
                (
                    sleeve(0.562 + u * 0.182),
                    w + 0.006 + 0.006 * (u * PI).sin(),
                )
            });
            self.tube(if puff { Gold } else { Cream }, 4, Z, |u| {
                (sleeve(0.562 + 0.032 * u), w + 0.011)
            });
            let wrist = hand + Z * 0.048;
            self.tube(if puff { Dark } else { Canvas }, 7, Z, |u| {
                (sleeve(0.73).mix(wrist, u), 0.077 - 0.011 * u)
            });
            self.pivot(
                wrist,
                0.,
                0.173 * side,
                if wave { -0.47 + beat * 0.46 } else { 1.99 },
                |f| f.glove(side, wave && !puff, puff),
            );
        }
    }
    fn helmet(&mut self, p: Pose, puff: bool) {
        let t = p.phase;
        let r = if puff {
            V(0.397, 0.282, 0.343)
        } else {
            V(0.458, 0.429, 0.408)
        };
        self.oval(V::default(), r, if puff { Quilt } else { Ceramic });
        if puff {
            let antenna = |u: f32| {
                V(
                    -0.094 * u * u + 0.044 * u * (t * 4.8 - u * 1.23).sin(),
                    -0.246 - 0.194 * u,
                    0.018,
                ) - p.swing * (0.63 * u * u)
            };
            self.tube(Dark, 14, Z, |u| (antenna(u), 0.022 - 0.006 * u));
            self.oval(antenna(0.114), V(0.062, 0.038, 0.062), Gold);
            self.oval(antenna(0.91), V(0.045, 0.04, 0.045), Trim);
            self.oval(antenna(1.), V(0.073, 0.075, 0.073), Enamel);
        } else {
            self.mesh(15, 41, Primary, false, |i, j| {
                let a = (i as f32 / 14. - 0.5) * 0.47;
                let b = j as f32 / 40. * PI;
                V(
                    0.464 * a.sin(),
                    -0.435 * b.sin() * a.cos(),
                    0.411 * b.cos() * a.cos(),
                )
            });
        }
        // Nested gaskets follow the same profile as the optical surface.
        let aperture = if puff {
            V(0.332, 0.151, 0.151)
        } else {
            V(0.391, 0.335, 0.251)
        };
        let z = if puff { 0.241 } else { 0.221 };
        let power = if puff { 0.68 } else { 0.88 };
        for (offset, k, mat) in [
            (-0.055, 1.115, Ceramic),
            (-0.008, 1.054, Dark),
            (0.022, 1., Visor),
        ] {
            self.rounded(
                Z * (z + offset),
                V(aperture.0 * k, aperture.1 * k, aperture.2),
                power,
                mat,
            );
        }
        let lens = |x: f32, y: f32| {
            let q = 2. / power;
            let d = (1. - (x / aperture.0).abs().powf(q) - (y / aperture.1).abs().powf(q)).max(0.);
            V(x, y, z + 0.027 + aperture.2 * d.powf(1. / q))
        };
        for side in [-1., 1.] {
            let eye = |x: f32| {
                let a = if puff { 0.132 } else { 0.177 };
                let h = if puff { 0.046 } else { 0.065 };
                let wink = if side > 0. && puff {
                    p.delight.powi(3)
                } else {
                    0.
                };
                let arch = (1. - p.blink) * (1. - wink) * (1. + 0.16 * p.delight);
                lens(
                    side * a + x * h * (1.27 + 0.16 * p.delight) + p.focus.0 * 0.031,
                    if puff { 0.018 } else { 0.028 } - h * (x * 1.45).cos() * arch
                        + p.focus.1 * 0.021
                        - 0.009 * p.delight,
                )
            };
            // A lifted pilot opens their smiling eyes in surprise.
            let expression = |u: f32| {
                let (sy, cx) = (u * TAU).sin_cos();
                let a = if puff { 0.127 } else { 0.163 };
                let point = lens(
                    side * a + 0.027 * cx + p.focus.0 * 0.027,
                    -0.009 + sy * 0.041 * (1. - p.blink),
                );
                // Curl around the arch without leaving a diagonal stroke as the eye opens.
                let x = if u < 0.5 { 1. - 4. * u } else { 4. * u - 3. };
                eye(x).mix(point, p.held.max(p.speech.2))
            };
            let stroke = 0.015 + 0.003 * p.delight;
            self.tube(Lamp, 24, Z, |u| (expression(u), stroke));
            for e in [0., 0.5] {
                self.oval(expression(e), V(stroke, stroke, stroke), Lamp);
            }
            // Little twin reflections just below the edges of the display.
            let cheek = if puff { 0.69 } else { 1. };
            for i in [0., 1.] {
                self.oval(
                    lens(
                        side * (0.231 + 0.033 * i) * cheek,
                        (0.092 - i * 0.012) * cheek - p.delight * 0.015,
                    ),
                    V(0.011, 0.017, 0.011) * cheek,
                    Amber,
                );
            }
            for (offset, h, mat) in [
                (-0.023, 0.142, Dark),
                (0.006, 0.135, Cream),
                (0.032, 0.11, Silk),
                (0.052, 0.081, Dark),
                (0.058, 0.057, Gold),
            ] {
                self.oval(V(side * (r.0 + offset), 0.02, 0.015), V(0.032, h, h), mat);
            }
        }
        // Two emissive arcs open into a small oval on rounded sounds.
        let size = if puff { 0.71 } else { 1. };
        let V(jaw, round, _) = p.speech;
        // Flatten the smile as the lips part so the lower arc stays on Puff's shallow visor.
        let width = (0.073 + 0.024 * p.delight) * (1. + 0.32 * jaw - 0.52 * round - 0.19 * p.held);
        let stroke = size * (0.013 + 0.004 * jaw);
        let gap = (0.116 * jaw + 0.044 * p.held + 0.027 * p.delight.powi(3)).min(0.132);
        let mouth = |x: f32, lower: f32| {
            let bow = (1. - x * x).max(0.);
            lens(
                size * x * width + p.focus.0 * 0.018,
                size * (0.074
                    + 0.010 * round
                    + 0.042 * bow * (1. - 0.72 * round - 0.71 * jaw - 0.56 * p.held)
                    + (lower - 0.33) * gap * bow.sqrt())
                    + p.focus.1 * 0.013,
            )
        };
        for lip in [0., 1.] {
            self.tube(Lamp, 18, Z, |u| (mouth(-(u * PI).cos(), lip), stroke));
        }
        for side in [-1., 1.] {
            self.oval(mouth(side, 0.), V(stroke, stroke, stroke), Lamp);
        }
    }
    fn suit(&mut self, p: Pose) {
        self.rounded(V(0., 0.019, -0.223), V(0.354, 0.293, 0.148), 0.59, Cream);
        self.rounded(V(0., 0.019, -0.246), V(0.324, 0.273, 0.167), 0.62, Dark);
        self.oval(V::default(), V(0.292, 0.297, 0.244), Canvas);
        self.rounded(Z * 0.036, V(0.287, 0.169, 0.218), 0.7, Dark);
        for s in [-1., 1.] {
            let clip = V(s * 0.173, 0.022, 0.239);
            self.rounded(clip, V(0.069, 0.064, 0.025), 0.37, Gold);
            self.rounded(clip + Z * 0.018, V(0.047, 0.044, 0.016), 0.37, Dark);
        }
        self.rounded(Z * 0.264, V(0.111, 0.114, 0.056), 0.43, Cream);
        self.oval(Z * 0.314, V(0.073, 0.073, 0.025), Primary);
        self.oval(Z * 0.33, V(0.053, 0.053, 0.022), Lamp);
        for j in 0..2 {
            let y = -0.146 + j as f32 * 0.042;
            self.oval(V(0., y, 0.023), V(0.338, 0.081, 0.323), Scarf);
            let ribbon = |u: f32, v: f32| {
                let a = p.phase * 3.88 - 5.5 * u + 0.68 * j as f32;
                let fold = (a + 0.9 * v).cos();
                let lift = 0.346 - 0.183 * j as f32 + 0.056 * p.delight - 0.062 * p.held;
                V(
                    0.179 + 0.593 * u + 0.049 * v * v * u,
                    y + v * (0.064 + 0.051 * u) - u * lift + u * 0.073 * (a + 0.42 * v).sin(),
                    -0.054 + 0.103 * u * fold + 0.053 * (PI * v).cos() - 0.075 * j as f32,
                ) + p.swing * (u * u * 0.36)
            };
            self.mesh(37, 13, Scarf, false, |i, k| {
                ribbon(i as f32 / 36., k as f32 / 6. - 1.)
            });
            // A rolled hem catches the light along the fluttering outer edge.
            let edge = if j == 0 { -1. } else { 1. };
            self.tube(Scarf, 36, Y, |u| (ribbon(u, edge), 0.009));
            self.tube(Scarf, 12, X, |v| (ribbon(1., v * 2. - 1.), 0.009));
        }
        self.oval(V(0.253, -0.128, 0.115), V(0.114, 0.088, 0.107), Scarf);
    }
    fn parka(&mut self, breath: f32) {
        // Inflated down panels share a continuous profile with the harness.
        let coat = |a: f32, b: f32| {
            // Puckers gather at the stitched channels and relax over each baffle.
            let loft = (b * 5. + 0.48).sin().abs();
            let gathering = (a * 64. + b * 9.).cos() * (1. - loft).powi(3);
            let r = b.cos()
                * (0.441 + 0.065 * loft.sqrt() + 0.008 * breath - 0.038 * b.sin()
                    + 0.006 * gathering);
            V(a.sin() * r, 0.418 * b.sin(), a.cos() * r * 0.94)
        };
        self.mesh(81, 71, Quilt, true, |i, j| {
            coat(i as f32 * TAU / 80. + PI, (j as f32 / 70. - 0.5) * PI)
        });
        // A rolled collar bridges the moving helmet and the top baffle.
        self.tube(Quilt, 48, Y, |u| {
            let (s, c) = (u * TAU).sin_cos();
            (V(0.337 * s, -0.306 + 0.032 * c, 0.295 * c), 0.071)
        });
        // Webbing is a flat ribbon with rounded, topstitched edges. It bridges
        // the valleys between the down panels rather than following each fold.
        for side in [-1., 1.] {
            let strap = |u: f32, v: f32| {
                let b = (u - 0.5) * 2.85;
                let a = side * (0.603 + 0.078 * (PI * u).sin()) + v * 0.104;
                let r = b.cos() * (0.515 + 0.008 * breath - 0.038 * b.sin() + 0.006 * (1. - v * v));
                V(a.sin() * r, 0.425 * b.sin(), a.cos() * r * 0.94)
            };
            self.mesh(11, 39, Webbing, false, |i, j| {
                strap(j as f32 / 38., i as f32 / 5. - 1.)
            });
            for edge in [-1., 1.] {
                self.tube(Trim, 31, X, |u| (strap(u, edge), 0.006));
            }
            self.pivot(strap(0.543, 0.), -0.093, 0.681 * side, 0., |f| {
                f.rounded(Z * 0.012, V(0.072, 0.066, 0.026), 0.33, Trim);
                f.rounded(Z * 0.026, V(0.059, 0.048, 0.019), 0.36, Dark);
                f.rounded(Z * 0.044, V(0.043, 0.052, 0.012), 0.29, Webbing);
                f.rounded(Z * 0.056, V(0.061, 0.012, 0.012), 0.4, Gold);
            });
        }
        self.pivot(coat(0., -0.397), 0.34, 0., 0., |f| {
            f.oval(Z * 0.017, V(0.121, 0.121, 0.047), Gold);
            f.oval(Z * 0.047, V(0.089, 0.089, 0.039), Dark);
            f.oval(Z * 0.057, V(0.077, 0.077, 0.046), Mint);
        });
    }
    fn terminal(&mut self, p: Pose) {
        let t = p.phase;
        let base = V(0., -0.202, 0.);
        self.rounded(base, V(0.497, 0.411, 0.339), 0.34, Cream);
        self.rounded(base + Z * 0.273, V(0.486, 0.393, 0.104), 0.33, Ceramic);
        self.rounded(base + Z * 0.306, V(0.473, 0.378, 0.086), 0.36, Cream);
        self.rounded(base + Z * 0.343, V(0.424, 0.331, 0.06), 0.38, Dark);
        self.rounded(base + Z * 0.351, V(0.411, 0.321, 0.076), 0.43, Screen);
        self.oval(base + V(0.357, 0.337, 0.386), V(0.017, 0.017, 0.016), Lamp);
        // Phosphor pixels stay on the CRT while the pupil and eyelids move.
        let cell = |f: &mut Self, x: f32, y: f32, h: f32| {
            f.rounded(
                base + V(x, y, 0.435 - 0.031 * (x * x + y * y)),
                V(0.027, h, 0.008),
                0.29,
                Mint,
            );
        };
        for s in [-1., 1.] {
            let x = 0.171 * s + p.focus.0 * 0.051;
            let y = -0.082 + p.focus.1 * 0.034 - 0.027 * p.delight;
            let smile = p.delight.powi(3) * (1. - p.held);
            let close = p.blink.max(smile);
            // Slide each column into a single stepped arc. Both rows meet
            // at the same height during a blink, even mid-smile.
            for i in [-1., 1.] {
                for j in [-1., 0., 1.] {
                    let dx = i * 0.021 * (1. - close) + j * 0.047 * close;
                    let dy = j * 0.05 * (1. - close) + (j * j - 0.5) * 0.049 * smile;
                    cell(self, x + dx, y + dy, 0.026 - 0.006 * close + 0.006 * p.held);
                }
            }
            for offset in [0., 0.048] {
                self.rounded(
                    base + V(s * (0.213 + offset), 0.034 - 0.021 * p.delight, 0.433),
                    V(0.018, 0.013, 0.007),
                    0.32,
                    Cheek,
                );
            }
            for k in 0..2 {
                let vent = base + V(s * 0.495, -0.17 + k as f32 * 0.068, -0.032);
                self.rounded(vent, V(0.016, 0.022, 0.165), 0.48, Dark);
            }
            self.rounded(
                base + V(s * 0.484, 0.045, -0.038),
                V(0.024, 0.056, 0.239),
                0.4,
                Primary,
            );
            let a = V(0.425 * s, 0.056, 0.012);
            let wave = if s > 0. {
                0.48 + 0.52 * (3.15 * t).cos()
            } else {
                0.
            };
            let hand = V(
                0.694 * s,
                if s > 0. {
                    -0.097 - 0.172 * wave
                } else {
                    0.269 + 0.074 * (t * 3.).sin()
                },
                0.169,
            ) + p.swing * 0.57
                + Y * (p.held * 0.156);
            self.tube(Dark, 18, Z, |u| {
                let bend = V(s * 0.055, 0.102, -0.017) * (PI * u).sin();
                (a.mix(hand, u) + bend, 0.063 + 0.005 * (u * PI * 8.).cos())
            });
            self.pivot(hand, 0., -0.27, s * (0.24 - 0.45 * wave), |f| {
                f.glove(s, false, false)
            });
            let step = s * (t * 3.42 + 0.746).sin() * (1. - 0.73 * p.held);
            let leg = V(s * 0.157, 0.246, -0.057);
            let shoe = V(
                s * (0.281 + 0.037 * step),
                0.604 - 0.083 * step * step - 0.046 * p.held,
                0.292 * step + 0.041,
            ) + p.swing * 0.85;
            self.tube(Dark, 18, X, |u| {
                (
                    leg.mix(shoe, u) + V(0.026 * s, -0.068, 0.127) * (PI * u).sin(),
                    0.077 + 0.006 * (u * PI * 10.).cos(),
                )
            });
            self.pivot(
                shoe,
                0.25 + 0.83 * step,
                s * 0.17,
                0.28 * s - p.swing.0,
                |f| f.boot(true),
            );
        }
        let V(jaw, round, _) = p.speech;
        // Keep the phosphor blocks but slide them continuously. A one-cell
        // jump barely separates the strokes at the small guide size.
        let gap = (jaw * (0.172 - 0.052 * jaw) + p.held * 0.037).min(0.120);
        let y = 0.103 + 0.014 * p.delight - 0.014 * round;
        let square = (jaw * 3.).min(1.);
        for k in -2i32..=2 {
            let x = p.focus.0 * 0.023 + k as f32 * (0.048 + 0.004 * jaw - 0.018 * round);
            if k.abs() == 2 {
                let center = 0.059 + gap * 0.35;
                let height = 0.024 + gap * 0.39;
                cell(
                    self,
                    x,
                    center + (y - center) * square,
                    height + (0.018 + gap * 0.6 - height) * square,
                )
            } else {
                cell(self, x, y + gap * 0.6, 0.022);
                if gap > 0.002 {
                    cell(self, x, y - gap * 0.6, 0.021);
                }
            }
        }
        // Canted keyboard with an inset deck, offset rows and a single space bar.
        let rim: [(f32, f32); 17] = std::array::from_fn(|i| {
            let (s, c) = (i as f32 * TAU / 16.).sin_cos();
            let scale = (s.powi(6) + c.powi(6)).powf(-1. / 6.);
            (c * scale, s * scale)
        });
        self.pivot(V(0., 0.252, 0.268) + p.swing * 0.102, 0.33, 0., 0., |f| {
            f.rounded(V::default(), V(0.43, 0.169, 0.155), 0.38, Cream);
            f.rounded(Z * 0.129, V(0.387, 0.135, 0.04), 0.32, Dark);
            for row in 0..3 {
                for k in -3i32..=3 {
                    if row == 2 && k.abs() == 1 {
                        continue;
                    }
                    let ink = match (row, k) {
                        (0, 3) | (2, 3) => Primary,
                        (1, -3) | (2, -3) | (2, -2) => Dark,
                        _ => Cream,
                    };
                    let phase = t * 5. - k as f32 * 0.95 - row as f32 * 1.83;
                    let pressed = 0.021 * phase.sin().max(0.).powi(8) * (1. - p.held);
                    let width = if row == 2 && k == 0 { 0.15 } else { 0.046 };
                    let key = V(k as f32 * 0.105, (row - 1) as f32 * 0.076, 0.18 - pressed);
                    // Profile from the buried stem, over the bevel, into the dish.
                    let profile = [
                        (1., -0.046),
                        (1., 0.019),
                        (0.95, 0.036),
                        (0.8, 0.046),
                        (0.6, 0.044),
                        (0.32, 0.041),
                        (0., 0.04),
                    ];
                    f.mesh(17, profile.len(), ink, false, |i, j| {
                        let (radius, z) = profile[j];
                        let (x, y) = rim[i];
                        key + V(width * x * radius, 0.031 * y * radius, z)
                    });
                }
            }
        });
    }
    fn boot(&mut self, sneaker: bool) {
        let shell = if sneaker { Scarf } else { Canvas };
        self.rounded(V(0., -0.059, -0.059), V(0.124, 0.099, 0.134), 0.67, shell);
        self.oval(
            V(0., -0.12, -0.056),
            V(0.132, 0.047, 0.14),
            if sneaker { Cream } else { Dark },
        );
        self.rounded(V(0., 0.004, 0.023), V(0.146, 0.112, 0.213), 0.78, shell);
        self.rounded(
            V(0., 0.075, 0.023),
            V(0.153, 0.064, 0.218),
            0.59,
            if sneaker { Cream } else { Dark },
        );
        self.rounded(
            V(0., 0.115, 0.023),
            V(0.143, 0.037, 0.21),
            0.59,
            if sneaker { Silk } else { Visor },
        );
        for k in -2i32..=2 {
            self.rounded(
                V(0., 0.152, 0.023 + k as f32 * 0.065),
                V(0.119 - 0.008 * (k * k) as f32, 0.006, 0.013),
                0.52,
                if sneaker { Cream } else { Dark },
            );
        }
        if sneaker {
            for s in [-1., 1.] {
                self.tube(Cream, 12, Y, |u| {
                    (
                        V(s * (0.139 - 0.027 * u), 0.044 - 0.127 * u, 0.11 - 0.146 * u),
                        0.012,
                    )
                });
            }
            for j in 0..3 {
                let z = j as f32 * 0.041;
                self.tube(Silk, 8, Z, |u| {
                    let x = u * 2. - 1.;
                    (
                        V(x * 0.087, -0.126 + 0.26 * z + 0.021 * x * x, 0.049 + z),
                        0.012,
                    )
                });
            }
        }
    }
    fn glove(&mut self, side: f32, paw: bool, dark: bool) {
        let m = if dark { Dark } else { Canvas };
        self.oval(V::default(), V(0.113, 0.106, 0.09), m);
        for i in -1..=1 {
            let x = i as f32;
            let tip = V(
                0.068 * x,
                if paw {
                    -0.103 + 0.024 * x * x
                } else {
                    -0.049 + 0.011 * x * x
                },
                if paw { 0.011 } else { 0.038 },
            );
            self.oval(tip, V(0.045, if paw { 0.078 } else { 0.059 }, 0.052), m);
            if paw {
                self.oval(tip + V(0., -0.016, 0.049), V(0.026, 0.035, 0.012), Primary);
            }
        }
        self.oval(V(-side * 0.093, -0.012, 0.052), V(0.057, 0.063, 0.049), m);
        if paw {
            self.oval(V(0., 0.012, 0.087), V(0.059, 0.046, 0.016), Primary);
        }
    }
    // Render a group about a local pivot. The same frame carries every attached
    // detail, down to the tread and laces of a rotating shoe.
    fn pivot(&mut self, center: V, pitch: f32, yaw: f32, roll: f32, draw: impl FnOnce(&mut Self)) {
        let saved = (self.origin, self.right, self.down, self.forward);
        self.origin = self.world(center);
        let (s, c) = roll.sin_cos();
        let (x, y) = (
            self.right * c + self.down * s,
            self.down * c - self.right * s,
        );
        let (s, c) = yaw.sin_cos();
        let z = self.forward * c + x * s;
        self.right = x * c - self.forward * s;
        let (s, c) = pitch.sin_cos();
        self.down = y * c + z * s;
        self.forward = z * c - y * s;
        draw(self);
        (self.origin, self.right, self.down, self.forward) = saved;
    }
    fn sparkle(&mut self, c: V, r: f32, angle: f32) {
        self.mesh(25, 5, Lamp, false, |i, j| {
            let a = i as f32 * TAU / 24.;
            let q = a + angle;
            let v = j as f32 * 0.25;
            let w = r * (0.41 + 0.59 * (a * 2.).cos().powi(6)) * v;
            c + V(q.cos() * w, q.sin() * w, r * 0.3 * (1. - v * v))
        });
    }
    // The lips and tongue share a surface. As the jaw drops, follow
    // each character's face so the lower lip doesn't sink into the cheek.
    fn laugh(&mut self, c: V, r: f32, p: Pose, surface_z: impl Fn(f32, f32) -> f32) {
        let V(jaw, round, _) = p.speech;
        let width = r * (1. + 0.17 * p.delight + 0.09 * jaw - 0.38 * round - 0.25 * p.held);
        let open = 0.32 + 0.39 * p.delight + 0.92 * jaw + 0.35 * p.held;
        let follow = (jaw + round).min(1.);
        let lip = |x: f32, y: f32| {
            let h = (1. - x * x).max(0.).sqrt();
            let top = h * (0.22 * h - 0.08 - 0.39 * round - 0.20 * jaw);
            let bow = top + y * open * h;
            let mut point = c + V(
                x * width,
                r * bow,
                r * (0.036 - 0.18 * x * x - 0.22 * bow * bow),
            );
            if follow > 0. {
                point.2 += follow * (surface_z(point.0, point.1) + 0.006 - point.2);
            }
            point
        };
        self.mesh(29, 11, Mouth, false, |i, j| {
            lip(-(i as f32 * PI / 28.).cos(), j as f32 * 0.1)
        });
        self.mesh(21, 6, Tongue, false, |i, j| {
            let u = i as f32 * 0.1 - 1.;
            let a = (1. - u * u).max(0.);
            lip(u * 0.74, 1. - a * (0.06 + 0.39 * j as f32 * 0.2)) + Z * (0.003 + 0.004 * a)
        });
    }
    fn sun(&mut self, p: Pose) {
        let t = p.phase;
        self.mesh(161, 25, Corona, false, |i, j| {
            let a = i as f32 * TAU / 160.;
            let b = (j as f32 / 24. - 0.5) * PI;
            let pulse = (t * 3. - a * 3.).sin();
            let ray = (a * 10.).cos();
            let r = (0.686 + (0.071 + 0.016 * pulse + 0.018 * p.delight) * ray) * b.cos();
            let theta = a + t * 0.19;
            let curl = (0.028 * pulse + 0.035 * p.delight) * (1. + ray) * b.cos();
            V(
                r * theta.cos(),
                r * theta.sin(),
                0.208 * b.sin() - 0.064 + curl,
            )
        });
        self.oval(V::default(), V(0.539, 0.539, 0.499), Sun);
        let face_z = |x: f32, y: f32| 0.499 * (1. - (x * x + y * y) / 0.539f32.powi(2)).sqrt();
        for s in [-1., 1.] {
            let eye = V(s * 0.221, -0.118, 0.) + p.focus * 0.041;
            let arc = |x: f32| {
                let a = eye.0 + (0.076 + 0.009 * p.delight) * x;
                let b = eye.1
                    + (0.069 - 0.066 * p.blink + 0.016 * p.delight - 0.053 * p.held)
                        * -(x * 1.53).cos()
                    + 0.018 * s * x * p.delight;
                V(a, b, face_z(a, b) + 0.005)
            };
            let attention = p.speech.2.max(p.held);
            let thickness = 0.024 * (1. - 0.91 * attention);
            if thickness > 0.003 {
                self.tube(Mouth, 18, Z, |u| (arc(u * 2. - 1.), thickness));
                for e in [-1., 1.] {
                    self.oval(arc(e), V(1., 1., 1.) * thickness, Mouth);
                }
            }
            if attention > 0.02 {
                let center = arc(0.) + Y * 0.019;
                self.pivot(center, -0.22, s * 0.43, 0., |f| {
                    let h = 1. - 0.87 * p.blink;
                    f.oval(V::default(), V(0.062, 0.082 * h, 0.032) * attention, Iris);
                    f.oval(
                        V(-0.016, -0.024 * h, 0.03) * attention,
                        V(0.017, 0.017 * h, 0.006) * attention,
                        Silk,
                    );
                });
            }
            let cheek_y = -0.022 - 0.024 * p.delight;
            let cheek = V(s * 0.291, cheek_y, face_z(0.291, cheek_y) + 0.003);
            self.pivot(cheek, 0., s * 0.55, 0., |f| {
                f.oval(V::default(), V(0.074, 0.034, 0.014), Cheek);
                for i in [-1., 1.] {
                    f.oval(V(i * 0.021, -0.008, 0.014), V(0.008, 0.008, 0.004), Silk);
                }
            });
        }
        self.laugh(
            V(p.focus.0 * 0.024, -0.012 + p.focus.1 * 0.021, 0.506),
            0.123,
            p,
            face_z,
        );
        let orbit = |u: f32| {
            let a = u * TAU;
            let (s, c) = (-0.225 + 0.084 * (t * 1.7).cos() + p.swing.0).sin_cos();
            let x = 0.919 * a.cos();
            let y = (0.327 + 0.027 * (t * 2.).cos()) * a.sin();
            V(x * c - y * s, x * s + y * c, 0.828 * a.sin())
        };
        self.tube(Orbit, 96, Y, |u| (orbit(u), 0.053));
        // Follow the upper edge of the tilted ring in its normal plane.
        let crest = |u: f32| {
            let tangent = (orbit(u + 0.001) - orbit(u - 0.001)).unit();
            orbit(u) + tangent.cross(Y.cross(tangent)).unit() * -0.051
        };
        self.tube(Gold, 96, Y, |u| (crest(u), 0.008));
        let position = t * 0.15 + 0.367;
        let moon = orbit(position);
        self.oval(moon, V(0.066, 0.066, 0.066), Gold);
        self.oval(moon + Z * 0.048, V(0.043, 0.043, 0.02), Amber);
        self.sparkle(moon + Z * 0.066, 0.034 + 0.009 * (t * 4.).sin(), t);
    }
    fn manta(&mut self, p: Pose) {
        let t = p.phase;
        // The ribbon twists as its trailing edge catches up to the head.
        let tail = |u: f32| {
            let a = TAU * u - t * 1.86;
            V(
                0.254 * a.sin() * u.sqrt(),
                -0.012 + 0.723 * u + 0.035 * a.cos(),
                -0.421 - 0.053 * u + 0.061 * a.sin(),
            ) + p.swing * (u * u)
        };
        let fin = |u: f32, v: f32| {
            let dir = tail(u + 0.003) - tail((u - 0.003).max(0.));
            let cross = V(-dir.1, dir.0, 0.).unit();
            let fan = (1. - ((u - 0.86) * 6.).powi(2)).max(0.);
            let w = (0.054 + 0.105 * (1. - u).powi(4) + 0.071 * fan) * ((1. - u) * 10.).min(1.);
            let twist = 0.68 * (u * TAU + t).sin();
            tail(u) + cross * (v * w) + Z * (w * (0.5 - 0.58 * v * v + v * twist))
        };
        self.mesh(65, 13, Primary, false, |i, j| {
            fin(i as f32 / 64., j as f32 / 6. - 1.)
        });
        self.tube(Primary, 52, Z, |u| (fin(u, 1.), 0.012 * (1. - u * u)));
        // The light sits in the fin, including when the ribbon twists away.
        let star = fin(0.86, 0.);
        self.oval(star, V(0.064, 0.064, 0.027), Primary);
        self.sparkle(star + Z * 0.024, 0.076, t * 0.64);
        for side in [-1., 1.] {
            // Rounded leading edge, swept-back tips, curved luminous markings.
            let wing = |u: f32, v: f32| {
                let phase = t * 2.87 - u * 2.15 + side * 0.19 - 0.47 * v;
                let flap = u * (0.144 * phase.sin() + 0.042 * p.held - 0.072 * p.delight);
                let chord = (1. - u.powi(4)).max(0.).sqrt();
                let bow = 0.081 * (u * PI).sin();
                let q = v - 0.5;
                V(
                    side * (0.901 * u),
                    -0.042 - 0.342 * u * u
                        + flap
                        + q * 0.522 * chord
                        + bow
                        + 0.046 * (v * PI).sin(),
                    -0.211
                        + 0.016 * u
                        + 0.209 * chord * (1. - q * q * 3.)
                        + 0.17 * (1. - v)
                        + 0.074 * phase.cos() * u,
                ) + p.swing * (0.31 * u * u)
            };
            self.mesh(41, 21, Wing, false, |x, y| {
                wing(x as f32 / 40., y as f32 / 20.)
            });
            self.tube(Primary, 40, Z, |u| (wing(u, 0.), 0.036 - 0.026 * u));
            self.tube(Lamp, 40, Z, |u| (wing(u, 0.056), 0.007));
            for k in 0..8 {
                let center = 0.3 + 0.089 * k as f32;
                self.mesh(7, 9, Lamp, false, |i, j| {
                    let v = j as f32 * 0.125;
                    let x = (i as f32 / 3. - 1.) * 0.034 * (PI * v).sin() * (1.3 - v);
                    wing(center + x + 0.077 * (0.5 - v), 0.33 + 0.35 * v) + Z * 0.005
                });
            }
            for k in 0..3 {
                self.tube(Lamp, 14, Z, |u| {
                    (
                        wing(0.1 + 0.18 * u, 0.95 - 0.49 * u * u - 0.11 * k as f32) + Z * 0.009,
                        0.012 * (PI * u).sin(),
                    )
                });
            }
        }
        let c = V(0., -0.245, 0.165);
        let face_z = |x: f32, y: f32| {
            let x2 = (x / 0.474).powi(2);
            let v = (y - 0.056 * x2) / 0.256;
            0.312 * (1. - x2 - v * v).sqrt() - 0.121 * x2 * x2
        };
        // The crown narrows toward the horns and fans out into the fins.
        self.mesh(57, 37, Sea, true, |i, j| {
            let a = i as f32 * TAU / 56. + PI;
            let b = (j as f32 / 36. - 0.5) * PI;
            let x = a.sin() * b.cos();
            c + V(
                0.474 * x,
                0.256 * b.sin() + 0.056 * x * x,
                0.312 * a.cos() * b.cos() - 0.121 * x * x * x * x,
            )
        });
        for s in [-1., 1.] {
            self.tube(Primary, 22, Z, |u| {
                let sway = (t * 2.87 - 1.4 * u + s * 0.19).sin() * 0.034;
                (
                    c + V(
                        s * (0.226 + 0.066 * (u * PI).sin() + (sway - 0.077) * u * u),
                        -0.14 - 0.247 * u + 0.056 * u * u,
                        0.02 + 0.085 * u,
                    ) + p.swing * (0.35 * u * u),
                    0.092 * (1. - u * u) + 0.004,
                )
            });
            let eye = c + V(s * 0.224, -0.014, 0.269);
            self.pivot(eye, 0., s * 0.34, 0., |f| {
                let h = (1. - 0.9 * p.blink) * (1. - 0.39 * p.delight + 0.08 * p.held);
                f.oval(V::default(), V(0.085, 0.093 * h, 0.036), Dark);
                let iris = Z * 0.009 + V(0.011 * p.focus.0, 0.009 * h * p.focus.1, 0.);
                f.oval(iris, V(0.076, 0.082 * h, 0.044), Iris);
                let glint = ((h - 0.14) * 2.6).clamp(0., 1.);
                if glint > 0.001 {
                    f.oval(
                        V(-0.022, -0.029 * h, 0.05) + iris,
                        V(0.016, 0.015, 0.006) * glint,
                        Silk,
                    );
                    f.oval(
                        V(0.022, 0.025 * h, 0.041) + iris,
                        V(0.008, 0.008, 0.005) * glint,
                        Amber,
                    );
                }
            });
            let cheek_y = 0.082 - 0.019 * p.delight;
            let cheek = c + V(0.26 * s, cheek_y, face_z(0.26, cheek_y) + 0.003);
            self.pivot(cheek, -0.25, 0.43 * s, 0., |f| {
                f.oval(V::default(), V(0.062, 0.027, 0.012), Cheek);
                for i in [-1., 1.] {
                    f.oval(V(i * 0.018, -0.008, 0.011), V(0.006, 0.006, 0.004), Lamp);
                }
            });
            for (x, y, r) in [
                (0.143, -0.169, 0.051),
                (0.298, -0.105, 0.032),
                (0.074, -0.129, 0.019),
                (0.233, -0.142, 0.012),
                (0.317, -0.057, 0.01),
            ] {
                let z = face_z(x, y);
                self.pivot(c + V(s * x, y, z + 0.007), -0.43, 0.41 * s, 0., |f| {
                    f.sparkle(
                        V::default(),
                        r * (1. + 0.109 * (t * 3. + x * 29.).sin()),
                        0.21 * s,
                    )
                });
            }
        }
        self.sparkle(c + V(0., -0.122, face_z(0., -0.122) + 0.006), 0.057, 0.19);
        self.laugh(
            c + V(0.015 * p.focus.0, 0.026 + 0.012 * p.focus.1, 0.317),
            0.103,
            p,
            |x, y| c.2 + face_z(x - c.0, y - c.1),
        );
    }
}
