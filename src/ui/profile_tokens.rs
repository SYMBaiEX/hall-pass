//! Profile calendar geometry and intensity ramp. Width adapts to the page.
use super::{colors, look};

pub fn heat() -> [u32; 5] {
    if look().modern() {
        let c = colors();
        return [
            c.control_top,
            c.studied,
            super::mix(c.panel, c.green, 45),
            super::mix(c.panel, c.green, 70),
            c.green,
        ];
    }
    [
        // Light controls nearly match the card surface. Keep empty dates
        // visible while reserving the accent scale for actual submissions.
        if look().scheme.light() {
            colors().hover
        } else {
            colors().control_top
        },
        colors().studied,
        colors().selected_edge,
        colors().reward_bottom,
        colors().reward_top,
    ]
}
pub const CELL: f32 = 14.;
pub const CELL_GAP: f32 = 3.;
// Preserve a usable pointer target even when the year needs two lines.
pub const MIN_CELL_WIDTH: f32 = 10.;
pub const CELL_RADIUS: f32 = 3.;
pub const MONTH_HEIGHT: f32 = 20.;
pub const LABEL_WIDTH: f32 = 37.;
pub const LEVEL_WIDTH: f32 = 204.;
pub const LEVEL_COMPACT: f32 = 180.;
pub const FULL_PROFILE: f32 = 920.;
pub const METRIC_WIDTH: f32 = 127.;
pub const RECORD_WIDTH: f32 = 360.;
