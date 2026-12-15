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

pub(super) fn course_label(m: &Module, c: &Course) -> &'static str {
    if !c.project {
        return "Course";
    }
    // Format 1 encodes project status as a boolean. The independent studios
    // have stable unit IDs in these two official syllabi.
    let unit = c.id.split('-').next().unwrap_or_default();
    let independent = match m.id.as_str() {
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

#[cfg_attr(feature = "visual-tests", track_caller)]
fn container() -> Div {
    let node = div().flex();
    #[cfg(feature = "visual-tests")]
    let node = smoke::resize::observe(node);
    node
}
#[cfg_attr(feature = "visual-tests", track_caller)]
pub fn row() -> Div {
    container().items_center()
}
#[cfg_attr(feature = "visual-tests", track_caller)]
pub fn col() -> Div {
    container().flex_col()
}
pub fn grad(a: u32, b: u32) -> Background {
    material::light(a, b, 180.)
}
pub fn card() -> Div {
    material::surface(col(), Level::Panel).rounded(px(look().corner(radius::CARD)))
}
pub fn rule() -> Div {
    div()
        .h(px(layout::RULE))
        .w_full()
        .bg(rgb(colors().edge))
        .flex_none()
}
pub fn txt(t: impl Into<SharedString>, size: u16, color: u32) -> Div {
    div()
        .text_size(px(size as f32))
        .line_height(relative(ty::LEADING))
        .text_color(rgb(color))
        .child(t.into())
}
pub fn title(t: impl Into<SharedString>, size: u16) -> Div {
    txt(t, size, colors().ink)
        .font_family(look().display())
        .when(look().style == appearance::Style::Terminal, |v| {
            v.text_size(px(size as f32 * 0.85))
        })
        .font_weight(if look().modern() {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::BOLD
        })
        .line_height(relative(ty::DISPLAY_LEADING))
}
pub fn cap(t: impl Into<SharedString>) -> Div {
    if look().modern() {
        return txt(t, ty::LABEL, colors().soft)
            .font_family(look().mono())
            .font_weight(FontWeight::MEDIUM);
    }
    txt(t, ty::LABEL, colors().accent).font_weight(FontWeight::BOLD)
}
pub fn mono(t: impl Into<SharedString>) -> Div {
    txt(t, ty::CONTROL, colors().code)
        .font_family(look().mono())
        .line_height(relative(look().leading as f32 / 100.))
}
pub fn icon(name: &str, s: u16, color: u32) -> Svg {
    svg()
        .path(format!("icons/{name}.svg"))
        .size(px(s as f32))
        .text_color(rgb(color))
        .flex_none()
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
pub fn tap(cx: &Cx, label: impl Into<SharedString>, act: Act) -> Stateful<Div> {
    let id = next_id();
    div()
        .id(("action", id))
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
            x.shadow(vec![
                ring(layout::RULE, colors().deep),
                ring(layout::INDICATOR + layout::RULE, colors().ink),
            ])
        })
        .when_some(
            if let Act::Music(control) = &act {
                Some(*control)
            } else {
                None
            },
            |button, control| {
                button.on_key_down(cx.listener(move |s, e: &KeyDownEvent, w, cx| {
                    if matches!(e.keystroke.key.as_str(), "enter" | "space")
                        && e.keystroke.modifiers == Modifiers::default()
                    {
                        cx.stop_propagation();
                        w.prevent_default();
                        if !e.is_held {
                            s.act(Act::Music(control), w, cx)
                        }
                    }
                }))
            },
        )
        .on_click(cx.listener(move |s, _, w, cx| s.act(act.clone(), w, cx)))
}
pub fn pills() -> bool {
    look().modern()
        && look().corners != appearance::Corners::Square
        && look().style != appearance::Style::Terminal
}
pub fn button(cx: &Cx, t: &str, symbol: &str, a: Act, gold: bool) -> Stateful<Div> {
    let round = pills() || (!look().flat() && look().corners != appearance::Corners::Square);
    let c = if gold {
        colors().on_primary
    } else {
        colors().ink
    };
    tap(cx, t.to_owned(), a)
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
        .when(!round, |v| v.rounded(px(look().corner(radius::CONTROL))))
        .border_1()
        .border_color(rgb(if gold {
            colors().primary_edge
        } else {
            colors().control_edge
        }))
        .bg(if gold {
            grad(colors().primary_top, colors().primary_bottom)
        } else {
            grad(colors().control_top, colors().control_bottom)
        })
        .shadow(material::contact())
        .hover(move |h| {
            h.bg(if gold {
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
            h.bg(if gold {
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
    tap(cx, t.to_owned(), a)
        .aria_selected(on)
        .flex_none()
        .rounded(px(look().corner(radius::CHIP)))
        .when(pills(), |v| v.rounded_full())
        .px(px(space::SM))
        .py(px(space::XXS))
        .border_1()
        .border_color(rgb(if on {
            colors().selected_edge
        } else {
            colors().edge
        }))
        .bg(material::fill(if on {
            Level::Selected
        } else {
            Level::Well
        }))
        .when(on, |v| v.shadow(material::contact()))
        .hover(|s| s.border_color(rgb(colors().accent)))
        .child(
            txt(
                t.to_owned(),
                ty::CONTROL,
                if on { colors().accent } else { colors().soft },
            )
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
fn progress_fill(gold: bool) -> Div {
    let c = colors();
    let tone = if gold && (!look().modern() || look().accent.is_some()) {
        c.accent
    } else {
        c.green
    };
    div()
        .rounded_full()
        .h_full()
        .bg(grad(mix(tone, c.ink, 20), tone))
}
pub fn bar(done: usize, all: usize, gold: bool) -> Div {
    let fraction = (done as f32 / all.max(1) as f32).min(1.);
    track().child(progress_fill(gold).w(relative(fraction)))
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

pub fn emblem(id: &str) -> (&'static str, u32) {
    match id {
        "org.hallpass.chain" => ("blocks", colors().ledger),
        "org.hallpass.quantum" => ("atom", colors().quantum),
        "org.hallpass.ai" => ("brain", colors().ai),
        "org.hallpass.web" => ("code-xml", colors().stack),
        "org.hallpass.vibe-coding" => ("wand-sparkles", colors().vibe),
        "org.hallpass.agentic-engineering" => ("bot", colors().agentic),
        "org.hallpass.cs" => ("cpu", colors().computing),
        "org.hallpass.general" => ("globe", colors().humanities),
        _ => ("puzzle", colors().accent),
    }
}
