//! The lesson and Explore use the same calibrated tank. Composite the liquid
//! between the vessel and glass on the GPU, without rasterizing SVG per frame.
use super::*;
use rune_motion::{Animated, Spring};
use std::time::Instant;

const WIDTH: f32 = 340.;
const HEIGHT: f32 = 270.;
const FLOOR: f32 = 197.;
const TICK: f32 = 15.;

struct Water {
    start: Instant,
    drop: Animated<f32>,
}

impl Water {
    fn new(target: f32) -> Self {
        Self {
            start: Instant::now(),
            drop: Animated::new(target),
        }
    }

    fn frame(&mut self, target: f32, now: f64) -> (f32, bool) {
        self.drop.animate_to(target, Spring::new(0.29, 0.), now);
        if self.drop.is_settled(now) {
            (target, false)
        } else {
            (self.drop.sample(now).clamp(0., 8. * TICK), true)
        }
    }
}

struct Layers {
    back: Arc<RenderImage>,
    water: Arc<RenderImage>,
    front: Arc<RenderImage>,
}

impl Layers {
    fn new(ink: u32) -> Self {
        let svg = include_str!("../../../Art/FieldGuide/tank.svg")
            .replace("currentColor", &format!("#{ink:06x}"));
        let (defs, scene) = svg.split_once("</defs>").unwrap();
        let (vessel, rest) = scene.split_once("<g clip-path=\"url(#vessel)\">").unwrap();
        let (water, glass) = rest.split_once("<!-- glass -->").unwrap();
        let layer = |body: &str| {
            artwork::raster(
                &format!("{defs}</defs>{body}</svg>"),
                WIDTH as u32,
                HEIGHT as u32,
                false,
            )
        };
        // Keep the curved foot filled below the straight-sided travel region.
        let back = layer(&format!(
            r##"{vessel}<rect x="86" y="196" width="144" height="16" clip-path="url(#vessel)" fill="url(#liquid)"/>"##
        ));
        let water = layer(&format!("<g>{water}"));
        let front = layer(glass.trim_end().trim_end_matches("</svg>"));
        Self { back, water, front }
    }
}

#[derive(IntoElement)]
struct Tank {
    target: f32,
    width: f32,
}

impl RenderOnce for Tank {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = colors().ink;
        let layers = w.use_keyed_state(("tank-layers", ink), cx, |_, _| Layers::new(ink));
        let water = w.use_keyed_state("tank-water", cx, |_, _| Water::new(self.target));
        let (drop, moving) = water.update(cx, |state, _| {
            state.frame(self.target, state.start.elapsed().as_secs_f64())
        });
        if moving {
            w.request_animation_frame();
        }
        let layers = layers.read(cx);
        let scale = self.width / WIDTH;
        div()
            .relative()
            .size_full()
            .child(img(layers.back.clone()).absolute().size_full())
            .child(
                div()
                    .absolute()
                    .w_full()
                    .h(px(FLOOR * scale))
                    .overflow_hidden()
                    .child(
                        img(layers.water.clone())
                            .absolute()
                            .top(px(drop * scale))
                            .w_full()
                            .h(px(HEIGHT * scale)),
                    ),
            )
            .child(img(layers.front.clone()).absolute().size_full())
    }
}

pub(in crate::ui) fn render(litres: u8, width: f32) -> Div {
    div()
        .flex_none()
        .w(px(width))
        .h(px(width * HEIGHT / WIDTH))
        .child(Tank {
            target: f32::from(8 - litres.min(8)) * TICK,
            width,
        })
}

#[cfg(test)]
mod tests {
    use super::{TICK, Water};
    #[test]
    fn pump_retargets_in_flight_and_lands_exactly_on_the_refill_tick() {
        let mut water = Water::new(0.);
        assert_eq!(water.frame(0., 0.), (0., false));
        water.frame(6. * TICK, 0.);
        let (middle, moving) = water.frame(6. * TICK, 0.06);
        assert!(moving && middle > 0. && middle < 6. * TICK);
        let (reverse, _) = water.frame(5. * TICK, 0.06);
        assert!((middle - reverse).abs() < 0.001);
        assert_eq!(water.frame(5. * TICK, 1.), (75., false));
    }
}
