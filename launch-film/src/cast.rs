use crew::{Character, Crew};
use fframes_media::PreloadedImageData;
use rig::{Rig, V};
use std::cell::RefCell;
use std::sync::Arc;

// Keep the app's spring and cloth solve. Direct the facial performance and
// camera-relative pose afterwards, before the renderer constructs the mesh.
mod rig {
    pub use super::physics::*;
    #[derive(Default)]
    pub struct Rig {
        pub physics: super::physics::Rig,
        pub directed: Option<Pose>,
    }
    impl std::ops::Deref for Rig {
        type Target = super::physics::Rig;
        fn deref(&self) -> &Self::Target {
            &self.physics
        }
    }
    impl std::ops::DerefMut for Rig {
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.physics
        }
    }
    impl Rig {
        pub fn pose(&self) -> Pose {
            self.directed.unwrap_or_else(|| self.physics.pose())
        }
    }
}

fn rise(s: f32) -> f32 {
    let x = s.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
fn beat(s: f32, at: f32, width: f32) -> f32 {
    rise(1. - (s - at).abs() / width)
}
fn span(s: f32, start: f32, end: f32) -> f32 {
    rise((s - start) * 3.) * rise((end - s) * 3.)
}

// Short closed parts between the vowel targets make the thought readable
// without sound. Time is absolute; shape is width in seconds, jaw, rounding.
const QUESTION: &[(f32, f32, f32, f32)] = &[
    (10.94, 0.26, 0.97, 0.8),
    (11.32, 0.19, 0.46, 0.1),
    (11.69, 0.25, 0.76, 0.2),
    (11.99, 0.14, 0.38, 0.4),
    (12.36, 0.28, 1., 0.1),
];
const HINT: &[(f32, f32, f32, f32)] = &[
    (15.43, 0.27, 0.87, 0.89),
    (15.89, 0.27, 1., 0.13),
    (16.20, 0.15, 0.35, 0.05),
    (16.42, 0.14, 0.3, 0.45),
    (16.77, 0.21, 0.71, 0.88),
    (17.29, 0.31, 0.93, 0.77),
];
const ANSWER: &[(f32, f32, f32, f32)] = &[
    (21.93, 0.36, 0.91, 1.),
    (22.78, 0.18, 0.52, 0.1),
    (23.10, 0.32, 0.91, 0.05),
    (23.51, 0.17, 0.46, 0.1),
    (23.79, 0.23, 0.96, 0.15),
];

#[derive(Default)]
struct Action {
    look: V,
    lean: f32,
    joy: f32,
    speech: V,
    recoil: V,
    blink: f32,
    tempo: f32,
    lower_arms: f32,
}

fn act(id: usize, t: f32) -> Action {
    let in_lesson = (9.5..30.).contains(&t);
    let side = if (id == 0) == in_lesson { 1. } else { -1. };
    let phase = id as f32 * 1.57 + t * 2.84;
    let mut a = Action {
        look: V(side * 0.74, -0.08 + 0.12 * phase.sin(), 0.),
        joy: 0.52,
        ..Default::default()
    };
    if t < 5. && id == 0 {
        // Watch the flower, follow the spark to the argument, then look up.
        let flower = 1. - rise((t - 1.19) / 0.5);
        let underline = span(t, 1.55, 2.63);
        let hello = span(t, 1.88, 3.44);
        let dive = rise((t - 3.52) / 0.71);
        a.look = V(
            0.73 * flower - 0.73 * underline - 0.8 * dive,
            -0.65 * flower + 0.53 * underline - 0.54 * dive + 0.19 * beat(t, 2.68, 0.32),
            0.,
        );
        a.lean = 0.2 * underline - 0.15 * hello + 0.08 * (t * 5.).sin();
        a.blink = beat(t, 1.79, 0.12) + beat(t, 3.93, 0.13);
        a.speech = V(
            0.34 * beat(t, 0.43, 0.29) + 0.59 * beat(t, 2.34, 0.41),
            0.5 * dive,
            0.,
        );
        a.joy = 0.62 + 0.37 * hello;
        a.recoil = V(
            640. * beat(t, 1.01, 0.48) - 950. * dive,
            560. * beat(t, 2.6, 0.5),
            0.,
        );
    } else if t < 30. {
        let puzzle = span(t, 7.85, 10.44);
        let flower = span(t, 4.47, 8.45);
        let math = span(t, 18.03, 23.24);
        let aha = beat(t, 21.93, 0.55);
        let approval = beat(t, 23.89, 0.81);
        let cheer = span(t, 24.72, 29.97);
        let launch = beat(t, 29.49, 0.42);
        let yes = beat(t, 22.75, 0.23) + 0.89 * beat(t, 23.31, 0.24);
        let ask = span(t, 14.55, 16.77);
        let hint = span(t, 17.05, 19.83);
        let speak = if id == 1 {
            ask + span(t, 21.74, 24.12)
        } else {
            hint
        };
        let syllables = if id == 0 {
            HINT
        } else if t < 20. {
            QUESTION
        } else {
            ANSWER
        };
        let dialogue_shift = if id == 0 {
            1.91
        } else if t < 20. {
            4.24
        } else {
            0.73
        };
        for &(center, width, jaw, round) in syllables {
            let b = beat(t, center + dialogue_shift, width);
            a.speech.0 += jaw * b;
            a.speech.1 += round * b;
        }
        a.speech.2 = span(t, 7.64, 21.98);
        a.lean += side * (0.08 * math + 0.10 * hint + 0.025 * speak);
        a.look.0 += side * (0.22 * ask + 0.14 * hint - 0.48 * math + 0.14 * (t * 4.8).cos() * math);
        a.look.1 -= 0.62 * math;
        if id == 1 {
            // Drop the waving paw in doubt, raise it on the answer.
            a.lower_arms = 0.78 * span(t, 8.17, 10.79) + 0.67 * span(t, 17.64, 21.94);
            a.look.1 += 0.48 * flower * (t * 3.7).sin() - 0.58 * puzzle - 0.64 * aha
                + 0.23 * beat(t, 12.09, 0.21);
            a.lean += -0.28 * flower + 0.35 * puzzle
                - 0.22 * beat(t, 9.53, 0.4)
                - 0.24 * beat(t, 11.66, 0.74)
                + 0.23 * beat(t, 12.59, 0.58)
                + 0.16 * aha;
            a.joy += 0.31 * flower - 0.44 * span(t, 7.84, 13.) - 0.21 * math + 0.39 * approval;
            a.speech.0 += 0.67 * beat(t, 8.14, 0.42);
            a.speech.1 += 0.96 * puzzle;
            a.blink = beat(t, 9.75, 0.14) + beat(t, 21.58, 0.14);
            a.recoil.0 = 840. * beat(t, 4.51, 0.64) - 440. * beat(t, 5.14, 0.46);
        } else {
            a.look.0 += 0.24 * yes;
            a.lean -= 0.18 * yes;
            a.look.1 += 0.75 * yes - 0.42 * beat(t, 16.85, 0.48);
            a.joy += 0.33 * approval + 0.25 * yes;
            a.lean += 0.25 * ask - 0.29 * beat(t, 15.89, 0.62) + 0.22 * beat(t, 17.47, 0.51);
            a.blink = beat(t, 14.68, 0.14) + 0.64 * yes;
            a.recoil.0 = -990. * beat(t, 10.14, 0.66) + 330. * beat(t, 10.78, 0.5);
            a.recoil.1 = 620. * yes;
        }
        a.recoil.1 += -770. * aha - 960. * launch;
        a.look.1 += 0.18 * a.speech.0 - 0.52 * cheer - 0.63 * launch;
        a.lean += 0.20 * cheer * (7.1 * t + side).sin();
        a.joy += 0.45 * cheer;
        a.speech.0 += 0.56 * cheer * beat(t, 26.09 + side * 0.18, 0.56);
    } else if t >= 44. {
        // First compress under the falling spark. Open the mouth briefly,
        // then whip toward the next receiver, eyes leading the head.
        let slot = ((id + 5) % 6) as f32;
        let s = t - 46.25 - 1.25 * slot;
        let catch = beat(s, 0.10, 0.24);
        let toss = beat(s, 0.39, 0.23);
        let turn = rise((s - 0.05) / 0.47);
        let aim = if id == 0 { -0.86 } else { 0.92 };
        let waiting = span(s, -1.39, 0.24);
        let finale = span(t, 53.15, 55.);
        let view = rise((t - 52.36) / 0.84);
        a.look.0 = (-0.83 * (1. - turn) + aim * turn) * (1. - view) + view * ((2.5 - slot) * 0.32);
        a.look.1 = -0.32 - 0.59 * waiting + 1.44 * catch - 0.74 * toss - 0.55 * finale;
        a.blink = catch;
        a.lower_arms = 0.84 * catch;
        a.lean =
            0.24 * waiting - 0.34 * catch + 0.35 * aim * toss + 0.22 * finale * (phase * 2.6).cos();
        a.speech = V(0.9 * beat(s, -0.03, 0.32) + 0.59 * toss, waiting, waiting);
        a.joy += 0.46 * turn - 0.35 * waiting;
        a.recoil = V(
            -730. * catch + 790. * aim * toss,
            900. * catch - 880. * toss - 910. * finale,
            0.,
        );
        // The manta flaps, Sol's satellite whips round, Byte kicks both feet.
        a.tempo = [0.09, 0.29, 0.93, 0.50, 0.34, 1.21][id] * rise((s + 0.15) / 0.71);
        if t >= 55. {
            let wave = span(t, 55., 57.96);
            a.look = V(
                a.look.0 * (1. - rise((t - 55.) / 0.35)) - 0.63 * beat(t, 57.61, 0.95),
                a.look.1 * (1. - rise((t - 55.) / 0.35)) + 0.44 * beat(t, 57.68, 0.71),
                0.,
            );
            a.lean = 0.19 * (t * 7.1).sin() * wave;
            a.joy = 0.80 + 0.19 * wave;
            a.blink = beat(t, 56.82, 0.14);
            a.speech = V(0.43 * beat(t, 56.35, 0.29), 0., 0.);
        }
    }
    a.joy = a.joy.clamp(0., 1.);
    a.look = a.look.cap(1.);
    a
}
// Advance the original rig on its own 120 Hz simulation clock. A 60 fps
// export samples every second pose, including after seeks and warm-up.
const TICKS_PER_SECOND: i32 = 120;
pub(super) fn tick(seconds: f32) -> i32 {
    (seconds * TICKS_PER_SECOND as f32).round() as i32
}
struct Stage {
    rig: Rig,
    renderer: render::Renderer,
    next: i32,
}
impl Stage {
    fn new(id: usize) -> Self {
        let mut renderer = render::Renderer::default();
        renderer.crew = Crew::default().pick(Character::ALL[id]);
        let mut rig = Rig::default();
        rig.physics.simulate_cape = id == 0;
        Self {
            rig,
            renderer,
            // V4 integrated through the end of its first 1/30s interval at
            // frame zero. Preserve all 104 + 40 * id steps, including zero.
            next: 1 - (104 + id as i32 * 40),
        }
    }
    fn perform(&mut self, id: usize, frame: i32) {
        if self.next > frame + 1 {
            *self = Self::new(id)
        }
        while self.next <= frame {
            let t = self.next as f32 / TICKS_PER_SECOND as f32;
            let a = act(id, t);
            let phase = t * 1.9 + id as f32;
            self.rig.articulation = a.speech;
            self.rig.advance(
                1. / TICKS_PER_SECOND as f32,
                a.recoil + V(103. * phase.cos(), 78. * phase.sin(), 0.),
                a.look,
                false,
                false,
            );
            self.next += 1;
        }
        let a = act(id, frame as f32 / TICKS_PER_SECOND as f32);
        let mut p = self.rig.physics.pose();
        // Cancel the desktop's fixed three-quarter bias. The actors now face
        // their partner instead of facing away on opposite sides of the frame.
        let (yaw, lean, head) = match Character::ALL[id] {
            Character::Wisp => (0.221, -0.217, 0.32),
            Character::Kip => (-0.37, 0.207, 0.484),
            Character::Luma => (0.045, -0.18, 0.32),
            Character::Byte => (0.37, -0.156, 0.32),
            Character::Puff => (-0.33, 0.105, 0.484),
            Character::Sol => (0.03, -0.16, 0.32),
        };
        p.phase += a.tempo;
        p.gaze.0 = (p.gaze.0 * 0.62 - yaw) / head;
        p.gaze.1 *= 1.55;
        p.blink = p.blink.max(a.blink);
        if matches!(Character::ALL[id], Character::Kip | Character::Puff) {
            p.held = a.lower_arms;
        }
        p.roll = p.roll * 0.47 + a.lean - lean * 0.90 * (1. - 0.72 * p.held);
        p.speech.2 = a.speech.2;
        p.delight = a.joy;
        self.rig.directed = Some(p);
    }
}

thread_local! {
    static ACTORS: RefCell<[Stage;6]> = RefCell::new(std::array::from_fn(Stage::new));
}
pub fn portrait(id: usize, frame: i32, side: usize) -> Arc<PreloadedImageData> {
    ACTORS.with_borrow_mut(|actors| {
        let stage = &mut actors[id];
        stage.perform(id, frame);
        let mut pixels = stage.renderer.draw(&stage.rig, side, 0xfac482);
        for pixel in pixels.as_chunks_mut::<4>().0 {
            pixel.swap(0, 2);
        }
        Arc::new(PreloadedImageData::new(
            format!("cast-{id}-{frame}-{side}"),
            side as _,
            side as _,
            &pixels,
        ))
    })
}
