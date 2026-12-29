//! Portrait motion in units of the stage width. Positive Z comes toward
//! the reader. The grip, gaze and cloth all use the same moving origin.
use super::{
    Character,
    rig::{DT, Emotion, V},
};

#[derive(Default)]
pub(super) struct Flight {
    pub offset: V,
    pub velocity: V,
    phase: f32,
    remainder: f32,
    previous: V,
    previous_speed: V,
    position: V,
    speed: V,
}
fn path(id: Character, t: f32) -> V {
    use Character::*;
    let wave = |rate: f32, phase: f32| (t * rate + phase).sin();
    let drift = wave(0.47, 0.4);
    match id {
        // Alternating long and short rises, like a lantern in a draft.
        Wisp => V(
            0.10 * wave(0.96, 0.) + 0.04 * drift,
            0.105 * wave(1.63, 0.7) + 0.039 * wave(0.7, 1.8),
            0.043 * wave(1.03, -0.5),
        ),
        // A pilot coasts, then corrects course in little thrusts.
        Kip => V(
            0.09 * wave(0.86, 1.5) + 0.032 * wave(2.3, 0.),
            0.084 * wave(1.48, 0.2) - 0.052 * wave(2.2, 0.4).max(0.).powi(6),
            0.052 * drift,
        ),
        Luma => V(
            0.055 * wave(1.12, 0.7),
            0.138 * wave(1.55, -0.8) + 0.028 * drift,
            0.067 * wave(1.55, 0.75),
        ),
        Byte => V(
            0.106 * wave(0.72, 0.).tanh(),
            0.053 * drift - 0.111 * wave(1.94, 0.5).abs().powi(3) + 0.041,
            0.032 * wave(1.94, 0.),
        ),
        Puff => V(
            0.10 * wave(0.79, 1.4),
            0.074 * wave(1.27, 0.3) + 0.048 * wave(1.78, 1.),
            0.048 * wave(0.97, 0.9),
        ),
        Sol => V(
            0.08 * wave(1.19, -0.1),
            0.112 * wave(1.19, 1.47) + 0.024 * wave(2.38, 1.1),
            0.05 * wave(0.69, -0.9),
        ),
    }
}

impl Flight {
    pub fn advance(
        &mut self,
        dt: f32,
        id: Character,
        cue: (Emotion, f32),
        cursor: V,
        grip: Option<V>,
    ) {
        self.remainder += dt.clamp(0., 0.08);
        // A 90 Hz frame can land a few float ulps below a tick boundary.
        while self.remainder + 1e-7 >= DT {
            self.remainder = (self.remainder - DT).max(0.);
            self.previous = self.position;
            self.previous_speed = self.speed;
            self.phase += DT;
            let t = self.phase;
            let beat = (cue.1 - self.remainder).max(0.);
            let gesture = Emotion::gesture(beat);
            let home = path(id, t + 0.44 * (t * 0.51).sin());
            let goal = grip.unwrap_or_else(|| {
                let intent = match cue.0 {
                    Emotion::Idle => V::default(),
                    Emotion::Thinking => V(-0.062, -0.064, -0.04),
                    Emotion::Listening => V(0.087, 0.041, 0.061),
                    Emotion::Greeting => V(0.06, -0.067 * (beat * 6.).sin() * gesture, 0.055),
                    Emotion::Encouraging => V(0.071, 0.036 * (beat * 7.).sin() * gesture, 0.065),
                    Emotion::Curious => V(0.064, -0.035, 0.026),
                    Emotion::Celebrating => V(
                        0.043 * (beat * 7.).sin() * gesture,
                        -0.185 * (beat * 5.).sin().powi(2) * gesture,
                        0.081,
                    ),
                };
                let near = (1. - cursor.len()).max(0.);
                let approach = cursor.cap(0.36) * (0.16 * near);
                let drift = if cue.0 == Emotion::Idle { 1. } else { 0.57 };
                home * drift + intent + approach
            });
            let limits = match id {
                Character::Luma | Character::Sol => V(0.085, 0.17, 0.09),
                Character::Puff | Character::Wisp => V(0.177, 0.143, 0.11),
                _ => V(0.121, 0.118, 0.101),
            };
            let bounded = |v: V| {
                V(
                    v.0.clamp(-limits.0, limits.0),
                    v.1.clamp(-limits.1, limits.1),
                    v.2.clamp(-limits.2, limits.2),
                )
            };
            let (spring, drag) = if grip.is_some() {
                (1040., 51.)
            } else {
                (43., 8.2)
            };
            self.speed = (self.speed
                + ((bounded(goal) - self.position) * spring - self.speed * drag) * DT)
                .cap(if grip.is_some() { 2.6 } else { 0.85 });
            let next = self.position + self.speed * DT;
            self.position = bounded(next);
            if next.0 != self.position.0 {
                self.speed.0 *= -0.24;
            }
            if next.1 != self.position.1 {
                self.speed.1 *= -0.24;
            }
        }
        let fraction = self.remainder / DT;
        self.offset = self.previous.mix(self.position, fraction);
        self.velocity = self.previous_speed.mix(self.speed, fraction);
    }
}

#[cfg(test)]
mod tests {
    use super::{Character, Emotion, Flight, V};
    #[test]
    fn gestures_and_grip_follow_the_same_path_across_refresh_rates() {
        for &id in Character::ALL {
            let simulate = |fps: usize| {
                let mut flight = Flight::default();
                let mut positions = Vec::new();
                for frame in 1..=fps * 3 {
                    let age = frame as f32 / fps as f32;
                    let grip = (frame > fps && frame <= fps * 2).then_some(V(0.4, -0.3, 0.));
                    flight.advance(
                        1. / fps as f32,
                        id,
                        (Emotion::Celebrating, age),
                        V::default(),
                        grip,
                    );
                    if frame % (fps / 30) == 0 {
                        positions.push(flight.offset);
                    }
                }
                positions
            };
            let reference = simulate(120);
            for fps in [30, 60, 90] {
                for (a, b) in simulate(fps).iter().zip(&reference) {
                    assert!((*a - *b).len() < 0.001, "{id:?} {fps} {a:?} {b:?}");
                }
            }
        }
    }

    #[test]
    fn stage_drifts_in_depth_and_recovers_after_drag() {
        for &id in Character::ALL {
            let mut f = Flight::default();
            let mut lo = V(1., 1., 1.);
            let mut hi = V(-1., -1., -1.);
            for step in 0..1200 {
                let grip = (step < 28).then_some(V(3., -3., 0.05));
                f.advance(1. / 120., id, (Emotion::Idle, 0.), V::default(), grip);
                let V(x, y, z) = f.offset;
                assert!(x.abs() < 0.19 && y.abs() < 0.18 && z.abs() < 0.12);
                if step > 160 {
                    lo = V(lo.0.min(x), lo.1.min(y), lo.2.min(z));
                    hi = V(hi.0.max(x), hi.1.max(y), hi.2.max(z));
                }
            }
            let span = hi - lo;
            assert!(
                span.0 > 0.09 && span.1 > 0.10 && span.2 > 0.05,
                "{id:?} {span:?}"
            );
        }
    }
}
