//! Keep the chrome outside the reader's scroll invalidations and the Guide's
//! transcript clock. GPUI refreshes every descendant of a dirty cached parent,
//! so these are siblings, each with its own bounds and input handlers.
use super::*;

#[derive(Clone, Copy)]
enum Part {
    Header,
    Sidebar,
    Page,
    Player,
}

struct Panel {
    hall: WeakEntity<Hall>,
    part: Part,
}

impl Render for Panel {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        reset_ids();
        self.hall
            .update(cx, |s, cx| {
                let extent = if s.sidebar.expanded() { 1. } else { 0. };
                match self.part {
                    Part::Header => s.header(cx).w_full().into_any_element(),
                    Part::Sidebar => s.sidebar_panel(extent, cx).into_any_element(),
                    Part::Page => Viewport::with_sidebar(s.panels.inset.get(), || s.frame(cx))
                        .into_any_element(),
                    Part::Player => s.study_bar(w, cx).into_any_element(),
                }
            })
            .unwrap_or_else(|_| div().into_any_element())
    }
}

pub(in crate::ui) struct Panels {
    inset: std::cell::Cell<f32>,
    header: Entity<Panel>,
    sidebar: Entity<Panel>,
    page: Entity<Panel>,
    player: Entity<Panel>,
}

impl Panels {
    pub(in crate::ui) fn new(cx: &mut Cx) -> Self {
        let hall = cx.entity();
        let mut panel = |part| {
            cx.new(|cx| {
                cx.observe(&hall, |_, _, cx| cx.notify()).detach();
                Panel {
                    hall: hall.downgrade(),
                    part,
                }
            })
        };
        Self {
            inset: Default::default(),
            header: panel(Part::Header),
            sidebar: panel(Part::Sidebar),
            page: panel(Part::Page),
            player: panel(Part::Player),
        }
    }

    pub(in crate::ui) fn active(hall: &Hall, w: &Window) -> bool {
        matches!(hall.page, Page::Study(_) | Page::Guide) && !w.is_a11y_active()
    }

    pub(in crate::ui) fn header(&self) -> AnyElement {
        self.header
            .clone()
            .cached(
                StyleRefinement::default()
                    .w_full()
                    .flex_none()
                    .h(px(viewport().header())),
            )
            .into_any_element()
    }
    pub(in crate::ui) fn sidebar(&self) -> AnyElement {
        self.sidebar
            .clone()
            .cached(StyleRefinement::default().size_full())
            .into_any_element()
    }
    pub(in crate::ui) fn page(&self, inset: f32) -> AnyElement {
        // Keep one reader identity (and scroll state) through resizing,
        // sidebar motion and opening/closing a sheet above the lesson.
        self.inset.set(inset);
        self.page
            .clone()
            .cached(StyleRefinement::default().h_full().min_w_0().flex_1())
            .into_any_element()
    }
    pub(in crate::ui) fn player(&self) -> AnyElement {
        self.player
            .clone()
            .cached(
                StyleRefinement::default()
                    .w_full()
                    .flex_none()
                    .h(px(layout::STUDY_BAR)),
            )
            .into_any_element()
    }
}
