//! Dimensions in logical pixels. Capture once per frame before creating page
//! elements. Grid sizing includes both page gutters and the selected density.
use super::{layout, look, space};
use std::cell::Cell;

#[derive(Clone, Copy, Debug)]
pub(super) struct Viewport {
    pub width: f32,
    window_width: f32,
    keyboard_visible: bool,
    pub height: f32,
}
thread_local! {
    static CURRENT: Cell<Viewport> = const { Cell::new(Viewport{width: layout::WINDOW_WIDTH, window_width: layout::WINDOW_WIDTH, height: layout::WINDOW_HEIGHT, keyboard_visible: false}) };
}
pub(super) fn viewport() -> Viewport {
    CURRENT.get()
}

impl Viewport {
    pub fn update(size: gpui::Size<gpui::Pixels>) {
        CURRENT.set(Viewport {
            width: size.width.into(),
            window_width: size.width.into(),
            keyboard_visible: false,
            height: size.height.into(),
        });
    }

    // Only the page responds to the docked sidebar. The window chrome, dialogs
    // and title-bar height continue to use the original window measurements.
    pub fn with_sidebar<T>(sidebar: f32, render: impl FnOnce() -> T) -> T {
        let original = viewport();
        CURRENT.set(Self {
            width: original.width - sidebar,
            ..original
        });
        let content = render();
        CURRENT.set(original);
        content
    }
    #[cfg(target_os = "ios")]
    pub fn set_keyboard_visible(visible: bool) {
        CURRENT.set(Self {
            keyboard_visible: visible,
            ..viewport()
        });
    }

    // With a landscape phone keyboard up, prioritize the active editor.
    // The study bar retains a Done button to restore navigation.
    pub fn editing_landscape(self) -> bool {
        self.keyboard_visible && self.height < 280.
    }

    pub fn header(self) -> f32 {
        if self.editing_landscape() {
            0.
        } else if self.window_width < layout::DESKTOP {
            layout::SHORT_HEADER
        } else {
            layout::HEADER
        }
    }

    pub fn gutter(self) -> f32 {
        match self.width {
            w if w < 700. => space::MD,
            w if w < layout::DESKTOP => space::XL,
            w if w <= layout::WIDE => layout::COMPACT_MARGIN,
            _ => layout::MARGIN,
        }
    }

    pub fn inner(self) -> f32 {
        (self.width.min(layout::CONTENT) - 2. * self.gutter()).max(0.)
    }

    pub fn columns(self, min: f32, max: usize) -> usize {
        let gap = look().space(space::MD);
        (((self.inner() + gap) / (min + gap)).floor() as usize).clamp(1, max)
    }

    pub fn top(self) -> f32 {
        look().space(
            if self.height < layout::COMPACT_HEIGHT || self.width < 700. {
                space::MD
            } else {
                space::XXL
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn page_grids_fit_at_every_supported_width() {
        for width in layout::MIN_WIDTH as usize..=4096 {
            let v = Viewport {
                width: width as f32,
                window_width: width as f32,
                keyboard_visible: false,
                height: 640.,
            };
            for (minimum, limit) in [(layout::PATH_TILE_MIN, 2), (306., 3), (260., 3)] {
                let columns = v.columns(minimum, limit);
                let cell = (v.inner() - space::MD * (columns - 1) as f32) / columns as f32;
                assert!(cell >= minimum, "{width} yields a {cell} px cell");
                assert!(columns <= limit);
            }
        }
    }
}
