use super::*;
use gpui_component::{
    button::Button,
    menu::{DropdownMenu, PopupMenuItem},
};
use std::cell::Cell;
pub(super) fn action_menu(
    cx: &Cx,
    id: &'static str,
    label: String,
    items: Vec<(String, bool, Act)>,
) -> impl IntoElement + use<> {
    let hall = cx.weak_entity();
    Button::new(id)
        .accessibility_label(label.clone())
        .label(label)
        .dropdown_caret(true)
        .h(px(layout::ACTION))
        .bg(rgb(colors().panel))
        .border_color(rgb(colors().edge))
        .text_color(rgb(colors().ink))
        .dropdown_menu(move |menu, _, _| {
            let mut menu = menu
                .min_w(px(layout::NAV_MENU_WIDTH))
                .max_h(px(
                    (viewport().height - viewport().header() - space::LG).min(320.)
                ))
                .scrollable(true);
            for (name, selected, act) in &items {
                let hall = hall.clone();
                let act = act.clone();
                let item = PopupMenuItem::new(name.clone());
                menu = menu.item(item.checked(*selected).on_click(move |_, w, app| {
                    let _ = hall.update(app, |v, cx| v.act(act.clone(), w, cx));
                }));
            }
            menu
        })
}

#[cfg(not(target_family = "wasm"))]
pub(super) fn course_label(m: &Module, c: &Course) -> &'static str {
    course_kind(&m.id, &c.id, c.project)
}
pub(super) fn course_kind(path: &str, id: &str, project: bool) -> &'static str {
    if !project {
        return "Course";
    }
    // Format 1 encodes project status as a boolean. The independent studios
    // have stable unit IDs in these two official syllabi.
    let unit = id.split('-').next().unwrap_or_default();
    let independent = match path {
        "org.hallpass.cs" => unit
            .strip_prefix("cs")
            .and_then(|n| n.parse::<u8>().ok())
            .is_some_and(|n| (11..=21).contains(&n)),
        "org.hallpass.general" => unit
            .strip_prefix("ge")
            .and_then(|n| n.parse::<u8>().ok())
            .is_some_and(|n| (6..=11).contains(&n)),
        _ => false,
    };
    if independent {
        "Independent project"
    } else {
        "Guided project"
    }
}

pub use super::shared::{cap, col, row, title, txt};
pub fn grad(a: u32, b: u32) -> Background {
    material::light(a, b, 180.)
}
/// Shared by the Mac and browser workspaces. Keep the count legible without color.
pub fn daily_stars(count: usize) -> Div {
    let c = colors();
    let count = count.min(3);
    let hint = match count {
        0 => "Pass or review 3 different lessons.",
        1 => "2 more lessons for today’s stars.",
        2 => "One more lesson for today’s stars.",
        _ => "All 3 stars earned today!",
    };
    col()
        .gap(px(space::XS))
        .child(
            row()
                .gap(px(space::MD))
                .flex_wrap()
                .child(title(format!("Daily stars   {count}/3"), ty::CONTROL))
                .child(row().gap(px(4.)).children((0..3).map(|index| {
                    let lit = index < count;
                    row()
                        .size(px(27.))
                        .rounded_full()
                        .justify_center()
                        .bg(rgb(if lit { c.xp() } else { c.bg }))
                        .border_1()
                        .border_color(rgb(if lit { c.xp() } else { c.strong_edge }))
                        .child(icon("sparkles", 16, if lit { c.bg } else { c.soft }))
                }))),
        )
        .child(txt(hint, ty::META, c.soft))
}

pub fn card() -> Div {
    material::surface(col(), Level::Panel).rounded(px(look().corner(radius::CARD)))
}
pub fn icon(name: &str, s: u16, color: u32) -> Svg {
    svg()
        .path(format!("icons/{name}.svg"))
        .size(px(s as f32))
        .text_color(rgb(color))
        .flex_none()
}
/// Reserve the full hit-row height. Only the success glyph settles into place.
pub(super) fn answer_mark(pass: bool, size: u16, tone: u32, reduced: bool) -> Div {
    let side = size as f32;
    let slot = row().justify_center().flex_none().size(px(side));
    let glyph = icon(if pass { "circle-check" } else { "lightbulb" }, size, tone);
    if !pass || reduced {
        return slot.child(glyph);
    }
    slot.child(glyph.with_animation(
        "correct-answer-mark",
        Animation::new(Duration::from_millis(effect::REVEAL_MS)),
        move |v, t| {
            #[cfg(target_os = "macos")]
            let scale = mac::motion::success_scale(t);
            #[cfg(not(target_os = "macos"))]
            let t = ease_in_out(t);
            #[cfg(not(target_os = "macos"))]
            let scale = if t < 0.7 {
                0.72 + 0.52 * t
            } else {
                1.0 + 0.28 * (1.0 - t)
            };
            v.size(px(side * scale))
        },
    ))
}

pub fn tag(icon_name: &str, t: impl Into<SharedString>, color: u32) -> Div {
    row()
        .gap(px(space::XS))
        .min_w_0()
        .child(icon(icon_name, mark::SMALL, color))
        .child(txt(t, ty::CONTROL, color).min_w_0())
}
thread_local! {static ID:Cell<usize>=const{Cell::new(0)};}
pub fn reset_ids() {
    ID.set(0)
}
pub fn next_id() -> usize {
    ID.replace(ID.get() + 1)
}
pub(super) fn interactive(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    div()
        .id(id)
        .tab_index(0)
        .role(Role::Button)
        .aria_label(label)
        .cursor_pointer()
        .active(|h| {
            h.shadow(vec![material::shade(1., 2., 0., 110)])
                .opacity(0.88)
        })
        .focus_visible(|x| {
            let ring = |width, color| BoxShadow {
                color: rgb(color).into(),
                spread_radius: px(width),
                ..material::shade(0., 0., 0., 0)
            };
            // GPUI paints shadows in order. Keep the dark or light theme's
            // inner surface behind text even when a link has no fill.
            x.shadow(vec![
                ring(layout::INDICATOR + layout::RULE, colors().ink),
                ring(layout::RULE, colors().deep),
            ])
        })
}
pub fn tap(cx: &Cx, label: impl Into<SharedString>, act: Act) -> Stateful<Div> {
    // GPUI synthesizes an on_click event for an unmodified Enter/Space
    // release. Do not also dispatch the action on key down.
    interactive(("action", next_id()), label)
        .on_click(cx.listener(move |s, _, w, cx| s.act(act.clone(), w, cx)))
}
pub fn pills() -> bool {
    look().modern()
        && look().corners != appearance::Corners::Square
        && look().style != appearance::Style::Terminal
}
pub fn button(cx: &Cx, t: &str, symbol: &str, a: Act, gold: bool) -> Stateful<Div> {
    styled_button(tap(cx, t.to_owned(), a), t, symbol, gold)
}
pub(super) fn styled_button(
    control: Stateful<Div>,
    t: &str,
    symbol: &str,
    gold: bool,
) -> Stateful<Div> {
    let native_mac = cfg!(target_os = "macos");
    let round = !native_mac
        && (pills() || (!look().flat() && look().corners != appearance::Corners::Square));
    let corner = look().corner(radius::CONTROL);
    let corner = if native_mac && look().corners == appearance::Corners::Auto {
        corner.min(10.)
    } else {
        corner
    };
    let c = if gold {
        colors().on_primary
    } else {
        colors().ink
    };
    control
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .gap(px(space::XS))
        .h(px(if gold {
            layout::CALL_TO_ACTION
        } else {
            layout::ACTION
        }))
        .px(px(if gold {
            layout::PRIMARY_INSET
        } else {
            layout::ACTION_INSET
        }))
        .when(round, |v| v.rounded_full())
        .when(!round, |v| v.rounded(px(corner)))
        .border_1()
        .border_color(rgb(if gold {
            colors().primary_edge
        } else {
            colors().control_edge
        }))
        .bg(if native_mac {
            let c = colors();
            rgb(if gold {
                c.primary_top
            } else {
                mix(c.control_bottom, c.control_top, 25)
            })
            .into()
        } else if gold {
            grad(colors().primary_top, colors().primary_bottom)
        } else {
            grad(colors().control_top, colors().control_bottom)
        })
        .when(!native_mac, |v| v.shadow(material::contact()))
        .hover(move |h| {
            h.bg(if native_mac {
                rgb(if gold {
                    colors().primary_hover
                } else {
                    colors().control_hover
                })
                .into()
            } else if gold {
                grad(colors().primary_top, colors().primary_hover)
            } else {
                grad(colors().control_hover, colors().control_top)
            })
            .border_color(rgb(if gold {
                colors().ink
            } else {
                colors().selected_edge
            }))
        })
        .active(move |h| {
            h.bg(if native_mac && gold {
                rgb(colors().primary_bottom).into()
            } else if gold {
                grad(colors().primary_bottom, colors().primary_top)
            } else {
                material::fill(Level::Well)
            })
            .opacity(1.)
            .shadow(vec![])
        })
        .when(!symbol.is_empty(), |v| {
            v.child(icon(symbol, mark::SMALL, c))
        })
        .child(
            txt(t.to_owned(), ty::CONTROL, c).font_weight(if look().modern() {
                FontWeight::MEDIUM
            } else {
                FontWeight::BOLD
            }),
        )
}
pub fn link(cx: &Cx, t: &str, a: Act) -> Stateful<Div> {
    tap(cx, t.to_owned(), a)
        .flex()
        .items_center()
        .gap(px(space::TINY))
        .text_size(px(ty::CONTROL as f32))
        .text_color(rgb(colors().soft))
        .hover(|h| h.text_color(rgb(colors().accent)))
        .child(t.to_owned())
        .child(icon("chevron-right", mark::SMALL, colors().soft))
}
pub fn chip(cx: &Cx, t: &str, on: bool, a: Act) -> Stateful<Div> {
    let c = colors();
    let light = look().scheme.light();
    let native_mac = cfg!(target_os = "macos");
    let selected = if native_mac {
        rgb(c.selected).into()
    } else {
        grad(
            mix(c.panel, c.accent, if light { 20 } else { 30 }),
            mix(c.panel, c.accent, if light { 12 } else { 18 }),
        )
    };
    tap(cx, t.to_owned(), a)
        .aria_selected(on)
        .flex_none()
        .rounded(px(look().corner(radius::CHIP)))
        .when(!native_mac && pills(), |v| v.rounded_full())
        .px(px(space::SM))
        .py(px(space::XXS))
        .border_1()
        .border_color(rgb(if on { c.accent } else { c.edge }))
        .bg(if on {
            selected
        } else {
            material::fill(Level::Well)
        })
        .when(on && !native_mac, |v| v.shadow(material::contact()))
        .hover(|s| s.border_color(rgb(c.accent)))
        .child(
            txt(t.to_owned(), ty::CONTROL, if on { c.ink } else { c.soft })
                .font_weight(FontWeight::MEDIUM),
        )
}
pub fn jewel(done: bool, active: bool, s: f32) -> Div {
    if look().modern() {
        let c = colors();
        let color = if done {
            c.green
        } else if active {
            c.accent
        } else {
            c.strong_edge
        };
        return row()
            .flex_none()
            .size(px(s))
            .justify_center()
            .when(done, |v| v.child(icon("circle-check", s as u16, color)))
            .when(!done, |v| {
                v.rounded_full()
                    .border_1()
                    .border_color(rgb(color))
                    .when(active, |v| {
                        v.child(div().size(px(s * 0.44)).rounded_full().bg(rgb(color)))
                    })
            });
    }
    let (a, b) = if done {
        (colors().reward_top, colors().reward_bottom)
    } else if active {
        (colors().progress_top, colors().progress_bottom)
    } else {
        (colors().orb_top, colors().orb_bottom)
    };
    row()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded_full()
        .size(px(s))
        .bg(rgb(colors().deep))
        .border_1()
        .border_color(rgb(if active {
            colors().accent
        } else {
            colors().strong_edge
        }))
        .when(active || done, |d| {
            d.shadow(vec![BoxShadow {
                inset: false,
                color: rgba(if done {
                    colors().glow_amber
                } else {
                    colors().glow_blue
                })
                .into(),
                offset: point(px(0.), px(0.)),
                blur_radius: px(effect::GLOW),
                spread_radius: px(layout::RULE),
            }])
        })
        .child(div().size(px(s - space::XXS)).rounded_full().bg(grad(a, b)))
}
fn track() -> Div {
    row()
        .w_full()
        .h(px(space::XS))
        .p(px(layout::RULE))
        .rounded_full()
        .border_1()
        .border_color(rgb(colors().strong_edge))
        .bg(material::fill(Level::Well))
}
fn progress_color(gold: bool) -> u32 {
    let c = colors();
    if gold && (!look().modern() || look().accent.is_some()) {
        c.accent
    } else {
        c.green
    }
}

fn progress_fill(gold: bool) -> Div {
    let tone = progress_color(gold);
    div()
        .rounded_full()
        .h_full()
        .bg(grad(mix(tone, colors().ink, 20), tone))
}
pub fn bar(done: usize, all: usize, gold: bool) -> Div {
    let fraction = (done as f32 / all.max(1) as f32).min(1.);
    track().child(progress_fill(gold).w(relative(fraction)))
}
/// Keep the goal and its unit available to assistive technology on Mac.
pub fn goal_bar(
    id: impl Into<ElementId>,
    label: &str,
    done: usize,
    total: usize,
    gold: bool,
) -> Div {
    #[cfg(target_os = "macos")]
    {
        mac::kit::progress(
            id,
            format!("{label}, {done} of {total}"),
            done,
            total,
            progress_color(gold),
        )
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (id, label);
        bar(done, total, gold)
    }
}

pub fn level_bar(xp: usize, total: usize, reduced: bool) -> Div {
    let fraction = (xp as f32 / total as f32).min(1.);
    if reduced {
        return bar(xp, total, true);
    }
    track().child(progress_fill(true).with_spring(
        "level-progress",
        material::progress(fraction),
        |v, t| v.w(relative(t.clamp(0., 1.))),
    ))
}
pub(super) fn count(n: usize, singular: &str, plural: &str) -> String {
    format!("{n} {}", if n == 1 { singular } else { plural })
}

pub use super::shared::emblem;

pub use super::shared::{mono, rule};

pub(super) struct RubricProgress {
    met: usize,
    revise: usize,
    unreviewed: usize,
}

impl RubricProgress {
    pub(super) fn new(review: &[Option<bool>]) -> Self {
        Self {
            met: review.iter().filter(|mark| **mark == Some(true)).count(),
            revise: review.iter().filter(|mark| **mark == Some(false)).count(),
            unreviewed: review.iter().filter(|mark| mark.is_none()).count(),
        }
    }

    pub(super) fn all_met(&self) -> bool {
        self.met > 0 && self.revise == 0 && self.unreviewed == 0
    }

    pub(super) fn needs_revision(&self) -> bool {
        self.revise > 0
    }

    pub(super) fn summary(&self) -> String {
        if self.all_met() {
            format!("All {} met", self.met)
        } else {
            format!(
                "{} met · {} to revise · {} unreviewed",
                self.met, self.revise, self.unreviewed
            )
        }
    }

    pub(super) fn compact_guidance(&self) -> &'static str {
        if self.needs_revision() {
            "Edit draft. Editing resets marks."
        } else if self.all_met() {
            "Check length and content before submitting."
        } else {
            "Mark Met or Revise. Editing resets marks."
        }
    }

    pub(super) fn guidance(&self) -> &'static str {
        if self.needs_revision() {
            "Edit your draft to address Revise marks. Editing resets all marks."
        } else if self.all_met() {
            "Check the assignment length and content before submitting."
        } else {
            "Assess the unreviewed criteria yourself. Mark each Met or Revise. Editing resets marks."
        }
    }
}

pub(super) fn rubric_items(e: &Exercise, review: &[Option<bool>], large: bool, cx: &Cx) -> Div {
    let mut list = col().gap(px(space::XS)).flex_none();
    for (index, criterion) in e.options.iter().enumerate() {
        let selected = review[index];
        let option = |yes: bool| {
            let label = if yes { "Met" } else { "Revise" };
            let chosen = selected == Some(yes);
            let color = if yes { colors().green } else { colors().accent };
            key_tap(
                cx,
                format!(
                    "{label} · {criterion}{}",
                    if chosen { " · selected" } else { "" }
                ),
                Act::Review(index, yes),
            )
            .flex()
            .items_center()
            .justify_center()
            .gap(px(space::TINY))
            .px(px(space::SM))
            .h(px(layout::ACTION))
            .rounded(px(look().corner(radius::CHIP)))
            .border_1()
            .bg(rgb(if chosen { colors().lift } else { colors().deep }))
            .border_color(rgb(if chosen { color } else { colors().edge }))
            .hover(|d| d.bg(rgb(colors().hover)).border_color(rgb(color)))
            .when(chosen, |d| d.child(icon("check", mark::SMALL, color)))
            .child(txt(
                label,
                ty::CONTROL,
                if chosen { color } else { colors().soft },
            ))
        };
        list = list.child(
            card()
                .p(px(space::SM))
                .gap(px(space::XS))
                .child(
                    row()
                        .gap(px(space::XS))
                        .child(cap(format!("{:02}", index + 1)))
                        .child(
                            txt(
                                criterion.clone(),
                                if large { ty::READING_LARGE } else { ty::BODY },
                                colors().ink,
                            )
                            .min_w_0()
                            .flex_1(),
                        ),
                )
                .child(
                    row()
                        .justify_end()
                        .gap(px(space::XS))
                        .child(option(false))
                        .child(option(true)),
                ),
        );
    }
    list
}

#[cfg(test)]
mod rubric_progress_tests {
    use super::RubricProgress;

    #[test]
    fn progress_distinguishes_unreviewed_and_revise() {
        let incomplete = RubricProgress::new(&[Some(true), None]);
        assert_eq!(incomplete.summary(), "1 met · 0 to revise · 1 unreviewed");
        assert!(incomplete.guidance().contains("unreviewed"));
        assert!(!incomplete.all_met());

        let revise = RubricProgress::new(&[Some(true), Some(false), None]);
        assert_eq!(revise.summary(), "1 met · 1 to revise · 1 unreviewed");
        assert!(revise.guidance().contains("Edit your draft"));
        assert!(!revise.all_met());

        let complete = RubricProgress::new(&[Some(true), Some(true)]);
        assert_eq!(complete.summary(), "All 2 met");
        assert!(complete.all_met());
        assert!(complete.guidance().contains("before submitting"));
        assert!(!RubricProgress::new(&[]).all_met());
    }
}
