use crew::{Character, Crew};
use fframes_media::PreloadedImageData;
use rig::{Emotion, Rig, V};
use std::cell::RefCell;
use std::sync::Arc;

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
        rig.simulate_cape = id == 0;
        Self {
            rig,
            renderer,
            next: -25,
        }
    }
}
thread_local! {
    static ACTORS: RefCell<[Stage;6]> = RefCell::new(std::array::from_fn(Stage::new));
}
pub fn portrait(id: usize, frame: i32, side: usize) -> Arc<PreloadedImageData> {
    ACTORS.with_borrow_mut(|actors| {
        let stage = &mut actors[id];
        if stage.next > frame {
            *stage = Stage::new(id)
        }
        while stage.next <= frame {
            let t = stage.next as f32 / 30.;
            let ph = t * 1.9 + id as f32;
            let (cue, start) = if t < 1.3 {
                (Emotion::Greeting, 0.)
            } else if t < 3.6 {
                (Emotion::Curious, 1.3)
            } else if t < 8. {
                (Emotion::Listening, 3.6)
            } else if t < 10. {
                (Emotion::Celebrating, 8.)
            } else if t < 24. {
                (Emotion::Idle, 10.)
            } else if t < 26. {
                (Emotion::Thinking, 24.)
            } else if t < 30. {
                (Emotion::Encouraging, 26.)
            } else if t < 33.8 {
                (Emotion::Celebrating, 30.)
            } else {
                (Emotion::Greeting, 34.)
            };
            stage.rig.cue = (cue, t - start);
            let velocity = V(240. * ph.cos(), 145. * ph.sin(), 0.);
            let look = V(ph.cos() * 0.9, ph.sin() * 0.6, 0.);
            stage
                .rig
                .advance(1. / 30., velocity, look, false, (33.4..34.15).contains(&t));
            stage.next += 1;
        }
        let mut pixels = stage.renderer.draw(&stage.rig, side, 0xfac482);
        for pixel in pixels.chunks_exact_mut(4) {
            pixel.swap(0, 2)
        }
        Arc::new(PreloadedImageData::new(
            format!("cast-{id}-{frame}"),
            side as _,
            side as _,
            &pixels,
        ))
    })
}
