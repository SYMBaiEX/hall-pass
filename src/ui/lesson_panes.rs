//! The same reading/assignment panes and compact tabs on both hosts.
use super::{navigation_tokens as nav, *};
const COMPACT_SWITCHER: f32 = 34.;
#[cfg(not(target_os = "macos"))]
const COMPACT_SEGMENT: f32 = 32.;
#[cfg(not(target_os = "macos"))]
const COMPACT_SEGMENTED_WIDTH: f32 = 184.;
#[cfg(not(target_os = "macos"))]
fn pane_tab(cx: &Cx, label: &'static str, task: bool, selected: bool) -> Stateful<Div> {
    let active = task == selected;
    let color = if active {
        colors().accent
    } else {
        colors().soft
    };
    tap(
        cx,
        if active {
            format!("{label} · selected")
        } else {
            label.to_owned()
        },
        Act::ShowTask(task),
    )
    .flex()
    .flex_1()
    .min_w_0()
    .h_full()
    .items_center()
    .justify_center()
    .px(px(space::XXS))
    .rounded(px(look().corner(radius::CONTROL)))
    .when(active, |v| v.bg(rgb(colors().control_bottom)))
    .hover(|v| v.bg(rgb(colors().control_hover)))
    .child(
        txt(label, ty::CONTROL, color)
            .font_weight(FontWeight::SEMIBOLD)
            .truncate(),
    )
}

pub(super) fn switcher(
    cx: &Cx,
    read: &'static str,
    work: &'static str,
    selected: bool,
    count: impl IntoElement,
) -> Div {
    #[cfg(target_os = "macos")]
    let segmented = mac::kit::segments(
        cx,
        "lesson-work-pane",
        vec![
            (
                read,
                format!("{read} pane"),
                !selected,
                Act::ShowTask(false),
            ),
            (work, format!("{work} pane"), selected, Act::ShowTask(true)),
        ],
    );
    #[cfg(not(target_os = "macos"))]
    let segmented = row()
        .flex_none()
        .w(px(COMPACT_SEGMENTED_WIDTH))
        .h(px(COMPACT_SEGMENT))
        .items_center()
        .rounded(px(look().corner(radius::CONTROL)))
        .border_1()
        .border_color(rgb(colors().edge))
        .bg(rgb(colors().deep))
        .overflow_hidden()
        .child(pane_tab(cx, read, false, selected))
        .child(pane_tab(cx, work, true, selected));
    row()
        .flex_none()
        .h(px(COMPACT_SWITCHER))
        .items_center()
        .px(px(space::XS))
        .gap(px(space::XS))
        .border_b_1()
        .border_color(rgb(colors().edge))
        .bg(rgb(colors().panel))
        .child(segmented)
        .child(div().flex_1())
        .child(count)
}

pub(super) struct Panes<'a> {
    pub lesson_key: &'a str,
    pub work_key: String,
    pub show_task: bool,
    pub reviewing: bool,
}

pub(super) fn reader(id: &str, left: Div) -> impl IntoElement {
    col()
        .flex_1()
        .min_h_0()
        .items_center()
        .child(left.w_full().max_w(px(nav::READING_MAX)))
        .map(|v| shared::scroll_pane(v, format!("lesson-{id}")))
}

impl Panes<'_> {
    pub fn render(self, nav: Div, left: Div, right: Div, dock: Option<Div>) -> Div {
        let reader = reader(self.lesson_key, left);
        self.with_reader(nav, reader, right, dock)
    }

    pub(super) fn with_reader(
        self,
        nav: Div,
        reader: impl IntoElement,
        right: Div,
        dock: Option<Div>,
    ) -> Div {
        let single = nav::stacked();
        let left_open = !single || !self.show_task;
        let right_open = !single || self.show_task;
        let reading = col()
            .min_w_0()
            .min_h_0()
            .when(!single, |v| {
                v.w(relative(look().share()))
                    .when(look().reverse, |v| v.border_l_1())
                    .when(!look().reverse, |v| v.border_r_1())
                    .border_color(rgb(colors().edge))
            })
            .when(single, |v| v.flex_1())
            .when(!left_open, |v| v.hidden())
            .child(reader);
        let scroll = col()
            .flex_1()
            .min_h_0()
            .items_center()
            .child(right.w_full().max_w(px(if self.reviewing {
                nav::DRAFT_MAX
            } else {
                nav::LAB_MAX
            })))
            .map(|v| shared::scroll_pane(v, format!("lab-{}", self.work_key)));
        let work = col()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .bg(rgba(colors().workspace_overlay))
            .when(!right_open, |v| v.hidden())
            .child(scroll)
            .when_some(dock, |v, dock| {
                v.child(
                    col()
                        .w_full()
                        .flex_none()
                        .border_t_1()
                        .border_color(rgb(colors().edge))
                        .bg(material::fill(Level::Panel))
                        .px(px(nav::inset(nav::work_width())))
                        .py(px(space::XS))
                        .child(dock),
                )
            });
        col().flex_1().min_h_0().min_w_0().child(nav).child(
            div()
                .flex()
                .flex_1()
                .min_h_0()
                .min_w_0()
                .when(look().reverse && !single, |v| v.flex_row_reverse())
                .child(reading)
                .child(work),
        )
    }
}
