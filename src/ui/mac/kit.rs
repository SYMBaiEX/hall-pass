//! Keep selection in Hall's model. Kit owns focus, keyboard activation and
//! accessibility, including the switch's checked state and tab navigation.
use super::*;
use gpui_component::{
    Selectable, Sizable,
    button::{Button, ButtonGroup, ButtonVariants},
    progress::ProgressCircle,
    switch::Switch,
    tab::TabBar,
};

pub(in crate::ui) fn toggle(cx: &Cx, label: &str, selected: bool, action: Act) -> Div {
    let control = Switch::new(SharedString::from(format!("preference-{label}")))
        .accessibility_label(label.to_owned())
        .label(if selected { "On" } else { "Off" })
        .label_side(gpui_component::Side::Left)
        .color(rgb(colors().accent))
        .on_change(cx.listener(move |hall, _, w, cx| hall.act(action.clone(), w, cx)))
        .checked(selected);
    let slot = div()
        .id(SharedString::from(format!("switch-{label}")))
        .child(control);
    #[cfg(feature = "visual-tests")]
    let slot = if label == "Large lesson text" {
        smoke::companion::probe(slot, "large-lesson-text")
    } else {
        slot
    };
    div().child(slot)
}

pub(in crate::ui) fn choices(
    cx: &Cx,
    name: &'static str,
    options: Vec<(String, bool, Act)>,
) -> Div {
    let controls = ButtonGroup::new(name)
        .when(name == "Lesson tools", |g| g.multiple(true))
        .when(
            name == "Lesson tools" || appearance::controls::compact_viewport(),
            |g| g.small(),
        )
        .children(
            options
                .into_iter()
                .enumerate()
                .map(|(i, (text, active, action))| {
                    Button::new((name, i))
                        .accessibility_label(format!("{name}, {text}"))
                        .label(text)
                        .when(active, |b| b.primary())
                        .selected(active)
                        .on_click(
                            cx.listener(move |hall, _, w, cx| hall.act(action.clone(), w, cx)),
                        )
                }),
        );
    let group = div()
        .id(SharedString::from(format!("choices-{name}")))
        .child(controls);
    #[cfg(feature = "visual-tests")]
    let group = match name {
        "Interface" => smoke::companion::probe(group, "interface-style"),
        "Lesson tools" => smoke::companion::probe(group, "lesson-notes"),
        _ => group,
    };
    div().child(group)
}

pub(in crate::ui) fn overview(
    cx: &Cx,
    index: usize,
    rewards: bool,
    select: fn(usize) -> Act,
) -> Div {
    let tabs = TabBar::new("home-overview")
        .segmented()
        .children(
            ["Course", "Path", "Progress"]
                .into_iter()
                .take(if rewards { 3 } else { 2 }),
        )
        .selected_index(index)
        .on_click(cx.listener(move |h, i, w, cx| h.act(select(*i), w, cx)));
    let bar = div().id("overview-slot").child(tabs);
    #[cfg(feature = "visual-tests")]
    let bar = smoke::companion::probe(bar, "overview-tabs");
    row().child(bar)
}

pub(in crate::ui) fn week_summary(heading: &str, goal: String, days: usize, target: usize) -> Div {
    let completed = target > 0 && days >= target;
    let name = if completed { "Goal met" } else { heading };
    let ring = ProgressCircle::new("weekly-study-progress")
        .accessibility_label(goal.clone())
        .size(px(44.))
        .flex_none()
        .color(rgb(if completed {
            colors().green
        } else {
            colors().accent
        }))
        .value(100. * days as f32 / target.max(1) as f32)
        .child(icon(
            if completed { "check" } else { "calendar" },
            mark::MEDIUM,
            colors().ink,
        ));
    row().gap(px(space::SM)).child(ring).child(
        col()
            .min_w_0()
            .child(title(name.to_owned(), ty::SMALL_TITLE))
            .child(txt(goal, ty::CONTROL, colors().soft)),
    )
}

pub(in crate::ui) fn weekly_goal(cx: &Cx, current: usize) -> Div {
    let items = (1..=7)
        .map(|n| {
            let label = if n == 1 {
                "1 day a week".to_owned()
            } else {
                format!("{n} days a week")
            };
            (label, usize::from(n) == current, Act::WeeklyGoal(n))
        })
        .collect();
    let menu = action_menu(cx, "home-weekly-goal", "Weekly goal".into(), items);
    let slot = div().id("weekly-goal-slot").child(menu);
    #[cfg(feature = "visual-tests")]
    let slot = smoke::companion::probe(slot, "weekly-goal");
    div().child(slot)
}

/// Keep the order and actions together. Optional stages (e.g. Example) can
/// disappear without changing which action a keyboard selection dispatches.
pub(in crate::ui) fn segments(
    cx: &Cx,
    id: &'static str,
    options: Vec<(&'static str, String, bool, Act)>,
) -> Div {
    use gpui_component::tab::Tab;
    let current = options.iter().position(|o| o.2).unwrap_or(0);
    let tabs = TabBar::new(id)
        .segmented()
        .when(viewport().inner() < 510., |t| t.small())
        .children(options.iter().map(|(label, description, _, _)| {
            let label = *label;
            let content = div().child(label);
            #[cfg(feature = "visual-tests")]
            let content = content.on_children_prepainted(move |bounds, _, _| {
                smoke::companion::remember(label, bounds[0].center());
            });
            Tab::new().aria_label(description.clone()).child(content)
        }))
        .selected_index(current)
        .on_click(cx.listener(move |h, i: &usize, w, cx| {
            if let Some((_, _, false, action)) = options.get(*i) {
                h.act(action.clone(), w, cx)
            }
        }));
    row().child(div().child(tabs))
}

pub(in crate::ui) fn pages(cx: &Cx, page: usize, total: usize) -> Div {
    let pager = gpui_component::pagination::Pagination::new("library-pages")
        .small()
        .visible_pages(5)
        .total_pages(total)
        .current_page(page + 1)
        .on_click(cx.listener(|h, p: &usize, w, cx| {
            h.act(catalog::Change::Results(p.saturating_sub(1)).into(), w, cx)
        }));
    row().child(pager)
}

pub(in crate::ui) fn ring(
    id: impl Into<ElementId>,
    name: &str,
    done: usize,
    total: usize,
    size: f32,
) -> impl IntoElement {
    goal_ring(
        id,
        format!("{name}, {done} of {total} lessons completed"),
        done,
        total,
        size,
    )
}

pub(in crate::ui) fn goal_ring(
    id: impl Into<ElementId>,
    label: String,
    done: usize,
    total: usize,
    size: f32,
) -> impl IntoElement {
    let complete = done == total && total > 0;
    ProgressCircle::new(id)
        .accessibility_label(label)
        .size(px(size))
        .flex_none()
        .color(rgb(if done == 0 {
            colors().soft
        } else {
            colors().green
        }))
        .value(100. * done as f32 / total.max(1) as f32)
        .when(complete, |v| {
            v.child(icon("check", mark::SMALL, colors().green))
        })
}

pub(in crate::ui) fn progress(
    id: impl Into<ElementId>,
    name: String,
    done: usize,
    total: usize,
    color: u32,
) -> Div {
    div().w_full().child(
        gpui_component::progress::Progress::new(id)
            .accessibility_label(name)
            .small()
            .color(rgb(if done == 0 { colors().soft } else { color }))
            .value(100. * done as f32 / total.max(1) as f32),
    )
}
