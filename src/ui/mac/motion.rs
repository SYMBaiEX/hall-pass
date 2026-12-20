//! Sample Rune's analytic springs on GPUI's display clock. No second render loop.
use rune_motion::Spring;

// One unit is the full travel of the panel. Keep the spring critically damped
// so the drawer never crosses the window edge.
const PANEL: Spring = Spring::new(0.145, 0.0);
const REVEAL: Spring = Spring::new(0.8, 0.0);
const SUCCESS: Spring = Spring::new(0.82, 0.34);

pub(in crate::ui) fn panel(from: f32, velocity: f32, target: f32, seconds: f32) -> (f32, f32) {
    let (position, velocity) = PANEL.sample(from, velocity, target, seconds);
    (position.clamp(0., 1.), velocity)
}

// GPUI passes normalized time. Land on the exact pixel at the last frame.
fn unit(spring: Spring, t: f32) -> f32 {
    if t >= 1. {
        1.
    } else {
        spring.sample(0., 0., 1., t).0
    }
}

pub(in crate::ui) fn reveal(t: f32) -> f32 {
    unit(REVEAL, t)
}

pub(in crate::ui) fn success_scale(t: f32) -> f32 {
    0.65 + 0.35 * unit(SUCCESS, t)
}

// The reward slot is fixed. Only the medal grows, leaving the text still.
pub(in crate::ui) fn medal_scale(seconds: f32) -> f32 {
    0.4 + 0.6 * unit(SUCCESS, seconds / 0.58)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reversing_a_drawer_carries_velocity_and_stays_inside_the_window() {
        for frame in 1..28 {
            let (x, v) = panel(0., 0., 1., frame as f32 / 120.);
            let (start, speed) = panel(x, v, 0., 0.);
            assert!((start - x).abs() < 1e-5 && (speed - v).abs() < 1e-4);
            assert!(panel(x, v, 0., 0.235).0 * 208. < 0.25);
        }
    }

    #[test]
    fn feedback_pops_once_and_panels_never_overshoot() {
        assert!(success_scale(0.5) > 1.);
        assert!(medal_scale(0.29) > 1.);
        assert_eq!(medal_scale(2.), 1.);
        assert_eq!(success_scale(1.), 1.);
        assert_eq!(reveal(0.), 0.);
        assert_eq!(reveal(1.), 1.);
        for i in 1..=100 {
            assert!(reveal(i as f32 / 100.) >= reveal((i - 1) as f32 / 100.));
        }
    }
}
