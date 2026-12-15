//! Adaptive lesson toolbar and workspace measurements in logical pixels.
use super::*;

pub(super) const CHAPTER: f32 = 180.;
pub(super) const LESSON: f32 = 202.;
pub(super) const MENU_WIDTH: f32 = 410.;
pub(super) const MENU_HEIGHT: f32 = 360.;
pub(super) const DOT_LIMIT: usize = 7;
pub(super) const DOT_HIT: f32 = 25.;
pub(super) const DOT: f32 = 16.;
pub(super) const CURRENT_DOT: f32 = 21.;
pub(super) const SPLIT: f32 = 900.;
pub(super) const FULL_TOOLBAR: f32 = 1080.;
pub(super) const COMPACT_BAR: f32 = 47.;
pub(super) const SWITCHER: f32 = 40.;
pub(super) const READING_MAX: f32 = 820.;
pub(super) const LAB_MAX: f32 = 1140.;
pub(super) const DRAFT_MAX: f32 = 850.;

pub(super) fn stacked() -> bool {
    viewport().width < SPLIT
}

pub(super) fn bar_height() -> f32 {
    if viewport().width < FULL_TOOLBAR || viewport().height < 620. {
        COMPACT_BAR
    } else {
        layout::LESSON_TOOLBAR
    }
}

pub(super) fn work_height() -> f32 {
    let window = viewport();
    window.height
        - layout::STUDY_BAR
        - window.header()
        - bar_height()
        - if stacked() { SWITCHER } else { 0. }
}

pub(super) fn read_width() -> f32 {
    let fraction = if stacked() { 1. } else { look().share() };
    (viewport().width * fraction).min(READING_MAX)
}

pub(super) fn work_width() -> f32 {
    let fraction = if stacked() { 1. } else { 1. - look().share() };
    (viewport().width * fraction).min(LAB_MAX)
}

pub(super) fn inset(width: f32) -> f32 {
    look().space(if width < 520. || work_height() < 450. {
        space::SM
    } else {
        space::XL
    })
}

pub(super) fn gap() -> f32 {
    look().space(if work_height() < 450. {
        space::XS
    } else {
        space::MD
    })
}

pub(super) fn heading_size() -> u16 {
    if read_width() < 510. || work_height() < 420. {
        ty::SECTION
    } else {
        ty::PAGE
    }
}

pub(super) fn editor_height() -> f32 {
    fit_editor(work_height())
}

fn fit_editor(available: f32) -> f32 {
    // At the minimum height the main tab, editor and Run stay together.
    let compact = (available - 164.).max(90.);
    let standard = (available * 0.5).clamp(layout::EDITOR_MIN, layout::EDITOR);
    // Grow beyond the normal editor height only when the report has room.
    let tall = (available - 300.).min(available * 0.52);
    compact.min(standard).max(tall)
}

#[cfg(test)]
mod tests {
    use super::{COMPACT_BAR, SWITCHER, fit_editor, layout};

    #[test]
    fn editor_grows_without_crowding_out_controls() {
        let min =
            layout::MIN_HEIGHT - layout::STUDY_BAR - layout::SHORT_HEADER - COMPACT_BAR - SWITCHER;
        let mut last = 0.;
        for h in (min as u32)..=2200 {
            let available = h as f32;
            let height = fit_editor(available);
            assert!(height >= last && height >= 90.);
            assert!(height + 164. <= available);
            last = height;
        }
    }
}
