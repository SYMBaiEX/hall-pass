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

// Exponential response of a critically damped spring sampled on the
// display clock. The bounded gain keeps short deltas moving even at 120 Hz.
pub(in crate::ui) fn pen_follow(seconds: f32) -> f32 {
    let (position, _) = Spring::new(0.065, 0.).sample(0., 20., 1., seconds);
    position.clamp(0., 1.)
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

// Stagger the first few rows by one frame each, then finish together.
// Fade in place so a click on a newly filtered result always hits its target.
fn row_phase(index: usize, t: f32) -> f32 {
    let delay = index.min(4) as f32 * 0.07;
    reveal(((t - delay) / (1. - delay)).clamp(0., 1.))
}

pub(in crate::ui) fn settle(
    id: impl Into<super::ElementId>,
    index: usize,
    content: super::Div,
) -> super::AnyElement {
    use super::*;
    if !material::motion() {
        return content.into_any_element();
    }
    content
        .with_animation(
            id,
            Animation::new(Duration::from_millis(230)),
            move |v, t| v.opacity(0.6 + row_phase(index, t) * 0.4),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn late_rows_start_later_and_finish_on_the_same_frame() {
        assert!(row_phase(0, 0.2) > row_phase(3, 0.2));
        for row in [0, 2, 4, usize::MAX] {
            assert_eq!(row_phase(row, 0.), 0.);
            assert_eq!(row_phase(row, 1.), 1.);
            for frame in 1..=60 {
                assert!(
                    row_phase(row, frame as f32 / 60.) >= row_phase(row, (frame - 1) as f32 / 60.)
                );
            }
        }
    }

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
