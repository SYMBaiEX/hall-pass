//! Wisp's local space uses one half-frame as its unit. +Y is down, +Z faces the camera.
use std::f32::consts::PI;
use std::ops::{Add, Mul, Sub};
use std::sync::LazyLock;
#[derive(Clone, Copy, Default, Debug, PartialEq)]
#[repr(C)]
pub struct V(pub f32, pub f32, pub f32);
impl Add for V {
    type Output = V;
    fn add(self, b: V) -> V {
        V(self.0 + b.0, self.1 + b.1, self.2 + b.2)
    }
}
impl Sub for V {
    type Output = V;
    fn sub(self, b: V) -> V {
        V(self.0 - b.0, self.1 - b.1, self.2 - b.2)
    }
}
impl Mul<f32> for V {
    type Output = V;
    fn mul(self, b: f32) -> V {
        V(self.0 * b, self.1 * b, self.2 * b)
    }
}
impl V {
    pub fn dot(self, b: V) -> f32 {
        self.0 * b.0 + self.1 * b.1 + self.2 * b.2
    }
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn unit(self) -> Self {
        self * (1. / self.len().max(1e-6))
    }
    pub fn cap(self, max: f32) -> Self {
        self * (max / self.len().max(max))
    }
    pub fn cross(self, b: V) -> Self {
        V(
            self.1 * b.2 - self.2 * b.1,
            self.2 * b.0 - self.0 * b.2,
            self.0 * b.1 - self.1 * b.0,
        )
    }
    pub fn mix(self, b: V, t: f32) -> V {
        self + (b - self) * t
    }
}
pub const COLS: usize = 65;
pub const ROWS: usize = 14;
const N: usize = COLS * ROWS;
pub(super) const DT: f32 = 1. / 120.;

fn rest(i: usize) -> V {
    let v = (i / COLS) as f32 / (ROWS - 1) as f32;
    let u = (i % COLS) as f32 / (COLS - 1) as f32;
    let a = u * 2. * PI + (1. - 2. * u) * (0.028 + v.powf(1.42) * 0.473);
    let pleat = (a * 8. + 0.64 * v).cos();
    let r = 0.368 + v * (0.293 + 0.062 * pleat) + 0.029 * (v * PI).sin() - 0.03 * v.powi(8);
    let y = -0.025
        + v * (0.454 + 0.033 * pleat - 0.14 * a.cos() + 0.044 * (a * 3. + 1.1).cos())
        + 0.046 * (1. - v) * (a * 2.).cos();
    V(r * a.sin(), y, r * a.cos() * (0.989 - 0.155 * v))
}

// Indices and rest length fit in eight bytes. Three solver sweeps
// per tick reuse the same ordered strip of constraints.
const _: () = assert!(N <= u16::MAX as usize);
struct Edge(u16, u16, f32);

static PATTERN: LazyLock<[V; N]> = LazyLock::new(|| std::array::from_fn(rest));

// The constraint solver updates both endpoints in place. Running neighboring
// edges consecutively serializes the square roots. Assign each stitch to the
// earliest batch after both endpoints' previous stitches. This preserves the
// exact operation order at every vertex while exposing independent arithmetic.
// The topology is common to all frames and companions.
static STITCHES: LazyLock<Vec<Edge>> = LazyLock::new(|| {
    let pattern = &*PATTERN;
    let mut next = [0; N];
    let mut batches: Vec<Vec<Edge>> = Vec::new();
    for i in 0..N {
        for (x, y) in [(1, 0), (0, 1), (1, 1), (-1, 1)] {
            let col = (i % COLS) as i32 + x;
            if !(0..COLS as i32).contains(&col) || i / COLS + y >= ROWS {
                continue;
            }
            let j = (i / COLS + y) * COLS + col as usize;
            // The sewn collar never moves. Every retained edge has
            // at least one free endpoint, always the second one.
            if j >= COLS {
                let step = next[i].max(next[j]);
                next[i] = step + 1;
                next[j] = step + 1;
                if step == batches.len() {
                    batches.push(Vec::new());
                }
                batches[step].push(Edge(i as u16, j as u16, (pattern[i] - pattern[j]).len()));
            }
        }
    }
    batches.into_iter().flatten().collect()
});

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    pub phase: f32,
    pub gaze: V,
    pub focus: V,
    pub delight: f32,
    // Jaw opening, lip rounding and attention, all in [0,1].
    pub speech: V,
    pub swing: V,
    pub roll: f32,
    pub held: f32,
    pub orb: f32,
    pub blink: f32,
}
impl Pose {
    fn mix(self, next: Self, t: f32) -> Self {
        let lerp = |a: f32, b: f32| a + (b - a) * t;
        Self {
            phase: lerp(self.phase, next.phase),
            gaze: self.gaze.mix(next.gaze, t),
            focus: self.focus.mix(next.focus, t),
            speech: self.speech.mix(next.speech, t),
            delight: lerp(self.delight, next.delight),
            swing: self.swing.mix(next.swing, t),
            roll: lerp(self.roll, next.roll),
            held: lerp(self.held, next.held),
            orb: lerp(self.orb, next.orb),
            blink: lerp(self.blink, next.blink),
        }
    }
}

const CHEER: f32 = 0.41;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub enum Emotion {
    #[default]
    Idle,
    Thinking,
    Curious,
    Listening,
    Encouraging,
    Celebrating,
    Greeting,
}

// The stage supplies seconds since the cue. Feed targets through the existing
// springs so the head, limbs and cloth can settle even if a cue is interrupted.
impl Emotion {
    // Let the gesture finish even if the reply is still streaming.
    pub(super) fn gesture(t: f32) -> f32 {
        let remaining = (1. - t / 1.6).clamp(0., 1.);
        remaining * remaining * (3. - 2. * remaining)
    }
    fn expression(self, t: f32, look: V) -> (f32, f32, V) {
        let gesture = Self::gesture(t);
        let contact = V(0.06, 0.04, 0.);
        match self {
            Self::Idle => (CHEER, 0., look),
            Self::Thinking => (0.14, -0.19, V(0.48, -0.87, 0.)),
            Self::Listening => (0.48, 0.10, V(0.38, 0.34, 0.)),
            Self::Curious => (
                0.56,
                0.16 * gesture,
                contact.mix(V(0.68, 0.08, 0.), gesture),
            ),
            Self::Encouraging => (
                0.56,
                -0.12 * gesture,
                contact + V(0.12, 0.35 * (t * 7.).sin(), 0.) * gesture,
            ),
            Self::Celebrating => (1., 0.19 * (t * 10.).sin() * gesture, contact),
            Self::Greeting => (0.84, 0.13 * (t * 7.).sin() * gesture, contact),
        }
    }
}

pub struct Rig {
    pub cue: (Emotion, f32),
    pub articulation: V,
    pub simulate_cape: bool,
    cape: [V; N],
    previous: [V; N],

    speed: V,
    roll_speed: f32,
    release: f32,
    reaction_blink: f32,
    previous_cue: Emotion,
    remainder: f32,
    current: Pose,
    last: Pose,
}
impl Default for Rig {
    fn default() -> Self {
        let pattern = *PATTERN;
        let resting = Pose {
            delight: CHEER,
            ..Pose::default()
        };
        Self {
            cue: (Emotion::Idle, 0.),
            articulation: V::default(),
            simulate_cape: true,
            cape: pattern,
            previous: pattern,
            speed: V::default(),
            roll_speed: 0.,
            release: 0.,
            reaction_blink: 0.,
            previous_cue: Emotion::Idle,
            remainder: 0.,
            current: resting,
            last: resting,
        }
    }
}
impl Rig {
    // Draw between the last two fixed steps. Verlet already stores both cloth
    // positions, so the stitches can use exactly the same interpolation as the hem.
    pub fn pose(&self) -> Pose {
        self.last.mix(self.current, self.remainder / DT)
    }
    pub fn cloth(&self, i: usize) -> V {
        self.previous[i].mix(self.cape[i], self.remainder / DT)
    }
    pub fn pause(&mut self, mini: bool, gaze: V) {
        self.current.orb = if mini { 1. } else { 0. };
        self.current.gaze = gaze;
        self.current.focus = gaze;
        self.current.held = 0.;
        self.current.delight = CHEER;
        self.current.speech = V::default();
        self.articulation = V::default();
        self.release = 0.;
        self.reaction_blink = 0.;
        self.previous_cue = self.cue.0;
        self.current.blink = 0.;
        self.last = self.current;
    }
    // Positions and rates are independent of the monitor refresh rate.
    pub fn advance(&mut self, seconds: f32, velocity: V, look: V, grab: bool, orb: bool) {
        self.remainder += seconds.clamp(0., 0.08);
        // A 90 Hz frame can land a few float ulps below a tick boundary.
        while self.remainder + 1e-7 >= DT {
            self.remainder = (self.remainder - DT).max(0.);
            self.last = self.current;
            let beat = (self.cue.1 - self.remainder).max(0.);
            self.step(velocity, look, grab, orb, beat);
        }
    }
    fn step(&mut self, velocity: V, look: V, grab: bool, orb: bool, beat: f32) {
        self.current.phase += DT;
        let t = self.current.phase;
        let input = (velocity * 0.001).cap(1.);

        // Eyes acquire a target quickly. The head follows with a slower response.
        let dart = (t * 2.05 + 0.47 * (t * 1.24).sin()).sin().max(0.).powi(24);
        let attentive = matches!(
            self.cue.0,
            Emotion::Thinking | Emotion::Listening | Emotion::Curious | Emotion::Encouraging
        );
        let V(jaw, round, _) = self.articulation;
        let speaking = jaw.max(round).max(self.current.speech.0);
        let idle = self.cue.0 == Emotion::Idle && !grab;
        let glance = if idle { (1. - speaking) * dart } else { 0. };
        let want = V(jaw, round, u8::from(attentive) as f32);
        // Syllables need a quick seal between vowels. Keep the slower
        // listening expression independent of the jaw at the fixed 120 Hz step.
        let previous = self.current.speech;
        self.current.speech = previous.mix(want, 0.43);
        self.current.speech.2 = previous.2 + (want.2 - previous.2) * 0.185;
        let (joy, tilt, look) = if grab {
            Emotion::Idle.expression(0., look.cap(1.))
        } else {
            self.cue.0.expression(beat, look.cap(1.))
        };
        let focus = (look + V(0.21 * (t * 1.61).cos(), -0.24, 0.) * glance).cap(1.);
        self.current.focus = self.current.focus.mix(focus, 0.32);
        // After release the cheeks lift, then the mouth and eyelids relax.
        if grab {
            self.release = self.current.held;
        } else {
            self.release *= 0.966;
        }
        let happy = if grab {
            0.
        } else {
            let after_release = self.release * 4. * (1. - self.release);
            let smile = if idle {
                (t * 1.11 - 0.32).sin().max(0.).powi(10)
            } else {
                0.
            };
            after_release.max((joy + 0.34 * smile).min(1.) * (1. - self.current.held))
        };
        self.current.delight += (happy - self.current.delight) * 0.12;
        self.current.gaze = self.current.gaze.mix(focus, 0.115);
        self.current.held += (u8::from(grab) as f32 - self.current.held) * 0.12;
        self.current.orb += (u8::from(orb) as f32 - self.current.orb) * 0.115;
        // Fast close, a brief hold, and a slower reopening. Vary the
        // interval without changing the fixed-step simulation or using RNG.
        let clock = (t + 0.23 * (t * 1.49).sin() + 0.18 * (t * 0.5).sin()) % 4.27;
        let eyelid = |dt: f32| {
            let u = (1.
                - if dt < 0. {
                    -dt / 0.079
                } else {
                    (dt - 0.025).max(0.) / 0.146
                })
            .clamp(0., 1.);
            u * u * (3. - 2. * u)
        };
        let natural = eyelid(clock - 2.65).max(if (t * 0.5).sin() < 0. {
            eyelid(clock - 3.02)
        } else {
            0.
        });
        // Blink on a change of attention or a firm pickup. Finish an
        // existing blink before starting another one.
        if self.reaction_blink <= 0.
            && self.current.blink < 0.05
            && ((grab && self.last.held < 0.1)
                || (!grab
                    && self.previous_cue == Emotion::Thinking
                    && self.cue.0 != Emotion::Thinking))
        {
            self.reaction_blink = 0.25;
        }
        self.previous_cue = self.cue.0;
        self.reaction_blink = (self.reaction_blink - DT).max(0.);
        self.current.blink = natural.max(eyelid(0.171 - self.reaction_blink));
        // A damped torsional spring hangs the body from the helmet.
        let sway = if idle { 1. } else { 0.35 };
        let angle = 0.032 * self.current.speech.0 + tilt + input.0 * 0.33
            - self.current.gaze.0 * 0.193
            + sway * (0.073 * (t * 1.8 + 2.2).sin() + 0.042 * (t * 3.1).sin());
        self.roll_speed += ((angle - self.current.roll) * 128. - self.roll_speed * 10.) * DT;
        self.current.roll += self.roll_speed * DT;
        let tail = V(
            -input.0 * 0.20 + 0.068 * (t * 2.2).sin(),
            self.current.held * 0.077 - input.1 * 0.088 + 0.016 * (t * 2.3).cos(),
            0.032 * (t * 1.6).sin(),
        );
        self.speed = self.speed + ((tail - self.current.swing) * 110. - self.speed * 9.) * DT;
        self.current.swing = (self.current.swing + self.speed * DT).cap(0.214);
        if !self.simulate_cape || (self.current.orb > 0.997 && orb) {
            return;
        }
        // Each panel has independent mass. The top row is sewn to the collar.
        // Restoring forces preserve the tailored flare, then solve warp, weft and shear.
        let pattern = &*PATTERN;
        self.cape[..COLS].copy_from_slice(&pattern[..COLS]);
        for row in 1..ROWS {
            let v = row as f32 / (ROWS - 1) as f32;
            let swing = self.current.swing * (v * v * 0.53);
            let flutter = 0.02 * (t * 2. - v * 3.).sin();
            for i in row * COLS..(row + 1) * COLS {
                let p = pattern[i];
                let wind = V(
                    -input.0 * 28. - self.roll_speed * 1.4,
                    4. - input.1 * 22.,
                    (t * 3. + p.0 * 6.).sin() * 3.,
                );
                let goal =
                    p + swing + V(flutter, 0.024 * (t * 3. - v * 4. + p.0 * 6.).sin(), 0.) * v;
                let at = self.cape[i];
                let accel = (goal - at) * 175. + wind * v;
                self.cape[i] = at + (at - self.previous[i]) * 0.937 + accel * (DT * DT);
                self.previous[i] = at;
            }
        }
        let edges = &*STITCHES;
        for _ in 0..3 {
            for &Edge(i, j, d) in edges {
                let (i, j) = (usize::from(i), usize::from(j));
                let delta = self.cape[j] - self.cape[i];
                let correction = delta * ((1. - d / delta.len().max(1e-6)) * 0.39);
                if i >= COLS {
                    self.cape[i] = self.cape[i] + correction;
                }
                self.cape[j] = self.cape[j] - correction;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn batched_stitches_preserve_original_order_at_every_vertex() {
        let mut actual = vec![vec![]; N];
        for &Edge(a, b, d) in STITCHES.iter() {
            let (i, j) = (usize::from(a), usize::from(b));
            assert_eq!(d, (PATTERN[i] - PATTERN[j]).len());
            actual[i].push(j);
            actual[j].push(i);
        }
        // Row-major reference order, omitting only pinned-to-pinned edges.
        let mut expected = vec![vec![]; N];
        for i in 0..N {
            let x = i % COLS;
            for j in [
                (x + 1 < COLS).then_some(i + 1),
                Some(i + COLS),
                (x + 1 < COLS).then_some(i + COLS + 1),
                (x > 0).then_some(i + COLS - 1),
            ]
            .into_iter()
            .flatten()
            .filter(|j| (COLS..N).contains(j))
            {
                expected[i].push(j);
                expected[j].push(i);
            }
        }
        assert_eq!(actual, expected);
    }

    #[test]
    fn eyes_lead_the_head_and_release_expression_settles() {
        let mut rig = Rig::default();
        let target = V(1., 0., 0.);
        rig.advance(DT, V::default(), target, true, false);
        assert!(rig.current.focus.0 > rig.current.gaze.0);
        for _ in 0..40 {
            rig.advance(DT, V::default(), target, true, false);
        }
        assert!(rig.current.delight < 0.01);
        for _ in 0..26 {
            rig.advance(DT, V::default(), target, false, false);
        }
        assert!(rig.current.delight > 0.8);
        for _ in 0..265 {
            rig.advance(DT, V::default(), target, false, false);
        }
        assert!((rig.current.delight - CHEER).abs() < 0.01);
        rig.pause(false, V::default());
        assert_eq!(rig.pose().focus, V::default());
        assert_eq!(rig.pose().delight, CHEER);
        assert_eq!(rig.pose().blink, 0.);
    }
    #[test]
    fn chat_cues_move_the_eyes_and_change_the_smile_without_a_grab() {
        let mut rig = Rig::default();
        for emotion in [
            Emotion::Thinking,
            Emotion::Celebrating,
            Emotion::Encouraging,
        ] {
            for tick in 0..48 {
                rig.cue = (emotion, tick as f32 * DT);
                rig.advance(DT, V::default(), V::default(), false, false);
            }
            let pose = rig.pose();
            assert_eq!(pose.held, 0.);
            match emotion {
                Emotion::Thinking => assert!(pose.focus.1 < -0.7 && pose.delight < CHEER),
                Emotion::Celebrating => assert!(pose.delight > 0.95),
                Emotion::Encouraging => assert!((CHEER..0.8).contains(&pose.delight)),
                _ => unreachable!(),
            }
        }
    }

    #[test]
    fn a_reply_reacquires_eye_contact_and_finishes_its_gesture() {
        let mut rig = Rig {
            cue: (Emotion::Thinking, 0.),
            ..Rig::default()
        };
        let pointer = V(-1., 0., 0.);
        for _ in 0..48 {
            rig.advance(DT, V::default(), pointer, false, false);
        }
        let mut peak: f32 = 0.;
        for tick in 1..=216 {
            rig.cue = (Emotion::Curious, tick as f32 * DT);
            rig.advance(DT, V::default(), pointer, false, false);
            peak = peak.max(rig.pose().blink);
        }
        assert!(peak > 0.95);
        assert!(rig.pose().focus.len() < 0.1 && rig.pose().gaze.len() < 0.1);
        assert_eq!(rig.pose().blink, 0.);
        rig.advance(DT, V::default(), pointer, true, false);
        assert!(rig.current.focus.0 < -0.2);
    }

    #[test]
    fn cloth_stays_sewn_and_lags_behind_a_grab() {
        let mut rig = Rig::default();
        for _ in 0..18 {
            rig.advance(1. / 60., V(1100., -450., 0.), V::default(), true, false);
        }
        assert!(rig.current.held > 0.95 && rig.current.roll > 0.2 && rig.current.swing.0 < -0.12);
        assert!((rig.cape[N - 1] - PATTERN[N - 1]).len() > 0.03);
        for _ in 0..120 {
            rig.advance(1. / 60., V::default(), V::default(), false, false);
        }
        assert!(
            rig.current.held < 0.001
                && rig.current.swing.len() < 0.09
                && rig.current.roll.abs() < 0.13
        );
        for (i, p) in rig.cape.iter().enumerate() {
            assert!((*p - PATTERN[i]).len() < if i < COLS { 1e-6 } else { 0.19 });
        }
    }
    #[test]
    fn interpolates_between_ticks_without_stepping_the_simulation() {
        let mut rig = Rig::default();
        let v = V(550., -125., 0.);
        rig.advance(DT, v, v, true, false);
        let start = rig.pose();
        let hem = rig.cloth(N - 1);
        let end = rig.current;
        let next = rig.cape[N - 1];
        rig.advance(DT * 0.5, v, v, true, false);
        assert_eq!(rig.current, end);
        assert_eq!(rig.pose(), start.mix(end, 0.5));
        assert_eq!(rig.cloth(N - 1), hem.mix(next, 0.5));
        assert_ne!(rig.pose(), start);
    }
    #[test]
    fn refresh_rate_does_not_change_the_pose() {
        let simulate = |fps| {
            let mut rig = Rig::default();
            for _ in 0..fps {
                rig.advance(
                    1. / fps as f32,
                    V(300., -400., 0.),
                    V(1., 0., 0.),
                    true,
                    false,
                );
            }
            rig
        };
        let low = simulate(30);
        let high = simulate(120);
        assert!((low.current.phase - high.current.phase).abs() < 0.01);
        for (a, b) in low.cape.iter().zip(high.cape) {
            assert!((*a - b).len() < 0.003)
        }
    }
}
